"""Writes fixtures/samples.jsonl, the input of dump_vectors.

    python3 make_samples.py > ../../fixtures/samples.jsonl

Field lists follow FC_REFLECT in viz-cpp-node. For every operation: `full` has every optional and
collection filled, `min` has them empty, `bad...` samples break one rule of validate() each.
"""
import hashlib
import itertools
import json
import random
import struct

KEY = "VIZ6MRyAjQq8ud7hVNYcfnVPJqcVpscN5So8BhtHuGYqET5GDW5CV"
KEY2 = "VIZ75CRHVHPwYiUESy1bgN3KhVFbZCQQRA9jT6TnpzKAmpxMPD6Xv"
KEY3 = "VIZ6LiKWipnNoBSDafStzSUgo9ihGawo25WW9kMvfTpGMwKp2qfG9"
NO_KEY = "VIZ1111111111111111111111111111111114T1Anm"
T1, T2 = "2027-01-01T13:29:52", "2027-06-01T00:00:00"
BIG = "9000000000000000000"
VOID = [[0, {}]]
NAMES = ["b", "aa", "a1", "a", "validator-with-a-long-name-32chr", "abcdefghb", "abcdefgha", "abcdefghijklmnopb"]
VIZ0, SHARES0 = "0.000 VIZ", "0.000000 SHARES"

lines = []


def emit(kind, name, **body):
    lines.append({"kind": kind, "name": name, **body})


def sig(seed):
    body = hashlib.sha512(str(seed).encode()).hexdigest()
    return "1f" + body


def block_id(num, seed=0):
    return struct.pack(">I", num).hex() + hashlib.sha256(str(seed).encode()).hexdigest()[:32]


def auth(threshold=1, accounts=(), keys=()):
    return {"weight_threshold": threshold, "account_auths": [list(a) for a in accounts],
            "key_auths": [list(k) for k in keys]}


AUTH = auth(3, [("bob", 1), ("alice", 2), ("a1", 1), ("zed", 1)], [(KEY2, 1), (KEY, 65535)])
NO_AUTH = auth(0)
KEY_AUTH = auth(1, [], [(KEY, 1)])


def op(name, full, minimal=None, **bad):
    """`minimal` and every bad sample are the changes to make to `full`."""
    emit("operation", f"{name}/full", json=[name, full])
    emit("operation", f"{name}/min", json=[name, edit(full, minimal or {})])
    for label, change in bad.items():
        emit("operation", f"{name}/{label}", json=[name, edit(full, change)])


def edit(body, change):
    out = {**body, **change}
    return {k: v for k, v in out.items() if v is not DROP}


DROP = object()


def good_bad(field, good, bad):
    """One sample per value of a field, on both sides of a limit."""
    return {f"{field}={str(v)[:24]}#{i}": {field: v} for i, v in enumerate([*good, *bad])}


def both(*parts):
    return {k: v for part in parts for k, v in part.items()}


BAD_NAMES = ["", "a", "1ab", "ab-", "Ab", "a_b", "ab.c", "ab..cd", ".ab", "ab.", "-ab", "a" * 33]
GOOD_NAMES = ["ab", "a-b", "a--b", "a1", "ab.cd", "ab.c1.d-e", "a" * 32]
E = {"extensions": []}


def name_rule(field, others=()):
    return {f"{field}=bad": {field: "1bad"}, **{f"{k}=bad": {k: "1bad"} for k in others}}


# --- deprecated content operations
op("vote", dict(voter="alice", author="bob", permlink="p", weight=-10000), {"permlink": "", "weight": 0},
   **both(name_rule("voter", ["author"]),
          good_bad("weight", [10000], [10001, -10001, -32768]),
          good_bad("permlink", ["p" * 255, "é" * 127], ["p" * 256])))
BENEFICIARIES = [["alice", 1000], ["bob", 9000]]


def routes(pairs):
    return [{"account": a, "weight": w} for a, w in pairs]


def content_ext(pairs):
    return {"extensions": [[0, {"beneficiaries": routes(pairs)}]]}


op("content", dict(parent_author="bob", parent_permlink="pp", author="alice", permlink="p", title="T \"q\" \t",
                   body="тело\n", curation_percent=10000, json_metadata='{"a":[1,2]}',
                   extensions=[[0, {"beneficiaries": routes(BENEFICIARIES)}]]),
   {"parent_author": "", "title": "", "json_metadata": "", "extensions": [], "curation_percent": 0},
   **both(name_rule("author", ["parent_author"]),
          good_bad("curation_percent", [], [-1, 10001]),
          good_bad("title", ["t" * 255], ["t" * 256]),
          good_bad("body", [], [""]),
          good_bad("json_metadata", ["[1 2,,]", "nul"], ["{", "{} "]),
          {"ben_none": content_ext([]), "ben_unsorted": content_ext([("bob", 1), ("alice", 1)]),
           "ben_twice": content_ext([("alice", 1), ("alice", 1)]),
           "ben_over": content_ext([("alice", 5000), ("bob", 5001)]),
           "ben_over_one": content_ext([("alice", 10001)]),
           "ben_bad_name": content_ext([("1", 1)]), "ben_bad_second": content_ext([("alice", 1), ("Z", 1)]),
           # Sorted as text although the 64-bit words say otherwise.
           "ben_text_order": content_ext([("ab", 1), ("b1", 1)]),
           "ben_word_order": content_ext([("b1", 1), ("ab", 1)]),
           "ben_127": content_ext([("a%03d" % i, 1) for i in range(127)]),
           "ben_128": content_ext([("a%03d" % i, 1) for i in range(128)])}))
op("delete_content", dict(author="alice", permlink="p"), {"permlink": ""},
   **both(name_rule("author"), good_bad("permlink", [], ["p" * 256])))

# --- balances and accounts
op("transfer", dict({"from": "alice", "to": "bob"}, amount="4294967.296 VIZ", memo="привет \\ / \"x\""),
   {"amount": "0.001 VIZ", "memo": ""},
   **both(good_bad("from", GOOD_NAMES, BAD_NAMES), name_rule("to"),
          good_bad("amount", ["1.00 VIZ", "1.000 FOO", "1 VIZ"],
                   ["0.000 VIZ", "-1.000 VIZ", "1.000000 SHARES", "0.000000 SHARES"]),
          good_bad("memo", ["m" * 2047], ["m" * 2048])))
op("transfer_to_vesting", dict({"from": "alice", "to": "bob"}, amount="1.000 VIZ"), {"to": ""},
   **both(name_rule("from", ["to"]), good_bad("amount", [], [VIZ0, "1.000000 SHARES", "-1.000 VIZ"])))
op("withdraw_vesting", dict(account="alice", vesting_shares="1.000000 SHARES"), {"vesting_shares": SHARES0},
   **both(name_rule("account"), good_bad("vesting_shares", [], ["1.000 VIZ", "-1.000000 SHARES"])))
op("account_update", dict(account="alice", master=AUTH, active=AUTH, regular=NO_AUTH, memo_key=KEY, json_metadata="{}"),
   dict(master=DROP, active=DROP, regular=DROP, memo_key=NO_KEY, json_metadata=""),
   **both(name_rule("account"), good_bad("json_metadata", [], ["}"]),
          # C++ authority::validate() does not check that referenced account names are valid names,
          # so "X" is accepted; this sample is valid, not bad.
          {"active_only": dict(master=DROP), "auth_name_unchecked": dict(master=auth(1, [("X", 1)]))}))
