# Proposal review — "Gnosis is the authority on engine design; Astrographer consumes async"

**Status: PROCEED-WITH-AMENDMENTS — the review PASSES; nothing below authorizes code until the
preconditions land.** Landed by the supervisor/archival role, 2026-09-22 (gate stage 4 = change-analysis, the
file's own original content, with the header block and the **STAGE RECORDS** / **RESIDUAL-RISK AMENDMENTS** /
**PARKED WITH TRIGGERS** sections prepended/appended by the archival pass in the same day — the stage-4 body is
unmodified).

**What the proposal asks.** The user's ruling of 2026-09-22: **Gnosis is now the authority on engine design** —
the engine's **asynchronous consumption surface is authoritative**, and **Astrographer (the Electron shell) will
consume async and will adapt**. The consequence for the trackers: the **`SHELL-2` dependency INVERTS**.
`SHELL-2` — *"(consumer repo) a bounded local cache behind the six synchronous `RagStore` members + a
cursor-resync consumer"* (`docs/specs/gnosis-gr-inbound-review.md:286`) — stops being the precondition that holds
**U4** HELD (`docs/next-steps.md:44`; `docs/HANDOFF.md:305`; `docs/specs/gnosis-grq-inbound-review.md:271`) and
becomes a **consumer obligation owed upstream** (`docs/HANDOFF.md`). **U4's dependency on it is superseded; U4's
own authorization status is unchanged (never authorized).**

**The four gate stages ran — the verdicts.**

| stage | verdict | key findings (condensed) |
| --- | --- | --- |
| **1 · validity** | **VALID-WITH-AMENDMENTS** | Load-bearing: the engine's `RagStore` is **already async** (`src/store/mod.rs:1068-1186`) ⇒ "six synchronous members" is a **consumer-repo fact**; the engine **cannot author or test** a consumer obligation (pure-backend rule; `docs/specs/engine-wire-contract.md:1942`, `:1968`) ⇒ the consumer half goes **upstream** (`docs/HANDOFF.md:80-98` convention); **U4's typed §5.x register row is owed and id-less** (`docs/specs/p2-gnosis-server.md:4589-4590`) while U4 is code-bearing; the engine half of the contract largely exists (`p2` §5.6/§5.7, the U4 cell `:4963-4966`) but **no paginated route rows or page shapes exist** (`docs/specs/gnosis-grq-inbound-review.md:203`). |
| **2 · critique** | **must-fix list (i)–(viii)** — all accepted as real | (i) no pinned consistency for a page-walk resync (`p2:1663-1666`, `:1692-1694`; no global lock; point-in-time refused `:1543-1548`); (ii) "U4 unblocked" contradicts **four in-force clauses** + the **seven further `SHELL-2`-as-precondition cells** (`:16`, `:97`, `:209-210`, `:283`, `:457`, `:601`) ⇒ explicit supersession rulings + a **new ACTIVE decision row**; (iii) the consumer obligation needs an artifact + trigger + failure evidence + a **U4 battery row with a park reason** (`p2-gnosis-server-live-pending-battery.md:169`, `:191`, `:200-204`); (iv) U4's route growth reddens **six landed count assertions** (4 × `route_bijection().len() == 14` + 2 × `ENGINE_ENDPOINTS.len() == 11`) + the verbatim-equality guard, and `p2:4483`'s three-site claim is **wrong**; (v) case (ii) (trimmed) vs case (iii) (uninterpretable/foreign) must be discriminated by **engine-derivable state** (`engine-wire-contract.md:701-705`, `:815-821`; `retention_floor()` owed, `durable-store-spec.md:1315`); (vi) **no engine-side safety bound** on `GET /changes` (`p2:1549-1554`, `:1633-1634`, `:1662-1664`); (vii) the durability code's **O-8** precondition and `GNOSIS_SERVER_STORE_PATH` are **NOT discharged** (`durable-store-spec.md:2220-2224`, `:1281`); (viii) the retention floor is **new configuration surface** against the closed-knob discipline (`docs/decisions.md:94`; `p2:3865`) — **REFUSED** as a bin read form. |
| **3 · architecture** | **PROCEED-WITH-AMENDMENTS** | Shape = **(C) both**: a dated review record + in-place amendments + a **U4 unit contract**; the **consumer obligation never appears in an engine spec** (upstream row only). **`BOUNDARY RULE:`** the engine contract binds only what its own store and wire can observe — cursor semantics, route/frame shapes, page and cursor encodings, bounds, and the encoding of the pinned `resync-required` outcome — while every consumer cache, resync consumer, projection or authority mapping stays the consumer's own record, cited but never authored or tested engine-side. **`BIGGEST RISK:`** U4 lands with the engine's own contract as its only caller — a brand-new paged-read and change-feed surface that **no real caller exercises at landing**, so a wrong pin becomes a later P1a-class wire-version decision plus a re-derivation of register/goldens/count assertions. |
| **4 · change-analysis** | **PROCEED-WITH-AMENDMENTS** | This record's own content (below): IMPACT MAP · SUPERSESSIONS (8 rulings covering 13 live precondition cells) · OBLIGATIONS (11 engine + 6 consumer) · RESIDUALS (5) · PRECONDITIONS (PC-1…PC-8) · OUT OF SCOPE · SEQUENCE. |

