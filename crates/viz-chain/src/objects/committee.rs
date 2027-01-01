//! Committee requests and votes.

use crate::json::StateString;
use crate::table::row;
use serde::{Deserialize, Serialize};
use viz_protocol::{AccountName, Asset, TimePointSec, json_int};

/// C++ `committee_request_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommitteeRequest {
    #[serde(with = "json_int")]
    pub id: i64,
    pub request_id: u32,
    pub url: StateString,
    pub creator: AccountName,
    pub worker: AccountName,
    pub required_amount_min: Asset,
    pub required_amount_max: Asset,
    pub start_time: TimePointSec,
    pub duration: u32,
    pub end_time: TimePointSec,
    pub status: u16,
    pub votes_count: u32,
    pub conclusion_time: TimePointSec,
    pub conclusion_payout_amount: Asset,
    pub payout_amount: Asset,
    pub remain_payout_amount: Asset,
    pub last_payout_time: TimePointSec,
    pub payout_time: TimePointSec,
}

/// C++ `committee_vote_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommitteeVote {
    #[serde(with = "json_int")]
    pub id: i64,
    pub request_id: u32,
    pub voter: AccountName,
    pub vote_percent: i16,
    pub last_update: TimePointSec,
}

row!(CommitteeRequest, CommitteeVote);
