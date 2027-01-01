//! Objects no mainnet snapshot has. The samples are made by hand: keys in `FC_REFLECT` order and
//! values shaped as fc prints each C++ type. This is weaker than `sections.rs`, where C++ made the text.

use serde::Serialize;
use serde::de::DeserializeOwned;
use viz_chain::objects::*;

fn same<T: Serialize + DeserializeOwned>(sample: &str) {
    let value: T = serde_json::from_str(sample).unwrap();
    assert_eq!(serde_json::to_string(&value).unwrap(), sample);
}

#[test]
fn content() {
    same::<Content>(
        r#"{"id":7,"parent_author":"name-1","parent_permlink":"Ж \"parent_permlink\"\n","author":"name-3","permlink":"Ж \"permlink\"\n","last_update":"2027-01-02T03:04:05","created":"2027-01-02T03:04:06","active":"2027-01-02T03:04:07","last_payout":"2027-01-02T03:04:08","depth":60009,"children":4000000010,"children_rshares":"1267650600228229401496703205387","net_rshares":"4294967308","abs_rshares":-5000000013,"vote_rshares":4294967014,"cashout_time":"2027-01-02T03:04:15","total_vote_weight":"18446744073709551016","curation_percent":-317,"consensus_curation_percent":-318,"payout_value":"19.500 VIZ","shares_payout_value":"20.000000 SHARES","curator_payout_value":"21.000000 SHARES","beneficiary_payout_value":"22.000000 SHARES","author_rewards":4294967023,"net_votes":-70024,"root_content":32,"beneficiaries":[{"account":"alice","weight":10000}]}"#,
    );
}

#[test]
fn content_vote() {
    same::<ContentVote>(
        r#"{"id":7,"voter":8,"content":9,"weight":"18446744073709551003","rshares":"5000000004","vote_percent":-305,"last_update":"2027-01-02T03:04:06","num_changes":-2}"#,
    );
}

#[test]
fn fix_vesting_delegation() {
    same::<FixVestingDelegation>(
        r#"{"id":7,"delegator":"name-1","delegatee":"name-2","vesting_shares":"3.000000 SHARES"}"#,
    );
}

#[test]
fn escrow() {
    same::<Escrow>(
        r#"{"id":7,"escrow_id":4000000001,"from":"name-2","to":"name-3","agent":"name-4","ratification_deadline":"2027-01-02T03:04:05","escrow_expiration":"2027-01-02T03:04:06","token_balance":"7.500 VIZ","pending_fee":"8.500 VIZ","to_approved":true,"agent_approved":true,"disputed":true}"#,
    );
}

#[test]
fn proposal() {
    same::<Proposal>(
        r#"{"id":5,"author":"alice","title":"t","memo":"Ж","expiration_time":"2027-01-02T03:04:05","review_period_time":"2027-01-01T03:04:05","proposed_operations":"0102ff","required_active_approvals":["b","a1","aa"],"available_active_approvals":["b"],"required_master_approvals":["carol"],"available_master_approvals":["dave"],"required_regular_approvals":["erin"],"available_regular_approvals":["frank"],"available_key_approvals":["VIZ7BhgpBWYd9ULvJYm6Lcid6cTtKvf4PiwtfaJ7R3UQ22c8VnhvW"]}"#,
    );
    same::<Proposal>(
        r#"{"id":5,"author":"alice","title":"t","memo":"Ж","expiration_time":"2027-01-02T03:04:05","review_period_time":null,"proposed_operations":"0102ff","required_active_approvals":["b","a1","aa"],"available_active_approvals":["b"],"required_master_approvals":["carol"],"available_master_approvals":["dave"],"required_regular_approvals":["erin"],"available_regular_approvals":["frank"],"available_key_approvals":["VIZ7BhgpBWYd9ULvJYm6Lcid6cTtKvf4PiwtfaJ7R3UQ22c8VnhvW"]}"#,
    );
}

