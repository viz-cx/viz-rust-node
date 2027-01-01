//! The 107 operations a transaction or the chain itself can carry.

pub mod account_sale;
pub mod agent;
pub mod chain;
pub mod committee;
pub mod invite;
pub mod pm;
pub mod properties;
pub mod proposal;
pub mod subscription;
pub mod virtual_ops;

use crate::variant::{StaticVariant, static_variant};

static_variant! {
    /// In C++ order: the index is the operation id on the wire.
    Operation {
        Vote(chain::Vote) = "vote",
        Content(chain::Content) = "content",
        Transfer(chain::Transfer) = "transfer",
        TransferToVesting(chain::TransferToVesting) = "transfer_to_vesting",
        WithdrawVesting(chain::WithdrawVesting) = "withdraw_vesting",
        AccountUpdate(chain::AccountUpdate) = "account_update",
        ValidatorUpdate(chain::ValidatorUpdate) = "validator_update",
        AccountValidatorVote(chain::AccountValidatorVote) = "account_validator_vote",
        AccountValidatorProxy(chain::AccountValidatorProxy) = "account_validator_proxy",
        DeleteContent(chain::DeleteContent) = "delete_content",
        Custom(chain::Custom) = "custom",
        SetWithdrawVestingRoute(chain::SetWithdrawVestingRoute) = "set_withdraw_vesting_route",
        RequestAccountRecovery(chain::RequestAccountRecovery) = "request_account_recovery",
        RecoverAccount(chain::RecoverAccount) = "recover_account",
        ChangeRecoveryAccount(chain::ChangeRecoveryAccount) = "change_recovery_account",
        EscrowTransfer(chain::EscrowTransfer) = "escrow_transfer",
        EscrowDispute(chain::EscrowDispute) = "escrow_dispute",
        EscrowRelease(chain::EscrowRelease) = "escrow_release",
        EscrowApprove(chain::EscrowApprove) = "escrow_approve",
        DelegateVestingShares(chain::DelegateVestingShares) = "delegate_vesting_shares",
        AccountCreate(chain::AccountCreate) = "account_create",
        AccountMetadata(chain::AccountMetadata) = "account_metadata",
        ProposalCreate(proposal::ProposalCreate) = "proposal_create",
        ProposalUpdate(proposal::ProposalUpdate) = "proposal_update",
        ProposalDelete(proposal::ProposalDelete) = "proposal_delete",
        ChainPropertiesUpdate(chain::ChainPropertiesUpdate) = "chain_properties_update",
        AuthorReward(virtual_ops::AuthorReward) = "author_reward",
        CurationReward(virtual_ops::CurationReward) = "curation_reward",
        ContentReward(virtual_ops::ContentReward) = "content_reward",
        FillVestingWithdraw(virtual_ops::FillVestingWithdraw) = "fill_vesting_withdraw",
        ShutdownValidator(virtual_ops::ShutdownValidator) = "shutdown_validator",
        Hardfork(virtual_ops::Hardfork) = "hardfork",
        ContentPayoutUpdate(virtual_ops::ContentPayoutUpdate) = "content_payout_update",
        ContentBenefactorReward(virtual_ops::ContentBenefactorReward) = "content_benefactor_reward",
        ReturnVestingDelegation(virtual_ops::ReturnVestingDelegation) = "return_vesting_delegation",
        CommitteeWorkerCreateRequest(committee::CommitteeWorkerCreateRequest) = "committee_worker_create_request",
        CommitteeWorkerCancelRequest(committee::CommitteeWorkerCancelRequest) = "committee_worker_cancel_request",
        CommitteeVoteRequest(committee::CommitteeVoteRequest) = "committee_vote_request",
        CommitteeCancelRequest(virtual_ops::CommitteeCancelRequest) = "committee_cancel_request",
        CommitteeApproveRequest(virtual_ops::CommitteeApproveRequest) = "committee_approve_request",
        CommitteePayoutRequest(virtual_ops::CommitteePayoutRequest) = "committee_payout_request",
        CommitteePayRequest(virtual_ops::CommitteePayRequest) = "committee_pay_request",
        ValidatorReward(virtual_ops::ValidatorReward) = "validator_reward",
        CreateInvite(invite::CreateInvite) = "create_invite",
        ClaimInviteBalance(invite::ClaimInviteBalance) = "claim_invite_balance",
        InviteRegistration(invite::InviteRegistration) = "invite_registration",
        VersionedChainPropertiesUpdate(chain::VersionedChainPropertiesUpdate) = "versioned_chain_properties_update",
        Award(chain::Award) = "award",
        ReceiveAward(virtual_ops::ReceiveAward) = "receive_award",
        BenefactorAward(virtual_ops::BenefactorAward) = "benefactor_award",
        SetPaidSubscription(subscription::SetPaidSubscription) = "set_paid_subscription",
        PaidSubscribe(subscription::PaidSubscribe) = "paid_subscribe",
        PaidSubscriptionAction(virtual_ops::PaidSubscriptionAction) = "paid_subscription_action",
        CancelPaidSubscription(virtual_ops::CancelPaidSubscription) = "cancel_paid_subscription",
        SetAccountPrice(account_sale::SetAccountPrice) = "set_account_price",
        SetSubaccountPrice(account_sale::SetSubaccountPrice) = "set_subaccount_price",
        BuyAccount(account_sale::BuyAccount) = "buy_account",
        AccountSale(virtual_ops::AccountSale) = "account_sale",
        UseInviteBalance(invite::UseInviteBalance) = "use_invite_balance",
        ExpireEscrowRatification(virtual_ops::ExpireEscrowRatification) = "expire_escrow_ratification",
        FixedAward(chain::FixedAward) = "fixed_award",
        TargetAccountSale(account_sale::TargetAccountSale) = "target_account_sale",
        Bid(virtual_ops::Bid) = "bid",
        Outbid(virtual_ops::Outbid) = "outbid",
        SetRewardSharing(chain::SetRewardSharing) = "set_reward_sharing",
        StakeholderReward(virtual_ops::StakeholderReward) = "stakeholder_reward",
        PmOracleRegister(pm::PmOracleRegister) = "pm_oracle_register",
        PmOracleUpdate(pm::PmOracleUpdate) = "pm_oracle_update",
        PmCreateMarket(pm::PmCreateMarket) = "pm_create_market",
        PmOracleAcceptMarket(pm::PmOracleAcceptMarket) = "pm_oracle_accept_market",
        PmPlaceBet(pm::PmPlaceBet) = "pm_place_bet",
        PmCommitBet(pm::PmCommitBet) = "pm_commit_bet",
        PmRevealBet(pm::PmRevealBet) = "pm_reveal_bet",
        PmCancelBet(pm::PmCancelBet) = "pm_cancel_bet",
        PmAddLiquidity(pm::PmAddLiquidity) = "pm_add_liquidity",
        PmWithdrawLiquidity(pm::PmWithdrawLiquidity) = "pm_withdraw_liquidity",
        PmResolveMarket(pm::PmResolveMarket) = "pm_resolve_market",
        PmNoContest(pm::PmNoContest) = "pm_no_contest",
        PmDisputeCreate(pm::PmDisputeCreate) = "pm_dispute_create",
        PmDisputeVote(pm::PmDisputeVote) = "pm_dispute_vote",
        PmDisputeResolve(pm::PmDisputeResolve) = "pm_dispute_resolve",
        PmTransferPosition(pm::PmTransferPosition) = "pm_transfer_position",
        PmLazyDeposit(pm::PmLazyDeposit) = "pm_lazy_deposit",
        PmLazyWithdraw(pm::PmLazyWithdraw) = "pm_lazy_withdraw",
        PmBatchSettle(virtual_ops::PmBatchSettle) = "pm_batch_settle",
        PmCommitForfeit(virtual_ops::PmCommitForfeit) = "pm_commit_forfeit",
        PmAutoPayout(virtual_ops::PmAutoPayout) = "pm_auto_payout",
        PmDisputeFinalize(virtual_ops::PmDisputeFinalize) = "pm_dispute_finalize",
        PmDisputeAutoClose(virtual_ops::PmDisputeAutoClose) = "pm_dispute_auto_close",
        PmOracleMissedPenalty(virtual_ops::PmOracleMissedPenalty) = "pm_oracle_missed_penalty",
        PmLazyRecall(virtual_ops::PmLazyRecall) = "pm_lazy_recall",
        PmLeverageOpen(pm::PmLeverageOpen) = "pm_leverage_open",
        PmLeverageClose(pm::PmLeverageClose) = "pm_leverage_close",
        PmLeverageConvert(pm::PmLeverageConvert) = "pm_leverage_convert",
        PmLeverageLiquidate(virtual_ops::PmLeverageLiquidate) = "pm_leverage_liquidate",
        PmLeverageResolve(virtual_ops::PmLeverageResolve) = "pm_leverage_resolve",
        PmMarketAccepted(virtual_ops::PmMarketAccepted) = "pm_market_accepted",
        PmPayout(virtual_ops::PmPayout) = "pm_payout",
        PmDisputeOracleRespond(pm::PmDisputeOracleRespond) = "pm_dispute_oracle_respond",
        PmUnban(pm::PmUnban) = "pm_unban",
        PmBanExpired(virtual_ops::PmBanExpired) = "pm_ban_expired",
        PmMarketExpired(virtual_ops::PmMarketExpired) = "pm_market_expired",
        PmDisputeOpened(virtual_ops::PmDisputeOpened) = "pm_dispute_opened",
        PmEarlyExitClaimPaid(virtual_ops::PmEarlyExitClaimPaid) = "pm_early_exit_claim_paid",
        PmLpPayout(virtual_ops::PmLpPayout) = "pm_lp_payout",
        SetAgentPermission(agent::SetAgentPermission) = "set_agent_permission",
        ValidatorEquivocation(virtual_ops::ValidatorEquivocation) = "validator_equivocation",
    }
}

