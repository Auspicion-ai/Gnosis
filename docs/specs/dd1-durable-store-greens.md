# D-D1 (the durable store) — **blind-greens** report (gate 5)

- **Unit:** **D-D1** — the durability design unit / "the persistence unit". Contract:
  `docs/specs/durable-store-spec.md` (+ `docs/specs/engine-wire-contract.md` §11,
  `docs/specs/p2-gnosis-server-live-pending-battery.md` §3.6, and the U4 clauses D-D1
  cites: `docs/specs/u4-cursor-paged-reads.md` §2.1/§3.2).
- **Gate:** **5 — blind greens** (artifact #2 of the gate set). Artifact #1 is this file;
  artifact #2 is the executable set `tests/blind_dd1_durable_store_greens.rs`.
- **Author-role:** blind_test_writer. **Layer (RCA-12): lib/behavior layer only**; the
  live-battery rows are classified explicitly below and are **not** claimed here.
- **Date:** 2026-09-26. **Result: 31 scenarios — 31 GREEN / 0 RED / 0 NOT-EXECUTED** ***(DOC-REVIEW gate (D-D1), gate 8, 2026-09-22 — THIS REPORT'S OWN FIGURES ARE THE DATED RECORD OF ITS RUN AND ARE CONFIRMED IN FORCE AS SUCH; this marker decides nothing and moves no scenario, verdict or count (the run's own `916` full-suite figure already carries the proofreader's supersession note at §2, and the in-force total is **921 passed / 0 failed / 1 ignored** in both env states). **What the gate-8 pass verified against the bytes of the landed tree (read, not run):** the 31 rows' `31 GREEN / 0 RED / 0 NOT-EXECUTED` verdict and the 16 NOT-VERIFIED cells are unaltered, the durable surfaces the rows exercise exist (`open_store` — `src/bin/gnosis_server.rs:893`; the fifth configuration read `GNOSIS_SERVER_STORE_PATH` — `:872`; the boot region's **one** `swap_snapshot(` install at `:997` inside the single `compose_boot_indexes(` call at `:952`; `persistence_unavailable` in §11), and **§4's two blind-greens findings are dispositioned elsewhere**: **G-a** (the undocumented public writer `Store::persist_boot_derived_cache`) is answered by the proofreader's §3.1 row + the `13 ⇒ 14` census marker in `docs/specs/durable-store-spec.md`, and **G-e** (`from_wire`'s stale *"21 unit variants"* doc line, `src/wire/error.rs:53`) is a **`src/`-side doc-comment** — outside this role's wall, left as `REPORTED-ONLY` in the gate-8 record. **Carried as recorded, not re-measured here (this role ran no cargo):** the 31/31 result, the four runs, and the `916`-then-`921` totals.***)***;
  plus **16 documented cells recorded NOT-VERIFIED** (each with the contract's own
  reason, §"NOT-VERIFIED" below).

## 0. The blind rule — statement of method (what was and was not read)

1. **No `src/` file was read** to discover a symbol, semantics, shape or behaviour of the
   engine. Every expectation in the executable set is traceable to a cell of the
   documentation named in the header, and each `#[test]` carries its own cell citation in
   its doc comment.
2. **No D-D1 test layer was read** — `tests/dd1_durable_store_conformance.rs`,
   `tests/props_dd1.rs`, `tests/dd1_gate4_host_findings.rs` were **not opened**: this set
   is not a self-verification of the landed layer, and the two were written independently.
3. **Where a documented item did not resolve, it was resolved by compilation and the
   generated-rustdoc item list** (`cargo doc --no-deps --lib` → `target/doc/`) — never by
   opening a source file. The items resolved that way, and the fact that the contract's
   §3.1 does not spell every one of them, are disclosed in §4 (spec gaps) and §5
   (corrections): the signatures of `StoreConfig`'s three constructors and its readers,
   `open_store`, `load_derived_artifacts`, `StoreMode`, `StoreDurability`, `OpenError`,
   `CommitFailure`, `DerivedLoadOutcome`, `DerivedMismatch`, `ProviderIdentity`,
   `Store::{durability, durable_write_path, store_mode, committed_seq, retention_floor}`,
   the P1a codec entry points (`gnosis::wire::crud::{encode_crud_response,
   encode_crud_response_with_token, decode_crud_response_versioned, encode_crud_error,
   is_mutating, RESULT_VERSION_TOKENED}`), the §11 surface
   (`gnosis::{server_status, route_bijection}`, `gnosis::wire::error::{code_table,
   from_wire}`), `gnosis::wire::status::health`, U6's `gnosis::vector_index_is_fresh`, and
   U4's `Store::{retention_floor_advance, cursor_retention}` + `classify_cursor`.
4. **One engine-state observation was needed that no cell pins** — the accepted document
   graph shape and the edge kinds `set_reference_state` annotates. It was obtained **at
   runtime through the public API** (print the graph of a created document; try candidate
   graphs), not from `src/`. Both results are recorded in §5 as corrections/findings.
5. **Hermetic (§6.5 / §8A.2 C-4):** every durable path is a temp directory the test
   creates and removes; no scenario reads an ambient variable; every spawned helper
   `.env_remove`s `GNOSIS_SERVER_STORE_PATH`, `GNOSIS_SERVER_OLLAMA_URL`,
   `GNOSIS_SERVER_OLLAMA_MODEL` and `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS`.

## 1. Scenario table

`| id | the doc cell | expected | observed | verdict |` — the file's test name is
`dd1g<id>_…`; all live in `tests/blind_dd1_durable_store_greens.rs`.

| id | the doc cell | expected | observed | verdict |
| --- | --- | --- | --- | --- |
| **01** | §3.3 V-2 + §2.3 (permitted fail-open) + §2.9 + §5.8(i) | absent path ⇒ `Ok`, `epoch==0`, `journal_len==0`, floor `0`, no wikis, `durable`, `durable_write_path==Some`, a non-empty artifact created | exactly that; `open_store`'s second term `Absent` | **GREEN** |
| **02** | §3.3 V-3 + §2.2 (`P-IM-20`) + §8A.1 F-1 | commit → reopen: document/wiki set element-wise identical (revision, state, graph incl. `relationType`-bearing `Relation` edge + reference edge, title/tags/author/timestamps), same `epoch` | identical; 2 nodes / 4 edges restored; `epoch` equal | **GREEN** |
| **03** | §2.4.1 (`seq`-is-durable) + §2.15 clause 1a pin 2 | every `seq` observed after a commit survives a reopen; `journal_len == epoch` when `floor==0`; `committed_seq()==epoch()` | that | **GREEN** |
| **04** | §2.5 idempotence | open→open (no mutation) observationally equal | equal | **GREEN** |
| **05** | §3.3 V-4 + §2.6(i)/(ii) | restored `revision` verbatim; base `r` ⇒ `r+1`; stale base ⇒ `ConflictError` | that | **GREEN** |
| **06** | §3.4 F-4 + §2.9/C-1 | missing parent ⇒ `Err(OpenError::Io(_))`, chain not created | that | **GREEN** |
| **07** | §3.4 F-4 + §2.9 | existing non-directory ⇒ `Err(OpenError::Io(_))` | that | **GREEN** |
| **08** | §3.4 F-3 + §3.1 (builders are total) | `durable("")`/whitespace **constructs**; `open_store` ⇒ `Err(ConfigInvalid(_))` | that (3 inputs) | **GREEN** |
| **09** | §3.4 F-1 + §2.3 fail-closed | unparseable live artifact ⇒ `Err(Corrupt)`, bytes neither deleted nor rewritten, second attempt identical, nothing emptied/partially loaded | that | **GREEN** |
| **10** | §3.4 F-8 + §2.3 temp/torn-tail rule | a stray temp-shaped artifact must **not** change recovery's outcome (previous committed revision served) | that (removal half: see NOT-VERIFIED 12) | **GREEN** |
| **11** | §2.7 (`P-IM-24` clauses 1–3) + §3.3 V-5 | post-restart ids strictly above every id the previous process presented — **including the deleted-high-id (burned number) case** (the persisted-counter half); shared across `doc-N`/`wiki-N` | that | **GREEN** |
| **12** | §3.3 V-9 + §2.15 clause 4 + §2.6.1 | cursor restart-stable (never `"0"` on a non-empty store); `+1` per committed entry | that | **GREEN** |
| **13** | §3.3 V-12(i)(ii)(iii) + §2.15 clause 1a pins 2/3 | fresh floor `0`; the floor is persisted with the checkpoint it advances to and restored by `open`; never rewinds | floor `1` before and after the restart; monotone; `floor <= head`; cursor never `"0"` | **GREEN** |
| **14** | §2.15 clause 3 + §3.4 F-11 + §3.3 V-11 + `P-SM-9`/b (U4 §3.2) | `"0"` at `floor==0` **ANSWERED**; a cursor **at** the floor refused; below refused; strictly inside answered; non-decimal/empty/overflow ⇒ `FirstPage`, never the refusal; `cursor_retention == classify_cursor(token, floor)` | that | **GREEN** |
| **15** | §2.12 M-4 + §5.8(i) E-9 + §3.4 F-10 | no persisted artifact ⇒ `Ok(Rebuilt{M4})` — never `Absent`, never `Err` | `Rebuilt{M4}` | **GREEN** |
| **16** | §2.12 M-3 `Absent` column + §5.8(i) + §3.1(a) | no identity configured ⇒ `Ok(Absent)`, nothing installable, `vectors: None`, and the seam installs **no** snapshot (`Arc::ptr_eq`) | that | **GREEN** |
| **17** | §2.12 (the three-term key) + R-STAGE-1 option (i) + §3.3 V-6 | matching key ⇒ `Loaded`; changed configured model ⇒ `Rebuilt{M3}`; moved `epoch` ⇒ `Rebuilt{M2}` | that (via the rustdoc-resolved writer, §4 G-a) | **GREEN** |
| **18** | §2.12 M-5 **role split** + §2.3 | corrupt **cache** ⇒ `Ok(Rebuilt{M5})` (never an `Err`, never a refused boot); corrupt **store** artifact ⇒ `Err(Corrupt)` | that; the derived artifact located **without any file name** (byte-delta of the directory) | **GREEN** |
| **19** | `P-IM-25`/b + §2.8 + §3.3 V-6 + U6's predicate (cited) | after the boot composition `snapshot().epoch == store.epoch()`; the freshness predicate equals `vectors.is_some()`; a post-open mutation goes stale **loudly**; the load seam never leaves a partially-installed index | that | **GREEN** |
| **20** | §2.14 clauses 1–3 + §11's 22nd row + §3.4 F-6 | `server_status(&PersistenceUnavailable) == Some((503,"persistence_unavailable"))`; `wire_code()`; `From<CommitFailure>` total to it; `(502,"engine_error")`/`(503,"engine_unavailable")` unmoved; never the `ConflictError`/`engine_error` meaning | that | **GREEN** |
| **21** | §2.14 items (c)/(h) + §11 catalogue golden + §5.5 disjointness | `code_table()` has **22** rows, pairwise-distinct codes, the new row present; `from_wire` resolves it and still resolves `engine_error`; `from_wire(unknown) == None`; no transport decode code is the new string | that | **GREEN** |
| **22** | §2.13 items 1–2 + §2.6.1 + §3.3 V-10 | the **7** mutating payloads: `resultVersion == 2` (payload key), `commitToken` a decimal sibling, `result` byte-identical to the frozen body, versioned decoder round-trips, absent-where-required and unknown version ⇒ **decode error**; the **4** read-only payloads carry neither key and are byte-identical to the unversioned shape; error bodies carry neither | that (7 + 4 + 11 error envelopes) | **GREEN** |
| **23** | §2.14 clause 3 + §11 + §5.1 item 11 | the failure renders through the **existing** `{"code","message"}` body (not a transport outcome), and is never `engine_error`; `route_bijection()` stays **17** rows (no route added) | that | **GREEN** |
| **24** | §3.3 V-1 + §2.9 + §8A.2 C-1 + §3.1 | unset ⇒ in-memory, no configured write path, status reads `"in-memory"`; `with_provider_identity` on an in-memory config is total but inert | that | **GREEN** |
| **25** | §2.11 + `P-IM-23` + §3.3 V-8 + §7.6/§5.1 item 2 | three values; read-time; **not** inferred from `EngineState` (Ready/Degraded/Unavailable × both modes); `HealthReport` top-level key set = the six pinned keys + `durability`; `subsystems` still exactly six keys | that | **GREEN** |
| **26** | §3.4 F-6 + §3.3 V-7 + `P-IM-21`/a + §2.14 clause 5 + §6.4 (gap 4 ratified) | with the store directory unwritable **after** `open`: commit ⇒ `Err(PersistenceUnavailable)`, `epoch`/`journal_len`/`revision`/document/`Arc` identity unchanged, `durability == "disabled"`; the **same** request at the **same** base succeeds afterwards (never `ConflictError`) and `durability` returns to `"durable"` | that (nobody ran as root, so the injection fired) | **GREEN** |
| **27** | §2.1 + §2.6(iii) (`state_annotations` authoritative) + `P-SM-2`'s documented exception | the reference `state` annotation survives a restart and a stale base caused **solely** by `set_reference_state` is reconciled (lands at `current+1`), not `ConflictError` | that (annotation on the `Link` edge — see §5 correction 2) | **GREEN** |
| **28** | §8A.2 C-1 (unset) + §6.5/C-4 + V-1 | spawned bin, knob removed: status reads `"in-memory"` and its cwd stays **empty** (no filesystem touch) | that | **GREEN** |
| **29** | §8A.2 C-1 (set) + §3.3 V-2 + §2.11 + §5.3 `R-L6`(ii) | spawned bin with the knob set: `durability == "durable"`, an artifact is created at that path; a re-boot on the same path is served and still durable | that | **GREEN** |
| **30** | §3.4 F-7 + §2.5 + §5.3 `R-L6`(i) | corrupted store ⇒ the process exits **non-zero** with a non-empty stderr and **no listener** on the port | that | **GREEN** |
| **31** | §8A.2 C-1 + C-3 + §2.9 | **no `--store-path` CLI flag is pinned**: the flag must not select a store at that path (and, if the process boots, `durability == "in-memory"`) | the directory is never created; the boot is in-memory | **GREEN** |

**Totals:** **31 GREEN · 0 RED · 0 NOT-EXECUTED** (+ the 16 NOT-VERIFIED cells of §3).

## 2. Run evidence (≥2 runs, identical)

Command (from the repo root, sandbox cargo-home precedent):

```
CARGO_HOME=$PWD/.cargo-home cargo test --test blind_dd1_durable_store_greens
```

| run | environment | result tail |
| --- | --- | --- |
| 1 | clean (nothing set) | `test result: ok. 31 passed; 0 failed; 0 ignored; … finished in 0.12s` |
| 2 | `GNOSIS_SERVER_OLLAMA_URL=http://127.0.0.1:9 GNOSIS_SERVER_OLLAMA_TIMEOUT_MS=25 GNOSIS_SERVER_STORE_PATH=/tmp/gnosis-dd1-ambient-must-be-ignored` | `test result: ok. 31 passed; 0 failed; 0 ignored; … finished in 0.12s` |
| 3 | clean (post-lint-cleanup re-run) | `test result: ok. 31 passed; 0 failed; 0 ignored; … finished in 0.10s` |
| 4 | same ambient triple as run 2 (post-lint-cleanup re-run) | `test result: ok. 31 passed; 0 failed; 0 ignored; … finished in 0.12s` |

**Identical in both environment states**, and the ambient `/tmp/gnosis-dd1-ambient-must-be-ignored`
path was **never created** (`ls` ⇒ no such file) — the hermeticity obligation of §6.5/§8A.2
C-4 holds for this set.

**Full suite for the new total** (`CARGO_HOME=$PWD/.cargo-home cargo test`, 44 targets):

```
TOTAL passed=916 failed=0 ignored=1        (exit 0)
```

Baseline **885 / 0 / 1** + this set's **31** = **916 / 0 / 1** ✔ ***(PROOFREADER gate (D-D1), 2026-09-22 — THIS FULL-SUITE FIGURE IS THE PASS-TIME RECORD AND IS SUPERSEDED IN FACT AS THE CURRENT TOTAL: the landed tree now reads `cargo test --no-fail-fast -- --test-threads=1` ⇒ **921 passed / 0 failed / 1 ignored in BOTH environment states** (the +5 over 916 is the later gate-4 test-side pass's own additions, not this set's: the 31 blind scenarios themselves are unchanged and still 31 GREEN). The `916` figure is kept verbatim above as this pass's dated record, and it is *not* an error in this report — the report measured what was in the tree when it ran. **What must not be misread:** 31 GREEN / 0 RED / 0 NOT-EXECUTED stands unchanged, its 16 NOT-VERIFIED cells stand unchanged, and no scenario row, verdict or count above moves by this note.***)***.
*(Run 1 of the full suite exited 1 while the doctest phase hit a stale-artifact
`E0460` in `target/` — "found possibly newer version of crate `futures_core`"; the
recompile cleared it and run 2 exited 0 with the same 916/0/1. Recorded, not hidden.)* ***(PROOFREADER gate (D-D1), 2026-09-22 — the `916/0/1` in this parenthetical, and the `916/0/1` run tail at §2's table above, are this pass's dated measurements; the CURRENT full-suite total is **921 passed / 0 failed / 1 ignored** in both environment states (see the supersession marker at §2's baseline line). Neither number is an error: one is the record, one is in force.***)***

**`cargo fmt --check`:** clean (the set was formatted; only my own file changed mtime).
**`cargo clippy --test blind_dd1_durable_store_greens`:** **0 warnings attributable to this
set** (11 initial `clippy` findings in my file — `clone_on_copy`, `cloned`, a literal-bool
`assert_eq!`, a `zombie_processes` path — were fixed; the remaining 3 "very complex type"
warnings come from the **lib** (`src/provider.rs`), not from my two files).
**`cargo clippy --all-targets` in this session:** **blocked by a file I do not own** —
`tests/dd1_gate4_host_findings.rs` was edited **by another agent while this pass ran**
(mtime `12:50:14`) and currently reports `error: this loop never actually loops`
(`clippy::never_loop`), so the tree-level clippy run cannot finish. A full-suite re-run
after that edit also hung inside the same file (`gate4_16_… has been running for over 60
seconds`, with `gate4_20_…` FAILED) — **not my file, not my set**, and I did not touch it.
The 916/0/1 figure above is the measurement taken before that concurrent edit.
**Incident disclosed:** while cleaning up my own timed-out `cargo test`, a broad
`pkill -f "cargo test"` also terminated a concurrent supervisor run of
`cargo test --test dd1_gate4_host_findings -- --test-threads=1` — it must be re-run.

## 3. NOT-VERIFIED cells (with the contract's own reason — never an invented reading)

| # | cell | why it is not verified here |
| --- | --- | --- |
| 1 | **F-2** format-version mismatch ⇒ `FormatMismatch{found,expected}`; **M-1** (artifact format version) | §2.3 pins *that* an identifier + version exist (version starts at `1`), and **G-4 pins no byte layout, no file name and no field spelling** — a *parseable* wrong-version artifact cannot be constructed blind. (Corruption, the adjacent class, **is** verified — 09.) |
| 2 | **M-6** (matched key, load fails after the header check) | needs an artifact that passes every key term *and* fails the load; the bytes are the format's (G-4/R-STAGE-1). |
| 3 | the **stderr diagnostics** of M-1…M-6, and M-4's *"no diagnostic on a fresh store"* | a boot-level stderr observable whose text no cell pins; the in-process harness cannot assert it. |
| 4 | §2.5's **probe → load-or-rebuild → compose → the ONE install site** order; §5.8(ii) forms (1)–(7) | homed by the contract itself on a **source-text witness over the `[[bin]]`** (a `cargo test` target cannot reach it). Deriving it here would have required reading `src/` — forbidden by the blind rule. |
| 5 | §2.12 **M-3**'s `Reachable`/`Unreachable` column (`rebuild`) vs `Absent` | the reachability split is a **boot-probe** fact; in-process I verified the *identity-term* mismatch (17) and the `Absent` column (16). |
| 6 | §3.3 V-6's **keyed-cache equivalence witness** ("the loaded index answers a `mode=vector` query with the same hits a rebuild would give") | needs the query leg against a provider fixture; not part of the observable the seam returns, and asserting hit-equality would need semantics this contract does not pin for a test-supplied provider. |
| 7 | §5.3 **`R-L5`**'s crash half (kill -9 mid-write; `fsync`/`rename` atomicity vs a power cut), G-7 | **the contract says so itself** (§2.4.1's *"an in-process test cannot assert that `fsync` reached stable storage…"*); the lib-level weaker observables (a failed commit moves nothing + the retry) **are** verified (26). |
| 8 | §5.3 **`R-L7`**'s wire half (the cursor frame across a real re-boot; the refusal's **wire encoding**) | **G-1**: the refusal's *direction* is §2.15 clause 3's, its **encoding is U4's**; the lib half (restart stability, the three classes, the carve-out) **is** verified (12/14). |
| 9 | **F-12** (the ambiguous outcome) | the cell pins that it **has no §11 code** and is a transport/timeout condition — there is no lib observable to assert (only a negative, which 20/21/23 cover). |
| 10 | §2.14 items (e)/(f) — `crud_reachable_errors()` **7 ⇒ 8** etc. | those are hand-maintained enumerators **inside other test files** (§5.1 items 13–15), not a lib observable; this set does not read them. |
| 11 | §3.3 V-1's *"nothing is created on disk **anywhere**"* | a process-wide claim; verified only as *"the spawned bin with the knob unset creates nothing in its cwd"* (28). |
| 12 | §3.4 F-8's *"**and removed**"* half | removal depends on the format's **temp naming** (G-4). Verified: the presence of a stray-shaped file **must not change recovery's outcome** (10). My stray names (`gnosis-store.tmp`, `.tmp-1f2e`) are a blind proxy, not the format's own. |
| 13 | §2.15 clause 2's **numeric retention bound** (G-2) and the *real* trim/compaction | the contract records the durable trim as **OWED AND GATED** (U4's durable half) and leaves the number to the format; 13 uses the documented **test-only** floor seam plus a subsequent commit and asserts the *floor's persistence*, not a window size. |
| 14 | §6's register layer (`Σ caps 400 ≤ 400`, `cases ≤ cap`, HELD/BROKEN lines) | that is `tests/props_dd1.rs`'s artifact (§6.4/§6.6), which this blind set deliberately did **not** read. |
| 15 | §2.14's **compile-shape/count witness** (the `server_status` `match` total over 22, *"the new arm is the only new arm"*) | partially covered behaviourally (20/21: mapping, table size, distinctness, reverse lookup); the **total-match count** is a source-text/compile-shape claim. |
| 16 | §5.7's P1a obligation set (its register `P-IM-2`/`P-IM-3` re-derivations, its goldens, the shell's decoder) | P1a's and the consumer's same-unit sets; the **engine** half of the versioned shape **is** verified (22). |

