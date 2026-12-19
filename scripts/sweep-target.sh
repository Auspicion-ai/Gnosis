#!/usr/bin/env bash
# Prune stale Rust build artifacts without a full rebuild.
#
#   scripts/sweep-target.sh                  # cargo-sweep to 20 GB, then keep the
#                                            # newest 2 build generations
#   SWEEP_MAXSIZE=30GB scripts/sweep-target.sh
#   SWEEP_AGE_DAYS=14 scripts/sweep-target.sh   # age mode instead: older than 14 days
#   SWEEP_KEEP_GENERATIONS=3 scripts/sweep-target.sh
#   scripts/sweep-target.sh --dry-run
#
# Two different things grow in `target/`, and only one of them is visible to
# cargo-sweep (https://github.com/holmgr/cargo-sweep, 0.8), which understands
# `target/debug/deps` and `target/debug/incremental`:
#
#   1. the incremental/dep cache        — cargo-sweep's job (the size or age mode
#                                         below);
#   2. `target/debug/build/<pkg>/<hash>/out` — one directory per build-script
#                                         run, holding the linked binary a build
#                                         generation produced. Cargo never
#                                         deletes the old ones and cargo-sweep
#                                         cannot see them, so a long TDD session
#                                         can leave hundreds behind (Gnosis hit
#                                         249 generations / 44 GB on 2026-12-19).
#                                         Step 2 prunes all but the newest N.
#
# Step 2 is safe only while nothing is building: deleting the `out` directory a
# live rustc is writing into corrupts that build. It therefore REFUSES to run
# if cargo/rustc/rust-lld is alive, and refuses before step 1 too (a sweep under
# a live build can pull an artifact out from under it).
#
# Cost of step 2: the next build re-runs the package's build script and relinks
# its test binaries once. That is cheap next to carrying tens of GB.
set -euo pipefail
cd "$(dirname "$0")/.."

KEEP="${SWEEP_KEEP_GENERATIONS:-2}"
DRY_RUN=0
for arg in "$@"; do
    [ "$arg" = "--dry-run" ] && DRY_RUN=1
done

# --- guard: never prune or sweep under a live build -------------------------
live="$(pgrep -x cargo; pgrep -x rustc; pgrep -x rust-lld; true)"
if [ -n "$live" ]; then
    echo "[REFUSED] a build is running (cargo/rustc/rust-lld: $(echo $live | tr '\n' ' '))." >&2
    echo "          Re-run when it has finished — pruning or sweeping mid-build corrupts it." >&2
    exit 3
fi

# --- step 1: the cache (cargo-sweep) ---------------------------------------
if [ -n "${SWEEP_AGE_DAYS:-}" ]; then
    cargo sweep -t "${SWEEP_AGE_DAYS}" "$@"
else
    cargo sweep --maxsize "${SWEEP_MAXSIZE:-20GB}" "$@"
fi

# --- step 2: the build-generation graveyard --------------------------------
# For every package under target/debug/build, keep the newest $KEEP generation
# directories (by mtime) and remove the rest.
shopt -s nullglob
pruned=0
freed_kb=0
for pkgdir in target/debug/build/*/; do
    [ -d "$pkgdir" ] || continue
    # Only directories that actually hold an `out` tree are generations; a
    # package's build dir can also hold a plain `out` (no hash) or metadata.
    mapfile -t gens < <(find "$pkgdir" -mindepth 1 -maxdepth 1 -type d -printf '%T@ %p\n' \
        | sort -rn | awk 'NR>'"$KEEP"' { sub(/^[^ ]+ /, ""); print }')
    [ "${#gens[@]}" -eq 0 ] && continue
    for gen in "${gens[@]}"; do
        case "$gen" in */out) continue ;; esac
        kb=$(du -sk "$gen" 2>/dev/null | awk '{print $1}')
        if [ "$DRY_RUN" -eq 1 ]; then
            echo "[dry-run] would remove $gen (${kb} KB)"
        else
            rm -rf "$gen"
        fi
        pruned=$((pruned + 1))
        freed_kb=$((freed_kb + kb))
    done
done

if [ "$pruned" -eq 0 ]; then
    echo "[INFO] no stale build generations to prune (keeping the newest $KEEP per package)"
else
    if [ "$DRY_RUN" -eq 1 ]; then
        echo "[INFO] would prune $pruned build generation(s), ${freed_kb} KB"
    else
        echo "[INFO] pruned $pruned build generation(s), ${freed_kb} KB (kept the newest $KEEP per package)"
    fi
fi
