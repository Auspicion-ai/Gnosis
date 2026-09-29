# `SSE-RESPONSE-SURFACE` — the `/rag/stream` SSE media-type drift closure — behavior contract (typed §5.x register + the five-member / six-cell discharge set)

- **Unit:** **`SSE-RESPONSE-SURFACE`** — a **two-arm, one-handler implementation-vs-pin drift closure** on
  `GET /rag/stream`: the route's **success** arm (`src/bin/gnosis_server.rs:485-490` at spec-gate time — `[PL-COORD]`: on the landed tree the arm is `:492-502` (the pinned builder chain, header `:498`) and it is **no longer a bare tuple**, a bare
  `(StatusCode::OK, body)` with **no** media type) and its **pre-stream `StoreError`** arm (`:491-499` at spec-gate time — `[PL-COORD]`: landed `:503-507`, rendered through the helper `:114-124`, a `String`
  body ⇒ axum's `text/plain; charset=utf-8`) are brought into agreement with the **already-pinned** media type
  `Content-Type: text/event-stream` (exactly, no `charset`) that `docs/specs/p2-gnosis-server.md` **§5.4's F-2
  bullet** (`:1486-1490` on the landed tree — `[PL-COORD]`, the pre-landing spelling was `:1463-1468`), `docs/specs/engine-wire-contract.md` **§4.4's F-2 clause** (`:411-415`; `[PL-COORD]`, was `:399-403`) and `p2`'s
  **§10 route table** (`:4598`; `[PL-COORD]`, was `:4519`) pin for **every** SSE response. **Two defects close** (`P-5`,
  `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE`); the third `/rag/stream` row (`P-2`) is **refuted** and lands as a
  **docs-only rider** (§9). **No contract amendment is owed** — the pin is in force; only the code drifted.
- **Authority (gate 1 — CLOSED, `APPROVE-WITH-CONDITIONS`; each read for this pass):**
  `archive/reviews/2026-09-27-sse-response-surface-gate1-stage1.md` (validity ∥ critique, both
  `PASS-WITH-AMENDMENTS`; the `P-2` refutation; the amended two-row scope);
  `archive/reviews/2026-09-27-sse-response-surface-gate1-stage3-architecture.md`
  (`APPROVE-WITH-CONDITIONS`; the CONFIRMED pinned authority; the fix's home = the bin, with the lib and a
  router-level mapping layer **REFUSED**; alternatives 1 vs 2; the layer statement; the zero-external-row adoption
  flag); `archive/reviews/2026-09-27-sse-response-surface-gate1-stage4-change-analysis.md`
  (**the GATE-1 VERDICT RECORD**: §1–§11 the change analysis — the 15-cell MOVED set, the red-set shape, the
  obligation adjudication, the register/PBT obligations, the SEMANTICS block, the feasibility case — and **§12 the
  supervisor's close block** with the content-hash snapshot and the **fifth MOVED cell**,
  `docs/specs/engine-transport-auth-live-report.md:316`). **The stage-4 record is the authority for this file's
  obligation list**; where this file's reading differs from a figure in that record, the difference is stated
  in place and the printed enumeration governs (§6.2, §13).
  ***(ROUND-2 REMAND, 2026-09-27 — this pass's brief: `archive/reviews/2026-09-27-sse-response-surface-spec-gate-round1.md`
  (24 findings, verbatim, both legs); every one is dispositioned in §16 and cleared in place.***)***
  ***(ROUND-3 REMAND, 2026-09-27 — this pass's brief: `archive/reviews/2026-09-27-sse-response-surface-spec-gate-round2.md`
  (27 findings: 4 MUST-FIX, 10 SHOULD-FIX, 13 NOTE, verbatim, both legs); every one is dispositioned in §17 and cleared
  in place. The two blockers both legs reached independently are settled by ENUMERATION and by PRINTING, not by another
  rule gloss: `P-TP-11` limb 2's evaluator is now an explicit `file:line` window list with a per-site predicate (§5.1),
  and the success cell's equality now prints its request shape and its expected `RagResult` payload (§4.4 term 2).***)***
  ***(ROUND-4 REMAND, 2026-09-27 — this pass's brief: `archive/reviews/2026-09-27-sse-response-surface-spec-gate-round3.md`
  (14 findings: 3 MUST-FIX, 6 SHOULD-FIX, 5 NOTE, verbatim, both legs); every one is dispositioned in §18 and cleared
  in place. Round 3 reached ONE residual class from both legs independently — the register's `P-TP-11` limb-2 evaluator
  and the mode-400 pin were expressed in **printed pre-fix `file:line` coordinates and a whole-window text predicate**,
  i.e. in a form that cannot survive the very fix this file pins. Round 4 replaces that form: limb 2's evaluator is now
  **SYMBOL-ANCHORED** (each site is located by its fn item plus its arm, and the predicate **BINDS** the literal or the
  `sse_`-helper call to the expression that builds that arm's response — §5.1 limb 2), the mode-400 renderer's own media
  type is pinned by a **WIRE-OBSERVABLE** cell (`GET /rag/stream?query=hello&mode=bogus` ⇒ `400` + exactly one
  `content-type: text/event-stream` + a `validation_error` `error` frame — §7.4, §4.2 F-4m, §14 item 2), and the printed
  S-1 payload now carries the **landed** `"blocked_by":null` term (§4.4 term 2).***)***
  ***(ROUND-5 REMAND, 2026-09-27 — this pass's brief: `archive/reviews/2026-09-27-sse-response-surface-spec-gate-round4.md`
  (14 findings: 4 MUST-FIX, 6 SHOULD-FIX, 5 NOTE, verbatim, both legs); every one is dispositioned in **§18** (this
  file's round-**3** disposition section, which carries the round-4 corrections in place) and cleared
  in place. Round 4 reached ONE blocker from both legs independently — `P-TP-11` limb 2's expression `E` was still
  defined as *"the maximal expression whose last token is `.into_response()`"*, which is INDETERMINATE at exactly the
  two sites the pinned fix turns GREEN (the fixed success arm follows the `:953-957` precedent, whose only
  `.into_response()` sits INSIDE the fallback closure; the fixed `Err(e)` arm is the helper call
  `sse_frame_response(status, frame)`, which cannot be `.into_response()`-terminated at all). `E` is now defined as
  **the arm's response-producing expression — the tail expression of the arm's body** — with `.into_response()` a
  **disambiguator among candidates when present, never a requirement**, and §4.1 now PINS the success arm's builder
  chain including its terminal `.into_response()`. The same pass makes limb 2's helper-binding alternative conditional
  on the HELPER'S OWN region binding the literal (so a head-less `sse_`-named helper satisfies nothing by
  construction), states the `F-4m` cell's **spawn-independence** and its true status (**a preserved-GREEN regression
  guard — its header is GREEN today at `:128` — not a red cell**), turns §5.4 item 8's loose history note into the
  count claim `P-SM-13 9 ≤ 20` naming both round-3 moves, relabels §13's cross-reference block as the **CITATION** set
  with the three `tests/` files it cites added, renumbers §18's rows 1:1 onto the round-3 record's own ids (14 rows,
  no contradictions), and CLOSES §12 item 12's `docs/next-steps.md:1134` item (the supervisor confirmed it IS this
  unit's `## OPEN` row, heading at `:1130` — the citation is not stale). ***(ROUND-6 REMAND, 2026-09-27 — the
  disposition section named above is §18, which is **the round-3 findings' disposition**: it is where this file's
  round-4 corrections live, and the round-4 record is now named in §13's CITATION set. A later reader must not take
  *"dispositioned in §18"* as pointing at §16 (round 1) or §17 (round 2).***)***
- **Content-hash snapshot of the gate-1 inputs (stage 4 §12, method `sha256sum` from the repo root):**
  stage 1 `d8e1e341f742c1f59ff9bb2c48a1539b6d016cd73140dab1198d69b60e8f72a3`;
  stage 3 `45ca69b7e59ecaee98ac607d30d9740be3f414e26eb4883394cbc95d2a78c5d9`;
  stage 4 as returned by the change-analysis role `e677d373e97b4eac505957f19db2a7782732b615918c386129b7d508840722de`,
  as landed after the supervisor's close block `75f36ce6ae1d2d9f2acbe1e7599d1e9e5b62fecd2663ac7ab260a7a16a4c9870`
  (that cell is the file's own digest; §6/§12 of the stage-4 record carries the housekeeping note).
- **Date:** 2026-09-27. **Role:** SpecWriter (`role_spec_writer`).
- **Status: THE SPEC PHASE IS AUTHORIZED, AND — unlike the usual unit boundary — the unit's CODE IS ALSO
  AUTHORIZED by the user's go-ahead, which was given after gate 1 closed (the gate-1 records' "NOT AUTHORIZED"
  clauses are the dated records of the state before that go-ahead).** What remains before the red set is derived:
  **this file's reviewer loop must return EMPTY** (AGENTS.md's spec gate). From that point the pipeline runs
  autonomously per the standing instruction (`AGENTS.md` §Autonomy after the spec gate: TDD red → green →
  adversarial → blind-greens → live-scenario → proofreader → doc-review → trio → DONE row → PBT gate).
  **This file writes exactly one artifact — itself.** It edits no `src/`, no `tests/`, no `Cargo.toml`, no other
  spec, and no tracker; the edits it *obliges* are named in §6 and are the landing pass's, not this pass's.
- **Layer (RCA-12), stated at the head and again in §11: BOTH layers are in play and split.** The **pure/envelope**
  layer is **untouched** (no `src/wire/` pure fn, no code-domain change, no `request_decode_status`-shaped
  mapping); the fix and its falsification live at the **assembled / renderer / `[[bin]]`** layer, reached through a
  **spawned-bin HTTP battery**. This repo is a **headless backend with no MCP surface and no GUI surface**
  (`AGENTS.md` D4), so **no green in this unit may ever be reported as "the app works"** and **no live row may
  claim a UI observation**.
- **Live-gate trigger: NOT TRIGGERED (§11.3).** `docs/specs/user-flow-audit.md` — and any §7.1 in it — **does not
  exist in this tree** (`docs/specs/engine-transport-auth-live-report.md:407-408` records the measurement; the
  stage-4 record re-verified it by glob + grep). More fundamentally this unit **has no UI at all**: its observable
  is one HTTP response header of a spawned bin.
- **Remand state: **round 8** — the round-6/round-7/round-8 corrections live in place (round 6's token-level literal rule and terminating helper rule: §5.1 limb 2 item 3 + §14 item 5; round 6's CITATION set: §13; round 7's instrument-disambiguation clause: §5.1 limb 2 item 2; round 8's FINAL REMAND of §6.2's `docs/HANDOFF.md:355-357` pointer) — ***(PROOFREADER GATE, 2026-09-27: the *"round 5"* spelling this bullet carried was stale in force, because the file carries those three later rounds' corrections each marked in place; it is KEPT as the dated record.***)*** the round-4 findings record is dispositioned in full in §18 (14 rows, mapped 1:1 onto the
  record's own ids), the round-3 record in §18's predecessor text (14 rows, the same section renumbered, its round-2
  carry-overs removed), the round-2 record in §17 (27 rows) and the round-1 record in §16 (24 rows).** **Every clause a
  round finding quoted is KEPT and marked where the finding overrode it (`ROUND-N TEXT, SUPERSEDED IN PLACE`), never
  silently replaced.** ***(ROUND-5 REMAND, 2026-09-27 — this bullet gains the round-5 state and the §18 renumbering
  note; its round-4 text below is kept as the dated record.***)*** ***(ROUND-4 REMAND, 2026-09-27.***)*** ***(ROUND-3
  TEXT, SUPERSEDED IN PLACE: this bullet read *"round 3 — the round-2 findings record is dispositioned in full in §17
  (27 rows)."* — that statement is still true of round 2 and is kept as the dated record; §17 is unmoved by round 4
  except for the two corrections round-3 finding 8 forced (its lead paragraph's counts and its `N-7`…`N-12` leg
  labels).***)*** ***(ROUND-2 TEXT, SUPERSEDED IN PLACE: this bullet read *"round 2 — the round-1
  findings record is dispositioned in full in §16 (24 rows), and every clause a round-1 finding quoted is KEPT and
  marked where the finding overrode it (`ROUND-1 TEXT, SUPERSEDED IN PLACE`), never silently replaced."*** — that
  statement is still true of round 1 and is kept as the dated record; §16 is unmoved by this round.*)*** ***(ROUND-1
  TEXT, SUPERSEDED IN PLACE: this bullet read *"round 1 pending — this is the first pass over this file."***)***
- **PROOFREADER PASS (gate 7, 2026-09-27) — THE UNIT'S CODE IS LANDED, AND EVERY
  `src/bin/gnosis_server.rs` COORDINATE THIS FILE PRINTS IS A SPEC-GATE-TIME COORDINATE.** The fix landed at gates 3–5
  (its blind-greens report is `docs/specs/sse-response-surface-greens.md`), and gate 6 ran in flight
  (`docs/specs/sse-response-surface-live-report.md` — 18 PASS / 0 FAIL / 0 PARKED). The landing pass inserted §4.6's
  helper above `rag_stream_handler` and re-shaped the success arm, so every bin citation below is displaced.
  **Measured this pass** (instruments: `grep -n` over the file's bytes plus full reads of each region; the bin is
  **1296** lines on the landed tree, **1288** at spec-gate time): helper `sse_frame_response` **NEW** at `:114-124`
  (doc comment `:114-116`, fn item `:117-124`; its tuple `:118-123`, the literal `:120`); the re-shaped renderer
  `sse_decode_error_response` `:126-141` (doc comment `:126-130`, fn item `:131-141`; `Transport` arm `:133`,
  `server_status` read `:135`, `encode_event(` `:136`, `debug_assert_eq!` `:137`, helper call `:138`);
  `rag_stream_handler` `:472-509` (signature `:472-475`; the decode's outer gate `:483-490`; `store.rag_stream` `:491`;
  the **success arm `:492-502`** — builder chain `:496-501`, header `:498`, closure `:493-495`, `encode_event(` `:494`;
  the **pre-stream `StoreError` arm `:503-507`** — `encode_event(` `:505`, helper call `:506`); `changes_feed_handler`
  `:896-966` (builder `:961-966`, header `:963`; its doc-prose literal `:891`; its no-request-side-cursor note
  `:897-902`); `fn router(` `:968-999` with `/rag/stream` registered at `:971`; the paged reads `:716-722` (`:719`),
  `:726-732` (`:729`), `paged_read` `:742-747`; `boot_region` `:65 ⇒ :1292`. **Unmoved:** the `encode_event` import
  `:52`, `decode_error_response` `:81-94` (header `:90`), `src/auth.rs:207-214` (literal `:210`).
  **The displacement is NOT uniform** (measured, not assumed: above the renderer **+7**; the renderer's own lines
  **+12** because its five-line doc comment was added above a body that lost five; the success arm's head **+7** and its
  tail **+12** (it grew from six lines to eleven); everything after the `Err` arm **+8** (that arm shrank from nine
  lines to five); the file **+8**). §5.1 limb 2's *"~22 lines"* is a **size
  estimate of the pinned helper block, not the measured displacement** — this bullet's map is the measurement.
  **Census, re-measured on the landed tree:** the `"text/event-stream"` literal in the bin is **4** — `:120` (helper),
  `:498` (success arm), `:891` (doc prose), `:963` (feed) — i.e. **§8.4's predicted post-fix figure is CONFIRMED**
  (§13's *"3 today"* is the pre-fix record, and the pre-fix sites were `:128`, `:883`, `:955`);
  `header::CONTENT_TYPE` sites are **7** — `:90`, `:120`, `:498`, `:547`, `:565`, `:829`, `:963` — of which **3** are
  SSE (`:120`, `:498`, `:963`; the pre-fix six were `:90`, `:128`, `:539`, `:557`, `:821`, `:955` with only two SSE);
  `encode_event(` sites are **3** (`:136`, `:494`, `:505`); the router's `.route(` count is **18** over `:970-997`;
  `route_bijection()` is **21** rows (`src/server.rs:86-119`, `GET /rag/stream` at `:102`); `std::env::var(` is **4**
  (`:1031`, `:1032`, `:1047`, `:1102`).
  **In-force readings that move BECAUSE the fix landed:** §5.1 limb 2 item 4's *"TODAY"* column and §14 items 1/2/5's
  *"RED today"* clauses are the **spec-gate-time red-stage readings** — on the landed tree the fix is in, so **all
  three limb-2 sites read GREEN** and both arms carry the pinned head; and §4.1/§16 `NEW-6`'s boot *"call site
  `:1150`"* is **not** a `build_boot_vector_index(` call in the bin at all: the boot's build path is
  `compose_boot_indexes(&store, wired.as_ref())` at `:1182` (the comment at `:1176`), so the claim's *substance*
  (the boot passes the probed provider, so `Ok(None)` never fires on a stub spawn) stands while its citation is
  re-pointed. **Cross-file ranges:** this pass's markers inserted lines in the files §3.1/§6.1 cite, so **their**
  printed line-ranges are spec-gate-time too; §6.1 carries the landed-line re-derivation block and §3.1's three homes
  read `p2:1486-1490`, `engine-wire-contract.md:411-415` and `p2:4598` on the landed tree. **Nothing in this bullet
  moves a rule, a pin, a cap, a term, a member, a cell, a probe or a non-goal** — it is the coordinate/census
  re-derivation this gate owes; every corrected site below carries `[PL-COORD]`/`[PL-CENSUS]` with the superseded
  spelling KEPT as the dated record.
- **DOC-REVIEW PASS (gate 8, post-greens, 2026-09-27) — THE PASS'S OWN STATE, and the ONE place this file states
  it: this contract is `2256` lines at this pass's read (after gate 7's markers), its landed-coordinate bullet
  above and its censuses are **RE-MEASURED AND CONFIRMED** (bin `1296` lines; `"text/event-stream"` **4** at
  `:120`/`:498`/`:891`/`:963`; `header::CONTENT_TYPE` **7**; `encode_event(` **3** at `:136`/`:494`/`:505`;
  `.route(` **18**; `std::env::var(` **4**; `route_bijection()` **21** rows with `GET /rag/stream` at
  `src/server.rs:102`; caps `[15, 20, 12]` and `SSE_EXECUTED_TOTAL = 22` as the property target's own constants),
  and this pass's additions live in §19's four dated clauses — **the un-marked `:476-483`/`:484` coordinate class
  (§9.3's row 2, §14 items 2/5's dated notes, §18's `C-1` cell), the printed `EngineUnavailable` `Display` reading
  (§4.2 term 3 / §4.4 term 2 / §19), the POST-scoped `p2` §5.4 non-string-`query` clause (§19, a surface-scope
  record — `?query=5` is TEXT on this surface), and the pre-stream arm's delegation step through
  `sse_decode_error_response(e)` to the same helper (§19).** Nothing in this bullet moves a rule, a pin, a cap, a
  term, a member, a cell, a probe or a non-goal; the pass's record is
  `archive/reviews/2026-09-27-sse-response-surface-doc-review.md` (gitignored — provenance only). **The tracker's
  DONE row for this unit is landed in `docs/next-steps.md` §DONE by this pass.**

---

## 0. What this unit is, in one paragraph

`GET /rag/stream` can produce responses through **three** response-construction sites. One of them is already
correct: the pre-stream `mode`/validation renderer `sse_decode_error_response`
(`src/bin/gnosis_server.rs:126-141` on the landed tree — **`[PL-COORD]` the pre-landing spelling was `:119-134`**; its literal is now carried by the `[[bin]]`-private helper `sse_frame_response`, the tuple entry at `:120`, the pre-landing `:128` being the renderer's own tuple entry), whose header is set at `:120` as `text/event-stream`. The other two drifted:
the **success** arm returns a bare `(StatusCode::OK, body)` (`:485-490`, the tuple at `:489`) so the response
carries **no** `Content-Type` at all, and the **pre-stream `StoreError`** arm returns a `String` body
(`:491-499`) so axum's `String` responder stamps `text/plain; charset=utf-8`. ***(POST-LANDING (PROOFREADER gate, 2026-09-27): the two drifting arms are FIXED and this paragraph's present tense is the SPEC-GATE-TIME record it is kept as — the success arm is `:492-502` (the pinned builder chain, header `:498`; **no tuple**), the pre-stream `StoreError` arm `:503-507` (the helper call at `:506`, so its `encode_event(` call is `:505`), and the helper is `:114-124` (`[PL-COORD]`).***)*** The contract pins
`Content-Type: text/event-stream` **exactly** for every SSE response — the pre-stream `error`-frame responses (the
mode 400 **and** the §11-mapped pre-stream `StoreError` frames, e.g. the not-READY **503**) and the `200` frame
stream — and gives its rationale in one sentence: *"a consumer that keys on the media type must not have to
special-case which branch produced the frame"* (`docs/specs/p2-gnosis-server.md:1467-1469`). **This unit brings the
two drifted arms into agreement with that pin and nothing else**: status, body bytes, frame set, frame family,
route set, §11 map, code domains, configuration reads and the route census are all **FROZEN**.

---

## 1. What this unit owns — and, in terms, what it does NOT

### 1.1 Owned (the whole of the unit's code, in two sites and one file)

1. **The success arm's response construction** — `src/bin/gnosis_server.rs:492-502` on the landed tree (`[PL-COORD]` the pre-landing spelling was `:485-490`) carries the pinned media type in its builder chain (header `:498`),
   using the builder idiom `changes_feed_handler` already landed (`:961-966`, header at `:963`; `[PL-COORD]` the pre-landing spelling was `:953-957`/`:955`).
2. **The pre-stream `StoreError` arm's response construction** — `:503-507` (`[PL-COORD]` the pre-landing spelling was `:491-499`) is rendered through the route's own
   frame renderer so the pinned media type rides the single `error` frame **with its status unchanged**.

Both are **response-construction** changes in **one** `[[bin]]` file. **No new symbol is required** for the
minimum shape (alternative 1); the chosen shape (alternative 2, §4.6) adds exactly **one** `[[bin]]`-private
helper function.

### 1.2 Not owned — and the reason each is protected (the three non-goals plus four statements)

| # | not owned | why (with the protecting instrument) |
| --- | --- | --- |
| 1 | **`/rag/query`'s decode path** | it takes `body: String` and renders its decode failures through the shared `decode_error_response` (`src/bin/gnosis_server.rs:81-94`); **its media type is `application/json` by pin** (`p2:1532-1535` at spec-gate time; `[PL-COORD]` its landed cell is unmoved by this unit — the unit's own p2 edits are the carve-out and §5.5 blocks named below); `p2:1631-1633` states the split (its discharge marker at `:1634`; `[PL-COORD]`, the pre-landing spelling was `:1584-1589`). No media-type drift exists there. |
| 2 | **`P-1`** (unbounded request-body buffering) | `docs/defects.md:78` names its own owner class (*"a later transport unit"*) and forbids inventing a cap inside a decode-path unit; this unit adds **no** body-buffering behaviour and **no** configuration read. Protected by `tests/props_auth.rs:2663-2692` (`std::env::var(` `== 4`, `var_os`/`env!`/`option_env!` `== 0`, `args()` `== 1`) and `tests/dd1_durable_store_conformance.rs:2019-2036`. |
| 3 | **any new live battery row** | the battery's **SEVEN** is machine-asserted by `autg26` (`tests/blind_auth_transport_greens.rs:1794-1815`: `1 + 6 = 7`, all seven ids present) and `a2g23` (`tests/blind_a2_override_routes_greens.rs:1805-1842`: the main table's row starts are exactly `R-L5`…`R-L10` **and** `total == 7`). §7.2 names the lawful home instead. |
| 4 | **the `P-2` premise** | its remedy would require a **sixth** transport spelling in a five-variant closed domain, barred by the landed domain assertions; it lands as a **docs-only rider** (§9) with **no** register row and **no** rejection probe. |
| 5 | **the `/engine/status` media-type ambiguity** | `p2:4599` names *"the same unit that owns `docs/defects.md` **P-5**"* as the home of a **different** pin (the status route's own media type) — `[PL-COORD]`, the pre-landing spelling was `:4520`; its non-absorption clause landed at `:4599`. This unit **does not absorb it**; absorbing it would **owe a `docs/decisions.md` row** (stage 4 §4.5's qualification). It is a different route, a different pin and a different observable. |
| 6 | **the `/changes` route, its pre-head `resync_required` refusal, and the token-less `401` media type** | already compliant / by pin; the unit **must not** reach them. `/changes` is the **precedent** (`:961-966`; `[PL-COORD]`, was `:953-957`); its refusal is `application/json` and **pre-head** by pin (`p2:4600`; `[PL-COORD]`, was `:4521`); the `401` is `application/json` exactly (`src/auth.rs:207-214`) and the landed blind cell asserts only the **absence** of `text/event-stream` of it (§2, §7.4). |
| 7 | **the verb set of the route** | ***(ROUND-2 REMAND, 2026-09-27 — ADDED to discharge round-1 critique finding 12.***)*** the verb set is **frozen**: the route is registered `get(rag_stream_handler)` (`src/bin/gnosis_server.rs:971` — `[PL-COORD]`, the pre-landing spelling was `:963`) and this unit adds **no** method and **no** `MethodRouter` term. **`HEAD` is axum's** — a `MethodRouter` auto-answers `HEAD` from the `GET` route (the handler, and its audit append, runs with the new head on the success path) — and **is unasserted by this unit**: no row of §5, no cell of §7.4 and no §4.3 row names it, because a `HEAD` probe's body is empty by HTTP and its head is the same head the `GET` cell already pins. A `HEAD` claim would be a **new live probe shape** with its own cell, i.e. scope growth; it is named here so the omission is **auditable** rather than silent. **The "same head the `GET` cell already pins" phrase in this row is the REASON FOR OMITTING a cell, not a term: §4.3.1 is the one clause that owns the `HEAD` reading and declares the "same head" claim (and the audit-append claim in the parenthetical above) EXPLICITLY UNASSERTED; §4.3 row 7 and §10 item 7 read through it.** ***(ROUND-3 REMAND, 2026-09-27 — round-2 critique NOTE finding 13.***)*** **The audit append's own site, named so a later pass can find it: `src/store/mod.rs:6021-6028`.**|

### 1.3 No amendment, no route, no endpoint, no §11 row, no configuration read, no upstream reconcile

Stated as a single pin, because it is the reason the unit is small:

- **No contract amendment for the pin's rule.** `p2:1463` describes F-2 as *"a header pin, no wire-outcome
  change"*; the rule is already in force in three places (§3.1).
- **No route, no endpoint, no verb, no handler re-pairing.** `route_bijection()` stays **21** rows
  (`src/server.rs:86-119`, `GET /rag/stream` at `:102`); the live `router()` stays **18** `.route(` calls
  (`src/bin/gnosis_server.rs:968-999` on the landed tree — `[PL-COORD]`, the pre-landing spelling was `:960-991`); `ENGINE_ENDPOINTS` stays **11**.
- **No §11 row, no `StoreError`/`DecodeError` variant, no code-domain change.** The §11 map stays **22** rows
  (`src/server.rs:19-49`); the five §5.5 transport codes are unchanged and stay disjoint from it.
- **No new configuration read, no CLI flag, no dependency, no manifest line.** `std::env::var(` stays **4**.
- **No upstream (`docs/specs/gnosis.md`) reconcile is owed**: the canonical contract pins **no** media type — its
  only `text/event-stream`-adjacent mention is *"over SSE"* for `ragStream` (stage 1 §38's finding; carried on that
  citation, **UNVERIFIED as to its exact line** by stages 3–4 as well — §12 item 9).
- **No `docs/decisions.md` row is owed** (§4.6) — **and this holds only while the unit stays inside the pin**
  (§1.2 row 5 is the boundary).
- **No consumer obligation and no seventh clause** in `engine-wire-contract.md`'s §14.5 appendix: clause 3
  (*"THE SSE PATHS MUST STOP USING `EventSource`"*, `:2087`) already covers the SSE reader, and the fix makes its
  premise hold **more** clearly (the token-less refusal stays `application/json`).
- **No ledger edit.** ***(ROUND-2 REMAND, 2026-09-27 — ADDED to discharge round-1 critique finding 10.***)*** the
  new 3-row layer does **not** join the repo-wide `1592` binary ledger, and **no sibling witness's cap vector or
  `caps.len()` assertion moves** (§5.4 item 6 names the ledger's home and the sibling witnesses).

---

## 2. The measured ground truth (so every claim below is anchored)

**Read for this pass; a claim that rests on an unread tail is marked `UNVERIFIED` and named in §12.**

| fact | `file:line` |
| --- | --- |
| The two drifted arms are **two arms of ONE handler**: `Ok(stream)` ⇒ bare `(StatusCode::OK, body)`; `Err(e)` ⇒ `(StatusCode, String)` | **spec-gate-time:** `src/bin/gnosis_server.rs:465-501`, arms at `:485-490` (tuple `:489`) and `:491-499` (tuple `:494-497`); **landed (`[PL-COORD]`):** `:472-509`, arms at `:492-502` (the builder chain `:496-501`, header `:498` — no tuple) and `:503-507` (the helper call `:506`) |
| The route's **only correct** SSE frame-response construction today: status + `Content-Type: text/event-stream` + an `encode_event` frame | **spec-gate-time:** `src/bin/gnosis_server.rs:119-134`, header `:128`, frame `:124`; **landed (`[PL-COORD]`):** `:126-141` (fn item `:131-141`), its `encode_event(` call `:136`, and the head now built by the helper `sse_frame_response` `:114-124` (literal `:120`) |
| The frame-only response precedent for a statused SSE response (builder chain) | **spec-gate-time:** `src/bin/gnosis_server.rs:953-957`, header `:955`; **landed (`[PL-COORD]`):** `:961-966`, header `:963` |
| The `Transport(_)` fallback: a transport failure has no SSE frame form and falls back to the shared JSON renderer | **landed:** `src/bin/gnosis_server.rs:133` (inside the renderer `:126-141`; `[PL-COORD]` the pre-landing arm was `:121`), the doc comment stating it at `:129-130`, → `decode_error_response` `:81-94`, header `:90` |
| The SSE decoder's constructor set: `token(...)` reaches only `QueryDecodeError::Validation`; **every** `QueryDecodeError::Transport` constructor lives on the POST path | `src/wire/query.rs:151-162` (`token` at `:166-176`), `decode_query_post` `:72-87` (constructors `:74`, `:79`, `:84`); enum `:49-53` |
| The extractor is `Query<HashMap<String, String>>` — **infallible** for that target (last-wins keys, lossy percent-escapes) | **landed:** `src/bin/gnosis_server.rs:474` (`[PL-COORD]`; the pre-landing spelling was `:467`) |
| The `"text/event-stream"` literal occurrences in the bin **today: three** (`:128` header, `:883` doc prose inside `changes_feed_handler`'s doc comment, `:955` header) | measured this pass by a literal sweep of `src/bin/gnosis_server.rs` — **and measured again by the PROOFREADER gate (2026-09-27) on the LANDED tree: FOUR** (`[PL-CENSUS]`): `:120` (the helper's tuple entry), `:498` (the success arm's `.header(…)`), `:891` (the doc prose — `[PL-COORD]` the pre-fix site was `:883`), `:963` (the feed's header) |
| The bin carries **six** `header::CONTENT_TYPE` sites today — `:90`, `:128`, `:539`, `:557`, `:821`, `:955` — and **only `:128` and `:955` are SSE** | measured this pass by a literal sweep of `src/bin/gnosis_server.rs` (supervisor's independent count, stage-4 §12) — **and re-measured by the PROOFREADER gate (2026-09-27) on the LANDED tree: SEVEN** (`[PL-CENSUS]`) — `:90`, `:120`, `:498`, `:547`, `:565`, `:829`, `:963` — of which **THREE are SSE** (`:120`, `:498`, `:963`; the pre-fix renderer's own `:128` entry became the helper's `:120`, and the success arm gained `:498`) |
| No `tests/` target carries a **source-text count** of that literal (the sweep finds 23 textual hits across **four** files — `blind_auth_transport_greens.rs` 15, `u4_cursor_paged_reads_conformance.rs` 4, `blind_u4_cursor_paged_reads_greens.rs` 2, `props_u4.rs` 2 — none of them a bin source-text census; stage 3 reported 23 hits across 5 files, the file count is this pass's reading) | `tests/blind_auth_transport_greens.rs`, `tests/blind_u4_cursor_paged_reads_greens.rs`, `tests/u4_cursor_paged_reads_conformance.rs`, `tests/props_u4.rs` (all header-**value** assertions only) |
| The route table is a **static 21-row table** in the lib, pairing each path with a handler **name**; it is **not** produced from the router | `src/server.rs:86-119` (rows `:102`, `:105-107`) |
| The router's `.route(` count is **18** over those 21 rows; the route is registered `get(rag_stream_handler)` (no other verb) | **landed:** `src/bin/gnosis_server.rs:968-999` (`:971`; `[PL-COORD]` the pre-landing spelling was `:960-991`/`:963`); instrument `tests/props_auth.rs:398`, `:1302-1310` |
| `rag_stream`'s pre-stream fail-states: `validate_rag_options` ⇒ `Err(ValidationError)`; the readiness gate ⇒ `Err(EngineUnavailable)`; a `StoreError` from the query itself is **framed, never returned** (`Error` chunk then `Done`) | `src/store/mod.rs:6032-6053` (`:6041`, `:6042-6046`, `:6048-6051`) |
| Trait signature / stream type | `src/store/mod.rs:1844-1848`; `pub type RagStream = Pin<Box<dyn futures::Stream<Item = RagChunk> + Send>>` at `:879` |
| The frame codec: three labels `result`/`done`/`error`, framing `event: <t>\ndata: <json>\n\n` | `src/wire/sse.rs:15-19`, `:30-36`, `:40-44` |
| The §11 status map (`server_status`), total over the 22 variants, returning `(status, wire_code)` | `src/server.rs:19-49` |
| The pre-stream renderer's status source and its debug-only code check | **landed:** `src/bin/gnosis_server.rs:135` (`server_status`), `:137` (`debug_assert_eq!(code, "validation_error")`) — `[PL-COORD]`, the pre-landing spelling was `:123`/`:125` |
| The two paged-read routes share the same extractor and render **plain JSON** through one shared body | **landed:** `src/bin/gnosis_server.rs:716-722` (`:719`), `:726-732` (`:729`), `paged_read` `:742-747` — `[PL-COORD]`, the pre-landing spelling was `:708-714`/`:711`, `:718-724`/`:721`, `:734-739` |
| The `401` renderer: `application/json` exactly, one constant body, no `WWW-Authenticate` | `src/auth.rs:207-214` (**the literal at `:210`**: `[(header::CONTENT_TYPE, "application/json")]`), body literal `:219-220` |
| **The landed blind `401` cell pins the ABSENCE of the SSE media type only** — `assert_ne!(r.header("content-type"), Some("text/event-stream"))` plus `!body.contains("data:")`; it does **not** pin `application/json` | `tests/blind_auth_transport_greens.rs:1979-1989` |
| **The comment-stripping instrument the house sweeps use** (a doc comment that *quotes* a spelling can neither satisfy nor falsify a needle) | `tests/blind_auth_transport_greens.rs:113` (`fn strip_comments`), applied at `:226-232` (`bin_code()`) |
| **The single-`Content-Type`-value reader** — `header_count`, **`tests/props_auth.rs:551-556`**, a method of that file's private `struct Resp` (`:536-541`, whose `headers: Vec<(String, String)>` is filled by that file's own `read_response`, `:615-647`, **one entry per header LINE**). **It IS used today** — at `tests/props_auth.rs:1541`, `:1639`, `:1744`, `:3551`, always on `www-authenticate` and **never on `content-type`** — and it is re-declared in a second target (`tests/auth_transport_conformance.rs:294`). **It is NOT reachable from either new target** (each `tests/*.rs` is its own crate), so each new target COPIES a reader with this semantics (§7.5) | ***(ROUND-2 TEXT, SUPERSEDED IN PLACE: this cell read *"**The single-`Content-Type`-value reader** the harness already carries (`header_count`, unused by any row today)"* — wrong on the provenance ("unused" is false) and wrong on the reach (a `props_auth` method is not callable from another target). Round-2 validity NEW-2 + round-2 critique NOTE finding 14.***)*** |
| **The brace-matched-window instrument's real closer** (the `props_auth` seal sweep: ±12-line window, closed on `l.trim() == "}"` or `l.trim() == "};"`) | `tests/props_auth.rs:2294-2342` (`:2331-2337`) |
| **The env sweep is over the BIN only** (`bin` is `src/bin/gnosis_server.rs`); no sweep walks `tests/` for `std::env` | `tests/props_auth.rs:2663-2692` (the sweep), `tests/props_a1.rs:610-637` |
| **The provider-free spawn shape** (`spawn_live(None)`: three provider vars removed ⇒ non-`Ready`) and the **hermetic stub + spawn helper** the success cell copies | `tests/blind_auth_transport_greens.rs:677-694`; `tests/blind_u6_vector_index_freshness_greens.rs:610-657` (stub), `:487-533` (`Spawned::start(extra)`) |
| **The `/changes` negative control's existing landed form** (token'd, no query string; asserts `200`, the exact media type, and the **cursor-first** frame) | `tests/blind_auth_transport_greens.rs:2196-2221` |

---

## 3. The pinned authority (in force — **cited, never re-opened**)

### 3.1 The three homes of the F-2 pin

1. **`docs/specs/p2-gnosis-server.md:1486-1490`** (`[PL-COORD]` — the pre-landing spelling this file printed was `:1463-1468`; the landing pass's own markers inserted lines above it, and the live-greens/greens passes both re-measured the bullet here) (verbatim): *"**Every SSE response carries `Content-Type:
   text/event-stream` — exactly that media type, with no `charset` parameter:** the pre-stream `error`-frame
   responses of this sub-section (the mode 400 *and* the §11-mapped pre-stream `StoreError` frames, e.g. the
   not-READY **503**), the `200` frame stream, and the U4 `cursor`/`change` feed of §5.6."* — with the rationale at
   `:1490-1492` (`[PL-COORD]`, was `:1467-1469`) and the `Landed state` record at `:1490-1501` — its discharge marker at `:1497` (`[PL-COORD]`, was `:1469-1473`) (§6 member 4).
2. **`docs/specs/engine-wire-contract.md:411-415`** (`[PL-COORD]` — the pre-landing spelling was `:399-403`; re-measured by the gate-5 and gate-6 passes as `:411-415`) — the wire-contract clause, same site classes, plus its own
   `Landed state` record (discharge marker at `:421`; `[PL-COORD]`, was `:404-408`).
3. **`docs/specs/p2-gnosis-server.md:4598`** (`[PL-COORD]` — the pre-landing spelling was `:4519`) — the §10 route-table cell: *"**every** response carries
   `Content-Type: text/event-stream` exactly (§5.4's F-2 pin)"* (its fail-state cell's own stale citation —
   `src/bin/gnosis_server.rs:272-281`, landed `:503-507` — is a §6 member-4 re-point).

The pin also reaches `/changes` (`p2:1667-1669`); that arm is **compliant** and unmoved.

### 3.2 The clause the fix lands inside (not an amendment to it)

`p2:1631-1633` (the §5.5 carve-out, whose register-remand restatement is `:2290-2293`; `[PL-COORD]`, the pre-landing spellings were `:1584-1589`/`:2231-2234`; the wire contract says the
same at `:1176-1185`): the JSON decode-error body belongs to the POST/CRUD request-decode paths *"(and to the SSE
handler's transport-failure fallback **only, where no frame can be formed**)"*, and **"The SSE route's own header
is NOT this body's media type."** **The fix therefore lands inside the carve-out the clause already states.**
Extending `decode_error_response` to SSE responses would be the violation; this unit does not do it.

### 3.3 The route's pre-stream classification (stated precisely, because both records call it "post-stream")

The arm at `:503-507` (`[PL-COORD]`; the pre-landing spelling was `:491-499`) returns **before any body chunk is produced** — it is a **pre-stream** response, and the pin
covers it in its **first** named class (*"the pre-stream `error`-frame responses … the §11-mapped pre-stream
`StoreError` frames, e.g. the not-READY **503**"*, `p2:1487-1489` — `[PL-COORD]`, was `:1465-1466`), **not** in a post-stream class. The defect
rows' prose calls it *"post-stream"* (`docs/defects.md:83` — `[PL-COORD]`, was `:81`; `p2:1490-1495` — `[PL-COORD]`, was `:1471-1472`); the ruling is unchanged and the
discharge markers may re-state the classification. This matters because §10's table states the same class
(`p2:4598` — `[PL-COORD]`, was `:4519`).

### 3.4 The consumer-facing clauses that bound the fix

- `engine-wire-contract.md:2127` (§14.5 clause 3; `[PL-COORD]`, the pre-landing spelling was `:2087`) and `engine-transport-auth-spec.md` §10 clause 3
  (`:1667` at spec-gate time; its discharge marker is at `:1612`/`:2746`): a token-less or wrongly-tokened stream request is answered `401` with **no** `text/event-stream` and
  **no** frame. The fix does not touch that layer and **no seventh §14.5 clause is owed**.
- `p2:4600`: `/changes`' pre-head `resync_required` refusal is `application/json`, pre-head (`[PL-COORD]`, the pre-landing spelling was `:4521`). **Not** to be "fixed"
  into SSE.

---

## 4. The behavior contract (clause-numbered; every state and fail-state a TestWriter must derive)

Notation: **`C-n`** are the unit's clauses. `file:line` are the landed sites; **the clause name is the anchor and
the number is the convenience** (this repo's standing rule).

### 4.1 `C-1` — the success arm (`src/bin/gnosis_server.rs:492-502` — `[PL-COORD]`, the pre-landing spelling was `:485-490`)

**Required response (all three terms, jointly):**

1. **status `200`** — unchanged;
2. **`Content-Type: text/event-stream` — exactly that media type, with no `charset` parameter** (byte-exact
   `content-type: text/event-stream`), **carried ONCE**: the response head carries **exactly one** `content-type`
   field (`header_count("content-type") == 1`), so a duplicate pair — e.g. `text/event-stream` **and**
   `application/json`, or two `text/event-stream` values — is a **FAIL** of this clause (**ROUND-2 REMAND,
   2026-09-27 — the duplicate-value and single-read terms are round-1 critique finding 7's fix; instrument
   `tests/props_auth.rs:551-556`**). A value of `text/event-stream; charset=utf-8`, `text/plain;
   charset=utf-8`, `application/json`, or an **absent** header is a **FAIL** of this clause;
3. **the frame bytes unchanged** — the body remains
   `Body::from_stream(stream.map(|chunk| Ok::<_, std::convert::Infallible>(Bytes::from(encode_event(&chunk)))))`,
   i.e. the `encode_event` framing of `src/wire/sse.rs:40-44` over the chunks `Store::rag_stream` yields
   (`src/store/mod.rs:6048-6051`). **No frame byte, no frame order and no chunk type moves** — and **the
   SEQUENCE is a term, not a gloss**: on the hermetic READY stub the de-framed body is **exactly two frames in
   this order** — frame 1 is the **`result`** frame (its payload the empty-store answer to that query, the value
   the store's own lexical leg produces), frame 2 is the **`done`** frame — so an arm that sets the header but
   **drops the `result` frame and emits only `done`** is a **FAIL** (**ROUND-2 REMAND, 2026-09-27 — round-1
   critique finding 6's fix; the constructible equality for both frames is §4.4 term 2**). **Frame 1's payload is
   PRINTED in §4.4 term 2 — the exact empty-store `RagResult` the pinned S-1 probe produces — so this term is
   buildable from this spec's own text, not read from the store's leg at run time** ***(ROUND-3 REMAND, 2026-09-27 —
   round-2 validity NEW-6 + round-2 critique finding 2; ROUND-2 TEXT, SUPERSEDED IN PLACE: this term read *"its
   payload the empty-store answer to that query, the value the store's own lexical leg produces"* with no printed
   payload.***)***

**Entry condition / states.** ***(ROUND-2 REMAND, 2026-09-27 — the scope of this table is pinned: **S-1…S-3 are
states of the POST-DECODE `Ok(stream)` arm only.** A `mode` failure never reaches this arm — it exits at
`:483-490` (`[PL-COORD]`, the pre-landing spelling was `:476-483`) through `sse_decode_error_response` before `store.rag_stream` is called (§4.8) and is §4.3 row 1's
path. A TestWriter must not read "S-1 … valid options" as covering the pre-decode `mode`-400 path: that path
returns `Err` from `decode_query_request`, i.e. a different return, and its cell is the `400` cell of §7.4.
Round-1 validity finding 10.)*** ***(ROUND-3 REMAND, 2026-09-27 — the two states this unit's rows observe are
NAMED WITH THEIR PROBES AND THEIR EXPECTED STATUSES below, so a cell can be derived from the spec text alone:
round-2 critique finding 3 (the quantifier's S-2 coverage) + finding 2 (the unpinned request shape).)***

**The pinned probe of each observed state (both are probes of the §7.1 cell-1 hermetic stub spawn — `GET
/rag/stream`, the boot's hand-over token in `Authorization: Bearer <token>`, and NO other param):**

| state | the pinned probe (`GET` target) | the decoded options | the expected outcome (TODAY and after the fix) |
| --- | --- | --- | --- |
| **S-1** | `/rag/stream?query=hello&mode=flat` — **`topK` ABSENT** (**the request shape is pinned as `topK`-absent, not merely as "the payload `topK` would give"**: `top_k` reads `None` only because no `topK` param is carried, and `None ⇒ top_k.unwrap_or(10)` (`src/store/mod.rs:5943`) — so a probe driven as `?query=hello&mode=flat&topK=10` reads `top_k = Some(10)`, passes `validate_rag_options`' `1..=50` bound (`src/store/mod.rs:6899-6903`), and produces the **SAME** payload and the same `[result, done]`; **the payload is invariant under `topK=10`**, which is why the shape is pinned by the ABSENCE of the param and a row must not be read as distinguishing the two — round-3 validity NOTE 9) | `query = "hello"`; `mode = Some(Flat)`; **`topK` absent** ⇒ `top_k = None` ⇒ the engine's `top_k.unwrap_or(10)` (`src/store/mod.rs:5943`) | **`200`** + the pinned media type + `[result, done]` — today the **status and frames hold and only the media type is `RED`** (no `content-type` header at all, §0) |
| **S-2** | `/rag/stream?query=hello&mode=vector` — **`topK` ABSENT, same rule as S-1** — on a stub whose **`/api/embed` is slower than the configured embed bound** (the U6 `Stub::start(tags_delay, embed_delay)` shape, `tests/blind_u6_vector_index_freshness_greens.rs:610-657`, driven at `:1705-1736` with the knob `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS` = `150` and `embed_delay` = `600` ms) | `query = "hello"`; `mode = Some(Vector)`; **`topK` absent** ⇒ `top_k = None` ⇒ `10` | **`200`** + the pinned media type + `[error, done]`, the `error` frame's `code` = **`embedding_unavailable`** — today the **status and frames hold and only the media type is `RED`** |

**Why the S-2 probe yields a `200`-framed error rather than the pre-stream arm:** on this stub the boot's
`/api/tags` answers immediately, so the engine is `Ready` and the boot's index build returns `Ok(Some(vi))`
even on the **empty** store (an empty index included — `src/store/mod.rs:7942-7987`, whose `Ok(Some(VectorIndex
{ entries }))` tail is at `:7986`; on a stub spawn the build has a provider, so the **`Ok(None)` no-provider arm
at `:7946-7949` does not fire**; the boot's call site is `src/bin/gnosis_server.rs:1182` — the `compose_boot_indexes(&store, wired.as_ref())` invocation, `[PL-COORD]` for the `:1150` spelling this paragraph carried, which points at no build call on the landed tree (there is no direct `build_boot_vector_index(` call in the bin: the comment at `:1176` states the full-match path installs with no build call at all)), so `Store::rag_stream`'s
readiness gate (`src/store/mod.rs:6042-6046`) passes and the route enters
`C-1`; the `embed` leg then fails **inside** `rag_query`, and `:6048-6051` frames that `Err` as an `error`
chunk on the **open `200`**. ***(ROUND-4 REMAND, 2026-09-27 — round-3 validity NOTE-7: the citation group above read
*"`src/bin/gnosis_server.rs:1150`, `:7944-7949`, `:7986`"*, whose last two prefixes cannot resolve — the bin is
`1288` lines, and both are `src/store/mod.rs` lines (`build_boot_vector_index` `:7942-7987`). The prefixes are
re-stated; the claim is unmoved.***)*** The frame's code term is the U6 landing's own measured value
(`tests/blind_u6_vector_index_freshness_greens.rs:1731`: `body["payload"]["code"] == "embedding_unavailable"`,
via the same FS-13 mapping on the POST path; `src/store/mod.rs:7019-7021`, `:7041`). **The S-2 probe makes
exactly one `embed` call** — the `embed_calls()` control of §5.1 `P-IM-49` (§7.4) — while the S-1 probe makes
**none** (`mode=flat` runs the local lexical leg, `src/store/mod.rs:6968-6982`) and the empty-store boot build
also makes none (`src/bin/gnosis_server.rs:1182` — `[PL-COORD]`, was `:1150`). **The S-1/S-2 statuses and frame sequences above are the
only two outcomes these two probes may produce; a third outcome is a cell failure, not a variance.**

| # | state | the arm's answer |
| --- | --- | --- |
| S-1 | a non-empty `query`, valid options, engine `Ready` (or `mode=graph`) | `200` + the pinned media type + the stream body (**exactly** the `result` frame then the `done` frame on a successful read — term 3) |
| S-2 | the same, but the engine's query returns `Err` | the `Err` is **framed inside the open `200`** as an `error` chunk then `Done` (`src/store/mod.rs:6048-6051`) — **still `200`, still the pinned media type**; this clause's status and header terms are identical in S-1 and S-2, and the frame sequence is then **exactly** the `error` frame then the `done` frame |
| S-3 | a **mid-stream** `StoreError` inside an already-opened `200` | unchanged by this unit: status `200`, pinned media type, `error` frame on the open stream (`p2:1458-1459`) — **not driven by any row of this unit** (no probe pinned; S-2 is the observable instance of the same arm) |

**Fail-states of this arm: NONE.** The arm is entered **iff** `store.rag_stream` returned `Ok`; every failure
outcome of that call is the other arm's (§4.2). A `StoreError` produced *inside* the stream is a chunk (S-2/S-3).

**Signature and return shape (unchanged).**

```rust
async fn rag_stream_handler(
    State(store): State<AppState>,          // AppState = Arc<Store>
    Query(params): Query<HashMap<String, String>>,
) -> Response
```

- **Infallible**: it returns `Response`, never `Result`/`Option`; it **never panics**; its only fallbacks are the
  defensive `unwrap_or(...)`/`unwrap_or_else(...)` terms. The **extractor** is infallible for
  `Query<HashMap<String, String>>` (last-wins duplicate keys, lossy percent-escapes), so **no rejection response
  exists on this route** (the `P-2` refutation, §9). ***(ROUND-6 REMAND, 2026-09-27 — the heading form is named
  UNIFORMLY across this clause and §5.1: the head this unit pins is carried by the arm's heading construction and
  sits in its `CONTENT_TYPE` slot — a `.header(header::CONTENT_TYPE, "text/event-stream")` call in the builder
  spelling, a `[(header::CONTENT_TYPE, "text/event-stream")]` entry in the tuple spelling. The two spellings are one
  construct; no clause of this file calls one of them "the `.header(…)` line" while calling the other something
  else.***)***
- **PINNED: the success arm's builder chain, INCLUDING its terminal `.into_response()`** — ***(ROUND-5 REMAND,
  2026-09-27 — round-4 critique finding 1: the chain's endpoint had to be fixed because `P-TP-11` limb 2's
  expression `E` is read off it.***)*** The arm's **tail expression** is exactly:

  ```rust
  Response::builder()
      .status(StatusCode::OK)
      .header(header::CONTENT_TYPE, "text/event-stream")
      .body(body)
      .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
      .into_response()
  ```

  **The pinned chain MUST end in `.into_response()`** — that endpoint is part of what this clause pins, so the shape
  is determinate for every reader of `P-TP-11` limb 2's `E` (§5.1 limb 2 item 3 defines `E` as the arm's **tail
  expression**, which the pin above makes the `.into_response()`-terminated chain). **How it relates to the cited
  precedent, stated in one clause so no reader has to reconcile the two:** the chain's **BODY** is
  `changes_feed_handler`'s idiom (`:961-966`, header `:963`; `[PL-COORD]`, was `:953-957`/`:955`), which **stops at its `.unwrap_or_else(…)` fallback**
  (that fallback already produces a `Response`), so the pinned terminal call is a **type-level no-op** there; the
  fix's chain is the precedent **plus** that terminal call. **Both endpoints are therefore `E`** under item 3's
  definition, so **the row reads limb 2 GREEN at this site under either spelling** — the terminal call is pinned for
  the shape's **determinacy**, and its absence would be a divergence from this clause's pin rather than a row RED.
  `body` is the **unchanged**
  `Body::from_stream(stream.map(|chunk| { … }))` of **§4.1 term 3**; the `.header(header::CONTENT_TYPE,
  "text/event-stream")` call — the builder spelling of the head — sits **inside `E`**, which is
  what makes the literal-binding half of the row hold at this site. ***(ROUND-6 REMAND, 2026-09-27 — this body
  reference previously read *"of term 3 below"*, which pointed below a numbered list that ends at item 3; the
  reference is re-pointed to the clause's own term 3.***)***
- **The arm's header-setting form is the builder chain, not a bare tuple — and the bare tuple IS a FAIL of
  `C-1`, decided here so the clause has one reading.** `(StatusCode, [(…, …)], body)` in the **arm's own return
  position** is an axum **tuple response**: a 2-element tuple whose second element is an array of
  `(HeaderName, HeaderValue)` **does** carry the head, while a tuple whose second element is a `HeaderValue`
  alone does not — and the `:118-123` shape the unit extracts is the former (`[PL-COORD]`; the pre-landing spelling of that shape was the renderer's `:126-131`). **The head is the arm's heading
  construction's `CONTENT_TYPE` slot in either spelling** (the builder's `.header(header::CONTENT_TYPE, …)` call, the
  tuple's `[(header::CONTENT_TYPE, …)]` entry — §5.1 limb 2 item 3's **one** token-level rule, which is what "the
  heading-construction `CONTENT_TYPE` slot" names throughout this file). **What the term asserts is
  therefore behavioural, not syntactic:** the read is the §7.4 one (status + the head's **single**
  `content-type` value + the de-framed body), so **any construction — tuple or builder — that leaves the arm's
  response carrying no `content-type`, a `charset`-carrying value, or two `content-type` values is a FAIL of
  `C-1`.** **The one shape the rows CANNOT distinguish is a tuple-form construction that is *also* routed
  through `.into_response()` before it is returned** (there the two forms are behaviourally identical and the
  live reads agree) — so **this bullet is a `C-1` term for the observable failure and an explicit
  cannot-distinguish note for that one shape, and it is NOT asserted as a source-text term anywhere**
  (`P-TP-11`'s limbs assert the bin's construction **shape**, and `C-1`'s failure is observed at the wire).
  ***(ROUND-3 REMAND, 2026-09-27 — round-2 critique finding 12; ROUND-2 TEXT, SUPERSEDED IN PLACE: this bullet
  read *"a `(StatusCode, [(…, …)], body)` tuple would carry the literal yet leave the response unheadered if it
  were constructed on a path that never reaches `.into_response()`"* — true of a *different* tuple shape, and
  left as a note rather than decided.)***

### 4.2 `C-2` — the pre-stream `StoreError` arm (`src/bin/gnosis_server.rs:503-507` — `[PL-COORD]`, the pre-landing spelling was `:491-499`)

**Required response (all three terms, jointly):**

1. **status unchanged** — `server_status(&e).unwrap_or((500, ""))`'s first term
   (`src/server.rs:19-49`), rendered through `StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)`;
2. **`Content-Type: text/event-stream` — exactly that media type, with no `charset` parameter** (**this is the
   fix**), again carried **exactly once** (`header_count("content-type") == 1`, §4.1 term 2's single-read rule);
3. **body unchanged** — exactly one frame, `encode_event(&gnosis::store::RagChunk::Error(e))`, i.e.
   `event: error\ndata: {"type":"error","code":"<wire code>","message":"…"}\n\n`. **The assertion is a
   CONSTRUCTIBLE EQUALITY, not a comparison against an unobservable history**: the body string **equals**
   `encode_event(&RagChunk::Error(<that StoreError>))`'s own return value, whose shape is
   `event: error\ndata: {"type":"error","code":"<the variant's §11 wire code>","message":"<the variant's own
   Display rendering>"}\n\n` (`src/wire/sse.rs:40-44`; the JSON is the canonical chunk payload, the label equals the
   JSON's `"type"`). ***(ROUND-1 TEXT, SUPERSEDED IN PLACE: term 3 read *"…byte-identical to the pre-fix
   rendering."***)*** **Why the change:** "byte-identical to the pre-fix rendering" is **not derivable from this
   spec's text alone** — the TestWriter cannot observe the pre-fix output post-landing and cannot compute it — so
   the round-1 phrase is replaced by the equality above (**ROUND-2 REMAND, 2026-09-27 — round-1 validity
   finding 5**). The **content** claim is unchanged: `encode_event` is untouched, so no frame byte moves.

**REACHABLE states (the count), each a cell the TestWriter derives — the rows below are separated, because only the
first three are counted as `C-2`'s states, and a fourth counted row (`F-4m`) is `C-2`'s SIBLING renderer's own wire
cell.** ***(ROUND-3 REMAND, 2026-09-27 — round-2 validity NEW-4: the heading previously read
"Reachable states (each a cell the TestWriter derives)" while F-4 and F-6 sat in the same table and §4.8/§14 item 2
said three were reachable. The table now carries a `kind` column so the count is unambiguous: **`reachable` × 3
(F-1/F-2/F-3)** — the only rows a TestWriter derives a `C-2` cell from — and the non-counted rows printed so the
omission is auditable.***)*** ***(ROUND-4 REMAND, 2026-09-27 — round-3 validity NEW-3: the two `kind` labels were
FALSE. `F-4` is a **reachable `200` on `C-1`'s arm**, not a state of `C-2`; `F-4n` is a **reachable instance of `C-2`'s
arm identical to F-2** plus the extra `mode=graph` param, not a `200`-reading. Both rows are relabelled in place, the
counted set is unmoved at three, and the `F-4m` row is ADDED as round-3 critique finding 1's wire-observable
mode-400 cell (see the row and §7.4).***)***

| # | kind | pre-stream state — **with its pinned probe, where it has one** | status | frame `code` | media type (after the fix) |
| --- | --- | --- | --- | --- | --- |
| F-1 | **reachable (counted)** | not-READY engine, non-empty `query`, `mode` absent/**`flat`**/**`vector`** — **probe: `GET /rag/stream?query=hello` (the `mode` param ABSENT; the decode's absent-⇒`Flat` reading, `src/wire/query.rs:158`, `p2:1494-1497`)**, and the same status for `?query=hello&mode=flat` and `?query=hello&mode=vector` | **503** | `engine_unavailable` | `text/event-stream` |
| F-2 | **reachable (counted)** | empty/absent `query` — **probe: `GET /rag/stream` BARE (no `query` param at all)**; the decode yields `query = ""` (`src/wire/query.rs:161`) and `validate_rag_options` rejects it at `src/store/mod.rs:6041` **before** the readiness gate | **400** | `validation_error` | `text/event-stream` |
| F-3 | **reachable (counted)** | `topK` out of range — **probe: `GET /rag/stream?query=hello&topK=0`** (the same rejection site: `validate_rag_options`'s `1..=50` bound, `src/store/mod.rs:6899-6903`); `?topK=51` is the same class | **400** | `validation_error` | `text/event-stream` |
| F-4 | **reachable, but NOT a state of `C-2` — it is a state of `C-1`** | `mode=graph` with a **NON-EMPTY** `query` on a not-READY engine | **200** — the readiness gate is skipped for `Graph` (`src/store/mod.rs:6042`) and the outcome is framed (S-1/S-2 applies) | — (S-1/S-2) | `text/event-stream` |
| F-4n | **reachable, but NOT a new state — it IS F-2's state on `C-2`** (F-2's state **plus** an extra `mode=graph` param) | `mode=graph` with an **EMPTY** `query` on a not-READY engine — **the probe the `F-4` reading is easily mis-taken for** | **400** — `validate_rag_options` precedes the mode-specific gate (`src/store/mod.rs:6041` then `:6042`), so the empty query **wins** and the `Graph` skip is never reached | `validation_error` | `text/event-stream` |
| F-4m | **reachable, NOT a `C-2` state — a counted cell of `P-SM-13`.** **The mode-400 renderer's OWN wire cell: its literal is GREEN today (`:120` in the helper; `[PL-COORD]`, the pre-landing spelling was the renderer's own `:128`) and its green after the fix is a PRESERVED-GREEN regression guard — it reddens only under a head-losing extraction; the cell is SPAWN-INDEPENDENT** (the mode gate `:483-490` precedes the provider probe `:491` (`[PL-COORD]`, was `:476-483`/`:484`), so a READY and a provider-free spawn return the same `400`; §7.1 cell 2 drives it for REUSE) | unrecognized/empty/padded `mode` token — **probe: `GET /rag/stream?query=hello&mode=bogus` (the token unrecognized; `resolve_query_mode`'s closed four-token set, `src/wire/query.rs:296-304`, rejects it at the decode ⇒ `sse_decode_error_response`)** | **400** | `validation_error` | `text/event-stream` |
| F-5 | **not reachable** | **THE REST OF THE §11 MAP — UNREACHABLE FROM THIS ROUTE.** The `Err` set this arm can actually receive is **exactly two variants**: `StoreError::ValidationError` (⇒ **400** `validation_error`, from `validate_rag_options` at `src/store/mod.rs:6041`) and `StoreError::EngineUnavailable` (⇒ **503** `engine_unavailable`, from the readiness gate at `:6042-6046`). Every other §11-mapped error from `rag_query` is **framed inside the open `200`** (`:6048-6051` ⇒ S-2), never returned here. | **not reachable** | **not emitted** | `text/event-stream` **if ever reached** |
| F-6 | **not reachable today** | the status term's own `None` fallback (`500`) | **500** (defensive only — **not reachable today**, since `server_status` is total over all 22 variants) | — | `text/event-stream` |

**The counted set is therefore exactly three `C-2` states — F-1, F-2, F-3 — with F-4m the fourth *counted* row of this
table: it is not a state of `C-2` (the response is built by the sibling renderer `sse_decode_error_response`), it is
that renderer's own wire-observable cell, and §14 item 2's "three" is the count of the `C-2` column, not a
contradiction of the table.** ***(ROUND-3 REMAND, 2026-09-27 — the `F-4n` row is
ADDED, not a repair of a finding: the round-2 table's F-4 row asserted a `200` for a shape whose `query` was
unstated, and `?mode=graph` **bare** is the `400` of F-2's own path (the live report measured exactly that:
`docs/specs/engine-transport-auth-live-report.md:319-320` — *"`GET /rag/stream` **with the token** answers
**`400`** … (`query must be non-empty`); with a query string it answers **`503`**"*). Printing both keeps the
`400` from being read as a `200`, and neither is a cell of `C-2`.***)***

***(ROUND-1 TEXT, SUPERSEDED IN PLACE — row F-5 read: *"any other `StoreError` the seam could return … its
§11-mapped status (the arm is **total** over the 22-row map)"*, with the note *"the arm's body is exactly one
frame … its `wire_code()`"*.***)*** **ROUND-2 REMAND, 2026-09-27 (round-1 validity **MUST-FIX** finding 2) — the
false reachability claim, corrected.** **The arm is NOT total over the 22 §11 rows**: `rag_stream`'s `Err` is
produced **only** at `src/store/mod.rs:6041` (`validate_rag_options` ⇒ `ValidationError`/400) and `:6045`
(the readiness gate ⇒ `EngineUnavailable`/503); **the other 20 §11 rows are UNREACHABLE from this route today**
— explicitly including `EmbeddingUnavailable`/503, `VectorIndexUnavailable`/503, `EngineError`/502 and
`PersistenceUnavailable`/503 — **so no TestWriter may derive a 502, an `embedding_unavailable` or a
`vector_index_unavailable` cell from F-5.** The two reachable variants are **F-1** and **F-2/F-3** above; F-5 is
printed as an explicit **negative** so the omission is auditable, and §4.3 row 2's status column is read through
this row. (The §11 map's **totality** is still true of `server_status` itself — `src/server.rs:19-49`, F-6 — and
that is a different claim from the arm's reachability.)

**Fail-states of this arm: NONE** — the arm *is* the route's pre-stream fail-state renderer. Its `debug_assert_eq!`
(`:137` — `[PL-COORD]`, the pre-landing spelling was `:125` — is the sibling renderer's; the arm at `:503-507`, `[PL-COORD]` for `:491-499`, has no assertion) never fires and is not a contract term.
No new panic path is introduced by this clause: the fix changes **only** how the response head is built.

**Signature and return shape (unchanged).** The arm is a `match` arm of the same
`async fn rag_stream_handler(...) -> Response`; it produces its `Response` through the route-local frame renderer
(§4.6) and adds **no** `Result`, **no** `Option`, **no** `?` and **no** error channel.

### 4.3 `C-3` — the route's complete fail-state list, with its media type (the TestWriter's index)

| # | the response | status | media type | frame(s) | moved by this unit? |
| --- | --- | --- | --- | --- | --- |
| 1 | unrecognized/empty/padded `mode` token (pre-stream `Validation` — the decode's outer gate `src/bin/gnosis_server.rs:483-490` (`[PL-COORD]`, was `:476-483`), which precedes `:491` (`[PL-COORD]`, was `:484`)) | **400** | `text/event-stream` | one `error` (`validation_error`) | **not changed in behaviour** (already compliant, `:126-141` (fn item `:131-141`)/literal `:120`; `[PL-COORD]`, was `:119-134`/`:128`) — **but its media type IS pinned by this unit's wire cell `F-4m`/§7.4, because the fix MOVES ITS HEAD INTO THE HELPER (§4.6 alternative 2) and would otherwise be observed by no cell.** **This row is a REACHABLE state of the sibling renderer `sse_decode_error_response`, NOT a `C-2` state** (§4.2's `F-4m` kind cell) — the round-3 NEW-3 mis-reading class must not recur here |
| 2 | pre-stream `StoreError` — **the two reachable states only**: `EngineUnavailable` ⇒ **503** (probe `GET /rag/stream?query=hello`); `ValidationError` ⇒ **400** (probes `GET /rag/stream` bare and `GET /rag/stream?query=hello&topK=0`) (F-1…F-3, §4.2; every other §11 row is unreachable, F-5) | **503** / **400** | `text/event-stream` | one `error` | **YES — `C-2`** |
| 3 | the `200` frame stream (S-1…S-3 of §4.1) | **200** | `text/event-stream` | `result`/`done`, or `error`/`done` — **in that order, exactly two frames** on the hermetic probe | **YES — `C-1`** |
| 4 | token-less / wrongly-tokened request (AUTH layer, **before** the route) | **401** | `application/json` **exactly** (source-pinned, `src/auth.rs:207-214`/`:210`) | none — **no** `data:` | **NO — negative control** |
| 5 | transport failure at the SSE decode (`QueryDecodeError::Transport`) | the transport status | `application/json` | none — not a frame | **NO — the pointer clause, §4.5**; **unreachable today** |
| 6 | wrong verb / unknown path | 405 / 404 | axum's own | none | no (not this route's arm) |
| 7 | **`HEAD /rag/stream`** | axum's auto-answer from the `GET` route (**the handler runs**) | the pinned media type after the fix | none (a `HEAD` body is empty by HTTP) | **NO — not a row of this unit** (§1.2 row 7) — **and the "same head" reading of this row is EXPLICITLY UNASSERTED: see §4.3.1** |

***(ROUND-2 REMAND, 2026-09-27 — rows 2 and 7 corrected/added.***)*** Row 2 no longer prints *"§11-mapped
(**503**/**400**/…)"* as if the whole map were reachable (finding 2), and row 7 names the `HEAD` verb so the
omission is auditable (critique finding 12).

#### 4.3.1 The `HEAD` non-goal, and the ONE clause that makes it auditable (round-3)

**The `HEAD` verb is FROZEN and its "same head" claim is UNASSERTED — explicitly, in this one clause, so the
omission is auditable rather than implied.** ***(ROUND-3 REMAND, 2026-09-27 — round-2 critique finding 13.***)***
The three cells that touch `HEAD` read through this clause and nowhere else: **§1.2 row 7**, **§4.3 row 7** and
**§10 item 7**. What is **asserted**: the route stays registered `get(rag_stream_handler)`
(`src/bin/gnosis_server.rs:971` — `[PL-COORD]`, was `:963`) with **no** method and **no** `MethodRouter` term added, so the verb set is
frozen. What is **NOT asserted by this unit — and must not be read as asserted**: (a) that a `HEAD /rag/stream`
probe returns the pinned media type; (b) that the handler (and its audit append, whose site is
`src/store/mod.rs:6021-6028`) runs at all on a `HEAD`. The behaviour claim in §1.2 row 7 — *"the handler, and its
audit append, runs with the new head on the success path"* — is an **axum `MethodRouter` fact about the
framework**, **not a pinned observation of this unit**: no row of §5, no cell of §7.4 and no §4.3 row asserts it,
and **no landed cell or source-text needle exists that would falsify it**. **A later pass that wants it
falsifiable owes the two clauses it would need — a `HEAD` probe cell asserting the head, and a source-text or
wire witness that the audit append fired — i.e. a new live probe shape, which §1.2 row 7 refuses as scope
growth.** **The `same head` phrase is therefore STRUCK from the auditable claim set and kept only as the
framework's documented behaviour:** §4.3 row 7 now prints *"the pinned media type after the fix"* with the
explicitly-unasserted rider, and §1.2 row 7's *"same head the `GET` cell already pins"* is **the reasoning for
omitting the cell, not a term** (the `GET` cell's head is pinned by `P-IM-49`; nothing about `HEAD` is).

### 4.4 `C-4` — what is FROZEN (each a term a TestWriter may assert as unmoved)

1. Status terms; **body bytes** (both arms); the **frame set** (`event: error` alone for §4.2; the closed
   `result`/`done`/`error` family for §4.1; the `cursor`/`change` family for `/changes`); the **frame family**
   (three labels, `src/wire/sse.rs:15-19`/`:30-36`); the **route set** (`route_bijection()` **21** rows;
   `.route(` **18** calls); the **§11 map** (**22** rows) and the **five** §5.5 transport codes (unchanged, still
   disjoint); the **configuration-read set** (`std::env::var(` **4**; `var_os`/`env!`/`option_env!` **0**;
   `args()` **1**); the **route/endpoint censuses** (`ENGINE_ENDPOINTS` **11**); the **`/changes` media type**
   (`:961-966` — `[PL-COORD]`, was `:953-957`); the **token-less `401`** media type; and the **`P-SM-4`** e2e cells' status-and-body assertions
   (`tests/gnosis_server_e2e.rs:1241-1273`, no header claim anywhere).
2. **The frame contents are frozen as CONSTRUCTIBLE EQUALITIES, and each equality's REQUEST SHAPE and EXPECTED
   PAYLOAD are PRINTED here** — ***(ROUND-2 REMAND, 2026-09-27 — the "byte-identical" prose freeze is replaced by
   computable equalities, round-1 validity finding 5 and critique finding 6; ROUND-3 REMAND, 2026-09-27 — the
   equalities are made BUILDABLE FROM THIS SPEC'S TEXT by pinning the probe and printing the payload, which is
   round-2 validity NEW-6 + round-2 critique finding 2's fix.***)***
   - **§4.2's body** equals `encode_event(&RagChunk::Error(<the StoreError the probe produced>))`
     — `event: error\ndata: {"type":"error","code":"<wire code>","message":"<the variant's own Display>"}\n\n`.
     **`<the StoreError the probe produced>` is pinned per probe:** for the F-1 probe
     (`GET /rag/stream?query=hello`) it is **`StoreError::EngineUnavailable`** (so `code` =
     `"engine_unavailable"`); for the F-2 probe (bare `/rag/stream`) it is
     **`StoreError::ValidationError("query must be non-empty".into())`** (`src/store/mod.rs:6894-6898`) and for the
     F-3 probe (`?query=hello&topK=0`) **`StoreError::ValidationError("topK must be in 1..=50".into())`**
     (`:6899-6903`) — so `code` = `"validation_error"` for both, and the `message` term is each variant's own
     `Display` (which, like the `401` body, is **not** printed here: the equality is on `encode_event`'s **return
     value** for that exact variant, so no message byte needs to be predicted). ***(DOC-REVIEW gate 8, 2026-09-27 —
     this *"not printed"* clause is KEPT and its PIN is unmoved (the equality is over the variant's own `Display`);
     what the doc-review adds is the READING, so the F-1 cell's frame string is buildable from this file's text
     alone: `StoreError::EngineUnavailable`'s `Display` is **`"engine is not ready"`** (the gate-5 `SSW-03` cell
     and the gate-6 live `503` frame both measured it), so the F-1 body is
     `event: error\ndata: {"type":"error","code":"engine_unavailable","message":"engine is not ready"}\n\n`.
     See §19's second doc-review clause; no term, cap or cell moves.***)***
   - **§4.1's body (S-1)** de-frames to **exactly two frames**: frame 1 equals
     `encode_event(&RagChunk::Result(<the PRINTED S-1 payload below>))`, frame 2 equals
     `encode_event(&RagChunk::Done)` — the same two chunks `src/store/mod.rs:6049` pushes for an `Ok` outcome.
   - **§4.1's body (S-2)** de-frames to `encode_event(&RagChunk::Error(StoreError::EmbeddingUnavailable))` then
     `encode_event(&RagChunk::Done)` (`:6050`, on the probe §4.1 pins).
   - **the mode-400 cell's body (F-4m)** equals
     `encode_event(&RagChunk::Error(<the `ValidationError` the `mode` token produced>))` — **status `400`, exactly one
     `content-type: text/event-stream`, one `error` frame then no further frame** (the pre-stream renderer's response
     is a single frame, not a stream: the body closes after it). The variant is pinned by its constructor:
     `resolve_query_mode` returns `StoreError::ValidationError(format!("mode must be flat, graph, vector, or hybrid
     (got {s:?})"))` for `s = "bogus"` (`src/wire/query.rs:296-304`), wrapped by `token(…)` as
     `QueryDecodeError::Validation` (`:166-176`) and framed by `sse_decode_error_response` (`src/bin/gnosis_server.rs:126-141` — `[PL-COORD]`, was `:119-134`).
     **The `message` term is that variant's own `Display`**, so — as with §4.2's cells — no message byte needs to be
     predicted: the equality is on `encode_event`'s return value for that exact variant. ***(ROUND-4 REMAND,
     2026-09-27 — round-3 critique finding 1.***)***

**The PRINTED S-1 payload — the `RagResult` the pinned `GET /rag/stream?query=hello&mode=flat` probe produces on
the §7.1 cell-1 hermetic empty store — assembled term by term (every term's source is named; nothing is guessed):**

```json
{"query":"hello",
 "results":[],
 "engine":"gnosis",
 "citations":[],
 "trace":{"Flat":{"mode":"Flat","engine":"gnosis","top_k":10,"source":"Local"}},
 "blocked_by":null}
```

| term | value | where it comes from |
| --- | --- | --- |
| `query` | `"hello"` | the probe's own param, echoed by `RagResult { query: query.to_string(), … }` (`src/store/mod.rs:6013`) |
| `results`, `citations` | `[]`, `[]` | the **empty** store's lexical leg ranks nothing (`src/store/mod.rs:6970-6975`), and `merged_citations` gets `Vec::new()` from the flat leg (`:6982`) |
| `engine` | `"gnosis"` | the literal at `src/store/mod.rs:6015` |
| `top_k` | `10` | `options.top_k = None` on this probe (no `topK` param) ⇒ `options.top_k.unwrap_or(10) as usize` (`src/store/mod.rs:5943`) ⇒ the trace's `top_k: top_k as u64` (`:6979`) |
| `mode` | `"Flat"` | the probe's `mode=flat` token resolved to `QueryMode::Flat`; `QueryMode` carries **no** `serde(rename_all)` (recorded at `src/bin/gnosis_eval.rs:35`), so it serializes PascalCase |
| `source` | `"Local"` | the literal in the flat leg's trace (`src/store/mod.rs:6980`) |
| `trace` tag | `{"Flat": {…}}` | `RagTrace::Flat(TraceDescriptor { … })` (`src/store/mod.rs:6976-6981`) — serde's externally-tagged enum form |
| `blocked_by` | **`null` — PRESENT, and its value is `null`** | `#[serde(default)] pub blocked_by: Option<Vec<BlockedBy>>` (`src/store/mod.rs:863-864`) — **there is NO `skip_serializing_if` on the field**, so a `None` value serializes as `"blocked_by":null`; on this probe the value IS `None` (the empty-`results` branch of the `results.is_empty() && !blocked_any.is_empty()` arm, `src/store/mod.rs:6006-6010`). **Two landed frozen bodies prove the wire form: `tests/wire_conformance.rs:1079` (`…"trace":{"Flat":{…}},"blocked_by":null}}`) and `tests/blind_u2_query_post_greens.rs:488-489` (*"absent `blocked_by` is present-and-`null`"*).** **The field must be asserted PRESENT with the value `null`; asserting it ABSENT is a cell FAIL.** ***(ROUND-4 REMAND, 2026-09-27 — round-3 validity NEW-1 (= round-2 validity `N-6`/critique `C-2`, which round 3 re-opened on the new text): this row previously read *"`blocked_by` — **ABSENT** … so `skip_serializing_if`-style omission applies — the field must not be asserted present, and asserting it present is a cell **FAIL**"*, which made the printed frame-1 string omit a term the landed serde body emits and left the equality un-GREEN-able.***)*** |
| key names | snake_case (`top_k`, `blocked_by`, `document_id`) | `RagResult`/`TraceDescriptor`/`Source` carry **no** `rename_all` (the four types at `src/store/mod.rs:857-865`, `:813-818`, `:769-773`) |
| key ORDER | declaration order, so `blocked_by` is the **last** key of the `RagResult` object | serde's derived `Serialize` writes fields in declaration order (`src/store/mod.rs:857-865`), and the landed frozen body has `blocked_by` last (`tests/wire_conformance.rs:1079`) — **the equality is on the frame STRING, so the order is a term; a re-ordered object is a cell FAIL** |

**The `data:` line of frame 1 is therefore
`{"type":"result","result":<the object above>}`** — the canonical chunk payload of
`src/wire/codecs.rs:48-58` (`RagChunk::Result(r) => {"type":"result","result": r}`) — **and frame 1's exact
string is
`event: result\ndata: {"type":"result","result":{"query":"hello","results":[],"engine":"gnosis","citations":[],"trace":{"Flat":{"mode":"Flat","engine":"gnosis","top_k":10,"source":"Local"}},"blocked_by":null}}\n\n`,
frame 2's is `event: done\ndata: {"type":"done"}\n\n` (`src/wire/sse.rs:40-44` + `src/wire/codecs.rs:51`).**
**The assertion form is the EQUALITY (equality on the frame string equals equality on the payload JSON with
`serde_json::Value`), and it is the frames — not the whole de-chunked body — that carry it**, so a chunk
boundary between the two frames is not a counterexample (§7.4's de-chunk term).

**Both sides of each equality are computable from this spec's text alone** (the codec's signature is
`fn(&RagChunk) -> String`, `src/wire/sse.rs:40`): the left side from the printed `RagResult` term table, the
right side from the probe's own frames. **A DIFFERENTIAL FORM IS NOT OWED AND IS NOT DECLARED** — the spec does
**not** require driving the store's own leg, so **no harness step exists for one**; the alternative (asserting
against the store's in-process answer) is **not** this unit's assertion and is **not** printed as an option
(round-2 validity NEW-6's second alternative, considered and NOT taken, because a differential would need a
second unpinned request shape and would make the cell pass even if the store's leg itself moved).
**Three serialization conventions are disclosed as the equality's residual risk** — the `QueryMode` PascalCase
spelling, the `blocked_by` **present-`null`** term (§4.4 term 2's own row) and the **declaration order of the keys** —
and each is anchored to landed source above; **if a later unit moves
either, the equality is RE-DERIVED against the printed term table (a one-line change), not silently re-pinned.**
***(ROUND-4 REMAND, 2026-09-27 — round-3 validity NEW-1's third limb: the middle convention previously read *"the
`blocked_by` omission"*, which the landed serde body contradicts.***)***

### 4.5 `C-5` — the `Transport(_)` POINTER clause (**not** a ruling; no decision row)

**The unframeable-failure branch stays `application/json` and the arm is KEPT.**

1. **The branch's shape, unchanged:** `QueryDecodeError::Transport(e) => decode_error_response(&e)`
   (`src/bin/gnosis_server.rs:133` — `[PL-COORD]`, was `:121` → `:81-94`, header `:90` ⇒ `application/json` exactly). It is licensed **twice
   in landed text**: the bin comment *"A transport failure has no SSE frame form, so it falls back to the shared
   JSON renderer"* (`:129-130`; `[PL-COORD]`, the pre-landing doc-comment spelling was `:112-116`) and the contract carve-out *"the JSON body applies to the SSE handler's
   transport-failure fallback **only, where no frame can be formed**"* (`engine-wire-contract.md:1181-1185`;
   `p2:1587-1589`). This unit **must not** stamp `text/event-stream` there: doing so would contradict two live
   clauses **and** §3.4's `401`-with-no-SSE clause.
2. **The branch is unreachable today, and that is why the pointer exists rather than a test:** the SSE decode
   constructs **only** `QueryDecodeError::Validation` (`src/wire/query.rs:151-162`, `token` at `:166-176`); every
   `Transport` constructor lives in `decode_query_post` (`:74`, `:79`, `:84`). It is a **pinned defensive path**;
   **deleting the arm would delete live contract text**.
3. **THE GUARD'S LIMIT, stated so no later reader takes this pointer as machine-enforced** — ***(ROUND-2 REMAND,
   2026-09-27 — round-1 critique finding 13.***)***: **a live probe is impossible until a `Transport` constructor
   exists on the SSE decode path.** Nothing at the wire can exercise this arm today: `decode_query_sse` cannot
   produce a `Transport` variant (`src/wire/query.rs:151-162`), so the branch's `application/json` is **never
   observable from a spawned bin**. Its **only** guard is the source-text witness inside `P-SM-13` (§4.5 item 4,
   §5.1) — a **shape** check, not a behavioural green. **A later reader must not read "kept and witnessed" as
   "asserted at the wire";** the wire-level assertion becomes possible only when a `Transport` constructor lands
   on this path, and §12 item 2 is the trigger that closes it.
4. **The clause is witnessed, not asserted at the wire** (the branch is unreachable): its witness is the
   **source-text sub-checks inside `P-SM-13`** (§5.1) — **the `Transport` match-arm BODY, region = the arm's own
   expression text, is the single expression `decode_error_response(&e)`, and its comment-stripped text carries no
   `text/event-stream` literal**. ***(ROUND-1 TEXT, SUPERSEDED IN PLACE: this item read *"the arm that is
   unreachable today (`C-5`) still routes to the shared JSON renderer and **carries no SSE literal**"*.***)***
   **ROUND-2 REMAND, 2026-09-27 — round-1 validity finding 3 and critique finding 5:** the parent function
   `sse_decode_error_response` (`:126-141` — `[PL-COORD]`, was `:119-134`) **does** carry the literal at `:120` (in the helper it now calls; the pre-landing spelling was its own `Validation`-arm tuple entry at `:128`) and is
   **re-shaped** by §4.6 to call the helper — so *"the arm"* must mean the **`QueryDecodeError::Transport(e) =>
   decode_error_response(&e)` match-arm body** (`:133` — `[PL-COORD]`, was `:121`), **not the function**; **the witness's own region is the
   arm's body only, and the sibling arm's literal is not a counterexample.** The *absence* half alone is
   **insufficient** — a `Transport` arm rewritten to return its own `(status, [(CONTENT_TYPE,
   "text/event-stream")], body)` carries no literal at all (a literal in a helper it never calls) and would pass
   an absence-only check — which is why the witness's **first** term is the **positive** form (§5.1). That is a
   *rule already true today*, not a change, which is why it is **not** a register row of its own (stage 4 §5.2).
   ***(ROUND-4 REMAND, 2026-09-27 — round-3 validity NOTE-7: the region was described as *"brace-matched from the
   arm's `=>` to the arm's closing brace"*, which does not describe the **landed** arm — `QueryDecodeError::Transport(e)
   => decode_error_response(&e)` at `src/bin/gnosis_server.rs:133` (`[PL-COORD]`, was `:121`) is **BRACE-LESS**, so a literal brace-match runs to
   the enclosing `match`'s `}` at `:140` (`[PL-COORD]`, was `:133`) and swallows the sibling `Validation` arm's literal at `:120` (`[PL-COORD]`; on the landed tree the sibling arm's head comes from the helper, its own tuple no longer carrying a literal), destroying the
   exclusion the same sentence states. **The region for a brace-less arm is THE ARM'S OWN EXPRESSION TEXT** — the text
   from the arm's `=>` up to (and excluding) the delimiter that ends that arm in its `match` (here the `,` at the end
   of `:133`); for a BRACED arm the region is the brace-matched body, as before; and the two spellings are one rule
   ("the arm's own text only"), not two.***)***

### 4.6 `C-6` — the pattern choice (a **spec decision**, stated with its reason)

Two shapes are lawful and both stay inside the §3.2 carve-out:

- **Alternative 1 (the minimum):** two explicit inline edits — the literal at the success arm, the literal at the
  pre-stream `StoreError` arm. Smallest diff; two response-construction sites for SSE failures where the route
  needs three; **nothing prevents a future fourth arm from re-introducing the drift**.
- **Alternative 2 (CHOSEN — a route-local frame renderer):** extract the `:118-123` tuple shape once, as a (`[PL-COORD]` — that is the landed helper's own tuple; the pre-landing spelling of this shape was the renderer's `:126-131`)
  **`[[bin]]`-private** helper, and use it for the pre-stream `StoreError` arm and for the existing pre-stream
  `Validation` renderer; the success arm keeps the inline builder idiom (§4.1), because a stream body cannot be
  absorbed by a frame-shaped helper — so the consolidation is **partial and disclosed**.

**Decision: alternative 2, with the helper pinned as**

```rust
/// §5.4's F-2 pin — the ONE route-local SSE frame response: status + the pinned
/// media type, exactly, no `charset`. Never used for the transport-failure
/// fallback (that branch has no frame form: `:117-121`).
fn sse_frame_response(status: u16, frame: String) -> Response
```

***(PROOFREADER gate, 2026-09-27 — MEASURED SOURCE-COMMENT DRIFT, reported here because the quote above is verbatim: the landed helper's doc comment carries `:117-121` as the citation for the transport-failure fallback, and on the landed tree that citation resolves to **the helper's own signature and body** (the fallback it names is the renderer's `Transport` arm at `:133`, inside `:126-141`). The SPEC is consistent with the code (it quotes the comment as landed); the **source comment's own coordinate is stale** — a `src/` finding for the supervisor, not a doc edit this role may make.***)***

**The helper's body and return shape are pinned, and so is the retained assertion's home** — ***(ROUND-2
REMAND, 2026-09-27 — round-1 critique finding 11.***)***:

- **One return shape, no branches of its own:** the helper's body is **exactly the extracted tuple** (`:118-123` on the landed tree; `[PL-COORD]`, the pre-landing spelling of the shape was the renderer's `:126-131`) —
  `(StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
  [(header::CONTENT_TYPE, "text/event-stream")], frame).into_response()` — a **single tail expression**, with
  **no** `Result`, **no** `Option`, **no** `?`, **no** `match`, **no** early return and **no** second response
  shape. Both callers render through that one shape; the caller therefore adds no head of its own.
- **The retained `debug_assert_eq!(code, "validation_error")` stays in the CALLER** — i.e. inside
  `sse_decode_error_response`'s `Validation` arm (`src/bin/gnosis_server.rs:137` — `[PL-COORD]`, was `:125`), **beside the `server_status`
  read that produces `code`** (`:135` — `[PL-COORD]`, was `:123`) and **before** the helper call — and it does **not** move into the helper
  (the helper takes no `code` and holds no map knowledge). It remains a **debug-only** assertion, **not** a
  contract term (§4.2).
- The helper is **`[[bin]]`-private** ⇒ no `cargo test` target can call it, so the register layer stays
  **behavioural** (§5.1 note 2, §11.1).

**Reasons (each a fact, not a preference):** (i) it names the route's frame-response rule **once**, so a later arm
inherits it instead of repeating it; (ii) it is **free of name-coupling** — a sweep of `tests/` finds **no** hit for
`sse_decode_error_response`, `rag_stream_handler` or `decode_error_response` as source-text needles, so either
shape reddens nothing by name; (iii) it is **`[[bin]]`-private**, so no `cargo test` target can call it and the
unit's register layer must stay **behavioural** (§5.1 note 2, §11.1); (iv) it makes the bin source-text witness
(`P-TP-11`) invariant-shaped rather than count-shaped (§5.1, §8).

**Refused alternatives (architecture, not effort — stage 3's alternatives 3–5, confirmed at stage 4):** a
**router/route-level response-mapping layer** (over-applies: it cannot see the one branch that must stay JSON, and
it risks the AUTH `401` and `/changes`' pre-head refusal — the drift moves out of sight rather than closing);
**a lib-level renderer** (would require `axum` in the engine lib, against `docs/decisions.md:125`'s *"the axum
framework scoped to the bin"*); **a custom `Query` extractor** (the target type is infallible ⇒ no rejection
exists to render, and rendering one would need a **sixth** transport spelling in a five-variant closed domain).

### 4.7 `C-7` — the fix's blast radius on response construction: exactly two sites

The unit changes **two** response-construction sites, both inside `rag_stream_handler`'s item region. It changes
**no** item outside that region except by adding the one helper of §4.6 (which is a new item, not an edit). The
`mode`-400 renderer's **behaviour is unchanged** (status + body bytes); under alternative 2 its **body** is
re-shaped into a call to the helper — the one line-level edit outside the two arms, and one the source-text witness
tolerates by construction (it asserts an invariant, never a count).

### 4.8 `C-8` — the ordering and precedence rules the fix must not disturb

- The **decode** precedes the engine call: `decode_query_request(QueryPath::Sse, …)` at `:483-490` (`[PL-COORD]`, was `:476-483`) renders the
  `mode` failure through `sse_decode_error_response` **before** `store.rag_stream` is reached. **A `mode` failure
  therefore never reaches `C-2`** — it is §4.3 row 1's path.
- The **readiness gate precedes every leg check** inside the store (`src/store/mod.rs:6041`, `:6042-6046`): a
  `ValidationError` from `validate_rag_options` wins over the readiness gate, which is why §4.2's F-2/F-3 read
  **400**, not 503, on a not-READY engine.
- `mode=graph` **skips** the readiness gate (`:6042`), so a not-READY graph probe with a **non-empty `query`**
  opens a `200` (§4.2 F-4) — while the same `mode=graph` probe with an **empty `query`** is §4.2 F-4n's `400`
  (`validate_rag_options` at `:6041` precedes the mode-specific gate at `:6042`); **neither is a cell of this
  unit** ***(ROUND-3 REMAND, 2026-09-27).***
- This unit adds **no** ordering term, **no** precedence term and **no** new gate.
- **The `Err` set's two members are the only reachable ones** (§4.2 F-5): the ordering above is what makes the
  reachable set exactly `{ValidationError, EngineUnavailable}` — a TestWriter derives **no** other status here.

### 4.9 `C-9` — the touched functions' signatures and return shapes (the complete list)

| fn | signature (unchanged unless marked) | returns / throws |
| --- | --- | --- |
| `rag_stream_handler` | `async fn(State<Arc<Store>>, Query<HashMap<String,String>>) -> Response` (`:472-475`; `[PL-COORD]`, was `:465-468`) | infallible `Response`; never panics; both arms are `match` arms |
| `sse_decode_error_response` | `fn(QueryDecodeError) -> Response` (`:126-141`, fn item `:131-141`; `[PL-COORD]`, was `:119-134`) | infallible; its `Validation` arm is **re-shaped** to call the helper (§4.6) **and keeps the `debug_assert_eq!` at `:137`** (`[PL-COORD]`, was `:125`); its `Transport` arm is **kept** (§4.5) |
| **`sse_frame_response`** (NEW, `[[bin]]`-private) | `fn(u16, String) -> Response` (`:114-124`; fn item `:117-124`) | infallible; **one** tail-expression return shape (the extracted tuple `:118-123`; `[PL-COORD]`, the shape's pre-landing spelling was `:126-131`); total over `u16` (`StatusCode::from_u16(..).unwrap_or(INTERNAL_SERVER_ERROR)`); carries `text/event-stream` exactly; **not test-visible** |
| `decode_error_response` | `fn(&DecodeError) -> Response` (`:81-94`, **unmoved**) | infallible; `application/json`; **not used by this unit's two arms** |
| `changes_feed_handler` | `async fn(State<Arc<Store>>) -> Response` (`:896-966`; `[PL-COORD]`, was `:888-958`) | infallible; **unmoved** — the idiom's source |
| `list_wiki_nodes_handler` / `list_wiki_edges_handler` | `async fn(State<Arc<Store>>, Path<String>, Query<HashMap<String,String>>) -> Response` (`:716-722`, `:726-732`; `[PL-COORD]`, was `:708-714`, `:718-724`) | infallible; JSON page objects; **unmoved** (§9.2) |
| `paged_read` | `async fn(&Store, String, HashMap<String,String>, bool) -> Response` (`:742-747`; `[PL-COORD]`, was `:734-739`) | infallible; **unmoved** |
| `decode_query_request` | `fn(QueryPath, &Envelope, SseParams<'_>) -> Result<(String, RagQueryOptions), QueryDecodeError>` (`src/wire/query.rs:58-67`) | **unmoved**; on `QueryPath::Sse` it delegates to `decode_query_sse` |
| `decode_query_sse` | `fn(SseParams<'_>) -> Result<(String, RagQueryOptions), QueryDecodeError>` (`:151-162`) | **unmoved**; constructs **only** `Validation` (via `token`, `:166-176`) |
| `QueryDecodeError` | `enum { Transport(DecodeError), Validation(StoreError) }` (`:49-53`) | **unmoved**; still two variants |
| `server_status` | `fn(&StoreError) -> Option<(u16, &'static str)>` (`src/server.rs:19-49`) | **unmoved**; total over the 22 variants |
| `encode_event` | `fn(&RagChunk) -> String` (`src/wire/sse.rs:40-44`) | **unmoved**; pure; never panics |
| `RagStore::rag_stream` | `fn(&self, &str, &RagQueryOptions) -> impl Future<Output = Result<RagStream, StoreError>> + Send` (`src/store/mod.rs:1844-1848`; impl `:6032-6053`) | **unmoved**; `RagStream = Pin<Box<dyn Stream<Item = RagChunk> + Send>>` (`:879`); its `Err` set is `{ValidationError, EngineUnavailable}` (§4.2 F-5) |
| `unauthenticated_response` | `fn() -> Response` (`src/auth.rs:207-214`) | **unmoved**; `application/json` exactly (literal `:210`) |
| `route_bijection` | `fn() -> &'static [(&'static str, &'static str)]` (`src/server.rs:86-119`) | **unmoved**; 21 rows |
| `router` | `fn(Arc<Store>) -> Router` (`src/bin/gnosis_server.rs:968-999`; `[PL-COORD]`, was `:960-991`) | **unmoved**; 18 `.route(` calls (`:970-997` on the landed tree); the `SSE route` row is `get(rag_stream_handler)` (`:971`; `[PL-COORD]`, was `:963`) |

### 4.10 `C-10` — the throw/panic discipline (a TestWriter-assertable negative)

The unit introduces **no** `panic!`, **no** `unwrap()` on request-derived data, **no** `expect`, **no** `?` on a
new fallible call, **no** new error variant, **no** new `Result`/`Option` and **no** signature change anywhere in
the touched set. The only fallbacks are the pre-existing defensive terms (§4.9). **A response-arm edit may not
introduce a new panic path** — this is a term of `P-TP-11`'s limb set (a source-text negative over the handler's
item region).

---

## 5. The typed Property register (§5.x) — 3 rows, the unit's own layer

**Home:** this file (**`docs/specs/sse-response-surface.md` §5**), **not** `p2`'s layer — the
`A1`/`A2`/`U4`/`durable-store-spec.md`/`AUTH` precedent (a unit register beside the unit contract). **The ids are
the ids stage 4 verified free and reserved:** **`P-IM-49`**, **`P-SM-13`**, **`P-TP-11`** — the block after the
highest ids in use (`P-IM-48`/`P-SM-12`/`P-TP-10`, `docs/specs/engine-transport-auth-spec.md:1787`, whose own
sweep at `:1789-1793` recorded the block free). **No `p2` register row is claimed** and no `p2` row moves: `p2`'s
§9.5.1 layer stands at **`310 ≤ 400`** with the p2-side total **`1192` = `400 + 127 + 355 + 310`**
(`p2:4506`, `:2762`, `:4457`), because the `P-2` rider is **prose only** (§9). **No `F-` row, no §6/FS-n row, no
fourth kind.**

### 5.1 The register

| id | kind | invariant (falsifiable) | trigger / evaluator | `strat:` | tag | cap |
| --- | --- | --- | --- | --- | --- | --- |
| **`P-IM-49`** | IM | **The `/rag/stream` SUCCESS path answers `200` with `Content-Type: text/event-stream` EXACTLY ONCE (no `charset` parameter, and no second `content-type` value — a `charset`-carrying value or a duplicate pair FAILS) and the pinned frame SEQUENCE, unchanged in bytes.** ∀ of the states **S-1 and S-2** (§4.1 — **both probed, each with its own pinned request shape, so neither can be silently skipped**): status `200`; the head carries **exactly one** `content-type` field (the single-value read, §7.1/§7.5) whose value **equals** `text/event-stream`; the **de-chunked** body is **non-empty** and its frames are: **frame 1 the `result` frame and frame 2 the `done` frame** for **S-1** (`GET /rag/stream?query=hello&mode=flat` on the §7.1 cell-1 stub ⇒ frame 1 equals the **PRINTED** payload of §4.4 term 2) / **frame 1 the `error` frame and frame 2 the `done` frame** for **S-2** (`GET /rag/stream?query=hello&mode=vector` on the delayed-embed stub ⇒ frame 1's `code` = `embedding_unavailable`) — **exactly two frames, in that order**, each `event:` label drawn from the closed three-label family; frame contents equal the `encode_event` outputs of §4.4 term 2. **An arm that sets the header but drops or reorders a frame (e.g. emits only `done`) FAILS this row.** **The S-1 probe makes NO `embed` call** (the hermeticity control, pinned as an **ABSOLUTE** on the copied stub's call counter — the counter's `== 0` reading after the S-1 probe, with its pre-probe baseline recorded, §7.1/§7.4/§7.5). | **live (assembled layer)**: a spawned bin with a **hermetic stub provider** (§7.1 cell 1) and the **two pinned probes above** — the header is read from the response head **once per name**, the frames from the **de-chunked** body | `strat:sse-success-media-type` | `SSEPIM49` | **15** |
| **`P-SM-13`** | SM | **The pre-stream `StoreError` arm renders the pinned `error` frame under its §11-mapped status AND the same media type — and the route's OTHER media types are unmoved.** ∀ of the reachable states **F-1/F-2/F-3** (§4.2 — **each with its pinned request shape**: `?query=hello` ⇒ **503**; bare `/rag/stream` ⇒ **400**; `?query=hello&topK=0` ⇒ **400**): the status is the reachable one (**503** `engine_unavailable`; **400** `validation_error`); the head carries **exactly one** `content-type` field whose value **equals** `text/event-stream`; the body is **exactly one** `error` frame with `code` equal to the arm's wire code, equal to `encode_event(&RagChunk::Error(<that probe's own StoreError>))`'s output (§4.2 term 3 / §4.4 term 2 — a **constructible equality**, not a pre-fix comparison); **AND the sibling pre-stream renderer's own cell (`F-4m`, the mode-400 path the fix MOVES into the helper)**: **probe `GET /rag/stream?query=hello&mode=bogus`** ⇒ **status `400`**, the head carries **exactly one** `content-type` whose value **equals** `text/event-stream`, and the body is the single `error` frame with `code == "validation_error"` equal to `encode_event(&RagChunk::Error(<that probe's `ValidationError`>))`'s output (§4.4 term 2's F-4m bullet) — **this term is the ONLY wire witness of the third `encode_event` site after the extraction (§4.6 alternative 2 re-shapes exactly that arm's head), so it may not be skipped; and it is a PRESERVED-GREEN guard, not a red term** (the literal is GREEN today at `src/bin/gnosis_server.rs:120` — the helper's tuple entry; the pre-landing spelling was the renderer's own entry at `:128` — and on the landed tree it is likewise GREEN after the fix; the term reddens only under a head-losing extraction, and the probe is **SPAWN-INDEPENDENT** — the mode gate `:483-490` precedes the provider probe `:491` (`[PL-COORD]`, was `:476-483`/`:484`), so cell 2's spawn is used for REUSE, not requirement); **and**, as negative controls on the same spawns (each carrying the request shape §7.4 pins), `/changes` still answers `200` + exactly one `content-type: text/event-stream` **with its cursor-first frame**, and a **token-less** `/rag/stream` still answers `401` + exactly one `content-type: application/json` with **no** `data:`; **and**, as the pointer's witness, the **`QueryDecodeError::Transport(e) => decode_error_response(&e)` match-arm body** (`src/bin/gnosis_server.rs:121`, **arm-scoped: for this BRACE-LESS arm the region is the arm's own expression text, §4.5 item 4**) **IS** that call — its comment-stripped text contains `decode_error_response(&e)` **and** carries no `text/event-stream` literal (positive form first; §4.5 item 4). | **live (provider-free spawn)** for the route's own states — **including the F-4m mode-400 cell**; **source-text, arm-scoped** for the pointer's witness (`src/bin/gnosis_server.rs:121`) | `strat:sse-pre-stream-error-media-type` | `SSEPSM13` | **20** |
| **`P-TP-11`** | TP | **Every SSE response-construction site in the bin carries the pinned media type, and it is the route's OWN construction — never a post-hoc stamp. (Invariant, NOT a count.)** All limbs read **COMMENT-STRIPPED** bin text (the house instrument, `strip_comments`, `tests/blind_auth_transport_greens.rs:113`/`:230-232`), so a doc comment can neither satisfy nor falsify a limb. Limb 1 (**minimum-one-in-handler**): the item region of `async fn rag_stream_handler(` contains **≥ 1** `"text/event-stream"` literal **after comment stripping**. Limb 2 (**no-unheadered-SSE-construction**): for **every** `encode_event(` call site **in the bin** — **the site set is the three-row table of §5.1 limb 2 item 1, located by SYMBOL (its fn item plus its match arm), never by line number** — the site's **anchored region** (§5.1 limb 2 item 2, one symbol anchor per site, **read in the comment-stripped text**) **BINDS** the `"text/event-stream"` literal (or a call to an `sse_`-prefixed frame renderer defined in the same bin) **to the expression that builds that arm's response** (§5.1 limb 2 item 3's predicate: the predicate is a *binding* test, so a sibling statement merely CONTAINING the literal does not satisfy it). Limb 3 (**not a stamp**): the `fn router(` item region contains **no** `text/event-stream` literal and no `header(` call. | **source-text (shape only)**: a bin witness over **three symbol-anchored regions** (§5.1 limb 2 items 1–2 — the region is re-located by anchor if line numbers drift; the printed `file:line` ranges are convenience only), in the instrument family `props_auth`'s sweeps already use; **terms = 5 cases** (limb 1 = 1 case; limb 2 = **3** cases, one per site — the counting convention's *"a row that wants `N` sites counted individually must print `N` cases"* allowance; limb 3 = 1 case) — limbs 2 and 3 at the two drifted arms (**RED today**) vs limb 2 at the `Validation` arm and limb 3 (**GREEN today**): see §5.1 limb 2 item 4 for the per-site reading | `strat:sse-response-construction-witness` | `SSEPTP11` | **12** |

**§5.1 limb-2's pinned SITE SET, its SYMBOL ANCHORS and its BINDING PREDICATE (round 4: an ANCHOR, not a coordinate
list; round 5: `E` is the arm's TAIL EXPRESSION, and site 3's helper call IS `E`).** ***(ROUND-5 REMAND, 2026-09-27 —
round-4 critique finding 1: the round-4 heading read *"round 4: an ANCHOR, not a coordinate list"* and item 3 defined
`E` as the maximal expression whose last token is `.into_response()`; item 3's definition is corrected above (see the
`DISAMBIGUATOR` clause) and the round-4 spelling is kept in the item's own dated note.***)*** ***(ROUND-1 TEXT, SUPERSEDED IN PLACE: limb 2 read *"for every occurrence of `encode_event(` inside that item
region, the enclosing construction window (the `props_auth` seal-sweep window family: opened at the enclosing
construction, closed at the first line whose trimmed text begins with `)` or is `}`, capped at 12 lines) contains
the literal or a call to an `sse_`-prefixed frame renderer defined in the same bin."***)*** ***(ROUND-2 TEXT,
SUPERSEDED IN PLACE: the round-2 wording read *"**The window** for a site is the enclosing response construction,
plus the response built from it: it **opens** at the line containing `encode_event(`, **extends to the end of the
statement/arm that consumes the value**, and **closes at the end of the brace-matched block that builds the
response from it** (the block opened by the arm/`{` surrounding the construction) — capped at 12 lines"* — a
**closer rule**, undefined wherever a closure intervenes (the success site's call sits inside
`stream.map(|chunk| { … })`, `src/bin/gnosis_server.rs:486-488`, whose block contains no literal), so it graded
the limb RED after the fix. Round-2 validity NEW-1 + round-2 critique finding 1.***)*** **ROUND-3 REMAND,
2026-09-27 — the heuristic is replaced by the two printed lists below: the evaluator is a LIST OF `file:line`
WINDOWS with a per-site predicate, and the closure case is settled by naming the block that CONSUMES the
construction, not by brace matching.** ***(ROUND-3 TEXT, SUPERSEDED IN PLACE — the two printed lists (a `file:line`
site census and a `file:line` window per site) and the whole-window text predicate are REPLACED this round by the
symbol anchors and the binding predicate of items 1–3 below. The replacement is round-3 validity NEW-2, round-3
validity NOTE-7 and round-3 critique findings 1–3's fix, and its reason is that the printed form cannot survive the
fix this file pins: (a) §4.6's helper is a **new item inserted above** `rag_stream_handler`, so every printed range
below `sse_decode_error_response` shifts (at the pinned doc-comment + signature + body size, ~22 lines); (b) the
printed window for the success arm ends before the `.header(…)` line the fix ADDS, so limb 2 would still read RED
*after* a correct fix; and (c) at the already-compliant `Validation` arm a whole-window text test is the ONLY guard
and is satisfied by a sibling statement (`let _pin = "text/event-stream";`) that heads no response at all. **The
printed `file:line` ranges are RETAINED below as CONVENIENCE ONLY — the evaluator must re-locate each region by its
anchor (item 2) and must not treat a printed range as the region.***)***

1. **The site set (PRINTED — every `encode_event(` call site in the bin, after comment stripping; `grep
   'encode_event(' src/` reproduces it exactly).** **Each row carries its own ANCHOR (item 2): the site is located
   by the anchor, and the `file:line` column is the coordinate that anchor resolves to on the tree this pass read.**

   | # | site (`file:line`, convenience) | what it is | its **ANCHOR** (the symbol that OWNS it) — the region is this, re-located by text, never by number |
   | --- | --- | --- | --- |
   | 1 | `src/bin/gnosis_server.rs:136` (`[PL-COORD]`, was `:124`) | `sse_decode_error_response`'s **`QueryDecodeError::Validation(e)`** arm — the **already-compliant** mode-400 renderer | the **`Validation(e)` arm of the `match` inside `fn sse_decode_error_response`** (landed `:134-139`; pre-landing `:122-132`) |
   | 2 | `src/bin/gnosis_server.rs:494` (`[PL-COORD]`, was `:487`) | `rag_stream_handler`'s **`Ok(stream)`** arm, inside the `stream.map(|chunk| { … })` **closure** | the **`Ok(stream)` arm of the `match` inside `fn rag_stream_handler`** (landed `:492-502`; the closure `:493-495` is *inside* it; pre-landing `:485-490` / `:486-488`) |
   | 3 | `src/bin/gnosis_server.rs:505` (`[PL-COORD]`, was `:493`) | `rag_stream_handler`'s **`Err(e)`** arm | the **`Err(e)` arm of the same `match`** (landed `:503-507`; pre-landing `:491-499`) |

   **Two nearby lines are NOT call sites and are not priced:** `src/wire/sse.rs:40` is `encode_event`'s own
   **definition** (the round-1 finding's `:40` reading, and the bin's `:52` is the
   `use gnosis::wire::sse::encode_event;` **import**). **The site set is THREE, not two:**
   ***(ROUND-2 TEXT, SUPERSEDED IN PLACE: the round-2 census printed *"Today there are **two**
   (`src/bin/gnosis_server.rs:487` and `:493`)"*** — that count is wrong, and it made the limb's "RED today"
   claim false at `:124`: round-2 validity NEW-1(a).)***
2. **The ANCHOR of each site (the evaluator's location rule — a symbol, never a line).** The evaluator locates a
   site's region in two anchor steps over the **comment-stripped** text (`strip_comments`,
   `tests/blind_auth_transport_greens.rs:113`; the comment-stripping rule is round-1 critique finding 14's, and every
   limb of this row reads through it), and **it re-locates the region by these anchors whenever line numbers drift —
   the printed ranges of item 1 are convenience, and a row that resolves them as literal coordinates is a WRONG
   INSTRUMENT, not a finding**:

   - **Step 1 — the fn item.** Find the item whose head is `fn sse_decode_error_response(` (site 1) or
     `fn rag_stream_handler(` (sites 2 and 3); the fn item's own text runs from that head to the end of its
     brace-matched body.
   - **Step 2 — the match arm.** Inside that item text, find the `match` arm whose head is the pattern named in
     item 1's anchor column — **`QueryDecodeError::Validation(e) =>`**, **`Ok(stream) =>`**, **`Err(e) =>`** — and
     take **THE ARM'S OWN TEXT** as the region. **The arm-body region is delimited by the arm's own shape, and the
     two shapes are one rule ("the arm's own text only"):**
     - a **BRACED** arm (all three sites today): the region is the arm's head through the **brace-matched** body that
       follows it;
     - a **BRACE-LESS** arm (the `Transport(e) => decode_error_response(&e)` arm at `:133` (`[PL-COORD]`, was `:121`), §4.5 item 4's pointer
       witness): the region is the **arm's own expression text**, from its `=>` up to (and excluding) the delimiter
       that ends that arm inside its `match` (the `,`).
   - **Why the arm, not the closure:** at site 2 the `encode_event(` call sits inside `stream.map(|chunk| { … })`
     (`:486-488`), a block that returns a **`Bytes`** value, **not a response**. The response is built by the arm
     body that **contains** that closure, so the arm body is the region. This is the round-3 closure ruling, now
     expressed as an anchor rather than as a line range.
   - **MULTIPLE MATCHING ARM HEADS ARE RESOLVED BY TAKING THE OUTERMOST ONE, and this is part of the anchor rule,
     not a reader's judgement:** a site's arm head may occur more than once inside its fn item — in the landed tree
     `Err(e) =>` occurs at `src/bin/gnosis_server.rs:489` (`[PL-COORD]`, was `:477`) **inside site 2's own arm body** (the decode's early
     return) as well as at `:503` (`[PL-COORD]`, was `:491`) (site 3's real arm), so a bare-head matcher resolves site 3 to a two-word
     expression, `E` comes out EMPTY, and the row's RED would be an **instrument artefact rather than a finding**.
     **The evaluator therefore takes the LAST (= outermost) matching arm head in the item**, and an arm that
     resolves to an empty (or non-expression) `E` is a **REPORTED FAILURE of the instrument**, never a silent RED.
     ***(ROUND-7 REMAND, 2026-09-27 — spec gap reported by the RED-stage TestWriter, whose target resolved site 3 by
     anchoring on the arm head PLUS its first body line (`Err(e) => {`, unique in the item); this clause makes that
     disambiguation normative so the instrument cannot produce a false RED.***)***
   - **The 12-line cap survives as a CAP, not as a delimiter:** on the LANDED tree the three arm regions read `:134-139` = 6, `:492-502` = 11 and `:503-507` = 5 lines (`[PL-COORD]`; the tree this file was authored against read `:122-132` = 11, `:485-490` = 6, `:491-499` = 9) on the
     tree this pass read, so **all three arm regions are ≤ 12 lines as printed**; a later edit that grows an arm
     region past 12 lines is a **row failure to be reported**, not a licence to re-derive the region and not a
     delimiter. **No brace counting, no nearest-`{` heuristic and no `props_auth`-seal rule is part of the
     evaluator** (`tests/props_auth.rs:2331-2337`'s `l.trim() == "}"`-closer stays where it belongs — in the
     **seal sweep** §8.1 cites, unmoved by this unit) — **the ONE brace-match the evaluator performs is the arm's own
     body match of the anchor step above, which is what `props_auth.rs:2294-2342` already does for its four seam
     calls.**
3. **The limb's per-site predicate (one term per site, and the predicate BINDS rather than CONTAINS) — the
   counter-control is stated with it, because a CONTAINS test is satisfied by a sibling statement.** Let
   `R` be the site's anchored region (item 2), `T = strip_comments(R).to_string()`, and
   `E` = **the arm's response-producing expression** — **the tail expression of `R`**: for a **BRACED** arm (all
   three sites) the **tail expression of the arm's brace-matched block** (i.e. the arm body's final expression, the
   one whose value IS the arm's value); for a **BRACE-LESS** arm (the `Transport` arm, §4.5 item 4's pointer witness)
   **`R`'s own expression text**, which is that arm's whole body. **`.into_response()` is a DISAMBIGUATOR among
   candidate expressions WHEN PRESENT, never a requirement for `E` to exist** — where exactly one candidate is a
   response producer, `.into_response()` decides nothing and none is needed; where several candidates are present
   (e.g. a `let`-bound intermediate that itself produced a `Response`), `E` is the candidate **whose last token is
   `.into_response()`**. **Both of the fix's own two spellings are therefore determinate, and this is deliberate**:
   at the pinned site 2 the builder chain **BEGINS** with the cited precedent `src/bin/gnosis_server.rs:961-966`
   (`[PL-COORD]`, the pre-landing spelling was `:953-957`; `:961-966` is its body; §4.1 pins the chain with the terminal `.into_response()` appended), and `:961-966` itself
   ends with the fallback closure —
   `.unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())`, i.e. that text's last token is `)` and
   the only `.into_response()` it carries sits INSIDE the closure — so **a rule that required an
   `.into_response()`-terminated `E` would leave an implementation transcribing the precedent verbatim with no `E`
   at all**; and at the fixed site 3 `E` is the
   helper call `sse_frame_response(status, frame)`, whose last token is `)`, so **a rule that required
   `.into_response()` would make the helper-binding clause below uninstantiable by construction**. The pinned chain
   of §4.1 term 2 therefore carries the **terminal `.into_response()` explicitly** (so the shape is determinate
   either way the Implementer reads the precedent), and both forms are `E`. Two spellings are then both defined, and
   **the limb holds at a site iff at least one of them holds**: ***(ROUND-5 REMAND, 2026-09-27 — round-4 critique
   finding 1: `E`'s definition above REPLACES the round-4 spelling *"`E` = the arm's response-building expression:
   the maximal expression in `R` whose last token is `.into_response()`"*, which was INDETERMINATE at exactly the two
   sites the fix turns GREEN (§5.1 limb 2 item 4's rows 2 and 3) and would have made the RED-today reading of a
   correctly-fixed site unfalsifiable. The LITERAL-binding half is **RESTATED IN FULL BELOW, IN TOKEN TERMS, BY THE
   ROUND-6 NOTE — AND THAT SUB-BULLET IS THE RULE**; the printed `let _pin = "text/event-stream";` sibling-literal
   counter-control is unmoved and remains the row's required negative fixture. ***(ROUND-6 FINAL REMAND, 2026-09-27 —
   round-6 critique finding 1: this dated note originally read *"the token-index rule (the literal occurs in `E` at an
   index greater than the index of the last `.header(` token in `E`) … are exactly as round 4 left them"*. **THAT
   COMPARATOR IS WITHDRAWN — it accepted the very sibling-`let` fixture this row requires to FAIL** (the fixture's
   literal index exceeds the sibling statement's `.header(` index while the response stays unheadered), and it read
   §4.1's pinned chain — whose literal IS its `.header(` call's second argument — RED. **No clause of this item is
   governed by the index comparator; the membership rule in the sub-bullet below governs**, together with the
   helper-binding half's tail-expression + visited-set form. A reader who finds the comparator quoted anywhere in this
   file is reading a dated record of a withdrawn spelling.***)***

   - **literal-binding (STATED ONCE, IN TOKEN TERMS — the rule and both pinned shapes are the same contract).**
     Let the **heading construction** of `E` be the expression that carries `E`'s response head. The half holds
     **iff** the `"text/event-stream"` **string-literal token** occurs **inside `E`'s heading construction** in
     one of its two spellings: **(i)** as an argument **inside the argument list of a `.header(…)` call that heads
     `E`** (the builder spelling, §4.1 term 2's pinned chain: `.header(header::CONTENT_TYPE, "text/event-stream")`),
     **or (ii)** **inside a `CONTENT_TYPE` slot of `E`'s heading construction** (the tuple spelling,
     `[(header::CONTENT_TYPE, "text/event-stream")]`, which is site 1's landed `E` shape (on the landed tree that `E` is the helper call `:138`, and the tuple spelling is the helper's own tail expression `:118-123`; `[PL-COORD]`, was `:126-131`) and the shape §4.6 pins for `sse_frame_response`). **The two spellings are
     ONE rule, not two:** a `CONTENT_TYPE` slot **is** the heading-construction spelling of the same binding, so
     **no `.header(` token need exist at the site for the half to hold**.
     **THE LITERAL MUST BE USED, NOT MERELY CARRIED — the membership is what decides the half, so a literal that
     only CO-OCCURS in `E` fails it:** the token must sit **inside** the heading construction's own argument list
     (or its `CONTENT_TYPE` slot) — **a literal parked elsewhere in `E`, including in a sibling `let` statement
     that `E` follows, does NOT satisfy the half**, even when such a statement itself carries a `.header(` call.
     **The round-6 ORDER-COMPARATOR spelling is therefore WITHDRAWN as the rule:** the earlier *"the literal occurs
     in `E` at an index greater than the index of the last `.header(` token in `E`"* reading is **satisfied by the
     sibling-`let` fixture this row prints as its required negative control** (the literal's index exceeds the
     sibling statement's `.header(` index while the response stays unheadered), and it would also read a
     correctly-pinned chain RED where the literal precedes its own `.header(` token (the pinned chain's literal IS
     that call's argument). **Membership — not token order — is the test**, and the two printed fixtures below
     (`let _pin = "text/event-stream";` + an unheadered `E`; and a helper-local `let head = …` + an unheadered
     tail) are FALSE under it, exactly as this row requires.
     **"A `.header(…)` CALL THAT HEADS `E`" IS DEFINED HERE, so a two-call chain is decided and not left to
     reading:** when `E`'s builder chain carries more than one `.header(` call, the call that **heads** `E` is the
     one whose `CONTENT_TYPE` slot **DETERMINES `E`'s response head — the LAST such call in the chain** (`axum`'s
     `HeaderMap` build keeps the last write for a repeated field, so the earlier call is overwritten). **A site
     therefore does NOT hold when the literal sits in an earlier, overwritten `.header(` call** — e.g.
     `.header(header::CONTENT_TYPE, "application/json").header(header::CONTENT_TYPE, "text/event-stream")` with a
     later `.header(header::CONTENT_TYPE, "application/json")` after it **FAILS**, and this is consistent with §4.1's
     *"the head is the heading construction's `CONTENT_TYPE` slot"* spelling and with §4.1 term 2's single-value read
     (`header_count("content-type") == 1`), which the wire cells decide independently. ***(ROUND-6 FINAL REMAND,
     2026-09-27 — round-6 validity finding 2 (SHOULD-FIX): *"heads `E`"* was used twice and never defined; the
     last-write definition above closes it.***)*** ***(ROUND-6 FINAL REMAND, 2026-09-27 — round-6 critique
     finding 1 (MUST-FIX) and validity finding 2: the index-comparator form was re-verified against the printed
     fixtures and does not exclude them, and against §4.1's pinned chain and reads it RED. The membership rule
     above replaces it; the round-4/round-5 round-6 notes that kept the comparator are dated records, not the
     rule. The fixtures, the sibling-literal counter-control, the helper-binding half and the token-level
     *"one rule"* statement are otherwise unmoved.***)*** ***(ROUND-6 REMAND, 2026-09-27 — the normative form is the token rule above; the round-4/round-5
     prose exemplar that named *"the `.header(…)` call that heads that expression"* as the ONLY form is
     DEMOTED to the builder spelling of the rule, because it is literally false of site 1's landed `E` (a tuple
     whose header slot is `[(header::CONTENT_TYPE, "text/event-stream")]`, with no `.header(` token in `E` at all)
     and of §4.6's pinned helper body. §5.1 limb 2 item 4's row 1 and §4.1's closing bullet already carried the
     tuple-`CONTENT_TYPE`-slot reading; this clause is now the same contract as both.***)***
   - **helper-binding (NAME + THE HELPER'S OWN TAIL EXPRESSION, TERMINATING).** `E` invokes an `sse_`-prefixed frame
     renderer **defined in the same bin** (matched as the token `sse_<ident>(`), i.e. **the call appears in the
     expression that builds the response** — the spelling the fixed site 3 has (`sse_frame_response(status, frame)`)
     and the spelling the re-shaped site 1 also gains. **AND the alternative is CONDITIONAL ON THE HELPER'S OWN
     RESPONSE-PRODUCING EXPRESSION BINDING THE LITERAL, stated because the `sse_`-prefix half alone is name-only:**
     the alternative holds at a site **iff** the invoked helper's **own item region** (the fn item of the resolved
     `sse_<ident>`, located exactly as item 2's step 1 locates a site) has a **tail expression** — **the helper's
     response-producing expression, read exactly as `E` is read at a site, and NEVER the helper's whole region** —
     that binds the literal **by the literal-binding half of this same item 3**. **Concretely, a helper whose region
     is `let head = "text/event-stream"; (status, frame).into_response()` does NOT satisfy the half:** the literal
     sits in a sibling `let` and not in the helper's tail expression, which is an unheadered construction. **The
     helper's `CONTENT_TYPE` slot is the shape §4.6 pins for `sse_frame_response`** (whose single tail expression is
     the extracted **tuple** — `(StatusCode::from_u16(status)…, [(header::CONTENT_TYPE, "text/event-stream")], frame).into_response()`
     — so it satisfies the literal-binding half through spelling **(ii)**, the `CONTENT_TYPE` slot; it carries **no**
     `.header(` call at all, and the earlier round-6 spelling of this sentence that said it *"carries
     `.header(header::CONTENT_TYPE, "text/event-stream")`"* is a dated record superseded by this sentence,
     per round-6 validity finding 1). **RECURSION IS CAPPED AND TERMINATING:** resolve
     each `sse_<ident>` name **at most once**; the evaluator keeps a **visited set** of resolved helper names, and a
     helper name already in the set is **not re-descended into** — a cycle (self-call or mutual recursion between two
     `sse_` names) therefore **terminates**, and a cycle that never reaches a literal-binding tail expression
     **fails the half**. **Therefore a bin that declares a head-less helper whose name merely starts with `sse_`, or
     parks the literal in a helper-local `let` that heads nothing, does NOT satisfy helper-binding at any site** —
     the name gives a site nothing; only the helper's own tail-expression binding does; **and
     the wire-level confirmation that the helper's own returned head is the pinned one is `F-4m`'s assertion**
     (§4.2 `F-4m`, §7.4's second cell: `400` + exactly one `content-type: text/event-stream` on the re-shaped
     `Validation` arm, i.e. on the ONE cell that observes the helper's own return). **Nothing else about the helper
     is added to this predicate** — the site set is unmoved at three, the case count is unmoved at three, and no
     name, arity or body of the helper beyond the binding just stated is asserted here (§5.5's
     *"must not assert the helper's name"* clause stands). ***(ROUND-6 REMAND, 2026-09-27 — the cap and the
     tail-expression rule are what make the half decidable: the round-5 spelling keyed on the helper's *"own item
     region"* with no termination clause and no region boundary, so (a) two mutually-recursive `sse_` helpers were an
     unbounded descent and (b) a helper-local `let head = "text/event-stream";` followed by an unheadered tuple
     satisfied the region read while heading nothing.***)***

   **The predicate does NOT accept a literal that merely CO-OCCURS with the region's text:** a literal in a sibling
   statement, in a comment (already stripped), or in any sub-expression that is **not** part of `E` is **not
   evidence** for that site. **Concretely, the sibling-literal COUNTER-CONTROL — which the row MUST carry as its own
   negative fixture, and which must FAIL the predicate:**

   > **Fixture (site 1, the already-compliant `Validation` arm):** replace the arm body's `E` with an unheadered
   > response and park the literal in a sibling statement —
   > `let _pin = "text/event-stream";` **then** `(StatusCode::from_u16(status).unwrap_or(…), frame).into_response()`.
   > The region `R` contains the literal; **`E` does not**; `E` carries no `.header(…, …)` and no `sse_`-prefixed
   > call ⇒ **both spellings fail ⇒ the limb FAILS at this site.** A CONTAINS-over-the-region predicate would have
   > passed it — **that is the defect this predicate exists to close** (round-3 critique finding 2: at site 1 the
   > region test was the ONLY guard, and a sibling `let _pin = …;` satisfied it).
   >
   > **Two further fixtures of the same family, both of which must also FAIL:** `(a)` an arm whose only
   > `text/event-stream` spelling is inside a comment (**already excluded** by the stripper — the direction argument
   > of §17.2's X-2 correction stands), and `(b)` a `Transport`-shaped arm rewritten to return its **own**
   > `(status, [(CONTENT_TYPE, "text/event-stream")], body)` **without** the `decode_error_response(&e)` call (the
   > `P-SM-13` pointer witness's own counter-control, §4.5 item 4/§7.4's last row).

   **The predicate is a per-site check over that site's own arm region — it is NOT a whole-bin check, and a site
   whose region (or `E`) does not hold is RED regardless of what the other sites contain.**
4. **The per-site reading today, and after the fix (PRINTED, so §14 item 5's claim names exact sites).** The
   `file:line` coordinates below are the ones item 1's anchors resolve to **on the tree this pass read**; the
   reading is a property of the ANCHORED region, so a later shift of these numbers changes no cell.
   ***(POST-LANDING (PROOFREADER gate, 2026-09-27): the `TODAY` column below is the SPEC-GATE-TIME red-stage reading, and the unit's fix has since LANDED — on the landed tree **all three sites read GREEN** (the success arm `:492-502` carries `.header(header::CONTENT_TYPE, "text/event-stream")` inside its `E`, the pre-stream `Err(e)` arm `:503-507` is the helper call `sse_frame_response(status, frame)` whose own tail expression binds the literal at `:120`, and the `Validation` arm reaches the same helper at `:138`). The column is KEPT as the dated record it is; the landed coordinates for each site are named in item 1's table and in the head bullet of this file.***)***

   | # | site (anchor → today's coordinates) | TODAY | why | AFTER the fix (§4.6 alternative 2) | why |
   | --- | --- | --- | --- | --- | --- |
   | 1 | `sse_decode_error_response`'s `Validation(e)` arm → `:136` (`[PL-COORD]`, was `:124`) in `:134-139` (was `:122-132`) | **GREEN** | the arm's `E` (its tail expression) is `(…, [(header::CONTENT_TYPE, "text/event-stream")], frame).into_response()` — the literal **occupies the `CONTENT_TYPE` slot of `E`'s heading construction** (the arm's own tuple head `:126-131` at spec-gate time; on the landed tree the arm's `E` is the helper call `:138` and the tuple lives in the helper at `:118-123`; `[PL-COORD]`) with **no `.header(` token anywhere in `E`** — the tuple spelling of item 3's literal-binding rule, `E`'s `CONTENT_TYPE` slot | **GREEN** | the re-shape replaces `E` with `sse_frame_response(status, frame)` — a helper defined in this bin, invoked **in `E`** **and itself binding the literal in its own TAIL EXPRESSION** ⇒ helper-binding holds on both halves (the literal moves into the helper, `E`'s region no longer needs it) |
   | 2 | `rag_stream_handler`'s `Ok(stream)` arm → `:494` (`[PL-COORD]`, was `:487`) in `:492-502` (was `:485-490`) | **RED (spec-gate-time; GREEN on the landed tree — see item 4's lead note)** | the arm's `E` is `(StatusCode::OK, body).into_response()` — **no** literal, **no** `sse_` renderer anywhere in `R`; the `encode_event(` call sits in the closure, which is not `E` | **GREEN** | the fix puts `.header(header::CONTENT_TYPE, "text/event-stream")` **inside the arm's `E`** (the builder chain of §4.1 term 2 / §4.6) ⇒ literal-binding holds **in `E`, not merely in the arm's text** — the builder spelling of the same rule, the literal token following `E`'s last `.header(` token |
   | 3 | `rag_stream_handler`'s `Err(e)` arm → `:505` (`[PL-COORD]`, was `:493`) in `:503-507` (was `:491-499`) | **RED (spec-gate-time; GREEN on the landed tree — see item 4's lead note)** | the arm's `E` is a bare `(status, frame).into_response()` — **no** literal, **no** `sse_` renderer | **GREEN** | the arm renders through `sse_frame_response(status, frame)` — a renderer defined in this same bin and **invoked in `E`** (`E` here is that call itself: it is the arm's tail expression, and it carries no `.into_response()` — which is exactly why item 3 defines `E` by the tail expression and not by a terminal `.into_response()`) — and that helper's **own tail expression** binds the literal (§4.6's single tail expression carries `.header(header::CONTENT_TYPE, "text/event-stream")`) ⇒ helper-binding holds, **on both halves** (resolution of the `sse_` name: **one descent, at most once per name**) |

   **So limb 2 is RED today at exactly TWO of its three sites — the two `rag_stream_handler` arms
   (`src/bin/gnosis_server.rs:487` and `:493` on the tree this pass read; `[PL-COORD]` landed `:494` and `:505`) — and GREEN today at
   `sse_decode_error_response`'s `Validation` arm (`:124`; `[PL-COORD]` landed `:136`).** ***(POST-LANDING (PROOFREADER gate, 2026-09-27): this sentence's *"today"* is the SPEC-GATE-TIME red-stage reading; on the landed tree the fix is in, so **all three sites read GREEN** and limb 2 holds at every site. The red-stage reading is KEPT as the dated record.***)*** ***(ROUND-2 TEXT, SUPERSEDED IN PLACE: the round-2
   gloss read *"both windows fail … so **limb 2 is RED today ✔**"* — corrected: the `Validation` arm's region
   carries the literal in its own `E` and is GREEN today and after the fix; only the two drifted arms are RED. §14
   item 5 names the sites for the same reason.***)*** **Alternative 1 (§4.6) turns the two drifted arms GREEN by the
   literal half; the chosen pattern turns the `Err(e)` arm GREEN by the helper half and the `Ok(stream)` arm by the
   literal half** — **the limb is therefore satisfied by EITHER pattern, which is the invariant property the row
   exists to assert.** **The round-1 spelling made both regions single-line and never reached site 2 at all, so the
   row could never turn green; the round-2 spelling reached it but closed on the closure `:493-495` (`[PL-COORD]`, was `:486-488`) (two lines, no
   literal); the round-3 spelling printed pre-fix coordinates plus a whole-region CONTAINS test, which a sibling
   literal satisfies and which the fix itself shifts — hence the ANCHOR + BINDING form above.**

**§5.1 note 1 — no row asserts another row's invariant.** `P-IM-49` is the **success arm's own response head +
frame sequence**; `P-SM-13` is the **pre-stream arm's response head + frame bytes + the negative controls that
keep the fix from over-applying**; `P-TP-11` is the **bin's construction shape**. `P-SM-13`'s pointer witness
asserts that the unframeable branch keeps the **shared JSON renderer** — it does **not** re-assert `P-IM-49`'s or
`P-TP-11`'s claim; `P-TP-11` asserts the *shape* of the constructions and asserts **no** behaviour (it must not be
read as a behavioural green). **A row that needed another row's invariant would be removed, not re-worded.**

**§5.1 note 2 — the row types are CONFIRMED, and the reason is the layer.** Stage 3's ruling — *renderer/
behavioural rows plus one bin source-text witness, **not** pure-value rows* — is confirmed: the enforced property
is a **response-rendering** property of the assembled bin. There is **no** `src/wire/` pure fn to pin, no
`request_decode_status`-shaped mapping, and no code-domain change; a register row that tried to pin the header as
a pure function would be **unsatisfiable**. Consistently, **no row names a test-visible symbol**: the new helper
(§4.6) is `[[bin]]`-private, so the register's layer is behavioural and the shape claim rides the source-text
witness alone. **The three rows' `trigger / evaluator` instruments are all COPIED into the targets that need
them, and each copy is HOMED in §7.5** — **no row may be read as a call into another `tests/*.rs` file's private
helpers** (each `tests/*.rs` is its own crate; §7.5 lists which target owns each copy). ***(ROUND-3 REMAND,
2026-09-27 — round-2 validity NEW-2 + round-2 critique finding 5 + finding 14.***)***

**§5.1 note 3 — the terms of each row, against its cap (the `terms ≤ cap ≤ 100` relation, printed).**
***(ROUND-3 REMAND, 2026-09-27 — every row's term list now names its PROBES, and the counting follows §5.4 item
4's convention strictly: one generated instance = ONE case, and a `∀`-over-a-set is one case with per-element
sub-checks; two request shapes are therefore two cases, not two assertions inside one.)***
`P-IM-49`: 1 hermetic stub-provider spawn (the delayed-embed stub of §4.1's S-2 table, which serves both probes)
+ **1 case per probed state = 2** (S-1 `?query=hello&mode=flat`, whose case carries the `200` status term; S-2
`?query=hello&mode=vector`, same) + 1 exact-media-type
term (whose sub-checks are the **no-`charset` discriminator** and the **single-value read**, §7.5) + 1
frame-**sequence** term (order, count and both labels, per state) + 1 frame-**content** equality (§4.4 term 2,
per state) + 1 terminal-`done` term + **1 no-embed-call term on the S-1 probe** (an **absolute** `embed_calls() == 0`
reading after that probe, over its recorded baseline, on the copied stub's call counter —
the capability `tests/blind_u6_vector_index_freshness_greens.rs:654` `embed_calls()`) = **8 ≤ 15** ✔.
`P-SM-13`: 1 provider-free spawn + the three `C-2` state cells F-1/F-2/F-3 (3, each with the request shape §4.2 pins)
+ **1 F-4m mode-400 cell (`GET /rag/stream?query=hello&mode=bogus` ⇒ `400`, one `content-type:
text/event-stream`, `validation_error`) — the sibling renderer's own wire cell, and the only wire witness of the third
`encode_event` site after the extraction (round-3 critique finding 1)**
+ 1 frame-bytes constructible equality + 1 `/changes` negative control (request shape + cursor-first frame) + 1
token-less-`401` negative control + 1 pointer source-text witness (whose sub-checks are the positive
call-presence, the literal absence **and** the comment-only counter-control) = **9 ≤ 20** ✔.
`P-TP-11`: **5 ≤ 12** ✔ (limb 1 = 1; **limb 2 = 3, one per SYMBOL-ANCHORED site** — §5.1 limb 2 item 1; limb 3 = 1).
Caps are **maxima** (the `A-17` convention): `P-TP-11`'s 12 leaves headroom for a later line drift that adds
construction sites, and it is the figure stage 4 suggested (§5.2 below). **The no-embed-call control is a TERM
of `P-IM-49`, not a §7.1 hermeticity aside**: it appears in the row, in this arithmetic and in §7.4's first cell
(round-2 validity NEW-5, whose alternative reading — a non-term note — is **refused**: the control is the only
thing that separates S-1's lexical leg from an S-2-shaped pass on the same stub).
***(ROUND-1 TEXT, SUPERSEDED IN PLACE: this note priced `P-IM-49` at 6 terms *"1 frame-family assertion"* and
`P-SM-13` at 8 with a *"frame-bytes-unchanged contrast"*; the frame terms are now sequence + content and the
single-value read is explicit.***)*** ***(ROUND-2 TEXT, SUPERSEDED IN PLACE: the round-2 note priced
`P-IM-49` at **7** terms (one flat list: *"1 hermetic stub-provider spawn + 1 status assertion + 1
exact-media-type assertion + 1 frame-sequence assertion + 1 frame-content equality + 1 terminal-`done`
assertion + 1 empty-store no-embed-call control = 7 ≤ 15"*) and `P-TP-11` at **4** (*"4 ≤ 12"*); the `7` did not
follow §5.4 item 4 (two probed states cannot be one case) and the `4` rested on the wrong site census (2, not 3).
Both are corrected above; **`Σ caps` is unmoved at `47`** because the caps themselves do not move.***)***

### 5.2 The arithmetic (reproduced from §5.1's own terms)

```
P-IM-49 15 + P-SM-13 20 + P-TP-11 12
  = 15 + 20 + 12
  = 47  ≤ 400  ✔
```

- **Σ caps = `47 ≤ 400`** ✔ — the figure stage 4 suggested, reproduced from the three row terms.
- **Every row ≤ 100** ✔ (max **15**).
- **Kind tally: `IM × 1 · SM × 1 · TP × 1 = 3` rows.**
- **Rows ≤ 8** ✔ (the repo-wide precedent ceiling — every precedent register is `≤ 8`: **`A1` 7**
  (`docs/specs/authorship-provenance-spec.md` §7.1), **`A2` 8**, **`D-D1` 8**, **U5 8**, **U6 6**, **`AUTH` 7**,
  and **`U4` 7** — ***(ROUND-2 REMAND, 2026-09-27 — `U4` named, round-1 validity finding 8; its class tally is
  *"IM ×7 (`P-IM-26`…`P-IM-32`), TP ×0, SM ×0 = **7 rows ≤ 8** ✔"* at
  `docs/specs/u4-cursor-paged-reads.md:876`)***). **The ceiling holds at 8 under either listing.**
- **Why three and not two:** each in-scope defect row needs its **own** row — they are two **different arms** with
  two different observables (a `200` stream vs a `503`/`400` frame) and **two different spawn forms**; and stage 3's
  layer statement requires a **bin source-text witness** beyond the two behaviours so the **class** (not just
  today's two arms) is witnessed. Merging the two live arms into one row would make one cap cover two spawn forms
  and let one arm's regression hide behind the other's green — the `A2`/`AUTH` practice prices limbs separately for
  exactly this reason.
- **Why not more:** every remaining inherited item is a **prose/pointer obligation**, not an invariant (the
  `Transport(_)` pointer is a rule **already true today**, so it is not register-expressible as a *change*; it is a
  **sub-check inside `P-SM-13`**, stage 4 §5.2's own recommendation); the `P-2` rider attaches **no** row (§9);
  the discharge set is **documents**, not invariants (§6).
- **Caps and executed counts are kept in SEPARATE constants** (§5.4 item 2), so no budget guard is a
  constant-vs-constant tautology.

### 5.3 The `tag` and `strat:` id rule

The three `tag`s (`SSEPIM49`, `SSEPSM13`, `SSEPTP11`) are **pairwise distinct** and each is mixed into the seed
through the landed `row_seed(tag) = splitmix64(SEED ^ tag)` discipline; the three `strat:` ids are **pairwise
distinct** and no cell BEGINS with its own `strat:` id (each sits in its own column). The prefix `SSE` is this
unit's alone and collides with no `A1`, `A2`, `U2`–`U6`, `D-D1`/`D-D2` or `AUTH` tag.

### 5.4 The execution plan and the 4th (budget-discipline) witness

1. **Seed (the deterministic pinned-seed discipline):** one pinned `SEED` for this layer,
   `SEED = 0x9E37_79B9_7F4A_7C15` — the value `p2`'s U6 layer and `props_u4.rs` already carry — with each row's
   tag through `row_seed(tag) = splitmix64(SEED ^ tag)`. **No entropy source, no clock, no `rand::random`, no
   ambient state**: the corpus is reproducible from the spec alone.
2. **Caps and executed counts in SEPARATE constants** (the H6 rule): the caps are literal constants
   (`[15, 20, 12]`); each row's executed count is accumulated at runtime.
3. **`stop-after-5`:** a row aborts and reports at most **5** distinct counterexamples; its verdict line is
   `[<Property-id>][<Strategy-id>] HELD` / `BROKEN: <≤5 counterexamples>`, followed by
   `[<Property-id>] generated cases: N HELD=true|false`.
4. **One case = one generated instance** (the `AUTH` counting convention): a sweep, a matrix or a `∀`-over-a-set is
   **ONE case**, with its per-element comparisons executed as **sub-checks inside that case**.
5. **Skips are reported, never silent.**
6. **The 4th witness (a function, not a register row).** The new property target carries
   `fn sse_layer_budget_discipline()` asserting: **`caps.len() == 3`**; the **exact cap vector `[15, 20, 12]`**
   element-wise (so a later edit cannot move one cap without moving the arithmetic); **`Σ caps == 47`** as a
   **literal**; **every cap ≤ 100**; every **executed** count `> 0` and `≤` its own row's cap; and the **executed
   Σ** against a pinned literal (the U4/`A1`/`A2`/`AUTH` form). It asserts **no other unit's** cap total, and
   **this unit's `47` does not join the `1592` binary ledger** — **a later pass must NOT reconcile that
   ledger**: the `1592` is the **five-unit binary total** `400 + 400 + 127 + 355 + 310` **computed and printed in
   `docs/specs/p2-gnosis-server.md:2818`** (its term set: `D-D1 = 400` first, then U2/U3/U5/U6; the durable-store
   side carries the same figure at `docs/specs/durable-store-spec.md:1961` and its ledger cell at `:2643`, and the
   **cap-vector discipline cell that asserts it is `tests/props_dd1.rs:721-726`**), and the `AUTH` precedent is the
   same posture: *"`AUTH`'s `Σ caps` does NOT join the `1592` binary ledger … `AUTH` owes **zero** edits to
   `tests/props_dd1.rs`'s ledger cells"* (`docs/specs/engine-transport-auth-spec.md` §13.5 item 3; its own witness
   `tests/props_auth.rs:130-132`). ***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — the `AUTH` clause quoted
   here read *"`AUTH`'s `350`"* when this cell was written; under that unit's amendment **`AUTH`'s own cap sum moves
   `350 ⇒ 352`** (its two matrix rows' caps `50 ⇒ 51` and `45 ⇒ 46`, each carrying that row's `+2` matrix cases with
   the unit's new non-exempt row), and the **posture is unchanged** — `AUTH`'s cap sum is still no term of the
   five-unit `1592` (`400 + 400 + 127 + 355 + 310` = D-D1's `400` + U2 `400` + U3 `127` + U5 `355` + U6 `310`), so
   **this unit's own `47` posture and that ledger are both unmoved**, and neither owes a reconciliation.***)*** **No sibling witness's `caps.len()` and no sibling witness's cap-vector
   assertion moves** — `tests/props_a1.rs` (its own vector), `tests/props_auth.rs:124-128`, `tests/props_u4.rs`,
   `tests/props_dd1.rs:695-726` and every other unit's discipline function read **their own** constants, so this
   unit's layer cannot move them; **and this unit must not touch them.** If a later pass admits this layer into
   that ledger, **that ledger is the supervisor's, not this spec's to move.**
   ***(ROUND-2 REMAND, 2026-09-27 — the ledger's home, the no-reconcile clause and the sibling-witness clause are
   round-1 validity finding 8 + critique finding 10's fixes; the U4/`A1`/`A2`/`AUTH` `*_EXECUTED_*` precedent is
   item 7's.***)***
7. **The executed Σ's literal is PINNED FROM THE RED-STAGE RUN, and re-confirmed at greens** — ***(ROUND-2
   REMAND, 2026-09-27 — round-1 validity finding 7.***)*** the red stage cannot satisfy `executed Σ > 0` against a
   literal before any cell exists, so **the literal IS the red run's own reading**, written into the witness as a
   constant at red time (the U4/U6 `*_EXECUTED_*` precedent: e.g. `A1`'s executed constants and `A1_EXECUTED_TOTAL
   = 206`, and `AUTH`'s pinned executed `Σ` = **`187`**, `tests/props_auth.rs:124-128`), and the greens re-run
   **re-confirms the same literal**. **A green-stage executed count that differs from the red-stage literal is a
   row failure, not a licence to re-pin.**
8. **The live halves are this layer's own** (unlike `A2`, whose live halves were `R-L9`'s): the spawned-bin cells
   live in the new **blind-greens** target (§7.1) and are **not** a battery row (non-goal 3). **The executed
   corpus's SHAPE is fixed by this round's term lists** (§5.1 note 3): **`P-IM-49` 8, `P-SM-13` 9, `P-TP-11` 5** —
   so the pinned executed **Σ** (item 7) is the red run's own reading **against a corpus of that shape**; **this
   file prints no executed-Σ literal** (item 7's rule: the literal is written at red time). **The terms added by the
   remand rounds change the corpus's COMPOSITION, not the caps:** `P-IM-49`'s S-2 case (round-2 critique finding
   3), `P-TP-11`'s third limb-2 site (round-2 validity NEW-1) and **TWO moves in round 3** — `P-SM-13`'s `F-4m`
   mode-400 cell (round-3 critique finding 1) and the **rewrite of `P-IM-49`'s no-embed control from a delta into an
   ABSOLUTE**, which is **round-3 VALIDITY NOTE 8** (the round-3 record's NOTE-class validity item 8 — *"`embed_calls()`
   delta vs zero"*, `archive/reviews/2026-09-27-sse-response-surface-spec-gate-round3.md:76` — the same defect
   the critique leg reached independently as its own NOTE 5; the two legs' rows are one defect and one fix) and is
   carried by **§7.4's first cell** plus **§5.1 `P-IM-49`**'s no-embed term — ***(ROUND-6 FINAL REMAND, 2026-09-27 —
   round-6 validity finding 3: this cell read *"round-3 VALIDITY NOTE 7"*, which is the round-3 record's
   **brace-less `Transport` arm** row (`…-round3.md:75`) and has nothing to do with the no-embed control. The
   attribution is corrected here; the round-5 spelling that read *"validity NOTE 8 + critique NOTE 5"* was right.***)*** **AND ONE spelling move that changes no
   term count**, the **`topK`-ABSENT invariance** of the S-1/S-2 request shapes, which is **round-3 CRITIQUE NOTE 6**
   and whose carrier is **§4.1's probe table** (the shape is pinned by the param's ABSENCE, while the payload is
   invariant under `topK=10`) — which is why `P-SM-13`'s **count
   claim** moved `8 ⇒ 9` while its cap stays **20** and `Σ caps` stays **47 ≤ 400**. ***(ROUND-5 REMAND, 2026-09-27 —
   round-4 critique finding 5: this item previously named *"the only one added this round"* (a loose HISTORY note,
   not a count claim); the sentence now states the round-3 moves as the **count claim** `P-SM-13`'s term list
   reproduces: **9 ≤ 20**, with both moves named. ROUND-6 REMAND, 2026-09-27 — the second move's attribution is
   corrected to the **validity** leg's NOTE 7 (it was printed as *"validity NOTE 8 + critique NOTE 5"*, i.e. the
   wrong item pair), and the `topK`-absent move is added as the **critique** leg's NOTE 6 with its carrier
   named.***)***

### 5.5 The zero-row exemption is **NOT** available — and the register expresses the class, not today's count

- **Why the exemption is unavailable:** a **header pin is register-expressible**. It is an observable HTTP response
  property of the assembled bin, and a live spawned-bin cell asserts it today with **no new symbol**. The unit is
  code-bearing, so an exemption would require an argument that no invariant is expressible — **false by
  construction here**.
- **Why `P-TP-11` asserts an INVARIANT rather than an occurrence count:** `docs/defects.md:76`'s literal census is
  a **hand-maintained figure with no test behind it** (verified: no `text/event-stream` source-text sweep exists
  under `tests/`), and the fix **moves the figure again** (§8.4). A bare count would be brittle (it reddens on a
  comment edit) and would make this unit's green depend on a number the landing pass chooses. The invariant form
  survives **either** pattern choice and any later line drift — which is exactly why **yes, this unit
  machine-checks the census** (§12 item 1).
- **What the row must NOT do:** it must not assert the helper's **name** as a contract term beyond the `sse_` prefix
  limb-2 already tolerates (the name is pinned in §4.6 for the Implementer, not asserted as a green), and it must
  not assert a count of the literal anywhere in the bin.

---

## 6. The FIVE-MEMBER / SIX-CELL DISCHARGE SET — the typed, same-unit obligation list

***(ROUND-3 REMAND, 2026-09-27 — the heading reads SIX-CELL because §6.1's member 5 is added this round; the
round-1/round-2 readings were THREE-CELL and FIVE-CELL respectively, and both are kept as dated records in §6.1's
lead note. The scope discipline is unchanged: still a docs-only discharge set, still four+one members of dated
markers and citation re-points, and no member adds a code obligation.***)***

***(ROUND-6 REMAND, 2026-09-27 — the LIVE heading reads FIVE-MEMBER / SIX-CELL, which is §6.1's own table and §13's
own row: **five members carrying six cells** (`2 + 4 + 3 + 7 + 1 = 17 line-ranges` across `8 files`). The earlier
spellings `FIVE-CELL` (the round-1/round-2 reading) and the bare `SIX-CELL` (the round-3 heading, whose `SIX` names
the CELL count and not the member count) are **DATED RECORDS** superseded here: a title or heading that read
`FIVE-CELL` understated the cells, and a bare `SIX-CELL` heading could be read as six members. **The live wording now
matches §6.1 and §13 exactly; no member and no cell moves.***)***

**Rule for the whole section (the repo's never-delete discipline):** every entry below lands **in the same pass as
the code**, **additively** — a **dated marker** is added and the superseded text is **kept in place**. Nothing is
deleted or rewritten. A landing pass that omits a member leaves a live artifact asserting a **false landed state**;
stage 4 §7.4 measured that **only member 1 fails loudly** (its assertion reddens) — members 2–5 and the fifth and
sixth cells (member 2 carries three of them) can go stale **silently**, which is why they are printed as a table
with their line-ranges and restated here rather than left to a count.

### 6.1 The members, with every printed line-range

***(ROUND-6 REMAND, 2026-09-27 — the section heading is now FIVE-MEMBER / SIX-CELL (§6's lead note); the counts
below are unmoved: **five members carrying six cells** at **17 line-ranges across 8 files**.***)***

***(ROUND-1 TEXT, SUPERSEDED IN PLACE: the section heading read *"the FOUR-CELL DISCHARGE SET"* and the table gave
member 2 two instances.***)*** **ROUND-2 REMAND, 2026-09-27 — the critique leg's new in-force cell is added to
member 2, so the set became **FOUR members carrying FIVE cells**:** member 2 names the `AUTH` spec's two clauses,
the **live report's `:316`** (stage 4 §12's fifth MOVED cell) **and the greens record's `:31`** (round-1 critique
**MUST-FIX** finding 1). ***(ROUND-3 REMAND, 2026-09-27 — a FIFTH member is added (`docs/HANDOFF.md:204-210`, the
same stale landed-state sentence class as `docs/defects.md:64-72`; round-2 critique NOTE finding 11), so the set is
now **FIVE members carrying SIX cells** — the round-2 text above is kept as the dated record of the four-member
reading.***)***

**The two `HEAD` clauses and the three non-goals are unchanged by this round: the set grew by a DOCS member, not
by a cell of §5 or §7.**

| # | discharge member | its line-ranges | WHAT moves, and WHY |
| --- | --- | --- | --- |
| **1** | **`autg34`** — its **two licensing passages** *and* its **re-derived second assertion** | `tests/blind_auth_transport_greens.rs:2079-2088`, `:2224-2245` (MOVED #10, #11) | the scenario's carve-out rationale licenses itself on a premise this unit **falsifies**: *"the strict half is **unreachable** for this path in the landed tree … (b) even on a `Ready` engine `rag_stream`'s success arm returns `(StatusCode::OK, body)` with **no** `Content-Type` at all"* (`:2079-2088`), and the in-scenario block at `:2224-2227` carries the same licence. The `assert_ne!(content_type, Some("text/event-stream"))` at `:2236-2245` **REDDENS** under the fix (§6.3). |
| **2** | **the `AUTH` spec's "unreachable in every environment state" clauses** — with, as its **second instance**, the live report's §5.1 note (**the FIFTH MOVED cell**, stage 4 §12) and, as its **third instance**, the greens record's doc-review cell — | `docs/specs/engine-transport-auth-spec.md:1610` (note 8, clause **(b)** + the FILED pointer), `:2736` (item 5); **`docs/specs/engine-transport-auth-live-report.md:316`**; **`docs/specs/engine-transport-auth-greens.md:31`** | clause (b) — *"even on a `Ready` engine the route's success path sends **no `Content-Type` header at all** … so `200 + text/event-stream` is unreachable for this path in **every** environment state"* — goes **false in its second half**; the FILED pointer is **discharged** (the defect is fixed, not filed), and the `:2736` item-5 cell's FILED clause with it. **DECIDED IN ONE LINE, per cell — the two instances are NOT the same kind of artifact (round-2 validity NEW-3; ROUND-2 TEXT, SUPERSEDED IN PLACE: this cell read *"The live report's `:316` note records the second, stronger measurement **as in force** under a 'THIS OBSERVATION IS DISCHARGED' marker"*, which is self-contradictory.)*** **`docs/specs/engine-transport-auth-live-report.md:316` is a member as a RE-DATING AMENDMENT TO AN ALREADY-DISCHARGED MARKER, not as an in-force cell:** the line's own first sentence is a 2026-09-27 gate marker — *"**THIS OBSERVATION IS DISCHARGED; it is kept verbatim below as the pass's dated record, and its recommended edit was taken in a wider form**"* — so the cell is a dated record (like the `:318-332` body §6.2 keeps as a non-member), and what this unit owes there is a **second dated marker naming this unit and correcting the marker's own carried clause** (*"the second, stronger one recorded here (even on a READY engine the route's success arm sends **no media type**, so the strict half is unreachable in *every* environment state …)"* — false in its second half after the fix). **Its 503-half stands and its verbatim body stands (§6.2).** **`docs/specs/engine-transport-auth-greens.md:31` IS an in-force cell and is quoted VERBATIM, including the parenthetical every other member's quotation carries:** the doc-review cell that resolved `RED-2` states *"on **two independent measurements** (this set and the live runner) that the route cannot satisfy the strict half in any environment state **(its success arm sends no media type)**"* — ***(ROUND-2 TEXT, SUPERSEDED IN PLACE: the round-2 print of this quotation dropped `(its success arm sends no media type)`. The parenthetical is verified in force at `docs/specs/engine-transport-auth-greens.md:31`: "…that the route cannot satisfy the strict half in any environment state (its success arm sends no media type)."***)*** — and it needs a **dated re-dating amendment** because it asserts the falsified clause as an **in-force resolution**. |
| **3** | **the defect-row / prose discharge** | `docs/defects.md:76` (the `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE` row), `:81` (`P-5`), `:64-72` (the prose block; the clause at `:67`) | rows' status words flip **`OPEN ⇒ FIXED`** with evidence cells re-pointed — **the two re-point pairs, with the "from" spelling stated explicitly (round-2 critique NOTE finding 9; the "from" side is the spelling the cited line CARRIES today, not the row's stale-history spelling):** **pair (i): `:76`'s `src/bin/gnosis_server.rs:484-490` ⇒ `:485-490`** (the row's current evidence, shifted one line by the U3 landing); **pair (ii): `:81`'s `src/bin/gnosis_server.rs:272-281` ⇒ `:491-499`** (the row's **current evidence cell** for the `Err(e)` branch, whose in-force text reads *"the U3 landing moved the branch to `:272-281`"*, against the landed pre-stream arm at `:491-499`) **and, as a SECOND pair on the same row, `:100-115` ⇒ `:119-134`** (the row's in-force text labels `:100-115` *"the U2 pre-stream renderer"* while also labelling `:99-114` *"stale"*; **the "from" side of this pair is the `:100-115` spelling the row carries as current**, and the landed function is `sse_decode_error_response` at `:119-134`). **Both "from" values are the row's own in-force spellings; neither pair moves the row's stale-history spellings (`:264-281`, `:99-114`), which the row already labels stale and which this unit leaves as dated records.** The prose clause *"`200` + `text/event-stream` is unreachable for that route in **every** environment state"* (`:67`) goes false in its **second** half (the 503-on-a-provider-free-spawn half **stays true**); `:76`'s literal-census cell ("**three** sites") is re-stated as the **invariant** + the measured post-fix figure (§8.4, §12 item 1). **`:76`'s evidence cell's `:484-490`-vs-`:485-490` boundary is a citation re-point, not a truth change** (the arm is `:485-490`, the tuple `:489`). |
| **4** | **the `Landed state` records INSIDE the pins themselves** — stage 3's addition, extended by stage 4 to the same-kind cells **and by round 2 to `p2:4519`** | `docs/specs/p2-gnosis-server.md:1469-1473`, `:1588-1589`, `:545-550`, **`:4519`**; `docs/specs/engine-wire-contract.md:404-408`, `:1183-1185`, `:57` | each **pins, in force, the divergence this unit closes**: the two in-pin records (`p2:1469-1473`, wire `:404-408`) state the divergence as landed and go false; the same-kind cells carry the same sentence (`p2:1588-1589` — the carve-out's closing divergence sentence; `p2:545-550` — the proofread-pass correction block, clause (b) at `:548-550`; wire `:1183-1185` — §7.1's Shared-rendering divergence sentence; wire `:57` — the U2-record pointer's **P-5 (… OPEN)** status word). **`p2:4519`** is the **§10 route-table cell** whose fail-state half still cites the pre-stream arm at `src/bin/gnosis_server.rs:272-281` (landed `:491-499`) while its happy-path half is one of the pins §3.1 cites as authority — **a citation re-point, not a truth change** (round-1 critique finding 9). |
| **5** | **the tracker cross-file bullet that carries the SAME landed-state sentence class** — ***(ROUND-3 REMAND, 2026-09-27 — round-2 critique NOTE finding 11's disposition: it is a MEMBER, not a tracker-pass handoff.***)*** | `docs/HANDOFF.md:204-210` (the `P-5` bullet; the stale clause at `:204-209`, the owner line at `:210`) | the bullet is **in force** and states the same divergence as `docs/defects.md:64-72` — *"the **pre-existing** pre-stream `StoreError` `error` frame on `GET /rag/stream` is rendered `text/plain; charset=utf-8` (`src/bin/gnosis_server.rs:272-281` …) while the newly pinned SSE media type is **`text/event-stream`** for every SSE response … so only that older branch diverges. **Owner: the transport unit / the SSE branch.**"* — with the same stale `:272-281` citation the member-3 pair re-points. **Why it is NOT left to the tracker/doc-review pass (the decision, one line):** the sentence is the same class as `docs/defects.md:64-72`, which member 3 discharges **in the same pass as the code**; a tracker pass runs *after* the greens and would leave a live file asserting a false landed state in the meantime, which is exactly the silent-staleness mode stage 4 §7.4 measured. **So it gains a dated marker naming this unit, its `:272-281` citation is re-pointed to `:491-499`, and its `:206`/`:208-209` stale-citation notes are kept verbatim as the dated records they are.** **AND, in the SAME bullet, the `:100-115 ⇒ :119-134` re-point is owed as well — exactly the pair member 3 owes in `docs/defects.md:81`, on the identical spelling:** `:208-209` reads *"the U2 renderer already emits the pinned header (now `:100-115`; the `:99-114` citation this bullet carried is stale, the U3 landing having shifted the fn)"*, i.e. it **states `:100-115` as the CURRENT landed position of the function whose header it names**, while the landed bin reaches that header only at `src/bin/gnosis_server.rs:119-134` (the literal at `:128`) — **the same live false landed-state citation class member 3 closes in the sibling file, so it cannot be left standing here.** **It is a citation re-point, not a truth change** (the fn IS `sse_decode_error_response`; only its coordinate moved), and the bullet's own stale-history spelling `:99-114` **stays** as the dated record it already is. ***(ROUND-4 REMAND, 2026-09-27 — round-3 validity NEW-4: this pair was named in member 3 but not in member 5, which left the `:208-209` sentence in force while the identical `defects.md:81` spelling moved.***)*** **What stays the supervisor's:** the bullet's **owner line** (`:210` — the unit it points at no longer owns the work, since this unit lands it) and the `docs/HANDOFF.md:355-357` pointer, which are filing records, not landed-state sentences (**§15 item 4**). |

**The set's arithmetic, stated so a landing pass cannot work from a bare number — and RE-DERIVED PER MEMBER, so the
figure is checkable rather than asserted.** Stage 4 §2.2's own terms are **four members**, and its prose figure is
*"**nine** line-ranges across **six** files"*. **This file's reading, stated because the figures must reconcile:** the
**nine** is the **original four-cell set's** count (`2 + 2 + 3 + 2 = 9`, i.e. member 1's two ranges, member 2's two,
member 3's three, member 4's **two** in-pin records — stage 3's set); **the growth is** **stage 4's own additions to
member 4** (MOVED #12–#15: `p2:1588-1589`, `p2:545-550`, wire `:1183-1185`, wire `:57`), **stage 4 §12's fifth cell**
(`engine-transport-auth-live-report.md:316`), **round 1's member-4 addition** (`p2:4519`) and **round 2's member-2
addition** (`docs/specs/engine-transport-auth-greens.md:31`) — **and the printed table's own per-member counts are the
derivation**:

```
member 1  tests/blind_auth_transport_greens.rs  :2079-2088, :2224-2245                 = 2 ranges (1 file)
member 2  AUTH spec :1610, :2736 · live-report :316 · greens :31                       = 4 ranges (3 files)
member 3  docs/defects.md :76, :81, :64-72                                             = 3 ranges (1 file)
member 4  p2 :1469-1473, :1588-1589, :545-550, :4519 · wire :404-408, :1183-1185, :57  = 7 ranges (2 files)
member 5  docs/HANDOFF.md :204-210                                                     = 1 range  (1 file)
                                                                          2 + 4 + 3 + 7 + 1 = 17 line-ranges
    files: blind_auth_transport_greens.rs, engine-transport-auth-spec.md,
           engine-transport-auth-live-report.md, engine-transport-auth-greens.md,
           defects.md, p2-gnosis-server.md, engine-wire-contract.md, HANDOFF.md     = 8 files
```

***(POST-LANDING LINE-RANGE RE-DERIVATION (PROOFREADER gate, 2026-09-27) — the table above prints **spec-gate-time** line-ranges, and the landing pass's own markers inserted lines into every file it touched, so the ranges are displaced. **Every range above WAS discharged, and this pass re-located each one by its own text** (instrument: `grep -n` for the discharge marker and for the clause the marker names). **The rows' own `src/bin/gnosis_server.rs` re-point targets are spec-gate-time too** — members 3 and 5 print `:485-490`/`:491-499` (`[PL-CENSUS]`-class targets re-pointed by the landing) and `:119-134`/`:128`; on the landed tree the cells they discharge carry **`:492-502`** (header `:498`), **`:503-507`** (helper call `:506`) and **`:126-141`** with the literal in the helper at **`:120`** (verified: `docs/defects.md`'s rows 78/83, `docs/HANDOFF.md:211`). **The landed lines, member by member** (`[PL-COORD]`):***
**member 1** — `tests/blind_auth_transport_greens.rs`: the licensing passage's discharge marker is at `:2090` (the passage it marks ends at `:2089`; pre-landing `:2079-2088`), and the in-scenario block plus the re-derived assertion carry their marker at `:2258` (block `:2253-2267`; pre-landing `:2224-2245`, the re-derived positive assertion itself at `:2280-2295`).
**member 2** — `docs/specs/engine-transport-auth-spec.md:1612` (was `:1610`), `:2746` (was `:2736`); `docs/specs/engine-transport-auth-live-report.md:318` (was `:316`, a second dated marker ADDED above the pre-existing discharge marker at `:316-317`); `docs/specs/engine-transport-auth-greens.md:33` (was `:31`, a second dated marker appended to the same cell).
**member 3** — `docs/defects.md:78` (was `:76`, the row's own discharge marker inside the cell), `:83` (was `:81`), and the prose block `:64-72` **unmoved** with its member-3 marker at `:74`.
**member 4** — `docs/specs/p2-gnosis-server.md`: the proofread-pass correction block's marker at `:557` (was `:545-550`), the pin's `Landed state` record's marker at `:1497` (the pin's verbatim bullet is at `:1487`; was `:1469-1473`), the carve-out's closing divergence sentence's marker at `:1634` (was `:1588-1589`), the §10 route-table row `:4598` (was `:4519`, its marker inside the row); `docs/specs/engine-wire-contract.md`: the U2-record pointer's status word's marker at `:61` (was `:57`), the §4.4 clause `:411-415` with its `Landed state` record's marker at `:421` (was `:404-408`), and §7.1's Shared-rendering divergence sentence's marker at `:1212` (was `:1183-1185`).
**member 5** — `docs/HANDOFF.md:204-211` (the marker at `:211`, immediately below the bullet's owner line `:210`; was `:204-210`).
**§6.2's own two rows are re-located the same way** — the mode-400 pin's stale citations: the clause is at `p2:1463-1464` with its re-point marker at `:1464` (was `:1451-1452`), and the `encode_event` calls the cell names are the landed `:136` / `:505` (was `:105`/`:273`); the tracker-pointers row: `docs/pending.md`'s status-word re-point marker is at `:87`, `docs/HANDOFF.md`'s `P-5` cross-filing is the member-5 bullet (`:204-211`), and `docs/next-steps.md:1134` **is still** the unit's `## OPEN` row (**re-measured this pass**: `## OPEN` heading at `:1130`, the row at `:1134` — the citation is NOT stale, as §12 item 12 states). **Nothing in this block changes a member, a cell, a count or a rule — it is the landed-line re-derivation of the same seventeen ranges.***)***

**So the printed set is SEVENTEEN line-ranges across EIGHT files** — the eight files are exactly
`tests/blind_auth_transport_greens.rs`, `docs/specs/engine-transport-auth-spec.md`,
`docs/specs/engine-transport-auth-live-report.md`, `docs/specs/engine-transport-auth-greens.md`, `docs/defects.md`,
`docs/specs/p2-gnosis-server.md`, `docs/specs/engine-wire-contract.md` and `docs/HANDOFF.md` (the last being round 3's
member-5 addition, printed in §6.1 member 5). ***(ROUND-4 REMAND, 2026-09-27 — round-3 validity NEW-4: the paragraph
previously read *"seventeen line-ranges across seven files"* for the pre-round-3 set and then *"eighteen line-ranges
across EIGHT files"* once member 5 was added — a count that does not reproduce from its own terms. The printed table
holds **17** ranges (member 1 = 2, member 2 = 4, member 3 = 3, member 4 = 7, member 5 = 1), and the earlier prose
derivation overshot by one (`9 + 4 + 1 + 1 + 1 = 16` printed as "seventeen" and then as "eighteen"). **The derivation
above is printed per member so the count cannot drift from its own terms again; `17 line-ranges across 8 files` is the
figure in force here, in §13's discharge-set row and in §12 item 6.***)*** **THE PRINTED LIST IN §6.1 IS THE
AUTHORITY** — the *"nine"* and the *"four cells"* are
prose figures of an earlier set and are cited only as dated records; a landing pass reading either literally would
leave ranges untouched — which is stage 4 §2.2's own stated reason for printing them. The discrepancy is recorded
as an open item for the doc-review gate (§12 item 6) rather than silently smoothed.

### 6.2 Non-members, named so the omission is auditable (each owed **in the discharge pass**, below the member set)

| artifact | `file:line` | disposition |
| --- | --- | --- |
| the mode-400 pin's own stale citations — **FOUR function-range citations, in TWO clauses of the same §5.4 fail-state cell** | `docs/specs/p2-gnosis-server.md:1463-1464` — its re-point marker at `:1464` (`[PL-COORD]`; the pre-landing spelling was `:1460-1462` **and `:1451-1452`**) | **re-pointed in the same pass as member 4** (the renderer is landed at `:126-141` — fn item `:131-141`, `:131` in the marker's own spelling — with its literal in the helper at `:120`, and the pre-stream arm `:503-507`; `[PL-COORD]` for the spec-gate-time `:119-134`/`:128`/`:491-499`) — a citation re-point, not a truth change. **What is stale, per line:** `:1450-1452` reads *"(`sse_decode_error_response`, `src/bin/gnosis_server.rs:100-115`; pre-U2 the same frame came out of the handler's own `StoreError` branch, now `:272-281`; the pre-U3 citations were `:99-114` / `:264-281`)"* — **both of its in-force coordinates are stale** (the fn is `:119-134`, the arm `:491-499`; the pre-U3 pair `:99-114`/`:264-281` stays as the dated record it is labelled to be); and `:1460-1461` reads *"the landed renderer emits the frame via `encode_event` (`src/bin/gnosis_server.rs:105`; the pre-U3 citation was `:104`) … and the post-stream `StoreError` branch does the same (`:273`)"* — **the `:105`/`:273` pair** (the calls are at `:124`/`:493`). ***(ROUND-4 REMAND, 2026-09-27 — round-3 critique finding 4: only `:1460-1462` was named, so the `:1451-1452` pair — the very clause §3.1 cites as the pin's own home (`:1463-1468`) — stayed as an unreferenced stale citation.***)*** **It is added to THIS row (a citation re-point of an already-covered class), NOT as a sixth discharge member and not as a member-4 range.** |
| the tracker cross-file pointers — **this row is the clause §12 item 12, §14 item 5 and §15 item 4 cite: it is the SECOND row of §6.2's table, the one that carries `docs/next-steps.md:1134`** | `docs/HANDOFF.md:355-357`; `docs/pending.md:83-84`; `docs/next-steps.md:1134` | ownership/filing records of a discharged row; `pending.md:83-84`'s `OPEN` word goes stale by member 3 and **should be re-pointed in the same unit**; the `docs/HANDOFF.md:355-357` pointer is the **tracker/doc-review** pass's to reconcile — ***(ROUND-8 FINAL REMAND, 2026-09-27 — gate-4 adversarial finding F10(b): re-read on the landed tree, `docs/HANDOFF.md:355-357` is the unrelated `A1` **upstream-reconcile ask** section, NOT a `P-5` tracker pointer; the `P-5` cross-filing is the **member-5** bullet at `docs/HANDOFF.md:204-211` (already discharged). The citation above is therefore a STALE POINTER, kept verbatim as this row's dated record and corrected here: **the tracker pointer for `P-5` is `docs/HANDOFF.md:204-211`, discharged by member 5; nothing at `:355-357` needs reconciling by this unit.***)*** **`docs/HANDOFF.md:204-210` is NOT in this row any more — it is §6.1's MEMBER 5** (round-2 critique NOTE finding 11's disposition: same landed-state sentence class as `docs/defects.md:64-72`, so it cannot wait for a post-greens tracker pass). ***(ROUND-3 REMAND, 2026-09-27.***)*** **`docs/next-steps.md:1134` — RE-READ AND CLOSED (round 5): the citation is NOT stale.** ***(ROUND-5 REMAND, 2026-09-27 — round-4 validity item 2.***)*** the supervisor has confirmed by `grep` that `:1134` **IS** the `SSE-RESPONSE-SURFACE` `## OPEN` row (its `## OPEN` heading sits at `docs/next-steps.md:1130`), so this cell's previous *"UNVERIFIED in this round … a `grep` for `1134` returns no match, so the citation is not re-confirmed here"* is **superseded in place**: **the citation is confirmed and §12 item 12 is CLOSED.** The only work at that site is **the row's own status cell** (its content is the pre-gate state), which **§15 item 3's tracker edit** (`GATED / SPEC LANDED / CODE AUTHORIZED`) updates **in the code pass** — that is a status edit to the row, **not** a citation fix, and **nothing here moves the row's identity or path.** ***(ROUND-6 REMAND, 2026-09-27 — this row's IDENTITY is stated so the three citations above and below can point at it unambiguously: it is `§6.2`'s TRACKER-POINTERS row — the **second** of §6.2's table rows, named here by its own artifact cell (*"the tracker cross-file pointers"*) so no reader has to count rows, and it is **NOT** `§12 item 10` (which is the unrelated *"UNVERIFIED reach"* item of §12) nor any *"§6.2 item 10"* (no such item exists: §6.2 has one table, in which `docs/next-steps.md:1134` appears **only** in this row).***)*** |
| `docs/decisions.md` | — (none) | **no row is owed and no row moves** (§4.5, §1.3) |
| `docs/specs/p2-gnosis-server.md:4599` (`[PL-COORD]`, was `:4520`) | the `/engine/status` media-type ambiguity cell | **not MOVED** (no false claim printed); member 4's markers should say in one clause that this unit **did not** absorb that pin (§1.2 row 5) — **done: the landed cell carries the `NON-ABSORPTION CLAUSE — SSE-RESPONSE-SURFACE, 2026-09-27` marker** — so no later unit reads *"the P-5 unit ran"* as *"the status pin landed"* |
| the live report's §5.1 body | `docs/specs/engine-transport-auth-live-report.md:318-332` | a **dated pre-fix observation** (its `:332` sentence is the **quoted recommended edit** of a discharged note, not a claim about today's engine), so **no re-dating is owed beyond the two member-2 cells** (`:316` and `docs/specs/engine-transport-auth-greens.md:31`). **Consistency with §6.1's ruling (restated in the round-3 reading):** `:316` IS a member — **as a re-dating amendment to its own already-discharged marker** (`:316`'s first sentence is the 2026-09-27 *"THIS OBSERVATION IS DISCHARGED"* gate marker), `greens.md:31` IS a member — as an **in-force** cell (it states the false clause as an in-force resolution), while `:318-332` is not (a verbatim dated observation). ***(ROUND-2 TEXT, SUPERSEDED IN PLACE: this row read *"the `:316` note IS discharged (it is in-force under a 'THIS OBSERVATION IS DISCHARGED' marker and states the false clause as current)"* — the two readings conflict; round-2 validity NEW-3 settles it as above.***)*** |

**The member-2 upgrade, decided in one line per cell (so the two rulings are consistent).** ***(ROUND-2 REMAND,
2026-09-27 — round-1 validity finding 6.***)*** Stage 4 §12's close block called `live-report:316` a **low-severity
staleness** and suggested it might belong as one clause of caution in this unit's non-goals rather than as a
discharge member; **this spec UPGRADES it (and `greens.md:31` with it) to member 2** because both cells assert the
**falsified** clause, and a landing pass that omits them leaves a gate record asserting a false landed state
**silently** (stage 4 §7.4 measured that only member 1 fails loudly). ***(ROUND-3 REMAND, 2026-09-27 — the SHAPE of
each cell is now decided, because the round-2 sentence called BOTH of them "in-force":*** ***`live-report:316` is
amended **as a discharged marker** (its first sentence already is a 2026-09-27 discharge marker; the amendment is a
second dated marker correcting the marker's carried clause, and its verbatim body and 503-half stand);
`greens.md:31` is amended **as an in-force cell** (it states the clause as a resolution in force). **The contrast
that makes `:318-332` a non-member** is stated in the row above: a verbatim pre-fix observation is a dated record;
a discharge marker's carried clause — and an in-force resolution — are live claims.***)***

### 6.3 The `autg34` correction — RULES, not annotations

**R-1 (the assertion REDDENS; it must be re-derived, not merely re-licensed).** The chain, measured by stage 4 and
re-read here: `spawn_live(None)` **removes** the three provider vars
(`tests/blind_auth_transport_greens.rs:677-694` ⇒ `:682-684`) ⇒ the boot is not `Ready` ⇒ `Store::rag_stream`'s
readiness gate returns `StoreError::EngineUnavailable` (`src/store/mod.rs:6042-6046`) ⇒ `rag_stream_handler`'s
**`Err` arm** (`src/bin/gnosis_server.rs:503-507`; `[PL-COORD]`, was `:491-499`) renders the answer ⇒ today the reading is `503` + an
`error` frame + `Content-Type: text/plain; charset=utf-8` ⇒ **after the fix that same arm carries
`text/event-stream`** ⇒ the `assert_ne!(content_type.as_deref(), Some("text/event-stream"))` at `:2236-2245`
**FAILS**. **The correction:** re-derive that assertion as a **positive exact-media-type assertion on the same
provider-free probe** (`content_type.as_deref() == Some("text/event-stream")`), with a **dated marker** keeping the
superseded assertion text. (Stage 3 §7 read this cell as assertion-neutral; stage 4 §2.5/§3.1 corrected it, and
stage 1's original sentence — *"closing this unit necessarily reddens it"* — is the right one.)

**R-1a (the re-derived cell's PROBE PATH is pinned, and its expected status is `503` — NOT `400`).**
***(ROUND-3 REMAND, 2026-09-27 — round-2 critique finding 7.***)*** The landed probe is **`GET
/rag/stream?query=hello` with the boot's hand-over token and NO `mode` param** — the `WELL_FORMED` table's own
path, `tests/blind_auth_transport_greens.rs:2145-2156` — and **that is the path the re-derived assertion keeps.**
**The re-derived cell's expected outcome on this spawn is `503 engine_unavailable`**, and its three-part reading
is: **`status == 503`** (R-2's `assert_ne!(status, 401)` is satisfied and unmoved), **`content_type.as_deref() ==
Some("text/event-stream")`** (the re-derived positive assertion), **the body keeps the `event: error` frame**
(`:2246-2252`, unmoved). **The `400`-not-`503` reading the round-2 critique cited for this path is REFUTED, with
two independent landed measurements:** (i) the live report measured the same spawn path as
**`503` with a query string** — *"`GET /rag/stream` **with the token** answers **`400`** … (`query must be
non-empty`); **with a query string it answers `503`** with an `engine_unavailable` error frame"*
(`docs/specs/engine-transport-auth-live-report.md:319-320`); and (ii) the code path: with `mode` **absent** the
decode yields `mode = None` (`src/wire/query.rs:158`) which the engine reads as `Flat` (`src/store/mod.rs:6042`),
so the **readiness gate** — not `validate_rag_options` — is the gate that fires. **A `400` on this spawn requires a
DIFFERENT request shape** (a bare `/rag/stream`, or an unrecognized/duplicate `mode` token — §4.2 F-2/F-3 and
§9.3's rows), and **no cell may read the two shapes as one.** ***(ROUND-2 TEXT, SUPERSEDED IN PLACE: the round-2
critique's reading — *"the pre-decode validation shape on that spawn gives `400`, not `503`"* — is stated here,
refuted, and kept as the dated record.***)***

**R-2 (the two other assertions stay GREEN and unmoved).** `assert_ne!(status, 401)` (`:2229-2235` — the status is
still `503`) and the frame-body check (`:2246-2252` — the bytes are unchanged). **The cell must not be widened into
a `200` claim:** its spawn is provider-free, so `/rag/stream` still answers `503` and the strict `200 +
text/event-stream` half is **still** asserted only for `/changes`.

**R-3 (the carve-out is NOT deleted).** `AUTH` §9.2 note 8's carve-out keeps a **live reason**: its **first half**
(the `503` on the row's precondition) stays **true**. What moves is clause **(b)** and the FILED pointer
(member 2). **Deleting the carve-out would delete a true clause.**

**R-4 (dated markers, never rewrites).** Both licensing passages (`:2079-2088` and the `:2224-2227` block inside
`:2224-2245`) gain a dated marker naming this unit and stating the in-force reading; the superseded sentences are
kept.

### 6.4 The order of landing (so a partially-landed pass is detectable)

1. the two arms + the helper (§4.6) — one commit-sized edit in `src/bin/gnosis_server.rs`;
2. **member 1** (same pass; it is the only member that fails loudly if omitted);
3. **members 2–4 and every cell they name** (same pass; additive dated markers);
4. §6.2's re-points, and the tracker rows the supervisor owns (§15).

**Nothing in §6 authorizes this file to make those edits** — they belong to the landing pass, in their own files.

---

## 7. The success-path cell's HOME, the two instrument traps, and the red-set shape

### 7.1 The two cells' home (pinned here, because the "obvious" home is forbidden)

**A new test target — recommended name `tests/blind_sse_response_surface_greens.rs` — carrying BOTH cells:**

1. **the `200` observation — a hermetic STUB-PROVIDER spawned bin.** Vehicle: the U6 pattern
   `tests/blind_u6_vector_index_freshness_greens.rs:610-657` (a minimal Ollama-compatible loopback stub whose
   `/api/tags` answers immediately ⇒ the boot's probe reads `Reachable` ⇒ `state:"Ready"`, `vector:true`) plus the
   U6 spawn helper `:481-533` (`Spawned::start(extra)`: it **removes** the ambient provider vars and the knob
   first, then applies `extra` — here `GNOSIS_SERVER_OLLAMA_URL` = the stub's URL — then reads the hand-over token
   frame from the child's stdout and registers it), exercised live at `:1705-1736`. **The helper is
   module-private, so it is COPIED, not imported** — a small, disclosed duplication (stage 4 §7.5).
   **Why this is hermetic:** the probe only needs `Reachable`; the **empty-store** build makes **no** embed call
   (`:1701-1702`); and `mode=flat` on an empty store runs the local lexical leg with no provider request
   (`src/store/mod.rs:6968-6982`'s `QueryMode::Flat` arm). **The copied stub is driven with `embed_delay` = 600 ms and the
   spawn with the embed bound at 150 ms, because this ONE spawn is what §4.1's S-2 probe also needs** (the S-1
   probe is unaffected: it makes no embed call). **Two probes are driven on this spawn — S-1 and S-2 (§4.1) —
   and they are the SAME spawn, not two.**
2. **the pre-stream `StoreError` observation — a PROVIDER-FREE spawned bin.** Vehicle: the `spawn_live(None)` form
   (`tests/blind_auth_transport_greens.rs:677-694`, three provider vars removed ⇒ `503`) — **or** the copied
   helper driven with the provider vars removed. This is the cell that makes member 1 (§6.1) falsifiable at the
   wire, and it is the cell `autg34`'s inverted assertion is re-derived from (§6.3 R-1/R-1a — **its probe is
   `GET /rag/stream?query=hello` and its expected status is `503`**). **FOUR request shapes are driven on this
   one spawn** — `?query=hello` (503), bare `/rag/stream` (400), `?query=hello&topK=0` (400) and
   `?query=hello&mode=bogus` (**400** — §4.2 **F-4m**, the mode-400 renderer's own wire cell, added this round; the
   token is rejected at the decode's outer gate `src/bin/gnosis_server.rs:483-490` (`[PL-COORD]`, was `:476-483`), which precedes `:491` (`[PL-COORD]`, was `:484`), so this
   shape never reaches the engine) — §4.2 F-1/F-2/F-3 **plus F-4m** — **plus** the two negative controls (`/changes`
   with the token and no query; a token-less `/rag/stream`). ***(ROUND-4 REMAND, 2026-09-27 — round-3 critique finding
   1: `F-4m` is driven on THIS spawn, because the mode-400 path's status is produced before the readiness gate (which
   is why the provider-free spawn produces the very same `400` a READY spawn would) and because this is the only
   spawn whose cell set already reads the pre-stream renderer's media type.***)*** ***(ROUND-5 REMAND, 2026-09-27 —
   round-4 critique finding 3: the reason is REUSE, and the cell is SPAWN-INDEPENDENT.***)*** **The cell does NOT
   require THIS spawn:** the mode gate `src/bin/gnosis_server.rs:483-490` (`[PL-COORD]`, was `:476-483`) precedes the provider probe at `:491` (`[PL-COORD]`, was `:484`), so a
   **READY/hermetic** spawn produces the identical `400` + `content-type: text/event-stream` + `validation_error`
   frame; cell 2 is used because its cell set already reads the pre-stream renderer's media type (**one spawn, four
   shapes** instead of a third spawn for one shape). The only thing the cell does require of its spawn is a **bearer
   token** (a token-less probe answers `401` — §4.3 row 4 — and reaches no handler).
   **The `mode=bogus` shape is NOT `autg34`'s cell and must not be read as one** (§6.3 R-1a pins `?query=hello` with
   **no** `mode` and expects `503`); it is the third `encode_event` site's own wire witness.

**The duplication this home COSTS, disclosed line by line (round-2 validity NEW-2 + critique finding 5 + finding
10 — each `tests/*.rs` file is its own crate, so nothing is importable across targets; §7.5 homes every copy).**
**Five instruments are COPIED, not imported, and four of them are copied TWICE** — once into the new
**blind-greens** target and once into the new **property** target (§7.5's ownership table): the single-value
header reader (`header_count`, `tests/props_auth.rs:551-556`), the chunked de-framer (`dechunk`,
`tests/blind_auth_transport_greens.rs:2108-2138`), the comment stripper (`strip_comments`, `:113-134`), the
hermetic stub (`tests/blind_u6_vector_index_freshness_greens.rs:610-657`, with its `embed_calls()` counter at
`:654`), and the spawn helper (`:487-533`). **The originals are untouched.** **This is the price of the two-target
home and it is accepted, not hidden** — the alternative (one target) was refused because the property layer and
the blind layer are separate gates (§11.2) and a single file would have to carry all three register rows, the
budget witness and the two cells, making one unit's gate record two files' worth of record. **No helper may be
added to a `tests/` *shared* module** (`tests/common` does not exist and adding one would make it a target every
census sweep sees).

**Why the home cannot be a live battery row:** `autg26` asserts the battery carries **SEVEN** rows
(`tests/blind_auth_transport_greens.rs:1794-1815`) and `a2g23` asserts the main table's starts are exactly
`R-L5`…`R-L10` **and** `total == 7` (`tests/blind_a2_override_routes_greens.rs:1805-1842`). **A new live row reddens
both** — see §1.2 row 3. **Why not a live-scenario pass:** §11.3 (no `user-flow-audit.md`; the observable is a
spawned-bin HTTP header, i.e. blind-greens territory, not gate 6). **Why one target for both cells:** it keeps
`blind_auth_transport_greens.rs` touched **only** by the `autg34` re-derivation (that file's own unit's record is
thereby kept minimally edited). **Target-housing is a naming convention with no in-repo rule found** (stage 4 §9
item 7) — the recommendation is taken here and the choice is this spec's (§12 item 7).

### 7.2 The two instrument traps the new target MUST avoid (both verified by stage 4)

1. **No count-site.** Do **not** add a `.len()`-shaped count of `route_bijection()` or of `ENGINE_ENDPOINTS` — the
   `props_a2` census sweeps every `tests/*.rs` **except a five-name exclusion list**
   (`tests/props_a2.rs:662-682`) and asserts **`22 = 13 + 9`** (`:3340-3365`); a new file carrying such a site is
   counted as a 23rd/10th site and **fails that probe**. Nothing in this unit's register needs a route or endpoint
   count, so the rule is: **add none.** (Being named in the sweep is **not** an option: registering a new file in
   `EXCLUDED` would weaken a landed probe.)
2. **No configuration read in the BIN — and the test target's own `std::env` use is covered by NO sweep.**
   `tests/props_auth.rs:2663-2692` pins `std::env::var(` `== 4`, `std::env::var_os`/`env!`/`option_env!` `== 0` and
   `args()` `== 1` **over `src/bin/gnosis_server.rs`**. The unit adds **no** configuration read; the two arms and
   the helper read nothing from the environment. **Scope note, stated precisely:** that sweep's subject is the
   **bin** — and **no** sweep in the tree walks `tests/` for `std::env` reads, so the **second target's own
   `std::env` use** (e.g. `std::env::temp_dir()` in a copied stub/spawn helper,
   `tests/blind_u6_vector_index_freshness_greens.rs:490-491`) is **covered by no sweep at all** and is safe.
   (Verified: `tests/props_auth.rs:2663-2692` reads the bin; `tests/props_a1.rs:610-637` is likewise a `src/`
   sweep.) ***(ROUND-2 REMAND, 2026-09-27 — round-1 critique finding 14.***)***

### 7.3 The red-set shape (an ESTIMATE of shape and count — stage 4 §3)

**Total: ~8–9 new/reddened assertions**, shaped as a **small, fully-live** set. ***(ROUND-3 REMAND, 2026-09-27 —
round-2 critique NOTE finding 10: the property rows' live halves and the blind cells are the SAME observations,
recorded once and asserted twice, not duplicated observations; the count below says so and §7.5 names which file
owns each instrument and each spawned stub.***)***

| where | what | shape |
| --- | --- | --- |
| a **new property target** (`tests/props_sse_response_surface.rs`) | the three register rows as live HTTP + source-text witnesses | **3 fns** — `P-IM-49` (own hermetic stub spawn), `P-SM-13` (own provider-free spawn), `P-TP-11` (source-text only, no spawn) — **plus 1** budget-discipline fn (§5.4 item 6) = **4 fns** |
| a **new blind-greens target** (§7.1) | the two spawned-bin cells | **2 fns** — the stub-provider `200` fn (drives **both** the S-1 and S-2 probes on ONE spawn) and the provider-free pre-stream fn (drives **FOUR request shapes** — F-1/F-2/F-3 **plus** `?query=hello&mode=bogus` (**F-4m**), the fourth shape being a **preserved-GREEN** guard — and both negative controls, on ONE spawn) |
| **`autg34`** | one re-derived assertion + two dated markers | **1 body red→green, 2 passages re-licensed** |
| *(optional, 0 in force)* | a new doc-probe pinning the media type against the contract text | **0** — not owed; the pins' own discharge is §6 member 4 |

**Same observations or duplicated ones — decided here so a landing pass does not double-count:** the
**property** target's `P-IM-49`/`P-SM-13` cells and the **blind-greens** target's two cells are **two independent
spawned-bin observations of the same two request shapes** (each target spawns its own child; neither can call the
other's helpers — §7.5). **They are counted as TWO targets and FOUR live fns, and each row's `terms`/cap accounting
(§5.1 note 3) prices the rows' own runs, not the blind target's** — so the PBT budget's executed Σ counts the
register rows' cases, and the blind set's 2 fns are the blind gate's record (the `A2`/`AUTH` posture: a property
row's live half and the blind set's cell are separate gates over the same surface). **`autg34`'s re-derived
assertion is a FIFTH live observation of the provider-free `?query=hello` shape** — it lives in
`blind_auth_transport_greens.rs` and is **not** re-written by the new target (§6.3 R-1a). **The stub is owned by
each target that spawns it; no file owns a stub for another** (§7.5).

**No compile-red** is produced by this unit unless the spec invents a new symbol — it does **not**: the only new
symbol (§4.6) is `[[bin]]`-private, so no `cargo test` target can call it and the register layer stays
**behavioural** (§5.1 note 2, §11.2).

### 7.4 The assertion semantics each red cell must carry (so a TestWriter cannot derive a weaker cell)

| cell | the assertion it MUST carry |
| --- | --- |
| the stub-provider `200` — **probes: `/rag/stream?query=hello&mode=flat` (S-1) and `/rag/stream?query=hello&mode=vector` (S-2), on ONE hermetic stub spawn with the embed leg delayed past the bound** | status `200` **on both**; the response head's `content-type` **equals** `text/event-stream` **and appears exactly once** (the **single-value read**, copied — §7.5: a duplicate pair FAILS; a `charset`-carrying value FAILS; `contains` is NOT the assertion); the **de-chunked** body's frames are **exactly `[result, done]` for S-1** (§4.1 term 3 — frame 1's payload **equals the payload PRINTED in §4.4 term 2**) and **exactly `[error, done]` for S-2** (frame 1's `code == "embedding_unavailable"`), each `event:` label from the closed three-label family, each frame's bytes equal to the `encode_event` output of §4.4 term 2; the body is non-empty. The media type is read from the **response head**, never inferred from the body. **Term: the S-1 probe makes NO `embed` call — an ABSOLUTE, on the S-1 probe's own window:** record the copied stub's counter (`embed_calls()`, the copied U6 capability at `tests/blind_u6_vector_index_freshness_greens.rs:654`) as a **baseline immediately before** driving the S-1 probe, drive S-1, and assert **`embed_calls() == 0` after it** (not a delta — the U6 stub increments its counter inside the stub's own thread for every `/api/embed` hit, `:696`, so a boot-time or ordering-time embed leaves a non-zero baseline and a delta control would stay green over it); **then** drive S-2 and assert its reading `≥ 1` (which is what makes the S-2 shape reachable at all). ***(ROUND-4 REMAND, 2026-09-27 — round-3 critique NOTE 5, merged with validity NOTE 8: the term was a DELTA (its earlier spelling read *"is unchanged across the S-1 probe"*), while §4.1's S-1 row claims the probe makes NO `embed` call; the absolute form above reconciles the two and the baseline is recorded so the assertion is checkable either way.***)*** |
| **the mode-400 renderer's own cell (`F-4m`) — probe: `GET /rag/stream?query=hello&mode=bogus` WITH the boot token, on the SAME provider-free spawn (§7.1 cell 2)** | status **`400`** (the §11 `validation_error` status, produced at the **decode's outer gate** `src/bin/gnosis_server.rs:483-490` (`[PL-COORD]`, was `:476-483`) — before `store.rag_stream` at `:491` (`[PL-COORD]`, was `:484`) — by `resolve_query_mode`'s closed four-token set rejecting `bogus`, `src/wire/query.rs:296-304`); `content-type` **equals** `text/event-stream`, **exactly once**; the body is **exactly one** `event: error` frame whose `data:` JSON's `code == "validation_error"`, and the frame string **equals** `encode_event(&RagChunk::Error(<that probe's `ValidationError`>))`'s output (§4.4 term 2's F-4m bullet — a constructible equality). **NOT `503` and not `200` is a term here** (the mode gate precedes the readiness gate, §4.8). **This cell is the ONLY wire witness that the `Validation` arm's head survives the extraction**: §4.6 alternative 2 MOVES that arm's literal into `sse_frame_response`, and §5.1 `P-TP-11`'s limb 2 then accepts a helper call in that arm — so an implementation whose `Validation` arm renders through its **own** head-less construction (e.g. a second helper, or a local `let head = "text/event-stream";` that heads nothing) passes every other row and reddens **only here**. ***(ROUND-4 REMAND, 2026-09-27 — round-3 critique finding 1 (and its counter-implementation (c), which passed every printed row).***)*** ***(ROUND-5 REMAND, 2026-09-27 — round-4 critique finding 3: the cell's SPAWN-INDEPENDENCE is stated and its GREEN status corrected:***)*** **the cell is SPAWN-INDEPENDENT by construction** — the mode gate at `src/bin/gnosis_server.rs:483-490` (`[PL-COORD]`, was `:476-483`) **precedes** the provider probe at `:491` (`[PL-COORD]`, was `:484`), so the very same `400` + `text/event-stream` + `validation_error` frame is produced on **either** spawn (a READY/hermetic one and a provider-free one alike), and the cell is driven on §7.1 **cell 2** for **REUSE** (that spawn's cell set already reads the pre-stream renderer's media type, so no second spawn is bought) and **not because that spawn is required**. **Its header is GREEN TODAY** (`src/bin/gnosis_server.rs:128` sets the literal; the arm is the compliant one) — so this is a **preserved-GREEN regression guard**, **not** a red cell: it reddens **only** under a **head-losing extraction**, i.e. an implementation that moves this arm's head OUT of its own response-producing expression. The earlier phrase *"GREEN-able only by a correct extraction"* was **wrong on the cell's status** and is superseded here in place. |
| the provider-free pre-stream `503` — **probe: `GET /rag/stream?query=hello` WITH the boot token and NO `mode` param** | status `503`; `content-type` **equals** `text/event-stream`, **exactly once**; the body is exactly one `event: error` frame whose `data:` JSON's `code == "engine_unavailable"`; the frame string **equals** `encode_event(&RagChunk::Error(StoreError::EngineUnavailable))`'s output (§4.2 term 3 — a constructible equality, **not** a pre-fix comparison). **`503` and not `400` is a term here, for the reason §6.3 R-1a states** (the `400`-on-this-path reading is refuted; `docs/specs/engine-transport-auth-live-report.md:319-320` is the landed measurement). |
| the pre-stream `400` instances (§4.2 F-2/F-3) — **probes: bare `GET /rag/stream` and `GET /rag/stream?query=hello&topK=0`, both with the token** | status `400` **for both shapes**; `content-type` **equals** `text/event-stream`, **exactly once**; the frame's `code == "validation_error"` **for both** (the two shapes differ only in which `ValidationError` detail they carry — §4.4 term 2's per-probe `StoreError` pin — never in status, media type or wire code). |
| the frame-equality term (§4.4 term 2) | the frame strings **equal** the `encode_event` outputs of §4.4 term 2 — the **constructible equalities** (`encode_event` is untouched, `src/wire/sse.rs:40-44`), so the assertion is on a value the TestWriter computes: **the S-1 `result` frame's payload is the object PRINTED in §4.4 term 2, and the error frames' variant is the per-probe `StoreError` §4.4 term 2 pins.** ***(ROUND-1 TEXT, SUPERSEDED IN PLACE: this row read *"byte-identical to the pre-fix rendering"*.***)*** ***(ROUND-3 REMAND, 2026-09-27 — the printed payload and the per-probe variants are round-2 critique finding 2's fix.***)*** |
| `/changes` media type (**negative control**) — **its request shape is PINNED** | **the probe is `GET /changes` with the boot's hand-over token and NO query string** (the feed has **no request-side cursor** today — `src/bin/gnosis_server.rs:897-902` (`[PL-COORD]`, was `:889-894`) — so the pinned shape cannot land on a presented cursor at all; and `"0"`-on-a-`floor == 0` store would be the ANSWERED carve-out, not a refusal, `p2:4521`). Assert `200` + `content-type` **equals** `text/event-stream`, **exactly once**, **and** the body's **first frame is the cursor frame** (`body.starts_with("event: cursor\ndata: ")`), so the probe cannot be read as satisfied on the pre-head refusal arm. Landed precedent for this exact shape: `tests/blind_auth_transport_greens.rs:2196-2221`. **Unmoved** (`:961-966`; `[PL-COORD]`, was `:953-957`); the cell exists to catch an over-applying fix (§4.6's refused alternative 3). ***(ROUND-2 REMAND, 2026-09-27 — round-1 critique finding 8.***)*** |
| token-less `401` media type (**negative control**) | `401` + `content-type` **equals** `application/json`, **exactly once** + **no** `data:` in the body — **unmoved**, and **the exact-value assertion is NEW here**: `src/auth.rs:207-214` pins `application/json` (literal `:210`) and the **landed blind cell pins the absence of `text/event-stream` only** (`tests/blind_auth_transport_greens.rs:1979-1989`: `assert_ne!` + `!body.contains("data:")`), so **this cell is the first exact-header assertion of that value**. ***(ROUND-2 REMAND, 2026-09-27 — round-1 validity finding 4; §1.2 row 6 and §2 state the same scoping.***)*** |
| the pointer witness (`P-SM-13`'s source-text half) | the **`QueryDecodeError::Transport(e) => decode_error_response(&e)` match-arm body** (`src/bin/gnosis_server.rs:133` — `[PL-COORD]`, was `:121`) — **for this BRACE-LESS arm the region is THE ARM'S OWN EXPRESSION TEXT** (from the arm's `=>` up to the `,` that ends it in its `match`; §4.5 item 4's one rule, whose braced spelling is the brace-matched body — the sibling `Validation` arm's literal at `:120` (in the helper the arm now calls; `[PL-COORD]`, the pre-landing spelling was that arm's own `:128`) is **not** in the region and is **not** a counterexample, and a literal brace-match run from `:133` to the enclosing `match`'s `}` (at `:140`; `[PL-COORD]`, was `:133`) **would** swallow it, which is why the brace-less spelling is stated), and in that region: (a) **positive** — the comment-stripped text contains the call `decode_error_response(&e)`; (b) the same comment-stripped text contains **no** `text/event-stream` literal; (c) **counter-control** — a body reduced to a comment-only literal (e.g. `// text/event-stream`) or rewritten to return its own `(status, [(CONTENT_TYPE, "text/event-stream")], body)` **FAILS** (a) (the positive form is what makes the absence half non-vacuous). ***(ROUND-2 REMAND, 2026-09-27 — round-1 validity finding 3 + critique finding 5. ROUND-4 REMAND, 2026-09-27 — round-3 validity NOTE-7: the region was printed as *"brace-matched from the arm's `=>` to the arm's closing brace"*, which the landed BRACE-LESS arm does not have.***)*** |

**Harness notes the TestWriter must observe:** a chunked `200` body must be de-framed before its frames are read
(the `dechunk` precedent at `tests/blind_auth_transport_greens.rs:2108-2138`, whose identity property on a
length-delimited body is what keeps the other probes valid — **the copy's home is §7.5**); the driver must stop
reading at its own socket timeout (the feed's steady state writes no further frame); and every spawn must read the
hand-over token frame from the child's stdout (§7.1) or the probe answers `401` — which is a **different** cell
(§4.3 row 4).

### 7.5 The copied instruments' homes (one table, so no instrument is assumed reachable across targets)

**Each `tests/*.rs` file is its own crate** (`Cargo.toml` declares no `[[test]]` sections, no `[features]`, and no
`tests/common` module exists — a `^mod `/`include!` sweep over `tests/` finds nothing), so **no helper or type is
importable across targets**: `tests/props_auth.rs`'s `struct Resp`/`fn header_count` are **module-private to
`props_auth`** (`:536-578`, method at `:551-556`), and the same holds for every instrument below. **What follows is
the ownership table the TestWriter must implement.** ***(ROUND-3 REMAND, 2026-09-27 — round-2 validity NEW-2 +
round-2 critique finding 5 + NOTE finding 14.***)***

| instrument (its landed original) | what it is | who owns the COPY after landing |
| --- | --- | --- |
| **the single-value header reader** — `header_count`, `tests/props_auth.rs:551-556` (its input `Resp.headers` comes from `props_auth`'s own `read_response`, `:615-669`) | a case-insensitive **count of one header name** over the parsed head, so a duplicate `content-type` field is observable. **`header_count` IS used today** at `tests/props_auth.rs:1541`, `:1639`, `:1744`, `:3551` — **but always on `www-authenticate`, never on `content-type`** | **BOTH** new targets copy it **as a private fn of their own module** (the property target and the blind-greens target — each its own `struct` + reader). **The originals are untouched; `props_auth`'s own four uses are unmoved, and this unit claims no new use of `props_auth`'s copy.** **The duplicate-field semantics must be preserved: the reader parses the head into a `Vec<(String, String)>` and pushes ONE entry per header LINE** (the `props_auth` form, `:635-647`) — so a re-ordered pair, a second `content-type` line and a trailer `content-type` are all counted as separate entries. **A reader that collapses duplicates into a map FAILS the `exactly once` term silently and is a wrong instrument.** |
| **the chunked de-framer** — `dechunk`, `tests/blind_auth_transport_greens.rs:2108-2138` | HTTP/1.1 `Transfer-Encoding: chunked` de-framing, tolerant of a truncated final chunk, and the **identity** on a length-delimited body | **BOTH** new targets copy it. **The blind-greens target needs it for the `/changes` control** (whose live `200` is chunked — `:2100-2107`); **the property target needs it for every `200` body its rows de-frame** (`P-IM-49`'s S-1/S-2 frames). |
| **the comment stripper** — `strip_comments`, `tests/blind_auth_transport_greens.rs:113-134` (applied in that file at `:226-232`) | Rust source with line and block comments removed | **BOTH** new targets copy it: **the blind-greens target** for the pointer witness's source-text half (§7.4's last row — a cell, not a register row) and **the property target** for all three `P-TP-11` limbs. **One spelling hazard is disclosed rather than fixed:** the landed `strip_comments` deletes a `//` or `/* */` run **anywhere**, including inside a string or raw string; the inverse reading is safe (it can only *remove* text, so a literal it deletes was inside a comment in every case this row relies on), so the counter-implementation "comment-only literal" is still excluded by the **positive** form — **a row must not be read as if the stripper were a Rust lexer.** |
| **the hermetic Ollama stub** — `Stub`, `tests/blind_u6_vector_index_freshness_greens.rs:610-657` (with `embed_calls()` at `:654`) | a minimal Ollama-compatible loopback stub with configurable `tags_delay`/`embed_delay` and an embed-call counter | **BOTH** new targets copy it (the property target's `P-IM-49` row spawns with it; the blind-greens target's first cell spawns with it). **The S-1 probes' no-embed term needs the counter read ABSOLUTELY (`== 0` after the S-1 probe, over its recorded baseline); the S-2 probe needs `embed_delay` > the embed bound.** |
| **the spawn helper** — `Spawned::start(extra)`, `tests/blind_u6_vector_index_freshness_greens.rs:487-533` (its env-strip list at `:496-503`, its hand-over-token read at `:512`) | spawns the built bin on a free port with the provider vars, the U6 knob and `GNOSIS_SERVER_STORE_PATH` removed, applies `extra`, reads the token frame from stdout, registers it | **BOTH** new targets copy it. **The property-free second spawn form is the SAME helper driven with NO `extra`** (equivalently `spawn_live(None)`'s strip list, `tests/blind_auth_transport_greens.rs:682-694`) — **one helper, two spawns**, not two helpers. |
| **the tokenizer the limb-2 predicate reads** — a NEW, target-local helper (no landed counterpart to copy) | comment-stripped Rust source text → a token sequence in which a **string literal is ONE token** (its quotes and its contents, with `r#"…"#`/`r"…"` raw forms and escaped quotes handled as one unit) and **`.header(` is ONE indexable token** | **The property target writes it** (the blind-greens target does not evaluate limb 2's predicate; its source-text cell is the pointer witness, §7.4's last row). **This row exists because the predicate's terms are token terms and §7.5's stripper is explicitly NOT a lexer** (§7.5's first row): **membership is decided on this tokenization** — the `"text/event-stream"` string-literal token must lie inside the argument list of the heading `.header(…)` call (the call's own token span, nested sub-expressions included) or inside a `CONTENT_TYPE` slot — so a naive byte search, and a comparison of *indices* between loose occurrences, are both WRONG INSTRUMENTS (§5.1 limb 2 item 3's membership rule states the contract; this row states the instrument). ***(ROUND-6 FINAL REMAND, 2026-09-27 — round-6 critique finding 2: the predicate had no named tokenizer, so the token spans it defines were left to invention.***)*** |
| *(not copied)* the `props_auth` raw driver `probe`/`read_response` | the `props_auth` file's own HTTP driver | **Not copied as such:** the new targets use their **own** driver — the spawned-bin targets need the hand-over-token read and the chunked read, which the `props_auth` driver's `Content-Length`/chunked branch already has (`:648-669`) but which is unreachable across crates. **Each new target's driver must keep the two properties the term relies on: (i) one entry per header line; (ii) de-chunking before the frames are read.** |

**No fifth copy of anything, and no shared `tests/` module** — a `tests/common` module would be a new target every
census sweep sees (§7.2 trap 1), and the duplication above is the accepted price (§7.1). **THE TOKENIZER ROW IS
NOT A FIFTH COPY:** it has no landed counterpart (the table's other five rows each copy a — or, for the driver row,
decline to copy an — existing instrument), so it adds one new target-local helper and **removes** nothing from the
disclosure above. *(ROUND-6 FINAL REMAND, 2026-09-27.)*

**READING RULE for every `header_count("content-type") == 1` in this file (§4.1 term 2, §4.2 term 2, §5.1, §7.4):
it means the target's OWN COPY of the single-value reader (§7.5's first row) — never `tests/props_auth.rs`'s
method, which is unreachable from any other target.** ***(ROUND-3 REMAND, 2026-09-27 — round-2 validity NEW-2 + §17
row `N-2`.***)***

---

## 8. The bin source-text witnesses (what a response-arm edit could move — and why it does not)

**These are IN-UNIT as a spec obligation** (stage 3 §5 item 6; stage 4 §4.1 item 8). None of them may be edited by
this unit; the section exists so a landing pass knows what stands behind its edit.

### 8.1 The sweeps over `src/bin/gnosis_server.rs`, each with its home and what it protects

| sweep | home | what it protects | moved by this unit? |
| --- | --- | --- | --- |
| `ROUTER_ROUTE_CALLS = 18` + the `fn router(` item-region `.route(` count | `tests/props_auth.rs:398`, `:1302-1310` | the router/route census (21 rows over 18 calls) | **no** — a header edit adds no route |
| `wrap_with_transport_auth` count `== 1` + its fallible (`match`/`?`) shape | `tests/props_auth.rs:1276-1298` | the AUTH wrapper's single site | no |
| the **five-move textual order** (`generate_declared_secret` → `try_from_declared_bytes` → `wrap_with_transport_auth` → `write_secret_line` → `TcpListener::bind`) + `axum::serve(` `== 1` | `tests/props_auth.rs:1326-1338`, `:1321-1323` | the boot order and the single serve call | no — the renderer is not one of the five moves |
| the **seal-arm structure counts `1/2/1/1`** over four seam calls, ±12-line window **closing on `l.trim() == "}"` or `l.trim() == "};"`** (`:2331-2337`) | `tests/props_auth.rs:2294-2342` | the three refused classes' arms | no — the SSE arms are far from the seam calls (the `:1255` region) |
| the **closed configuration-read set** (`std::env::var(` `== 4`; `var_os`/`env!`/`option_env!` `== 0`; `args()` `== 1`) **over the bin only** | `tests/props_auth.rs:2663-2692` | that no new read can hide **in the bin** | **no — and this is why the fix adds none** (§7.2 trap 2) |
| the **`22 = 13 + 9` count-site census** over the pre-`A2` test-file set | `tests/props_a2.rs:650-682` (`EXCLUDED` five names), `:3338-3365` | that no new route/endpoint count site appears anywhere in `tests/` | **no — provided the new target adds none** (§7.2 trap 1) |
| the **boot-region needle counts** (`load_derived_artifacts(`, `compose_boot_indexes(`, `build_boot_vector_index(` ≤ 1, `DerivedIndexes {`, `vectors: built.ok().flatten()`, `swap_snapshot(`) plus the probe → load → compose → install order | `tests/dd1_gate4_host_findings.rs:556-616` | the boot's load-or-rebuild step | **no** — see §8.2, the reason is **not** the region bound |

### 8.2 The boot-region claim, stated CORRECTLY (stage 4's correction to stage 3)

`boot_region(bin)` is `bin.find("fn parse_port") .. bin.find("TcpListener::bind")`
(`tests/dd1_gate4_host_findings.rs:556-560`) — i.e. `:65 ⇒ :1292` in the landed bin (`[PL-COORD]`; the pre-landing spelling was `:65 ⇒ :1284`), which **does** span the
handler arms (`:492-507`; `[PL-COORD]`, was `:485-499`). **Stage 3's table said the arms were "outside" the region; stage 4 measured that they
are inside, and that the sweep is unmoved anyway.** **The protection is the NEEDLE SET, not the region bound:**
none of those needles matches a response-construction edit, and the renderer inside the region (`:126-141`, fn item `:131-141`; `[PL-COORD]`, was `:119-134`)
matches none of them either. A landing pass must therefore **not** read the region bound as a guarantee.

### 8.3 No test pins the literals or the arms **by name** (and the qualified "first" claim)

A sweep of `tests/` finds **no** source-text needle for `sse_decode_error_response`, `rag_stream_handler` or
`decode_error_response`, and **no** source-text count of the `text/event-stream` literal. That is why **either**
pattern (§4.6) reddens nothing by name.

**`P-TP-11` is the first machine check of the bin's CONSTRUCTION SHAPE — that qualified claim, and NOT the bare
claim that no test machine-checks an SSE head.** ***(ROUND-3 REMAND, 2026-09-27 — round-2 critique finding 8: the
unqualified wording was self-undercut by two landed precedents, which are named here so a landing pass does not
re-derive them.***)*** The precedents that bound the claim:

- **`tests/blind_auth_transport_greens.rs:2027-2034`** — the landed `AUTH` `§14 item 2` cell compares the spawned
  **bin's** rendered bytes for the `401` against the **lib-level** layer's bytes (`spawn_lib_router`, `:2028`): a
  machine check of a **rendered response**, by name-free byte equality, for the `401` render — **already landed
  before this unit.**
- **`tests/blind_u4_cursor_paged_reads_greens.rs:1817-1826`** — the U4 cell compares `encode_event`'s output
  byte-for-byte (`frame.starts_with("event: done\n")` plus the `decode(encode(x)) == x` round-trip): a machine
  check of a **frame string** — **already landed before this unit.**

**So the claim this file makes is exactly:** `P-TP-11` is the first machine check of the **bin source text's
construction shape** (which block builds which `encode_event`-carrying response, and with which head) — **not** the
first check of an SSE head, not the first `encode_event` check, and not the first bin-vs-lib comparison. **The two
precedents are cited rather than re-derived: a landing pass must not write a third cell of either kind.**

### 8.4 The literal census (the hand-maintained figure, and its in-force reading)

- **The defect row's instrument:** `docs/defects.md:78` (`[PL-COORD]`, was `:76`) prints *"**three** sites, none of them this arm"* — the
  supervisor re-measured it at spec-gate time and it is the count in force today.
- **Measured this pass:** the bin carries the literal on **three** physical lines — `:128` (the pre-stream
  renderer's header), `:883` (**doc prose** inside `changes_feed_handler`'s doc comment) and `:955` (the feed's
  header). ***(POST-LANDING (PROOFREADER gate, 2026-09-27) — the figure in force on the LANDED tree is **FOUR**
  (`[PL-CENSUS]`), measured by a literal sweep of `src/bin/gnosis_server.rs`: `:120` (the helper's tuple entry —
  where the pre-fix renderer's own `:128` literal now lives), `:498` (the success arm's `.header(…)`), `:891` (the doc
  prose), `:963` (the feed's header). This is exactly the post-fix figure this bullet predicts below.***)*** **Stage 4 §2.1 #3 measured FOUR occurrences**; that count does not reproduce against these bytes on this
  reading, and it is most plausibly the **post-fix** figure under the chosen pattern (**four**: helper + prose +
  feed + the success arm's inline literal) — **and the landed measurement confirms that reading**. **Both reviewer legs of round 1 independently re-measured and CONFIRMED
  the three** (`archive/reviews/2026-09-27-sse-response-surface-spec-gate-round1.md`'s census section), and stage 4's
  *"four"* is **withdrawn** in the gate-1 record's close block; the `tests/` sweep's file count is **four** (stage 3's
  *"5 files"* is **withdrawn** likewise). It is recorded, not smoothed (§12 item 5).
- **Post-fix, by pattern:** **five** sites under alternative 1 (the two arms' inline literals added to today's
  three); **four** under the chosen alternative 2 (the helper + prose + feed + the success arm) — **the landed
  pattern is alternative 2 and the landed count is FOUR** (`[PL-CENSUS]`, measured above).
- **Consequence for the discharge (member 3):** the row's census cell must be re-stated as the **invariant** that
  `P-TP-11` machine-checks, with the measured post-fix figure as its evidence — **never** as a bare count that a
  later edit invalidates.

---

## 9. The `P-2` docs-only rider (typed, **non-code**)

**Authority:** stage 1 §16–29 (the refutation), stage 3 §4(b)/§5 item 7, stage 4 §2.3/§4.2 item 9 — **confirmed at
both later stages: the row's premise is FALSE and no code path change is owed.**

### 9.1 The refutation, restated in terms a TestWriter can rely on

`Query<HashMap<String, String>>` is **infallible** for that target: `serde_urlencoded::from_str` deserializes into
a `HashMap`, so duplicate keys are **last-wins** and malformed percent-escapes decode **lossily** via
`form_urlencoded`. The row's own trigger example `?mode=a&mode=b` therefore yields `mode == "b"` and **no**
`QueryRejection::FailedToDeserializeQueryString` is ever constructed — **there is no rejection arm, and nothing
bypasses `decode_error_response`** (additionally: the SSE decoder has **no** `Transport` constructor at all,
§2). Giving the row a remedy would require inventing a **sixth** transport spelling in a five-variant closed
domain, barred by the landed domain assertions.

### 9.2 The rider's obligation (docs-only; **no** code, **no** test, **no** census, **no** register row)

| artifact | `file:line` | the edit |
| --- | --- | --- |
| `p2` §5.5's **"One shared rendering"** enumeration | `docs/specs/p2-gnosis-server.md:2290-2293` (the sibling clause's discharge marker at `:1634` — `[PL-COORD]`; the pre-landing spellings were `:2231-2234` and `:1578-1581`) | an added clause naming the **two paged-read routes as a stated disposition**: their extractor is shared (`src/bin/gnosis_server.rs:719`, `:729`; `[PL-COORD]`, was `:711`, `:721`) and is **infallible for that target**, so **no rejection arm exists and nothing bypasses the renderer** |
| `p2` §5.5's SSE carve-out cell | `docs/specs/p2-gnosis-server.md:1631-1636` — its discharge marker at `:1634` (`[PL-COORD]`; the pre-landing spelling was `:1584-1589`) | the rider **cites** this carve-out (the unit lands inside it); it does **not** amend it |
| the two paged-read routes' response surface — **stated disposition only** | `src/bin/gnosis_server.rs:716-732` (`paged_read` `:742-747`; `[PL-COORD]`, was `:708-724` / `:734-739`) | pages are JSON objects and errors go through the shared `transport_error_response`; **no media-type drift** (verified independently: no `text/event-stream` literal anywhere in the paged-read region) |
| **`docs/defects.md:81`'s `OPEN` status word** (the `P-2` row itself) | `docs/defects.md:81` (`[PL-COORD]`; the pre-landing spelling was `:79`) — the **`P-2` — the SSE route's `Query<HashMap<String, String>>` extractor rejections bypass the shared decode-error renderer (pre-existing)** row | **the status word `OPEN` is a STALE-STATUS cell of this unit's rider** and is re-pointed **in the same pass as the rider**: the row's premise is **REFUTED** (no rejection arm exists, §9.1) and **this rider is its discharge**, so its `OPEN` word must carry a dated marker naming this unit, exactly as member 3 flips `:76`'s and `:81`'s status words. **The row's STATUS WORD itself stays the supervisor's to set** — what this unit owes is the marker that makes the refutation auditable in the row that carries the refuted premise. ***(ROUND-2 REMAND, 2026-09-27 — round-1 critique MUST-FIX finding 2.***)*** |

### 9.3 The rule about probes (so the rider cannot over-grow)

- **No register row attaches to the refuted premise**, and **no rejection probe** may be written for it: a
  rejection test would assert behavior the landed mechanism **cannot** produce.
- **If a probe is kept at all, it is a NEGATIVE one — last-wins — and its accepted outcome set is PINNED.**
  ***(ROUND-1 TEXT, SUPERSEDED IN PLACE: this bullet read *"`GET /rag/stream?mode=a&mode=b` yields `mode == "b"`,
  i.e. no extractor rejection and no bypass; a `400` may only arise from the route's own validation (mode token
  unrecognized, empty query — §4.2 F-2/F-3), never from a duplicate-key rejection."***)*** **ROUND-2 REMAND,
  2026-09-27 — round-1 critique finding 3 (the round-1 sentence was self-falsifying for the probe it named, since
  a *well-formed* duplicate-key probe is **last-wins** and the surviving token decides the outcome).** The probe's
  **accepted outcome set**, with **the exact request shape it is driven with**:

  | request shape (driven on the **provider-free** spawn of §7.1 cell 2, **with** the boot token) | accepted outcome | why |
  | --- | --- | --- |
  | `GET /rag/stream?mode=a&mode=b` (no `query`) | **`400`** + `validation_error` — the route's own validation, **not** an extractor rejection. **Two gates could produce it and BOTH are the same cell's accepted outcome: the surviving token `mode == "b"` is unrecognized (decoded at `src/wire/query.rs:158` ⇒ `sse_decode_error_response`, §4.3 row 1), AND (independently) the empty `query` is `validate_rag_options`' own rejection (§4.2 F-2).** The cell asserts `400` + `code == "validation_error"`; **it does not pin WHICH of the two fired** | last-wins ⇒ `mode == "b"`, an **unrecognized token**; the empty query is the second, independent rejection; **both** are the route's own paths (§4.3 row 1 / §4.2 F-2) |
  | `GET /rag/stream?query=x&mode=a&mode=b` | **`400`** `validation_error` — `mode == "b"` is unrecognized, and the **`mode` token check is the OUTER gate**: it runs at `src/bin/gnosis_server.rs:476-483` **before** `store.rag_stream` is called at `:484`, so the readiness gate is **never reached** for this shape | the token check precedes the readiness gate (§4.8). ***(ROUND-2 TEXT, SUPERSEDED IN PLACE: this row read *"**`400`** (`mode == "b"` unrecognized) — **and on a non-`Ready` engine a well-formed shape may instead answer `503`** (`EngineUnavailable`) when the surviving token **is** recognized"*** — a **self-falsifying tail**: the probe is pinned to the provider-free spawn, the surviving token here is **unrecognized** (so the shape is not "well-formed"), and the outer gate means the readiness answer is unreachable for it. Round-2 critique finding 6; the `503` half is **relocated to row 3**, where the surviving token IS recognized.***)*** |
  | `GET /rag/stream?query=x&mode=flat&mode=flat` (a **well-formed** duplicate) | **`503`** `engine_unavailable` on the provider-free spawn (**`200`** on the stub spawn of §7.1 cell 1) — i.e. **the route's own outcome**, not a rejection. **This is the ONLY row of this table whose outcome is the readiness gate's** (the surviving token is recognized, so the decode passes and `store.rag_stream` runs) | last-wins with a recognized token ⇒ the duplicate key is invisible to the route |
  | **any** of the above | **NEVER an axum extractor rejection** (no `FailedToDeserializeQueryString`, no plain-text `400` produced by the extractor) — that is the **refutation** this probe records | `Query<HashMap<String,String>>` is infallible for that target (§9.1) |

  Such a probe is **optional** and, if landed, carries **no** register row, **no** cap and **no** `400`-only claim.
  **A landing pass must not double-count it against `autg34`'s re-derived cell (§6.3 R-1a): they are TWO
  observations of DIFFERENT request shapes on the SAME spawn form.** ***(ROUND-3 REMAND, 2026-09-27 — round-2
  critique NOTE finding 15.***)*** The rider's probes drive **duplicate-`mode`** shapes
  (`?mode=a&mode=b`, `?query=x&mode=flat&mode=flat`) to observe **last-wins**; `autg34`'s re-derived cell drives
  **`?query=hello`** (no `mode` at all) to observe the **media type** on the pre-stream arm. **They share only the
  spawn form (`spawn_live(None)`-equivalent); their assertions are disjoint, so a landing pass may write both, and
  neither satisfies the other** (the rider is docs-only and carries no register row; `autg34`'s cell is member 1's).
  **If only one is landed, the rider's probe is the optional one** (it is *"optional"* above) **and `autg34`'s cell
  is not.**
  ***(DOC-REVIEW gate 8, 2026-09-27 — the row above prints the OUTER-GATE coordinates as `:476-483` and the
  `store.rag_stream` call as `:484` (its original round-2 spelling for §4.8's gate order); the landed tree reads
  `src/bin/gnosis_server.rs:483-490` for the decode's outer gate (its early return at `:489`) and `:491` for
  `match store.rag_stream(&query, &options).await`. The `:476-483`/`:484` spelling is KEPT as the spec-gate-time
  record; the landed pair is printed here and in §19's first doc-review clause, and the row's own terms
  (`400 validation_error`, the outer gate preceding the readiness gate) are unmoved.***)***
- **No `p2` register row is claimed** for the rider (the p2-side layer stands at `310 ≤ 400`, §5).

---

## 10. The three non-goals and the out-of-scope set — with their protecting instruments

§1.2 carries the full table. **Restated in the shape the gate asks for** (each non-goal with its instrument):

1. **`/rag/query`'s decode path** — protected **structurally**: it takes `body: String`, renders through the shared
   `decode_error_response` (`:81-94`), and its media type is pinned `application/json` (`p2:1532-1535`);
   `p2:1631-1633` states the split (`[PL-COORD]`, was `:1584-1589`).
2. **`P-1`** — protected by `docs/defects.md:78`'s own disposition (*owner = a later transport unit*; *a cap must
   not be invented inside a decode-path unit*) **and** by the landed count cells
   (`tests/props_auth.rs:2663-2692`; `tests/dd1_durable_store_conformance.rs:2019-2036`), which make an accidental
   fifth read a red test.
3. **Any new live battery row** — protected **machine-wise** by `autg26` and `a2g23` (§7.1).
4. **The `P-2` rider** — the **fourth statement**, docs-only, with **no** row and **no** probe (§9).
5. **The `p2:4599` `/engine/status` media-type ambiguity** (`[PL-COORD]`, was `:4520`) — **out of scope, one clause** (§1.2 row 5): it is a
   different route, pin and observable; absorbing it would **owe a `docs/decisions.md` row**, and that boundary is
   what §4.5's ruling is stated against.
6. **The `/changes` route, its refusal arm, the AUTH `401`, the paged reads' JSON surface, and the unreachable
   `Transport` arm** — all **out of scope** and named so the omission is auditable: already compliant / by pin /
   kept (§4.5).
7. **The verb set, and `HEAD`** — ***(ROUND-2 REMAND, 2026-09-27 — round-1 critique finding 12.***)*** the verb set
   is **frozen** and **`HEAD` is unasserted** (§1.2 row 7): axum's `MethodRouter` auto-answers it from the `GET`
   route, so a `HEAD` probe would exercise the same head the `GET` cell pins while adding a new live probe shape;
   this unit adds **no** row and **no** cell for it. ***(ROUND-3 REMAND, 2026-09-27 — round-2 critique NOTE finding
   13: the "same head" claim is now EXPLICITLY UNASSERTED in ONE clause, §4.3.1, which §1.2 row 7, §4.3 row 7 and
   this item all read through; no other clause states or implies it.***)***

---

## 11. The layer statement (RCA-12)

### 11.1 Both layers, split

| layer | in force here |
| --- | --- |
| **Envelope / pure layer** | **UNTOUCHED.** No `src/wire/` pure fn, no `request_decode_status`-shaped mapping, no code-domain change, no new `DecodeError`/`StoreError` variant. A media-type pin on a response class is **not** a pure-function property. |
| **Assembled / renderer / app layer** | the fix **and its falsification** live here: the two arms (`src/bin/gnosis_server.rs:492-502`, `:503-507`; `[PL-COORD]`, was `:485-490`, `:491-499`), reached through a **spawned-bin HTTP battery** (§7.1). |
| **Source-text (shape only)** | `P-TP-11` — proves the **code shape**; proves **no** behaviour. |
| **Test-side meta** | the 4th budget witness (§5.4 item 6) — proves the caps/terms discipline, nothing about the engine. |

**The `[x]`-discipline clause (the sibling specs' layer statement carries its equivalent; stated here so this
file's layer cannot be read as a claim that a green *proves* the media type) —** ***(ROUND-2 REMAND, 2026-09-27 —
round-1 validity finding 9; the sibling phrasing is `docs/specs/engine-transport-auth-spec.md:84-87` and
`docs/specs/a2-override-routes-spec.md:59-62`, and the same discipline appears on this repo's `[x]`-marked
checklists.***)*** **NO GREEN AT ANY LAYER PROVES THE MEDIA TYPE; ONLY THE PIN'S TEXT DOES.** Every claim in this
file is a **contract** claim: the media type is realized only by **the pin's own wording** (`p2:1486-1490`,
`engine-wire-contract.md:411-415`, `p2:4598`; `[PL-COORD]`, the pre-landing spellings were `p2:1463-1468` / `:399-403` / `:4519`) and the behaviour is realized only by the red set → green → the
property layer → the blind set → the live cell chain (§7). **A green here states that the assembly AGREES WITH the
pin; it never substitutes for the pin.** Concretely: a `[x]` on a checklist of this unit's cells — at any layer,
including a live spawned-bin green — **must not** be read as *"the SSE surface is correct"*; the correct reading is
*"the assembled bin's head matches the text the pin already fixed."*

### 11.2 The mandatory DONE-row sentence (must appear in kind)

*"The green here is **assembled/renderer-level**, observed over a spawned bin, plus **one bin source-text witness**
(which proves shape, not behaviour). No green in this unit is an 'envelope/pure' green, and **no node-green may be
reported as 'the app works'** — this unit has no UI, no MCP surface and no app; it pins one media type on one
route's response construction."*

**A live battery here means a spawned-bin HTTP battery** (the `R-Ln` rows' form) — **never** a rendered app, and
**no live row may claim a UI observation**.

### 11.3 Is the user-flow-audit live gate triggered? — **NO**

`docs/specs/user-flow-audit.md` (and any §7.1 in it) **does not exist in this tree** — recorded at
`docs/specs/engine-transport-auth-live-report.md:407-408` (*"`docs/specs/` carries no `user-flow-audit.md` in this
tree (measured: `ls docs/specs | grep -i user-flow` ⇒ no match)"*) and re-verified by the stage-4 record and the
supervisor's own glob/grep. Consequences, stated plainly: **(i)** no matrix exists to satisfy; **(ii)** more
fundamentally this unit **has no UI at all** — Gnosis is a headless Rust backend with no MCP and no GUI surface
(`AGENTS.md` D4), and this unit is strictly an HTTP response-header property of a spawned bin; **(iii)** the
`D-GP-UFA` duty is therefore **not triggered** and **must not be claimed by this unit's spec**. The convention gap
(a stage brief citing a file this tree does not carry) is the convention owner's (§12 item 9).

---

## 12. Open / parked items, with owners and triggers

| # | item | owner | the trigger that closes it |
| --- | --- | --- | --- |
| 1 | **The literal census as a hand-maintained figure with no test behind it.** **DECISION (this spec): YES — `P-TP-11` machine-checks it**, in the **invariant** form (minimum-one-in-handler + no-unheadered-construction + not-a-stamp), **never** as an occurrence count (§5.5, §8.4). | **this unit** (register row `P-TP-11`, plus member 3's re-stated census cell) | the row's green, plus the row's discharge evidence naming the measured post-fix figure. |
| 2 | **The `Transport(_)` branch's future reachability.** Unreachable today; if a later unit makes the SSE decode path transport-fallible, the JSON fallback's pin becomes **testable at the wire**. | the **future unit** that adds a `Transport` constructor to the SSE decode path | any new `Transport` constructor on `src/wire/query.rs:151-162`'s path, or any change to the branch's shape. **§4.5's pointer clause — and §4.5 item 3's stated guard limit — is what stops that unit from "fixing" it into `text/event-stream`.** |
| 3 | **The residual: the F-2 rationale is only PARTIALLY made true.** After the fix the transport-failure fallback still answers `application/json` on an SSE route (`src/bin/gnosis_server.rs:133` (the `Transport` arm) / `:126-133` (the renderer's doc comment plus that arm); `[PL-COORD]`, the pre-landing spelling was `:117-121`; `engine-wire-contract.md:1181-1185` at spec-gate time, its discharge marker at `:1212`; `p2:1584-1589` at spec-gate time, its discharge marker at `:1634`), so a consumer still special-cases **one** branch. **Contract-pinned, NOT a defect** — stated so no later reader takes `p2:1490-1492`'s rationale as absolute (`[PL-COORD]`, was `:1467-1469`). | **none** (contract-pinned) | a future unit that changes the transport-failure fallback's shape — which owes a decision row (§4.5 boundary). |
| 4 | **`p2:4599`'s `/engine/status` media-type ambiguity** (`[PL-COORD]`, was `:4520`). Out of scope by §1.2 row 5 / §10 item 5. | a **later transport/status unit** (the cell's own home) | that unit's spec; **absorbing it here would owe a `docs/decisions.md` row**. |
| 5 | **The literal-census count discrepancy** — stage 4 §2.1 #3's *"**four** occurrences today"* does not reproduce against the bytes this pass read (**three** physical lines: `:128`, `:883` prose, `:955` — `[PL-CENSUS]`: the landed figure is **four**, at `:120`, `:498`, `:891`, `:963`); **both round-1 reviewer legs independently re-measured and confirmed the three, and the change-analysis's "four" is withdrawn** in the gate-1 record's close block (as is stage 3's *"5 files"* for the `tests/` sweep, which is **four** files). | **the landing pass's discharge evidence + the doc-review gate (gate 8)** | member 3 lands with the invariant form, which is **immune** to the count either way — so the item closes on member 3's marker, not on a recount. |
| 6 | **The discharge-set arithmetic** — stage 4 §2.2's prose (*"nine line-ranges across six files"*) vs its own printed table (thirteen ranges with MOVED #12–#15; fourteen with §12's fifth cell; sixteen with round 2's `p2:4519` + `greens.md:31`; **and SEVENTEEN, ACROSS EIGHT FILES, with round 3's member-5 addition `docs/HANDOFF.md:204-210`**). §6.1 now prints the derivation **per member** (member 1 = 2, member 2 = 4, member 3 = 3, member 4 = 7, member 5 = 1 ⇒ **`2 + 4 + 3 + 7 + 1 = 17 line-ranges`** across the eight named files) and makes **the printed list the authority**. | **supervisor / doc-review gate** | the landing pass discharges **every printed range** (now seventeen); the count itself needs no reconciliation beyond this record. ***(ROUND-4 REMAND, 2026-09-27 — round-3 validity NEW-4: the previous reading printed *"seventeen"* for the pre-member-5 set and *"eighteen"* after it, while the table holds 17; the per-member derivation is printed so the figure is checkable. `17 line-ranges across 8 files` is now stated consistently in §6.1, §13 and this row.***)*** |
| 7 | **The new target's housing/naming** (one new file for both cells vs the `503` cell beside `autg34`). **No in-repo rule found** (stage 4 §9 item 7). | **this spec** (decided: **one new target**, §7.1) | the red set's file list. |
| 8 | **The battery's `R-L10` `Precondition` cell's *"…which is OWED"* clause** (`docs/specs/engine-transport-auth-spec.md:1621`) — an `AUTH` close-out item that sits in a file this unit's discharge touches. | the role that owns the battery's long rows | unrelated to this unit; **do not fold it in** — named so the touching is auditable. |
| 9 | **UNVERIFIED items carried forward, stated as such:** (a) whether any **suite-level** RCA-12/layer rule exists outside this repo (the in-force `AGENTS.md` carries RCA-5 only) — the local rule applied here is taken from the sibling specs' own in-repo layer statements; (b) `docs/specs/gnosis.md`'s exact line for stage 1's *"no media type pinned"* finding (carried on stage 1's citation; stages 3–4 did not re-read it); (c) whether a `user-flow-audit` convention lives **outside** this repo (the file is absent **here**, measured). | supervisor / convention owner | a canonical/upstream read, or the file appearing in this tree. |
| 10 | **UNVERIFIED reach (disclosed, not hidden):** the tails of the long single-physical-line cells in `tests/props_auth.rs`, `tests/props_a2.rs`, the `AUTH` spec, and the battery's `R-L4`…`R-L10` rows were read under a **per-line window**; **no claim in this spec depends on an unread tail.** | a wider-read pass if a claim must be strengthened | nothing in this file's verdict rests on an unread tail. |
| 11 | **`docs/specs/engine-transport-auth-greens.md:33`'s in-force clause** — `[PL-COORD]`, the pre-landing spelling was `:31`; the landing pass's marker sits at `:33` ***(ROUND-2 REMAND, 2026-09-27 — round-1 critique MUST-FIX finding 1.***)*** the doc-review cell that resolved `RED-2` states *"two independent measurements … that the route cannot satisfy the strict half in any environment state (its success arm sends no media type)"* — the same clause class as the live report's `:316` — as an **in-force resolution**. It is now **member 2's third instance** (§6.1), owed a dated re-dating amendment in the landing pass. | **the landing pass** (member 2) | member 2's marker lands in that file; **the file's own count is unmoved** (a dated marker, not a new cell). |
| 12 | **`docs/next-steps.md:1134` — CLOSED on the supervisor's read (round-5): the citation is NOT stale.** The line **IS** the `SSE-RESPONSE-SURFACE` `## OPEN` row: the `## OPEN` heading sits at `docs/next-steps.md:1130` and `:1134` is that row, confirmed by a `grep` of `docs/next-steps.md` for the unit id (the round-3 pass's reading could not re-confirm the line and left it UNVERIFIED, which is the finding this row closes). **The site is §6.2's TRACKER CROSS-FILE POINTERS row — not *"§6.2 item 10"*** ***(ROUND-6 REMAND, 2026-09-27 — the pointer is re-pointed: §6.2 is a single table whose tracker-pointers row **is** the one that carries `docs/next-steps.md:1134`, and §12 item 10 is this section's unrelated *"UNVERIFIED reach"* item — the two were conflated in the earlier pointer.***)*** (see §6.2's own row for the printed statement of the same closure). **The only staleness at that site is the row's OWN status cell** — its content is the pre-gate state, and §15 item 3's tracker edit (`GATED / SPEC LANDED / CODE AUTHORIZED`) is what updates it; **the citation itself owes nothing.** | **closed** (the tracker/doc-review pass still makes §15 item 3's status edit — the row's own cell, not this citation) | a read of `docs/next-steps.md:1130`/`:1134` naming the `SSE-RESPONSE-SURFACE` `## OPEN` row, i.e. the supervisor's own read recorded here. |
| 13 | **The new targets' helper duplication (§7.1, §7.5)** — five instruments copied, four of them twice, because each `tests/*.rs` is its own crate and no `tests/common` module exists. **Disclosed, accepted, and owed nothing.** | **this spec** (decided: copy, no shared module) | the red set's file list (the copies appear with the cells). |

---

## 13. Census and cross-references (each figure reproduces from its own terms)

| figure | value | how it reproduces |
| --- | --- | --- |
| the route's **drifted arms** | **2** — landed `src/bin/gnosis_server.rs:492-502`, `:503-507` (`[PL-COORD]`; the pre-landing spelling was `:485-490`, `:491-499`) | the two response-construction sites §1.1 names |
| the route's SSE response-construction sites | **3** (the pre-stream renderer landed at `:126-141` — compliant — plus the two arms; `[PL-COORD]`, was `:119-134`) | §2's table |
| the routes changed | **1** route, **0** added/removed/renamed, **0** verbs added | §1.2 row 7, §1.3 |
| `route_bijection()` rows | **21** | `src/server.rs:86-119` |
| the router's `.route(` calls | **18** | `src/bin/gnosis_server.rs:970-997` on the landed tree (`[PL-COORD]`; the pre-landing spelling was `:960-991`) |
| `ENGINE_ENDPOINTS` rows | **11** | unchanged |
| the §11 status map | **22** rows (of which **2** are reachable from `/rag/stream`'s `Err` path, §4.2 F-5) | `src/server.rs:19-49`; `src/store/mod.rs:6041`, `:6045` |
| the §5.5 transport codes | **5**, disjoint from the §11 map | `p2:1546-1553` |
| configuration reads | **`std::env::var(` 4**; `var_os`/`env!`/`option_env!` **0**; `args()` **1** (bin-only sweep) | `tests/props_auth.rs:2663-2692` |
| the live battery's rows | **SEVEN** (`1 + 6 = 7`) | `tests/blind_auth_transport_greens.rs:1794-1815`; `tests/blind_a2_override_routes_greens.rs:1805-1842` |
| the register's rows / caps | **3** rows; `[15, 20, 12]`; **Σ = 47 ≤ 400**; max **15 ≤ 100** | §5.1/§5.2 |
| the discharge set | **5 members** carrying **6 cells**; **17 printed line-ranges** across **8 files** — derivation `2 + 4 + 3 + 7 + 1 = 17` per member (§6.1; the round-2 reading was *4 members / 5 cells / 17 ranges / 7 files* and the round-3 reading *5 members / 6 cells / 18 ranges / 8 files*, both KEPT as dated records; stage 4's *"nine"* = the original four-cell count) | §6.1's table, row by row (its per-member derivation prints the same `17`) |
| the `autg34` correction | **1** assertion re-derived (**on the pinned probe `?query=hello`, expected `503`**) + **2** licensing passages re-marked + **2** assertions explicitly unmoved | §6.3 R-1/R-1a/R-2 |
| the red set (estimate) | **~8–9** assertions: **4** fns in a new property target (3 rows + the budget witness) + **2** fns in a new blind-greens target + **1** re-derived `autg34` assertion | §7.3 |
| the wire cells the two spawns drive | **4 `C-2`-side shapes** (`?query=hello` ⇒ 503, bare `/rag/stream` ⇒ 400, `?query=hello&topK=0` ⇒ 400, **`?query=hello&mode=bogus` ⇒ 400 — `F-4m`, the mode-400 renderer's own cell**) + **2 `C-1`-side probes** (S-1, S-2) + **2 negative controls** (`/changes`, token-less `401`) | §7.1, §7.4, §4.2 |
| **the `encode_event(` call sites in the bin** | **3**, each **anchored to its own match arm** (`sse_decode_error_response`'s `Validation(e)` arm; `rag_stream_handler`'s `Ok(stream)` arm; its `Err(e)` arm — landed coordinates `src/bin/gnosis_server.rs:136`, `:494`, `:505` (`[PL-COORD]`; the pre-landing spelling was `:124`, `:487`, `:493`); **2 RED at spec-gate time** (the two `rag_stream_handler` arms), **1 GREEN** (the `Validation` arm); **all 3 GREEN on the landed tree — the fix landed**) | §5.1 limb 2 items 1–4 (`src/wire/sse.rs:40` is the definition, the bin's `:52` the import — neither is a site; the coordinates are convenience, the anchors are the region) |
| the mode-400 renderer's own wire witness | **1** cell (`F-4m`: `GET /rag/stream?query=hello&mode=bogus` ⇒ `400` + exactly one `content-type: text/event-stream` + one `validation_error` `error` frame) — the term that makes the extraction's one real behaviour risk observable | §4.2 **F-4m**, §4.4 term 2 (F-4m bullet), §5.1 `P-SM-13`, §7.4 (second cell), §14 item 2 |
| the literal census in the bin | spec-gate-time **3** (`:128`, `:883` prose, `:955`); **LANDED, MEASURED: 4** (`:120` helper, `:498` success arm, `:891` prose, `:963` feed) — `[PL-CENSUS]`; **5** would have been the count under alternative 1 | §8.4 |
| the bin's `header::CONTENT_TYPE` sites | spec-gate-time **6** (`:90`, `:128`, `:539`, `:557`, `:821`, `:955`), of which **2** were SSE; **LANDED, MEASURED: 7** (`:90`, `:120`, `:498`, `:547`, `:565`, `:829`, `:963`), of which **3** are SSE (`:120`, `:498`, `:963`) — `[PL-CENSUS]` | §2's table |
| the new symbols | **1** (`[[bin]]`-private `sse_frame_response`), no lib-visible item, no test-visible item | §4.6, §5.1 note 2 |
| the new test targets | **2** (one property target, one blind-greens target) — **no** new battery row | §7.1, §7.3 |
| the layer's tallies | **3** rows at the **assembled / renderer** layer (**1** IM behavioural + **1** SM behavioural/source-text + **1** TP source-text) and **0** rows at the pure/envelope layer — the split §5.1 note 2 and §11.1 pin | §5.1's three rows; no `src/wire/` row exists or should |
| the binary ledger this layer does **not** join | **1592** = `400 + 400 + 127 + 355 + 310` (computed/printed at `p2:2818`; asserted at `tests/props_dd1.rs:721-726`) | §5.4 item 6 |

**Cross-references — this block is the CITATION set (every `file:line` this file rests a claim on), NOT the round's
READ set; the read set is §2's table plus the `src/` and `tests/` ranges printed below.** ***(ROUND-5 REMAND,
2026-09-27 — round-4 critique finding 6: the block was labelled *"(each read for this pass)"* while it cites
`tests/props_u4.rs` — which no pass of this file read (its 2 hits are cited as a measurement at §2's
literal-census row, and the file is only a *cited* artifact) — so the label was false for its own contents. The
label is the CITATION set, and the three `tests/` files §2's census row and §12 item 5 cite are now named in it so
the set is **complete** rather than partly implicit.***)*** `p2` §5.4 (`:1440-1497` — the mode/`topK` validation and fail-state
cells and the F-2 pin, `:1487-1492` (`[PL-COORD]`, was `:1463-1473`; its `Landed state` record's discharge marker at `:1497`); `:4598`, `:4599` (`[PL-COORD]`, was `:4519`, `:4520`)), §5.5
(`:545-550`, `:1578-1589`, `:2231-2234`), §5.6/§10 (`:4521`), §9.5 (`:2762`, `:4457`, `:4506`), the binary-ledger cell
(`:2818`); `engine-wire-contract.md` §4.4 (`:399-408`), §7.1 (`:1176-1185`), the U2-record pointer (`:57`), §14.5
(`:2075`, `:2087`); the `AUTH` spec §9.2 note 8 (`:1610`, `:1612-1613`), §9.3 (`:1621`), §10 clause 3 (`:1667`), §13's
id-reservation (`:1787-1793`), §17 (`:2736`), the ledger posture (`:2074-2076`); `engine-transport-auth-live-report.md`
(`:316`, `:318-332`, `:404-410`); **`engine-transport-auth-greens.md:31`** ***(`[PL-COORD]`, PROOFREADER gate 2026-09-27 — the landed spellings of this block's cells are: `engine-transport-auth-greens.md:33`; `engine-transport-auth-live-report.md:318` (the unit's second dated marker, below the pre-existing marker at `:316-317`) with its body `:318-332`; `docs/defects.md:78`/`:83` (was `:76`/`:81`), with its `P-1` row at `:80` (was `:78`) and its `P-2` row at `:81` (was `:79`); `docs/HANDOFF.md:204-211` (was `:204-210`); and the unit's own gate-5/gate-6 artifacts `docs/specs/sse-response-surface-greens.md` and `docs/specs/sse-response-surface-live-report.md` are ADDED to this set.***)***;
**`durable-store-spec.md:1961`/`:2643`** (the binary-total cell); `docs/defects.md` (`:64-72`, `:76`, `:78`, `:79`,
`:81`); **`docs/HANDOFF.md:204-210`/`:355-357`** (**§6.1 member 5 and §6.2**); `docs/decisions.md:125`;
`src/` reads for this round: `src/bin/gnosis_server.rs` (`:36-139` → landed `:36-146`, `:460-501` → `:467-509`, `:960-963` → `:968-971`, `:1140-1209` → `:1148-1217`; `[PL-COORD]` for all four, each shifted by the landing pass's insertions — the spec-gate-time read set is kept as printed; the bin is
**1296** lines on the landed tree (`[PL-CENSUS]`; the **1288** this cell carried is the spec-gate-time figure — round-3 validity NOTE-7's prefix correction)), `src/store/mod.rs` (`:769-879`, `:5927-6053`, `:6893-6938`,
`:6955-7051`, `:7930-7987`),
`src/wire/{sse.rs,codecs.rs,query.rs}` (`query.rs` `:140-176`, `:285-305` **— `resolve_query_mode`'s closed four-token
set, the mode-400 cell's rejection site**); `tests/` reads for this round:
`tests/props_auth.rs` (`:520-669`, `:1525-1569`, `:2294-2342`, `:2663-2692`), `tests/blind_auth_transport_greens.rs` (`:100-144`, `:365-409`,
`:670-714`, `:1975-2044`, `:2090-2268`), `tests/blind_u6_vector_index_freshness_greens.rs` (`:480-664`,
`:1695-1736`), `tests/wire_conformance.rs:1079`,
`tests/blind_u2_query_post_greens.rs:488-489` (**the two landed frozen bodies that prove the `blocked_by:null` wire
form**), `tests/props_a2.rs:700-743`; `tests/props_u4.rs` (**CITED, not read**: the `text/event-stream`
header-**value** assertions counted in §2's census row — 2 hits — and named at §12 item 5),
`tests/u4_cursor_paged_reads_conformance.rs` (**CITED, not read**: §2's census row — 4 hits),
`tests/blind_u4_cursor_paged_reads_greens.rs` (read: the frame-string precedent at `:1817-1826` named
in §8.3, and the census row's 2 hits); `AGENTS.md`'s D4 paragraph and the
spec-gate/autonomy rules; the round-1 through round-4 findings records
(`archive/reviews/2026-09-27-sse-response-surface-spec-gate-round1.md`,
`archive/reviews/2026-09-27-sse-response-surface-spec-gate-round2.md`,
`archive/reviews/2026-09-27-sse-response-surface-spec-gate-round3.md`,
`archive/reviews/2026-09-27-sse-response-surface-spec-gate-round4.md`).

***(ROUND-6 REMAND, 2026-09-27 — the CITATION set is EXTENDED by the **round-4 record**
(`archive/reviews/2026-09-27-sse-response-surface-spec-gate-round4.md`), which the set omitted while the round-5 pass
read it as its own brief: every claim in §18's `ROUND-5 REMAND` notes, §4.2's `F-4m` kind cell, §5.1 `P-SM-13`,
§7.4's second cell and §14 item 2 rests on that record's findings 3/4 and on its validity item 1, so a citation set
that stopped at round 3 was incomplete for its own contents (the same defect the round-5 pass repaired for the three
`tests/` files). The set is now rounds 1–4 complete; a round-5 record would be added by the pass that writes
one.***)***

***(DOC-REVIEW gate 8, 2026-09-27 — THE CITATION SET IS CLOSED OVER THIS UNIT'S OWN GATE RECORDS.** The
round-6 note above promised that *"a round-5 record would be added by the pass that writes one"*, and the
records the LATER rounds were dispositioned from were never added: the **rounds-5–8-and-close record** (the
round-5/6/7/8 remands' brief — every `ROUND-5`/`ROUND-6`/`ROUND-7`/`ROUND-8` note in this file, and §12 item 6's
`2/2/4`-vs-`3/6/5` reconciliation, rest on it), the **gate-4 adversarial report** (the coordinate rulings the
gate-7 pass carried: finding F4's landed-tree spelling, §9.2's `P-2` marker) and the **gate-1 stage records**
(§1's authority clause cites all three, and stage 4 §12's close block is the authority §3.2's printed ranges
derive from). They are now named in this set so the record is complete rather than partly implicit:
`archive/reviews/2026-09-27-sse-response-surface-spec-gate-rounds5-8-and-close.md`,
`archive/reviews/2026-09-27-sse-response-surface-adversarial-report.md`,
`archive/reviews/2026-09-27-sse-response-surface-gate1-stage1.md`,
`archive/reviews/2026-09-27-sse-response-surface-gate1-stage3-architecture.md`,
`archive/reviews/2026-09-27-sse-response-surface-gate1-stage4-change-analysis.md`; and this gate's own record —
`archive/reviews/2026-09-27-sse-response-surface-doc-review.md` — is named at §19. **The archive is
gitignored: these citations are provenance, and no rule, pin, cap, term, member, cell, probe or non-goal rests
on a file's presence in the working tree.***)***

---

## 14. What the TestWriter derives (red-set readiness)

**Derive from §4 alone; §5–§8 tell you the instruments and the caps; §6 tells you what the landing pass edits.**

1. **`C-1` red cells** (success arm): the stub-provider spawn (§7.1 cell 1, with the embed leg delayed past the
   bound) + **the S-1 probe `GET /rag/stream?query=hello&mode=flat`** ⇒ assert status `200`, `content-type`
   **equals** `text/event-stream` **exactly once**, the frame **sequence** `[result, done]` (two frames, in that
   order), the frame-content equality of §4.4 term 2 (**frame 1's payload is the object PRINTED there**), and the
   no-`embed`-call term (§7.4) — **RED at spec-gate time** (the header is absent; **POST-LANDING (PROOFREADER gate, 2026-09-27): the fix has landed, so this cell and the S-1/S-2 pair are GREEN on the landed tree — the "RED today" readings in §14 items 1/2/5 are the spec-gate-time red-stage record, kept as dated**). **Plus the S-2 probe
   `GET /rag/stream?query=hello&mode=vector` on the SAME spawn** ⇒ status `200`, the same media-type term, and the
   sequence `[error, done]` with `code == "embedding_unavailable"` — **RED today** for the same reason. **Both
   probes are terms of `P-IM-49`; neither may be skipped** (§4.1's probe table, §5.1 note 3).
2. **`C-2` red cells** (pre-stream arm): the provider-free spawn (§7.1 cell 2) ⇒ assert the **three `C-2`-reachable
   states F-1/F-2/F-3 only** (§4.2) **with the request shape each pins** — `?query=hello` ⇒ **`503`**;
   bare `/rag/stream` ⇒ **`400`**; `?query=hello&topK=0` ⇒ **`400`** (**no other `C-2` status is reachable**, F-5) —
   `content-type` **equals** `text/event-stream` exactly once, and the frame equality of §4.2 term 3. **THESE THREE
   AND ONLY THESE THREE WERE RED AT SPEC-GATE TIME** (`text/plain; charset=utf-8`; **GREEN on the landed tree — the `Err(e)` arm now renders through the helper, `src/bin/gnosis_server.rs:503-507`**). **The F-1 `503` cell is NOT optional: §5.4
   item 6's *"every executed count `> 0`
   and `≤` its cap"* is per row, and the only evidence that the FIXED arm is reached at all is the `503`** — both
   `400` shapes are reachable from the bare route, so a landing pass that drove only those would leave `C-2`'s
   fix unobserved. ***(ROUND-3 REMAND, 2026-09-27 — round-2 critique finding 4.***)*** **PLUS a fourth cell of the
   same spawn — `F-4m`, the mode-400 renderer's own wire cell, which is reachable but is NOT a `C-2` state (it is a
   counted cell of `P-SM-13`): on the SAME provider-free spawn,
   `GET /rag/stream?query=hello&mode=bogus` ⇒ **`400`** (the decode's outer gate, `src/bin/gnosis_server.rs:483-490`; `[PL-COORD]`, was `:476-483`)
   + `content-type` **equals** `text/event-stream` exactly once + the single `error` frame with
   `code == "validation_error"`.** **WHAT THE TESTWRITER RECORDS FOR IT TODAY, stated so the cell's expected-today
   status is SINGLE-VALUED in this file: `F-4m` is a GREEN cell, and it is GREEN today and after a correct fix**
   (**its header is GREEN today** at `src/bin/gnosis_server.rs:128 — `[PL-COORD]`: on the landed tree the literal sits in the helper's `CONTENT_TYPE` slot at `:120`, the arm itself now calling the helper at `:138`, so the reading is GREEN on both trees), so **it is a
   PRESERVED-GREEN regression guard, not a red cell and never a red→green cell: it reddens only under a head-losing
   extraction** (an
   implementation that renders this arm through its own head-less construction), and **a red `F-4m` at red-stage
   means the extraction lost the head — never that the unit has a fourth defect**. It is also
   **SPAWN-INDEPENDENT** — the mode gate at `:476-483` precedes the provider probe at `:484`, so either spawn yields
   the same `400`, and it is driven on cell 2 for **REUSE**, not requirement. It is the ONLY cell that observes
   the head §4.6 alternative 2 MOVES, so it is a required derivation
   (§7.4's second cell, §5.1 `P-SM-13`) and the two `mode=graph` rows (F-4 = a `C-1` `200`; F-4n = F-2's state with an
   extra `mode=graph` param) are NOT cells.** ***(ROUND-4 REMAND, 2026-09-27 — round-3 critique finding 1 + round-3
   validity NEW-3: the `F-4`/`F-4n` relabel is applied, and `F-4m` is added as a required cell. ROUND-5 REMAND,
   2026-09-27 — round-4 critique findings 3 and 4: the superseded phrase *"RED-adjacent but GREEN today on the
   header, and GREEN-able only by a correct extraction"* is replaced by the preserved-GREEN regression-guard reading
   and the spawn-independence clause above. ROUND-6 REMAND, 2026-09-27 — the item's two verdicts are SEPARATED at
   the source: the *"RED today (`text/plain; charset=utf-8`)"* clause now covers only the three `C-2` states
   F-1/F-2/F-3, and `F-4m`'s expected-today status is printed as the single-valued **GREEN / preserved-GREEN
   regression guard** reading §4.2 F-4m, §4.3 row 1, §4.4 term 2, §5.1 `P-SM-13` and §7.4's second cell all
   carry.***)***
3. **Negative controls**: `/changes` with the pinned request shape (token, no query) ⇒ `200` + the exact media type,
   exactly once, **cursor-first frame**; a token-less `/rag/stream` ⇒ `401` + `application/json` exactly, exactly
   once, + no `data:`. **GREEN today and after** — they are the over-application guard.
4. **The pointer's witness** (§4.5, §7.4's last row): the `Transport` match-**arm body** contains the
   `decode_error_response(&e)` call (positive form) and carries no SSE literal — **GREEN today and after**, with
   the comment-only/own-head body as the counter-control that must FAIL.
5. **`P-TP-11`'s limbs** (§5.1): limb 1 **RED today**; **limb 2 is RED today at exactly TWO of its three sites — the
   two `rag_stream_handler` arms (`src/bin/gnosis_server.rs:487` and `:493` on the tree this pass read; `[PL-COORD]` landed `:494` and `:505` — GREEN on the landed tree, so this item's "RED today" is the spec-gate-time record) — and GREEN
   today at `sse_decode_error_response`'s `Validation(e)` arm (`:124`)** (§5.1 limb 2 item 4's per-site
   table); limb 3 **GREEN today**. **Derive limb 2 as THREE cases, one per ANCHORED site, and DO NOT derive a
   failing case for the `Validation(e)` arm** (its `E` carries the literal in its own head today). **Resolve each
   site by its ANCHOR — its fn item plus its match arm — and read the arm's own comment-stripped text: the printed
   `file:line` coordinates are convenience only and MUST NOT be used as the region** (§5.1 limb 2 item 2), because
   §4.6's helper is inserted ABOVE `rag_stream_handler` and the fix itself replaces the success arm's `E`. **The
   predicate BINDS** (§5.1 limb 2 item 3, **stated once in token terms**): the literal must **sit INSIDE `E`'s
   heading construction** — as an argument **inside the argument list of a `.header(…)` call that heads `E`** (the
   builder spelling — the pinned §4.1 term 2 chain, whose literal IS that call's second argument) **or inside a
   `CONTENT_TYPE` slot of `E`'s heading construction** (the tuple spelling — site 1's `E` on the landed tree is the helper call `:138`, whose helper's tail expression is `:118-123`; `[PL-COORD]`, the pre-landing spelling was `:126-131`,
   which carries **no `.header(` token at all**) — `E` being **the TAIL EXPRESSION of the arm's body** (never a
   `.into_response()`-terminated window, and never the arm's whole text). **Membership decides the half, not token
   order:** a literal parked in a sibling `let` statement — even one that itself carries a `.header(` call — does
   **not** satisfy it (this is the sibling-literal counter-control's own rule; the round-6 *"after the last
   `.header(` token"* order-comparator is **withdrawn**) — or `E` must invoke an `sse_`-prefixed
   renderer defined in this bin **whose OWN TAIL EXPRESSION binds the literal by that same rule** (the name-prefix
   half alone
   satisfies nothing, **and each `sse_` name is resolved AT MOST ONCE — a visited-set rule, so a self-call or a
   mutual recursion terminates and a cycle that never reaches a binding tail expression FAILS**) —
   **and each case must carry the sibling-literal counter-control (`let _pin = "text/event-stream";` with an
   unheadered `E`), which must FAIL.** All three limbs read **comment-stripped** text; limb 2's evaluator is the
   anchored form (**the round-1, round-2 and round-3 spellings are superseded in place, as is round 4's
   `.into_response()`-terminated definition of `E`; round 5's helper reading — the helper's whole *"region"*, no
   termination clause, and the `.header(…)`-only prose exemplar — is superseded by the tail-expression + visited-set
   form above**). ***(ROUND-3 REMAND,
   2026-09-27 — round-2 validity NEW-1(b)/(c): the round-2 §14 item 5 told the TestWriter *"limb 1 and limb 2 RED
   today"*, which would have produced a failing cell for `:124`. ROUND-4 REMAND, 2026-09-27 — round-3 validity
   NEW-2 + round-3 critique findings 2/3: the printed-window form is replaced by the anchor + binding form, and the
   counter-control is a REQUIRED fixture. ROUND-6 REMAND, 2026-09-27 — the predicate is restated to §5.1 limb 2 item
   3's final form (token terms + helper tail expression + the once-per-name cap), and this item is the one that
   carries the §6.2 tracker-pointers pointer for the `docs/next-steps.md:1134` item: **§12 item 12's closed item is
   §6.2's `:1134`-carrying tracker row, NOT *"§6.2 item 10"* and NOT §12 item 10 (this section's unrelated
   *"UNVERIFIED reach"* item).** ***)***
6. **The 4th budget witness** (§5.4 item 6) — **GREEN only if the caps/terms discipline holds**; it asserts the
   literals `[15, 20, 12]`, `Σ = 47`, every cap `≤ 100`, and every executed count `> 0` and `≤` its cap; **the
   executed Σ's literal is read off the red-stage run and re-confirmed at greens** (§5.4 item 7).
7. **`autg34`'s re-derivation** (§6.3 R-1/R-1a/R-2): one assertion goes **red→green**, two passages gain dated
   markers, two assertions stay untouched. **Write the re-derived assertion so it FAILS before the fix and PASSES
   after** — i.e. the positive form of the media-type assertion, not the `assert_ne!` that exists today. **Drive it
   with the LANDED probe `GET /rag/stream?query=hello` (no `mode`) and expect `503 engine_unavailable`** — a `400`
   expectation is a wrong cell (§6.3 R-1a). **Do not re-write the cell into a `200` claim and do not drive the
   §9.3 rider's duplicate-`mode` shapes here** (they are a different, optional observation — §9.3's closing note).
8. **What must stay untouched, and must therefore be *asserted* as unchanged where a cell already exists:**
   every `P-SM-4` e2e cell, `autg26`/`a2g23`'s row counts, `props_auth`'s six sweeps of §8.1, `props_a2`'s
   `22 = 13 + 9` census (`tests/props_a2.rs:3340-3365`), `dd1_gate4_host_findings`'s boot-region counts, and
   **every sibling unit's budget-discipline witness and the `1592` binary ledger** (`tests/props_dd1.rs:721-726`).
   **A red cell that requires editing any of them is a wrong red cell.**
9. **The two traps** (§7.2) are red-set-shaping constraints, not afterthoughts: **no** new `.len()`-shaped
   route/endpoint count site; **no** new configuration read in the bin. A new target that breaks either **fails a
   landed probe** rather than this unit's own rows.
10. **Do not add a live battery row** (§1.2 row 3), **do not** write a rejection test for `P-2` (§9.3), and **do
    not** add a `HEAD` cell (§1.2 row 7).

---

## 15. Tracker / record obligations — the **supervisor's**, named so the sweep is complete

1. the DONE row, carrying **an explicit tick per discharge cell** (§6.1's **five members carrying six cells** —
   the round-2 reading (four/five) is kept as the dated record; stage 4 §7.4's mitigation, because members 2–5 can
   go stale **silently**);
2. the DONE row's **mandatory RCA-12 sentence** (§11.2, in kind) — and the `[x]`-discipline reading of §11.1;
3. `docs/next-steps.md`'s `## OPEN` row for this unit → **GATED / SPEC LANDED / CODE AUTHORIZED** with the
   in-force scope (two arms + the discharge set + the rider); ***(PROOFREADER gate, 2026-09-27 — the row at `docs/next-steps.md:1134` now carries the landed state in force: gates 3–5 passed, **gate 6 LANDED GREEN** (`docs/specs/sse-response-surface-live-report.md`, 18/18 PASS), the gate-7 re-derivation of this contract's coordinates/censuses, and the row's next action (`cargo test` trio + the DONE row); its `2192 lines` contract figure is superseded in place by the landed **2202** reading.***)***
4. `docs/pending.md:83-84`'s `OPEN` word re-pointed by member 3 (§6.2 — landed marker at `:87`), `docs/defects.md:81`'s `OPEN` word re-pointed by the rider (§9.2 — `[PL-COORD]`, was `:79`), **`docs/HANDOFF.md:204-210` re-marked by §6.1's MEMBER 5 (in the CODE pass, not here; landed marker at `:211`)**, and the remaining `docs/HANDOFF.md:355-357` cross-file pointer reconciled by the tracker/doc-review pass
   (§6.2's **tracker cross-file pointers** row — the row that carries `docs/next-steps.md:1134`; **NOT** *"§6.2 item
   10"*, and not §12 item 10) — **and the `docs/next-steps.md:1134` citation is NO LONGER an item for that pass: it is CLOSED on the
   supervisor's read, which confirms `:1134` IS the `SSE-RESPONSE-SURFACE` `## OPEN` row (heading `:1130`), so the
   citation is not stale and the only work at that site is item 3's status edit to that row's own cell (§12 item
   12)**; ***(ROUND-6 REMAND, 2026-09-27 — the two §6.2 citations in this item are re-pointed to the row that
   carries the line (the earlier spelling named *"§6.2 item 10"*, which does not exist — §6.2 is one table and
   carries no numbered list — and which collided with §12 item 10's unrelated *"UNVERIFIED reach"* item).***)***
5. the PBT gate's own record: the new layer at **3 rows** with caps `[15, 20, 12]` (`Σ = 47`), the executed corpus
   pinned at the red stage (§5.4 item 7), and the 4th budget witness's green;
6. **no `docs/decisions.md` row** (§4.5) — and if a later pass broadens the unit to `p2:4520`'s status pin, that
   row becomes owed **in that pass**;
7. **no ledger reconciliation** (§5.4 item 6), and **no sibling witness's cap vector or `caps.len()` touched**.

---

## 16. The round-1 findings' disposition (all 24, so the loop can be verified EMPTY)

**Source:** `archive/reviews/2026-09-27-sse-response-surface-spec-gate-round1.md` (validity ∥ critique, 4 MUST-FIX,
11 SHOULD-FIX, 9 NOTE). **Every finding is APPLIED in place; none is refuted.** Where a finding quoted a clause,
the clause is **kept and marked** (`ROUND-1 TEXT, SUPERSEDED IN PLACE`) and the correction sits beside it — no
clause a finding quoted was silently overwritten.

| # | leg | severity | finding, in one line | disposition | where |
| --- | --- | --- | --- | --- | --- |
| 1 | validity | MUST-FIX | `P-TP-11` limb 2 can never turn GREEN (both windows single-line; `:487` unreached by the chosen pattern) | **APPLIED** — limb 2 re-defined (site set = every `encode_event(` site in the bin; window = enclosing construction **plus the response built from it**, 12-line cap; literal **or** `sse_` renderer); §14 item 5 restated; §5.1 gloss corrected | §5.1 + limb-2 rule, §14 item 5 |
| 2 | validity | MUST-FIX | §4.2 `F-5`'s "total over the 22-row map" claim is false (only `ValidationError`/400 and `EngineUnavailable`/503 are reachable) | **APPLIED** — F-5 rewritten as an explicit **unreachable** row; the other 20 rows named; §4.3 row 2 and §13's map row read through it; §14 item 2 forbids other statuses | §4.2 F-5, §4.3 row 2, §13, §14 item 2 |
| 3 | validity | SHOULD-FIX | `P-SM-13` 4th limb's "carries no SSE literal" is function-scoped, not arm-scoped | **APPLIED** — witness scoped to the `Transport` **match-arm body**, brace-matched; the sibling arm's literal explicitly **not** a counterexample | §4.5 item 4, §5.1 `P-SM-13`, §7.4 last row |
| 4 | validity | SHOULD-FIX | The `401` evidence overstates the landed blind assertion (it pins only the **absence** of `text/event-stream`) | **APPLIED** — `application/json` pinned **by source** (`src/auth.rs:207-214`, literal `:210`); the landed cell's real content stated; the new §7.4 cell named as the **first** exact assertion of that value | §1.2 row 6, §2, §4.3 row 4, §7.4 |
| 5 | validity | SHOULD-FIX | "byte-identical to the pre-fix rendering" is not derivable | **APPLIED** — replaced by the **constructible equality** `encode_event(&RagChunk::Error(<that StoreError>))` with the quoted shape, in both the clause and the rows | §4.2 term 3, §4.4 term 2, §7.4 |
| 6 | validity | SHOULD-FIX | §6.1 member 2's "re-dating amendment" vs the authority's "low-severity staleness" ruling | **APPLIED — decided, with the reason in one place**: the upgrade to a discharge member is justified (in-force sentence, silent staleness) and §6.2 stays consistent (`:318-332` non-member) | §6.1 member 2, §6.2 + its one-line ruling |
| 7 | validity | NOTE | The executed Σ's literal's pin **time** is unspecified | **APPLIED** — pinned **from the red run**, re-confirmed at greens; a green-stage mismatch is a row failure | §5.4 item 7 |
| 8 | validity | NOTE | Precedent list omits `U4`; the `1592` ledger's computation site is not cited | **APPLIED** — `U4` 7 rows named with its citation; the ledger's home (`p2:2818`, `props_dd1.rs:721-726`) and the AUTH posture cited | §5.2, §5.4 item 6 |
| 9 | validity | NOTE | §11.1 lacks the sibling specs' `[x]`-discipline clause | **APPLIED** — "NO GREEN AT ANY LAYER PROVES THE MEDIA TYPE; ONLY THE PIN'S TEXT DOES", with the concrete `[x]` reading | §11.1, §15 item 2 |
| 10 | validity | NOTE | S-1…S-3 could be read as covering the pre-decode `mode`-400 path | **APPLIED** — the table's scope pinned to the post-decode `Ok(stream)` arm; the `mode` exit site named | §4.1's states table |
| 11 | critique | MUST-FIX | `engine-transport-auth-greens.md:31` (false clause, in force) missing from the discharge set | **APPLIED** — added as **member 2's third instance** and as §12 item 11 | §6.1 member 2, §12 item 11 |
| 12 | critique | MUST-FIX | `docs/defects.md:79`'s (`P-2`) `OPEN` status word is an un-named stale-status cell | **APPLIED** — named in the rider's obligation table as a stale-status cell with the refutation as its discharge | §9.2 (new row), §15 item 4 |
| 13 | critique | SHOULD-FIX | The negative probe is self-falsifying (last-wins ⇒ 400; well-formed ⇒ 503/200) | **APPLIED** — the probe's **accepted outcome set** is pinned per request shape, plus the "never an extractor rejection" refutation line | §9.3's table |
| 14 | critique | SHOULD-FIX | `P-TP-11`'s witness must read **comment-stripped** text, with a positive counter-control | **APPLIED** — all limbs read comment-stripped text (instrument cited); a comment-only literal **must FAIL** | §5.1 `P-TP-11`, §7.4 last row |
| 15 | critique | SHOULD-FIX | `P-SM-13`'s pointer limb must be a **positive** form | **APPLIED** — the arm's body must **IS** the `decode_error_response(&e)` call (positive first, absence second, counter-control third) | §5.1 `P-SM-13`, §4.5 item 4, §7.4 |
| 16 | critique | SHOULD-FIX | No row term requires the `result` frame (an arm dropping it passes) | **APPLIED** — the frame **sequence** is a term of `P-IM-49` and of §4.1 term 3 (exactly `[result, done]`), with the content equality | §4.1 term 3, §4.4 term 2, §5.1 `P-IM-49`, §7.4 |
| 17 | critique | SHOULD-FIX | No single-`Content-Type`-value term; `header_count` unused; the de-chunk requirement lives in harness notes | **APPLIED** — `header_count == 1` pinned in both live rows and in §4.1/§4.2 terms; the de-chunk read is an evaluator term | §4.1 term 2, §4.2 term 2, §5.1, §7.4 |
| 18 | critique | SHOULD-FIX | The `/changes` negative control is satisfiable on the pre-head refusal arm | **APPLIED** — the control's **request shape** pinned (token, **no query string**) and the **cursor-first frame** asserted | §7.4, §14 item 3 |
| 19 | critique | SHOULD-FIX | `p2:4519` (stale `:272-281` fail-state citation) missing from member 4 | **APPLIED** — added to member 4's printed ranges with its disposition | §6.1 member 4 |
| 20 | critique | NOTE | The `1592` ledger / sibling cap vectors must be declared untouchable | **APPLIED** — "do not reconcile the ledger / no sibling witness's cap vector or `caps.len()` moves", with the sibling list | §5.4 item 6, §1.3, §13, §14 item 8, §15 item 7 |
| 21 | critique | NOTE | The helper's return shape and the retained `debug_assert_eq!`'s home are unpinned | **APPLIED** — one tail expression, no branch/`?`; the assertion stays in the caller at `:125` | §4.6, §4.9 |
| 22 | critique | NOTE | `HEAD` has no failure mode or non-goal clause | **APPLIED** — a new non-goal row (verb set frozen; `HEAD` = axum's auto-answer, unasserted) + §4.3 row 7 + §10 item 7 | §1.2 row 7, §4.3 row 7, §10 item 7 |
| 23 | critique | NOTE | The pointer's guard is witnessed weakly; its limit is unstated | **APPLIED** — §4.5 item 3: a live probe is impossible until a `Transport` constructor exists on the SSE decode path; the witness is a **shape** check, not a behavioural green | §4.5 item 3, §12 item 2 |
| 24 | critique | NOTE | The second target's own `std::env` use is covered by no sweep | **APPLIED** — trap 2 states it explicitly (the sweep's subject is the bin; no sweep walks `tests/`), with both instruments cited | §7.2 trap 2 |

**Two census disputes are settled by both round-1 legs in this file's favour and are unchanged here** (bin SSE
literal = **3**, at `:128`/`:883`/`:955` — `[PL-CENSUS]`, the landed figure is **4**, at `:120`/`:498`/`:891`/`:963`; the `tests/` sweep = **4** files); the change-analysis's *"four today"*
and stage 3's *"5 files"* are **withdrawn** in the gate-1 record's close block, and §8.4/§12 item 5 carry the
in-force reading.

**ROUND-3 CARRY-FORWARD: round-1 finding 1 is now CLOSED** (the round-2 record kept it *"relocated, not closed"*).
Its two defects are settled in §5.1 limb 2 item 1 (the site census is **three**, printed as a `file:line` list) and
item 2 (the window is a printed `file:line` list of **named consuming blocks**, with the closure case — `:487`'s
call inside `stream.map(|chunk| { … })` at `:486-488` — settled by naming the arm body `:485-490` that consumes the
construction, **not** by brace matching). **The other 23 round-1 findings are unchanged by this round.**

---

## 17. The round-2 findings' disposition (all 27, so the loop can be verified EMPTY)

**Source:** `archive/reviews/2026-09-27-sse-response-surface-spec-gate-round2.md`. **The round-2 record's headline
tally is 27 — `4 MUST-FIX, 10 SHOULD-FIX, 13 NOTE` — and that figure is the record's OWN per-leg counts: validity
`2 MUST-FIX, 4 SHOULD-FIX, 6 NOTE` (= 12) + critique `2 MUST-FIX, 6 SHOULD-FIX, 7 NOTE` (= 15), printed at the
record's verdict line.** **This table dispositions the 21 findings the record ENUMERATES and labels** (validity
NEW 1–6 = **6 rows**; critique 1–15 = **15 rows**), and **§17.2** carries the **2** counter-implementation rows the
record re-runs; the remaining **4** of the record's 27 are its **per-leg duplication of the two independently-reached
blockers** (each blocker appears once in each leg: validity NEW-1 ≡ critique 1, and validity NEW-6 ≡ critique 2 —
`N-1`/`C-1` and `N-6`/`C-2` below mark them `merged`). **Every row of both countings is dispositioned; no finding
is left silent.** Where a finding quoted a clause, the clause is **kept and marked** (`ROUND-2 TEXT, SUPERSEDED IN
PLACE`) and the correction sits beside it.
***(ROUND-4 REMAND, 2026-09-27 — round-3 validity NOTE-8, corrected in ONE place:*** **this paragraph previously
read *"This table dispositions the 21 findings the record ENUMERATES and labels (validity NEW 1–6 = 6 rows; critique
1–15 = 15 rows — of which 3 carry a MUST-FIX label, 9 a SHOULD-FIX and 9 a NOTE, the record's own per-row
spellings)"*, which mis-stated the record's own severity counts (the record's per-leg labels are **4 / 10 / 13**, as
its verdict line prints them) and mislabelled rows — see the leg correction immediately below. The **21-row
inventory itself reproduces** (6 + 15) and its `4 / 10 / 13` per-row severities are the record's own labels
`[must-fix]`/`[should-fix]`/`[note]` in its two leg sections.***)***

**LEG LABELS, corrected (round-3 validity NOTE-8's second half):** the **six validity-leg rows are `N-1`…`N-6`**
(validity NEW 1–6, whose severities are `MUST-FIX, MUST-FIX, SHOULD-FIX, SHOULD-FIX, SHOULD-FIX, SHOULD-FIX` — the
record prints validity's own six as 2 MUST-FIX + 4 SHOULD-FIX, and its remaining six validity NOTEs exist only as
**verdict-line counts**). **The rows `N-7`…`N-12` in the table below are NOT validity rows: each is a CRITIQUE row of
the same record printed a second time under an `N-` id — `N-7` = critique 9 (≡ `C-9`), `N-8` = critique 6 (≡ `C-6`),
`N-9` = critique 13 (≡ `C-13`), `N-10` = the critique's own third clause of 14 (≡ `C-14`), `N-11` = critique 11
(≡ `C-11`), `N-12` = critique 10 (≡ `C-10`) — so they are the record's `C-9`/`C-6`/`C-13`/`C-14`/`C-11`/`C-10`
re-spelled, and each of their dispositions names both spellings.** *(The reason they were printed under `N-` ids at
all is the round-2 pass's attempt to give the record's verdict-line "6 NOTE" count a row per NOTE; the correct
reading is the one printed here — the validity leg's own six NOTEs are its verdict's count, not six further
enumerated findings, and the `N-7`…`N-12` rows are the critique leg's `c9/c6/c13/c14/c11/c10` re-spelled.)* ***(ROUND-4
REMAND, 2026-09-27.***)***

| # | leg | severity | finding, in one line | disposition | where |
| --- | --- | --- | --- | --- | --- |
| **N-1** | validity | **MUST-FIX** | limb-2's site census is **2** but the bin holds **3** `encode_event(` sites (`:124` GREEN today), and the rule's closer is undefined where a **closure** intervenes (`:487` in `:486-488`) | **APPLIED — settled by ENUMERATION, not by another rule gloss:** the site set is PRINTED as a three-row `file:line` table (`:124`, `:487`, `:493` — `[PL-COORD]`, landed `:136`, `:494`, `:505`; `src/wire/sse.rs:40` definition and the bin's `:52` import named as non-sites); the window is PRINTED as three `file:line` ranges of **named consuming blocks** (`:122-132`, `:485-490`, `:491-499`) with the closure case decided by naming the arm body and an explicit *"no brace counting, no nearest-`{` heuristic"* clause; the per-site GREEN/RED-today table is printed (`:487`/`:493` RED, `:124` GREEN); the limb-2 case count is **3** and `P-TP-11`'s terms are **5 ≤ 12**, `Σ = 47` unmoved | §5.1 `P-TP-11` + limb 2 items 1–4, §5.1 note 3, §5.2, §13 (new site-census row), §14 item 5 |
| **N-2** | validity | **MUST-FIX** | `header_count` is a `struct Resp` method in `tests/props_auth.rs:551-556` (re-declared at `tests/auth_transport_conformance.rs:294`); each `tests/*.rs` is its own crate, so neither new target can call it — and the provenance claim *"the harness already carries"* is wrong (it IS used today at `:1541`, `:1639`, `:1744`, `:3551`, never on `content-type`) | **APPLIED** — the single-value reader is **COPIED into BOTH new targets**, with its duplicate-preserving parse rule stated, in a new ownership table (§7.5); §2's provenance cell corrected; the duplication is disclosed as a cost item in §7.1 and §12 item 13 | §2 (row 7), §4.1 term 2, §5.1 note 2, §7.1, **§7.5**, §12 item 13 |
| **N-3** | validity | SHOULD-FIX | §6.1 member 2 is self-contradictory (*"in force under a DISCHARGED marker"*), and the `greens.md:31` quotation drops *"(its success arm sends no media type)"* | **APPLIED — decided per cell:** `live-report:316` is a member as a **re-dating amendment to an already-discharged marker** (its own first sentence quoted; its verbatim body and 503-half stand), and `greens.md:31` is a member as an **in-force cell**, quoted **verbatim including the parenthetical**; §6.2's live-report row restated to match | §6.1 member 2, §6.2 (live-report row + ruling), §12 item 11 |
| **N-4** | validity | SHOULD-FIX | §4.2's table heading says *"Reachable states"* while F-4/F-6 sit in it; §4.8/§14 item 2 say three | **APPLIED** — the table gains a **`kind` column**: **`reachable (counted)` × 3** (F-1/F-2/F-3, the only rows a cell is derived from) and **`not reachable today` × 4** (F-4/F-4n/F-5/F-6); the heading is restated and a closing sentence declares the counted set; §4.8 reads through it | §4.2's table + lead + closing, §4.8, §14 item 2 |
| **N-5** | validity | SHOULD-FIX | §5.1 note 3 prices an *"empty-store no-embed-call control"* that appears in no row and no §7.4 cell | **APPLIED — made a TERM, not a note:** the no-`embed`-call control is a term of `P-IM-49` (the row and §5.1 note 3), appears in §7.4's first cell as an assertion on the **copied** stub's `embed_calls()` counter, and its capability is cited (`tests/blind_u6_vector_index_freshness_greens.rs:654`) | §5.1 `P-IM-49`, §5.1 note 3, §7.4 (first cell), §7.5 |
| **N-6** | validity | SHOULD-FIX | §4.4's *"computable from the spec text alone"* is false for S-1: the probe is unpinned (`?query=…` / `mode=flat` / `?query=hello`) and the empty-store `RagResult` is never printed | **APPLIED — the probe and the payload are PRINTED:** ONE request shape per live cell (`?query=hello&mode=flat`; `?query=hello&mode=vector`; `?query=hello` for the provider-free 503), a **printed `RagResult` term table** (top_k `10`, mode `"Flat"`, source `"Local"`, engine `"gnosis"`, empty `results`/`citations`, **`blocked_by` present-and-`null`**), frame 1's and frame 2's exact strings, and the declared assertion form (equality on the frames); the differential alternative is considered and **NOT taken**; three serialization conventions are disclosed as the residual risk | §4.1's probe table, §4.2's per-state probes, **§4.4 term 2**, §5.1 `P-IM-49`, §7.4, §14 items 1–2. ***(ROUND-4 REMAND, 2026-09-27 — round-3 validity NEW-1: this row's `absent blocked_by` spelling was the round-3 defect that re-opened the `N-6`/`C-2` blocker (the landed field carries NO `skip_serializing_if`, so the wire term is `"blocked_by":null`); corrected in place in §4.4 term 2 and here.***)*** |
| **N-7** | **critique** (`N-7` is a re-spelled id: this row IS the record's critique finding **9** — see the leg note above) | SHOULD-FIX | §6.1 member 3's re-point pair is ambiguous about the "from" spelling | **APPLIED** — both pairs printed with the "from" side defined as *the spelling the cited line CARRIES today*: `:76`'s `:484-490 ⇒ :485-490`; `:81`'s `:272-281 ⇒ :491-499` **and** `:100-115 ⇒ :119-134`; the stale-history spellings (`:264-281`, `:99-114`) are explicitly left as dated records | §6.1 member 3 |
| **N-8** | **critique** (`N-8` IS the record's critique finding **6**) | SHOULD-FIX | §9.3's row 2 self-falsifies (pinned to a never-`Ready` spawn yet asserting a reachable-`503` branch) | **APPLIED** — the `503` tail is **DELETED** from row 2 and **relocated to row 3** (whose surviving token IS recognized, so the readiness gate is reachable); row 2's shape is stated with its outer-gate reason; the round-2 text is kept as the superseded record | §9.3's table (rows 2 and 3) |
| **N-9** | **critique** (`N-9` IS the record's critique finding **13**) | NOTE | §1.2 row 7 / §4.3 row 7 / §10 item 7 (`HEAD`): the "same head" claim is implied, not auditable | **APPLIED — one clause owns it:** §4.3.1 declares the `HEAD` "same head" claim **EXPLICITLY UNASSERTED**, names what is not asserted (the head and the audit append at `src/store/mod.rs:6021-6028`), and states what a later pass would owe to make it falsifiable; the three cells read through it | **§4.3.1 (new)**, §1.2 row 7, §4.3 row 7, §10 item 7 |
| **N-10** | **critique** (`N-10` IS the record's critique finding **14**, whose parser half is `C-14`'s) | NOTE | §6.1 member 2's *"in-force"* framing vs the tree | merged into **N-3** (same finding pair) | §6.1/§6.2 |
| **N-11** | **critique** (`N-11` IS the record's critique finding **11**) | NOTE | `docs/HANDOFF.md:204-210` carries the same stale landed-state sentence class as `docs/defects.md:64-72` | **APPLIED — it is a MEMBER** (`§6.1` member 5), with the reason (same class as member 3, which cannot wait for a post-greens tracker pass), its `:272-281` citation re-pointed to `:491-499`, and its owner line left to the supervisor | **§6.1 member 5**, §6.2, §13, §15 item 4 |
| **N-12** | **critique** (`N-12` IS the record's critique finding **10**) | NOTE | §11.2 / §14 item 7 vs §6.3 R-1 | merged into **C-7** (same finding pair) | §6.3 R-1a, §14 item 7 |
| **C-1** | critique | **MUST-FIX** | limb 2 + its window rule — the same fatal ambiguity as round 1, relocated, not closed; the closer is undefined where a closure sits between the call and the response construction | merged with **N-1** (both legs reached it independently); the closure ruling is `:485-490` (the arm body), stated as a line range with the *"not a response"* reason | §5.1 limb 2 items 1–4, §14 item 5 |
| **C-2** | critique | **MUST-FIX** | the success arm's equality is not constructible: request shape and empty-store answer unpinned | merged with **N-6**; **but one half is REFUTED — see the row below (C-7)** | §4.4 term 2, §4.1's probe table, §7.4 |
| **C-3** | critique | SHOULD-FIX | *"∀ of the states S-1/S-2"* vs a single-spawn evaluator — S-2 can be silently skipped, and a `mode=vector` probe would pass a status-plus-media-type-only cell | **APPLIED — S-2's own probe is PINNED as its own cell** (the U6 delayed/timed-out embed form, `GET /rag/stream?query=hello&mode=vector` ⇒ `200` + `[error, done]` + `code == "embedding_unavailable"`), on the SAME stub spawn as S-1 (whose `embed_delay`/knob are now pinned for that reason), with the no-embed control on S-1 | §4.1's probe table (S-2 row), §5.1 `P-IM-49`, §5.1 note 3, §7.4 (first cell), §14 item 1 |
| **C-4** | critique | SHOULD-FIX | *"the three reachable states"* is asserted nowhere and F-2/F-3's `400`s are reachable from bare `/rag/stream`, so the `503` can be skipped | **APPLIED** — the clause that makes the `503` cell non-optional is named (**§5.4 item 6**'s per-row *"every executed count `> 0`"*, plus the fact that only the `503` reaches the fixed arm), and each of F-1/F-2/F-3 is bound to its **exact request shape and status** in §4.2 and in §14 item 2 | §4.2's table (per-state probes), §5.1 `P-SM-13`, §14 item 2 |
| **C-5** | critique | SHOULD-FIX | §7.4's fourth cell + §5.1 note 2 — the new blind-greens target has none of the instruments the row is evaluated with (four helpers to copy, no cost clause) | **APPLIED** — a new **§7.5 ownership table** homes all five instruments (the single-value reader, `dechunk`, `strip_comments`, the U6 stub, the spawn helper), names which target owns each **copy**, states the no-import rule (each `tests/*.rs` is its own crate; no `tests/common`), discloses the `strip_comments` string/comment hazard, and declares no fifth copy and no shared module; §7.1 carries the cost paragraph | **§7.5 (new)**, §7.1, §5.1 note 2, §7.4, §12 item 13 |
| **C-6** | critique | SHOULD-FIX | §9.3's row 2 survives with a self-falsifying outcome | merged with **N-8** (same finding) | §9.3's table |
| **C-7** | critique | SHOULD-FIX | `autg34`'s re-derived assertion is not pinned as either shape, and its probe path is unstated (**round-2's claim: the pre-decode shape on that spawn gives `400`, not `503`**) | **PROBE PATH APPLIED; THE `400` CLAIM IS REFUTED WITH `file:line` EVIDENCE.** Applied: **R-1a** pins the landed probe `GET /rag/stream?query=hello` (no `mode`) and its expected status **`503 engine_unavailable`**, with the re-derived cell's three-part reading. Refuted: (i) `docs/specs/engine-transport-auth-live-report.md:319-320` measures this spawn path as *"`400` … (`query must be non-empty`); **with a query string it answers `503`**"* — the `400` is the **bare** shape; (ii) with `mode` absent the decode yields `None` ⇒ `Flat` (`src/wire/query.rs:158`, `src/store/mod.rs:6042`), so the **readiness gate** fires, not `validate_rag_options` (`src/store/mod.rs:6041`) — a `400` here would require a different request shape. The round-2 reading is kept as the dated record | §6.3 **R-1a**, §4.2 F-1, §14 item 7 |
| **C-8** | critique | SHOULD-FIX | §8.3's *"first machine check"* is undercut by landed precedents | **APPLIED** — the claim is **qualified** to *"the first machine check of the bin source text's construction shape"*, with both precedents named so a landing pass does not re-derive them (`tests/blind_auth_transport_greens.rs:2027-2034`; `tests/blind_u4_cursor_paged_reads_greens.rs:1817-1826`) | §8.3 |
| **C-9** | critique | NOTE | §6.1 member 3's re-point pair ambiguity | merged with **N-7** | §6.1 member 3 |
| **C-10** | critique | NOTE | §7.3's *"~4 functions"* vs §7.1/§13's target count — three targets carry live spawns; are the halves duplicated? | **APPLIED — decided:** the property target carries **3 row fns + 1 budget fn**; its `P-IM-49`/`P-SM-13` cells and the blind target's 2 cells are **two independent spawned-bin observations of the same request shapes** (no cross-target calls), counted as **2 targets / 4 live fns**; the register rows' own runs are what §5.1 note 3 prices; **each target owns its own stub** | §7.3 (restated), §7.5, §13's red-set + targets rows |
| **C-11** | critique | NOTE | `docs/HANDOFF.md:204-210` has no dated marker and no member | merged with **N-11** | §6.1 member 5 |
| **C-12** | critique | NOTE | §4.1's closing bullet on the tuple form is a note, not a term | **APPLIED — decided:** the tuple form **IS a `C-1` FAIL** when the arm's response carries no/`charset`-carrying/two `content-type` values (a behavioural term, read by the live cells), **and the one shape the rows cannot distinguish** (a tuple also routed through `.into_response()`) is stated as exactly that; the bullet is **not** asserted as a source-text term | §4.1's closing bullet |
| **C-13** | critique | NOTE | §1.2 row 7 / §4.3 row 7 / §10 item 7 — the `HEAD` *"same head"* claim is unpinned | merged with **N-9** | §4.3.1 (new) |
| **C-14** | critique | NOTE | §2's `header_count` provenance cell is wrong (it IS used, and its parser's duplicate semantics are unstated) | merged with **N-2**; the parser question is answered in §7.5 (one entry per header **line**, so re-ordered pairs and trailer fields are excluded too) | §2 row 7, §7.5 |
| **C-15** | critique | NOTE | §9.3's optional probe vs the landed `autg34` probe: one observation or two? | **APPLIED — two:** the rider drives duplicate-`mode` shapes (last-wins) on the provider-free spawn form; `autg34` drives `?query=hello` (media type). Their assertions are disjoint, each is declared optional/non-optional respectively, and the closing note forbids double-counting | §9.3's closing note |

**Nothing from round 2 is left as a rule gloss where a list, a printed probe or a pinned instrument was asked for**:
the two blockers are settled by **two printed `file:line` tables** (§5.1 limb 2 items 1–2) and by a **printed
`RagResult` term table with per-cell request shapes** (§4.4 term 2). **Two round-2 claims are REFUTED in place
rather than applied** — C-7's *"`400`, not `503`"* reading of `autg34`'s landed probe (refuted by
`engine-transport-auth-live-report.md:319-320` and by `src/store/mod.rs:6041`/`:6042`'s gate order; see `C-7`
above and §6.3 R-1a), and **`N-2`'s provenance framing** is applied but with the *"unused by any row today"*
clause refuted by measurement (`tests/props_auth.rs:1541`, `:1639`, `:1744`, `:3551`).

**ROUND-4 AMENDMENTS TO THIS SECTION (round-3 validity NOTE-8's two halves, applied here and nowhere else).**
**Five spellings in §17 changed this round, none of which reopens a round-2 row's disposition:**

1. **the lead paragraph's severity counts** — now the record's own `4 MUST-FIX / 10 SHOULD-FIX / 13 NOTE`
   (validity `2/4/6` + critique `2/6/7`), instead of the `3/9/9` per-row tally that mis-stated them;
2. **the leg labels** — `N-1`…`N-6` are the validity rows; **`N-7`…`N-12` are the critique leg's rows re-spelled**
   (each leg cell above now names its critique number), because their `validity` labels were false;
3. **`N-6`'s disposition** — its printed payload term is now the landed `blocked_by` **present-and-`null`**, which
   is round-3 validity NEW-1's fix applied to this row's own text;
4. **the two blockers' state** — `N-1`/`C-1`'s **form** is superseded by the ANCHOR + BINDING evaluator of §5.1
   limb 2 (round-3 validity NEW-2 + critique findings 1–3), and `N-6`/`C-2`'s blocker is CLOSED by the landed
   `blocked_by` term; the rows' dispositions (what round 2 asked for) are unmoved;
5. **nothing else** — §16's round-1 rows, §17.2's two counter-implementation rows, and `X-2`'s direction argument
   are unchanged by round 4.

### 17.2 The round-2 record's two counter-implementation re-runs (the record's remaining two rows)

The round-2 record re-runs the five round-1 counter-implementations **once per leg** (validity's table at its
lines 61–67, critique's at 91–97). **Both legs reach the same verdicts on all five, so the record's counting
carries five rows in each leg's table — of which this file dispositions the two that are not already a row of
§17.1; the other three are covered by §17.1's rows and by §16's dispositions, and their re-run verdicts are
UNCHANGED by round 3.**

| # | leg | severity | the re-run, in one line | disposition | where |
| --- | --- | --- | --- | --- | --- |
| **X-1** | (both legs' counter-impl (i)) | **EXCLUDED (unchanged)** — a duplicate `Content-Type` (two values) | **APPLIED (strengthened)** — the single-value read is now **owned by a copied instrument in each new target** with its duplicate-preserving parse rule stated (§7.5), and it stays a term of `C-1`/`C-2` and of all **FOUR live cells** (the stub-provider `200`, the mode-400 `F-4m`, the provider-free `503`/`400`s, and the two negative controls read through them) | §4.1 term 2, §4.2 term 2, §5.1, §7.4, **§7.5** |
| **X-2** | (both legs' counter-impl (iii)) | **EXCLUDED (unchanged), with the caveat now OWNED** — a comment-only `text/event-stream` literal must not satisfy the witness | **APPLIED** — the caveat the validity leg raised (the mandated `strip_comments` deletes `//`/`/* */` runs **anywhere**, including inside a string) is now **printed as a disclosed instrument hazard** with its one-sided effect stated, instead of being left unpinned; the exclusion itself rests on the **positive** form, and the comment-only body stays the §7.4 counter-control | §5.1 `P-TP-11` (limb 2's comment-strip rule), §7.4 (last row), **§7.5** (the hazard) |
| *(the other three)* | (ii), (iv), (v) | EXCLUDED | **unchanged by round 3** — (ii) the `result` frame is a row term (`[result, done]`, §4.1 term 3, §5.1 `P-IM-49`); (iv) the pointer witness's first term is the positive `decode_error_response(&e)` call (§4.5 item 4, §7.4); (v) the un-converted arm reddens on the exact media type + the frame equality (§5.1, §5.4 item 6) | §4.1 term 3, §4.5 item 4, §5.1, §7.4, §16 (round-1 dispositions of findings 3/5/15/16) |

**One correction to the round-2 record's own reading, stated because it bears on X-2:** the record's caveat says
`strip_comments` deletes runs *"including inside a string or raw string"*. **The half that matters for this unit's
exclusion is the DIRECTION of the error, not its existence:** the stripper can only **remove** text, and the
falsifying input it is meant to reject is a body whose **only** `text/event-stream` spelling sits inside a comment —
which the stripper removes, leaving the window with **no** literal and no `sse_` renderer call, i.e. the limb
**fails** as required. **So the exclusion holds; the hazard is a spelling limit on the instrument, not a hole in the
predicate.**

**Scope discipline, re-stated because this round changed no scope:** no contract amendment, no route/§11/config
change, no census move, `Transport(_)` stays `application/json` with the arm kept, **no `docs/decisions.md` row**,
`P-2` attaches **no** register row, the three non-goals plus the `HEAD` non-goal stand, **no new live battery row**,
the RCA-12 layer statement and the `[x]` clause stand, `user-flow-audit` remains **not triggered**, and the
discharge set's members are unchanged in kind (one **membership** was added — `docs/HANDOFF.md:204-210` — with its
reason printed in §6.1 member 5). **The register stands at 3 rows, caps `[15, 20, 12]`, `Σ = 47 ≤ 400`, every row
`≤ 100`.**

---

## 18. The round-3 findings' disposition (all 14, so the loop can be verified EMPTY)

**Source:** `archive/reviews/2026-09-27-sse-response-surface-spec-gate-round3.md`. **The round-3 record's own
verdicts are `VALIDITY LEG 2 MUST-FIX, 3 SHOULD-FIX, 3 NOTE` + `CRITIQUE LEG 1 MUST-FIX, 3 SHOULD-FIX, 2 NOTE`, and
its ROUND 3 OUTCOME reads `3 MUST-FIX, 6 SHOULD-FIX, 5 NOTE (14 findings across both legs)` — the two countings agree
on the severity tally (2+1 / 3+3 / 3+2 = 14), and both are printed here because round 3's own headline uses the
second.** **The record numbers its findings PER LEG (validity NEW 1–8, whose items 6/7/8 are its NOTE-class rows;
critique 1–6) and prints no cross-leg ids, so this table uses the record's OWN native labels as its row ids —
validity items 1–8 as `NEW-1`…`NEW-8`, critique items 1–6 as `C-1`…`C-6` — and every finding cell additionally
spells its record-native label in words (*"(validity NEW n)"* / *"(validity NOTE n)"* / *"(critique n)"*). **The
table therefore has FOURTEEN disposition rows, one per finding the round-3 record enumerates, and no row without a
finding.** ***(ROUND-5 REMAND, 2026-09-27 — round-4 validity item 1: the previous printing carried EIGHTEEN rows
(`NEW-1`…`NEW-18`) over fourteen findings, `NEW-9`/`NEW-11`/`NEW-12` of which were round-2 dispositions and `NEW-10`
a relabelling of round-3 validity NOTE 8; the lead simultaneously said *"the record's twelve validity findings"* and
*"EIGHTEEN disposition rows covering the record's FOURTEEN findings"*. The rows are renumbered 1:1 onto the record's
own ids, the headline `4 MUST-FIX / 6 SHOULD-FIX / 5 NOTE` is the record's own, and the contradictory sentence is
deleted.***)*** **The `NEW-n` id-space here is round 3's validity leg (do not confuse it
with §16's round-1 `C-n` ids or §17's round-2 `NEW-n`/`C-n` ids — the records are different, and each section prints
its own record's labels).** **The severity counts of these fourteen rows, as the table's own severity column prints
them: validity `2 MUST-FIX, 3 SHOULD-FIX, 3 NOTE` (its `NEW-1`…`NEW-8`) + critique `1 MUST-FIX, 3 SHOULD-FIX, 2 NOTE`
(its `C-1`…`C-6`) = `3 MUST-FIX, 6 SHOULD-FIX, 5 NOTE`** (the same totals as the record's own
`4 MUST-FIX / 6 SHOULD-FIX / 5 NOTE (14 findings across both legs)` headline at
`archive/reviews/2026-09-27-sse-response-surface-spec-gate-round3.md:11` and its `ROUND 3 OUTCOME` block). ***(ROUND-5
REMAND, 2026-09-27 — round-4 validity item 1: the record's headline is
`4 MUST-FIX / 6 SHOULD-FIX / 5 NOTE (14 findings across both legs)`, and the difference is ONE row — the round-3
blocker, which both legs reached independently and which this table carries once per leg (validity NEW 2 at
`2 MUST-FIX` and critique 1 at `1 MUST-FIX`), so the same single defect is labelled MUST-FIX twice in the headline's
count and once per row here; the SHOULD-FIX total `6` and the NOTE total `5` are identical under both countings, no
finding is lost, and each duplicate pair's `MERGED` marker names the fix that covers both.***)***

**WHICH TRIPLE THE TABLE OWES, and why (round 6, stated so the column and the lead cannot be read two ways):** the
table owes **validity `2/3/3` + critique `1/3/2`** — i.e. **the triple its own severity column prints**, whose sum
`3/6/5` is **the record's own headline tally** — and **not** the triple the record's ENUMERATED items imply,
**`2/2/4`** (its items 1–2 `MUST-FIX`, item 3 `SHOULD-FIX`, items 4–8 NOTE-class). **The two triples differ by ONE
row and the reason is a counting convention, not a missing finding:** the record's `ROUND 3 OUTCOME` block counts the
**round-3 blocker twice** — the one defect both legs reached independently, which the record itself prints as
validity NEW 2 **and** as critique 1 — so its headline total reads `3 + 1 = 4 MUST-FIX`, while the **per-item**
labels in the same record print the validity leg's second MUST-FIX as one item and put the record's own validity
SHOULD-FIX total at **3** (its items 2 and 3 at SHOULD-FIX plus the `ROUND 3 OUTCOME`'s third). **Both countings are
printed above so nothing is hidden; the triple in force for this table — and therefore for §18's lead, its severity
column and the scope paragraph after it — is the VERDICT-LINE one, `2/3/3 + 1/3/2 = 3/6/5`, because that is the
counting the record's own severity cells and this table's per-row labels agree on.** A later reader who wants the
`2/2/4` reading must take it from the record's enumerated items, not from this table, and **must not report the two
as a contradiction**: they are the same 14 findings under two counting conventions, and the `MERGED` markers name
every duplicate pair. ***(ROUND-6 REMAND, 2026-09-27 — the lead and the column are aligned in one clause, the
`2/2/4` reading is stated rather than left implicit, and the record's headline is cited by `file:line`
(`…-round3.md:11`).***)*** Where a
finding quoted a clause,
the clause is **kept and marked** (`ROUND-3 TEXT, SUPERSEDED IN PLACE`) and the correction sits beside it.

| # | leg | severity | finding, in one line | disposition | where |
| --- | --- | --- | --- | --- | --- |
| **NEW-1** | validity | **MUST-FIX** | (round-3 record, validity NEW 1) the printed S-1 payload claims `blocked_by` is ABSENT while the landed serde body emits `"blocked_by":null` (no `skip_serializing_if`), so frame 1's printed string omits a term and the equality is un-GREEN-able | **APPLIED — the LANDED form is printed:** the `RagResult` term row is inverted to **present-and-`null`** with the two landed frozen bodies cited (`tests/wire_conformance.rs:1079`, `tests/blind_u2_query_post_greens.rs:488-489`), frame 1's exact string gains `,"blocked_by":null`, a **key-ORDER** row is added (declaration order ⇒ `blocked_by` last, an equality term), the residual-risk sentence's *"omission"* becomes **present-`null`**, and `§16`'s `N-6` row is corrected in place | **§4.4 term 2** (the term table, the frame-1 string, the conventions paragraph), §14 item 1, §16 (`N-6`), **§18** |
| **NEW-2** | validity | **MUST-FIX** | (validity NEW 2) limb 2's evaluator is expressed in printed PRE-FIX `file:line` coordinates + a whole-window text predicate, and the pinned fix moves both: the helper insertion displaces every printed window (~22 lines), the success site's printed window ends before the `.header(…)` line the fix adds (so the limb stays RED after the fix), and the predicate tests *carrying* rather than *using* the literal (at the compliant `:124` site a sibling `let _pin = "text/event-stream";` satisfies it) | **APPLIED — the whole mechanism is replaced, not re-printed:** §5.1 limb 2 is now **SYMBOL-ANCHORED** (item 2: step 1 the fn item, step 2 the match arm whose pattern the item-1 table names; the region is the arm's own text, braced ⇒ brace-matched body, brace-less ⇒ the arm's own expression text), the printed ranges are declared **convenience only** with an explicit *"a row that resolves them as literal coordinates is a WRONG INSTRUMENT"* clause, and the predicate is a **BINDING** test (item 3: literal as the argument of the heading `.header(…)` of the arm's response-producing expression `E`, or an `sse_`-prefixed renderer invoked **in `E`**) with the **sibling-literal counter-control printed as a required fixture that must FAIL**; the per-site RED/GREEN reading is kept (limb 2 = 3 sites, one case each; `P-TP-11` terms `5 ≤ 12`; `Σ caps = 47` unchanged); §13's census row and §14 item 5 are restated to the anchored form; ***(ROUND-6 REMAND, 2026-09-27 — the predicate's FORM is restated once more, in item 3's final token terms (literal after `E`'s last `.header(` token **or** in a `CONTENT_TYPE` slot of `E`'s heading construction; helper alternative conditional on the resolved helper's **tail expression**; each `sse_` name resolved **at most once**), which supersedes this row's `.header(…)`-only phrasing — the disposition (anchor + binding + required counter-control) is unmoved.***)*** | **§5.1 `P-TP-11` + limb 2 items 1–3 (and item 4's table)**, §5.1 note 3, §13 (the `encode_event` sites row), **§14 item 5** |
| **NEW-3** | validity | SHOULD-FIX | (validity NEW 3) §4.2's `kind` labels for `F-4`/`F-4n` are false (`F-4` is a reachable `200` on `C-1`'s arm; `F-4n` is a reachable instance of `C-2`'s arm identical to F-2 plus an extra `mode=graph` param) | **APPLIED — both rows relabelled IN PLACE, consistently with §4.8 and §14 item 2:** `F-4` = *"reachable, but NOT a state of `C-2` — it is a state of `C-1`"*; `F-4n` = *"reachable, but NOT a new state — it IS F-2's state on `C-2`"*; the counted `C-2` set stays **three** (F-1/F-2/F-3) and the **new** `F-4m` row is added as the mode-400 renderer's own counted wire cell; §4.8's `mode=graph` bullet and §14 item 2 read through the labels | **§4.2** (the table's lead, the `kind` column, the closing sentence), §4.8, **§14 item 2** |
| **NEW-4** | validity | SHOULD-FIX | (validity NEW 4) §6.1's arithmetic prints **18** line-ranges while the table holds **17** (member 1 = 2, member 2 = 4, member 3 = 3, member 4 = 7, member 5 = 1) | **APPLIED — the per-member derivation is PRINTED** (`2 + 4 + 3 + 7 + 1 = 17` across the eight named files) and **`17 line-ranges across 8 files` is stated in §6.1, §13 and §12 item 6**; the earlier *"nine"*/*"four cells"* prose figures stay as dated records | **§6.1** (the arithmetic block), **§13** (the discharge-set row), **§12 item 6** |
| **NEW-5** | validity | SHOULD-FIX | (validity NEW 5) §6.1 member 5 re-points `docs/HANDOFF.md:205` but leaves `:208-209`'s in-force *"now `:100-115`"* — the same spelling member 3 moves in `docs/defects.md:81` | **APPLIED — the `:100-115 ⇒ :119-134` re-point is ADDED to member 5**, with the reason (the sentence states `:100-115` as the current landed position of the fn whose header it names; the landed fn is `sse_decode_error_response` at `:119-134`, literal `:128`) and the note that the bullet's own stale-history spelling `:99-114` **stays** as the dated record it already is | **§6.1 member 5** |
| **NEW-6** | validity | NOTE | (validity NOTE 6) §4.1's S-2 mechanism paragraph cites `src/bin/gnosis_server.rs:7944-7949`/`:7986`, which do not exist (the bin is 1288 lines) | **APPLIED — the citations are RE-PREFIXED in place:** both are `src/store/mod.rs` lines (`build_boot_vector_index` `:7942-7987`, its `Ok(Some(VectorIndex { entries }))` tail at `:7986`, its no-provider `Ok(None)` arm at `:7946-7949`), the bin's build path is `compose_boot_indexes(&store, wired.as_ref())` at `:1182` (`[PL-COORD]` — the `:1150` this row prints is the spec-gate-time spelling and resolves to no build call on the landed tree; there is **no** direct `build_boot_vector_index(` call in the bin, per the comment at `:1176`) is separated from them, and the claim (*"a stub spawn HAS a provider, so the `Ok(None)` arm does not fire"*) is stated rather than implied | **§4.1** (the S-2 mechanism paragraph), §13 (cross-references: the bin is **1288** lines at spec-gate time — **`[PL-CENSUS]` the landed figure is `1296`**) |
| **NEW-7** | validity | NOTE | (validity NOTE 7) §5.1 `P-SM-13`'s pointer region is described as brace-matched from the arm's `=>` to its closing brace, but the landed `Transport` arm is **brace-less**, so a literal brace-match would swallow the sibling `Validation` arm's literal at `:128` | **APPLIED — the region for a BRACE-LESS arm is stated as THE ARM'S OWN EXPRESSION TEXT** (from the arm's `=>` to the `,` that ends it inside its `match`), with the braced spelling kept for braced arms and the two spellings declared one rule (*"the arm's own text only"*); the reason (the brace-match would swallow `:128`, destroying the exclusion the same sentence states) is printed | **§4.5 item 4**, §5.1 `P-SM-13`, **§7.4's last row** |
| **NEW-8** | validity | NOTE | (validity NOTE 8) §7.4's no-embed control is a **delta** on the stub's counter while §4.1 claims the S-1 probe makes NO embed call | **APPLIED — the control is pinned as an ABSOLUTE:** record `embed_calls()` as a baseline immediately before driving S-1, drive S-1, assert **`embed_calls() == 0` after it**, then drive S-2 and assert its reading `≥ 1`; the stub's own increment site (`tests/blind_u6_vector_index_freshness_greens.rs:696`, inside the `/api/embed` branch) is cited as the reason a delta would stay green over a non-zero baseline | **§7.4** (the first cell), §5.1 `P-IM-49`, §5.1 note 3 |
| **C-1** | critique | **MUST-FIX** | (critique 1) the fix REMOVES the mode-400 renderer's header and nothing is left to observe it: after the extraction the only witness is limb 2's predicate, so an implementation whose `Validation` arm renders through its own head-less construction passes every printed row | **APPLIED — a WIRE-OBSERVABLE cell is pinned:** on the §7.1-cell-2 (provider-free, token'd) spawn, `GET /rag/stream?query=hello&mode=bogus` ⇒ **`400`** + **exactly one** `content-type: text/event-stream` + the `validation_error` `error` frame, pinned as **§4.2's `F-4m`**, as a term of `P-SM-13` (§5.1), as §7.4's second cell, in §5.1 note 3's arithmetic (`P-SM-13 8 ⇒ 9`), in §5.4 item 8's corpus shape, in §13 (two new census rows) and in §14 item 2; the status is verified against the landed outer gate (`src/bin/gnosis_server.rs:483-490`; `[PL-COORD]`, was `:476-483`), the mode decode (`src/wire/query.rs:296-304`) and `validate_rag_options`' precedence (`src/store/mod.rs:6041`). ***(ROUND-5 REMAND, 2026-09-27 — round-4 critique findings 3 and 4: the cell's green is a PRESERVED-GREEN regression guard (its literal is GREEN today at `:120`, the helper's tuple entry — `[PL-COORD]`, the pre-landing spelling was the renderer's own `:128`; it reddens only under a head-losing extraction, never by itself "becoming GREEN"), and it is SPAWN-INDEPENDENT (the mode gate `:483-490` precedes the provider probe `:491` — `[PL-COORD]`, was `:476-483`/`:484` — so cell 2's spawn is used for REUSE, not requirement) — §4.2 `F-4m`, §7.4's second cell and §14 item 2 are restated to that reading.***)*** | **§4.2 `F-4m`**, §4.3 row 1, **§4.4 term 2**, **§5.1 `P-SM-13`**, §5.1 note 3, §5.4 item 8, §7.1 cell 2, **§7.4**, §13, **§14 item 2** |
| **C-2** | critique | SHOULD-FIX | (critique 2) limb 2's predicate tests *carrying*, never *using*, and at the already-compliant site it is the whole guard | **MERGED into `NEW-2`** (the BINDING predicate + the printed sibling-literal counter-control that must FAIL; the `let _pin = "text/event-stream";` fixture is printed with its unheadered `E`); ***(ROUND-5 REMAND, 2026-09-27 — round-4 critique finding 2: the NAME-PREFIX half alone was still loose, so item 3's helper-binding alternative is now CONDITIONAL ON THE HELPER'S OWN REGION BINDING THE LITERAL** (a head-less helper merely named `sse_<ident>` no longer satisfies any site by construction), **with the helper's own returned head additionally asserted AT THE WIRE by `F-4m`.***)*** | **§5.1 limb 2 item 3**, §14 item 5, §4.2/§7.4 `F-4m` |
| **C-3** | critique | SHOULD-FIX | (critique 3) the printed `file:line` windows are pre-fix coordinates and the pinned fix shifts every window below `:134` | **MERGED into `NEW-2`** (the evaluator re-locates each region by ANCHOR; the ~22-line displacement is named in the superseded-text note as the reason) | **§5.1 limb 2 item 2** |
| **C-4** | critique | SHOULD-FIX | (critique 4) §6.2's `p2` row misses the stale function-range citations at `p2:1451-1452`/`:1461` | **APPLIED — the range is ADDED to §6.2's existing row** (a citation re-point of an already-covered class, NOT a sixth member and not a member-4 range), with the four stale coordinates named line by line (`:1450-1452`'s `:100-115`/`:272-281` pair and `:1460-1461`'s `:105`/`:273` pair) | **§6.2** (the mode-400 pin's own stale citations row) |
| **C-5** | critique | NOTE | (critique 5) §7.4's first cell/§5.1 note 3 vs §4.1's S-1 gloss — the no-embed control is priced weaker than the claim it guards | **MERGED into `NEW-8`** (the control is now an absolute `embed_calls() == 0` after S-1, with its pre-probe baseline recorded) | **§7.4** (the first cell) |
| **C-6** | critique | NOTE | (critique 6) §4.1's S-1 table states the `topK` term only through its consequence | **MERGED into `NEW-8`'s fix** — the S-1 request shape is pinned as **`topK` ABSENT** with the invariance clause (the critique leg reached the same defect as validity NOTE 8 independently; the row is kept so the duplicate leg is on the record and names the one fix that covers it) | **§4.1's probe table** |

**Nothing from round 3 is left as a rule gloss where a list, an anchor, a printed probe or a wire-observable outcome
was asked for:** the two structural defects are settled by **symbol anchors + a binding predicate with its
counter-control printed** (§5.1 limb 2 items 2–3) and by **one new wire cell with its status, header count and frame
code pinned** (§4.2 `F-4m`, §7.4), and the payload defect is settled by printing the **landed** wire form
(§4.4 term 2). **No round-3 finding is REFUTED: all 14 are `APPLIED`, and the four rows whose defect the other leg
reached independently (critique 2 and 3 → validity NEW 2; critique 5 → validity NOTE 8; critique 6 → validity NOTE 8's
`topK` fix) are marked `MERGED` in place, each naming the one fix that covers both.** ***(ROUND-5 REMAND, 2026-09-27 —
round-4 validity item 1: the superseded eighteen-row printing's `R3-V*`/`R3-C*` row ids are gone with it, because
three of those rows were round-2 dispositions and the rest were the duplicate legs now marked `MERGED` above.***)***

**Scope discipline, re-stated for round 5 (nothing moved — the round-4 reading is kept as the dated record below):**
no contract amendment, no route/§11/config change, no
census move, `Transport(_)` stays `application/json` with the arm kept, **no `docs/decisions.md` row**, `P-2`
attaches **no** register row, the three non-goals plus the **`HEAD`** non-goal stand, **no new live battery row**,
the RCA-12 layer statement and the `[x]` clause stand, `user-flow-audit` remains **not triggered**, the discharge set
keeps its **five members / six cells** with **the §6.1 printed list authoritative** at **17 line-ranges across 8
files**, and the register limits hold: **3 rows `≤ 8`, `[15, 20, 12]`, `Σ caps = 47 ≤ 400`, every row `≤ 100`
(max 15), `P-IM-49` 8, `P-SM-13` 9, `P-TP-11` 5.** ***(ROUND-4 TEXT, SUPERSEDED IN PLACE: this paragraph read
*"re-stated for round 4"*.***)***

**Scope discipline, re-stated for round 6 (the paragraph above is kept as the dated record):** unchanged in every
term — no contract amendment, no route/§11/config change, no census move, `Transport(_)` stays `application/json` with
the arm kept, **no `docs/decisions.md` row**, `P-2` attaches **no** register row, the three non-goals plus the `HEAD`
non-goal stand, **no new live battery row**, the RCA-12 layer statement and the `[x]` clause stand, `user-flow-audit`
remains **not triggered**, the discharge set keeps its **five members / six cells** with **the §6.1 printed list
authoritative** at **17 line-ranges across 8 files**, and the register limits hold: **3 rows `≤ 8`, `[15, 20, 12]`,
`Σ caps = 47 ≤ 400`, every row `≤ 100` (max 15), `P-IM-49` 8, `P-SM-13` 9, `P-TP-11` 5.** **Round 6 changed
BOOKKEEPING AND PROSE ONLY, and every change is marked in place where it lands:** the §6 heading/title's member-count
spelling (§6, §6.1), §7.3's fourth blind-shape enumeration, §14 item 2's single-valued `F-4m` status, §5.1 limb 2
item 3's token-level literal rule and terminating helper rule (§5.1, §14 item 5), §5.4 item 8's two round-3
attributions, the §6.2/§12/§14/§15 citation re-points for `docs/next-steps.md:1134`, §4.1's body reference and head
spelling, §4.2/§4.3's `F-4m`/row-1 kind wording, §18's severity-triple reconciliation, and §13's CITATION set gaining
the round-4 record. **No register row, no cap, no executed count, no member, no cell, no probe and no non-goal moved.**

---

## 19. The documentation review's disposition (gate 8, post-greens — the DOC-REVIEW PASS, 2026-09-27)

**Source:** `archive/reviews/2026-09-27-sse-response-surface-doc-review.md` (this gate's own record; the archive is
gitignored — **provenance only**). **This section is the CONTRACT'S half of that pass.** The pass re-measured the
landed tree against this file's own claims and found the head bullet's co-ordinates and censuses **CONFIRMED**
(the bin is **1296** lines; the `"text/event-stream"` literal is **4** at `:120`/`:498`/`:891`/`:963`;
`header::CONTENT_TYPE` is **7**; `encode_event(` is **3** at `:136`/`:494`/`:505**; the router's `.route(` count is
**18**; `std::env::var(` is **4**; `route_bijection()` is **21** rows at `src/server.rs:86-119` with
`GET /rag/stream` at `:102`; the `P-IM-49`/`P-SM-13`/`P-TP-11` caps `[15, 20, 12]` and the pinned executed
`SSE_EXECUTED_TOTAL = 22` are the constants the property target carries). **What this section ADDS is the small
residue the gate owes: one coordinate class the round-2 records print un-marked, and the three docs-precision
notes `docs/specs/sse-response-surface-live-report.md`'s §6 raised. Nothing here moves a rule, a pin, a cap, a
term, a member, a cell, a probe or a non-goal, and no clause above is deleted.**

***(DOC-REVIEW gate 8, 2026-09-27 — THE ONE UN-MARKED COORDINATE CLASS, closed in one clause. The round-2
records' prose rows still print the pre-decode gate as `:476-483` and the provider probe / `store.rag_stream`
call as `:484` (and the `Err`-at-`:489` reading of the decode's early return), where the landed tree reads
**`:483-490`** (the decode's outer gate, `Err(e) => return sse_decode_error_response(e)` at `:489`) and
**`:491`** (`match store.rag_stream(&query, &options).await`). The affected SITES are
**§9.3's row 2** (`GET /rag/stream?query=x&mode=a&mode=b`), **§14 item 2's second paragraph** and
**§14 item 5's note** (the round-3/round-4 records quoted there), plus **§18's `C-1` row's disposition cell** —
each of which carries this class inside `ROUND-2 TEXT` / `ROUND-3` / `ROUND-4` / `ROUND-5` notes. **The
landed reading is `:483-490` / `:491`; the `:476-483` / `:484` spellings are the SPEC-GATE-TIME record and are
kept, as every other stale spelling in this file is.** A later reader must resolve this class to `:483-490` /
`:491` — **every other clause of this file that prints it already carries the `[PL-COORD]` pair and is
unaffected** (§4.1's states table, §4.2's `F-4m` row, §4.3 row 1, §4.8, §5.1 `P-SM-13`, §7.1 cell 2, §7.4's
second cell, §14 item 2's first paragraph, §13's `C-1` row).** ***)***

***(DOC-REVIEW gate 8, 2026-09-27 — THE LIVE REPORT'S §6 NOTE 1, landed as a clause instead of an owed
improvement: `StoreError::EngineUnavailable`'s `Display` IS `"engine is not ready"`, and the wire reading is
PRINTED here so a TestWriter never has to obtain it from a run.** §4.2 term 3 and §4.4 term 2 pin the
`message` term **by equality over the variant's own `Display`** (no message byte has to be predicted), and that
pin is **UNCHANGED**; this clause merely records the string the equality resolves to, measured on the landed
tree by both post-greens gates — the gate-5 set's `SSW-03` and the gate-6 live pass (`503` +
`event: error\ndata: {"type":"error","code":"engine_unavailable","message":"engine is not ready"}\n\n`). **It is
a PRINTED READING, not a new term:** with it, the F-1 cell's frame equality is buildable from this file's text
alone, exactly as the two `ValidationError` details (`"query must be non-empty"`,
`"topK must be in 1..=50"`) already are at §4.4 term 2. The other per-probe messages the gates measured and
this file does not print (`"embedding provider unreachable"` for S-2's `EmbeddingUnavailable`, and the
`EngineUnavailable`-adjacent readings) stay **UNPRINTED and un-owed** — the S-2 cell's term is the `code` alone
(§4.4 term 2's S-2 bullet).*** ***)***

***(DOC-REVIEW gate 8, 2026-09-27 — THE LIVE REPORT'S §6 NOTE 2, landed as a NON-GOAL-scoped clause: `p2`
§5.4's per-key wrongly-typed table's `query` cell is POST-scoped on this surface, and `?query=5` is TEXT on
`GET /rag/stream`.*** ***The clause this corrects:** `docs/specs/p2-gnosis-server.md` §5.4's per-key table row
`| query | a present non-string is a decoder-level Err(Validation) ... | ... a present non-string (5/null/{}/[]) ⇒
decoder Err(QueryDecodeError::Validation(ValidationError)) ⇒ 400 validation_error |` (the table is §5.4's, whose
own heading — *"The single mode rule (shared by `POST /rag/query` and `GET /rag/stream`)"* — is why a blind
reader applies it to both routes). **On the SSE surface that half does not apply:** `decode_query_sse` takes
`SseParams { query: Option<&str>, top_k: Option<&str>, mode: Option<&str> }` (`src/wire/query.rs:151-162`), so a
non-string `query` param is simply **not a string param** — it decodes as the **text** the client sent, the
route's own validation then applies to it, and `GET /rag/stream?query=5` answers **`200`** with a result frame
echoing `"query":"5"` (`docs/specs/sse-response-surface-live-report.md`'s `SSW-11` row; identically at gate 5).
**The `p2` §5.4 table itself is NOT amended by this unit** (it is the POST payload's table and it stays true of
the POST path — §5.4's own split names the SSE half as the `mode` token); what this clause records is the
**surface scope**, so a later blind reader does not re-derive the false `400` expectation the gate-5 pass had to
correct. **No row, cell or probe of this unit observes that shape** — `F-2`/`F-3` are the empty-`query` and
out-of-range-`topK` shapes, and the `?query=5` reading is one of the gate-5/gate-6 sets' own recorded rows, not
a cell of this contract.** ***)***

***(DOC-REVIEW gate 8, 2026-09-27 — THE LIVE REPORT'S §6 NOTE 3, already covered and here re-pointed: the
pre-stream `StoreError` arm does NOT call the helper directly — it reaches the shared head site through the
route's own renderer.** §4.1's signature bullet names the arm's chain as `sse_decode_error_response(&e)` →
`sse_frame_response(status, frame)` and §13's CITATION block prints the same; **what those two cells do not say
in one sentence is the delegation step**: the landed arm is
`Err(e) => { let (status, _) = server_status(&e).unwrap_or((500, "")); let frame = encode_event(&RagChunk::Error(e)); sse_frame_response(status, frame) }`
(`src/bin/gnosis_server.rs:503-507`; the arm's `encode_event(` call is `:505` and its helper call is `:506`),
i.e. **the arm calls `sse_frame_response` itself** (one hop), while the **mode-400 renderer** reaches the same
helper through **its own** `Validation` arm (`:138`) — and the `Transport` fallback of that renderer stays
`application/json` (§4.5). **Both arms therefore carry the pinned head from the ONE helper, which is what §4.6
alternative 2's "partial and disclosed" consolidation means; the mode-400 cell (`F-4m`) and the `C-2` cells
share that one head-construction site**, as the live report's §6 note 3 observed.** ***)***

**File-length reading, stated once so the tracker's figure has a home:** *this file* was **2256 lines** as the
doc-review pass began its read (instrument: a full read of the file, whose pre-edit last line was §18's closing
scope-discipline paragraph), and it is **2384 lines** as this sentence is read — after this pass's four dated
clauses, the head bullet's doc-review line and §13's CITATION-set closure landed (each an insertion; this pass
deleted no byte). **Neither figure is a stale figure: the first is the pass's entry reading and the second is the
pass's exit reading**, each measured rather than estimated. The head bullet's **`2202`** (gate 7) and the
`2192`-class (spec-gate-time, `docs/next-steps.md`'s cell) figures are the earlier passes' pass-time readings and
stay as their dated records; **this pass's own §19 markers add lines, so a later reader must re-count — and a
later marker pass must re-count again — rather than quote any figure as current.**