op("validator_update", dict(owner="alice", url="https://v", block_signing_key=KEY), {"block_signing_key": NO_KEY},
   **both(name_rule("owner"), good_bad("url", ["u" * 2047], ["", "u" * 2048])))
op("account_validator_vote", dict(account="alice", validator="bob", approve=True), {"approve": False},
   **name_rule("account", ["validator"]))
op("account_validator_proxy", dict(account="alice", proxy="bob"), {"proxy": ""},
   **both(name_rule("account", ["proxy"]), good_bad("proxy", [], ["alice"])))
op("custom", dict(required_active_auths=NAMES, required_regular_auths=["bob", "alice"], id="i" * 32, json='{"a":1}'),
   dict(required_active_auths=[], required_regular_auths=["alice"], id="", json="[]"),
   **both(good_bad("id", [], ["i" * 33]), good_bad("json", ['"s"', "1", "[1,2,]"], ["", "x", "[", "1.2.3"]),
          {"no_auths": dict(required_active_auths=[], required_regular_auths=[]),
           "only_active": dict(required_regular_auths=[])}))
op("set_withdraw_vesting_route", dict(from_account="alice", to_account="bob", percent=10000, auto_vest=True),
   dict(percent=0, auto_vest=False),
   **both(name_rule("from_account", ["to_account"]), good_bad("percent", [], [10001])))
op("request_account_recovery",
   dict(recovery_account="alice", account_to_recover="bob", new_master_authority=AUTH, extensions=VOID),
   dict(new_master_authority=NO_AUTH, **E),
   **both(name_rule("recovery_account", ["account_to_recover"]),
          {"bad_auth": dict(new_master_authority=auth(1, [("X", 1)]))}))
op("recover_account", dict(account_to_recover="alice", new_master_authority=AUTH, recent_master_authority=KEY_AUTH,
                           extensions=VOID), dict(new_master_authority=auth(1, [("bob", 1)]), **E),
   **both(name_rule("account_to_recover"),
          {"same": dict(recent_master_authority=AUTH),
           "new_impossible": dict(new_master_authority=auth(2, [], [(KEY, 1)])),
           "recent_impossible": dict(recent_master_authority=auth(2, [], [(KEY, 1)])),
           "trivial": dict(new_master_authority=auth(0, [], [(KEY, 1)])),
           "recent_trivial": dict(recent_master_authority=auth(0, [], [(KEY, 1)])),
           "new_bad_name": dict(new_master_authority=auth(1, [("X", 1)])),
           "recent_bad_name": dict(recent_master_authority=auth(1, [("X", 1)])),
           "weights_above_u16": dict(new_master_authority=auth(131070, [], [(KEY, 65535), (KEY2, 65535)]))}))
op("change_recovery_account", dict(account_to_recover="alice", new_recovery_account="bob", extensions=VOID), E,
   **name_rule("account_to_recover", ["new_recovery_account"]))
op("escrow_transfer", dict({"from": "alice", "to": "bob"}, token_amount="1.000 VIZ", escrow_id=4294967295, agent="carol",
                           fee="0.001 VIZ", json_metadata="{}", ratification_deadline=T1, escrow_expiration=T2),
   dict(token_amount=VIZ0, fee=VIZ0, json_metadata="", escrow_id=0),
   **both(name_rule("from", ["to", "agent"]), good_bad("fee", [], ["-1.000 VIZ", SHARES0]),
          good_bad("token_amount", [], ["-1.000 VIZ", SHARES0]), good_bad("agent", [], ["alice", "bob"]),
          good_bad("escrow_expiration", [], [T1]), good_bad("json_metadata", [], ["{"])))
ESCROW = dict({"from": "alice", "to": "bob"}, agent="carol", who="bob", escrow_id=7)
op("escrow_dispute", ESCROW, {"escrow_id": 0},
   **both(name_rule("from", ["to", "agent", "who"]), good_bad("who", ["alice"], ["carol", "dave"])))
op("escrow_release", dict(ESCROW, receiver="alice", token_amount="1.000 VIZ"), {"escrow_id": 0},
   **both(name_rule("from", ["to", "agent", "who", "receiver"]), good_bad("who", ["alice", "carol"], ["dave"]),
          good_bad("receiver", ["bob"], ["carol"]),
          good_bad("token_amount", [], [VIZ0, "-1.000 VIZ", "1.000000 SHARES"])))
op("escrow_approve", dict(ESCROW, approve=True), {"approve": False},
   **both(name_rule("from", ["to", "agent", "who"]), good_bad("who", ["carol"], ["alice", "dave"])))
op("delegate_vesting_shares", dict(delegator="alice", delegatee="bob", vesting_shares="1.000000 SHARES"),
   {"vesting_shares": SHARES0},
   **both(name_rule("delegator", ["delegatee"]), good_bad("delegatee", [], ["alice"]),
          good_bad("vesting_shares", [], ["1.000 VIZ", "-1.000000 SHARES"])))
op("account_create", dict(fee="1.000 VIZ", delegation="10.000000 SHARES", creator="alice", new_account_name="sub.alice",
                          master=AUTH, active=KEY_AUTH, regular=NO_AUTH, memo_key=KEY, json_metadata="{}",
                          referrer="bob", extensions=VOID),
   dict(fee=VIZ0, delegation=SHARES0, new_account_name="bob", master=NO_AUTH, active=NO_AUTH, regular=NO_AUTH,
        memo_key=NO_KEY, json_metadata="", referrer="", **E),
   **both(name_rule("creator"), good_bad("new_account_name", ["abc"], ["ab", "sub.bob", "x.sub.alice", "Abc"]),
          good_bad("fee", [], ["-1.000 VIZ", SHARES0]), good_bad("delegation", [], ["-1.000000 SHARES", VIZ0]),
          good_bad("json_metadata", [], ["{"]),
          {f"bad_{k}": {k: auth(1, [("X", 1)])} for k in ("master", "active", "regular")}))
op("account_metadata", dict(account="alice", json_metadata="{}"), {"json_metadata": "0"},
   **both(name_rule("account"), good_bad("json_metadata", [], ["", "{"])))

# --- proposals
TRANSFER = ["transfer", dict({"from": "alice", "to": "bob"}, amount="1.000 VIZ", memo="")]
BAD_TRANSFER = ["transfer", dict({"from": "alice", "to": "bob"}, amount=VIZ0, memo="")]
PROPOSAL = dict(author="alice", title="t", memo="m", expiration_time=T2,
                proposed_operations=[{"op": TRANSFER}, {"op": ["delete_content", dict(author="bob", permlink="x")]}],
                review_period_time=T1, extensions=VOID)


def nested_proposal(depth):
    inner = TRANSFER
    for _ in range(depth):
        inner = ["proposal_create", dict(PROPOSAL, proposed_operations=[{"op": inner}])]
    return inner


op("proposal_create", PROPOSAL, dict(memo="", proposed_operations=[{"op": TRANSFER}], review_period_time=DROP, **E),
   **both(name_rule("author"), good_bad("title", ["t" * 255], ["", "t" * 256]), good_bad("memo", ["m" * 4095], ["m" * 4096]),
          {"empty": dict(proposed_operations=[]), "bad_inner": dict(proposed_operations=[{"op": BAD_TRANSFER}]),
           "virtual_inner": dict(proposed_operations=[{"op": ["hardfork", {"hardfork_id": 1}]}])}))
emit("operation", "proposal_create/nested3", json=nested_proposal(3))
SETS = ["active_approvals_to_add", "active_approvals_to_remove", "master_approvals_to_add", "master_approvals_to_remove",
        "regular_approvals_to_add", "regular_approvals_to_remove"]
