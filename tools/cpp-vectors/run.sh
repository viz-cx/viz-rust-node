#!/bin/sh
# Regenerates fixtures/samples.jsonl and fixtures/samples.vectors.jsonl with the built dumper.
set -e
cd "$(dirname "$0")"
fixtures=../../fixtures
python3 make_samples.py > $fixtures/samples.jsonl
docker run --rm -i --platform linux/amd64 -v viz-vectors-build:/build \
  vizblockchain/vizd:boost-base-1.91-noble /build/programs/util/dump_vectors \
  < $fixtures/samples.jsonl > $fixtures/samples.vectors.jsonl 2> /tmp/dump_vectors.err ||
  { tail -40 /tmp/dump_vectors.err; exit 1; }
wc -l $fixtures/samples.jsonl $fixtures/samples.vectors.jsonl
echo "operation ids seen: $(sort -un /tmp/dump_vectors.err | wc -l) (want 107)"
