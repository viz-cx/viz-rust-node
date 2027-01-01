//! Prediction markets.

use crate::asset::Asset;
use crate::types::{AccountName, Extensions, Sha256, ShareType, TimePointSec, WireString, json_int};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmOracleRegister {
    pub owner: AccountName,
    pub insurance: Asset,
    pub fee_percent: u16,
    pub fixed_fee: Asset,
    pub rules_url: WireString,
    pub auto_accept_creator: AccountName,
    pub auto_accept_resolver: AccountName,
    pub auto_accept: bool,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmOracleUpdate {
    pub owner: AccountName,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insurance_delta: Option<Asset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_percent: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fixed_fee: Option<Asset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_url: Option<WireString>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_accept_creator: Option<AccountName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_accept_resolver: Option<AccountName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_accept: Option<bool>,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmCreateMarket {
    pub creator: AccountName,
    pub oracle: AccountName,
    pub market_type: u8,
    pub outcomes: Vec<WireString>,
    pub url: WireString,
    pub oracle_fee_percent: u16,
    pub oracle_fixed_fee: Asset,
    pub creator_fee_percent: u16,
    pub liquidity_fee_percent: u16,
    pub liquidity: Asset,
    pub lmsr_b: ShareType,
    pub betting_expiration: TimePointSec,
    pub result_expiration: TimePointSec,
    pub time_penalty_type: u8,
    pub time_penalty_value: u32,
    pub penalty_curve_type: u8,
    pub allow_early_resolution: bool,
    pub allow_cancellation: bool,
    pub allow_batch: bool,
    pub allow_instant_bet: bool,
    pub endogeneity_tier: u8,
    pub dispute_mode: u8,
    pub dispute_resolver: AccountName,
    pub dispute_penalty_percent: i16,
    pub metadata: WireString,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmOracleAcceptMarket {
    pub oracle: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub accept: bool,
    pub oracle_fee_percent: u16,
    pub oracle_fixed_fee: Asset,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmPlaceBet {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub side: i8,
    pub outcome_index: i16,
    pub amount: Asset,
    pub min_tokens: ShareType,
    pub mode: u8,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmCommitBet {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub commitment: Sha256,
    pub escrow_amount: Asset,
    pub no_reveal_fee_percent: u16,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmRevealBet {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub commit_id: i64,
    pub side: i8,
    pub outcome_index: i16,
    pub amount: Asset,
    pub salt: WireString,
    pub min_tokens: ShareType,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmCancelBet {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub bet_id: i64,
    pub min_return: ShareType,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmAddLiquidity {
    pub provider: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub amount: Asset,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmWithdrawLiquidity {
    pub provider: AccountName,
    #[serde(with = "json_int")]
    pub liquidity_id: i64,
    pub amount: Asset,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmResolveMarket {
    pub oracle: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub winning_outcome: i16,
    pub decision_url: WireString,
    pub decision_reason: WireString,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmNoContest {
    pub oracle: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub reason: WireString,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmDisputeCreate {
    pub disputer: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub proposed_outcome: i16,
    pub reason: WireString,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmDisputeVote {
    pub voter: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub vote_outcome: i16,
    pub vote_percent: i16,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmDisputeResolve {
    pub resolver: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub correct_outcome: i16,
    pub penalty_amount: Asset,
    pub ban_oracle: bool,
    pub ban_oracle_until: TimePointSec,
    pub ban_creator: bool,
    pub ban_creator_until: TimePointSec,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmTransferPosition {
    pub from: AccountName,
    #[serde(with = "json_int")]
    pub bet_id: i64,
    pub to: AccountName,
    pub amount: ShareType,
    pub memo: WireString,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmLazyDeposit {
    pub account: AccountName,
    pub amount: Asset,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmLazyWithdraw {
    pub account: AccountName,
    pub shares: ShareType,
    pub emergency: bool,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmLeverageOpen {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub outcome_index: i16,
    pub collateral: Asset,
    pub loan: Asset,
    pub min_tokens: ShareType,
    pub max_slippage_percent: u16,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmLeverageClose {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub position_id: i64,
    pub min_return: ShareType,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmLeverageConvert {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub position_id: i64,
    pub conversion_profit_cost: u16,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmDisputeOracleRespond {
    pub oracle: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub response: WireString,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmUnban {
    pub resolver: AccountName,
    pub target: AccountName,
    pub unban_oracle: bool,
    pub unban_creator: bool,
    pub extensions: Extensions,
}
