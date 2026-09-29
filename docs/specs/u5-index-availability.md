# `U5-INDEX-AVAILABILITY` — the operator-triggered re-derivation + the availability repair route — behavior contract (typed §5.x register + the three-layer cell set)

- **Unit:** **`U5-INDEX-AVAILABILITY`** — a **repair** unit with **no change-triggered vehicle**: **one new
  crate-root item** beside `compose_boot_indexes` in `src/store/durable.rs`, re-exported at `src/lib.rs`; **one
  in-unit persist leg** through the existing **crate-private** machinery; **one POST-only operator route**
  (`POST /engine/maintenance`) with **its own handler**, **outside** the boot region and **outside** `fn router(`'s
  counted `.route(` span; **a census amendment** (13 class-1 sites + 3 coupled classifier edits + a second
  route-count/class obligation set); **one new live battery row** (`R-L11`) with its four machine-asserted homes; and
  a **docs rider set**. **No new `StoreError` variant, no new §11 row, no new configuration read, no new
  `EngineSubsystems`/`HealthReport` field, no second install site, no new dependency.**
- **Authority (gate 1 — CLOSED, `APPROVE-WITH-CONDITIONS` for this unit):**
  **`archive/reviews/2026-09-27-u5-index-availability-gate1-stage4-change-analysis.md`** (**the GATE-1 VERDICT
  RECORD, and this file's obligation list's authority**) — its §1 verdict and the **nine conditions C1–C9**
  (`:158-167`), §2.1 the MOVED `src/` set (M1–M6), §2.1a the **settled 13-site class-1 roster**, §2.1b the
  route-count constants and case counts (N1–N10) plus the three path-name sweeps and the wider token set, §2.2 the
  `tests/` set and the VERIFIED-UNMOVED set, §2.3 the docs riders (D1–D10), §3 the red-set shape R-1…R-8 and the
  **four added forbidden instruments (#11–#14)**, §4 the obligation adjudication (items 1–12, incl. the
  `docs/decisions.md` boundary at item 10 and the `U5-ADV-2` status-word finding at item 9), §5 the register/PBT
  obligations (the reservation `P-IM-52…`/`P-SM-15`/`P-TP-13`, the caps arithmetic, the zero-row exemption, the
  not-triggered user-flow-audit gate), that record's §6 the SEMANTICS block (zero-row dossier, empty open-semantics
  list), §7 the cost, §8 the safety-rule audit (a)–(e), §9 the layer statement and the open items.
  The **closed unit's** contract is the second authority —
  **`docs/specs/u5-install-seam-epoch.md`**: §2.2's capture/build/verify-before-install/install and §2.2(iv)'s
  store-side rule, §2.3's **four-valued seam** (the `Ok(None)` fourth cause), §3's `A-1`…`A-5`, §5's register
  conventions (pinned seed, caps vs executed, the budget witness), that file's §6 — the **ten forbidden assertion
  forms** carried into this file's §10.3 as forms 1–10 — and §8's
  layer statement. Its close record is `docs/specs/u5-install-seam-greens.md` and
  `docs/specs/u5-install-seam-live-report.md`. **Where this file's reading differs from a figure in the stage-4
  record, the difference is printed in place and this file's printed enumeration governs.**
