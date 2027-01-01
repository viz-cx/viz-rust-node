//! Stateless validation and required-authority derivation, ported from the C++ `validate()` and
//! `get_required_*_authorities()`. Only accept/reject and the authority sets must match C++; the
//! error text is our own. `json_is_valid` reimplements `fc::json::is_valid` (the legacy parser),
//! iteratively so a deeply nested input cannot overflow the stack (C++ recurses and can crash).

use crate::asset::{Asset, SHARES_SYMBOL, TOKEN_SYMBOL};
use crate::authority::Authority;
use crate::keys::PublicKey;
use crate::operations::properties::{ChainPropertiesInit, VersionedChainProperties};
use crate::operations::{Operation, is_virtual_id, resolve_name};
use crate::transaction::Transaction;
use crate::types::AccountName;
use crate::variant::StaticVariant;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidateError(pub String);

impl std::fmt::Display for ValidateError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ValidateError {}

type R = Result<(), ValidateError>;

fn fail(msg: &str) -> R {
    Err(ValidateError(msg.to_string()))
}
fn check(cond: bool, msg: &str) -> R {
    if cond { Ok(()) } else { fail(msg) }
}

// --- constants (from C++ config.hpp) ---
const PERCENT_100: i64 = 10000;
const MAX_MEMO_LENGTH: usize = 2048;
const MAX_URL_LENGTH: usize = 256;
const MAX_VALIDATOR_URL_LENGTH: usize = 2048;
const MIN_ACCOUNT_CREATION_FEE: i64 = 1000;
const MIN_BLOCK_SIZE_LIMIT: u32 = 64 * 1024;
const MAX_BLOCK_SIZE_LIMIT: u32 = 2 * 1024 * 1024;
const ENERGY_REGENERATION_SECONDS: u32 = 5 * 60 * 60 * 24;
const SECONDS_PER_YEAR: u32 = 60 * 60 * 24 * 365;
const BLOCKS_PER_YEAR_HF16: u32 = 365 * 24 * 60 * 60; // 1 s blocks
const MIN_DISTRIBUTION_EPOCH_LENGTH: u32 = 60 * 60 / 3; // legacy 3 s blocks = 1200
const BLOCK_INTERVAL_HF16: u64 = 1;
const COMMITTEE_MIN_DURATION: u32 = 60 * 60 * 24 * 5;
const COMMITTEE_MAX_DURATION: u32 = 60 * 60 * 24 * 30;
const PAID_SUBSCRIPTION_MAX_LEVEL: u16 = 1000;
const PAID_SUBSCRIPTION_MAX_PERIOD: u16 = 1000;
const VALIDATOR_MAX_SHARING_RATE: u16 = 10000;
const MAX_PM_PROFILE_URL_LEN: usize = 256;
const MAX_PM_OUTCOME_LABEL_LEN: usize = 64;
const MAX_PM_MARKET_TITLE_LEN: usize = 256;
const MAX_PM_DECISION_URL_LEN: usize = 256;
const MAX_PM_DISPUTE_REASON_LEN: usize = 1024;
const MAX_PM_OUTCOMES_PER_MARKET: usize = 128;
const AGENT_MAX_OPERATION_NAME_LEN: usize = 64;
const AGENT_MAX_ADDONS: usize = 10;
const AGENT_MAX_ADDON_LEN: usize = 63;

fn is_utf8(b: &[u8]) -> bool {
    std::str::from_utf8(b).is_ok()
}

// --- name rules (authority.cpp) ---

/// Account name: 2..=32 bytes, dot-separated labels; each label >= 2, starts a-z, ends a-z0-9,
/// middle a-z0-9 and '-'.
pub fn is_valid_account_name(name: &[u8]) -> bool {
    let len = name.len();
    if !(2..=32).contains(&len) {
        return false;
    }
    for label in name.split(|&c| c == b'.') {
        let n = label.len();
        if n < 2 {
            return false;
        }
        if !label[0].is_ascii_lowercase() {
            return false;
        }
        let last = label[n - 1];
        if !(last.is_ascii_lowercase() || last.is_ascii_digit()) {
            return false;
        }
        for &c in &label[1..n - 1] {
            if !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-') {
                return false;
            }
        }
    }
    true
}

fn is_valid_create_account_name(name: &[u8]) -> bool {
    (3..=32).contains(&name.len())
}

/// A domain name is valid if it has no dot, or the part after the first dot equals the creator.
fn is_valid_domain_name(name: &[u8], creator: &[u8]) -> bool {
    match name.iter().position(|&c| c == b'.') {
        None => true,
        Some(dot) => &name[dot + 1..] == creator,
    }
}

fn name_ok(n: &AccountName) -> R {
    check(is_valid_account_name(n.as_bytes()), "invalid account name")
}

fn agent_name_ok(n: &AccountName, creator: &AccountName) -> R {
    name_ok(n)?;
    check(is_valid_domain_name(n.as_bytes(), creator.as_bytes()), "invalid domain name")
}

fn asset_is(a: &Asset, symbol: u64, msg: &str) -> R {
    check(a.symbol == symbol, msg)
}

fn json_metadata_ok(b: &[u8]) -> R {
    if b.is_empty() {
        return Ok(());
    }
    check(is_utf8(b), "json_metadata not UTF8")?;
    check(json_is_valid(b), "json_metadata not valid JSON")
}

fn permlink_ok(b: &[u8]) -> R {
    check(b.len() < MAX_URL_LENGTH, "permlink too long")?;
    check(is_utf8(b), "permlink not UTF8")
}

/// Beneficiary routes: <=127 entries, each a valid name and weight, sum <= 100%.
/// `sorted` also requires strictly ascending account order (content, not award).
fn beneficiaries_ok(
    b: &[crate::operations::chain::BeneficiaryRoute],
    require_first: bool,
    sorted: bool,
) -> R {
    if require_first {
        check(!b.is_empty(), "must specify at least one beneficiary")?;
    }
    check(b.len() < 128, "too many beneficiaries")?;
    let mut sum: i64 = 0;
    for (i, r) in b.iter().enumerate() {
        name_ok(&r.account)?;
        check(i64::from(r.weight) <= PERCENT_100, "beneficiary over 100%")?;
        sum += i64::from(r.weight);
        check(sum <= PERCENT_100, "beneficiaries over 100%")?;
        if sorted && i > 0 {
            check(b[i - 1].account.as_bytes() < r.account.as_bytes(), "beneficiaries must be sorted")?;
        }
    }
    Ok(())
}

fn pm_utf8_cap(b: &[u8], cap: usize) -> R {
    check(b.len() <= cap, "field exceeds byte cap")?;
    check(is_utf8(b), "field not UTF8")
}

