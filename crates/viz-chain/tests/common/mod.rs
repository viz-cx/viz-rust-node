//! The mainnet snapshot fixture as raw JSON text.

use flate2::read::ZlibDecoder;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::collections::BTreeMap;
use std::io::Read;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct File {
    state: BTreeMap<String, Box<RawValue>>,
}

pub fn file_text() -> &'static str {
    static TEXT: LazyLock<String> = LazyLock::new(|| {
        let path =
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/snapshots/snapshot-block-90039600.vizjson");
        let mut text = String::new();
        ZlibDecoder::new(std::fs::File::open(path).unwrap()).read_to_string(&mut text).unwrap();
        text
    });
    &TEXT
}

/// The `state` object of the fixture, each section as its exact text.
pub fn sections() -> &'static BTreeMap<String, Box<RawValue>> {
    static SECTIONS: LazyLock<BTreeMap<String, Box<RawValue>>> =
        LazyLock::new(|| serde_json::from_str::<File>(file_text()).unwrap().state);
    &SECTIONS
}

pub fn assert_same(actual: &str, expected: &str) {
    if actual == expected {
        return;
    }
    let (a, e) = (actual.as_bytes(), expected.as_bytes());
    let at = a.iter().zip(e).position(|(a, e)| a != e).unwrap_or(a.len().min(e.len()));
    let around = |text: &[u8]| {
        String::from_utf8_lossy(&text[at.saturating_sub(40)..(at + 40).min(text.len())]).into_owned()
    };
    panic!("first difference at byte {at}\n  ours: {}\n  C++:  {}", around(a), around(e));
}

/// Reads a section and writes it back: not a byte may change.
pub fn roundtrip<T: Serialize + DeserializeOwned>(section: &str) {
    let text = sections()[section].get();
    let value: T = serde_json::from_str(text).unwrap();
    assert_same(&serde_json::to_string(&value).unwrap(), text);
}

/// The exact text of the fixture's `state` object.
pub fn state_text() -> &'static str {
    #[derive(Deserialize)]
    struct Raw<'a> {
        #[serde(borrow)]
        state: &'a RawValue,
    }
    serde_json::from_str::<Raw>(file_text()).unwrap().state.get()
}

/// The state without the rows of its largest sections, for tests that do not need them.
pub fn small_state_text() -> String {
    let mut text = state_text().to_string();
    for section in
        ["account", "account_authority", "account_metadata", "block_summary", "award_shares_expire"]
    {
        text = text.replacen(
            &format!(r#""{section}":{}"#, sections()[section].get()),
            &format!(r#""{section}":[]"#),
            1,
        );
    }
    assert!(text.len() < state_text().len() / 10);
    text
}