- **Status of the unit:** **SPEC AUTHORED — NOT AUTHORIZED.** Gate 1 is closed; **a passing spec gate makes the
  unit *delegable*, never *authorized*** — the user's go-ahead for its **code** is separately owed (`AGENTS.md`
  §"Autonomy after the spec gate"). **No red set may be derived from this file before that go-ahead is given.**
  ***(GATE-8 LANDED-STATE MARKER, 2026-09-27 (documentation review, gate 8) — THE STATUS WORD ABOVE IS THE
  PRE-LANDING RECORD AND IS KEPT VERBATIM; **IN FORCE THE UNIT IS AUTHORIZED AND LANDED-GREEN, AND GATES 3–8 HAVE
  RUN.** The authoritative record is `docs/next-steps.md` §DONE's `U5-INDEX-AVAILABILITY` row (the first data row
  of that table), and the landed state measured this pass is: the entry point `src/store/durable.rs:1572`
  (re-exported `src/lib.rs:193-197`, the identifier on `:194`), the row `src/server.rs:125` (the table's **22nd**),
  the handler `src/bin/gnosis_server.rs:87` defined before `fn parse_port` (`:139`), and the **19th** `.route(` at
  `:1079`. A reader must take no figure, status word or "next action" line from the pre-landing sentences this
  file keeps; the landed coordinates the file's own §1.1/§8.3/§8.4 need are enumerated in **§1.5** below.***)***
- **The one-paragraph statement of the defect this unit closes.** `U6`'s epoch-equality predicate
  (`src/store/mod.rs:951-953`, consulted at the flag site `:6082`, at the two explicit refusing legs `:6178` and
  `:7015`, and at the fusion site `:7101-7105` with its refuse suppressed) made the stale index **honest and
  loud**, and the closed unit made the install seam's stamp **the derived epoch**. What survives is a **capacity**
  residual: the only production install is the boot's (`src/bin/gnosis_server.rs:1227`) and
  `build_boot_vector_index`'s only production call site is the boot's (`src/store/durable.rs:1506`), so **after any
  committed post-boot mutation** the store's `epoch()` moves past the installed snapshot's stamp, the predicate is
  false, `subsystems.vector` reads **`false`**, and a `mode=vector` request is refused **FS-14 (503
  `vector_index_unavailable`)** **for the whole life of the process** — because the repair vehicle is
  **withdrawn**. This unit adds the **operator-triggered** repair: a running server re-derives and installs its index
  on demand, under the closed unit's own epoch discipline, and persists it under the **captured** epoch so the next
  boot can take the validated-load path.

---

## 0. What this unit is, in one paragraph

One new lib-visible step function (defined beside `compose_boot_indexes`, re-exported at the crate root) runs the
closed unit's own order **in its own body** — the entry point takes its **OWN capture** (`let derived_epoch =
store.epoch();` immediately before the build call) → **builds directly** (`build_boot_vector_index`) → **re-reads and
verifies** against that capture → **installs** through the existing private install function → and then persists the
just-installed index through the existing crate-private writer under the **captured** epoch, skipping the write
whenever the store has moved. **The seam's load branch is NOT reachable from the runtime entry point at all** (§3.2).
One POST-only operator route, with no body and its own handler, calls that entry point and maps its outcome to
**existing** statuses only (200 / 503 `vector_index_unavailable` (FS-14) / 503 `engine_unavailable` (FS-8) / 503 `embedding_unavailable`). ***(ROUND-8 REMAND, 2026-09-27 — round-7/8 validity MUST-FIX, applied by the supervisor: **the route's 503 `code` DIFFERS BY AXIS and this is now the single rule.** On the **EPOCH axis** the store is `Ready`, so the leg is `Err(StoreError::VectorIndexUnavailable)` ⇒ **`(503, "vector_index_unavailable")` (FS-14)**; on the **ENGINE-STATE axis** the store is not `Ready`, so the pre-READY gate (`src/store/mod.rs:5940-5942`) fires **first** and the leg is `Err(StoreError::EngineUnavailable)` ⇒ **`(503, "engine_unavailable")` (FS-8)** — which is what `R-C12`'s corrected pins (§6.12 steps 1/3/4) assert, with `tests/blind_u5_install_seam_doc_greens.rs:1458-1491` and `tests/blind_u6_vector_index_freshness_greens.rs:1892-1963` (`B-3`) as the landed precedents. **The route's status set is therefore THREE existing codes** — 200 / 503 `vector_index_unavailable` / 503 `engine_unavailable` (— plus 503 `embedding_unavailable` for a build `Err`) — every one an existing §11 row, so **no new row and no new variant** are owed. A handler must **not** discriminate by axis or cause: it renders whatever `server_status(&e)` returns for the error its own leg produced.***)***  **Everything else is
a census amendment, a live battery row and a docs rider set.** **No change-triggered maintenance, no incremental
build, no background task, and no second install site is added** (§1.2).

> ***(SPEC-GATE ROUND 2 (2026-09-27) — THE RUNTIME PATH BUILDS DIRECTLY; THE DELEGATION SHAPE IS SUPERSEDED AND THIS
> PARAGRAPH IS ITS DATED RECORD.*** The round-1 gate (both legs) found that routing the runtime repair through
> `compose_boot_indexes` admits the seam's **LOAD branch** (`src/store/durable.rs:1476-1494`): `load_validated_cache`
> binds the epoch at `:1372`, compares at `:1373`, and — after the caller's check at `:1486` returns — **installs a
> PRE-EXISTING index at `:1492`**, so that read→check→install window carries **no capture of its own** and a mutation
> committing inside it is invisible to the predicate while the served snapshot's content is older than the corpus.
> In force, from this marker: **the entry point takes its own capture, builds directly, verifies against that capture,
> installs through the pinned private function and persists under the captured epoch; the load branch is unreachable
> from it** (§3.1's pinned shape, §3.2's clause). The install-**site** census is unmoved by either shape. **The
> round-1 *"it delegates to the seam"* sentences are superseded IN PLACE by §3.2's printed clause rather than deleted**
> — §3.2 is where the delegation is re-stated as what it now is: **the install, and only the install**.)***

---

## 1. What this unit owns — and, in terms, what it does NOT

### 1.1 Owned — the complete surface, in `file:line` terms

**A · `src/store/durable.rs` — the new entry point (M1), defined BESIDE `compose_boot_indexes` (`:1465-1529`), after
it — and it BUILDS DIRECTLY (round-2 repair; see the marker under §0).** Its shape is pinned; the spelling is the
Implementer's (§3.1). It **reads the store's wired provider once** (`store.embedding_provider()`,
`src/store/mod.rs:2824-2826`) and then, **on the direct-build shape**:

1. **CAPTURES its own derived epoch — `let derived_epoch = store.epoch();`, IMMEDIATELY BEFORE the build call** (the
   `let`-binding, not a call, is what §5.2 `P-TP-13` limb 4 traces);
2. **BUILDS DIRECTLY:** calls `build_boot_vector_index(store, provider)` (`src/store/mod.rs:7942-7987`) — the same
   build the seam's rebuild branch calls at `src/store/durable.rs:1506`, byte-unchanged, **with no config
   reconstruction and no cache read**;
3. **RE-READS AND VERIFIES against its OWN capture:** `store.epoch() != derived_epoch` ⇒ return `Ok(false)`
   **without installing**, **without persisting** and **without any diagnostic** (the seam's own `:1513-1515`
   arm, restated);
4. **INSTALLS through the existing private install function** — `store.install_validated_cache(vectors, embedding_cache,
   derived_epoch)` (`src/store/durable.rs:1789-1802`), which owns the file's **only** `.swap_snapshot(` occurrence
   (`:1798`). ***(GATE-8 LANDED-COORDINATE RE-POINT, 2026-09-27 — the `1789-1802`/`1798` pair is the pre-landing read
   and is kept as its dated record; **in force the private install fn is `src/store/durable.rs:1876-1889` and its
   `.swap_snapshot(` call is `:1885`** (measured this pass: `grep -n '\.swap_snapshot(' src/store/durable.rs` ⇒
   exactly one occurrence, `:1885`). The census is UNMOVED — the file's count stays **1**.***)*** **This call is the ONE piece the entry point takes from the seam; nothing else of the seam is used.**
   *(The `embedding_cache` term is taken from the store's live `embedding_cache.read().map(|c| c.entries())`, the
   seam's own `:1521-1525` spelling; on this unit's fixtures that cache is **EMPTY** — see §10.3 form 17.)*
5. **PERSISTS (M2) under the CAPTURED epoch** by calling **the payload-taking writer**
   `persist_derived_cache_payload(derived_epoch, identity, vectors, embedding_cache)` (`:815-872`, crate-private),
   where **the epoch argument is `derived_epoch` — the same identifier step 3 compared against** — and where
   `identity` is `store.provider_identity()`;
6. maps `Some(_)` ⇒ **installed** (`Ok(true)`), `None` ⇒ **nothing installed** (`Ok(false)`, the no-provider cause,
   `src/store/mod.rs:7947-7949`), `Err(e)` ⇒ `Err(e)` (the build's `Err`, `StoreError::EmbeddingUnavailable`).

**The LOAD BRANCH IS NOT REACHABLE FROM THE RUNTIME ENTRY POINT AT ALL, and this is a clause rather than a
consequence of taste.** Nothing in the entry point's body calls `compose_boot_indexes`, `load_validated_cache` or
`open_store`; the only route to `src/store/durable.rs:1476-1494` is through `compose_boot_indexes`, which the entry
point does not call. What the entry point **delegates** is exactly **one thing: the install, through
`install_validated_cache` — never the seam**. **It must NOT re-implement the load/validate path and must NOT read the
derived cache.** The consequence is the pin (C1): the file's `.swap_snapshot(` count stays **1** — the occurrence inside
`install_validated_cache` at `src/store/durable.rs:1798` — **gate-8 re-point: in force `:1885`** (§1.5(A)) — so the census at
`tests/dd1_gate4_host_findings.rs:2088-2092` (`count(include_str!("../src/store/durable.rs"), ".swap_snapshot(") == 1`)
is **UNMOVED**. *(Stage-4 §1 item 1 is the ground: the census counts the **file**, not the function; any second call
of that function inside `durable.rs` makes the count 2 and reddens `gate4_surface_guard`. The region-scoped sibling
`tests/props_u5_install_seam.rs:2813-2862` is scoped to `fn compose_boot_indexes(` and asserts `installs.len() >= 2`
**within that one function** — also UNMOVED.)*

| # | artifact | `file:line` (read this pass) | the edit |
| --- | --- | --- | --- |
| **M1** | the new crate-root step function | defined **after** `compose_boot_indexes` (`:1465-1529`) in `src/store/durable.rs` | **the DIRECT-BUILD entry point of §3** (own capture → `build_boot_vector_index` → own verify → `install_validated_cache` → the payload-taking persist); ≈ 35–70 lines with its doc comment; **no new `Store` method**, so `durable-store-spec.md:1430`'s *"the `Store` gains **no** method"* clause stays true. **`compose_boot_indexes(` occurs ZERO times in its region** (the load branch is unreachable — §3.2 clause 1) |
| **M2** | the **persist leg** | the crate-private pair: `persist_derived_cache_payload` `:815-872` (its `corpus_epoch: epoch` term `:861`, its `vectors.is_none()` guard `:828-832`) and `persist_derived_cache` `:874-884` (its snapshot read `:877`); the boot's own caller `:892-895` | **new, additive, crate-private code inside `durable.rs`**, called **after** the install and **only while the store still sits at the captured epoch** (§2.2). **`persist_boot_derived_cache()`'s signature is UNTOUCHED** (`:892-895`; named as a landed `pub fn` at `docs/specs/durable-store-spec.md:1411`), and the floor-advance seam's second caller (`src/store/durable.rs:1109`) is untouched |
| **M3** | `src/lib.rs` — the re-export | the durable re-export block `:188-191` (`compose_boot_indexes, load_derived_artifacts, open_store, …`), whose own comment block is `:178-187` ***(GATE-8 LANDED-COORDINATE RE-POINT, 2026-09-27 — the pre-landing pair is kept as the dated record; **in force the `pub use` block is `src/lib.rs:193-197` (the identifier `rebuild_vector_index` on `:194`) and its M3 comment marker is `:188-192`.** The item is lib-visible and `gnosis::rebuild_vector_index` resolves.***)*** | the new item joins that list (the `load_derived_artifacts` precedent stated in the block's own comment). One new **lib-visible** item (§3.4) |
| **M4** | `src/server.rs` — `route_bijection()` | the table `:86-118`; its doc comment `:69-85` ***(GATE-8 LANDED-COORDINATE RE-POINT, 2026-09-27 — the pre-landing span is kept as the dated record; **in force the table is `src/server.rs:86-126`** (`pub fn route_bijection()` opens at `:86`, the row block runs `:87-125`, `]` closes at `:126`), the doc comment is unmoved at `:69-85`, and the unit's row is `:125`. The table's **22** rows are the landed count; its own doc comment still prints the **21**-row arithmetic — see **F1** in §1.5.***)*** | **one row APPENDED** after `("POST /graph/facts/merge", "merge_facts_handler")` (`:117`): **`("POST /engine/maintenance", "engine_maintenance_handler")`**. The table is `&'static [(&'static str, &'static str)]` — **no fixed-size type to move**; the four `blind_a2` position assertions (`tests/blind_a2_override_routes_greens.rs:211-232`) address rows **17..21** by index and stay valid (append-only) |
| **M5** | `src/bin/gnosis_server.rs` — the **handler** | the file's first item is `type AppState = Arc<Store>;` at `:61`; `fn parse_port` at `:65` ***(GATE-8 LANDED-COORDINATE RE-POINT, 2026-09-27 — the pre-landing `:65` is kept as the dated record; **in force `fn parse_port` is `src/bin/gnosis_server.rs:139`**, because THIS ROW'S OWN M5 ITEM (the handler + its 75-line doc comment, `:63-135`) shifted it. `type AppState = Arc<Store>;` at `:61` is unmoved.***)*** | a new `async fn engine_maintenance_handler(State(store): State<AppState>) -> Response` **defined BEFORE `fn parse_port` (`:65` — **gate-8 re-point: in force `:139`**, see §1.5's coordinate map)** — **the ONLY conforming position** (§4.2 item 1). *(The former alternative "after `fn router` (`:999`)" is **STRUCK** — round-2 validity finding 4: `boot_region` runs `find("fn parse_port")` … `find("TcpListener::bind")` (`tests/dd1_gate4_host_findings.rs:556-560`) and `TcpListener::bind` is at `src/bin/gnosis_server.rs:1292` — **gate-8 re-point: in force `:1374`**, so an item after `fn router` is **inside** the region, and the region also contains the bin's own `std::env::var` reads (`:66`), which a region-scoped no-`std::env::` check would then fail on unrelated text.)* POST-only, no body, no path/query parameters; the outcome maps to the three **existing** statuses of §4.5 |
| **M6** | `src/bin/gnosis_server.rs` — the route registration | `fn router` `:968-999`, its `.route(` run `:970-997` ***(GATE-8 LANDED-COORDINATE RE-POINT, 2026-09-27 — the pre-landing pair is kept as the dated record; **in force `fn router` opens at `src/bin/gnosis_server.rs:1042` and its `.route(` run is `:1044-1079`**, the unit's registration being the **19th** at `:1079` — the count is measured, not inferred: `grep -c '\.route('` over the `fn router` region returns **19**.***)*** | **one `.route(` added inside `fn router(`** — a **19th** — `.route("/engine/maintenance", post(engine_maintenance_handler))`, carrying its own distinct handler name. **The four count pins and the case pins move with it** (§4.5, §8) |

**B · The census amendment (the `tests/` half).** The 13 class-1 sites, the three coupled classifier edits, the
route-count constants and case counts, the sixth request-encoding class, the fixed-size probe array, and the
route-surface closure rosters are enumerated **exhaustively** in **§8.2**, each with `file:line` and its class.

**C · The live battery row `R-L11`** — its criteria (§7.1), its **SIX machine-asserted/docs homes** (§8.4, printed as
**`6 = 4 + 1 + 1`**: stage-4's four machine-asserted homes + the register-constant home + the docs/battery home — this
cross-reference carried the round-1 *"four"* which §8.4's own table overrode; **reconciled here in round 4, NOTE (d)**),
and its reserved-row verification (§7.2).

**D · The docs rider set** — `docs/pending.md` (`:98`, `:105`), `docs/defects.md` (`:104`, `:105`),
`docs/specs/durable-store-spec.md` (`:645-649`, `:1432`), `docs/specs/p2-gnosis-server.md` §5.2 (`:852-889`),
`docs/specs/engine-wire-contract.md` §14 (the new **`§14.6`** clause), the live battery
(`docs/specs/p2-gnosis-server-live-pending-battery.md`), and **one new `docs/decisions.md` ACTIVE row**. Each is
pinned in **§8.5**.

**E · The unit's own tracker row and its DONE row are the documentation-review gate's (gate 8)** — this file carries
their **content** (§10.1).

### 1.2 Not owned — the non-goals, each with its protecting instrument

1. **The repair heals ONE cause, and only that one.** The route repairs the **`{Ready, provider wired, epoch moved}`**
   cause. A **failed boot build** (`Degraded`, the `boot_wiring(BootProvider::Unreachable, …)` arm at
   `src/bin/gnosis_server.rs:1223`) and an **absent or unreachable provider** (`:1222`, `:1224`) stay **FS-8** for the
   process's life: **the route does not re-derive engine state, does not re-probe the provider, and does not re-run
   the boot wiring.** **The two shapes are named separately here (round-8): an **UNWIRED** boot returns the not-installed outcome (`Ok(false)`, `Absent`/`Unreachable`) and the route answers `engine_unavailable` (FS-8); a **WIRED-BUT-FAILED-BUILD** `Degraded` boot is `R-C12`'s fixture — the entry point returns `Ok(true)` (a repair it can perform) and the route answers `engine_unavailable` (FS-8) from the §4.6(3) leg.** ***(ROUND-8 REMAND (cont.), 2026-09-27 — by-axis rule: the code follows the leg that refused.***)***  On those boots the entry point returns the not-installed outcome (no wired provider) and the
   route answers 503 **`engine_unavailable` (FS-8)** ***(ROUND-8 REMAND, 2026-09-27 — the route code on a non-`Ready` store is `engine_unavailable` (FS-8), because the pre-READY gate (`src/store/mod.rs:5940-5942`) fires before the freshness leg; `vector_index_unavailable` (FS-14) is the `Ready`-store spelling.***)***  — **never** a fabricated 200 and never a state change.
2. **No cap, no budget, no deadline (`U5-ADV-2` stays a residual, and its wording is reconciled).** The unit adds
   **no** node cap, **no** total budget, **no** deadline and **no** new configuration read. **The bin's closed
   configuration set stays FIVE** (`--port`/`std::env::args()` at the `fn parse_port` read; `GNOSIS_SERVER_OLLAMA_URL`,
   `GNOSIS_SERVER_OLLAMA_MODEL`, `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS`, `GNOSIS_SERVER_STORE_PATH`; the closure witness is
   `P-TP-6`, the closed-set amendment record is `docs/specs/durable-store-spec.md` §5.2 item 2 and
   `docs/decisions.md`'s `GNOSIS-SERVER-TIMEOUT-KNOB` rider). **The route reads STORE STATE (`embedding_provider()`),
   never configuration.** **Status-word reconciliation, stated by name because the brief and the row disagree
   (C7):** `docs/defects.md:105` heads `U5-ADV-2` with the status **`OPEN`** and it **stays `OPEN`**; the brief's
   *"`U5-ADV-2` stays `ACCEPTED`"* reading matches the **residual-acceptance family** (`docs/specs/p2-gnosis-server.md`
   §9.5.6's residual (i)), **not the row's word**, and **changing the row's word is a user/supervisor call, not a docs
   rider** (stage-4 §4 item 9's adjudication, carried verbatim).
3. **No CAS and no single-flight guard** (C7). §5.4 states the concurrency posture as a **decline**.
4. **No background task, no timer, no thread and no writer actor** (`src/store/mod.rs:2675`: *"No background task,
   timer, thread or writer-actor exists"*). `WRITER-ACTOR-JOURNAL` (`docs/decisions.md:111`) stays **held**; the route
   is synchronous request-path work.
5. **No second install site.** `.swap_snapshot(` per file stays `durable.rs` **1** / `src/bin/gnosis_server.rs` **1** /
   `src/bin/gnosis_eval.rs` **1** / `src/store/mod.rs` **0** (`tests/dd1_gate4_host_findings.rs:2088-2110`).
6. **No change-triggered maintenance, no incremental/partial index, no lazy build** — `D-D1` Q3's denied option
   **(C)** (`docs/specs/durable-store-spec.md:645-649`, *"the fold does not grant Q3 option (C)"* / *"pins no
   rebuild-on-change vehicle, no incremental/partial index, and no new `swap_snapshot` call site"*) is **NOT
   REOPENED**. **THIS IS A FULL REBUILD — said by name, because the withdrawn-vehicle history is a dated record:
   `U5-INSTALL-SEAM-EPOCH` §1.2 item 1 withdrew the runtime rebuild/refresh vehicle, and this unit does NOT reinstate
   it.** What lands is an **operator-triggered** re-derivation of the same full-build shape the boot already runs; the
   change-triggered vehicle stays withdrawn and the maintenance park (`docs/pending.md`'s GR-3 row, whose
   writer-actor conjunct alone remains) is untouched. *(C8's rider makes `durable-store-spec.md:645-649` say
   exactly this, because its present sentence would otherwise read as a flat prohibition the landed tree contradicts.)*
7. **No new `StoreError` variant, no new §11 row, no new wire code, no golden move.** Both outcome codes the route
   reuses are **existing** (`src/server.rs:34-35`: `EmbeddingUnavailable ⇒ 503`, `VectorIndexUnavailable ⇒ 503`);
   `server_status`/`code_table()` stay at **22** rows.
8. **No new configuration read, no config-file layer, no `Cargo.toml` change, no new dependency.**
9. **No new `EngineSubsystems` key and no new `HealthReport` field** — `subsystems.vector` is **derived** from the
   predicate at the read-time site (`src/store/mod.rs:6082`) and the route **writes no flag mask**.
10. **No new diagnostic spelling.** The discard is **silent** (§2.3); `P-IM-19`'s marker literal and its once-only pin
    (`src/bin/gnosis_server.rs:1190`) are untouched; the route emits **no** stderr line.
11. **No `Store` method is added, and `install_validated_cache`/`load_validated_cache`/`ValidatedCache` stay private**
    (`src/store/durable.rs:1296-1310`, `:1316-1400`, `:1789-1802`).
12. **`lexical` is out of scope** (`docs/specs/u5-install-seam-epoch.md` §2.1 item 4), and the **hybrid
    empty-vector-leg** posture at `src/store/mod.rs:7101-7105` is **preserved, not moved** (§6.9's fusion-tail cell).
13. **`U5-ADV-4`'s boot diagnostic, `U5-ADV-5`'s lock-policy class, `P-9`'s foundation ownership, `U5-ADV-3`'s golden
    move and the `T1–T10` TestWriter obligation are NOT taken** (`docs/defects.md:106`-`:110`; the closed unit's §1.2
    items 3–5, 14).
14. **A WIRED-BUT-UNUSABLE PROVIDER IS OUT OF SCOPE BY NAME — `U5-ADV-6` (round 2, critique NOTE 11).** A provider
    that **is wired** (so `embedding_provider()` is `Some`) but returns **zero-length or constant "garbage" vectors**
    yields, through this route exactly as through the boot, `vector: true` + **200** + **non-empty hits over an index
    that cannot discriminate** — because nothing in this unit pins the **served index's vector CONTENT**: the build
    takes the provider's returned length as authoritative and normalises nothing (`src/store/mod.rs:7972-7976`), and
    this unit's fixture is a **constant-vector stub** (`[1.0,0.0,0.0]`). **The class is NAMED and filed rather than
    silently inherited:** its residual id is **`U5-ADV-6`**, it is **not** fixed here, it carries **no cell of this
    unit**, and its closing trigger is a unit that owns vector-content validation (a provider-capability or
    index-quality contract) — **a new residual row is owed in `docs/defects.md` beside `U5-ADV-2` by the same rider
    that records the widening (§8.5 item 3).** **No cell may claim otherwise.**
15. **The unit's own `## OPEN` status word and its DONE row are gate 8's**, not this pass's.

### 1.3 The declared surface (STEP 0's declared-surface field, carried forward)

The surface is **wholly in-repo and already defined**: the entry point (new, §3), `compose_boot_indexes`
(`src/store/durable.rs:1465-1529`), `build_boot_vector_index` (`src/store/mod.rs:7942-7987`),
`epoch`/`snapshot`/`swap_snapshot` (`:2377`, `:2782`, `:2789`), `vector_index_is_fresh` (`:951-953`),
`embedding_provider` (`:2824-2826`), `StoreError`/`server_status` (`src/server.rs:19-49`), `route_bijection`
(`:86-118`), the private persist trio (`src/store/durable.rs:815-895`), and the landed vocabulary `subsystems.vector`,
`mode=vector`, `vector_index_unavailable` (FS-14), `embedding_unavailable` (FS-13), `engine_unavailable` (FS-8).
**Zero externally-sourced identifiers** — and **the dossier is therefore zero-row**, with the rationale of stage-4 §6
(no file is written; the only correction stage 4 made to stage 3's surface list — that `embedding_provider()` and the
persisted-cache trio are part of it — is carried here).

### 1.4 The DISCLOSED WIDENING (this unit's own, and it must be recorded where the residual is)

**A loopback caller holding the boot's transport token can drive an unbounded `n`-sequential-`embed` corpus walk on
the request path, concurrently.** The build's walk materialises the whole corpus and issues **exactly one `embed`
call per embeddable node, strictly sequential** (`src/store/mod.rs:7957-7967`, `:7972-7985`); before this unit that
walk was reachable only pre-bind (the boot's own), and `AUTH`'s layer now gates it behind the per-boot token. **The
widening is therefore: (i) the walk becomes reachable on a served process, after the bind; (ii) N concurrent calls can
run N corpus walks in parallel (`n²` embeds in the worst case); (iii) no cap, budget or deadline bounds either
(the non-goal at §1.2 item 2).** The widening is **DISCLOSED, NOT FIXED**: `docs/defects.md:105`'s `U5-ADV-2` row
gains the widening rider by name (§8.5 item 3), its status word is left to the supervisor (§1.2 item 2), and the cost
is accepted here as `U5-ADV-2`'s already-filed class rather than as a new defect.

### 1.5 GATE-8 LANDED-STATE RECONCILIATION (2026-09-27) — the coordinate map, and the gate artifacts' actual state

***(Documentation review, gate 8. Every figure below was measured this pass with `grep`/`read` over the landed tree;
no `src/` or `tests/` byte was edited by this pass. This section is ADDITIVE: it re-points nothing in place by itself
— the re-points live at their own sites (§1.1 step 4, the M-table, §8.3, §8.4) and the map here is their single
lookup. Where a pre-landing coordinate is superseded it is kept as the dated record at its site, never deleted.)***

**(A) The landed sites (M1–M6), measured.** `M1` `rebuild_vector_index` `src/store/durable.rs:1572` (body `:1572-1616`,
defined after `compose_boot_indexes` `:1465-1529`) ✔; `M2` the private persist leg `:815-872` / `:874-884` / the boot
caller `:892-895` (its `corpus_epoch: epoch` term `:861`, the `vectors.is_none()` guard `:828-832`, the sibling's
snapshot read `:877`) ✔ **all four unmoved**; `M3` `src/lib.rs:193-197` (identifier on `:194`) **re-pointed**; `M4`
`src/server.rs:86-126`, row 22 at `:125` **re-pointed**; `M5` the handler **landed at `src/bin/gnosis_server.rs:87`**
(`async fn engine_maintenance_handler(State(store): State<AppState>) -> Response`, its doc comment `:63-86`, before
`fn parse_port` `:139`) **re-pointed**; `M6` the **19th** `.route(` at `:1079` inside `fn router` `:1042` (run
`:1044-1079`) **re-pointed**. The load branch is **unreachable from the entry point**: `compose_boot_indexes(`
occurs **0** times in `:1572-1616`, and the file's `.swap_snapshot(` count is **1** (only `:1885`, inside
`install_validated_cache`) — both measured.

**(B) The `src/bin/gnosis_server.rs` coordinate delta is `+82`, and THIS UNIT'S OWN M5 ITEM IS ITS CAUSE.** The
handler block (`:63-135`) was inserted above `fn parse_port`, so every bin coordinate in this file that sits at or
below it is stale by exactly `+82`. The mapping, for the coordinates this file prints (pre-landing ⇒ in force):
`:1123` `open_store` ⇒ **`:1205`** · `:1181-1182` the load seam + composition ⇒ **`:1263-1264`** · `:1189-1191` the
build-failure marker ⇒ **`:1271-1273`** · `:1209-1227` the composition + the one swap ⇒ **`:1291-1309`** ·
`:1219-1226` the boot-wiring arms ⇒ **`:1301-1308`** · `:1222` (probe) ⇒ **`:1224`-region, `:1222-1233`** · `:1223`
the failed-`Reachable` arm ⇒ **`:1305`** · `:1224` the `Absent` arm ⇒ **`:1306`** · `:1236` the boot's persist call ⇒
**`:1318`** · `:1237-1238` (the wired provider set) ⇒ **`:1319-1320`** · `:1240` the `EngineState` application ⇒
**`:1322`** · `:1263` `router(store)` ⇒ **`:1345`** · `:1287` (the `AUTH` hand-over line) ⇒ **`:1369`-region**.
**Two bin coordinates are NOT `+82` and are re-pointed by measurement, not by the delta:** `fn parse_port` `:65` ⇒
**`:139`** (shifted by the handler *including* its doc comment) and `TcpListener::bind` `:1292` ⇒ **`:1374`**.
**One more, outside the bin:** `transport_error_response` (§4.4's `src/bin/gnosis_server.rs:556-567`) ⇒ **`:630-643`**.

**(C) The census, measured at its machine-asserted homes (the landed counts, not the edit targets).**
`TOTAL_ROWS 22` (`tests/props_auth.rs:442`), `NON_EXEMPT_ROWS 21` (`:443`), `ROUTER_ROUTE_CALLS 19` (`:446`),
`DISTINCT_PATHS 19` (`:452`); the case pin **42** (`:1172`); the same four constants in
`tests/auth_transport_conformance.rs` `:178`/`:179`/`:185`/`:193` plus the **sixth** class `CLASS_MAINTENANCE = 1`
(`:212`) and the identity assertion `:1140-1149`; the fixed-size probe array `[(&str, &str); 22]`
(`tests/blind_u4_cursor_paged_reads_greens.rs:1941`) with its length expression **`17 + 5`** (`:1917`, `:1996`);
the census figure `EXPECTED_CLASS1 = 13` (`tests/props_u5_index_availability.rs:1131`) with `13 + 9 = 22`; the
register's caps `[50, 48, 30]` and executed `[6, 5, 4]` with `U5IA_CAP_TOTAL = 128`, `U5IA_EXECUTED_TOTAL = 15`
(`:152-169`); the `AUTH` cap amendment `[51, 40, 45, 75, 46, 40, 55]`, `AUTH_EXECUTED_TOTAL = 191`
(`tests/props_auth.rs:334`, `:3739`). **Every count this file prints is therefore in force**; the `:394`/`:395`/
`:398`/`:404`-class coordinates of §8.3's N1 are **edit targets, not landed homes** — the landed homes are the lines
in this clause.

**(D) The battery's homes, measured.** `docs/specs/p2-gnosis-server-live-pending-battery.md` carries the **EIGHT**
reading and the arithmetic at `:198` and the `R-L11` row at `:224` (§8.4 home 6) ✔; the machine-asserted siblings
moved as the landing re-pointed them — `tests/blind_auth_transport_greens.rs:1824` (the row-presence assertion),
`:1830-1836`-region (`"1 + 7 = 8"` at `:1834`), `:1838` (the id list) ; `tests/blind_a2_override_routes_greens.rs`
`:1891`/`:2003`/`:2020`; `tests/props_sse_response_surface.rs:250-253` (**`EIGHT`** in the constant's own string at
`:252`). The `SEVEN ⇒ EIGHT` move is complete on all six printed homes.

**(E) THE GATE ARTIFACTS, AS THEY ACTUALLY STAND — stated because a reader would otherwise assume them.**
**(i) The blind set is the LIVE TARGET ONLY.** `tests/blind_u5_index_availability_greens.rs` exists (1657 lines,
**10 test cells** — `r_c1` ×3, `r_c2`, `r_c3`, `r_c4`, `r_c8`, `r_c9`, `r_c11`, `r_c12` — and **zero `#[ignore]`**),
but this unit has **no `docs/specs/u5-index-availability-greens.md`**: the sibling `docs/specs/u5-install-seam-greens.md`
was not replicated, so **there is no prose gate-5 artifact for this unit** — the target is the artifact.
**(ii) The gate-6 live report is OUTSTANDING:** `docs/specs/u5-index-availability-live-report.md` **does not exist**
(a `glob **/*index-availability*` returns this file and the four archive records only); `R-L11`'s live execution has
**no landed carrier** in the tree as read this pass, and any "live PASS/FAIL" figure for this unit is therefore a
supervisor reading, not a landed artifact.
**(iii) The archive's gate records:** present — `archive/reviews/2026-09-27-u5-index-availability-gate1-stage3-architecture.md`,
`…-gate1-stage4-change-analysis.md`, `…-spec-gate-round1.md`, `…-spec-gate-round3.md`. **Absent:**
`archive/reviews/2026-09-27-u5-index-availability-adversarial-report.md` (**the gate-4 report the unit's own records
cite by name is not on disk**), any red/green-stage record, and any record for spec-gate **rounds 4–8** (their
findings survive only as this file's own dated remand markers). Those absences are **filed, not fixed**: they are the
supervisor's to land.

**(F) Findings this pass filed rather than fixed (all are outside a documentation reviewer's wall).** **F1** —
`src/server.rs:69-85`'s doc comment still prints *"The **21**-row (path, handler) routing table"* and *"In force the
table carries **21** rows (`17 + 4`)"* while the table below it carries **22** rows (the unit's own row, `:125`).
This is a **live stale claim in source text**; it is a comment-only edit (no behaviour, no pin) and is the
supervisor's to land. **F2** — `src/store/durable.rs:1586-1589`'s inline comment calls the cache read it hands the
install *"the POST-INSTALL cache read taken below"* while the read is taken **before** the install call (`:1590-1595`)
and the **post**-install read is the snapshot binding at `:1603`. The **pinned shape is unharmed** (one read binds the
install and the persist terms; `P-SM-15`(c) measures exactly the mis-binding the comment would describe), so this is
comment wording only — still the supervisor's to land, because this role may not edit `src/`.

---

## 2. The safety rule — stated ONCE

> **Capture the derived epoch → build → VERIFY before the install → install → PERSIST UNDER THE CAPTURED EPOCH,
> SKIPPING THE WRITE WHENEVER THE STORE HAS MOVED.**

### 2.1 The order, and who owns each step

| # | step | owner | site |
| --- | --- | --- | --- |
| 1 | **capture** the derived epoch | **(round 2) the ENTRY POINT'S OWN `let`-binding — the runtime path's own capture** | the new function's `let derived_epoch = store.epoch();`, **immediately before** the build call (§3.1). *(On the **boot** the same step is the seam's, `src/store/durable.rs:1505` (rebuild branch) / the M-2 binding `:1372` (load branch) — **both unmoved**; the load branch's `:1372` is **not** the runtime path's capture and is unreachable from it, §3.2.)* |
| 2 | **build** | **(round 2) the entry point calls it DIRECTLY** | `build_boot_vector_index` (`src/store/mod.rs:7942-7987`); on the boot, `src/store/durable.rs:1506` |
| 3 | **verify BEFORE the install** | **(round 2) the entry point, against its OWN capture** | the entry point's `if store.epoch() != derived_epoch { return Ok(false) }`; on the boot, `src/store/durable.rs:1513-1515` (rebuild) / `:1486-1488` (load) — both unmoved |
| 4 | **install** | **the entry point, through the ONE private install function** (this is the whole of what it delegates) | `install_validated_cache` `:1789-1802` → `.swap_snapshot(` `:1798`; on the boot, `src/store/durable.rs:1526`/`:1492` — **gate-8 re-point: the install fn is `:1876-1889`, its `.swap_snapshot(` `:1885`; the boot's two call sites `:1526`/`:1492` are unmoved** |
| 5 | **persist** — **only** after step 4, **only** while `store.epoch()` still equals the **captured** epoch | **this unit's new code (M2)** | the payload-taking crate-private writer, §2.2(b) |

**The order is a first-class clause, not an implementation detail (C3).** With skip-on-moved-epoch alone, a persist
that ran **before** the install would persist the **previous** snapshot under the **new** claim — the artifact's
`corpus_epoch` is an **argument** while `persist_derived_cache` reads the live snapshot at
`src/store/durable.rs:877` — which is the same class of false claim with the opposite sign. **INSTALL (AND ITS
VERIFY) → PERSIST**, and the skip predicate is re-read **after** the install.

> ***(SPEC-GATE ROUND 2 (2026-09-27) — WHY ROWS 1–4 MOVED OFF "THE SEAM" FOR THE RUNTIME PATH.*** The seam's **load
> branch** (`src/store/durable.rs:1476-1494`) is a read→check→install sequence **with no capture of its own**:
> `load_validated_cache` binds the epoch at `:1372` and compares at `:1373`, the caller checks at `:1486`, and the
> **install lands at `:1492`** — a mutation committing between that bind and that install is invisible to the check
> while the installed index's **content** is older than the corpus. A runtime repair that reached the load branch would
> therefore answer `Ok(true)`/200 over a snapshot older than the store, which is the silent-wrong-answer class this
> whole family exists to close, relocated to the load path. **The runtime path builds directly, so the load branch is
> not on its way**; the boot's own load path is **unchanged** and keeps the closed unit's `A-*`/`P-TP-12` coverage
> (its absent behavioural witness remains the inherited open item, §9.3 item 7).)***

### 2.2 The forbidden spellings, named — and the pair-binding condition (C3)

**(a) THE FORBIDDEN SPELLINGS, BY NAME.**

1. **The `self.epoch()`/`store.epoch()` spelling is FORBIDDEN in the new persist leg — and the ban is a BINDING TRACE,
   not an expression check.** Stated precisely, so the prohibition cannot be misread as a ban on the check it needs:
   **the epoch ARGUMENT handed to the persist call must be a BINDING the caller owns and that the VERIFY COMPARED
   AGAINST.** Neither the boot's own spelling one file over (`persist_boot_derived_cache`'s
   `self.persist_derived_cache(self.epoch(), …)`, `src/store/durable.rs:894`) nor the free-function form
   `store.epoch()` is admitted **as that argument**, and — the round-2 strengthening — **a fresh re-read bound to an
   identifier (`let e = store.epoch();`) is NOT admitted either: that is the SAME forbidden spelling, one `let`
   away.** The three-part **binding trace** the persist leg must satisfy, in full:
   - **(α) the bind:** `let derived_epoch = store.epoch();` appears **in the new function's region**;
   - **(β) the bind precedes the build:** the `let` statement's offset **precedes** the `build_boot_vector_index(`
     call's offset (the capture is the pre-build one, `src/store/durable.rs:1505`-shaped);
   - **(γ) the SAME identifier does both jobs:** the **verify's** comparison expression names that identifier, **and**
     the **persist call's first argument IS that identifier** — byte-equal, not "an identifier that happens to be a
     `u64`".
   Why this is the rule and not pedantry: **an artifact stamped later than its vectors makes the NEXT boot's M-2 term
   validate an index that does not cover the corpus** (`src/store/durable.rs:1373`'s `artifact.corpus_epoch != epoch`)
   — a **silent** `Loaded` with missing hits, i.e. the `U5-ADV-1` silent class re-entering through the cache rather
   than through the snapshot. **What is left to the shape is shape, never freshness:** the trace proves the argument's
   provenance; the freshness claim belongs to §2.2(b) and to the observed flag/leg/hits triple (§10.3 form 14).
2. **The capture used by the check IS admitted and IS required** — the post-install verify of §2.2(b) below compares a
   fresh `store.epoch()` read **against the captured value**; what is forbidden is using **a fresh read as the
   persisted claim**. The distinction is the whole rule: *a read may TEST the claim, never BE the claim.*
   **Two reads are named as FORBIDDEN in the new leg by their own `file:line` (round 2, validity finding 8):**
   - **`persist_derived_cache`'s own `self.snapshot()` read at `src/store/durable.rs:877`** — the whole point of
     forbidding it is that it **re-reads the live snapshot and can pair it with a captured epoch** (yesterday's
     vectors wearing today's stamp). **The new leg calls `persist_derived_cache_payload` and NOT
     `persist_derived_cache`**;
   - **any `self.epoch()`/`store.epoch()` re-read in the persist leg's argument position** (§2.2(a)(1)'s trace).
   Consequently the pin is the **payload-taking form**
   **`persist_derived_cache_payload(derived_epoch, identity, vectors, embedding_cache)`** (`:815-820`), so that
   **the payload AND the epoch come from one binding** — the `vectors` term from the post-install read of §2.2(b)(1)
   and the epoch from the identifier `derived_epoch`.
3. **The boot's own spelling is a NAMED RESIDUAL, not this unit's to fix (C9).** `persist_boot_derived_cache`
   (`src/store/durable.rs:892-895`) re-reads `self.epoch()` **after** its install (`src/bin/gnosis_server.rs:1236`,
   after the swap at `:1227`) while its snapshot was stamped from the seam's derived epoch — **the same
   over-stamping shape this unit forbids**. **The window is EMPTY BY CONSTRUCTION today, and that emptiness is
   stated as this unit's boundary rather than inherited as a "same-epoch" reading:** no writer holds the
   `Arc<Store>` before `router(store)` at `src/bin/gnosis_server.rs:1263`, which is **after** the swap at `:1227` and
   **after** the persist at `:1236`. **It is NOT fixed in-unit** (fixing it would move the boot and the closed unit's
   pins); its closing trigger is a **pre-bind writer** (any future change-triggered maintenance, or any boot-time
   mutation) or the boot's persist call gaining an explicit epoch argument. Owner: the unit that lands a pre-bind
   writer (§10.2 item 2). *(The **load branch's** window at `src/store/durable.rs:1372-1492` is a **different** window
   — on the boot's path — and it is closed for this unit **by unreachability** rather than by a cell: the runtime
   entry point does not call the seam (§3.2), so **no cell of this unit is owed for it and none may be written to
   claim it** — the same disclosure §9.3 item 7 inherits.)*

**(b) THE PAIR-BINDING CONDITION — which read supplies the persisted `(vectors, corpus_epoch)` pair, and why ONE
read binds them.** The persisted artifact's corpus claim is the `corpus_epoch` **term** (`:861`) and its payload is
the `vectors` **it is handed** (`:819`; `persist_derived_cache_payload` does **not** read the snapshot itself, while
`persist_derived_cache` does — at `:877`). Therefore:

1. **`(vectors, corpus_epoch)` must be bound by ONE post-install read-and-test, in this order:**
   **(i)** bind the snapshot: `let snap = store.snapshot();` — the same `Arc` clone the freshness test consumes, and
   the very same read discipline the predicate's own callers use (`src/store/mod.rs:948-950`: *"The caller reads
   `self.snapshot()` **once** (one `Arc` clone) and passes that clone's epoch pair here"*);
   **(ii)** read `store.epoch()` **once** and compare it to the **captured identifier** `derived_epoch` (§2.2(a)(1)'s
   trace (γ));
   **(iii)** on equality, persist `snap.vectors.clone()` **and** `store.embedding_cache`'s entries under the
   **captured** epoch — i.e. under `derived_epoch` — by calling
   `persist_derived_cache_payload(derived_epoch, identity, Some(vectors), embedding_cache)`; on inequality,
   **SKIP — write nothing**.
2. **Why one read binds the pair:** the index and the epoch term must come from the same observed state, and a
   separate read for each would let a concurrent writer swap a **different** snapshot between them — yielding an
   artifact whose `corpus_epoch` claim belongs to one state and whose vectors belong to another. That is the silent
   `Loaded`-with-missing-hits class, minted at the persist site rather than at the install site.
   **The `snap.vectors` term and the epoch test must be taken from that ONE clone**, while the epoch **argument** is
   the captured value (never the value just read — §2.2(a)).
3. **The installed index is the entry point's own `VectorIndex` value; the persisted index is the store's installed
   one.** On the direct-build shape the two are the **same `VectorIndex` value** the entry point verified against its
   own capture and then installed — the entry point builds it, verifies it, installs it (through
   `install_validated_cache`) and persists it, so there is **no third party in the pair** and the check of §2.2(b)(1)
   reads **what is installed**, and what is persisted is **what the check verified**. A conforming implementation may
   therefore take its vectors either from the build's `Some(index)` term or from the bound `snap` after the install —
   and **the check's own ordering requirement is unchanged**: nothing is persisted unless the epoch test, read at the
   pair-binding read, holds against the **captured** identifier. *(The superseded sentence — which admitted the load
   branch's loaded payload as a legitimate source for either term — is superseded in place: the load branch is
   unreachable from the runtime entry point, §3.2.)*
4. **What the persist leg must not do:** not read the snapshot **before** the install; not call
   `persist_derived_cache` (the snapshot-reading sibling, `:877`); not read the epoch **after** binding the snapshot
   and pass that second read as the claim; not write when the store has moved; **not** write anything when the entry
   point returned `Ok(false)` or `Err(_)` (nothing is installed on either arm, so nothing may be claimed).

### 2.3 The outcome table for a raced call — honest by construction

| # | entry point outcome | what the store holds afterwards | flag / leg | persist |
| --- | --- | --- | --- | --- |
| 1 | **`Ok(false)` — the store moved mid-build** (the entry point's own verify, the seam's fourth `Ok(None)` cause restated, `src/store/durable.rs:1513-1515`) | the snapshot the store **already held — `Arc`-identical, untouched**; the store's epoch is the **post-mutation** epoch | `subsystems.vector == false`; `mode=vector` ⇒ **503 `vector_index_unavailable`** | **SKIPPED** (the epoch test fails) — nothing written |
| 2 | **`Ok(false)` — no provider** (`src/store/mod.rs:7947-7949`) | untouched | `false` / FS-14 (or FS-8, where the engine state is not `Ready`) | **not reached** (nothing installed) |
| 3 | **`Ok(true)` — the mid-build mutation raced but the entry point's verify still held** (the mutation landed **after** the install) | the installed index is **stale-but-honest**: it carries the captured epoch and the store has moved | `false` / FS-14 | **SKIPPED** — the post-install epoch test fires on the same mutation the predicate sees |
| 4 | **`Ok(true)` — quiescent** | index-bearing snapshot at the **captured** epoch | `true`; `mode=vector` ⇒ 200 with the corpus's hits | **WRITTEN**, under the captured epoch |
| 5 | **`Err(StoreError::EmbeddingUnavailable)` — the build failed** | the previous snapshot **`Arc::ptr_eq`-identical**; nothing partial is published (`src/store/mod.rs:7978-7986`) | `false` / FS-14 | **not reached** |

**Two norms, stated once:** the discard is **SILENT** (no `eprintln!`, no new literal, no wire code — the closed
unit's §2.2(iii) norm, inherited unchanged), and **the `Ok(false)` value is SHARED by causes 1 and 2** — so a cell
asserting `Ok(false)` **alone** is forbidden (§10.3 form 6), and the honest observable is always the **flag + the
refusing leg + the refusal class** triple. **The discard direction is a safe false-negative:** a mid-build commit
makes the index read **not fresh**, never falsely fresh.

---

## 3. The entry point

### 3.1 Signature, module, and the returned-outcome semantics — **the pinned SHAPE as landed in force (round 2)**

```
// src/store/durable.rs — beside (after) compose_boot_indexes
pub async fn rebuild_vector_index(store: &Store) -> Result<bool, StoreError>
// re-exported: src/lib.rs:188-191's durable block → `gnosis::rebuild_vector_index`
```

*(**The spelling is the Implementer's — the shape is pinned** (the `durable-store-spec.md` §3.1 naming discipline; the
`load_derived_artifacts`/`compose_boot_indexes` precedent). The pinned **shape** is: one call, one store, one returned
outcome, **no `&StoreConfig` argument**, **no provider argument** (it reads the store's wired one), and **no second
returned term**.)*

**THE PINNED BODY SHAPE — the runtime path BUILDS DIRECTLY, and its own capture is its FIRST step (round 2).** The
entry point's region must read, in this order (the spelling of comments, bindings beyond `derived_epoch` and the
`identity`/`embedding_cache` temporaries is the Implementer's; the **order and the call set are not**):

```
   let provider = store.embedding_provider();          // once; the store's WIRED provider (§3.3)
   let derived_epoch = store.epoch();                  // (1) THE ENTRY POINT'S OWN CAPTURE — a `let`, before the build
   let built = build_boot_vector_index(store, provider.as_ref()).await?;   // (2) BUILD DIRECTLY
   if built.is_none() { return Ok(false); }            //     no provider ⇒ nothing installed, nothing persisted
   if store.epoch() != derived_epoch { return Ok(false); }                 // (3) RE-READ AND VERIFY — no install on a move
   store.install_validated_cache(vectors, embedding_cache, derived_epoch); // (4) the ONE delegated step (the pinned site)
   /* (5) PERSIST — only after the install, only while the store sits at the capture, under `derived_epoch`: */
   /*     the post-install pair read (§2.2(b)) then  */
   /*     store.persist_derived_cache_payload(derived_epoch, identity, vectors, embedding_cache);  */
   Ok(true)
```

**FOUR SHAPE CLAUSES that go with the body, each asserted by a named limb (§5.2's `P-TP-13`):**
1. **`compose_boot_indexes(` occurs ZERO times in the entry point's region** — the seam, and therefore its
   load branch (`:1476-1494`), is **not reachable from the runtime path**. **This is the round-2 structural repair**
   (round-1 critique MUST-FIX 1): a runtime repair routed through the seam would take the load branch on any store
   whose derived cache validates, and that branch's read→check→install sequence (`:1372` bind, `:1373` compare,
   `:1486` caller check, `:1492` install) has **no capture of its own**, so a mutation committing inside it is
   invisible while the installed snapshot's content is older than the corpus.
2. **`load_validated_cache(` and `open_store(` occur ZERO times in the region** — no cache read, no re-validation, no
   config reconstruction.
3. **`persist_derived_cache(` occurs ZERO times in the region** — the snapshot-reading sibling (`:877`) is forbidden
   (§2.2(a)(2)); the payload-taking form is used.
4. **`let derived_epoch` precedes `build_boot_vector_index(` which precedes `install_validated_cache(`, which precedes
   `persist_derived_cache_payload(`** — offsets, in that order, in the function text (§2.1's order clause; `P-TP-13`
   limbs 3–4).

| # | value | meaning | how a caller distinguishes it |
| --- | --- | --- | --- |
| 1 | **`Ok(true)`** | **the index is installed AND the store still sits at the epoch it was derived from** — the caller may hold the route's 200 only together with §4.6's joint read | distinct value |
| 2 | **`Ok(false)`** | **nothing was installed** — shared by the no-provider cause and the raced-and-discarded cause (§2.3 causes 1–2) | distinct value; **NOT** a success |
| 3 | **`Err(StoreError::EmbeddingUnavailable)`** | a wired provider whose rebuild failed; **no index installed**, no state change | `Err` |
| 4 | *(unreachable by construction)* `Err(_)` of any other variant | — | **the entry point does not invent a variant**; the build's `?` propagates its own error only (`src/store/mod.rs:7983`) |

**"Nothing installed" is distinguishable from a success in exactly one way, and it is not the return value alone:**
`Ok(false)` **plus** the flag reading `false` **plus** the refusing leg's class. **"Installed and fresh" is likewise
not the return value alone:** `Ok(true)` **plus** the flag reading `true` **plus** a 200 probe whose **hits include the
seeded identity** (§10.3 form 11).

> ***(SPEC-GATE ROUND 2 (2026-09-27) — THE SUPERSEDED SIGNATURE/DELEGATION SHAPE IS KEPT AS THE DATED RECORD.*** The
> round-1 spec pinned the body as *"calls `compose_boot_indexes(store, Some(&provider))`"*; that sentence is
> superseded by clauses 1–4 above. Nothing else about the signature, the return type, the re-export or the outcome
> table moves — **the item is still one `pub fn`, one store, one returned outcome**.)***

### 3.2 What is delegated — the install ONLY — and therefore no install-site census moves (C1)

1. **The entry point calls `build_boot_vector_index(store, provider)` DIRECTLY and calls
   `install_validated_cache(vectors, embedding_cache, derived_epoch)` at the pinned private site
   (`src/store/durable.rs:1789-1802`). It does NOT call `compose_boot_indexes`, and it does NOT re-implement the
   load/validate path.** Stated as the delegation clause the round-1 gate asked for, in one sentence: **the ONLY thing
   delegated is the install — through the existing private install function — and never the seam.** What the entry
   point owns itself is **capture, build, verify and persist**; what it borrows is **the install site's internals
   (the snapshot clone, the `swap_snapshot` call and the `embedding_cache` load), byte-unchanged.**
   *(**Refused, by name:** `compose_boot_indexes` — the load branch's `read→check→install` window has no capture of
   its own and the runtime path may not enter it. The alternative repair offered by round-1 critique — *"instead add a
   cell that drives a mutation into the load window and asserts the flag/leg/hits triple"* — is **NOT taken**, and the
   reason is printed: such a cell would have to drive a mutation into `load_validated_cache`'s bind→install window
   **through a path this unit's own entry point must not have**, so the cell could only be written against a
   mechanism the unit is simultaneously forbidding — an untestable-in-principle instrument, and one that §9.3 item 7
   already records as having **no behavioural witness** in the closed unit either. **The unit therefore closes the
   window by unreachability, not by a cell, and says so.**)*
2. **`compose_boot_indexes`'s body stays BYTE-UNCHANGED**, so the closed unit's cells (`A-1`…`A-5`), its register
   rows (`P-IM-50`/`P-IM-51`/`P-SM-14`/`P-TP-12`) and `P-TP-12`'s four limbs
   (`tests/props_u5_install_seam.rs:2700-2906`, region-scoped to that fn) stay green **unamended**. **The boot's own
   load path is untouched by this unit** — the load branch keeps every byte it has; only the *runtime repair* stops
   routing through it.
3. **There is no second install path, and no distinct path for an already-fresh store.** A call on a store whose index
   is **already fresh** is **NOT** a fast no-op: it **re-walks the corpus, re-embeds and re-installs** — this is a
   **FULL rebuild** (§1.2 item 6), the same build shape the boot runs. **The entry point adds no freshness
   short-circuit of its own and reads no cache**, and a cell must not assert one.
4. **The install site is the C1 pin, and the census clause that goes with it is option (a), stated in terms:** the
   install-site census is **UNMOVED** — `durable.rs` **1**, `src/bin/gnosis_server.rs` **1**,
   `src/bin/gnosis_eval.rs` **1**, `src/store/mod.rs` **0** (`tests/dd1_gate4_host_findings.rs:2088-2110`) — because
   the entry point calls the **existing private function**, whose file-scoped `.swap_snapshot(` occurrence stays the
   one at `:1798`; `gate4_surface_guard`'s two `.swap_snapshot(` assertions and its comment are **NOT re-derived in
   this unit**. **The option (b) branch of C1 is REFUSED**: *"a second install **site** (a second `.swap_snapshot(`
   call) AND a claim that the census did not move"* is precisely what this clause forbids. **A second CALL of the
   private install function is not a second install site, and the two are kept distinct here by the census's own
   subject — the literal `.swap_snapshot(` — not by a reading of intent.**
5. **The region-scoped sibling is unmoved too:** `tests/props_u5_install_seam.rs:2813-2862` scopes to
   `fn compose_boot_indexes(` and requires `installs.len() >= 2` **inside that one function**; the new function's
   single install call sits outside that region, so the sibling reads exactly what it reads today.

### 3.3 It reads the store's wired provider — not configuration

`store.embedding_provider()` (`src/store/mod.rs:2824-2826`) is the store's **wired** provider (`None` before
`set_embedding_provider`, `:2816`), read **once**; the value is held for the build call. **No `std::env` read, no probe,
no reachability check** — the route is a repair of the *epoch-moved* cause, never a re-probe (§1.2 item 1). A
provider wired **after** the read is not seen by that call; a provider unwired concurrently leaves the local `Arc`
valid for the duration of the call. **Neither is a cell** (both are the decline of §5.4).

### 3.4 Public-item accounting — one new lib-visible item, and its D-D1 §3.1-row-shaped justification

**ONE new lib-visible item lands.** Stated honestly and in full:

1. **It is a free `pub fn` taking `&Store`** — **not** a `Store` method — which is what keeps
   `docs/specs/durable-store-spec.md:1430`'s *"the `Store` gains **no** method"* clause **true**.
2. **It is the THIRD item of its family** in the durable lib surface's step-function class: `load_derived_artifacts`
   (added by D-D1's red-stage amendment, `durable-store-spec.md:1404`) and `compose_boot_indexes` (added by D-D1's
   install-site amendment, `:1405`) are the first two.
3. **The §3.1-row-shaped justification** (the shape that file's own §3.1 rows use — *"one call, one store, one
   returned outcome"*, the same shape twice precedent): the item is one call, one store, one returned outcome; it
   **adopts no new identifier**; it **adds no `Store` method**; it **adds no install SITE** — it installs only through
   the existing private function (round 2: *"it installs nothing itself"* was the round-1 wording and is **too strong**
   on the repaired shape, where the entry point does call `install_validated_cache`; what is true is that its call adds
   **no second `.swap_snapshot(` occurrence** to the file, §3.2 item 4); and it exists because the boot's own
   composition step is **unreachable from a `cargo test` target and from any route** whose consumer is a running
   process.
4. **The exception must be recorded in the same unit** — `docs/specs/durable-store-spec.md:1432`'s exception list
   gains this item by name (**§8.5 item 4**), exactly as the two precedents were recorded.

---

## 4. The route

### 4.1 Path spelling, verb, body, and the sweeps it must survive

**FINAL SPELLING: `POST /engine/maintenance` → handler `engine_maintenance_handler`.**

**The path-name tokens it must avoid — all of them, as one list — are:**
`vector`, `index` (i); `since`, `revision`, `snapshot` (ii)/(iii); `auth`, `token`, `unauth`, `wrap`, `guard`,
`layer`; `secret`, `bearer`, `unauthenticated`; and the excluded-surface superset spellings (the 13
`excluded_handlers`, in `excluded_handlers`-form and snake/kebab form).

**Why the spelling survives, sweep by sweep (each read this pass):**

| # | sweep | `file:line` | what it asserts | why `POST /engine/maintenance` passes |
| --- | --- | --- | --- | --- |
| 1 | the hard pair | `tests/blind_u5_boot_vector_index_greens.rs:2143-2147` | **no path may contain `vector` or `index`** (the sweeper runs over **every** row) | `engine` and `maintenance` carry neither substring (nor as substrings of one another) |
| 2 | the cursor trio | `tests/props_u4.rs:3073-3077` | no path contains `since`, `revision` or `snapshot` | all three absent |
| 3 | the paged-read pair | `tests/u4_cursor_paged_reads_conformance.rs:2569-2583` | no `snapshot` path, and no handler containing `stale_revision`/`snapshot` | absent |
| 4 | the auth six, over verb+path+handler | `tests/props_auth.rs:1254-1264`; `tests/auth_transport_conformance.rs:1207-1214` | none of `auth`/`token`/`unauth`/`wrap`/`guard`/`layer` | `POST`+`/engine/maintenance`+`engine_maintenance_handler` carry none |
| 5 | the landed-verb set | `tests/auth_transport_conformance.rs:1220-1223` | verb ∈ {GET, POST, DELETE} | `POST` |
| 6 | the auth five over paths | `tests/blind_auth_transport_greens.rs:1439-1447` | no path carries `auth`/`token`/`secret`/`bearer`/`unauthenticated` | absent |
| 7 | the `A2` read-ish tokens | `tests/props_a2.rs:2885-2893`; `tests/blind_a2_override_routes_greens.rs:277-285` | no path carries `snapshot`/`since=`/`revision=`; the excluded-handler superset roster `tests/props_a2.rs:2867-2884` is refused **in substring form** on the handler and on the path | `maintenance` carries no excluded spelling; the **handler** name carries none either |
| 8 | the two closed rosters | `tests/props_a2.rs:2824-2863` (`pinned`, used at `:1138`/`:1477`/`:2844`); `tests/blind_a2_override_routes_greens.rs:254-286` (`expected`) | the table's path set equals the pinned set **exactly** — so the new path must be **added to both rosters in-unit** | the rosters move (**§8.3 N9**) |
| 9 | uniqueness | `src/server.rs:86-118`'s invariants, asserted at `tests/props_auth.rs:1240-1253`, `tests/auth_transport_conformance.rs:1198-1206`, `tests/blind_a2_override_routes_greens.rs:243-251` | paths **and** handlers are each pairwise distinct | both are new |

**Verb and body:** **POST-only** (a wrong-verb probe answers **405**, the `A2` per-row precedent —
`tests/blind_auth_transport_greens.rs:2384-2400`-class). **The route reads NO envelope and takes NO body, no
`:id` segment and no query parameter:** its request carries nothing but its `Authorization` header and its method.
*(The CRUD-envelope decode statuses at `src/server.rs:56-67` are CRUD-envelope machinery and are not this route's.
A body sent to the route is **ignored**, and no decode failure is possible from it — the handler's extractor set is
`State<AppState>` alone.)*

### 4.2 Placement — outside the boot region and outside `fn router(`'s counted span, and how it is registered

1. **Placement: the handler is defined BEFORE `fn parse_port` (`src/bin/gnosis_server.rs:65`) — and this is the ONLY
   conforming position.** The file's first item is `type AppState = Arc<Store>;` at `:61`, so the handler lands in the
   gap `:62-64`. **The former alternative — *"or after `fn router` (`:999`)"*, which this spec printed in round 1 as
   "either is outside `boot_region`" — is STRUCK and kept here only as the dated record, because it is FALSE:**
   `boot_region` runs `bin.find("fn parse_port")` … `bin.find("TcpListener::bind")`
   (`tests/dd1_gate4_host_findings.rs:556-560`), and the bind expression is `src/bin/gnosis_server.rs:1292` — i.e. the
   region runs **up to `:1292`**, so an item placed after `fn router` (`:999`) is **inside** it. Worse for the
   region-scoped check: the region also contains the bin's **own** `std::env::var`/`std::env::args` reads
   (`:66`), so a region-scoped *no-`std::env::`* assertion would read **unrelated boot code** as the handler's — a
   false positive waiting for the first Implementer who obeys the struck alternative. **Round-1 validity finding 4 is
   applied, not refuted: the check is NOT re-scoped to the handler's own item region; the position is pinned instead**
   (§5.2 `P-TP-13` limb 1, §6.1 clause 5, §6.8 clause 1).
2. **The boot region gains NO byte:** `gate4_02`'s counts (`tests/dd1_gate4_host_findings.rs:578-603`) and its order
   (`:605-619`) are unmoved, and the composition block is unmoved
   (`tests/props_gnosis_server.rs:9980-10054`: exactly `["epoch","vectors"]` + `..boot_snapshot`, no digit literal —
   **this unit adds no term to that block**).
3. **Registration is a 19th `.route(` INSIDE `fn router(`** (`:968-999`), with its own distinct handler name —
   i.e. the handler's definition sits **outside** the counted span while its **registration** is inside it. The
   `.route(` count therefore moves **18 ⇒ 19**, and the four machine-asserted homes move with it (§8.3 N1/N4/N7/N10).
4. **No test scans function order in the bin except the FIVE-move order**
   (`tests/auth_transport_conformance.rs:1272-1312`, `tests/props_auth.rs:1326-1338`), which anchors on
   `generate_declared_secret`/`try_from_declared_bytes`/`wrap_with_transport_auth`/`write_secret_line`/`TcpListener::bind`
   — **none of them touched** by inserting an item above `parse_port`.
5. **The route is non-exempt, and the exempt byte-string is unchanged:** `src/auth.rs:33`'s `EXEMPT_PATH` is
   `"/engine/status"` (equality is the only relation; no prefix/suffix match, no case folding, no dot-segment
   normalization). `POST /engine/maintenance` ≠ that string, so the layer already covers the new row **by
   construction** — **no auth byte moves**. The route therefore requires
   `Authorization: Bearer <the boot's token>` like every non-exempt row, and a token-less call answers
   **401 `unauthenticated`** (§14.6's operator-only clause records this).

### 4.3 Operator-only classification (the `engine-wire-contract.md` §14 line, C4's second half)

**The route is OPERATOR-ONLY, and it is NOT part of any consumer interface.** It carries **no consumer obligation**:
**no new wire field, no new protocol element, no new consumer duty, no consumer-side change of any kind.** It exists
so an **operator** (or the launcher supervising the process) can repair a running server after a mutation has made
the index stale, without a restart. **`docs/specs/engine-wire-contract.md` gains a short §14.6 clause saying exactly
that** — because §14's appendices are the **consumer-facing** hand-off (each of §14.1–§14.5 names a consumer duty),
and leaving this surface unclassified would invite a consumer to adopt it as an interface (**§8.5 item 6**). The
choice between "a §14.6 appendix" and "a clause in this spec pointing at §14" is settled here: **§14.6 lands as a
§14 clause, one paragraph, no table, no clause-name roster** — the surface has no consumer-facing semantics to
enumerate.

### 4.4 Response rendering — the shared shapes, no new code

- **Both refusal arms render through `transport_error_response(&e)`** (`src/bin/gnosis_server.rs:556-567`): the
  `{"code","message"}` body, **not** envelope-wrapped, `Content-Type: application/json` exactly, and the code taken
  from `e.wire_code()` via `server_status` — i.e. **the same bytes every U4 route failure renders**.
- **The 200 arm** returns the route's own minimal body; **the key set and the `code` value are pinned, the `message`
  is free renderer detail** (the `resync_required`/`401` posture): `{"code":"index_rebuilt","message":"…"}`, **not**
  envelope-wrapped, `Content-Type: application/json` exactly. **`index_rebuilt` is a MESSAGE-LEVEL token in a route
  body — not a §11 wire code, not a `StoreError` rendering — and THAT POSTURE HAS A LANDED, MACHINE-ASSERTED
  PRECEDENT, cited here because round 3 found the convention asserted and the citation absent (round-4 SHOULD-FIX 6):**
  **`resync_required`** is a body token that is **asserted NOT to be a §11 row** by two landed cells —
  `tests/blind_auth_transport_greens.rs:1597-1602` iterating `TRANSPORT_SPELLINGS` (`:71-79`) against
  `gnosis::wire::error::code_table()` with `!codes.contains(&spelling)`, and
  `tests/blind_dd2_retention_trim_greens.rs:1009-1016` (`!codes.contains(&"resync_required")` **and**
  `from_wire("resync_required", None).is_none()`, whose comment reads *"the refused cursor reuses U4's LANDED
  transport code — it is NOT a §11 row"*). **This unit mirrors the convention AND adds the cell that mirrors it:**
  **`R-C11` (§6.11) asserts `index_rebuilt ∉ code_table()` and `from_wire("index_rebuilt", None).is_none()`**, at the
  `code_table()` size pin (`:1587-1588`, **kept green**), **without** touching the landed `TRANSPORT_SPELLINGS`
  array — **the token is added to no roster** (its size `[&str; 7]` is another unit's and stays). **And the token
  is deliberately spelled with the substring
  `index` inside a BODY**: the sweeps of §4.1 constrain **paths** (and handlers), never response bodies, so no
  sweep is touched. *(Disclosed because the temptation is to read §4.1's list as a tree-wide ban; it is not, and the
  `vector`/`index` pair's sweeper is **`path`-scoped by its own source text** — `let lower = path.to_lowercase();`
  then `!lower.contains("vector") && !lower.contains("index")` at
  `tests/blind_u5_boot_vector_index_greens.rs:2143-2147`; the sweep lowercases the **PATH ONLY**, never a body field.
  The same scope statement is carried into `P-IM-52`'s route-shape conjunct, §5.2 — round-1 validity NOTE 13.)*
- **What the 200's `index_rebuilt` token DESCRIBES, stated so it cannot be over-read (round-1 critique NOTE 10):** the
  code names the **route's outcome family** — *"the operator repair ran and the store serves a fresh index"* — and
  **NOT a rebuild**: it is the same token for every success of this route, whether the index was installed by the
  full build path, by the idempotent second call, or (on the boot, never here) by a load. On this unit's route the
  build path is the only path (§3.2 clause 4), so the token is accurate in fact **and** is nevertheless pinned as an
  **outcome-family** word rather than as a claim about the mechanism — a cell may assert the token, **never** the
  mechanism from the token.
- **The pin's SCOPE, stated so `R-C11` is not over-read (round 6, NOTE (g)):** it is the **membership** clause (the 200
  body's `code` IS `index_rebuilt`) plus the token's **disjointness from `code_table()` and from `StoreError`**
  (§6.11 clauses 1–4). **No cell of this unit asserts an explicit "this token is not `resync_required`" comparison**
  (a body carries one `code`, so the inequality is entailed by clause 4), **and no cell asserts the general proposition
  that no §11 code appears in a route body — that proposition is FALSE of this tree**, whose refusal arms render §11
  codes through `transport_error_response` (§4.4's first bullet) by design. **The claim is about this route's 200 body
  only.**

### 4.5 The outcome → status table (C4) — the route's whole contract

| # | entry point outcome | HTTP | body `code` | what the caller learns |
| --- | --- | --- | --- | --- |
| 1 | **`Ok(true)` AND §4.6's joint read holds** (`vector:true` **and** the predicate true **and** the probe 200-with-hits) | **200** | `index_rebuilt` | the index was installed **and the store sat at the epoch it was derived from at the pair-binding read** (§2.2(b)). **`index_rebuilt` names the route's OUTCOME FAMILY, not a rebuild** (§4.4) |
| **1b** | *(the route code for this arm is `engine_unavailable` (FS-8) on the engine-state axis — see the by-axis rule below)* **`Ok(true)` returned while the POST-CALL joint read does NOT hold** — the joint-read-false arm, **added in round 2 (validity finding 2 / the joint-read gap) and re-worded in round 6 to name both of its divergence axes**: **the flag axis** (`vector:false` / `vector_index_is_fresh == false` — the epoch race) **OR the served-leg axis** (§4.6(3) refuses, i.e. `mode=vector` ⇒ 503 even though the index is fresh — the engine-state divergence, **which is the axis a cell at `R-C12` drives**) | **503** | **`vector_index_unavailable`** | **an `Ok(true)` is NOT the licence for a 200: when the handler's own joint read fails to hold — on either axis — the route answers 503 `vector_index_unavailable` and never 200.** The 200 needs **§4.6's (1)–(3) to hold at the handler's own read**, not merely an `Ok(true)` return. **The handler's shape, pinned so the arm is implementable rather than declarative:** it performs §4.6's joint read **after** the entry point returns, and on `Ok(true)` it takes the `VectorIndexUnavailable` refusal path (through the shared `transport_error_response`, §4.4) when the joint read fails — **the same §11 row as row 2, reached by a different observable**, so no new code, status or variant lands. **The handler's refusal must NOT discriminate by axis or by cause** — the same 503 and the same code for the epoch axis and the engine-state axis alike |
| 2 | **`Ok(false)`** — no provider, or raced-and-discarded | **503** | **`server_status(&e)`'s own** — `engine_unavailable` (FS-8) where the store is not `Ready`, `vector_index_unavailable` (FS-14) where it is | nothing is installed; the flag stays honestly `false`; **the route invents no 200** |
| 3 | **`Err(StoreError::EmbeddingUnavailable)`** | **503** | **`embedding_unavailable`** | a wired provider whose rebuild failed; the previous snapshot is untouched |
| 4 | wrong verb on the row | **405** | — | the row is POST-only |
| 5 | token-less / bad token | **401** | `unauthenticated` | the layer's own outcome (§4.2 item 5) — **not** the route's |

**Row 1b is the sixth state of §4.5's outcome table. Its CONTRACT stands, it is DRIVEN on ONE of its two axes
(round 6), and `P-IM-52`'s claim is totality over the SIX driven limbs** — stated here in the order the round-6
correction must be read:

> **`Ok(true)` returned while the handler's post-call joint read does not hold ⇒ 503, with the code `server_status(&e)` returns for the leg that refused: `engine_unavailable` (FS-8) on the engine-state axis; `vector_index_unavailable` (FS-14) on the epoch axis.** ***(ROUND-8 REMAND, 2026-09-27 — the code differs by axis: `engine_unavailable` (FS-8) on the engine-state axis, `vector_index_unavailable` (FS-14) on the epoch/`Ready` axis.***)***  ***(ROUND-9 REMAND, 2026-09-27 — gate-4 adversarial finding F2, ruled here: **the handler's joint read is `{flag, predicate, `state == Ready`}` — the served-leg 200-with-hits is an OBSERVATION, not a licence.** 
> **The divergence's two axes: (i) the EPOCH axis — `vector:false` / `vector_index_is_fresh == false`, the store
> moved between the entry point's verify and the handler's read; (ii) the ENGINE-STATE axis — the index IS fresh and
> the flag reads `true`, while §4.6(3)'s served leg refuses because the engine state is not `Ready`. Both reach the
> same 503 — **and the code follows the leg's own error**: `vector_index_unavailable` (FS-14) on the epoch axis, `engine_unavailable` (FS-8) on the engine-state axis.** ***(ROUND-8 REMAND, 2026-09-27 — round-7/8 validity MUST-FIX, applied by the supervisor: **the route's 503 `code` DIFFERS BY AXIS and this is now the single rule.** On the **EPOCH axis** the store is `Ready`, so the leg is `Err(StoreError::VectorIndexUnavailable)` ⇒ **`(503, "vector_index_unavailable")` (FS-14)**; on the **ENGINE-STATE axis** the store is not `Ready`, so the pre-READY gate (`src/store/mod.rs:5940-5942`) fires **first** and the leg is `Err(StoreError::EngineUnavailable)` ⇒ **`(503, "engine_unavailable")` (FS-8)** — which is what `R-C12`'s corrected pins (§6.12 steps 1/3/4) assert, with `tests/blind_u5_install_seam_doc_greens.rs:1458-1491` and `tests/blind_u6_vector_index_freshness_greens.rs:1892-1963` (`B-3`) as the landed precedents. **The route's status set is therefore THREE existing codes** — 200 / 503 `vector_index_unavailable` / 503 `engine_unavailable` (— plus 503 `embedding_unavailable` for a build `Err`) — every one an existing §11 row, so **no new row and no new variant** are owed. A handler must **not** discriminate by axis or cause: it renders whatever `server_status(&e)` returns for the error its own leg produced.***)*** 

It is not a new code and **no new §11 row is owed**: on the epoch axis it reuses the **same existing** `VectorIndexUnavailable` row as
row 2 (`src/server.rs:34-35`) because the observable is the same — *the store cannot serve a fresh vector index*; on the **engine-state axis** it reuses the **`EngineUnavailable`** row (`src/server.rs:29`) because the pre-READY gate fires first. **The handler discriminates by NEITHER axis nor cause: it renders `server_status(&e)`'s own code for the error its leg produced.** ***(ROUND-8 REMAND (cont.), 2026-09-27 — the by-axis rule applied here too: the route's 503 `code` is `server_status(&e)`'s own for the leg that refused — `engine_unavailable` (FS-8) on the engine-state / not-`Ready` axis, `vector_index_unavailable` (FS-14) on the `Ready`/epoch axis; no new §11 row, no new variant.***)*** 
The route's own `code` for that arm is therefore **`server_status(&e)`'s own**, produced **never
by a literal**. **The distinction between rows 1 and 1b is the whole point of the joint read:** the entry point's
return value is evidence about **its own** verify, while the 200 is evidence about the store **at answer time**, and
§4.6 is what keeps the second honest. **The reachability of 1b on the EPOCH axis is disclosed rather than assumed
away:** it is the `{Ok(true), store moved between the verify and the handler's read}` interleaving — a narrow window,
exactly the same class the seam already declines to CAS (§5.4). **AND ON THAT AXIS IT IS NOT DRIVABLE: the round-2
sentence that named *"the fixture's own provider/handler seam"* as the vehicle was FALSE — that seam
(`src/store/mod.rs:7980-7983`) runs inside the build, before the verify, and degrades the arm to row 2 — so the
epoch-axis instrument is STRUCK and recorded as a non-executed argument (§6.2a, the closed unit's `P-IM-51`(c)
treatment).**

> ***(SPEC-GATE ROUND 6 (2026-09-27) — THE ARM IS DRIVEN, AND THE STRIKE WAS SCOPED TO THE WRONG AXIS.*** The round-4
> strike's single ground — **the epoch race has no deterministic instrument** — stands and is not re-litigated. What
> round 5 found is that **this row's observable is nevertheless reachable deterministically, with no injection, no seam
> and no sleep, on a `Degraded` boot whose provider IS wired**: a `Reachable` provider whose build failed
> (`src/bin/gnosis_server.rs:1219-1226`, with `wired` set at `:1237-1238` and `Degraded` applied at `:1240`) leaves
> `store.embedding_provider()` **`Some`**, so a later repair call returns `Ok(true)` and installs a **fresh** index —
> while the engine state stays `Degraded`, so `mode=vector` still refuses **503 `engine_unavailable` (FS-8)** at the
> served leg and the handler's joint read does **not** hold. **`R-C12` (§6.12) is that cell.** So: **no cell drives
> the EPOCH-axis interleaving** (its ground is unchanged); **`R-C12` drives the ENGINE-STATE-axis divergence, and it
> is row 1b.** The header sentence above — *"totality over the FIVE drivable states"* — is superseded in place by
> **totality over the SIX driven limbs**, and §6.2a's item 2 and §5.2's two claims are corrected with it.


**Both refusal codes are EXISTING §11 rows** (`src/server.rs:34-35`), so **no new §11 row, no golden move and no new
`StoreError` variant** is owed. **The statuses are produced by `server_status(&err)`, never by a literal** — a cell
may assert the pair, and the Implementer may not hard-code a status the map does not produce.

### 4.6 THE POST-CALL FRESHNESS READ — a 200 can never diverge from `subsystems.vector` (C4)

**The handler, after the entry point returns, performs a JOINT read and only then answers.** Three observations, on
the **same** served process:

1. **the flag:** `store.get_engine_status().await.subsystems.vector` — the derivation site's own value
   (`src/store/mod.rs:6082`, the predicate over `self.snapshot()` and `self.epoch()`);
2. **the predicate term, at the lib level:** `vector_index_is_fresh(&store.snapshot(), store.epoch())`
   (`:951-953`);
3. **the served leg:** a `mode=vector` request answers **200** and its **hits include the seeded identity**.

**The 200 arm is licensed ONLY together with (1)–(3)** — and **the licence is evaluated at the handler's read, not at
the entry point's return**: an `Ok(true)` whose joint read comes back `false` is **row 1b** (503
`vector_index_unavailable`, never 200). A 200 that a cell asserts **alone** is a forbidden instrument
(§10.3 form 11): a 200 with `vector: true` is satisfied by an **empty** index over a corpus the walk never saw. **And
the divergence direction is closed by construction, not merely tested:** `subsystems.vector` **is** the predicate
evaluated against the same snapshot the install stamped (`:6082`), so an install under a **verified** epoch
*guarantees* the flag reads `true` **at that instant** — the joint read exists to make that guarantee **falsifiable at
the wire**, which is exactly what row 1b pins for the instant *after*. **The one thing it must cover is the third
party in the read:** the query leg re-reads the snapshot at `:7015`, so the **hits** assertion (not the status alone)
is what distinguishes a fresh index over the seeded corpus from an empty one.

**And the negative half, which is the route's own boundary witness:** a `GET /engine/status` **alone** on a stale
store must **NOT** repair it. `tests/props_gnosis_server.rs:10640-10654` stays **green and unmoved** — the route is
the **only** repair vehicle. **The layer and the exact assertion that carries this claim are named, because the
round-1 gate found the citation looser than the claim (validity finding 10):** the control is **lib**, not wire (it
drives `store.get_engine_status()` in-process; no HTTP), and the assertion that **carries** the claim is
**`!Arc::ptr_eq(&store.snapshot(), &before)`** at `:10646` — the snapshot the status read leaves behind is the
identical `Arc` it found. **The `|| !before.vectors.is_some()` half is a PRECONDITION, not the claim:** it is a
truthy-guard ensuring the pre-read snapshot really was index-bearing (`:10643` stamps it `store.epoch() + 1`, i.e. a
**stale** index-bearing snapshot — the epoch term is what makes it stale, and it is stated here in those words). A
reader must therefore not take that control as an epoch-rewriting witness: **it constrains `Arc` identity and the
epoch is only its setup term.** No wire-level negative control is added by this unit (the spawn battery's `R-C2` step
6 is the wire-shaped half of the same claim, and the layer is labelled there).

### 4.7 Idempotence — what a call on a fresh index does

**A second call on an index that is already fresh is a FULL REBUILD, not a no-op** (§3.2 item 3): the entry point's
only "freshness" relation is the epoch equality in its own verify — **not** an "already fresh" short-circuit and
**not** a cache read — so the call re-walks the corpus, embeds every embeddable node again, installs the new index
under the epoch captured by **that** call (equal to the current one, hence a no-op stamp), and **persists** it again
under the same epoch. **Two consequences a cell may rely on:**
(i) the **stamp does not move** across an idempotent call (the captured epoch equals the current one), so
`vector_index_is_fresh` is `true` before **and** after; (ii) the **outcome is `Ok(true)` on every quiescent call** —
the route's 200 is therefore repeatable, and **an `Ok(false)` on a quiescent store is a bug, not an idempotence
artefact.** **The unit adds NO freshness short-circuit and NO "already fresh ⇒ skip" arm**; a TestWriter asserting
that a second call makes **zero** `embed` calls would be asserting an implementation this contract forbids (§10.3
form 12).

### 4.8 No second write path — the route writes NOTHING but the derived cache

The route's whole effect on the store is what the entry point does: **one** install through the pinned private site
(the entry point's own call to `install_validated_cache`, §3.2) and **at most one** derived-cache write
(`persist_derived_cache_payload`, best-effort by §2.12's M-5 role split — a write failure costs a rebuild at the next
boot, never a failed request). **It writes no journal entry, moves no `epoch`, takes no lock beyond the install
function's and the writer's own, and touches no other derived field** (`lexical`/`triple_store`/`profile` are
untouched — `..boot_snapshot`-class defaults are the boot's business, and this route never composes a snapshot).
**The `embedding_cache` term is best-effort and UNOBSERVABLE on this unit's fixtures (round 2, critique NOTE 12):**
the bin's `embedding_cache` is **empty** and the build path **never consults the cache** (`src/store/mod.rs:7942-7987`
reads the corpus and the provider only), so **no cell of this unit asserts anything about the persisted
`embedding_cache`** — it is written through, and nothing more is claimed of it.

---

## 5. The typed §5.x register

### 5.1 The reserved ids (verified free this pass — the reservation must be announced BEFORE the red set is derived)

**`P-IM-52`, `P-SM-15` and `P-TP-13` are free.** Instrument: a `docs/`-wide search for
`P-IM-52|P-SM-15|P-TP-13` returns **zero** matches, and a `tests/`-wide search for the same ids returns **zero**
matches; the neighbours are **already claimed** by the closed unit — `P-IM-50`/`P-IM-51`/`P-SM-14`/`P-TP-12` are
defined in exactly one place (`docs/specs/u5-install-seam-epoch.md:1021-1024`) and landed as
`tests/props_u5_install_seam.rs` (`docs/specs/u5-install-seam-greens.md:200-201`). **The next free block is
`P-IM-52…` + `P-SM-15` + `P-TP-13`**, exactly as stage-4 §5.1 reserved it. *Disclosed limit: the ids are
single-token and cannot collide silently, but the reservation is only as good as the next pass honouring it.*

### 5.2 The rows, cell by cell (kind / property / evaluator / strategy id / cap / layer)

| id | kind | property (the invariant, in `∀` form) | evaluator (the cell(s) that drive it) | strategy id | cap | layer |
| --- | --- | --- | --- | --- | --- | --- |
| **`P-IM-52`** | IM | **The operator repair is TOTALLY MAPPED OUTCOME → OBSERVABLE, and every observed 200 is backed by a covered corpus.** ∀ of the **SIX DRIVEN** outcomes of §2.3/§4.5 **(the round-2 sixth limb was STRUCK in round 4 and is RE-INSTATED in round 6: §4.5's row 1b keeps its contract AND gains its witness — the ENGINE-STATE-axis divergence, driven by `R-C12`; totality is claimed over the states a cell DRIVES, and the epoch-axis interleaving is the one state that is NOT driven, §6.2a)**: **installed-and-fresh** ⇒ `Ok(true)` **AND** the route answers **200** **AND** the flag is `true` **AND** the `mode=vector` probe's **hits include the seeded identity** (membership, non-vacuity: the hit set is non-empty) — *and the 200 is asserted **jointly** with the flag/leg/hits, never alone*; **no-provider** ⇒ `Ok(false)` **AND** the route answers **503 `vector_index_unavailable`** **AND** the flag is `false` **AND** the leg refuses FS-14 (and FS-8 where the state is not `Ready`); **build-`Err`** ⇒ `Err(EmbeddingUnavailable)` **AND** the route answers **503 `embedding_unavailable`** **AND** the previous snapshot is `Arc::ptr_eq`-identical **AND** the flag is `false`; **raced-and-discarded** ⇒ `Ok(false)` **AND** the flag `false` **AND** the leg FS-14 **AND** (the epoch-delta clause, **first**) the mutation committed and `store.epoch()` moved past the captured value; **idempotent second call** ⇒ `Ok(true)` and an unchanged stamp; **[ROUND-6 RE-INSTATEMENT: the round-2 sixth limb — `Ok(true)` + a joint read that does NOT hold ⇒ 503 — is DRIVEN by `R-C12`, on §4.5 row 1b's ENGINE-STATE axis (a `Degraded` boot whose provider IS wired), so this row drives SIX limbs and §4.5 row 1b is asserted by a cell of this unit. The round-4 sentence *"the sixth state … asserted nowhere"* is FALSE as of round 6 and is superseded here; the EPOCH-axis interleaving remains undriven (§6.2a)]**. **And the route's own shape holds:** the response's `code` is the pinned token per arm, the refusal bodies are the shared `{"code","message"}` rendering, and **no arm answers 200 with a `false` flag** | **`R-C2`** (spawned/live — **steps 1–6**), **`R-C3`** (no-provider), **`R-C4`** (build `Err`), **`R-C5`** (raced **+ its round-4 post-mutation read**), **`R-C12`** (**the round-6 sixth limb** — the `Degraded`-boot joint-read-false arm), **`R-C1`** (route presence + row membership) | `strat:index-availability-outcome-map` | **50** | **spawned-bin live** (+ `R-C1`'s `lib`+source-text presence half) |
| **`P-SM-15`** | SM | ***(ROUND-8 REMAND (cont.), 2026-09-27 — by-axis rule: the code follows the leg that refused.***)*** | **No index-bearing snapshot with a foreign epoch becomes observable *because of this unit*, and the flag/leg/hits projection stays element-wise consistent with the store's own state.** ∀ consultations: (a) **after a successful repair** the store's snapshot reads fresh — `vector_index_is_fresh(&store.snapshot(), store.epoch())` is `true` **AND** `subsystems.vector` is `true` **AND** the `mode=vector` leg answers **200 with the seeded hits** **AND** the three agree element-wise (the flag and the leg are read from the same predicate); (b) **after a skipped/raced or failed call** the observable triple is `false` / FS-14 / `(503,"vector_index_unavailable")` — **all three, never the return value alone** — and the snapshot is `Arc::ptr_eq`-identical to the pre-call snapshot with its `vectors` term unchanged **(and the row's `∀` is over the states a cell DRIVES: the route's post-call joint read is contracted at §4.6, its EPOCH-axis false direction is **not driven** (§6.2a), and its ENGINE-STATE-axis false direction **IS driven** by `R-C12` — so this row's `(b)` term is read with `R-C12`'s 503 beside it and **no cell of this row may report a raced-arm 503 as row 1b's witness**)**; (c) **a `GET /engine/status` alone never repairs** — the snapshot is `Arc::ptr_eq`-identical across the read (`tests/props_gnosis_server.rs:10640-10654`, kept green); (d) **the fusion leg's posture is preserved**: on a stale store `mode=hybrid` still answers **200** with its vector leg **empty** (`src/store/mod.rs:7101-7105`, refuse suppressed) — the repair neither widens nor narrows it | **`R-C2`**, **`R-C5`**, **`R-C8`** (the negative control), **`R-C9`** (fusion tail), **`R-C12`** (the joint-read-false 503) | `strat:index-availability-flag-leg-hits` | **48** | **lib** + **spawned-bin live** |
| **`P-TP-13`** | TP | **The new code's ARGUMENT SHAPE and its placement are present, in order — an occurrence/order witness, never a freshness claim.** Limb 1: the handler's region **lies outside** `boot_region` (`fn parse_port` … `TcpListener::bind`, `tests/dd1_gate4_host_findings.rs:556-560`) **and** the handler's region reads **no** `std::env::` (the closed five-read set) and carries **no** `eprintln!`. Limb 2: inside `fn router(`'s item region, exactly **19** `.route(` calls, one of them carrying the pinned path and handler. Limb 3: in `src/store/durable.rs`, the **new** function's region calls **`build_boot_vector_index(`** and **`install_validated_cache(`** and calls **`compose_boot_indexes(` ZERO times** and **`load_validated_cache(` ZERO times** (the load-branch unreachability clause, §3.2 clause 1) and **`persist_derived_cache(` ZERO times**; and the file's `.swap_snapshot(` count stays **1** (kept green — the census is asserted by `gate4_surface_guard` and **re-derived nowhere in this unit**). Limb 4 (**the C3 shape witness, STRENGTHENED IN ROUND 2 — a BINDING TRACE, not an expression check**): the persist call is the **payload-taking form** `persist_derived_cache_payload(`; its **epoch argument is the SAME IDENTIFIER the verify compared against**, `let`-bound **before** the build call; the trace is asserted in three parts — **(α)** a `let <ident> = store.epoch();` statement exists in the function's region, **(β)** that `let`'s offset **precedes** the `build_boot_vector_index(` call's offset, **and (β2 — THE ROUND-4 STRENGTHENING, because β1 alone was satisfied by ANY earlier `let <ident> = store.epoch();` and therefore did NOT pin the binding γ consumes) the identifier γ names must be bound by the LAST `let <ident> = store.epoch();` that precedes the VERIFY's comparison** — i.e. β attaches to the binding **nearest the persist**, and a **second binding of the same identifier anywhere after `build_boot_vector_index(`** (the prohibited fresh re-read, re-spelled one `let` further away) is a **β2 failure**. **What reddens, named as the assertion and not as the intent:** the region carries the `let <ident> = store.epoch();` statements as a **roster with their offsets** — the closed unit's `epoch_capture_bindings(region)` shape, `tests/props_u5_install_seam.rs:2464-2499` — and β2 is the assertion that **`γ`'s identifier's offset equals the LAST entry of that roster at or before the verify's comparison offset**. So an Implementer who writes `let derived_epoch = store.epoch();` before the build and then `let derived_epoch = store.epoch();` **after** the build (or after the install, beside the persist) makes **γ resolve to the post-build binding** and **β2 reds with the measured offset pair printed** — while α and γ alone would both still be green; **(γ)** the verify's comparison operand and the persist call's first argument are **both byte-equal to that `<ident>`**. **A top-level argument whose expression *is* `store.epoch()`/`self.epoch()` is NOT admitted — and neither is a fresh re-read bound to an identifier (`let e = store.epoch();`), which is the same forbidden spelling one `let` away** (the closed unit's `carries_binding_as_arg` shape, `tests/props_u5_install_seam.rs:2346-2369`, is the *floor* here, not the ceiling. **AND THE REGION RESOLVER'S ANCHOR IS PINNED, because an unresolved region silently weakens α/β/β2/γ (round-3 NOTE (a)):** the limb resolves its region with the landed `brace_region` helper against the anchor **`fn rebuild_vector_index(`** (`tests/props_u5_install_seam.rs:2096`'s helper, `:2813`'s `brace_region(src, "fn compose_boot_indexes(")` precedent — the closed unit's own form). **The new function's name is therefore NOT free: the §3.1 *"the spelling is the Implementer's"* licence holds for comments, bindings and the identity/`embedding_cache` temporaries, and it does NOT extend past the item's name once this limb anchors on it** — the item lands as `pub async fn rebuild_vector_index(store: &Store)` (§3.1's pinned signature), and a differently-named item is a **region-resolution failure**, not a license. **An unresolved region is a REPORTED INSTRUMENT FAILURE, never a silent pass:** the limb returns the closed unit's own `"INSTRUMENT FAILURE: the \`fn rebuild_vector_index(\` region resolved empty"` string (`:2815`-class), the test routes it into its `instrument` vector **and** into the counterexample list (`:2624-2633`'s `limb()` split: a message starting `INSTRUMENT FAILURE` is pushed to BOTH), and its verdict line prints `[{id}] INSTRUMENT FAILURES (§5.1: never a silent red)` alongside the cexes (`:2981`) — so **a missing anchor reddens the row and says why**. *(The same rule governs every limb of this register: no limb may pass by finding nothing.)* test; the round-1 instrument's two checks were passed by that `let`-bound spelling). **`self.snapshot()` reads and `store.snapshot()` reads are not admitted in the persist leg's argument position either** — the pair comes from the post-install binding of §2.2(b)(1) — **and the persist call's offset follows the build's and the install's offsets in the function text** | **`R-C1`** (limbs 1–3), **`R-C6`** (limb 4), **`R-C8`** | `strat:index-availability-shape-order` | **30** | **source-text (shape only)** + `R-C6`'s lib half |
| **`P-IM-52`'s witness row** — **the budget-discipline row** (the unit's **4th budget witness**, the `u5ise_layer_budget_discipline` precedent, a declared same-unit obligation rather than a property row) | — | over **this unit's own** rows: `rows.len() ≤ 8`; every cap `≤ 100`; **Σ caps ≤ 400**; each **executed `> 0`** and **`≤` its cap**; **`cases != cap`** per row; the pinned seed and the strategy ids printed | the witness test | — | — | lib (source/const level) |

**The caps arithmetic, stated so it cannot drift:**

- **`rows = 3`** (≤ **8** ✔) — the ceiling is never a floor, and no fourth property row is owed. **The register is
  UNAMENDED BY THE ROUND-4 AND ROUND-6 CELL CHANGES:** `R-C11` (§6.11) drives `P-IM-52`'s **existing** route-shape
  conjunct, `R-C5`'s round-4 clause drives `P-IM-52`/`P-SM-15`, and **`R-C12` (§6.12) drives `P-IM-52`'s sixth limb
  — an EXISTING limb of §4.5's row 1b, re-instated rather than added as a new obligation** — so **no cell added or
  struck in round 4 or round 6 adds a row or moves a cap**, and the caps below and `Σ = 128` stand.
- **caps `[50, 48, 30]`**, every one **`≤ 100`** ✔.
- **`Σ caps = 128 ≤ 400`** ✔. **Caps and executed are SEPARATE constants** (the `U5ISE_CAP_TOTAL` precedent): the
  cap vector is `U5IA_CAP_TOTAL = 128`, and the **executed Σ is a distinct pinned literal**, set from the red-stage
  reading and re-confirmed unchanged at greens (the `*_EXECUTED_*`/`pinned-as` precedent of `SSE`/`U4`/`AUTH`/the
  closed unit). **A green-stage executed count that differs from the red-stage literal is a row failure, not a
  licence to re-pin.**
- **Pinned seed discipline:** each row is driven by a deterministic `Rng::seeded(row_seed(<tag>))` (the landed
  `props_a2`/`props_auth`/`props_u5_install_seam` convention), **stop-after-5** distinct counterexamples, ≤ 100 cases
  per row, ≤ 400 total, everything under `cargo test` with no network and no ambient state.
- **The 4th budget witness is a declared same-unit obligation** (the closed unit's 3-row register carried a fourth
  witness; `AUTH`'s 7-row register carried a ninth): a test that reads **this unit's own** register constants and
  asserts `rows ≤ 8`, `Σ caps ≤ 400`, `cap ≤ 100`, `0 < executed ≤ cap`, `cases != cap`.
- **The `p2`-side and U2/U3/U5/U6 binary totals are NOT touched:** this unit's rows belong to **its own target**
  (`docs/specs/p2-gnosis-server.md:2840-2841`: *"the binary total is the SUM of the units' layers"*), which is also
  why its `EXCLUDED` registration is owed (§8.2's coupled edit **(ii)**).

### 5.3 The zero-row exemption is NOT available — and no pure/envelope row is owed

- **Why the exemption is unavailable:** the invariant is a **time-ordering/state property over a real store** (which
  index was installed under which epoch, and what a running process then reports). It is register-expressible and
  falsifiable **today** with **no new symbol** — the entry point and the seam are lib-visible, and the route is a
  spawn away. The unit is **code-bearing**, so `PBT-GATE-MANDATORY`'s doc/config-only exemption does not apply.
- **Why no pure/envelope row:** the only pure function in play — `vector_index_is_fresh(snapshot, store_epoch)`
  (`src/store/mod.rs:951-953`) — is **already registered** (`P-IM-16`/`P-SM-8`). A row asserting *"freshness read off
  source text"* is **forbidden** (§10.3 form 3).
- **The register is NOT zero-row; the DOSSIER is.** Two different things, neither conflated (§1.3).

### 5.4 The concurrency posture — a DECLINE, stated as one (C7)

1. **No CAS. No single-flight guard. No lock.** Two overlapping calls both walk the corpus; **the later install
   wins** (last-writer-wins). **The hazard is stated, and it is bounded:** the predicate keeps every *observer*
   honest — a losing writer installs a snapshot stamped with **the epoch it captured**, so a concurrently-moved
   store reads **`false`** and its leg refuses FS-14 — and **the cost is duplicated work plus a wasted persist, never
   a false claim.** **The freshness predicate is RE-READ at every consultation** (the flag site `:6082`, both
   refusing legs, the fusion site), which is why no observer can see a foreign-epoch index as fresh.
2. **No cap, no budget, no deadline** (§1.2 item 2). The walk is **unbounded in `n`** and strictly sequential
   (`src/store/mod.rs:7972-7985`), so the route's latency is the corpus's.
3. **The store's own concurrency decisions are NOT amended:** `SHARDED-RWLOCK-STORE` (`docs/decisions.md:109`, no
   global lock) and `IMMUTABLE-DERIVED-SNAPSHOT` (`:110`, an immutable `Arc` swapped atomically) both **stand** — the
   route installs through the pinned single private site and takes no lock beyond it.
4. **`WRITER-ACTOR-JOURNAL` (`:111`) stays held** — the route is not a writer actor and adds no background task,
   timer, thread or feed.
5. **The DISCLOSED WIDENING of §1.4 is part of this posture** and is recorded against `U5-ADV-2` (§8.5 item 3).
6. **A `docs/decisions.md` ACTIVE row IS owed (C6)** — §8.5 item 8 pins its content and **its boundary**: a row is
   owed **because** the unit (i) adds a public item, (ii) adds the **first runtime writer** of the derived cache, and
   (iii) reopens a **trigger** question the vehicle's withdrawal had closed. **Nothing else in `docs/decisions.md`
   moves** — in particular `:109`/`:110`/`:111` and `:118`'s `PBT-GATE-MANDATORY`.

### 5.5 Is the user-flow-audit live gate triggered? — **NO** (measured, `docs/specs/user-flow-audit.md`)

**`docs/specs/user-flow-audit.md` does not exist in this tree.** Instrument: a glob for `user-flow-audit*` under
`docs/specs/` returns **0 files**, and a `docs/`-wide search finds only records *saying* it is absent
(`docs/specs/dd1-durable-store-live-report.md:227`, `docs/specs/engine-transport-auth-live-report.md:409-410`,
`docs/specs/sse-response-surface.md:1780-1789`, `docs/specs/u5-install-seam-epoch.md:1123-1130`); a `tests/`-wide
search for `user.flow|UFA|flow-audit` returns **0** matches. Consequences, stated plainly: **(i)** no matrix exists to
satisfy; **(ii)** this unit has **no UI and no MCP surface** (`AGENTS.md` D4 — Gnosis is a headless backend), so a
"live" cell here is a **spawned-bin HTTP observation**, never a rendered app; **(iii)** the `D-GP-UFA` duty is
**not triggered** and **must not be claimed by this unit's spec**.

---

## 6. The cell set (the red set)

**Layer statement first (RCA-12), because the split is load-bearing.** The cells divide **three ways** and **none of
the three can be moved to another layer without becoming vacuous**: the **route-presence + outcome table + the
flag/leg joint read are assembled/bin layer** (only a spawned bin has a route; the lib has no route concept — **and
that is exactly why the joint-read-false witness is a spawned cell, `R-C12`: the divergence it drives is a fact about
the SERVE, not about the store**); the **outcome-mapping and the epoch-pinning/persist-pairing are lib layer** (they
are properties of the entry point the route must not re-implement — **and the DIRECT store reads a spawned fixture
cannot make, such as `vector_index_is_fresh(&store.snapshot(), store.epoch())` and
`embedding_provider().is_some()`, belong to this layer and are named as the secondary halves of their cells, round 6**);
and **the handler's region/placement is source-text** (a shape claim about where a function sits, which no
behavioural cell can state).

**The red-set shape (an estimate, the register's authority being §5):** **12 cells across the three layers**
*(**round 6: `R-C12` is added**, and the round-4 `R-C11` adds four const-level checks inside the band)*,
**≈ 54–94 executed cases** (the derived figure is the TestWriter's, §10.1), **Σ caps ≤ 400** (`Σ = 128`).

### 6.1 `R-C1` — the route-presence red (**source-text primary + lib**) — round 4: **the `index_rebuilt ∉ code_table()` conjunct is NOT here; it is `R-C11` (§6.11)**, so this cell's shape stays the round-3-verified one

**Assertion, in this order:**
1. **the MEMBERSHIP half FIRST:** `route_bijection()` carries the pinned `("POST /engine/maintenance",
   "engine_maintenance_handler")` row **verbatim** (a positive row check — a count of 22 is satisfiable by 21 landed
   rows plus any 22nd path, including one that fails a sweep);
2. `route_bijection().len() == 22`;
3. the path and handler pass the **nine** sweeps of §4.1, **including** the `vector`/`index` pair;
4. `fn router`'s own item region declares **19** `.route(` calls, one of them the new row;
5. the handler's region **lies outside `boot_region`** — **and it does so BY POSITION: the handler is defined before
   `fn parse_port` (`src/bin/gnosis_server.rs:65`), the pinned and only conforming position (§4.2 item 1)** — and
   carries **no** `std::env::` read and no `eprintln!` **in its OWN item region** (the round-1 alternative placement
   would have put the handler inside the region that also holds the bin's own `std::env::args()` read at `:66`, which
   is why the position is pinned rather than the check re-scoped);
6. the file's `.swap_snapshot(` count is still **1** (`src/store/durable.rs`) and `src/store/mod.rs`'s is still
   **0** — *asserted as a **kept-green pin**, not as a re-derivation*.

**Expected today-status: RED** — the 22nd row does not exist (the table carries 21, `src/server.rs:86-118`), the
membership check fails, `len() == 22` fails, and `fn router` carries 18 `.route(` calls. **This is the cheapest
behavioural-adjacent red, and it is honest.** Its **counter-implementation** exclusion: an extra path that fails a
sweep, and a 22nd row whose handler is a name some other row already carries.

### 6.2 `R-C2` — the outcome→status table, JOINT with the flag/leg and the HITS membership (**spawned-bin live**) — the flagship cell

**Fixture:** a `Reachable` boot with a **wired** provider (a stub answering `/api/tags` and `/api/embed`) over a
**live-seeded non-empty corpus** (the closed unit's seeder shape: `gnosis::open_store(&StoreConfig::durable(path))`
+ the public mutators, `≥ 1` embeddable node, the derived cache **absent** so the boot takes the rebuild path).

**Assertions, in this order:**
1. **the mutation FIRST:** mutate through the bin's own CRUD route (`POST /wikis`, `createWiki`) so `store.epoch()`
   moves — the `e06` precedent (`tests/blind_u6_vector_index_freshness_greens.rs:1828-1835`) — **and observe the
   epoch moved** (the delta clause, §6.5's discipline applied here because the flagship's premise is the same);
2. **the stale state, BEFORE any repair:** `GET /engine/status` reads `subsystems.vector == false` **AND** a
   `mode=vector` query is **503 `vector_index_unavailable`** — **never a 200**; the flag must be `false` and the leg
   must refuse, and the refusal's `code` is `server_status(&e)`'s own (`engine_unavailable` (FS-8) on the not-`Ready` shapes, `vector_index_unavailable` (FS-14) on the `Ready` one) — **`vector_index_unavailable` (FS-14) on the `Ready`/epoch axis and `engine_unavailable` (FS-8) on the not-`Ready`/engine-state axis**; ***(ROUND-8 REMAND, 2026-09-27 — the route's 503 `code` follows the leg: `engine_unavailable` (FS-8) on the engine-state axis / `vector_index_unavailable` (FS-14) on the `Ready` axis; `R-C12`'s corrected pins at §6.12 steps 1/3/4 are the authority for the former.***)*** 
3. **the repair:** `POST /engine/maintenance` (with the token) ⇒ **200**, body `code == "index_rebuilt"`;
4. **THE JOINT READ (the clause that forbids a 200 diverging from the flag):** immediately after, on the **same**
   process — `GET /engine/status` reads `subsystems.vector == true`; a `mode=vector` query answers **200** **and its
   hits include the seeded `(documentId, nodeId)` identity** (membership, and the hit set is **non-empty**).
   **WHICH CELL OWNS THE PREDICATE READ, STATED BECAUSE THE SPAWNED HALF CANNOT MAKE IT (round 6, NOTE (b)): the
   `vector_index_is_fresh(&store.snapshot(), store.epoch())` term is a DIRECT store read and is therefore owned by
   the LIB fixture — this cell's spawned half holds NO `Arc<Store>`** (its handle is `Spawned`
   (`tests/blind_u6_vector_index_freshness_greens.rs:481-485`, whose fields are `child`/`base`/`stderr_path` only) and
   the bin exposes no route that returns the predicate or the snapshot), **and no cell may claim the spawned half reads
   it.** The spawned cell's step-4 terms are the **WIRE** terms only — the flag via `GET /engine/status` and the
   **leg + hits membership** via the `mode=vector` probe; **the predicate term is asserted at the lib layer by `R-C2`'s
   own lib companion fixture**, which performs the same repair in-process over the same store shape and reads
   `vector_index_is_fresh` directly (`R-C5` clause 3's read form). **The three terms are thus owned by name:** the
   predicate by the **lib** half, the flag and the served leg by the **spawned** half.
5. **idempotence:** a **second** `POST` on the now-fresh index ⇒ **200** again, the flag still `true`, the stamp
   **unmoved**, and the probe still 200-with-hits;
6. **the negative control, kept green:** a `GET /engine/status` **alone** on a stale store does **not** repair it
   (§6.8's kept-green status-read control);
7. **THE JOINT-READ-FALSE ARM'S EPOCH-AXIS INSTRUMENT — STRUCK, WITH ITS REACHABILITY RECORDED AS A NON-EXECUTED
   ARGUMENT (round 4; the round-3 MUST-FIX both legs reached independently), EXACTLY AS THE CLOSED UNIT STRUCK
   `P-IM-51`(c)** — see **§6.2a** immediately below: **this cell has SIX ordered steps, not seven**, and **no cell
   drives the `{Ok(true), store moved between the verify and the handler's read}` interleaving.** **The ARM ITSELF is
   no longer unwitnessed, and this step must not be read as saying so (round 6):** its **engine-state axis** is driven
   by **`R-C12` (§6.12)**, a separate spawned-bin cell — **this cell keeps six steps and adds no seventh**. The round-2
   step 7 text is
   superseded in place by §6.2a rather than deleted, and the cell's coverage of §4.5's post-call joint read is
   **step 4's positive half** (the read *is* performed on every call; what is unwitnessed **here** is the read coming
   back false on the epoch axis), stated so this strike cannot be read as a licence to drop the joint read from the
   handler.

**Expected today-status: RED at (3)** — the route does not exist, so the call answers **404** (an unpinned path).
**(1)–(2) are GREEN today** (that is the landed `e06` behaviour) and are the cell's **pre-condition evidence, never a
licence to weaken (3)–(6)**; **the cell's RED is (3)'s 404.** *(**The round-2 sentence that made (7) red *"for the same
reason as (3)"* is superseded by §6.2a's epoch-axis strike**: that instrument is gone, the cell has **six** ordered
steps, and "(7)" no
longer names one — kept here as the dated record so a reader can see what moved.)* **Counter-implementations
excluded:** a route wired to a no-op build (caught by (4)'s hits membership, not
by the 200); a route that answers 200 without installing (caught by (4)'s flag read); an "already fresh ⇒ skip"
implementation (caught by (5)'s `Ok(true)`-equivalent shape, i.e. a second 200 rather than an error); **a route that
answers 200 on the strength of the entry point's return value alone — the counter-implementation the struck (7) was to
catch, and which is now **excluded by clause (4)'s flag read** here **and, for the engine-state divergence, by
`R-C12` (§6.12): a handler that skips the joint read satisfies neither (4) nor `R-C12`**.

### 6.2a The joint-read-false arm — **the EPOCH-axis instrument is STRUCK; the ENGINE-STATE axis is DRIVEN (`R-C12`)** — round 6 re-scope of the round-4 record

> ***(SPEC-GATE ROUND 6 (2026-09-27) — THE ROUND-4 STRIKE IS SCOPED TO ONE AXIS, AND THE ARM KEEPS A WITNESS.*** The arm
> that round 2 added as `R-C2`'s seventh ordered step — *"commit one further mutation from the fixture's own seam
> **between the entry point's return and the handler's joint read**, then assert the route answers 503"* — is
> **STRUCK as `R-C2`'s step and as an EPOCH-AXIS register limb**, and it is demoted to a **NON-EXECUTED ARGUMENT**
> exactly as the closed unit struck `P-IM-51`(c) (`docs/specs/u5-install-seam-epoch.md` §3.6 item 1 / §5.1: *"The
> register's `∀` must quantify over states a TestWriter can drive; 'driven where reachable' resolved to nowhere"*).
> **The ground, measured in round 3 by both legs independently and re-read this pass, is the EPOCH axis and only the
> epoch axis:** the window between the entry point's verify (step 3 of §3.1) and the handler's joint read (§4.6)
> contains **no seam, no yield and no test-reachable handle** — `install_validated_cache`
> (`src/store/durable.rs:1789-1802`) and the persist leg (`:815-872`) take no test-reachable argument, and on the
> spawned-bin fixture the test holds **no `Arc<Store>`** at all, its handle being the bin's own HTTP routes. **What
> round 5 established — and this marker applies — is that row 1b has a SECOND divergence axis (the ENGINE STATE) whose
> fixture is fully deterministic, so the arm is NOT witnessless: `R-C12` (§6.12) drives it.** The arm's contract in
> §4.5 row 1b stands unchanged: the handler still performs §4.6's joint read *after* the entry point returns, and still
> takes the `VectorIndexUnavailable` refusal path — on **either** axis — when the read does not hold. **What is
> withdrawn is the claim that a cell drives the read false on the EPOCH axis.** Five consequences, each stated so
> nothing is left to inference:*
>
> 1. **`P-IM-52` has SIX driven limbs** (§5.2): installed-and-fresh, no-provider, build-`Err`, raced-and-discarded,
>    idempotent-second-call, **and the joint-read-false limb — driven by `R-C12` on the engine-state axis**. `P-IM-52`'s
>    *totality* claim is **totality over the states a cell DRIVES**, said in those words, and the **one state inside it
>    that is not driven is the EPOCH-axis interleaving**, named here and at §9.3 item 12. *(The round-4 reading — FIVE
>    limbs, with the sixth *"asserted nowhere"* — is superseded in place and kept as the dated record, because it
>    conflated the arm with its epoch-axis instrument.)*
> 2. **The only fixture-controlled injection point into the BUILD is the provider's `embed`**
>    (`src/store/mod.rs:7980-7983`), and it runs **inside** the build — i.e. **before** the entry point's verify — so a
>    provider-driven mutation on a `Ready`/wired boot makes the verify return `Ok(false)` and the arm **degrades to
>    §2.3 cause 1 / row 2** (which `R-C5` and `R-C2` step 3 already drive). **A timing-driven interleaving is the very
>    class §10.3 form 2 forbids** (a sleep-driven race), so it is not an alternative instrument; it is a forbidden one.
>    **THE PROVIDER'S `embed` IS ALSO THE ENGINE-STATE FIXTURE'S INSTRUMENT, AND IT IS DETERMINISTIC THERE — the
>    distinction is the whole of round 6:** a stub that answers `/api/tags` and **fails the FIRST `embed`** makes the
>    **boot's own build** fail (`src/bin/gnosis_server.rs:1223`) **while the provider stays wired** (`:1237-1238`) and
>    `Degraded` is applied (`:1240`). No later `embed` mutation is needed at all: the divergence between the entry
>    point's `Ok(true)` and the handler's joint read is **the engine state itself**, which no route writes
>    (`boot_wiring` is its only writer, `src/lib.rs:108-112`). **So the provider instrument drives row 1b on the
>    engine-state axis and row 2 on the epoch axis — and the round-3 finding, read against both axes, is that it is not
>    an epoch-axis instrument.**
> 3. **The nearer instrument is named and REFUSED, with its reason printed — `commit_seam`.** The landed, test-only
>    **`RagStore::commit_seam(Option<CommitSeamHook>)`** (`src/store/mod.rs:2542-2561`, `#[doc(hidden)] pub`, no `src/`
>    call site installs a hook, `:2549-2555`) fires at `"head-published"` **immediately before `epoch.store`**
>    (`:2579-2582`) and *"may park the committing thread"*, so it **could** deterministically pin a mutation at the
>    *"data committed, epoch not yet published"* instant with no sleep. **It is nevertheless refused here, on the same
>    ground the closed unit refused it (`docs/specs/u5-install-seam-epoch.md:721-729`) and on one more:**
>    - **(a)** it fires on the **committing thread**, so the parked mutation's *release* is a second thread's act, and
>      **the moment row 1b needs is a release strictly between the entry point's verify and the handler's joint read
>      — inside the handler's own synchronous request** — which no seam reaches. The route call is one blocking HTTP
>      request from the test's point of view: there is no interleaving point in it that a test can occupy.
>    - **(b)** **its parked instant is not row 1b's state.** While the commit is parked, `epoch.store` has not run, so
>      `vector_index_is_fresh` is **not** false; releasing it *after* the repair's `Ok(true)` would make the install
>      **newer** than the parked mutation's epoch publish, so the post-release read is `false` because the **epoch**
>      moved past the **install** — which is §2.3 cause 3 / row 3's shape (installed, then stale), **not** row 1b's
>      (`Ok(true)` whose verify was already stale at answer time). A `commit_seam`-driven cell would therefore
>      **assert a different row under row 1b's name**, the precise miscount §10.3 form 6 exists to prevent.
>    - **(c)** the closed unit's third ground still holds: on the spawned half the test holds **no `Arc<Store>`**, and
>      `commit_seam` takes `&self`, so the only half where it could be called at all is the lib half — where there is
>      no handler and therefore no joint read.
> 4. **What is drivable on the EPOCH axis is claimed instead, at the LIB layer, with its own name:** *"an `Ok(true)`
>    is not a licence to answer 200"* is exercised in the only direction a lib fixture can drive it honestly —
>    **`R-C5` clause 3's quiescent inverse** (`Ok(true)`, the flag `true`, the predicate `true`, the epoch unmoved)
>    **followed, in this unit's `R-C5`, by a committed mutation and a post-mutation read that shows the triple `false` /
>    FS-14 / `(503,"vector_index_unavailable")`.** That is the **store-side** fact the route's joint read relies on; it
>    is **not** a route observation, and **no cell may report it as row 1b's witness** — the route cannot be involved
>    because the lib has no route. **§6.5's clause 3 carries it; §4.5 row 1b's own text keeps the contract.**
>    **AND THE ROUTE-SIDE WITNESS IS `R-C12`, which round 6 adds: the ENGINE-STATE axis is reached on a SPAWNED bin,
>    deterministically, so the route observation is no longer the missing half.** The division of labour, printed so
>    neither half is over-claimed: **`R-C5` clause 3 proves the store-side premise at lib (an `Ok(true)` followed by a
>    moved epoch reads `false`); `R-C12` proves the route's refusal at the wire, on a state where the epoch never
>    moves.** *(The round-4 sentence that made the lib clause the whole of what "IS drivable" is superseded here: it
>    was true of the epoch axis and silent about the engine-state axis.)*
> 5. **A cell written to drive the EPOCH-axis interleaving is a wrong red cell** (§10.3, the list's opening rule):
>    the only honest instruments are forbidden (form 2) or out of layer, and that interleaving's `∀` would quantify
>    over a state no cell can drive. **The reachability record for that axis is the deliverable, not an apology for a
>    missing test — and the arm's OTHER axis is delivered by `R-C12`.**)***
>
> ***(SPEC-GATE ROUND 6 — THE CELL `R-C12`, IN ONE SENTENCE, SO §6.2a AND §6.12 CANNOT DRIFT.*** A `Degraded` boot whose
> `Reachable` provider failed its first `embed` wires the provider **and** leaves the engine state non-`Ready`; a repair
> call then returns `Ok(true)`, installs a fresh index (`subsystems.vector` reads **`true`**), and the handler's joint
> read **still does not hold** — §4.6(3)'s `mode=vector` leg refuses because the engine state is not `Ready` — so the
> route answers **503 `engine_unavailable` (FS-8)**, which is §4.5 row 1b on its engine-state axis. ***(ROUND-8 REMAND, 2026-09-27 — the code differs by axis: `engine_unavailable` (FS-8) on the engine-state axis, `vector_index_unavailable` (FS-14) on the epoch/`Ready` axis.***)***  **No sleep, no seam,
> no second thread, no mutation during the window.** The full cell is **§6.12**.)***

### 6.3 `R-C3` — the no-provider arm (**lib primary; the FS-14 state is LIB-ONLY, the FS-8 arm is the spawned half**) — round-4 re-scope of round-3 critique MUST-FIX 1

**TWO LABELLED ARMS, and the fixture state decides which one a reader is looking at (round-2 critique finding 7).**
**AND THE ARMS' LAYERS DIFFER — ruled in round 4 (round-3 critique MUST-FIX 1), because in round 3 the two arms were
printed at one layer and one of them is unreachable there.**
The round-1 cell let one reading stand in for two distinguishable situations: **"no provider wired"** and **"engine
not `Ready`"** answer **503 `engine_unavailable` (FS-8)** on the non-`Ready` shapes and **503 `vector_index_unavailable` (FS-14)** on the `Ready` ones (FS-8 vs FS-14 differ in the *code and the reason*, and on a
non-`Ready` fixture the availability claim is never exercised). The spec therefore **splits the cell into two labelled
arms, each with its own pinned engine state:**

- **Arm FS-14 — THE LIB-ONLY ARM, RULED (round 4; round-3 critique MUST-FIX 1):** the fixture is a **lib/in-process**
  store and the arm exists **at the lib layer ONLY**. Its vehicle is the **fixture's own
  `store.set_engine_state(EngineState::Ready)`** (`src/store/mod.rs:2795`), called **without any
  `set_embedding_provider`**, so the refusal class is unambiguously **FS-14** and the assertion is about *the index*,
  not about *engine state*. **AND THE LAYER STATEMENT SAYS WHY THE ASSEMBLED BIN CANNOT EXHIBIT IT, in one clause:**
  the bin writes `EngineState` **only** from `boot_wiring` (`src/bin/gnosis_server.rs:1240`), and `boot_wiring`
  returns `Ready` **only** for `BootProvider::Reachable` (`src/lib.rs:108-112`) — **the one path that also wires the
  provider** (`:1237-1239`) — while the bin has **no route and no read that writes `engine_state`**, so
  *"`Ready` **and** no provider"* exists at **no reachable state of the assembled bin**. The FS-14 arm is therefore
  **lib-only by ruling, NOT by weakening**: a spawned cell may **not** claim it, and the spawned half's second arm is
  the FS-8 arm below, which **is** reachable there.
- **Arm FS-8 (its own labelled arm, not a caveat — and the SPAWNED half's only second arm):** the **same** fixture
  **without** the `Ready` set, read as **FS-8** and asserted as such — *"the engine is not `Ready`"* is the reason
  here, and this arm exists so the FS-8 reading is **named** rather than inherited as an accident of fixture preamble.
  **On the spawned half this arm is the reachable one, and EXACTLY TWO boot shapes produce it, both named so the
  fixture can pick one — AND THE THIRD SHAPE THE ROUND-4 PRINTING LISTED HERE IS STRUCK, because it does NOT leave the
  provider unwired (round 6; the critique leg's MUST-FIX 1):** `BootProvider::Absent` ⇒
  `boot_wiring(BootProvider::Absent, …)` ⇒ `(Unavailable, false)` (`src/bin/gnosis_server.rs:1224`) and
  `BootProvider::Unreachable` ⇒ `boot_wiring(BootProvider::Unreachable, …)` ⇒ `(Degraded, false)` (`:1225`) — **each
  with NO provider wired** (`wired` is `None` on both: `:1142`/`:1148`), so the route's 503 is honest on both **and the
  entry point returns `Ok(false)` on both** (`store.embedding_provider()` is `None` ⇒
  `src/store/mod.rs:7947-7949`). **The struck third shape: a FAILED `Reachable` BUILD** (`:1223`) — it reaches the
  **same** `boot_wiring(BootProvider::Unreachable, …)` state, but it is **not** a second instance of this arm: `wired`
  is `Some` there (`:1140-1146`, set at `:1237-1238`), so `store.embedding_provider()` is `Some`, the entry point
  returns `Ok(true)` — **or `Err(EmbeddingUnavailable)` if the provider keeps failing** — and a successful repair
  installs at the live epoch, making the flag read **`true`**. **Its route observable is §4.5 row 1b's, and its cell is
  `R-C12` (§6.12); it is NOT this cell's, and it may NOT be used to satisfy this arm's `Ok(false)` / `false` / FS-8
  triple.** *(The round-4 printing's *"**or** a failed `Reachable` build ⇒ … each with **no provider wired**"* was
  FALSE on that shape and is superseded in place; `:1223` is cited here only to name what is struck.)* **The spawned
  cell asserts the FS-8 class and the lib cell asserts FS-14; neither may be reported as the other** (a cell that omits
  the `Ready` set and asserts FS-14 is asserting a state the fixture does not have; a **spawned** cell that asserts
  FS-14 is asserting a state the **bin cannot reach**; and a cell that reads `R-C12`'s `Ok(true)`/503 arm as this
  arm's is reporting a **different row** — §10.3 form 6's miscount). **(Round-1 critique finding 7's requirement is
  kept in force and RE-SCOPED by the round-4 ruling: `set_engine_state(EngineState::Ready)` on the FS-14 arm is
  REQUIRED and its vehicle named; the arm's layer is lib.)**

**Assertion (the two arms, each at its own layer):** on a store with **no provider wired** (the `Absent`-boot shape,
`src/bin/gnosis_server.rs:1224`; the `:1222` spelling is the round-1 record and lands two lines off), the entry point
returns **the not-installed outcome (`Ok(false)`)** **AND** the route answers **503 `engine_unavailable` (FS-8 — the gate fires first on a non-`Ready` store)** **AND**
the flag stays honestly `false` **AND** the leg refuses with **that arm's own class** — **FS-14 on the LIB arm** (the
`Ready` set, lib-only by the round-4 ruling above) and **FS-8 on the SPAWNED arm** (the `Degraded`/`Unavailable` boot
shape) — **the TRIPLE, never `Ok(false)` alone** (`Ok(false)` is shared by the no-provider and the
raced-and-discarded causes, §2.3). **Neither arm may be reported as the other, and neither arm may be reported at the
other's layer:** the FS-14 `Ready`-and-no-provider state is **lib-only** (the bin cannot reach it — see the ruling's
one clause above), and the FS-8 arm, which the bin reaches in **two** named boot shapes, does **not** witness FS-14.
**AND THE `Ok(false)` / "the flag stays honestly `false`" TERMS ARE ASSERTED ONLY ON THE NO-PROVIDER (UNWIRED) SHAPES
(round 6, stated as a clause rather than left to inference):** on **both** conforming shapes named above
(`Absent` ⇒ `Unavailable`, `Unreachable` ⇒ `Degraded`) `store.embedding_provider()` is **`None`**, which is what makes
`Ok(false)` and the `false` flag true of them. **A `Degraded` boot whose provider IS wired is NOT one of them** and may
not be used for this arm's triple — see the strike above and `R-C12`.
**Expected today-status: RED** on the route half (404 today); the lib half's `Ok(false)` is **satisfiable pre-fix by
the same cause**, which is why the triple is the assertion.

### 6.4 `R-C4` — the build-`Err` arm (**lib primary + spawned-bin live half**)

**Fixture:** a provider that fails on the *k*-th `embed`, using the closed unit's landed stub shape — a **200 whose
body lacks `embeddings`** (`tests/blind_u5_install_seam_doc_greens.rs:790-798`, its `fail_at` knob at `:791-795`).
**`k` IS GROUNDED ON THE LIB SIDE, AND THE SPAWNED SIDE IS RESTRICTED TO `k = 1` — the round-2 critique finding 6
ruling, stated as the spec's choice so the leg is drivable rather than aspirational:**

- **`n` is GROUNDED, not assumed:** the fixture's **embeddable-node count is pinned by construction** — the seeder
  creates exactly the nodes whose `node.value` is `Some` (only those are walked:
  `src/store/mod.rs:7960-7965`), and the cell's own assertion is written against **its own seeded count**, so `k = n`
  is computed from the fixture the cell just built, **not** from the corpus's size at large. **A cell must assert `n`
  (its seeded embeddable-node count) before it uses `k = n`** — a non-vacuity precondition in the same class as
  `R-C5` clause 1.
- **the lib half** drives **`k ∈ {1, n}`**;
- **the spawned half drives `k = 1` ONLY, explicitly** (the closed unit kept `k = n` **lib-only** for exactly this
  reason: on a spawned process the seeder's node count is not the spec's to fix, and a `k = n` probe there would
  silently degenerate into a `k = 1` probe or into no failure at all). *(The landed stub's reachability from the new
  fixture remains **UNVERIFIED** — §9.3 item 8 / §10.2 item 5; the ruling above is what the cell must do once that
  stub — or a new one — is in hand.)*

**Assertion:** the entry point returns **`Err(StoreError::EmbeddingUnavailable)`** **AND** the route answers **503
`embedding_unavailable`** (`server_status`'s existing pair, `src/server.rs:34`) **AND** the previous snapshot is
**`Arc::ptr_eq`-identical** to the snapshot held before the call (nothing partial is published —
`src/store/mod.rs:7978-7986`) **AND** the flag stays `false`. **Expected today-status: RED** on the route half (404);
the lib half's atomicity is GREEN today and exists so the **fix cannot introduce a partial publish**.

### 6.5 `R-C5` — the raced-repair cell, with the EPOCH-DELTA FIRST (**lib + a temp durable dir**) — round 4: clause 3 gains the post-mutation read

**Fixture:** a provider holding a `Weak<Store>` whose `embed` performs **one committed mutation** (a real public
mutation call made in-thread, e.g. `create_wiki` through `RagStore`) — the closed unit's `A-1` instrument, re-used.

**Assertions, in this order:**
1. **THE MANDATORY EPOCH-DELTA ASSERTION FIRST:** the mutation's own result is `Ok`-shaped **and** `store.epoch()`
   has **moved past** the value captured before the call. **Without this clause the cell is satisfiable by not
   writing**, and the mutation **need not change the corpus** — any committed mutation moves `epoch()` (the
   `publish_commit_head` seam, `src/store/mod.rs:2579-2582`). *This is a NON-VACUITY PRECONDITION, never evidence
   that the captured epoch was bound.*
2. the entry point returns the **not-installed outcome** — **whose pre-fix observable is the installed one** — **AND**
   `vector_index_is_fresh(&store.snapshot(), store.epoch())` is `false` **AND** the flag is `false` **AND** the
   refusing leg is `Err(StoreError::VectorIndexUnavailable)` ⇒ `(503, "vector_index_unavailable")` **AND** the
   post-call snapshot is **`Arc::ptr_eq`-identical** to the pre-call one;
3. **the quiescent inverse (on a second, unmutated store):** the call reports the **installed** outcome **AND** the
   flag is `true` **AND** the predicate is `true` **AND** — **the INVERSE epoch delta** — `store.epoch()` is
   **UNCHANGED** across the call (the assertion that catches an implementation which moves the store's epoch to
   satisfy the rule) **AND** the snapshot is **`Arc`-DIFFERENT** (the install did happen — the positive control);
   **AND THEN — the ROUND-4 ADDITION, which is the honest, lib-layer half of §4.5 row 1b's EPOCH-axis premise (that
   axis's instrument is struck, §6.2a; **the arm's engine-state axis is `R-C12`, a spawned cell**):** **commit one
   mutation on that same, now-fresh store from the test's own thread** (the test's own
   mutation is the lawful deterministic instrument here — no seam, no sleep) and read the triple **after** it: the
   predicate `vector_index_is_fresh(&store.snapshot(), store.epoch())` is `false` **AND** `subsystems.vector` is
   `false` **AND** the refusing leg is `Err(StoreError::VectorIndexUnavailable)` ⇒ `(503,"vector_index_unavailable")`.
   **What this clause proves, and what it does NOT:** it proves that **an `Ok(true)` return is not a licence to
   answer 200** at the level the entry point can speak about — the store's own reads agree element-wise with the
   refusal **one mutation later**. **It is NOT row 1b's witness and may not be reported as one:** row 1b is a
   statement about the **route's** post-call joint read (§4.6), and on a lib fixture there is **no handler and no
   joint read** — the mutation here lands **after the whole call has returned**, not inside a handler's window. A cell
   quoting this clause as evidence for the route is the miscount §6.2a item 4 forbids. **The route's own witness on the
   OTHER axis is `R-C12` (§6.12), and it is a spawned cell — this clause and that cell are the two halves, and neither
   may stand in for the other.**

**Expected today-status: RED.** The lib half's entry point does not exist (**a missing-symbol compile red**), and
clause 3's positive control cannot pass without it; **clause 3's round-4 post-mutation read reds with it** (it is
driven through the same non-existent symbol). **Counter-implementations excluded:** "always skip" (caught by
clause 3's `Ok(true)`), "move the epoch to satisfy the invariant" (caught by clause 3's inverse delta), "install a
discarded build" (caught by clause 2's `Arc::ptr_eq`).

### 6.6 `R-C6` — the persist-pairing cell, asserted **over `DerivedLoadOutcome` ONLY** (**lib primary + a source-text limb 4**) — round 4: the over-stamp exclusion re-pointed to the `Loaded` ⇒ `M-2` sequence

**The layer rule, stated because it is the whole cell:** the pairing is asserted **through the public outcome** —
`gnosis::open_store(&config)`'s **second result term**, a `DerivedLoadOutcome`
(`Loaded` / `Rebuilt { class }` / `Absent`, `docs/specs/durable-store-spec.md:1407`) — and **NEVER by a file name, a
directory listing or a file layout** (`durable-store-spec.md:1411`'s **G-4**: *no consumer may depend on a file name
or a layout*; the closed unit's `A-5` clause 3 states the same discipline).

**Assertions:**
1. **the successful-repair half:** after a **quiescent** successful call on a durable store, the **next `open_store`
   on the same path** reports **`Loaded`** — proof the artifact was written **under the epoch the store still sits
   at**, i.e. the captured one;
2. **the skipped half:** after a **discarded** call, the next `open_store` reports **`Rebuilt { class }`, never a
   false `Loaded`** — with the class read as its own value, **not** relaxed to "some `Rebuilt`". *(The expected class
   on a path where **nothing was ever written** is the cache-absent class `M-4`; the closed unit pins exactly this
   over `DerivedLoadOutcome` at its `A-5` clause 4 and the same pin governs here. Where the fixture has a
   **pre-existing** artifact (a second call on a store whose first call wrote one), the in-force class is **`M-2`** —
   the corpus epoch moved — and that is the reading the cell asserts there, by class, never by a bare `Rebuilt`.)*
   **THE OVER-STAMPING EXCLUSION, RESTATED SO IT NAMES THE OBSERVABLE IT ACTUALLY IS (round 4; round-3 critique
   SHOULD-FIX 3). The round-1/round-2 claim — *"an over-stamping persist is caught by clause 2"* — was FALSE for
   exactly the case it named:** on the **raced** arm an over-stamping persist is **bit-indistinguishable from a
   skip** — the store has already moved past the artifact's epoch, so **both** write-under-the-fresh-epoch and
   write-nothing leave the next `open_store` at **`M-2`**. **The instrument that DOES separate them, named by its
   pair and its sequence, is `R-C6` CLAUSE 1's `Loaded` FOLLOWED BY CLAUSE 2's `M-2`, on ONE path:**
   - **the sequence:** (a) a **quiescent** successful call writes under the captured epoch ⇒ `open_store` reads
     **`Loaded`** *(clause 1)*; (b) a **mutation now commits** (the fixture's own, in-process) and the artifact is
     therefore left **present at the captured epoch** while the store sits one epoch later; (c) a **second** call on
     that same path is put on the **discarded** arm — the entry point's verify fails — and the persist is reached
     **only if the implementation disobeys §2.2(b)(4)**; (d) the next `open_store` must read **`Rebuilt { M-2 }`**:
     the artifact is still the one (a) wrote, whose `corpus_epoch` is the **captured** epoch, and `load_validated_cache`
     compares it at `src/store/durable.rs:1372-1374` against a store whose epoch has since moved.
   - **what flips it:** a persist landing at the **POST-call epoch** — i.e. a mutation-triggered write stamped with
     the epoch read **after** the call (§2.2(a)(1)'s forbidden spelling) — would overwrite the artifact with
     `corpus_epoch == ` the store's current epoch and the next `open_store` would read **`Loaded`**, not `M-2`.
     **That is the flip clause 2 asserts, and it is deterministic: the mutation is the test's own, in-process, and the
     class is read through `DerivedLoadOutcome` alone (never a file name, a listing or a layout — the layer rule
     above).**
   - **the residual, printed rather than hidden:** on the **`M-4`-shaped** skipped arm (a path where nothing was ever
     written) a write-under-the-fresh-epoch lands on a path whose next `open_store` would read `Loaded` too, so clause
     2's `M-4` reading separates write-from-skip there as well; **what truly cannot be separated is a write and a skip
     that leave the artifact's `corpus_epoch` on the SAME value** — and that case does not arise for any implementation
     that stamps the value it read **after** the call, which is the spelling §2.2(a)(1) forbids by name.
3. **the ordering half (source-text, `P-TP-13` limb 4 — the STRENGTHENED form, round 2):** in the new function's
   region, the persist call is the **payload-taking form** `persist_derived_cache_payload(`, the **epoch argument is
   the same identifier the verify compared against**, that identifier is `let`-bound **before** the
   `build_boot_vector_index(` call, and the persist call's offset **follows** the build's and the install's offsets.
   *(The superseded round-1 wording — *"not `self.epoch()`/`store.epoch()` as that argument"* **and** *"its offset
   follows the `compose_boot_indexes(` call's offset"* — is kept as the dated record and is superseded **in place**:
   the expression check admits a `let`-bound re-read, and `compose_boot_indexes(` is not in this function's region at
   all (§3.2).)* **This half proves SHAPE, never freshness** (§10.3 form 14).

**Expected today-status: RED** (missing symbol for clauses 1–2's driver; clause 3's region does not exist).
**Counter-implementations excluded:** an **over-stamping persist** (caught by clause 2's **`Loaded` ⇒ `M-2` pair**,
in the sequence now printed there — an artifact stamped with the **post-call** epoch is what makes the next boot's M-2
term validate an index that does not cover the corpus, **and it is the `Loaded` reading that flips**; on the raced arm
alone the over-stamp is bit-indistinguishable from a skip, which is why the pair and its sequence are the
instrument); a **persist-before-install** (caught by clause 2's class and by clause 3's order); a persist that writes
under the epoch **it just read** (clause 2's `Loaded` would be a lie under the fixture's own movement).

### 6.7 `R-C7` — the `e06` SPLIT (**spawned-bin live**)

**`tests/blind_u6_vector_index_freshness_greens.rs:1808-1856` is NOT replaced.** Its **four** existing assertions are
**PRESERVED BYTE-FOR-BYTE** and the repair clause is **APPENDED**. **The citation set is RE-POINTED in round 2 to the
lines in force (round-1 validity finding 5 — three of the four round-1 citations were off by 2–11 lines, and
"preserved byte-for-byte" is only auditable against the right lines):**

| # | the preserved assertion | `file:line` **in force** (round-1 spelling kept as the record) | what it holds |
| --- | --- | --- | --- |
| — | **the fn's opening** (`#[tokio::test]` + the signature) | **`:1808-1809`** | the item this unit may **not** move |
| (i) | the **FRESH control** | **`:1818-1825`** *(round 1: `:1817-1825`)* | `state == "Ready"` + `subsystems.vector == true` + a 200 `mode=vector` probe on the boot's own index |
| (ii) | the **mutation** through the bin's own route | **`:1828-1835`** *(round 1: `:1827-1835`)* | `createWiki` answers `< 400` and commits |
| (iii) | **the flip and the loud refusal** | **`:1838-1848`** *(round 1: `:1837-1848`)* | `subsystems.vector == false` **and** the `mode=vector` probe is **503 `vector_index_unavailable`** (`:1848` carries the code token) |
| (iv) | **the hybrid-degrades clause** | **`:1851-1855`** *(round 1: `:1850-1855`)* | `mode=hybrid` answers **200** with `engine == "gnosis"` |

**The repair clause APPENDED after (iv)** is `R-C2`'s (3)/(4) pair — the repair call and the joint read. **The
fixture is `e06`'s own spawn**, so the repair clause needs the **seeded durable spine of `e05`/`e05b`**: `e06`'s own
spawn is **provider-only and has NO store path** (`Spawned::start(&[("GNOSIS_SERVER_OLLAMA_URL", …),
("GNOSIS_SERVER_OLLAMA_MODEL", …)])` at `:1811-1815`), so a repair whose persisted artifact must be observable
across a reopen — and, more bluntly, an **empty** store — cannot carry the clause.

**THE `e06` SPAWN RULING (round 2, critique finding 3) — RULED EXPLICITLY, because the round-1 clause could not be
appended as pinned.** The round-1 text fixed *"ONE cell … over `e05`/`e05b`'s seeded durable spine"* while forbidding
`e06` to move — and `e06`'s spawn carries **no store path**, i.e. its store is **in-memory**, so on it
`persist_derived_cache_payload` **returns immediately** (`src/store/durable.rs:822-827`: `let Some(dir) =
self.durable_dir() else { return; }` ⇒ the persist leg is **vacuous** there) and the cell could not witness the
persist half at all. **THE RULING: `e06`'s spawn `extra` triples MAY be replaced by the three-env seeded spine** —
i.e. `("GNOSIS_SERVER_OLLAMA_URL", …)` + `("GNOSIS_SERVER_OLLAMA_MODEL", …)` **plus the `GNOSIS_SERVER_STORE_PATH`
triple** (`e05`/`e05b`'s durable spine) — **and its four assertions (i)–(iv) are kept BYTE-FOR-BYTE, unweakened,
with their `file:line` content unchanged in meaning.** **A SECOND SPAWN IS *NOT* AUTHORIZED** (the *"ONE cell"* form
is kept), and the consequences of the ruling are stated so it is auditable rather than convenient:

- **what changes:** the spawn's env set (three entries instead of two) and the **store's locus** (a temp durable
  directory instead of in-memory) — nothing else;
- **why (i)–(iv) survive the change:** every one of the four is *"a fresh boot in a `Reachable` boot whose store has
  no post-boot mutation yet; then one mutation; then the same process re-read"* — none of them reads a store **path**,
  and the durable locus is the boot's own supported locus (`GNOSIS_SERVER_STORE_PATH` → `open_store(&config)`,
  `src/bin/gnosis_server.rs:1123`) with the derived cache **absent** so the boot still takes the **rebuild** path
  (i.e. (i)'s fresh control still reads `true` for the same reason it does today);
- **what the ruling buys:** the appended block can assert the **persist** half of §6.6 as well (the next `open_store`
  reports `Loaded`), and the hits membership has a real seeded corpus;
- **what the ruling does NOT license:** it does not move `e06`'s `fn`, its doc comment, its name, its `#[tokio::test]`
  attribute or any of (i)–(iv); it does not add a second cell or a second spawn; and it does not permit the appended
  block to make the **closed unit's** `B-1`/`B-2`/`B-3` doc-coordinates stale (the row this cell splits is the
  **battery's**, and the battery edit is §8.4 home 6).

**What the split may NOT do:** it may **not** move `e06` (that would break the closed unit's `B-1`/`B-2`/`B-3`
doc-coordinates and the battery's own record), it may **not** weaken any of (i)-(iv) to make room, and **the
503-before-repair assertion is this unit's *pre*-condition evidence** — removing it removes the proof that the flag
had actually flipped. **It is a split of ONE spawn's work into ONE cell with an appended block** (this file's
choice, printed so "split" is not ambiguous). **Expected today-status: the appended clause is RED** ("the repair
clause's call answers 404"); (i)–(iv) are GREEN today, **and they stay GREEN after the env-set replacement** — the
ruling above is what makes that claim auditable rather than assumed.

### 6.8 `R-C8` — the placement/region + the kept-green negatives (**source-text + lib + spawned-bin live**)

1. **The handler is outside `boot_region`** (`fn parse_port` … `TcpListener::bind`,
   `tests/dd1_gate4_host_findings.rs:556-560`) — **by the pinned position** (before `fn parse_port`,
   `src/bin/gnosis_server.rs:65`; §4.2 item 1, where the round-1 "or after `fn router`" alternative is struck as
   in-region); its **own item region** carries **no** `std::env::` read (the closed five-read set,
   `tests/dd1_durable_store_conformance.rs:2010-2052`) and **no** `eprintln!`.
2. **`P-IM-19`'s marker is once-only and unmoved** — the marker literal occurs **exactly once** in the bin, at
   `src/bin/gnosis_server.rs:1190`, and the route adds no second occurrence and no new diagnostic spelling.
3. **The kept-green negative control — its LAYER named, and the assertion that carries the claim named (round 2:
   validity finding 10 and critique NOTE 9):** `tests/props_gnosis_server.rs:10640-10654`'s *"a status read must NOT
   repair"* cell is **GREEN and unamended** — the route is the only repair vehicle. **This control is LIB, not wire:**
   it drives `store.get_engine_status().await` in-process (`:10645`) and makes **no HTTP request at all**, so it
   **cannot** be reported as a wire-level negative control. **The assertion that carries the claim is
   `!Arc::ptr_eq(&store.snapshot(), &before)` (`:10646`)** — the status read leaves the identical `Arc` behind. **The
   `|| !before.vectors.is_some()` term is a PRECONDITION, not a witness:** it guarantees the pre-read snapshot was
   index-bearing, and **the epoch term is the setup, not the claim** — `:10643` stamps the snapshot at
   `store.epoch() + 1`, i.e. stale purely in the epoch, which is *why* the `Arc`-identity assertion is a valid
   witness here; **an epoch-only forgery that swapped a snapshot would be caught by the `Arc` term and not by the
   `vectors` term.** **The wire-level half of this claim lives in `R-C2` step 6 and is labelled there** (a `GET
   /engine/status` alone over the spawned process), so the negative control is present at **both** layers while
   neither is mislabelled.
4. **The boot-region pins are unmoved (GREEN, unamended):** `gate4_02`'s counts and order
   (`tests/dd1_gate4_host_findings.rs:578-619`), `P-IM-18`'s composition block
   (`tests/props_gnosis_server.rs:9980-10054`), and the boot's FIVE-move order
   (`tests/auth_transport_conformance.rs:1272-1312`).

**Expected today-status: clause 1's handler half is RED** (the handler does not exist); clauses 2–4 are **GREEN
controls**.

### 6.9 `R-C9` — the fusion-tail preservation (**spawned-bin live**)

**Assertion, on `R-C2`'s spawn and after the mutation, BEFORE and AFTER the repair:** `mode=hybrid` answers **200**
both times, with its vector leg **empty** while the index is stale and **serving** once it is repaired; `engine ==
"gnosis"` in both reads; **no `Err`** on either (`src/store/mod.rs:7101-7105` — the fusion site consults the same
predicate with its refuse **suppressed**). **Expected today-status: the pre-repair half is GREEN today** (the landed
`e06` clause (iv)), **the post-repair half is RED** (it needs the route) — and the cell exists because the repair
must **not** narrow the fusion posture: a "repair" that made hybrid fail, or made it assert a stale hit, is the
counter-implementation excluded. **This cell carries a `P-SM-15` limb.**

### 6.10 `R-C10` — the register/budget witness (**lib primary**, const-level — a lib-layer cell that reads the register constants and their arithmetic and touches no store)

**Assertion, over THIS unit's own register constants only** (the closed unit's `u5ise_layer_budget_discipline`
precedent — its 3-row register carried a **fourth**, declared witness; `AUTH`'s 7-row register carried a **ninth**):
`rows.len() ≤ 8`; every cap `≤ 100`; **`Σ caps ≤ 400`**; every row's **executed `> 0`** and **`executed ≤ cap`**;
**`cases != cap`** per row; the cap total and the executed total are **two distinct constants**; and each row's
pinned `strat:` id and seed are printed. **Expected today-status: RED** (the constants do not exist). **This is a
same-unit DECLARED OBLIGATION rather than a property row** — it is not one of the `P-IM`/`P-SM`/`P-TP` rows (the row
limit is a ceiling, never a floor) and it carries **no cap of its own**.

### 6.11 `R-C11` — the body token is not a §11 row (**source-text + lib**, const-level) — ADDED round 4

**Why a cell and not a sentence (round-3 critique SHOULD-FIX 6):** `index_rebuilt` is a **MESSAGE-LEVEL token in a
route body**, chosen to be **neither a §11 wire code nor a transport spelling** — and that is the **second** time the
tree asserts this posture deliberately, so the **landed precedent is cited here rather than assumed**:
`resync_required` is machine-asserted as **not a §11 row** at `tests/blind_auth_transport_greens.rs:1597-1602` (the
loop over `TRANSPORT_SPELLINGS`, `:71-79`, asserting `!codes.contains(&spelling)` against `code_table()`) and at
`tests/blind_dd2_retention_trim_greens.rs:1009-1016` (`!codes.contains(&"resync_required")` plus
`from_wire("resync_required", None).is_none()`). **Without a cell, this unit's token would be the one such spelling in
the tree with no witness — and the temptation it invites (`index_rebuilt` drifting into the §11 map) would be
unreddened.**

**Assertion, in this order:**
1. `gnosis::wire::error::code_table()`'s row count is still **22** and its codes are pairwise distinct (the landed
   `autg22` shape, `tests/blind_auth_transport_greens.rs:1587-1596` — **kept green, not re-derived**);
2. **the token is NOT a §11 row:** `!codes.contains(&"index_rebuilt")` — **and it is asserted by its own name, never by
   adding it to the landed `TRANSPORT_SPELLINGS` roster**, whose fixed size `[&str; 7]` (`:71-79`) is **not this
   unit's to move** (a size change there would move a landed array's type and re-derive another unit's assertion);
3. **the token is not a `StoreError`:** `gnosis::wire::error::from_wire("index_rebuilt", None).is_none()`, the
   `:1604`/`blind_dd2:1014` shape;
4. **the route's 200 body carries it** — the membership half, read off `R-C2`'s repair response (`R-C2` step 3) —
   so the negative assertion cannot be satisfied by a route that renders some **other** token.

**WHAT THIS PIN DOES *NOT* ASSERT, STATED SO (2)–(3) ARE NOT OVER-READ (round 6, NOTE (g) — APPLIED, because the
answer is that NO cell of this unit makes either stronger claim):**
- **No cell asserts *"the 200 body's token is not `resync_required`'s value"* as such.** Clause (4) is the
  **membership** clause — the body carries `index_rebuilt` — and a body cannot carry two different values under one
  `code` key; that is why the inequality is entailed rather than separately asserted. **The pin is the membership
  clause plus (2)'s disjointness from `code_table()`, and nothing more.** A TestWriter may NOT report an explicit
  `code != "resync_required"` comparison as this cell's assertion: it would be a **second** spelling of the same fact
  and a second thing to keep in sync.
- **No cell asserts the general, tree-wide proposition *"no §11 code appears in a route body"*.** That claim is
  **false in this tree** — the U4 refusal bodies render §11 codes by design (`transport_error_response`, §4.4) — and
  this unit makes **no** claim about the landed routes' bodies. **The only body-token claim this unit pins is its
  OWN**: `index_rebuilt` is not a §11 row and not a `StoreError` (clauses 2–3), and it is the 200 body's `code`
  (clause 4). **A cell that widened this to a sweep over every route body would red on the landed refusal renders**
  and is therefore a wrong red cell. **What licenses this unit's token is the landed `resync_required` precedent
  (§4.4's citations), not a tree-wide convention.**

**Expected today-status: RED — and the RED is clause (4), not (2)/(3), which is stated rather than glossed:** the
route does not exist (404), so clause (4)'s membership read fails and the cell reddens today. **But note what
(2)/(3) do today: they PASS VACUOUSLY** (`index_rebuilt` does not exist in the tree yet, so "it is not in the §11 map"
is trivially true), and clause (1) is a **kept-green pin** (the landed `autg22`'s `22`, `:1587-1588`). **The cell's
value is therefore the pin it holds green AFTER the route lands** — the same "kept-green pin" discipline as
`R-C3`'s `Arc`-identity half and `R-C6`'s layer rule — **and a TestWriter must not report (2)/(3) as a behavioural
discovery.** **Counter-implementation excluded:** an implementation that renders the 200's `code` from
`server_status`/`wire_code()` (i.e. from the §11 map) — that would put a **§11 code** in the 200 body, and clause (2)
reds.**

### 6.12 `R-C12` — the `Degraded`-boot joint-read-false witness (**spawned-bin live**) — ADDED round 6

**Why a cell and not an exclusion (the round-5 critique leg's MUST-FIX 2), in one paragraph.** Round 5 established
that the `{`Ok(true)`, post-call joint read does not hold}` arm — §4.5's row 1b — is reachable **deterministically, on
the wire, with no injection, no seam and no sleep**, on a boot shape this unit's fixtures already build: a
**`Degraded` boot whose provider IS wired**. That is a witness, and a witness is worth a cell; so the round-4 strike
is **scoped to the epoch axis** (§6.2a) and the arm gets this cell. **The epoch-axis window remains unwitnessed and
non-executed** — that finding is not weakened by this cell, and this cell may not be reported as its witness.

**Fixture — and it is a boot shape, not a mutation:** a **temp durable store path** (`GNOSIS_SERVER_STORE_PATH`, the
`e05`/`e05b`/`R-C7` spine) with a **live-seeded non-empty corpus**, plus a provider stub that **answers `/api/tags`
successfully** and **fails the FIRST `embed`** (a 200 whose body lacks `embeddings` — the `R-C4` stub shape,
`tests/blind_u5_install_seam_doc_greens.rs:790-798`, with its `fail_at` knob set to the boot build's first call).
Two consequences are **guaranteed by the bin's own code and are asserted as PRECONDITIONS before the repair** — this
is not a race and must not be written as one:

1. **the boot's build fails** ⇒ `compose_boot_indexes` returns `Err` ⇒ `boot_wiring(BootProvider::Unreachable, …)`
   (`src/bin/gnosis_server.rs:1223`), so the **engine state is `Degraded`** and the snapshot carries **no** vector
   index (`built.ok().flatten()` is `None`);
2. **the provider is nevertheless WIRED** — `wired` is `Some` on this arm (`:1140-1146`) and
   `store.set_embedding_provider(provider)` runs at `:1237-1238`; the boot applies `Degraded` at `:1240`. **This is
   the shape's whole point and it is the round-5 finding:** the `Degraded` state and the wired provider are
   **independent** on this arm, which is why `boot_wiring`'s `Ready`-iff-wired rule (`src/lib.rs:108-112`) does not
   apply to it.

**Assertions, in this order:**
1. **THE PRECONDITIONS FIRST:** `GET /engine/status` reads `state != "Ready"` (the `Degraded` word) **AND**
   `subsystems.vector == false` **AND** the `mode=vector` probe answers **503 `engine_unavailable` (FS-8)** — ***(ROUND-7 REMAND, 2026-09-27 — round-7 critique MUST-FIX: on the `R-C12` fixture (`Degraded`, provider wired) the pre-READY gate returns **`Err(StoreError::EngineUnavailable)` ⇒ `(503, "engine_unavailable")` (FS-8)** — `src/store/mod.rs:5940-5942` precedes the freshness leg (`:7015-7017`), and `mode=vector` therefore never reaches `VectorIndexUnavailable` on that boot. The three `vector_index_unavailable` pins at this cell are re-pointed to **`engine_unavailable`**, with the landed precedents cited: `tests/blind_u5_install_seam_doc_greens.rs:1458-1491` (*"FS-8, never FS-14, because the pre-READY gate precedes freshness"*) and `tests/blind_u6_vector_index_freshness_greens.rs:1892-1963` (`B-3`). The `VectorIndexUnavailable` spelling remains correct for the **§6.3 unwired-shape** arms, where the store IS `Ready`.***)*** 
   **and this refusal is FS-8 by reason** (the engine is not `Ready`; `src/store/mod.rs:5940-5942` gates on
   `engine_state != EngineState::Ready` **before** any index question is asked). *(Non-vacuity: the cell must assert
   these BEFORE calling the route, so a fixture that silently booted `Ready` reddens here rather than passing by
   accident.)*
2. **the provider-is-wired premise is asserted at the LIB half of the same fixture — AS A PRECONDITION ONLY, and the
   difference is load-bearing (round 6):** a lib/in-process store carrying the same seed, the same provider and
   `EngineState::Degraded` reports `store.embedding_provider().is_some()` **AND** (its snapshot being `DerivedIndexes`
   with no vectors, as on this boot) `subsystems.vector == false` — i.e. **exactly the pair of facts the boot shape
   guarantees, and nothing more.** The **spawned** half cannot make these reads (it holds no `Arc<Store>`, §6.2's step
   4), so the premise is owned by this cell's **lib companion fixture**. **What the lib half may NOT be used for, stated
   so it is not over-read: it cannot observe the arm.** A lib fixture whose store has no wired index cannot reach
   `Ok(true)`, and one that reached `Ok(true)` would have to install itself — i.e. it would be `R-C5`'s fixture
   (the epoch axis) and could say nothing about a **served** leg. **The joint-read divergence (step 4) is a property of
   the ASSEMBLED bin, and no lib read may be reported as its witness** — the same discipline §6.5's clause 3 carries.
3. **the repair:** `POST /engine/maintenance` **with the token** ⇒ **503** with body `code ==
   "engine_unavailable"` — **not 200, and not `embedding_unavailable`**. *(The entry point's own outcome on ***(ROUND-7 REMAND, 2026-09-27 — round-7 critique MUST-FIX: on the `R-C12` fixture (`Degraded`, provider wired) the pre-READY gate returns **`Err(StoreError::EngineUnavailable)` ⇒ `(503, "engine_unavailable")` (FS-8)** — `src/store/mod.rs:5940-5942` precedes the freshness leg (`:7015-7017`), and `mode=vector` therefore never reaches `VectorIndexUnavailable` on that boot. The three `vector_index_unavailable` pins at this cell are re-pointed to **`engine_unavailable`**, with the landed precedents cited: `tests/blind_u5_install_seam_doc_greens.rs:1458-1491` (*"FS-8, never FS-14, because the pre-READY gate precedes freshness"*) and `tests/blind_u6_vector_index_freshness_greens.rs:1892-1963` (`B-3`). The `VectorIndexUnavailable` spelling remains correct for the **§6.3 unwired-shape** arms, where the store IS `Ready`.***)*** 
   this arm is `Ok(true)` where the stub fails once: the provider is `Some`, the second `embed` succeeds, the verify
   holds, the index is installed and persisted; where the stub fails every `embed` the entry point returns
   `Err(EmbeddingUnavailable)` and the route answers `embedding_unavailable` instead — **the fixture must therefore
   fail the FIRST `embed` ONLY**, and the cell asserts the one-failure knob as its own precondition, so the arm it
   drives is `Ok(true)` and not `R-C4`'s.)*
4. **THE POST-CALL JOINT READ, WHICH IS THE POINT:** on the **same** process, immediately after —
   `GET /engine/status` reads `subsystems.vector == true` (the index IS fresh: it was installed under the epoch
   the store still sits at, and `src/store/mod.rs:6082` derives the flag from the predicate alone, with **no**
   engine-state term) **AND** `state` is still **`Degraded`** **AND** the `mode=vector` probe **still answers 503
   `engine_unavailable` (FS-8)** ***— ROUND-7 REMAND, 2026-09-27 (round-7 critique MUST-FIX): the pre-READY gate
   (`src/store/mod.rs:5940-5942`) precedes the freshness leg (`:7015-7017`), so on THIS fixture the leg never reaches
   `VectorIndexUnavailable`; the landed precedents assert exactly this code on this boot shape
   (`tests/blind_u5_install_seam_doc_greens.rs:1458-1491`; `tests/blind_u6_vector_index_freshness_greens.rs:1892-1963` = `B-3`).
   The `vector_index_unavailable` spelling stands for the **§6.3 unwired-shape** arms, where the store IS `Ready`.***
   **So §4.6's joint read does NOT hold — at its (3) term — while the entry point
   returned `Ok(true)`: this is §4.5 row 1b, and the handler's refusal is row 1b's 503.** The cell states the
   divergence **at the served-leg axis, not at the flag axis**, in those words, so it is not read as the epoch race.
5. **the epoch is UNMOVED across the whole cell:** **no mutation commits during this cell at all** — asserted by the
   wire observations themselves (the flag turns `true` **without** a repair-visible corpus change, and no CRUD or
   mutation call is made anywhere in the cell) — which is exactly what distinguishes it from `R-C5`, whose fixture
   commits a mutation from the provider's `embed`, and from the epoch-axis interleaving §6.2a records as
   non-executed. *(A lib read of `store.epoch()` is permitted as a **secondary** check only where the fixture's lib
   half legitimately holds the same store; it may **not** be reported as evidence about the spawned store, which the
   test cannot reach.)*
6. **the counter-implementation the cell excludes:** a handler that answers **200** on the strength of the entry
   point's `Ok(true)` return alone. **Such a handler passes `R-C2` steps 3–4 (a `Ready`/wired quiescent store) and
   `R-C5` (lib, no handler) and reddens ONLY here** — which is the coverage `R-C12` adds and the reason it is not a
   restatement of any landed cell.

**Expected today-status: RED** — the route does not exist, so step 3's call answers **404** (steps 1–2 are GREEN
today, and they are this cell's **precondition evidence**, never a licence to weaken 3–6). **Layer: spawned-bin live
(primary)**, with the precondition read of step 2 as its **named secondary half** (and **not** as a witness of the
arm). **Register: `P-IM-52`'s
sixth driven limb + `P-SM-15`(b) on its engine-state axis.** **`R-C12` adds NO register row and moves NO cap** (§5.2).

### 6.13 The cell ↔ register ↔ count ledger (the TestWriter's derivation table)

| cell | layer | the register row(s) it drives | the entry-point outcome it exercises | expected today-status |
| --- | --- | --- | --- | --- |
| `R-C1` | **source-text (primary)** + lib (the `route_bijection()` membership/`len` half) | `P-IM-52` (membership), `P-TP-13` limbs 1–3 | — (presence only) | **RED** |
| `R-C2` | spawned-bin live | `P-IM-52` (**six** driven limbs), `P-SM-15` | installed-and-fresh + idempotent (**steps 1–6; the seventh step's epoch-axis instrument is STRUCK and its engine-state axis is `R-C12` — §6.2a**) | **RED at (3)** |
| `R-C3` | **lib (primary)** + spawn (the FS-8 arm) | `P-IM-52` | no-provider (the **FS-14 `Ready` arm — LIB-ONLY by the round-4 ruling** — and the **FS-8 arm**, labelled) | **RED** (route half) |
| `R-C4` | **lib (primary)** + spawn | `P-IM-52` | build `Err` | **RED** (route half) |
| `R-C5` | lib | `P-IM-52`, `P-SM-15` | raced-and-discarded + the quiescent inverse + **the round-4 post-mutation read** | **RED** (compile) |
| `R-C6` | **lib (primary)** + source-text | `P-IM-52`, `P-TP-13` limb 4 | persist pairing (skipped + written), **incl. the `Loaded` ⇒ `M-2` over-stamp sequence** | **RED** (compile) |
| `R-C7` | spawned-bin live | `P-IM-52`, `P-SM-15` | the appended repair clause | **RED** (appended half) |
| `R-C8` | source-text (primary) + live control | `P-TP-13` limbs 1–3, `P-SM-15` (c) | — (kept-green negatives) | **partly RED**, 3 controls GREEN |
| `R-C9` | spawned-bin live | `P-SM-15` (d) | — (tail preservation) | **post-repair half RED** |
| `R-C10` | **lib (const-level)** | the **budget-discipline witness** (the 4th) | — | **RED** (no constants exist) |
| `R-C11` | **source-text (primary)** + lib (const-level) | `P-IM-52`'s route-shape conjunct (the `code` token) | — (the token's §11-disjointness) | **RED (via clause (4)'s 404)** — clauses (2)/(3) are vacuous-GREEN today and clause (1) is a kept-green pin |
| `R-C12` | **spawned-bin live (primary)** + lib (its provider-wired and epoch-read halves — **named secondary**) | `P-IM-52` (**the sixth driven limb**), `P-SM-15` (b) on its engine-state axis | **`Ok(true)` + a joint read that does NOT hold** — the `Degraded`-boot arm, refusal at §4.6(3) | **RED** (clause 3's 404; clauses 1–2 are GREEN preconditions) |

**Counted from this table, and printed so the caps can be checked against the cells — CORRECTED IN ROUND 6
(the `R-C10` omission and the `R-C12` addition; SHOULD-FIX + NOTE (a)):** **13 entries** over **12 distinct cells** =
**5 lib** (`R-C3`, `R-C4`, `R-C5`, `R-C6`, **`R-C10`** — `R-C6`'s limb 4 is its **secondary** source-text half) ·
**4 spawned-bin live** (`R-C2`, `R-C7`, `R-C9`, **`R-C12`**) · **4 source-text** (`R-C1`, `R-C8`, `R-C11` — **plus
`R-C6`'s limb 4 as the group's fifth ENTRY and the secondary half of a lib-primary cell**, which is the one thing that
makes the source-text group's *entry* count `5` and its *cell* count `4`). **The arithmetic, so the figures
reconcile — AND SO EACH GROUP IS SPELLED ELEMENT-WISE AGAINST THE TABLE
ABOVE (round 4; round-3 validity SHOULD-FIX 4; round-6 `R-C10`/`R-C12` repair):** the cells whose halves are
read at two layers (`R-C3` and `R-C4`: a lib half **and** a live half; `R-C6`: a lib half **and** a source-text limb;
`R-C8`: a source-text half **and** a live control half; **`R-C12`: a spawned-bin half **and** a lib half**) are counted
**once each**, in their **primary** layer — where **"primary layer" means the layer printed FIRST in the cell's own
layer column above** (§6.1's heading for `R-C1`, §6.3's for `R-C3`, §6.4's for `R-C4`, §6.6's for `R-C6`, §6.10's for
`R-C10`, §6.11's for `R-C11`, §6.12's for `R-C12`). So the layer split reads
**`5` = `R-C3` + `R-C4` + `R-C5` + `R-C6` + `R-C10`** — **`R-C10` is the fifth LIB row** (its layer column reads
*"lib (const-level)"*: it is a lib-layer cell that reads this unit's own register constants and their arithmetic, and
it drives no store) — **`4` = `R-C2` + `R-C7` + `R-C9` + `R-C12`** — **THE FOUR SPAWNED-BIN PRIMARIES ARE `R-C2`,
`R-C7`, `R-C9` and `R-C12`** — and **`4` = `R-C1` + `R-C8` + `R-C11`** **plus `R-C6`'s limb 4**, the **fifth
source-text ENTRY** and the **secondary half of a lib-primary cell**, with `R-C3`'s live half, `R-C4`'s live half,
`R-C8`'s live control half and **`R-C12`'s lib half** named as **further secondary halves** rather than as further
cells. **`5 + 4 + 4 = 13` entries over `12` cells ✔** — *and the round-6 spellings this repairs are printed so they
cannot come back: the round-4 arithmetic read `4 = R-C1 + R-C6(limb 4) + R-C8 + R-C11` and **omitted `R-C10`
entirely** (so the source-text group's membership matched no count in this file), and the round-5 attempt to carry
`R-C10` **in the source-text group** would have made that group `5` while leaving the lib group at `4` — **the file
would then have printed `4 + 3 + 5 = 12` for 13 entries.** `R-C10` is therefore a **lib** row, the source-text group
stays the three cells `R-C1`/`R-C8`/`R-C11` plus `R-C6`'s limb, and the **round-5 critique's own reading of `R-C10` is
honoured exactly: it is a FIFTH LIB ROW, as the critique leg stated.*** *(**The round-3 defect this also closes,
printed so it is not re-introduced:** the former split printed
`4 = R-C2 + R-C7 + R-C9 + R-C4(live)` — which counts `R-C4` in the **live** group while the same paragraph counts it in
the **lib** group and the table's own *"primary layer"* rule puts it in **lib** — and it named `R-C3`'s live half as a
**secondary** half in the same breath. **`R-C3`'s and `R-C4`'s primary layer is lib; their live halves are
secondary.**)* **A cell may not be moved
between layers**; a cell that appears to straddle one does so only because its halves are read at two layers, and each
half is named above.

---

## 7. The live battery row `R-L11`

### 7.1 The row (its criteria, in the file's own four-cell form)

| Scenario | Live action (against the running `gnosis-server` bin, no shell) | Precondition | Pass / fail criterion |
| --- | --- | --- | --- |
| **`R-L11`** — **the operator repair: a running process's stale index is re-derived, installed and served without a restart (the home of `P-IM-52`/`P-SM-15`)** | (i) boot the bin with `GNOSIS_SERVER_STORE_PATH` at a fresh temp directory, a controlled provider answering `/api/tags` and `/api/embed`, and a **seeded** corpus; read `GET /engine/status` and a `mode=vector` `POST /rag/query`; (ii) mutate through the bin's own CRUD route (`createWiki`), then re-read the status and the vector probe; (iii) `POST /engine/maintenance` **with** the token; (iv) re-read the status, the vector probe and (once) a `mode=hybrid` probe; (v) repeat (iii) on the now-fresh index; (vi) repeat (iii) **without** the token, then the wrong-verb probe **WITH** the token (see the criterion cell) | a running bin whose store path is operator-supplied and writable (a temp directory created by the runner); a **seeded** corpus reached through the bin's own CRUD routes; the boot's own hand-over line read **before** any request (the per-boot token) | **PASS (all of):** (i) `state:"Ready"`, `subsystems.vector:true`, and a `200` whose **hits include the seeded identity**; (ii) `vector:false` **and** the probe **`503 vector_index_unavailable`**; (iii) **`200`** with `code:"index_rebuilt"`; (iv) `vector:true`, a `200` whose **hits include the seeded identity**, and `mode=hybrid` **`200`** with `engine:"gnosis"`; (v) a **second** `200` with the stamp unmoved (the flag still `true`); (vi) token-less ⇒ **`401 unauthenticated`**; **the wrong-verb probe ⇒ `405` — AND IT MUST CARRY THE BOOT'S TOKEN** (round 2, critique finding 5: the auth layer runs **first**, so a token-less wrong-verb probe answers **401**, and this criterion is satisfiable **only** with `Authorization: Bearer <the boot's token>`, exactly as the `R-L9` criterion (viii) and `R-L11`'s own (iii) do). **FAIL:** a `200` from (iii) with `vector:false` at (iv); a repair that requires a restart; a `mode=vector` 200 at (ii); **a wrong-verb probe reported as `405` while it carried no token (it is a `401`, and the row's 405 half is then UNEXECUTED)**; any new wire code, status, §11 row or `HealthReport`/`EngineSubsystems` field; a `mode=hybrid` **failure** at (iv). **Layer:** the live-bin/wire half is this row's and **no lib-level row is claimed by it** — the lib halves have their homes in this unit's typed register (`P-IM-52`/`P-SM-15`) |

**Its park reason, stated like its neighbours':** **NONE in kind** — its criteria are executable as soon as this
unit's code lands (the bin's own durable path and a loopback stub are the existing, landed instruments:
`GNOSIS_SERVER_STORE_PATH` → `open_store(&config)` at `src/bin/gnosis_server.rs:1123`, and the `AUTH` hand-over line
at `:1287`). The row lands **`CONTRACT-ONLY — NOT EXECUTED`** and its status word moves only when a live pass runs
it.

### 7.2 The id is free — verified, with the instrument named

**`R-L11` is FREE.** Instrument: a repository-wide search for `R-L11|R-L12|R-L13|R-L14|R-L15|R-L16|R-L17|R-L18|R-L19`
returns **zero** matches; the largest id in force is **`R-L10`**
(`docs/specs/p2-gnosis-server-live-pending-battery.md:223`). The row is appended to §3.6's **main table**, after the
`R-L10` row.

---

## 8. The census / obligation ledger

### 8.1 What the ledger is, and its authority

The roster below is **stage 4's** (§2.1a, §2.1b, §2.2, §2.3), re-read against the landed tree this pass. **Nothing
here is a suggestion:** each entry is a same-unit edit whose omission reddens something (and, for several, reddens
**a different file** than the one being changed). **Every entry is classified MOVED-in-unit.**

### 8.2 The 13 class-1 sites (the census's own roster) and the coupled classifier edits (C2) — **FOUR** by the 2026-09-27 dated correction (the heading's printed `three` is the A2-stage record)

**THE ROSTER IS 13 SITES, and `tests/props_a2.rs:3340`'s `expected_class1 = 13` is the authority.** *Reconciliation, kept
because a literal-based grep returns 12, and **re-printed in round 2 because the round-1 sentence's arithmetic was
wrong (validity finding 9), and **CORRECTED AGAIN in round 4 because the round-2 arithmetic MISLABELLED ITS OWN ROSTER
(round-3 validity SHOULD-FIX 6)**: the census is **not** a count of the literal `21`. **In force, printed element-wise
and class by class:**
**(i) the LITERAL-`21` CLASS = 12 SITES** — roster rows **1–6** and **8–12** (eleven) **plus `13-sib`**
(`tests/blind_u4_cursor_paged_reads_greens.rs:1911`'s `rows.len(), 21, "…"`, the sibling literal in the same fn as
`#13`); **(ii) the ARITHMETIC-FORM CLASS = 1 SITE** — **`#13`** (`:1917`'s `17 + 4`), which a literal-`21` grep cannot
see and which the classifier admits **because the literal contains `+`**; **(iii) `#7`** — the `.route(` count,
`18 ⇒ 19` (`tests/blind_auth_transport_greens.rs:1450`), **whose value is `18`, not `21`** — **is a class-1 census SITE
that sits in NEITHER COUNT CLASS**, because its subject is the **registration** and not the row count (its class-1
membership comes from the receiver, its **value** from the `.route(` count).
**So the in-force split is `12 + 1 = 13`, with `#7` outside both classes** — *and the round-2 spellings
"`11` + `2`", "`10 + 1 + 2 = 13`" and "`11 + 2 = 13`" are **SUPERSEDED IN PLACE** here and kept as the dated record:
they counted `13-sib` as an **arithmetic-form** site (it carries the bare literal `21`, no `+`) and thereby
mis-attributed a literal-class site to the arithmetic class, which is what made "`10 + 1 + 2`" and "`11 + 2`" look like
two readings of one sum. **They are not two readings: `12 + 1 = 13` is the split, and the only site outside both
classes is `#7`.***

***(DATED CORRECTION — 2026-09-27, applied by `U5-INDEX-AVAILABILITY`'s own measurement of the LANDED tree: THE
CLASS SPLIT IS `11 + 2 = 13`, and the `12 + 1` spelling printed immediately above is SUPERSEDED IN PLACE and kept as
the dated record.** Measured, not re-derived: with the **FOURTH COUPLED EDIT**'s receiver restriction applied (the
coupled-edit list below), the restricted census of **thirteen** class-1 sites splits as **eleven literal-class sites
plus TWO arithmetic-form sites** — the arithmetic class is the roster's `#13` (A2-stage `:1917`, measured in the
landed tree at `tests/blind_u4_cursor_paged_reads_greens.rs:1916`) **and** the second arithmetic site this section's
NOTE (d) names (A2-stage `:1985`, measured at `tests/blind_u4_cursor_paged_reads_greens.rs:1995`). **Why the `1`
above does not reproduce: the two arithmetic sites are in TWO different fns over TWO different receivers** (`rows`
in `u4g24`, `probes` in `u4g25`), so the same-fn/same-receiver/same-literal dedup key NOTE (d)'s paragraph below
relies on **does not collapse them**, and the arithmetic class reads **`2`**. **Consequently the two classes
partition ALL THIRTEEN in the landed measurement (`11 + 2 = 13`), and the `#7` clause above does not carry over
either:** the landed classifier admits only the five receiver-list names
(`table`/`rows`/`probes`/`crud_paths`/`engine_paths`), and `#7`'s receiver (`count_of`, over `region`) is not one of
them — the `.route(` count site is therefore **not among the measured thirteen at all**, so the "`#7` is counted in
the 13 while appearing in neither class" reading is an A2-stage reading, not the landed census. The census FIGURE is
unchanged — **`13 + 9 = 22`, and `expected_class1 = 13` is NOT lowered** — and both machine-asserted homes measure
this split rather than restating it: `tests/props_a2.rs`'s `P-TP-9` prints its roster, and this unit's **second home**
(`tests/props_u5_index_availability.rs`'s `P-SM-15`) asserts `11 literal + 2 arithmetic = 13` against its own scan
and prints the three-way reconciliation (spec target `13` / the restricted measurement / the six §11-catalogue
`code_table()` sites the fourth coupled edit EXCLUDES). **The roster TABLE's own `file:line` cells above remain
A2-stage reads** (§1804 item 9's rule): its rows 5–7 name `AUTH`-era receiver spellings (`route_table_size()`, the
`.route(` count) that the landed classifier's receiver list does not admit, and the landed corpus carries a
route-table site the table does not list (`tests/dd1_durable_store_conformance.rs:1710`); aligning that table's
cells element-wise is a **doc-review item reported by this pass**, not a re-pin of the census figure.***)***

| # | `file:line` | current | becomes | receiver / classifier path (stage-4 §2.1a's own columns) |
| --- | --- | --- | --- | --- |
| 1 | `tests/gnosis_server_conformance.rs:327` | `21` | **`22`** | `table` (from `route_bijection()`) — step 3: the enclosing fn's code carries `route_bijection` |
| 2 | `tests/props_gnosis_server.rs:886` | `21` | **`22`** | `table` — step 3 (fn `p_im_3_route_bijection`) |
| 3 | `tests/blind_p2_gnosis_server_greens.rs:384` | `21` | **`22`** | `table` — step 3 |
| 4 | `tests/blind_u5_boot_vector_index_greens.rs:2127` | `21` | **`22`** | `table` — step 3 |
| 5 | `tests/blind_auth_transport_greens.rs:1367` | `21` | **`22`** | `route_table_size()` (a **call** receiver) — step 2 |
| 6 | `tests/blind_auth_transport_greens.rs:1418` | `21` | **`22`** | `route_table_size()` — step 2 |
| 7 | `tests/blind_auth_transport_greens.rs:1450` | `18` (**the `.route(` count**, not the row count) | **`19`** | `region`/`count_of` — class-1 because its subject is the route table's own registration |
| 8 | `tests/u4_cursor_paged_reads_conformance.rs:2520` | `21` | **`22`** | `table` — step 3 |
| 9 | `tests/props_u4.rs:3061` | `21` | **`22`** | `table` — step 3 |
| 10 | `tests/dd1_gate4_host_findings.rs:2059` | `21` | **`22`** | inline `gnosis::route_bijection().len()` — step 1 (the line itself names the class) |
| 11 | `tests/blind_dd1_durable_store_greens.rs:1375` | `21` | **`22`** | inline call — step 1 |
| 12 | `tests/blind_dd2_retention_trim_greens.rs:1018` | `21` | **`22`** | inline call — step 1 |
| 13 | `tests/blind_u4_cursor_paged_reads_greens.rs:1917` | **`17 + 4`** | **`17 + 5`** | `rows` — step 4 fallback: the literal **contains `+`** (this is the **13th**, and it is the site a literal-grep cannot see) |
| **13-sib** | **`tests/blind_u4_cursor_paged_reads_greens.rs:1911`** *(**ADDED round 2, validity finding 9** — the **sibling literal** inside the SAME fn `u4g24`, whose `rows.len()` is asserted twice: once against the literal `21` at `:1911` and once against the arithmetic form at `:1917`)* | **`21`** | **`22`** | `rows` — step 4 fallback, and **its count class is the LITERAL-`21` class** (its value carries no `+`; **round-4 correction of the round-2 mislabel**, which had called it an arithmetic-form site). **It is the site the round-1 note called "`#7`'s sibling subject" and mis-attributed to the `.route(` site `#7`** — the sibling is **this literal**, **its count class is the literal class (making that class 12), and `#7` is in neither class** |

**And the census figure has a SECOND MACHINE-ASSERTED HOME inside this unit (round 2, critique finding 8).** The
round-1 spec left the figure `expected_class1 = 13` in exactly **one** machine-asserted place — `tests/props_a2.rs:3340`
— which is **the very file the amendment edits** (§8.2's three coupled edits), so *"lowering `expected_class1` is
FORBIDDEN"* was a **prose** prohibition with nothing else to redden. **The unit therefore owes a second home, and it
is inside this unit's own new target:**

- **the second home — RE-SCOPED IN ROUND 4 TO RE-RUN THE MEASUREMENT, not to restate the figure (round-3 critique
  SHOULD-FIX 4: the round-2 home *"asserts the figure, not the measurement"*, and `EXPECTED_CLASS1`/`EXPECTED_CLASS2`
  are this unit's OWN constants, so the classifier's needle and the constant could move together and leave both homes
  green over a 10-site census).** `tests/props_u5_index_availability.rs` (this unit's property target, one of the two
  named in coupled edit **(ii)**) carries **its own light-weight re-run of the census** over the same file set:
  1. **its own needle, spelled from parts** — the same runtime-built-string device the landed probe uses
     (`tests/props_a2.rs:3251-3253`: `needle(&["2","1"])` / `needle(&["1","7"," + ","4"])`) so the sweeping file cannot
     match itself;
  2. **its own site scan** over the same file set `props_a2`'s sweep measures — **i.e. every `tests/` file minus the
     FIVE names `tests/props_a2.rs:662-668`'s `EXCLUDED: [&str; 5]` carries** (`a2_override_routes_conformance.rs`,
     `props_a2.rs`, `blind_a2_override_routes_greens.rs`, `auth_transport_conformance.rs`, `props_auth.rs`) — and the
     scope RULE is that set *as it reads in force*, **NOT a count of three** (round 6: the round-5 wording *"the same
     three targets excluded by name"* was a leftover of the pre-`AUTH` list, and the list gained `AUTH`'s two targets
     at `:649-661` — coupled edit **(ii)**, which moves it to **`[&str; 7]`** in-unit), counting the sites whose
     **condensed** text ends with the literal `21` (`= 12`) and those ending with `17 + 4` (`= 1`), **and asserting the
     two counts separately: `assert_eq!(literal21_sites, 12)` and `assert_eq!(arithmetic_sites, 1)`.**
     **THE SCAN MUST REPRODUCE THE CLASSIFIER'S RECEIVER RULE, NOT A LITERAL COUNT — named so a naive
     `literal21_sites == 13` is not read as a spec error:** a census site is a **receiver line** — a line carrying a
     `.len()` (or an equality against the count) whose receiver resolves to **one of the two count classes**; a bare
     line whose text happens to contain the literal `21` is **not** a site. Concretely, and this is the case a naive
     text scan gets wrong: `tests/dd1_durable_store_conformance.rs:1435`'s `assert_eq!(pre_existing.len(), 21, "the 21
     pre-fold rows")` carries a `.len()`, a receiver and the in-force literal — **it satisfies every text-level rule —
     but `pre_existing` is NOT a route-table receiver**, so the classifier's step-4 fallback (which admits only the
     route-table names `table`/`rows`/`probes` whose expression is the route count's own shape) **skips it**, and the
     twelve literal sites of §8.2's roster are the twelve. **The second home therefore asserts TWELVE, and a reader who
     counts thirteen literal-`21` lines has counted a line the classifier excludes.** *(The measurement's own
     non-vacuity: `literal21_sites` is **12** and `arithmetic_sites` is **1**; if a coupled edit widens the classifier's
     receiver rule, this home's own rule must widen with it or its `12` reddens — which is the intended coupling.)*;
  3. **its own figure assertion, over its OWN computed total:**
     `assert_eq!(EXPECTED_CLASS1, literal21_sites + arithmetic_sites)` and
     `assert_eq!(EXPECTED_CLASS1 + EXPECTED_CLASS2, 22)` — so `13` is **not a free-floating constant** but **the total
     this home measured one line earlier**;
  4. **`assert_eq!(EXPECTED_CLASS1, 13)` is kept as the SECOND assertion**, after (3) — an explicit pin, so a drift in
     both the classifier and the arithmetic is still visible.
- **THE ARITHMETIC-FORM CLASS IS A DEDUPLICATION IDENTITY, NOT A SCARCITY CLAIM — the second arithmetic site exists
  and is named (round 6, NOTE (d)).** The class's `1` is produced by `tests/props_a2.rs:756-758`'s **same-fn /
  same-receiver / same-literal** dedup key: `tests/blind_u4_cursor_paged_reads_greens.rs:1985` carries a **second**
  `probes.len(), 17 + 4` site — inside `u4g25`, **the same fn** as the roster's `#13` (`:1917`) and the `13-sib` literal
  (`:1911`), over **the same receiver** (`probes`) and **the same literal** (`17 + 4`) — so the pair is counted
  **ONCE** and the class reads `1`. **A cell or a reader must not report the second site as a miscount, and the second
  home must apply the same key**; the count is of **sites**, not of mentions (§8.2's citation-granularity rule).
- **WHICH ASSERTION REDDENS WHEN `class1.len()` AND THE NEEDLE MOVE TOGETHER — named, because that is the exact
  coupling round 3 measured.** Two independent things red, and **neither is `props_a2`'s own figure assertion**:
  **(a)** inside `props_a2` itself, the coupled edit moves **both** the needle (`:1035`'s stability-fallback
  `needle(&["2","1"])` and `:3251`'s runtime needle) **and** the roster the classifier admits, so the sweep stops
  matching the **12 literal sites** — and the row reddens at its **per-site in-force check** (`:3307-3322`:
  `"… carries a STALE row-count literal ({}) — the in-force value is 21 / 17 + 4"`), **not** at
  `class1.len() == expected_class1` (`:3342-3349`), which a coupled move keeps satisfied. **The in-force check compares
  each MATCHED site's own text against the needle, so a needle that no longer matches the sites it used to leaves those
  sites UNMATCHED — and an unmatched site is not "stale", it is ABSENT, which is why the second home exists.**
  **(b)** in the second home, the **independently spelled needle** still matches them, so its measured
  `literal21_sites` is **12** while a coupled `EXPECTED_CLASS1` says otherwise — **`assert_eq!(EXPECTED_CLASS1,
  literal21_sites + arithmetic_sites)` at (3) reds, and `assert_eq!(EXPECTED_CLASS1, 13)` at (4) reds with it.** That
  is the property critique finding 8 asked for, now stated as a measurement rather than as a constant.
- **why this is a re-run and not a copy of the probe's internals:** the home reads **no `props_a2` symbol** and takes
  **no dependency on its classifier's implementation**; it re-implements the **measurement** (its own needle, its own
  scope, its own count) and asserts the figure **against its own computed total**.
- **what it buys, in one sentence:** **moving the classifier's needle and the figure together now reddens a file
  outside `props_a2` — and reddens it on MEASUREMENT, not on a copied constant.** *(This home is a same-unit edit of the
  census family and is **not** a 14th census **site**: the census's 13 are count **sites**, and this is an assertion
  about the census's **figure**. The two must not be conflated — `P-TP-9`'s sweep reads sites, and this home is
  excluded from that sweep by coupled edit **(ii)**, which names this very target. **The home's own cost, printed:** it
  is a second, lighter copy of the census scan **inside this unit's target — and that copy's existence is exactly why
  the second assertion (4) is kept beside the measurement (3): a re-run can be wrong, and a pin cannot move with
  it.**)*
- ***(DATED RE-SCOPE — 2026-09-27: THE SECOND HOME'S IN-FORCE DESIGN IS THE PARAGRAPH ABOVE'S MEASUREMENT CLAUSE
  TAKEN LITERALLY, and the bullets above are kept as the round-2/4 record of how it got there.*** In force,
  `tests/props_u5_index_availability.rs`'s `P-SM-15` (a) **RUNS the landed classifier** — the `P-TP-9` row of
  `tests/props_a2.rs` — and **parses its banner** (`N sites = A class-1 + B class-2 over F files`), so the figure is
  not a constant this file holds; (b) **RE-RUNS the classifier's own predicate** over the same scope **including the
  FOURTH COUPLED EDIT's receiver restriction** and **asserts agreement** with the parsed banner (this is the limb
  that reddens when the classifier's output moves — measured, not claimed: it went RED on exactly this limb the
  moment the classifier's restriction landed, before the home's own predicate was moved with it); (c) asserts the
  **three-way reconciliation** — spec target `EXPECTED_CLASS1 = 13` / the **restricted MEASURED** census `13` (with
  the split `11 + 2 = 13`) / the **six §11-catalogue `code_table()` sites the fourth coupled edit EXCLUDES**,
  measured **element-wise** by re-running the same scan with the **PRE-REPAIR** fallback and asserting
  `classifier_class1 + excluded == the pre-repair figure` (`13 + 6 = 19`), so a dropped restriction reddens outside
  `props_a2`; and (d) keeps `EXPECTED_CLASS1 == 13` and `EXPECTED_CLASS1 + EXPECTED_CLASS2 == 22` as pins, never
  lowering `EXPECTED_CLASS1`. The retired round-4 identity
  `assert_eq!(EXPECTED_CLASS1, literal21_sites + arithmetic_sites)` is **superseded as impossible arithmetic** (the
  `12`/`1` split does not reproduce; the measured split is `11 + 2`) and kept above as the dated record).**)*

**THE ROSTER'S OWN ARITHMETIC, printed so the two classes cannot be miscounted (round 2 — validity finding 9's
minimal change applied to the table, not only to the note; **CORRECTED in round 4 — SHOULD-FIX 6; and CORRECTED AGAIN
2026-09-27 — the in-force reading is `11 + 2 = 13`, with both classes partitioning all thirteen, as the dated
correction above states and the two `file:line` sites it names**).** The table below
has **13 census SITES**, printed over **eleven numbered rows (1–6, 8–12) plus the numbered row `#7` plus the sibling
row `13-sib`** — i.e. **13 sites, and the two classes partition only twelve of them, because `#7` belongs to
neither** *(the `#7` half of this sentence is a superseded reading; see the dated correction above)*:

- **the literal `21` class = 12 sites:** rows **1**–**6** and **8**–**12** are **11**, plus **`13-sib`** (`:1911`,
  the sibling literal in the same fn as `#13`) is the **12th**;
- **the arithmetic-form class = 1 site:** `#13`'s `17 + 4` (`:1917`) — **the site a literal-grep cannot see**. Its
  sibling `:1911` shares the **`.len()` subject** but **not the class**: its text carries no `+`, so it is the
  literal class's 12th site. *(The round-1 note counted the literal class as 12 for the WRONG reason — by attributing
  this sibling to the `.route(` site `#7`, a different subject; the count was right and the attribution was not, and
  the round-2 note then mislabelled `13-sib` as arithmetic to make `11 + 2` close. **Both are corrected here.**)*
- **the in-force split is `12 + 1 = 13`** ✔ — and **`13-sib` belongs to the FIRST term**. **Row `#7`**
  (the `.route(` count, `18` ⇒ `19`) is a class-1 site whose subject is the **registration**
  rather than the row count, **and it is the ONE site of the thirteen outside both count classes** — which is why the
  three figures reconcile as **`12 + 1 + 1 (outside both) = 13 + 1 = 13 + #7`… spelled without shorthand: the thirteen
  SITES are twelve literal-`21` sites + one arithmetic site + `#7`, and `#7` is counted in the 13 while appearing in
  neither class's total**.
- **the arithmetic class's `1` is a DEDUPLICATION, not a scarcity claim (round 6, NOTE (d)):** a **second**
  `probes.len(), 17 + 4` site exists at `tests/blind_u4_cursor_paged_reads_greens.rs:1985`, and it is **excluded by
  `tests/props_a2.rs:756-758`'s same-fn / same-receiver / same-literal rule** (same fn `u4g25` as `#13` and
  `13-sib`, same receiver `probes`, same literal `17 + 4`). **The class reads `1` because the pair is counted once;
  the tree carries two arithmetic-form sites and the count is of SITES, not of mentions.** ***(DATED CORRECTION —
  2026-09-27: this bullet's premise does not hold in the landed tree, and the class reads `2`, not `1`.** The
  A2-stage coordinates above place `#13`, `13-sib` and the second arithmetic site in ONE fn; measured in the landed
  tree they are in **two** — `#13` and `13-sib` in `u4g24` (`rows`) and the second arithmetic site at
  `:1995` in `u4g25` (`probes`) — so the same-fn/same-receiver/same-literal key does not collapse the pair. **The
  in-force split is `11 + 2 = 13`** (the dated correction above states it and names the sites); the `12 + 1`
  spelling is superseded, the census's `13` is unchanged, and the `#7` clause of the bullet above is superseded too —
  the landed classifier's receiver list does not admit the `.route(` count site, so `#7` is not among the measured
  thirteen.***)***

**THE FOUR COUPLED EDITS — without them `P-TP-9` reads `10`, not `13` (C2). The amendment is complete only with all
four, and this is a condition of the amendment's correctness:**

- **(i) the classifier's stability-fallback needle:** `tests/props_a2.rs:1035` reads
  `condensed == condense(&needle(&["2", "1"]))` ⇒ **`needle(&["2", "2"])`**, **with its comment** at `:1023`, `:1026`
  and its declaration comment `:3251` moved with it. *Without (i) **the twelve literal-`21` sites stop matching the
  classifier** (their receiver reaches only the step-4 fallback, whose needle is now `22`) **and `class1.len()` becomes
  1** — only `#13`'s arithmetic site survives, on the `contains('+')` disjunct — **while `expected_class1` still says
  13**, so the probe's own figure assertion (`:3342-3349`) reddens with a message that looks like a broken census rather
  than a broken probe — the precise wrong repair, which is why **lowering `expected_class1` is FORBIDDEN by name**.
  *(The round-2/round-1 spelling of this consequence printed **`10`**; it is superseded here by the round-4 count —
  **`13 − 12 = 1`** — and the `10` is kept only as the dated record.)*
- **(ii) the sweep's scope list:** `const EXCLUDED: [&str; 5]` at `tests/props_a2.rs:662-668` is a **fixed-size
  array** and must gain **this unit's new targets by name** — **`props_u5_index_availability.rs`** and
  **`blind_u5_index_availability_greens.rs`** — with **its length type moved with it** (`[&str; 5] ⇒ [&str; 7]`),
  exactly as `AUTH`'s two targets were added at `:649-661`. *Without (ii) the count becomes `13 + n` and reddens the
  other way: the new unit's tests legitimately carry count assertions of their own.*
- **(iii) the two runtime-built needle literals in the probe row:** `tests/props_a2.rs:3251`'s
  `needle(&["2","1"])` ⇒ `needle(&["2","2"])` and `:3252`'s `needle(&["1","7"," + ","4"])` ⇒
  `needle(&["1","7"," + ","5"])`, **plus** the in-force expectation prose at `:3224`, `:3239-3240`, `:3265-3271`
  (the spelling-independence sample) and `:3311`/`:3317` (`21` / `17 + 4` ⇒ `22` / `17 + 5`), and the census figure
  prose at `:3338-3349` (whose **`expected_class1 = 13` / `expected_class2 = 9` values themselves do NOT move** —
  the class **roster** is unchanged in size; only the literals the sites carry move).
- **(iv) THE STABILITY FALLBACK'S RECEIVER RESTRICTION — the SUBJECT term, landed 2026-09-27 (added by this
  correction; edits (i)–(iii) alone leave the census reading `19 + 9 = 28`).** Edit (i) moves the fallback's needle
  to `22` — and the tree carries a **SECOND** `table.len(), 22` subject: the §11 catalogue's `code_table()`, whose
  golden 22 rows are asserted in **six** pre-`A2` files
  (`tests/blind_a1_authorship_provenance_greens.rs:1726`, `tests/blind_dd1_durable_store_greens.rs:1138`,
  `tests/blind_p1a_crud_wire_greens.rs:479`, `tests/crud_wire_conformance.rs:317`,
  `tests/dd1_durable_store_conformance.rs:1528`, `tests/wire_conformance.rs:347`). Their receiver name **is** the
  route table's own list name (`table`) and their literal **is** the route count's own literal, so the fallback
  admits all six on shape alone and the class-1 figure reads **`19`** — the very admission the fallback's
  **own comment** claims to prevent, which is why the landed needle is self-contradictory without this edit. The
  edit is a **restriction on the receiver, not on the count expression**: a listed receiver is admitted only while
  the enclosing fn's **code** reads **no other table** — the `code_table()` family, named by its accessor
  (`tests/props_a2.rs`'s `is_foreign_table_subject`, which reads the same `enclosing_fn_body` region the class
  resolution already uses, so a comment that mentions the catalogue cannot move a site's class). The genuine
  route-count sites are untouched: the eleven literal sites and the two arithmetic sites keep their class, because
  the route-table subjects name `route_bijection` or carry the arithmetic form, and none of them reads the
  catalogue. **Both machine-asserted homes carry this edit:** `tests/props_a2.rs`'s classifier (with the row's own
  synthetic-subject falsifiability limb: a `code_table()`-subject `table.len(), 22` must be DECLINED, a
  `route_bijection()` subject and a comment-only route-row list must stay class 1) **and** the **second home** in
  `tests/props_u5_index_availability.rs`, whose predicate mirrors it and which asserts the excluded six
  **element-wise** by re-running the same scan with the **pre-repair** fallback (`classifier_class1 + excluded ==
  the pre-repair figure`, i.e. `13 + 6 = 19`), so a dropped restriction reddens outside `props_a2` as well.
  *Without (iv) the six catalogue sites are counted, the census reads `19 + 9 = 28` over `51` files, and both homes
  redden against `13 + 9 = 22`.*

### 8.3 The second obligation set — route-count constants, case counts, rosters (stage-4 §2.1b's N1–N10, re-read)

***(GATE-8 LANDED-COORDINATE POINTER, 2026-09-27 — the `file:line` column below is the set's **EDIT-TARGET** read
(pre-move), and it is kept verbatim as the dated record; **the LANDED homes of N1–N10's constants are enumerated in
§1.5(C)** (`props_auth.rs:442/443/446/452` + the case pin `:1172`; `auth_transport_conformance.rs`
`:178/179/185/193` + `CLASS_MAINTENANCE = 1` at `:212` + the identity assertion `:1140-1149`; the probe array at
`blind_u4_cursor_paged_reads_greens.rs:1941` with `17 + 5` at `:1917`/`:1996`). **No pin moves** — every figure the
N-set prints is in force, measured.***)***

| # | artifact | `file:line` | move |
| --- | --- | --- | --- |
| **N1** | `tests/props_auth.rs` constants | `:394` `TOTAL_ROWS = 21`; `:395` `NON_EXEMPT_ROWS = 20`; `:398` `ROUTER_ROUTE_CALLS = 18`; `:404` `DISTINCT_PATHS = 18` | ⇒ **`22` / `21` / `19` / `19`** |
| **N2** | `tests/props_auth.rs` case pin | `:1124` `if cases != 40` (twice per non-exempt row over 20 rows) | ⇒ **`42`** |
| **N3** | `tests/props_auth.rs` message literals | `:1075` (`20 rows`), `:1202` (`21 rows`), `:1217` (`21 rows … DISTINCT PATHS`), `:1230` (`21 − 18 = 3`), `:1249` (`21 distinct handlers over 21 rows`), `:1307` (`18 .route( calls`) | element-wise |
| **N4** | `tests/auth_transport_conformance.rs` constants | `:171` (`21`), `:172` (`20`), `:178` (`18`), `:186` (`18`) | ⇒ `22` / `21` / `19` / `19` |
| **N5** | `tests/auth_transport_conformance.rs` case pin + the **sixth request-encoding class** — **AND THE PARTITION IDENTITY, PINNED AS TWO SEPARATE FIGURES (round 2, validity finding 3)** | `:1101` `assert_eq!(cases, 40)`; `:1123-1124` (`CLASS_SSE + CLASS_PAGED_READ + CLASS_QUERY_POST == 5` and `CLASS_CRUD_ENVELOPE + CLASS_OVERRIDE_ENVELOPE == 15`); the class constants `:196-200`; the **five-constant sum in the doc comment at `:167-170`** and the **asserted partition** at `:1043-1047` (`rows.len() == NON_EXEMPT_ROWS`, whose message at **`:1046`** prints the decomposition) | case pin ⇒ **`42`**; **a SIXTH `CLASS_*` constant `= 1`** for the maintenance route. **TWO FIGURES, PINNED SEPARATELY, EACH WITH ITS OWN READING — this is the round-2 correction, because the round-1 cell printed one figure for two different objects:** **(a) THE IDENTITY (the six-constant sum) MUST READ `11 + 4 + 1 + 2 + 2 + 1 = 21` and it must equal `NON_EXEMPT_ROWS`** (`= 21` after N1/N4's move) — i.e. the **new** class `= 1` is added to the **partition sum** and the assertion is `Σ classes == NON_EXEMPT_ROWS`; **(b) THE PROSE/MESSAGE DECOMPOSITION at `:1046` (and its siblings at `:169`, `:538`, `:1405`) keeps the TWENTY-decomposition until it is re-worded**: the message prints *"`11 + 4 + 1 + 2 + 2 = 20 …`"* as the **five-constant** form, and it must be re-worded **`20 ⇒ 21`** by adding the sixth class in the sentence. **So: `== 21` for the identity, `20 ⇒ 21` for the prose.** *(The round-1 cell printed only *"the partition reads `11 + 4 + 1 + 2 + 2 + 1 = 21`"* without separating the identity from the prose, and cited the five-constant sum at a line (`:898`) that is `item_region`'s `return` statement rather than the sum's own home — the in-force homes are `:167-170` (the doc comment) and `:1043-1047` (the assertion carrying the message). **Both figures are pinned here; the citation is corrected by reading, and the five-constant form is named as the DATED record.**)* The `== 5` assertion keeps its meaning for the three named small classes; **the `== 15` assertion stays as the two ENVELOPE classes' own sum** and is NOT folded into the new class |
| **N6** | `tests/auth_transport_conformance.rs` message literals | `:1021-1022` (`21` / `18`), `:1026` (`18`), `:1046` (`11 + 4 + 1 + 2 + 2 = 20 … over the 21-row table`), `:1051` (`21 rows`), `:1166` (`21 rows`), `:1178-1179` (`21 rows … 18 DISTINCT PATHS`), `:1205` (`21 distinct handlers over 21 rows`) | element-wise; **the partition sentence at `:1046` gains the sixth class in its prose form (`20 ⇒ 21`)** and the doc comment at `:167-170` moves with it (N5(a)/(b)) |
| **N7** | `tests/blind_auth_transport_greens.rs` literals | `:1368` (`21`), `:1404-1405` (`non_exempt, 20` + `"11 + 4 + 1 + 2 + 2 = 20"`), `:1418` (`21`), `:1425-1438` (`21` rows over **18** distinct paths, incl. `:1436`'s parenthetical), `:1450-1452` (`18 .route(`) | element-wise; the partition sentence gains the sixth class |
| **N8** | the **fixed-size probe array** — **AND THE ROUTED WRONG-VERB SWEEP ITSELF, which the census does not name (round 2, critique finding 4)** | `tests/blind_u4_cursor_paged_reads_greens.rs:1941` `probes: [(&str, &str); 21]`, its **22nd element**, and its length assertion `:1983-1987` (`probes.len() == 17 + 4`); **and `u4g25`'s body** at **`:1935-1995`** | the array gains its **22nd** element — **the pair `("POST", "/engine/maintenance")`**, i.e. **the 22nd probe pair and ITS VERB** — its **compile-time size type becomes `[(&str, &str); 22]`**, and the length assertion moves to **`17 + 5`** (the `A2` precedent's array-type compile obligation). **AND the loop's own expectation, named because `u4g25` is a LIVE ROUTED-PROBE SWEEP the census roster does not list:** `:1965-1982` probes **every** row with **the OTHER verb** (`GET`/`DELETE` ⇒ probe `POST`; else probe `GET`) and asserts **`st == 405 || st == 400`** — never 404. **For the new row the probe is therefore `GET /engine/maintenance`** (the row's verb is `POST`, so `u4g25`'s rule picks `GET`), and **the `405` comes from the BIN ROUTE** — the row is registered `.route("/engine/maintenance", post(engine_maintenance_handler))` (M6), i.e. **POST-only on the assembled router**, and axum answers a method-mismatched request on a known path with **405**. **AND THE SPEC'S `405`-vs-`400` PIN IS THE UNIT'S OWN CELL, NOT THE LANDED SWEEP'S (round-4 NOTE (c), stated so the citation is not over-read):** `u4g25`'s own assertion is **`st == 405 || st == 400`** (`tests/blind_u4_cursor_paged_reads_greens.rs:1978-1981`) — a **disjunction** whose stated purpose is *"never 404"* — so the sweep **does not by itself pin this row's arm to 405**. **What licenses the `405` is the row's own shape**: `POST /engine/maintenance` is registered `.route(…, post(engine_maintenance_handler))` (M6) with **its own handler and its own verb**, so a wrong-verb probe reaches axum's method-mismatch arm on a **known path** and answers **405**; the `|| st == 400` alternative exists **for the CRUD paths' verb-agnostic single handler** (`:1968-1969`, no body ⇒ `invalid_json`), which this row is not. **A cell asserting `400` for `GET /engine/maintenance` is asserting the wrong arm** — and that assertion is **this unit's**, owed at `R-L11` (vi) and in `§8.3 N8`'s 22nd probe, **not** a claim inherited from `u4g25`. |
| **N9** | the **route-surface closure pins** (three) | `tests/blind_a2_override_routes_greens.rs:202` (`table.len()`), `:264` (`expected.len()`), and its `expected` roster `:259-262`; `tests/props_a2.rs`'s `IN_FORCE_ROWS` `:305` (used at `:1138`, `:1477`, `:2844`) plus its `pinned` path list `:2824-2843` | the new path is **added to both pinned rosters** and every constant/assertion moves. **All three files are census-EXCLUDED**, so these are safe edits with no census consequence |
| **N10** | the `fn router` call-count pins | `tests/props_auth.rs:1304` (via `ROUTER_ROUTE_CALLS`) and `tests/blind_auth_transport_greens.rs:1450` (site **#7**) | move with N1/N4 |

**And the sweeps that FORCE the route's spelling** — the three named path-name sweeps (§4.1 rows 1–3) **plus the
wider set** (§4.1 rows 4–9). **One correction stage 4 owed and this file carries:**
`tests/blind_p2_gnosis_server_greens.rs:383-389` is **NOT** a path-name sweep — it is the `table.len() == 21`
**row-count assertion** (roster site **#3**), whose message happens to enumerate the four `A2` paths; its **count** is
in the roster (site #3) and its **message string** is an N-set edit.

**(DATED RECORD — round 2, validity finding 12: THE STALE COUNT PROSE OUTSIDE THE N-SET IS NAMED AND IS *UNMOVED*.)**
The N-set is not the whole population of `21`s in prose. Three further prose sites carry the old count and **this unit
does not touch them**, because none of them is asserted (they are messages and comments, so the `P-TP-9` sweep — which
reads count **expressions** — cannot see them, and no other instrument reads a message's digits): the roster site
**#3**'s own message, `tests/blind_p2_gnosis_server_greens.rs:386-388`; `tests/props_gnosis_server.rs:888` (the
`"routing table has {} rows, expected 21"` message of site #2 — the **count** at `:886` moves, **its message does
not**); and `tests/gnosis_server_conformance.rs:327`'s neighbourhood. **Harmless to the sweep, and an honesty cost the
ledger now names rather than hides:** they become stale prose the moment the 22nd row lands, and they are **owed a
re-wording only if a future unit's sweep starts reading messages** — stated here so a later reader does not read this
unit's silence as a claim that no such prose exists.

**(ROUND 4 — NOTE (b) CLEARED, BY DECIDING THE THREE SITES' CLASS ONE BY ONE RATHER THAN BY LEAVING THEM IN A
LUMP.** Round 3 asked whether the stale prose the ledger did not carry is **MOVED** or a **dated record with no edit
owed**; the answer is per-site, and two of the three are in fact **asserted** — so the round-2 sentence *"none of them
is asserted"* was too broad and is corrected here.***

| site | its text | class | why |
| --- | --- | --- | --- |
| `tests/blind_u5_boot_vector_index_greens.rs:2129` | *"§13's U5 bullet: **U5 adds no route** — the table carries A2's 21 rows (11 CRUD + 3 retrieval + U4's 3 + A2's 4)"* — the **message argument** of the `table.len() == 21` assertion at `:2126-2131` (roster site **#4**, whose **count** at `:2127` moves) | **DATED RECORD, NO EDIT OWED** | it is a **string literal in a message**, read by no instrument that reads digits; the **count** on the same statement is the roster site and **is** MOVED. **`U5-INSTALL-SEAM-EPOCH` added no route and this unit's route is not that unit's** — the sentence is a **true statement about the pass that wrote it**, exactly the class §8.5 item 6 already rules for `engine-wire-contract.md:2134` (*"they add no route (the surface stays **21** rows)"*). **The unit therefore owes it no marker and no edit**; it becomes stale the moment the 22nd row lands, and if a future unit's sweep starts reading messages, that unit owes the re-word |
| `tests/blind_u5_boot_vector_index_greens.rs:2146` | *"U5 adds no route (found {path}); the boot build is not an endpoint"* — the message of the **`vector`/`index` PATH sweep** (`:2143-2147`) | **DATED RECORD, NO EDIT OWED; the SWEEP ITSELF IS A KEPT-GREEN CONTROL** | the sweep's **predicate** (`!lower.contains("vector") && !lower.contains("index")` over paths) is exactly §4.1 sweep 1 and **stays green and unmoved**; only its **message text** ages. **A cell may not read this message as a live claim** (§10.3 form 3: source text is evidence of presence/order only) |
| `tests/props_auth.rs:1075` | *"§2.5: the non-exempt partition must be **20 rows**, measured {}"* — the **message** of the `rows.len() != NON_EXEMPT_ROWS` check inside **N2**'s case-pinned row | **MOVED — by N3's element-wise message sweep, at the same site** | unlike the two above, this message's digit is **reached by an assertion this unit already moves** (the constant at `:395` and the case pin at `:1124` are **N1/N2**); §8.3 **N3**'s roster already names `:1075` (`20 rows`) among the element-wise message literals. **It is therefore carried by the N-set, not by this paragraph** — and the round-2 sentence's *"and no other instrument reads a message's digits"* is superseded for this site by N3's own scope |
| `tests/gnosis_server_conformance.rs:327` | *"the routing table has exactly 21 rows"* — the **message** of `route_bijection_has_17_rows`'s assertion (roster site **#1**, whose **count** at `:327` moves) | **DATED RECORD for its `21` (the count is MOVED, the message text ages) AND its `fn` NAME is a dated record too** | `route_bijection_has_17_rows` (`:325`) names **`17`** — the pre-U4 count — in a **fn name**, which no sweep here reads and which **this unit does not rename** (renaming a landed test fn is not an amendment this unit owes, and `#1`'s obligation is its **count expression**, MOVED to `22`). **Class stated so the omission is auditable** |

**Consequence, stated once:** the three sites round 3 named are **not** one class. **One (`props_auth.rs:1075`) is MOVED
by N3; two (`blind_u5_boot_vector_index_greens.rs:2129`/`:2146`) and the `gnosis_server_conformance.rs:327`
neighbourhood are DATED RECORDS with no edit owed** — and the **`21` count expressions on the same statements as the
first and the last ARE roster sites (#4 and #1) and ARE MOVED**.

### 8.4 The battery's FOUR `SEVEN ⇒ EIGHT` homes, and `R-L11` (C5) — **and THE SIX HOMES THE TABLE PRINTS (round 2, validity finding 6)**

***(GATE-8 LANDED-COORDINATE POINTER, 2026-09-27 — the table below is the move set as it was ordered and is kept
verbatim; **the LANDED homes are `tests/blind_auth_transport_greens.rs:1824` (the row-presence assertion, re-pointed
to `R-L11`), `:1834` (the arithmetic `1 + 7 = 8`) and `:1838` (the id list, `R-L4`…`R-L11`); the `a2g23` clause at
`tests/blind_a2_override_routes_greens.rs:1891`/`:2003`/`:2020`; the `SSEP_SKIPPED_NAMES` string at
`tests/props_sse_response_surface.rs:252` (`EIGHT`) inside the item `:250-253`; and
`p2-gnosis-server-live-pending-battery.md:198` + the `R-L11` row at `:224`.*** The `6 = 4 + 1 + 1` arithmetic is
re-derived at §1.5(D). No home is outstanding.***)***

**THE HEADING'S `FOUR` IS THE CONDITION'S NUMBER (C5's *"FOUR homes"*), AND THE TABLE BELOW ENUMERATES SIX. THE
ARITHMETIC, PRINTED SO THE TWO FIGURES RECONCILE INSTEAD OF CONTRADICTING (round-1 validity finding 6):**

> **`6 = 4 + 1 + 1`** — **stage 4's four machine-asserted homes (rows 1–4)** **+ the register-constant home (row 5)**
> **+ the docs/battery home (row 6)**. **C5's *"FOUR"* is stage 4's count and is not wrong; the table's `SIX` is this
> file's count and is not a miscount** — one of the six is a **register constant's own string**
> (`tests/props_sse_response_surface.rs`), one is the **docs/battery** row, and neither is a *machine-asserted home in
> a census target*. **Both figures are therefore live and both are printed:** a reader who counts the table gets
> **6**, a reader who reads C5 gets **4**, and `6 = 4 + 1 + 1`. *(The round-1 table printed `SIX` under a `FOUR`
> heading with no arithmetic; that is the defect this marker closes, and the heading is re-titled rather than the rows
> thinned.)*

| # | home | `file:line` | move |
| --- | --- | --- | --- |
| 1 | `tests/blind_auth_transport_greens.rs` — the reconciliation's word | `:1802` (`"carries **SEVEN** rows"`) | ⇒ **`EIGHT`** |
| 2 | `tests/blind_auth_transport_greens.rs` — the arithmetic | `:1806` (`"1 + 6 = 7"`) | ⇒ **`1 + 7 = 8`** |
| 3 | `tests/blind_auth_transport_greens.rs` — **the row-presence assertion** (`:1797`, the `R-L10` line assertion) **and** the row-id list | **`:1797`** (the `R-L10` row's own presence assertion) **and `:1809-1814`** (the seven `R-L4`…`R-L10` ids present — **the id-list LOOP, not the row-presence assertion**) | the list gains **`R-L11`**; **the row-presence half needs its own edit too** — `:1797` asserts **`R-L10`'s** presence by name, so a unit that lands `R-L11` re-points that assertion to **`R-L11`** (or adds its twin). *(**Round-3 validity SHOULD-FIX 5(b), applied:** round 2 cited only `:1809-1814`, the loop, for a claim that is `:1797`'s; the two are named separately here so neither is read as the other.)* |
| 4 | `tests/blind_a2_override_routes_greens.rs` — `a2g23`'s three clauses | **`:1806-1818`** — re-pointed IN ROUND 6 (NOTE (e)) to the coordinates in force: the `assert_eq!` **opens at `:1806`**, its `vec![` literal **is `:1808-1815`** (`"R-L5"` at `:1809` … `"R-L10"` at `:1814`, closing bracket `:1815`) and its message ends at `:1818` — the main table's row starts **exactly** `R-L5`…`R-L10`; then `:1833-1837` (`total == 7`) and `:1885-1889` (the in-force reconciliation parenthesis enumerates exactly those rows) | the row-start list gains **`R-L11`**; `total` ⇒ **`8`**; the parenthesis enumeration gains **`R-L11`** |
| 5 | `tests/props_sse_response_surface.rs` — the **register constant** and its doc comment | **`:250-253`** — the `const SSEP_SKIPPED_NAMES: [&str; 2]` item spans `:250-253`, and the sentence the unit moves is **`:252`** (`SSEP_SKIPPED_NAMES[1]`'s text names *"the live battery's `R-Ln` rows"* and machine-asserts **the SEVEN**); `:250` is the `const` line and `:253` the closing bracket (**round 6, NOTE (f)**: cited as the RANGE, with the movable string's own line named, so a reader who lands on `:250` does not think the citation is off) | ⇒ **`EIGHT`** (the constant's own string at `:252`) |
| 6 | `docs/specs/p2-gnosis-server-live-pending-battery.md` — §3.6's main table + the ROW-COUNT RECONCILIATION (`:198`) and the row's own landing | the `R-L11` row (§7.1) lands after `:223`'s `R-L10` row; `:198`'s paragraph moves **SEVEN ⇒ EIGHT** with `1 + 7 = 8`; and the count's **fourth home** — `:235`'s dated `(d)` clause — gains its additive `EIGHT` marker | the row + the reconciliation + the marker |

*(Home 4's `:1885-1889` clause selects the in-force paragraph **by its content** — the one enumerating `R-L10` — so
the enumeration is what moves, not a position. **And home 4's first coordinate is the ITEM SPAN, not one line:** the
move is the `vec![` literal at `:1808-1815`; `:1806` opens the `assert_eq!` and `:1818` closes its message. **Round 6
re-pointed this citation because the round-5 printing's `:1806-1818` (identical text, but read as if the literal were
`:1806`-anchored) invited a reader to look for `"R-L5"` two lines early** — the literal's own first element is `:1809`.)*

### 8.5 The docs riders (each with its boundary)

| # | artifact | `file:line` | the edit |
| --- | --- | --- | --- |
| **1 (D1)** | `docs/pending.md:105` — the route-growth park | `:105` | **USER-DECIDED, and it is the route's own authorization record.** The row's trigger is *"a named consumer need for the route **plus** an amendment unit that extends `route_bijection()` **and** its conformance/property rows **in the same unit**"* — **TWO CONJUNCTS, AND THE SPEC STATES WHICH ONE THIS UNIT SATISFIES (round 2, validity finding 1 — the round-1 rider asserted *"both conjuncts are satisfied"*, which contradicts this file's own §4.3):** **(i) the CONSUMER-NEED conjunct is NOT MET, and is stated as not met** — §4.3 classifies the route as **OPERATOR-ONLY and NOT part of any consumer interface**, and stage 3 called it operator-only, so there is **no consumer whose need the route answers in the sense the row's word `consumer need` carries**; **(ii) the AMENDMENT conjunct IS PERFORMED BY THIS UNIT** — `route_bijection()` gains its 22nd row, the live `router()` gains its 19th `.route(`, and the conformance/property rows move **in the same unit** (M4/M6, §8.2, §8.3). **So the row moves ON THE PERFORMED-AMENDMENT HALF ONLY**, with the unmet half printed. **AND THE RECORDED NEED IS NAMED, because a row moved on one conjunct should say whose need it is (the round-1 finding's second option, taken as well rather than instead):** the recorded need is the **OPERATOR'S** — *"an operator (or the launcher supervising the process) can repair a running server after a mutation has made the index stale, without a restart"* (§4.3's own words) — **and the owning party is the LAUNCHER/OPERATOR, declared by the user's own routing decision for this unit**, with the **user** as the decider of record. **Neither option hides the other: the unmet conjunct is printed, the performed half carries the move, and the need has a name and an owner.** The row's dated text is kept |
| **2 (D2)** | `docs/pending.md:98` | `:98` | the surviving-residual sentence: the availability gap is **closed for the `{Ready, provider wired, epoch moved}` cause ONLY**; the **failed-boot/`Degraded`** class and the **absent-provider** class stay **FS-8 for the process's life**; the vehicle stays withdrawn ***(GATE-8 LANDED-STATE, 2026-09-27 — **measured: this rider was NOT on disk and this pass LANDED IT** at `docs/pending.md:98`'s row (an additive clause inside the row's status cell, the row's own bytes kept verbatim; the two FS-8 classes stay open by name and `U5-ADV-1`'s status word is untouched).***)*** |
| **3 (D3)** | `docs/defects.md:105` (`U5-ADV-2`) | `:105` | the **widening** record (§1.4): a token-bearing loopback caller can now drive an unbounded `n`-sequential-`embed` walk **on the request path**, concurrently; **no cap/budget/deadline, no new read**; **status word kept `OPEN`** (§1.2 item 2 — the status-word change is a user/supervisor call, **not** this rider). **AND ONE NEW ROW IS ADDED BESIDE IT in the same rider:** **`U5-ADV-6`** — the **wired-but-unusable provider** class (§1.2 item 14), filed by name with **no fix, no cell and no status word claimed** |
| **4 (D4/C8)** | `docs/specs/durable-store-spec.md:645-649` and `:1432` | `:645-649`, `:1432` | **(C8) the clause is NOT falsified** (no new install **site**, no change-triggered vehicle) **but it is now INCOMPLETE as a reader would take it:** it must name the operator-triggered **runtime** re-derivation that persists through the crate-private path, and **re-state what stays refused** (change-triggered maintenance, incremental/lazy build, the writer actor). `:1432` gains the **third** lib-visible item in its own exception list |
| **5 (D5)** | `docs/specs/p2-gnosis-server.md` §5.2's amendment note | `:852-889` (the count-site census enumeration `:867-889`) | the clause's own figure is the **NINE**-site U4-era census; the unit's amendment record goes **beside it** (the `A2` precedent), and its `:854` anchor (`route_bijection()`, `src/server.rs:71-94`) **re-points** to the landed `:86-118`. **This is the count figure the user's brief calls the `p2` §5.2 count figure** |
| **6 (D6/C4)** | `docs/specs/engine-wire-contract.md` §14 | new **`### 14.6`**, placed after §14.5 and its notes | **the operator-only clause of §4.3:** a short paragraph naming the new route as **OPERATOR-ONLY, with NO CONSUMER OBLIGATION** — no new field, no new protocol element, no consumer duty — so the surface **cannot be read as an interface to adopt**. **No table, no clause-name roster, no new route count claim** (the file's own §14.5 note 2's *"no route"* posture is honoured; this clause adds a **section**, not a route count). **AND THE §14.5 NOTE 2 CLAUSE IS NAMED AS A DATED RECORD WITH NO EDIT OWED (round 2, validity NOTE 11):** §14.5 note 2 (`docs/specs/engine-wire-contract.md:2134`) contains the sentence ***"they add no route (the surface stays **21** rows)"*** — **that is a `2026-09-22` `AUTH`-time record of what the `AUTH` pass did, not a live claim about this unit's tree**, so **this unit owes it no marker and no edit**; what §14.6 may not do is *re-state* it as if it were in force. The distinction, printed: **a note describing the pass that wrote it is a dated record; a §14.6 clause describing the tree would be a claim — and §14.6 makes no count claim at all.** |
| **7 (D7)** | the live battery | `docs/specs/p2-gnosis-server-live-pending-battery.md` §3.6 | the `R-L11` row (§7.1) + the `SEVEN ⇒ EIGHT` reconciliation (§8.4 home 6) |
| **8 (D7/C6)** | **`docs/decisions.md` — ONE NEW ACTIVE ROW**, and **its boundary** | a new row in the file's ACTIVE block | **THE ROW IS OWED, and here is its boundary, stated so it is auditable.** A row is owed **because** the unit **(i)** adds a public item (`:1432`'s exception class), **(ii)** adds the **first runtime writer** of the derived cache, and **(iii)** **reopens a *trigger* question** the vehicle's withdrawal had closed. Its content: the derived index's lifecycle now has an **operator-triggered** re-derivation path (full rebuild, on demand, persisted under the captured epoch), while **every change-triggered vehicle stays withdrawn** — and it names the two ACTIVE rows it must not be read as amending (`:103` `ENGINE-DURABLE-INDEX-PERSISTENCE`, whose clause (iii) *"a validated load is the fast path and a rebuild is the fallback"* is silent on a **third, on-demand** path, and `:110` `IMMUTABLE-DERIVED-SNAPSHOT`, whose *"a writer rebuilds and swaps on the epoch/dirty feed"* is a **feed**-driven description under which this route is a **manual** trigger). **NOTHING ELSE IN THAT FILE MOVES:** `:109` `SHARDED-RWLOCK-STORE` (no global lock — the route takes none), `:111` `WRITER-ACTOR-JOURNAL` (still held), `:118` `PBT-GATE-MANDATORY`, `:127` (`GNOSIS-RBAC-EDIT-ENFORCEMENT`'s residual) |
| **9 (D8)** | `docs/defects.md:104` (`U5-ADV-1`) residual wording | `:104` | the row's surviving-observation clause *("no call site in `src/` ever rebuilds the index")* becomes **false in fact** the moment this unit lands, so it needs a rider naming **this unit as the one that adds the OPERATOR-TRIGGERED call site** while the **change-triggered** vehicle stays withdrawn. **The row's status word is NOT changed by this unit** (it is not discharged — only its availability half is partially discharged, and `docs/HANDOFF.md:302-306`'s list needs **no** edit on that account) ***(GATE-8 LANDED-STATE, 2026-09-27 — **the rider IS landed** at `docs/defects.md:104` (probe evidence this pass: the row carries `U5-INDEX-AVAILABILITY`, `OPERATOR-TRIGGERED` and `RIDER`; the row's tail lies past this reviewer's 2000-character line window, **disclosed rather than assumed clean**), and the row's status word is unmoved. **One clause of this cell is superseded in fact and is fixed, not left:** `docs/HANDOFF.md:302-306`'s *list* now enumerates **five** `U5-ADV-n` rows where the register carries **six** (this unit files `U5-ADV-6`), so a dated count-reconcile marker was landed there this pass. That is a **local-enumeration** reconcile only — **NO upstream/consumer ask moves and §9.3 item 10's *"HANDOFF needs NO edit"* ruling on the ask itself STANDS.***)*** |
| **10 (D9)** | `docs/specs/u5-index-availability.md` (this file) | §5.1 | the **register reservation announced before the TestWriter derives the red set** (the `next-steps.md:1143`-style reservation line) |
| **11** | `docs/specs/durable-store-spec.md` §3.1 | `:1404-1405`, `:1411`, `:1430`, `:1432` | the new item's row (the §3.1-row-shaped justification of §3.4), the `:1430` *"no `Store` method"* clause **kept true** and re-affirmed, and the `:1432` exception list gaining the third item (rider 4) ***(GATE-8 OBLIGATION CLOSURE, 2026-09-27 — measured cell by cell: the `:1432`-region exception list's third item **is landed** (`durable-store-spec.md:1433`'s `U5-INDEX-AVAILABILITY` RIDER, which also re-affirms *"`Store` gains no method for it"*), and the §2-region clause rider is landed at `:652`. **The §3.1 TABLE ROW was the outstanding half and this pass LANDED IT** — as an additive row at that file's foot (`## §3.1 ADDITIVE ROW …`, its last section), placed there because an insertion into the table's body would shift the very `:1430`/`:1432` coordinates this row cites. `:1404-1405`/`:1411` are unmoved.***)*** |
| **12** | `docs/next-steps.md` | the U5 family's rows | the unit's own `## OPEN` status word and its DONE row are **gate 8's** (§10.1) |

---

## 9. Layer statement (RCA-12) — and the DONE row's sentence in kind

### 9.1 The layer statement

This contract covers **three layers** and the split is load-bearing: **lib/behaviour** (the entry point's outcome
mapping, its epoch pinning and its persist pairing — driven in-process over the public store API; **the FS-14
`Ready`-and-no-provider arm lives HERE and only here, §6.3, because the assembled bin cannot reach that state**);
**assembled/bin
live** (the route's presence and its three statuses, the joint flag/leg/hits read, the coverage/hits assertion, the
fusion tail, **and the joint-read-false witness `R-C12` — a `Degraded` boot whose provider IS wired, whose divergence
is a fact about the SERVE and is therefore observable only here** — a **spawned `gnosis-server`** over HTTP, **never**
a rendered app: this repo has **no UI and no MCP surface**, `AGENTS.md` D4; **the no-provider state it CAN reach is
FS-8's, in two named boot shapes** (`Absent` ⇒ `Unavailable`, `Unreachable` ⇒ `Degraded` — **and NOT the failed
`Reachable` build, which wires the provider, §6.3**); **the direct store reads this layer cannot make — the predicate,
`embedding_provider().is_some()`, `store.epoch()` — belong to the lib layer and are `R-C12`'s and `R-C2`'s named
secondary halves**); and
**source-text (shape only)** (the handler's region and placement, the `.route(`
count, the persist call's argument shape and order, **and `R-C10`'s register-constant arithmetic** —
**presence/order/placement only, NEVER freshness**, §10.3 forms 3
and 14). **No node green may be reported as "the app works."**

### 9.2 The DONE row's mandatory sentence, **in kind**

> *"The greens here are **lib/behaviour-level** (the entry point's outcome mapping, its epoch pinning and its persist
> pairing, driven in-process) plus **source-text presence/order/placement cells** (which prove shape, not behaviour)
> plus **spawned-bin live cells** (the route's statuses, the flag/leg/hits joint read, the coverage assertion and the
> fusion tail). **No green in this unit is a 'pure/envelope' green**, and **no node green may be reported as 'the app
> works'** — this repo has no UI and no MCP surface, so a 'live' observation means a spawned `gnosis-server`
> answering over HTTP. And **no green here proves freshness at any layer except by the predicate's own equality plus
> the observed flag/leg/hits triple**; the route's 200 is evidence **only** together with them."*

*(The `[x]` discipline: the DONE row is written by gate 8, and the row it closes must carry this sentence and the
`partially discharged` wording for `U5-ADV-1`'s availability half.)*

### 9.3 Open / parked items, each with an owner and a closing trigger

| # | item | owner | closing trigger |
| --- | --- | --- | --- |
| 1 | **`U5-ADV-1` is PARTIALLY discharged** — the availability half only; its residual wording needs rider 9 (§8.5), and its row's **status word** is the supervisor's | supervisor / user | the row's status word is adjudicated **after** this unit's close-out |
| 2 | **The boot's own persist leg's epoch source** (`persist_boot_derived_cache` → `self.epoch()`, `src/store/durable.rs:892-895`, called at `src/bin/gnosis_server.rs:1236` after the swap at `:1227` — **gate-8 re-point: the call is `:1318`, the swap `:1309` (+82, §1.5(B))**) — **unreachable today** (the window is empty by construction, §2.2(a)(3)), **the same shape this unit forbids** | the unit that lands a **pre-bind writer** | a pre-bind writer lands (any future change-triggered maintenance or boot-time mutation), **or** the boot's persist call gains an explicit epoch argument. **NOT fixed in-unit** (it would move the boot and the closed unit's pins) |
| 3 | **`U5-ADV-2`'s widening and its status word are recorded, NOT resolved** (§1.4, §8.5 items 3/8) | supervisor / user | the row's status-word adjudication, and any unit that adds a cap/budget/deadline |
| 4 | **The concurrency posture is a DECLINE** — no CAS, no single-flight guard, last-writer-wins, duplicated work and a possibly-wasted persist on overlapping calls | a **future vehicle unit** (§5.4 item 1's named deferral) | a multiple-trigger vehicle is proposed — it owes the CAS/single-flight decision **then** |
| 5 | **The FS-8 reach is un-closable in-unit** — a failed boot build (`Degraded`) and an absent/unreachable provider stay FS-8 for the process's life, because the route does **not** re-derive engine state and does **not** re-probe the provider (§1.2 item 1) | a future unit that owns engine-state re-derivation | a provider re-probe or a state re-derivation contract is authored (it would owe its own register and likely a `last_error`/status change — the `U5-ADV-3` golden family) |
| 6 | **`U5-ADV-2`'s cost** — the walk is unbounded in `n` and strictly sequential; on this route it is reachable **after** the bind, on a served process | the same row (§8.5 item 3) | a measured rebuild-latency/contention signal, or the writer-actor's un-park |
| 7 | **The load branch's absent behavioural witness, INHERITED from the closed unit — and this unit does not add one (UPDATED in round 2).** In force the item is **narrower** than the round-1 wording, which said *"the entry point delegates, so it inherits"*: **the runtime entry point no longer enters the load branch at all** (§3.2 clause 1), so this unit neither inherits the window's risk nor owes a cell for it. **What remains true is the closed unit's own disclosure about the BOOT's load path** — the read→check→install sequence at `src/store/durable.rs:1476-1494` has **no behavioural witness**, and only the closed unit's `P-TP-12` source-text limbs cover it | this file's TestWriter, held to the closed unit's §3.6 / its §10 item 2 | the seam gains an instrument that makes the window drivable (none is named or promised here). **No cell of this unit may be written to claim otherwise**, and the round-1 option *"add a cell that drives a mutation into the load window"* is **REFUSED by name at §3.2 clause 1, with its reason printed** |
| 8 | **The stub's per-call `fail_at` knob's reachability from this unit's fixture is UNVERIFIED** — `tests/blind_u5_install_seam_doc_greens.rs:790-798` implements it and stage 4 verified its body, but **not** that the new fixture can reuse it (stage-4 §9 item 4) | the TestWriter | the spec's `R-C4` fixture either re-uses that stub or lands its own, and says which. **The round-2 `k` ruling is already printed (§6.4): `n` is grounded from the fixture's own seeded embeddable-node count, the lib half drives `k ∈ {1, n}`, and the spawned half is restricted to `k = 1`** — so this item's closure cannot silently re-open the `k = n` reachability question |
| 9 | **Line-count and coordinate arithmetic**: every `file:line` in this file is a **read-this-pass** coordinate; the census sites are the ones stage 4 settled, and the three coupled edits' exact literal positions inside `props_a2.rs` are pinned by **their own text**, not by number | the TestWriter (by text, not by number) | the red stage lands; any coordinate drift is a **re-read**, never a reinterpretation |
| 10 | **`docs/HANDOFF.md` needs NO edit** (stage-4 §4 item 11): the upstream ask is unaffected — no format byte moves, no config read is added, and the route is operator-only | — | (none; named so the omission is auditable) |
| 11 | **`U5-ADV-6` — the WIRED-BUT-UNUSABLE PROVIDER class** (§1.2 item 14): a wired provider returning zero-length or constant vectors yields `vector:true` + 200 + non-empty hits over an index that cannot discriminate, and **nothing in this unit pins the served index's vector content** | **the row's own new entry** (§8.5 item 3 files it in `docs/defects.md` beside `U5-ADV-2`); its eventual owner is a unit that owns vector-content validation | a provider-capability / index-quality contract is authored, or a consumer reports a non-discriminating index. **No cell of this unit claims otherwise** |
| 12 | **The joint-read-false arm is DRIVEN on its ENGINE-STATE axis (`R-C12`) and remains a NON-EXECUTED ARGUMENT on its EPOCH axis (round 6 re-scope of the round-4 strike, §6.2a)** — §4.5's row 1b contract holds and **is now witnessed**: a `Degraded` boot whose provider IS wired returns `Ok(true)`, installs a fresh index, and still answers **503 `engine_unavailable` (FS-8)** because §4.6(3)'s leg refuses on the engine state. **What has no witness is the EPOCH-axis interleaving**: the window between the entry point's verify and the handler's joint read contains no seam, no yield and no handle, the provider's `embed` runs **before** the verify, and the `commit_seam` instrument is refused with its three reasons printed | this file's TestWriter, held to §6.2a and to §10.3 | **on the epoch axis: an instrument that can place a committed mutation between the entry point's verify and the handler's joint read without a sleep** — the entry point's or the handler's shape would have to gain a deterministic injection point (a seam, a hook, a test-only handle), and the unit that lands it owes the cell. **No cell may report `R-C12`'s engine-state 503 as that axis's witness, and none may report a 503 on a raced arm as row 1b's** | ***(ROUND-8 REMAND, 2026-09-27 — the route's 503 `code` follows the leg: `engine_unavailable` (FS-8) on the engine-state axis / `vector_index_unavailable` (FS-14) on the `Ready` axis; `R-C12`'s corrected pins at §6.12 steps 1/3/4 are the authority for the former.***)*** 
| 13 | **The FS-14 `Ready`-and-no-provider state is LIB-ONLY (round 4, §6.3)** — the assembled bin reaches `Ready` only with a provider wired, and it has no route that writes `engine_state`, so the state is unreachable on a spawned process | this file's TestWriter | a route or a boot shape that can write `EngineState` **independently of** the provider's wiring — then the arm gains a spawned half. **Until then a spawned cell may not assert FS-14, and the FS-8 arm (two named boot shapes) is the spawned half** |

---

## 10. The TestWriter derivation section (can the red set be derived from this file alone?)

**YES, and this section is the derivation.** A TestWriter writing the red set needs **only** this file plus the four
authority documents of the header.

### 10.1 The cells, their counts, and the arithmetic

| # | cell | layer | its assertions, in the order a cell must assert them |
| --- | --- | --- | --- |
| 1 | `R-C1` | **source-text (primary)** + lib | **membership** → `len() == 22` → the nine sweeps → `.route(` count `19` → the handler's region → the kept-green `.swap_snapshot(` pins |
| 2 | `R-C2` | spawned-bin live | the **epoch delta** → the stale flag+leg → the repair 200 → **the joint flag/leg/hits** → idempotence → the kept-green status-read control → **the joint-read-false arm's EPOCH-axis instrument — STRUCK, §6.2a: six ordered steps, not seven, and no cell drives 503-from-a-false-joint-read ON THAT AXIS (the engine-state axis is `R-C12`, row 12)** |
| 3 | `R-C3` | **lib (primary)** + spawn (the FS-8 arm) | the not-installed outcome → the route 503 (**FS-14 on the LIB-ONLY `Ready` arm** / **FS-8 on the spawned arm**) → the flag `false` → the leg's class |
| 4 | `R-C4` | **lib (primary)** + spawn | the `Err` → the route 503 (FS-13) → the `Arc` identity → the flag `false` → **`k ∈ {1, n}` on the lib half, `k = 1` only on the spawned half (and `n` asserted from the fixture's own seeded node count first)** |
| 5 | `R-C5` | lib | the **epoch delta** → the not-installed outcome + `false` + FS-14 + `Arc::ptr_eq` → **the quiescent inverse** (installed + `true` + inverse delta + `Arc`-different) → **the round-4 post-mutation read (the triple, one mutation later — the lib half of row 1b's premise, §6.2a item 4)** |
| 6 | `R-C6` | **lib (primary)** + source-text | the next `open_store` after a **successful** repair ⇒ **`Loaded`** → after a **discarded** call ⇒ `Rebuilt { M-2 }` **by class, in the `Loaded` ⇒ `M-2` sequence that carries the over-stamp exclusion** → the persist call's argument/offset shape |
| 7 | `R-C7` | spawned-bin live | (i)–(iv) **preserved byte-for-byte** → **the appended** repair clause (the repair 200 + the joint read) |
| 8 | `R-C8` | source-text + live | the handler outside `boot_region` + no `std::env::` + no `eprintln!` → the marker's once-only → the status-read control (green) → the boot pins (green) |
| 9 | `R-C9` | spawned-bin live | `mode=hybrid` 200 **before** the repair (vector leg empty) → 200 **after** (leg serving) → `engine == "gnosis"` in both |
| 10 | `R-C10` | lib (const-level) | the budget witness: `rows ≤ 8`, `cap ≤ 100`, `Σ caps ≤ 400`, `0 < executed ≤ cap`, `cases != cap` |
| 11 | `R-C11` | source-text (primary) + lib | `code_table()`'s 22 rows + `index_rebuilt ∉ code_table()` + `from_wire("index_rebuilt", …) == None` (**the `resync_required` precedent**) → the 200 body's membership (via `R-C2` step 3) |
| 12 | `R-C12` | **spawned-bin live (primary)** + lib (its `provider().is_some()` and epoch reads) | the `Degraded`-boot **preconditions** (`state != Ready`, flag `false`, FS-8 refusal) → **the repair 503 with `engine_unavailable` (FS-8, per the by-axis rule)** → **the joint read that does NOT hold** (the flag now `true`, the state still `Degraded`, the leg still 503) → the unmoved epoch → the 200-on-`Ok(true)`-alone counter-implementation | ***(ROUND-8 REMAND, 2026-09-27 — the route's 503 `code` follows the leg: `engine_unavailable` (FS-8) on the engine-state axis / `vector_index_unavailable` (FS-14) on the `Ready` axis; `R-C12`'s corrected pins at §6.12 steps 1/3/4 are the authority for the former.***)*** 

**Executed-count shape (the TestWriter's to derive, then pin):** every cell's executed count is its own declared
number of driven instances — `R-C2`: **the SIX ordered steps** of §6.2 (five round-1 steps plus the kept-green control;
**the epoch-axis instrument of the seventh step is STRUCK, §6.2a, and adds no instance**); `R-C1`: the row checks + the sweeps × 22 rows + the two region witnesses; `R-C3`: the triple ×
the two arms (FS-14 `Ready` — **lib only** — + FS-8) × the two layers (lib + spawn); `R-C4`: `k ∈ {1, n}` on the lib half and `k = 1`
only on the spawned half, × the two layers; `R-C5`: (1)+(2)+(3) over the two fixtures **+ the round-4 post-mutation
read**; `R-C6`: the
`Loaded`/`Rebuilt` pair + **the `Loaded` ⇒ `M-2` over-stamp sequence** + the limb-4 trace's parts (α/β1/β2/γ);
`R-C7`: the four preserved + the appended pair; `R-C8`: the region checks + the three controls; `R-C9`: the two
`hybrid` reads × the two states; `R-C10`: the five arithmetic checks; **`R-C12` (round 6): the whole cell's six
ordered steps on its one fixture — the three preconditions, the two lib-side reads, the repair 503 and the post-call
joint read — with the one-failure `fail_at` knob asserted as its own precondition** (so the arm it drives is the
`Ok(true)` one and not `R-C4`'s). **The round-6 estimate is `≈ 54–94 executed cases`** (the round-4 estimate was
`≈ 51–90`; `R-C12` adds its six); **the caps are `[50, 48, 30]` and `Σ caps = 128 ≤ 400`** — **`R-C12`'s instances
live inside the existing caps, because it drives the EXISTING register limbs and adds no row (§5.2)** — and **the
executed Σ's literal is PINNED FROM THE RED-STAGE RUN and re-confirmed at greens** (never re-pinned at green). **A red
cell that cannot satisfy `executed > 0` against the literal before any cell exists is a pre-flight arithmetic
defect — the closed unit's own round-1 defect, not a licence to lower a cap.**

### 10.2 The smallest change that reddens today

1. **Two compile-reds, independent of any fixture:** the handler's `State<Arc<Store>>` extractor plus a route calling
   a **non-existent crate-root item** fails to compile; and the 22nd row's absence makes `R-C1`'s membership and
   `len() == 22` red.
2. **The route-presence red is the cheapest behavioural-adjacent red** (one `assert_eq!(route_bijection().len(), 22)`
   plus the membership clause), and it is honest: today the table is 21 rows (`src/server.rs:86-118`) and **no route
   avoids the `vector`/`index` pair's sweep trivially**.
3. **The flagship cell cannot red today on its pre-condition half** (the stale state is today's landed `e06`
   behaviour — **green now**); its post-call half reddens only once the route exists.
4. **The lib cells red as missing-symbol compile errors** (`R-C5`, `R-C6`'s driver, `R-C10`'s constants — and
   **the census figure's second home's constants**, `EXPECTED_CLASS1`/`EXPECTED_CLASS2`, which do not exist
   today). **`R-C11` reds differently, and honestly:** its `code_table()` checks are **green today** (the token does
   not exist yet) and its **red is the route's absence**, read through `R-C2` step 3 / `R-C1`'s membership — a cell
   whose value is the pin it holds, stated at §6.11 rather than dressed up as a behavioural red.
   **The honest red set is therefore: route-presence + handler/`route_bijection` red + the lib cells'
   missing-symbol compile red.**
5. **No cell may be made to red by weakening a landed assertion** (the `e06` four; the status-read control; the
   `.swap_snapshot(` census; the boot pins).

### 10.3 The forbidden-instrument list — the closed unit's TEN (inherited, forms 1–10) + this unit's EIGHT (forms 11–18)

**The closed unit's TEN** (`docs/specs/u5-install-seam-epoch.md` §6, carried here by reference and unchanged; their
numbers in **this** file are the same numbers):
**(1)** an `embed` call count as evidence a rebuild happened; **(2)** a `sleep`-based latency bound or any
sleep-driven race; **(3)** a source-text **freshness** claim (source text is admissible **only** for
presence/order/placement); **(4)** the stub's own counter as the assertion; **(5)** leaving an `#[ignore]`d cell while
reporting an un-park; **(6)** `Ok(None)`/`Ok(false)` **alone** as a discard's witness — assert the **flag AND the
refusing leg AND the refusal class**; **(7)** marker **absence** as evidence no build ran; **(8)** `vector:true`
**alone** on a seeded spawn; **(9)** a status literal copied from the probe-failure branch
(`tests/wire_conformance.rs:1177`, `tests/blind_u6_vector_index_freshness_greens.rs:1759-1766`, both carrying
`embedding:false`); **(10)** any **new diagnostic spelling** for the discard (it stays silent).

**PLUS THIS UNIT'S EIGHT (forms 11–18 — stage-4 §3's #11–#14, the two this file adds because the route invites them,
and the two round 2 adds from the gate's own findings: the unobservable `embedding_cache` term and the token-less
wrong-verb probe), each stated with the counter-implementation it closes:**

11. **A 200 as evidence of a *covered* corpus.** A 200 with `vector: true` is satisfied by an **empty** index over a
    corpus the walk never saw — the route could be wired to a no-op build and still answer 200. **The 200 cell MUST
    carry the hits/coverage assertion** (`R-C2` step 4's hits membership, non-empty).
12. **A route call count as evidence of a rebuild.** The stub's `embed` counter — or an HTTP request counter — is
    satisfied by a second call that never embedded. **The assertion is the observed status/flag/hits outcome**, and
    an "already fresh ⇒ skip" implementation is **forbidden by §4.7**, so a cell asserting *zero* `embed` calls on a
    second call is asserting an implementation this contract does not permit.
13. **The route's 200 read off the response body alone**, without the joint status/leg read: a body-only assertion
    cannot distinguish *"installed under a verified epoch"* from *"installed and immediately stale again"* (`R-C2`
    step 4 is the whole rule, and `P-SM-15`(a) carries it).
14. **A source-text freshness claim about the route** (e.g. *"the handler calls the entry point, therefore the flag is
    true"*) — source text is admissible **only** for **presence/order/placement** (`R-C1`'s placement half, `R-C6`
    limb 3, `R-C8`), **never** for freshness.

15. **A file-name or directory-listing assertion about the persisted artifact.** The pairing is read **only** through
    `DerivedLoadOutcome` (`R-C6`; `durable-store-spec.md:1411`'s G-4). A cell that stats `gnosis-derived.json`, or
    asserts a size, an mtime or an entry count, is a **forbidden instrument** and is also a **second source of truth**
    for a format this contract deliberately does not pin.
16. **A fusion-leg *refusal* claim.** The fusion site consults the predicate with its refuse **suppressed**
    (`src/store/mod.rs:7101-7105`), so `mode=hybrid` must **answer 200 with an empty vector leg** while stale — a cell
    asserting an FS-14 refusal on `mode=hybrid`, or a stale hit in it, is the counter-implementation `R-C9` exists to
    exclude.
17. **Any cell that asserts something about the persisted `embedding_cache` (round 2, critique NOTE 12).** On this
    unit's fixtures the bin's `embedding_cache` is **empty** and the build path **never consults the cache**
    (`src/store/mod.rs:7942-7987` reads the corpus and the provider only), so the cache term is
    **best-effort/unobservable** here: the entry point writes it through and **nothing more**. A cell asserting that a
    cache entry survived, or that the persisted `embedding_cache` equals some expected vector set, is asserting an
    observation this unit's fixtures cannot supply — **and it would be a second source of truth** for a payload
    `durable-store-spec.md:1411`'s G-4 already declines to pin.
18. **A 405 (or 401) reported as evidence that the wrong-verb probe ran (round 2, critique finding 5).** The auth layer
    runs **first**: a wrong-verb probe **without** the boot's token answers **401**, so a cell that reports *"the row is
    POST-only"* off a token-less probe has measured the layer, not the route. **The wrong-verb probe MUST carry the
    boot's token** (`R-L11` (vi), and `u4g25`'s own probe already does — its `http_raw` splices
    `authorization: Bearer <token>` at `tests/blind_u4_cursor_paged_reads_greens.rs:181`).

**A red cell that requires breaking any of these eighteen is a wrong red cell.**

---

## 11. Where each condition C1–C9 is carried

| condition | this file's home(s) |
| --- | --- |
| **C1** — what is delegated (the INSTALL only) AND the census clause that goes with it — **the runtime path BUILDS DIRECTLY (round 2)** | **§0's round-2 marker**, **§1.1 A (M1)**, **§2.1** (rows 1–4), **§3.1's pinned body shape (four shape clauses)**, **§3.2** (all five items), **§6.1** clause 6, **§8.2** (the roster's own note), the **§5.2 `P-TP-13` limb 3** |
| **C2** — the coupled classifier edits (**FOUR** by the 2026-09-27 dated correction — the fourth is the fallback's receiver restriction), with `expected_class1` protected — **and its SECOND machine-asserted home (round 2), RE-SCOPED TO RE-RUN THE MEASUREMENT (round 4), AND RE-SCOPED AGAIN TO READ THE CLASSIFIER'S OWN OUTPUT (this pass)** | **§8.2** ((i)/(ii)/(iii)/(iv), with the *"lowering `expected_class1` is FORBIDDEN"* clause in (i)), **§8.2's second-home paragraph**, **§8.2's arithmetic paragraph** (the dated correction: `11 + 2 = 13` with `#7` outside both classes), **`tests/props_a2.rs`'s `P-TP-9`** (the classifier and its subject-falsifiability limb), **`tests/props_u5_index_availability.rs`'s `P-SM-15`** (which RUNS the classifier, re-runs its predicate, and asserts the three-way reconciliation, the kept `== 13` pin and the `22 = 13 + 9` total) |
| **C3** — the persist pairing, the NAMED forbidden spellings, the install→persist order — **and the BINDING TRACE (round 2)** | **§2.1**, **§2.2(a)** (the named spellings; the *"a read may TEST the claim, never BE the claim"* distinction; **the (α)/(β)/(γ) trace**; the two forbidden reads by `file:line`; the payload-taking pin), **§2.2(b)** (the pair-binding condition), **§5.2 `P-TP-13` limb 4**, **§6.6** clause 3, **§10.3 form 3/14** |
| **C4** — the route's outcome→status table with a post-call joint read; the operator-only §14 line — **and the joint-read-false row (round 2), which round 4 struck on its epoch axis and round 6 RE-INSTATED with its engine-state witness (`R-C12`, §6.2a/§6.12)** | **§4.5** (the table, **its sixth state row 1b — contract AND witness**), **§4.6** (the joint read, the guarantee it makes falsifiable, and the named negative control), **§6.2a** (the axis-scoped strike, the refused `commit_seam` instrument, and the engine-state witness), **§6.12** (**`R-C12`**), **§4.3** (the operator-only clause and the §14.6 choice), **§8.5 item 6** (the §14 rider + the §14.5 note-2 dated record) |
| **C5** — the live battery row's homes moved together, with the id pinned — **six printed, `6 = 4 + 1 + 1` (round 2)** | **§7.1** (the row, incl. the token-bearing 405 probe), **§7.2** (the id verified free), **§8.4** (all four machine-asserted homes + the register-constant home + the docs home, with the arithmetic) |
| **C6** — the `docs/decisions.md` row and its boundary | **§5.4** item 6, **§8.5 item 8** (the row's content and the *"nothing else in that file moves"* boundary) |
| **C7** — the concurrency posture as a DECLINE + the `U5-ADV-2` status-word reconciliation | **§5.4** (all six items), **§1.2** item 2 (the status-word reconciliation) and item 3, **§1.4** (the disclosed widening), **§8.5 items 3/8** |
| **C8** — the `durable-store-spec.md:645-649` rider | **§1.2** item 6, **§8.5 item 4** (the rider's content: *not falsified, but now incomplete as a reader would take it*), **§8.5 item 11** (`:1432`'s exception list) |
| **C9** — the residual hazard's disclosure | **§2.2(a)(3)** (the boot's own spelling, the empty window stated as the boundary, the closing trigger), **§9.3 item 2** (the open/parked table) |

---

## 12. Summary of the numbers this file prints (so a reader can re-derive each one)

| figure | value | where |
| --- | --- | --- |
| the route table | **21 ⇒ 22** rows | §4.1, §8.2, §8.3 N9 |
| `fn router`'s `.route(` calls | **18 ⇒ 19** | §4.2 item 3, §8.2 site #7, §8.3 N1/N4/N7/N10 |
| the 13 class-1 sites + coupled edits | **13 / FOUR** (the 13 count SITES are unchanged by the arithmetic corrections — only their **class split** is re-printed, now as `11 + 2` by the 2026-09-27 dated correction, with `#7` outside both classes; the fourth coupled edit is the fallback's receiver restriction) | §8.2 |
| the census's own split | **`11` literal sites + `2` arithmetic-form sites = `13`** *(2026-09-27 dated correction of the printed `12` + `1`; the two arithmetic sites are `tests/blind_u4_cursor_paged_reads_greens.rs:1916` — A2-stage `:1917` — and `:1995` — A2-stage `:1985` — in two fns over two receivers, so the dedup key does not collapse them; the `#7`-outside-both-classes clause is superseded: the landed classifier does not admit the `.route(` count site at all)* | §8.2's reconciliation note, its arithmetic paragraph and its dated corrections |
| the census figure's homes | **TWO machine-asserted** — `tests/props_a2.rs`'s `P-TP-9` (the classifier: its banner `N sites = A class-1 + B class-2 over F files`, and its own subject-falsifiability limb) + **this unit's second home** (`tests/props_u5_index_availability.rs`'s `P-SM-15`), which **RUNS the classifier and reads its output**, **RE-RUNS the classifier's predicate** over the same scope (asserting agreement, so a moved classifier output reddens here), and asserts the **three-way reconciliation** (`EXPECTED_CLASS1 == 13` == the restricted measurement == the census; `classifier_class1 + the six excluded §11-catalogue sites == the pre-repair figure`; `EXPECTED_CLASS1 + EXPECTED_CLASS2 == 22`; and the corrected split `11 + 2 = 13`), with **its scope the SEVEN-name `EXCLUDED` set**; the retired round-4 form (`EXPECTED_CLASS1 == literal21_sites + arithmetic_sites`) is **superseded as impossible arithmetic** and kept as the dated record | §8.2 |
| the class-2 roster | **9, UNMOVED** (`ENGINE_ENDPOINTS` stays **11**) | §8.2's reconciliation note |
| the census figure | **`22 = 13 + 9`, UNMOVED** (`P-TP-9`'s `expected_class1 = 13`) | §8.2 |
| the route-count constants | `TOTAL_ROWS 22`, `NON_EXEMPT_ROWS 21`, `ROUTER_ROUTE_CALLS 19`, `DISTINCT_PATHS 19` | §8.3 N1/N4 |
| the case pins | **40 ⇒ 42** (both files) | §8.3 N2/N5 |
| the request-encoding classes | **five ⇒ SIX**; the **identity** `11 + 4 + 1 + 2 + 2 + 1 = 21 == NON_EXEMPT_ROWS`; the **prose/message** `20 ⇒ 21` | §8.3 N5(a)/(b), N6 |
| the probe array's type | `[(&str, &str); 21] ⇒ [(&str, &str); 22]`, length `17 + 4 ⇒ 17 + 5`; **the 22nd pair is `("POST", "/engine/maintenance")` and its `u4g25` probe verb is `GET` (expect `405`)** | §8.3 N8 |
| the battery | **SEVEN ⇒ EIGHT**, four machine-asserted homes + the register-constant home + the docs home (**`6 = 4 + 1 + 1`**) | §8.4 |
| the new live row | **`R-L11`** (verified free) | §7 |
| the register | **3 rows** (`P-IM-52`, `P-SM-15`, `P-TP-13` — verified free) + the **4th** budget witness | §5 |
| the caps | **`[50, 48, 30]`**, every cap ≤ 100, **Σ caps = 128 ≤ 400** | §5.2 |
| the cells | **12** across **5 lib / 4 spawned-bin live / 4 source-text** (`R-C3`/`R-C4`/`R-C5`/`R-C6`/`R-C10` primary in **lib** — **`R-C10` is the fifth lib row, §6.13** — `R-C1`/`R-C8`/`R-C11` primary in **source-text** plus `R-C6`'s limb 4 as that group's fifth, **secondary** entry; the four spawned-bin primaries are **`R-C2`, `R-C7`, `R-C9`, `R-C12`** — round 6) | §6.10, §6.11, §6.12, §6.13 |
| the `index_rebuilt` body token | **not a §11 row** — its cell is **`R-C11`** (`index_rebuilt ∉ code_table()` + `from_wire("index_rebuilt", …) == None`), on the `resync_required` precedent | §4.4, §6.11 |
| the estimate of executed cases | **≈ 54–94** (round 4's `≈ 51–90` plus `R-C12`'s six) | §10.1 |
| the install-site census | **UNMOVED** (`durable.rs 1` / bin `1` / eval `1` / `src/store/mod.rs 0`) | §3.2 item 4 |
| the §11 map / `StoreError` / `code_table()` | **22 / 22 / 22, UNMOVED** | §1.2 item 7 |
| the configuration read set | **FIVE, UNMOVED** | §1.2 item 2 |
| the exempt byte-string | **`"/engine/status"`, UNMOVED** | §4.2 item 5 |
| `StoreError`/§11 new rows, new variants, new goldens | **0 / 0 / 0** | §1.2 item 7 |
| the route's outcome states | **6** — §4.5 rows 1, **1b**, 2, 3, plus the two layer rows (405/401); **row 1b is DRIVEN on its engine-state axis by `R-C12` (§6.12), so `P-IM-52`'s totality is over the SIX driven limbs**, with the **epoch-axis** interleaving the one state named as not driven (§6.2a) | §4.5, §5.2, §6.2a, §6.12 |
| the runtime path's call set | `compose_boot_indexes(` **0**, `load_validated_cache(` **0**, `persist_derived_cache(` **0**, `build_boot_vector_index(` **1**, `install_validated_cache(` **1** — in the entry point's own region | §3.1, §3.2, §5.2 `P-TP-13` limb 3 |
| the forbidden-instrument list | **10 (inherited) + 8 (this unit's) = 18** | §10.3 |
| new lib-visible items | **1** | §3.4 |

---
