# Relate cutover — gate-1 proposal/decision record (D-2, D-3)

- **Status:** GATE 1 RECORD — **APPROVE-WITH-CONDITIONS**, 2026-12-08. This record
  authorizes the *shape* of the cutover and names its units; **no unit's code is
  authorized by this file** (AGENTS.md's spec gate: the reviewer loop must return
  empty **and** the user must give the unit's go-ahead).
- **Decisions recorded:** **D-2** (durability re-pinned to relate's WAL/format)
  and **D-3** (the derived-cache contract retired) — both **accepted by the user
  on 2026-12-07**, written up in `docs/specs/relate-rebase-review.md` §13
  (`:1047-1072`). This file is their cutover realization.
- **Branch:** `rebase/relate-option-a` (`main` untouched; nothing pushed).
- **Inputs:** `docs/specs/relate-rebase-review.md` (D-1…D-6, slices 1–14,
  phase-4 units 1–12, the close-out queue at `:1119-1133`);
  `docs/research/2026-12-07-rebase-onto-oss-graph-engine-assessment.md` (addenda
  1–34); the landed adapter (`src/relate/`, 6,657 lines); the main
  engine's durability/derived surface (`src/store/durable.rs`,
  `src/store/mod.rs`, `src/bin/gnosis_server.rs`); the contracts
  `docs/specs/durable-store-spec.md` (§2.6, §2.6.1, §2.11, §2.12, §2.15) and
  `docs/specs/u4-cursor-paged-reads.md` (§2.2, §2.3, §3.2, §3.9); the five
  trackers.
- **Format:** decision record · scope + invariants · per-decision contract ·
  cutover units · test impact ledger · risks · open questions · verdict.
  Every claim about current behaviour cites `file:line`. Anything not read is
  marked **UNVERIFIED**.
- **No code, no tests, no tracker edits were made for this record**; it is
  read-only evidence plus decisions.

---

## 1. Scope and invariants

### 1.1 What "cutover" means

The main `gnosis` crate's store becomes the relate-backed store:

1. **relate is the only store.** The WAL/graph is the authoritative state; the
   in-memory sharded store (`src/store/mod.rs:2018-2092`) and its JSON artifacts
   (`src/store/durable.rs:276-278`) are retired.
2. **No dual-write in a shipped binary.** Two stores may exist **in one test
   process** (the differential/parity harness the spike already uses,
   `tests/parity.rs`) — never in a served build. The
   assessment's "run both stores in shadow" (§7 phase 4) is therefore a **test
   technique**, not a runtime mode.
3. **The wire contract does not move.** 22 routes, 22 `StoreError` codes with
   `server_status` (`src/server.rs:19-46`), `schemaVersion:1`,
   `idFormat:"opaque-string-v1"`, the SSE frame families, the camelCase method
   discriminator, and the `resultVersion:2` + `commitToken` mutating body
   (`src/wire/crud.rs:487-514`) are unchanged.
4. **The canonical contract is untouched.** `docs/specs/gnosis.md` is not edited
   by any unit here (review `:181`).

### 1.2 Invariants the cutover must preserve

| # | Invariant | Authority |
| --- | --- | --- |
| I-1 | **Single source of truth.** The graph owns triples, vector fields and communities; every lookup index is a derived, **rebuildable** artifact — never a second source of truth. | `docs/specs/gnosis.md` §4.2.7.2; decisions `IMMUTABLE-DERIVED-SNAPSHOT` (`docs/decisions.md:111`), `GRAPH-OWNS-RELATION-AND-MERGE` (`:115`) |
| I-2 | **No stored status mask.** `durability` and the six subsystem flags are read-time projections (`src/store/mod.rs:2723-2741`); a stored mask is the class U3 removed (`docs/specs/durable-store-spec.md` §2.11) | §2.11 |
| I-3 | **Manual override is authoritative.** A manual declaration is never overwritten by an automatic pass; the four override routes stay routed | `docs/specs/gnosis.md` §4.2.8; `LAYERED-OVERLAY` (`docs/decisions.md:113`); `OVERRIDE-ROUTES-LANDED` (`:96`) |
| I-4 | **The four suite constraints are untouched.** AGPL-3.0 (D1); local-first with an optional local provider (D2); interconnection via the shell's proxy (D3); D4 parity at the shell, not in Gnosis | `AGENTS.md`; `docs/decisions.md:14` |
| I-5 | **Licence hygiene.** relate is Apache-2.0 (fork in its own repo, D-1); tantivy is Apache-2.0/MIT. Attribution/NOTICE obligations ride with the dependency, and the fork lives outside this repo (`docs/specs/relate-fork-setup.md`) | D-1; review §4.1 |
| I-6 | **Wiki isolation.** Every read/write carries the wiki predicate; relate has no subgraphs (`WITH [n.wiki_id]` prefilter, `src/relate/lib.rs:178-184`; tantivy `Must` term, `src/relate/lexical.rs:161-167`) | assessment §5.2 item 3 |

### 1.3 What this record does not do

It does not implement, authorize code, edit the trackers, edit the canonical
contract, or re-open D-1/D-4/D-5/D-6. It records D-2/D-3 as realized by the
cutover queue (`relate-rebase-review.md:1119-1133`) and turns that queue into
individually delegable units (§5).

---

## 2. Decision record

| id | decision | status |
| --- | --- | --- |
| **D-1** | The fork lives in its own repository (`Auspicion-ai/relate`, pinned by SHA), not in-tree | **ACCEPTED** 2026-12-07 (`relate-rebase-review.md:318-320`) |
| **D-2** | Durability re-pinned to relate's WAL/format; the wire `commitToken` is the write's `relate:<n>` bookmark; the `durability` axis keeps its three values | **ACCEPTED** 2026-12-07 (`:1047-1062`) — realized by U1/U2 here |
| **D-3** | The derived-cache / index-freshness contract (M-1…M-6, `U5-ADV-1`, U6's predicate) is retired; indexes rebuild from the graph | **ACCEPTED** 2026-12-07 (`:1064-1072`) — realized by U3 here |
| **D-4** | Adapter-first: `RelateStore` over the engine, returning the landed types, with the existing suite as the oracle | **ACCEPTED** 2026-12-07 (`:325-328`) |
| **D-5** | The parity oracle is the landed suite; the A1 blind set generates its own rustdoc | **RESOLVED** 2026-12-07 (`:329-337`) |
| **D-6** | The lexical leg is a tantivy sidecar (not relate's FTS, measured as a scan) | **RESOLVED (b)** 2026-12-07 (`:338-341`, `:345-380`) |
| **C-1** | **In-place replacement, not a second crate:** the relate-backed store takes the `gnosis::Store` name and implements `RagStore` (`src/store/mod.rs:3517`), so the crate-root import path and the ~50-method trait are stable for every test target | **PROPOSED** — §5 U1 |
| **C-2** | **`relate` is the only store, and the legacy artifact is refused, not imported** (a directory holding `gnosis-store.json` with no relate store refuses the boot with a diagnostic) | **PROPOSED** — §5 U1, open question Q-1 |
| **C-3** | **One commit per mutation:** the `:Change` row is written **in the mutation's own transaction**, so `commitToken` == that row's seq == the change frame's `cursor` (the landed `append_journal` shape, `src/store/mod.rs:2646-2721`) | **PROPOSED** — §5 U2 |
| **C-4** | **`durability:"disabled"` is the fenced handle**, and a fenced write maps to `StoreError::PersistenceUnavailable` ⇒ **503 `persistence_unavailable`** (not `EngineError` ⇒ 502) | **PROPOSED** — §5 U2 |
| **C-5** | **The retry/refuse semantics are unchanged:** a refused open exits non-zero **before** the loopback bind; a failed commit leaves `epoch`/cursor untouched and the write safe to retry | **PROPOSED** — §5 U2 |
| **C-6** | **FS-14 (`VectorIndexUnavailable`) becomes unreachable/reserved.** The §11 row and the `StoreError` variant stay (deleting a row is a contract break), but relate's transactional ANN removes the stale-index cause; `RESERVED-ERRVARIANTS-DISCIPLINE` (`docs/decisions.md:118`) governs | **PROPOSED** — §5 U3, Q-4 |
| **C-7** | **The shell's configuration surface does not grow.** The product binary keeps the landed five reads; the adapter's `GNOSIS_RELATE_*` names are development-only | **PROPOSED** — §5 U2, Q-5 |

---

## 3. D-2 — durability

### 3.1 What the engine does today (the contract being replaced)

| Clause | Where the contract lives | Where the code lives |
| --- | --- | --- |
| The authoritative artifact is `<dir>/gnosis-store.json` (`GNOSIS-STORE\0<version>\n` + corpus + journal + floor) | `durable-store-spec.md` §2.3 | `src/store/durable.rs:17-21`, `:265`, `:276`, `:294-333` |
| The derived cache is `<dir>/gnosis-derived.json` (vector index + embedding cache + three-term key) | §2.12 | `durable.rs:22-24`, `:267`, `:278`, `:815-895` |
| One commit = one mutation, taken inside the mutation's critical section, temp → `fsync` → `rename`; `seq` derived **under** the journal lock | §2.4.1, §2.8 | `durable.rs:954-1043` (seq at `:990-992`, staged journal installed only on success at `:1040-1041`) |
| The commit token is the committed journal `seq`, decimal-rendered, on the 7 mutating CRUD results only | §2.6.1, §2.13 | `src/store/mod.rs:2765-2770`; `src/wire/crud.rs:487-514` |
| `durability` is a read-time projection with three values | §2.11 | `src/store/mod.rs:2723-2741`; `src/bin/gnosis_server.rs:586-594` |
| Retention: bounded window `(floor, head]`, floor persisted, `cursor <= floor` refused, `"0"` at `floor == 0` answered | §2.15 clause 1a/2/3 | `durable.rs:291` (256), `:1045-1230`; `src/store/mod.rs:2412-2463` |
| The change feed frames one frame per committed journal entry, live, no coalescing | `u4-cursor-paged-reads.md` §2.3, §3.10 | `src/bin/gnosis_server.rs:952-1010` |
| Recovery is `open`: corrupt/wrong-version/truncated ⇒ refuse, nothing partially loaded | §2.2, §2.3 | `durable.rs:1235-1423`; the bin's `exit(1)` before the bind, `src/bin/gnosis_server.rs:1205-1211` |

### 3.2 What replaces it

| Concern | Cutover |
| --- | --- |
| Format | **relate's WAL + snapshots at `GNOSIS_SERVER_STORE_PATH`** (`Database::open(path)`, `src/relate/lib.rs:136`). The wire `durability` axis keeps `"in-memory"` (unset path, `Store::open_memory`, `store.rs:71-81`) / `"durable"` (path set, `open_path`, `store.rs:83-93`) / `"disabled"` |
| `disabled` | relate fences the handle on an uncertain WAL outcome: `relate::Error::Storage` is caught at `lib.rs:564-569` and latched into `commit_failed`; `durability_disabled()` (`lib.rs:592-594`) feeds the axis (`store.rs:3251`). **The fence must map to `PersistenceUnavailable` ⇒ 503** — today the wire dispatcher collapses it to `EngineError` ⇒ 502 (`wire.rs:286-291`; `src/server.rs:30` vs `:46`). That mapping is C-4 and a U2 acceptance test |
| Commit token | the mutation's `QueryResult.bookmark` (`relate:<n>`), parsed at `lib.rs:621-623`, stored by `write`/`record_bookmark` (`:549-579`), surfaced as `store.last_token()` into `encode_crud_response_with_token` (`wire.rs:269`) |
| Cursor / change feed | a `:Change` node per mutation (`store.rs:2838-2890`), frame order `{type,cursor,wikiId,kind,nodeIds,edgeIds,timestamp}` (`wire.rs`, review unit 11 `:992-1031`), trimmed by `set_change_retention` + `trim_changes` (`store.rs:2934-2977`), floor persisted in `Meta{name:'change_floor'}` (`store.rs:2971-2976`) |
| Recovery | relate's WAL recovery at `Database::open`; the boot's refuse-or-serve decision keeps the landed shape: **diagnostic + `exit(1)` before the bind** |
| Retention bound | keep **256** as the default (`durable.rs:291` is the landed format constant) unless Q-5 changes it |
| Lexical index | tantivy sidecar at `<store>.lexical` (`lib.rs:626-630`), **rebuilt from the graph at open** (`lib.rs:132-142` → `rebuild_lexical`, `:522-539`) |

### 3.3 Three code-vs-record divergences this cutover must close

1. **The retention floor is written but never restored.** `open_path`
   initializes `change_floor` to `0` (`store.rs:88-89`) and no code reads
   `Meta{name:'change_floor'}`; the review records it as "restored on
   `open_path`" (`relate-rebase-review.md:951`). Consequence: after a restart a
   below-floor cursor is **answered** instead of refused — a silent lie the
   landed contract forbids (§2.15 clause 3). U2 owns the restore + the test.
2. **Two commits per mutation.** `record_change` (`store.rs:2838-2890`) commits
   the `:Change` node in a **separate** transaction after the mutation, and the
   response's token is rendered *before* it (`wire.rs:269` then `:273`). The
   response therefore carries the mutation's bookmark `N`, the change row is
   committed as `N+1` and labelled `N+1` (its `seq` is read from `last_token()`
   *after* its own `CREATE`, `store.rs:2878`), and `GET /changes`'s cursor is
   `max(:Change.seq)` = `N+1`. A crash between the two commits loses the
   invalidation event, and the landed store does not: it appends the journal entry
   **inside** the mutation's critical section (`src/store/mod.rs:2646-2721`), so
   token and frame are one event. C-3 folds the row into the mutation's
   transaction.
3. **The token's restart comparability is unmeasured.** The adapter's
   `last_seq` starts at `u64::MAX` (`lib.rs:149`) and is advanced only by a
   write, so `last_token()` is `None` until the first write of a process
   (`lib.rs:582-589`). That is *not itself* a contract breach — §2.6.1 pins the
   token onto mutating results only — but the contract also pins that a token
   observed before a restart is **comparable** to one observed after it
   (`durable-store-spec.md` §2.6.1), and comparability depends on relate's
   commit sequence surviving the reopen. The spike's restart check re-served the
   stored wiki (`relate-rebase-review.md:954-960`) but did **not** measure the
   sequence across the boundary. **UNVERIFIED** (would need a spike measurement:
   write, record the bookmark, `open_path` the same store, write again, compare).
   If the sequence does not persist, U2 persists the head (`Meta{name:'head'}`,
   written in the mutation's transaction beside the change row) and initializes
   `last_seq` from it at open. The landed lib-visible `committed_seq()`
   (`src/store/mod.rs:2765-2770`) has `change_cursor()` (`store.rs:2980-2988`) as
   its counterpart either way.

### 3.4 Which landed tests assert the old artifact, and what replaces them

The durable target's helpers probe the format **generically**
(`dir_files`/`new_artifact`, `tests/props_dd1.rs:593-617`) except where they
read the `GNOSIS-STORE` header (`header_version_digit`, `:640`). Dispositions:

| Landed test | Asserts today | Cutover |
| --- | --- | --- |
| `v2_fresh_path_first_boot` (`tests/dd1_durable_store_conformance.rs:299`) | a fresh dir boots and writes the artifact | **rewrite** → relate store dir; assert `durability:"durable"` |
| `v3_commit_and_reopen_round_trips_authoritative_state` (`:337`), `v3_reopen_without_mutation_is_idempotent` (`:386`) | reopen restores ids/revisions/docs | **keep the assertion, rewrite the fixture** (no artifact bytes) |
| `f1_corrupt_artifact_refuses_and_loses_nothing` (`:536`), `f2_format_version_mismatch_fails_closed` (`:581`), `f5_internally_inconsistent_epoch_is_corruption` (`:622`) | corrupt/version-mismatched **store** artifact ⇒ `OpenError`, refuse | **rewrite** to relate's corruption classes; the *behaviour* (refuse before bind) is kept verbatim |
| `f8_stray_temp_artifact_is_ignored_and_does_not_change_recovery` (`:659`) | the `.tmp` discipline | **retire** (relate owns its temp files) |
| `f6_failed_commit_moves_nothing_and_is_safe_to_retry` (`:749`), `f6_durability_reads_disabled_after_a_failed_commit` (`:823`), `f6_failed_commit_is_persistence_unavailable_with_503` (`:798`) | the staged-mutation rule + the axis + 503 | **keep as the acceptance set for U2**; the fault injection changes (an unwritable dir must produce relate's fence) |
| `m4_fresh_store_reports_rebuilt_m4_with_no_diagnostic` (`:1160`), `m5_cache_corruption_never_refuses_the_boot_and_never_installs_a_mismatch` (`:1262`) | M-4/M-5 classes | **retire** (D-3) |
| `store_path_is_a_directory_and_absent_means_create_it` (`:2106`) | path semantics | **keep** (relate's path is the store's own, §2.9) |
| `v8_durability_reads_the_three_values` (`:2131`), `durability_is_never_inferred_from_engine_state` (`:2170`) | the three-valued projection, never from `state` | **keep byte-for-byte** |
| `committed_seq_equals_epoch_and_journal_len_iff_floor_is_zero` (`:1768`) | `seq`/`epoch`/`journal_len` | **rewrite** `journal_len` → the retained change-window length |
| `cursor_is_restart_stable_within_the_window_and_a_repeat_is_never_a_gap` (`:1070`), `trimmed_cursor_refusal_is_the_explicit_outcome_and_never_a_zero_rendering` (`:1042`), `cursor_at_or_below_a_positive_floor_is_refused_and_zero_at_floor_zero_is_answered` (`:989`) | the restart window + the refusal | **keep the assertions**; the floor restore (§3.3.1) is the new work |
| `props_dd1` `P-IM-20` `:777`, `P-IM-21` `:1241`, `P-IM-22` `:1876`, `P-IM-23` `:2369`, `P-IM-24` `:2659`, `P-IM-25` `:2895` (the M-1…M-6 row, cap 65), `P-SM-9` `:3730`, `P-TP-7` `:4307` | the D-D1 register | `P-IM-20/21/22/23/24`, `P-SM-9`, `P-TP-7` **rewrite** to the relate store; **`P-IM-25` retires** (its six classes have no referent) |
| `dd2_retention_trim_conformance` (13) + `blind_dd2_retention_trim_greens` (16) | the trim, the bound, the floor, the seam | **rewrite**: the trim becomes `set_change_retention` + `trim_changes`; `dd2_a1_pin6_the_closed_read_set_stays_five` (`:702`) is the contract witness for C-7 |
| `blind_dd1` `dd1g15_m4` (`:834`), `dd1g18_m5` (`:957`) | M-4/M-5 | **retire** |
| `blind_dd1` `dd1g30_spawn_corrupt_store_refuses_the_boot_with_no_listener` (`:1849`) | refuse before the bind | **keep**, re-pointed at relate's corruption |
| `a1_s18_derived_cache_is_not_a_carrier_and_costs_a_rebuild` (`tests/a1_authorship_provenance_conformance.rs:1947`) | reads `gnosis-derived.json` and asserts no `authorship` key | **retire** (no derived artifact to inspect) |

---

## 4. D-3 — derived-cache retirement

### 4.1 The M-1…M-6 contract, and everything that pins it

The six mismatch classes are `DerivedMismatch::{M1..M6}`
(`src/store/durable.rs:233-247`), applied by `load_validated_cache`
(`:1316-1423`) against the three-term validation key
(format ⊕ `epoch` ⊕ configured provider identity) and reported as
`DerivedLoadOutcome::{Loaded,Rebuilt{class},Absent}` (`:250-258`).

| Class | Meaning (`durable-store-spec.md` §2.12) | Pinned by |
| --- | --- | --- |
| M-1 | artifact format identifier/version unknown | `props_dd1::p_im_25` (`:3139`, `:3154`); `DerivedMismatch::M1` |
| M-2 | corpus identity (`epoch`) mismatch | `p_im_25` (`:3220`); the live `Rebuilt { M2 }` after the store moves (`docs/specs/u5-index-availability-live-report.md`, cited in `docs/next-steps.md:1136`) |
| M-3 | provider/model identity mismatch (incl. one side absent) | `p_im_25` (`:3274`, `:3293`, `:3624`); `dd1_durable_store_conformance::no_provider_configured_reports_absent_and_installs_no_index` (`:1181`) |
| M-4 | artifact absent | `dd1_durable_store_conformance::m4_fresh_store_reports_rebuilt_m4_with_no_diagnostic` (`:1160`); `blind_dd1::dd1g15_m4_fresh_store_rebuilds` (`:834`); `p_im_25` (`:3003`, `:3026`, `:3500`) |
| M-5 | artifact structurally invalid/partial | `dd1_durable_store_conformance::m5_cache_corruption_never_refuses_the_boot_and_never_installs_a_mismatch` (`:1262`); `blind_dd1::dd1g18_m5_role_split_cache_corruption_vs_store_corruption` (`:957`); `p_im_25` (`:3340-3372`, `:4544`) |
| M-6 | key matched, load failed | `dd1_gate4_host_findings::residual_01` (`UNREADABLE_CACHE_CLASS = DerivedMismatch::M6`, `:1334`, `:1356`); `p_im_25` (`:3401`, `:3421`) |

**Every one of them is deleted by D-3.** relate's indexes are transactional: a
write updates the ANN index inside the same transaction, so there is no artifact
to validate and no stale-index window to detect.

### 4.2 The full retirement set (files and surfaces)

| Surface | Today | Cutover |
| --- | --- | --- |
| `DerivedMismatch`, `DerivedLoadOutcome`, `ValidatedCache` | `durable.rs:233-258`, `:1300-1423` | **delete** |
| the validation key + `gnosis-derived.json` | `durable.rs:22-24`, `:278`, `:815-895` | **delete** |
| `persist_derived_cache` / `persist_boot_derived_cache` / `persist_derived_cache_payload` | `durable.rs:815-895` | **delete** (the boot call is `src/bin/gnosis_server.rs:1318`) |
| `load_derived_artifacts`, `compose_boot_indexes` | `durable.rs:1425`, `:1465`; lib re-export `src/lib.rs:193-196`; boot calls `gnosis_server.rs:1263-1265` | **delete** |
| `install_validated_cache` (the only `.swap_snapshot(` site) | `durable.rs:1880` | **delete** |
| `build_boot_vector_index` | `src/store/mod.rs`, re-exported `src/lib.rs:147` | **delete** (no boot build) |
| `DerivedIndexes{lexical,vectors,epoch}` + `snapshot`/`swap_snapshot` | `src/store/mod.rs:927-931`, `:2782-2791` | **delete** |
| `vector_index_is_fresh` | `src/store/mod.rs:951-953`; re-export `src/lib.rs:147` | **delete** (C-6) |
| `LexicalIndex{built}` (the "not built" flag) | `src/store/mod.rs:918-920` | **replace** by the tantivy sidecar's own state (`LexicalIndexUnavailable`, `store.rs:3266`) |
| `rebuild_vector_index` + `POST /engine/maintenance` | `durable.rs:1572`, `src/bin/gnosis_server.rs:87`/`:1079` | **re-home**: the route survives as the **lexical sidecar** rebuild (the adapter already implements it, `wire.rs:125` → `maintenance_response`) |
| `triple_store` provenance cache | `src/store/mod.rs:2073-2081` | already derived; the adapter keeps `created_at` on the edge (review slice 6, `:570-571`) — unchanged |

### 4.3 The rule, stated once

> **No second source of truth, no stored mask, and no artifact to validate.**
> The graph is the authority. relate maintains its own ANN index transactionally;
> the lexical index is a tantivy sidecar **rebuilt from the graph at open**; and
> no index is ever persisted or validated by Gnosis code.

---

## 5. Cutover units

Each unit is delegable on its own (RCA-5). Every unit owes the standard gate set
(the repo's TDD/adversarial/blind/doc/trio pipeline). "Does not change" lists are
binding scope fences.

### U1 — the storage swap (relate is the only store)

- **Goal.** The relate-backed store *is* `gnosis::Store`: same crate-root type
  name, same `RagStore` impl (`src/store/mod.rs:3517`), so every test target's
  `use gnosis::Store` keeps compiling. No dual-write.
- **Files/surfaces.** `Cargo.toml` (+`relate` pinned by SHA, +`tantivy`); a new
  `src/store/relate/` (the spike's `store.rs`/`lib.rs`/`lexical.rs` moved in);
  `src/store/mod.rs` (the `Store` façade; the in-memory shard machinery goes);
  `src/store/durable.rs` (its `Store`/`StoreConfig`/`OpenError` types survive
  until U2/U3 own their deletion); `src/relate/port.rs` machinery moves to
  `tests/`; `tests/*` become `tests/*` targets.
- **Contract.** §1.2 I-1/I-6; the `RagStore` method set (assessment §1.2, ~50
  methods); the landed types are returned field-for-field; `Store::new()` stays
  the in-memory constructor and `open_store(&StoreConfig)` the durable one
  (`src/lib.rs:193-196` are the pinned names).
- **Acceptance tests (named).** The seven already-ported targets, re-homed and
  green: `store_integration` (48) · `facts_integration` (34/36) ·
  `consistency_integration` (19/22) · `agent_memory_integration` (6) ·
  `graph_integration` (64/66) · `rag_query_integration` (34) ·
  `retrieval_stack_integration` (19); plus the spike-internal `parity.rs` (20) and
  `spine.rs` (9), which stay as the differential harness (`relate-rebase-review.md:1115`).
  New: `the_ragstore_trait_is_implemented_by_the_relate_store`,
  `no_production_path_constructs_the_legacy_store`.
- **Rollback / fail-closed.** A boot at a path holding `gnosis-store.json` and no
  relate store **refuses** (C-2) rather than starting empty over user data; the
  open failure is a stderr diagnostic + `exit(1)` before the bind
  (`src/bin/gnosis_server.rs:1205-1211` is the shape). **UNVERIFIED:** relate's
  behaviour when `Database::open` is handed a non-empty directory with no relate
  store (the spike only ever opens paths it created itself —
  `src/relate/lib.rs:136`);
  U1 must measure it and, if relate creates its files alongside, detect the legacy
  artifact **before** the open rather than after.
- **Does not change.** The 22 routes, the 22 codes, the envelope, the SSE
  families, auth (`src/auth.rs`), the four override routes, and the `Store`
  /`RagStore` names.

### U2 — durability, the commit token, recovery/refuse, the retention floor

- **Goal.** D-2 as behaviour: one commit per mutation, the token is that
  commit's bookmark, the three-valued axis, refuse-or-recover, a persisted floor,
  and a restart-stable cursor.
- **Files/surfaces.** the relate store's `write`/`record_bookmark`/`last_token`
  (`lib.rs:549-590`); `record_change` (`store.rs:2838-2890`) folded into the
  mutation transaction (C-3); `open_path` (`store.rs:83-93`) gains the floor
  restore; the wire dispatcher's error mapping (`wire.rs:286-291`); the bin's
  store open (`gnosis_server.rs:1183-1211`), status (`:586-594`), and feed
  (`:952-1010` → the adapter's already-live subscription, bin
  `src/bin/gnosis_relate_server.rs:214-275`).
- **Contract.** §2.6.1 (token), §2.11 (axis), §2.15 clause 1a/2/3 (floor,
  refusal, `"0"`-at-floor-0 carve-out), `u4-cursor-paged-reads.md` §3.2 (the three
  cursor cases), §3.9 (the 400 `resync_required` rendering), §3.6 (the frame).
- **Acceptance tests (named).** `f6_failed_commit_moves_nothing_and_is_safe_to_retry`,
  `f6_durability_reads_disabled_after_a_failed_commit`,
  `a_fenced_commit_maps_to_persistence_unavailable_with_503` (new, modelled on
  `f6_failed_commit_is_persistence_unavailable_with_503:798`);
  `durability_reads_the_three_values` and
  `durability_is_never_inferred_from_engine_state` (kept);
  `the_change_row_and_the_mutation_are_one_commit` (new — the C-3 witness);
  `commit_token_equals_the_change_rows_cursor` (new);
  `token_and_cursor_are_comparable_across_a_restart` (new, from §2.6.1);
  `a_cursor_at_or_below_the_persisted_floor_is_refused_after_a_restart` (new —
  §3.3.1); `cursor_at_or_below_a_positive_floor_is_refused_and_zero_at_floor_zero_is_answered`
  and `trimmed_cursor_refusal_is_the_explicit_outcome_and_never_a_zero_rendering`
  (kept); the trim set `dd2_o1`/`o2`/`o5`/`o7`/`o8`/`o10`,
  `dd2_cursor_consequences_at_a_production_floor`,
  `dd2_recover_never_trims_and_a_rewind_never_lowers_the_floor` (rewritten);
  `change_frames_carry_the_landed_key_set_and_metadata` and `live_feed` (already
  landed in the spike).
- **Rollback / fail-closed.** A refused recovery exits before the bind (no
  listener); a failed commit leaves the cursor/head and the graph as they were
  and is safe to retry; `disabled` is reported, never a silent success.
- **Does not change.** The token's encoding (decimal string, the 7 mutating
  methods only), the refusal body `{"code":"resync_required","message":…}` at
  400, `GET /engine/status`'s auth exemption, or the `EngineSubsystems` six-key
  set.

### U3 — derived-cache retirement

- **Goal.** Delete §4.2's surfaces; replace the derived-index lifecycle with
  "relate maintains the ANN; the lexical sidecar rebuilds at open".
- **Files/surfaces.** `src/store/durable.rs` (the load/persist/install/build
  block), `src/store/mod.rs` (`DerivedIndexes`, the freshness predicate,
  `snapshot`/`swap_snapshot`, `build_boot_vector_index`), `src/lib.rs:146-196`
  (the re-exports), `src/bin/gnosis_server.rs:1263-1318` (the boot's load →
  compose → swap → persist chain), `src/server.rs` (the maintenance route row
  survives with a new store effect), the adapter's `rebuild_lexical`
  (`lib.rs:522-539`) and `maintenance_response`.
- **Contract.** D-3; I-1/I-2; the review's `POST /engine/maintenance` re-home
  (`relate-rebase-review.md:1068-1070`).
- **Acceptance tests (named).** `no_derived_artifact_is_written`
  (new — a boot leaves no `gnosis-derived.json`); `a_mutation_is_visible_to_the_ann_leg_immediately`
  (new — the transactional-freshness replacement for U6's predicate);
  `the_lexical_sidecar_is_rebuilt_at_open` (the unit-10 restart, now a port);
  `a_stale_sidecar_costs_a_rebuild_not_a_refused_boot` (the M-5 *behaviour*,
  which survives D-3 for the lexical artifact);
  `maintenance_rebuilds_only_the_lexical_sidecar` (the route's new effect);
  `fs14_is_unreachable_on_a_ready_store` (C-6 — the retired cause proven absent).
- **Retired targets.** the whole U5/U6/install-seam family: 113 tests across
  `u5_boot_vector_index_conformance` (16), `u6_vector_freshness_conformance` (4),
  `props_u5_index_availability` (4), `props_u5_install_seam` (6),
  `blind_u5_boot_vector_index_greens` (27), `blind_u5_index_availability_greens`
  (10), `blind_u5_install_seam_doc_greens` (14),
  `blind_u6_vector_index_freshness_greens` (32) — plus `props_dd1::P-IM-25` and
  the M-class rows of §3.4.
- **Rollback / fail-closed.** A missing/corrupt sidecar costs a rebuild, never a
  refused boot (the M-5 role split, preserved for the *derived* artifact only).
- **Does not change.** The §11 map (22 rows; `VectorIndexUnavailable` stays,
  reserved), the status flags' key set, or the `state` axis.

### U4 — wire goldens + packaging

- **Goal.** Prove the 22-route surface over the production store, and settle the
  crate layout.
- **Files/surfaces.** the four blind sets re-pointed at the merged store:
  `blind_p1a_crud_wire_greens` (22), `blind_a2_override_routes_greens` (23),
  `blind_auth_transport_greens` (27), `blind_u4_cursor_paged_reads_greens` (40);
  the conformance/property pairs that carry the goldens
  (`wire_conformance` 60, `crud_wire_conformance` 36, `props_wire` 8,
  `props_crud_wire` 8, `a2_override_routes_conformance` 27, `props_a2` 9);
  `props_eval` (8) + `src/bin/gnosis_eval.rs` (which builds `Store::new()`,
  `:198`); `Cargo.toml` (the workspace question).
- **Contract.** the wire contract (`docs/specs/engine-wire-contract.md`), the
  P1a/A2/AUTH/U4 specs; rank parity on the labelled eval corpus (assessment §7;
  review §7's checklist `:207-218`).
- **Acceptance tests (named).** the four blind sets at their recorded counts with
  assertions unchanged; `rank_parity_on_the_labelled_eval_corpus` (the eval
  harness re-run over the relate store — the spike has no eval port yet);
  `the_maintenance_route_still_answers_200` (kept);
  `the_status_projection_distinguishes_degraded_from_unavailable` (already
  landed in the spike, `wire.rs`).
- **Rollback / fail-closed.** a golden mismatch is a unit failure, never a golden
  edit (the standing rule: print the landed number).
- **Does not change.** any route, any golden body, or the auth hand-over order.
- **Packaging decision (this record's recommendation).** No new workspace
  membership is needed **if** C-1 holds: the adapter's code moves into the
  `gnosis` crate and `relate`/`tantivy` become its dependencies. The reverse
  (`gnosis` depending on `crates/gnosis-relate`) is impossible without a cycle —
  `crates/gnosis-relate/Cargo.toml` already depends on `gnosis = { path = "../.." }`
  for the landed types and codecs. The root manifest declares **no `[workspace]`**
  (`Cargo.toml:1-3`), so adding one would change `cargo test` semantics for the
  main crate; that is Q-3.

### U5 — tracker/doc reconciliation and legacy removal

- **Goal.** The record matches the tree after U1–U4.
- **Files/surfaces.** `docs/next-steps.md` (a DONE row; the 1,183-line tracker is
  the "real long pole" the assessment names, `:140-143`); `docs/decisions.md`
  (supersede `ENGINE-DURABLE-INDEX-PERSISTENCE` `:104`, `ENGINE-COMMIT-TOKEN`
  `:106`, `ENGINE-CURSOR-RESTART-STABLE` `:107`, `DURABLE-STORE-LANDED` `:99`,
  `OPERATOR-TRIGGERED-DERIVED-RE-DERIVATION` `:94`, `U6-VECTOR-FRESHNESS-LANDED`
  `:100`; add the cutover rows); `docs/defects.md` (close/annotate
  `U5-ADV-1`…`U5-ADV-6` `:104-109`, `U6-RESID-1` `:111`, `P-9` `:102`/`:112`);
  `docs/pending.md` (the GR-3 maintenance row `:110`); `docs/HANDOFF.md` (the
  shell-side asks: the store format, `:111-112`); `docs/specs/relate-rebase-review.md`
  (the cutover queue becomes a landed record).
- **Legacy paths to remove.** there is **no** Incanter code in `src/` — the
  references are prose only (`docs/decisions.md:12-13`, `docs/pending.md:14`,
  `docs/next-steps.md:17`), so "removal" here means reconciling the *record*, not
  deleting code. What does get deleted is U3's block plus the in-memory shard
  machinery and `gnosis-store.json`'s writer.
- **Contract.** the AGENTS.md handover rule: reconcile the five trackers and the
  relevant `docs/specs/*.md` against the actual build state.
- **Acceptance tests (named).** the doc-review gate itself; plus
  `closure_witness_the_bin_reads_exactly_five_forms_with_the_store_path_fifth`
  (`tests/dd1_durable_store_conformance.rs:2017`) and
  `no_store_path_cli_flag_is_pinned` (`:2058`) — kept, since C-7 keeps the five.
- **Rollback / fail-closed.** none (doc-only); a wrong tracker edit is reverted
  in place with a dated marker, never deleted (the repo's convention).
- **Does not change.** any `src/` or `tests/` byte.

---

## 6. Test impact ledger

**Baseline.** The main suite is recorded at **1,172 passed / 0 failed / 0
ignored on 63 targets** (`docs/next-steps.md:1136`; assessment §1.1). The spike
is recorded at **266 passed / 0 failed / 5 documented ignores**
(`relate-rebase-review.md:1115`) across the standalone package's test targets
(`tests/`, 13 files; the review's own operational note
counts 14 integration binaries and the doc-test harness,
`:967-990`).

**Caveat (honest).** A static count of `#[test]`/`#[tokio::test]` attributes in
`tests/` today is **1,143**; the spike has **260** head-of-line attributes
against 271 recorded outcomes (266 passed + 5 ignored). The deltas are
loop/parameterised cases and were **not** re-measured — **no `cargo` command was
run for this record** (the box is memory-constrained; `.cargo/config.toml` pins
`jobs = 2` for exactly this reason). All per-target figures below are attribute
counts measured by grep, or recorded counts where named as such.

| Disposition | Targets | Tests | Basis |
| --- | --- | --- | --- |
| **Kept byte-for-byte** — of these, **230** construct no store at all (pure codecs, metrics, SSE frames, spawned-bin HTTP) | `crud_wire_conformance` 36, `props_crud_wire` 8, `props_wire` 8, `eval_harness` 11, `props_sse_response_surface` 4, `blind_sse_response_surface_greens` 2, `blind_sse_response_surface_doc_greens` 18, `blind_p1a_crud_wire_greens` 22, `blind_u2_query_post_greens` 24, `blind_auth_transport_greens` 27, `gnosis_server_conformance` 25, `blind_p2_gnosis_server_greens` 15, `gnosis_server_e2e` 29, `integration` 1 = **230 with zero store contact**; plus `wire_conformance` 59, `a2_override_routes_conformance` 27, `props_a2` 9, `auth_transport_conformance` 8, `props_auth` 8, `blind_a2_override_routes_greens` 23, `blind_a1_authorship_provenance_greens` 16, `a1_authorship_provenance_conformance` 19 (all but `a1_s18`), `blind_u3_status_honesty_greens` 13, `props_gnosis_server` 37, `props_a1` 8 = **227 that construct `Store` only as a fixture/router state** | **457** | measured: zero `Store::new()`/`open_store(` in the first group; C-1 (same type name + `RagStore`) is what keeps the second group compiling |
| **Rewritten** — the store-internal/durable/cursor surfaces | `dd1_durable_store_conformance` 54, `props_dd1` 8 (`P-IM-25` retired), `dd1_gate4_host_findings` 19, `blind_dd1_durable_store_greens` 29 (`dd1g15`/`dd1g18` retired), `dd2_retention_trim_conformance` 13, `blind_dd2_retention_trim_greens` 16, `dd2_gate4_host_findings` 4, `props_eval` 8 (+ `gnosis_eval`), `props_u4` 8, `blind_u4_cursor_paged_reads_greens` 40, `u4_cursor_paged_reads_conformance` 57, `wire_conformance` 1 (`:1253`) | **257** | §3.4 + §5 U2/U4 |
| **Rewritten (ported, already green on the spike)** | `store_integration` 48, `facts_integration` 34, `consistency_integration` 19, `graph_integration` 64, `rag_query_integration` 34, `retrieval_stack_integration` 19, `agent_memory_integration` 6 | **224** | recorded 48/36/22/66/34/19/6 (review §14, `:768-893`) |
| **Retired** — D-3's contract | `u5_boot_vector_index_conformance` 16, `u6_vector_freshness_conformance` 4, `props_u5_index_availability` 4, `props_u5_install_seam` 6, `blind_u5_boot_vector_index_greens` 27, `blind_u5_index_availability_greens` 10, `blind_u5_install_seam_doc_greens` 14, `blind_u6_vector_index_freshness_greens` 32, `props_dd1::P-IM-25` 1, `a1_s18` 1, `blind_dd1::dd1g15`+`dd1g18` 2 | **117** | §4.1/§4.2 |
| **Residual** — rank/order assertions over the store | `props_store` 10, `props_graph` 21, `props_facts` 14, `props_consistency` 11, `props_retrieval` 8, `props_community_context` 9, `community_context_integration` 15 | **88** | per-row: mostly *kept* (they assert rank/order, not storage — e.g. `tests/props_retrieval.rs:365-400` re-derives RRF from the ordered lists); a handful touch D-3 |

Arithmetic: 457 + 257 + 224 + 117 + 88 = **1,143**, the measured attribute total.
The three rows that matter for planning are **retired 117** (D-3's whole
contract), **rewritten 257** (D-2's whole contract), and the **230 tests that
never touch a store** (the wire/pure floor the cutover must not disturb).

---

## 7. Risks and mitigations

| # | Risk | Why it is real (evidence) | Mitigation / the test that catches it |
| --- | --- | --- | --- |
| R-1 | **Dual-write / dual-store drift** | the only correct shape is one writer; the assessment's shadow mode (§7 phase 4) is easy to smuggle into a binary | C-1; `no_production_path_constructs_the_legacy_store`; the differential harness lives only in `tests/` |
| R-2 | **Token and cursor disagree** | today the token is rendered before `record_change` (`wire.rs:269` vs `:273`), so the two differ by one seq and a crash window exists (review `:682-684`) | C-3; `the_change_row_and_the_mutation_are_one_commit`; `commit_token_equals_the_change_rows_cursor` |
| R-3 | **Token/cursor comparability across a restart is unmeasured** | relate's sequence persistence across a reopen is not in the spike's evidence (§3.3.3, **UNVERIFIED**); the contract pins comparability within the window (`durable-store-spec.md` §2.6.1) | measure the sequence across `open_path`; if it does not persist, persist the head in the `:Change` transaction; `token_and_cursor_are_comparable_across_a_restart` |
| R-4 | **Floor not restored** ⇒ a stale cursor is silently answered | `store.rs:88-89` zeroes the floor; no `Meta` read at open (§3.3.1) | U2's floor restore; `a_cursor_at_or_below_the_persisted_floor_is_refused_after_a_restart` |
| R-5 | **Fenced write reported as 502 `engine_error`** | `wire.rs:286-291` collapses non-`StoreError` to `EngineError`; `src/server.rs:30` vs `:46` | C-4; `a_fenced_commit_maps_to_persistence_unavailable_with_503` |
| R-6 | **Concurrent-write parity** | the landed store has two multi-thread tests (rejoined by the `Sync` adapter, review `:789-793`); relate is one writer per store with write-write conflicts | keep the two concurrency tests; keep the adapter's bounded `retry_on_conflict` (`store.rs:3431`); map conflicts to `ConflictError` 409 (add-on 22) |
| R-7 | **Lexical sidecar rebuild cost and staleness** | rebuilt at every durable open (`lib.rs:132-142`); the graph is the source, so a crash between the graph commit and the tantivy commit heals at next open (review §11) | `the_lexical_sidecar_is_rebuilt_at_open`; the boot cost is measured at <1 s / 20k nodes (review §11) |
| R-8 | **Lexical read-path serialization** | one `Mutex<LexicalIndex>` on the query path (`lib.rs:113`, `:421-423`); the landed BM25 scans under a shard read lock | a BM25 contention test (extend the store target's concurrency pair); measured 22.8 µs/query at 20k (review §8.2) leaves headroom |
| R-9 | **Rank parity, not score parity** | relate's ANN and tantivy's analyzers give different scores; `props_eval` computes metrics *by rank*, and `props_retrieval` re-derives RRF from the ordered lists (`tests/props_retrieval.rs:365-400`), so rank parity is the right oracle | `rank_parity_on_the_labelled_eval_corpus`; do **not** assert raw cosine/BM25 values |
| R-10 | **FS-14 becomes unreachable** (a §11 row with no producer) | the predicate (`src/store/mod.rs:951-953`) has no referent once indexes are transactional | C-6: the variant and row stay, documented RESERVED (`RESERVED-ERRVARIANTS-DISCIPLINE`); `fs14_is_unreachable_on_a_ready_store` proves the absence rather than leaving it silent |
| R-11 | **Configuration surface grows** | the adapter reads seven `GNOSIS_RELATE_*` forms (`src/bin/gnosis_relate_server.rs:10-14`, `:106-123`); the landed set is five (`docs/decisions.md:103`; `GNOSIS_SERVER_STORE_PATH` is the fifth) | C-7; U5 keeps `closure_witness_the_bin_reads_exactly_five_forms_with_the_store_path_fifth`; Q-5 decides the two knobs with no landed equivalent (`DIM`, `CHANGE_RETENTION`) |
| R-12 | **Performance inversion** | relate's FTS is a scan (160 ms/20k); tantivy is 22.8 µs/20k; ANN 5.75 ms/20k dominates the hybrid (review §8.1/§8.2) | the lexical leg is tantivy **only** (D-6); the bench example stays as the regression probe |
| R-13 | **Wiki leak** | relate has no subgraphs; every query needs the predicate | the `WITH [n.wiki_id]` prefilter (`lib.rs:178-184`) + the tantivy `Must` term (`src/relate/lexical.rs:161-167`); the parity suite's cross-wiki assertions (review `:400-406`) |
| R-14 | **Refusing the legacy artifact is itself risky** | starting empty over an existing `gnosis-store.json` would look like data loss | C-2 (refuse + diagnostic); `opening_a_legacy_store_dir_refuses` (new, U1) |
| R-15 | **Build/memory** | a full run links arrow/parquet/tantivy plus a dozen-plus test binaries on a 7 GiB box (`relate-rebase-review.md:967-990`) | `.cargo/config.toml` `jobs = 2`; `scripts/test-relate.sh` builds once and runs serially — the main suite should adopt the same runner |

---

## 8. Open questions (user-decidable only)

| id | Question | Why it is genuinely open | Recommendation |
| --- | --- | --- | --- |
| **Q-1** | **`gnosis-store.json`: refuse, or import once?** | C-2's refusal is the safe default and matches the A1 refuse-not-migrate precedent (`durable.rs:268-274`), but an operator with a live durable store would lose it unless they re-ingest. Only the owner can price that | **refuse** (no migration); an importer would be a separate unit with its own spec |
| **Q-2** | **Does the legacy in-memory `Store` survive as a test-only oracle?** | it is the spike's parity oracle and `props_eval`/`gnosis_eval` still construct it (`tests/props_eval.rs:4-5`; `src/bin/gnosis_eval.rs:198`); keeping it means two store implementations in-tree, which I-1 tolerates only if it is unreachable from a served binary | **retire it** after U4's eval parity run; until then it is a `#[cfg(test)]`-only oracle, never linked into a bin |
| **Q-3** | **Does `crates/gnosis-relate` become a workspace member, or is it retired?** | the review's queue names the decision (`relate-rebase-review.md:1127-1129`); under C-1 the answer may be "neither — the code moves into `gnosis`" | **retire the crate** once its tests are re-homed as `tests/*` targets; add no `[workspace]` to the root manifest |
| **Q-4** | **Is FS-14 kept as a reachable fail-state (a non-relate fallback index), or reserved?** | C-6 reserves it; a fallback would be a second index implementation, i.e. a second source of truth | **reserve it**; keep the §11 row and the variant |
| **Q-5** | **The two knobs with no landed equivalent — `GNOSIS_RELATE_DIM` and `GNOSIS_RELATE_CHANGE_RETENTION`.** Add a sixth/seventh configuration read, or pin values? | the shell's configuration surface is a contract (`durable-store-spec.md` §8A.2; the closed set is five, `docs/decisions.md:103`); relate's vector index is created at schema init with a caller-supplied dimension (`src/relate/lib.rs:178-185`), so a **fresh** store needs the dimension before any write — only the provider knows it; and the retention bound is a format constant today (`durable.rs:291` = 256) | **pin both**: dimension taken from the provider at boot (fail-closed when no provider is wired and the store is fresh), retention fixed at 256; a config knob is a contract amendment, not a cutover detail. **UNVERIFIED:** whether relate exposes an existing index's dimension, which would let a non-fresh store avoid the knob entirely (would need relate's index-inspection API) |

---

## 9. Gate-1 verdict

**GATE-1 VERDICT: APPROVE-WITH-CONDITIONS** — D-2 and D-3 are correctly scoped,
the cutover decomposes into five independently delegable units (U1–U5), and the
landed adapter already realizes the D-2/D-3 shapes (real `relate:<n>` tokens, a
live 7-key change feed, durable open, a real retention window, the tantivy
sidecar). The conditions are:

1. **C-3 before U2's green** — the change row must share the mutation's
   transaction, or the token and the cursor keep the one-seq disagreement §3.3
   records.
2. **§3.3.1's floor restore** is a U2 acceptance criterion, not a follow-up: the
   review's "restored on `open_path`" (`relate-rebase-review.md:951`) is not true
   of the code as landed (`store.rs:88-89`).
3. **C-4's 503 mapping** lands with U2; today a fenced write reports 502.
4. **Q-1 (the legacy artifact) must be answered before U1's open path is
   written**, because the refusal/import choice changes the open's contract.
5. **Q-5 (the two knobs) must be answered before U2's boot wiring**, because it
   decides whether the shell's closed configuration set grows.

Per AGENTS.md's autonomy rule, once each unit's spec gate returns empty **and**
the user has authorized that unit's code, the supervisor runs red → green →
adversarial → blind-greens → live-scenario → proofreader → doc review → trio →
tracker close-out → PBT without further checkpoints. **This record authorizes no
code.**

## 10. Decisions (2026-12-08) — conditions 4 and 5 discharged

The user answered the five open questions on 2026-12-08; each answer takes the
record's recommended option:

| id | decision | effect |
|---|---|---|
| Q-1 | **Refuse** a directory holding only the legacy `gnosis-store.json` (diagnostic, no import). | C-2 is the open's contract; U1's refusal test is the witness. |
| Q-2 | The legacy in-memory `Store` survives as a **test-only parity oracle until U4**, then retires. | It is never linked into a served binary after U1. |
| Q-3 | **Retire `crates/gnosis-relate`; move its code into `gnosis`.** No `[workspace]` is added to the root manifest. | C-1's same-name `Store` is the packaging target; the adapter's tests become `tests/relate_*` targets. |
| Q-4 | **Reserve FS-14** (`VectorIndexUnavailable`): the §11 row and variant stay, documented unreachable. | C-6; no fallback index (no second source of truth). |
| Q-5 | **Pin both knobs**: embedding dimension from the provider at boot (fail-closed when a fresh store has no provider); retention fixed at **256**. | The shell's closed five-read configuration set does not grow; C-7 holds. |

**Verdict in force:** the gate-1 APPROVE-WITH-CONDITIONS stands with conditions
4 and 5 now DISCHARGED. Conditions 1–3 are U2/U3 acceptance criteria. Per
AGENTS.md's autonomy rule, the cutover units U1–U5 are authorized for code; the
supervisor proceeds without further checkpoints.

## 11. U1a landed (2026-12-08) — paths resolved; the U1b sequencing constraint

- **`5928c65`** folded the adapter into `gnosis::relate`:
  `src/relate/{mod,store,wire,lexical,port}.rs`,
  `src/bin/gnosis_relate_server.rs`, and 13 `tests/relate_*.rs` targets; the
  standalone package (manifest/lock/target) is deleted; the root manifest gained
  `relate` (same rev), `tantivy 0.27`, `time` and dev `tempfile`. The production
  `Store`/`RagStore`/durability/derived machinery was **not** touched.
  Full suite: **1,439 passed / 0 failed / 5 ignored** (1,172 baseline + 267
  moved); clippy and fmt green.
- **`5f34e64`** restored the performance harness the package move dropped, as
  `examples/relate_bench.rs` / `examples/relate_probe.rs` (both build), because
  the assessment's performance evidence depends on them.
- Every path citation above is resolved to the post-move location. The remaining
  bare `crates/gnosis-relate` mentions are historical: the crate is retired
  (Q-3), not moved as a package.
- **U1b sequencing constraint (found during the U1a review):**
  `src/relate/port.rs`'s `PortStore` carries a test-facing `DerivedIndexes`
  snapshot shim — i.e. it implements the M-1…M-6 surface D-3 retires. The
  same-name `Store` + `RagStore` impl (U1b) and the retirement (U3) therefore
  interlock. Recommended order: U1b introduces the production adapter
  type and its `RagStore` impl **additively** (legacy `Store` and `PortStore`
  untouched, so the 1,439-test suite stays green); U1c re-exports the production
  type as the crate-root `Store` and wires `gnosis-server` to it (the legacy type
  remains the test oracle, reachable only from tests); U3 then deletes `PortStore`
  and the 117 retired targets. The shim cannot be `#[cfg(test)]`: integration
  tests link a lib built without that cfg, so it must stay public until U3.
  U1b must not claim D-3.
- **U5a path correction (2026-12-08).** The pre-fold spike paths cited in §1.2,
  §3.2 and §3.4 (`src/relate/lib.rs`, and the spike's own `store.rs`/`wire.rs`
  line ranges) are **dated records**: after the fold there is **no**
  `src/relate/lib.rs`, and the functions those cells cite resolve in the files
  this section lists — `open_path` `src/relate/mod.rs:136`,
  `last_token` `:641`, `durability_disabled` `:651`,
  `rebuild_lexical` `:141` (called) / `:556` (defined); `change_retention` /
  `set_change_retention` stay in `src/relate/store.rs` (`:204`/`:4114`). The
  earlier bullet's claim (every path citation above is resolved) is true of the
  cells **this pass** re-pointed and is **not** a blanket claim about every path
  in §3/§4 — reported here, not rewritten.

## 12. U1b landed (2026-12-08) — the trait surface, and the revised sequencing

**`e77f2ac`** implements `RagStore for PortStore`, additively: the 46 methods the
facade already carried delegate one-to-one; the four A2 checked operations are new
on `RelateStore`, each running capture, equality comparison and **every** carrier
write inside one relate explicit transaction (`begin` … `commit`/`rollback`), with
the `u64` threaded out of that commit (never re-read from the head). The guard is
on both authorship components; a differing presentation is `ValidationError` with
nothing written. New target `tests/relate_ragstore.rs` (6) proves the trait by
compilation (`fn assert_ragstore<T: RagStore>()`), exercises it through
`S: RagStore` only, and covers the four guards both ways. `scripts/test-relate.sh`
now includes the target. Totals: **1,445 passed / 0 failed / 5 ignored**
(1,439 + 6); clippy/fmt green.

**Revised sequencing (evidence from U1a/U1b).** The crate-root name flip (C-1)
cannot precede the test retirement/port:

- The legacy `Store` is imported by the 1,172 main targets; flipping the root name
  reddens them wholesale until U3/U4 re-home them.
- `gnosis-server`'s feed handler calls `journal_entries_after`, which the adapter
  does not have (it has `changes_since`), and the U5/U6/M-class blind targets
  assert the legacy vector/derived semantics that D-3 retires.
- `PortStore`'s `DerivedIndexes` shim is the M-1…M-6 surface and cannot be
  `#[cfg(test)]` (integration tests link a lib without that cfg).

**Order in force:** U3 (retire M-1…M-6, `gnosis-store.json`, FS-14 reservation,
the 117 targets and the shim) → U2 (durability/WAL, one commit per mutation from
the server's path, fence → 503, persisted floor) → U1c (serve the adapter from
`gnosis-server`, then the root alias; no dual-write) → U4 (wire goldens, eval
parity, packaging) → U5 (trackers/docs). This supersedes the U1→U2→U3 order in
§5; the units and their acceptance criteria are otherwise unchanged.

**Named gaps carried from U1b:** the checked ops' concurrent-conflict mapping is
`EngineError` today (the `ConflictError`/409 mapping is U2's); `PortStore` has no
durable constructor and hard-codes `durability:"in-memory"` (U1c/U2); the checked
ops are not yet reachable from the wire (U1c); per-call token under contention is
untested.

## 13. U3 landed (2026-12-08) — the ledger retirements, and the deferred durable seam

**`666342f`** retires exactly the ledger's **117** attributes: the eight U5/U6/
install-seam targets (113) plus `props_dd1::P-IM-25`, `a1_s18`,
`blind_dd1::dd1g15` + `dd1g18` (4). Retained targets lost only those cases;
`props_a2`'s census literals moved (22=13+9 → 20=12+8) and `props_dd1`'s register
dropped to 335/1,527/7 rows to match.

**Adapter/production half of D-3 landed:** `PortStore` loses `snapshot`,
`swap_snapshot`, `vectors_indexed` and the `DerivedIndexes` field; `bm25_search`
delegates to the tantivy sidecar (FS-15 empty-corpus guard kept), `vector_search`
to the transactional ANN; the two snapshot-swap concurrency tests were rewritten
to the transactional-ANN claim without losing assertions. FS-14 is **reserved**:
the variant and §11 row stay, the adapter no longer produces it, and
`subsystems.vector` is the relate capability (provider-wired ⇒ the ANN leg can
serve), with witnesses in both ported targets.

**Measured:** full suite **1,328 passed / 0 failed / 5 ignored** (1,445 − 117,
exactly), `scripts/test-relate.sh` **273 / 0 / 5** (267 + U1b's six), clippy/fmt
green.

**Deferred to U2 (recorded tension):** the spec's §4.2 deletion list conflicts
with its own retention ledger. Deleting `DerivedIndexes`/`DerivedMismatch`/
`DerivedLoadOutcome`/`load_derived_artifacts`/`compose_boot_indexes`/`persist_*`/
`build_boot_vector_index`/`vector_index_is_fresh` is load-bearing for **retained**
rows: 232 `open_store(` sites (the enum is in the signature), `props_dd1`
P-IM-20…24, `blind_dd1` g16/g17/g19, `blind_dd2` g14, and 16
`props_gnosis_server` u5/u6 rows. Removing them now would exceed the ledger and
strip U2's own register. **In force:** U2 removes the durable derived seam
(`gnosis-derived.json`, the M-1…M-6 classes, the boot load→compose→install→persist
chain) and rewrites those retained rows (changing `open_store`'s signature);
U1c then serves the adapter from `gnosis-server` (taking the legacy oracle's
`DerivedIndexes`/`build_boot_vector_index`/`vector_index_is_fresh` with it); the
relate WAL/token/fence semantics land on the served path. The U3 acceptance
tests that need the relate-backed crate-root `Store`
(`no_derived_artifact_is_written`, `the_lexical_sidecar_is_rebuilt_at_open`,
`a_stale_sidecar_costs_a_rebuild_not_a_refused_boot`,
`maintenance_rebuilds_only_the_lexical_sidecar`,
`a_mutation_is_visible_to_the_ann_leg_immediately`) move to U2/U1c accordingly.

## 14. U2a landed (2026-12-08) — the durable derived seam is gone

**Scope.** §13's deferred half: the **legacy store's** durable derived-cache
seam. The durable artifact itself (`gnosis-store.json`), the commit/floor
semantics and the relate-backed served path are **U2b/U1c**, untouched here.

**Removed (the seam).** `DerivedIndexes`, `DerivedMismatch`,
`DerivedLoadOutcome`, `LexicalIndex` (the BM25 marker), `vector_index_is_fresh`,
`build_boot_vector_index`, `load_derived_artifacts`, `compose_boot_indexes`,
`install_validated_cache`, `persist_derived_cache`/`persist_boot_derived_cache`
and the payload writer, the `gnosis-derived.json` path/format/validation key
(`DERIVED_MAGIC`/`DERIVED_FILE`/`DerivedArtifact`/`DerivedVectorEntry`), the
`ValidatedCache`/`load_validated_cache` step, the `Store::provider_identity`
handle field and its accessor, and the boot's load→compose→install→persist
chain. `open_store` now returns `Result<Store, OpenError>`.

**What replaces it.** One public in-memory value on the legacy store —
`Store::vector_index()` / `install_vector_index()` — built from the graph at open
by `build_vector_index(&store, &provider)` and installed once by the boot. No
artifact, no epoch term, no validation key, no refused boot, and **no
stale-index fail-state**: an absent index is an empty ANN (`Ok(vec![])`).
`subsystems.vector` is now the **provider-wired capability** (`vector ==
embedding == embedding_provider().is_some()`), exactly the relate adapter's
value, and `boot_wiring(BootProvider)` keeps the state/flag split.
`POST /engine/maintenance` is re-homed to `Store::rebuild_lexical_index()`
(lexical only; the legacy lexical leg is live-derived, so the pass touches
nothing — after U1c the adapter's tantivy rebuild is the served effect).

**Retained rows rewritten (not retired).** `props_dd1` `P-IM-20`…`P-IM-24`
(dropped derived-validation assertions; the equivalent graph/rebuild claims are
asserted — the corrupted-path family, the failed-commit no-move probes, the
restored-state equality, the epoch/floor relation, and the id no-reuse across
restore are all unchanged in claim), `blind_dd1` `g16`/`g17`/`g19`,
`blind_dd2` `g14`, the 16 `props_gnosis_server` u5/u6 rows
(`P-IM-10`…`P-IM-19`, `P-SM-7`, `P-SM-8`, `P-TP-5`; `P-TP-6` needed no
claim change), and the non-row derived-cache tests in
`dd1_durable_store_conformance`, `dd1_gate4_host_findings`,
`blind_u3_status_honesty_greens`, `wire_conformance`, `rag_query_integration`,
`retrieval_stack_integration`, `props_retrieval`, `relate_parity`. **No row was
retired** (delta 0 from the rewrites).

**New acceptance tests (the two §5 U3 tests possible now).**
`no_derived_artifact_is_written` and
`maintenance_rebuilds_only_the_lexical_sidecar`
(`tests/u2a_derived_seam_retirement.rs`, `+2`).

**Measured.** Full suite **1,328 passed / 0 failed / 5 ignored** (unchanged from
§13) **plus the two new tests = 1,330 / 0 / 5**;
`scripts/test-relate.sh` **273 / 0 / 5**; `cargo build`,
`cargo clippy --all-targets` and `cargo fmt --check` clean.

**Deferred, named.**
* **U1c:** `the_lexical_sidecar_is_rebuilt_at_open`,
  `a_stale_sidecar_costs_a_rebuild_not_a_refused_boot` and
  `a_mutation_is_visible_to_the_ann_leg_immediately` need the relate-backed
  crate-root `Store`; the legacy oracle's `rebuild_lexical_index` is a
  by-construction no-op until the adapter is served.
* **U2b:** the durable artifact's own semantics (one-commit mutation, token,
  three-valued axis, recovery/refuse, floor) and the `durable-store-spec.md`
  §2.12 prose (superseded by D-3; the spec text is not edited here).
* **U1c/U2b:** `StoreConfig::with_provider_identity`/`ProviderIdentity` remain a
  pinned, now-inert configuration value (the §2.12 key's third term); the relate
  WAL/token/fence semantics land on the served path.

## 15. U2b landed (2026-12-08) — the adapter's durable surface

**`85f45c5`.** Durable constructors (`open_memory(dim)`, `open_path(path, dim)`),
the three-valued axis from the relate handle (`in-memory`/`durable`/`disabled`),
and the fence mapped to `PersistenceUnavailable` → **503** (no epoch/cursor/floor
movement; retryable). Default retention is the landed **256**; floor/head/token
restore on a durable reopen.

**C-3 covered:** `createWiki`, `createDocument`, `updateDocument`,
`deleteDocument`, `publishDocument`, `unpublishDocument`, `archiveDocument` and
the four checked overrides write the `:Change` row inside the mutation's own
transaction, so `commitToken == :Change.seq == GET /changes` cursor; `wire.rs` no
longer records changes separately. **Named remainder (not wire-reachable yet):**
plain fact/triple/reference/embed/community mutations.

**Measurements:** relate's `relate:<n>` sequence is comparable across a durable
reopen (probe: 3 → 4 → 5; the open learns the epoch via one benign `Meta` probe
commit because `commit_ts` is research-gated). Dimension is explicit and
`open_memory_from_provider(None)` **fails closed** with `EmbeddingUnavailable`;
`new()` is the test fixture only.

**Totals:** full suite **1,339 / 0 / 5** (1,330 + 9); `scripts/test-relate.sh`
**282 / 0 / 5** (273 + 9). Clippy/fmt green.

**Remaining for U1c/U2c:** the crate-root `Store` flip and `gnosis-server`
serving the adapter; the three deferred U3 witnesses; the RagStore-only mutation
rows listed above.

## 16. U1c landed (2026-12-08) — the production server serves the adapter

**`10fc88f`.** `gnosis-server` now boots `gnosis::relate::PortStore` (durable at
`GNOSIS_SERVER_STORE_PATH`, in-memory otherwise), retention pinned to 256, the
provider wired as before (configured-unreachable ⇒ `Degraded`), and a legacy
`gnosis-store.json` directory is refused before any relate open (C-2/Q-1). All 11
CRUD + 4 override routes, query/stream/status, maintenance (lexical only),
`GET /changes` (cursor-first, retained window, live 100 ms tail, 7-key frame,
below-floor `since` ⇒ 400) and both paged reads run on the adapter. The
crate-root `Store` name is untouched — the legacy type stays as the test oracle.

**Parity gaps found by the spawned-binary goldens (all fixed in the adapter/server):**

1. **Cursor/token holey** — the adapter used relate's global commit bookmark
   (which counts schema/probe/audit commits), so frames read 11,12 while U4
   requires step-1 `1..head` and C-3's token == row seq == cursor. Replaced with a
   dedicated contiguous journal-entry counter stamped inside the mutation's
   transaction.
2. **Shadowed mutations** — the bin's concrete `Arc<PortStore>` calls resolved to
   the inherent plain methods, bypassing the `RagStore` change-aware impls; the
   mutations now dispatch explicitly through the trait.
3. **Empty rebuilt sidecar** — `rebuild_lexical` indexed `n.text` while port
   nodes store `value`; it now indexes `value` (fallback `text`) plus the
   document's title/tags.
4. **Corrupt sidecar refused the boot** — the derived sidecar is now discarded and
   recreated (the `a_stale_sidecar...` witness).
5. **Status `lastError`** — `PortStore::get_engine_status` now matches the landed
   surface (the fixed literal only on `Degraded`).
6. **Validation vs readiness order** — `rag_query`/`rag_stream` validate before
   the READY gate and trim the query.

**Tests re-pointed (reported, not weakened):** `gate4_02` and the install-site
census now assert no derived build/install on the served boot; `props_gnosis_server`
P-IM-18(d)/P-IM-19(c) assert the retired boot build/marker absent. Totals:
**1,342 / 0 / 5** full (1,339 + 3 witnesses), moved targets **282 / 0 / 5**;
clippy/fmt green.

**Caveat (Q-5):** the provider-derived dimension is implemented for **durable**
boots (one boot embed probe). The in-memory boot keeps a pinned fallback width and
makes no boot embed call, because the retained hermetic SSE blind test pins that
budget at zero; `open_memory_from_provider(None)` remains the fail-closed
constructor with its U2b witness.

**Remaining:** U4 (crate-root alias flip, wire-golden/eval re-point, packaging and
the `sha2` manifest cleanup; `gnosis_eval` still constructs the legacy store) and
U5 (trackers/docs, legacy removal). Named U2 remainder: plain fact/triple/
reference/embed/community mutations are not yet wire-reachable change rows; the
409 `ConflictError` mapping and per-call token under contention remain.

## 17. U4 landed (2026-12-08) — C-1: the crate-root `Store` is the adapter

**`7857148`.** The legacy type is renamed `LegacyStore` (public, `#[doc(hidden)]`,
behavior untouched) and the crate root flips:
`pub use self::relate::PortStore as Store;` — `gnosis::Store` is now the
relate-backed adapter, with `tests/u4_crate_root_witness.rs` proving the
`RagStore` bound, the type identity and a construction smoke.

**Test migration (mechanical, claims preserved):** 43 test files / **725** bare
`Store` occurrences moved to `LegacyStore` (imports, type annotations,
`Store::new`/`open_store`, census needles); 2 in `examples/relate_bench.rs`; the
`relate_*` targets and `CrudResponseError::Store` sites were deliberately left
alone. No test was deleted or skipped.

**Production:** `gnosis-server` names the flipped `Store` (same adapter; wire
bytes unmoved); `gnosis_eval` is adapter-based (`open_memory(dim)`, per-node
`set_node_embedding`). **Eval parity:** the five labelled corpus cases produce
byte-identical reports legacy-vs-adapter (aggregate cp 0.6000, recall 0.8000,
ndcg 0.6000, mrr 0.6000).

**Packaging:** the unused `sha2` dependency is removed (no source reference);
manifest/lock coherent; no `[workspace]`. Two census needles were re-pointed
(boot constructor name; eval install count 1→0 plus the `set_node_embedding`
assertion) — forced by the rename, not by behaviour.

**Totals:** **1,343 / 0 / 5** full (1,342 + the U4 witness), moved targets
**282 / 0 / 5**; clippy/fmt green; no leftovers.

**Remaining for U5:** tracker/doc reconciliation (DONE row in `next-steps.md`;
supersede the D-2/D-3-era decisions; close/annotate `U5-ADV-*`, `U6-RESID-1`,
`P-9`; `pending.md` GR-3; `HANDOFF.md` store-format asks; turn the rebase review's
cutover queue into a landed record) and the **legacy removal** (`LegacyStore`,
`src/store/durable.rs`, the legacy `VectorIndex` export) once the oracle's 43
remaining consumers are re-homed. Named gaps from §16 (wire-reachable change rows
for plain fact/triple/reference/embed/community mutations; 409 mapping; per-call
token under contention) remain open.

## 18. U6 landed (2026-12-08) — commit conflicts are 409, tokens under contention

**Two error seams now treat a relate write-write conflict as the landed
optimistic-concurrency class:** `src/relate/wire.rs`'s `spike_store_error` and
`src/relate/port.rs`'s `store_error` map `relate::Error::Conflict` →
`StoreError::ConflictError` (409 `conflict`), not the 502 `EngineError`
over-approximation. The fence mapping (`Storage` → 503
`persistence_unavailable`) is unchanged.

**Pinned by two new cases in `tests/relate_wire_paged.rs`:**
`stale_base_update_is_a_409_conflict` (first commit 200, the stale base 409 with
`payload.error.code == "conflict"`, document unchanged) and
`concurrent_mutations_get_unique_contiguous_tokens` (eight concurrent wire
mutations return distinct, strictly increasing, contiguous journal tokens
starting at the prior head) — the per-call token under contention named in §16.

**Totals:** full suite **1,345 / 0 / 5** (1,343 + 2); moved targets **284 / 0 / 5**;
clippy/fmt green.

**Remaining:** the legacy-store removal (43 oracle consumers) and the
`CUTOVER-EVIDENCE-RE-DERIVATION` pending row (docs). The named U2 remainder is now
only the non-wire-reachable plain mutation change rows.

## 19. U7 landed (2026-12-08) — the legacy-consumer ledger, and the first fixture migration

**Census.** At the U6 head (`2e05a43`) the legacy engine is named by **44
`tests/*.rs`** targets in **725** occurrences, across **483** constructor sites.
Every one is classified below **from its code**, not its name, into four classes:
**ORACLE** (a genuine differential/parity comparison against the adapter),
**FIXTURE** (the legacy store only seeds/drives a wire, handler or graph and no
assertion is legacy-specific), **LEGACY-ENGINE** (the target asserts the legacy
engine's own contract and retires with it), **MIXED** (fixture and legacy-specific
rows in one target).

**Class counts: ORACLE 11 · FIXTURE 4 · LEGACY-ENGINE 13 · MIXED 16** (44 files).

| file | class | evidence | action |
| --- | --- | --- | --- |
| `a1_authorship_provenance_conformance.rs` | MIXED | `:350` `LegacyStore::new()` fixture; `:996`/`:1177` `store.commit_seam(Some(hook))`, `:839`/`:885` `epoch()`/`journal_len()` | keep the oracle. The authorship-carrier and R-C-reduce claims are `RagStore` claims (re-proven on the adapter by `tests/relate_ragstore.rs`); the seam rows read `commit_seam` and the legacy journal axes. |
| `a2_override_routes_conformance.rs` | MIXED | `:464` `store_state = (epoch(), journal_len(), committed_seq())`; `:2084` `commit_seam`; the route goldens are wire claims | keep. The 14 route goldens are fixture/wire; the token-vs-seam rows read legacy `epoch`/`journal_len`/`commit_seam`. |
| `agent_memory_integration.rs` | ORACLE | `:171` `LegacyStore::new()`; twin `tests/relate_port_agent_memory_integration.rs` diffs by header + import only | keep — the D-5 landed-suite parity pair (6 claims on both stores). |
| `auth_transport_conformance.rs` | MIXED | `:488` `Router<Arc<LegacyStore>>` router-state fixture; `:1514-1515`, `:2401`, `:2949-2955` build frames from `epoch()`/`journal_len()`/`journal_entries_after(0)`/`change_cursor()` | keep. Auth/transport rows are fixture; the seq/cursor frame rows are legacy journal internals. |
| `blind_a1_authorship_provenance_greens.rs` | MIXED | `:330` `store.durability()`; `:1162-1164` `durability()`+`epoch()`+`journal_len()`; `:1890` `retention_floor()` | keep. Authorship greens are fixture; the no-move probes read the legacy durability/journal axes. |
| `blind_a2_override_routes_greens.rs` | MIXED | `:398` fixture constructor; `:580-581`, `:707`, `:789`, `:988` assert `epoch()`/`journal_len()` unmoved; `:417`+ `committed_seq()` | keep. Route greens are fixture; the "nothing landed" probes are legacy journal internals. |
| `blind_auth_transport_greens.rs` | FIXTURE | `:2292` is a **prose-only** mention (the readiness-gate rationale); the target spawns the production bin and constructs no store | no code change; U8 rewords the comment. |
| `blind_dd1_durable_store_greens.rs` | LEGACY-ENGINE | `:289` `vector_index()`, `:291-296` `epoch()`/`journal_len()`/`retention_floor()`/`durability()`/`durable_write_path()` | retire with the engine: the D-D1 durable-artifact contract D-2 replaced. |
| `blind_dd2_retention_trim_greens.rs` | LEGACY-ENGINE | `:107` `with_bound`, `:116` `arm_trim_write_failure`, `:138-152` `retention_floor()`/`epoch()`/`journal_len()`, `:200` `durability()` | retire with the engine: the trim/floor/write-failure seam is the legacy journal's. |
| `blind_u3_status_honesty_greens.rs` | LEGACY-ENGINE | `:564`/`:571` `install_vector_index`, `:199` `expected_from_store(&LegacyStore)`, `:953-955` `vector_index()`/`epoch()`/`journal_len()` | retire with the engine; the adapter's status projection is `tests/u1c_served_adapter.rs` + `tests/relate_wire.rs`. |
| `blind_u4_cursor_paged_reads_greens.rs` | LEGACY-ENGINE | `:413-463` `change_cursor()`/`epoch()`/`journal_len()`, `:484` `journal_entries_after(0)` | retire with the engine; the adapter cursor is `tests/u2b_durability.rs` + `tests/relate_wire_paged.rs`. |
| `community_context_integration.rs` | MIXED | `:211` `Arc::new(LegacyStore::new())`; the H/F rows are `get_community_context` reads over a graph; `:620`/`:686` ghost-wiki rows | **split in this unit**: 13 of 15 rows migrated to `gnosis::Store`; `f2_wiki_not_found_cannot_fire` and `neg5_ghost_wiki_never_wiki_not_found` stay on `LegacyStore` (ghost-wiki tolerance is legacy-only) with the reason at the call site. |
| `consistency_integration.rs` | ORACLE | `:272` `LegacyStore::new()`; twin `tests/relate_port_consistency_integration.rs` diffs by header + import only | keep — D-5 parity pair (19 claims on both stores). |
| `dd1_durable_store_conformance.rs` | LEGACY-ENGINE | `:294-295` `durability()`/`durable_write_path()`, `:330-333` `epoch()`/`journal_len()`/`retention_floor()`, `:403` reopen restoration | retire with the engine (`gnosis-store.json`'s writer); the refusal/restore behaviour is on the adapter in `tests/u2b_durability.rs`. |
| `dd1_gate4_host_findings.rs` | LEGACY-ENGINE | `:590` `store.install_vector_index(`, `:648-695` `epoch()` + index install/read, `:510-531` restart head | retire with the engine: the gate-4 findings target the D-3-retired boot build. |
| `dd2_gate4_host_findings.rs` | LEGACY-ENGINE | `:180` `store.epoch()`, `:197-202` `arm_bound`/`arm_trim_write_failure`, `:311` `retention_floor_advance` | retire with the engine: trim seam + floor are legacy-journal APIs. |
| `dd2_retention_trim_conformance.rs` | LEGACY-ENGINE | `:244` `open_and_seed`, `:295` `store.epoch()`, `:351-360` `committed_seq()`/`epoch()`/`retention_floor()`, `:429` `cursor_retention` | retire with the engine: the legacy retention contract. |
| `facts_integration.rs` | ORACLE | `:247` `LegacyStore::new()`; twin `tests/relate_port_facts.rs` diffs by header + import only | keep — D-5 parity pair (34 claims on both stores). |
| `gnosis_server_e2e.rs` | FIXTURE | `:391` is a **prose-only** mention (graph-shape rationale); the target drives the spawned bin over HTTP | no code change; U8 rewords the comment. |
| `graph_integration.rs` | ORACLE | `:398` `LegacyStore::new()`; twin `tests/relate_port_graph_integration.rs` diffs by header + import only | keep — D-5 parity pair (64 claims on both stores). |
| `props_a1.rs` | MIXED | `:1279` fixture; `:1564-1578` `epoch()`/`journal_len()`; `:2570` the P-TP-8 sweep anchors on the literal `impl RagStore for LegacyStore {` | keep. Property rows are fixture; the source sweep is anchored on the oracle's impl block and must be re-pointed at U8. |
| `props_a2.rs` | MIXED | `:500` `store_state = (epoch, journal_len, committed_seq)`; `:1793`/`:1864` `committed_seq()` head checks; `:2630-2659` `epoch()`/`journal_len()` | keep. Route/property rows are fixture; the head/no-move rows read the legacy journal. |
| `props_auth.rs` | MIXED | `:769` `Router<Arc<LegacyStore>>`; `:1573-1574` `epoch()`/`journal_len()`; `:3040-3046` `journal_len()`/`change_cursor()` into frames | keep. Same split as `auth_transport_conformance`. |
| `props_community_context.rs` | FIXTURE | `:189` `LegacyStore::new()`; the one legacy observable was `:499`/`:515` `journal_len()` ("a read appends nothing") | **migrated in this unit** (9 rows). The probe now reads `epoch()` — the adapter's commit head — so the claim (a read commits nothing) is preserved. |
| `props_consistency.rs` | MIXED | `:1336` `store.epoch() == store.journal_len() as u64` (repeated `:1383`/`:1418`/`:1440`/`:2671`/`:2760`); `:1261` fixture | keep. Consistency rows are fixture; the `epoch == journal_len` identity has no adapter referent. |
| `props_dd1.rs` | LEGACY-ENGINE | `:699` `epoch() == 0 && journal_len() == 0`, `:3286` `journal_len() != epoch() - retention_floor()`, `:3597` `gnosis-derived.json` probe | retire with the engine: the D-D1 register is the legacy durable/derived contract. |
| `props_facts.rs` | FIXTURE | `:1436` `LegacyStore::new()`; every row drives fact CRUD/merge over a graph; no legacy accessor | **migrated in this unit** (14 rows, assertions byte-for-byte). |
| `props_gnosis_server.rs` | MIXED | `:9050-9082` `LegacyStore::new()` status rows; `:10108`/`:10166-10193` `epoch()` + `install_vector_index`/`vector_index()`; the wire rows construct no store | keep. Wire/status-literal rows are fixture; the U5/U6 boot/index rows read the retired derived index. |
| `props_graph.rs` | FIXTURE | `:288` `LegacyStore::new()`; every row drives triples/merge/community/alias over a graph; no legacy accessor | **split in this unit**: 20 of 21 rows migrated to `gnosis::Store`; `p_sm1_cascade_survivor_over_prune_detector` stays on `LegacyStore` (dangling-relation pruning is legacy-only) with the reason at the call site. |
| `props_retrieval.rs` | MIXED | `:254` `store.install_vector_index(vi)`, `:296` `set_engine_state`, `:696-698` epoch-stamped `seed_vectors` | keep. RRF/rank rows are fixture; the vector fixtures are the D-3-retired legacy snapshot (the adapter seeds with `set_node_embedding`, already ported in `tests/relate_port_retrieval_stack_integration.rs`). |
| `props_store.rs` | LEGACY-ENGINE | `:1029`/`:1163` the §4.1 **store property register** over `Arc<LegacyStore>`; `:1569` the annotation-reconcile revision jump | retire with the engine: the register's revision steady-state rows pin the legacy per-document revision machine. |
| `props_u4.rs` | LEGACY-ENGINE | `:2043` `cursor_retention("0")`, `:2150-2151` `retention_floor_advance`, `:2363-2389` `epoch()`/`journal_entries_after` | retire with the engine; the adapter's cursor is `tests/u2b_durability.rs` + `tests/relate_wire_paged.rs`. |
| `rag_query_integration.rs` | MIXED | `:1802`/`:1846`/`:1872` `store.install_vector_index(v0)`, `:1885` `vector_index()`, `:1674` `set_engine_state` | keep. Text/RRF rows are fixture (ported by `tests/relate_port_rag_query_integration.rs`); the vector-mode rows seed the legacy snapshot index. |
| `relate_parity.rs` | ORACLE | `:91-92` `seed_gnosis` over `LegacyStore`, `:803`/`:1175` legacy-vs-`RelateStore` pairs | keep — the differential harness (D-4/D-5). |
| `relate_spine.rs` | ORACLE | `:216` `lexical_top_hit_agrees_with_the_landed_engine` seeds `LegacyStore` and compares the top hit | keep — differential. |
| `relate_wire_rag.rs` | ORACLE | `:242-243` keeps the landed-store import as a dead-code type check; the assertions are wire-vs-ANN-leg | keep — the wire oracle; U8 removes the dead import only. |
| `relate_wire.rs` | ORACLE | `:94` `crud_routes_match_the_landed_store` compares each CRUD wire response to the legacy store's direct result | keep — the wire-bytes-vs-legacy oracle. |
| `retrieval_stack_integration.rs` | MIXED | `:140`/`:416`/`:892` `store.install_vector_index(vi)`, `:527-971` `set_engine_state` | keep. Rank/RRF rows are fixture (ported with `set_node_embedding`); the snapshot-index fixtures are legacy-specific. |
| `store_integration.rs` | ORACLE | `:1330` `LegacyStore::new()`; twin `tests/relate_port_store.rs` diffs by header + import only | keep — D-5 parity pair (48 claims on both stores). |
| `u1c_served_adapter.rs` | ORACLE | `:6` is a prose contrast; the target proves the **served** path is the adapter | keep — the served-adapter witness; U8 rewords the contrast. |
| `u2a_derived_seam_retirement.rs` | LEGACY-ENGINE | `:242-247` `install_vector_index`/`vector_index()`, `:253-263` `rebuild_lexical_index()` + `epoch()`/`journal_len()` | retire with the engine: the witnesses (`no_derived_artifact_is_written`, the maintenance no-move) are legacy-store claims. |
| `u4_crate_root_witness.rs` | ORACLE | `:5` is prose; the target pins `gnosis::Store == PortStore` | keep — the C-1 flip witness. |
| `u4_cursor_paged_reads_conformance.rs` | LEGACY-ENGINE | `:1633`/`:1649` `cursor_retention(token)`, `:1681` `retention_floor_advance`, `:1729` `epoch()` | retire with the engine: the U4 cursor/floor register is the legacy journal's. |
| `wire_conformance.rs` | MIXED | `:1251` `LegacyStore::new()` in `boot_wiring_couples_to_the_derived_read` (`:1191-1260`), which installs a `VectorIndex` and reads the derived subsystems; the 59 other rows are codec/projection goldens with no store | keep. No store fixture exists to migrate; the one store-coupled row pins the retired derived read and retires with it. |

**Why the five ported pairs are ORACLE, not FIXTURE.**
`store_integration`, `facts_integration`, `consistency_integration`,
`agent_memory_integration` and `graph_integration` each have an adapter twin
under `tests/relate_port_*.rs` whose diff against the legacy file is **the port
header plus the import swap** (the twins drop the now-unused `RagStore` import
and add `#![allow(...)]`; no test body differs). The legacy copy is therefore the
D-5 "landed suite as the oracle" half of a live two-store parity run: migrating
it would make the pair byte-identical, run the same claims twice, and destroy the
comparison U8 needs. `rag_query_integration` and `retrieval_stack_integration`
are **not** ORACLE because their twins were re-derived onto `set_node_embedding`
(their vector fixtures are the legacy snapshot index), so those two are MIXED.

**The migrated batch (56 rows on the adapter; 3 rows kept on the oracle).**
`props_facts.rs` (14) and `props_community_context.rs` (9) moved whole;
`community_context_integration.rs` moved 13 of 15 and `props_graph.rs` moved 20
of 21. The only non-mechanical changes are: (i) `props_community_context`'s
"a read appends nothing" probe reads `epoch()` instead of the adapter-absent
`journal_len()` (same claim: a read commits nothing), and (ii) the two
LEGACY-ENGINE rows keep `LegacyStore` behind an in-file marker. Every other
assertion, message and count is the file's own. `blind_auth_transport_greens.rs`
and `gnosis_server_e2e.rs` are FIXTURE by prose only (no store is constructed).

**Two parity divergences the swap found (recorded, not patched — the adapter is
out of this unit's scope).**
1. **Ghost-wiki community declaration.** The legacy engine's `declare_community`
   accepts a `wiki_id` that was never created, so `get_community_context` answers
   `Ok` and `WikiNotFound` cannot fire (F-2). The relate adapter answers
   `WikiNotFound` from `declare_community` — so F-2/NEG-5 stay on the oracle.
2. **Dangling-relation pruning.** The legacy update cascade prunes a relation
   edge whose endpoint vanished (`c→b` after removing `c`). The adapter keeps the
   edge, so `props_graph`'s over-prune detector stays on the oracle.
Both are candidates for a later adapter-parity unit; neither is a U7 obligation
and neither test was weakened.

**Reclassified mid-migration.** `community_context_integration` and `props_graph`
were drafted FIXTURE and are recorded MIXED after the swap surfaced the two
legacy-only rows above; `props_community_context` was drafted MIXED (its one
`journal_len` probe) and is recorded FIXTURE because the probe is the
commit-head no-move claim the adapter exposes as `epoch()`.

**Post-migration census.** **42** files still name `LegacyStore` (**680**
occurrences): 11 ORACLE · 2 FIXTURE (both prose-only) · 13 LEGACY-ENGINE · 16
MIXED — the two other MIXED entries are the in-file splits above, which keep
their oracle rows. `props_facts` and `props_community_context` left the set
entirely. No test was added, removed or skipped.

**Measured.** Full suite **1,345 / 0 / 5** (identical to U6: 0 delta);
`scripts/test-relate.sh` **284 / 0 / 5**; `cargo build`,
`cargo clippy --all-targets` and `cargo fmt --check` clean; no leftover
processes.

**Remaining for U8 (oracle retirement).** 42 files still name `LegacyStore`:
the 11 ORACLE targets retire or re-point once the comparison partner is gone
(the five ported pairs leave their adapter twins); the 13 LEGACY-ENGINE targets
are deleted with `LegacyStore`/`src/store/durable.rs`; the 16 MIXED targets drop
their legacy-internal rows (and the two split files drop their 3 oracle rows);
the 2 prose-only comments are reworded. `LegacyStore`, `src/store/durable.rs` and
the legacy `VectorIndex` export stay in place for U8.
## 20. U8 landed (2026-12-08) — the legacy engine and its oracle are retired

**Census zero.** `grep -rn "LegacyStore" src tests examples` returns nothing. The
type, its impls, `src/store/durable.rs`, the D-3 derived-index types it owned
(`VectorIndex`, `FieldType`, `EmbeddingCache`, `JournalEntry`), the
`open_store`/`StoreConfig`/`OpenError` export and the `build_vector_index` seam are
deleted. `examples/relate_bench.rs` (the legacy-vs-relate benchmark) retired with
the comparison it measured. `gnosis::Store` (`PortStore`) is the only store.

**Retired whole targets (478 tests), plus one retired layer (22).**

| targets | tests | why |
| --- | --- | --- |
| the 13 LEGACY-ENGINE files (`blind_dd1`, `blind_dd2`, `blind_u3`, `blind_u4`, `dd1_durable_store_conformance`, `dd1_gate4`, `dd2_gate4`, `dd2_retention_trim_conformance`, `props_dd1`, `props_store`, `props_u4`, `u4_cursor_paged_reads_conformance`, `u2a_derived_seam_retirement`) | 279 | their contract was the legacy engine's own (§19) |
| the five D-5 legacy partners (`store_/facts_/consistency_/agent_memory_/graph_integration`) | 180 | the adapter twins (`relate_port_*`) keep every claim, body-for-body |
| `retrieval_stack_integration` | 19 | the twin ports 21 of its claims; the 22nd (a no-installed-index ANN) is the D-3-retired snapshot semantics |
| `props_gnosis_server`'s U3/U5/U6 layers | 22 | status honesty / boot-index / freshness rows read the retired derived index; the U2 query-POST layer and the status-literal rows stay (15) |

**Row retirement inside MIXED/ORACLE targets (21 tests).** `a1` dropped its ten
D-D1 durable-artifact / `commit_seam` rows and moved the eleven fixture rows to
the adapter; `blind_a1` dropped its five D-D1 artifact/restart rows (11 stay);
`a2` dropped its one `commit_seam` concurrency row and its two
legacy shard-lock source probes (`checked_operation_bodies_are_atomic_over_one_
write_guard`, `atomicity_probe_instruments_…`), which measure
`carrier.write()`/`commit_locked`/`gather_snapshot` — surfaces the adapter does
not have (25 stay); `wire_conformance` dropped the one store-coupled derived-read
probe (59 stay); `rag_query_integration` dropped the two snapshot-swap
concurrency rows (32 stay).
Every other MIXED target keeps its test count and migrated its fixture rows to
`gnosis::Store`: `props_consistency` (12), `props_auth` (8), `props_a1` (8),
`props_retrieval` (8), `blind_a1` (11), `blind_a2` (23), `auth_transport` (8),
`a2_override_routes_conformance` (27), `a1` (11), `relate_parity` (20),
`relate_spine` (9), `relate_wire` (2), `relate_wire_rag` (1), `u1c` (3),
`u4_crate_root_witness` (1). No retained adapter test was weakened: legacy
internals were dropped, the adapter-side observables were re-pointed
(`epoch()`/`committed_seq()` for the legacy journal, `changes_since` for
`journal_entries_after`, `set_node_embedding` for the snapshot install,
`durability_axis` for `durability`), and goldens replace the vanished oracle
(`relate_parity`, `relate_wire`).

**Divergence dispositions.** Both U7 divergences were decided against the landed
contracts and **fixed on the adapter** (not deleted with the oracle):

1. **Ghost-wiki `declare_community`** — A2 §3.7 route 1 pins the legacy
   behaviour: the wiki is never looked up, the call succeeds with a dangling
   `wiki_id`, and `get_community_context` answers from the community record so
   `WikiNotFound` cannot fire (F-2 / NEG-5). The adapter's `require_wiki` guard is
   removed from `declare_community` and `declare_community_checked`; both
   ghost-wiki rows now run on `gnosis::Store` and pass.
2. **Relation-edge pruning** — §4.2.7.5 and P-SM-1's generator note pin the
   legacy cascade: a `Relation` edge whose same-document endpoint vanished is
   pruned, an edge between retained nodes survives. The adapter ports
   `relation_edge_is_pruned` into `update_document`; `props_graph`'s
   over-prune detector runs on `gnosis::Store` and passes.
3. **New (found by this unit): `merge_facts` unknown wiki** — A2 §3.7 route 4
   pins a 400 `validation_error` ("no facts exist in this wiki"), not
   `WikiNotFound`. The adapter's `require_wiki` guard was masking the landed
   arm; it is removed from `merge_facts` and `merge_facts_checked`, and
   `a2_override_routes_conformance`'s unknown-wiki row passes on the adapter.

**Residual adapter gaps found (recorded, not fixed — outside the divergence
mandate; U9).**

1. **`multiQuery` is unimplemented.** The adapter answers
   `ValidationError("multiQuery is not supported by the adapter yet")`. The
   contract (`gnosis.md` §4.5.3, FS-19) requires query expansion. The two
   `props_retrieval` rows and the two `rag_query_integration` rows pin the current
   named behaviour explicitly (they redden when expansion lands, so the claim
   cannot be lost silently); the dedup-across-variants claim is not executable
   until then.
2. **Hybrid-mode `citations` is empty** (graph mode populates them). The
   graph-leg citation claim is asserted on Graph mode, where the adapter is
   authoritative; hybrid citations are owed.

**Re-derived census rows.** `props_a2`'s P-TP-9 source census drops from
`20 = 12 + 8` to **`9 = 3 + 6`**: the eighteen retired targets carried eleven of
its count sites. All surviving count literals are still in force; the `22 = 13 + 9`
and `20 = 12 + 8` readings stand as dated records in the row.

**Measured.** Full suite **824 / 0 / 5** (`1345 − 521`; the retired set is
`478 + 22 + 21`, i.e. 1350 − 829 test attributes with the five moved-target
`#[ignore]`s untouched), `scripts/test-relate.sh` **284 / 0 / 5** (no adapter target lost),
`cargo build`, `cargo clippy --all-targets` and `cargo fmt --check` clean; no
leftover processes.

**Remaining for U9.** Implement `multiQuery` expansion (and re-enable the pinned
rows), populate hybrid-mode `citations`, add an adapter-side source probe for
§5.2 note 2's atomicity (the adapter's `begin`/`commit` + `change_lock` shape,
which the retired legacy probe cannot measure), and re-derive the tracker evidence rows
that `docs/pending.md`'s `CUTOVER-EVIDENCE-RE-DERIVATION` still owns
(items 1–3 and 5–6; item 4 is closed as obsolete in this pass).

## 21. U9 landed (2026-12-09) — `multiQuery`, hybrid citations, the atomicity probe, and the graph-leg performance fix

**`multiQuery` is implemented.** The adapter ports the landed legacy algorithm
(git `7cd23b8^:src/store/mod.rs`: `expand_query_variants`, `term_popularity`, and
`rag_query`'s fan-out/merge), with the same semantics:

1. **Validate first.** `multiQuery.n == 0` stays the FS-3
   `ValidationError`; the old blanket "not supported" refusal is gone, and
   `n == 1` is a legal no-op (one variant).
2. **Expand deterministically.** Build `term_popularity` over the **scoped
   wiki's** documents and nodes — title/tags/node value/`factKey`, tokenized,
   frequency-descending with alphabetical ties, excluding tokens already in the
   query (the `options.filters` node-kind/edge predicates are applied as the
   legacy `node_matches_filters` did). Append successive terms to the running
   variant, so variant *i* is the original query plus the first *i* terms.
3. **Fail honestly.** With `n > 1` and no distinct term to add, return
   `MultiQueryExpansionFailed` (FS-19); otherwise pad the last variant to `n`.
4. **Run the chosen mode per variant.** All four modes are fanned out (Graph's
   own leg ignores the query text, exactly as the legacy fan-out did).
5. **Merge.** Results merge by stable `(documentId, nodeId)` identity in
   **first-seen** variant order; citations merge by the same rule (deduped).
   The trace is the **first** variant's; compression is applied **once** after
   the merge against the caller's query; `blocked_by` appears only when the
   merged (compressed) result set is empty and at least one variant was blocked.
   The count bound (`P-TP-1`) is deliberately not applied to the multi-query
   path, since fan-out may exceed `top_k` (the register's `P-TP-1` excludes it).

**Un-ignored rows.** The three pinned rows whose only reason was the refusal are
enabled and green, with no assertion weakened:
`tests/relate_port_rag_query_integration.rs::rag_query_multi_query_empty_wiki_is_expansion_failed`,
`…::rag_stream_multi_query_empty_wiki_emits_error_chunk`, and
`tests/relate_port_retrieval_stack_integration.rs::multi_query_fan_out_is_not_ignored`
(the last proves the enabled distinct-identity set is a **strict superset** of the
single-shot set). The binary-vector-field ignore stayed `#[ignore]`d at U9 for
the (then-true) "relate has no binary field" reason — **since retired by U12
(§24), which implements the binary field and un-ignores the case** — and the
ported determinism twin stays `#[ignore]`d as an exact duplicate of the non-port
target (its reason is now the 40×48 fixture's ~4-minute cost, dominated by
seeding, not a query-path failure).

**Hybrid citations.** `mode: Hybrid` now populates `citations` from its graph
leg — the union of the legs' cited `(documentId, nodeId)` keys with the same
first-seen dedup rule Graph mode uses (the lexical and vector legs cite nothing).
The hybrid branch reads the graph query (through the per-query snapshot, not the
key-only `graph_leg`), so the fact nodes the `reference`→`fact` walk resolves are
reported exactly once. The positive witness
`tests/relate_port_rag_query_integration.rs::rag_query_hybrid_mode_populates_and_dedups_citations`
runs `multiQuery: n = 3` so the same citation arrives from every variant and pins
the merge-level dedup as well. The §20 residual "hybrid citations are empty" is
closed.

**The adapter-side atomicity probe.** The U8 note owed a replacement for the
retired legacy shard-lock source probes (`checked_operation_bodies_are_atomic_over_one_write_guard`,
`atomicity_probe_instruments_…`), which measured a surface the adapter does not
have. `tests/relate_port_store.rs::adapter_begin_commit_and_change_lock_are_atomic_under_contention`
now exercises the adapter's actual critical section — `RelateStore`'s
`change_lock` plus a relate explicit transaction (`begin()` … `commit()`) with
the `:Change` row written inside it (`update_document_meta_changed`, C-3) —
under real multi-thread contention. Its claim, in three parts: (i) **no lost
update** — `N` mutations to distinct documents all commit and every payload
lands; (ii) **no duplicate or missing journal token** — the returned tokens are
exactly the rows of `changes_since(prior)`, contiguous `prior+1 …= prior+N`, and
the change head advances by exactly `N`; (iii) **one winner per stale base** —
two contenders from the same stale revision yield exactly one success and one
`ConflictError`, the refused call writes no `:Change` row, and the revision moves
once. (The durable instance costs the same three properties; the durable half
stays the live battery's, as `A2_SKIPPED_DURABLE_MERGE` states.)

**Performance.** `tests/rag_query_integration.rs::graph_hybrid_ordering_is_deterministic`
(40 stores × 48 chains × 31 queries per mode) took **769.47 s (12 m 49 s)** before
this unit and **260.12 s (4 m 20 s)** after. The cost was in the graph leg:
`graph_walk` opened a **fresh relate connection per node** and re-queried that
node plus its first reference edge on every hop, so a 48-root graph/hybrid query
issued ~145 queries and ~145 connections — multiplied by 2,480 queries. The fix
is a per-`ragQuery` `GraphSnapshot` (two scans: every `N` node's
kind/value/target and every reference `Edge` in `ord` order), built **once** and
reused across every multi-query variant and the hybrid leg; the walk is then pure
in-memory work. The measured per-store breakdown after the fix is ~5.0–5.3 s of
fixture seeding (48 chains through `create_document`/`update_document`) plus
~1.08 s for the 62 queries, so the adapter's query path itself fell from roughly
**~560 s to ~43 s** across the 40 stores. The remaining 260 s is the test's own
seeding count — unchanged, as required (48 chains, 40 stores, 30 identical
reruns, both modes; no assertion or iteration removed). The ported twin
`tests/relate_port_rag_query_integration.rs::graph_hybrid_ordering_is_deterministic`
stays `#[ignore]`d as an exact duplicate of the non-port target; its reason is
updated to the measured fixture cost rather than a query-path failure.

**Measured.** Full suite **829 / 0 / 2** on 55 targets; moved targets
**289 / 0 / 2**. Delta arithmetic: full `824 + 3 (the un-ignored multiQuery
rows) + 2 (new hybrid-citations and atomicity tests) = 829` passed, `5 − 3 = 2`
ignored (the binary-field case — **since un-ignored by U12, §24** — and the
duplicate determinism twin); moved `284 + 3 + 2 = 289` passed, same 2 ignored. `cargo build`,
`cargo clippy --all-targets` and `cargo fmt --check` clean; no leftover
processes.

**Residuals.** (1) `docs/pending.md`'s `P-9` re-derives on the adapter and stays
**OPEN** (F2-owned): `set_node_embedding` accepts non-finite components. (2)
`U5-ADV-3`'s `Degraded` + `embedding:true` + generic `lastError` sentence survives
on the adapter (`src/relate/port.rs:605-633`) and stays **OPEN** as the
user-deferred golden move. (3) `U5-ADV-4` is re-derived **CLOSED**: the adapter
surfaces relate-open and lexical-rebuild failures (boot stderr + `exit(1)`
before the bind; the maintenance route's own error body). (4) The named U2
remainder — change rows for plain fact/triple/reference/embed/community
mutations — is untouched by this unit.

## 22. U10 landed (2026-12-09) — `P-9` closed: the engine rejects a non-finite score

**`P-9` is fixed.** The defect row's own permitted fix — "validate
`score.is_finite()` at the leg boundary and reject through an existing variant" —
landed as the adapter's pre-emission guard. `RelateStore::ensure_finite_scores`
(`src/relate/store.rs`) is a single O(n) pass over the already-merged result set;
it is called at **`rag_query`'s return** (before the audit row and before the
`RagResult` leaves the engine) and at **`rag_stream`'s `RagChunk::Result`
emission**. A non-finite score is `StoreError::EngineError` — FS-9's
malformed-result class, wire **502 / `engine_error`** — for **every mode**
(flat/graph/vector/hybrid), every leg, every multi-query variant, and after
compression/expansion (neither rewrites `score`). The stream's contract holds
both ways: no panic, no partially-emitted `Result`; a rejected query is an
`Error` chunk followed by `Done`. Graph/hybrid literals (`1.0`, `1/61`) are
finite by construction; flat/vector scores are the relate hit rows, the only
non-finite producer.

**Measured correction to the row's premise.** On the landed dependency set
(serde_json **1.0.151**), `serde_json::to_value` does **not** return `Err` for a
non-finite `f64`; it coerces the value to JSON `null`. The pre-U10 wire symptom
was therefore a **silent 200 with `"score": null`** (measured: the red run
returned `200` and `payload.results[0].score == null`), not a panic in
`encode_result`'s `expect`. That is a §4.5 `score: number` violation the
decode-side validator does not catch, so the guard is still the load-bearing
invariant — it is what keeps the field numeric, and 502 is the §11 outcome.
`encode_result`'s public shape is unchanged; its comment now names the guard as
the invariant and records the measured serde behaviour. (The row's alternative —
map the serialization failure inside the codec — is not needed and was not
taken.)

**Reachability, corrected.** U9's re-derivation said `set_node_embedding` accepts
non-finite components. It does **not**: the setter's `vector($vec, dim, FLOAT32)`
runs relate's `VectorCoordKind::coerce`, which returns `CoordError::NonFinite`
for `NaN`/`±inf` (`tests/u10_finite_scores.rs::
set_node_embedding_rejects_non_finite_vectors` pins all three). A non-finite
score is still reachable from **finite** coordinates whose square under- or
overflows, because relate's zero-norm guard is the exact `all(|v| v == 0.0)`
test: `[1e-320, 0.0]` scored against `[1.0, 0.0]` is `±inf`; `[1e308, 1e308]`
scored against `[1.0, 1.0]` is `NaN`. The tests seed those through a raw relate
write (the direct-seed shape the old `VectorIndex` fixtures had, and the only
seam that can carry them). A provider that returns `NaN`/`±inf` is rejected by
relate's query-operand check and also maps to 502 / `engine_error`.

**Evidence (`tests/u10_finite_scores.rs`, 8 tests).**
`rag_query_rejects_infinite_score` (+inf), `rag_query_rejects_negative_infinite_score`
(−inf), `rag_query_rejects_nan_score` (NaN), `rag_stream_emits_error_chunk_for_non_finite_score`,
`wire_rag_query_returns_mapped_status_for_non_finite_score` (502 /
`engine_error`), `wire_rag_query_maps_non_finite_provider_vector` (provider
`NaN`/`±inf`), `set_node_embedding_rejects_non_finite_vectors` (the typed seam),
`finite_scores_still_return_results` (control). Red evidence: with the two guard
calls removed, all five guard tests fail (the query returns `Ok` with an
`inf`/`-inf`/`NaN` score; the wire returns 200 with `score: null`).

**Measured totals.** Full suite **829 → 837 / 0 / 2** on **56** targets
(55 + the new target); delta **+8** passed, failed unchanged, ignored unchanged
at the time (the binary-field case — **since un-ignored by U12, §24** — and the
duplicate determinism twin). Moved targets
**289 → 297 / 0 / 2**; `scripts/test-relate.sh` gained `u10_finite_scores` as its
16th target. `cargo build`, `cargo clippy --all-targets` and `cargo fmt --check`
are clean; no leftover processes. Tracker close-out: `docs/defects.md`'s two
`P-9` rows (dated U10 markers) and `docs/pending.md`'s three `P-9` references.

**Residuals.** (1) `U5-ADV-3` (the `Degraded` + `embedding:true` + generic
`lastError` contradiction) stays **OPEN** — the user-deferred golden move; U10
does not touch it. (2) The named U2 remainder — change rows for plain
fact/triple/reference/embed/community mutations — is untouched. (3) The
**defensive** nature of the guard is recorded rather than hidden: the supported
typed/provider seams cannot produce a non-finite score on the current relate rev,
so the guard protects a future producer (a new leg, a relaxed coercion, or a
direct engine seed) and keeps the codec's `score: number` invariant true by
construction.

## 23. U11 landed (2026-12-09) — the `Degraded` `lastError` moves; `U5-ADV-3` closed

**The sentence moved.** The adapter's `Degraded` projection no longer emits the
generic `"a non-core subsystem (embedding/reranker) is unavailable"`. Both
status emitters now carry the distinct, truthful sentence
**`"the configured embedding provider is unreachable"`**:

- `RelateStore::get_engine_status_with` (`src/relate/store.rs`), the adapter's
  read used by `wire_handle_async` and the relate live transport host; and
- `PortStore::get_engine_status` (`src/relate/port.rs`), the façade's read used by
  the production `gnosis-server`.

**Why the old sentence was wrong.** `Degraded` has exactly one producer on the
served path — the provider probe (the boot calls `set_status_degraded(true)` when
a configured provider is unreachable; `gnosis_relate_server` does the same). The
adapter's provider-wired read reports `embedding:true` in that same state, so the
old generic sentence blamed a subsystem the surface simultaneously reported as
wired. Because no non-provider `Degraded` branch exists, **no generic fallback
sentence was retained**.

**What did not move.** The `Degraded` state, the `embedding:true` capability on
the provider-wired read, and the `vector:false` projection are unchanged. (The
production `gnosis-server` boot's `Unreachable` branch still wires no provider and
therefore still projects `embedding:false`; that pre-existing boot wiring is
outside this literal-move unit and is recorded as a residual below.)

**Goldens and tests moved (literal-only; every claim preserved).**

- `tests/wire_conformance.rs` — V-8.2's byte-exact literal and the faithful
  projection case, plus the V-8.2 doc comments.
- `tests/props_wire.rs` — the health-projection generator's literal.
- `tests/props_auth.rs` and `tests/auth_transport_conformance.rs` — the
  `GET /engine/status` exempt-body property's `null`-or-one-literal set.
- `tests/blind_auth_transport_greens.rs` — `LAST_ERROR_LITERAL`.
- `tests/relate_wire.rs::status_projection_distinguishes_degraded_from_unavailable`
  — the positive `embedding:true`/`vector:false` instance now asserts the exact
  sentence.
- `tests/relate_port_rag_query_integration.rs` and
  `tests/rag_query_integration.rs` — the façade's `Degraded` status tests now
  assert the exact sentence.

**Spec/tracker close-out.** `docs/defects.md` `U5-ADV-3` is **CLOSED / FIXED**
(dated disposition); `docs/pending.md`'s `CUTOVER-EVIDENCE-RE-DERIVATION` item 2 is
closed (the row is now fully closed) and the `U5-ADV-3` golden-moving row is
marked landed; `engine-wire-contract.md` §12 V-8.2 carries the dated amendment;
`engine-transport-auth-spec.md` §2.6 and the `p2` `P-IM-15`/residual-(v) cells carry
dated markers; the user-guide references (`C07-021`, `C08-007`, the engine pane
and troubleshooting entry) now print the new sentence. Historical unit reports
and greens keep the old sentence as their dated record.

**Measured totals.** Full suite **837 → 837 / 0 / 2** on **56** targets; moved
targets **297 → 297 / 0 / 2** (`scripts/test-relate.sh`, 16 targets). Delta is
**0 passed / 0 failed / 0 ignored** — this is an assertion-only literal move with
no new test target. `cargo build`, `cargo clippy --all-targets` and
`cargo fmt --check` are clean; no leftover processes.

**Residuals.** (1) The production `gnosis-server` boot's configured-unreachable
branch still wires no provider (so its V-8.2 mask reads `embedding:false`); the
`embedding:true` instance is the adapter's provider-wired read /
`gnosis_relate_server`. U11 deliberately did not change that wiring. (2) The named
U2 remainder — change rows for plain fact/triple/reference/embed/community
mutations — is untouched. (3) The binary-field work (since landed by U12, §24)
and the provider-quality contract were untouched by U11.

## 24. U12 landed (2026-12-09) — the real binary vector field and the coarse-to-fine first pass

**The `binary` field exists now.** U9–U11 held the `binaryFirstPass` row
`#[ignore]`d because the adapter had only a `full` vector; §4.5.3a's coarse-to-fine
path therefore degraded to the full search. U12 removes that residual: every
embedded node carries a sign-quantized `binary` field, and `binaryFirstPass`
selects its candidate pool **by that field** and re-ranks only the pool with the
full cosine. There is no degradation fallback left on the on-path.

### 24.1 The encoding (one derived string property)

A node's binary field is the property **`n.binary_sig`**, encoded explicitly as

```
"<dim>:<hex>"
```

- **`dim`** — the full vector's component count (`usize`), e.g. `768`.
- **`hex`** — lowercase hex of `ceil(dim / 8)` bytes. Bit *i* (0-based, LSB-first
  inside byte `i / 8`, mask `1 << (i % 8)`) is **1 iff `full[i] >= 0.0`**, i.e.
  the sign quantization the contract names (`bit = component >= 0`; `0.0` is
  non-negative and maps to 1).
- The `dim:` prefix makes a wrong-width signature detectable; a malformed field
  (missing/invalid dimension, non-hex payload, wrong payload length) is
  **skipped** at read time, never a failure (§4.5.3a.4's boot-skip discipline).

The field is a **pure function of the full vector** — a derived, rebuildable
index, never a second source of truth (§4.5.3a.2). `RelateStore` exposes the
projection and its maintenance seam:

- `binary_signature(&[f32]) -> String` / `parse_binary_signature(&str) -> Option<(usize, Vec<u8>)>`
  (`src/relate/mod.rs`), the encoder/decoder;
- `RelateStore::binary_signature_of(doc, node)`, `clear_binary_signature(doc, node)`
  and `rebuild_binary_signatures()` (recomputes the property for every node that
  has a full embedding, returns the count written) — a corrupt or legacy row is
  restored from the full vector alone.

### 24.2 The write paths

The property is written **at the same commit** as the embedding, on every write
path that embeds:

| Write path | Where |
| --- | --- |
| `set_node_embedding` (`SET n.embedding = vector($vec, …), n.binary_sig = $sig`) | `src/relate/store.rs` |
| `updateDocument`'s vector rows (`CREATE (n:N {…, embedding: vector(r.vec, …), binary_sig: r.sig})`) | `src/relate/store.rs` (`try_update_document_meta`) |
| engine ingestion `add_node` / `add_nodes_batch` | `src/relate/mod.rs` |

`create_document` carries no vectors today (the port's document write passes an
empty vector slice), so it has no signature to write; a later embedded update
adds one. Nodes without an embedding have no signature, exactly as before.

### 24.3 The coarse/full split

`RelateEngine::vector_binary_first_pass(wiki, qvec, top_k, pool)`
(`src/relate/mod.rs`) is **two explicit passes**:

1. **Coarse.** Compute the query signature; scan the scoped nodes
   (`MATCH (n:N {wiki_id: $wiki})` — or all nodes when the query has no `wikiId`)
   returning only `(doc_id, node_id, binary_sig)`. Skip a node whose signature is
   absent or malformed. Rank by Hamming distance = popcount of the XOR of the
   packed bytes; **ties are broken by `(documentId, nodeId)` ascending**, so the
   order is deterministic. Truncate to `pool`.
2. **Fine.** Fetch the full vectors **of the pool only**, by unique node key
   (`UNWIND $keys AS k MATCH (n:N {key: k}) … RETURN n.embedding`), compute the
   full-precision cosine (f64 accumulation over the FLOAT32 coordinates), sort by
   score descending with `(documentId, nodeId)` ascending on exact ties, and
   truncate to `top_k`.

The returned set is therefore **the full-cosine top-k restricted to the
candidate pool** — the pin. A node excluded by the coarse pass cannot appear,
even if its full cosine is higher than a pooled node; within the pool the order
is the full cosine, never a Hamming proxy.

### 24.4 Pool semantics

- `ragQuery`'s `binaryCandidatePool` absent (`None`) ⇒ the spec default
  **10 × topK** (`binary_candidate_pool` in `src/relate/store.rs`); `Some(n)` is
  honored; `Some(0)` with `binaryFirstPass: true` stays the FS-3
  `ValidationError` (validation runs before the leg). `Some(u64::MAX)` means
  "all candidates".
- `vector_search`'s `FirstPassOptions.binary_candidate_pool` is a `u64` with the
  same rule: `0` with `binary_first_pass: true` is `ValidationError`.
- The pool is a **hard cap**: if `pool < top_k` the result has at most `pool`
  items (the full-cosine top-k restricted to the pool). It is clamped only by the
  candidate count.
- **Off path unchanged.** `binaryFirstPass` off (or absent) still calls the
  relate ANN exactly as before; no signature is read. When a store has no
  signatures at all (a legacy store), the coarse pass returns an empty `Ok` —
  the on-path is opt-in and never a panic.

### 24.5 Wiring

- `PortStore::vector_search` — binary path when `first_pass.binary_first_pass`,
  otherwise the previous full ANN call, byte-for-byte.
- `RelateStore::run_query_variant` — the `Vector` leg and the **hybrid** dense
  leg both use the coarse-to-fine pass when `options.binary_first_pass == Some(true)`;
  `Hybrid`'s lexical/graph legs are unchanged (RRF still merges the three legs).

### 24.6 Tests (all in `tests/relate_port_retrieval_stack_integration.rs`)

- `vector_search_binary_first_pass_narrows_pool_then_full_cosine` — **restored to
  the real semantics**: a 2-wide pool takes the two hamming-0 nodes and excludes
  the full-cosine runner-up (one bit away); within the pool the full cosine
  orders a1 before c1 (same sign code, far worse cosine); a 1-wide pool returns
  exactly one hit. Fails if the coarse pass is bypassed.
- `binary_candidate_pool_none_default_caps_pool_at_tenx_topk` — **un-ignored**
  (was the labelled degradation pin). With topK = 2 and the default pool of 20,
  the 20 hamming-0 fillers fill the pool and the true full-cosine best (hamming
  1) is excluded; the off path and an explicitly uncapped pool both keep it.
- `rag_query_binary_first_pass_is_used_by_the_vector_and_hybrid_legs` — both
  modes exclude the beyond-pool node and return the pool re-rank.
- `embedded_writes_store_a_rebuildable_binary_signature` — the write-time
  property equals the derived code on the `updateDocument` path and
  `set_node_embedding`; `clear` + `rebuild_binary_signatures` restores it from
  the current full vector.
- `binary_first_pass_excludes_a_node_without_a_signature` — a signatureless node
  is excluded from the coarse pass (no panic) while the off path still ranks it.
- `binary_first_pass_off_path_is_byte_identical_without_signatures` — the control:
  stripping every signature changes no bit (identity, order, `score.to_bits()`)
  of the full-ANN off path.

The old `vector_search_binary_first_pass_degrades_to_full_when_binary_unbuilt`
test is **retired** (there is no degradation on the on-path now); the
`binary`-candidate-pool-zero FS-3 test is unchanged and still green.

### 24.7 Measured cost (scan vs ANN) — the honest trade-off

The coarse pass is a **signature scan**, not a signature ANN: relate's vector
index covers `n.embedding` only, so pass 1 is O(N) over compact strings per
query (plus one unique-key fetch per pooled candidate). Measured on an in-memory
adapter, `dim = 8`, one embedded node per document, debug profile,
`--test-threads=1`, means of 30/20/10 reps:

| N nodes | relate ANN (off, top-k 10) | coarse, pool 100 | coarse, all candidates |
| --- | --- | --- | --- |
| 100 | 10.3 ms | 26.0 ms | 25.4 ms |
| 400 | 10.6 ms | 35.9 ms | 71.0 ms |
| 800 | 11.3 ms | 50.6 ms | 130.8 ms |

The coarse path's cost is linear in the corpus (popcount over every signature +
the pool fetch and its full cosines), while the off path's relate ANN stays
roughly flat at these sizes in this (debug) profile. So on this small test
corpus the binary first pass is **slower** than the ANN — it implements the
contract's semantics and the pool/exactness pins, not yet a large-store speedup.
A signature ANN (or an index over `binary_sig`) is the residual needed for the
performance half of §4.5.3a.3; it is deliberately out of U12's scope and is
recorded as such rather than claimed. (Full-pool numbers show the second-pass
cost that the pool cap removes: ~131 ms → ~51 ms at N = 800.)

### 24.8 Measured totals

Full suite **837 / 0 / 2 → 841 / 0 / 1** on **56** targets; delta **+4 passed, 0
failed, −1 ignored**: `+1` from the un-ignored default-pool test, `+4` new tests,
`−1` the retired degradation test (the net `+4` passed). Moved targets
**297 / 0 / 2 → 301 / 0 / 1** (`scripts/test-relate.sh`, the same 16 targets —
the new tests live in the existing `relate_port_retrieval_stack_integration`
target). `cargo build`, `cargo clippy --all-targets` and `cargo fmt --check` are
clean; no leftover processes.

### 24.9 Residuals

1. **U13 (provider-capability contract)** is untouched: no provider-capability
   change, no new fail-state, no `engine-wire-contract`/status-projection edit.
2. The plain-mutation rows (U2 remainder), the wire bytes and the 297 moved
   targets' other claims are untouched; only the binary-field cases above were
   un-ignored/added.
3. No signature ANN/index (see §24.7) — the scan is the measured trade-off.
4. A legacy store keeps working: the coarse pass returns an empty `Ok` until
   `rebuild_binary_signatures()` (or a re-embedding write) backfills the derived
   field.


## 25. U13b landed (2026-12-09) — the provider-capability contract; `U5-ADV-6` closed

**The class is named and guarded.** `U5-ADV-6`'s WIRED-BUT-UNUSABLE PROVIDER —
a provider that answers `/api/tags` and `/api/embed` but returns degenerate
vectors — no longer reaches a green status or a meaningless ranking silently.
The contract is `docs/specs/provider-capability-spec.md` (gate 1:
`APPROVE-WITH-CONDITIONS` C-1…C-7; landing record §9).

### 25.1 The three rules

| Rule | Boundary | Outcome |
| --- | --- | --- |
| **R-1 width law** | `set_node_embedding`; the served CRUD update's embed loop (`src/relate/wire.rs`); `embed_query` (vector/hybrid/hyde); `PortStore::vector_search` | `StoreError::EmbeddingUnavailable` (FS-13, 503) — no write, no ANN scan, no silent empty `Ok` |
| **R-2 finite/non-zero** | the same four sites | the same named outcome; U10's non-finite **score** guard (`ensure_finite_scores`) is untouched (FS-9, 502) |
| **R-3 capability** | the **durable** boot's `provider_capability` (lib seam beside `boot_wiring`) | `Degraded`, `vector:false`, `embedding:true`, the fixed unusable sentence — the **additive** `set_status_unusable` latch |

One predicate (`check_provider_vector`) backs R-1/R-2 at every site; the probe
is `provider_capability(provider, width)` over two fixed, semantically distant
texts, costing **exactly two embeds** (the durable boot's provider-call budget
1 → 3). The in-memory boot keeps its zero-embed pin and does not probe (C-4).

### 25.2 The outcome (option A — no new §11 row)

`EmbeddingUnavailable` extends to the unusable class. `docs/specs/gnosis.md`
§4.6.1's `ragQuery` throw column and §6's FS-13 cell are amended;
`docs/specs/engine-wire-contract.md` §16 gains the dated sub-ruling (16.1);
`docs/HANDOFF.md` carries the upstream ask. §11's map (22) and `code_table()`
(22) are unmoved.

### 25.3 Status projection (C-2) and the goldens (C-3)

- `RelateStore::status_last_error` is the one authority for the `Degraded`
  sentence (`Unusable` over `Unreachable`); `get_engine_status_with` uses it and
  subtracts **both** latches from `vector`.
- `PortStore::get_engine_status` subtracts the `Degraded` state from `vector`
  (the façade's latent `vector: embedding` divergence is closed), and projects
  the adapter's sentence.
- **V-8.1 / V-8.2 are byte-identical; V-8.3** is the capability-degraded
  literal (`vector:false`, `embedding:true`, durability `durable`).
- `tests/props_auth.rs` and `engine-transport-auth-spec.md` §2.6 admit **two**
  fixed literals.

### 25.4 C-5 and C-6

- The binary first pass no longer sees a provider/query width mismatch (the R-1
  guard precedes it); the corrupt-signature skip is unchanged.
- The SSE battery's three constant-vector stubs are now **text-derived
  4-coordinate** providers. Measured: greens **2/2**, doc twin **18/18**, props
  **4/4** — unchanged pass counts.

### 25.5 Register and the tests

`P-IM-53` (40/24), `P-IM-54` (40/16), `P-SM-16` (36/12), `P-TP-14` (30/5) —
**Σ caps 146 ≤ 400**, **Σ executed 57**; the fourth budget witness is
`tests/props_provider_capability.rs::provider_capability_layer_budget_discipline`.
Witnesses: `tests/provider_capability.rs`, `tests/relate_wire.rs` (the CRUD
boundary), `tests/blind_provider_capability_greens.rs` (the live boot),
`tests/wire_conformance.rs` (V-8.3).

**Delta arithmetic (measured at close-out, `--test-threads=1`).**

- **Full suite: 841 / 0 / 1 → 867 / 0 / 1** — **+26 passed**, 0 failed, 1
  ignored unchanged. The `+26` = `provider_capability` **17** +
  `props_provider_capability` **5** + `blind_provider_capability_greens` **3** +
  `relate_wire`'s CRUD-boundary witness **1**. No test was deleted; four
  existing claims moved in place (the two façade `Degraded` status assertions
  now assert `vector:false` per C-2, and `u10`'s non-finite provider-vector
  wire test now asserts the named 503 instead of the anonymous 502).
- **Moved targets: 301 / 0 / 1 → 302 / 0 / 1** — **+1 passed**, 0 failed, 1
  ignored unchanged (`scripts/test-relate.sh`; the one addition is
  `relate_wire`'s CRUD-boundary witness).

### 25.6 Residuals

1. The in-memory boot's status can still read green over a degenerate provider
   (C-4's stated scope); its writes/uses still refuse through R-1/R-2.
2. R-3's three stated false negatives (§2) stand.
3. ~~A mid-session failure does not flip the status latch (`U6-RESID-1`
   inherited, not claimed closed).~~ **CLOSED by U14 (§26, 2026-12-09):** the
   adapter's provider crossing now sets the `Unreachable` latch on a failed
   embed and clears it on the next success; the `Unusable` cause stays sticky.

## 25. The remaining decisions, enacted (2026-12-09)

The six open decisions were answered by the user; this is the in-force record.

| # | Decision | Enacted by |
|---|---|---|
| 1 | **Land via PR** against `main` — **DONE** | **MERGED 2026-12-09: PR #1, `main` at `bcb5cda`** (`065e83b` is an ancestor; the merged tree is byte-identical to the tested branch, so 867 / 0 / 1 and 302 / 0 / 1 describe `main`). |
| 2 | **`U5-ADV-3`**: a distinct, truthful `Degraded` sentence | **U11** (`6ff5e9e`): `the configured embedding provider is unreachable`; the V-8.2 golden moved, the row closed. |
| 3 | **Plain-mutation change rows**: document the boundary (recommended A) | **This section.** The C-3 invariant is scoped to **wire-reachable mutations**: the 11 CRUD routes and the four checked overrides write their `:Change` row inside the mutation transaction. The plain `create/update/propose/merge_fact`, `add_triple`, `set_reference_state`, `re_sync_embed`, plain community/entity operations and `re_derive_community` are **not** change rows, because no route in the 22-route surface calls them. **Rule for a future route:** the route and its mutation's change row land together (the fold is one transaction, per C-3); until then, the feed makes no claim about them. |
| 4 | **Binary field**: implement the real coarse-to-fine first pass | **U12** (`0d0693f`): the sign-quantized `binary_sig` property, the Hamming pool, the full-cosine re-rank; the honest O(N)-scan cost is recorded in §24.7 (pool-capped, it beats the uncapped second pass but not relate's ANN). |
| 5 | **`U5-ADV-6`**: author the provider-capability contract (B) | **U13a/U13b** (`bff28f3`): R-1 width, R-2 finite/non-zero, R-3 durable-boot probe; the `EmbeddingUnavailable` (FS-13) extension with no new §11 row; the `cannot produce usable embeddings` literal; register rows P-IM-53/54, P-SM-16, P-TP-14 (Σ caps 146 ≤ 400, executed 57); the row closed. |
| 6 | **Test runtime**: accept (recommended A) | **This section.** The 260 s determinism test is dominated by ~211 s of fixture seeding (40 stores × 48 chains); no coverage change, no action until it hurts. The suite is ~10–12 min serial. |

**Residuals that remain open by design** (none is a defect):

1. The in-memory boot does not run the usable-provider probe (C-4 scope: it makes no boot embed call);
   R-1/R-2 still refuse at write/use.
2. R-3's stated false negatives (document-text truncation, near-collapse just under `1−ε`, the in-memory boot).
3. ~~A mid-session `EmbeddingUnavailable` does not flip the status latch (`U6-RESID-1`, inherited).~~
   **CLOSED by U14 (§26, 2026-12-09)** — the runtime reachability latch
   (`Unreachable`, set on a failed embed, cleared on the next success). The
   *other* `U6-RESID-1` instance (provider-identity/model-drift staleness) is a
   different row and stays open; no tracker row is closed by §26.
4. The plain mutations above are change-row-less until their routes exist.
5. The binary coarse pass is a scan, not a signature ANN (a future optimisation, no contract change).
6. The test-fixture seeding cost (decision 6).

## 26. U14 landed (2026-12-09) — the runtime status latch; §25 residual 3 closed

**The status is honest at runtime, additively.** A mid-session
`EmbeddingUnavailable` no longer leaves a green status over a failing vector leg:
the adapter's provider crossing sets the **existing** `Unreachable` latch, and the
next **successful** embed clears it. No new state, no new sentence, no new
variant, no wire byte.

### 26.1 The latch and the clear rule

| fact | boundary | effect |
| --- | --- | --- |
| a provider `embed` fails with `EmbeddingUnavailable` (FS-13: unreachable / refused / timed out) | `RelateStore::embed_with_latch` — the one wrapper every provider call now uses | `set_status_degraded(true)` (the `Unreachable` cause) |
| a provider `embed` **succeeds** | the same wrapper | `set_status_degraded(false)` — **only** this latch |
| the `Unusable` latch (R-3's boot verdict) | untouched | **sticky**: a later success never clears it |
| R-1/R-2 rejection (the provider answered with a width/norm/finite-invalid vector) | the `check_provider_vector` boundary | does **not** move the reachability latch (the provider *is* reachable); the request still refuses with FS-13 |

**The exact clear rule: a successful provider `embed` clears only
`status_degraded`; `status_unusable` is never cleared by request traffic.** The
reason, stated in the commit: `Unusable` is a capability verdict about the
provider's output (R-3), not a statement about the last request, so a request
that happens to embed plausibly must not erase the boot's finding. `Unusable`
still outranks `Unreachable` in `status_last_error`, so with both set the fixed
`cannot produce usable embeddings` sentence wins.

**The three crossings that now carry the latch.** The task's `embed_text` does
not exist in the relate adapter; the provider is called at exactly three sites,
all wrapped:

1. `embed_query` (the `mode=vector` leg and the hybrid dense leg; `hyde`
   included) — now takes the store so it can latch;
2. the served CRUD update's embed loop (`src/relate/wire.rs`);
3. the façade's `PortStore::vector_search` (its own embed site, R-1's fourth
   boundary).

`set_node_embedding` takes a vector, not text — there is no provider call there,
so no latch.

### 26.2 Status projection

- `RelateStore::get_engine_status_with` already derives from the two latches
  (§25.3) — unchanged; with `status_degraded` set it reads `Degraded`,
  `the configured embedding provider is unreachable`, `vector:false`,
  `embedding:true`.
- `PortStore::get_engine_status` now derives its projected state from
  `status_last_error()` (`Degraded` when any cause is set) instead of only its
  boot `EngineState`, so the runtime latch reaches the served `/engine/status`
  (which reads the façade). The C-2 subtraction (`vector: embedding && state !=
  Degraded`) and the `Unusable` precedence are unchanged.
- The façade's readiness **gate** is untouched: a mid-session failure still
  answers the next vector/hybrid request with the named FS-13 error at the
  embedding boundary (the capability spec's stated split between the
  boot-`Degraded` refusal and the mid-session FS-13 arm), never a swallowed
  error and never a 200 over an unembedded query.

**This supersedes one earlier ruling, deliberately and narrowly.**
`provider-capability-spec.md` §7's "no status flip on a mid-session failure" was
the U13b scope ruling; U14's instruction reverses it. The latch stays a **derived
flag** (the `durability`/`status_degraded` shape), never persisted data, and the
read stays a projection of flags — what changes is that request traffic may now
set and clear one of those flags.

### 26.3 What does not move

The boot probe (durable-only, two embeds), R-1/R-2/R-3, the two sentences and
their precedence, V-8.1/V-8.2/V-8.3, the §11 map and `code_table()`, the wire
bytes, the plain-mutation boundary, and the in-memory boot's zero-embed pin.

### 26.4 Tests (three new witnesses; one red run)

| witness | layer | claim |
| --- | --- | --- |
| `mid_session_embed_failure_degrades_then_success_recovers` | `tests/provider_capability.rs` (façade) | fails once then succeeds: the failed request returns `EmbeddingUnavailable`, the status reads `Degraded` / the unreachable literal / `vector:false` / `embedding:true`, and after the success it reads `Ready` again with no cause |
| `a_later_success_does_not_clear_the_unusable_latch` | `tests/provider_capability.rs` (adapter) | with `Unusable` set, a successful embed clears the reachability latch but leaves `Degraded` + the unusable sentence |
| `mid_session_failure_flips_the_wire_status_and_a_success_clears_it` | `tests/relate_wire.rs` (wire) | `GET /engine/status` Ready → a served `ragQuery mode=vector` fails 503 `embedding_unavailable` → status `Degraded`/`vector:false`/`embedding:true`/the unreachable literal → the next query 200 and the status `Ready` with `lastError:null` |

**Red proof:** with `embed_with_latch` shimmed to a pass-through (no latch set),
`mid_session_embed_failure_degrades_then_success_recovers` failed at the
`Degraded` assertion and
`mid_session_failure_flips_the_wire_status_and_a_success_clears_it` failed at the
same assertion (`left: "Ready"`, `right: "Degraded"`), while the control test and
every prior provider-capability test stayed green; restoring the wrapper
returned both targets to green (19 + 4). The sticky-`Unusable` witness is a
control (it is true before and after the change by construction).

### 26.5 Measured totals

- **Full suite: 867 / 0 / 1 → 870 / 0 / 1** — **+3 passed**, 0 failed, 1 ignored
  unchanged, on **59** result lines. The `+3` = two `provider_capability`
  witnesses (19 in that target now) + one `relate_wire` witness (4 in that
  target now).
- **Moved targets: 302 / 0 / 1 → 303 / 0 / 1** (`scripts/test-relate.sh`, the
  same 16 targets) — **+1 passed**, 0 failed, 1 ignored unchanged, the
  `relate_wire` wire witness. (`provider_capability` is a U13b target, not one of
  the 16 moved targets, so its two witnesses move the full suite only.)
- `cargo build`, `cargo clippy --all-targets` and `cargo fmt --check` are clean;
  no leftover processes.

### 26.6 Residuals

1. The in-memory boot's green-over-a-degenerate-provider status (C-4's scope) is
   unchanged; its writes/uses still refuse through R-1/R-2.
2. R-3's three stated false negatives stand.
3. The *provider-identity/model-drift* instance of `U6-RESID-1` is a different
   row and stays open; no tracker row is closed here (neither `docs/pending.md`
   nor `docs/decisions.md` names the status-latch residual, so neither moved).
4. A transient failure between two requests is visible only at the status read
   (the latch), not in the failing request's response beyond its FS-13 error —
   the same observable the contract already pins.

## 27. D-41 landed (2026-12-14) — the width mismatch is named; §25/§26 amended

**A persisted-width mismatch no longer reads as "provider unreachable".** D-41 names
the store/provider width disagreement and keeps it apart from FS-13's reachability
cause. This section amends §25's R-1 outcome row and §26's latch table; the rest of
both sections stands.

### 27.1 The outcome (supersedes §25.1's R-1 cell and §25.2's option-A wording)

| Rule | Boundary | Outcome |
| --- | --- | --- |
| **R-1 width law** | `set_node_embedding`; the served CRUD update's embed loop; `embed_query`; `PortStore::vector_search` | **`StoreError::EmbeddingDimensionMismatch { stored, provider }`** (503 `embedding_dimension_mismatch`, both widths in the `message`) — no write, no ANN scan, no silent empty `Ok` |
| **R-2 finite/non-zero** | the same four sites | unchanged: `EmbeddingUnavailable` (the unusable class) |
| **FS-13 unreachable/refused** | the provider call (`embed_with_latch`) | unchanged: `EmbeddingUnavailable`, the unreachable sentence |

### 27.2 The latch (§26 amended)

`embed_with_latch` flips the **unreachable** latch only on `EmbeddingUnavailable`
(unchanged). The `check_provider_vector` guard raises a **fourth, additive** cause,
`set_status_incompatible(true)`, on a width mismatch: `state:"Degraded"`,
`vector:false`, `embedding:true`, `lastError:"the store's vector width does not
match the provider's"`. Precedence: invalid ontology > width mismatch > unusable >
unreachable. The incompatible cause is **sticky** (the index width is structural; a
later successful embed never clears it), and `embed_with_latch` never sets it (a
mismatch is detected after a successful provider call).

### 27.3 The boot detection

The durable open reads the **persisted** vector index's width from relate's own
catalog — `SHOW INDEXES … RETURN options`, `indexConfig.vector.dimensions`, the
authority the ANN scan enforces — and adopts it as the store's width
(`RelateEngine::dim`). The boot compares it with the provider width measured by
`provider_dimension`; on a mismatch the boot is **served** `Degraded` (the
incompatible latch) rather than refused — the non-vector surface is intact and the
status/error is the diagnosable surface D-41 asks for — and the vector leg refuses
with the named 503. No second width record is written to the graph, so there is no
artifact to drift from the index. A fresh store (no index) or an index without a
recorded dimension uses the caller's width; a failed width probe is not compared
(no fabricated mismatch). The served-path wiring is
`src/bin/gnosis_server.rs` (the `incompatible` branch: set the boot state, then the
latch).

### 27.4 What did not move

The provider probe (durable-only, two embeds), R-2, FS-13's cause and sentence, the
routes, §11's status bytes other than the new row, `ENGINE_ENDPOINTS`, the CRUD and
ontology surfaces, and V-8's body keys. The map/codes/enum counts and the fixed
status-literal set move (22 → 23 and 3 → 4); witnesses are §25.5's list plus the
four `d41_*` cells, `relate_wire`'s named-503 cell and the live durable-reopen cell.