impl Operation {
    pub fn id(&self) -> u8 {
        self.which() as u8
    }

    /// The JSON name, e.g. `"transfer"`.
    pub fn name(&self) -> &'static str {
        Self::NAMES[self.which() as usize]
    }

    /// True for operations only the chain itself may produce.
    pub fn is_virtual(&self) -> bool {
        is_virtual_id(self.which())
    }
}

pub(crate) fn is_virtual_id(id: u32) -> bool {
    matches!(id, 26..=34 | 38..=42 | 48..=49 | 52..=53 | 57 | 59 | 62..=63 | 65 | 84..=90 | 94..=97 | 100..=104 | 106)
}

/// Names that changed when witnesses became validators. Old clients still send them.
pub(crate) fn resolve_name(name: &str) -> &str {
    match name {
        "witness_update" => "validator_update",
        "account_witness_vote" => "account_validator_vote",
        "account_witness_proxy" => "account_validator_proxy",
        "shutdown_witness" => "shutdown_validator",
        "witness_reward" => "validator_reward",
        _ => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asset::Asset;
    use crate::raw::{from_bytes, to_bytes};
    use crate::types::{AccountName, WireString};

    #[test]
    fn transfer_bytes_and_json() {
        let name = |s| AccountName::new(s).unwrap();
        let op = Operation::Transfer(chain::Transfer {
            from: name("alice"),
            to: name("bob"),
            amount: Asset::viz(1000),
            memo: WireString::default(),
        });
        assert_eq!(hex::encode(to_bytes(&op)), "0205616c69636503626f62e8030000000000000356495a0000000000");
        let json = r#"["transfer",{"from":"alice","to":"bob","amount":"1.000 VIZ","memo":""}]"#;
        assert_eq!(serde_json::to_string(&op).unwrap(), json);
        assert_eq!(serde_json::from_str::<Operation>(json).unwrap(), op);
    }

    #[test]
    fn ids() {
        assert_eq!(Operation::COUNT, 107);
        for (id, name) in [
            (0, "vote"),
            (2, "transfer"),
            (20, "account_create"),
            (25, "chain_properties_update"),
            (26, "author_reward"),
            (42, "validator_reward"),
            (47, "award"),
            (64, "set_reward_sharing"),
            (66, "pm_oracle_register"),
            (97, "pm_payout"),
            (105, "set_agent_permission"),
            (106, "validator_equivocation"),
        ] {
            assert_eq!(Operation::NAMES[id], name);
        }
    }

    #[test]
    fn old_witness_names_are_read() {
        for (old, new, body) in [
            (
                "account_witness_vote",
                "account_validator_vote",
                r#"{"account":"a","validator":"b","approve":true}"#,
            ),
            ("account_witness_proxy", "account_validator_proxy", r#"{"account":"a","proxy":"b"}"#),
            ("shutdown_witness", "shutdown_validator", r#"{"owner":"a"}"#),
            ("witness_reward", "validator_reward", r#"{"validator":"a","shares":"1.000000 SHARES"}"#),
            (
                "witness_update",
                "validator_update",
                r#"{"owner":"a","url":"","block_signing_key":"VIZ1111111111111111111111111111111114T1Anm"}"#,
            ),
        ] {
            let op: Operation = serde_json::from_str(&format!("[\"{old}\",{body}]")).unwrap();
            assert_eq!(serde_json::to_string(&op).unwrap(), format!("[\"{new}\",{body}]"));
        }
    }

    #[test]
    fn unknown_operations_are_errors() {
        assert!(from_bytes::<Operation>(&[107]).is_err());
        assert!(from_bytes::<Operation>(&[107, 0, 0, 0, 0]).is_err());
        assert!(serde_json::from_str::<Operation>(r#"["nope",{}]"#).is_err());
        assert!(serde_json::from_str::<Operation>(r#"["",{}]"#).is_err());
    }
}