NO_SETS = {k: [] for k in [*SETS, "key_approvals_to_add", "key_approvals_to_remove"]}
op("proposal_update",
   dict(author="alice", title="t", active_approvals_to_add=NAMES, active_approvals_to_remove=["bob"],
        master_approvals_to_add=["carol"], master_approvals_to_remove=["dave", "alice"],
        regular_approvals_to_add=["erin"], regular_approvals_to_remove=["frank"],
        key_approvals_to_add=[KEY2, KEY], key_approvals_to_remove=[KEY3], extensions=VOID),
   dict(NO_SETS, regular_approvals_to_remove=["bob"], **E),
   **both(name_rule("author"), good_bad("title", ["t" * 300], [""]),
          {"nothing": NO_SETS, "key_clash": dict(key_approvals_to_remove=[KEY]),
           "key_only": dict(NO_SETS, key_approvals_to_add=[KEY]),
           "odd_approval_name": dict(NO_SETS, active_approvals_to_add=["X"])},
          {f"{a}_clash": {a: ["zed"], b: ["yan", "zed"]} for a, b in zip(SETS[::2], SETS[1::2])}))
op("proposal_delete", dict(author="alice", title="t", requester="bob", extensions=VOID), dict(requester="", **E),
   **both(name_rule("author"), good_bad("title", [], [""])))

# --- chain properties: each version adds fields to the one before
PROPS = dict(account_creation_fee="1.000 VIZ", maximum_block_size=65536, create_account_delegation_ratio=10,
             create_account_delegation_time=2592000, min_delegation="0.001 VIZ", min_curation_percent=0,
             max_curation_percent=10000, bandwidth_reserve_percent=1000, bandwidth_reserve_below="500.000000 SHARES",
             flag_energy_additional_cost=0, vote_accounting_min_rshares=5000000,
             committee_request_approve_min_percent=1000)
HF4 = dict(PROPS, inflation_validator_percent=2000, inflation_ratio_committee_vs_reward_fund=5000,
           inflation_recalc_period=806400)
HF6 = dict(HF4, data_operations_cost_additional_bandwidth=0, validator_miss_penalty_percent=100,
           validator_miss_penalty_duration=86400)
HF9 = dict(HF6, create_invite_min_balance="10.000 VIZ", committee_create_request_fee="100.000 VIZ",
           create_paid_subscription_fee="100.000 VIZ", account_on_sale_fee="10.000 VIZ",
           subaccount_on_sale_fee="100.000 VIZ", validator_declaration_fee="10.000 VIZ", withdraw_intervals=28)
HF13 = dict(HF9, distribution_epoch_length=86400)
PM_TOKENS = dict(pm_oracle_registration_fee="10.000 VIZ", pm_min_oracle_insurance="5000.000 VIZ",
                 pm_market_creation_fee="5.000 VIZ", pm_min_liquidity="100.000 VIZ", pm_dispute_fee="1000.000 VIZ",
                 pm_min_batch_bet="1.000 VIZ", pm_min_bet="1.000 VIZ", pm_leverage_min_market_liquidity="5000.000 VIZ",
                 committee_vote_min_vesting="1000.000 VIZ", pm_dispute_vote_min_vesting="1000.000 VIZ")
PM = dict(HF13, **PM_TOKENS, pm_max_outcomes=64, pm_max_market_duration=31536000, pm_max_oracle_fee_percent=500,
          pm_oracle_accept_window_sec=3600, pm_listing_min_coverage_percent=250, pm_betting_min_coverage_percent=150,
          pm_default_time_penalty_percent=50, pm_max_time_penalty=1000000, pm_dispute_grace_sec=43200,
          pm_oracle_dispute_response_sec=43200, pm_dispute_auto_close_sec=1209600, pm_dispute_vote_period_sec=259200,
          pm_dispute_approve_min_percent=1000, pm_oracle_penalty_percent=500, pm_no_contest_penalty_percent=5000,
          pm_dispute_reward_multiplier=30000, pm_batch_epoch_blocks=60, pm_reveal_window_blocks=600,
          pm_commit_no_reveal_penalty_percent=2000, pm_commit_reveal_enabled=True, pm_processing_cap_per_block=200,
          pm_lazy_pool_enabled=True, pm_lazy_alloc_percent=2000, pm_lazy_max_total_alloc_percent=7000,
          pm_lazy_lock_sec=604800, pm_lazy_recall_step_percent=1000, pm_lazy_emergency_penalty_percent=5000,
          pm_lazy_min_liquidity_fee_percent=200, pm_leverage_enabled=True, pm_leverage_fund_percent=10,
          pm_leverage_max_per_position_bp=20, pm_leverage_pool_profit_percent=10, pm_leverage_safety_margin_percent=1,
          pm_leverage_max_slippage_percent=10, pm_leverage_max_position_ratio_percent=5,
          pm_leverage_expiration_buffer_sec=86400, pm_leverage_m_factor_percent=50,
          pm_leverage_funding_rate_ppm_per_day=100, pm_conversion_profit_cost_percent=50,
          pm_closed_market_retention_sec=432000, pm_early_exit_reward_cap_percent=3300, pm_settle_rows_per_block=2000,
          committee_votes_per_request=100000, pm_dispute_votes_per_market=100000)
YEAR = 31536000
# (version that introduced the field, field, accepted edge values, rejected values)
PROP_RULES = [
    (0, "account_creation_fee", [], ["0.999 VIZ", "1.000000 SHARES"]),
    (0, "maximum_block_size", [2097152], [65535, 2097153]),
    (0, "create_account_delegation_ratio", [1], [0]),
    (0, "create_account_delegation_time", [432000], [431999]),
    (0, "min_delegation", [], [VIZ0, "1.000000 SHARES"]),
    (0, "min_curation_percent", [10000], [-1, 10001]),
    (0, "max_curation_percent", [0], [-1, 10001]),
    (0, "bandwidth_reserve_percent", [0, 10000], [-1, 10001]),
    (0, "bandwidth_reserve_below", [SHARES0], ["-1.000000 SHARES", "1.000 VIZ"]),
    (0, "flag_energy_additional_cost", [10000], [-1, 10001]),
    (0, "committee_request_approve_min_percent", [0, 10000], [-1, 10001]),
    (1, "inflation_validator_percent", [0, 10000], [-1, 10001]),
    (1, "inflation_ratio_committee_vs_reward_fund", [0, 10000], [-1, 10001]),
    (1, "inflation_recalc_period", [0, YEAR], [YEAR + 1]),
    (2, "validator_miss_penalty_percent", [0, 10000], [-1, 10001]),
    (2, "validator_miss_penalty_duration", [0, YEAR], [YEAR + 1]),
    *[(3, f, ["0.001 VIZ"], [VIZ0, "1.000000 SHARES"]) for f in HF9 if f not in HF6 and f != "withdraw_intervals"],
    (3, "withdraw_intervals", [1], [0]),
    (4, "distribution_epoch_length", [1200, YEAR], [1199, YEAR + 1]),
    *[(5, f, [], [VIZ0, "1.000000 SHARES"]) for f in PM_TOKENS],
    (5, "pm_min_batch_bet", ["0.100 VIZ"], ["0.099 VIZ"]), (5, "pm_min_bet", ["0.100 VIZ"], ["0.099 VIZ"]),
    (5, "pm_max_outcomes", [2, 128], [1, 129]), (5, "pm_betting_min_coverage_percent", [250], [251]),
    (5, "pm_max_time_penalty", [0], [1000001]), (5, "pm_dispute_grace_sec", [3600], [3599]),
    (5, "pm_dispute_reward_multiplier", [10000, 1000000], [9999, 1000001]),
    (5, "pm_closed_market_retention_sec", [661], [660]), (5, "pm_settle_rows_per_block", [100, 100000], [99, 100001]),
    (5, "pm_leverage_funding_rate_ppm_per_day", [1000000], [1000001]),
    *[(5, f, [1], [0]) for f in ("pm_max_market_duration", "pm_oracle_accept_window_sec", "pm_batch_epoch_blocks",
                                 "pm_reveal_window_blocks", "pm_processing_cap_per_block",
                                 "pm_dispute_votes_per_market", "committee_votes_per_request")],
    *[(5, f, [0, 10000], [10001]) for f in (
        "pm_max_oracle_fee_percent", "pm_default_time_penalty_percent", "pm_dispute_approve_min_percent",
        "pm_oracle_penalty_percent", "pm_no_contest_penalty_percent", "pm_commit_no_reveal_penalty_percent",
        "pm_lazy_alloc_percent", "pm_lazy_max_total_alloc_percent", "pm_lazy_recall_step_percent",
        "pm_lazy_emergency_penalty_percent", "pm_lazy_min_liquidity_fee_percent", "pm_leverage_max_per_position_bp",
        "pm_early_exit_reward_cap_percent")],
    *[(5, f, [100], [101]) for f in (
        "pm_leverage_fund_percent", "pm_leverage_pool_profit_percent", "pm_leverage_safety_margin_percent",
        "pm_leverage_max_slippage_percent", "pm_leverage_max_position_ratio_percent", "pm_leverage_m_factor_percent",
        "pm_conversion_profit_cost_percent")],
]


