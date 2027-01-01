//! Requests to the committee fund.

use crate::asset::Asset;
use crate::types::{AccountName, WireString};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitteeWorkerCreateRequest {
    pub creator: AccountName,
    pub url: WireString,
    pub worker: AccountName,
    pub required_amount_min: Asset,
    pub required_amount_max: Asset,
    pub duration: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitteeWorkerCancelRequest {
    pub creator: AccountName,
    pub request_id: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitteeVoteRequest {
    pub voter: AccountName,
    pub request_id: u32,
    pub vote_percent: i16,
}
