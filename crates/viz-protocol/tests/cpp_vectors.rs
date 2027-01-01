//! Replays the C++ reference vectors (fixtures/samples.vectors.jsonl, produced by the real
//! viz-cpp-node protocol library) and asserts the Rust codec matches C++ byte for byte.

use serde_json::Value;
use std::path::PathBuf;
use viz_protocol::Authority;
use viz_protocol::operations::Operation;
use viz_protocol::raw::{from_bytes, to_bytes};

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
