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
fn vesting_delegation() {
    roundtrip::<Table<VestingDelegation>>("vesting_delegation");
}

#[test]
fn vesting_delegation_expiration() {
    roundtrip::<Table<VestingDelegationExpiration>>("vesting_delegation_expiration");
}

#[test]
fn withdraw_vesting_route() {
    roundtrip::<Table<WithdrawVestingRoute>>("withdraw_vesting_route");
}

#[test]
fn committee_request() {
    roundtrip::<Table<CommitteeRequest>>("committee_request");
}

#[test]
fn committee_vote() {
    roundtrip::<Table<CommitteeVote>>("committee_vote");
}

#[test]
fn invite() {
    roundtrip::<Table<Invite>>("invite");
}

#[test]
fn award_shares_expire() {
    roundtrip::<Table<AwardSharesExpire>>("award_shares_expire");
}

#[test]
fn paid_subscription() {
    roundtrip::<Table<PaidSubscription>>("paid_subscription");
}

#[test]
fn paid_subscribe() {
    roundtrip::<Table<PaidSubscribe>>("paid_subscribe");
}

#[test]
fn validator_penalty_expire() {
    roundtrip::<Table<ValidatorPenaltyExpire>>("validator_penalty_expire");
}

#[test]
fn account_metadata() {
    roundtrip::<Table<AccountMetadata>>("account_metadata");
}

#[test]
fn master_authority_history() {
    roundtrip::<Table<MasterAuthorityHistory>>("master_authority_history");
}

#[test]
fn change_recovery_account_request() {
    roundtrip::<Table<ChangeRecoveryAccountRequest>>("change_recovery_account_request");
}

#[test]
fn pm_oracle() {
    roundtrip::<Table<PmOracle>>("pm_oracle");
}

#[test]
fn agent_permission() {
    roundtrip::<Table<AgentPermission>>("agent_permission");
}

#[test]
fn key_history() {
    roundtrip::<Table<KeyHistory>>("key_history");
}

#[test]
fn pm_lazy_pool() {
    roundtrip::<Table<PmLazyPool>>("pm_lazy_pool");
}

#[test]
fn pm_lazy_deposit() {
    roundtrip::<Table<PmLazyDeposit>>("pm_lazy_deposit");
}

#[test]
fn pm_creator_ban() {
    roundtrip::<Table<PmCreatorBan>>("pm_creator_ban");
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