**Go-ahead record (the user's ruling, 2026-09-22), quoted:**

> "Gnosis is now the authority on engine design: the engine's asynchronous consumption surface is authoritative,
> and Astrographer (the Electron shell) will consume async and will adapt." The `SHELL-2` dependency therefore
> inverts: `SHELL-2` stops being a precondition that holds **U4** HELD and becomes a **consumer obligation**.

**The go-ahead is IN DIRECTION ONLY.** Per gate 1 (`AGENTS.md`) and `docs/specs/gnosis-grq-inbound-review.md:277`,
a passing review **plus** the user's go-ahead may proceed — and this ruling proceeds to **docs and preconditions
only**: it authorizes **no code**, discharges **no** O-8/durability gate, and adds **no** engine-side consumer
artifact. **None of PC-1…PC-8 is satisfied by prose that does not cite the tree.**

---

## STAGE RECORDS

Condensed stage summaries; each finding carries its `file:line` evidence. The stage-4 body below is the
authoritative change set.

### 1 · Validity — VALID-WITH-AMENDMENTS

| # | finding | evidence |
| --- | --- | --- |
| V-1 | **The engine's store surface is already asynchronous** — `pub trait RagStore` returns `impl Future<Output = Result<…, StoreError>>` member by member, so the "six synchronous `RagStore` members" that justified `SHELL-2` are a **consumer-repo fact** about the shell's `RagStore`-shaped wrapper, not an engine property. | `src/store/mod.rs:1068-1186` (members `:1068-1097`); `docs/specs/gnosis-gr-inbound-review.md:286` |
| V-2 | **The engine cannot author or test a consumer obligation.** A consumer-runtime property is not adjudicable from this role (pure-backend rule), so the consumer half goes **upstream** — the `docs/HANDOFF.md` ask convention, never an engine spec clause or test row. | `docs/specs/engine-wire-contract.md:1942`, `:1968`; `docs/HANDOFF.md:80-98` |
| V-3 | **U4's typed §5.x register row is owed and id-less while U4 is code-bearing** — so `PBT-GATE-MANDATORY` is engaged and no zero-row exemption is available for the engine half. | `docs/specs/p2-gnosis-server.md:4589-4590`; `docs/decisions.md:110` |
| V-4 | **The engine half of the contract largely already exists** — the cursor contract, the change-feed staleness/reconnect contract and the U4 unit cell are pinned in force. | `p2` §5.6 `:1535-1582`, §5.7 `:1679-1740`; `engine-wire-contract.md` §4.6 `:583-709`, §4.7 `:711-747`; the U4 cell `p2:4963-4966` |
| V-5 | **…but no paginated route rows or page shapes exist** — a measured absence, not a rule; it becomes a U4 obligation (E3). | `docs/specs/gnosis-grq-inbound-review.md:203`; "no U4 artifact exists today", `durable-store-spec.md:1281` |
| V-6 | **The cost side is nearly nil:** the ruling moves no durable-store code — D-D1 and the GRQ-3 rider stay gated on the consumer's O-8 amendment, and the cursor/feed work targets the in-memory store the bin actually builds. | `durable-store-spec.md:2220-2224`, `:1281`; `docs/next-steps.md:47-48`; `src/bin/gnosis_server.rs:381` |

### 2 · Critique — the must-fix list

| # | must-fix | evidence |
| --- | --- | --- |
| i | **A page-walk resync has no pinned consistency.** A consumer that re-reads pages across a concurrent commit can compose a mixed view: there is no global lock, and a point-in-time read is refused — so the guarantee must be **pinned or recorded best-effort**. | `p2:1663-1666`, `:1692-1694`; no-global-lock `decisions.md:101`; point-in-time refused `p2:1543-1548` |
| ii | **"U4 unblocked" contradicts four in-force clauses** (the D-D1 scope guard, the strict reconcile order, the value claim, the Q3 answer) **plus seven further `SHELL-2`-as-precondition cells in the same file** — each needs an explicit dated supersession ruling, and the whole inversion needs a **new ACTIVE decision row**. | `durable-store-spec.md:1285-1287`; `gnosis-gr-inbound-review.md:306-308`, `:314-321`, `:342`, `:16`, `:97`, `:209-210`, `:283` (dep cell), `:457`, `:601`; `gnosis-grq-inbound-review.md:203`, `:271` |
| iii | **The consumer obligation needs its own artifacts**: a request row with a **trigger**, recorded **failure evidence**, and a **U4 battery row with a park reason** — the obligation is real but has no home today. | `docs/HANDOFF.md:80-98` (row convention); `p2-gnosis-server-live-pending-battery.md:169`, `:191`, `:200-204` |
| iv | **U4's route growth reddens six landed count assertions**: 4 × `route_bijection().len() == 14` (`tests/gnosis_server_conformance.rs:305-307`, `tests/props_gnosis_server.rs:868-876`, `tests/blind_p2_gnosis_server_greens.rs:273-280`, `tests/blind_u5_boot_vector_index_greens.rs:1993-2000`) + 2 × `ENGINE_ENDPOINTS.len() == 11` (`tests/crud_wire_conformance.rs:394-395`, `tests/blind_p1a_crud_wire_greens.rs:538-543`) + the verbatim-equality guard (`tests/gnosis_server_conformance.rs:346-347`) — and the in-force claim that names **three** sites is **wrong**. | those sites; `p2:4483`; IMPACT MAP's citation-hygiene note below |
| v | **Case (ii) (trimmed) vs case (iii) (uninterpretable/foreign) must be discriminated by engine-derivable state** — otherwise the consumer's resync decision is undecidable from the wire and the engine is asked to guess. | `engine-wire-contract.md:701-705`, `:815-821`; `retention_floor()` owed, `durable-store-spec.md:1315` |
| vi | **No engine-side safety bound is stated on `GET /changes`** — no READY gate, frames may be lost, no replay log — so the bounds exist but must be re-stated as **binding on a named consumer**. | `p2:1549-1554`, `:1633-1634`, `:1662-1664`; `engine-wire-contract.md:807` |
| vii | **The durability code's O-8 (`SINGLE-WRITER-STORE`) precondition and `GNOSIS_SERVER_STORE_PATH` are NOT discharged** by this ruling — the inversion does not touch them. | `durable-store-spec.md:2220-2224`, `:1281`; `p2`-battery `R-L5`/`R-L6`/`R-L7` |
| viii | **The retention floor is new configuration surface** if it becomes a bin read form — against the closed-knob discipline — so it is **REFUSED** as a bin read form (format-internal bound + a test-only override at the store seam). | `docs/decisions.md:94`; `p2:3865`; `p2-gnosis-server-live-pending-battery.md:204`; `durable-store-spec.md:1475` |

### 3 · Architecture — PROCEED-WITH-AMENDMENTS

| # | finding | evidence |
| --- | --- | --- |
| A-1 | **Shape = (C) both**: a dated review record **and** in-place amendments **and** a **U4 unit contract**. A top-level U4 spec is cheaper than amending `p2` in place (U4 is L and owns five surfaces), but it must **cite** `p2` §5.2/§5.6/§5.7 and `engine-wire-contract.md` §4.6/§4.7 rather than restate them. | IMPACT MAP's U4-contract row; PC-4 |
| A-2 | **The consumer obligation never appears in an engine spec** — no shell-side cache contract, resync implementation or consumer-tree decision may be authored or tested engine-side; it is an upstream ask with a named owner and a trigger. | `engine-wire-contract.md:1942`, `:1968`; OBLIGATIONS' consumer table C1–C6 |
| A-3 | **`BOUNDARY RULE:`** the engine contract binds only what its own store and wire can observe — cursor semantics, route/frame shapes, page and cursor encodings, bounds, and the encoding of the pinned `resync-required` outcome — while every consumer cache, resync consumer, projection or authority mapping stays the consumer's own record, cited but never authored or tested engine-side. | obligations E1–E11 vs C1–C6; refusals R1–R6 |
| A-4 | **`BIGGEST RISK:`** U4 lands with the engine's own contract as its only caller — a brand-new paged-read and change-feed surface that **no real caller exercises at landing**, so a wrong pin becomes a later P1a-class wire-version decision plus a re-derivation of register/goldens/count assertions. Priced as RESIDUAL 1 and PARKED WITH TRIGGERS row 1. | `gnosis-gr-inbound-review.md:317-318`; `gnosis-grq-inbound-review.md:271` |

### 4 · Change-analysis — PROCEED-WITH-AMENDMENTS

See the file's own body: **VERDICT** · **IMPACT MAP** · **SUPERSESSIONS** · **OBLIGATIONS** · **RESIDUALS** ·
**PRECONDITIONS** · **OUT OF SCOPE** · **SEQUENCE**. Counts as landed: **8** supersession/keep rulings covering
**13** live precondition cells across three spec files · **11** engine obligations (E1–E11) · **6** consumer
obligations (C1–C6) · **6** refusals (R1–R6) · **5** residual rows (three to `docs/pending.md`, one to the
residual register, one to `docs/defects.md`) · **8** binding preconditions (PC-1…PC-8).

---

**Gate stage 4 (change-analysis / verdict).** Inputs: stages 1–3 (validity = VALID-WITH-AMENDMENTS;
critique's must-fix list (i)–(viii); architecture review), the user's ruling of 2026-09-22, and the
repo tree at this pass. This record is the **authority** for what the ruling changes; it is **not** an
authorization to code (gate 1, `AGENTS.md`, and `docs/specs/gnosis-grq-inbound-review.md:277`).

---

## VERDICT

**PROCEED-WITH-AMENDMENTS — the ruling is accepted in direction and passes; nothing is authorized until the
eight preconditions below are landed in one pass.**

**Why it is a good idea on balance.** The ruling costs the engine almost nothing it is not already carrying
and removes a *false* blocker:
- the engine's store surface is **already async** — `pub trait RagStore` returns
  `impl Future<Output = Result<…, StoreError>>` member by member (`src/store/mod.rs:1068-1097`), so the six
  "synchronous `RagStore` members" that justified `SHELL-2` (`docs/specs/gnosis-gr-inbound-review.md:286`)
  are a **consumer-repo fact** about the shell's `RagStore`-shaped wrapper, not an engine property;
- `SHELL-2` sits in the **Blocking dep** column of a consumer-side unit (`:286`, `:283`), so as written it
  makes an **engine** unit wait on a **consumer** unit — exactly the coupling the pure-backend rule forbids
  the engine to author (`docs/specs/engine-wire-contract.md:1942`, `:1968`: the engine cannot adjudicate a
  consumer-runtime property and does not add fields for one);
- U4's contract half is **already pinned in force** (`docs/specs/p2-gnosis-server.md` §5.6 `:1535-1582`, §5.7
  `:1679-1740`, `docs/specs/engine-wire-contract.md` §4.6 `:583-709`, §4.7 `:711-747`), its §11 register row is
  **owed and id-less** (`p2:4589-4590`), and no U4 artifact exists in `src/` (paged route rows and page shapes:
  `docs/specs/gnosis-grq-inbound-review.md:203`; "no U4 artifact exists today", `durable-store-spec.md:1281`) —
  so re-pinning before it is built is the cheapest possible moment.
**What it does not cost:** the ruling moves *no* durable-store code. The D-D1 code and the GRQ-3 rider stay
gated on the consumer's O-8/`SINGLE-WRITER-STORE` amendment (`docs/specs/durable-store-spec.md:2220-2224`,
`:1281`; `docs/next-steps.md:47-48`), and the cursor accessor + `GET /changes` work on the **in-memory** store
the bin actually builds (`src/bin/gnosis_server.rs:381`).