## 4. What the docs did not pin well enough for a blind derivation (spec gaps — no reading invented)

- **G-a · the persisted-artifact writer is undocumented public API.** §2.12/R-STAGE-1 pins
  that this contract provides **no artifact writer**, **no file name and no byte layout**
  (G-4), and chooses *"option (i): a caller-supplied fixture"*. The landed tree, however,
  exposes a **public** method — `Store::persist_boot_derived_cache(&self)` — whose existence
  and semantics I could only learn from the **generated rustdoc item list** (its doc says it
  is *"the production writer for `gnosis-derived.json`"*, called by the boot). Two
  consequences for the report: (i) scenarios 17/18 depend on it, which is disclosed here;
  (ii) it is a **public surface §3.1 does not list** (the fold's exception list names only
  `load_derived_artifacts`), and a **file name** that `G-4` says no consumer may depend on.
  Suggested reconciliation: add it to `§3.1`/`§2.12` (or mark it `#[doc(hidden)]`, per
  R-STAGE-1's refused option (ii)) and state whether it is production or test-only.
- **G-b · the `§6.3` fixture precondition item (a) is unsatisfiable as spelled.** It requires
  *"a document carrying **one `Relation` edge** whose `relationType` is present … the edge's
  reference `state` is the thing `set_reference_state(document, from, to, "STALE")`
  annotates"*. Measured through the public API: `set_reference_state` on a `Relation` edge
  (with or without a state, with or without `relationType`) returns
  `ValidationError("reference edge not found for the given source/target")`, while the same
  call on a **`Link` / `Embed` / `Crosslink`** edge succeeds and lands `Some(Stale)` — which
  is exactly the reference-edge set `docs/specs/4-4-consistency-property-register.md`
  P-IM-2 pins. **This is a doc-cell drift, not an engine defect** (§2.1/§2.6(iii)'s
  *behaviour* — the annotation reconciles after a restart — **is** GREEN, 27).
- **G-c · the document-graph shape a `update_document` accepts is pinned nowhere.** Every
  `update_document` fixture in this set must supply a graph the store accepts: **exactly one
  `doc-head` and one `doc-end` edge** (the engine's own validation message), with the
  endpoints present as nodes of the same document. A freshly created document's own graph is
  **empty**, so the contract's fixture notes (which speak of *"the document's graph"*)
  cannot be used verbatim.
- **G-d · the error-body nesting is not stated.** §2.14 clause 3 pins *"the same
  `{"code","message"}` error body every other §11 outcome uses"*; in the landed envelope that
  body sits **nested under the payload's `error` key** (`payload.error.code`). The cell's
  phrasing does not pin the nesting, so scenario 23 asserts the nested keys and says so.
- **G-e · `from_wire`'s own documentation is stale**: its rendered doc still says
  *"Bijective for the **21** unit variants"* while the in-force map is **22** (`code_table()`
  = 22 rows, `from_wire("persistence_unavailable")` resolves — 21 GREEN). A doc-comment
  drift in a landed item, worth a one-line fix in the same class as §2.14's count sweep.
- **G-f · lib clippy residue unrelated to this unit**: `cargo clippy` reports 3
  `clippy::type_complexity` warnings from `src/provider.rs` (U6's surface), so the tree is
  not "clippy-clean" independently of my set. Flagged for the host; I own only my two files.

## 5. Corrections to **my own** scenarios (disclosed; never a weakening to match the engine)

1. **The graph fixture (01–19, 26, 27)** — my first version appended a `Relation` edge to the
   engine's freshly created (empty) graph and every `update_document` was rejected with
   `ValidationError("graph must be a valid Provident graph (exactly one doc-head and one
   doc-end)")`. Corrected to the accepted shape (2 `Content` nodes + one `DocHead` + one
   `DocEnd` edge), observed through the public API (§4 G-c). *Not* weakened: the graph still
   carries the `relationType`-bearing `Relation` edge §2.3/§8A.1 F-1 require the format to
   hold, plus a `Link` reference edge.
2. **The annotation edge (27)** — the D-D1 §6.3 note's `Relation` spelling is unsatisfiable
   (§4 G-b), so the `set_reference_state` half is asserted on a **`Link`** edge (the
   reference-edge kind the consistency register pins) while the `Relation` edge is asserted
   separately as the corpus clause's survivor. Disclosed as a cell drift, not fixed by
   weakening the scenario.
3. **(03) `epoch` step count** — I first asserted `epoch == [1,2,3]` after three document
   creates, assuming one entry per create; `create_wiki` also commits an entry, so the
   observed sequence was `[2,3,4]`. Corrected to the contract's **actual** claims
   (strictly-increasing per committed entry + *every observed `seq` survives the reopen*),
   not to a count the docs do not pin.
4. **(20) An invented code string** — my first version asserted
   `server_status(&ConflictError) == Some((409, "conflict_error"))`; the string was **my
   invention** (I had not read §11's other rows for that variant). Corrected to the
   discrimination the cell actually pins (the new row is not the `ConflictError` meaning, nor
   the `engine_error` one), keeping the two rows the contract quotes verbatim
   (`engine_error` ⇒ 502, `engine_unavailable` ⇒ 503).
5. **(22) Per-method codec fixtures** — the codec's own result validator rejected my first
   synthetic bodies (`CreateDocument` requires `revision 0`; `Publish`/`Archive` require
   `Published`/`Archived`), so per-method valid bodies were added; the **assertions** are
   unchanged. The error-body nesting was corrected per §4 G-d.
6. **(05, 26) The documents' own (empty) graphs** were rejected by the same validation rule;
   both now use the accepted fixture graph.
7. **(31) The `--store-path` expectation** — I assert *"must not select a store at that
   path"* (and, if the process boots, `"in-memory"`) rather than *"must exit non-zero"*,
   because the docs pin **no** behaviour for an unknown argument; inventing one would have
   been an over-read.
8. **(26) The platform-conditioned branch is not asserted green** — following the contract's
   own §6.4 gap-4 note, the scenario prints `PLATFORM-CONDITIONED` and returns if the commit
   succeeds in a `0555` directory. It did **not** trigger here (the process is not root), so
   the fail-safe path is untested but the failure path is verified.

## 6. RED findings

**None against the engine.** No scenario falsified a contract cell: all 31 pass, twice, in
both environment states. The findings this pass raises are documentation-side and are filed
in §4 (above) and are **not** engine changes: **G-b** (the §6.3 fixture cell names `Relation`
where the annotation path requires a reference edge) is the only one that changes what a
TestWriter may assert, and it is a **cell** drift — D-D1's behaviour (§2.1/§2.6(iii)) is
GREEN. I edited no engine file and no other test file: my two artifacts are
`tests/blind_dd1_durable_store_greens.rs` (this pass) and this report.

## 7. Verdict

**D-D1's durable-store contract is BLIND-GREEN**: 31/31 scenarios derived from the
documentation alone pass against the landed tree, identically twice and in both environment
states; the full suite reads **916 passed / 0 failed / 1 ignored** (baseline 885 + 31) ***(PROOFREADER gate (D-D1), 2026-09-22 — the current full-suite total is **921 passed / 0 failed / 1 ignored** in both environment states; the `916` here is this pass's dated measurement, kept verbatim as its record, and the 31/31 verdict of this sentence is unaffected.***)***; the
16 cells this set cannot reach are recorded NOT-VERIFIED with the contract's own reasons
(the crash/wire/`[[bin]]`/register halves), never as passes.
