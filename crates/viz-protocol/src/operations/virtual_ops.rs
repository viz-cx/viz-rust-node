//! Operations the chain itself produces. They never appear in a transaction.

use crate::asset::Asset;
use crate::types::{AccountName, BlockId, TimePointSec, WireString, json_int};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthorReward {
    pub author: AccountName,
    pub permlink: WireString,
    pub token_payout: Asset,
    pub vesting_payout: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurationReward {
    pub curator: AccountName,
    pub reward: Asset,
    pub content_author: AccountName,
    pub content_permlink: WireString,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentReward {
    pub author: AccountName,
    pub permlink: WireString,
    pub payout: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FillVestingWithdraw {
    pub from_account: AccountName,
    pub to_account: AccountName,
    pub withdrawn: Asset,
    pub deposited: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShutdownValidator {
    pub owner: AccountName,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hardfork {
    pub hardfork_id: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentPayoutUpdate {
    pub author: AccountName,
    pub permlink: WireString,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentBenefactorReward {
    pub benefactor: AccountName,
    pub author: AccountName,
    pub permlink: WireString,
    pub reward: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReturnVestingDelegation {
    pub account: AccountName,
    pub vesting_shares: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitteeCancelRequest {
    pub request_id: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitteeApproveRequest {
    pub request_id: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitteePayoutRequest {
    pub request_id: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitteePayRequest {
    pub worker: AccountName,
    pub request_id: u32,
    pub tokens: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidatorReward {
    pub validator: AccountName,
    pub shares: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceiveAward {
    pub initiator: AccountName,
    pub receiver: AccountName,
    #[serde(with = "json_int")]
    pub custom_sequence: u64,
    pub memo: WireString,
    pub shares: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BenefactorAward {
    pub initiator: AccountName,
    pub benefactor: AccountName,
    pub receiver: AccountName,
    #[serde(with = "json_int")]
    pub custom_sequence: u64,
    pub memo: WireString,
    pub shares: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaidSubscriptionAction {
    pub subscriber: AccountName,
    pub account: AccountName,
    pub level: u16,
    pub amount: Asset,
    pub period: u16,
    pub summary_amount: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CancelPaidSubscription {
    pub subscriber: AccountName,
    pub account: AccountName,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountSale {
    pub account: AccountName,
    pub price: Asset,
    pub buyer: AccountName,
    pub seller: AccountName,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpireEscrowRatification {
    pub from: AccountName,
    pub to: AccountName,
    pub agent: AccountName,
    pub escrow_id: u32,
    pub token_amount: Asset,
    pub fee: Asset,
    pub ratification_deadline: TimePointSec,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bid {
    pub account: AccountName,
    pub bidder: AccountName,
    pub bid: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outbid {
    pub account: AccountName,
    pub bidder: AccountName,
    pub bid: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StakeholderReward {
    pub validator: AccountName,
    pub stakeholder: AccountName,
    pub shares: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmBatchSettle {
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub epoch: u32,
    pub settled_bets: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmCommitForfeit {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub commit_id: i64,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub penalty: Asset,
    pub refund: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmAutoPayout {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    #[serde(with = "json_int")]
    pub bet_id: i64,
    pub payout: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmDisputeFinalize {
    pub oracle: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub winning_outcome: i16,
    pub oracle_penalty: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmDisputeAutoClose {
    pub oracle: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub oracle_penalty: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmOracleMissedPenalty {
    pub oracle: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub slashed: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmLazyRecall {
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub recalled: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmLeverageLiquidate {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub position_id: i64,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub cancel_value: Asset,
    pub pool_received: Asset,
    pub bettor_received: Asset,
    pub reason: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmLeverageResolve {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub position_id: i64,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub won: bool,
    pub pool_received: Asset,
    pub bettor_received: Asset,
    pub outcome_index: i16,
    pub leverage: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmMarketAccepted {
    pub oracle: AccountName,
    pub creator: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub oracle_fee_percent: u16,
    pub oracle_fixed_fee: Asset,
    pub self_oracle: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmPayout {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    #[serde(with = "json_int")]
    pub bet_id: i64,
    pub side: i8,
    pub outcome_index: i16,
    pub amount: Asset,
    pub payout: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmBanExpired {
    pub account: AccountName,
    pub oracle: bool,
    pub creator: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmMarketExpired {
    pub oracle: AccountName,
    pub creator: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub refunded_liquidity: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmDisputeOpened {
    pub oracle: AccountName,
    pub disputer: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub proposed_outcome: i16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmEarlyExitClaimPaid {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub kind: u8,
    pub outcome_index: u8,
    pub claimed: Asset,
    pub paid: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PmLpPayout {
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub market_id: i64,
    pub principal: Asset,
    pub income: Asset,
    pub charge: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidatorEquivocation {
    pub validator: AccountName,
    pub round: u32,
    pub first_block_id: BlockId,
    pub second_block_id: BlockId,
}
