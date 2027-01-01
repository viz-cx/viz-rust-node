//! Validators, votes for them, their schedule and penalties.

use super::MAX_VALIDATORS;
use crate::json::{NameArray, StateString, U128, exact};
use crate::table::row;
use serde::{Deserialize, Serialize};
use viz_protocol::operations::properties::ChainPropertiesPm;
use viz_protocol::{AccountName, PublicKey, Sha256, ShareType, TimePointSec, Version, json_int};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ValidatorScheduleType {
    Top,
    Support,
    None,
}

/// C++ `validator_schedule_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidatorSchedule {
    #[serde(with = "json_int")]
    pub id: i64,
    pub current_virtual_time: U128,
    pub next_shuffle_block_num: u32,
    pub current_shuffled_validators: NameArray<MAX_VALIDATORS>,
    pub num_scheduled_validators: u8,
    #[serde(deserialize_with = "exact")]
    pub median_props: ChainPropertiesPm,
    pub majority_version: Version,
}

/// C++ `validator_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Validator {
    #[serde(with = "json_int")]
    pub id: i64,
    pub owner: AccountName,
    pub created: TimePointSec,
    pub url: StateString,
    pub votes: ShareType,
    pub penalty_percent: u32,
    pub counted_votes: ShareType,
    pub schedule: ValidatorScheduleType,
    pub virtual_last_update: U128,
    pub virtual_position: U128,
    pub virtual_scheduled_time: U128,
    pub total_missed: u32,
    #[serde(with = "json_int")]
    pub last_aslot: u64,
    #[serde(with = "json_int")]
    pub last_confirmed_block_num: u64,
    #[serde(with = "json_int")]
    pub current_run: u64,
    #[serde(with = "json_int")]
    pub last_supported_block_num: u64,
    pub signing_key: PublicKey,
    #[serde(deserialize_with = "exact")]
    pub props: ChainPropertiesPm,
    pub last_work: Sha256,
    pub running_version: Version,
    pub hardfork_version_vote: Version,
    pub hardfork_time_vote: TimePointSec,
    pub sharing_rate: u16,
    pub pending_stakeholder_reward: ShareType,
    pub last_equivocation_round: u32,
}

/// C++ `validator_vote_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidatorVote {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub validator: i64,
    #[serde(with = "json_int")]
    pub account: i64,
    pub vote_created_block: u32,
}

/// C++ `validator_penalty_expire_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidatorPenaltyExpire {
    #[serde(with = "json_int")]
    pub id: i64,
    pub validator: AccountName,
    pub penalty_percent: i16,
    pub expires: TimePointSec,
}

row!(ValidatorSchedule, Validator, ValidatorVote, ValidatorPenaltyExpire);
