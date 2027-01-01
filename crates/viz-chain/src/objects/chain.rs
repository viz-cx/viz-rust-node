//! Block summaries, recent transactions and confirmations, vesting routes, escrow, expiring awards.

use super::MAX_VALIDATORS;
use crate::json::{ByteArray, HexBytes, NameArray};
use crate::table::row;
use serde::{Deserialize, Serialize};
use viz_protocol::{BlockId, TimePointSec, TransactionId, json_int};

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

row!(BlockSummary, ValidatorConfirmation, TransactionRecord);