def versioned(version, **change):
    return {"props": [version, {**[PROPS, HF4, HF6, HF9, HF13, PM][version], **change}]}


op("chain_properties_update", dict(owner="alice", props=PROPS), {},
   **both(name_rule("owner"), {f"{f}={v}": {"props": {**PROPS, f: v}}
                               for version, f, good, bad in PROP_RULES if version == 0 for v in [*good, *bad]}))
op("versioned_chain_properties_update", dict(owner="alice", **versioned(5)), versioned(0),
   **both(name_rule("owner"), {f"v{v}": versioned(v) for v in range(1, 5)},
          {f"v{version}_{f}={v}": versioned(version, **{f: v})
           for version, f, good, bad in PROP_RULES for v in [*good, *bad]},
          # A base-version rule must also hold for the newest version. The sum below wraps at 32 bits.
          {"v5_base_rule": versioned(5, maximum_block_size=1),
           "v5_wrapping_windows": versioned(5, pm_batch_epoch_blocks=4294967295, pm_reveal_window_blocks=2)}))

# --- committee, invites, awards, subscriptions, account sales
op("committee_worker_create_request", dict(creator="alice", url="https://x", worker="bob", required_amount_min=VIZ0,
                                           required_amount_max="10.000 VIZ", duration=432000), {"worker": ""},
   **both(good_bad("url", ["u" * 255], ["", "u" * 256]),
          good_bad("required_amount_min", [], ["-1.000 VIZ", SHARES0, "10.000 VIZ"]),
          good_bad("required_amount_max", [], [VIZ0, "1.000000 SHARES"]),
          good_bad("duration", [2592000], [431999, 2592001]), good_bad("creator", ["1bad"], [])))
op("committee_worker_cancel_request", dict(creator="alice", request_id=5), {"creator": ""})
op("committee_vote_request", dict(voter="alice", request_id=5, vote_percent=10000), {"vote_percent": -10000},
   **good_bad("vote_percent", [0], [10001, -10001]))
op("create_invite", dict(creator="alice", balance="1.000 VIZ", invite_key=KEY), {"invite_key": NO_KEY},
   **both(name_rule("creator"), good_bad("balance", [], [VIZ0, "1.000000 SHARES", "-1.000 VIZ"])))
SECRET = "5KQwrPbwdL6PhXujxW37FSSQZ1JiwsST4cqQzDeyXtP79zkvFD3"
op("claim_invite_balance", dict(initiator="alice", receiver="bob", invite_secret=SECRET), {"invite_secret": ""},
   **name_rule("initiator", ["receiver"]))
op("use_invite_balance", dict(initiator="alice", receiver="bob", invite_secret=SECRET), {"invite_secret": ""},
   **name_rule("initiator", ["receiver"]))
op("invite_registration", dict(initiator="alice", new_account_name="new.alice", invite_secret=SECRET, new_account_key=KEY),
   {"new_account_name": "ab"},
   **both(name_rule("initiator", ["new_account_name"]), good_bad("new_account_name", [], ["new.bob"])))
AWARD_RULES = both(
    name_rule("initiator", ["receiver"]), good_bad("memo", ["m" * 2047], ["m" * 2048]),
    good_bad("custom_sequence", [4294967295, 4294967296, "9223372036854775807"], ["9223372036854775808"]),
    good_bad("beneficiaries", [routes([("bob", 1), ("alice", 1), ("bob", 1)]), routes([("alice", 0)] * 127)],
             [routes([("alice", 0)] * 128), routes([("alice", 10001)]), routes([("alice", 5000), ("bob", 5001)]),
              routes([("X", 1)])]))
AWARD = dict(initiator="alice", receiver="bob", custom_sequence=BIG, memo="м", beneficiaries=routes(BENEFICIARIES))
AWARD_MIN = dict(custom_sequence=0, memo="", beneficiaries=[])
op("award", dict(AWARD, energy=10000), dict(AWARD_MIN, energy=0), **both(AWARD_RULES, good_bad("energy", [], [10001])))
op("fixed_award", dict(AWARD, reward_amount="1.000 VIZ", max_energy=10000), dict(AWARD_MIN, max_energy=0),
   **both(AWARD_RULES, good_bad("max_energy", [], [10001]),
          good_bad("reward_amount", [], [VIZ0, "-1.000 VIZ", "1.000000 SHARES"])))
op("set_paid_subscription", dict(account="alice", url="u", levels=1000, amount="1.000 VIZ", period=1000),
   dict(url="", levels=0, period=1),
   **both(name_rule("account"), good_bad("url", ["u" * 2047], ["u" * 2048]), good_bad("levels", [], [1001]),
          good_bad("period", [], [0, 1001]), good_bad("amount", ["1.00 ABC"], [VIZ0, "1.000000 SHARES", "-1.000 VIZ"])))
op("paid_subscribe", dict(subscriber="alice", account="bob", level=1000, amount="1.000 VIZ", period=1000, auto_renewal=True),
   dict(level=0, period=1, auto_renewal=False),
   **both(name_rule("subscriber", ["account"]), good_bad("level", [], [1001]), good_bad("period", [], [0, 1001]),
          good_bad("amount", ["1.00 ABC"], [VIZ0, "1.000000 SHARES", "-1.000 VIZ"])))
BAD_PRICE = [VIZ0, "-1.000 VIZ", "1.000000 SHARES"]
op("set_account_price", dict(account="alice", account_seller="bob", account_offer_price="1.000 VIZ", account_on_sale=True),
   {"account_on_sale": False}, **both(name_rule("account", ["account_seller"]), good_bad("account_offer_price", [], BAD_PRICE)))
op("set_subaccount_price",
   dict(account="alice", subaccount_seller="bob", subaccount_offer_price="1.000 VIZ", subaccount_on_sale=True),
   {"subaccount_on_sale": False},
   **both(name_rule("account", ["subaccount_seller"]), good_bad("subaccount_offer_price", [], BAD_PRICE)))
