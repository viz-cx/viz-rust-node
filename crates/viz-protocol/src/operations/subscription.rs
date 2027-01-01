//! Paid subscriptions.

use crate::asset::Asset;
use crate::types::{AccountName, WireString};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetPaidSubscription {
    pub account: AccountName,
    pub url: WireString,
    pub levels: u16,
    pub amount: Asset,
    pub period: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaidSubscribe {
    pub subscriber: AccountName,
    pub account: AccountName,
    pub level: u16,
    pub amount: Asset,
    pub period: u16,
    pub auto_renewal: bool,
}
