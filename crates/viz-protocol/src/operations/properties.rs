//! Chain properties validators vote on. Each hardfork's version adds fields to the one before.

use crate::asset::Asset;
use crate::derived::Extended;
use crate::variant::static_variant;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChainPropertiesInit {
    pub account_creation_fee: Asset,
    pub maximum_block_size: u32,
    pub create_account_delegation_ratio: u32,
    pub create_account_delegation_time: u32,
    pub min_delegation: Asset,
    pub min_curation_percent: i16,
    pub max_curation_percent: i16,
    pub bandwidth_reserve_percent: i16,
    pub bandwidth_reserve_below: Asset,
    pub flag_energy_additional_cost: i16,
    pub vote_accounting_min_rshares: u32,
    pub committee_request_approve_min_percent: i16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hf4Properties {
    pub inflation_validator_percent: i16,
    pub inflation_ratio_committee_vs_reward_fund: i16,
    pub inflation_recalc_period: u32,
}

pub type ChainPropertiesHf4 = Extended<ChainPropertiesInit, Hf4Properties>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hf6Properties {
    pub data_operations_cost_additional_bandwidth: u32,
    pub validator_miss_penalty_percent: i16,
    pub validator_miss_penalty_duration: u32,
}

pub type ChainPropertiesHf6 = Extended<ChainPropertiesHf4, Hf6Properties>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hf9Properties {
    pub create_invite_min_balance: Asset,
    pub committee_create_request_fee: Asset,
    pub create_paid_subscription_fee: Asset,
    pub account_on_sale_fee: Asset,
    pub subaccount_on_sale_fee: Asset,
    pub validator_declaration_fee: Asset,
    pub withdraw_intervals: u16,
}

pub type ChainPropertiesHf9 = Extended<ChainPropertiesHf6, Hf9Properties>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hf13Properties {
    pub distribution_epoch_length: u32,
}

pub type ChainPropertiesHf13 = Extended<ChainPropertiesHf9, Hf13Properties>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmProperties {
    pub pm_oracle_registration_fee: Asset,
    pub pm_min_oracle_insurance: Asset,
    pub pm_market_creation_fee: Asset,
    pub pm_min_liquidity: Asset,
    pub pm_max_outcomes: u8,
    pub pm_max_market_duration: u32,
    pub pm_max_oracle_fee_percent: u16,
    pub pm_oracle_accept_window_sec: u32,
    pub pm_listing_min_coverage_percent: u16,
    pub pm_betting_min_coverage_percent: u16,
    pub pm_default_time_penalty_percent: u16,
    pub pm_max_time_penalty: u32,
    pub pm_dispute_fee: Asset,
    pub pm_dispute_grace_sec: u32,
    pub pm_oracle_dispute_response_sec: u32,
    pub pm_dispute_auto_close_sec: u32,
    pub pm_dispute_vote_period_sec: u32,
    pub pm_dispute_approve_min_percent: u16,
    pub pm_oracle_penalty_percent: u16,
    pub pm_no_contest_penalty_percent: u16,
    pub pm_dispute_reward_multiplier: u32,
    pub pm_batch_epoch_blocks: u32,
    pub pm_reveal_window_blocks: u32,
    pub pm_commit_no_reveal_penalty_percent: u16,
    pub pm_min_batch_bet: Asset,
    pub pm_commit_reveal_enabled: bool,
    pub pm_processing_cap_per_block: u32,
    pub pm_lazy_pool_enabled: bool,
    pub pm_lazy_alloc_percent: u16,
    pub pm_lazy_max_total_alloc_percent: u16,
    pub pm_lazy_lock_sec: u32,
    pub pm_lazy_recall_step_percent: u16,
    pub pm_lazy_emergency_penalty_percent: u16,
    pub pm_lazy_min_liquidity_fee_percent: u16,
    pub pm_leverage_enabled: bool,
    pub pm_leverage_fund_percent: u16,
    pub pm_leverage_max_per_position_bp: u16,
    pub pm_leverage_pool_profit_percent: u16,
    pub pm_leverage_safety_margin_percent: u16,
    pub pm_leverage_max_slippage_percent: u16,
    pub pm_leverage_min_market_liquidity: Asset,
    pub pm_leverage_max_position_ratio_percent: u16,
    pub pm_leverage_expiration_buffer_sec: u32,
    pub pm_leverage_m_factor_percent: u16,
    pub pm_leverage_funding_rate_ppm_per_day: u32,
    pub pm_conversion_profit_cost_percent: u16,
    pub pm_closed_market_retention_sec: u32,
    pub pm_early_exit_reward_cap_percent: u16,
    pub pm_min_bet: Asset,
    pub pm_settle_rows_per_block: u32,
    pub committee_votes_per_request: u32,
    pub committee_vote_min_vesting: Asset,
    pub pm_dispute_votes_per_market: u32,
    pub pm_dispute_vote_min_vesting: Asset,
}

pub type ChainPropertiesPm = Extended<ChainPropertiesHf13, PmProperties>;

static_variant! {
    VersionedChainProperties {
        Init(ChainPropertiesInit),
        Hf4(ChainPropertiesHf4),
        Hf6(ChainPropertiesHf6),
        Hf9(ChainPropertiesHf9),
        Hf13(ChainPropertiesHf13),
        Pm(Box<ChainPropertiesPm>),
    }
}
