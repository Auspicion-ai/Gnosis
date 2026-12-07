# Vendored upstream: relate

- **Upstream:** https://github.com/relatedb/relate
- **Tag:** `v1.5.0`
- **Commit:** `2e1b4ad81adb06a7d248f861cfc788a4fb9dfc68` (the `v1.5.0^{}` peel)
- **Licence:** Apache-2.0 (upstream `LICENSE`; ADR-0055)
- **Vendored on:** 2026-12-07, branch `rebase/relate-option-a`
- **Why vendored:** Option A (rebase) needs an in-tree, patchable engine. Upstream
  accepts **issue reports only — no pull requests** (`CONTRIBUTING.md`), so every
  patch is ours and the fork must be self-maintained.

## Layout

`third_party/relate/` is the upstream workspace, kept **out of** the Gnosis
build: the root `Cargo.toml` is not a workspace, and the spike crate
`crates/gnosis-relate` is a **standalone** package built with
`--manifest-path`. It depends on the fork by path:

```toml
relate = { path = "../../third_party/relate/relate/relate" }
```

A vendored workspace cannot be a member of an outer workspace while its crates
inherit `workspace.package.*` from their own root — Cargo resolves the outer
root and fails (`error inheriting 'edition' …`). That is why the spike is
standalone; the product fork should live in its own repository (see
`docs/specs/relate-rebase-review.md` §4.1, decision **D-1**).

## Re-sync procedure

```sh
git clone --depth 1 --branch <new-tag> https://github.com/relatedb/relate /tmp/relate
rsync -a --delete --exclude='.git' /tmp/relate/ third_party/relate/
# then re-apply the patch list below and update this file's tag/commit
```

Do **not** run `cargo fmt`/`clippy` across `third_party/relate` from the Gnosis
workspace root; its own toolchain and lint config are authoritative.

## Patch policy

Every local modification to the vendored tree must be listed here with its
reason, so a re-sync can re-apply or drop it deliberately.

| # | File | Change | Reason | Upstreamable? |
| --- | --- | --- | --- | --- |
| — | — | *(no patches yet — the spike consumes the public API as-is)* | — | — |

## Findings that may remove the need to patch

- `QueryResult.bookmark` / `Connection::commit()` return `relate:<n>`, the
  store's **monotonic commit sequence** (ADR-0502 §7) — the change cursor and
  commit token can be built on it without a fork patch.
- `Database::clone` covers backup/restore; `Database::checkpoint` and the WAL
  give durability; `SHOW INDEXES` exposes index state.
- No trigger mechanism: domain propagation (reference states, community
  staleness) must ride the caller's transaction.