op("buy_account", dict(buyer="alice", account="bob", account_offer_price="1.000 VIZ", account_authorities_key=KEY,
                       tokens_to_shares="1.000 VIZ"), {"account_authorities_key": NO_KEY},
   **both(name_rule("buyer", ["account"]), good_bad("account_offer_price", [], BAD_PRICE),
          good_bad("tokens_to_shares", [], BAD_PRICE)))
op("target_account_sale", dict(account="alice", account_seller="bob", target_buyer="carol",
                               account_offer_price="1.000 VIZ", account_on_sale=True), {"account_on_sale": False},
   **both(name_rule("account", ["account_seller", "target_buyer"]), good_bad("account_offer_price", [], BAD_PRICE)))
op("set_reward_sharing", dict(owner="alice", sharing_rate=10000), {"sharing_rate": 0},
   **both(name_rule("owner"), good_bad("sharing_rate", [], [10001])))

# --- prediction markets
FEE = good_bad("fee_percent", [], [10001])
URL = ["u" * 256], ["u" * 257]
REASON = ["r" * 1024], ["r" * 1025]
op("pm_oracle_register", dict(owner="alice", insurance="1.000 VIZ", fee_percent=10000, fixed_fee="0.001 VIZ", rules_url="u",
                              auto_accept_creator="bob", auto_accept_resolver="carol", auto_accept=True, extensions=VOID),
   dict(fee_percent=0, fixed_fee=VIZ0, rules_url="", auto_accept_creator="", auto_accept_resolver="", auto_accept=False, **E),
   **both(name_rule("owner"), FEE, good_bad("insurance", [], BAD_PRICE), good_bad("rules_url", *URL),
          good_bad("fixed_fee", [], ["-1.000 VIZ", SHARES0])))
OPTIONAL = ["insurance_delta", "fee_percent", "fixed_fee", "rules_url", "auto_accept_creator", "auto_accept_resolver",
            "auto_accept"]
NONE = {k: DROP for k in OPTIONAL}
op("pm_oracle_update", dict(owner="alice", insurance_delta="-1.000 VIZ", fee_percent=10000, fixed_fee="0.001 VIZ",
                            rules_url="u", auto_accept_creator="bob", auto_accept_resolver="carol", auto_accept=True,
                            extensions=VOID), dict(NONE, rules_url="", **E),
   **both(name_rule("owner"), FEE, good_bad("insurance_delta", [VIZ0], [SHARES0]), good_bad("rules_url", *URL),
          good_bad("fixed_fee", [VIZ0], ["-1.000 VIZ", SHARES0]),
          {"nothing": NONE, "only_auto": dict(NONE, auto_accept=True), "only_fee": dict(NONE, fee_percent=0)}))
BINARY = dict(creator="alice", oracle="bob", market_type=0, outcomes=["Yes", "Нет"], url="u", oracle_fee_percent=500,
              oracle_fixed_fee="0.001 VIZ", creator_fee_percent=100, liquidity_fee_percent=200, liquidity="100.000 VIZ",
              lmsr_b=0, betting_expiration=T1, result_expiration=T2, time_penalty_type=255, time_penalty_value=4294967295,
              penalty_curve_type=1, allow_early_resolution=True, allow_cancellation=True, allow_batch=True,
              allow_instant_bet=True, endogeneity_tier=3, dispute_mode=1, dispute_resolver="carol",
              dispute_penalty_percent=-10000, metadata="{}", extensions=VOID)
MULTI = dict(market_type=1, outcomes=["a", "b", "c"], lmsr_b=BIG)
op("pm_create_market", BINARY,
   dict(url="", oracle_fixed_fee=VIZ0, time_penalty_type=0, time_penalty_value=0, penalty_curve_type=0,
        allow_early_resolution=False, allow_cancellation=False, allow_batch=False, dispute_mode=0, dispute_resolver="",
        dispute_penalty_percent=0, metadata="", **E),
   **both(name_rule("creator", ["oracle", "dispute_resolver"]), good_bad("market_type", [], [1, 2]),
          good_bad("outcomes", [["a" * 64, "b"]], [["a"], ["a", "b", "c"], ["a", ""], ["a", "b" * 65]]),
          good_bad("lmsr_b", [], [1, -1]), good_bad("url", *URL), good_bad("liquidity", [], BAD_PRICE),
          good_bad("result_expiration", [], [T1]), good_bad("oracle_fixed_fee", [], ["-1.000 VIZ", SHARES0]),
          good_bad("oracle_fee_percent", [9700], [9701, 10001]), good_bad("creator_fee_percent", [], [10001]),
          good_bad("liquidity_fee_percent", [], [10001]), good_bad("endogeneity_tier", [1], [0, 4]),
          good_bad("dispute_penalty_percent", [10000], [10001, -10001]), good_bad("dispute_mode", [], [0, 2]),
          good_bad("dispute_resolver", [], ["alice", "bob", ""]),
          good_bad("metadata", ["m" * 5000, "not json"], []),
          {"batch_only": dict(allow_instant_bet=False),
           "unbettable": dict(allow_instant_bet=False, allow_batch=False), "multi": MULTI,
           "multi_two": dict(MULTI, outcomes=["a", "b"]), "multi_128": dict(MULTI, outcomes=["a"] * 128),
           "multi_129": dict(MULTI, outcomes=["a"] * 129), "multi_b0": dict(MULTI, lmsr_b=0),
           "multi_batch": dict(MULTI, allow_instant_bet=False)}))
ID = good_bad("market_id", [BIG, 0], [-1])
op("pm_oracle_accept_market", dict(oracle="alice", market_id=4294967296, accept=True, oracle_fee_percent=10000,
                                   oracle_fixed_fee="0.001 VIZ", extensions=VOID),
   dict(market_id=0, accept=False, oracle_fee_percent=0, oracle_fixed_fee=VIZ0, **E),
   **both(name_rule("oracle"), ID, good_bad("oracle_fee_percent", [], [10001]),
          good_bad("oracle_fixed_fee", [], ["-1.000 VIZ", SHARES0])))
SELECTORS = {f"side{s}_outcome{o}": dict(side=s, outcome_index=o)
             for s, o in itertools.product([-2, -1, 0, 1, 2], [-2, -1, 0, 32767])}
op("pm_place_bet", dict(account="alice", market_id=1, side=-1, outcome_index=3, amount="1.000 VIZ", min_tokens=BIG, mode=1,
                        extensions=VOID), dict(side=0, outcome_index=-1, min_tokens=0, mode=0, **E),
   **both(name_rule("account"), ID, SELECTORS, good_bad("amount", [], BAD_PRICE), good_bad("min_tokens", [], [-1]),
          good_bad("mode", [], [2])))
op("pm_commit_bet", dict(account="alice", market_id=1, commitment="ab" * 32, escrow_amount="1.000 VIZ",
                         no_reveal_fee_percent=10000, extensions=VOID), dict(no_reveal_fee_percent=0, **E),
   **both(name_rule("account"), ID, good_bad("commitment", [], ["00" * 32]), good_bad("escrow_amount", [], BAD_PRICE),
          good_bad("no_reveal_fee_percent", [], [10001])))
op("pm_reveal_bet", dict(account="alice", commit_id=1, side=1, outcome_index=-1, amount="1.000 VIZ", salt="s", min_tokens=5,
                         extensions=VOID), dict(salt="", min_tokens=0, **E),
   **both(name_rule("account"), good_bad("commit_id", [], [-1]), SELECTORS, good_bad("amount", [], BAD_PRICE),
          good_bad("min_tokens", [], [-1]), good_bad("salt", *URL)))