**What must change anyway** (the four must-fix classes the critique found are real and load-bearing):
1. the inversion **creates an obligation the engine cannot hold** — a consumer contract with no engine-derivable
   consistency and no discrimination rule is unverifiable from this role; the U4 spec must pin
   **consumer-observable** semantics only;
2. four in-force clauses contradict "U4 unblocked" and need **explicit dated supersession** (§SUPERSESSIONS);
3. U4's route growth reddens a **miscounted** assertion set — the critique's "5 route-count asserts + 2 11-row
   CRUD asserts" understates it: the tree carries **6 route-count sites** and the CRUD-path asserts are
   *inside* three of them (see IMPACT MAP, test side);
4. the retention floor is **not** new bin configuration surface if the engine refuses the knob — which it should.

---

## IMPACT MAP

| artifact | change type | what changes | authority |
| --- | --- | --- | --- |
| `docs/specs/decisions.md:92-96` table | **new** ACTIVE row `GNOSIS-ASYNC-CONSUMPTION-AUTHORITY` | the engine's async consumption surface is authoritative; the shell adapts; `SHELL-2`'s bounded cache + cursor-resync consumer becomes a **consumer obligation**; U4's precondition becomes the spec gate, **not** `SHELL-2`. **This review record is its source contract.** | this record |
| `docs/decisions.md:121` `GNOSIS-CHANGE-CURSOR` | **unchanged-but-re-cited** | its persistence clause is already superseded in place (2026-09-22, `ENGINE-CURSOR-RESTART-STABLE`); the new authority row cites it so the inversion is not read as reopening the cursor's scope ("cache invalidation / resync / de-dup ONLY") | `:98`, `:121` |
| `docs/decisions.md:98` `ENGINE-CURSOR-RESTART-STABLE` | **unchanged-but-re-cited** | gains its **code**: U4's accessor/feed is where this row stops being contract-only; no text change owed | `durable-store-spec.md:1281` |
| `docs/decisions.md:119` `GNOSIS-RBAC-EDIT-ENFORCEMENT` | **unchanged-but-re-cited** | the async surface does **not** move RBAC: the shell-side deny and the decode-layer `caller` check are untouched; the new row must say the inversion changes **no** authority boundary | `:119` |
| `docs/decisions.md:103` `WRITER-ACTOR-JOURNAL` | **unchanged-but-re-cited (with a guard)** | the tokio writer-actor stays held off; the U4 spec must state that the change feed reads the existing `MutationJournal`/`epoch` accessors and **does not** purchase the actor (else GR-3's parked trigger `pending.md:98` is silently discharged) | `:103`; `pending.md:98` |
| `docs/decisions.md:117` `P2-GNOSIS-SERVER-LANDED` | **unchanged-but-re-cited** | its "14 endpoints"/"14-row routing bijection" is a landed-row record; the U4 spec cites it as the **pre-growth** count so no reader takes 14 as a cap (U1 already deleted the fixed-count clause, `p2:821-825`) | `:117` |
| `docs/specs/engine-wire-contract.md:700` §4.6 case (ii) | **amended** | drop the "code lands in U4 / **HELD**" framing for the encoding clause; U4 **is** the wire encoding owner **now authorized to author it**; keep "the outcome is pinned, U4 owns the encoding ONLY" | `:700`; `durable-store-spec.md:1278` |
| `engine-wire-contract.md:711-747` §4.7 | **amended** | the feed's numbered staleness contract already carries "frames may be lost / not a durable log" (`:807`) and the REPEAT rule (`:744-747`); add the explicit statement that these are **engine-side safety bounds in force** (no replay log, no `?since=`, no READY gate justified) and that they now bind a **named consumer** | `:730-731`, `:807`, `:744-747` |
| `docs/specs/p2-gnosis-server.md` §5.6 `:1535-1582` | **amended** | the staleness/reconnect clause is re-read against the inversion: the **consumer** obligation (re-read after a detected jump) is stated as the consumer's, not as "SHELL-2's" (`:1666-1673`); the cursor-first frame's authority is unchanged | `:1662-1673` |
| `p2` §5.7 `:1679-1740` | **amended** | pin the **consistency** semantics the critique (i) found missing: no point-in-time, no global lock (`decisions.md:101`, `:102`), but a **per-page coherence watermark** (the snapshot/`epoch` the page was composed over) plus the **engine-derivable discriminator** for §4.6 case (ii) vs (iii) — the retention floor (`durable-store-spec.md:1315`) — so the consumer's resync decision is decidable without the engine guessing | `:1692-1694`; `engine-wire-contract.md:701-705` |
| `p2` §5.2 route-count claims (`:823-825`, `:4483`) | **amended (reconciliation)** | the route-growth amendment rule stands; **the cited assertion set is wrong and must be re-derived from the tree** (6 route-count sites, see test side) | `:821-825`, `:4483-4485` |
| `p2` §9.5 register notes (`:4585-4591`) | **amended** | "only U4's row remains owed and id-less" stays true; add that U4's register row is now **owed by an authorized spec pass** and that **only the consumer half** may take the `PBT-GATE-MANDATORY` zero-row exemption (`decisions.md:110`) | `:4589-4590` |
| `p2:4963-4966` (U4 cell) | **amended** | "plus `SHELL-2`'s bounded consumer cache" moves out of the **engine** unit's scope into the consumer-obligation row; the cell's HELD marker becomes "authorizable on this review" | `:4963-4966` |
| `p2:4010-4019` (§9.5.6's "With U4 (HELD)") | **amended** | the clause's *rule* stands (U6 touches no route/cursor); its **status word** must move, or a future round reads "U4 is HELD" against an authorized U4 ***(DOC-REVIEW gate, 2026-09-22 — the move this row's action demanded **has now happened, in the landed form**: `p2` §9.5.6's cell was re-pointed by the U4 pass, and the unit's status is **AUTHORIZED-AND-LANDED** — U4's code is LANDED-GREEN with all eight gates run (red set **104** missing-symbol compile errors → in-crate green **720** → blind-greens **+40** → trio `cargo test` **760 / 0** serial; property layer **400 executed / 400 caps ≤ 400**, 7/7 rows HELD; blind-greens **40/40**; route table `14 ⇒ 17`). The clause's *rule* — U6 touches no route or cursor — is unchanged and in force.)*** | `:4012-4014` |
| `docs/specs/<u4-unit>.md` (new top-level U4 contract) | **new** | the engine-side U4 contract + §5.x register rows + the live battery row + the exact resync-required wire rendering. **Cheaper than amending `p2` in place** (U4 is L and owns five surfaces), but it **must** cite `p2` §5.2/§5.6/§5.7 and `engine-wire-contract.md` §4.6/§4.7 rather than restating them (the D-D1 remands show what restatement costs) | this record, PC-4 |
| `docs/specs/p2-gnosis-server-live-pending-battery.md` §3.6 | **amended + new row** | U4 has **no live row** today: §3.6 carries `R-L4` (U6, `:137`) and `R-L5`/`R-L6`/`R-L7` (D-D1, `:202-204`) and is explicitly scoped to those **four** (`:193-197`). U4's live obligation (cursor-first frame, restart equality, trimmed-cursor refusal via §4.6 case (ii), paged-read bounds) needs its **own row with a park reason**, following `R-L4`'s contract-only precedent (`:169` — and note that since **U4 REMAND ROUND 3, 2026-09-22, FINDING 2**, the in-force `R-L4` row renders in its **own one-row table** in §3.6 rather than as a loose pipe line, so §3.6's counts read: FOUR rows in the main table + `R-L4` = **FIVE** rows total) | `:193-197`, `:169` |
| `docs/pending.md:104` (route growth) | **amended** | "Route growth beyond U4" is re-pointed: U4's growth is now authorized-in-principle work, so the parked row covers growth **beyond** U4 and the **NINE**-site assertion census (**U4 REMAND ROUND 3, 2026-09-22, FINDING 1**; the superseded five→**six** reading — this record's own pre-remand cell — is kept as the dated record, as is round 1's *"seven"*) | `:104` |
| `docs/pending.md:106` (`U5-ADV-3` golden unit) | **amended** | its "best done with the U4/golden work" recommendation names "U4's authorization (once `SHELL-2` lands consumer-side)" as the trigger — that trigger is discharged; the unit becomes schedulable but **stays unauthorized** | `:106` |
| `docs/pending.md:108` (closed-configuration-set) | **amended (re-citation)** | record the **refusal** of the retention window as a bin read form (PC-7), so the row's "a sixth form" arithmetic is not left open | `:108` |
| `docs/pending.md` (three new rows) | **new** | §RESIDUALS 1–3 below | this record |
| `docs/defects.md` | **new — one row (review finding, not code)** | the stale citation census: `p2:4483` names **three** count sites (`gnosis_server_conformance.rs:305`, `props_gnosis_server.rs:702`, `blind_p2_gnosis_server_greens.rs:218`) and calls them the set U4 supersedes; the tree has **NINE** (listed below — **FIVE** of them carrying the CRUD-path assert; **U4 REMAND ROUND 3, 2026-09-22, FINDING 1**, whose landing **corrected this row in place**: `docs/defects.md:83` now prints the nine-site census with five CRUD-path asserts; the superseded figures *"six"* — this record's own pre-remand cell, kept as the dated record — and round 1's *"seven"* are no longer printed as in force), two of the three cited numbers no longer resolve to a route-count assertion, and the two round-3 additions are `tests/blind_p2_gnosis_server_greens.rs:310` and `tests/blind_u5_boot_vector_index_greens.rs:2021`. Home: a docs-layer row of the `RBAC-DOC-DRIFT` class (`defects.md:82`) | `defects.md:82` precedent |
| `docs/next-steps.md:47` (`U4 stays HELD on the consumer-side SHELL-2`) | **amended** | U4's status becomes "authorizable on a passing review"; the HANDOVER STATE sentence and `:61`'s ledger line for U4 move with it ***(DOC-REVIEW gate, 2026-09-22 — the move has now gone **past** "authorizable": both cells carry dated markers recording U4 as AUTHORIZED-AND-LANDED (all eight gates run; trio `cargo test` **760 / 0** serial; property layer 7/7 HELD, `Σ caps = 400 ≤ 400`; blind-greens **40/40**; route table `14 ⇒ 17`), with `SHELL-2` a consumer obligation owed upstream. The cited `:47`/`:61` numbers were pre-U4 anchors; the cells are located by their clause text.)*** | `:47`, `:61` |
| `docs/HANDOFF.md:305` ("U4 remains HELD (it needs the consumer-side `SHELL-2`)") | **amended + new upstream row** | the HELD text is corrected; and the **inversion becomes an upstream ask**: the shell must implement the bounded cache + cursor-resync consumer and adjust its `RagStore`-shaped wrapper to the engine's async surface ***(DOC-REVIEW gate, 2026-09-22 — the correction has now happened **twice over**: the cell carries a SUPERSEDED-IN-PLACE marker for the `SHELL-2` conjunct **and** a `DOC-REVIEW gate, 2026-09-22` marker for the `U4 remains HELD` status word, whose in-force reading is **AUTHORIZED-AND-LANDED** (all eight gates run; trio `cargo test` **760 / 0** serial; property layer 7/7 HELD; blind-greens **40/40**; route table `14 ⇒ 17`). The upstream ask (C1–C6) is unchanged. The `:305` number was a pre-U4 anchor; the cell is located by its clause text.)*** | `:305` |
| `docs/specs/gnosis-gr-inbound-review.md:283, :286` | **superseded in place** (dated note) | U4's `SHELL-2` dep and `SHELL-2`'s own row | §SUPERSESSIONS |
| `docs/specs/gnosis-gr-inbound-review.md:16`, `:97`, `:209-210`, `:283`, `:457`, `:601` | **superseded in place** (dated note) | the remaining `SHELL-2`-as-precondition sites (§SUPERSESSIONS row 4b) — the per-unit prerequisite columns, the GR-4 trigger, and the executed-state notes | §SUPERSESSIONS 4b |
| `docs/specs/gnosis-gr-inbound-review.md:306-308`, `:314-321`, `:342` | **superseded in place** (dated note) | reconcile order + shell-first statement + the parked "U4 waits on SHELL-2" cell | §SUPERSESSIONS |
| `docs/specs/gnosis-grq-inbound-review.md:203`, `:271` | **amended** | §U4 route rows/page shapes are now authorable; Q3's "U5 only" answer is re-answered for U4 | `:271` |
| `docs/specs/durable-store-spec.md:1285-1287`, `:1281` | **superseded in place** (dated note) | SHELL-2 is not U4's precondition | §SUPERSESSIONS |
| `durable-store-spec.md:2220-2224` | **unchanged-but-re-cited** | O-8 stays a precondition for the **durable-store code**, not for U4. The inversion does **not** discharge it | `:2220-2224` |
| `docs/specs/rbac-caller-review.md`, `p1a-document-crud-wire.md` | **unchanged** | no RBAC, no P1a wire change is authorized by this ruling | `decisions.md:119` |
| **test side — reddened by U4's growth** | | | |
| `tests/gnosis_server_conformance.rs:305-307` | **reddened (expected)** | `route_bijection_has_14_rows`, `assert_eq!(table.len(), 14)` — re-derived in U4's unit (`p2:4482-4485`) | `:307` |
| `tests/props_gnosis_server.rs:868-876` | **reddened (expected)** | `p_im_3_route_bijection`'s `if table.len() != 14` — the **property** row U4 must extend (`p2:4480-4481`) | `:874` |
| `tests/blind_p2_gnosis_server_greens.rs:273-280` | **reddened (expected)** | `s2_route_bijection_14_rows` | `:276-280` |
| `tests/blind_u5_boot_vector_index_greens.rs:1993-2000` | **reddened (expected)** | `u5_25_no_route_error_map_or_frozen_type_moved` (U5's isolation claim, written against 14 rows); the **unit that adds routes** must re-scope it — it is a **blind** file, so the re-scope is a supervisor/TestWriter edit, not U4's unilateral act | `:1994-1999` |
| `tests/crud_wire_conformance.rs:394-395` — **CRUD-path assert inside a route-count site** | **unchanged but re-cited** | `endpoint_paths_are_bijective` asserts `ENGINE_ENDPOINTS.len() == 11`; U4 adds **no** CRUD method, so this stays green — it reddens only if U4 grows `ENGINE_ENDPOINTS` | `:395` |
| `tests/blind_p1a_crud_wire_greens.rs:538-543` — same class | **unchanged but re-cited** | `ENGINE_ENDPOINTS.len() == 11` | `:543` |
| `tests/gnosis_server_conformance.rs:346-347` | **unchanged but re-cited** | `route_bijection_crud_paths_equal_engine_endpoints` — asserts **verbatim equality** of the 11 CRUD rows; growth is tolerated, a **reordering** is not | `:347` |
| `tests/props_crud_wire.rs:841` (`if ENGINE_ENDPOINTS.len() != 11 {`) inside the live property row `p_sm_3_crud_endpoint_unique` (`tests/props_crud_wire.rs:836`) — **the SEVENTH of the NINE count sites** (ADDED by U4 REMAND ROUND 1, 2026-09-22, MUST-FIX 2; **re-labelled by U4 REMAND ROUND 3, 2026-09-22, FINDING 1** — the superseded label read *"the SEVENTH count site, ADDED by …"*, i.e. it named the site as the census's last member, and is kept as the dated record) | **unchanged but re-cited** | the **same class as the `tests/props_gnosis_server.rs:868-876` site**: an engine count guard **inside a live property row** (the P1a executed layer, `tests/props_crud_wire.rs`, 8 rows, green — `docs/decisions.md:117`); U4 adds **no** CRUD method, so it stays green and reddens only if `ENGINE_ENDPOINTS` moves | `:841` |
| `tests/blind_p2_gnosis_server_greens.rs:310` (`assert_eq!(crud_paths.len(), 11, "S3: exactly 11 CRUD paths")`) — **a `== 11` CRUD-path guard, the EIGHTH of the NINE count sites** (ADDED by U4 REMAND ROUND 3, 2026-09-22, FINDING 1 — the cell the round-2 census named only inside a supervisor note) | **unchanged but re-cited** | the **same class as the `tests/crud_wire_conformance.rs:394-395` site**: an `ENGINE_ENDPOINTS`-equivalent CRUD-path count guard; U4 adds **no** CRUD method, so it stays green and reddens only if `ENGINE_ENDPOINTS` grows | `:310` |
| `tests/blind_u5_boot_vector_index_greens.rs:2021` (`assert_eq!(engine_paths.len(), 11, "the 11 CRUD rows are unchanged")`) — **a `== 11` CRUD-path guard, the NINTH of the NINE count sites** (ADDED by U4 REMAND ROUND 3, 2026-09-22, FINDING 1 — the cell the round-2 census named only inside a supervisor note); **this cell sits in a BLIND file**, so its re-scope is a supervisor/TestWriter edit under the blind-set convention, never U4's unilateral act | **unchanged but re-cited** | the **same class as the `tests/blind_p1a_crud_wire_greens.rs:538-543` site**: the 11 CRUD rows are unchanged by U4; it reddens only if `ENGINE_ENDPOINTS` moves | `:2021` |
| `tests/blind_p1a_crud_wire_greens.rs:472` | **unchanged** | `§11 map has exactly 21 rows` — a **dated executed record** of the pre-fold landed blind set (the in-force count is 22); **not** a U4 red site | `:472` |
| `tests/wire_conformance.rs:1255-1345` (frozen key sets), `:1129` (producer coupling) | **unchanged but re-cited** | U4 adds no `EngineStatus`/`HealthReport` field, so the V-8 goldens do not move (`gnosis-grq-inbound-review.md:262`) | `:262` |

**Citation hygiene (filed as a must-fix, PC-3).** The critique-supplied anchors for the red set are partly
stale and the census is short: measured in the tree, the route-count sites are
`tests/gnosis_server_conformance.rs:305-307` · `tests/props_gnosis_server.rs:868-876` ·
`tests/blind_p2_gnosis_server_greens.rs:273-280` · `tests/blind_u5_boot_vector_index_greens.rs:1993-2000`
(**four** `route_bijection().len() == 14` asserts) **plus** the two `ENGINE_ENDPOINTS.len() == 11` CRUD-path
asserts (`tests/crud_wire_conformance.rs:394-395`, `tests/blind_p1a_crud_wire_greens.rs:538-543`), with
`tests/gnosis_server_conformance.rs:346-347` as the verbatim-equality guard — **NINE count sites, five of
which carry the CRUD-path assert** (**U4 REMAND ROUND 3, 2026-09-22, FINDING 1**: the five are sites 5–9 —
`tests/crud_wire_conformance.rs:394-395`, `tests/blind_p1a_crud_wire_greens.rs:538-543`,
`tests/props_crud_wire.rs:841`, `tests/blind_p2_gnosis_server_greens.rs:310`,
`tests/blind_u5_boot_vector_index_greens.rs:2021`; the superseded pre-remand
reading *"six count sites, three of which already carry the CRUD-path assert inside them"* is kept verbatim
just above as its dated record, never deleted). The cited `props_gnosis_server.rs:702` and
`blind_p2_gnosis_server_greens.rs:218` do **not** resolve to a route-count assertion today
(`:702` is `gen_result`'s `GetDocument` arm; `:218` is `Command::new(SERVER_BIN)`). **The red set must be
re-anchored from the tree before it is derived**, and `p2:4483`'s three-site claim corrected in the same pass.

***(U4 REMAND ROUND 1, 2026-09-22 — MUST-FIX 2: the census above is NINE count sites, not six, and the
pre-remand "six count sites, three of which already carry the CRUD-path assert inside them" wording is kept
verbatim just above as its dated record, never deleted. The SEVENTH site is
`tests/props_crud_wire.rs:841` — `if ENGINE_ENDPOINTS.len() != 11 {` inside the live property row
`p_sm_3_crud_endpoint_unique` (`tests/props_crud_wire.rs:836`), the **same class as the
`tests/props_gnosis_server.rs:868-876` site** (an engine count guard inside a live **property** row) and part
of the P1a executed layer, green (`docs/decisions.md:117`). So the census in force is: **four**
`route_bijection().len() == 14` asserts (sites 1–4) **plus THREE `ENGINE_ENDPOINTS.len() == 11` guards**
(`tests/crud_wire_conformance.rs:394-395`, `tests/blind_p1a_crud_wire_greens.rs:538-543`,
`tests/props_crud_wire.rs:841`) = **SEVEN**, with `tests/gnosis_server_conformance.rs:346-347` as the guard;
**FOUR** of the seven already carry the CRUD-path assert inside them. U4's unit contract
(`docs/specs/u4-cursor-paged-reads.md` §4.3) is the re-anchored seven-site census, and the defect row
`ASYNC-AUTH-CITATION-DRIFT` (`docs/defects.md:83`) still prints "SIX" — **that row's text must be updated to
"seven" by the supervisor** (a tracker edit, which U4's spec-gate pass may not make).)***

***(U4 REMAND ROUND 3, 2026-09-22 — FINDING 1: the census IN FORCE is **NINE** count sites, **FIVE** of which
carry the CRUD-path assert, and the round-1 block just above is the dated record of **SEVEN**/FOUR, kept
verbatim, never deleted (its own "still prints SIX / must be updated to seven" clause is superseded, not in
force). The two sites round 1's census did not name are the `== 11` CRUD-path guards
`tests/blind_p2_gnosis_server_greens.rs:310` (`crud_paths.len() == 11`) and
`tests/blind_u5_boot_vector_index_greens.rs:2021` (`engine_paths.len() == 11`) — **both are now rows of this
record's IMPACT MAP, both re-cited unchanged and both green under U4** (U4 grows no CRUD method); the site
`tests/props_crud_wire.rs:841` is therefore **the seventh OF NINE**, not the census's last member. The census
in force, enumerated: **four** `route_bijection().len() == 14` asserts (`tests/gnosis_server_conformance.rs:305-307`,
`tests/props_gnosis_server.rs:868-876`, `tests/blind_p2_gnosis_server_greens.rs:273-280`,
`tests/blind_u5_boot_vector_index_greens.rs:1993-2000` — sites 1–4) **plus five** `ENGINE_ENDPOINTS.len() == 11`
CRUD-path guards (`tests/crud_wire_conformance.rs:394-395`, `tests/blind_p1a_crud_wire_greens.rs:538-543`,
`tests/props_crud_wire.rs:841`, `tests/blind_p2_gnosis_server_greens.rs:310`,
`tests/blind_u5_boot_vector_index_greens.rs:2021` — sites 5–9) = **NINE**, with
`tests/gnosis_server_conformance.rs:346-347` as the verbatim-equality guard; **FIVE of the nine carry the
CRUD-path assert** (sites 5–9). U4's unit contract (`docs/specs/u4-cursor-paged-reads.md` §4.3) is the
re-anchored **nine**-site census, and `docs/defects.md:83`'s `ASYNC-AUTH-CITATION-DRIFT` row prints the
**NINE**-site set with **five** CRUD-path asserts — corrected by the supervisor in the same pass, so no live
cell of this record still asks for it.)***

---

## SUPERSESSIONS

| # | in-force clause | ruling | why |
| --- | --- | --- | --- |
| 1 | `docs/specs/durable-store-spec.md:1285-1287` — *"U4's authorization, its `SHELL-2` dependency and its own spec gate are untouched"* | **SUPERSEDE the dependency conjunct only, in place, dated 2026-09-22** | The sentence is a D-D1 *scope guard* (protecting the cursor contract from being read as U4's authorization) and stays true of the **contract** and the **spec gate**. Only the `SHELL-2` conjunct is reversed: a consumer-side unit may not be a precondition of an engine unit (`AGENTS.md` pure-backend; `engine-wire-contract.md:1942`). Keep the sentence; append the dated reversal and re-point `:1281`'s "(HELD)". |
| 2 | `docs/specs/gnosis-gr-inbound-review.md:306-308` — *"Reconcile order (strict): … **U4 after SHELL-2**"* | **SUPERSEDE the `U4 after SHELL-2` edge, in place, dated** | The order's own rationale is the shell-first value claim, not an engine dependency. U0→U1→U2/U3→**U4**→U5 is the new order; U4 no longer queues behind a unit this repo cannot see, test, or authorize. |
| 3 | `gnosis-gr-inbound-review.md:314-321` — *"U4 delivers no value until SHELL-2 exists"* + `:342`'s *"U4 waits on SHELL-2's bounded consumer cache so the cursor has a real consumer"* | **SUPERSEDE the *precondition* reading; KEEP the *value* claim, re-stated as a consumer obligation** | "The engine credits no consumer-side value" is the correct half and stands. What is superseded is that the missing consumer **holds the engine's work**: U4 is the engine half of a two-repo fix, and its engine-half value (the cursor contract, the bounded paged reads, the register row, the wire encoding) is independently landable and independently testable. |
| 4 | `docs/specs/gnosis-grq-inbound-review.md:203` (route rows/page shapes) + `:271` (Q3 = "U5 only", *"U4 only after SHELL-2"*, and §13 Q1's *"U4 additionally needs SHELL-2 (… a consumer fact **(C)**)"*) | **AMEND `:203` (surface now authorable); SUPERSEDE `:271`'s U4 half in place, dated** | `:203`'s "no paginated route rows / page shapes exist" is a **measured absence**, not a rule — it becomes a U4 obligation. `:271` is a **recommendation** that the user has now overruled for U4; the sentence *"(C) a consumer fact"* in it is the very evidence for the inversion and is preserved as the record. |
| 4b | the **other seven `SHELL-2`-as-precondition sites** in `gnosis-gr-inbound-review.md` — `:16` (the set summary: U4 *"additionally needs **SHELL-2**"*), `:97` (GR-4's trigger = *"U1's cursor contract + `SHELL-2`'s bounded consumer cache"*), `:209`/`:210` (the per-unit prerequisite column), `:283` (U4's "Blocking dep" cell: *"U1; and `SHELL-2` for real value"*), `:309`/`:457`/`:601` (executed-state and follow-on notes reading *"the order's next step is U4, after SHELL-2"*) | **SUPERSEDE the dependency reading at every site, in place, dated; KEEP the value reading** | A single-clause reversal would leave six live cells still asserting the precondition — the exact class of live-vs-live drift the D-D1 closure rounds spent three rounds repairing (`durable-store-spec.md:2394`, `:2398`). Each site keeps its "for real value"/"a real consumer" wording as the record. |
| 5 | `docs/decisions.md:103` `WRITER-ACTOR-JOURNAL` | **LEAVE IN FORCE (re-cited only)** | The feed needs no actor: `get_changes`/`cursor` read the existing `MutationJournal`/`epoch` accessors (`decisions.md:103`'s "Applied" clause). If U4's implementation reaches for a broadcast/writer actor, that is a **re-open of this row and of GR-3's parked trigger** (`pending.md:98`) and must be asked for, not absorbed. |
| 6 | `docs/decisions.md:119` `GNOSIS-RBAC-EDIT-ENFORCEMENT` | **LEAVE IN FORCE** | "Engine design authority" is not authority **over the access boundary**. The async surface adds no `caller` semantics; the accepted loopback-only residual is unchanged (`:119`, `gnosis-gr-inbound-review.md:327`). |
| 7 | `docs/decisions.md:121` `GNOSIS-CHANGE-CURSOR` | **LEAVE IN FORCE (already superseded as to persistence)** | The inversion must not be read as reopening the cursor's documented scope (cache invalidation/resync/de-dup only; never optimistic concurrency or state reconstruction). Re-cite to make that explicit. |

---

## OBLIGATIONS

### Engine-side — **must land in U4** (each is lib- or wire-observable from inside this repo)

| # | obligation | one-line justification |
| --- | --- | --- |
| E1 | cursor accessor + `GET /changes` route + `decode_change_event` round-trip | `p2:1540-1541`, `engine-wire-contract.md:727-728` — wire-encodable and testable in-repo |
| E2 | journal `kind` + affected-ids extension (`JournalEntry`) | `p2:1589-1594`; U4's own scope, `p2:4963-4966` |
| E3 | paginated wiki-scoped node/edge read routes with the pinned page shape (`items`/`total`/`page`/`page_size`, cap 100, `page >= 1`, over-cap = fail-state) | `p2:1687-1696`; "shipping U4 without caps is a defect, not a residual" (`gnosis-gr-inbound-review.md:333`) |
| E4 | **per-page coherence watermark** (the snapshot/`epoch` the page was composed over) — pinned as the honest substitute for the refused point-in-time read | critique (i); `decisions.md:101`/`:102` foreclose the global lock and the rev-stamped snapshot; `engine-wire-contract.md:697-699` already requires a resume position to be *defined* |
| E5 | the **engine-derivable discriminator** for §4.6 case (ii) vs (iii): `cursor <= floor` ⇒ resync-required, uninterpretable/foreign ⇒ first page | `engine-wire-contract.md:700-705`, `:815-821`; `durable-store-spec.md:1315` (`retention_floor()`) |
| E6 | the **exact wire rendering** of the resync-required outcome (status/frame, its placement relative to the cursor-first frame) + the round-trip | `engine-wire-contract.md:700` ("U4 owns the WIRE ENCODING ONLY"); `durable-store-spec.md:1281` ("its spec owes the refusal's exact wire rendering") |
| E7 | the `GET /changes` safety bounds stated as **in force**: no READY gate *with its justification*, frames may be lost, no replay log, no `?since=` backfill | `p2:1549-1554`, `:1662-1666`, `engine-wire-contract.md:807`; critique (vi) — these exist, they must be re-stated as binding on a named consumer |
| E8 | `route_bijection()` + the live `router()` + `P-IM-3`'s conformance/property rows extended **in the same unit**, and the **NINE** count sites re-derived (**five** of them carry the CRUD-path assert; **U4 REMAND ROUND 3, 2026-09-22, FINDING 1** — the superseded in-force figures *"the six count sites"* (pre-remand) and *"the seven"* (round 1) are kept as dated records in the IMPACT MAP above) | `p2:821-825`, `:4480-4485`; `gnosis-grq-inbound-review.md:263` |
| E9 | U4's **typed §5.x register** (≤ 8 rows, invariants only, each TRUE of the green implementation) | `decisions.md:110` `PBT-GATE-MANDATORY`; `p2:4589-4590` — the row is owed **and id-less** |
| E10 | U4's **live battery row** (§3.6) with its park reason, `R-L4`'s contract-only precedent | `p2-gnosis-server-live-pending-battery.md:169`, `:193-197` |
| E11 | no new §11 row and no new `StoreError` variant | `gnosis-gr-inbound-review.md:300`; the map is 22 and the refusal is a transport/route outcome, not a `StoreError` |

### Consumer-side — **upstream request rows** (`docs/HANDOFF.md`; this repo writes the ask, never the artifact)

| # | obligation | one-line justification |
| --- | --- | --- |
| C1 | the **bounded local cache behind the six `RagStore`-shaped members** + the cursor-resync consumer (the re-shaped `SHELL-2`, now an adaptation to the async surface) | `gnosis-gr-inbound-review.md:286`; the inversion moves it from "blocking dep" to "obligation" |
| C2 | resync-on-jump: on reconnect, or a cursor-first frame ahead of the last seen, or a jump > 1 ⇒ re-read the affected state, then resume de-dup | `p2:1662-1666` — a rule the engine states and the consumer must implement |
| C3 | REPEAT tolerance: a cursor **not greater** than the last seen after a recovery is *"resync from here"*, never an error, never a gap | `engine-wire-contract.md:744-747` |
| C4 | the O-8 / `SINGLE-WRITER-STORE` amendment — **unchanged by this ruling** | `durable-store-spec.md:2220-2224`; the engine cannot record it |
| C5 | never treat a cursor as an authority/projection key; per-document `revision` stays the concurrency token | `decisions.md:121`, `gnosis-gr-inbound-review.md:330`, `:335` |
| C6 | the shell's engine client must tolerate `cursor`/`change` frames that F2's `decode_event` rejects as `UnknownType` (`src/wire/decode.rs:114`) | `p2:1563-1566`, `engine-wire-contract.md:724-726` — an adaptation the consumer must make, not an engine bug |

### Explicitly refused (a refusal recorded here, so it cannot be re-filed as an oversight)

| # | refused | one-line justification |
| --- | --- | --- |
| R1 | engine-side RBAC enforcement on the async surface | `decisions.md:119` — authority stays at the shell |
| R2 | a retained replay log, `?since=<cursor>` backfill, or a server-wide READY gate on `GET /changes` | `p2:1549-1554`, `:1662-1666`, `engine-wire-contract.md:807` — the cursor-first frame is authoritative for a cold start; a gate would make a cold-start cursor unlearnable |
| R3 | a consumer-visible store-wide revision, a point-in-time read, or `stale_revision` | `decisions.md:121`, `:101`; `p2:1543-1548`; the GR-4 row's own refusal (`gnosis-gr-inbound-review.md:97`) and `docs/pending.md:99` — that parked row's two-conjunct re-open trigger **stands unchanged** (the inversion discharges the `SHELL-2` conjunct it never had, not the "possible point-in-time store-wide read" conjunct) |
| R4 | a **retention-window knob** as a bin configuration form (and any new env var) | `decisions.md:94` (the read set is closed at four and asserted by `P-TP-6`); `pending.md:108`. The bound stays **format-internal** with a **test-only override at the store seam** — exactly the shape the battery already requires (`p2-gnosis-server-live-pending-battery.md:204`: *"never an ambient env var"*; `durable-store-spec.md:1475`) |
| R5 | the engine authoring or testing a **consumer** obligation (a shell-side cache contract, a shell-side resync implementation, consumer-tree decisions) | `engine-wire-contract.md:1942`, `:1968` — cross-repo and unverifiable from this role |
| R6 | U4's route growth as a **silent** extension of the live `router()` beyond what the table pins, or a new `StoreError`/§11 row for the refusal | `p2:821-825`, E8/E11 |

**Register question, answered.** U4 is **code-bearing in both halves** (E1–E11 are lib/wire-observable), so
`PBT-GATE-MANDATORY` is engaged and the **register row is owed** (`p2:4589-4590`, `decisions.md:110`). No
zero-row exemption is available for the engine half; the exemption applies **only** to C1–C6, whose artifact
is in the consumer repo and which are homed as upstream asks in `docs/HANDOFF.md` — a justified exception in
the sense `PBT-GATE-MANDATORY` requires (documented, with a named owner and a trigger), not a waiver.

---

## RESIDUALS

| # | residual | trigger | home | priced? |
| --- | --- | --- | --- | --- |
| 1 | **U4 lands with no consumer able to call it** (the precedent's own warning, `gnosis-gr-inbound-review.md:317-318`) — now a **priced, time-boxed** risk, not a scheduling block | the consumer lands its bounded cache + cursor-resync consumer; if U4 is still consumer-less at that point, the engine's cursor contract is unexercised outside the battery | **`docs/pending.md`** — new row (with a pointer from the new ACTIVE decision row); **not** `docs/defects.md` (nothing is broken; it is a delivery-order risk) | yes — one row, and one live battery row that stays PARKED until `R-L*`'s durable/consumer preconditions allow |
| 2 | **the torn page walk** — a page walk has no point-in-time guarantee, so a consumer that re-reads pages across a concurrent commit may compose a mixed view | a consumer reports a silently mixed read; **then** the engine must revisit E4's watermark (a per-page watermark is honest but weak) | **`docs/pending.md`** (new row) **and** the residual register `gnosis-gr-inbound-review.md:323-336` (a row beside "Unbounded payloads on the new list routes", `:333`) — the register is where the accepted class already lives | yes — one pending row; the water-mark clause is E4's price (no new engine surface) |
| 3 | **reconnect amplification** — `page_size` 100 + a missed frame ⇒ re-read cost `ceil(N/100)` requests per missed interval, per consumer | a consumer reports read load or latency from resync; a larger cap is then a **page-size** decision, not a retention one | **`docs/pending.md`** (new row; cross-referenced from `p2` §5.7's amendment) | yes — one row; the cap is already pinned (`p2:1687`) so this is a measurement risk |
| 4 | the retention floor becomes **contract-visible** (a refusal boundary a consumer can observe) while the **number** stays the format's | the D-D1 format pass pins the number; if the pin is deferred, `R-L7` stays "asserts the refusal, not a specific window size" (`durable-store-spec.md:1475`) | **no new row** — recorded in the new ACTIVE decision row and in PC-7's refusal | accepted as-is |
| 5 | **doc-layer citation drift** (the count-site census, `p2:4483`) | **now** — it would otherwise mis-derive U4's red set | **`docs/defects.md`** — new row of the `RBAC-DOC-DRIFT` class (`defects.md:82`) | yes — one row |

---

## PRECONDITIONS

**None of these may be satisfied by prose that does not cite the tree; PC-1…PC-8 are one pass and gate any
red set.**

| # | precondition | discharge |
| --- | --- | --- |
| **PC-1** | the **new ACTIVE `docs/decisions.md` row** recording: engine async surface authoritative; `SHELL-2` = consumer obligation; U4's precondition = its spec gate, **not** `SHELL-2`; the O-8 gate **unchanged**; no RBAC/authority-boundary change; the writer-actor not purchased | this record as source; `decisions.md:92-96` |
| **PC-2** | the **eight supersession/keep rulings of §SUPERSESSIONS** landed in place with dated notes, each naming this record — including the **seven further `SHELL-2`-as-precondition sites** in `gnosis-gr-inbound-review.md` (row 4b), so **no live cell is left asserting the old precondition** | `durable-store-spec.md:1285-1287`; `gnosis-gr-inbound-review.md:16`, `:97`, `:209-210`, `:283`, `:306-308`, `:314-321`, `:342`, `:457`, `:601`; `gnosis-grq-inbound-review.md:203`, `:271` |
| **PC-3** | **the assertion census re-anchored from the tree** (**NINE** count sites + the equality guard, **FIVE** of the sites carrying the CRUD-path assert; `p2:4483` corrected) and the red set derived only from re-anchored anchors | measurements in IMPACT MAP; `tests/gnosis_server_conformance.rs:305-307`, `:346-347`; `tests/props_gnosis_server.rs:868-876`; `tests/blind_p2_gnosis_server_greens.rs:273-280`; `tests/blind_u5_boot_vector_index_greens.rs:1993-2000`; `tests/crud_wire_conformance.rs:394-395`; `tests/blind_p1a_crud_wire_greens.rs:538-543`; **`tests/props_crud_wire.rs:841` (the seventh OF NINE — ADDED by U4 REMAND ROUND 1, 2026-09-22, MUST-FIX 2)**; **`tests/blind_p2_gnosis_server_greens.rs:310` and `tests/blind_u5_boot_vector_index_greens.rs:2021` (the eighth and ninth — ADDED by U4 REMAND ROUND 3, 2026-09-22, FINDING 1; both `== 11` CRUD-path guards, both re-cited unchanged)** — the pre-remand cell read *"six count sites"* and round 1's *"seventh"* label are kept in the IMPACT MAP above as their dated records |
| **PC-4** | the **U4 unit contract exists** (new top-level spec, or `p2` in place) and pins E4/E5/E6: a per-page coherence watermark, the case (ii)/(iii) discriminator, and the exact resync-required rendering | `p2:1679-1740`; `engine-wire-contract.md:700-705` |
| **PC-5** | U4's authorization text says **in terms** that it does **not** authorize the D-D1 code, the GRQ-3 rider, the O-8-gated work, or any consumer-side change | `durable-store-spec.md:2220-2224`; `next-steps.md:47-48` |
| **PC-6** | U4's **typed register rows authored** (§5.x, ≤ 8, invariants only) **plus** the §11 table row's `Property-id`, with the consumer half's **justified zero-row exemption** written down | `decisions.md:110`; `p2:4589-4590` |
| **PC-7** | the **retention-window knob refused** as a bin read form: format-internal bound + test-supplied override at the store seam only; the closed-set arithmetic (`pending.md:108`) left at four/five pending forms | `decisions.md:94`; `p2-gnosis-server-live-pending-battery.md:204`; `durable-store-spec.md:1475` |
| **PC-8** | U4's **live battery row** landed with its park reason, and the §3.6 scope sentence re-counted | `p2-gnosis-server-live-pending-battery.md:193-197`, `:169` |

## OUT OF SCOPE

This ruling **does not** authorize, and no later reader may infer from it:

- **The consumer repo's internals.** The bounded cache, the cursor-resync loop, the `RagStore`-shaped
  wrapper's adaptation, and the shell's engine client are **upstream asks** (`docs/HANDOFF.md`) — the engine
  cannot author, test, or adjudicate them (`engine-wire-contract.md:1942`, `:1968`), and C1–C6 must never
  become engine test rows.
- **The durable-store code while O-8 is unrecorded.** `durable-store-spec.md:2220-2224`, `:1281`; the D-D1
  live rows `R-L5`/`R-L6`/`R-L7` stay PARKED with that reason (`p2-…-battery.md:176-177`, `:190-191`).
- **U4's live evidence.** U4's own live row is contract-only/PARKED until its code and spec gate land; "the
  cursor is restart-stable" must not be read as "U4 landed" (`durable-store-spec.md:1290-1292`).
- **The retention number.** The contract is pinned; the numeric bound is the format's (`durable-store-spec.md:2313`,
  `:1475`) — and it is **not** a bin read form (PC-7).
- **U6 and the golden-moving unit.** `U5-ADV-3`'s unit is now *schedulable* but stays unauthorized
  (`pending.md:106`; `defects.md:85`); U6's scope clause keeps its rule, only its status word moves
  (`p2:4012-4014`).
- **RBAC, the loopback-only trust model, the P1a frozen bodies, the §11 closed map (22 rows), the F2 wire
  foundation's validator gaps (`P-3`), the transport gaps (`P-1`, `P-2`, `P-5`), and any route growth beyond
  U4.** Each keeps its own unit and its own spec gate.
- **Consumer-side trigger texts and the §6(c) marker.** `gnosis-grq-inbound-review.md:273` stands; this pass
  writes no marker into the consumer's tracker.

## SEQUENCE

**Authorable now (one docs pass, supervisor):** PC-1 → PC-2 → PC-3 → PC-4 → PC-5 → PC-6 → PC-7 → PC-8, with
PC-2/PC-3/PC-4 landed **before** any red set is derived (they move text a TestWriter reads). The four
tracker-truth edits (PC-1) and the HANDOFF upstream row should land in the same pass, so no reader holds the
old inversion.

**Then, and only then:** U4's spec gate opens; the TestWriter derives the red set from the U4 contract alone;
the Implementer lands E1–E11; the **NINE** count sites and the equality guard are edited **in that same
unit** — the superseded figures *"the seven count sites"* (U4 REMAND ROUND 1, 2026-09-22, MUST-FIX 2) and,
before it, *"the six count sites"* are kept as the dated records (**U4 REMAND ROUND 3, 2026-09-22,
FINDING 1**: **five** of the nine carry the CRUD-path assert, over sites 5–9 and the guard)
(`p2:4482-4485`), and `tests/blind_u5_boot_vector_index_greens.rs:1993-2000` **and `:2021`** are re-scoped
under the blind-set convention rather than by the Implementer. U4's live row runs after the greens;
`R-L5`/`R-L6`/`R-L7` stay parked.

**Waiting items and their unblocking triggers:**

| waiting item | trigger |
| --- | --- |
| the consumer's bounded cache + cursor-resync consumer (C1–C6) | the upstream request row in `docs/HANDOFF.md` (PC-1's pass); it is the consumer's to schedule, and it no longer gates U4 |
| D-D1's code, the GRQ-3 rider, `R-L5`/`R-L6`/`R-L7` | the consumer's **O-8/`SINGLE-WRITER-STORE` amendment recorded consumer-side** (`durable-store-spec.md:2220-2224`) — unchanged by this ruling |
| the retention **number** (`V-12`, `R-L7`'s window size) | the D-D1 format pass pinning the bound (`durable-store-spec.md:2313`, `:1475`) |
| the `U5-ADV-3` golden-moving unit | its own authorization (`pending.md:106`, `defects.md:85`) — its old "after `SHELL-2`" trigger is discharged, not its spec gate |
| residual 2's engine revisit (per-page watermark weakness) | a consumer reporting a silently mixed page walk |
| residual 3's cap revisit | a consumer reporting resync read-load |

**Gate record line:** stage 4 = **PROCEED-WITH-AMENDMENTS**, eight binding preconditions, eight
supersession/keep rulings (covering **thirteen** live precondition cells across three spec files), eleven
engine obligations, six consumer obligations, six refusals, five residual rows (three to `docs/pending.md`,
one to the residual register, one to `docs/defects.md`). **Nothing is authorized to code by this record.**

---

## RESIDUAL-RISK AMENDMENTS

The four residual-risk amendments this ruling **accepts and prices** (they are amendments to the *risk
register*, not new engine surface). Each is homed; none is silent.

| # | residual | what is accepted (priced) | home |
| --- | --- | --- | --- |
| RR-1 | **The no-consumer risk.** U4 lands with **no real caller**: a brand-new paged-read + change-feed surface that no consumer exercises at landing (`gnosis-gr-inbound-review.md:317-318`, `gnosis-grq-inbound-review.md:271`). A wrong pin then costs a **later P1a-class wire-version decision** plus a re-derivation of the register/goldens/count assertions. | accepted as a **priced, time-boxed delivery-order risk** (one `docs/pending.md` row + one PARKED live battery row) — **not** a reason to hold U4, and **not** a defect (nothing is broken). The engine half (cursor contract, bounded paged reads, register row, wire encoding) is independently landable and independently testable. | `docs/pending.md` (new row 1 in PARKED WITH TRIGGERS below); RESIDUALS 1 |
| RR-2 | **The torn page walk.** A page walk has **no point-in-time guarantee**: there is no global lock (`decisions.md:101`) and a point-in-time read is refused (`p2:1543-1548`), so a consumer that re-reads pages across a concurrent commit may compose a **mixed view**. | accepted with the honest substitute: the **per-page coherence watermark** (the snapshot/`epoch` the page was composed over, E4) is pinned **instead of** a point-in-time read. A per-page watermark is honest but **weak** — the engine revisit is triggered by a consumer reporting a silently mixed read (`p2:1692-1694`). | `docs/pending.md` (new row 2); the residual register beside "Unbounded payloads on the new list routes" (`gnosis-gr-inbound-review.md:333`); E4 |
| RR-3 | **The reconnect amplification.** `page_size` cap 100 + a missed change frame ⇒ a resync re-read costs **`ceil(N/100)`** requests per missed interval, **per consumer** — i.e. the read load scales with corpus size × missed intervals. | accepted as a **measurement** risk, not a design defect: the cap is already pinned (`p2:1687`), so the revisit is a **page-size** decision (or a delta/backfill surface, which is **refused** — R2) and **never** a retention decision. Trigger = a consumer reporting read load or latency from resync. | `docs/pending.md` (new row 3; cross-referenced from `p2` §5.7's amendment); RESIDUALS 3; R2 |
| RR-4 | **The retention-number note.** The retention floor becomes **contract-visible** (a refusal boundary `cursor <= floor` a consumer can observe) while the **number** stays **format-internal** — the contract is pinned, the bound is not, and the refusal is **not** a bin read form (R4/PC-7). | accepted **as-is**: no new row. If the D-D1 format pass defers the number, `R-L7` stays "asserts the refusal, not a specific window size" (`durable-store-spec.md:1475`), and a reader must not read the contract-visible floor as a configurable window. | the new ACTIVE `docs/decisions.md` row + PC-7's refusal; RESIDUALS 4 |

## PARKED WITH TRIGGERS

Every item the ruling **does not** move is parked with a measured trigger. **Row 1 is the only row whose
trigger text changed** (the inversion re-shapes it from a precondition into an obligation); rows 2–4 are
**unchanged** and are listed so no reader takes the inversion as a discharge of them.

| # | parked item | trigger | status after this ruling |
| --- | --- | --- | --- |
| 1 | **The consumer cache / cursor-resync consumer (`C1`–`C6`; the re-shaped `SHELL-2`)** | **the upstream request row in `docs/HANDOFF.md`** (PC-1's pass) — the consumer's own scheduling; **it no longer gates U4** | **RE-SHAPED**: a blocking precondition → a consumer obligation owed upstream. Not discharged, not engine-testable. |
| 2 | **D-D1's code + the GRQ-3 rider + the battery rows `R-L5`/`R-L6`/`R-L7`** | **the consumer's O-8 / `SINGLE-WRITER-STORE` amendment recorded consumer-side** (`durable-store-spec.md:2220-2224`; `:1281` does not exist in `src/` yet) | **UNCHANGED** — the inversion does not discharge the O-8 gate, does not move durable-store code, and does not authorize `GNOSIS_SERVER_STORE_PATH`. |
| 3 | **The retention number** (`V-12`; `R-L7`'s window size) | **the D-D1 format pass pinning the bound** (`durable-store-spec.md:2313`, `:1475`) | **UNCHANGED** — and the knob form is **REFUSED** (R4/PC-7): format-internal bound + a test-supplied override at the store seam only. |
| 4 | **The `U5-ADV-3` golden-moving unit** (a truthful `last_error` for the failed-build `Degraded` state) | **its own authorization** (`docs/pending.md:106`, `docs/defects.md:85`) — its old "after `SHELL-2`" trigger is **discharged, not its spec gate** | **SCHEDULABLE, STILL UNAUTHORIZED**: it is now schedulable with U4's golden-adjacent work (`pending.md:106`) but remains unabsorbed and unauthorized; the `U5-ADV-3` defect row stays OPEN. |

Cross-reference: **SEQUENCE**'s "waiting items and their unblocking triggers" table above carries the same five
triggers in the change-set's own words; this section is the archival home and the two must agree.
