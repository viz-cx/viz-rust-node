//! Reads a snapshot and writes it back: `roundtrip <in.vizjson> <out.vizjson>`.

use std::path::Path;
use viz_protocol::CHAIN_ID;
use viz_store::snapshot::{SnapshotError, read_file, write_file};

fn main() -> Result<(), SnapshotError> {
    let args: Vec<String> = std::env::args().collect();
    let [_, from, to] = args.as_slice() else {
        eprintln!("usage: roundtrip <in.vizjson> <out.vizjson>");
        std::process::exit(2);
    };
    let (header, state) = read_file(Path::new(from), &CHAIN_ID)?;
    println!("block {}, LIB {}", header.snapshot_block_num, header.last_irreversible_block_num);
    for (section, count) in state.object_counts() {
        println!("{count:>8} {section}");
    }
    write_file(Path::new(to), &state, header.snapshot_creation_time)
}
