//! Invites.

use crate::json::StateString;
use crate::table::row;
use serde::{Deserialize, Serialize};
use viz_protocol::{AccountName, Asset, PublicKey, TimePointSec, json_int};

/// C++ `invite_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Invite {
    #[serde(with = "json_int")]
    pub id: i64,
    pub creator: AccountName,
    pub receiver: AccountName,
    pub invite_key: PublicKey,
    pub invite_secret: StateString,
    pub balance: Asset,
    pub claimed_balance: Asset,
    pub create_time: TimePointSec,
    pub claim_time: TimePointSec,
    pub status: u16,
}

row!(Invite);
