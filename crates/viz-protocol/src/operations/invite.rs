//! Invite codes: balance locked behind a key.

use crate::asset::Asset;
use crate::keys::PublicKey;
use crate::types::{AccountName, WireString};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateInvite {
    pub creator: AccountName,
    pub balance: Asset,
    pub invite_key: PublicKey,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimInviteBalance {
    pub initiator: AccountName,
    pub receiver: AccountName,
    pub invite_secret: WireString,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteRegistration {
    pub initiator: AccountName,
    pub new_account_name: AccountName,
    pub invite_secret: WireString,
    pub new_account_key: PublicKey,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UseInviteBalance {
    pub initiator: AccountName,
    pub receiver: AccountName,
    pub invite_secret: WireString,
}
