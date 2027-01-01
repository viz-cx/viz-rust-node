//! Accounts, their authorities, metadata, delegations and recovery.

use crate::json::{ShareArray, StateString, exact};
use crate::table::row;
use serde::{Deserialize, Serialize};
use viz_protocol::{AccountName, Asset, Authority, PublicKey, ShareType, TimePointSec, json_int};

/// C++ `account_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Account {
    #[serde(with = "json_int")]
    pub id: i64,
    pub name: AccountName,
    pub memo_key: PublicKey,
    pub proxy: AccountName,
    pub referrer: AccountName,
    pub last_account_update: TimePointSec,
    pub created: TimePointSec,
    pub recovery_account: AccountName,
    pub last_account_recovery: TimePointSec,
    pub subcontent_count: u32,
    pub vote_count: u32,
    pub content_count: u32,
    #[serde(with = "json_int")]
    pub awarded_rshares: u64,
    #[serde(with = "json_int")]
    pub custom_sequence: u64,
    #[serde(with = "json_int")]
    pub custom_sequence_block_num: u64,
    pub energy: i16,
    pub last_vote_time: TimePointSec,
    pub balance: Asset,
    pub vesting_shares: Asset,
    pub delegated_vesting_shares: Asset,
    pub received_vesting_shares: Asset,
    pub vesting_withdraw_rate: Asset,
    pub next_vesting_withdrawal: TimePointSec,
    pub withdrawn: ShareType,
    pub to_withdraw: ShareType,
    pub withdraw_routes: u16,
    pub curation_rewards: ShareType,
    pub posting_rewards: ShareType,
    pub proxied_vsf_votes: ShareArray<4>,
    pub validators_voted_for: u16,
    pub last_root_post: TimePointSec,
    pub last_post: TimePointSec,
    pub average_bandwidth: ShareType,
    pub lifetime_bandwidth: ShareType,
    pub last_bandwidth_update: TimePointSec,
    pub valid: bool,
    pub account_seller: AccountName,
    pub account_offer_price: Asset,
    pub account_on_sale: bool,
    pub account_on_sale_start_time: TimePointSec,
    pub reserved_balance: Asset,
    pub target_buyer: AccountName,
    pub account_on_auction: bool,
    pub current_bid: Asset,
    pub current_bidder: AccountName,
    pub current_bidder_key: PublicKey,
    pub last_bid: Asset,
    pub subaccount_seller: AccountName,
    pub subaccount_offer_price: Asset,
    pub subaccount_on_sale: bool,
    pub pm_liquidity_committed: Asset,
    pub pm_bets_staked: Asset,
    pub pm_leverage_collateral: Asset,
}

/// C++ `account_authority_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountAuthority {
    #[serde(with = "json_int")]
    pub id: i64,
    pub account: AccountName,
    #[serde(deserialize_with = "exact")]
    pub master: Authority,
    #[serde(deserialize_with = "exact")]
    pub active: Authority,
    #[serde(deserialize_with = "exact")]
    pub regular: Authority,
    pub last_master_update: TimePointSec,
}

/// C++ `vesting_delegation_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VestingDelegation {
    #[serde(with = "json_int")]
    pub id: i64,
    pub delegator: AccountName,
    pub delegatee: AccountName,
    pub vesting_shares: Asset,
    pub min_delegation_time: TimePointSec,
}

/// C++ `vesting_delegation_expiration_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VestingDelegationExpiration {
    #[serde(with = "json_int")]
    pub id: i64,
    pub delegator: AccountName,
    pub vesting_shares: Asset,
    pub expiration: TimePointSec,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (account_object.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `fix_vesting_delegation_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixVestingDelegation {
    #[serde(with = "json_int")]
    pub id: i64,
    pub delegator: AccountName,
    pub delegatee: AccountName,
    pub vesting_shares: Asset,
}

/// C++ `account_metadata_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountMetadata {
    #[serde(with = "json_int")]
    pub id: i64,
    pub account: AccountName,
    pub json_metadata: StateString,
}

/// C++ `master_authority_history_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasterAuthorityHistory {
    #[serde(with = "json_int")]
    pub id: i64,
    pub account: AccountName,
    #[serde(deserialize_with = "exact")]
    pub previous_master_authority: Authority,
    pub last_valid_time: TimePointSec,
}

// unverified: no mainnet snapshot has this object. Field order and types are read from C++
// (account_object.hpp); a C++-made sample has not been compared. Check against a testnet snapshot when one exists.
/// C++ `account_recovery_request_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountRecoveryRequest {
    #[serde(with = "json_int")]
    pub id: i64,
    pub account_to_recover: AccountName,
    #[serde(deserialize_with = "exact")]
    pub new_master_authority: Authority,
    pub expires: TimePointSec,
}

/// C++ `change_recovery_account_request_object`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeRecoveryAccountRequest {
    #[serde(with = "json_int")]
    pub id: i64,
    pub account_to_recover: AccountName,
    pub recovery_account: AccountName,
    pub effective_on: TimePointSec,
}

row!(
    Account,
    AccountAuthority,
    VestingDelegation,
    VestingDelegationExpiration,
    FixVestingDelegation,
    AccountMetadata,
    MasterAuthorityHistory,
    AccountRecoveryRequest,
    ChangeRecoveryAccountRequest
);
