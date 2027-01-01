//! Properties of the whole chain.

use crate::json::U128;
use crate::table::row;
use serde::{Deserialize, Serialize};
use viz_protocol::{AccountName, Asset, BlockId, TimePointSec, Version, json_int};

/// C++ `dynamic_global_property_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DynamicGlobalProperty {
    #[serde(with = "json_int")]
    pub id: i64,
    pub head_block_number: u32,
    pub head_block_id: BlockId,
    pub genesis_time: TimePointSec,
    pub time: TimePointSec,
    pub current_validator: AccountName,
    pub committee_fund: Asset,
    pub committee_requests: u32,
    pub current_supply: Asset,
    pub total_vesting_fund: Asset,
    pub total_vesting_shares: Asset,
    pub total_reward_fund: Asset,
    pub total_reward_shares: U128,
    pub average_block_size: u32,
    pub maximum_block_size: u32,
    #[serde(with = "json_int")]
    pub current_aslot: u64,
    pub recent_slots_filled: U128,
    pub participation_count: u8,
    pub last_irreversible_block_num: u32,
    pub last_irreversible_block_id: BlockId,
    pub last_irreversible_block_ref_num: u16,
    pub last_irreversible_block_ref_prefix: u32,
    #[serde(with = "json_int")]
    pub max_virtual_bandwidth: u64,
    #[serde(with = "json_int")]
    pub current_reserve_ratio: u64,
    pub vote_regeneration_per_day: u32,
    pub bandwidth_reserve_candidates: u32,
    pub inflation_calc_block_num: u32,
    pub inflation_validator_percent: i16,
    pub inflation_ratio: i16,
    pub emergency_consensus_active: bool,
    pub emergency_consensus_start_block: u32,
    pub pm_frozen_counters_seeded: bool,
    pub pm_frozen_counters_reseeded_v1: bool,
    pub pm_active_markets_seeded: bool,
    pub pm_oracle_gauges_seeded: bool,
    #[serde(with = "json_int")]
    pub pm_batch_settle_cursor: u64,
    #[serde(with = "json_int")]
    pub pm_batch_settle_bet_cursor: u64,
    pub round_anchor_time: TimePointSec,
    pub round_anchor_round: u32,
    pub emergency_schedule_size_on_entry: u32,
}

/// C++ `hardfork_property_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HardforkProperty {
    #[serde(with = "json_int")]
    pub id: i64,
    pub processed_hardforks: Vec<TimePointSec>,
    pub last_hardfork: u32,
    pub current_hardfork_version: Version,
    pub next_hardfork: Version,
    pub next_hardfork_time: TimePointSec,
}

row!(DynamicGlobalProperty, HardforkProperty);
