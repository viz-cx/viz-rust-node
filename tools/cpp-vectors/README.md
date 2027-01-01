# C++ reference vectors

`dump_vectors` links the real `viz-cpp-node` protocol library (commit `0a103646`, HF18) and
turns each sample into its authoritative binary/JSON/id/authority encoding. The Rust tests in
`crates/viz-protocol/tests/cpp_vectors.rs` replay these so the Rust codec matches C++ byte for byte.

## Files

- `dump_vectors.cpp` — the dumper; added to the C++ tree under `programs/util/`.
- `make_samples.py` — writes `../../fixtures/samples.jsonl`, one sample per line.
- `build.sh <worktree>` — builds `dump_vectors` from a `viz-cpp-node` worktree into the
  `viz-vectors-build` Docker volume.
- `run.sh` — regenerates both `fixtures/samples.jsonl` and `fixtures/samples.vectors.jsonl`.

## Reproducing

The dumper is built and run under `linux/amd64` emulation from the node's prebuilt toolchain image
`vizblockchain/vizd:boost-base-1.91-noble`. The C++ source is a worktree of `viz-cpp-node` checked
out at `0a103646` (its submodule contents rsynced in, so it has no `.git`; `build.sh` stamps the fc
git revision to `0` because of that).

```sh
# one-time build (≈10 min under emulation)
./build.sh /Users/babin/Develop/VIZ/viz-cpp-node-rust-vectors
# regenerate fixtures whenever make_samples.py changes
./run.sh
```

`run.sh` prints the line counts (samples and vectors must match) and the number of distinct
operation ids seen (must be 107 = ids 0..106).

## Sample format

Input line: `{"kind", "name", "json"}` or `{"kind", "name", "hex"}` (asset_text uses `"text"`).
Output line echoes `kind`/`name` and adds `hex`, `json` (omitted when the bytes are not
printable UTF-8), and for `operation` also `valid`, `error`, and the required-authority sets
`active`/`master`/`regular`/`other`. `transaction`/`signed_*`/`signed_block*` add their ids and
digests; `json_text` adds `valid`+`utf8`; `asset_text` adds `printed` when the text parses.

Some samples carry deliberately non-UTF-8 bytes (names, memos, metadata), so read the vectors file
as bytes, not as UTF-8 text.
