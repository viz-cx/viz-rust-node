//! Prediction markets.

use crate::json::{ShareArray, StateString, U128};
use crate::table::row;
use serde::{Deserialize, Serialize};
use viz_protocol::{AccountName, ShareType, TimePointSec, json_int};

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

row!(PmOracle, PmLazyPool, PmLazyDeposit, PmCreatorBan);
