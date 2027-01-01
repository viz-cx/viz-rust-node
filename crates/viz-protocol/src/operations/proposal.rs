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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{AccountName, TimePointSec};

    fn wrap(inner: Operation) -> Operation {
        Operation::ProposalCreate(ProposalCreate {
            author: AccountName::new("alice").unwrap(),
            title: Default::default(),
            memo: Default::default(),
            expiration_time: TimePointSec(0),
            proposed_operations: vec![OperationWrapper { op: inner }],
            review_period_time: None,
            extensions: Default::default(),
        })
    }

    #[test]
    fn deeply_nested_proposals_error_not_overflow() {
        // A ~200-deep stack of proposal_create is only a few hundred bytes but would recurse the
        // decoder past a 2 MB stack (the Rust/tokio default) and abort the process. The depth
        // guard must fire first and return Err. Build the bytes on a large stack (encoding our own
        // trusted value also recurses), then decode on a 2 MB thread so the test reflects a
        // validator's real stack against untrusted input.
        let bytes = std::thread::Builder::new()
            .stack_size(64 * 1024 * 1024)
            .spawn(|| {
                let mut op = wrap(Operation::ProposalDelete(ProposalDelete {
                    author: AccountName::new("alice").unwrap(),
                    title: Default::default(),
                    requester: AccountName::new("alice").unwrap(),
                    extensions: Default::default(),
                }));
                for _ in 0..200 {
                    op = wrap(op);
                }
                crate::raw::to_bytes(&op)
            })
            .unwrap()
            .join()
            .unwrap();
        let decoded = std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(move || crate::raw::from_bytes::<Operation>(&bytes).is_err())
            .unwrap()
            .join()
            .unwrap();
        assert!(decoded, "deeply nested proposals must return Err, not overflow");
    }
}