fn chain_properties_init_validate(p: &ChainPropertiesInit) -> R {
    check(p.account_creation_fee.amount.0 >= MIN_ACCOUNT_CREATION_FEE, "fee")?;
    asset_is(&p.account_creation_fee, TOKEN_SYMBOL, "fee symbol")?;
    check(p.maximum_block_size >= MIN_BLOCK_SIZE_LIMIT, "block size min")?;
    check(p.maximum_block_size <= MAX_BLOCK_SIZE_LIMIT, "block size max")?;
    check(p.create_account_delegation_ratio > 0, "ratio")?;
    check(p.create_account_delegation_time >= ENERGY_REGENERATION_SECONDS, "delegation time")?;
    check(p.min_delegation.amount.0 > 0, "min_delegation")?;
    asset_is(&p.min_delegation, TOKEN_SYMBOL, "min_delegation symbol")?;
    check(p.min_curation_percent >= 0, "min_curation")?;
    check(i64::from(p.max_curation_percent) <= PERCENT_100, "max_curation")?;
    check(p.min_curation_percent <= p.max_curation_percent, "curation order")?;
    check(p.bandwidth_reserve_percent >= 0, "bandwidth")?;
    check(i64::from(p.bandwidth_reserve_percent) <= PERCENT_100, "bandwidth max")?;
    check(p.bandwidth_reserve_below.amount.0 >= 0, "bandwidth_below")?;
    asset_is(&p.bandwidth_reserve_below, SHARES_SYMBOL, "bandwidth_below symbol")?;
    check(p.flag_energy_additional_cost >= 0, "flag energy")?;
    check(i64::from(p.flag_energy_additional_cost) <= PERCENT_100, "flag energy max")?;
    check(p.committee_request_approve_min_percent >= 0, "committee min")?;
    check(i64::from(p.committee_request_approve_min_percent) <= PERCENT_100, "committee max")
}

fn versioned_properties_validate(v: &VersionedChainProperties) -> R {
    use VersionedChainProperties::*;
    // Each version validates the base then its own fields. Percent fields are unsigned here, so only
    // the upper bounds need checking.
    let token_positive = |a: &Asset, msg: &str| -> R {
        asset_is(a, TOKEN_SYMBOL, msg)?;
        check(a.amount.0 > 0, msg)
    };
    match v {
        Init(p) => chain_properties_init_validate(p),
        Hf4(p) => {
            chain_properties_init_validate(&p.base)?;
            check(i64::from(p.own.inflation_validator_percent) >= 0, "")?;
            check(i64::from(p.own.inflation_validator_percent) <= PERCENT_100, "")?;
            check(i64::from(p.own.inflation_ratio_committee_vs_reward_fund) >= 0, "")?;
            check(i64::from(p.own.inflation_ratio_committee_vs_reward_fund) <= PERCENT_100, "")?;
            check(p.own.inflation_recalc_period <= BLOCKS_PER_YEAR_HF16, "")
        }
        Hf6(p) => {
            versioned_properties_validate(&Hf4(p.base.clone()))?;
            check(i64::from(p.own.validator_miss_penalty_percent) >= 0, "")?;
            check(i64::from(p.own.validator_miss_penalty_percent) <= PERCENT_100, "")?;
            check(p.own.validator_miss_penalty_duration <= SECONDS_PER_YEAR, "")
        }
        Hf9(p) => {
            versioned_properties_validate(&Hf6(p.base.clone()))?;
            token_positive(&p.own.create_invite_min_balance, "create_invite_min_balance")?;
            token_positive(&p.own.committee_create_request_fee, "committee_create_request_fee")?;
            token_positive(&p.own.create_paid_subscription_fee, "create_paid_subscription_fee")?;
            token_positive(&p.own.account_on_sale_fee, "account_on_sale_fee")?;
            token_positive(&p.own.subaccount_on_sale_fee, "subaccount_on_sale_fee")?;
            token_positive(&p.own.validator_declaration_fee, "validator_declaration_fee")?;
            check(p.own.withdraw_intervals > 0, "withdraw_intervals")
        }
        Hf13(p) => {
            versioned_properties_validate(&Hf9(p.base.clone()))?;
            check(p.own.distribution_epoch_length >= MIN_DISTRIBUTION_EPOCH_LENGTH, "epoch min")?;
            check(p.own.distribution_epoch_length <= BLOCKS_PER_YEAR_HF16, "epoch max")
        }
        Pm(p) => {
            versioned_properties_validate(&Hf13(p.base.clone()))?;
            let q = &p.own;
            for (a, m) in [
                (&q.pm_oracle_registration_fee, "pm_oracle_registration_fee"),
                (&q.pm_min_oracle_insurance, "pm_min_oracle_insurance"),
                (&q.pm_market_creation_fee, "pm_market_creation_fee"),
                (&q.pm_min_liquidity, "pm_min_liquidity"),
                (&q.pm_dispute_fee, "pm_dispute_fee"),
                (&q.pm_min_batch_bet, "pm_min_batch_bet"),
            ] {
                token_positive(a, m)?;
            }
            check(
                q.pm_max_outcomes >= 2 && usize::from(q.pm_max_outcomes) <= MAX_PM_OUTCOMES_PER_MARKET,
                "pm_max_outcomes",
            )?;
            check(q.pm_max_market_duration > 0, "pm_max_market_duration")?;
            check(q.pm_max_oracle_fee_percent <= 10000, "pm_max_oracle_fee_percent")?;
            check(q.pm_oracle_accept_window_sec > 0, "pm_oracle_accept_window_sec")?;
            check(q.pm_betting_min_coverage_percent <= q.pm_listing_min_coverage_percent, "coverage")?;
            check(q.pm_default_time_penalty_percent <= 10000, "pm_default_time_penalty_percent")?;
            check(q.pm_max_time_penalty <= 1_000_000, "pm_max_time_penalty")?;
            check(q.pm_dispute_approve_min_percent <= 10000, "pm_dispute_approve_min_percent")?;
            check(q.pm_oracle_penalty_percent <= 10000, "pm_oracle_penalty_percent")?;
            check(q.pm_no_contest_penalty_percent <= 10000, "pm_no_contest_penalty_percent")?;
            check(q.pm_dispute_grace_sec >= 3600, "pm_dispute_grace_sec")?;
            check(
                q.pm_dispute_reward_multiplier >= 10000 && q.pm_dispute_reward_multiplier <= 1_000_000,
                "pm_dispute_reward_multiplier",
            )?;
            check(q.pm_commit_no_reveal_penalty_percent <= 10000, "pm_commit_no_reveal_penalty_percent")?;
            check(q.pm_min_batch_bet.amount.0 >= 100, "pm_min_batch_bet floor")?;
            token_positive(&q.pm_min_bet, "pm_min_bet")?;
            check(q.pm_min_bet.amount.0 >= 100, "pm_min_bet floor")?;
            check(q.pm_batch_epoch_blocks > 0, "pm_batch_epoch_blocks")?;
            check(q.pm_reveal_window_blocks > 0, "pm_reveal_window_blocks")?;
            let deadline = u64::from(q.pm_batch_epoch_blocks.wrapping_add(q.pm_reveal_window_blocks))
                * BLOCK_INTERVAL_HF16;
            check(u64::from(q.pm_closed_market_retention_sec) > deadline, "retention")?;
            check(q.pm_processing_cap_per_block > 0, "pm_processing_cap_per_block")?;
            check(
                q.pm_settle_rows_per_block >= 100 && q.pm_settle_rows_per_block <= 100_000,
                "pm_settle_rows_per_block",
            )?;
            check(q.pm_lazy_alloc_percent <= 10000, "pm_lazy_alloc_percent")?;
            check(q.pm_lazy_max_total_alloc_percent <= 10000, "pm_lazy_max_total_alloc_percent")?;
            check(q.pm_lazy_recall_step_percent <= 10000, "pm_lazy_recall_step_percent")?;
            check(q.pm_lazy_emergency_penalty_percent <= 10000, "pm_lazy_emergency_penalty_percent")?;
            check(q.pm_lazy_min_liquidity_fee_percent <= 10000, "pm_lazy_min_liquidity_fee_percent")?;
            check(q.pm_leverage_fund_percent <= 100, "pm_leverage_fund_percent")?;
            check(q.pm_leverage_max_per_position_bp <= 10000, "pm_leverage_max_per_position_bp")?;
            check(q.pm_leverage_pool_profit_percent <= 100, "pm_leverage_pool_profit_percent")?;
            check(q.pm_leverage_safety_margin_percent <= 100, "pm_leverage_safety_margin_percent")?;
            check(q.pm_leverage_max_slippage_percent <= 100, "pm_leverage_max_slippage_percent")?;
            check(q.pm_leverage_max_position_ratio_percent <= 100, "pm_leverage_max_position_ratio_percent")?;
            check(q.pm_leverage_m_factor_percent <= 100, "pm_leverage_m_factor_percent")?;
            check(
                q.pm_leverage_funding_rate_ppm_per_day <= 1_000_000,
                "pm_leverage_funding_rate_ppm_per_day",
            )?;
            check(q.pm_conversion_profit_cost_percent <= 100, "pm_conversion_profit_cost_percent")?;
            check(q.pm_early_exit_reward_cap_percent <= 10000, "pm_early_exit_reward_cap_percent")?;
            token_positive(&q.pm_leverage_min_market_liquidity, "pm_leverage_min_market_liquidity")?;
            token_positive(&q.pm_dispute_vote_min_vesting, "pm_dispute_vote_min_vesting")?;
            check(q.pm_dispute_votes_per_market > 0, "pm_dispute_votes_per_market")?;
            token_positive(&q.committee_vote_min_vesting, "committee_vote_min_vesting")?;
            check(q.committee_votes_per_request > 0, "committee_votes_per_request")
        }
    }
}

