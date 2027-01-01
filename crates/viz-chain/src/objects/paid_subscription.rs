//! Paid subscriptions.

use crate::json::StateString;
use crate::table::row;
use serde::{Deserialize, Serialize};
use viz_protocol::{AccountName, ShareType, TimePointSec, json_int};

/// C++ `paid_subscription_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaidSubscription {
    #[serde(with = "json_int")]
    pub id: i64,
    pub creator: AccountName,
    pub levels: u16,
    pub amount: ShareType,
    pub period: u16,
    pub url: StateString,
    pub update_time: TimePointSec,
}

/// C++ `paid_subscribe_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaidSubscribe {
    #[serde(with = "json_int")]
    pub id: i64,
    pub subscriber: AccountName,
    pub creator: AccountName,
    pub level: u16,
    pub amount: ShareType,
    pub period: u16,
    pub start_time: TimePointSec,
    pub next_time: TimePointSec,
    pub end_time: TimePointSec,
    pub active: bool,
    pub auto_renewal: bool,
}

row!(PaidSubscription, PaidSubscribe);
