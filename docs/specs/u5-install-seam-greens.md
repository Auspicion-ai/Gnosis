# `U5-INSTALL-SEAM-EPOCH` — the install-seam epoch invariant + the un-park conversion — **BLIND-GREENS report** (gate 5, DOCUMENTATION-DERIVED)

- **Unit:** **`U5-INSTALL-SEAM-EPOCH`** (`docs/specs/u5-install-seam-epoch.md`) — **Lane A**: the
  install-seam epoch invariant enforced inside `compose_boot_indexes` (capture → stamp with the
  **derived** epoch → **verify BEFORE the install** → `Ok(None)` on a mismatch, installing nothing),
  with the bin's `vectors:`/`epoch:` binding byte-identical; **Lane B**: the un-park conversion —
  D-D1's landing gave the bin a **seedable durable store**, so the boot-time build over a pre-bind
  corpus, the build-failure diagnostic and the failed-build status become **spawned-bin
  observations**.
- **Contract used (docs ONLY):** `docs/specs/u5-install-seam-epoch.md` (§0 what the unit is, §1.1
  the five `src/` edits and the one amended `tests/` cell, §1.2 the sixteen non-goals, §2/§2.1 the
  invariant and its scope, §2.2(i)–(iv) the three edits and the store-side rule, §2.3 the four-valued
  return, §2.4 the site-by-site effect, §2.5 the no-CAS posture, §3.1–§3.5 `A-1`…`A-5`, §3.6 the
  load branch's disclosed absence of a behavioural witness, §3.7 where the delta binds, §4.1–§4.6
  the Lane B cell set and its fixtures, §6 the ten forbidden forms, §10 the derivation list, §11 the
  census), plus the clauses it derives from: `docs/specs/durable-store-spec.md` (§2.9/§2.12/§2.11/
  §3.1, and the `compose_boot_indexes` row's `U5-INSTALL-SEAM-EPOCH` rider),
  `docs/specs/p2-gnosis-server.md` (§5.8, §5.9, §9.5.5's `P-IM-15`, §10, §11),
  `docs/specs/engine-wire-contract.md` (§9.1, §12), `docs/specs/p1a-document-crud-wire.md` (§4.1/§4.2,
  §7), `docs/specs/p2-gnosis-server-live-pending-battery.md` (`R-L3`'s un-park record at `:133`, the
  F-1 note at `:133`), `docs/specs/engine-transport-auth-spec.md` (§3.3/§7.3, §4.6), and
  `docs/specs/u6-vector-index-freshness-greens.md`'s dated twin-record re-point.
- **Gate:** **5 — blind-greens.** Artifact #1 is this file; artifact #2 is the executable set
  `tests/blind_u5_install_seam_doc_greens.rs`. **Both were authored and the set was executed by the
  same pass, and the set is DOCUMENTATION-DERIVED** (§0 states what was and was not read).
- **Layer (RCA-12).** **Lane A is lib/behaviour** (the seam driven in-process over an in-memory
  `Arc<Store>` through the public API: the composed index, the store's snapshot **including its `Arc`
  identity and `vectors` term**, the derived flag and the refusal class) **plus the durable-store
  surface** for `A-5`'s persist exclusion; **Lane B is assembled/spawned** (a real `gnosis-server`
  over a **lib-seeded durable store**, asserted on **spawned stderr**, the **status body** and the
  `mode=vector` HTTP head/hits). **No green here is a pure/envelope green**, this repo has **no MCP
  and no GUI surface** (`AGENTS.md` D4), and the `[x]`-discipline of §8.2 governs: **no green at any
  layer proves the invariant — only the pin's own text does**; the reading is *"the observed
  assembly agrees with the pin the text already fixed."*
- **Date:** 2026-09-27. **Result: 14 scenarios — 14 GREEN / 0 RED / 0 NOT-EXECUTED**, plus **7
  documented NOT-VERIFIED cells** (§5), none of them counted in the 14.
- **No RED was found.** Every documented behaviour this set could observe held on the first run and
  on every subsequent run. **One fixture-side correction was needed** (the hit-identity key spelling,
  §6.1); **no expectation was weakened, dropped or relaxed to reach the greens**, and every mutation
  the set's own assertions were tested against reddened the intended scenario (§4.2).

## 0. The blind rule — statement of method (what was and was not read)

1. **No `src/` file was read to decide what to assert** — for any symbol, semantic, body, shape,
   threshold or byte layout. Every expectation in the table is traceable to a documentation cell,
   and each `#[tokio::test]` carries its own clause citation in its doc comment.
2. **No `tests/` file was read for derivation.** In particular **no assertion was copied** from
   `tests/props_u5_install_seam.rs`, `tests/u5_boot_vector_index_conformance.rs`,
   `tests/blind_u5_boot_vector_index_greens.rs` or `tests/blind_u6_vector_index_freshness_greens.rs`.
   That last file **was** opened, for the two things the unit's own contract assigns to it as the
   precedent: the **spawn/HTTP helper shapes** (§4.1 clause 5 cites `Spawned::start`'s strip list and
   its `extra` application; §4.6 cites the `Stub`'s constructor and its `/api/tags`/`/api/embed`
   bodies) and **no `src/` byte** — and the helpers were **re-implemented in this target's own form**
   (own `TcpStream` reader, own stub with a fail-on-*k*-th mode and a request-body drain, own token
   registry). Each `tests/*.rs` file is its own crate, so nothing was imported.
   **Every `archive/reviews/**` gate record for this unit was left unopened.**
3. **The one non-doc input is the generated-rustdoc ITEM LIST** (`target/doc/gnosis/**`, itself
   generated by `cargo doc --no-deps --lib`), used **only to resolve the signatures and the variant
   names needed to compile a call to documented items**: `open_store`,
   `StoreConfig::{durable, with_provider_identity}`, `DerivedLoadOutcome::{Loaded, Rebuilt{class},
   Absent}`, `DerivedMismatch::{M1..M6}`, `StoreDurability::as_str`,
   `compose_boot_indexes`'s landed `Result<Option<VectorIndex>, StoreError>`,
   `Store::{new, epoch, snapshot, durability, set_engine_state, set_embedding_provider,
   persist_boot_derived_cache}`, `RagStore::{create_wiki, create_document, get_document,
   update_document, rag_query, get_engine_status}`, `EngineStatus`, and `RagResultItem`'s field
   list. **`target/doc/src/**` was never opened**, and no rustdoc page's prose was used as an
   *expectation*: the expectations are the contract's cells. Where rustdoc and the docs disagreed,
   the disagreement is a **finding** (§6.1, `RagResultItem`'s wire key spelling), never silently
   resolved.
4. **Hermetic and deterministic:** no network egress (only loopback stubs), no ambient environment
   read (`std::env::var` is never spelled in the target — `std::env::temp_dir` and
   `std::process::id` only, for a per-process temp path), **no sleep-driven race** (§6 form 2: the
   Lane A race is driven by the provider's own in-thread `embed`), no shared state between scenarios
   (each builds its own store/paths), and no wall-clock assertion. Every spawn **removes** the five
   documented configuration forms from the inherited environment and then applies its own (§4.1
   clause 5's strip-then-apply order); every temp path is per-process-unique and removed by the
   scenario.
5. **Needle discipline.** This set adds **no live battery row** (the battery's `§3.6` count is
   machine-asserted at **SEVEN** and is untouched), **no `.len()`-shaped receiver that the `props_a2`
   census classifier reads** (the file carries no `route_bijection`/`ENGINE_ENDPOINTS`/`engine_paths`/
   `crud_paths` receiver at all, and its `.len()` sites have unrelated receivers), and **no new
   `std::env::var(` spelling** that the bin's configuration sweep could read. Measured after the
   runs: the full suite's `props_a2` census probe is still green (§3).

## 1. Scenario table

`E` = the expected value derived from the cell; `O` = what the live tree observed.

| id | the doc cell it derives from | the exact probe | expected | observed | verdict |
| --- | --- | --- | --- | --- | --- |
| `g01` | §4.1 clauses 1–4 (`u5-install-seam-epoch.md:717-777`), §4.1 clause 2's *"a `Loaded` boot on this fixture is a **fixture failure**"* self-check (`:732-734`); `durable-store-spec.md:2539` (C-1, the fifth read) and `:1407` (`DerivedLoadOutcome`) | build the seeder's store through `open_store(StoreConfig::durable(path).with_provider_identity("ollama","stub:latest"))`, seed `create_wiki` → `create_document` → `update_document` (one node carrying `value: Some(_)`), then read `durability()` and reopen the path | `durability == "durable"`; reopen ⇒ `Rebuilt { M-4 }` (the cache-absent class); ≥ 1 embeddable node; the seeded node identity is the fixture's | exact: `durable`; `Rebuilt { M4 }`; 1 embeddable node; identity matches | **GREEN** |
| `g02` | §4.1 clause 2 (`:726-734`), §4.2 (`:779-801`), §4.6's failure SHAPE (`:914-919`) | on that fixture, spawn the bin with the §4.1 clause 5 `extra` set (path + stub URL + model) against a **fail-on-1st-`embed`** stub (body lacking `embeddings`, status kept 200), then `GET /engine/status` and read the dead child's stderr | the boot reaches the **rebuild** path (so the build's embed loop is entered and the k=1 failure fires): the `P-IM-19` marker `gnosis-server: boot vector-index build failed: ` is on **stderr** and the boot serves **200**; the stub is reached ≥ 1 time (read only to make the rebuild path explicit — §4.6: **the stub's own counter is NEVER the assertion**) | marker present; 200; stub reached | **GREEN** |
| `g03` | **`A-1`** §3.1 clauses 1–5 (`:393-445`) + §2.2(iii)/(iv) (`:200-295`) + §3's two preconditions (`:361-391`) | an `Arc<Store>` in-process, `set_embedding_provider` + `set_engine_state(Ready)`, the §9.5.5 corpus recipe, a provider whose **first `embed` commits `create_wiki`** through `RagStore`; drive `compose_boot_indexes(&store, Some(&provider))` | **clause 1 first**: the captured epoch moved (`post > captured`, the mutation committed); **clause 2** `Ok(None)` (pre-fix observable `Ok(Some(..))`); **clause 3** `subsystems.vector == false`; **clause 4** `Err(VectorIndexUnavailable)` ⇒ `server_status == (503,"vector_index_unavailable")`; **clause 5** `Arc::ptr_eq(snapshot_before, store.snapshot())` **true**, `vectors.is_none()`, `epoch()` at the post-mutation value | exact on all five (discard; flag false; FS-14; `Arc`-identical; index-free; epoch unmoved by the discard) | **GREEN** |
| `g04` | **`A-2`** §3.2 clauses 1–5 + its four pinned mutation facts (`:447-529`); §3.3's parameter clause (`:559-571`) | a 2-embeddable-node corpus; a provider whose first `embed` performs **`update_document`'s graph replacement** (`base_revision` read from `get_document` immediately before) keeping exactly one `DocHead` + one `DocEnd` and dropping the first node; drive the seam; then the wiki-scoped `mode=vector` query | clause 1 (epoch delta) first; clause 2 `Ok(None)`; clause 3 **either** FS-14 **or** (defensively) no hit carries the deleted `(documentId, nodeId)` **and** every hit's snippet is non-empty; clause 4 non-vacuity (the document survives, one node remains); clause 5 the store-side rule (`Arc`-identical, `vectors: None`, post-mutation epoch) | clause 1 holds; `Ok(None)`; the query **refuses FS-14** (`Err(VectorIndexUnavailable)`, ⇒ `(503,"vector_index_unavailable")`) — so the defensive arm is not reached, and that fact is recorded in §6.2; document survives with 1 node; `Arc`-identical, index-free | **GREEN** |
| `g05` | **`A-3`** §3.3 clauses 1–5 + its parameter clause + §3 preamble clause 2's **benign** store-provider pin (`:378-387`) | a quiescent seeded store whose **store provider is a constant-vector, non-committing provider**; the epoch pair read **across** the seam call, the identity read next, and the query **last** | clause 1 `Ok(Some(_))` (the capture did not fire spuriously); clause 2 index-bearing and `snapshot.epoch == store.epoch()`; clause 3 the **inverse delta** (`epoch_before == epoch_after`); clause 4 `Arc::ptr_eq(...)` **FALSE** (the install did happen); clause 5 the query is `Ok` with a **non-empty** hit set **including the seeded `(documentId, nodeId)`**, and the composed index carries the seeded node's `Full`-field entry | exact on all five | **GREEN** |
| `g06` | **`A-4`** §3.4 clauses 1–4 (`:576-591`) + §3.7's *"`A-4` asserts NO delta"* (`:703-706`) | a 2-embeddable-node corpus; a provider failing on the *k*-th call for **k = 1 and k = 2**; then the two no-fire boundaries | `Err(EmbeddingUnavailable)` for both k (never `Ok(Some(partial))`, never the shared `Ok(None)`); the previous snapshot `Arc`-identical; the store's epoch unmoved by the build; `subsystems.vector == false`; `None` provider ⇒ `Ok(None)`; all-`Ok` provider ⇒ `Ok(Some(_))` | exact on every clause, both k values | **GREEN** |
| `g07` | **`A-5`** §3.5 clauses 1–4 (`:593-622`, the pinned class `Rebuilt { M-4 }`) + §2.4's persist row (`:323`) | on a temp durable path: seed, drive a **discard** at the seam, assert the store-side rule, call the bin-shaped `persist_boot_derived_cache()`, then **reopen the same path** with `open_store` | `Ok(None)`; `Arc`-identical; `vectors.is_none()`; and the next `open_store` reports **`Rebuilt { M-4 }`** — a **lost** persist, never a false "validated" artifact (pre-fix this reads `Loaded`) | exact: `Rebuilt { M4 }` (**not** `Loaded`) | **GREEN** |
| `g08` | §2.4's persist row in its non-discard direction (`:323`) + §2.2(iv) limb 3 (`:272-287`) | the same durable fixture with a **quiescent** store (the benign provider): drive the seam, assert install, `persist_boot_derived_cache()`, reopen | `Ok(Some(_))`; `vectors.is_some()`; the reopen reports **`Loaded`** — the validated-load path, i.e. `g07`'s contrast (the exclusion is a *lost persist*, not a broken persist) | exact: `Loaded` | **GREEN** |
| `g09` | **`B-1`** §4.2 (`:779-801`); the spawn-1 `extra` set at §4.1 clause 5 (`:757-759`); §4.6's `k = 1` ONLY (`:906-913`) | spawn the bin over the seeded durable store with `GNOSIS_SERVER_STORE_PATH` + `GNOSIS_SERVER_OLLAMA_URL`(stub) + `GNOSIS_SERVER_OLLAMA_MODEL` = the seeder's model, the stub failing the 1st `embed`; read `GET /engine/status`, then the child's stderr | the marker literal is **present** on spawned stderr; the spawn reaches **200** (the boot did not die). **No runtime order is asserted** (withdrawn, `:789-801`) | marker present; 200 | **GREEN** |
| `g10` | **`B-2`** §4.3's field table + both ⚠ blocks (`:803-853`); `p2-gnosis-server.md:3101` (`P-IM-15`'s `EngineStatus` equality); `engine-wire-contract.md:1621` (V-8.2's sentence) | on that **same** failed-build boot, the status body is asserted **element-wise** on the seven pinned fields plus the derived eighth | `state:"Degraded"`; `store/graph/lexical == true`; `vector == false`; **`embedding == true`** (the probe succeeded, so the provider IS wired); `reranker == false`; `lastError == "a non-core subsystem (embedding/reranker) is unavailable"` ***(U11, 2026-12-09 — the living literal is now `the configured embedding provider is unreachable`; this cell is the unit's dated record, see `engine-wire-contract.md` §12 V-8.2's dated amendment.)***; and **`durability == "durable"`** — **derived, NOT copied** (the fixture that reads `"in-memory"` is in-memory-backed; the ⚠ blocks forbid reusing the `wire_conformance.rs:1177`/`e04` **probe-failure** literal, which carries `embedding:false`) | exact on all eight, including `embedding:true` and `durability:"durable"` | **GREEN** |
| `g11` | **`B-3`** §4.4 (`:855-869`); `p2-gnosis-server.md:2054`/`:2061` (the FS-8 row and the pre-READY gate's precedence); the battery's F-1 note (`p2-gnosis-server-live-pending-battery.md:133`) | on that same `Degraded` boot, `POST /rag/query` with the F2 envelope and payload `{"query":"alpha","mode":"vector","topK":10,"wikiId":<seeded>}`, read the **raw head** and the body | **503** and `body["payload"]["code"] == "engine_unavailable"` — **FS-8, never FS-14** (a non-READY store short-circuits before freshness) | 503 + `engine_unavailable` | **GREEN** |
| `g12` | **`B-4`** §4.5 clauses 1–3 (`:871-891`) + §3.3's parameter clause + §6 forms 7/8 | a **second** spawn over a seeded store with an **all-`Ok`** stub: status first, then the `mode=vector` query, then the stderr read | clause 1 `state:"Ready"` **and** `subsystems.vector == true`; clause 2 **200** whose hits **include the seeded `(documentId, nodeId)`** (membership, never a rank or a count; non-empty hit set); clause 3 the marker is **absent** — admissible only because clause 2's positive assertion is carried with it | exact: `Ready`; `vector:true`; 200 with the seeded node among the hits; marker absent | **GREEN** |
| `g13` | §4.1 clause 5's per-spawn `extra` table (`:757-764`) + §4.1 clause 4's *"the cell must not assert `"durable"` over an in-memory fixture"* (`:737-743`) | spawn with the **exact three** `extra` pairs of the spawn-2 row; read the status | `durability == "durable"` (the path reaches the bin through the **existing fifth read**, `GNOSIS_SERVER_STORE_PATH`, and is never a new read), and the `extra` set is exactly three pairs | exact | **GREEN** |
| `g14` | §4.1 clause 5's *"without the URL the bin fabricates no provider at all … `BootProvider::Absent` ⇒ no probe, no provider, no `embed`, no marker, no `Err` branch"* (`:757-759`); §4.4's FS-8/FS-14 split | spawn over the seeded store with **no** provider URL; read status, then the `mode=vector` probe, then stderr | `embedding == false`; `vector == false`; the probe is **503 `engine_unavailable`**; the build marker is **absent** (no build ran) | exact | **GREEN** |

**Totals:** **14 scenarios — 14 GREEN / 0 RED / 0 NOT-EXECUTED**, plus the 7 NOT-VERIFIED cells of §5
(not counted in the 14).

> ***(PROOFREADER gate, 2026-09-27 — THE SCENARIO TABLE'S `u5-install-seam-epoch.md` COORDINATES ARE RE-DERIVED
> HERE, IN ONE PLACE, BECAUSE THE CONTRACT WAS AMENDED IN PLACE AFTER THIS REPORT WAS AUTHORED (the round-3/round-4
> `REVISED IN PLACE (2026-09-27)` pass and the proofreader's own re-derivation of the landed build's coordinates).***
> **The scenario table's clause NAMES and its every expectation, expectation-value and verdict are UNAFFECTED and are
> NOT restated: this marker re-points numbers only, and NO scenario's derivation, probe, expected or observed value
> changes.** The pairs (pre-revision spelling in the table → in-force coordinate in the contract as it now stands),
> each re-measured this pass:
> - **Table's `§4.1 clauses 1–4` `:717-777` → `:772-834`**; **`§4.1 clause 2` `:726-734` → `:781-789`**, and its
>   *"a `Loaded` boot on this fixture is a fixture failure"* self-check **`:732-734` → `:787-789`** (`g01`, `g02`).
> - **`§4.2` `:779-801` → `:835-858`** (`g02`).
> - **`§4.6`'s failure SHAPE `:914-919` → the `k = 1` ONLY paragraph `:974-977`**; the whole of §4.6 is now
>   `:967-1009` (`g02`).
> - **`A-1`/§3.1 clauses 1–5 `:393-445` → `:445-497`**; **§2.2(iii)/(iv) `:200-295` → `:211-367`**; **§3's two
>   preconditions `:361-391` → `:413-444`** (`g03`).
> - **`A-2`/§3.2 clauses 1–5 + its four pinned mutation facts `:447-529` → `:500-583`**; **§3.3's parameter clause
>   `:559-571` → `:612-624`** (`g04`).
> - **§3 preamble clause 2's benign store-provider pin `:378-387` → `:430-439`** (`g05`).
> - **`A-4`/§3.4 clauses 1–4 `:576-591` → `:629-644`**; **§3.7's *"A-4 asserts NO delta"* `:703-706` → `:765-768`**
>   (`g06`).
> - **`A-5`/§3.5 clauses 1–4 `:593-622` → `:646-677`**; **§2.4's persist row `:323` → `:385`** (the row now also
>   carries the re-measured `persist_derived_cache_payload` `:828-832` coordinate) (`g07`, `g08`).
> - **§2.2(iv) limb 3 `:272-287` → `:311-326`** (`g08`).
> - **`B-1`/§4.2 `:779-801` → `:835-858`**; **the spawn-1 `extra` table `:757-759` → `:812-814`**; **§4.6's
>   *"`k = 1` ONLY"* `:906-913` → `:966-973`** (`g09`).
> - **`B-2`/§4.3's field table + both ⚠ blocks `:803-853` → `:876-926`** (`g10`).
> - **`B-3`/§4.4 `:855-869` → `:928-942`** (`g11`).
> - **`B-4`/§4.5 clauses 1–3 `:871-891` → `:944-964`** (`g12`).
> - **the spawn-2 `extra` row `:761-768` → `:816-823`** (`g13`).
> - **§5's NOT-VERIFIED reasons:** `§3.6 :624-662` → **`:678-716`**; **§2.2(iii)'s idempotence bullet `:232-235` →
>   `:243-246`**; **§2.2(iv) limb 2 `:256-269` → `:295-308`**; **§4.2's order withdrawal `:789-801` → `:845-858`**;
>   **`§3.1 :441-445` → `:493-497`**; **`§3.2 :528-529` → `:582-583`**; **§3.2 clause 3's disjunction `:499-504` →
>   `:552-557`**; **§10 item 2 → §10 item 2 (`:1442-1450`) unchanged in KIND.**
> **Two of this report's own claims are CORRECTED rather than re-pointed, and both are corrections to what the report
> reads off the amended contract:**
> **(1) §1's `g04` row and §6.2.** The row reads *"the query **refuses FS-14** … so the defensive arm is not reached"*,
> and §6.2 records the *"phantom-hit assertion inverted … still passed"* mutation as *"exactly what §6 form 6 and §3.6
> warn about"*. The **observation is retained and is re-confirmed against the contract** (on the landed tree the first
> arm of `A-2` clause 3's disjunction fires); what is corrected here is the **attribution**: the disjunction's home is
> **§3.2 clause 3** (its *"either the query refuses FS-14 … or (defensively) no returned hit carries the deleted
> `(documentId, nodeId)` and every returned hit's snippet is non-empty"* form), **§6 form 6** is the
> `Ok(None)`-alone prohibition, and **§3.6** is the load branch's disclosed absence — so §6 form 6 and §3.6 *warn
> about* a different shape than this cell's, and the correct reading is: **the disjunction is the contract's own
> shape (§3.2 clause 3), and the vacuity of its second arm on the landed tree is a fact about the contract's
> disjunction, not a weakened assertion.** **No expectation and no verdict moves** (**`g04` stays GREEN**, and §6.2
> stays a NOTE rather than a finding).
> **(2) §2's `e05` twin record.** It states the pre-revision cell's premise and the dated append at
> `u6-vector-index-freshness-greens.md:286`; **both are correct and re-measured**, and **the appended `B-4` cell it
> does not name is named here: `blind_u6_e05b_the_all_ok_boot_serves_the_seeded_corpus_and_prints_no_marker`
> (`tests/blind_u6_vector_index_freshness_greens.rs:2283-2356`) is the `B-4` half the unit's contract pins in §4.5**
> — so `this set is not that cell and does not modify it` stays true, and the unit's un-park has **three** records
> (the battery's UN-PARK block at `p2-gnosis-server-live-pending-battery.md:569`, the U6 twin record, and the
> `e05`/`e05b` cells), not the two §2 enumerates.***)***

**The executable artifact's manifest** (`tests/blind_u5_install_seam_doc_greens.rs`, **1629 lines**):**14** `#[tokio::test]` scenario fns (`g01`…`g14`) + **15** module-private helpers — the fixture
providers (`MutatingProvider`, `FailAtProvider`), the corpus seeder (`seed_corpus`), the durable
seeder + its self-check (`seed_durable`, `assert_cache_absent`), the token registry
(`register_token`, `token_for`, `read_hand_over_line`), the raw HTTP reader (`http_request`,
`http_request_opt`, `body_json`, `envelope`, `vector_query_body`, `hit_set`, `drive_seam`,
`vector_opts`, `node_debug`, `document_debug`, `unique_path`, `spawn_extra`) and the loopback stub
(`Stub::start`, `serve_stub`). ***(PROOFREADER gate, 2026-09-27 — THIS MANIFEST IS RE-MEASURED AND HOLDS
EXACTLY: the file is **1629 lines**, it carries exactly **14** `#[tokio::test]` scenario fns (`g01` `:833` …
`g14` `:1596`) and exactly **15** module-private helper *fns* beside the four types (`Http` `:496`,
`Seeded` `:397`, `Spawned` `:608`, `Stub` `:695`) — `seed_corpus` `:268`, `vector_opts` `:345`, `drive_seam`
`:362`, `node_debug` `:372`, `document_debug` `:376`, `unique_path` `:386`, `seed_durable` `:405`,
`assert_cache_absent` `:433`, `register_token` `:452`, `token_for` `:459`, `read_hand_over_line` `:472`,
`http_request` `:502`, `http_request_opt` `:508`, `body_json` `:549`, `envelope` `:555`,
`vector_query_body` `:565`, `hit_set` `:583`, `spawn_extra` `:813`, `serve_stub` `:750`. **Disclosed, not a
defect: the manifest's "15" is not the file's total helper count — besides the fifteen helpers it enumerates, the
file also carries four helper **types** with their `impl` blocks (`Http` `:496`, `Seeded` `:397`, `Spawned` `:608`
with `impl Drop` `:680`, `Stub` `:695` with `impl Drop` `:743`) and the two fixture providers'
`impl EmbeddingProvider` blocks (`:139`, `:240`) — none of which the manifest claims to count, and **no figure of
this set depends on the count**.***)***

### 1.1 Layer statement (so nothing is credited twice)

- **Lane A (lib/behaviour):** `g03`, `g04`, `g05`, `g06` — an in-memory `Arc<Store>` driven
  through the public API; the seam called in-process; the observable is the seam's returned value,
  the store's `snapshot()` (its **identity** and its `vectors` term), the derived flag (`get_engine_status`),
  and the refusal class (`server_status`). **`g03`/`g04` are the two discard cells whose pre-fix
  reading is `Ok(Some(..))` with a fresh index-bearing snapshot.**
- **Lane A on the durable surface:** `g07`, `g08` — the persist exclusion and its contrast, asserted
  **only** through the public API's values (`vectors.is_none()` and the next `open_store`'s
  `DerivedLoadOutcome`), **never** by a file name or a layout (G-4).
- **Lane B (assembled/spawned):** `g09`, `g10`, `g11`, `g12`, `g13`, `g14` — six spawns (three over
  a **seeded** durable store with a stub, one over the same with **no** provider URL, and the
  fixture-level `extra`-set probe); asserted on **spawned stderr**, the **status body**, and the
  **raw HTTP head** plus the response body's hit identities.
- **Fixture self-checks:** `g01`, `g02` — they exist so a red Lane B cell is **discriminated** as a
  fixture failure (a `Loaded` boot where the fixture demands a rebuild) rather than read as a defect
  finding (§4.1 clause 2; the battery's `R-L3` park reason).
- **Not this set's layer, by the contract's own assignment:** the load branch's **discard and
  ordering** (`P-TP-12`, source-text; §3.6 — **no behavioural witness exists**, and §10 item 2
  forbids writing one), the register's own rows (`P-IM-50`/`P-IM-51`/`P-SM-14`/`P-TP-12` are the
  landed property layer's), and every `#[ignore]`d/NOT-DERIVABLE cell of U6's set.

## 2. The `e05` twin record (read, not written)

`docs/specs/u6-vector-index-freshness-greens.md`'s `e05` row — the U6 set's *"NOT DERIVABLE"*
spawned-stderr half — carries a **dated append** (`:286`) that supersedes it in fact: the
`#[ignore]` is deleted, the body is replaced, and its old reason (*"the landed bin boots an empty
in-memory store, so a spawn makes zero `embed` calls"*) is **false since D-D1's landing**. **This set
is not that cell and does not modify it**: `g09`/`g10`/`g11` re-derive the same two Lane B
observables **independently from `u5-install-seam-epoch.md` §4.2/§4.3/§4.4** (the unit's own
contract), so the un-park is witnessed **twice**, from two different documents, by two different
authors. The battery's `R-L3` (iii)/(v) un-park record
(`docs/specs/p2-gnosis-server-live-pending-battery.md:569`) is the third record; **this set adds no
live battery row** (the count stays SEVEN).

## 3. Run evidence

**Command (the report's own set):**
`cargo test --test blind_u5_install_seam_doc_greens -- --test-threads=1`

```
running 14 tests
test g01_the_seeded_durable_store_is_cache_absent_with_an_embeddable_corpus ... ok
test g02_the_absent_cache_forces_a_rebuild_so_the_first_embed_is_reached ... ok
test g03_a1_mid_build_write_is_discarded_and_installs_nothing ... ok
test g04_a2_mid_build_node_delete_is_discarded_with_no_phantom_hit ... ok
test g05_a3_the_no_race_control_installs_and_serves_the_seeded_node ... ok
test g06_a4_a_failed_build_publishes_nothing_and_the_two_boundaries_hold ... ok
test g07_a5_a_raced_boot_loses_the_persist_and_never_writes_a_validated_artifact ... ok
test g08_the_persist_row_in_reverse_a_non_discard_boot_validates_on_the_next_open ... ok
test g09_b1_the_build_failure_marker_is_on_spawned_stderr_and_the_boot_serves ... ok
test g10_b2_the_failed_build_status_is_degraded_with_the_provider_still_wired ... ok
test g11_b3_the_failed_build_boot_refuses_fs8_never_fs14 ... ok
test g12_b4_the_successful_build_serves_hits_from_the_pre_bind_corpus_without_the_marker ... ok
test g13_the_spawn_extra_set_carries_the_path_and_the_seeders_own_model ... ok
test g14_a_provider_free_spawn_has_no_build_and_refuses_fs8 ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
```

**Hermeticity runs** (identical results in every state; the ambient store path was **never created**):

| run | environment | result |
| --- | --- | --- |
| 1 | clean, `-- --test-threads=1` | `14 passed; 0 failed; 0 ignored` |
| 2 | `GNOSIS_SERVER_OLLAMA_URL=http://127.0.0.1:9 GNOSIS_SERVER_OLLAMA_MODEL=ambient GNOSIS_SERVER_OLLAMA_TIMEOUT_MS=42 GNOSIS_SERVER_STORE_PATH=/tmp/gnosis-u5ise-ambient-must-be-ignored`, serial | identical |
| 3 | clean, in the full suite (parallel harness default) | identical |
| 4 | clean, serial, after `rustfmt` | identical |

`ls -d /tmp/gnosis-u5ise-ambient-must-be-ignored` ⇒ **No such file or directory** (the spawn helper
strips the fifth read and then applies its own path). After each run `ls -d /tmp/gnosis-u5ise*`
returns **nothing** — every scenario removes its own temp store.

**Full suite** (`cargo test --no-fail-fast -- --test-threads=1`):

```
targets: 61 · passed: 1158 · failed: 0 · ignored: 0
```

**Baseline (measured, not inferred):** the same command with this set's target **temporarily moved
out of `tests/`** ⇒ **60 targets · 1144 passed · 0 failed · 0 ignored**. This set's **14** scenarios
therefore take the tree from **1144 / 0 / 0** to **1158 / 0 / 0**, with **no target reddening** —
including `props_a2`'s `P-TP-9` census probe (`9 passed`), `props_gnosis_server`'s U5/U6 rows,
`dd1_gate4_host_findings`'s per-file `.swap_snapshot(` census (`23 passed`) and `props_dd1`'s seam
rows (`9 passed`). **No `#[ignore]` survives anywhere in the suite** (the U6 `e05` un-park landed
before this pass; the ignored count is `0` in both states).

**Trio hygiene:** `cargo fmt --check` ⇒ **exit 0, no diffs**; `cargo clippy --all-targets` ⇒
**exit 0, 0 warnings**; `cargo build --bin gnosis-server` clean.

## 4. Falsifiability (the greens were tested against mutation, not asserted)

### 4.1 What the set was checked against

Fourteen single-value mutations were applied to a **scratch copy** of the target (the repo file was
restored byte-for-byte afterwards; the mutation script lived under `/tmp`). **Thirteen reddened the
intended scenario on the intended clause**, which is the evidence that these greens are falsifiable
rather than vacuous:

| mutation | scenario | outcome |
| --- | --- | --- |
| the marker assertion forced false | `g09` | FAILED |
| the FS-8 code expectation changed to `vector_index_unavailable` | `g11` | FAILED |
| `embedding` expected `false` (the probe-failure literal) | `g10` | FAILED |
| the hit assertion pointed at a non-existent identity | `g12` | FAILED |
| the epoch-delta direction inverted | `g03` | FAILED |
| the `Arc::ptr_eq`-on-discard assertion inverted | `g03` | FAILED |
| the inverse (no-race) epoch delta perturbed by `+1` | `g05` | FAILED |
| `A-5`'s expected class changed to `Loaded` | `g07` | FAILED |
| `A-4`'s all-`Ok` boundary changed to `Ok(None)` | `g06` | FAILED |
| `A-4`'s `None` boundary changed to `Ok(Some)` | `g06` | FAILED |
| `A-1`'s refusal class changed to `EngineUnavailable` | `g03` | FAILED |
| `B-4`'s marker-absence assertion inverted | `g12` | FAILED |
| the phantom-hit assertion inverted (positive instead of negative) | `g04` | **still passed — see §6.2** |

### 4.2 The one mutation that did not redden, and why that is not a hole

`g04`'s clause 3 is a **disjunction** (`§3.2 :499-504`: *"**either** the query refuses FS-14 … **or**
(defensively) no returned hit carries the deleted `(documentId, nodeId)` and every returned hit's
snippet is non-empty"*). On the landed tree the **first** arm always fires (a discard leaves
`vectors: None`, so a READY store refuses FS-14), so **the defensive arm is never visited**, and
inverting it cannot redden the cell. That is exactly what §6 form 6 and §3.6 warn about — the
disjunction is the *contract's* shape, not this set's invention. The live observation is recorded
where it belongs (the cell's own doc comment and §1's table), and **no assertion was changed to make
the arm reachable**.

## 5. NOT-VERIFIED cells (with the contract's own reason)

1. **The load branch's DISCARD and its verify-before-install ORDERING — no behavioural witness.**
   *Reason (the contract's own):* §3.6 (`:624-662`) — the branch's window (the M-2 read at
   `:1365` → the install/return) contains an `fs::read`, a `serde_json::from_slice` and a
   per-vector rebuild and **no provider call**, so there is **no injectable point**, and a
   sleep-driven concurrent race is a **forbidden form** (§6 form 2). §10 item 2 forbids writing the
   cell. **This set writes none**, and nothing in it is evidence for that ordering; the branch's
   **happy path** is witnessed elsewhere (`dd1_gate4_host_findings` `:833-839`,
   `props_dd1` `:3574-3612`), which is a different claim.
2. **The `P-TP-12` source-text witness (limbs 1–4).** *Reason:* `P-TP-12` is the register's own
   **source-text** row (§5.1, §8.1's *"Source-text layer (shape only)"*), it proves **shape and no
   behaviour**, and it may never carry a freshness claim (§6 form 3). It is **not** this set's to
   write, and a claim of code shape read from `src/` would have broken this gate's blinding rule.
   **Acknowledged and not attempted.**
3. **The discard's SILENCE — no new diagnostic spelling, no `Err`, no wire code.** *Reason:* §2.2(iii)'s
   idempotence bullet (`:232-235`) and §6 form 10 make the discard **silent**, and the only *observable*
   form of that silence would be a source-text once-only marker pin (`d05`'s, `:1510-1522`), which
   this set may not read or duplicate. What **is** verified here is the positive half: the two boots
   that **do** produce a diagnostic produce exactly the pinned literal and no other line on this
   path (`g09`, `g14`), and the two refusing outcomes carry only the pinned §11 classes (`g11`, `g14`).
4. **The in-process embedding cache's state across a discard (`EmbeddingCache::load_entries`).**
   *Reason (the contract's own):* §2.2(iv) limb 2 (`:256-269`) — **demoted by round-3 critique 2 /
   RCA-12 to a NON-EXECUTED ARGUMENT**: the cache is a **private** field whose only whole-contents
   reader `entries()` is `pub(crate)`, and the value a discarded install would load is the store's
   **own** cache, so the claim has no falsifiable instrument at its declared layer. **No cell asserts
   it, and none is required.**
5. **The runtime ORDER of the marker line and the status evidence.** *Reason (the contract's own):*
   §4.2 (`:789-801`) — `Spawned::start` pipes **stdout** (the hand-over token) and redirects
   **stderr** to a file, while `/engine/status` is an HTTP body: the two things the withdrawn claim
   tried to order arrive on **different channels**. The order pin stays **source-text only** (`d05`),
   and **`B-1` asserts presence and service and asserts no order**.
6. **FS-14 `vector_index_unavailable` observed through a *live bin* on a READY store.** *Reason (the
   battery's own, `:133`):* post-U5 the bin produces **exactly one** READY boot — the `Reachable`
   one — and that boot **always** installs an index (an empty index included), so **no boot of this
   bin reaches `vectors: None` while READY**; the mapping's live home is structurally empty and its
   home is the lib-level instance. **This set therefore observes FS-14 at the lib seam only
   (`g03`, `g04`) and observes FS-8 on every non-READY spawn (`g11`, `g14`)** — the same split §4.4
   pins. The *raced-boot* FS-14 (the unit's own consequence) is a **lib** observable here, never a
   live one; §2.5 item 2 explains why (the `Arc<Store>` is not shared with any mutator before
   `router(store)`).
7. **The `A-1`/`A-2` pre-fix RED reading.** *Reason:* the tree under test already carries the fix, so
   the contract's *"`A-1` is RED today"* / *"`A-2` is RED today"* stage readings (`§3.1 :441-445`,
   `§3.2 :528-529`) describe the **pre-fix** tree and cannot be reproduced here. This set asserts the
   **post-fix** consequence chain, and it is honest about the direction: the same cells that would
   have returned `Ok(Some(..))` with a fresh index-bearing snapshot now return `Ok(None)` with an
   `Arc`-identical, index-free snapshot.

## 6. Corrections and findings

### 6.1 The one correction this pass made (fixture-side, disclosed)

**`g12`'s hit-identity read failed on the first run** with `observed [("", "")]`, because the
`RagResultItem` wire body emitted by the landed bin reads **`"document_id"`/`"node_id"`**:

```json
{"query":"alpha","results":[{"document_id":"doc-1","node_id":"n1","score":1.0,"snippet":"alpha",
 "source":"Local","parent":null,"stale":null}],"engine":"gnosis","citations":[],
 "trace":{"Vector":{"mode":"Vector","engine":"gnosis","top_k":10,"source":"Local"}},"blocked_by":null}
```

The contract's wire comment writes the same item as `{documentId, nodeId, …}` — `p2 §7.5`'s battery
cell cites that camelCase spelling too, while `docs/specs/engine-wire-contract.md`'s `RagResult`
sketch uses `citations: [{documentId, nodeId}]`. **The correction is the fixture's, not the
expectation's:** the helper now accepts **either** spelling, and the expected *value* — the seeded
`(documentId, nodeId)` identity — is unchanged. **This is a documentation-vs-landing spelling
divergence in a field name outside this unit's surface** (`RagResultItem`'s serde keys are F2/U6
territory, and the unit's own scope is the install seam), so it is **reported, not repaired** here:
it is a doc-drift finding for the pass that owns that wire cell.

### 6.2 Note (not a finding): `g04`'s defensive arm is unreachable on the landed tree

See §4.2. The cell's disjunction is the contract's own shape; the refusal arm fires, so the
"no phantom hit" arm is vacuous **by the contract's design**, not by a weakened assertion. Recorded
so no reader counts `g04` as evidence for the phantom-hit arm.

### 6.3 Cross-checks the unit's contract asks a reader to make (all hold, from the docs and the observations)

- **The bin moved no byte** (§2.4's bin row): the live `B-4` boot reads `vector:true` **without** a
  post-boot mutation, and the boot's own re-stamp is therefore **true rather than false** — the
  re-stamp's truth is *derived* here from the predicate's equality, never asserted from source text
  (§6 form 3).
- **The scope discipline** (`§1.2`, `§11`): this set adds **no route**, **no** configuration read,
  **no** battery row, **no** register row, and no new diagnostic spelling. The bin's closed
  configuration set is **used** at its fifth form (`GNOSIS_SERVER_STORE_PATH`) and never extended.
- **The register is not touched:** `P-IM-50`/`P-IM-51`/`P-SM-14`/`P-TP-12` are the landed property
  layer's own (`tests/props_u5_install_seam.rs`, `6 passed` in the suite run above); this set claims
  **no** `Property-id`, **no** `strat:` id, **no** cap and adds **no** row.

## 7. What a blind reader could not derive (spec gaps — no reading invented)

1. **The hit item's wire key spelling.** §3.3's parameter clause and §4.5 clause 2 pin the *identity*
   of a hit and the membership form, but the item's key names are stated two ways across the cited
   documents (`documentId` in the prose/frozen-type comments, `document_id` in the landed body). A
   blind live probe must therefore accept both. *Ask:* pin the RagResult item's keys once, in the
   document that owns the F2 codec, and re-point the cells that cite the other spelling.
2. **`StoreConfig::with_provider_identity`'s provider-kind value.** The docs pin the constructor's
   **arity** (`with_provider_identity(kind, model)`) and the identity is documented as
   *"(ollama, model)"*, but a blind seeder must guess that the kind string is the literal
   `"ollama"` rather than, say, the provider URL. The guess is inert on this fixture (§4.1 clause 5:
   the cache is **absent**, so the M-3 term is never evaluated — that clause's own reason), so it is
   a **driving detail**, not an expectation — but a future cell that plants an artifact would need
   the kind pinned.
3. **The `Loaded`-vs-`Rebuilt` observable on a spawned boot.** The Lane B fixture's self-check is
   *"a `Loaded` boot on this fixture is a fixture failure"* (§4.1 clause 2), but the **bin** does not
   expose the outcome on the wire: `GET /engine/status` carries no load-outcome field. This set
   therefore discriminates a rebuild from a vacuous `Loaded` **behaviourally** (a fail-on-1st-`embed`
   stub produces the marker only if the build ran: `g02`, `g09`) and via `open_store` in-process
   (`g01`, `g07`, `g08`) — which is exactly the discriminator §4.1 clause 2 and §11's Lane B
   today-status row name. *Ask:* if a later unit wants the boot's load outcome on the wire, that is
   a new §11/HealthReport surface and owes its own decision row.
4. **The `durability` value is derived and is not part of the seven-field pin.** §4.3's ⚠ block
   states this carefully, and this set asserts it as the eighth term (`g10`, `g13`) — but a blind
   reader had to read *two* ⚠ blocks to learn that the element-wise pin is seven fields and that
   `durability` must **not** be copied from the in-memory fixture. No reading was invented; the
   reading is the second ⚠ block's.

## 8. Coverage statement and what remains out of scope

- **This set is a verification layer, not a register:** it claims no `Property-id`, no `strat:` id,
  no cap, and adds no row; it does not edit `src/`, any other `tests/` file, the battery, the
  trackers or `Cargo.toml`.
- **Deliberately out of scope:** the load-branch discard/ordering and `P-TP-12` (§5 items 1–2), the
  cache-state limb (§5 item 4), the withdrawn runtime-order claim (§5 item 5), the live
  READY-index-free FS-14 mapping (§5 item 6), the pre-fix red readings (§5 item 7), the
  runtime rebuild/refresh vehicle (**withdrawn**, §1.2 item 1 — no cell here may be read as one),
  `U5-ADV-2`'s bound, `U5-ADV-3`'s golden, `U5-ADV-5`'s lock policy, `P-9`'s non-finite-score path,
  and every MCP/GUI parity surface (this repo has none — D4 lives at the Astrographer shell).
- **The honest reading of this report:** *the observed assembly agrees with the pin the unit's text
  already fixed.* **No green at any layer here proves the invariant; only the pin's own wording
  does** (§8.2's `[x]`-discipline, in kind).