impl Operation {
    /// Matches C++ `operation_validate`: virtual operations always reject; others run their checks.
    pub fn validate(&self) -> R {
        use Operation as O;
        if is_virtual_id(self.which()) {
            return fail("this is a virtual operation");
        }
        match self {
            O::Vote(o) => {
                name_ok(&o.voter)?;
                name_ok(&o.author)?;
                check(i32::from(o.weight).abs() <= PERCENT_100 as i32, "weight")?;
                permlink_ok(&o.permlink)
            }
            O::Content(o) => {
                check(o.title.len() < 256, "title too long")?;
                check(is_utf8(&o.title), "title not UTF8")?;
                check(!o.body.is_empty(), "body empty")?;
                check(is_utf8(&o.body), "body not UTF8")?;
                if !o.parent_author.is_empty() {
                    name_ok(&o.parent_author)?;
                }
                name_ok(&o.author)?;
                permlink_ok(&o.parent_permlink)?;
                permlink_ok(&o.permlink)?;
                check(o.curation_percent >= 0, "curation")?;
                check(i64::from(o.curation_percent) <= PERCENT_100, "curation max")?;
                if !o.json_metadata.is_empty() {
                    check(json_is_valid(&o.json_metadata), "json not valid")?;
                }
                for e in o.extensions.iter() {
                    let crate::operations::chain::ContentExtension::Beneficiaries(b) = e;
                    beneficiaries_ok(&b.beneficiaries, true, true)?;
                }
                Ok(())
            }
            O::Transfer(o) => {
                name_ok(&o.from)?;
                name_ok(&o.to)?;
                check(o.amount.symbol != SHARES_SYMBOL, "no SHARES transfer")?;
                check(o.amount.amount.0 > 0, "amount")?;
                check(o.memo.len() < MAX_MEMO_LENGTH, "memo")?;
                check(is_utf8(&o.memo), "memo UTF8")
            }
            O::TransferToVesting(o) => {
                name_ok(&o.from)?;
                asset_is(&o.amount, TOKEN_SYMBOL, "amount symbol")?;
                if o.to != crate::types::AccountName::default() {
                    name_ok(&o.to)?;
                }
                check(o.amount.amount.0 > 0, "nonzero")
            }
            O::WithdrawVesting(o) => {
                name_ok(&o.account)?;
                asset_is(&o.vesting_shares, SHARES_SYMBOL, "shares")?;
                check(o.vesting_shares.amount.0 >= 0, "negative")
            }
            O::AccountUpdate(o) => {
                name_ok(&o.account)?;
                json_metadata_ok(&o.json_metadata)
            }
            O::ValidatorUpdate(o) => {
                name_ok(&o.owner)?;
                check(!o.url.is_empty(), "url empty")?;
                check(o.url.len() < MAX_VALIDATOR_URL_LENGTH, "url long")?;
                check(is_utf8(&o.url), "url UTF8")
            }
            O::AccountValidatorVote(o) => {
                name_ok(&o.account)?;
                name_ok(&o.validator)
            }
            O::AccountValidatorProxy(o) => {
                name_ok(&o.account)?;
                if !o.proxy.is_empty() {
                    name_ok(&o.proxy)?;
                }
                check(o.proxy != o.account, "proxy self")
            }
            O::DeleteContent(o) => {
                permlink_ok(&o.permlink)?;
                name_ok(&o.author)
            }
            O::Custom(o) => {
                check(o.required_active_auths.len() + o.required_regular_auths.len() > 0, "need an account")?;
                check(o.id.len() <= 32, "id too long")?;
                check(is_utf8(&o.json), "json UTF8")?;
                check(json_is_valid(&o.json), "json valid")
            }
            O::SetWithdrawVestingRoute(o) => {
                name_ok(&o.from_account)?;
                name_ok(&o.to_account)?;
                check(i64::from(o.percent) <= PERCENT_100, "percent")
            }
            O::RequestAccountRecovery(o) => {
                name_ok(&o.recovery_account)?;
                name_ok(&o.account_to_recover)?;
                authority_validate(&o.new_master_authority)
            }
            O::RecoverAccount(o) => {
                name_ok(&o.account_to_recover)?;
                check(o.new_master_authority != o.recent_master_authority, "same as recent")?;
                check(!authority_impossible(&o.new_master_authority), "new impossible")?;
                check(!authority_impossible(&o.recent_master_authority), "recent impossible")?;
                check(o.new_master_authority.weight_threshold != 0, "trivial")?;
                authority_validate(&o.new_master_authority)?;
                authority_validate(&o.recent_master_authority)
            }
            O::ChangeRecoveryAccount(o) => {
                name_ok(&o.account_to_recover)?;
                name_ok(&o.new_recovery_account)
            }
            O::EscrowTransfer(o) => {
                name_ok(&o.from)?;
                name_ok(&o.to)?;
                name_ok(&o.agent)?;
                check(o.fee.amount.0 >= 0, "fee")?;
                check(o.token_amount.amount.0 >= 0, "tokens")?;
                check(o.from != o.agent && o.to != o.agent, "agent third party")?;
                asset_is(&o.fee, TOKEN_SYMBOL, "fee symbol")?;
                asset_is(&o.token_amount, TOKEN_SYMBOL, "amount symbol")?;
                check(o.ratification_deadline < o.escrow_expiration, "deadline")?;
                json_metadata_ok(&o.json_metadata)
            }
            O::EscrowApprove(o) => {
                name_ok(&o.from)?;
                name_ok(&o.to)?;
                name_ok(&o.agent)?;
                name_ok(&o.who)?;
                check(o.who == o.to || o.who == o.agent, "who")
            }
            O::EscrowDispute(o) => {
                name_ok(&o.from)?;
                name_ok(&o.to)?;
                name_ok(&o.agent)?;
                name_ok(&o.who)?;
                check(o.who == o.from || o.who == o.to, "who")
            }
            O::EscrowRelease(o) => {
                name_ok(&o.from)?;
                name_ok(&o.to)?;
                name_ok(&o.agent)?;
                name_ok(&o.who)?;
                name_ok(&o.receiver)?;
                check(o.who == o.from || o.who == o.to || o.who == o.agent, "who")?;
                check(o.receiver == o.from || o.receiver == o.to, "receiver")?;
                check(o.token_amount.amount.0 > 0, "amount")?;
                asset_is(&o.token_amount, TOKEN_SYMBOL, "amount symbol")
            }
            O::DelegateVestingShares(o) => {
                name_ok(&o.delegator)?;
                name_ok(&o.delegatee)?;
                check(o.delegator != o.delegatee, "self")?;
                asset_is(&o.vesting_shares, SHARES_SYMBOL, "shares")?;
                check(o.vesting_shares.amount.0 >= 0, "negative")
            }
            O::AccountCreate(o) => {
                check(is_valid_create_account_name(o.new_account_name.as_bytes()), "create name")?;
                name_ok(&o.new_account_name)?;
                name_ok(&o.creator)?;
                check(is_valid_domain_name(o.new_account_name.as_bytes(), o.creator.as_bytes()), "domain")?;
                asset_is(&o.fee, TOKEN_SYMBOL, "fee")?;
                asset_is(&o.delegation, SHARES_SYMBOL, "delegation")?;
                check(o.fee.amount.0 >= 0, "fee neg")?;
                check(o.delegation.amount.0 >= 0, "delegation neg")?;
                authority_validate(&o.master)?;
                authority_validate(&o.active)?;
                authority_validate(&o.regular)?;
                json_metadata_ok(&o.json_metadata)
            }
            O::AccountMetadata(o) => {
                name_ok(&o.account)?;
                check(!o.json_metadata.is_empty(), "empty")?;
                json_metadata_ok(&o.json_metadata)
            }
            O::ProposalCreate(o) => {
                name_ok(&o.author)?;
                check(!o.title.is_empty(), "title empty")?;
                check(o.title.len() < 256, "title long")?;
                check(is_utf8(&o.title), "title UTF8")?;
                check(!o.proposed_operations.is_empty(), "no ops")?;
                for w in &o.proposed_operations {
                    w.op.validate()?;
                }
                if !o.memo.is_empty() {
                    check(o.memo.len() < 4096, "memo long")?;
                    check(is_utf8(&o.memo), "memo UTF8")?;
                }
                Ok(())
            }
            O::ProposalUpdate(o) => {
                name_ok(&o.author)?;
                check(!o.title.is_empty(), "title empty")?;
                check(is_utf8(&o.title), "title UTF8")?;
                let empty = o.active_approvals_to_add.is_empty()
                    && o.active_approvals_to_remove.is_empty()
                    && o.master_approvals_to_add.is_empty()
                    && o.master_approvals_to_remove.is_empty()
                    && o.regular_approvals_to_add.is_empty()
                    && o.regular_approvals_to_remove.is_empty()
                    && o.key_approvals_to_add.is_empty()
                    && o.key_approvals_to_remove.is_empty();
                check(!empty, "nothing to update")?;
                let disjoint =
                    |add: &BTreeSet<AccountName>, rem: &BTreeSet<AccountName>| add.is_disjoint(rem);
                check(disjoint(&o.active_approvals_to_add, &o.active_approvals_to_remove), "add+remove")?;
                check(disjoint(&o.master_approvals_to_add, &o.master_approvals_to_remove), "add+remove")?;
                check(disjoint(&o.regular_approvals_to_add, &o.regular_approvals_to_remove), "add+remove")?;
                check(o.key_approvals_to_add.is_disjoint(&o.key_approvals_to_remove), "add+remove")
            }
            O::ProposalDelete(o) => {
                name_ok(&o.author)?;
                check(!o.title.is_empty(), "title empty")?;
                check(is_utf8(&o.title), "title UTF8")
            }
            O::ChainPropertiesUpdate(o) => {
                name_ok(&o.owner)?;
                chain_properties_init_validate(&o.props)
            }
            O::VersionedChainPropertiesUpdate(o) => {
                name_ok(&o.owner)?;
                versioned_properties_validate(&o.props)
            }
            O::CommitteeWorkerCreateRequest(o) => {
                check(!o.url.is_empty(), "url empty")?;
                check(o.url.len() < MAX_URL_LENGTH, "url long")?;
                check(o.required_amount_min.amount.0 >= 0, "min")?;
                asset_is(&o.required_amount_min, TOKEN_SYMBOL, "min symbol")?;
                check(o.required_amount_max.amount.0 > o.required_amount_min.amount.0, "max>min")?;
                asset_is(&o.required_amount_max, TOKEN_SYMBOL, "max symbol")?;
                check(o.duration >= COMMITTEE_MIN_DURATION, "duration min")?;
                check(o.duration <= COMMITTEE_MAX_DURATION, "duration max")
            }
            O::CommitteeWorkerCancelRequest(_) => Ok(()),
            O::CommitteeVoteRequest(o) => {
                check(i64::from(o.vote_percent) >= -PERCENT_100, "vote min")?;
                check(i64::from(o.vote_percent) <= PERCENT_100, "vote max")
            }
            O::CreateInvite(o) => {
                name_ok(&o.creator)?;
                asset_is(&o.balance, TOKEN_SYMBOL, "balance")?;
                check(o.balance.amount.0 > 0, "balance positive")
            }
            O::ClaimInviteBalance(o) => {
                name_ok(&o.initiator)?;
                name_ok(&o.receiver)
            }
            O::InviteRegistration(o) => {
                name_ok(&o.initiator)?;
                name_ok(&o.new_account_name)?;
                agent_name_ok(&o.new_account_name, &o.initiator)
            }
            O::UseInviteBalance(o) => {
                name_ok(&o.initiator)?;
                name_ok(&o.receiver)
            }
            O::Award(o) => {
                name_ok(&o.initiator)?;
                name_ok(&o.receiver)?;
                check(i64::from(o.energy) <= PERCENT_100, "energy")?;
                check(o.custom_sequence <= i64::MAX as u64, "seq")?;
                check(o.memo.len() < MAX_MEMO_LENGTH, "memo")?;
                check(is_utf8(&o.memo), "memo UTF8")?;
                beneficiaries_ok(&o.beneficiaries, false, false)
            }
            O::FixedAward(o) => {
                name_ok(&o.initiator)?;
                name_ok(&o.receiver)?;
                asset_is(&o.reward_amount, TOKEN_SYMBOL, "reward")?;
                check(o.reward_amount.amount.0 > 0, "reward positive")?;
                check(i64::from(o.max_energy) <= PERCENT_100, "energy")?;
                check(o.custom_sequence <= i64::MAX as u64, "seq")?;
                check(o.memo.len() < MAX_MEMO_LENGTH, "memo")?;
                check(is_utf8(&o.memo), "memo UTF8")?;
                beneficiaries_ok(&o.beneficiaries, false, false)
            }
            O::SetPaidSubscription(o) => {
                name_ok(&o.account)?;
                check(o.url.len() < MAX_MEMO_LENGTH, "url")?;
                check(is_utf8(&o.url), "url UTF8")?;
                check(o.levels <= PAID_SUBSCRIPTION_MAX_LEVEL, "levels")?;
                check(o.amount.symbol != SHARES_SYMBOL, "no SHARES")?;
                check(o.amount.amount.0 > 0, "amount")?;
                check(o.period > 0 && o.period <= PAID_SUBSCRIPTION_MAX_PERIOD, "period")
            }
            O::PaidSubscribe(o) => {
                name_ok(&o.subscriber)?;
                name_ok(&o.account)?;
                check(o.level <= PAID_SUBSCRIPTION_MAX_LEVEL, "level")?;
                check(o.amount.symbol != SHARES_SYMBOL, "no SHARES")?;
                check(o.amount.amount.0 > 0, "amount")?;
                check(o.period > 0 && o.period <= PAID_SUBSCRIPTION_MAX_PERIOD, "period")
            }
            O::SetAccountPrice(o) => {
                name_ok(&o.account)?;
                name_ok(&o.account_seller)?;
                asset_is(&o.account_offer_price, TOKEN_SYMBOL, "price")?;
                check(o.account_offer_price.amount.0 > 0, "price positive")
            }
            O::SetSubaccountPrice(o) => {
                name_ok(&o.account)?;
                name_ok(&o.subaccount_seller)?;
                asset_is(&o.subaccount_offer_price, TOKEN_SYMBOL, "price")?;
                check(o.subaccount_offer_price.amount.0 > 0, "price positive")
            }
            O::BuyAccount(o) => {
                name_ok(&o.buyer)?;
                name_ok(&o.account)?;
                asset_is(&o.account_offer_price, TOKEN_SYMBOL, "price")?;
                check(o.account_offer_price.amount.0 > 0, "price positive")?;
                asset_is(&o.tokens_to_shares, TOKEN_SYMBOL, "tokens")?;
                check(o.tokens_to_shares.amount.0 > 0, "tokens positive")
            }
            O::TargetAccountSale(o) => {
                name_ok(&o.account)?;
                name_ok(&o.account_seller)?;
                name_ok(&o.target_buyer)?;
                asset_is(&o.account_offer_price, TOKEN_SYMBOL, "price")?;
                check(o.account_offer_price.amount.0 > 0, "price positive")
            }
            O::SetRewardSharing(o) => {
                name_ok(&o.owner)?;
                check(o.sharing_rate <= VALIDATOR_MAX_SHARING_RATE, "sharing")
            }
            O::SetAgentPermission(o) => validate_agent_permission(o),
            O::PmOracleRegister(o) => {
                name_ok(&o.owner)?;
                asset_is(&o.insurance, TOKEN_SYMBOL, "insurance")?;
                check(o.insurance.amount.0 > 0, "insurance")?;
                asset_is(&o.fixed_fee, TOKEN_SYMBOL, "fixed_fee")?;
                check(o.fixed_fee.amount.0 >= 0, "fixed_fee")?;
                check(o.fee_percent <= 10000, "fee_percent")?;
                pm_utf8_cap(&o.rules_url, MAX_PM_PROFILE_URL_LEN)
            }
            O::PmOracleUpdate(o) => {
                name_ok(&o.owner)?;
                check(
                    o.insurance_delta.is_some()
                        || o.fee_percent.is_some()
                        || o.fixed_fee.is_some()
                        || o.rules_url.is_some(),
                    "change one",
                )?;
                if let Some(a) = &o.insurance_delta {
                    asset_is(a, TOKEN_SYMBOL, "insurance_delta")?;
                }
                if let Some(a) = &o.fixed_fee {
                    asset_is(a, TOKEN_SYMBOL, "fixed_fee")?;
                    check(a.amount.0 >= 0, "fixed_fee neg")?;
                }
                if let Some(p) = &o.fee_percent {
                    check(*p <= 10000, "fee_percent")?;
                }
                if let Some(u) = &o.rules_url {
                    pm_utf8_cap(u, MAX_PM_PROFILE_URL_LEN)?;
                }
                Ok(())
            }
            O::PmCreateMarket(o) => {
                name_ok(&o.creator)?;
                name_ok(&o.oracle)?;
                check(o.market_type == 0 || o.market_type == 1, "market_type")?;
                if o.market_type == 0 {
                    check(o.outcomes.len() == 2, "binary 2 outcomes")?;
                    check(o.lmsr_b.0 == 0, "lmsr_b 0")?;
                } else {
                    check(
                        o.outcomes.len() >= 3 && o.outcomes.len() <= MAX_PM_OUTCOMES_PER_MARKET,
                        "multi outcomes",
                    )?;
                    check(o.lmsr_b.0 > 0, "lmsr_b positive")?;
                    check(o.allow_instant_bet, "instant bet")?;
                }
                for label in &o.outcomes {
                    check(!label.is_empty(), "label empty")?;
                    pm_utf8_cap(label, MAX_PM_OUTCOME_LABEL_LEN)?;
                }
                pm_utf8_cap(&o.url, MAX_PM_MARKET_TITLE_LEN)?;
                asset_is(&o.liquidity, TOKEN_SYMBOL, "liquidity")?;
                check(o.liquidity.amount.0 > 0, "liquidity")?;
                check(o.result_expiration > o.betting_expiration, "expirations")?;
                check(
                    o.oracle_fee_percent <= 10000
                        && o.creator_fee_percent <= 10000
                        && o.liquidity_fee_percent <= 10000,
                    "fees",
                )?;
                check(
                    u32::from(o.oracle_fee_percent)
                        + u32::from(o.creator_fee_percent)
                        + u32::from(o.liquidity_fee_percent)
                        <= 10000,
                    "fee sum",
                )?;
                asset_is(&o.oracle_fixed_fee, TOKEN_SYMBOL, "oracle_fixed_fee")?;
                check(o.oracle_fixed_fee.amount.0 >= 0, "oracle_fixed_fee")?;
                check(o.endogeneity_tier >= 1 && o.endogeneity_tier <= 3, "tier")?;
                check(
                    o.dispute_penalty_percent >= -10000 && o.dispute_penalty_percent <= 10000,
                    "dispute_penalty",
                )?;
                check(o.dispute_mode == 0 || o.dispute_mode == 1, "dispute_mode")?;
                check(o.allow_instant_bet || o.allow_batch, "unbettable")?;
                if o.dispute_mode == 1 {
                    name_ok(&o.dispute_resolver)?;
                    check(o.dispute_resolver != o.oracle, "resolver!=oracle")?;
                    check(o.dispute_resolver != o.creator, "resolver!=creator")?;
                } else {
                    check(o.dispute_resolver == crate::types::AccountName::default(), "resolver empty")?;
                }
                Ok(())
            }
            O::PmOracleAcceptMarket(o) => {
                name_ok(&o.oracle)?;
                check(o.market_id >= 0, "market_id")?;
                check(o.oracle_fee_percent <= 10000, "fee")?;
                asset_is(&o.oracle_fixed_fee, TOKEN_SYMBOL, "fixed_fee")?;
                check(o.oracle_fixed_fee.amount.0 >= 0, "fixed_fee")
            }
            O::PmPlaceBet(o) => {
                name_ok(&o.account)?;
                check(o.market_id >= 0, "market_id")?;
                asset_is(&o.amount, TOKEN_SYMBOL, "amount")?;
                check(o.amount.amount.0 > 0, "amount positive")?;
                check(o.min_tokens.0 >= 0, "min_tokens")?;
                check(o.mode == 0 || o.mode == 1, "mode")?;
                check(o.side >= -1 && o.side <= 1, "side")?;
                check(o.outcome_index >= -1, "outcome")?;
                check((o.side >= 0) != (o.outcome_index >= 0), "one selector")
            }
            O::PmCommitBet(o) => {
                name_ok(&o.account)?;
                check(o.market_id >= 0, "market_id")?;
                check(o.commitment != crate::types::Sha256([0; 32]), "commitment")?;
                asset_is(&o.escrow_amount, TOKEN_SYMBOL, "escrow")?;
                check(o.escrow_amount.amount.0 > 0, "escrow positive")?;
                check(o.no_reveal_fee_percent <= 10000, "fee")
            }
            O::PmRevealBet(o) => {
                name_ok(&o.account)?;
                check(o.commit_id >= 0, "commit_id")?;
                asset_is(&o.amount, TOKEN_SYMBOL, "amount")?;
                check(o.amount.amount.0 > 0, "amount positive")?;
                check(o.min_tokens.0 >= 0, "min_tokens")?;
                check(o.side >= -1 && o.side <= 1, "side")?;
                check(o.outcome_index >= -1, "outcome")?;
                check((o.side >= 0) != (o.outcome_index >= 0), "one selector")?;
                pm_utf8_cap(&o.salt, MAX_PM_PROFILE_URL_LEN)
            }
            O::PmCancelBet(o) => {
                name_ok(&o.account)?;
                check(o.bet_id >= 0, "bet_id")?;
                check(o.min_return.0 >= 0, "min_return")
            }
            O::PmAddLiquidity(o) => {
                name_ok(&o.provider)?;
                check(o.market_id >= 0, "market_id")?;
                asset_is(&o.amount, TOKEN_SYMBOL, "amount")?;
                check(o.amount.amount.0 > 0, "amount positive")
            }
            O::PmWithdrawLiquidity(o) => {
                name_ok(&o.provider)?;
                check(o.liquidity_id >= 0, "liquidity_id")?;
                asset_is(&o.amount, TOKEN_SYMBOL, "amount")?;
                check(o.amount.amount.0 >= 0, "amount")
            }
            O::PmResolveMarket(o) => {
                name_ok(&o.oracle)?;
                check(o.market_id >= 0, "market_id")?;
                check(o.winning_outcome >= -1, "outcome")?;
                pm_utf8_cap(&o.decision_url, MAX_PM_DECISION_URL_LEN)?;
                pm_utf8_cap(&o.decision_reason, MAX_PM_DISPUTE_REASON_LEN)
            }
            O::PmNoContest(o) => {
                name_ok(&o.oracle)?;
                check(o.market_id >= 0, "market_id")?;
                pm_utf8_cap(&o.reason, MAX_PM_DISPUTE_REASON_LEN)
            }
            O::PmDisputeCreate(o) => {
                name_ok(&o.disputer)?;
                check(o.market_id >= 0, "market_id")?;
                check(o.proposed_outcome >= -1, "outcome")?;
                pm_utf8_cap(&o.reason, MAX_PM_DISPUTE_REASON_LEN)
            }
            O::PmDisputeVote(o) => {
                name_ok(&o.voter)?;
                check(o.market_id >= 0, "market_id")?;
                check(o.vote_outcome >= -1, "outcome")?;
                check(o.vote_percent >= -10000 && o.vote_percent <= 10000, "vote_percent")
            }
            O::PmDisputeResolve(o) => {
                name_ok(&o.resolver)?;
                check(o.market_id >= 0, "market_id")?;
                check(o.correct_outcome >= -1, "outcome")?;
                asset_is(&o.penalty_amount, TOKEN_SYMBOL, "penalty")?;
                check(o.penalty_amount.amount.0 >= 0, "penalty")
            }
            O::PmTransferPosition(o) => {
                name_ok(&o.from)?;
                name_ok(&o.to)?;
                check(o.from != o.to, "self")?;
                check(o.bet_id >= 0, "bet_id")?;
                check(o.amount.0 >= 0, "amount")?;
                pm_utf8_cap(&o.memo, MAX_PM_DISPUTE_REASON_LEN)
            }
            O::PmLazyDeposit(o) => {
                name_ok(&o.account)?;
                asset_is(&o.amount, TOKEN_SYMBOL, "amount")?;
                check(o.amount.amount.0 > 0, "amount positive")
            }
            O::PmLazyWithdraw(o) => {
                name_ok(&o.account)?;
                check(o.shares.0 >= 0, "shares")
            }
            O::PmLeverageOpen(o) => {
                name_ok(&o.account)?;
                check(o.outcome_index == 0 || o.outcome_index == 1, "outcome 0/1")?;
                check(o.collateral.symbol == TOKEN_SYMBOL, "collateral")?;
                check(o.loan.symbol == TOKEN_SYMBOL, "loan")?;
                check(o.collateral.amount.0 > 0, "collateral positive")?;
                check(o.loan.amount.0 > 0, "loan positive")?;
                check(o.min_tokens.0 >= 0, "min_tokens")?;
                check(o.max_slippage_percent <= 100, "slippage")
            }
            O::PmLeverageClose(o) => {
                name_ok(&o.account)?;
                check(o.min_return.0 >= 0, "min_return")
            }
            O::PmLeverageConvert(o) => {
                name_ok(&o.account)?;
                check(o.conversion_profit_cost <= 100, "cost")
            }
            O::PmDisputeOracleRespond(o) => {
                name_ok(&o.oracle)?;
                check(o.market_id >= 0, "market_id")?;
                check(!o.response.is_empty(), "response empty")?;
                pm_utf8_cap(&o.response, MAX_PM_DISPUTE_REASON_LEN)
            }
            O::PmUnban(o) => {
                name_ok(&o.resolver)?;
                name_ok(&o.target)?;
                check(o.unban_oracle || o.unban_creator, "nothing to unban")
            }
            // Virtual operations are handled by the early return above.
            _ => fail("this is a virtual operation"),
        }
    }

