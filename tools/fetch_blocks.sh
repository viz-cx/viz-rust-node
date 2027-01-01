#!/bin/sh
# Fetch mainnet block fixtures from the public node into fixtures/blocks/<num>.json.
#
#   fetch_blocks.sh <from> <to> [step]
#
# Each block N gets: the base64 raw_block, the database_api.get_block JSON, the block id, and
# (only for consecutive runs, step 1) the validator's current signing key — a validator's key can
# have changed since an old block, so sampled runs (step > 1) store signing_key: null.
#
# At most ~5 requests/second; no identifying headers.
set -eu

API="https://api.viz.world"
FROM=$1
TO=$2
STEP=${3:-1}
OUT="$(dirname "$0")/../fixtures/blocks"
mkdir -p "$OUT"

rpc() { # api method params_json
    curl -s --max-time 30 "$API" -H 'content-type: application/json' \
        --data "{\"jsonrpc\":\"2.0\",\"method\":\"call\",\"params\":[\"$1\",\"$2\",$3],\"id\":1}"
}

# Cache signing keys per validator within a run (few distinct validators).
keydir=$(mktemp -d)
trap 'rm -rf "$keydir"' EXIT
signing_key() {
    if [ -f "$keydir/$1" ]; then cat "$keydir/$1"; return; fi
    k=$(rpc validator_api get_validator_by_account "[\"$1\"]" | jq -c '.result.signing_key // null')
    sleep 0.2
    echo "$k" >"$keydir/$1"
    echo "$k"
}

n=$FROM
while [ "$n" -le "$TO" ]; do
    raw=$(rpc raw_block get_raw_block "[$n]")
    sleep 0.2
    blk=$(rpc database_api get_block "[$n]")
    sleep 0.2
    block_id=$(echo "$raw" | jq -r '.result.block_id')
    raw_b64=$(echo "$raw" | jq -r '.result.raw_block // empty')
    if [ -z "$raw_b64" ] || [ "$block_id" = "0000000000000000000000000000000000000000" ]; then
        echo "skip $n (not served)" >&2
        n=$((n + STEP))
        continue
    fi
    if [ "$STEP" -eq 1 ]; then
        validator=$(echo "$blk" | jq -r '.result.validator')
        key=$(signing_key "$validator")
    else
        key=null
    fi
    jq -n --argjson num "$n" --arg id "$block_id" --arg raw "$raw_b64" \
        --argjson json "$(echo "$blk" | jq '.result')" --argjson key "$key" \
        '{num:$num, block_id:$id, raw:$raw, json:$json, signing_key:$key}' >"$OUT/$n.json"
    n=$((n + STEP))
done