op("pm_cancel_bet", dict(account="alice", bet_id=1, min_return=5, extensions=VOID), dict(min_return=0, **E),
   **both(name_rule("account"), good_bad("bet_id", [], [-1]), good_bad("min_return", [], [-1])))
op("pm_add_liquidity", dict(provider="alice", market_id=1, amount="1.000 VIZ", extensions=VOID), E,
   **both(name_rule("provider"), ID, good_bad("amount", [], BAD_PRICE)))
op("pm_withdraw_liquidity", dict(provider="alice", liquidity_id=1, amount="1.000 VIZ", extensions=VOID), dict(amount=VIZ0, **E),
   **both(name_rule("provider"), good_bad("liquidity_id", [], [-1]), good_bad("amount", [], ["-1.000 VIZ", SHARES0])))
op("pm_resolve_market", dict(oracle="alice", market_id=1, winning_outcome=1, decision_url="u", decision_reason="r",
                             extensions=VOID), dict(winning_outcome=-1, decision_url="", decision_reason="", **E),
   **both(name_rule("oracle"), ID, good_bad("winning_outcome", [], [-2]), good_bad("decision_url", *URL),
          good_bad("decision_reason", *REASON)))
op("pm_no_contest", dict(oracle="alice", market_id=1, reason="r", extensions=VOID), dict(reason="", **E),
   **both(name_rule("oracle"), ID, good_bad("reason", *REASON)))
op("pm_dispute_create", dict(disputer="alice", market_id=1, proposed_outcome=1, reason="r", extensions=VOID),
   dict(proposed_outcome=-1, reason="", **E),
   **both(name_rule("disputer"), ID, good_bad("proposed_outcome", [], [-2]), good_bad("reason", *REASON)))
op("pm_dispute_vote", dict(voter="alice", market_id=1, vote_outcome=1, vote_percent=-10000, extensions=VOID),
   dict(vote_outcome=-1, vote_percent=0, **E),
   **both(name_rule("voter"), ID, good_bad("vote_outcome", [], [-2]), good_bad("vote_percent", [10000], [10001, -10001])))
op("pm_dispute_resolve", dict(resolver="alice", market_id=1, correct_outcome=1, penalty_amount="1.000 VIZ", ban_oracle=True,
                              ban_oracle_until=T1, ban_creator=True, ban_creator_until=T2, extensions=VOID),
   dict(correct_outcome=-1, penalty_amount=VIZ0, ban_oracle=False, ban_creator=False, **E),
   **both(name_rule("resolver"), ID, good_bad("correct_outcome", [], [-2]),
          good_bad("penalty_amount", [], ["-1.000 VIZ", SHARES0])))
op("pm_transfer_position", dict({"from": "alice"}, bet_id=1, to="bob", amount=5, memo="m", extensions=VOID),
   dict(amount=0, memo="", **E),
   **both(name_rule("from", ["to"]), good_bad("to", [], ["alice"]), good_bad("bet_id", [], [-1]),
          good_bad("amount", [], [-1]), good_bad("memo", *REASON)))
op("pm_lazy_deposit", dict(account="alice", amount="1.000 VIZ", extensions=VOID), E,
   **both(name_rule("account"), good_bad("amount", [], BAD_PRICE)))
op("pm_lazy_withdraw", dict(account="alice", shares=5, emergency=True, extensions=VOID), dict(shares=0, emergency=False, **E),
   **both(name_rule("account"), good_bad("shares", [], [-1])))
op("pm_leverage_open", dict(account="alice", market_id=-1, outcome_index=1, collateral="1.000 VIZ", loan="2.000 VIZ",
                            min_tokens=5, max_slippage_percent=100, extensions=VOID),
   dict(outcome_index=0, min_tokens=0, max_slippage_percent=0, **E),
   **both(name_rule("account"), good_bad("outcome_index", [], [-1, 2]), good_bad("collateral", [], BAD_PRICE),
          good_bad("loan", [], BAD_PRICE), good_bad("min_tokens", [], [-1]), good_bad("max_slippage_percent", [], [101])))
op("pm_leverage_close", dict(account="alice", position_id=-1, min_return=5, extensions=VOID), dict(min_return=0, **E),
   **both(name_rule("account"), good_bad("min_return", [], [-1])))
op("pm_leverage_convert", dict(account="alice", position_id=-1, conversion_profit_cost=100, extensions=VOID),
   dict(conversion_profit_cost=0, **E),
   **both(name_rule("account"), good_bad("conversion_profit_cost", [], [101])))
op("pm_dispute_oracle_respond", dict(oracle="alice", market_id=1, response="r", extensions=VOID), E,
   **both(name_rule("oracle"), ID, good_bad("response", ["r" * 1024], ["", "r" * 1025])))
op("pm_unban", dict(resolver="alice", target="bob", unban_oracle=True, unban_creator=True, extensions=VOID),
   dict(unban_creator=False, **E),
   **both(name_rule("resolver", ["target"]), good_bad("unban_oracle", [False], []),
          {"nothing": dict(unban_oracle=False, unban_creator=False)}))
op("set_agent_permission", dict(account="alice", agent_name="my-agent_1", agent_key=KEY, operations=["transfer", "award"],
                                expiration=T2, addons=["x", "é b"], extensions=VOID),
   dict(agent_key=NO_KEY, operations=[], addons=[], **E),
   **both(name_rule("account"), good_bad("agent_name", ["a" * 32, "-"], ["", "A", "a" * 33, "a.b", "é"]),
          good_bad("agent_key", [], [NO_KEY]),
          {"only_addons_no_key": dict(operations=[], agent_key=NO_KEY), "only_ops_no_key": dict(addons=[], agent_key=NO_KEY)},
          good_bad("addons", [[str(i) for i in range(10)], ["a" * 63]],
                   [[str(i) for i in range(11)], ["a" * 64], ["a,b"], [""]]),
          good_bad("operations", [["pm_leverage_open"], ["proposal_create", "proposal_delete"], ["custom"]],
                   [["witness_update"], ["validator_reward"], ["author_reward"], ["nope"], [""], ["Transfer"],
                    ["transfer-x"], ["a" * 65], ["pm_payout"], ["set_agent_permission"], ["proposal_update"],
                    ["account_update"], ["recover_account"], ["change_recovery_account"], ["set_account_price"],
                    ["set_subaccount_price"], ["target_account_sale"]])))

