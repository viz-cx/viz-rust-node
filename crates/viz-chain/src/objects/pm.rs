//! Prediction markets.

use crate::json::{ShareArray, StateString, U128};
use crate::table::row;
use serde::{Deserialize, Serialize};
use viz_protocol::{AccountName, Sha256, ShareType, TimePointSec, json_int};

/// C++ `pm_oracle_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmOracle {
    #[serde(with = "json_int")]
    pub id: i64,
    pub owner: AccountName,
    pub insurance: ShareType,
    pub fee_percent: u16,
    pub fixed_fee: ShareType,
    pub rules_url: StateString,
    pub active_since: TimePointSec,
    pub last_active_time: TimePointSec,
    pub banned_until: TimePointSec,
    pub markets_accepted: u32,
    pub markets_resolved: u32,
    pub no_contest_count: u32,
    pub missed_count: u32,
    pub disputes_received: u32,
    pub disputes_lost: u32,
    pub disputes_won: u32,
    pub disputes_auto_closed: u32,
    pub dispute_responses_missed: u32,
    pub total_volume_resolved: ShareType,
    pub total_insurance_slashed: ShareType,
    pub avg_resolution_time: u32,
    pub penalty_stamps: u32,
    pub bans_received: u32,
    pub last_penalty_stamp_time: TimePointSec,
    pub auto_accept_creator: AccountName,
    pub auto_accept_resolver: AccountName,
    pub auto_accept: bool,
    pub banned_by: AccountName,
    pub active_markets: u32,
    pub markets_in_dispute_window: u32,
    pub disputes_awaiting_response: u32,
    pub disputes_awaiting_decision: u32,
    pub resolved_late_count: u32,
    pub resolution_time_hist: ShareArray<8>,
    pub no_contest_slashed_total: ShareType,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (pm_objects.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `pm_market_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmMarket {
    #[serde(with = "json_int")]
    pub id: i64,
    pub creator: AccountName,
    pub oracle: AccountName,
    pub market_type: u8,
    pub outcome_count: u8,
    pub url: StateString,
    pub status: i8,
    pub payout_status: u8,
    pub created_time: TimePointSec,
    pub accept_deadline: TimePointSec,
    pub betting_expiration: TimePointSec,
    pub result_expiration: TimePointSec,
    pub finalized_time: TimePointSec,
    pub resolved_outcome: i16,
    pub reserve_a: ShareType,
    pub reserve_b: ShareType,
    pub k: U128,
    pub a_bets_sum: ShareType,
    pub b_bets_sum: ShareType,
    pub lmsr_b: ShareType,
    pub lmsr_subsidy: ShareType,
    pub bets_sum: ShareType,
    pub liquidity_sum: ShareType,
    pub oracle_fee_percent: u16,
    pub creator_fee_percent: u16,
    pub liquidity_fee_percent: u16,
    pub oracle_fixed_fee: ShareType,
    pub liquidity_fee_earned: ShareType,
    pub forfeit_pool: ShareType,
    pub time_penalty_type: u8,
    pub time_penalty_value: u32,
    pub penalty_curve_type: u8,
    pub allow_early_resolution: bool,
    pub allow_cancellation: bool,
    pub allow_batch: bool,
    pub allow_instant_bet: bool,
    pub endogeneity_tier: u8,
    pub current_epoch: u32,
    pub dispute_mode: u8,
    pub dispute_resolver: AccountName,
    pub dispute_penalty_percent: i16,
    pub decision_url: StateString,
    pub decision_reason: StateString,
    pub deferred_claim_count: u32,
    pub open_commits: u32,
    pub no_contest_fee: ShareType,
    pub no_contest_fee_frozen: bool,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (pm_objects.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `pm_outcome_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmOutcome {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub market: i64,
    pub outcome_index: u8,
    pub label: StateString,
    pub q: ShareType,
    pub bets_sum: ShareType,
    pub weight_sum: ShareType,
    pub bets_count: u32,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (pm_objects.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `pm_bet_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmBet {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub market: i64,
    pub account: AccountName,
    pub side: i8,
    pub outcome_index: i16,
    pub amount: ShareType,
    pub weight: ShareType,
    #[serde(with = "json_int")]
    pub price: u64,
    pub time_penalty: u32,
    pub mode: u8,
    pub epoch: u32,
    pub status: u8,
    pub min_tokens: ShareType,
    pub resolved_amount: ShareType,
    pub created_time: TimePointSec,
    pub entry_liquidity: ShareType,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (pm_objects.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `pm_liquidity_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmLiquidity {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub market: i64,
    pub provider: AccountName,
    pub amount: ShareType,
    pub weight_a: ShareType,
    pub weight_b: ShareType,
    pub b_share: ShareType,
    pub sec_to_expiration: u32,
    pub deposit_time: TimePointSec,
    pub earned_fee: ShareType,
    pub status: u8,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (pm_objects.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `pm_commit_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmCommit {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub market: i64,
    pub account: AccountName,
    pub commitment: Sha256,
    pub escrow_amount: ShareType,
    pub no_reveal_fee_percent: u16,
    pub commit_time: TimePointSec,
    pub reveal_deadline: TimePointSec,
    pub status: u8,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (pm_objects.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `pm_dispute_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmDispute {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub market: i64,
    pub disputer: AccountName,
    pub dispute_fee: ShareType,
    pub reason: StateString,
    pub filed_time: TimePointSec,
    pub oracle_response_deadline: TimePointSec,
    pub dispute_mode: u8,
    pub voting_end_time: TimePointSec,
    pub auto_close_time: TimePointSec,
    pub proposed_outcome: i16,
    pub status: u8,
    pub oracle_response: StateString,
    pub oracle_response_time: TimePointSec,
    pub ballots: u32,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (pm_objects.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `pm_dispute_vote_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmDisputeVote {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub market: i64,
    pub voter: AccountName,
    pub vote_outcome: i16,
    pub vote_percent: i16,
    pub time: TimePointSec,
}

/// C++ `pm_lazy_pool_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmLazyPool {
    #[serde(with = "json_int")]
    pub id: i64,
    pub total_shares: ShareType,
    pub free_balance: ShareType,
    pub allocated_balance: ShareType,
    pub earned_balance: ShareType,
    pub reward_per_share: U128,
    pub leverage_fund_used: ShareType,
    pub pending_withdrawals: ShareType,
}

/// C++ `pm_lazy_deposit_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmLazyDeposit {
    #[serde(with = "json_int")]
    pub id: i64,
    pub account: AccountName,
    pub shares: ShareType,
    pub principal: ShareType,
    pub reward_snapshot: U128,
    pub pending_rewards: ShareType,
    pub unlock_time: TimePointSec,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (pm_objects.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `pm_lazy_allocation_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmLazyAllocation {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub market: i64,
    pub amount: ShareType,
    pub original_amount: ShareType,
    pub recalled_amount: ShareType,
    pub returned_amount: ShareType,
    pub bets_sum_at_check: ShareType,
    pub check_step: u32,
    pub last_check_time: TimePointSec,
    pub status: u8,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (pm_objects.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `pm_leverage_position_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmLeveragePosition {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub market: i64,
    pub account: AccountName,
    pub outcome_index: i16,
    pub collateral: ShareType,
    pub loan: ShareType,
    pub total_bet: ShareType,
    pub tokens: ShareType,
    #[serde(with = "json_int")]
    pub bet: i64,
    pub pool_profit: ShareType,
    pub liquidation_threshold: ShareType,
    pub status: u8,
    pub liquidated_at: TimePointSec,
    #[serde(with = "json_int")]
    pub liquidated_by_bet: i64,
    pub cancel_value_at_liquidation: ShareType,
    pub pool_received: ShareType,
    pub bettor_received: ShareType,
    pub created_time: TimePointSec,
    pub last_update: TimePointSec,
    pub funding_paid: ShareType,
    pub funding_due_time: TimePointSec,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (pm_objects.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `pm_lazy_withdraw_request_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmLazyWithdrawRequest {
    #[serde(with = "json_int")]
    pub id: i64,
    pub account: AccountName,
    pub amount: ShareType,
    pub created: TimePointSec,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (pm_objects.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `pm_deferred_claim_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmDeferredClaim {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub market: i64,
    pub account: AccountName,
    pub kind: u8,
    pub outcome_index: u8,
    pub claim_amount: ShareType,
    pub exit_time: TimePointSec,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (pm_objects.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `pm_settlement_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmSettlement {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub market: i64,
    pub phase: u8,
    #[serde(with = "json_int")]
    pub cursor: i64,
    pub stake_total: ShareType,
    pub weight_total: U128,
    pub winners_pool: ShareType,
    pub uncovered: ShareType,
    pub distributed: ShareType,
    pub lp_bonus: ShareType,
    pub paid_claims: ShareType,
    #[serde(with = "json_int")]
    pub rows_total: i64,
    #[serde(with = "json_int")]
    pub rows_done: i64,
    pub escrow: ShareType,
}

/// C++ `pm_creator_ban_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PmCreatorBan {
    #[serde(with = "json_int")]
    pub id: i64,
    pub creator: AccountName,
    pub banned_until: TimePointSec,
    pub ban_count: u32,
    pub banned_by: AccountName,
}

row!(
    PmOracle,
    PmMarket,
    PmOutcome,
    PmBet,
    PmLiquidity,
    PmCommit,
    PmDispute,
    PmDisputeVote,
    PmLazyPool,
    PmLazyDeposit,
    PmLazyAllocation,
    PmLeveragePosition,
    PmLazyWithdrawRequest,
    PmDeferredClaim,
    PmSettlement,
    PmCreatorBan
);
