# Session handoff — 2026-12-25

**One line:** the wiki-scoped ontology arc (`ONTOLOGY-WIKI-SCOPED`) is **complete on three
stacked branches**; `main` is where the settings/export/import units left it; nothing is
half-written and no test is red. The next actions are the **merge queue** (yours) and then
the **owed list** (the next unit).

This document is a resume point, not a contract. The contracts are the `docs/specs/*.md`
files named in §8; the live trackers are `docs/next-steps.md`, `docs/pending.md`,
`docs/decisions.md`, `docs/defects.md` and `docs/HANDOFF.md`.

> This file rides the stage-3 branch (`feat/ontology-import`), so it merges with PR 3.
> Read it as "the state at the end of the 2026-12-24/25 session", not as a standing doc.

## 1. Tree state (verified 2026-12-25)

| ref | SHA | state |
| --- | --- | --- |
| `main` | `fccbe55` | the three ontology merges (**#27**, **#28**, **#29**) over `dfba5e5` (settings #24, export #25, import #26); **its tree is byte-identical to the measured `3163418`** |
| `feat/ontology-wiki-scope` | `d203262` | **merged, PR #27** — branch deleted on origin |
| `feat/ontology-export` | `07074f2` | **merged, PR #28** — deleted on origin |
| `feat/ontology-import` | `3163418` | **merged, PR #29** — deleted on origin |
| `docs/consumer-ontology-guide` | `dd7df01` | **NOT merged** — 56 commits behind `main` and **semantically stale against the arc**, so it needs a revision pass, not a rebase (§4) |

Working tree clean, no untracked files, no leftover `cargo` or `gnosis-server` processes.
The three PRs were opened and merged on 2026-12-25; the "prepared, not opened" state this
document was committed with was true of the environment (no `gh`, no token), not of you.

**Census in force** (pinned by `tests/` and `engine-wire-contract.md` §11/§14): route rows
**47**, distinct paths **40**, live `router()` registrations **41**, non-exempt AUTH rows
**46**; `ENGINE_ENDPOINTS` **11**; §11 codes **24**; `StoreError` **24**; `/changes` kinds
**21**; `BATCH_METHODS` **8**; `INIT_CONSTRAINTS` **7**; `registrySchemaVersion` **4**.

## 2. What is done

**Earlier this session (already on `main`):** the per-wiki settings record (#24), the wiki
export (#25) and the wiki import (#26) — the backup story closed out-in/in.

**`ONTOLOGY-WIKI-SCOPED`, in three stages:**

| stage | what it added | cells | blind set | errata |
| --- | --- | --- | --- | --- |
| 1 | one registry **per wiki** (`:Meta{name:'ontology_registry_wiki', wiki_id}`) with a store-level record holding only layout/format/migration log; the one-transaction **format 3 → 4 fork** (zero-wiki fork refuses with a named reason; `FORK_WALL_CLOCK_CEILING` warns, never refuses); `GET /wikis/:id/ontology` (row 47) and the store-level conjunction | 30 | 17/17 | E6 |
| 2 | the export's **13-member** per-wiki `ontology` block; the top-level **`ontology_version`** as the pair partner of `watermark` (sandwiched `o1` → content → `o2`); the **`instance`** item kind and `counts.instances` | 20 | 17/17 | E7 |
| 3 | the import **restores** the block's declarations (ordinary declare semantics, hashes recomputed against the target wiki, custom constraints actually created) **and** the instance rows, in its one transaction; `version` **from the block**, never recomputed; log restored and bounded at 256; `dropped.*` are counts (`0`), the orphan arm refuses | 19 | 12/12 | E8 |

**What the four independent reviews found** (the reason this arc took the shape it did):

- stage 1: **4 CRITICAL / 4 HIGH** — a store-global second source of truth, a fork that
  could refuse at runtime, the instance-write fallback; then a delta **CRITICAL** — the
  zero-count fork branch left the legacy fields and **self-bricked the next open**;
- stage 2: **CRITICAL AR2-01** — the second token was sampled **once, after** the content,
  the exact tear the pair exists to see (fixed by the sandwich);
- stage 3: **2 HIGH / 6 MEDIUM / 8 LOW** — a duplicate instance identity collapsed to one
  row while `dropped` said `0`, and a block lifted from another wiki was **re-based** onto
  the target (both now `400`, naming the members);
- the stage-3 blind set then found one more: a post-dating log refusal named the versions
  but **not the entry's `op`** — fixed in the decoder, the cell untouched, 11/12 → 12/12.

## 3. Verification — run this, don't trust this page

```sh
CARGO_BUILD_JOBS=1 cargo build
CARGO_BUILD_JOBS=1 cargo test -- --test-threads=1    # one run, alone
```

Expected: **1692 passed / 0 failed / 4 ignored over 93 result lines**
(5 unittests + **87** integration binaries + 1 doctest). Targeted suites:
`ontology_import` **19**, `wiki_import` **41**, `ontology_export` **20**,
`ontology_wiki_scope` **30**, `props_a2` **9**; blind sets **12/12**, **17/17**,
**17/17**, **23/23**, **17/17**, **26/26**; clippy = the four pre-existing
`blind_ontology_facts_greens` dead-code warnings; `fmt --check` clean.

**Box discipline** (this machine is memory-tight — ignoring it produces spurious
failures): **one `cargo` at a time** (`pgrep -x cargo`; never `pgrep -f` — it matches
itself), serial `--test-threads=1`, and `scripts/sweep-target.sh` to prune
`target/debug/build/<pkg>/<hash>` generations (it refuses mid-build).

## 4. Merge queue — **DONE** (#27–#29); the one remaining branch is stale

Merged in order on 2026-12-25: **#27** `feat/ontology-wiki-scope` (`e066677`), **#28**
`feat/ontology-export` (`f2b460a`), **#29** `feat/ontology-import` (`fccbe55`), each based
on the previous branch, then the three branches were deleted on origin. **`main`'s tree is
byte-identical to `3163418`**, so every branch-measured green carries unchanged — confirmed
by a full run on `main` (§3).

The PR bodies written to `/tmp/opencode/prs/` are history now; their content is also in the
three close-out commit messages (`d203262`, `07074f2`, `b5be1b1`) and in the merge commits.

### `docs/consumer-ontology-guide` (`dd7df01`) must **not** be merged as it stands

It is the one branch left, 56 commits behind, and it **merges cleanly but teaches the
pre-arc model** — a textual rebase would publish documentation that contradicts the
contract:

| where | what it says | in force since |
| --- | --- | --- |
| §1 (lines 92–97) | *"One global registry per engine store — **not one per wiki**… there is no per-wiki scope"* | stage 1: the registry is **per wiki**; the store-level record keeps only layout/format/migration log |
| §2 / §4.1 | `GET /ontology` named as **the** read surface; a route table of **six** rows (23–28); *"the table now carries 41 rows"* | row **47** `GET /wikis/:id/ontology` exists, the table carries **47**, and the instance read plus the three declaration routes require **`wikiId`** |
| §7 | the refusal table has no wiki-scoping refusals | a declaration in the wrong wiki, a block whose `wiki_id`/`wiki_term` disagrees, and the per-wiki `valid:false` are all classified refusals now |
| §8 items 3 and 12 | *"The registry is store-global (Q2). Two wikis on one store **cannot** hold different type sets"*; *"a value above 3 is a `valid:false` data inconsistency"* | false since stage 1; `registrySchemaVersion` **4** is the current format |
| throughout | no export/import carriage | stage 2/3: the artifact's per-wiki `ontology` block, the `(watermark, ontology_version)` pair, `kind:"instance"`, and the import's restore-or-refuse |

**The work is a revision, not a rebase:** rewrite the guide against `ontology-wiki-scoped-review.md`
(stages 1–3), `wiki-export-review.md` REVISION 6 and `wiki-import-review.md` REVISION 5,
with `engine-wire-contract.md` §14.14–§14.16 as the consumer source; then rebase, then PR.
Filed as `docs/defects.md::CONSUMER-ONTOLOGY-GUIDE-STALE` so it cannot be merged by
accident.

## 5. What is owed — the next unit

Nothing in the arc is unfinished; the debt is enumerated, each row with an owner and a
trigger (the full block is `docs/pending.md` §"What is owed"):

| item | what it is | owner / trigger |
| --- | --- | --- |
| **T-OW-28** | the rename's wiki-scoped label move has no dedicated cell | next ontology unit's ledger / next pass touching rename or `hard_remove` |
| **T-OW-29** | fork atomicity beyond the file-level kill | durable-store/fork revision / any change to the fork transaction |
| **T-OW-52** | the file-level SIGKILL cell for the fork | durable/live battery / next live or soak run |
| **hidden-shim migration** | 332 call sites still use the `#[doc(hidden)]` single-wiki shims | next wire-boundary pass / first route needing `_in`/`_scoped` |
| **`EXPORT-INSTANCE-FAMILY-O-ANNOTATIONS`** | the export materialises the wiki's whole annotation family per page | later export/catalog unit / an instance page costlier than a doc/fact page |
| **`EXPORT-VALIDITY-WHOLE-STORE-SWEEP`** | a dirty per-wiki export runs the whole-store §6.4 sweep | later ontology/performance unit / budgeted multi-wiki export latency |
| **`IMPORT-VALIDITY-WHOLE-STORE-SWEEP-UNDER-LOCKS`** | the import's post-commit sweep runs whole-store **while all three guards are held** | same unit — **fix with the export row** / budgeted import latency |
| **provenance exception** | the flag-clearing declare is the one block-visible write outside the token | the export's consumer contract / any change to that write or the token |
| **settings blind-set flake** | reported, **never reproduced** (green in every 2026-12-24 run) | settings unit's next pass / first red run of that target |

**Suggested grouping for the next pass:** the three sweep/cost rows are one fix (a
wiki-scoped §6.4 sweep used by the read, the export **and** the import) — do them as one
ontology/performance unit rather than three patches. The four stage-1 conditions and the
shim migration are test/ledger work and can ride a single wire-boundary pass.

## 6. Stated reach limits (not gaps to rediscover)

- The round trip is a **projection**, not byte identity: `watermark`, `revision` (lands at
  0), `last_seq`, edge `state`, and an **inert** constraint may differ.
- A source block's **`valid:false` is recomputed** on the target (accepted, never copied) —
  a hand-assembled invalid block over self-consistent rows restores as `valid:true`.
- A non-zero `dropped.*` is **unreachable** in this build (every unrestorable row is a
  refusal); the member is the shape a future travel-and-flag arm would fill.
- Pre-fork states (`forked:true`, `definitions:"inherited"`, the provenance flip), the
  `409` "different declaration already in the target" arm (needs a test seed), the
  wiki-term collision, and the durable reopen are **not reachable from the wire**; the
  implementation cells cover them.

## 7. Out of this repo

- **`/Projects/Zodiac`** — the sibling backend. `main` = `0df901a` (pushed): the reconciled
  `docs/specs/zodiac.md`, the design notes and `docs/gnosis-required-contract.md`. Its
  working tree carries a **large untracked set** (`strata/`, `src/`, `tests/`,
  `package.json`, `.github/`, `AGENTS.md`, `IMPLEMENTATION.md`, `NOTICE`, `SOURCE_OFFER`)
  that has **never been committed** — it exists only on this disk. Commit it when working
  there; it predates this session and was not touched.
- The `relate` fork: `git@github.com:Auspicion-ai/relate.git`, branch `gnosis/1.5.0`,
  consumed as a pinned git rev (no local vendored copy is authoritative).

## 8. Where the records are

| topic | file |
| --- | --- |
| the ontology contract (17 clauses, `C-1…C-6`, `T-OW-*`, errata **E6/E7/E8**) | `docs/specs/ontology-wiki-scoped-review.md` |
| the export contract (**REVISION 6**, `D-EX-*`) | `docs/specs/wiki-export-review.md` |
| the import contract (**REVISION 5**, `WI-*`, `D-WI-*`) | `docs/specs/wiki-import-review.md` |
| the consumer appendices | `docs/specs/engine-wire-contract.md` **§14.13–§14.16** |
| the tests | `tests/{ontology_import,ontology_export,ontology_wiki_scope,wiki_import,wiki_export}.rs`, `tests/blind_*.rs`, `tests/props_a2.rs` |
| the debt | `docs/defects.md` (`EXPORT-*`, `IMPORT-*`, `BLIND-SHOULD-HAVE-SETTINGS-FLAKE`, `OW-REFUSED-TERMS-UNOBSERVABLE`) |
| the consumer-facing notice | `docs/HANDOFF.md` (the 2026-12-24 restore notice) |
| the decisions | `docs/decisions.md` (`ONTOLOGY-WIKI-SCOPED` — STAGE 3 LANDED) |

## 9. First three actions

1. **Revise and merge `docs/consumer-ontology-guide`** (§4) — it is the only branch left
   and it currently teaches the store-global model; rewrite it against the landed
   contracts, rebase, then open its PR. (The three arc PRs are merged; `main` is
   `fccbe55` and green at **1692 / 0 / 4 over 93 lines**.)
2. **Start the owed-list unit** — the three sweep/cost rows as one wiki-scoped-sweep
   unit; the four stage-1 conditions and the shim migration as one wire-boundary pass.
3. **Commit Zodiac's untracked tree** when you are next in that repo (§7) — it is the one
   piece of work in this session's neighbourhood that exists nowhere but this disk.
