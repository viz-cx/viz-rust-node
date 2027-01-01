#!/bin/sh
# Builds dump_vectors from the viz-cpp-node worktree given as $1. Output: docker volume viz-vectors-build.
set -e
docker run --rm --platform linux/amd64 -v "$1":/src -v viz-vectors-build:/build \
  vizblockchain/vizd:boost-base-1.91-noble sh -ec '
    cmake -S /src -B /build -DCMAKE_BUILD_TYPE=Release -DBOOST_ROOT=/usr/local \
      -DBUILD_SHARED_LIBRARIES=FALSE -DCHAINBASE_CHECK_LOCKING=FALSE
    # Without .git in the submodules fc has no revision stamp; any number will do.
    sed -i s/HEAD-HASH-NOTFOUND/0/ /build/thirdparty/fc/git_revision.cpp
    # secp256k1 is a nested autotools make and breaks on the parent jobserver, so it goes first.
    make -C /build project_secp256k1
    make -C /build -j4 dump_vectors'
