//! Round-trips real mainnet blocks fetched from the public node (fixtures/blocks/*.json): decode
//! the raw bytes, re-encode to identical bytes, recompute the id and merkle root, and re-derive the
//! JSON, all matching what the chain and its API report. Also checks that truncated or mutated
//! block bytes only ever produce Ok/Err, never a panic.

use std::path::PathBuf;
use viz_protocol::SignedBlock;
use viz_protocol::raw::{from_bytes, to_bytes};

struct Fixture {
    num: u64,
    block_id: String,
    raw: Vec<u8>,
    json: serde_json::Value,
    signing_key: Option<String>,
}

/// Standard base64 (the node returns raw_block base64-encoded); avoids a base64 dependency.
fn base64_decode(s: &str) -> Vec<u8> {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut table = [255u8; 256];
    for (i, &c) in A.iter().enumerate() {
        table[c as usize] = i as u8;
    }
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0;
    for &c in s.as_bytes() {
        if c == b'=' || c == b'\n' || c == b'\r' {
            continue;
        }
        let v = table[c as usize];
        assert_ne!(v, 255, "bad base64 byte");
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

fn fixtures() -> Vec<Fixture> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/blocks");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        out.push(Fixture {
            num: v["num"].as_u64().unwrap(),
            block_id: v["block_id"].as_str().unwrap().to_string(),
            raw: base64_decode(v["raw"].as_str().unwrap()),
            json: v["json"].clone(),
            signing_key: v["signing_key"].as_str().map(str::to_string),
        });
    }
    out
}

/// The 7 fields a signed_block serializes; get_block returns exactly these, but whitelist anyway so
/// any API-only extra (per-transaction annotations, added ids) is dropped before comparing.
fn strip_api_extras(mut json: serde_json::Value) -> serde_json::Value {
    const KEEP: &[&str] = &[
        "previous",
        "timestamp",
        "validator",
        "transaction_merkle_root",
        "extensions",
        "validator_signature",
        "transactions",
    ];
    let obj = json.as_object_mut().unwrap();
    obj.retain(|k, _| KEEP.contains(&k.as_str()));
    json
}

#[test]
fn every_fixture_block_round_trips() {
    let fixtures = fixtures();
    assert!(!fixtures.is_empty(), "no block fixtures; run tools/fetch_blocks.sh");
    for f in &fixtures {
        let block: SignedBlock = from_bytes(&f.raw).unwrap_or_else(|e| panic!("decode {}: {e}", f.num));
        assert_eq!(to_bytes(&block), f.raw, "bytes {}", f.num);
        assert_eq!(block.header().id().to_string(), f.block_id, "id {}", f.num);
        assert_eq!(block.merkle_root(), block.transaction_merkle_root, "merkle {}", f.num);
        assert_eq!(serde_json::to_value(&block).unwrap(), strip_api_extras(f.json.clone()), "json {}", f.num);
        if let Some(key) = &f.signing_key {
            assert_eq!(block.header().signee().unwrap().to_string(), *key, "signee {}", f.num);
        }
    }
}

#[test]
fn every_truncation_is_error_not_panic() {
    for f in fixtures().iter().take(20) {
        for len in 0..f.raw.len() {
            assert!(from_bytes::<SignedBlock>(&f.raw[..len]).is_err(), "block {} len {len}", f.num);
        }
    }
}

#[test]
fn every_single_byte_flip_never_panics() {
    for f in fixtures().iter().take(5) {
        for i in 0..f.raw.len() {
            let mut bytes = f.raw.clone();
            bytes[i] ^= 0xff;
            if let Ok(block) = from_bytes::<SignedBlock>(&bytes) {
                let _ = to_bytes(&block);
            }
        }
    }
}

#[test]
fn operation_ids_seen_in_fixtures() {
    let mut ids = std::collections::BTreeSet::new();
    for f in fixtures() {
        if let Ok(block) = from_bytes::<SignedBlock>(&f.raw) {
            for tx in block.transactions() {
                for op in &tx.transaction().operations {
                    ids.insert(op.id());
                }
            }
        }
    }
    println!("operation ids seen in mainnet fixtures: {ids:?}");
    assert!(!fixtures().is_empty());
}
