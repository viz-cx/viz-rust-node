# viz-rust-node

A second, independent implementation of the VIZ blockchain node, in Rust. It starts from a
snapshot and implements only the rules of the current hardfork (HF18). The C++ node
([viz-cpp-node](https://github.com/VIZ-Blockchain/viz-cpp-node)) is the specification.

Work in progress. So far there is one crate:

- `crates/viz-protocol`: every block, transaction and operation type, with its binary and JSON
  form, ids, digests, signatures and stateless validation. No I/O.

## Test

    cargo test --workspace

`fixtures/` holds reference vectors made by the C++ code (`tools/cpp-vectors`) and real mainnet
blocks (`tools/fetch_blocks.sh`).
