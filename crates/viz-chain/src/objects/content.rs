//! Posts and votes for them.

use crate::json::{StateString, U128, exact};
use crate::table::row;
use serde::{Deserialize, Serialize};
use viz_protocol::operations::chain::BeneficiaryRoute;
use viz_protocol::{AccountName, Asset, ShareType, TimePointSec, json_int};

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (content_object.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `content_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Content {
    #[serde(with = "json_int")]
    pub id: i64,
    pub parent_author: AccountName,
    pub parent_permlink: StateString,
    pub author: AccountName,
    pub permlink: StateString,
    pub last_update: TimePointSec,
    pub created: TimePointSec,
    pub active: TimePointSec,
    pub last_payout: TimePointSec,
    pub depth: u16,
    pub children: u32,
    pub children_rshares: U128,
    pub net_rshares: ShareType,
    pub abs_rshares: ShareType,
    pub vote_rshares: ShareType,
    pub cashout_time: TimePointSec,
    #[serde(with = "json_int")]
    pub total_vote_weight: u64,
    pub curation_percent: i16,
    pub consensus_curation_percent: i16,
    pub payout_value: Asset,
    pub shares_payout_value: Asset,
    pub curator_payout_value: Asset,
    pub beneficiary_payout_value: Asset,
    pub author_rewards: ShareType,
    pub net_votes: i32,
    #[serde(with = "json_int")]
    pub root_content: i64,
    #[serde(deserialize_with = "exact")]
    pub beneficiaries: Vec<BeneficiaryRoute>,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (content_object.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `content_vote_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContentVote {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub voter: i64,
    #[serde(with = "json_int")]
    pub content: i64,
    #[serde(with = "json_int")]
    pub weight: u64,
    #[serde(with = "json_int")]
    pub rshares: i64,
    pub vote_percent: i16,
    pub last_update: TimePointSec,
    pub num_changes: i8,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (content_object.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `content_type_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContentType {
    #[serde(with = "json_int")]
    pub id: i64,
    #[serde(with = "json_int")]
    pub content: i64,
    pub title: StateString,
    pub body: StateString,
    pub json_metadata: StateString,
}

row!(Content, ContentVote, ContentType);
