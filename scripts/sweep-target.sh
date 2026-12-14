#!/usr/bin/env bash
# Prune stale Rust build artifacts without a full rebuild.
#
#   scripts/sweep-target.sh                  # cap target/ at 20 GB (oldest first)
#   SWEEP_MAXSIZE=30GB scripts/sweep-target.sh
#   SWEEP_AGE_DAYS=14 scripts/sweep-target.sh   # age mode instead: older than 14 days
#   scripts/sweep-target.sh --dry-run
#
# cargo-sweep (https://github.com/holmgr/cargo-sweep, 0.8) understands
# target/debug/deps and target/debug/incremental. This Cargo (1.100) also keeps
# one linked binary per build generation under target/debug/build/<pkg>/<hash>/out;
# when that tree has grown large, `cargo clean` is the only complete reset.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${SWEEP_AGE_DAYS:-}" ]; then
    exec cargo sweep -t "${SWEEP_AGE_DAYS}" "$@"
fi
exec cargo sweep --maxsize "${SWEEP_MAXSIZE:-20GB}" "$@"
