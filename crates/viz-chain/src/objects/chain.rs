//! Block summaries, recent transactions and confirmations, vesting routes, escrow, expiring awards.

use super::MAX_VALIDATORS;
use crate::json::{ByteArray, HexBytes, NameArray};
use crate::table::row;
use serde::{Deserialize, Serialize};
use viz_protocol::{AccountName, Asset, BlockId, ShareType, TimePointSec, TransactionId, json_int};

/// C++ `block_summary_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockSummary {
    #[serde(with = "json_int")]
    pub id: i64,
    pub block_id: BlockId,
}

/// C++ `validator_confirmation_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidatorConfirmation {
    #[serde(with = "json_int")]
    pub id: i64,
    pub block_num: u32,
    pub block_id: BlockId,
    pub current_shuffled_validators: NameArray<MAX_VALIDATORS>,
    pub current_shuffled_validators_validations: ByteArray<MAX_VALIDATORS>,
}

/// C++ `transaction_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransactionRecord {
    #[serde(with = "json_int")]
    pub id: i64,
    pub packed_trx: HexBytes,
    pub trx_id: TransactionId,
    pub expiration: TimePointSec,
}

/// C++ `withdraw_vesting_route_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WithdrawVestingRoute {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub from_account: i64,
    #[serde(with = "json_int")]
    pub to_account: i64,
    pub percent: u16,
    pub auto_vest: bool,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (chain_objects.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `escrow_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Escrow {
    #[serde(with = "json_int")]
    pub id: i64,
    pub escrow_id: u32,
    pub from: AccountName,
    pub to: AccountName,
    pub agent: AccountName,
    pub ratification_deadline: TimePointSec,
    pub escrow_expiration: TimePointSec,
    pub token_balance: Asset,
    pub pending_fee: Asset,
    pub to_approved: bool,
    pub agent_approved: bool,
    pub disputed: bool,
}

/// C++ `award_shares_expire_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AwardSharesExpire {
    #[serde(with = "json_int")]
    pub id: i64,
    pub expires: TimePointSec,
    pub rshares: ShareType,
}

row!(BlockSummary, ValidatorConfirmation, TransactionRecord, WithdrawVestingRoute, Escrow, AwardSharesExpire);