# --- virtual operations
V = "1.000 VIZ"
S = "4294.967296 SHARES"
B1, B2 = block_id(5, 1), block_id(5, 2)
VIRTUAL = dict(
    author_reward=dict(author="alice", permlink="p", token_payout=V, vesting_payout=S),
    curation_reward=dict(curator="alice", reward=S, content_author="bob", content_permlink="p"),
    content_reward=dict(author="alice", permlink="p", payout=V),
    fill_vesting_withdraw=dict(from_account="alice", to_account="bob", withdrawn=S, deposited=V),
    shutdown_validator=dict(owner="alice"), hardfork=dict(hardfork_id=18),
    content_payout_update=dict(author="alice", permlink="p"),
    content_benefactor_reward=dict(benefactor="bob", author="alice", permlink="p", reward=S),
    return_vesting_delegation=dict(account="alice", vesting_shares=S),
    committee_cancel_request=dict(request_id=1), committee_approve_request=dict(request_id=1),
    committee_payout_request=dict(request_id=1), committee_pay_request=dict(worker="alice", request_id=1, tokens=V),
    validator_reward=dict(validator="alice", shares=S),
    receive_award=dict(initiator="alice", receiver="bob", custom_sequence=BIG, memo="m", shares=S),
    benefactor_award=dict(initiator="alice", benefactor="carol", receiver="bob", custom_sequence=1, memo="m", shares=S),
    paid_subscription_action=dict(subscriber="alice", account="bob", level=1, amount=V, period=30, summary_amount=V),
    cancel_paid_subscription=dict(subscriber="alice", account="bob"),
    account_sale=dict(account="alice", price=V, buyer="bob", seller="carol"),
    expire_escrow_ratification=dict({"from": "alice", "to": "bob"}, agent="carol", escrow_id=1, token_amount=V, fee=V,
                                    ratification_deadline=T1),
    bid=dict(account="alice", bidder="bob", bid=V), outbid=dict(account="alice", bidder="bob", bid=V),
    stakeholder_reward=dict(validator="alice", stakeholder="bob", shares=S),
    pm_batch_settle=dict(market_id=BIG, epoch=1, settled_bets=2),
    pm_commit_forfeit=dict(account="alice", commit_id=1, market_id=2, penalty=V, refund=V),
    pm_auto_payout=dict(account="alice", market_id=1, bet_id=2, payout=V),
    pm_dispute_finalize=dict(oracle="alice", market_id=1, winning_outcome=-1, oracle_penalty=V),
    pm_dispute_auto_close=dict(oracle="alice", market_id=1, oracle_penalty=V),
    pm_oracle_missed_penalty=dict(oracle="alice", market_id=1, slashed=V),
    pm_lazy_recall=dict(market_id=1, recalled=V),
    pm_leverage_liquidate=dict(account="alice", position_id=1, market_id=2, cancel_value=V, pool_received=V,
                               bettor_received=V, reason=255),
    pm_leverage_resolve=dict(account="alice", position_id=1, market_id=2, won=True, pool_received=V, bettor_received=V,
                             outcome_index=-1, leverage=300),
    pm_market_accepted=dict(oracle="alice", creator="bob", market_id=1, oracle_fee_percent=5, oracle_fixed_fee=V,
                            self_oracle=True),
    pm_payout=dict(account="alice", market_id=1, bet_id=2, side=-1, outcome_index=3, amount=V, payout=V),
    pm_ban_expired=dict(account="alice", oracle=True, creator=False),
    pm_market_expired=dict(oracle="alice", creator="bob", market_id=1, refunded_liquidity=V),
    pm_dispute_opened=dict(oracle="alice", disputer="bob", market_id=1, proposed_outcome=-1),
    pm_early_exit_claim_paid=dict(account="alice", market_id=1, kind=1, outcome_index=2, claimed=V, paid=V),
    pm_lp_payout=dict(account="alice", market_id=1, principal=V, income="0.001 VIZ", charge=VIZ0),
    validator_equivocation=dict(validator="alice", round=7, first_block_id=B1, second_block_id=B2))
EMPTY = {"permlink": "", "content_permlink": "", "memo": ""}
for name, body in VIRTUAL.items():
    op(name, body, {k: v for k, v in EMPTY.items() if k in body})

# --- what JSON cannot say: odd bytes that C++ still decodes
ALICE, BOB = "05616c696365", "03626f62"
ONE_VIZ = "e8030000000000000356495a00000000"


def raw_op(name, hexes):
    emit("operation", f"raw/{name}", hex=hexes.replace(" ", ""))


raw_op("transfer_memo_not_utf8", f"02 {ALICE}{BOB}{ONE_VIZ} 02ff41")
raw_op("transfer_memo_surrogate", f"02 {ALICE}{BOB}{ONE_VIZ} 03eda080")
raw_op("transfer_memo_overlong", f"02 {ALICE}{BOB}{ONE_VIZ} 02c080")
raw_op("transfer_memo_noncharacter", f"02 {ALICE}{BOB}{ONE_VIZ} 03efbfbf")
raw_op("transfer_memo_control_characters", f"02 {ALICE}{BOB}{ONE_VIZ} 21{bytes(range(32)).hex()}7f")
raw_op("transfer_memo_nul", f"02 {ALICE}{BOB}{ONE_VIZ} 0100")
raw_op("transfer_padded_varints", f"8200 8580 00616c696365 838080 00626f62 {ONE_VIZ} 8000")
raw_op("transfer_overflowing_varint", f"8280808070 {ALICE}{BOB}{ONE_VIZ} 00")
raw_op("transfer_name_33_bytes", f"02 21{'61' * 33}{BOB}{ONE_VIZ} 00")
raw_op("transfer_name_with_nul", f"02 06616263006465{BOB}{ONE_VIZ} 00")
raw_op("transfer_name_32_bytes_with_nul", f"02 20616200{'63' * 29}{BOB}{ONE_VIZ} 00")
raw_op("transfer_name_not_utf8", f"02 03ff6161{BOB}{ONE_VIZ} 00")
raw_op("transfer_symbol_unprintable", f"02 {ALICE}{BOB} e803000000000000 0f56495a00000000 00")
raw_op("transfer_symbol_eight_bytes", f"02 {ALICE}{BOB} e803000000000000 0356495a56495a56 00")
raw_op("committee_url_not_utf8", f"23 {ALICE} 01ff {BOB} 0000000000000000 0356495a00000000 {ONE_VIZ} 80970600")
raw_op("claim_secret_not_utf8", f"2c {ALICE}{BOB} 01ff")
raw_op("custom_id_not_utf8", f"0a 00 01{ALICE} 01ff 025b5d")
raw_op("custom_json_not_utf8", f"0a 00 01{ALICE} 00 03 22ff22")
raw_op("custom_json_with_nul", f"0a 00 01{ALICE} 00 03 220022")
raw_op("custom_unsorted_duplicate_names", f"0a 04 {BOB}{ALICE}{BOB} 0162 00 00 025b5d")
# Omitted: a flat_set<account_name_type> can hold names equal as text but differing in bytes
# after a NUL (word comparator); both pack back to the same text, so C++ is not idempotent on its
# own output and no byte-exact fixture exists. Rust dedups text-equal names (safe for consensus;
# adversarial P2P-only divergence, noted for stage 4).
raw_op("metadata_json_not_utf8", f"15 {ALICE} 03 22ff22")
raw_op("agent_addon_not_utf8", f"69 {ALICE} 0161 {'02' * 33} 00 00000000 01 01ff 00")
raw_op("pm_salt_not_utf8", f"48 {ALICE} 0100000000000000 01 ffff {ONE_VIZ} 01ff 0000000000000000 00")
raw_op("recover_auth_names_equal_as_text",
       f"0d {ALICE} 01000000 02 0361626300 0100 046162630064 0200 00 01000000 00 00 00".replace("0361626300", "0461626300"))
raw_op("extensions_duplicate_void", f"0e {ALICE}{BOB} 03 00 00 00")
raw_op("content_extension_duplicate", f"01 00 00 {ALICE} 00 00 0162 0000 00 02 00 01 {ALICE} 0100 00 01 {BOB} 0200")

# --- authority
emit("authority", "empty", json=NO_AUTH)
emit("authority", "keys", json=KEY_AUTH)
emit("authority", "accounts", json=auth(1, [("bob", 1), ("alice", 1)]))
emit("authority", "mixed", json=auth(4294967295, [(n, i) for i, n in enumerate(NAMES)], [(KEY3, 3), (KEY2, 1), (KEY, 2)]))
emit("authority", "raw_duplicates", hex=f"01000000 03 {BOB}0100 {ALICE}0200 {BOB}0300 02 {'02' * 33}0100 {'02' * 33}0200".replace(" ", ""))