#[test]
fn required_approval() {
    same::<RequiredApproval>(r#"{"id":7,"account":"name-1","proposal":9}"#);
}

#[test]
fn content_type() {
    same::<ContentType>(
        r#"{"id":7,"content":8,"title":"Ж \"title\"\n","body":"Ж \"body\"\n","json_metadata":"Ж \"json_metadata\"\n"}"#,
    );
}

#[test]
fn account_recovery_request() {
    same::<AccountRecoveryRequest>(
        r#"{"id":7,"account_to_recover":"name-1","new_master_authority":{"weight_threshold":2,"account_auths":[["alice",1]],"key_auths":[["VIZ7BhgpBWYd9ULvJYm6Lcid6cTtKvf4PiwtfaJ7R3UQ22c8VnhvW",1]]},"expires":"2027-01-02T03:04:03"}"#,
    );
}

#[test]
fn pm_market() {
    same::<PmMarket>(
        r#"{"id":7,"creator":"name-1","oracle":"name-2","market_type":203,"outcome_count":204,"url":"Ж \"url\"\n","status":-2,"payout_status":207,"created_time":"2027-01-02T03:04:08","accept_deadline":"2027-01-02T03:04:09","betting_expiration":"2027-01-02T03:04:10","result_expiration":"2027-01-02T03:04:11","finalized_time":"2027-01-02T03:04:12","resolved_outcome":-313,"reserve_a":4294967014,"reserve_b":"4294967311","k":"1267650600228229401496703205392","a_bets_sum":4294967017,"b_bets_sum":"4294967314","lmsr_b":-5000000019,"lmsr_subsidy":4294967020,"bets_sum":"4294967317","liquidity_sum":-5000000022,"oracle_fee_percent":60023,"creator_fee_percent":60024,"liquidity_fee_percent":60025,"oracle_fixed_fee":4294967026,"liquidity_fee_earned":"4294967323","forfeit_pool":-5000000028,"time_penalty_type":229,"time_penalty_value":4000000030,"penalty_curve_type":231,"allow_early_resolution":true,"allow_cancellation":true,"allow_batch":true,"allow_instant_bet":true,"endogeneity_tier":236,"current_epoch":4000000037,"dispute_mode":238,"dispute_resolver":"name-39","dispute_penalty_percent":-340,"decision_url":"Ж \"decision_url\"\n","decision_reason":"Ж \"decision_reason\"\n","deferred_claim_count":4000000043,"open_commits":4000000044,"no_contest_fee":"4294967341","no_contest_fee_frozen":true}"#,
    );
}

#[test]
fn pm_outcome() {
    same::<PmOutcome>(
        r#"{"id":7,"market":8,"outcome_index":202,"label":"Ж \"label\"\n","q":-5000000004,"bets_sum":4294967005,"weight_sum":"4294967302","bets_count":4000000007}"#,
    );
}

#[test]
fn pm_bet() {
    same::<PmBet>(
        r#"{"id":7,"market":8,"account":"name-2","side":-2,"outcome_index":-304,"amount":4294967005,"weight":"4294967302","price":"18446744073709551007","time_penalty":4000000008,"mode":209,"epoch":4000000010,"status":211,"min_tokens":"4294967308","resolved_amount":-5000000013,"created_time":"2027-01-02T03:04:14","entry_liquidity":"4294967311"}"#,
    );
}

#[test]
fn pm_liquidity() {
    same::<PmLiquidity>(
        r#"{"id":7,"market":8,"provider":"name-2","amount":"4294967299","weight_a":-5000000004,"weight_b":4294967005,"b_share":"4294967302","sec_to_expiration":4000000007,"deposit_time":"2027-01-02T03:04:08","earned_fee":"4294967305","status":210}"#,
    );
}

#[test]
fn pm_commit() {
    same::<PmCommit>(
        r#"{"id":7,"market":8,"account":"name-2","commitment":"abababababababababababababababababababababababababababababababab","escrow_amount":-5000000004,"no_reveal_fee_percent":60005,"commit_time":"2027-01-02T03:04:06","reveal_deadline":"2027-01-02T03:04:07","status":208}"#,
    );
}

#[test]
fn pm_dispute() {
    same::<PmDispute>(
        r#"{"id":7,"market":8,"disputer":"name-2","dispute_fee":"4294967299","reason":"Ж \"reason\"\n","filed_time":"2027-01-02T03:04:05","oracle_response_deadline":"2027-01-02T03:04:06","dispute_mode":207,"voting_end_time":"2027-01-02T03:04:08","auto_close_time":"2027-01-02T03:04:09","proposed_outcome":-310,"status":211,"oracle_response":"Ж \"oracle_response\"\n","oracle_response_time":"2027-01-02T03:04:13","ballots":4000000014}"#,
    );
}

#[test]
fn pm_dispute_vote() {
    same::<PmDisputeVote>(
        r#"{"id":7,"market":8,"voter":"name-2","vote_outcome":-303,"vote_percent":-304,"time":"2027-01-02T03:04:05"}"#,
    );
}

#[test]
fn pm_lazy_allocation() {
    same::<PmLazyAllocation>(
        r#"{"id":7,"market":8,"amount":4294967002,"original_amount":"4294967299","recalled_amount":-5000000004,"returned_amount":4294967005,"bets_sum_at_check":"4294967302","check_step":4000000007,"last_check_time":"2027-01-02T03:04:08","status":209}"#,
    );
}

#[test]
fn pm_leverage_position() {
    same::<PmLeveragePosition>(
        r#"{"id":7,"market":8,"account":"name-2","outcome_index":-303,"collateral":-5000000004,"loan":4294967005,"total_bet":"4294967302","tokens":-5000000007,"bet":15,"pool_profit":"4294967305","liquidation_threshold":-5000000010,"status":211,"liquidated_at":"2027-01-02T03:04:12","liquidated_by_bet":-1,"cancel_value_at_liquidation":4294967014,"pool_received":"4294967311","bettor_received":-5000000016,"created_time":"2027-01-02T03:04:17","last_update":"2027-01-02T03:04:18","funding_paid":-5000000019,"funding_due_time":"2027-01-02T03:04:20"}"#,
    );
}

#[test]
fn pm_lazy_withdraw_request() {
    same::<PmLazyWithdrawRequest>(
        r#"{"id":7,"account":"name-1","amount":4294967002,"created":"2027-01-02T03:04:03"}"#,
    );
}

#[test]
fn pm_deferred_claim() {
    same::<PmDeferredClaim>(
        r#"{"id":7,"market":8,"account":"name-2","kind":203,"outcome_index":204,"claim_amount":4294967005,"exit_time":"2027-01-02T03:04:06"}"#,
    );
}

#[test]
fn pm_settlement() {
    same::<PmSettlement>(
        r#"{"id":7,"market":8,"phase":202,"cursor":-5000000003,"stake_total":-5000000004,"weight_total":"1267650600228229401496703205381","winners_pool":"4294967302","uncovered":-5000000007,"distributed":4294967008,"lp_bonus":"4294967305","paid_claims":-5000000010,"rows_total":-5000000011,"rows_done":"5000000012","escrow":-5000000013}"#,
    );
}

#[test]
fn proposal_needs_every_key() {
    let sample = r#"{"id":5,"author":"a","title":"","memo":"","expiration_time":"2027-01-02T03:04:05","proposed_operations":"","required_active_approvals":[],"available_active_approvals":[],"required_master_approvals":[],"available_master_approvals":[],"required_regular_approvals":[],"available_regular_approvals":[],"available_key_approvals":[]}"#;
    let error = serde_json::from_str::<Proposal>(sample).unwrap_err().to_string();
    assert!(error.contains("missing field `review_period_time`"), "{error}");
}
