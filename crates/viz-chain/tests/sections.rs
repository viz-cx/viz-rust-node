//! Every section of a real mainnet snapshot, read and written back byte for byte.

mod common;

use common::roundtrip;
use viz_chain::objects::*;
use viz_chain::{One, Table};

#[test]
fn dynamic_global_property() {
    roundtrip::<One<DynamicGlobalProperty>>("dynamic_global_property");
}

#[test]
fn validator_schedule() {
    roundtrip::<One<ValidatorSchedule>>("validator_schedule");
}

#[test]
fn hardfork_property() {
    roundtrip::<One<HardforkProperty>>("hardfork_property");
}

#[test]
fn account() {
    roundtrip::<Table<Account>>("account");
}

#[test]
fn account_authority() {
    roundtrip::<Table<AccountAuthority>>("account_authority");
}

#[test]
fn validator() {
    roundtrip::<Table<Validator>>("validator");
}

#[test]
fn validator_vote() {
    roundtrip::<Table<ValidatorVote>>("validator_vote");
}

#[test]
fn block_summary() {
    roundtrip::<Table<BlockSummary>>("block_summary");
}

#[test]
fn block_post_validation() {
    roundtrip::<Table<ValidatorConfirmation>>("block_post_validation");
}

#[test]
fn transaction() {
    roundtrip::<Table<TransactionRecord>>("transaction");
}

#[test]
fn account_metadata() {
    roundtrip::<Table<AccountMetadata>>("account_metadata");
}

#[test]
fn unknown_field_is_refused() {
    let vote = r#"{"id":1,"validator":1,"account":1,"vote_created_block":1,"extra":0}"#;
    assert!(serde_json::from_str::<ValidatorVote>(vote).is_err());
    assert!(serde_json::from_str::<ValidatorVote>(&vote.replace(r#","extra":0"#, "")).is_ok());
    // The properties are a flattened protocol type, which alone would skip the key.
    let schedule = common::sections()["validator_schedule"].get();
    let extra = schedule.replace(r#""median_props":{"#, r#""median_props":{"extra":0,"#);
    assert_ne!(extra, schedule);
    assert!(serde_json::from_str::<One<ValidatorSchedule>>(&extra).is_err());
}
