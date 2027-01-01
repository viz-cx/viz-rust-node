//! Replays the C++ reference vectors (fixtures/samples.vectors.jsonl, produced by the real
//! viz-cpp-node protocol library) and asserts the Rust codec matches C++ byte for byte.

use serde_json::Value;
use std::collections::BTreeSet;
use std::path::PathBuf;
use viz_protocol::operations::Operation;
use viz_protocol::raw::{from_bytes, to_bytes};
use viz_protocol::validate::RequiredAuthorities;
use viz_protocol::{
    AccountName, Authority, CHAIN_ID, HeaderExtension, SignedBlock, SignedBlockHeader, SignedTransaction,
    Transaction,
};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/samples.vectors.jsonl")
}

/// The vectors file carries deliberately non-UTF-8 bytes in fields we don't check here
/// (`error`, the authority-name arrays). Those live inside JSON strings, so a lossy decode
/// only touches bytes in fields this test ignores; `hex` is ASCII and `json`, when present,
/// is already valid UTF-8.
fn read_lines() -> Vec<Value> {
    let bytes = std::fs::read(fixtures()).unwrap();
    String::from_utf8_lossy(&bytes)
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn reencode<T>(hex: &str) -> Vec<u8>
where
    T: serde::de::DeserializeOwned + serde::Serialize,
{
    let value: T = from_bytes(&hex::decode(hex).unwrap()).unwrap();
    to_bytes(&value)
}

#[test]
fn operations_and_authorities_match_cpp() {
    let mut op_ids = std::collections::BTreeSet::new();
    let mut fails: Vec<String> = Vec::new();

    for v in read_lines() {
        let kind = v["kind"].as_str().unwrap();
        if kind != "operation" && kind != "authority" {
            continue;
        }
        let name = v["name"].as_str().unwrap();
        let hex = v["hex"].as_str().unwrap();
        let want_bytes = hex::decode(hex).unwrap();

        // bytes -> value -> bytes must be identical (catches field order, types, varint id).
        let got = match kind {
            "operation" => reencode::<Operation>(hex),
            _ => reencode::<Authority>(hex),
        };
        if hex::encode(&got) != hex {
            fails.push(format!("{kind}/{name}: reencode {} != {hex}", hex::encode(&got)));
            continue;
        }

        if kind == "operation" {
            let op: Operation = from_bytes(&want_bytes).unwrap();
            op_ids.insert(op.id());
        }

        // When C++ emitted a JSON form (printable UTF-8), match it exactly in both directions.
        if let Some(json) = v.get("json") {
            let parsed: Value = match kind {
                "operation" => {
                    serde_json::to_value(serde_json::from_value::<Operation>(json.clone()).unwrap()).unwrap()
                }
                _ => {
                    serde_json::to_value(serde_json::from_value::<Authority>(json.clone()).unwrap()).unwrap()
                }
            };
            if &parsed != json {
                fails.push(format!("{kind}/{name}: json value {parsed} != {json}"));
                continue;
            }

            // json -> bytes == hex
            let from_json = match kind {
                "operation" => to_bytes(&serde_json::from_value::<Operation>(json.clone()).unwrap()),
                _ => to_bytes(&serde_json::from_value::<Authority>(json.clone()).unwrap()),
            };
            if hex::encode(&from_json) != hex {
                fails.push(format!("{kind}/{name}: json->bytes {} != {hex}", hex::encode(&from_json)));
                continue;
            }

            // Byte-exact printed-JSON string: key order and number formatting like C++.
            let printed = match kind {
                "operation" => serde_json::to_string(&from_bytes::<Operation>(&want_bytes).unwrap()).unwrap(),
                _ => serde_json::to_string(&from_bytes::<Authority>(&want_bytes).unwrap()).unwrap(),
            };
            let want_str = serde_json::to_string(json).unwrap();
            if printed != want_str {
                fails.push(format!("{kind}/{name}: printed {printed} != {want_str}"));
            }
        }
    }

    let expected: std::collections::BTreeSet<u8> = (0..=106u8).collect();
    assert_eq!(op_ids, expected, "not every operation id 0..=106 appeared");
    assert!(fails.is_empty(), "{} failures:\n{}", fails.len(), fails.join("\n"));
}

/// Binary round-trip plus, when C++ emitted JSON, exact JSON in both directions. Returns the
/// value decoded from the hex so the caller can check derived fields (ids, digests, roots).
fn roundtrip<T>(v: &Value, fails: &mut Vec<String>) -> Option<T>
where
    T: serde::de::DeserializeOwned + serde::Serialize,
{
    let kind = v["kind"].as_str().unwrap();
    let name = v["name"].as_str().unwrap();
    let hex = v["hex"].as_str().unwrap();
    let value: T = match from_bytes(&hex::decode(hex).unwrap()) {
        Ok(value) => value,
        Err(e) => {
            fails.push(format!("{kind}/{name}: decode {e}"));
            return None;
        }
    };
    if hex::encode(to_bytes(&value)) != hex {
        fails.push(format!("{kind}/{name}: re-encode mismatch"));
    }
    if let Some(json) = v.get("json") {
        match serde_json::from_value::<T>(json.clone()) {
            Ok(from_json) if hex::encode(to_bytes(&from_json)) == hex => {}
            Ok(_) => fails.push(format!("{kind}/{name}: json->bytes mismatch")),
            Err(e) => fails.push(format!("{kind}/{name}: json decode {e}")),
        }
        if &serde_json::to_value(&value).unwrap() != json {
            fails.push(format!("{kind}/{name}: JSON value mismatch"));
        }
        if serde_json::to_string(&value).unwrap() != serde_json::to_string(json).unwrap() {
            fails.push(format!("{kind}/{name}: printed JSON not byte-exact"));
        }
    }
    Some(value)
}

fn check_field(fails: &mut Vec<String>, v: &Value, name: &str, field: &str, got: String) {
    if let Some(want) = v.get(field) {
        let want = want.as_str().unwrap();
        if got != want {
            fails.push(format!("{name}: {field} {got} != {want}"));
        }
    }
}

#[test]
fn transactions_blocks_extensions_match_cpp() {
    let mut fails: Vec<String> = Vec::new();
    for v in read_lines() {
        let kind = v["kind"].as_str().unwrap();
        let name = v["name"].as_str().unwrap().to_string();
        match kind {
            "transaction" => {
                if let Some(t) = roundtrip::<Transaction>(&v, &mut fails) {
                    check_field(&mut fails, &v, &name, "id", t.id().to_string());
                    check_field(&mut fails, &v, &name, "digest", t.digest().to_string());
                    check_field(&mut fails, &v, &name, "sig_digest", t.sig_digest(&CHAIN_ID).to_string());
                }
            }
            "signed_transaction" => {
                if let Some(t) = roundtrip::<SignedTransaction>(&v, &mut fails) {
                    check_field(&mut fails, &v, &name, "id", t.id().to_string());
                    check_field(&mut fails, &v, &name, "merkle_digest", t.merkle_digest().to_string());
                }
            }
            "signed_block_header" => {
                if let Some(h) = roundtrip::<SignedBlockHeader>(&v, &mut fails) {
                    check_field(&mut fails, &v, &name, "id", h.id().to_string());
                    check_field(&mut fails, &v, &name, "digest", h.digest().to_string());
                }
            }
            "signed_block" => {
                if let Some(b) = roundtrip::<SignedBlock>(&v, &mut fails) {
                    check_field(&mut fails, &v, &name, "id", b.header().id().to_string());
                    check_field(&mut fails, &v, &name, "merkle_root", b.merkle_root().to_string());
                }
            }
            "header_extension" => {
                roundtrip::<HeaderExtension>(&v, &mut fails);
            }
            _ => {}
        }
    }
    assert!(fails.is_empty(), "{} failures:\n{}", fails.len(), fails.join("\n"));
}

#[test]
fn validation_and_authorities_match_cpp() {
    let mut fails: Vec<String> = Vec::new();
    let str_set = |v: &Value| -> BTreeSet<String> {
        v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
    };
    let name_set =
        |s: &BTreeSet<AccountName>| -> BTreeSet<String> { s.iter().map(|n| n.to_string()).collect() };

    for v in read_lines() {
        if v["kind"].as_str() != Some("operation") {
            continue;
        }
        let name = v["name"].as_str().unwrap();
        let op: Operation = match from_bytes(&hex::decode(v["hex"].as_str().unwrap()).unwrap()) {
            Ok(o) => o,
            Err(e) => {
                fails.push(format!("{name}: decode {e}"));
                continue;
            }
        };
        let want_valid = v["valid"].as_bool().unwrap();
        let got = op.validate();
        if got.is_ok() != want_valid {
            fails.push(format!("{name}: validate={} want {want_valid} ({:?})", got.is_ok(), got.err()));
            continue;
        }
        if want_valid {
            let mut ra = RequiredAuthorities::default();
            op.required_authorities(&mut ra);
            if name_set(&ra.active) != str_set(&v["active"]) {
                fails.push(format!("{name}: active {:?} != {}", name_set(&ra.active), v["active"]));
            }
            if name_set(&ra.master) != str_set(&v["master"]) {
                fails.push(format!("{name}: master mismatch"));
            }
            if name_set(&ra.regular) != str_set(&v["regular"]) {
                fails.push(format!("{name}: regular mismatch"));
            }
            if serde_json::to_value(&ra.other).unwrap() != v["other"] {
                fails.push(format!(
                    "{name}: other {} != {}",
                    serde_json::to_value(&ra.other).unwrap(),
                    v["other"]
                ));
            }
        }
    }
    assert!(fails.is_empty(), "{} failures:\n{}", fails.len(), fails.join("\n"));
}

#[test]
fn json_and_asset_text_match_cpp() {
    let mut fails: Vec<String> = Vec::new();
    let mut seen = (0, 0);
    for v in read_lines() {
        let name = v["name"].as_str().unwrap();
        match v["kind"].as_str().unwrap() {
            "json_text" => {
                seen.0 += 1;
                let bytes = hex::decode(v["hex"].as_str().unwrap()).unwrap();
                if viz_protocol::json_is_valid(&bytes) != v["valid"].as_bool().unwrap() {
                    fails.push(format!("json_text/{name}: want valid={}", v["valid"]));
                }
            }
            "asset_text" => {
                seen.1 += 1;
                let parsed = v["text"].as_str().unwrap().parse::<viz_protocol::Asset>();
                match (parsed, v.get("hex")) {
                    (Ok(a), Some(hex)) => {
                        if hex::encode(to_bytes(&a)) != hex.as_str().unwrap() || a.to_string() != v["printed"]
                        {
                            fails.push(format!("asset_text/{name}: {a} != {}", v["printed"]));
                        }
                    }
                    (Err(_), None) => {}
                    (got, want) => fails.push(format!(
                        "asset_text/{name}: rust ok={} cpp ok={}",
                        got.is_ok(),
                        want.is_some()
                    )),
                }
            }
            _ => {}
        }
    }
    assert_eq!(seen, (3843, 32));
    assert!(fails.is_empty(), "{} failures:\n{}", fails.len(), fails.join("\n"));
}
