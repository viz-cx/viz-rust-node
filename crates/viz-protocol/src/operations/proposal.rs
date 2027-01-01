//! Transactions proposed for others to approve.

use crate::keys::PublicKey;
use crate::operations::Operation;
use crate::types::{AccountName, Extensions, TimePointSec, WireString};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposalCreate {
    pub author: AccountName,
    pub title: WireString,
    pub memo: WireString,
    pub expiration_time: TimePointSec,
    pub proposed_operations: Vec<OperationWrapper>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_period_time: Option<TimePointSec>,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposalUpdate {
    pub author: AccountName,
    pub title: WireString,
    pub active_approvals_to_add: BTreeSet<AccountName>,
    pub active_approvals_to_remove: BTreeSet<AccountName>,
    pub master_approvals_to_add: BTreeSet<AccountName>,
    pub master_approvals_to_remove: BTreeSet<AccountName>,
    pub regular_approvals_to_add: BTreeSet<AccountName>,
    pub regular_approvals_to_remove: BTreeSet<AccountName>,
    pub key_approvals_to_add: BTreeSet<PublicKey>,
    pub key_approvals_to_remove: BTreeSet<PublicKey>,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposalDelete {
    pub author: AccountName,
    pub title: WireString,
    pub requester: AccountName,
    pub extensions: Extensions,
}

/// An operation inside a proposal: `{"op": ["name", {...}]}` in JSON.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationWrapper {
    pub op: Operation,
}
