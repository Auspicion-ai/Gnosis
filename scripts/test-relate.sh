#!/usr/bin/env bash
# Full test run for the relate rebase package (crates/gnosis-relate).
#
# Two properties matter on this box (7 GiB RAM, 6 cores):
#
#   1. Build ONCE. `cargo test --no-run` compiles the lib, the server bin and
#      every integration-test binary in a single phase; the run phase then only
#      re-checks freshness, so nothing is rebuilt between test targets.
#   2. Cap the compiler fan-out. `CARGO_BUILD_JOBS` defaults to 2 here (also
#      pinned in ../../.cargo/config.toml); the environment wins, so a bigger
#      machine or CI can raise it: `CARGO_BUILD_JOBS=6 scripts/test-relate.sh`.
#
# Tests themselves are serialized (`--test-threads=1`); the intentional
# concurrency tests fan out inside a single test and join before returning.
# Doc tests are compiled at the end by one rustdoc invocation (no fan-out).
#
# Usage:
#   scripts/test-relate.sh                 # build once, run everything serially
#   scripts/test-relate.sh wire_paged      # build once, run matching tests
#   GNOSIS_RELATE_SKIP_BUILD=1 scripts/test-relate.sh   # run without the build phase
set -euo pipefail

cd "$(dirname "$0")/.."
PKG=crates/gnosis-relate/Cargo.toml
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"

if [ "${GNOSIS_RELATE_SKIP_BUILD:-0}" != "1" ]; then
    echo "test-relate: building once (CARGO_BUILD_JOBS=$CARGO_BUILD_JOBS)"
    cargo test --manifest-path "$PKG" --locked --no-run
fi

exec cargo test --manifest-path "$PKG" --locked -- "$@" --test-threads=1