    /// Accumulates the accounts/authorities whose approval this operation needs.
    pub fn required_authorities(&self, out: &mut RequiredAuthorities) {
        use Operation as O;
        match self {
            O::Vote(o) => out.regular(&o.voter),
            O::Content(o) => out.regular(&o.author),
            O::DeleteContent(o) => out.regular(&o.author),
            O::AccountMetadata(o) => out.regular(&o.account),
            O::Transfer(o) => {
                if o.amount.symbol == SHARES_SYMBOL {
                    out.master(&o.from);
                } else {
                    out.active(&o.from);
                }
            }
            O::TransferToVesting(o) => out.active(&o.from),
            O::WithdrawVesting(o) => out.active(&o.account),
            O::AccountUpdate(o) => {
                if o.master.is_some() {
                    out.master(&o.account);
                } else {
                    out.active(&o.account);
                }
            }
            O::ValidatorUpdate(o) => out.active(&o.owner),
            O::ChainPropertiesUpdate(o) => out.active(&o.owner),
            O::VersionedChainPropertiesUpdate(o) => out.active(&o.owner),
            O::AccountValidatorVote(o) => out.active(&o.account),
            O::AccountValidatorProxy(o) => out.active(&o.account),
            O::SetWithdrawVestingRoute(o) => out.active(&o.from_account),
            O::Custom(o) => {
                for a in &o.required_active_auths {
                    out.active(a);
                }
                for a in &o.required_regular_auths {
                    out.regular(a);
                }
            }
            O::EscrowTransfer(o) => out.active(&o.from),
            O::EscrowApprove(o) => out.active(&o.who),
            O::EscrowDispute(o) => out.active(&o.who),
            O::EscrowRelease(o) => out.active(&o.who),
            O::RequestAccountRecovery(o) => out.active(&o.recovery_account),
            O::RecoverAccount(o) => {
                out.other.push(o.new_master_authority.clone());
                out.other.push(o.recent_master_authority.clone());
            }
            O::ChangeRecoveryAccount(o) => out.master(&o.account_to_recover),
            O::DelegateVestingShares(o) => out.active(&o.delegator),
            O::AccountCreate(o) => out.active(&o.creator),
            O::CreateInvite(o) => out.active(&o.creator),
            O::ClaimInviteBalance(o) => out.active(&o.initiator),
            O::UseInviteBalance(o) => out.active(&o.initiator),
            O::InviteRegistration(o) => out.active(&o.initiator),
            O::Award(o) => out.regular(&o.initiator),
            O::FixedAward(o) => out.regular(&o.initiator),
            O::SetPaidSubscription(o) => out.active(&o.account),
            O::PaidSubscribe(o) => out.active(&o.subscriber),
            O::SetAccountPrice(o) => out.master(&o.account),
            O::SetSubaccountPrice(o) => out.master(&o.account),
            O::TargetAccountSale(o) => out.master(&o.account),
            O::BuyAccount(o) => out.active(&o.buyer),
            O::SetRewardSharing(o) => out.active(&o.owner),
            O::CommitteeWorkerCreateRequest(o) => out.regular(&o.creator),
            O::CommitteeWorkerCancelRequest(o) => out.regular(&o.creator),
            O::CommitteeVoteRequest(o) => out.regular(&o.voter),
            O::ProposalCreate(o) => out.active(&o.author),
            O::ProposalDelete(o) => out.active(&o.requester),
            O::ProposalUpdate(o) => {
                for s in [&o.active_approvals_to_add, &o.active_approvals_to_remove] {
                    for a in s {
                        out.active(a);
                    }
                }
                for s in [&o.master_approvals_to_add, &o.master_approvals_to_remove] {
                    for a in s {
                        out.master(a);
                    }
                }
                for s in [&o.regular_approvals_to_add, &o.regular_approvals_to_remove] {
                    for a in s {
                        out.regular(a);
                    }
                }
                let mut auth = Authority::default();
                for k in o.key_approvals_to_add.iter().chain(o.key_approvals_to_remove.iter()) {
                    auth.key_auths.insert(*k, 1);
                }
                if !auth.key_auths.is_empty() {
                    auth.weight_threshold = auth.key_auths.len() as u32;
                    out.other.push(auth);
                }
            }
            O::SetAgentPermission(o) => out.active(&o.account),
            O::PmOracleRegister(o) => out.active(&o.owner),
            O::PmOracleUpdate(o) => out.active(&o.owner),
            O::PmCreateMarket(o) => out.active(&o.creator),
            O::PmOracleAcceptMarket(o) => out.active(&o.oracle),
            O::PmPlaceBet(o) => out.active(&o.account),
            O::PmCommitBet(o) => out.active(&o.account),
            O::PmRevealBet(o) => out.active(&o.account),
            O::PmCancelBet(o) => out.active(&o.account),
            O::PmAddLiquidity(o) => out.active(&o.provider),
            O::PmWithdrawLiquidity(o) => out.active(&o.provider),
            O::PmResolveMarket(o) => out.active(&o.oracle),
            O::PmNoContest(o) => out.active(&o.oracle),
            O::PmDisputeCreate(o) => out.active(&o.disputer),
            O::PmDisputeVote(o) => out.regular(&o.voter),
            O::PmDisputeResolve(o) => out.active(&o.resolver),
            O::PmTransferPosition(o) => out.active(&o.from),
            O::PmLazyDeposit(o) => out.active(&o.account),
            O::PmLazyWithdraw(o) => out.active(&o.account),
            O::PmLeverageOpen(o) => out.active(&o.account),
            O::PmLeverageClose(o) => out.active(&o.account),
            O::PmLeverageConvert(o) => out.active(&o.account),
            O::PmDisputeOracleRespond(o) => out.active(&o.oracle),
            O::PmUnban(o) => out.active(&o.resolver),
            // Virtual operations require no authority.
            _ => {}
        }
    }
}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct RequiredAuthorities {
    pub active: BTreeSet<AccountName>,
    pub master: BTreeSet<AccountName>,
    pub regular: BTreeSet<AccountName>,
    pub other: Vec<Authority>,
}

