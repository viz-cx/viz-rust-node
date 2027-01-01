//! Snapshot files: a real one from a C++ node, and damaged or contradictory ones.

use flate2::Compression;
use flate2::read::{ZlibDecoder, ZlibEncoder};
use serde::Deserialize;
use serde_json::Value;
use serde_json::value::RawValue;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;
use std::sync::LazyLock;
use viz_protocol::{CHAIN_ID, Sha256, WireString};
use viz_store::snapshot::{SnapshotError, decode, encode, read_file, write_file};

const FIXTURE: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/snapshots/snapshot-block-90039600.vizjson");

fn inflate(file: &[u8]) -> Vec<u8> {
    let mut text = Vec::new();
    ZlibDecoder::new(file).read_to_end(&mut text).unwrap();
    text
}

fn deflate(content: impl Read) -> Vec<u8> {
    let mut file = Vec::new();
    ZlibEncoder::new(content, Compression::fast()).read_to_end(&mut file).unwrap();
    file
}

/// A header and a state as text, to change one thing and pack again.
#[derive(Clone)]
struct Parts {
    header: Value,
    state: String,
}

impl Parts {
    /// The file, with whatever checksum the header has.
    fn pack(&self) -> Vec<u8> {
        deflate(format!(r#"{{"header":{},"state":{}}}"#, self.header, self.state).as_bytes())
    }

    /// The file with the right checksum.
    fn seal(mut self) -> Vec<u8> {
        self.header["payload_checksum"] = Sha256::hash(self.state.as_bytes()).to_string().into();
        self.pack()
    }

    fn header(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.header[key] = value.into();
        self
    }

    fn state(mut self, from: &str, to: &str) -> Self {
        assert!(self.state.contains(from), "{from}");
        self.state = self.state.replacen(from, to, 1);
        self
    }
}

/// The fixture cut down to one account, which holds all the vesting: valid, and quick to read.
fn small() -> Parts {
    static SMALL: LazyLock<Parts> = LazyLock::new(|| {
        #[derive(Deserialize)]
        struct File<'a> {
            header: Value,
            #[serde(borrow)]
            state: &'a RawValue,
        }
        let text = inflate(&std::fs::read(FIXTURE).unwrap());
        let File { mut header, state } = serde_json::from_slice(&text).unwrap();
        let sections: BTreeMap<&str, &RawValue> = serde_json::from_str(state.get()).unwrap();
        let text_of = |row: &RawValue, field: &str| {
            serde_json::from_str::<Value>(row.get()).unwrap()[field].as_str().unwrap().to_string()
        };
        let [dgp]: [&RawValue; 1] = serde_json::from_str(sections["dynamic_global_property"].get()).unwrap();
        let mut text = state.get().to_string();
        for section in
            ["account", "account_authority", "account_metadata", "block_summary", "award_shares_expire"]
        {
            let rows: Vec<&RawValue> = serde_json::from_str(sections[section].get()).unwrap();
            let first = match section {
                "account" => rows[0].get().replacen(
                    &format!(r#""vesting_shares":"{}""#, text_of(rows[0], "vesting_shares")),
                    &format!(r#""vesting_shares":"{}""#, text_of(dgp, "total_vesting_shares")),
                    1,
                ),
                _ => rows[0].get().to_string(),
            };
            let from = format!(r#""{section}":{}"#, sections[section].get());
            text = text.replacen(&from, &format!(r#""{section}":[{first}]"#), 1);
            header["object_counts"][section] = 1.into();
        }
        Parts { header, state: text }
    });
    SMALL.clone()
}

#[test]
fn mainnet_snapshot_round_trips_to_the_same_json() {
    let file = std::fs::read(FIXTURE).unwrap();
    let (header, state) = decode(&file, &CHAIN_ID).unwrap();
    assert_eq!((header.snapshot_block_num, state.account.len()), (90_039_600, 14_300));
    let again = encode(&state, header.snapshot_creation_time).unwrap();
    // Every byte, header included. What decodes the one therefore decodes the other.
    assert!(inflate(&again) == inflate(&file), "the JSON differs");
}

#[test]
fn damage_is_an_error_not_a_panic() {
    let file = std::fs::read(FIXTURE).unwrap();
    for len in [0, 1, 2, 100, file.len() / 2, file.len() - 1] {
        assert!(decode(&file[..len], &CHAIN_ID).is_err(), "{len} bytes");
    }

    decode(&small().seal(), &CHAIN_ID).unwrap();
    let changed = small().state(r#""current_validator":"babin""#, r#""current_validator":"babiN""#);
    assert!(matches!(decode(&changed.pack(), &CHAIN_ID), Err(SnapshotError::Checksum)));

    let json = inflate(&small().seal());
    for i in 0..40 {
        let cut = json.len() * i / 40;
        assert!(decode(&deflate(&json[..cut]), &CHAIN_ID).is_err(), "JSON cut at {cut}");
        // The same with a checksum that lets the cut state through to the parser.
        let mut parts = small();
        let at = parts.state.len() * i / 40;
        parts.state = String::from_utf8_lossy(&parts.state.as_bytes()[..at]).into_owned();
        assert!(matches!(decode(&parts.seal(), &CHAIN_ID), Err(SnapshotError::Json(_))), "state cut at {at}");
    }
}

#[test]
fn a_zlib_bomb_is_cut_short() {
    let bomb = deflate(std::io::repeat(0).take(600 << 20));
    assert!(bomb.len() < 4 << 20);
    assert!(matches!(decode(&bomb, &CHAIN_ID), Err(SnapshotError::TooLarge)));
}

#[test]
fn header_and_state_must_agree() {
    use SnapshotError::*;
    let refusal = |parts: Parts| decode(&parts.seal(), &CHAIN_ID).unwrap_err();

    assert!(matches!(refusal(small().header("version", 2)), Version(2)));
    assert!(matches!(decode(&small().seal(), &Sha256::default()), Err(ChainId)));
    assert!(matches!(refusal(small().header("surprise", 2)), Json(_)));

    let mut parts = small();
    parts.header["object_counts"]["account"] = 14_299.into();
    assert!(matches!(refusal(parts), Count(section) if section == "account"));
    let mut parts = small();
    parts.header["object_counts"].as_object_mut().unwrap().remove("pm_bet");
    assert!(matches!(refusal(parts), Count(section) if section == "pm_bet"));
    let mut parts = small();
    parts.header["object_counts"]["surprise"] = 0.into();
    assert!(matches!(refusal(parts), Count(section) if section == "surprise"));

    assert!(matches!(refusal(small().header("snapshot_block_id", "00".repeat(20))), HeadBlock));
    assert!(matches!(refusal(small().header("snapshot_block_num", 90_039_601)), HeadBlock));
    assert!(matches!(refusal(small().header("snapshot_block_time", "2027-01-01T16:49:18")), HeadBlock));
    let mut parts = small();
    parts.state.truncate(parts.state.find(r#","fork_db_head_block""#).unwrap());
    parts.state.push('}');
    assert!(matches!(refusal(parts), HeadBlock));

    let changed = |from, to| refusal(small().state(from, to));
    assert!(matches!(changed(r#""last_hardfork":18"#, r#""last_hardfork":17"#), Hardfork(17)));
    let number = (r#""head_block_number":90039600"#, r#""head_block_number":90039599"#);
    assert!(matches!(changed(number.0, number.1), Inconsistent(_)));
    assert!(matches!(
        changed(r#""total_vesting_shares":"5"#, r#""total_vesting_shares":"4"#),
        Inconsistent(_)
    ));
    let authority = r#""account_authority":[{"id":0,"account":""#;
    assert!(matches!(changed(authority, &format!("{authority}x")), Inconsistent(_)));
}

/// Optional market titles: counted in the header, not part of the state.
#[test]
fn pm_market_meta_is_dropped() {
    let mut parts =
        small().state(r#","fork_db_head_block""#, r#","pm_market_meta":[{"id":0}],"fork_db_head_block""#);
    parts.header["object_counts"]["pm_market_meta"] = 1.into();
    let (header, state) = decode(&parts.seal(), &CHAIN_ID).unwrap();
    assert!(encode(&state, header.snapshot_creation_time).unwrap().len() > 1000);
}

#[test]
fn write_file_leaves_no_part_file() {
    let (header, mut state) = decode(&small().seal(), &CHAIN_ID).unwrap();
    let dir = std::env::temp_dir().join(format!("viz-store-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("snapshot-block-90039600.vizjson");
    write_file(&path, &state, header.snapshot_creation_time).unwrap();
    let (_, again) = read_file(&path, &CHAIN_ID).unwrap();
    let left: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().path()).collect();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(left, [path]);
    assert!(serde_json::to_string(&again).unwrap() == serde_json::to_string(&state).unwrap());

    assert!(matches!(read_file(Path::new("/nonexistent"), &CHAIN_ID), Err(SnapshotError::Io(_))));
    // No node would load these, so they are not written: JSON cannot hold a head block with text that
    // is not UTF-8, and a state needs one.
    state.fork_db_head_block.as_mut().unwrap().validator = WireString(vec![b'a', 0xff]);
    assert!(matches!(encode(&state, header.snapshot_creation_time), Err(SnapshotError::HeadBlock)));
    state.fork_db_head_block = None;
    assert!(matches!(encode(&state, header.snapshot_creation_time), Err(SnapshotError::HeadBlock)));
}
