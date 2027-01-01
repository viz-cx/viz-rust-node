//! Proposed transactions.

use crate::json::{HexBytes, StateString};
use crate::table::row;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use viz_protocol::{AccountName, PublicKey, TimePointSec, json_int};

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (proposal_object.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `proposal_object`, written by hand in `plugins/snapshot/plugin.cpp`: an empty review time is
/// `null`, unlike elsewhere.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proposal {
    #[serde(with = "json_int")]
    pub id: i64,
    pub author: AccountName,
    pub title: StateString,
    pub memo: StateString,
    pub expiration_time: TimePointSec,
    #[serde(deserialize_with = "Option::deserialize")]
    pub review_period_time: Option<TimePointSec>,
    pub proposed_operations: HexBytes,
    pub required_active_approvals: BTreeSet<AccountName>,
    pub available_active_approvals: BTreeSet<AccountName>,
    pub required_master_approvals: BTreeSet<AccountName>,
    pub available_master_approvals: BTreeSet<AccountName>,
    pub required_regular_approvals: BTreeSet<AccountName>,
    pub available_regular_approvals: BTreeSet<AccountName>,
    pub available_key_approvals: BTreeSet<PublicKey>,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (proposal_object.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `required_approval_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequiredApproval {
    #[serde(with = "json_int")]
    pub id: i64,
    pub account: AccountName,
    #[serde(with = "json_int")]
    pub proposal: i64,
}

row!(Proposal, RequiredApproval);