impl RequiredAuthorities {
    fn active(&mut self, n: &AccountName) {
        self.active.insert(*n);
    }
    fn master(&mut self, n: &AccountName) {
        self.master.insert(*n);
    }
    fn regular(&mut self, n: &AccountName) {
        self.regular.insert(*n);
    }
}

fn authority_validate(a: &Authority) -> R {
    for (name, _) in a.account_auths.iter() {
        check(is_valid_account_name(name.0.as_bytes()), "invalid auth name")?;
    }
    Ok(())
}

/// An authority no set of keys can satisfy: threshold above the total of all weights.
fn authority_impossible(a: &Authority) -> bool {
    let total: u64 = a
        .account_auths
        .values()
        .map(|w| u64::from(*w))
        .chain(a.key_auths.values().map(|w| u64::from(*w)))
        .sum();
    u64::from(a.weight_threshold) > total
}

fn validate_agent_permission(o: &crate::operations::agent::SetAgentPermission) -> R {
    name_ok(&o.account)?;
    let label = &o.agent_name;
    check(!label.is_empty(), "agent_name empty")?;
    check(
        label.iter().all(|&c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_' || c == b'-'),
        "agent_name charset",
    )?;
    check(label.len() <= 32, "agent_name too long")?;
    if !o.operations.is_empty() || !o.addons.is_empty() {
        check(o.agent_key != PublicKey([0; 33]), "agent_key required")?;
    }
    check(o.addons.len() <= AGENT_MAX_ADDONS, "too many addons")?;
    for a in &o.addons {
        check(!a.is_empty(), "empty addon")?;
        check(a.len() <= AGENT_MAX_ADDON_LEN, "addon too long")?;
        check(!a.contains(&b','), "addon comma")?;
    }
    for raw in &o.operations {
        check(!raw.is_empty(), "empty operation name")?;
        check(raw.len() <= AGENT_MAX_OPERATION_NAME_LEN, "operation name too long")?;
        let text = std::str::from_utf8(raw).map_err(|_| ValidateError("operation name charset".into()))?;
        check(
            text.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_'),
            "operation name charset",
        )?;
        check(resolve_name(text) == text, "legacy alias")?;
        check(!NEVER_DELEGABLE.contains(&text), "not delegable")?;
        check(is_broadcastable_operation(text), "unknown or non-broadcastable")?;
    }
    Ok(())
}

const NEVER_DELEGABLE: &[&str] = &[
    "set_agent_permission",
    "proposal_update",
    "account_update",
    "recover_account",
    "change_recovery_account",
    "set_account_price",
    "set_subaccount_price",
    "target_account_sale",
];

/// A wire name that some non-virtual operation answers to.
fn is_broadcastable_operation(name: &str) -> bool {
    Operation::NAMES.iter().position(|&n| n == name).is_some_and(|i| !is_virtual_id(i as u32))
}

impl Transaction {
    pub fn validate(&self) -> R {
        check(!self.operations.is_empty(), "a transaction must have at least one operation")?;
        for op in &self.operations {
            op.validate()?;
        }
        Ok(())
    }

    pub fn required_authorities(&self) -> RequiredAuthorities {
        let mut out = RequiredAuthorities::default();
        for op in &self.operations {
            op.required_authorities(&mut out);
        }
        out
    }
}

// --- fc::json::is_valid (legacy parser), ported iteratively ---

/// True if the bytes are one complete JSON value (by fc's permissive legacy grammar) and nothing
/// follows. Iterative: a pathological input (deep nesting, a NUL inside a container) returns false
/// instead of overflowing the stack or looping forever as the C++ recursive parser does.
pub fn json_is_valid(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }
    let mut p = Json { b: bytes, i: 0 };
    if p.value().is_err() {
        return false;
    }
    p.i >= p.b.len() // trailing content (including whitespace) is invalid, as in C++
}

