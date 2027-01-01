//! Selling accounts and subaccounts.

use crate::asset::Asset;
use crate::keys::PublicKey;
use crate::types::AccountName;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetAccountPrice {
    pub account: AccountName,
    pub account_seller: AccountName,
    pub account_offer_price: Asset,
    pub account_on_sale: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetSubaccountPrice {
    pub account: AccountName,
    pub subaccount_seller: AccountName,
    pub subaccount_offer_price: Asset,
    pub subaccount_on_sale: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuyAccount {
    pub buyer: AccountName,
    pub account: AccountName,
    pub account_offer_price: Asset,
    pub account_authorities_key: PublicKey,
    pub tokens_to_shares: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetAccountSale {
    pub account: AccountName,
    pub account_seller: AccountName,
    pub target_buyer: AccountName,
    pub account_offer_price: Asset,
    pub account_on_sale: bool,
}
