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
