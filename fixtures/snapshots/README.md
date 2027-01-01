# Mainnet snapshot

`snapshot-block-90039600.vizjson` was made by a C++ node and downloaded from the public snapshot
peer `seed1.viz.world:8092` on 2027-01-02.

    sha256 b0d2718530a7cf347707495cbb9d2e4cf31ade85284a6839244a08e6ce97b40f

The file is zlib-compressed JSON, `{"header":{…},"state":{…}}`: 4.2 MB, 37.5 MB unpacked. The tests
read it into Rust types and write it back, and the JSON must be the same byte for byte.

Fetch a fresh one (peers limit connections per hour):

    python3 tools/fetch_snapshot.py seed1.viz.world 8092 <dir>
