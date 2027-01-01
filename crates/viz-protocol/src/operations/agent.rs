//! Limited access to an account for an agent key.

use crate::keys::PublicKey;
use crate::types::{AccountName, Extensions, TimePointSec, WireString};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetAgentPermission {
    pub account: AccountName,
    pub agent_name: WireString,
    pub agent_key: PublicKey,
    pub operations: BTreeSet<WireString>,
    pub expiration: TimePointSec,
    pub addons: BTreeSet<WireString>,
    pub extensions: Extensions,
}
