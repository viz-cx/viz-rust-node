//! Everything the chain knows at one block.

use crate::json::exact;
use crate::objects::*;
use crate::table::{One, Table};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use viz_protocol::{BlockId, SignedBlock};

/// Its JSON is the `state` of a C++ snapshot: these sections, in this order.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub dynamic_global_property: One<DynamicGlobalProperty>,
    pub validator_schedule: One<ValidatorSchedule>,
    pub hardfork_property: One<HardforkProperty>,
    pub account: Table<Account>,
    pub account_authority: Table<AccountAuthority>,
    pub validator: Table<Validator>,
    pub validator_vote: Table<ValidatorVote>,
    pub block_summary: Table<BlockSummary>,
    pub content: Table<Content>,
    pub content_vote: Table<ContentVote>,
    pub block_post_validation: Table<ValidatorConfirmation>,
    pub transaction: Table<TransactionRecord>,
    pub vesting_delegation: Table<VestingDelegation>,
    pub vesting_delegation_expiration: Table<VestingDelegationExpiration>,
    pub fix_vesting_delegation: Table<FixVestingDelegation>,
    pub withdraw_vesting_route: Table<WithdrawVestingRoute>,
    pub escrow: Table<Escrow>,
    pub proposal: Table<Proposal>,
    pub required_approval: Table<RequiredApproval>,
    pub committee_request: Table<CommitteeRequest>,
    pub committee_vote: Table<CommitteeVote>,
    pub invite: Table<Invite>,
    pub award_shares_expire: Table<AwardSharesExpire>,
    pub paid_subscription: Table<PaidSubscription>,
    pub paid_subscribe: Table<PaidSubscribe>,
    pub validator_penalty_expire: Table<ValidatorPenaltyExpire>,
    pub content_type: Table<ContentType>,
    pub account_metadata: Table<AccountMetadata>,
    pub master_authority_history: Table<MasterAuthorityHistory>,
    pub account_recovery_request: Table<AccountRecoveryRequest>,
    pub change_recovery_account_request: Table<ChangeRecoveryAccountRequest>,
    pub pm_oracle: Table<PmOracle>,
    pub pm_market: Table<PmMarket>,
    pub pm_outcome: Table<PmOutcome>,
    pub pm_bet: Table<PmBet>,
    pub pm_liquidity: Table<PmLiquidity>,
    pub pm_commit: Table<PmCommit>,
    pub pm_dispute: Table<PmDispute>,
    pub pm_dispute_vote: Table<PmDisputeVote>,
    pub agent_permission: Table<AgentPermission>,
    pub key_history: Table<KeyHistory>,
    pub pm_lazy_pool: Table<PmLazyPool>,
    pub pm_lazy_deposit: Table<PmLazyDeposit>,
    pub pm_lazy_allocation: Table<PmLazyAllocation>,
    pub pm_leverage_position: Table<PmLeveragePosition>,
    pub pm_lazy_withdraw_request: Table<PmLazyWithdrawRequest>,
    pub pm_deferred_claim: Table<PmDeferredClaim>,
    pub pm_settlement: Table<PmSettlement>,
    pub pm_creator_ban: Table<PmCreatorBan>,
    /// Titles and tags of markets, which some nodes add. Not consensus state, so it is dropped.
    #[serde(rename = "pm_market_meta", default, skip_serializing)]
    _pm_market_meta: IgnoredAny,
    /// The block this state is the result of.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "exact")]
    pub fork_db_head_block: Option<SignedBlock>,
}

impl State {
    /// How many objects each section holds, as in the header of a snapshot.
    pub fn object_counts(&self) -> BTreeMap<&'static str, u32> {
        let counts = [
            ("dynamic_global_property", 1),
            ("validator_schedule", 1),
            ("hardfork_property", 1),
            ("account", self.account.len()),
            ("account_authority", self.account_authority.len()),
            ("validator", self.validator.len()),
            ("validator_vote", self.validator_vote.len()),
            ("block_summary", self.block_summary.len()),
            ("content", self.content.len()),
            ("content_vote", self.content_vote.len()),
            ("block_post_validation", self.block_post_validation.len()),
            ("transaction", self.transaction.len()),
            ("vesting_delegation", self.vesting_delegation.len()),
            ("vesting_delegation_expiration", self.vesting_delegation_expiration.len()),
            ("fix_vesting_delegation", self.fix_vesting_delegation.len()),
            ("withdraw_vesting_route", self.withdraw_vesting_route.len()),
            ("escrow", self.escrow.len()),
            ("proposal", self.proposal.len()),
            ("required_approval", self.required_approval.len()),
            ("committee_request", self.committee_request.len()),
            ("committee_vote", self.committee_vote.len()),
            ("invite", self.invite.len()),
            ("award_shares_expire", self.award_shares_expire.len()),
            ("paid_subscription", self.paid_subscription.len()),
            ("paid_subscribe", self.paid_subscribe.len()),
            ("validator_penalty_expire", self.validator_penalty_expire.len()),
            ("content_type", self.content_type.len()),
            ("account_metadata", self.account_metadata.len()),
            ("master_authority_history", self.master_authority_history.len()),
            ("account_recovery_request", self.account_recovery_request.len()),
            ("change_recovery_account_request", self.change_recovery_account_request.len()),
            ("pm_oracle", self.pm_oracle.len()),
            ("pm_market", self.pm_market.len()),
            ("pm_outcome", self.pm_outcome.len()),
            ("pm_bet", self.pm_bet.len()),
            ("pm_liquidity", self.pm_liquidity.len()),
            ("pm_commit", self.pm_commit.len()),
            ("pm_dispute", self.pm_dispute.len()),
            ("pm_dispute_vote", self.pm_dispute_vote.len()),
            ("agent_permission", self.agent_permission.len()),
            ("key_history", self.key_history.len()),
            ("pm_lazy_pool", self.pm_lazy_pool.len()),
            ("pm_lazy_deposit", self.pm_lazy_deposit.len()),
            ("pm_lazy_allocation", self.pm_lazy_allocation.len()),
            ("pm_leverage_position", self.pm_leverage_position.len()),
            ("pm_lazy_withdraw_request", self.pm_lazy_withdraw_request.len()),
            ("pm_deferred_claim", self.pm_deferred_claim.len()),
            ("pm_settlement", self.pm_settlement.len()),
            ("pm_creator_ban", self.pm_creator_ban.len()),
        ];
        counts.into_iter().map(|(name, count)| (name, count as u32)).collect()
    }

    /// What C++ changes in a state it has just imported: the head block becomes irreversible, and a
    /// validator whose penalty has no expiry record is forgiven.
    pub fn apply_snapshot_bootstrap(&mut self) {
        let dgp = &mut self.dynamic_global_property.0;
        dgp.last_irreversible_block_num = dgp.head_block_number;
        dgp.last_irreversible_block_id = BlockId::default();
        dgp.last_irreversible_block_ref_num = 0;
        dgp.last_irreversible_block_ref_prefix = 0;

        let expiring: BTreeSet<_> =
            self.validator_penalty_expire.iter().map(|expire| expire.validator).collect();
        for validator in self.validator.iter_mut() {
            if validator.penalty_percent > 0 && !expiring.contains(&validator.owner) {
                validator.penalty_percent = 0;
                validator.counted_votes = validator.votes;
            }
        }
    }
}
