//! Agent permissions and the history of account keys.

use crate::json::StateString;
use crate::table::row;
use serde::{Deserialize, Serialize};
use viz_protocol::{AccountName, PublicKey, TimePointSec, json_int};

/// C++ `agent_permission_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentPermission {
    #[serde(with = "json_int")]
    pub id: i64,
    pub account: AccountName,
    pub agent_name: AccountName,
    pub agent_key: PublicKey,
    pub operations: StateString,
    pub expiration: TimePointSec,
    pub addons: StateString,
}

/// C++ `key_history_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyHistory {
    #[serde(with = "json_int")]
    pub id: i64,
    pub account: AccountName,
    pub role: u8,
    pub key: PublicKey,
    pub auth_account: AccountName,
    pub weight: u16,
    pub weight_threshold: u32,
    pub valid_until_block: u32,
    pub valid_until_time: TimePointSec,
}

row!(AgentPermission, KeyHistory);
