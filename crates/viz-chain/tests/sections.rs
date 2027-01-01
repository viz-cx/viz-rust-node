//! Every section of a real mainnet snapshot and its whole state, read and written back byte for byte.

mod common;

use common::{assert_same, file_text, roundtrip, small_state_text, state_text};
use serde::Deserialize;
use std::collections::BTreeMap;
use viz_chain::objects::*;
use viz_chain::{One, State, Table};
use viz_protocol::{BlockId, ShareType};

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

#[test]
fn whole_state_is_byte_exact_and_counts_match_the_header() {
    #[derive(Deserialize)]
    struct Header {
        object_counts: BTreeMap<String, u32>,
    }
    #[derive(Deserialize)]
    struct File {
        header: Header,
    }
    let state: State = serde_json::from_str(state_text()).unwrap();
    assert_same(&serde_json::to_string(&state).unwrap(), state_text());

    let counts: BTreeMap<String, u32> =
        state.object_counts().into_iter().map(|(name, count)| (name.to_string(), count)).collect();
    assert_eq!(counts.len(), 49);
    assert_eq!(counts, serde_json::from_str::<File>(file_text()).unwrap().header.object_counts);
}

#[test]
fn unknown_section_is_refused_but_pm_market_meta_is_ignored() {
    let text = small_state_text();
    let splice = |extra: &str| {
        let spliced =
            text.replacen(r#","fork_db_head_block""#, &format!(r#",{extra},"fork_db_head_block""#), 1);
        assert_ne!(spliced, text);
        serde_json::from_str::<State>(&spliced)
    };
    assert!(splice(r#""surprise":[]"#).is_err());
    let state = splice(r#""pm_market_meta":[{"id":0}]"#).unwrap();
    assert_same(&serde_json::to_string(&state).unwrap(), &text);
    // Nor may a key go missing inside the head block, whose types are lenient on their own.
    let extra = text.replacen(r#""fork_db_head_block":{"#, r#""fork_db_head_block":{"extra":0,"#, 1);
    assert!(serde_json::from_str::<State>(&extra).is_err());
}

#[test]
fn bootstrap_promotes_lib_and_heals_orphan_penalties() {
    let mut state: State = serde_json::from_str(&small_state_text()).unwrap();
    let punished = state.validator_penalty_expire.iter().next().unwrap().validator;
    let orphan = state
        .validator
        .iter()
        .map(|validator| validator.owner)
        .find(|owner| state.validator_penalty_expire.iter().all(|expire| expire.validator != *owner))
        .unwrap();
    for validator in state.validator.iter_mut().filter(|v| v.owner == orphan || v.owner == punished) {
        validator.penalty_percent = 100;
        validator.votes = ShareType(5);
        validator.counted_votes = ShareType(1);
    }
    state.apply_snapshot_bootstrap();

    let dgp = &state.dynamic_global_property.0;
    assert_eq!(dgp.last_irreversible_block_num, 90_039_600);
    assert_eq!(dgp.last_irreversible_block_id, BlockId::default());
    assert_eq!((dgp.last_irreversible_block_ref_num, dgp.last_irreversible_block_ref_prefix), (0, 0));
    let find = |owner| state.validator.iter().find(|v| v.owner == owner).unwrap();
    assert_eq!((find(orphan).penalty_percent, find(orphan).counted_votes.0), (0, 5));
    assert_eq!((find(punished).penalty_percent, find(punished).counted_votes.0), (100, 1));
}
