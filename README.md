# viz-rust-node

A second, independent implementation of the VIZ blockchain node, in Rust. It starts from a
snapshot and implements only the rules of the current hardfork (HF18). The C++ node
([viz-cpp-node](https://github.com/VIZ-Blockchain/viz-cpp-node)) is the specification.

Work in progress. So far there are three crates:

- `crates/viz-protocol`: every block, transaction and operation type, with its binary and JSON
  form, ids, digests, signatures and stateless validation. No I/O.
- `crates/viz-chain`: the chain state, one struct per C++ chain object, in tables ordered by id.
  Objects marked `unverified` have no rows on mainnet, so only hand-made samples check them.
- `crates/viz-store`: reads and writes the snapshot files of C++ nodes.

## Test

    cargo test --workspace

`fixtures/` holds reference vectors made by the C++ code (`tools/cpp-vectors`) and real mainnet
blocks (`tools/fetch_blocks.sh`). `fixtures/snapshots/` has a real mainnet snapshot, which must
survive reading and writing back byte for byte.

## Try a fresh snapshot

    python3 tools/fetch_snapshot.py seed1.viz.world 8092 <dir>
    cargo run --release -p viz-store --example roundtrip -- <dir>/snapshot-block-<num>.vizjson out.vizjson
