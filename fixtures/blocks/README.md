# Mainnet block fixtures

Real VIZ mainnet blocks fetched from `https://api.viz.world` by `tools/fetch_blocks.sh`
(no identifying headers, ≤5 requests/second). Each `<num>.json` is:

```json
{"num": N, "block_id": "...", "raw": "<base64 of raw_block.get_raw_block [N]>",
 "json": <database_api.get_block [N]>, "signing_key": "VIZ…" | null}
```

`mainnet_blocks.rs` decodes `raw`, re-encodes to identical bytes, and checks the
block id, transaction merkle root, JSON form, and (when `signing_key` is set) the
recovered signee.

## Reached range

Fetched 2027-01-02. The endpoint is a pruned node: at fetch time the head was
90037383 and the earliest block it still served was around 89.3M. 1002 fixtures:

- **300 consecutive** recent blocks ending at head (90037074..90037373).
- **block 90027645** (explicitly requested by the plan).
- **700 sampled** evenly across 89300000..head (step 1053). These carry
  `"signing_key": null` — a validator's signing key can change over time, so the
  signee check is skipped for them.

VIZ is quiet: only 12 of the 1002 blocks contain any transactions. The operation
types actually exercised by these blocks are reported by the
`operation_ids_seen_in_fixtures` test; the full 107-operation surface is pinned by
the C++ vectors (`fixtures/samples.vectors.jsonl`), not by these blocks.