# --- header extensions, QC and TC
QC = [3, dict(block_num=5, block_id=B1, round=9, signatures=[[n, sig(n)] for n in NAMES])]
TC = [4, dict(round=9, votes=[[n, dict(high_qc_round=i, signature=sig(n))] for i, n in enumerate(NAMES)])]
PROOF = [5, dict(validator="alice", round=9, first=dict(block_num=5, block_id=B1, signature=sig(1)),
                 second=dict(block_num=5, block_id=B2, signature=sig(2)))]
TC2 = [6, dict(round=9, votes=[[n, dict(high_qc_round=i, high_qc_block_id=block_id(i, n), signature=sig(n))]
                               for i, n in enumerate(NAMES)])]
VERSION, VOTE = [1, "4.4.4"], [2, dict(hf_version="4.5.0", hf_time=T1)]
for name, ext in dict(version=VERSION, hardfork_version_vote=VOTE, qc=QC, tc=TC, equivocation=PROOF, tc_v2=TC2,
                      void=[0, {}], qc_empty=[3, dict(QC[1], signatures=[])]).items():
    emit("header_extension", name, json=ext)
emit("header_extension", "raw_qc_unsorted_duplicates",
     hex=f"03 05000000 {B1} 09000000 03 0162{sig(1)} 026161{sig(2)} 0162{sig(3)}".replace(" ", ""))

# --- transactions and blocks


def transaction(ops, extensions=()):
    return dict(ref_block_num=65535, ref_block_prefix=4294967295, expiration=T1, operations=ops, extensions=list(extensions))


CUSTOM = ["custom", dict(required_active_auths=[], required_regular_auths=["alice"], id="x", json="{}")]
TXS = [transaction([TRANSFER]), transaction([TRANSFER, CUSTOM, nested_proposal(2)], VOID), transaction([CUSTOM])]
emit("transaction", "no_operations", json=transaction([]))
for i, tx in enumerate(TXS):
    emit("transaction", f"tx{i}", json=tx)
SIGNED = [dict(tx, signatures=[sig(f"{i}{j}") for j in range(i)]) for i, tx in enumerate(TXS)]
for i, tx in enumerate(SIGNED):
    emit("signed_transaction", f"{i}_signatures", json=tx)


def header(extensions, validator="alice"):
    return dict(previous=block_id(90027644, 3), timestamp=T1, validator=validator,
                transaction_merkle_root=block_id(0, 4), extensions=extensions, validator_signature=sig(5))


HEADERS = dict(plain=[], qc=[QC], qc_tc2=[TC2, QC], proof=[PROOF], all=[TC2, PROOF, TC, QC, VOTE, VERSION, [0, {}]],
               same_kind_twice=[VERSION, [1, "1.2.3"]])
for name, extensions in HEADERS.items():
    emit("signed_block_header", name, json=header(extensions))
    emit("signed_block", f"{name}_empty", json=dict(header(extensions), transactions=[]))
emit("signed_block_header", "long_validator_name", json=header([], "v" * 40))
for count in range(1, 8):
    txs = list(itertools.islice(itertools.cycle(SIGNED), count))
    emit("signed_block", f"{count}_transactions", json=dict(header([QC]), transactions=txs))

# --- fc's own idea of valid JSON, which decides whether a custom operation is accepted
JSON_TEXTS = ["", " ", "{}", "[]", " {}", "{} ", "{}\n", "{}x", "null", "nul", "true", "tru", "truex", "true x", "falsey",
              "n", "t", "f", "x", "warning", "nan", "1", "-", "-1", "+1", "01", "1.", ".1", ".", "-.", "-.5", "1.2.3", "1..",
              "1e5", "1e", "1.5e5", "-a", "1a:/-_.b", "1a b", "1 ", "18446744073709551615", "18446744073709551616",
              "-9223372036854775808", "-9223372036854775809", "00018446744073709551615", "1" * 400 + ".0", "0." + "0" * 400 + "1",
              "1" * 308 + ".0", "1" * 309 + ".0", "2" + "0" * 308 + ".0",
              '"', '"a', '"a"', '"a""', '"\\"', '"\\""', '"\\u0000"', '"\\', '"\x04"', '"\x01"', '"\n"', '"é"', "'a'",
              "[1,2]", "[1 2]", "[,]", "[,,1,,]", "[1", "[1,", "[", "]", "[[]", "[]]", "[1}", "[a]", "[trux]", "[tru x]",
              "[null1]", "[1\"a\"]", "[\"a\"1]", "[ ]", "[\t1\r]", "[1\x0b2]", "{\"a\":1}", "{\"a\" : 1 }", "{\"a\":}", "{\"a\"}",
              "{\"a\",1}", "{a:1}", "{\"a\":1 \"b\":2}", "{,\"a\":1,,}", "{\"a\":1", "{1:1}", "{\"a\":{\"b\":[{}]}}", "{ }", "{\"a\":\"b\"}x",
              "t\\", "t\\n", "t\\n\\", "tr\\xé", "trueé", "t\\né", "t\x00", "true\x00", "[t\x00]", "[t\x001]", "1\x00", "\x00", "{\"a\":\x00}",
              "1a\x00", "1a\t", "t\n", "t\r", "1a\r", "\xff", "\x04", "[\x04]", "[t\\", "1a\\", "1\\", "-\\", "//", "/*a*/1", "Infinity",
              "[" * 50 + "]" * 50, "{\"a\":" * 50 + "1" + "}" * 50, "[" * 1000 + "]" * 1000]
rng = random.Random(18)
PIECES = ['{', '}', '[', ']', ',', ':', '"', '"a"', '"b":', ' ', '\n', '\t', '\r', '\\', '0', '12', '-', '.', 'e', 'null', 'true', 'false',
          'n', 't', 'f', 'x', '_', '/', '\x04', 'é', '\x0b', '{"k":', '[1']
for _ in range(3000):
    JSON_TEXTS.append("".join(rng.choice(PIECES) for _ in range(rng.randint(1, 7))))
for _ in range(1500):
    # Mostly well-formed text with one small injury.
    text = json.dumps(rng.choice([{"a": [1, -2.5, None, {"b": "c"}]}, [True, "x\\y", {}], {"k": {"z": []}}]))
    at = rng.randrange(len(text))
    JSON_TEXTS.append(text[:at] + rng.choice(["", *PIECES]) + text[at + rng.randint(0, 1):])
for i, text in enumerate(dict.fromkeys(JSON_TEXTS)):
    emit("json_text", str(i), hex=(b"\xff" if text == "\xff" else text.encode()).hex())

for i, text in enumerate(["1.000 VIZ", "1.00 VIZ", "1 VIZ", " 1.000 VIZ\n", "+1.000 VIZ", "-1.000 VIZ", "-1.500 VIZ", "-0.001 VIZ",
                          "1.000", "1.000VIZ", "1.000  VIZ", "1.000 ", "1 V.Z", ".5 VIZ", "1. VIZ", "1.5", "1.-5 VIZ", "1.+5 VIZ", "1e3 VIZ",
                          "1.000 SHARES", "1.000000 SHARES", "1.000 SEVENCH", "1.00000000000000 VIZ", "1.000000000000000 VIZ",
                          "9223372036854775.807 VIZ", "", " ", "VIZ", "0x1 VIZ", "1.000 viz", "1.000 \u00e9", "1,000 VIZ"]):
    emit("asset_text", str(i), text=text)

for line in lines:
    print(json.dumps(line, ensure_ascii=False, separators=(",", ":")))
