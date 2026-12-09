#!/usr/bin/env bash
# Full test run for the relate adapter targets.
#
# U1a: the former standalone relate spike package is folded into the `gnosis`
# package as `gnosis::relate`; its tests are now `tests/relate_*.rs` targets of
# the root manifest (Q-3: the crate is retired, no `[workspace]` is added).
#
# Two properties matter on this box (7 GiB RAM, 6 cores):
#
#   1. Build ONCE. `cargo test --no-run` compiles the lib, the server bins and
#      the moved integration-test binaries in a single phase; the run phase then
#      only re-checks freshness, so nothing is rebuilt between test targets.
#   2. Cap the compiler fan-out. `CARGO_BUILD_JOBS` defaults to 2 here (also
#      pinned in ../.cargo/config.toml); the environment wins, so a bigger
#      machine or CI can raise it: `CARGO_BUILD_JOBS=6 scripts/test-relate.sh`.
#
# Tests themselves are serialized (`--test-threads=1`); the intentional
# concurrency tests fan out inside a single test and join before returning.
#
# Usage:
#   scripts/test-relate.sh                 # build once, run every relate target
#   scripts/test-relate.sh wire_paged      # build once, run matching tests
#   GNOSIS_RELATE_SKIP_BUILD=1 scripts/test-relate.sh   # run without the build phase
set -euo pipefail

cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"

TARGETS=(
    relate_port_store
    relate_port_facts
    relate_port_consistency_integration
    relate_port_agent_memory_integration
    relate_port_graph_integration
    relate_port_rag_query_integration
    relate_port_retrieval_stack_integration
    relate_wire
    relate_wire_paged
    relate_wire_rag
    relate_parity
    relate_spine
    relate_live_feed
    relate_ragstore
    u2b_durability
    u10_finite_scores
)

select=()
for t in "${TARGETS[@]}"; do
    select+=(--test "$t")
done

if [ "${GNOSIS_RELATE_SKIP_BUILD:-0}" != "1" ]; then
    echo "test-relate: building once (CARGO_BUILD_JOBS=$CARGO_BUILD_JOBS)"
    cargo test --locked --no-run "${select[@]}"
fi

exec cargo test --locked "${select[@]}" -- "$@" --test-threads=1
