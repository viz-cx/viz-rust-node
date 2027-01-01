//! Accounts, transfers, staking, escrow, awards, validators and chain properties.

use super::properties::{ChainPropertiesInit, VersionedChainProperties};
use crate::asset::Asset;
use crate::authority::Authority;
use crate::keys::PublicKey;
use crate::types::{AccountName, Extensions, TimePointSec, WireString, json_int};
use crate::variant::{VariantSet, static_variant};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeneficiaryRoute {
    pub account: AccountName,
    pub weight: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentPayoutBeneficiaries {
    pub beneficiaries: Vec<BeneficiaryRoute>,
}

static_variant! {
    ContentExtension { Beneficiaries(ContentPayoutBeneficiaries), }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vote {
    pub voter: AccountName,
    pub author: AccountName,
    pub permlink: WireString,
    pub weight: i16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Content {
    pub parent_author: AccountName,
    pub parent_permlink: WireString,
    pub author: AccountName,
    pub permlink: WireString,
    pub title: WireString,
    pub body: WireString,
    pub curation_percent: i16,
    pub json_metadata: WireString,
    pub extensions: VariantSet<ContentExtension>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transfer {
    pub from: AccountName,
    pub to: AccountName,
    pub amount: Asset,
    pub memo: WireString,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferToVesting {
    pub from: AccountName,
    pub to: AccountName,
    pub amount: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WithdrawVesting {
    pub account: AccountName,
    pub vesting_shares: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountUpdate {
    pub account: AccountName,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub master: Option<Authority>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<Authority>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regular: Option<Authority>,
    pub memo_key: PublicKey,
    pub json_metadata: WireString,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidatorUpdate {
    pub owner: AccountName,
    pub url: WireString,
    pub block_signing_key: PublicKey,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountValidatorVote {
    pub account: AccountName,
    pub validator: AccountName,
    pub approve: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountValidatorProxy {
    pub account: AccountName,
    pub proxy: AccountName,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeleteContent {
    pub author: AccountName,
    pub permlink: WireString,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Custom {
    pub required_active_auths: BTreeSet<AccountName>,
    pub required_regular_auths: BTreeSet<AccountName>,
    pub id: WireString,
    pub json: WireString,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetWithdrawVestingRoute {
    pub from_account: AccountName,
    pub to_account: AccountName,
    pub percent: u16,
    pub auto_vest: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestAccountRecovery {
    pub recovery_account: AccountName,
    pub account_to_recover: AccountName,
    pub new_master_authority: Authority,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoverAccount {
    pub account_to_recover: AccountName,
    pub new_master_authority: Authority,
    pub recent_master_authority: Authority,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeRecoveryAccount {
    pub account_to_recover: AccountName,
    pub new_recovery_account: AccountName,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EscrowTransfer {
    pub from: AccountName,
    pub to: AccountName,
    pub token_amount: Asset,
    pub escrow_id: u32,
    pub agent: AccountName,
    pub fee: Asset,
    pub json_metadata: WireString,
    pub ratification_deadline: TimePointSec,
    pub escrow_expiration: TimePointSec,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EscrowDispute {
    pub from: AccountName,
    pub to: AccountName,
    pub agent: AccountName,
    pub who: AccountName,
    pub escrow_id: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EscrowRelease {
    pub from: AccountName,
    pub to: AccountName,
    pub agent: AccountName,
    pub who: AccountName,
    pub receiver: AccountName,
    pub escrow_id: u32,
    pub token_amount: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EscrowApprove {
    pub from: AccountName,
    pub to: AccountName,
    pub agent: AccountName,
    pub who: AccountName,
    pub escrow_id: u32,
    pub approve: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DelegateVestingShares {
    pub delegator: AccountName,
    pub delegatee: AccountName,
    pub vesting_shares: Asset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountCreate {
    pub fee: Asset,
    pub delegation: Asset,
    pub creator: AccountName,
    pub new_account_name: AccountName,
    pub master: Authority,
    pub active: Authority,
    pub regular: Authority,
    pub memo_key: PublicKey,
    pub json_metadata: WireString,
    pub referrer: AccountName,
    pub extensions: Extensions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountMetadata {
    pub account: AccountName,
    pub json_metadata: WireString,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChainPropertiesUpdate {
    pub owner: AccountName,
    pub props: ChainPropertiesInit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionedChainPropertiesUpdate {
    pub owner: AccountName,
    pub props: VersionedChainProperties,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Award {
    pub initiator: AccountName,
    pub receiver: AccountName,
    pub energy: u16,
    #[serde(with = "json_int")]
    pub custom_sequence: u64,
    pub memo: WireString,
    pub beneficiaries: Vec<BeneficiaryRoute>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixedAward {
    pub initiator: AccountName,
    pub receiver: AccountName,
    pub reward_amount: Asset,
    pub max_energy: u16,
    #[serde(with = "json_int")]
    pub custom_sequence: u64,
    pub memo: WireString,
    pub beneficiaries: Vec<BeneficiaryRoute>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetRewardSharing {
    pub owner: AccountName,
    pub sharing_rate: u16,
}
