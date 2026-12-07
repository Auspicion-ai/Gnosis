# relate fork — A1 layout (decision D-1)

- **Status:** DECIDED, 2026-12-07. Owner instruction: *"Take recommended on D-1."*
- **Decision:** **A1** — the fork lives in its **own repository**, consumed by a
  pinned git dependency. No in-tree vendor.
- **Base:** upstream `relatedb/relate`, tag `v1.5.0`,
  commit `2e1b4ad81adb06a7d248f861cfc788a4fb9dfc68`, Apache-2.0.
- **Consumed by:** `crates/gnosis-relate/Cargo.toml`.

## Why A1 (and not a vendored tree)

1. **Nested-workspace inheritance.** A vendored relate workspace cannot be a
   path dependency of an outer Cargo workspace: its crates inherit
   `workspace.package.*` from their own root, and Cargo resolves the outer root
   and fails (`error inheriting 'edition' …`). A git dependency is cloned as its
   own workspace and is the shape upstream itself documents
   (`cargo add --git https://github.com/relatedb/relate relate`).
2. **No generated fork patch.** Keeping the tree vendored means re-applying a
   mechanical manifest normalisation on every re-sync; a git pin needs no patch
   at all.
3. **Size and review.** The v1.5.0 tree is ~55 MB / 4,657 files / ~1.09 M lines.
   It does not belong in a product repo's diff.
4. **Fork hygiene.** Upstream accepts **issue reports only, no pull requests**
   (`CONTRIBUTING.md`). Our patches are commits on our fork, reviewable and
   rebasable; the fork keeps upstream history.

## One-time setup (owner or CI admin)

```sh
# 1. Fork upstream under the suite org (or use the GitHub UI).
gh repo fork relatedb/relate --org Auspicion-ai --clone
cd relate

# 2. Branch from the pinned base.
git checkout -b gnosis/1.5.0 v1.5.0

# 3. Apply fork patches (none today — D-6(b) moved the lexical leg to tantivy).
#    Each patch is one commit, prefixed `gnosis:`.

# 4. Publish and record the revision.
git push -u origin gnosis/1.5.0
git rev-parse HEAD
```

Then swap the pin in `crates/gnosis-relate/Cargo.toml`:

```toml
relate = { git = "https://github.com/Auspicion-ai/relate", rev = "<fork-sha>" }
```

Until the fork exists, the branch pins **upstream's v1.5.0 commit** (the fork's
base), so the spike is buildable and reproducible today.

## Patch policy

- One patch = one commit on `gnosis/<tag>`, subject prefixed `gnosis:`.
- Every patch carries a reason and an upstream-issue link when one exists.
- No patch is merged without a test in the fork (`cargo test -p relate`) and a
  corresponding note in this file.
- **Anticipated patches: none at present.** The two candidates the assessment
  named were retired: the commit sequence is already public
  (`QueryResult.bookmark`), and the lexical leg moved to tantivy (D-6(b)).
  A future patch is only justified if the port needs engine-internal behaviour
  that Cypher cannot express.

## Re-sync (upstream → fork)

```sh
cd relate
git remote add upstream https://github.com/relatedb/relate   # once
git fetch upstream --tags
git rebase upstream/<new-tag> gnosis/1.5.0                   # resolve patch conflicts
cargo test -p relate
```

Then bump the pin in Gnosis, run the spike tests, and re-run the parity gates.

## CI / reproducibility

- The git dependency needs network on a cold build. For hermetic CI, run
  `cargo vendor` **in CI only** (a cache, not a committed tree) or keep the
  cargo git cache warm.
- The pin is a **commit**, never a branch or tag, so a moved tag cannot change
  the build.

## Licence

The fork is Apache-2.0; it keeps upstream's `LICENSE` and `NOTICE` and adds our
copyright only to the files we change. Apache-2.0 is compatible with Gnosis's
AGPL-3.0 (the dependency remains Apache-2.0; the combined work is distributed
under AGPL-3.0 with attribution).

## Branch-history note

The spike branch still contains the earlier vendored-tree commit (`62e9479`,
~1.09 M lines) in its **history**, even though the tree is gone from `HEAD`.
If the branch is to be pushed, squash or rebase it first to drop that commit;
the final tree has no vendor.