#[derive(Clone, Copy)]
enum Container {
    Array,
    Object,
}

struct Json<'a> {
    b: &'a [u8],
    i: usize,
}

impl Json<'_> {
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }
    fn get(&mut self) -> Option<u8> {
        let c = self.peek();
        if c.is_some() {
            self.i += 1;
        }
        c
    }
    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1;
        }
    }

    fn value(&mut self) -> Result<(), ()> {
        let mut stack: Vec<Container> = Vec::new();
        let mut need_value = true;
        loop {
            if need_value {
                self.skip_ws();
                match self.peek() {
                    None => return Err(()),
                    Some(b'"') => self.string()?,
                    Some(b'{') => {
                        self.get();
                        stack.push(Container::Object);
                        need_value = false;
                        continue;
                    }
                    Some(b'[') => {
                        self.get();
                        stack.push(Container::Array);
                        need_value = false;
                        continue;
                    }
                    Some(c) if c == b'-' || c == b'.' || c.is_ascii_digit() => self.number()?,
                    Some(b'n' | b't' | b'f') => self.token()?,
                    Some(0) => {
                        // A NUL makes the C++ parser return null without consuming; inside a
                        // container that is an infinite loop there. Reject to terminate.
                        if !stack.is_empty() {
                            return Err(());
                        }
                    }
                    Some(_) => return Err(()),
                }
                need_value = false;
            }
            match stack.last() {
                None => return Ok(()),
                Some(Container::Array) => loop {
                    match self.peek() {
                        None => return Err(()),
                        Some(b']') => {
                            self.get();
                            stack.pop();
                            break;
                        }
                        Some(b',') => {
                            self.get();
                        }
                        Some(b' ' | b'\t' | b'\n' | b'\r') => self.skip_ws(),
                        Some(_) => {
                            need_value = true;
                            break;
                        }
                    }
                },
                Some(Container::Object) => loop {
                    match self.peek() {
                        None => return Err(()),
                        Some(b'}') => {
                            self.get();
                            stack.pop();
                            break;
                        }
                        Some(b',') => {
                            self.get();
                        }
                        Some(b' ' | b'\t' | b'\n' | b'\r') => self.skip_ws(),
                        Some(_) => {
                            self.string()?; // key must be a quoted string
                            self.skip_ws();
                            if self.peek() != Some(b':') {
                                return Err(());
                            }
                            self.get();
                            need_value = true;
                            break;
                        }
                    }
                },
            }
        }
    }

    fn string(&mut self) -> Result<(), ()> {
        if self.peek() != Some(b'"') {
            return Err(());
        }
        self.get();
        loop {
            match self.peek() {
                Some(b'\\') => self.parse_escape(),
                Some(4) => return Err(()),
                Some(b'"') => {
                    self.get();
                    return Ok(());
                }
                None => return Err(()),
                Some(_) => {
                    self.get();
                }
            }
        }
    }

    /// Only \t \n \r \\ decode; any other escaped char is taken literally (as fc does).
    fn parse_escape(&mut self) {
        self.get(); // the backslash
        self.get(); // the escaped char (or nothing at EOF)
    }

    fn number(&mut self) -> Result<(), ()> {
        let start = self.i;
        let mut dot = false;
        let mut neg = false;
        if self.peek() == Some(b'-') {
            neg = true;
            self.get();
        }
        loop {
            match self.peek() {
                Some(b'.') => {
                    if dot {
                        return Err(());
                    }
                    dot = true;
                    self.get();
                }
                Some(c) if c.is_ascii_digit() => {
                    self.get();
                }
                Some(c) if c.is_ascii_alphabetic() => {
                    // a letter turns the number into an unquoted string (fc is permissive)
                    self.string_from_token();
                    return Ok(());
                }
                _ => break,
            }
        }
        let s = &self.b[start..self.i];
        if s == b"-." || s == b"." {
            return Err(());
        }
        let text = std::str::from_utf8(s).map_err(|_| ())?;
        if dot {
            let v: f64 = text.parse().map_err(|_| ())?;
            if v.is_finite() { Ok(()) } else { Err(()) }
        } else if neg {
            text.parse::<i64>().map(|_| ()).map_err(|_| ())
        } else {
            text.parse::<u64>().map(|_| ()).map_err(|_| ())
        }
    }

    fn token(&mut self) -> Result<(), ()> {
        let start = self.i;
        let mut eof = false;
        loop {
            match self.peek() {
                Some(b'n' | b'u' | b'l' | b't' | b'r' | b'e' | b'f' | b'a' | b's') => {
                    self.get();
                }
                None => {
                    eof = true;
                    break;
                }
                Some(_) => break,
            }
        }
        match &self.b[start..self.i] {
            b"null" | b"true" | b"false" => Ok(()),
            s => {
                if eof {
                    if s.is_empty() { Err(()) } else { Ok(()) }
                } else {
                    self.string_from_token();
                    Ok(())
                }
            }
        }
    }

    fn string_from_token(&mut self) {
        loop {
            match self.peek() {
                Some(b'\\') => self.parse_escape(),
                Some(b'\t' | b' ' | 0 | b'\n') => {
                    self.get();
                    return;
                }
                Some(c) if c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.' | b':' | b'/') => {
                    self.get();
                }
                _ => return,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::{Operation, virtual_ops};

    #[test]
    fn virtual_ops_never_validate() {
        let op = Operation::Hardfork(virtual_ops::Hardfork { hardfork_id: 18 });
        assert!(op.validate().is_err());
        assert!(op.is_virtual());
    }

    #[test]
    fn empty_transaction_is_invalid() {
        let tx = Transaction {
            ref_block_num: 0,
            ref_block_prefix: 0,
            expiration: crate::types::TimePointSec(0),
            operations: Vec::new(),
            extensions: Default::default(),
        };
        assert!(tx.validate().is_err());
    }

    #[test]
    fn account_name_rules() {
        // Each case is pinned by a C++ vector line (a transfer whose `from` is that name).
        for (name, ok) in [
            ("ab", true),
            ("a", false),
            ("1ab", false),
            ("ab-", false),
            ("Ab", false),
            ("a_b", false),
            ("ab.c", false),
            ("ab..cd", false),
            (".ab", false),
            ("ab.", false),
            ("a1", true),
            ("abc.defg", true),
        ] {
            assert_eq!(is_valid_account_name(name.as_bytes()), ok, "{name}");
        }
    }

    #[test]
    fn transfer_to_vesting_to_nonzero_after_nul_is_rejected() {
        // C++ compares the whole account_name_type to default (`to != account_name_type()`),
        // not the text up to the first NUL. `to` = "\0x" has non-zero storage, so C++ runs
        // validate_account_name("") and rejects. Rust must match, not accept via is_empty().
        let to: crate::types::AccountName = crate::raw::from_bytes(&[2, 0, b'x']).unwrap();
        let op = Operation::TransferToVesting(crate::operations::chain::TransferToVesting {
            from: crate::types::AccountName::new("alice").unwrap(),
            to,
            amount: crate::asset::Asset::viz(1000),
        });
        assert!(op.validate().is_err());
    }

    #[test]
    fn json_is_valid_basics() {
        for good in [r#"{}"#, r#"[]"#, r#"{"a":[1,2,3]}"#, r#""x""#, "123", "-5", "1.5", "true", "null"] {
            assert!(json_is_valid(good.as_bytes()), "{good}");
        }
        for bad in ["", "{", "[1,2", r#"{"a":}"#, "1 2", "  "] {
            assert!(!json_is_valid(bad.as_bytes()), "{bad}");
        }
        // A deeply nested input must terminate (no stack overflow) and be rejected here.
        let deep = "[".repeat(100_000);
        assert!(!json_is_valid(deep.as_bytes()));
    }
}
