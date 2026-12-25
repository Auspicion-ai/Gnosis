# §7.2 F2 — Engine wire contract (mechanism-agnostic codecs + encoding layer)

- **Unit:** §7.2 F2 — engine transport/API reconciliation (the last OPEN unit in
  `docs/next-steps.md`).
- **Status:** **CONTRACT (REALIZED-GREEN — landed 2026-09-09)** — this is the behavior
  contract the F2 unit's TestWriter derives its red set from, and the wire schema the
  Astrographer shell will implement identically. It pins the codec + validation
  + SSE + health + envelope layer **only**. It does **not** build a server, does
  **not** add runtime dependencies, and does **not** mutate the frozen §4.1/§4.5
  types. The F2 unit shipped green (**360 total tests**) matching §1–§13.
- **Gate:** proposal-review **PASSED** — Architecture A1 (`7-2-f2-review.md`,
  decision `F2-WIRE-CONTRACT-A1`). Delegation is complete; the unit is implemented.
- **Contract cross-refs:** `docs/specs/gnosis.md` §4.6.1 (the retrieval trio),
  §4.1.5 (`RagStore` persistence seam — the wire covers the **retrieval trio**,
  not CRUD), §4.1.4/FS-4 (`ConflictError` = HTTP 409), §4.3.4 (audit), §6
  (FS-1..FS-26 for the code map); `docs/specs/7-2-f2-review.md` (the verdict +
  deliverable set + scope guardrails); `docs/decisions.md` `F2-WIRE-CONTRACT-A1`.
- **Date:** 2026-09-09. **Author-role:** spec_writer.
- **Scope:** `src/wire/` + the re-export surface in `src/lib.rs`. Companion PBT
  register: `docs/specs/7-2-wire-property-register.md`.
- **U1 status note (2026-09-16):** amended by **U1** of the inbound GR-1..GR-9 set (the P2/F2
  contract amendment, authorized by the gate-1 go-ahead in `docs/specs/gnosis-gr-inbound-review.md`
  §Go-ahead record) — the additions are **§2** (U1-pinned, code-bearing units named), **§4.5** (the
  `ragQuery` request/response wire), **§4.6** (the one wire-visible change cursor), **§4.7** (the
  `GET /changes` SSE feed), **§5** (the `StoreError::wire_code` table + the count restatement — **`21` is the
  U1-time record, `22` after the fold**, §11), **§7.1** (the structured transport
  decode-error body), **§9.1** (subsystem-flag capability semantics), **§12** (the amended V-8 + the
  new V-15..V-19), **§13/§14/§15** (assertion guide, cross-refs, red-set notes) and **§16** (the
  FS-3 vs FS-13/14/15 retrieval-semantics ruling). **Contract-only**: no `src/`, no `tests/`, no
  cargo; the implementing units **U2/U3/U4/U5 are NOT authorized** and each code-bearing statement
  names its unit. **Zero new register rows** land in U1 (see §9.1). ***SUPERSEDED (2026-09-16) as to
  the two code-bearing units: U2/U3 AUTHORIZED (2026-09-16; registers authored in `p2` §9.5.1/§9.5.2);
  U4/U5 NOT authorized; **(2026-09-17) BOTH LANDED — U2 code LANDED, U3 LANDED-GREEN (the §U3 status note
  below).*** The status clause now reads **U2/U3 AUTHORIZED (2026-09-16; registers
  authored in `p2` §9.5.1/§9.5.2); U4/U5 NOT authorized** — U2's and U3's code has since
  **landed** (U2 2026-09-17; **U3 LANDED-GREEN 2026-09-17**); U4
  (change cursor + paged reads + `GET /changes`) and U5 (boot vector-index build) were the two **NOT-authorized** code-bearing units at that clause's date — a **HISTORICAL, DATED** status reading, not a live one: **both have since been authorized and landed** — U4 **AUTHORIZED AND LANDED** (ACTIVE decision `U4-CURSOR-PAGED-READS-LANDED`, its register `P-IM-26`…`P-IM-32` authored and its §11 row discharged) and U5 **AUTHORIZED 2026-09-22 and LANDED-GREEN** — so **neither unit carries a live `NOT authorized` status**, and the in-force reading is the U4 marker immediately below and the U5 marker that follows it. ***(FINAL REMAND ROUND 17 (A-1), 2026-09-22 — THE SENTENCE THIS CELL HAD LOST, COMPLETED: the words `stay **NOT` ended this clause mid-word and the marker block began immediately after, so the join the round-15 M-1 marker claimed had not been performed on the bytes (the repair removed the *complete* second copy and left the *truncated* first one, whose closing phrase was part of the removed copy). **What was changed:** `stay **NOT` ⇒ `were the two **NOT-authorized** code-bearing units at that clause's date — a HISTORICAL, DATED status reading, not a live one: **both have since been authorized and landed** …`, i.e. the clause is now ONE complete sentence with a terminal period, and it **asserts no live `NOT authorized` status for either unit** (it names the units' status **at that clause's date** and states both later landings). Every other byte of the sentence above — including the quoted clause `U2/U3 AUTHORIZED (2026-09-16; registers authored in `p2` §9.5.1/§9.5.2); U4/U5 NOT authorized` and the landing sentence — is kept verbatim. **The status of the M-1 marker below, reconciled:** its *"the join, in force — ONE coherent status clause"* claim is the **record of round 15's intent and of the clause set it named**, and it is now true **of the bytes**; the sentence-completion is **this round's (round 17) act**, and the M-1 marker is not re-written because it is a dated record. The in-force, undated reading is the U4 marker below and the U5 marker after it.***)***
  ***(D-D1 REMAND ROUND 15 (M-1), 2026-09-22 — THE CELL'S ORPHANED FRAGMENT, RE-JOINED AND ITS DUPLICATED HALF MARKED: **the join, in force — ONE coherent status clause: `U2/U3 AUTHORIZED (2026-09-16; registers authored in `p2` §9.5.1/§9.5.2); U4/U5 NOT authorized`; U2's and U3's code has since **landed** (U2 2026-09-17; **U3 LANDED-GREEN 2026-09-17**); U4 (change cursor + paged reads + `GET /changes`) and U5 (boot vector-index build) were **NOT authorized** at that clause's date, and both later landings are stated by the U4 marker below and the U5 marker that follows it. — RECONCILED WITH THE BYTES BY FINAL REMAND ROUND 17 (A-1), 2026-09-22: this claim is true **of the bytes as of round 17**, and it was **not** true when round 15 wrote it: that repair removed the *complete* second copy of the landing sentence and left the *truncated* first one, whose final words were the removed copy's own, so the sentence above ended mid-word (`stay **NOT`) and this marker's join claim was **an intent, not a performed edit**. **Round 17 completed the sentence** (its own dated marker sits at the end of that sentence), so the clause now reads as one complete sentence and this marker needs no re-wording; the round-15 bytes are kept verbatim throughout and nothing this marker quotes moved.**** The byte run removed here (four lines beginning *"LANDED-GREEN 2026-09-22 (the §U5 status note below)…"* and ending *"…no `Property-id` is claimed for it."*) was a **pasted block that duplicated this clause's own landing sentence** (carried immediately above) **and had lost its opening clause**, so the cell read as two status clauses with different subjects. **Its bytes are quoted VERBATIM as this cell's dated record of the duplicated half:** *"**LANDED-GREEN 2026-09-22 (the §U5 status note below); U4 NOT authorized** — U2's and U3's code has since **landed** (U2 2026-09-17; **U3 LANDED-GREEN 2026-09-17**); U4 (change cursor + paged reads + `GET /changes`) remains **NOT authorized** (it needs the consumer-side `SHELL-2`), and no `Property-id` is claimed for it."* **Why it is removed rather than kept as live text:** its only unique clause is the **status word**, which the two markers state in force, and a second live status clause is the defect this repair closes — nothing else it said is lost, because its landing sentence is the one carried above.***)***
  ***D-D1 REMAND ROUND 15 (M-1), 2026-09-22 — THE U4 MARKER THIS CELL LACKED: this cell's U4 half — *"U4 (change cursor + paged reads + `GET /changes`) remains **NOT authorized** (it needs the consumer-side `SHELL-2`), and no `Property-id` is claimed for it"* — is **SUPERSEDED IN FACT**, exactly as the U5 half is by the marker below. **In force: U4 is AUTHORIZED-AND-LANDED** (ACTIVE decision `U4-CURSOR-PAGED-READS-LANDED`, `docs/decisions.md`: the landed accessor set, the `JournalEntry` `kind`/ids extension, `ChangeEvent`/`decode_change_event`, the **17-row** `route_bijection()` and the bin's `GET /changes` + two paged routes; `SHELL-2` is a **consumer obligation owed upstream**, not a precondition), so the `U4/U5 NOT authorized` wording above stands as the dated record. **What remains open on this file's own surfaces is the DURABLE half only** (the real trim advancing the floor, the persisted journal — `docs/specs/durable-store-spec.md` §2.15/§5.3) **plus the consumer's O-8 amendment**; this file's other U4-status sites (§9.1's status note, §12's marker) carry the same reading.***
   ***(U5 update, gate 8, 2026-09-22 — the U5 half of the status clause above: U5 was authorized on 2026-09-22, its typed register landed in `p2` §9.5.5 and the unit is LANDED-GREEN; only U4 remains unauthorized. ***(SUPERVISOR CLOSE-OUT, 2026-09-22 — D-D1's spec gate returned EMPTY at confirm round 17; this residue item landed with the close-out, and the superseded wording stands as its dated record: **this clause is superseded: **U4 was authorized and is LANDED** (ACTIVE decision `U4-CURSOR-PAGED-READS-LANDED`; its register `P-IM-26`…`P-IM-32` authored and its §11 row discharged — the sentence completed above and the U4 marker carry the in-force reading).***)*** The superseded clause above stands as the
  historical record of what *the U1 amendment itself* authorized; the same dated marker, with the same
  reading, is carried by this file's §2 guardrails block (`:187-198`) and by `p2` §U1's status
  block (`docs/specs/p2-gnosis-server.md` §U1). *(**Doc-review 2026-09-17:** the clause here cited "this
  file's §14 note (`:1415-1416`, `:1428-1432`)" — those lines are now §12's V-16/V-17 framing and carry no
  authorization marker, so the reference was stale and is re-pointed to the §2 block that actually carries
  the marker; the pre-edit line numbers are kept here as the drift record.)* **Zero new register rows** land in U1 (see §9.1).
- **U2 status note (proofread pass, 2026-09-17; annotation only — no pinned content changed).** **U2's code has
  LANDED** (`src/wire/query.rs`, `src/wire/mod.rs`/`src/lib.rs` re-exports, `src/bin/gnosis_server.rs`'s
  shared decode-error renderer, the SSE pre-stream `error` frame and the checked POST handler): verified
  **`cargo test` 582 passed / 0 failed**, the U2 property layer 400 cases HELD, the blind set
  `tests/blind_u2_query_post_greens.rs` **24/24**, and the live battery's `R-L1` PASSED live. So this file's
  §4.5/§7.1 **"code lands in U2" / "U2-time"** markers now read **LANDED** (their historical wording is kept),
  the moved code-line citations have been re-pointed where they describe the landed state, **F2 §4.4 now pins
  the SSE media type (`Content-Type: text/event-stream`, F-2)**, and **§13's `validate_rag_result` cell names
  its two landed arms** (a traceless result is not representable — `MissingTrace` is `decode_rag_result`'s, not
  the validator's). See `docs/specs/p2-gnosis-server.md` §U1's U2-landed bullet for the full record, and
  `docs/defects.md` **P-5** (the pre-existing `text/plain; charset=utf-8` SSE error-frame divergence, **OPEN**) and
  **P-6** (the reported wrongly-typed-`n` divergence between §4.5/§13's clause and the landed decoder —
  **CLOSED 2026-09-16**: the supervisor ruled the clause correct and the decoder was implemented to it,
  `object_option`, `src/wire/query.rs:188-202`; the companion wording defect **P-7** is CLOSED docs-side).
  ***(MEMBER-4 DISCHARGE (U2-record pointer's status word) — `SSE-RESPONSE-SURFACE`, 2026-09-27, the
  landing pass; `docs/specs/sse-response-surface.md` §6.1 member 4, this cell's range `wire:57` as printed
  at spec-gate time (re-located here by its own text).*** ***The pointer's status word above —
  `docs/defects.md` **P-5** (the pre-existing `text/plain; charset=utf-8` SSE error-frame divergence,
  **OPEN**) — is **SUPERSEDED IN FACT and KEPT VERBATIM as the dated record**, per §6.1's never-delete
  rule: **P-5 is now FIXED** (the unit's landing pass closed it — the pre-stream `StoreError` arm
  `src/bin/gnosis_server.rs:503-507` renders through the `[[bin]]`-private helper `sse_frame_response`
  `:114-124` and carries `Content-Type: text/event-stream` exactly), and so is its sibling row
  `docs/defects.md`'s `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE` (the success arm `:492-502`, the pinned builder
  chain's `.header(header::CONTENT_TYPE, "text/event-stream")` at `:498`). **P-6**/**P-7**'s status words
  are untouched by this unit. A status-word re-point, not a truth change to any other clause of this
  file. ***) ***(POST-LANDING COORDINATE RULING, 2026-09-27 — gate-4 adversarial finding F4: the coordinates re-pointed by this marker are the SPEC-GATE-TIME reading and the landing pass displaced them (the helper `sse_frame_response` was inserted above `rag_stream_handler`). **ON THE LANDED TREE: the helper is `src/bin/gnosis_server.rs:114-124` (literal :120); the re-shaped mode-400 renderer is `:126-141` (its `encode_event(` call `:136`); the success arm's pinned chain is `:492-502` (header `:498`); the pre-stream `StoreError` arm is `:503-507` (its `encode_event(` call `:505`); the `Transport` arm stays `application/json` at `:133`.** Every spec-gate-time coordinate above is kept verbatim as this marker's dated record; the clause name is the anchor, the number is the convenience (spec §8.1).**)******
  **POST-GREENS DOC-REVIEW (2026-09-16, docs-only; nothing pinned changed):** the documentation reviewer
  reconciled this file's U2-bearing sections (§4.4/§4.5/§7.1/§9.1/§12/§13/§14) against the landed tree — the
  stale `src/wire/query.rs:155` citation (⇒ **`:157`**, §4.5), the two headings' "code lands in U2" markers
  (now **LANDED**), the pre-U2 "today"-descriptions of the non-object-payload row (§7.1/§13, now the landed
  `invalid_envelope` outcome), §7.1's `request_decode_code` marker (now named and landed, `:339-350`) and
  §14's V-15..V-19 landing state (V-15/V-15.1/V-18 landed with U2; V-16/V-17/V-19 remain U4's;
  `health_report_shape_frozen` — **LANDED with U3** (2026-09-17; `tests/wire_conformance.rs:1263`), not
  merely owed) — **no vector literal, rule or row was changed.** Review record:
  `archive/reviews/2026-09-16-u2-query-post-contract-doc-review.md` (gitignored provenance).
- **U3 status note (proofread pass, 2026-09-17; annotation only — no pinned content changed).** **U3's code has
  LANDED-GREEN.** The six `EngineSubsystems` flags are now **derived at read time** in `get_engine_status`
  (`src/store/mod.rs:4193-4232`), the lib-visible boot seam `boot_wiring(provider: BootProvider, snapshot:
  &DerivedIndexes) -> (EngineState, EngineSubsystems)` is landed (`src/lib.rs:69-110`), the bin's boot applies
  **only** the returned `EngineState` plus its own wiring — never a flag mask (`src/bin/gnosis_server.rs:378-408`
  at U3; **after U5 the boot block is `:381-437`** — the build at `:414` and the wiring at `:433-437`; gate 8,
  2026-09-22),
  the V-8.1/V-8.2 golden literals are amended in the same unit (`tests/wire_conformance.rs:1061-1112`, with
  `boot_wiring_couples_to_the_derived_read` at `:1129`) and the conformance assertion `health_report_shape_frozen`
  is landed (`:1263`). Verified: **`cargo test` 604 passed / 0 failed** (serial), green **with and without**
  `GNOSIS_SERVER_OLLAMA_URL` set; the five U3 property rows HELD (`P-IM-7` 25 / `P-IM-8` 26 / `P-IM-9` 26 /
  `P-SM-5` 25 / `P-SM-6` 25 = **127 executed ≤ 400**); blind set **13/13**; live battery **9/9** (incl. `R-L2`);
  `cargo fmt --check` exit 0, `cargo clippy --all-targets` 0 warnings, `cargo build` clean. So this file's
  §9.1 and §12's **"U3 must derive it" / "the literals are pre-U1 masks" / "U3 makes the live mask honest"**
  markers now read **LANDED** (their historical wording is kept in place), and the code-line citations that
  drifted when U3's in-tree comment insertions shifted them have been re-pointed (§9.1's table, §12's V-8.2
  reachability bullet). Two U3-time findings are filed as **OPEN** rows in `docs/defects.md` — **post-boot
  provider loss is invisible to `/engine/status`**, and **`encode_result`'s `expect` panic path** — and neither is
  a U3 regression (every pinned U3 row passes).
- **U2 red-phase ambiguity pin (2026-09-16; docs-only, ADDITIVE — no pinned rule rewritten, no register row
  added).** This file's two annotations, both cross-referencing the pin stated **once** in
  `docs/specs/p2-gnosis-server.md` §5.3 ("**THE TWO-LAYER READING OF THE `absent ⇒` COLUMN**"): **(a)**
  §4.5's "Absent `mode` ⇒ `Flat`" and "wrongly-typed ⇒ ABSENT ⇒ documented default" bullets now state the
  layers explicitly — the **decoder's** output for an absent/wrongly-typed value is the store's own
  `Option` field `== None` (`Some(Flat)` is never a decoder output; only a **well-formed vocabulary
  string** yields `Some(token)`), while `Flat`/`10`/`'none'` are the **engine's query-time** readings
  (`mode.unwrap_or(QueryMode::Flat)`, `src/store/mod.rs:4060`, `:4168`); **(b)** §7.1's new
  "which part of the body is pinned" note + §12's **V-15.1** binding note state that the
  **code/status/header/keyset** are the byte-binding pins and the **`message` value is the implemented
  renderer's own output** (the golden asserts the structure **plus** the derived string, not a
  hand-written literal). §7.1's `message` contract rule (the four string-carrying variants
  verbatim/may-be-empty; `UnsupportedSchemaVersion(v)` non-empty) and **V-15's own literals are
  unchanged**; `p2` §5.5's rule is unchanged and its companion record is `p2` §U1's ambiguity-pin bullet.
- **U1 status note — REMAND (2026-09-16):** the spec-gate reviewer returned **4 MUST-FIX + 7 SHOULD-FIX
  + 6 NOTES** on U1's first pass; **all 17 are addressed in this file and in
  `docs/specs/p2-gnosis-server.md` in place** (the finding-by-finding disposition is reported with the
  remand). This file's substantive remand changes: **(F1)** §4.5's `filters` casing rule now pins the
  **canonical §4.5.2 shape** (`docs/specs/gnosis.md:692-694`) instead of the store's serde casing, with
  the store casing labelled the **response/audit** shape and `filters` **not** a
  `serde_json::from_value::<QueryAuditFilters>` pass-through (a silent all-`None` — the GR-2 defect
  class); **(F2)** the `mode`/`expand`/`compression` token check is located in the **U2 wire resolver
  only** (the fields are typed enums, so it cannot be a `validate_rag_options` arm), and the `expand`
  400 is annotated a **new state created by this amendment** whose addition is requested upstream;
  **(F3)** §16 extends the narrowing to **§4.6.1's `ragQuery` throw column (`:872`) and FS-13's
  `hyde: true` clause (`:1037`)**; **(F4)** the SSE mode fail-state's status is pinned **400** (§13);
  **(F6)** V-16/V-17 are labelled **codec-level vectors over a synthetic `JournalEntry`**; **(F7)** the
  additive status signal is scoped to **`HealthReport`**, and frozen canonical `EngineSubsystems`
  **MUST NOT** gain/lose/re-type a field; **(F9)** the refused cursor semantics are narrowed to **no
  request-side as-of-N / point-in-time** semantics, with a U4 page token defined as a **resume token**;
  **(F10)** §4.4's closed `<type>` set is annotated as the **retrieval** family; **(F11)** §4.7's `kind`
  gains unknown-token tolerance + the rename binding; plus the NOTES **F12** (`UnknownMethod` arm),
  **F13** (the non-object-payload row is U2-time), **F14** (the cursor is not a
  coherence/validation token), **F15** (`Content-Type` exactly `application/json`), **F16** (§2's two
  superseded guardrails) and **F17(ii)/(iii)** (the key count; the `P-SM-3` citation). **No pinned
  content that is still true was deleted** — superseded statements are marked in place.
- **U1 status note — REMAND-2 (2026-09-16):** the verification reviewer confirmed **F1–F17** (F5
  PARTIAL) and returned **one MUST-FIX (N1) + two SHOULD-FIX (N2, N3) + three NOTES (N4–N6)**; **all six
  are addressed in this file and in `docs/specs/p2-gnosis-server.md`**. This file's changes: **(N1)**
  §4.5's `expand`/`compression` paragraph no longer claims the SSE `error`-frame outcome — **only `mode`
  has a POST *and* an SSE outcome**, the two others are **POST-payload-only** and the SSE params
  `?expand=`/`?compression=` are **ignored ⇒ the option's default, never a 400** (the same split is
  pinned in `p2` §5.4, and §13's token row + SSE-parity state are aligned to the mode-only claim);
  **(N2)** §13's wrongly-typed corpus gains `expand:5`/`compression:null` (with `p2` §5.3 as the
  canonical corpus) and the "only a **string** reaches the token check" rule is stated; **(N6)** §9.1's
  F7 blast-radius citation is corrected to **nine** `EngineSubsystems { … }` literals (the pre-remand
  "ten" and its `tests/props_wire.rs:282` citation were wrong — that line is the
  `fn all_true_subsystems()` **signature**); **(N3)** the `docs/HANDOFF.md` addendum now states row 51's
  relationship explicitly (that file's change). **(N4)/(N5)** are `p2` §5.3/§10/§11 pins (option
  reachability; `filters:{}` is present/valid/honored, and the wire surface exposes no
  `nodeKind: 'community'`). **Zero new register rows**: the §9.1
  row relationship and this file's register claim are unchanged, and no pinned content still true was
  deleted.
- **U5 spec-gate REMAND ROUND 4 note (2026-09-22; docs-only, ADDITIVE — no rule, row, type or map changed).**
  The third one-pass remand on `p2` §9.5.5 returned 6 findings (2 MUST-FIX / 1 SHOULD-FIX / 3 NOTE); this
  file is touched by two of them. **(MUST-FIX 1)** §16's **rule 1** and §16's **rule 3's narrowing clause**
  (§4.6.1's `ragQuery` throw column) re-point the `p2` §5.9 anchor they cite to **§5.9's
  `Precedence (pinned)` bullet** with its **re-read line number `:1585-1592`**
  (`docs/specs/p2-gnosis-server.md`); the `:1582-1589` spelling each rule previously carried
  is kept in place as the **superseded record** (it started on two rows of §5.9's outcome table and ended
  mid-bullet). **(SHOULD-FIX 3)** §12's **V-8.2** reachability bullet and the U5 note's V-8.2 clause now
  **scope** V-8.2's gloss to the provider-`Absent`/`Unreachable` boot — the producer probes verified by text
  at `tests/wire_conformance.rs:1228`/`:1237` — *gate-8 re-read, 2026-09-22: the landed probes (2)/(3) are at
  those lines; the `:1209`/`:1218` spelling this note carried is the U3-time record* — and state that U5's failed-`Reachable`-build `Degraded` mask
  (`vector:false`, `embedding:true`, `reranker:false`, the same `lastError`) has **no golden of its own**: it
  is asserted only by `p2`'s `P-IM-15` and by the live battery row `R-L3`'s PASS (v). The **values** V-8.2
  pins are unchanged; only the universal **phrasing** was over-claimed. **No vector literal, no rule number,
  no register row, no §11 code, no type and no key set changes**, and the `tests/wire_conformance.rs`
  fixture-comment reconciliation the scoping implies is a **TestWriter obligation** (recorded in `p2`'s
  REMAND-4 status bullet), not an edit this docs pass makes.
- **U5 status note (gate 8, 2026-09-22; annotation only — no pinned content changed).** **U5's code has
  LANDED-GREEN** and its whole gate chain (adversarial, blind-greens, live battery, doc review) has run:
  the build seam is `build_boot_vector_index` (body in `src/store/mod.rs:5369`, name re-exported at
  `src/lib.rs:126`), the bin's boot wiring is `src/bin/gnosis_server.rs:381-437` (the build call at `:414`,
  the composed snapshot at `:416-419`, the pinned `boot_wiring` order at `:425-432`, the wiring at
  `:433-437`), and the derivation-site comment at `src/store/mod.rs:4210-4215` is reconciled to the
  post-U5 predicate (the Implementer obligation `p2` §9.5.5's same-unit table named). Verified: **`cargo
  test` 655 passed / 0 failed** (serial; baseline 604 → +24 U5 in-crate → +27 blind), green **with and
  without** `GNOSIS_SERVER_OLLAMA_URL`; the U5 property layer **314 executed / 355 caps ≤ 400** (8 rows
  HELD); the blind set `tests/blind_u5_boot_vector_index_greens.rs` **27/27 GREEN** (2 live-HTTP + 25
  lib-level); the live battery's **`R-L3` (i)/(ii)/(iv) PASSED live** (with (iii) and (v) parked, and
  `R-L2`'s amended `vector:true` cell re-verified live — `docs/specs/p2-gnosis-server-live-pending-battery.md`
  §7); `cargo fmt --check` exit 0, `cargo clippy --all-targets` 0 warnings, `cargo build` clean. So this
  file's **§9.1 `vector` row** and **§12's V-8.1/V-8.2 U5 notes** now read **LANDED** (their historical
  wording stands as the record), and the **§9.1/§12 "U4/U5 NOT authorized" markers** are annotated
  accordingly: **U5 is authorized and landed; U4 remains HELD** (it needs the consumer-side `SHELL-2`). ***(DOC-REVIEW gate, 2026-09-22 — the U4 half of this status note is superseded in fact and is the in-force reading's predecessor: U4 was AUTHORIZED and its code is **LANDED-GREEN** (all eight gates run; red set **104** missing-symbol compile errors → in-crate green **720** → blind-greens **+40** → trio `cargo test` **760 / 0** serial; property layer **400 executed / 400 caps ≤ 400**, 7/7 rows HELD; blind-greens **40/40**), and `SHELL-2` is a **consumer obligation owed upstream** (`docs/HANDOFF.md`), not a precondition. The wire surface this file pins for U4 (§4.6's cursor, §4.7's frames) is now implemented in `src/wire/sse.rs` (`ChangeEvent`/`decode_change_event`) — the contract itself is unchanged by the landing.)***
  **Nothing here is owed as a wire change:** U5 adds **no** type, key, code, route or §11 row — the flag's
  predicate is the unchanged `snapshot().vectors.is_some()` and only *what the boot puts in the snapshot*
  moved. The failed-`Reachable`-build branch is asserted at lib level only (`p2` §9.5.5's `P-IM-15`; the
  live criterion is **PARKED — not live-verified**), and U5's adversarial pass filed `U5-ADV-1`…`U5-ADV-5`
  plus **`P-9`'s fired trigger** as OPEN rows in `docs/defects.md` (one follow-up "U5 honesty/freshness"
  unit is being opened for `U5-ADV-1`).

---

## 1. What F2 asks

Pin the concrete wire serialization for the Astrographer-shell → Gnosis-engine
proxy seam (§5.1), restricted to the §4.6.1 **retrieval trio** — `ragQuery`
(`RagResult`), `ragStream` (`RagChunk`), `getEngineStatus` (`EngineStatus`,
health) — **plus** the two §4.3.4 audit entry and the SSE framing needed to carry
them. The transport mechanism (HTTP/REST + SSE vs a native IPC channel) is
**deliberately deferred** to a later shell-integration unit; F2 delivers only the
**mechanism-agnostic wire codecs + validation + SSE single-event framing + health
serialization + versioned envelope**. This makes the proxy seam testable
end-to-end (the review's named benefit) and confirms the
`EngineUnavailable`/`EngineError` split against the encoded failure modes.

F2 is **not** a server, **not** a client, and ships **no new runtime deps**
(serde / serde_json / tokio / futures already present suffice). The §4.1.5
`RagStore` persistence surface (34 methods) is out of scope; only the retrieval
trio crosses the wire.

---

## 2. Scope guardrails

**In scope (this contract):**
- `StoreError::wire_code()` — the stable, unique code string per §6 FS variant.
- JSON codecs for the two non-`Serialize` types — `RagChunk` and `StoreError` —
  encoded in `src/wire/`, **not** by mutating the frozen store enum's derive
  surface.
- `RagResult` (already `Serialize`) encoding; the wire wraps it in the envelope
  and adds the decode-then-validate step.
- **decode-then-validate** — malformed body → `EngineError` outcome; well-formed
  body missing `trace` → `TraceUnavailable` outcome (FS-9 / FS-10 realized at the
  decoder).
- **Single-event SSE** framing (`event: result|done|error`), honest to the
  single-shot `rag_stream` (`[Result, Done]` / `[Error, Done]`).
- **Health** serialization of the already-`Serialize` `EngineStatus`.
- The versioned **envelope** `{schemaVersion, idFormat, payload}` carrying the
  deferred UUID-v4 id decision.

**NOT in scope (explicit):**
- A hosted HTTP or native-IPC server (deferred to the shell-integration unit).
- Full `RagStore` CRUD routing.
- HTTP-status **rendering** (this contract documents the map as reference only;
  the shell renders it).
- Bind/auth/TLS + loopback enforcement (recorded **shell-owned**).
- Boot→READY lifecycle (the existing `set_engine_state(Ready)` fixture suffices).
- A shell-side SSE client.
- RFC-4122 id adoption (deferred to the suite/HANDOFF via the `idFormat` seam).
- Incremental multi-chunk `rag_stream` streaming (a separate `rag_stream` engine
  unit).
- Zero new runtime dependencies.

**U1-pinned here, code-bearing elsewhere (none of these units is authorized).** The U1 amendment
pins the **wire** for four surfaces whose **code** lands in a later unit. Naming them keeps F2's
"no server, no client" scope honest:

***SUPERSEDED (2026-09-16) as to U2 and U3: U2/U3 AUTHORIZED (registers authored in
`docs/specs/p2-gnosis-server.md` §9.5.1/§9.5.2); U4/U5 NOT authorized; **(2026-09-17) BOTH LANDED —
U2 LANDED and U3 LANDED-GREEN (see this file's §U2/§U3 status notes at the top).*** The status sentence above
therefore now reads **U2/U3 AUTHORIZED (2026-09-16; registers authored in `p2` §9.5.1/§9.5.2);
U4/U5 NOT authorized** — it was written before the user authorized the two code-bearing units, and it
stands as the historical record of what *the U1 amendment itself* authorized. The table's `code lands
in` column is unaffected (it names the **unit**, not an authorization state): **U2's and U3's
*code* has since LANDED (U2 2026-09-17; U3 LANDED-GREEN 2026-09-17); **U5 is likewise AUTHORIZED (2026-09-22) and LANDED-GREEN** (its typed register is `p2` §9.5.5; the §U5 status note above), so **U4 alone remains NOT authorized** and the §4.6/§4.7 rows stay owed and id-less. ***(REMAND ROUND 12, 2026-09-22 — THE `U4 alone remains NOT authorized` SENTENCE IS NOW **SUPERSEDED IN FACT IN THE LIVE CLAUSE ITSELF**, not only inside the 2026-09-22 DOC-REVIEW note after it: **U4 IS LANDED** — the ACTIVE decision row **`U4-CURSOR-PAGED-READS-LANDED`** (`docs/decisions.md`) records the landing, and the landed surfaces are the ones the DOC-REVIEW note names — `src/store/mod.rs`'s `change_cursor` (`:2027`), the floor-seam pair (`:2070`/`:2095`), `classify_cursor` (`:1071`); `src/wire/sse.rs`'s `ChangeEvent`/`decode_change_event`; `src/lib.rs`'s re-exports; the bin's three routes (`src/bin/gnosis_server.rs:753-755`); and the **17**-row `route_bijection()` (`src/server.rs:71-93`). Read this clause as: **U2, U3, U4 and U5 have landed; U6 alone is authorized-and-unauthorized-code** (U6's spec gate is still open and its code is NOT authorized) **and D-D1's code remains unauthorized**. Nothing else in the clause moves.***)*** ***(DOC-REVIEW gate, 2026-09-22 — the `U4 alone remains NOT authorized … owed and id-less` half of this clause is superseded in fact and is kept as the record: U4 was AUTHORIZED and its code is **LANDED-GREEN**, and its §4.6 cursor / §4.7 frames are **implemented** (`src/store/mod.rs`'s `change_cursor` at `:2027`, the seam pair at `:2070`/`:2095`, `classify_cursor` at `:1071`; `src/wire/sse.rs`'s `ChangeEvent`/`decode_change_event`; `src/lib.rs`'s re-exports; the bin's three routes at `src/bin/gnosis_server.rs:753-755`; the **17**-row `route_bijection()` at `src/server.rs:71-93`). The two rows therefore stay **owed only to the wire-visible extent the unit's register records** — the contracts themselves are unchanged and nothing in `docs/specs/gnosis.md` moved. U6's and D-D1's code remains unauthorized.)***

| pinned in | code lands in | what F2 pins |
| --- | --- | --- |
| §4.5 | **U2** | the `ragQuery` request payload (camelCase options) + the bare-`RagResult` response body + the shared envelope-strict/mode decode |
| §4.6 | **U4** | the one wire-visible change cursor (opaque string, step-1 within the retained window `(floor, head]`, **restart-stable within the pinned journal-retention window**, accessor distinct from `epoch`; **index label** — D-D1 CLOSURE ROUND 11, 2026-09-22: this row's older token *"process-lifetime monotonic"* is the pre-fold scope and is kept as this row's dated record) |
| §4.7 | **U4** | the `GET /changes` SSE event/field table, its staleness + reconnect/resync contract, and the cursor-first framing |
| §7.1 | **U2** | the structured transport request-decode error body (the NEW-2 JSON body + its code table) |
| §9.1 / §12 | **U3** (+ **U5** for the index) | the subsystem-flag **capability** semantics + the restated V-8 golden bodies (any additive signal lands on **`HealthReport`** — never on the frozen canonical `EngineSubsystems`). ***(U6 note, 2026-09-22 — ADDITIVE: §9.1's `vector` row and §12 gain short dated U6 notes; U6 adds **no** flag, no route, no §11 row and **no** golden vector, and it moves no value — its only contract effect here is that the `vector` predicate is the freshness predicate (`presence ∧ epoch-aligned`), so a stale/absent index reads `false` and refuses loudly (FS-14 class). `docs/specs/p2-gnosis-server.md` §9.5.6 is the authority.***)*** |
| §16 | — (documentation only) | the FS-3 vs FS-13/14/15 engine-side ruling (the engine already behaves this way; only U2's mode decode is code-bearing) |

**Superseded-by-U1 (F16) — two F2 scope guardrails, and exactly how far they fall.** F2's original
"NOT in scope" list below (written 2026-09-09, before P2 landed) contains two clauses that U1's own
surfaces now contradict. Both are **SUPERSEDED for the surfaces U1 pins, and for those only**; every
other bullet stands:

- **"A hosted HTTP or native-IPC server (deferred to the shell-integration unit)."** *Superseded for
  §7.1/REST semantics:* P2 landed the engine-side HTTP host (`src/bin/gnosis_server.rs`; the
  §11-map rendering is `src/server.rs:18-44`), and U1 pins the transport decode-error body (§7.1) and
  the `GET /changes` route (§4.7) **on that host**. F2 itself still builds **no** server: the code
  lands in **U2** (§7.1's body) and **U4** (§4.7's route).
- **"HTTP-status **rendering** (this contract documents the map as reference only; the shell renders
  it)."** *Superseded:* since P2 the **engine** renders the §11 map (§11's status line), and U1 adds
  the SSE status pins (§13; `docs/specs/p2-gnosis-server.md` §5.4/§10). F2 still ships no rendering
  code; §11's table remains the frozen authority both sides agree on.

---

## 3. Module map (`src/wire/`)

| file | concern | exported public API |
| --- | --- | --- |
| `src/wire/mod.rs` | declares + re-export the submodules | `pub mod error; pub mod codecs; pub mod decode; pub mod sse; pub mod status; pub mod envelope;` + flat re-exports (below) |
| `error.rs` | `StoreError` → stable code string + reverse lookup | `impl StoreError { pub fn wire_code(&self) -> &'static str }`; `pub fn from_wire(code: &str, message: Option<&str>) -> Option<StoreError>`; `pub fn code_table() -> &'static [WireCodeRow]` |
| `codecs.rs` | JSON codecs for `RagChunk`, `StoreError`, `RagResult` (envelope-returning) | `encode_chunk`, `decode_chunk`, `encode_error`, `decode_error`, `encode_result`, `decode_result`, `encode_event`(→ sse), `WireCodecError` |
| `decode.rs` | decode-then-validate | `DecodeError`, `ValidationFailure`, `decode_rag_result`, `validate_rag_result`, `decode_chunk_payload`, `outcome_of`. `outcome_of` maps a `DecodeError` → `RagChunk::Error(StoreError::EngineError | StoreError::TraceUnavailable)` |
| `sse.rs` | single-event SSE framing | `SseEventType`, `encode_event`, `decode_event` |
| `status.rs` | schemaVersion-aware health | `HealthReport`, `health(&EngineStatus) -> HealthReport` |
| `envelope.rs` | the versioned envelope | `Envelope`, `CURRENT_SCHEMA_VERSION`, `ID_FORMAT_OPAQUE_STRING_V1`, `current_schema_version()`, `Envelope::{to_json, from_json}` |

**Re-export surface to add in `src/lib.rs`** (the paths the TestWriter calls):

```rust
pub mod wire;
pub use self::wire::codecs;
pub use self::wire::decode;
pub use self::wire::envelope;
pub use self::wire::error;   // unconditional: crate-root `gnosis::error` (no collision exists)
pub use self::wire::sse;
pub use self::wire::status;
pub use self::wire::envelope::Envelope;
pub use self::wire::decode::{DecodeError, ValidationFailure};
pub use self::wire::status::HealthReport;
```

The TestWriter reaches the surface as `gnosis::wire::{codecs, decode,
envelope, error, sse, status}` and via the flat re-exports `gnosis::Envelope`,
`gnosis::DecodeError`, `gnosis::ValidationFailure`, `gnosis::HealthReport`,
`gnosis::error`.
`wire_code` is an inherent method on the existing `gnosis::StoreError` (no
trait/impl change to the store enum; the `impl` lives in `error.rs`).

---

## 4. Canonical wire shapes

### 4.1 The versioned envelope (`envelope.rs`)

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")] // wire keys are schemaVersion / idFormat (shell-friendly)
pub struct Envelope {
    pub schema_version: u32,
    pub id_format: String,
    pub payload: serde_json::Value,
}

pub const CURRENT_SCHEMA_VERSION: u32 = 1;
pub const ID_FORMAT_OPAQUE_STRING_V1: &str = "opaque-string-v1";
pub fn current_schema_version() -> u32 { CURRENT_SCHEMA_VERSION }

impl Envelope {
    pub fn to_json(&self) -> Result<String, WireCodecError>; // serde_json::to_string
    pub fn from_json(s: &str) -> Result<Envelope, DecodeError>; // parse + shape-check
    pub fn with_payload(payload: serde_json::Value) -> Envelope; // schema_version=1, id_format="opaque-string-v1"
}
```

The struct keeps **snake_case Rust fields** (`schema_version`, `id_format`) for the
TestWriter's field access, and the `#[serde(rename_all = "camelCase")]` attribute
makes `serde_json::to_string` emit the **camelCase wire keys** below; `Deserialize`
accepts exactly those same camelCase keys. `to_json`/`from_json` use the same
serde derive path, so the JSON example, the §10 struct, and the §12 golden vectors
all serialize identically (they cannot disagree — they are the same two functions).

Envelope JSON (canonical — equals `to_json(&Envelope{…})` exactly; no spaces after
`:`/`,` and field-order fixed by the struct):
```json
{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":<chunk | result | error json>}
```

**UUID-v4 deferral seam.** Ids (`DocumentId::0`, `NodeId::0`, `WikiId::0`) cross
the wire as **opaque strings** — the wire never parses or validates them as
UUIDs. Changing the id scheme (e.g. adopting RFC-4122 later) **never changes the
wire shape**; it only changes what opaque string the engine emits, plus
optionally a new `id_format` value. `"opaque-string-v1"` is the only implemented
`id_format`; a future `id_format` value is the **extensibility seam**, not code
in F2. RFC-4122 is **not** implemented.

### 4.2 Canonical chunk JSON (identical in `envelope.payload` and the SSE `data:` line)

`RagChunk` is **not** `Serialize`; the wire represents it as a single JSON object
with a discriminative `"type"`:

| Cargo variant | wire JSON | notes |
| --- | --- | --- |
| `RagChunk::Result(r)` | `{"type":"result","result":<RagResult body via serde>}` | `RagResult` is `Serialize`; `trace` is required (non-optional). |
| `RagChunk::Done` | `{"type":"done"}` | terminal, no payload. |
| `RagChunk::Error(e)` | `{"type":"error","code":"<wire_code>","message":"<Display text>"}` | `message` = `format!("{}", e)`; for `ValidationError(m)` this is the carried detail `m`. |

**Body shape note (serde-frozen).** The `<RagResult body via serde>` in the `Result`
row is **exactly** what `serde_json::to_string` emits for the real frozen
`RagResult`/`RagResultItem`/`RagTrace` types — the wire does **not** re-case, re-tag,
or hand-reroute it. That means: **snake_case** field keys (`document_id`, `node_id`,
`top_k`); **PascalCase** enum-unit values (`"Local"`, `"Zodiac"`, `"Flat"`,
`"Graph"`, `"Vector"`, `"Hybrid"`); `RagTrace` **externally-tagged** by variant name
(`{"Flat":{…}}`, `{"Graph":[…]}`, `{"Hybrid":{…}}`); id newtypes (`DocumentId`,
`NodeId`) serialized as their inner strings; optional fields without
`skip_serializing_if` (`parent`, `stale`, `blocked_by`) always present, `null` when
`None`. These body types are frozen (§4.1/§4.5) and immutable in F2; see §12 V-5 for
the pinned full body. Only the wire-defined types (**`Envelope`**, **`HealthReport`**,
the chunk/`code`/`message`/`type` wrapper) use camelCase at their top level.

### 4.3 Canonical error JSON (the non-chunk codec, `codecs::encode_error`)

`{"code":"<wire_code>","message":"<Display text>"}`. This is the shape used when
an error is encoded on its own (e.g. as a query's error outcome); the chunk
encoder adds the `"type":"error"` discriminator on top.

### 4.4 Canonical SSE frame (`sse.rs`)

Single event, LF line endings, terminal blank line:

```
event: <type>
data: <canonical chunk JSON, single line>
<blank line>
```

`<type>` ∈ `{result, done, error}` and **must equal** the `"type"` field of the
data JSON (a mismatch is a `DecodeError`). `data:` is the single-line JSON
(no multi-line SSE continuation in F2). No `id:`/`retry:` fields.

**Media type (F-2 — pinned by the U2 proofread pass, 2026-09-17; a header pin, no frame-byte change).**
**Every SSE response carries `Content-Type: text/event-stream` — exactly that media type, with no `charset`
parameter:** the `200` frame stream, a **pre-stream** `error`-frame response (the `p2` §5.4 mode 400 *and*
the §11-mapped pre-stream `StoreError` frames), and U4's `cursor`/`change` feed (`p2` §5.6). The JSON bodies'
media type (`application/json`, §7.1 / `p2` §5.5) never applies to an SSE response — a consumer that keys on
the media type must not have to special-case which branch produced the frame. **Landed state (recorded, not
absorbed):** the U2 pre-stream renderer emits `text/event-stream`
(`src/bin/gnosis_server.rs:108`), while the **pre-existing** post-stream `StoreError` branch returns the frame
bytes through axum's `String` responder ⇒ `text/plain; charset=utf-8` (`:264-281`) — filed as
`docs/defects.md` **P-5** (owner: the transport unit / the SSE branch; not a U2 regression).
***(MEMBER-4 DISCHARGE (`Landed state` record INSIDE the pin) — `SSE-RESPONSE-SURFACE`, 2026-09-27, the
landing pass; `docs/specs/sse-response-surface.md` §6.1 member 4, this cell's range `wire:404-408` as
printed at spec-gate time (re-located here by its own text).*** ***The `Landed state` sentence above is
KEPT VERBATIM as the dated record, per §6.1's never-delete rule, and is **SUPERSEDED IN FACT — the
divergence is CLOSED**: this file's F-2 rule (the clause's first sentence, **unmoved**) is now TRUE of the
landed tree in full. The `[[bin]]`-private helper `sse_frame_response` (`src/bin/gnosis_server.rs:114-124`,
the literal in its `CONTENT_TYPE` slot at `:120`) carries the pinned media type for the pre-stream
`error`-frame responses — the mode-400 renderer's `Validation` arm (`:138`) and the pre-stream
`StoreError` arm (`:503-507`) — and the `200` frame stream carries it through the pinned builder chain
(`:492-502`, the header at `:498`), so no SSE response of this route is rendered
`text/plain; charset=utf-8` any longer; `docs/defects.md` **P-5** is **FIXED**. The renderer's landed
coordinates are `:126-141` (the `src/bin/gnosis_server.rs:108` spelling above is the pre-U3 coordinate of
the header literal that the extraction moved into the helper), and the unframeable `Transport(_)` branch
(`:133`) stays `application/json` by this file's §7.1 carve-out. ***)***

**The `<type>` set is the RETRIEVAL family (F10; annotated by U1).** This closed set is the
`RagChunk` **retrieval** family — `SseEventType` has exactly three variants
(`src/wire/sse.rs`; `src/wire/decode.rs:10-32`) and §8's `decode_event` rejects anything else. It is
**not** a global wire-wide event vocabulary: §4.7's change family (`cursor`/`change`) is **framed
identically** by the same single-event rules but is a **different family** — decoded by U4's own
`decode_change_event`, **never** by `decode_event`, which MUST reject a `cursor`/`change` frame as
`DecodeError::UnknownType` (V-19). A TestWriter must therefore not read this line as "no other
`event:` label can exist on the wire".

### 4.5 The `ragQuery` wire — request envelope, payload, response body (U1-pinned; **code LANDED in U2 — 2026-09-17**)

**Authority.** gate-1 ruling 3 (`docs/specs/gnosis-gr-inbound-review.md`); the server-side route
semantics live in `docs/specs/p2-gnosis-server.md` §5.3/§5.4, and **this** sub-section pins the wire
shapes. **No code landed in U1** — **the U2 code has since landed (2026-09-17: `src/wire/query.rs` +
`src/bin/gnosis_server.rs`), so the "code lands in U2" markers of this sub-section's heading and its
`p2` counterparts now read LANDED; the pinned shapes are unchanged.**

**Request (canonical).** The request is the §4.1 envelope; the payload is the camelCase `ragQuery`
options object:

```json
{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"query":"…","mode":"hybrid","topK":10,"wikiId":"w1"}}
```

- **Envelope-strict.** `schemaVersion` + `idFormat` are validated exactly as the CRUD decode path does
  (`decode_crud_request`, `src/wire/crud.rs:305-310` — `schemaVersion` first, then `idFormat`); a bare
  (non-envelope) body is **rejected**. The envelope check MUST be **shared** with the CRUD path (one
  helper; U2-time), and the **mode rule MUST be shared between the POST path and the SSE path** (below)
  — U2 MUST NOT duplicate either in handler code.
- **Payload keys** (the §4.6.1 options object, `docs/specs/gnosis.md:872`): **14 keys** — `query`
  (string; the only semantically required key), `mode`, `topK`, `wikiId`, `filters`, `maxHops`,
  `expand`, `maxParentContext`, `multiQuery`, `compression`, `hyde`, `binaryFirstPass`,
  `binaryCandidatePool`, `subTaskDag` — types, defaults and fail-states are tabulated once in
  `docs/specs/p2-gnosis-server.md` §5.3 and are **not duplicated** here. `requester` is **not** part
  of the contract (it decodes as an unknown key: §4.6.1 has no such parameter, and the engine takes no
  `caller`).
- **Unknown/extra payload keys are TOLERATED** (ignored; there is no `deny_unknown_fields` anywhere in
  `src/wire/` — the CRUD decoder's precedent, `src/wire/crud.rs:311-326`). This is **load-bearing**:
  the existing e2e POSTs carry an extra `args` key (`tests/gnosis_server_e2e.rs:188-198`).
- **Absent `mode` ⇒ `Flat`** (the mode rule), **read at the two layers of
  `docs/specs/p2-gnosis-server.md` §5.3's "THE TWO-LAYER READING OF THE `absent ⇒` COLUMN" bullet**
  (2026-09-16 annotation, no rule change): the **decoder's** output for an absent or wrongly-typed
  `mode` is `RagQueryOptions.mode == None` — **`Some(Flat)` is never a decoder output**, and only a
  **well-formed vocabulary string** yields `Some(token)` — while `Flat` is the **engine's query-time**
  reading (`mode.unwrap_or(QueryMode::Flat)`, `src/store/mod.rs:4060`, `:4168`). Same for the
  `expand`/`compression`/`topK`-style defaults of the next bullet.
- **A present-but-wrongly-typed optional value decodes as ABSENT** — i.e. the option's own `Option`
  field is **`None`**, read at the **decoder** layer of that same bullet — ⇒ that option's documented
  default **at query time** (never a decode failure, never a 400; the same policy the SSE path already
  applies to an unparseable `topK`: pre-U2 the SSE handler parsed it tolerantly
  (`src/bin/gnosis_server.rs:194`), and U2 moved the parse into the shared decoder
  (`sse_params.top_k.and_then(|s| s.parse::<u64>().ok())`, `src/wire/query.rs:157`)). **`query` is an exception** (⇒ `""` ⇒ 400); a **non-string
  `mode` is not** (it decodes as absent ⇒ `Flat`, §4.5's table). **`filters` is the other exception** —
  its **type/shape IS checked** (a non-object `filters`, a wrongly-typed member, or an unrecognized
  token ⇒ **400 `validation_error`**, since FS-3 names "malformed `filters`"; `null` and `{}` are
  valid). The full corpus is in `docs/specs/p2-gnosis-server.md` §5.3 (F5). **Object-valued options are read at
  the same FIELD level (pin clarification, 2026-09-16 — the blind-greens gate's U2-13 finding; no rule change,
  the wire outcome is identical):** the rule above is quantified over the **option key**, so a value that is a
  **non-object**, **or an object whose documented member is present with the wrong type**
  (`{"multiQuery":{"enabled":"yes"}}`, `{"multiQuery":{"enabled":true,"n":"3"}}`,
  `{"subTaskDag":{"enabled":"yes"}}`), leaves the option's own `Option` field **`None`** — the decoder MUST NOT
  answer with a present object whose member was defaulted inside it. The member-level defaults
  (`enabled` omitted ⇒ `false`; `n` omitted ⇒ `3`) apply **only inside a well-formed object**, so
  `{"multiQuery":{}}` ⇒ `Some(MultiQueryOptions{ enabled:false, n:3 })` and
  `{"multiQuery":{"enabled":true}}` ⇒ `Some({enabled:true, n:3})`. **The member-type check is TOTAL over the
  members each option declares (ruling 2, 2026-09-16 — annotation only, no rule change):** `enabled` is a
  **bool** and `n` a **u64** for `multiQuery`, `enabled` a **bool** for `subTaskDag`, so a present member of
  any other type — `n` included — is a wrongly-typed documented member and makes the **whole option** `None`
  (the clause is implemented in `src/wire/query.rs:178-202` — every declared member is type-checked before the
  option is built, and the pinned `p2` clause is **not** narrowed to `enabled`). **The numeric inputs' TYPE-vs-RANGE boundary is pinned the same way (ruling 1, 2026-09-16):** a
  **present value that is not a `u64`** (`topK:-1`, `topK:10.5`, `maxHops:-2`, `binaryCandidatePool:7.5`) ⇒
  absent ⇒ the documented default and **never** a 400 (`serde_json`'s `as_u64` cannot represent it), while a
  **present `u64` out of its pinned range** (`topK:0`/`51`, `maxHops:0`/`6`, `binaryCandidatePool:0` with
  `binaryFirstPass:true`, `multiQuery:{enabled:true,n:0}`) is the engine's FS-3 **400 `validation_error`** —
  the full statement is `p2` §5.3's type-vs-range bullet, and no cell here claims a 400 for `-1`/`10.5`.
  The canonical cells are `p2` §5.3's two
  object rows plus its two-layer bullet's object-valued-option clause (the one place this reading is pinned).
- **Enum value casing (F1 — the `filters` half is CORRECTED).** `mode` values are the four lowercase
  §4.6.1 tokens (`flat|graph|vector|hybrid`), matched **case-insensitively**; `expand`
  (`none|parent`) and `compression` (`none|filter|extract|graph`) follow the same policy. **The three
  enum-valued `filters` members do NOT keep the store's serde casing** — they are the **canonical
  §4.5.2 request shape** (`docs/specs/gnosis.md:692-694`): `nodeKind` ∈
  `'content'|'fact'|'reference'`, `edgeType` ∈ `'link'|'embed'|'crosslink'`,
  `state` ∈ `'FRESH'|'RESOLVED'|'STALE'|'BROKEN'`, and `target` is the object
  `{documentId, nodeId}`. **Superseded-by-this-remand:** the pre-remand pin ("PascalCase unit values …
  `filters.target` is the serde tuple shape `[documentId, nodeId]`") was the **serde-frozen store
  casing**; the **store casing (`node_kind`, the tuple `target`, PascalCase) is the RESPONSE/AUDIT
  shape only** (§4.2's body-shape note governs the `RagResult`/`QueryAuditEntry` **response** body, not
  caller-supplied request payloads — `src/store/mod.rs:471-477`). Because FS-3 makes an unrecognized
  option value a 400, the pre-remand pin would have **rejected the canonically-shaped caller** — a
  consumer-visible narrowing of a pinned canonical shape in a unit that explicitly does not amend
  `gnosis.md`.
  - **The U2 decoder MAPS the canonical tokens to the frozen store types**; it MUST **NOT** call
    `serde_json::from_value::<QueryAuditFilters>` on the raw payload value: that type has **no**
    `#[serde(rename_all = "camelCase")]` (`src/store/mod.rs:471-477`), so camelCase keys cannot bind,
    and it has **no `deny_unknown_fields`**, so a literal pass-through silently yields an **all-`None`
    filter** — the **GR-2 defect class** (a caller-visible option that is inert).
  - **An `edgeType` outside the three validator-accepted kinds is 400 `validation_error`**
    (`validate_rag_options`: "filters.edgeType must be link, embed, or crosslink",
    `src/store/mod.rs:4311-4321`) — so the pinned `edgeType` token set and the validator-accepted set
    **coincide**, and the store's 9 `EdgeKind` variants (`:112-132`) never widen the wire tokens.
    `nodeKind`'s wire set is likewise exactly the three §4.5.2 tokens (`'community'` is not a member of
    the pinned shape ⇒ malformed ⇒ 400). The full mapping table is
    `docs/specs/p2-gnosis-server.md` §5.3.
- **Where the enum-token check lives (F2 — corrected).** The `mode`/`expand`/`compression` **token**
  check is performed by the **U2 wire resolver** (`p2` §5.4) and **only** there: `RagQueryOptions.mode`
  / `.expand` / `.compression` are **typed enums** (`Option<QueryMode>`/`Option<ExpandMode>`/
  `Option<CompressionMode>`, `src/store/mod.rs:646`, `:650`, `:656`), so an **unrecognized token is
  unrepresentable** in the parameter, and `validate_rag_options` (`:4293-4338`) contains **no**
  mode/expand/compression arm to add to. The resolver runs **before** `validate_rag_options`, which is
  what makes precedence step (2) precede step (3) in `p2` §5.3. **The `expand` 400 is a NEW state
  created by this amendment**: canonical FS-3's closed catalogue enumerates invalid `mode` and invalid
  `compression` but **not** `expand` (`docs/specs/gnosis.md:1027`), and §4.6.1's throw column omits it
  (`:872`) — the `docs/HANDOFF.md` reconcile ask requests that the canonical contract add it (or that
  the engine drop the pin). The case-insensitivity generalization is a **benign superset** and is not
  part of that ask.

**The single mode rule (wire encoding).** Stated once in `docs/specs/p2-gnosis-server.md` §5.4; its
wire encoding:

| input | wire form | resolves to |
| --- | --- | --- |
| absent | POST: no `mode` key; SSE: no `mode` query param | `QueryMode::Flat` (the engine default — `options.mode.unwrap_or(QueryMode::Flat)`, `src/store/mod.rs:4060`, `:4168`) |
| present but **not a JSON string** (`5`, `null`, `{}`) | POST payload value of the wrong type; SSE params are always strings | decodes as **absent** ⇒ `Flat` (the wrongly-typed rule in §4.5; the token rule is not invoked). **N2:** for the two POST-only tokens the same reading holds (`expand:5` ⇒ absent ⇒ `'none'`; `compression:null` ⇒ absent ⇒ `'none'`) — **only a JSON string reaches a token check** |
| `"flat"`/`"graph"`/`"vector"`/`"hybrid"`, any ASCII casing | POST: payload string; SSE: query param | `Flat`/`Graph`/`Vector`/`Hybrid` |
| any other **string** (incl. `""`, whitespace, `"bm25"`) | `mode`: either path (POST payload / SSE param); the `expand`/`compression` tokens: **POST payload only** | `StoreError::ValidationError` ⇒ **400 + wire code `validation_error`** on POST, and for **`mode`** on `/rag/stream` **HTTP 400** with the single **`error` SSE frame** `{"type":"error","code":"validation_error","message":"<detail>"}` then the stream closed (F4 — the status *and* the frame are pinned; `p2` §5.4) — **never** a silent default, **never** a decode-level 422, and **never** an `error` frame under a 200. **N1:** `expand`/`compression` have **no SSE param**, so there is no SSE outcome for them |

The same **casing/token rule** governs the `expand` (`none|parent`) and `compression`
(`none|filter|extract|graph`) tokens, each resolved by one U2 resolver family under the identical
casing policy (**an unrecognized string ⇒ `StoreError::ValidationError` ⇒ 400 `validation_error`**).
Those two are **POST-payload keys**: the SSE query surface reads **only** `query`/`topK`/`mode` today
(`src/bin/gnosis_server.rs:245-263`, landed post-U2 — the handler fills the three-param `SseParams` carrier;
pre-U2 it built the options inline at `:190-203`) and **U2 adds no new SSE params**. **N1 — the outcome is split, and
the SSE half of the pre-remand claim is deleted:** `mode` is the **only** token with a POST **and** an
SSE outcome (the 400 + single `error` frame of the table above applies to `?mode=`); for
`expand`/`compression` the SSE surface has **no such param**, so `?expand=parent`/`?compression=graph`
are **ignored and yield that option's default — NEVER a 400 and never an `error` frame** (the resolver is
never invoked there). The **rule** is single-sourced; the resolver is called by every path that **reads**
the token — and only `mode` is read by both.

**The pre-U4 SSE surface reads exactly `query`, `topK`, `mode` (N1 — named, not an unowned gap).** The
canonical `ragStream` signature also lists `wikiId?`, `filters?`, `maxHops?`, `maxParentContext?`,
`multiQuery?`, `compression?` and `hyde?` (`docs/specs/gnosis.md:873`); **none of those seven is part of
the pre-U4 SSE surface** — an SSE query param outside the three is an unknown param, **ignored, with the
option left at its default** (never a 400), the same tolerance an unknown payload key gets above.
**Their wire treatment is U4's to pin** (in U4's own spec, per `p2` §5.2's route-growth rule), **not** a
`docs/HANDOFF.md` ask: no canonical sentence is contradicted by the narrower SSE surface, so no upstream
row is owed.

The SSE path's pre-U1 case-sensitive match with a silent `None` fall-through
(`src/bin/gnosis_server.rs:195-201`) and the POST path's pre-U1 total disregard of the field
(`:162-168`) are both **superseded** by this rule.

**Response body (canonical).** The response envelope's `payload` is the **bare serde `RagResult`
body** (§4.2 / §12 V-5) — **not** the SSE `result` discriminator wrapper:

```json
{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"query":"…","results":[…],"engine":"gnosis","citations":[…],"trace":{…},"blocked_by":null}}
```

`{"type":"result","result":{…}}` (the §4.2 chunk shape) is **SSE-only**; using it as a POST response
body would produce a body the result validator rejects.

**Encoder/validator rule (pinned).** The encoder MUST never emit a body the result validator rejects:
a `RagResult` failing `validate_rag_result` (§7) is an **engine error at the encoder**
(`StoreError::EngineError` → 502, FS-9), never a silently un-decodable 200. **Reachability:** with the
current engine, every `rag_query` result passes validation (engine `"gnosis"`, trace always present —
`src/store/mod.rs:4413-4419` — the flat trace construction; the pre-U3 citations `:4124`, `:4138-4145` are stale), so this is a **U2-time totality requirement** tested at the
pure level (extending `P-TP-1`), **not** a currently-reachable HTTP fail-state.

### 4.6 The change cursor (U1-pinned; code lands in U4)

**Authority.** gate-1 **ruling 1** + Appendix A; decision **`GNOSIS-CHANGE-CURSOR`** (ACTIVE). There
is **exactly one** wire-visible change cursor. **No code lands in U1** — the accessor is U4's.

***(U4 AUTHORITY NOTE, 2026-09-22 — ADDITIVE cross-reference; the value claims of this sub-section are
UNCHANGED and IN FORCE, and the superseded wording below is kept verbatim as the dated record.*** This
sub-section's readings of U4's *status* are **superseded as to the dependency conjunct only**, by the gate
record **`docs/specs/gnosis-async-authority-review.md`** (stage 4, **PROCEED-WITH-AMENDMENTS**, 2026-09-22)
and its ACTIVE decision row **`GNOSIS-ASYNC-CONSUMPTION-AUTHORITY`**: **U4 is authorizable on that review —
its precondition is its own spec gate, NOT the consumer-side `SHELL-2` unit** (an engine unit may not wait on
a consumer repo; `:1942`, `:1968` below). **Every value, step, scope, refusal and case clause of §4.6 stands
exactly as written** — the *"still **HELD**"* / *"code lands in U4 / HELD"* / *"until it lands this clause is
contract only"* spellings are the **pre-ruling record**, and U4's unit contract is now
**`docs/specs/u4-cursor-paged-reads.md`** (PC-4), which cites this sub-section **clause-name-first** rather
than restating it. **The encoding split is unchanged and remains the live reading: the OUTCOME is
`docs/specs/durable-store-spec.md` §2.15 clause 3's (and this sub-section's three cases), and U4 owns the
WIRE ENCODING ONLY.** The register row this file's §13 names as owed is **authored at
`docs/specs/u4-cursor-paged-reads.md` §5**.***

**Definition.**

- **Type:** a JSON **string** (Rust `String`). Never a number, never an object.
- **Value:** the **decimal rendering of the committed journal `seq`** (`u64`): `"0"` when no entry has
  committed (a fresh store), `"1"` after the first committed entry, and **+1 per committed journal
  entry** thereafter. The seq is produced by the single writer inside its mutation critical section
  (`append_journal`, `src/store/mod.rs:1828-1839`; the pre-U3 citation was `:1820-1831`; `JournalEntry.seq`, `:944-953`).
- **Monotonicity:** **process-lifetime monotonic** *(D-D1 CLOSURE ROUND 11, 2026-09-22 — this clause is SUPERSEDED in place and kept verbatim as the dated record; the in-force reading is RESTART-STABLE WITHIN THE PINNED JOURNAL-RETENTION WINDOW, stated by the decision fold below, so **no live cell of this file states a process-lifetime cursor scope**.)*. It **may repeat across restarts** (the store is
  in-memory; GR-7 is parked and `ENGINE-DURABLE-CORPUS-DIRECTION` is DIRECTION ONLY / NOT ACTIVE) ***(REMAND ROUND 13, 2026-09-22 — the sentence above is FOLDED INTO THIS MARKER'S DATED RECORD and no longer stands as live text: round 11's marker sat INSIDE the bolded fragment *"process-lifetime monotonic"*, leaving *"It **may repeat across restarts** (the store is in-memory; GR-7 is parked and `ENGINE-DURABLE-CORPUS-DIRECTION` is DIRECTION ONLY / NOT ACTIVE)"* reading as a live claim, and it is **STALE IN FACT** — the cursor is now **RESTART-STABLE WITHIN THE PINNED JOURNAL-RETENTION WINDOW** (below), a consumer **MAY** persist it and compare it across a restart inside that window, and outside it `cursor <= floor` is REFUSED by the pinned explicit resync-required outcome with the sole carve-out `"0"`-when-`floor == 0` ANSWERED. **The in-force restart-stability clause is the decision fold below; the superseded sentence is kept verbatim here as this marker's dated record.**)***.
  ***(DECISION FOLD 2026-09-22 — the Q5 answer, `ENGINE-CURSOR-RESTART-STABLE`; this clause's persistence reading is
  SUPERSEDED and the text above stands as the dated record.)*** **The cursor is now RESTART-STABLE within a pinned
  journal-RETENTION WINDOW.** A **persisted** `seq` is meaningful across a restart **because the durable store retains
  the journal (the checkpoint + write-ahead-log family) up to a bounded retention floor**, so: **(a)** the cursor
  advances by exactly `1` per committed journal entry **within the retained range**, and re-opening the same store path
  yields **the same cursor value** (never a reset to `"0"`); **(b)** a consumer **MAY** persist a cursor and compare it
  against the next process's cursor **when the cursor is inside the window** — the honest comparison is **equality**
  (caught up) or **`≥` my last cursor ⇒ there may be changes to fetch**, i.e. **RESYNC**, **never** `"== +1 exactly"`;
  **(c)** a cursor **OUTSIDE the window** splits into the two in-force cases (D-D1 CLOSURE ROUND 11, 2026-09-22 — the parent bullet is kept verbatim below as this bullet's dated record). **(ii)** A cursor **NOT GREATER THAN the store's retention floor** — the boundary value **INCLUDED** (`cursor <= floor`; the retained window is `(floor, head]`, `durable-store-spec.md` §2.15 clause 1a pin 2) — **MUST BE REFUSED, never silently wrong**: the pinned explicit **resync-required** outcome of `durable-store-spec.md` §2.15 clause 3, with exactly ONE carve-out, **`"0"` when `floor == 0` ANSWERED** (the fresh, never-synced store). **(iii)** An **UNINTERPRETABLE or FOREIGN** token (non-decimal, empty, absurdly large, a rendering from another engine version, a value from a **different store path**) is **NOT** this refusal — it is this section's own **case (iii)** below, **tolerated but DEFINED**, and ***that*** case **yields the first page** (a foreign token has no floor to compare against and no defined wrongness to report; the refusal is reserved for a cursor the store can place). ***(D-D1 CLOSURE ROUND 11, 2026-09-22 — the parent bullet this case (c) used to be is kept **verbatim** as its dated record: "**(c)** a cursor **OUTSIDE the window** — **not greater than the store's retention floor** (below it, or at its boundary value: the retained window is `(floor, head]`, `durable-store-spec.md` §2.15 clause 1a pin 2), uninterpretable (non-decimal, empty, absurdly large), or from a **different store path** — **MUST BE REFUSED, never silently wrong** (the pre-round-2 spelling read *"MUST BE REFUSED/DEGRADED"*, and its "DEGRADED" half is **SUPERSEDED IN PLACE, with its date, by D-D1 REMAND ROUND 2 SHOULD-FIX 8, 2026-09-22**: rendering (ii) — a defined degraded outcome — is REFUSED as a choice by `durable-store-spec.md` §2.15 clause 3, so the only in-force rendering is (i)): it is never rendered as `"0"` (which would falsely mean *"you are fully caught up"*) and never answered with a delta that looks valid. **What that live reading got wrong, both defects named:** (1) the parenthetical *"below it"* stated the **superseded strict-less-than boundary** and *"not greater than"* contradicted it inside the same phrase — §2.15 clause 3, §4.7 and §13 all read **`cursor <= floor`** (a cursor **AT** the floor refused, the floor being the highest **discarded** `seq`), and the in-force text above now states that predicate; and (2) it folded the **uninterpretable/foreign** class into the **refusal**, contradicting this section's own case (iii) just below, §13's resume-token row and `durable-store-spec.md`'s **`F-11`** (which states that class is **NOT** in that refusal) — case (iii) above is the split. **The record asserts no live claim.**)*** [CLEAN-TAIL] valid". **What that live reading got wrong, both defects named:** (1) the parenthetical *"below it"* stated the **superseded strict-less-than boundary** and *"not greater than"* contradicted it inside the same phrase — §2.15 clause 3, §4.7 and §13 all read **`cursor <= floor`** (a cursor **AT** the floor refused, the floor being the highest **discarded** `seq`), and the in-force text above now states that predicate; and (2) it folded the **uninterpretable/foreign** class into the **refusal**, contradicting this section's own case (iii) just below (*"tolerated but DEFINED … yields the first page"*), §13's resume-token row and `durable-store-spec.md`'s **`F-11`** (which states that class is **NOT** in that refusal) — case (iii) above is the split. **The record asserts no live claim.**)*** **[DATED-TAIL]**
  ***(D-D1 CLOSURE ROUND 11, 2026-09-22 — the six lines that followed this bullet's dated record were the SAME parent bullet's pre-fold tail, re-emitted by this pass's edit sequence while the fold landed; that tail is carried ONCE, verbatim, inside the dated record above and again in the ORPHAN-FRAGMENT RECORD below, so nothing was deleted. The blank lines this note originally described **were removed by the supervisor in the same round** (D-D1 CLOSURE ROUND 12, 2026-09-22: five whitespace-only remnant lines, deleted as pure structure — no text of any cell, record or clause was carried on them, and the bullet's continuation paragraph still resumes with "resync-required** outcome…" after the record); the deleted-line note is kept here as the dated record of what this pass originally left in place; the bullet's own continuation paragraph resumes with "resync-required** outcome…" after the record.)***
     ***(ORPHAN-FRAGMENT RECORD, D-D1 CLOSURE ROUND 11, 2026-09-22 — a duplicate continuation of the same parent bullet's quoted record, left by this pass's edit sequence; it asserts no live claim and is retained, not deleted, per this file's never-delete rule: "…uninterpretable (non-decimal, empty, absurdly large), or from a **different store path** — **MUST BE REFUSED, never silently wrong** (the pre-round-2 spelling read *"MUST BE REFUSED/DEGRADED"*, and its "DEGRADED" half is **SUPERSEDED IN PLACE, with its date, by D-D1 REMAND ROUND 2 SHOULD-FIX 8, 2026-09-22**: rendering (ii) — a defined degraded outcome — is REFUSED as a choice by `durable-store-spec.md` §2.15 clause 3, so the only in-force rendering is (i)): it is never rendered as `"0"` (which would falsely mean *"you are fully caught up"*) and never answered with a delta that looks valid". — the SAME wording is already carried verbatim by the dated record above, and this fragment is that record's tail, not a second claim.)*** [FRAG-TAIL]
  ***(REMAND ROUND 13, 2026-09-22 — this paragraph (six lines, resuming mid-clause) is the CONTINUATION OF THE DATED RECORD at `:620`, and the ORPHAN-FRAGMENT RECORD `[FRAG-TAIL]` at `:622` is that same record's duplicated tail: a prior edit sequence re-emitted the record's tail, so the byte run reads discontinuously. **It is READABILITY-ONLY residue: the fragment and this continuation assert no live claim of their own, the record they belong to is carried once above, and no claim changes.** The residue is kept, not deleted, per this file's never-delete rule (the supervisor removed the five whitespace-only remnant lines in closure round 12; no text was carried on them).)*** resync-required** outcome (the pre-round-2 spelling *"the refusal's exact rendering is pinned by U4's spec"* is
  **SUPERSEDED IN PLACE, with its date, by D-D1 REMAND ROUND 2 SHOULD-FIX 8, 2026-09-22: the rendered choice is no longer
  U4's to make)**: it is the outcome `durable-store-spec.md` §2.15 clause 3's (i) pins, and a "defined degraded outcome"
  is REFUSED as a choice there; **its exact WIRE ENCODING is U4's** (the name/shape/status of the resync-required
  outcome on `GET /changes` and on the paged reads, its placement relative to the cursor-first frame, and the
  `decode_change_event` round-trip). *(The remedy's own split, quoted: "the refusal's **outcome** is pinned by
  `durable-store-spec.md` §2.15 clause 3; its exact **wire encoding** is U4's". A reader who read the superseded clause
  as "true of the encoding" was reading words the clause did not carry — the clause said the whole rendering was U4's,
  which is now half-true: the bytes only.)*
  (U4 owns the accessor, `GET /changes` and the paged
  reads — still **HELD**); until it lands this clause is **contract only**. **(d) Post-recovery REPEAT rule (pinned):** a
  recovery that rewinds to a checkpoint **re-presents already-served `seq` values**, so a repeated cursor is a
  **REPEAT, never a gap**; the `+1` step is a property **within** a retained range, not a cross-recovery guarantee.
  **The retention bound is BOUNDED and windowed, not absolute:** the floor advances only up to the newest committed
  checkpoint's scope, so a trim **never loses authoritative state** — it loses only *"which committed entry carried this
  change"*. **Same-unit co-amendment (landed with this note):** `docs/specs/durable-store-spec.md`'s cursor + retention
  clauses and the ACTIVE decision `ENGINE-CURSOR-RESTART-STABLE`; the `GNOSIS-CHANGE-CURSOR` row's own persistence
  clause is **superseded** by that decision (the supervisor's tracker half). **What does NOT change:** the value's
  encoding, the `+1` step, the scope below, the refusal of a request-side as-of-N cursor, and the distinction from
  `epoch()` — **all unchanged**.***
- **Its own accessor, distinct from `epoch` (U4-time).** U4 MUST add a cursor accessor whose
  documentation states the wire semantics above, **distinct** from `epoch()`
  (`src/store/mod.rs:1814-1818`; the pre-U3 citation was `:1808-1810`; documented as the journal/derived-index counter) and `journal_len()`
  (`:1820-1823`; the pre-U3 citation was `:1813-1815`). **Value-equality caveat (pinned so it is not read as a contradiction):** today
  `epoch()` **is** the journal seq (one `AtomicU64`; "`seq` … equals the epoch at commit", `:945`,
  `:1821-1823`), so the new accessor returns the same **value** at the same instant. The distinction
  the ruling requires is **naming, documentation and scope** — a wire cursor for invalidation vs an
  internal rebuild counter — **not** a second counter. A consumer therefore gains **no** additional
  coherence from the cursor over `epoch`, which is exactly why the scope below is restricted. ***(U6 note, 2026-09-22 — ADDITIVE, one line; it changes no cursor semantic.)*** **One further reader of this same
  counter exists and is named here so `epoch()` is not read as the cursor's private property:** U6's freshness
  predicate reads `store.epoch()` as the **staleness discriminator** for the persisted index
  (`snapshot.epoch == store.epoch()`, `docs/specs/p2-gnosis-server.md` §9.5.6; §9.1's U6 note in this file) — so a
  committed entry (the very event that steps this counter and advances the cursor) is also what can make a
  composed snapshot **stale**; index **presence** alone never sufficed after U6.***
- **Opaque, in this precise sense:** a consumer MUST NOT derive store semantics from it — it is **not**
  a revision, **not** point-in-time, **not a coherence/validation token**, **not** a timestamp. **F14
  (reworded):** the pre-remand phrase "**not** a count" was contradicted by the pinned value — the
  cursor **is** the committed `seq` and equals `epoch()`/`journal_len()` numerically today
  (`tests/props_consistency.rs:1293` asserts `store.epoch() == store.journal_len() as u64`), so it
  **may be read as an opaque monotone sequence** (and counting entries with it is arithmetically
  possible); what the contract withholds is any **store coherence** from that reading — counting with
  it confers **no** store coherence, no read barrier and no validation power. Its **only** sanctioned
  consumer operations are (a) **equality** comparison for de-dup and (b) **gap detection** (is this
  cursor the previous one + 1?) **within one process** *(D-D1 CLOSURE ROUND 11, 2026-09-22 — the `"within one process"` qualifier in this sentence is the superseded process-lifetime scope and is folded in place to **within the retention window**; the clause below states the in-force reading, and this sentence's wording is kept as its dated record.)*. A consumer MUST NOT persist it across a restart and
  compare it against the next process's cursor, and MUST NOT assume the rendering (decimal, width,
  prefix) is stable across engine versions — only the **semantics** (step-1, **restart-stability within the retained window `(floor, head]`**; the pre-fold spelling of this list read *"step-1, process-lifetime monotonic"* and is kept as its dated record, D-D1 CLOSURE ROUND 11, 2026-09-22) are contractual.
  ***(DECISION FOLD 2026-09-22 (the Q5 answer) — the two clauses above are SUPERSEDED as to persistence and kept as the
  dated record.)*** **What a consumer may now do (pinned):** the sanctioned operations are still **(a) equality** and
  **(b) gap detection**, and the `"within one process"` qualifier is **widened to `"within the retention window"`** — a
  consumer **MAY** persist the cursor and compare it across a restart **when it is inside the window** (equality ⇒
  caught up; `≥` ⇒ resync). **What is still forbidden (unchanged in force):** deriving **store semantics** from it (it
  is **not** a revision, **not** point-in-time, **not** a coherence/validation token, **not** a timestamp); assuming the
  **rendering** is stable across engine versions (only the semantics are contractual — and the semantics now include
  **restart-stability within the window**); and treating a cursor **not greater than** the floor (`cursor <= floor`) as a
  valid comparison — a cursor **AT** the floor exactly as much as one below it, because the floor is the highest
  **discarded** `seq` and the retained window is `(floor, head]` — that case
  is **REFUSED — the pinned explicit resync-required outcome, never silently wrong** (see the monotonicity clause above — which states the same governing predicate: `cursor <= floor` ⇒ refused/resync-required, with the ONE carve-out that `"0"` when `floor == 0` is ANSWERED; **REMAND ROUND 5 MUST-FIX 1, 2026-09-22 — this bullet's live `below-the-floor` spelling of the superseded strict-less-than predicate is reconciled in place to the governing `cursor <= floor` predicate, and the hyphenated spelling is folded into the pre-round-3 dated-record parenthetical below, where it joins the *"refused/degraded"* spelling both readings of which D-D1 §2.15 clause 3 supersedes**), **never** silently mapped to `"0"`.
- **Documented scope (pinned):** **cache invalidation, resync and de-dup ONLY.** Explicitly **not**
  point-in-time, and **not** valid for **cache validation**, **optimistic concurrency**, or **state
  reconstruction**. **Per-document `revision` remains the concurrency token** (§4.1.4/FS-4,
  `docs/specs/gnosis.md`).
- **Refused alternatives:** `GET /snapshot?revision=…` and a `stale_revision` error are **REFUSED, not
  parked** (`docs/specs/p2-gnosis-server.md` §2/§5.6): no global store lock under
  `SHARDED-RWLOCK-STORE` ⇒ no point-in-time read; the only store-wide counter is `epoch`, which also
  advances on propagation / state-annotation journal appends (`src/store/mod.rs:2284`, `:2356`,
  `:3358`); a `stale_revision` variant's generating step cannot run
  (`RESERVED-ERRVARIANTS-DISCIPLINE`); and §11's map may not grow (§5). As-of-N reconstruction is a
  **journal-retention** concern — boundary **C4**
  (`docs/research/astrographer-engine-shell-boundary.md:86`) — inside the future durability design
  unit, **not** a query surface.
- **Where it appears on the wire (exhaustive).** (1) the `GET /changes` **cursor-first** frame
  (`{"type":"cursor","cursor":"…"}`, §4.7); (2) the `cursor` field of **every** change frame (§4.7);
  (3) **any** read payload that carries a cursor (U4's paginated reads) — and when one does, it MUST
  use this field name and this encoding. There is **no second cursor type** on the wire.
- **Refused vs permitted request-side cursor semantics (F9 — scoped).** What is **refused** is a
  request-side **as-of-N / point-in-time** cursor: no caller may ask for "the state as of cursor N",
  and no route may implement a revisioned projection (§4.6's refusal + `p2` §5.6). What is **permitted
  and owed** is a request-side **resume token** on U4's paginated read routes: a `cursor` **field** in a
  read request is a page/resume position, and it MUST be documented as a **resume token** (never as a
  snapshot selector). ***(U4 ENCODING NOTE, 2026-09-22 — ADDITIVE; the clause's OUTCOME set is unchanged and
  this note changes no case.*** The resume token's **encoding** — the accessor, the cursor-first frame, the
  page/resume position (`"<watermark>:<page>"`) and the **exact wire rendering** of the (ii)/(iii) outcomes
  including the transport code **`resync_required`** (a **transport-level** code: not a `StoreError`, not a
  §11 row) — is **pinned in U4's unit contract, `docs/specs/u4-cursor-paged-reads.md` §3.5/§3.9**, landed
  with this pass; **the choice of outcome stays HERE and in `durable-store-spec.md` §2.15 clause 3.**)* A resume token that is **not comparable to the current process** (stale, foreign,
  or larger than the current cursor — e.g. after a restart, since cursors may repeat) MUST be
  **tolerated but DEFINED — not merely "ignored"**: the pinned outcome is **NOT** a special case for a merely stale cursor, but `engine-wire-contract.md` §4.6's **three in-force cases** — **(i)** inside the pinned journal-retention window (a persisted cursor from a previous process included) ⇒ comparable (equality ⇒ caught up; `≥` ⇒ resync); **(ii)** `cursor <= floor` ⇒ the pinned explicit **resync-required refusal**, with the single carve-out `"0"` when `floor == 0` ANSWERED; **(iii)** uninterpretable/foreign ⇒ **the `first page`** — and **U4 owns the WIRE ENCODING ONLY, never the choice of outcome**.
  ***(RESTART-STABLE WITHIN THE PINNED JOURNAL-RETENTION WINDOW — in force, and the only live reading of this clause: a persisted cursor is comparable inside the window (equality ⇒ caught up; `≥` ⇒ resync); outside it `cursor <= floor` ⇒ the pinned explicit resync-required refusal, with exactly ONE carve-out, `"0"` when `floor == 0` ANSWERED; and the `first page` outcome belongs to an UNINTERPRETABLE/FOREIGN token only (§4.6 case (iii) below), never to a merely stale/too-old cursor. D-D1 CLOSURE ROUND 11, 2026-09-22 — the pre-fold wording this clause carries above is kept as its dated record, and the fold note at the end of this bullet states the same replacement.)***
  ***(DATED RECORD (D-D1 CLOSURE ROUND 12, 2026-09-22) — this line is the superseded tail of the sentence completed above; it asserts no live claim and may not be read as permitting a change of OUTCOME: "… the pinned outcome is that the request **yields the** different *defined* outcome only by updating this clause and `p2` §5.7 in the same unit.")*** A consumer
  that wants point-in-time state must re-read the affected entities through the ordinary read routes.
  ***(DECISION FOLD 2026-09-22 (the Q5 answer) — the parentheticals above are the dated record; the OUTCOME is
  re-derived as follows, and the re-derivation is a REPLACEMENT of this clause's outcome set, not an addition.)*** **After
  the cursor became restart-stable within the retention window, the comparable cases split three ways, and the pinned
  outcome for each is:**
  - **(i) a cursor INSIDE the window (including one persisted by a previous process): COMPARABLE and DEFINED** — it is a
    valid resume position: the request resumes from it (equality ⇒ caught up; `≥` ⇒ resync). **This is the new case the
    fold creates, and the old blanket "after a restart ⇒ first page" rule no longer covers it.**
  - **(ii) a cursor NOT GREATER THAN the store's retention floor (TRIMMED): REFUSED by the PINNED explicit resync-required outcome — never silently wrong.** **Clause-name-first, the OUTCOME is pinned by `docs/specs/durable-store-spec.md` §2.15 clause 3** — an **explicit resync-required** outcome, i.e. the request is answered by telling the consumer its cursor is outside the retained window and that it must re-read the affected entities through the ordinary read routes — and **the governing boundary is `cursor <= floor` ⇒ refused (resync-required), with exactly one carve-out: `"0"` when `floor == 0` is ANSWERED** (a fresh store's never-synced cursor; refusing it would make a first sync impossible). **A cursor AT the floor is therefore refused, not answered:** with the floor defined as the **highest discarded `seq`** (`durable-store-spec.md` §2.15 clause 1a pin 2: the retained window is `(floor, head]`), a cursor *equal* to the floor names a **discarded** entry, so answering it would compute a delta from a hole — the silent-wrong-delta class this refusal exists to prevent. **The degraded alternative is REFUSED as a choice** (D-D1 §2.15 clause 3: a *degraded* outcome readable as *"inside the window, no changes"* is exactly the silently-wrong class the fold forbids), so the outcome set is **one** outcome, not an option list. **U4 owns the WIRE ENCODING ONLY** — the name/shape/status of the resync-required outcome on `GET /changes` and on the paged reads, its placement relative to the cursor-first frame, and the `decode_change_event` round-trip — **not the choice of outcome**. ***Dated record (REMAND ROUND 3 MUST-FIX 1, 2026-09-22 — this bullet previously read, verbatim: "**The permitted renderings are (R-1) an explicit resync-required outcome or (R-2) a defined degraded outcome**; **U4's spec MUST pin which**, and **until it does, `"first page"` MUST NOT be used as a silent substitute for a trimmed cursor** — that is the *silently wrong* class the fold forbids: the caller would believe it had resynced from a valid position"; its heading scoped the case to a cursor **BELOW** the floor. That spelling is the superseded one: it offered a choice the contract has since refused, re-assigned the decider to U4's spec, and carried the pre-round-3 **below**-the-floor boundary. It is kept here as the dated record, **not deleted**, and nothing in the in-force text above is optional.)*** **This is the co-amended reading of the clause above, not a new option list.**
  - **(iii) an UNINTERPRETABLE or FOREIGN token** (non-decimal, empty, absurdly large, a rendering from another engine
    version, a value from a **different store path**): **tolerated but DEFINED — the pinned outcome stays *"yields the
    first page"*** (this clause's original reading, preserved: there is no floor to compare against, so the honest
    answer is "no position I can honour, start over"), **and it MUST NOT be confused with (ii)** — a trimmed cursor has
    a **defined wrongness** to report, while a foreign token does not.
  **U4's spec owes these pins explicitly**, and U4 may change any of them only by updating this clause and `p2`
  §5.7 in the same unit. ***(REMAND ROUND 13, 2026-09-22 — THE GRANTED CHANGE PATH WAS MIS-SCOPED, and this marker is what governs it: the sentence above reads *"U4 may change any of them only by updating this clause and `p2` §5.7 in the same unit"*, which reaches the **OUTCOME SET**, while `:598-599`/`:679`/`:720` pin that the **outcome** is `docs/specs/durable-store-spec.md` §2.15 clause 3's and **U4 owns the WIRE ENCODING ONLY**. **In force: U4 may change the WIRE ENCODING of these cases only by updating this clause and `p2` §5.7 in the same unit; the OUTCOME SET is `docs/specs/durable-store-spec.md` §2.15 clause 3's.** The superseded wording is kept verbatim above as the dated record.)*** A consumer that wants point-in-time state must re-read the affected entities through the
  ordinary read routes (**unchanged**: an as-of-N cursor stays refused, and no route implements a revisioned
  projection).

### 4.7 The `GET /changes` SSE change feed (U1-pinned; code lands in U4)

**Authority.** gate-1 ruling 1 + the GR-5 verdict row; the route, its staleness contract and its
resync rule are also stated in `docs/specs/p2-gnosis-server.md` §5.6. **No code lands in U1** — the
route, the journal `kind`/ids extension and the accessor are all **U4**.

***(U4 AUTHORITY NOTE, 2026-09-22 — ADDITIVE cross-reference; this sub-section's frames, field table,
`kind` closed set, ordering contract and staleness contract are UNCHANGED and IN FORCE.*** The *"code lands
in U4"* and *"the route is still **U4's** (HELD)"* spellings are the **pre-ruling record**, superseded as to
the **dependency conjunct only** by **`docs/specs/gnosis-async-authority-review.md`** (stage 4,
**PROCEED-WITH-AMENDMENTS**, 2026-09-22) and its ACTIVE row **`GNOSIS-ASYNC-CONSUMPTION-AUTHORITY`: U4's
precondition is its own spec gate, not the consumer-side `SHELL-2`.** U4's unit contract —
**`docs/specs/u4-cursor-paged-reads.md`** (PC-4) — pins the **`edgeIds` element encoding** (owed here at
`:769`), the `decode_change_event` round-trip's field-set discipline, the `op`-set conformance assertion, and
the live battery row's park; it **cites this sub-section rather than restating it**. **The engine-side
safety bounds of this sub-section (no replay log, no `?since=`, frames may be lost, no READY gate, one frame
per committed entry in commit order, `REPEAT`-never-gap) are IN FORCE and now bind a NAMED consumer** — the
Astrographer shell's bounded cache + cursor-resync consumer (**C1–C6** of that review record; cited as an
upstream obligation only: **the engine authors no consumer artifact**).***

**Framing (reused verbatim from §4.4; one new event family).**

- Same framing as §4.4: LF line endings, exactly one `event:` line, one single-line `data:` JSON line,
  terminal blank line, **no `id:`/`retry:` fields**, **no multi-chunk/continuation lines**.
- The `event:` label MUST equal the data JSON's `"type"` (the §4.4 rule, preserved).
- **The event-type family is extended** with `cursor` and `change`. This is a **new event family**, not
  a reuse of `result|done|error`: `done` never terminates this feed (it is a subscription) and the
  retrieval payload shapes are not reused. Consequently §8's `decode_event` — which decodes
  **`RagChunk`s only** — MUST reject a `cursor`/`change` frame as `DecodeError::UnknownType`
  (reachable today via `decode_chunk_payload`'s catch-all, `src/wire/decode.rs:114`), so the two
  families can never be silently confused. A U4-time `decode_change_event` owns the change family's
  round-trip.
- The `error` frame from §4.2 stays available for a post-head stream failure; **none is reachable on
  the subscribe path** (no fallible store operation is performed, and there is **no READY gate** — the
  cursor is a journal property).

**Frames.**

| # | `event:` | `data:` JSON | notes |
| --- | --- | --- | --- |
| 1 | `cursor` | `{"type":"cursor","cursor":"<opaque>"}` | **cursor-first frame**, emitted on **every** connection (cold start included), before any change frame |
| 2..n | `change` | `{"type":"change","cursor":"<opaque>","wikiId":<string\|null>,"kind":"<token>","nodeIds":[…],"edgeIds":[…],"timestamp":"<iso8601>"}` | exactly one frame per committed journal entry, in commit order, `cursor` strictly increasing |
| fail | `error` | `{"type":"error","code":"…","message":"…"}` | §4.2's error data shape; not reachable on the subscribe path |

***(DECISION FOLD 2026-09-22 (the Q5 answer) — this table's readings, ADDITIVE; §4.6's amended clause is the
authority.)*** **The `cursor` frame's *"the current cursor"* is now a value that survives a restart within the
retention window**, so a **resumed** subscriber may present a cursor from a **previous process** and have it honoured
(§4.6's case (i)); the change frames' *"strictly increasing"* reading is **scoped to one retained range** — a
recovery that rewinds to a checkpoint **re-presents** `seq` values, so a subscriber MUST tolerate a **REPEAT** (a
`cursor` that is **not** greater than the last one it saw) as *"resync from here"*, **never** as an error and **never**
as a gap (§4.6's post-recovery REPEAT rule). A client whose
stored cursor is **not greater than the store's floor** — i.e. **at** the floor **or below it**, the boundary being
**§4.6's own clause** and, clause-name-first, **`docs/specs/durable-store-spec.md` §2.15 clause 3: `cursor <= floor`
⇒ refused/resync-required, with the single carve-out that `"0"` on a `floor == 0` store is ANSWERED** — takes §4.6's
case (ii) — the **pinned explicit resync-required refusal** (the pre-round-4 spelling read *"below the store's floor"*
and named the **refused/degraded** alternative, **which §2.15 clause 3 REFUSES as a choice**; both readings are kept as
this bullet's dated record) — and **not** the "first page" behaviour, which §4.6 now reserves for an
uninterpretable/foreign token (case (iii)). **The pre-round-4 reading's second clause — *"whose exact rendering **U4's
spec pins**"* — is superseded in the same sweep: the **outcome** is pinned here and in the durability spec, and **U4
owns only the WIRE ENCODING of that outcome** (§4.6's monotonicity clause states the same split, and no cell of this
file defers the *choice of rendering* to U4).** **Nothing else in this table moves:** the frames, their fields, their
types and their nullability are **unchanged**, and the route is still **U4's** (HELD).***

**Field table.**

| field | type | nullable | semantics |
| --- | --- | --- | --- |
| `type` | string | no | `"cursor"` / `"change"` / `"error"` — equals the `event:` label |
| `cursor` | string | no | the change cursor (§4.6) of the committed entry; on the cursor frame, the **current** cursor |
| `wikiId` | string | **yes** | the affected wiki's opaque id, or `null` when the entry is not wiki-scoped. **Reachability:** all **21** `op` values appended today are wiki-scoped, so `null` is a **U4-time** possibility the contract permits rather than a live state — U4 must not invent a non-wiki-scoped entry merely to exercise it (`docs/specs/p2-gnosis-server.md` §5.6). ***(ER-02 W4, 2026-12-17 — the dated count move: `20 ⇒ 21` with the `delete_fact` kind, below.)*** |
| `kind` | string | no | the committed journal entry's operation token (`JournalEntry.op`) — closed set below |
| `nodeIds` | array of strings | no (may be empty) | affected `NodeId`s as opaque strings (§4.1) |
| `edgeIds` | array of strings | no (may be empty) | affected edges. **Element encoding owed by U4**: the store has **no** edge-id type (an edge is identified structurally by `Edge { source, target, kind, … }`, `src/store/mod.rs:163-176`), so U1 pins the field, its type and its nullability, and **U4's spec must define the identity string and its uniqueness** |
| `timestamp` | string | no | the committed entry's ISO-8601 UTC timestamp (`iso_now()`, `src/store/mod.rs:1829`) |

**`kind` closed set (the `op` vocabulary that exists today — call sites `src/store/mod.rs:2284-4018`):**
`create_document`, `update_document`, `delete_document`, `publish_document`, `unpublish_document`,
`archive_document`, `create_wiki`, `add_triple`, `declare_community`, `update_community_summary`,
`set_reference_state`, `resolve_entities`, `merge_facts`, `create_fact`, `update_fact`,
`propose_candidate_fact`, `re_sync_embed`, `re_derive_community`, `propagate_fact_staleness`,
`propagate_archived_target`. Any new `append_journal` call site extends this wire-visible set **and
U4's spec** in the same unit. **Note (no invention):** `JournalEntry` today carries **no** ids at all
and no kind beyond `op` (`{seq, op, base_revision, timestamp}`, `src/store/mod.rs:944-953`) — the
ids/kind extension is **U4's**.

***(ER-02 W4 KIND-SET AMENDMENT, 2026-12-17 — the closed set grows `20 ⇒ 21`.)*** The fact
lifecycle's retire half writes a **new** kind:

> **`delete_fact`** — appended as the set's **21st** token. The `POST /graph/facts/:fact_key/delete`
> route (`route_bijection()` row 33) commits the retired `:Fact` row's removal and this `:Change` row
> in **one** transaction; the row is scoped to the fact's wiki, carries the retired home node in
> `nodeIds` (`["<home node>"]`, the derived `fact-<factKey>` or the presented `nodeId`), no edges, and
> its `seq` is the response's decimal `commitToken`. `docs/specs/u4-cursor-paged-reads.md` §3.6's
> closed-set sentence moves with it in the same unit, as does the count above.

The **consumer tolerance** already in force below covers an older consumer (an unknown `kind` is an
opaque change, never an error), so the growth is additive for consumers that predate it; the
**rename binding**'s same-unit rule is what the two documents' dated edits discharge. No other kind
moves, no field of the frame moves, and no §11 code row moves.

**`kind` tolerance + rename binding (F11; pinned in `p2` §5.6).**

- **A consumer MUST tolerate an unknown `kind`**: an unrecognized token does **not** invalidate the
  frame — the consumer treats it as an **opaque change** (invalidate/resync using `wikiId` + ids; it
  MUST NOT drop the frame, MUST NOT fail the stream, and MUST NOT treat the token as an error). The
  engine may therefore add a kind without breaking an older consumer.
- **The engine MAY rename an `op` literal only via an amendment unit that updates this closed set, the
  `p2` §5.6 table, and U4's conformance rows in the same unit.** `op` is an internal
  `&'static str` at the append site (`src/store/mod.rs:1828-1839`; the pre-U3 citation was `:1820-1831`) and **no `tests/` assertion binds
  the literals** today, so without this rule a rename would silently change the consumer-visible
  vocabulary. The conformance assertion over the `op` set is **owed by U4's spec**.

**Ordering contract.** Exactly one frame per committed journal entry (no coalescing of distinct seqs),
delivered in **commit order**, with `cursor` advancing by exactly 1 between consecutive change frames
**within the retained range `(floor, head]`** (D-D1 CLOSURE ROUND 11, 2026-09-22 — the pre-fold spelling of this same scope claim, kept verbatim as its dated record: *"**within one process**"*; the in-force scope is the retained window, per §4.6's decision fold and `p2` §5.6 item 6). Propagation and state-annotation appends (`propagate_fact_staleness`,
`propagate_archived_target`, `set_reference_state`) are ordinary entries in this sequence, exactly as
the ruling states.

**Staleness contract (what a consumer may assume).**

1. The cursor is a **notification trigger, not a read barrier**: between a write and its frame, a
   concurrent read may or may not include the write.
2. The cursor is **not** point-in-time and **not** a validation token (no cache validation, no
   optimistic concurrency, no state reconstruction); per-document `revision` remains the token.
3. **Step-1 within the retained window `(floor, head]`** (above — the `"within a process"` spelling this item carried before D-D1 CLOSURE ROUND 11, 2026-09-22 is the superseded process-lifetime scope and is kept as this item's dated record); frames may repeat a `kind` but never a `cursor`.
4. **Frames may be lost** — this feed is not a durable log ***(REMAND ROUND 13, 2026-09-22 — scoped, so this line cannot be read against `docs/specs/durable-store-spec.md` §2.15 clause 1: the **durable store DOES retain the journal** (that retention is what makes a persisted cursor comparable), while **this FEED is not a replay surface** — no retained replay log, no `?since=` backfill, no replay API, all three unchanged. See the reconnect/resync rule below, which carries the single reconciliation clause.)***.
5. The cursor alone does **not** say *what* changed: `kind` + `wikiId` + ids discriminate.
6. **RESTART-STABLE WITHIN THE PINNED JOURNAL-RETENTION WINDOW (in force; the superseded
   pre-fold reading this item used to carry is kept below, verbatim, as its dated record).** The cursor is
   **restart-stable inside the pinned journal-retention window** (`docs/specs/durable-store-spec.md`
   §2.15; decision **`ENGINE-CURSOR-RESTART-STABLE`**, **ACTIVE**, `docs/decisions.md`): **a consumer
   MAY persist the cursor and compare it across a restart when the cursor is inside the window**
   (equality ⇒ caught up; `≥` ⇒ resync) — the same rule `docs/specs/p2-gnosis-server.md` §5.6 item 6
   states, so the two lists agree. **Outside the window the governing predicate is clause-name-first
   `durable-store-spec.md` §2.15 clause 3 — `cursor <= floor` ⇒ REFUSED by the pinned explicit
   resync-required outcome (a cursor AT the floor included: the floor is the highest DISCARDED `seq`) —
   with exactly ONE carve-out: `"0"` when `floor == 0` is ANSWERED** (a fresh store's never-synced
   cursor). **The `first page` outcome is NOT the trimmed/stale-cursor outcome:** per §4.6 case (iii) it
   belongs to an **uninterpretable/foreign** token (non-decimal, empty, absurdly large, another engine
   version's rendering, a value from a different store path) — **never** to a merely stale cursor, and
   the cursor-first frame stays authoritative for what the current process is serving. Cross-references:
   §4.6 (the three-case outcome set) and `p2-gnosis-server.md` §5.6 item 6 / §5.7.
   ***(D-D1 CLOSURE ROUND 10, 2026-09-22 — superseded wording kept as this item's dated record,
   verbatim: "6. **Process-lifetime only**: after a restart, cursors restart and may repeat; the
   **cursor-first frame** is authoritative for the current process." — that reading is superseded by the
   in-force rule just above (it contradicted `p2` §5.6 item 6, which is this same list with the same fold
   landed in round 9, and §4.6's monotonicity clause in this file); the dated record asserts no live
   claim and carries no boundary of its own.)***

**Reconnect / resync rule.** There is **no retained replay log** and **no `?since=` backfill** — ***(REMAND ROUND 13, 2026-09-22 — ONE RECONCILIATION CLAUSE, in the same shape `docs/specs/p2-gnosis-server.md:1753-1757` already carries:** *a durable store **does** retain the journal — that retention is what makes a persisted cursor comparable — and the **no `?since=` backfill** and **no replay API** rules stand unchanged.* This reconciles the sentence below with `docs/specs/durable-store-spec.md` §2.15 clause 1 (*"the durable store's journal **is retained**"*): **retention** is a store-side property that the cursor's restart-stability and §4.6's refusal depend on, while **replay** remains a surface the engine does not expose — the two are not in conflict, and no consumer may read the durable store as offering a replay log.)***. On
reconnect — or when the cursor-first frame is ahead of the last cursor the consumer saw, or a change
frame jumps by more than 1 — the consumer **MUST re-read** the affected state from the read routes
(U4) and then resume de-dup from the cursor-first frame. Engine-side guarantees are limited to **order
+ step-1 within the retained window `(floor, head]`** (D-D1 CLOSURE ROUND 11, 2026-09-22 — the pre-fold spelling of
this same guarantee, kept verbatim as its dated record: *"Engine-side guarantees are limited to **order + step-1 within
one process**; the consumer's bounded cache is **SHELL-2**."* — the *"within one process"* scope is the superseded
process-lifetime reading **inside** that sentence, so it is folded in place here to the retained window, matching
`docs/specs/p2-gnosis-server.md` §5.6's folded clause and this file's §4.6/§4.7 item 6; the consumer's bounded cache is
still **SHELL-2**, and that half of the sentence is unchanged and in force).

***(U4 SAFETY-BOUND NOTE, 2026-09-22 — ADDITIVE; the rule above is UNCHANGED and IN FORCE, and this note
adds no bound.*** The bounds this rule states are **engine-side safety bounds, not omissions**, and they are
hereby stated as **binding on a NAMED consumer** (the Astrographer shell's bounded cache + cursor-resync
consumer — review record **`docs/specs/gnosis-async-authority-review.md`** §OBLIGATIONS **C1–C6**; an
**upstream ask**, never an engine artifact: `:1942`, `:1968` in this file): **(a) no READY gate, with its
justification** — the cursor is a journal property, so a cold-start consumer can always learn the current
cursor, and a gate would make a cold-start cursor unlearnable (`p2` §5.6); **(b) no retained replay log and
no `?since=<cursor>` backfill** — ***(REMAND ROUND 13, 2026-09-22 — reconciled once more at this list, where the same shape `docs/specs/p2-gnosis-server.md:1753-1757` carries it: the **durable store DOES retain the journal** (which is what makes a persisted cursor comparable), and the **no retained replay log / no `?since=` backfill** rules stand unchanged — the two are different properties, and this item asserts only the SURFACE one.)*** **(c) frames may be lost — this feed is not a durable log** ***(same reconciliation: the store's journal retention is not a feed replay guarantee — this item is scoped to the FEED's surface, §4.6's reconnect/resync rule being its single statement)***; **(d) one frame
per committed journal entry, in commit order, step-1 within the retained window, no coalescing**; **(e) a
repeated cursor after a recovery is a `REPEAT`, never a gap**; and **(f) the reconnect/re-read cost
(`ceil(N/100)` requests per missed interval, the `page_size` cap being 100) is bounded on the engine side by
EXACTLY ONE term — `page_size ≤ 100`**: the engine exposes no per-subscriber feed budget, no concurrency
limit, no throttling and no automatic retry, so **the consumer backs off**; a larger cap is a later,
separate `page_size` decision, never a silent relaxation. U4's unit contract,
**`docs/specs/u4-cursor-paged-reads.md` §3.10**, states all six in force with this residual priced.***

---

## 5. `error.rs` — `StoreError::wire_code` table (exhaustive)

`pub fn wire_code(&self) -> &'static str`. The full 21-variant (the current
`Store` taxonomy) one-to-one map. Each code is **stable** (frozen by this
contract), **unique** (pairwise distinct), **non-empty**, derived from the real
enum only — never invented:

| `StoreError` variant | §6 FS | wire code |
| --- | --- | --- |
| `DocumentNotFound` | FS-1 | `"not_found"` |
| `WikiNotFound` | FS-2 | `"wiki_not_found"` |
| `ValidationError(String)` | FS-3 | `"validation_error"` |
| `ConflictError` | FS-4 | `"conflict"` |
| `DocumentInUse` | FS-5 | `"doc_in_use"` |
| `InvalidState` | FS-6 | `"invalid_state"` |
| `UnresolvedReference` | FS-7 | `"unresolved_reference"` |
| `EngineUnavailable` | FS-8 | `"engine_unavailable"` |
| `EngineError` | FS-9 | `"engine_error"` |
| `TraceUnavailable` | FS-10 | `"trace_unavailable"` |
| `HopLimitExceeded` | FS-11 | `"hop_limit_exceeded"` |
| `CycleDetected` | FS-12 | `"cycle_detected"` |
| `EmbeddingUnavailable` | FS-13 | `"embedding_unavailable"` |
| `EmbeddingDimensionMismatch { stored, provider }` | (R-1; no `FS-n` yet) | `"embedding_dimension_mismatch"` |
| `VectorIndexUnavailable` | FS-14 | `"vector_index_unavailable"` |
| `LexicalIndexUnavailable` | FS-15 | `"lexical_index_unavailable"` |
| `RerankerUnavailable` | FS-16 | `"reranker_unavailable"` |
| `CompressionFailed` | FS-17 | `"compression_failed"` |
| `HyDEGenerationFailed` | FS-18 | `"hyde_generation_failed"` |
| `MultiQueryExpansionFailed` | FS-19 | `"multi_query_expansion_failed"` |
| `CommunityNotFound` | FS-25 | `"community_not_found"` |
| `SubTaskDagFailed` | FS-26 | `"sub_task_dag_failed"` |

**(21 variants total — the PRE-FOLD count, i.e. the dated record; `21 ⇒ 22` by the
durability Q2 fold (2026-09-22), which adds `StoreError::PersistenceUnavailable`
with code `"persistence_unavailable"` and §11 status 503. This is the true count of
the `pub enum StoreError` at
`src/store/mod.rs:961`, re-read this pass (the enum opens there; `:944-953` is
`JournalEntry`) — the
reviewed list's "22" was a count slip for the **then**-closed set; the one-to-one
code set **as it was authored** is exactly as
enumerated above, and the 22nd variant's row is §11's. The pre-fold count is kept
as this parenthetical's dated record, and the in-force count is **22**
(`docs/specs/durable-store-spec.md` §2.14; the code still carries **21** until that
unit lands — §11's dated note below).** ***(REMAND ROUND 5 MUST-FIX 2, 2026-09-22 — this
parenthetical read "**(21 variants total.** … true count … )" as a bare live count, which
the fold's §11 amendment note (`:1345-1357`) and `docs/specs/p2-gnosis-server.md`'s
`21 ⇒ 22` cells alike supersede; the `21` is kept here as the dated record.)***

**(U1 restatement: the map stays exactly 21 rows — the PRE-FOLD count, kept as the dated record;
`21 ⇒ 22` by the durability Q2 fold, see §11's own amendment note.)** **No new `StoreError` variant and no new wire code
is added** — by U1 or by any later unit of the GR-1..GR-9 workstream. Specifically:
***(REMAND ROUND 5 MUST-FIX 2, 2026-09-22 — the `21` above is the U1-time record, not the
in-force count: the one variant and one row the Q2 fold adds are the only exception, so
"no new variant, no new code" is true of every **other** outcome and false as a bare
universal.**)***

- **No `stale_revision` code.** The revisioned-projection route is **refused** (§4.6) and a variant
  whose generating step cannot run is barred by `RESERVED-ERRVARIANTS-DISCIPLINE`.
- **No `decode_failed` code.** A request-decode failure stays the NEW-2 **transport-level** outcome —
  **400/422, never 502, never a §11 row** (`docs/specs/p2-gnosis-server.md` §5.5/§7.2; §7.1 below).
  The transport code vocabulary (§7.1) lives **outside** this map and is **disjoint** from it.
- The map is re-asserted unchanged in `docs/specs/p2-gnosis-server.md` §5.2 (the route-growth
  invariant: "the §11 map stays 21 rows" — **that is the pre-fold record; the map is **22** after the fold, see
  §11's amendment note below) and in P1a §6.1 (the CRUD-reachable **8**-variant subset — **7** before the
  fold; `docs/specs/p2-gnosis-server.md` §7.1's table and note are the count's own anchor).

**`ValidationError` carries its message.** The message `m` appears only in the
wire `"message"` field; the wire code stays the fixed `"validation_error"` for
every instance of the variant. `wire_code()` therefore returns `&'static str`
regardless of the carried message.

**Reverse lookup.**

```rust
pub fn from_wire(code: &str, message: Option<&str>) -> Option<StoreError>
```

***(D-41 IN-FORCE COUNT, 2026-12-14 — the map is **23 rows** and the enum is **23
variants** = **22 unit + `ValidationError(String)`**: `EmbeddingDimensionMismatch {
stored, provider }` is the 23rd, added by D-41. `wire_code()` has 23 arms;
`code_table()` has 23 rows; `from_wire` is bijective over the **22** unit variants
— the width-carrying `"embedding_dimension_mismatch"` is reconstructed from its
**canonical message** (`StoreError::dimension_mismatch_message`/`parse_…`, the
exact inverse of its `Display`), so an absent or non-canonical message is `None`
— plus `validation_error`-with-a-message. Every `21`/`22`-family sentence below is
the D-D1-era dated record; none is a live count after this marker.)***

***(ER-01 E1 IN-FORCE COUNT, 2026-12-16 — this marker is the in-force reading:
the map is **24 rows** and the enum is **24 variants** = **23 unit +
`ValidationError(String)`**. `FactNotFound` (`"fact_not_found"`, 404) is the
24th, appended by `docs/specs/er-01-fact-read-surface-review.md` §11/§12;
`code_table()` is 24 rows, `from_wire` is bijective over the 23 unit variants
plus `validation_error`-with-a-message, and `server_status` is total over all
24. The D-41 marker above is the dated 23-row record.)***

Maps the canonical code → the unit variant; for `"validation_error"` uses
`message` (required) → `ValidationError(msg.into())`; returns `None` for any
non-canonical / unknown / foreign code. Bijective for the **21** unit variants, plus `validation_error` paired with a message — i.e. over the enum's **22** variants (**21 unit + `ValidationError(String)`**) ***(DOC-REVIEW gate (D-D1), gate 8, 2026-09-22 — THE HEADLINE COUNT IS CORRECTED HERE BECAUSE THE MARKER THAT FOLLOWS CONTRADICTS ITS OWN ARITHMETIC: this cell said *"Bijective for the **22** unit variants"*, and the marker beside it headlines *"The in-force count is **22 unit**"*, while quoting — correctly — the landed reverse lookup's own words *"Bijective for the 21 unit variants and for `validation_error` paired with a message"* (`src/wire/error.rs:53`, re-read by this pass). The landed enum is **22 variants total = 21 UNIT variants + `ValidationError(String)`** (`src/store/mod.rs:1198-1269`; the proofreader's measurement, re-read by this pass), so there is **no reading under which the unit set is 22**. **What moves:** the headline only — *"22 unit"* ⇒ *"21 unit + the message-carrying variant"*; **the code's own doc-comment drift** (`src/wire/error.rs:53` still says *"21 unit variants"* while the enum has 21 unit variants after the fold — that text is the LANDED spelling and is **not** stale; the stale figure was this cell's gloss) is outside this role's wall and needs no edit. **Everything else in this cell stands:** the `None`-for-unknown-code rule, the `validation_error`-with-a-message pairing, the totality, and every status/code; `code_table()`'s **22** rows and the `wire_code()` arm set (`src/wire/error.rs:20-48`) agree with the corrected count, and §11's catalogue is **22 rows**. **No register row, §11 row, count elsewhere, route or code moves by this correction.**)*** ***(D-D1 INSTALL-SITE AMENDMENT (BLIND-GREENS COUNT FIX), 2026-09-22 — THE LIVE COUNT WAS STALE AND IS CORRECTED: this read *"Bijective for the **21** unit variants"* (kept verbatim as this cell's dated record, and it is the wording the blind-greens pass filed). The in-force count is **22 unit**, because the fold's `PersistenceUnavailable` is a unit variant and the enum is 22 variants total = **22 unit + `ValidationError(String)`**; the LANDED reverse lookup is the authority and states the same count in its own text (`src/wire/error.rs:53`, `from_wire`'s doc: *"Bijective for the 21 unit variants and for `validation_error` paired with a message"* — **21 + the one message-carrying variant = the enum's 22**), and the `wire_code()` arm set is `src/wire/error.rs:20-48` = **22 arms**, the 21 unit variants plus the message-carrying one; `code_table()`'s **22** rows agree. Nothing else in this cell moves: the `validation_error`-with-a-message pairing, the `None`-for-unknown-code rule, the totality, and every status/code stay element-wise unchanged, and no wire code is renamed or remapped by this correction.***)*** ***(PROOFREADER gate (D-D1), 2026-09-22 — THE MARKER IMMEDIATELY ABOVE CORRECTS THE **LIVE COUNT** BUT MIS-STATES WHICH COUNT: its own arithmetic contradicts its headline, and the landed enum settles it. **Measured this pass:** `src/store/mod.rs:1198-1269`'s landed `StoreError` is **22 variants total = 21 UNIT variants + `ValidationError(String)`** (the 20 pre-fold unit variants plus the fold's `PersistenceUnavailable`), so there is **no reading under which the unit set is 22**. The marker's own quotation of the landed reverse lookup states the correct split verbatim — *"Bijective for the 21 unit variants and for `validation_error` paired with a message"* (`src/wire/error.rs:53`) — while its headline reads *"The in-force count is **22 unit**"* and then glosses *"22 variants total = **22 unit + `ValidationError(String)`**"*, i.e. 23. **In force, stated once: the enum is `22` variants total = `21` unit + `1` message-carrying; `from_wire` is bijective over the **21** unit variants plus `validation_error`-with-a-message; `code_table()` is `22` rows; `wire_code()` is `22` arms.** The superseded *"22 unit"* headline is kept verbatim above as its dated record. **What this correction does NOT change:** the §11 map's `21 ⇒ 22` row-count reading, the 22nd row's code/status/meaning, the pairwise-disjointness assertion, and every cap, id, tag and row; it re-opens no adjudication — it settles arithmetic only.***)***
(20 pre-fold — the fold's `PersistenceUnavailable` is a **unit variant**, so the
unit set becomes 21: `docs/specs/durable-store-spec.md` §2.14 clause 1 + item
(c), whose obligation is exactly that `from_wire("persistence_unavailable", _)`
resolves to the variant; the **pre-fold 20** is the dated record) and for
`validation_error` paired with a message. ***(REMAND ROUND 6 MUST-FIX 1,
2026-09-22 — the live text read "Bijective for the 20 unit variants and for
`validation_error` paired with a message", i.e. a count of **20** where the
measured tree (`src/store/mod.rs:961-1023` = **21** variants = **20 unit +
`ValidationError(String)`**) and the fold (**21 unit after `PersistenceUnavailable`**)
both require **21**; **20** is neither the pre-fold member count (20 unit) nor the
in-force unit-set size (21), which is why no earlier sweep class could see it. The
enum is **22** variants total — **21 unit + `ValidationError(String)`** — so the
`from_wire` totality obligation is the 21-code arm set plus the one message-carrying
variant, and `code_table()`'s 22 rows — **REMAND ROUND 7 NOTE 3, 2026-09-22: this self-anchor is re-pointed BY CLAUSE NAME to `code_table()`'s row-count note, and the stale `:909` it carried is kept as the dated record** (the 22-row pin is at `:925`; `:909` is now the round-6 dated block's opening line) — agree with it. A re-sweep of this
file for the same family (`20 unit`, `20 variants`, `20 pre-fold`) returns **no
other occurrence**: the surviving pre-fold counts here are `21`-family (`:857`,
`:873`, `:887`, `:1360`, `:1614`), each already carrying its own dated record.)***

```rust
pub struct WireCodeRow { pub code: &'static str, pub variant_name: &'static str, pub display: &'static str }
pub fn code_table() -> &'static [WireCodeRow]; // the 23 rows above, for docs/tests (D-D1's 22nd + D-41's 23rd; the 21/22 are the dated records)
```

**Fail-state / throw patterns for `wire_code`:** no internal failure; it is a
pure, total function over the closed enum. It never panics, never returns an
empty string, and never returns the same string for two distinct variants.

---

## 6. `codecs.rs` — JSON codecs

All codecs return/receive an `Envelope` (the wire wraps every payload). All
`decode_*` path is **decode-then-validate** (see §7).

```rust
// RagChunk — encode the chunk into an envelope (payload = canonical chunk JSON).
pub fn encode_chunk(chunk: &RagChunk) -> Envelope;
// inverse: decode the envelope back to the chunk, mapping result-body failures
// into EngineError / TraceUnavailable outcomes (decode.rs).
pub fn decode_chunk(env: &Envelope) -> Result<RagChunk, DecodeError>;

// StoreError — standalone error codec (payload = {"code","message"}).
pub fn encode_error(err: &StoreError) -> Envelope;
pub fn decode_error(env: &Envelope) -> Result<StoreError, DecodeError>;

// RagResult — the result body is already Serialize; the wire wraps it + validates.
pub fn encode_result(res: &RagResult) -> Envelope;   // payload = RagResult body
pub fn decode_result(env: &Envelope) -> Result<RagResult, DecodeError>; // decode-then-validate
```

`WireCodecError` (internal serialization error; only reachable on a
non-object payload map, which the codecs never produce — a defensive enum, not a
tested fail-path).

**Round-trip identity (the core contract):**
- `decode_chunk(&encode_chunk(c)) == Ok(c)` for every `RagChunk` (all three
  variants), with `Result` bodies round-tripping through the validation step.
- `decode_error(&encode_error(e)) == Ok(e)` for every `StoreError` (**22** variants after the fold — **21**
  pre-fold, kept as the dated record, §11's amendment note — incl. `ValidationError(m)` preserving `m`).
- `decode_result(&encode_result(r)) == Ok(r)` for every well-formed `RagResult`
  (query, results, engine `"gnosis"`, citations, trace matching the result,
  optional `blocked_by`).

---

## 7. `decode.rs` — decode-then-validate

This is the realization of FS-9 (malformed body → `EngineError`) and FS-10
(well-formed body, missing `trace` → `TraceUnavailable`).

```rust
pub enum DecodeError {
    InvalidJson(String),                 // serde parse/shape failure
    UnknownType(String),                 // chunk payload "type" not in {result,done,error}
    MissingTrace,                        // well-formed result body, no "trace"
    UnsupportedSchemaVersion(u32),       // envelope.schema_version != CURRENT_SCHEMA_VERSION
    UnknownIdFormat(String),             // envelope.id_format not a known value
    InvalidEnvelope(String),             // missing schema_version/id_format/payload, or SSE frame malformed
    UnknownCode(String),                 // error codec: no variant maps to this code
    UnknownMethod(String),               // added by P1a: a CRUD request "method" naming no CrudMethod (transport 422)
    EventTypeMismatch { event: String, data_type: String }, // SSE event line != data "type"
    ValidationFailed(ValidationFailure), // a valid structural body failed validation
}

**`UnknownMethod` (F12 — the arm the listing above omitted; added by P1a).** The enum has **10**
variants (`src/wire/decode.rs:10-32`; the arm is `UnknownMethod(String)` at `:25-27`, documented
"§7.2 P1a — a CRUD request `"method"` value that names no `CrudMethod` variant (well-formed JSON,
unrecognized method → transport 422)"). The pre-remand listing showed only nine, so a TestWriter
deriving the enum from this section would have missed the variant the CRUD request-decode path needs.
It is **request-decode-only**: one of the five variants in §7.1's transport code table
(`unknown_method` → **422**) and of `request_decode_status` (`src/server.rs:56`), and **unreachable on
the `ragQuery` path** (`docs/specs/p2-gnosis-server.md` §5.3).

pub enum ValidationFailure {
    MissingTrace,                        // trace absent
    WrongEngine(String),                 // RagResult.engine != "gnosis"
    BlockedByWithoutGraphTrace,          // blocked_by is Some but trace is not RagTrace::Graph
}
```

**Functions:**

```rust
// Strict decode of a RagResult body from a JSON value.
pub fn decode_rag_result(json: &serde_json::Value) -> Result<RagResult, DecodeError>;
//   - a body with NO "trace" KEY (regardless of any other structural issue)  -> Err(MissingTrace) [FS-10 route]
//     (trace-presence is checked FIRST so a well-formed-but-traceless body stays FS-10; both
//     FS-9 and FS-10 map to HTTP 502 at the shell, so this precedence only changes the wire code)
//   - otherwise structurally malformed (wrong field types, invalid enum, etc.) -> Err(InvalidJson(_)) [FS-9 route]
//   - otherwise -> Ok(valid RagResult)

// Post-decode validation of a constructed/decoded RagResult against the
// §4.6.1 / §4.3.3 invariants: engine == "gnosis"; trace present; a present
// blocked_by implies a RagTrace::Graph trace (blocked_by is only produced by the
// graph empty-result path).
pub fn validate_rag_result(res: &RagResult) -> Result<(), ValidationFailure>;

// Decode the canonical chunk JSON (envelope.payload or the SSE data line).
pub fn decode_chunk_payload(payload: &serde_json::Value) -> Result<RagChunk, DecodeError>;

// Map a DecodeError to the wire outcome chunk (FS-9 / FS-10).
pub fn outcome_of(e: DecodeError) -> RagChunk;
//   InvalidJson | UnknownType | UnsupportedSchemaVersion | UnknownIdFormat
//   | InvalidEnvelope | UnknownCode | EventTypeMismatch | ValidationFailed(_)
//        -> RagChunk::Error(StoreError::EngineError)
//   MissingTrace
//        -> RagChunk::Error(StoreError::TraceUnavailable)
```

**Contract rules:**
- A body that decodes but fails `validate_rag_result` surfaces as an `EngineError`
  **outcome** (`decode_chunk`/`decode_result` return `Err(ValidationFailed(_))`,
  and the caller maps it via `outcome_of`). `MissingTrace` alone → `TraceUnavailable`
  outcome.
- The encoder (`encode_result`) **never** emits a body that `decode_rag_result` +
  `validate_rag_result` rejects: `validate_rag_result(&decode_rag_result(&encoded)?.unwrap())`
  is `Ok` for every encoder input (the P-TP-1 row of the register).

### 7.1 The structured transport request-decode error body (U1-pinned; **code LANDED in U2 — 2026-09-17**)

**Authority.** gate-1 ruling 2 + the GR-1 verdict row; the HTTP side is
`docs/specs/p2-gnosis-server.md` §5.5 (with the worked examples). Pre-U1 the server returned the
literal plain-text body `"request decode failed"` (`decode_error_response`,
`src/bin/gnosis_server.rs:57-66` in the **pre-U1 tree**; the landed renderer is `:62-75` — the `:61-74`
spelling this section carried under U3 is stale), which the
consumer's masking client cannot surface. **The code has since landed (U2, 2026-09-17)** — the shape below is
the landed rendering.

**Shape (pinned).** `Content-Type: application/json` — **EXACTLY** that media type, with **no `charset`
parameter** (F15: V-15's byte-exact claim requires the header value to be `application/json` alone; the
pre-U1 plain-text body carried axum's `text/plain; charset=utf-8`) — and a minimal,
**non-envelope-wrapped** body — the §4.3 canonical error JSON:

```
{"code":"<transport code>","message":"<detail>"}
```

Rationale: the envelope is precisely what failed to decode, so an envelope-shaped error response would
assert an envelope contract the request did not satisfy; the body is the minimal `{"code","message"}`
pair. This body is **transport-level** — `decide_*`/`DecodeError`-derived, **not** a `StoreError`, and
**not** a §11 row (§5).

**The code table (derived from the `DecodeError` variants, `src/wire/decode.rs:10-32`):**

| `DecodeError` variant | transport code | transport status | `message` |
| --- | --- | --- | --- |
| `InvalidJson(String)` | `"invalid_json"` | **400** | the carried string, verbatim |
| `InvalidEnvelope(String)` | `"invalid_envelope"` | **400** | the carried string, verbatim |
| `UnsupportedSchemaVersion(u32)` | `"unsupported_schema_version"` | **400** | `"unsupported schemaVersion: {v}"` |
| `UnknownIdFormat(String)` | `"unknown_id_format"` | **400** | the carried string, verbatim |
| `UnknownMethod(String)` | `"unknown_method"` | **422** | the carried string, verbatim |
| `UnknownType` / `MissingTrace` / `UnknownCode` / `EventTypeMismatch` / `ValidationFailed` | — (`None`) | — | never rendered as a request-decode body (response/SSE-side variants) |

**Which part of the body is pinned, and which part is the renderer's own (2026-09-16; annotation — the
`message` rule below is unchanged).** The **code**, the **status**, the exact **header**, and the **key
set/order** (`code`, `message`) are the **byte-binding pins**; the `message` **value** is the
**implemented renderer's own output** — the carried string of the `DecodeError`, rendered verbatim under
the rule below (so for `InvalidEnvelope(…)` it is whatever string the implementation carries, which V-15.1
states explicitly). A golden therefore asserts the structure **plus** the string derived from the
implementation, never a hand-written literal presented as pinned wire text; V-15's two literals are the
exception only because their messages **are** the carried strings of their cases.

**Contract rules.**

- **Status rule.** The status is exactly the existing NEW-2 outcome
  (`request_decode_status`, `src/server.rs:51-62`): **400/422, never 502, never a §11 row.** The code
  mapping MUST be **total over the same domain** and `None` outside it, so status and code are always
  defined together (U2-time — **LANDED 2026-09-17**: the pure fn is
  `request_decode_code(e: &DecodeError) -> Option<&'static str>`, `src/wire/query.rs:339-350` — the name that
  landed; the mapping above
  is pinned).
- **`message` is the carried string verbatim, and it MAY be empty** (the pre-U1 "non-empty for every
  render" clause is **superseded** — the restated rule is `p2` §5.5, with the register rows
  `p2` §9.5.1 `P-TP-3` / §11's `P-TP-3` annotation forbidding the assertion): the four string-carrying
  variants (`InvalidJson(m)`/`InvalidEnvelope(m)`/`UnknownIdFormat(m)`/`UnknownMethod(m)`) carry their
  string **verbatim**, and the decoder substitutes **no** placeholder, so an empty carried string renders
  an empty `message` (see V-15.1's binding note below); **`UnsupportedSchemaVersion(v)` is the one variant
  whose message is guaranteed non-empty** — it renders the decimal value
  (`"unsupported schemaVersion: {v}"`). `code` + status are
  **byte-stable** test targets; `message` is byte-stable for the pinned cases (e.g.
  `UnknownMethod("bogus")` ⇒ `"bogus"`). TestWriters MUST NOT assert serde's own parse-error text for
  `InvalidJson` (an implementation string, not a contract token) and MUST NOT assert a non-empty
  `message` for the four string-carrying variants.
- **Disjoint from §11 (testable).** For each of the five codes,
  `StoreError::from_wire(code, Some(msg)) == None` (`src/wire/error.rs`) — a client must not feed these
  to the `StoreError` reverse lookup, and no §11 row exists for them.
- **Shared rendering.** One function renders the body for **every** route that can fail to decode a
  request (the CRUD handler and the query handler — `src/bin/gnosis_server.rs:191-201`, `:206-214`, landed;
  pre-U2 `:143-153`, `:157-161`), so
  the CRUD and query decode-error bodies changed together in U2. **No existing test pins the pre-U1
  plain-text body or its content type** (no `tests/` assertion on `"request decode failed"`), so the
  change is not a regression. **The SSE route's frame responses are the exception and are NOT this JSON
  body:** every SSE response carries `Content-Type: text/event-stream` (§4.4's F-2 pin); the JSON body
  applies to the SSE handler's transport-failure fallback only, where no frame can be formed. The one
  pre-existing divergence (the post-stream `StoreError` frame rendered `text/plain; charset=utf-8`) is
  `docs/defects.md` **P-5**.
  ***(MEMBER-4 DISCHARGE (same-kind cell) — `SSE-RESPONSE-SURFACE`, 2026-09-27, the landing pass;
  `docs/specs/sse-response-surface.md` §6.1 member 4, this cell's range `wire:1183-1185` as printed at
  spec-gate time (re-located here by its own text).*** ***The divergence sentence above is KEPT VERBATIM
  as the dated record and is **SUPERSEDED IN FACT — the divergence is CLOSED**: the pre-stream
  `StoreError` arm (`src/bin/gnosis_server.rs:503-507`) now renders through the `[[bin]]`-private helper
  `sse_frame_response` (`:114-124`) and carries `Content-Type: text/event-stream` exactly, so
  `docs/defects.md` **P-5** is **FIXED**. **WHAT THIS UNIT AMENDS HERE: NOTHING.** The clause's own rule —
  every SSE response carries the SSE media type, and the transport-failure fallback is the only branch
  this JSON body applies to (where no frame can be formed, `src/bin/gnosis_server.rs:133`) — is UNMOVED,
  and the fallback stays `application/json`. The shared-rendering clause's two `file:line` citations
  above (`:191-201`, `:206-214`) are **not cells of this unit's discharge set** — `docs/specs/sse-response-surface.md`
  §6.2 names only the mode-400 pin's own stale citations (`p2:1451-1452`, `p2:1460-1462`) for that class —
  so they are left exactly as this clause carries them, as the dated records their own labels make them;
  this unit asserts **no** claim about them beyond that they are unmoved by its two arms' edits.***)***
- **The `None` domain is unreachable on the request-decode path** (those variants are response/SSE-side,
  §7/§8); the `.unwrap_or(400)` fallback in `decode_error_response` stays defensive only.
- **The mode rule is not a transport outcome.** An unrecognized `mode` is a
  `StoreError::ValidationError` ⇒ 400 `validation_error` (§4.5), **never** a transport code and
  **never** a 422.
- **A non-object payload was a U2-TIME change — now LANDED (F13; annotated by the post-greens doc-review,
  2026-09-16).** **Current tree (U2 landed, 2026-09-17):** the shared query decoder's object check
  (`as_object().ok_or(InvalidEnvelope(…))`, `src/wire/query.rs:83-87`) rejects a non-object `payload` as
  **`Transport(InvalidEnvelope(_))`** ⇒ 400 **`invalid_envelope`** — the single code `P-IM-4`/F9 pins. The
  paragraph below is the **pre-U2** record it supersedes: before U2, `Envelope::from_json` accepted **any**
  payload `Value` for the `payload` key
  (`src/wire/envelope.rs:65-68` — it only requires the key's presence), so on the query path a
  `"payload": 5` / `"payload": []` envelope reaches the handler, `payload.get("query")` misses, and the
  outcome is `query = ""` ⇒ **400 `validation_error`** (a `StoreError`, §11-mapped) — *not* a transport
  code, and on a not-READY engine the READY gate never runs because validation fails first. The
  **`invalid_json`/`invalid_envelope`** rendering of a non-object payload was therefore **U2-time** (and is now
  landed, see the annotation at the head of this bullet): U2's
  shared query decoder adds the object check (`as_object().ok_or(InvalidEnvelope(…))`, mirroring
  `decode_crud_request`'s CRUD rule at `src/wire/crud.rs:311-313`), and only then does the transport
  code apply. `p2` §5.3's fail-state table marks this row **U2-time** for the same reason. **Status-only
  note:** the HTTP *status* is 400 both before and after (the pre-U2 `validation_error` and the landed
  `invalid_envelope` are both 400), so no test can pin the switch by status alone — the **code** is what
  changes.

**Worked examples (byte-pinned; both bodies were U2-time and have **LANDED** — `decode_error_response`,
`src/bin/gnosis_server.rs:62-75`, landed post-U2; **the `:61-74` spelling this header carried is stale — the
U3 landing shifted the fn's opening brace to `:62`**; pre-U2 the status was right and the body was plain text).**

```
HTTP/1.1 422 Unprocessable Entity
content-type: application/json

{"code":"unknown_method","message":"bogus"}
```

```
HTTP/1.1 400 Bad Request
content-type: application/json

{"code":"unsupported_schema_version","message":"unsupported schemaVersion: 99"}
```

---

## 8. `sse.rs` — single-event SSE

```rust
pub enum SseEventType { Result, Done, Error }

pub fn event_type(chunk: &RagChunk) -> SseEventType;  // Result/Done/Error
pub fn encode_event(chunk: &RagChunk) -> String;      // §4.4 framing; data = canonical chunk JSON
pub fn decode_event(frame: &str) -> Result<RagChunk, DecodeError>;
```

**Contract rules:**
- `encode_event` emits exactly one event: `event: <type>\ndata: <json>\n\n`.
- `decode_event(&encode_event(c)) == Ok(c)` for all three variant classes
  (round-trip). On decode: `InvalidEnvelope` for a frame with no `event:`/`data:`
  lines or trailing non-blank content; `InvalidJson` for an unparseable `data:`;
  `EventTypeMismatch` when `event:` != data `"type"`; result bodies route through
  decode-then-validate.
- **Single-shot honesty:** F2 emits at most one data-carrying event then a
  `done` (or `error` then `done`). No multi-chunk/incremental framing, no
  continuation lines.

---

## 9. `status.rs` — health

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")] // wire keys: schemaVersion / idFormat / lastError
pub struct HealthReport {
    pub schema_version: u32,      // CURRENT_SCHEMA_VERSION
    pub id_format: String,        // ID_FORMAT_OPAQUE_STRING_V1
    pub state: EngineState,       // reused store enum (Serialize) → PascalCase ("Ready"/"Degraded")
    pub version: String,
    pub subsystems: EngineSubsystems, // store/graph/lexical/vector/embedding/reranker (Serialize)
    pub last_error: Option<String>,
}

pub fn health(status: &EngineStatus) -> HealthReport;
```

Like the `Envelope`, the `HealthReport` struct keeps **snake_case Rust fields** and a
`#[serde(rename_all = "camelCase")]` attribute, so it serializes
`schemaVersion`/`idFormat`/`lastError` on the wire (consistent with the envelope).
It **maps** `EngineStatus` field-by-field into its own shape (it does **not** embed
the raw `EngineStatus`), so the emitted `state` value is the real serde output of the
reused `EngineState` enum — PascalCase `"Ready"`/`"Starting"`/`"Degraded"`/
`"Unavailable"`.

**Contract rules:**
- Pure, deterministic function of `EngineStatus` (no hidden state, no I/O): equal
  `EngineStatus` → equal `HealthReport` (the P-SM-3 row of the register).
- Maps `status.state`, `status.version`, `status.subsystems`, and
  `status.last_error` verbatim (`state` emits the PascalCase `EngineState` value).
  The `subsystems` inner flags keep their snake_case single-word field names
  (`store`, `graph`, `lexical`, `vector`, `embedding`, `reranker`) — unchanged by the
  top-level rename.
- `last_error` is `Some` exactly when `status.last_error` is `Some` (the §4.6.1
  `getEngineStatus` impl populates it only in `DEGRADED` state; the report is a
  faithful projection and does **not** invent a `last_error`).

### 9.1 Subsystem-flag capability semantics (U1-pinned; **U3 LANDED-GREEN 2026-09-17**; the boot index build is **U5**'s)

**Authority.** gate-1 **ruling 4**; decision **`SUBSYSTEM-FLAG-CAPABILITY-SEMANTICS`** (ACTIVE);
`docs/specs/p2-gnosis-server.md` §5.8 is the server-side counterpart.

**The semantics (pinned).** An `EngineSubsystems` flag means:

> **"this subsystem's full query-time capability is wired and functional for the current store"**

— **not** "a provider exists". The flag is a claim about the *query path*, not about the presence of a
seam.

**Under that definition the pre-U3 code was wrong.** The six flags were hard-coded `true` at
construction (`src/store/mod.rs:1718-1725` — the LEGACY literal, under its U3 comment block `:1714-1717`,
**dead value after U3**; the pre-U3 citation was `:1710-1717` and the `:1714-1725` spelling this section
carried after the U3 landing is stale, `p2` §5.8):

| flag | honest today? | evidence |
| --- | --- | --- |
| `store` | **yes** | the sharded store is the engine |
| `graph` | **yes** | the graph/nodes/edges surface is implemented |
| `lexical` | **yes** | a **live shard-scan BM25** leg — no prebuilt index is needed (`lexical_rank`, `src/store/mod.rs:4852`; `bm25_search`, `:4261-4274` — the pre-U3 citations were `:4815`, `:4224-4234`) |
| `vector` | **NO (as emitted pre-U3)** | the boot path swaps in `DerivedIndexes::default()`, leaving `vectors: None` (`src/bin/gnosis_server.rs:390-404`, landed; the pre-U3 citation was `:385`, post-U2 `:329` ***(REMAND ROUND 12, 2026-09-22 — BOTH `src/` CITATIONS IN THIS ROW ARE RE-MEASURED AND RE-POINTED, CLAUSE-NAME-FIRST, because U4's landing and U5's boot build moved them: the boot's **`DerivedIndexes::default()`** composition site is **`src/bin/gnosis_server.rs:842`** (its **composed snapshot** — the five-line `DerivedIndexes { … }` block U5 added — is `:868`; the failed build's `built.ok().flatten()` fold is at `:867`), and the **read-time derivation** of the flags is `src/store/mod.rs`'s **`get_engine_status`** (`:4615`), whose `EngineSubsystems { … }` projection begins at **`:4626`**. The `:390-404`/`:4213` spellings (and the pre-U3 `:385`, post-U2 `:329`) are **pre-round-N conveniences** and are kept as their dated records. The clause names — the boot's `DerivedIndexes::default()` composition and `get_engine_status`'s read-time derivation — are the anchors and the numbers are the conveniences.***)***) ⇒ `mode=vector` cannot work until **U5**'s boot index build (`vector` is now derived honestly at read time, `src/store/mod.rs:4213` ***(REMAND ROUND 12, 2026-09-22 — re-pointed as above: the read-time derivation site is `get_engine_status` at **`src/store/mod.rs:4615`** (its `EngineSubsystems` projection `:4626`); `:4213` is a pre-round-N convenience kept as the dated record.***)***). **(U5 note, 2026-09-22 — ADDITIVE; the pre-U5 text above stands as the record.)** **U5 AUTHORIZED, its spec gate landed, and the unit is LANDED-GREEN (2026-09-22 — gate 8: see the §U5 status note at the top of this file for the verified figures and the `file:line` of the build, the boot wiring and the reconciled derivation-site comment)** (`docs/specs/p2-gnosis-server.md` **§9.5.5**, 8 typed rows `P-IM-10`…`P-IM-15`/`P-SM-7`/`P-TP-5`): the boot **builds** the index when the provider probe was `Reachable` — over the store's whole node corpus, `FieldType::Full` only, and **an empty store still yields `Some(VectorIndex{})`** ⇒ **`vector: true`** — while `Absent`/`Unreachable` builds **no** index (`vectors: None` ⇒ `vector: false`). The flag's **predicate is unchanged** (`snapshot().vectors.is_some()`); U5 changes only *what the boot puts in the snapshot*. The V-8/V-8.x literals that project this row's value are named in §12 below and move in the **same unit**. ***(U6 note, 2026-09-22 — ADDITIVE; every clause above stands as the record, and no value in this section moves.)*** **After U6 the `vector` flag is governed by the FRESHNESS PREDICATE, not by index presence: the index must be PRESENT *and* FRESH — `snapshot.vectors.is_some() && snapshot.epoch == store.epoch()`** (`docs/specs/p2-gnosis-server.md` §9.5.6, the unit's single authority; its `P-IM-16`/`P-IM-17` rows and the four consultation sites). So a **stale** index (the snapshot's `epoch` differs from the store's — the ordinary case after a post-boot mutation, since `snapshot.epoch` is stamped at composition and `store.epoch()` advances per committed entry) and an **absent** index (`vectors: None`) both read **`false`**, and the refusal is **loud**: a `mode=vector` read on a `READY` store is the existing **FS-14 class** — `StoreError::VectorIndexUnavailable` ⇒ **503 `vector_index_unavailable`** (`docs/specs/p2-gnosis-server.md` §10's `POST /rag/query` row, §11's map) — **never a 200 carrying the stale index's hits**, and **no new flag, route, wire code, variant or §11 row is added** (U6 adds none of these; the §11 map's only movement on this path is D-D1's unrelated 22nd row). The `hybrid` leg consults the same predicate with the refuse suppressed (its vector leg degrades to empty, `Ok`). U5's clause above therefore stays true of the **fresh** case, which is exactly the case U5's boot produces: **this note supersedes the "predicate is unchanged" reading of `vector` for any store whose snapshot has moved on since it was composed**, and it adds **no** §11 row for this section's own contract — the `21 ⇒ 22` movement recorded elsewhere in this file belongs to the durability fold, not to U6.*** |
| `embedding` | **NO (as emitted pre-U3)** | the flag was hard-coded `true` and the server's boot path **never** called `set_subsystems` (`src/store/mod.rs:1868-1876` — write-only and **observationally inert** after U3; the pre-U3 citation was `:1862-1863`), so a **DEGRADED** boot (provider unreachable, `src/bin/gnosis_server.rs:391-408`, landed; the pre-U3 citation was `:390-391`, post-U2 `:334-336`) reported `embedding:true` — a false claim. **U3 derived it from the wired provider (LANDED 2026-09-17, `src/store/mod.rs:4217`); the *state* was already honest (`READY`/`DEGRADED` track provider availability)** |
| `reranker` | **NO** | **no reranker implementation exists anywhere in `src/`** — a pure false claim |

**The additive amendment (permitted ONLY here — and scoped to `HealthReport`, F7).** To express the
"capability wired vs index built" distinction for `vector`/`reranker`, an **additive** change to this §9
status surface is permitted — **a new field on `HealthReport`**
(`src/wire/status.rs:14-21`, F2's **own wire type**) or **a documented value convention within the
existing six booleans** — **provided** it is (a) additive (no existing field removed or re-typed),
(b) consistent with the `HealthReport` camelCase top-level convention, and (c) landed **together with**
the V-8 golden update. Any such change is **F2-amendment-only**; U1 pins the *semantics*, **not** a
specific new field (nothing is invented here).

**`EngineSubsystems` is FROZEN — the additive signal MUST NOT land there (F7; supersedes the broader
pre-remand framing).** `EngineSubsystems` is a **canonical §4.6.1 store type**
(`docs/specs/gnosis.md:874` — `subsystems: {store, graph, lexical, vector, embedding, reranker}`;
`src/store/mod.rs:568-575`), not an F2-owned wire type. Adding a field to it is therefore **not**
"F2-amendment-only": it would be a change to the canonical contract **and** it would break every
`EngineSubsystems { … }` struct literal — **twenty-three** of them across `tests/` (***REMAND-2 SHOULD-FIX 6, 2026-09-22 — re-counted by `EngineSubsystems *\{` sweep this pass: the pre-remand "twenty-five" was wrong; its enumeration double-counted `tests/wire_conformance.rs` and cited two `tests/rag_query_integration.rs` literals that do not exist (that file has **zero** `EngineSubsystems` occurrences). The per-file, per-line enumeration below is the single published figure and `docs/specs/p2-gnosis-server.md` §5.8 carries the same count.***):
`tests/wire_conformance.rs` **5** (`:698`, `:714`, `:727`, `:770`, `:1266` — the helper's return-type-only mention at `:1180` is **not** a literal, and no `derived_read`-body literal exists); `tests/props_wire.rs` **5** (`:282`, `:689`, `:697`, `:705`, `:713` — `:282` is a literal inside `fn all_true_subsystems()`'s body, whose **signature** is `:281`); `tests/props_gnosis_server.rs` **10** (`:4231`, `:4253`, `:4591`, `:4599`, `:5000`, `:5497`, `:5505`, `:5513`, `:5522`, `:5572` — the pre-remand `:4229`/`:4251`/`:4589`/`:4597`/`:4998`/`:5495`/`:5503`/`:5511`/`:5520`/`:5570` spelling of this list was 1–2 lines stale); `tests/blind_u3_status_honesty_greens.rs` **3** (`:164`, `:916`, `:1074`); `tests/rag_query_integration.rs` **0** (**no** `EngineSubsystems` occurrence at all — the pre-remand `:1649`/`:1668` pair were phantom anchors). **N6 — corrected count/citation:** the
pre-remand text said **ten** and cited `tests/props_wire.rs:282` as a signature (it is a literal — the
**signature** is at `:281`), and the current count is **twenty-three** (5 + 5 + 10 + 3 + 0) — **the "nineteen" this F7 note and §9.1's
unit-split paragraph carried after U3 was an under-count** (it omitted the blind set), and the
**"twenty-five" carried before this remand was an over-count** (it invented the two
`rag_query_integration` literals and split `wire_conformance`'s helper mention from its count). The pre-U3 citations
`tests/wire_conformance.rs:690`/`:733`/`:1044` have themselves drifted to `:698-706`/`:714-722`/`:1086`
(fixture literals) under the U3 insertions, while the pre-U3 `tests/props_wire.rs:689`/`:697`/`:705`/`:713` are
unchanged. The frozen-type conclusion is
unaffected. **Pinned: `EngineSubsystems` MUST NOT gain,
lose, or re-type any field** in U1, U3, U5 or any other unit of this workstream; its **type** is frozen
exactly as `HealthReport`'s top-level convention is. **U3's blast radius is therefore `HealthReport` +
`src/wire/status.rs` + the V-8 golden literals only** (a new `HealthReport` field, if U3 wants one,
appears in the V-8.x literals **in the same unit**, and is additive for the consumer).

**Register relationship (pinned; no row added in U1).** The row that pins the status projection is
**`P-SM-3`** of the F2 register — **`docs/specs/7-2-wire-property-register.md:51`** (F17(iii): the
pre-remand citation `:51-52` *spanned* the row, and line `:52` is **`P-TP-1`**, not `P-SM-3` — so the
pinned row is `:51` alone) — and it is
**unchanged** by U1 — it pins `health` as a **deterministic, faithful pure projection** of
`EngineStatus` (equal input ⇒ equal report; `last_error` mirrored). Faithfulness is satisfied whatever
the flag *values* are, **and is unaffected by an additive `HealthReport` field**: `health` stays a
faithful projection of whatever `EngineStatus` supplies (`P-SM-3`'s element-wise equality already
tolerates an added field, because both sides are produced by the same `health` call). The truth of a
flag is an obligation on whoever **produces** `EngineStatus` (§4.6.1), i.e. on **U3's** derivation —
not on `health`'s projection. The new invariant U1 does *not* add is therefore **owed by U3** ("a flag
is `true` iff that subsystem's full query-time capability is wired and functional for the current
store"; `docs/specs/p2-gnosis-server.md` §11's register notes name it). **Zero new rows land in U1.** ***DISCHARGED
by U3 (2026-09-17):*** the derivation is landed in `get_engine_status` (`src/store/mod.rs:4193-4232`), the row
that carries the invariant is `p2` §9.5.2's `P-IM-7` (with `P-IM-8`/`P-IM-9`/`P-SM-5`/`P-SM-6`), and all five
rows are **HELD** (127 executed ≤ 400) — so nothing on this line remains owed.

**U3's rows are now AUTHORED — in `p2` §9.5.2, not in this file (2026-09-16 update; `P-SM-3` untouched;
row ids renumbered by the register remand, see below).**
U3 is **authorized** — and **has since LANDED-GREEN** (§U3 status note at the head of this file; the
preamble above stands as the 2026-09-16 authorization record) — and its typed register is authored as
**`docs/specs/p2-gnosis-server.md` §9.5.2** — `P-IM-7` (flag truth under capability semantics),
`P-IM-8` (embedding-flag honesty in the DEGRADED/absent-provider case), `P-IM-9` (boot-flag honesty),
`P-SM-5` (status read purity), `P-SM-6` (`HealthReport` faithfulness — and, since the register remand's
**F12**, the **frozen six-flag shape** is asserted at the **conformance layer**
(`health_report_shape_frozen` in `tests/wire_conformance.rs`, `:1263` — **LANDED with U3**, 2026-09-17), not by a property row, because a frozen-type
criterion is not falsifiable by a generator; **no additive `HealthReport` field lands in U3**, so this
sub-section's F7 additive permission stays unused — **U3 has since landed and the permission is still
unused** — `HealthReport` keeps exactly `{schemaVersion, idFormat, state, version, subsystems, lastError}`,
`src/wire/status.rs:14-21`). **They are deliberately NOT added to this
file's register**: `docs/specs/7-2-wire-property-register.md` is the **F2 unit's** register (its header
scopes it to `src/wire/` and its executed layer is `tests/props_wire.rs`), so U3 rows there would expand
the **F2** unit's property layer; the repo's per-unit row namespaces make that the wrong home. This
file's `P-SM-3` row is **not** modified, superseded or re-scoped — U3's rows quantify over flag **values**
and the flag **shape**, `P-SM-3` over the projection's determinism/faithfulness, and the two are
complementary. The same applies to U2: its rows land in **`p2` §9.5.1**, and `§12`'s V-8.1/V-8.2 golden
literals (this file) are edited **in the same unit as U3's flag change**, never as a property row.

**Register remand (2026-09-16) — the U3 row ids were renumbered (F1), and this note is the cross-reference
that moved with them.** The register reviewer found that `p2` §9.5 is a **continuation of the p2 register
numbering**, so U3's original `P-IM-5`/`P-IM-6` collided with U2's rows **in the same file** (and, because
the execution plan derives each row's seed tag from the id's bytes, both mapped to the tag `PIM5` while the
plan listed nine tags for ten rows). The ruling: U3's three IM rows were **renumbered continuing after the
highest p2 IM id** — `P-IM-5` ⇒ **`P-IM-7`** (flag truth under capability semantics), `P-IM-6` ⇒
**`P-IM-8`** (embedding-flag honesty), `P-IM-7` ⇒ **`P-IM-9`** (boot-flag honesty) — with `P-SM-5`/`P-SM-6`
unchanged (they never collided) and **no id reused for a different claim**. The full disposition
(F1–F16) is in `p2` §9.5.3.1. Two U3 rows also gained a **named non-row layer** in that remand: the
frozen-flag **shape** (F12, the conformance assertion above) and the boot's **provider-reachable** live
outcome (F11, the live-scenario battery), while U3's flag derivation itself is now pinned as a **read-time
projection inside `get_engine_status`** (F16) — which is why the boot keeps its flag obligation at zero.
**Cross-file look-alikes remain untouched:** this repo's other registers (F2's own `P-IM-4`/`P-SM-4`,
`4-3-facts-property-register.md`'s `P-SM-4`/`P-SM-5`) are different units in different files.

**No new status surface.** `GET /engine/status` remains the **single** status surface, always **200**,
and **no new endpoint** is added for capabilities or index state.

**Unit split (pinned — U3 LANDED 2026-09-17, U5 still owed).** The flag **code** change lands in **U3** (`reranker: false`; `vector: false`
until U5; both derived from real state — **now landed**: the derivation is `src/store/mod.rs:4193-4232` and
`src/lib.rs:69-110`), the **boot vector-index build** in **U5**, and the **V-8 golden
literal edit lands in the same unit as the flag change** (U3 — **landed**, `tests/wire_conformance.rs:1061-1112`) — see §12's **V-8.1/V-8.2** for the
amended literals and §12's transient-divergence note (now resolved). **U3's blast radius (F7, restated where the
split lives):** `src/wire/status.rs` (`HealthReport` — including any additive capability-vs-index field
it chooses to add; **U3 added none**), the flag **derivation** in `src/store/mod.rs`'s status producer, the **V-8.x**
golden literals + their fixture helpers in `tests/wire_conformance.rs`, and the §9.1/§12 text — **and
nothing in the canonical `EngineSubsystems` type** (`docs/specs/gnosis.md:874`), which is frozen (see
the F7 rule above: it MUST NOT gain, lose or re-type a field, or **twenty-three** `tests/` struct literals break —
(*REMAND-2 SHOULD-FIX 6, 2026-09-22: the "twenty-five" this paragraph carried, and the "nine → sixteen added"
composition behind it, are superseded — the current figure is **23** with the per-file enumeration published
in §9.1's F7 note above (which is also `docs/specs/p2-gnosis-server.md` §5.8's figure); the "nineteen" this
paragraph previously noted as an under-count is likewise historical. No U5 literal is added by the boot
build — U5 adds no `EngineSubsystems` construction — so the figure is 23 before and after U5.*)

---

## 10. `envelope.rs` — helpers (recap of §4.1)

`Envelope` is `Serialize`/`Deserialize` (the TestWriter round-trips it through
`serde_json::to_string`/`from_str` or via `to_json`/`from_json`). `to_json` never
fails for our payload types; `from_json` returns `DecodeError::InvalidJson` on a
parse error and `DecodeError::InvalidEnvelope` when any of the three required
top-level fields are absent or wrongly typed. `from_json` does **not** itself
validate `schema_version`/`id_format` against the constants (that is a
`decode_chunk`/transport concern); unknown values surface as
`UnsupportedSchemaVersion`/`UnknownIdFormat` at the decode step.

---

## 11. Documented HTTP-status map (reference-only — rendered by the shell unit, not built here)

This is a **documentation table for the Astrographer shell unit**, which owns the
HTTP transport + status rendering. F2 ships **no** HTTP code and **no** status
rendering; the mapping is frozen here so the shell (and a TestWriter's conformance
assertions, where relevant) implements it identically. `ConflictError` = **409**
is **mandated** (FS-4, `docs/specs/gnosis.md` §4.1.4).

**(U1): the map stays exactly 21 rows / no new wire codes.** ***(REMAND ROUND 13, 2026-09-22 — THIS COUNT CLASS IS MARKED INLINE HERE so the sentence cannot be read as live: `21` is the count as U1 pinned it, and the in-force map is **22 rows** after the Q5/Q2 fold (`PersistenceUnavailable` ⇒ 503 `persistence_unavailable`, `docs/specs/durable-store-spec.md` §2.14) — the same dated `21 ⇒ 22` marker the rest of this file carries on its count sites. **The "no new wire codes" rule stands for every outcome OTHER than that one row**; the fold's row is the single permitted growth, and the pre-fold `21` is kept verbatim above as the dated record.)*** This table is **unchanged** by U1 and by
every remaining unit of the GR-1..GR-9 workstream: no `StoreError` variant is added, no row is added,
and no code is renamed. In particular **no `stale_revision`** (the revisioned projection is refused —
§4.6) and **no `decode_failed`** (a request-decode failure is the NEW-2 **transport-level** outcome —
400/422, never 502, never a row here; §7.1).

**⚠️ DECISION FOLD (2026-09-22) — THE MAP NOW HAS 22 ROWS, and this is its ONE deliberate growth.** The user's
durability Q2 answer chose a **dedicated failed-commit outcome** (the ACTIVE decision
`ENGINE-COMMIT-FAILURE-OUTCOME (§11's FIRST GROWTH: a 22nd row)`; the source contract is
`docs/specs/durable-store-spec.md` §2.14, whose item (b) is this amendment and whose items (a)/(c)–(l) are the rest of
the same-unit set). **The rule above is therefore amended for exactly one row and is still true of every other
outcome:** the map is **22** rows, no **other** row is added, no code is renamed or remapped, **no `stale_revision`**
and **no `decode_failed`** are added, and the enum is **22** variants (`PersistenceUnavailable` is the new one, and it
**is** producible — a durable write failure — so `RESERVED-ERRVARIANTS-DISCIPLINE` is satisfied rather than waived).
**The pre-fold sentence above stands as the dated record of the 21-row state** (its *"exactly 21 rows / no new wire
codes"* reading is true of the map **as it was authored**, and the fold's one row is the only exception). *Status line
(unchanged in force): since P2 landed, the **engine** renders this map (`server_status`, `src/server.rs:18-44`;
`docs/specs/p2-gnosis-server.md` §7.1) and the shell consumes it; the table's frozen contents are what both sides must
agree on. The **which-variant-fires** ruling for the retrieval surface is §16.*

| wire code | `StoreError` | documented HTTP status | rationalization |
| --- | --- | --- | --- |
| `"not_found"` | `DocumentNotFound` | 404 | FS-1 |
| `"wiki_not_found"` | `WikiNotFound` | 404 | FS-2 |
| `"validation_error"` | `ValidationError` | 400 | FS-3 |
| `"conflict"` | `ConflictError` | **409** | FS-4 (mandated) |
| `"doc_in_use"` | `DocumentInUse` | 409 | FS-5 (referential delete conflict) |
| `"invalid_state"` | `InvalidState` | 409 | FS-6 (state-transition conflict) |
| `"unresolved_reference"` | `UnresolvedReference` | 422 | FS-7 (publish gate, unprocessable) |
| `"engine_unavailable"` | `EngineUnavailable` | 503 | FS-8 |
| `"engine_error"` | `EngineError` | 502 | FS-9 (upstream produced malformed result) |
| `"trace_unavailable"` | `TraceUnavailable` | 502 | FS-10 |
| `"hop_limit_exceeded"` | `HopLimitExceeded` | 422 | FS-11 |
| `"cycle_detected"` | `CycleDetected` | 409 | FS-12 |
| `"embedding_unavailable"` | `EmbeddingUnavailable` | 503 | FS-13 |
| `"vector_index_unavailable"` | `VectorIndexUnavailable` | 503 | FS-14 |
| `"lexical_index_unavailable"` | `LexicalIndexUnavailable` | 503 | FS-15 |
| `"reranker_unavailable"` | `RerankerUnavailable` | 503 | FS-16 |
| `"compression_failed"` | `CompressionFailed` | 500 | FS-17 |
| `"hyde_generation_failed"` | `HyDEGenerationFailed` | 500 | FS-18 |
| `"multi_query_expansion_failed"` | `MultiQueryExpansionFailed` | 500 | FS-19 |
| `"community_not_found"` | `CommunityNotFound` | 404 | FS-25 |
| `"sub_task_dag_failed"` | `SubTaskDagFailed` | 500 | FS-26 |
| `"persistence_unavailable"` | `PersistenceUnavailable` | **503** | **the durable write failed: the commit did NOT land, the previous revision is intact, and the outcome is SAFE-TO-RETRY** (the fold's 22nd row — rationalization from `docs/specs/durable-store-spec.md` §2.14, **not** an `FS-n`: the canonical taxonomy read this pass **ends at FS-26**, and the upstream ask to add a matching fail-state entry is that spec's §5.5 item 5) |
| `"embedding_dimension_mismatch"` | `EmbeddingDimensionMismatch { stored, provider }` | **503** | **D-41 (2026-12-14): the persisted store's vector width does not match the provider's** — the provider answered a well-formed vector of another width (the store's ANN index was created at `stored`; the provider returns `provider`). Both widths ride the error frame's `message` ("embedding dimension mismatch: stored vector width 16, provider width 768"); distinct from FS-13's unreachable/refusing provider, which keeps `embedding_unavailable`. Rationalization: the width law (R-1) of `docs/specs/provider-capability-spec.md`; the status side is the fourth fixed `lastError` literal (below) |
| `"fact_not_found"` | `FactNotFound` | 404 | **ER-01 E1 (2026-12-16): the served fact read's unknown `factKey`** (`GET /wikis/:id/facts/:fact_key`). Distinct from `not_found` so a consumer can tell an unknown fact from an unknown document (the D-41 diagnosability argument); the **in-process** `getFact` keeps its canonical `DocumentNotFound` record, so only the wire projection translates it. No other path produces this variant. |

**The 22nd row's meaning, pinned so the table is not read as a bare code (from the source contract, §2.14 clause 5):**
**(i) a 503 `persistence_unavailable` on a mutating request means NOTHING LANDED** — the previous revision is intact,
`epoch()`/`journal_len()` did not move, no `revision` moved, no sidecar was touched; **the consumer MAY retry the same
request at the same `base_revision`, and the retry must not answer `ConflictError`** (the dedicated outcome exists
precisely to make *"safe to retry"* a **discriminated** claim rather than a guess). **(ii) Unlike `engine_error`/502,
it does NOT mean *"an upstream produced a malformed result"*** — that is the 502 class's meaning (FS-9), and the Q2
answer exists to separate the two. **(iii) It MUST NOT be used for an AMBIGUOUS/unknown-outcome case** — where the
response never arrived or the transport died after the write may have landed, the honest rendering is *"outcome
unknown"* (a transport/timeout condition with **no §11 row**), and the caller resolves it with the **commit token**
(ACTIVE decision `ENGINE-COMMIT-TOKEN`; `docs/specs/durable-store-spec.md` §2.13/§2.14), **never** by assuming a retry
is safe. **(iv) The status is 503 and not 502 by the same role split:** 503 is the *"cannot serve this right now"*
availability class (FS-8, FS-13…FS-16), 502 is the *"upstream produced a malformed result"* class (FS-9, FS-10) —
**and this is an availability condition of the durable write path, not a malformed upstream result.** **(v) Disjointness
is preserved:** `"persistence_unavailable"` is pairwise distinct from all 21 pre-existing codes and from the five
transport decode codes (`docs/specs/p2-gnosis-server.md` §5.5), so §5.5's disjointness row is **re-read at 22** and
stays true.

**⚠️ DECISION FOLD, SECOND GROWTH (2026-12-14) — D-41 appends the map's 23rd row.** The consumer's engine-side report
**D-41** measured a false cause: a persisted-vector **dimension mismatch** (a durable store created at width 16,
reopened against a provider measuring 768) rendered as *"the configured embedding provider is unreachable"* because
`check_provider_vector` returned `EmbeddingUnavailable` and U14's runtime latch turns that variant into the
unreachable sentence — so an operator re-provisions providers/stores blindly. The fix names the outcome and keeps the
two causes apart: **`EmbeddingDimensionMismatch { stored, provider }` ⇒ 503
`"embedding_dimension_mismatch"`**, both widths in the `message`, while `EmbeddingUnavailable` stays the
genuinely-unreachable/refusing (and R-2-unusable) class. The map is therefore **23 rows**, `code_table()` is **23**
and the enum is **23 variants** (22 unit + `ValidationError(String)`); the reverse lookup reconstructs the new
variant from its canonical message (the frame shape is unchanged). The `22`-row sentence above is the dated record of
the fold's own state. **Status side:** the fourth fixed `lastError` literal
`"the store's vector width does not match the provider's"` (precedence: invalid ontology > width mismatch >
unusable > unreachable), `vector:false`, `embedding:true`, `state:"Degraded"`; a matching-width store/provider still
reads `Ready`. **V-8's body keys do not move** (§12).

**⚠️ THIRD GROWTH (2026-12-16) — ER-01 E1 appends the map's 24th row.** The fact
read surface (`GET /wikis/:id/facts` and `GET /wikis/:id/facts/:fact_key`,
`docs/specs/er-01-fact-read-surface-review.md` §11) exposes an unknown `factKey`
as the distinct **`FactNotFound` ⇒ 404 `"fact_not_found"`** instead of folding it
into `DocumentNotFound` (wire code **`not_found`**; the earlier prose spelling
`document_not_found` is **not** a code — L4 correction, 2026-12-18). The variant
is a **unit** variant, so the enum's
data-bearing set stays the two (`ValidationError(String)` and
`EmbeddingDimensionMismatch { stored, provider }`); the map is now **24 rows**,
`code_table()` is **24**, `wire_code()`/`from_wire()` are bijective over the **23
unit variants** plus `validation_error`-with-a-message, and `server_status()` is
total over all 24. The in-process `PortStore::get_fact` keeps the canonical
`DocumentNotFound` record (the review's documented divergence); the wire
projection translates that one variant. No `/changes` frame, no fact writer and
no `ENGINE_ENDPOINTS` move accompanies the row. The `23`-row sentences above are
the D-41-era dated record.

---

## 12. Golden conformance vectors

***(U6 note, 2026-09-22 — ADDITIVE.)*** **U6's contract adds NO new golden vector.** The unit
(`docs/specs/p2-gnosis-server.md` §9.5.6) changes the `vector` flag's **predicate** (presence **and**
freshness — `docs/specs/engine-wire-contract.md` §9.1's U6 note) and adds the authorized provider-timeout
knob `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS`, so a writer might expect a new literal here: there is **none**, and
the reason matters. The **V-8.x literals are unmoved** — V-8.1's `"vector":true` (its U5 landing) and V-8.2's
`vector:false`/`embedding:false` mask still describe exactly the states this file's producers feed them
(epoch-aligned fixtures and index-free degraded boots, `p2` §9.5.6's same-unit move table), and U6's new
stale-index state is asserted **lib-level and live**, not by a byte-exact health literal. **The knob is not a
wire value at all:** it is a **boot-time process configuration** whose only observable wire consequence is the
**existing** outcomes (a probe timeout ⇒ `Degraded`/`embedding:false` ⇒ V-8.2's mask; a request timeout ⇒
FS-13 `embedding_unavailable` ⇒ 503), so no golden vector, key, code or status is added and **the frozen
`EngineSubsystems` six-`bool` shape and `HealthReport`'s six top-level keys are untouched** (F7).

Exact bytes/JSON a conforming implementation (the engine F2 codecs and the later
shell) must reproduce. All envelopes use `schemaVersion:1`,
`idFormat:"opaque-string-v1"`.

**V-1 — `encode_chunk(&RagChunk::Done)`:**
```
{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"type":"done"}}
```

**V-2 — `encode_chunk(&RagChunk::Error(StoreError::ConflictError))`:**
```
{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"type":"error","code":"conflict","message":"optimistic-concurrency conflict: stale base revision"}}
```

**V-3 — `encode_chunk(&RagChunk::Error(StoreError::ValidationError("empty query".into())))`:**
```
{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"type":"error","code":"validation_error","message":"empty query"}}
```
(`"message"` carries the variant's detail; the code stays `"validation_error"`.)

**V-4 — `encode_error(&StoreError::WikiNotFound)` (standalone non-chunk codec):**
```
{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"code":"wiki_not_found","message":"wiki not found"}}
```

**V-5 — `encode_result(r)` for a minimal flat `RagResult`**
(`query:"q"`, one item, `engine:"gnosis"`, flat `TraceDescriptor` trace). This is the
**exact** byte output of `serde_json::to_string` on the frozen `RagResult`/
`RagResultItem`/`TraceDescriptor`/`Source`/`QueryMode` values below: snake_case keys,
PascalCase enum values, external-tagged `RagTrace`, id newtypes as bare strings,
`null` for absent `parent`/`stale`/`blocked_by`:
```
{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"query":"q","results":[{"document_id":"d1","node_id":"n1","score":0.9,"snippet":"s","source":"Local","parent":null,"stale":null}],"engine":"gnosis","citations":[["d1","n1"]],"trace":{"Flat":{"mode":"Flat","engine":"gnosis","top_k":10,"source":"Local"}},"blocked_by":null}}
```
(`blocked_by` is `null` when absent — the field is `#[serde(default)]`, which only
defaults **deserialization**; the field is always **serialized**.)

**V-6 — the three SSE event frames** (from `encode_event`):
- `RagChunk::Done`:
  ```
  event: done
  data: {"type":"done"}
  <blank line>
  ```
- `RagChunk::Error(ValidationError("empty query".into()))`:
  ```
  event: error
  data: {"type":"error","code":"validation_error","message":"empty query"}
  <blank line>
  ```
- `RagChunk::Result(r)` (the §12 V-5 result): `event: result` + `data: {"type":"result","result":{…V-5 payload body…}}`.

**V-7 — three representative `wire_code` samples:** `DocumentNotFound`→`"not_found"`,
`ConflictError`→`"conflict"`, `EngineUnavailable`→`"engine_unavailable"`.

**V-8 — health reports** (canonical `HealthReport` JSON — camelCase top-level per §9, `state` the real PascalCase `EngineState`; `subsystems` flags single-word, unchanged):
- Ready engine (`EngineStatus{state:Ready, version:"…", subsystems:all-true, last_error:None}`):
  ```
  {"schemaVersion":1,"idFormat":"opaque-string-v1","state":"Ready","version":"…","subsystems":{"store":true,"graph":true,"lexical":true,"vector":true,"embedding":true,"reranker":true},"lastError":null}
  ```
- Degraded engine (`state:Degraded, subsystems.embedding:false,
  last_error:Some("a non-core subsystem (embedding/reranker) is unavailable")`):
  ```
  {"schemaVersion":1,"idFormat":"opaque-string-v1","state":"Degraded","version":"…","subsystems":{"store":true,"graph":true,"lexical":true,"vector":true,"embedding":false,"reranker":true},"lastError":"a non-core subsystem (embedding/reranker) is unavailable"}
  ```

**V-8 status (U1): the literals above are the PRE-U1 masks, and two of their values are now known-false
claims.** Under §9.1's capability semantics the degraded fixture's `"vector":true` and `"reranker":true`
(and the ready fixture's `"reranker":true`) are **defects**, not contract. **U1 therefore restates the
expected literals below as the post-U3 contract.** ***LANDED: U3 (2026-09-17)*** — **the amended literals are
now the ASSERTED contract and the pre-U1 literals above are dead**: `tests/wire_conformance.rs:1061-1112`
(`v8_health_reports_exact`) asserts V-8.1's U3-stage variant and V-8.2 byte-exactly, and
`boot_wiring_couples_to_the_derived_read` (`:1129`) pins the producer↔literal coupling, so the two blocks
below are the live contract while the two JSON blocks above are the historical pre-U1 record. The **shape**
rules are unchanged: camelCase
top-level (`schemaVersion`/`idFormat`/`lastError`), PascalCase `state`, single-word `subsystems` flags,
and the DEGRADED `lastError` string **unchanged** (it is the store's fixed message,
`src/store/mod.rs:4226-4230`; the pre-U3 citation was `:4189-4193`; rewording it is not authorized).
***(U11 AMENDMENT, 2026-12-09 — this clause is superseded in fact: the DEGRADED
`lastError` sentence **moved** to `"the configured embedding provider is unreachable"`
(exactly as the V-8.2 amendment below records), because the old sentence blamed a
subsystem the same status projection reports as wired. The rest of this paragraph
and every other clause above stand as the record.)***

**V-8.1 — the amended READY literal** (mask: core all true, `lexical` true, `embedding` true,
`reranker` **false**, `vector` **true** once the index is built):

```
{"schemaVersion":1,"idFormat":"opaque-string-v1","state":"Ready","version":"…","subsystems":{"store":true,"graph":true,"lexical":true,"vector":true,"embedding":true,"reranker":false},"lastError":null,"durability":"durable","ontology":{"version":0,"valid":true,"counts":{"nodeTypes":0,"relationshipTypes":0,"properties":0,"constraints":0}}}
```

- `reranker:false` is **unconditional** in every reachable state (no reranker implementation exists in
  `src/`), so it is part of the U3 contract.
- `vector:true` in this literal presumes an index exists. **U3-stage variant (no boot index build yet,
  i.e. until U5 lands): the same literal with `"vector":false`** — `{"store":true,"graph":true,
  "lexical":true,"vector":false,"embedding":true,"reranker":false}`. The **U5** unit flips that one
  value to `true` **in the same unit as the boot build**, per the golden-literal discipline below.
  ***(LANDED — U5, 2026-09-22: the one-value flip is the ASSERTED contract, gate 8 re-read it this pass —
  `tests/wire_conformance.rs:1099-1112`'s `v8_health_reports_exact` asserts `"vector":true` at `:1109` with the
  post-U5 READY-mask message at `:1110-1111`, `honest_ready_subsystems()` (`:718`, its post-U5 doc comment
  `:708-717`) projects `vector: true` at `:723`, and the probe-1 input is index-bearing
  (`boot_wiring_couples_to_the_derived_read`, `:1144`/`:1208-1223`); the U3-stage paragraph above stands as the
  pre-U5 record.***

**V-8.2 — the amended DEGRADED literal** (mask: core all true, `lexical` true, `embedding` **false**,
`vector` **false** — the index is not built —, `reranker` **false**):

```
{"schemaVersion":1,"idFormat":"opaque-string-v1","state":"Degraded","version":"…","subsystems":{"store":true,"graph":true,"lexical":true,"vector":false,"embedding":false,"reranker":false},"lastError":"the configured embedding provider is unreachable","durability":"in-memory","ontology":{"version":0,"valid":true,"counts":{"nodeTypes":0,"relationshipTypes":0,"properties":0,"constraints":0}}}
```

> **U11 AMENDMENT (2026-12-09) — THE DEGRADED `lastError` LITERAL MOVED.** The
> sentence in the V-8.2 literal is now
> `"the configured embedding provider is unreachable"`; the old sentence
> `"a non-core subsystem (embedding/reranker) is unavailable"` is a **dated
> record** (it remains in the pre-U1 block above and in the historical unit
> reports). **Reason:** the only `Degraded` producer on the served path is the
> provider probe (the boot calls `set_status_degraded(true)` when a configured
> provider is unreachable), and the adapter's provider-wired read reports
> `embedding:true` in that same state, so the old sentence blamed a subsystem it
> simultaneously reported as wired (`docs/defects.md` `U5-ADV-3`, now closed).
> **What did not move:** the `Degraded` state, the capability axis
> (`embedding:true` on the provider-wired read; `false` on the
> `Absent`/`Unreachable` boot mask this literal projects), and the
> `vector:false` projection. There is **no non-provider `Degraded` branch** on
> the served path, so no generic fallback sentence was retained. The golden
> edits are `tests/wire_conformance.rs`'s V-8.2 literal and its faithful
> projection assertions; the positive `embedding:true`/`vector:false` instance is
> pinned by `tests/relate_wire.rs::status_projection_distinguishes_degraded_from_unavailable`.

> **O5 AMENDMENT (2026-12-11) — THE `ontology` KEY JOINED EVERY V-8 LITERAL.**
> `HealthReport` gains **one** additive camelCase key,
> `"ontology": {version, valid, counts:{nodeTypes, relationshipTypes, properties, constraints}}`
> (`docs/specs/ontology-surface-spec.md` §6.5; condition C-6). The projection is
> `health(status, ontology)` — the summary is an **input**, never a default — and
> an empty registry projects `{version:0, valid:true, counts:{…0}}`. The
> `HealthReport` top-level key set grows **7 → 8**; `EngineStatus` and the frozen
> six-`bool` `EngineSubsystems` are **untouched**. The three V-8 literals, the
> `health_report_shape_frozen` key set and the three live key-set assertions
> (`tests/auth_transport_conformance.rs`, `tests/props_auth.rs`,
> `tests/blind_auth_transport_greens.rs`) move in the same unit. The fixed
> `lastError` literal set grows **two → three**: `"the ontology registry is
> invalid"` joins the two provider sentences, and the status producer (not
> `health`) downgrades an invalid registry to `state:"Degraded"`. The V-8.1/V-8.2
> blocks above also carry the D-D1 `durability` key their landed form had, so
> they are the live contract again.

> **D-41 AMENDMENT (2026-12-14) — THE FOURTH `lastError` LITERAL; NO BODY KEY MOVES.**
> A persisted-store/provider vector-width mismatch adds the fixed sentence
> `"the store's vector width does not match the provider's"` (cause precedence:
> invalid ontology > width mismatch > unusable > unreachable), with
> `state:"Degraded"`, `vector:false`, `embedding:true`. The fixed-literal set grows
> **three → four** (`props_auth`'s admission list, `engine-transport-auth-spec.md`
> §2.6 and the live key/value assertions move in the same unit). **V-8's structure
> and every body key are unchanged** — no V-8.x JSON block is added or edited,
> because the mismatch instance is the existing `Degraded` shape with a different
> `lastError` value; the only literal assertion that moves is the set membership
> above (and the new live cell
> `tests/blind_provider_capability_greens.rs::l_d41_persisted_width_mismatch_is_named_not_unreachable`).

- **Reachability (pinned, no invention).** V-8 is a **codec** vector: it is the exact projection of the
  **fixture's** `EngineStatus` mask; before U3 the fixture's mask was producible only by construction/
  `set_subsystems` (`src/store/mod.rs:1868-1876` — a write-only hook after U3; the pre-U3 citation was
  `:1862-1863`). **The live boot path now produces these masks too (U3 LANDED 2026-09-17):** the boot applies
  `boot_wiring`'s `EngineState` plus its own wiring and writes **no** flag mask (`src/bin/gnosis_server.rs:378-408`
  at U3; **the post-U5 extent is `:381-437`** — gate 8, 2026-09-22),
  so a provider-reachable boot derives the **V-8.1 U3-stage** mask (`vector:false` until U5), a
  configured-but-unreachable boot derives **V-8.2** exactly (live-verified: `state:"Degraded"`,
  `embedding:false`, `vector:false`, `reranker:false`, core `true`, with the pinned `lastError`), and the
  provider-absent boot derives the same vector with `state:"Unavailable"` and `lastError:null`.
  ***(U11, 2026-12-09 — the pinned `lastError` this sentence names is now the distinct
  provider-unreachable sentence; the adapter's provider-wired read is the `embedding:true`
  instance of the same `Degraded` state and carries the same sentence. No mask, state or flag
  value moves.)*** The
  pre-U3 statement — "the live boot path does **not** produce this mask yet; it hard-codes all six flags `true`
  (`:1718-1725`, the literal; the pre-U3 citation `:1710-1717`, and the `:1714-1725` spelling this sentence
  carried, are stale — the preceding lines `:1714-1717` are U3's own comment block) and never updates them, so a DEGRADED live engine reports
  `embedding:true`/`vector:true`/`reranker:true`" — is kept here as the historical record. **U5** owns the
  post-boot-index value of that fixture's `vector` flag — if the
  boot build produces an index even when the provider is unreachable, U5 flips that one value **in the
  same unit as the build**. ***LANDED — U5, 2026-09-22 (gate 8): the flip is in place and the premise is
  refined rather than altered — the boot build produces an index **iff the provider probe was `Reachable`**
  (an empty index included), so the `Unreachable`/`Absent` boots still derive **V-8.2** unchanged while the
  `Reachable` boot derives the amended V-8.1; the third U5 shape — a `Reachable` probe whose build **fails** —
  degrades with `vector:false`, `embedding:true`, `reranker:false` and has **no golden of its own** (asserted
  by `p2` §9.5.5's `P-IM-15`, lib-level only; the live criterion is PARKED, not live-verified).*** ***(REMAND-2 SHOULD-FIX 4, 2026-09-22: besides the `"vector"` value itself
  (asserted at `tests/wire_conformance.rs:1095`), the literal's **assertion message** at `:1096`
  ("V-8.1 ready report (amended U3 mask: reranker false, vector false until U5)") is one of U5's same-unit
  texts — it becomes the **post-U5 READY-mask wording** ("…vector true, reranker false"), because leaving
  "vector false until U5" in place next to an amended literal would state the superseded claim; and the
  producer probe's comment at `:1191` ("a REACHABLE provider is wired ⇒ `Ready`, no index") is reconciled in
  the same unit: after the `:1195` flip the probe feeds an **index-bearing** snapshot, so the comment's "no
  index" half is restated as the index-bearing input (its post-flip sense: the READY mask with an index and
  a wired provider). Neither text is a pinned value; both are named here so the "exactly two edits" reading
  does not leave falsified prose behind.***)

**(U5 note, 2026-09-22 — ADDITIVE; every clause above stands as the record.)** U5's answer to the question
the paragraph above leaves open is **pinned in `docs/specs/p2-gnosis-server.md` §9.5.5** (its contract table
(1)): the boot builds the index **iff** the provider probe was `Reachable`; a provider **unreachable or
absent** ⇒ **no** index is attempted ⇒ `vectors: None` ⇒ **`vector:false`**. Therefore, **in U5's unit**:
**V-8.1 flips its one value to `"vector":true`** (the mask of a provider-reachable boot, incl. an empty
store — an empty `VectorIndex` is `Some`) — **and the flip applies to the `Reachable` + `vectors: Some`
instance only: the historical clause's antecedent (a build producing an index *even when the provider is
unreachable*) is FALSE — U5 builds nothing for `Unreachable`** (***REMAND-2 NOTE 5 / REMAND-3 NOTE 5,
2026-09-22: recorded so the `if`-clause above is not read as a live condition; see `p2` §9.5.5's
entry-question table (1)***) — and **V-8.2 is unchanged** (`vector:false`, `embedding:false`,
`reranker:false`, the same `lastError` — a degraded boot **of the provider-`Absent`/`Unreachable` kind** wires no provider and builds nothing — ***REMAND-4 SHOULD-FIX 3, 2026-09-22: that gloss is **scoped** to those two boots — its producer probes are exactly `tests/wire_conformance.rs:1228` / `:1237` (verified by text **— gate-8 re-read, 2026-09-22: the landed lines; the `:1209`/`:1218` spelling this gloss carried is the U3-time record —**; probes (2)/(3) of `boot_wiring_couples_to_the_derived_read`, both wiring **no** provider) — and the **universal** phrasing the gloss previously carried ("a degraded boot wires no provider and builds nothing") is **superseded**: it no longer covers every `Degraded` state U5 creates, because U5's failed-`Reachable`-build branch yields the **same flag values** while **wiring** a provider — `Degraded`, `vector:false`, `embedding:true`, `reranker:false`, the same fixed `lastError` (`p2` §9.5.5's failure table (4)'s "what the boot does with that `Err`" row; the `P-IM-15` row). The **values never contradicted**; only the universal phrasing did. **The failed-build `Degraded` mask has no golden of its own:** no V-8 literal is edited for it, and it is asserted **only** by `p2`'s `P-IM-15` (lib level, in the order that failure row pins) and by the live battery row **`R-L3`**'s PASS **(v)**.*** The literal
edit stays what the discipline below pins: the fixture (`honest_ready_subsystems`,
`tests/wire_conformance.rs:713-723`), the byte-exact literal (`:1093-1097` — V-8.1's JSON at `:1095`, its
message at `:1096`; V-8.2's at `:1109-1110`), the producer-coupling probes
(`:1192-1239`) — **only probe (1) moves**: its input at `tests/wire_conformance.rs:1195` moves to
`boot_snapshot(true)`, while probes **(2)** at `:1209` and **(3)** at `:1218` **stay on `boot_snapshot(false)`**
(their fixture is `honest_degraded_subsystems()`, `:726-735`, and their wiring wires **no** provider, so an
index-bearing snapshot would make the derived read `vector:true` and falsify a correct degraded assertion), and
probe **(4)**'s input at `:1231` is **already** index-bearing (`boot_snapshot(true)`). ***(REMAND-2 MUST-FIX 3,
2026-09-22: this clause previously read "the producer-coupling probes (`:1192-1239`), whose `boot_snapshot`
inputs move to the index-bearing shape)" — the plural reading was superseded by `docs/specs/p2-gnosis-server.md`
§9.5.5's move table (only probe (1) moves); a TestWriter flipping probes (2)/(3) would break the V-8.2
producer couple. Probe (1)'s remaining same-unit edits are its assertion at `:1204` (`!reached.vector` ⇒
`reached.vector`) and the assertion **message** at `:1205`, whose "…`embedding:true` with no index and no
reranker…" wording becomes the post-U5 READY-mask wording — REMAND-2 SHOULD-FIX 4 — while the comment at
`:1191` ("a REACHABLE provider is wired ⇒ `Ready`, no index") is reconciled in place: with `:1195` flipped
the probe feeds an **index-bearing** snapshot, so the comment's "no index" half describes the pre-U5 input
and is restated as the index-bearing input.)*** ***(GATE-8 ANCHOR RE-READ (2026-09-22) — the landed
`tests/wire_conformance.rs` lines for everything this U5 note names, so the U3-time numbers above cannot be
mistaken for current: the fixture `honest_ready_subsystems()` at **`:718`** (body `:719-726`, post-U5 doc comment
`:708-717`); the byte-exact literal at **`:1109`** (message **`:1110-1111`**); V-8.2's at **`:1124`**;
`honest_degraded_subsystems()` at **`:740`** (doc comment `:729-739`); probe (1) at **`:1208-1223`** (input
`boot_snapshot(true)` **`:1213`**, assertion **`:1222`**, message **`:1223`**, comment **`:1208`**), probes (2)/(3)
at **`:1228`**/**:1237`**, probe (4) at **`:1244-1256`** (input **`:1250`**, `u5_expected` **`:1253`**). **Every
same-unit edit this note demands is LANDED** — the fixture and the literal carry `"vector":true`, the two prose
texts are reconciled, and the redundant `u5_expected.vector = true;` line is gone.*** — **the type rules are
untouched: `EngineSubsystems` keeps six `bool`s, `HealthReport` keeps its six top-level keys, and the §11
map stays 21 rows — the PRE-FOLD count, kept as the dated record; `21 ⇒ 22` by the durability Q2 fold, §11's
amendment note.**

**Golden-literal discipline (pinned).** V-8 is a **codec** vector (`health(&EngineStatus{…})` is a
faithful, deterministic projection of whatever mask the fixture supplies — §9.1's register note), so
the literals are exact projections of the fixture's mask. The **literal edit lands in the same unit as
the flag change that makes the mask honest**: `tests/wire_conformance.rs:1061-1116` (the `v8_health_reports_exact` golden, its `fn` at `:1084`,
amended to the V-8.1 U3-stage / V-8.2 literals; the pre-U3 citation was `:1024-1059`; **REMAND-2 re-read:
V-8.1's JSON at `:1095` + its message at `:1096`, V-8.2's at `:1109-1110` — the `:1093-1111` spelling this
note and §9.1 carried names the assertion block, not the whole golden**) + the fixture helpers
(`all_true_subsystems`, `:697-706`; `honest_ready_subsystems`, `:713-723`; `honest_degraded_subsystems`, `:726-735`) is edited in **U3** — **LANDED 2026-09-17**, with the producer coupling pinned in the same file
(`boot_wiring_couples_to_the_derived_read`, `:1129-1240`) (and its `vector` value again in **U5** if the boot build changes
that fixture's mask — U5 **does** flip it, per the U5 note above). **Transient divergence (RESOLVED):** between U1 and U3, the spec text carried
the amended literals while the test still asserted the pre-U1 ones — a documented contract-ahead-of-code state,
per the gate-1 blast-radius row. **U3 closed it in the same unit:** the test now asserts the amended literals
and the code emits them, so the divergence no longer exists (`boot_wiring_couples_to_the_derived_read` fails the
file if the derivation ever drifts from the literals).

**V-9 — decode-then-validate vector pair:**
- A body missing `trace` (trace-presence checked first) → `DecodeError::MissingTrace` → `outcome_of` → `RagChunk::Error(StoreError::TraceUnavailable)`.
- A truncated/`null` body, or wrong field type **with a `trace` key present** → `DecodeError::InvalidJson(_)` → `outcome_of` → `RagChunk::Error(StoreError::EngineError)`.
- **Precedence (pinned):** `decode_rag_result` checks trace-`key`-presence BEFORE structural type-deserialization, so a body that is both missing `trace` AND structurally malformed (e.g. `{"query":123}`) yields `MissingTrace` → `TraceUnavailable` (not `EngineError`). This keeps FS-10 reachable (a well-formed-but-traceless body would otherwise fail the required-`trace` serde parse and map to `EngineError`); both codes map to HTTP 502 at the shell so the rendered status is identical.

**U1-pinned vectors (V-15..V-19).** These pin the exact bytes of the U1 amendment's new surfaces. They
are **goldens for the units that land them** (U2 for V-15/V-18, U4 for V-16/V-17, codec-level for
V-19) — **no code lands in U1**, and each is labelled with its unit so a TestWriter does not expect it
early. **(2026-09-16, annotation only:** V-15.1's binding note restates that its `message` string is the
**implemented renderer's own output** — the code/status/header/keyset are the byte-binding pins and the
golden asserts the structure plus the derived string, not a hand-written literal; `p2` §5.5's `message`
rule (the four string-carrying variants verbatim/may-be-empty; `UnsupportedSchemaVersion(v)` non-empty) is
**unchanged**, and V-15's own literals remain pinned messages. The companion pin is `p2` §5.3's
two-layer reading of its "absent ⇒" column.)**

**V-15 — the transport request-decode error body (§7.1; U2).** Two byte-exact bodies, each with
`Content-Type: application/json` and **no** envelope wrapper. Body for
`DecodeError::UnknownMethod("bogus")` — HTTP **422**:

```
{"code":"unknown_method","message":"bogus"}
```

Body for `DecodeError::UnsupportedSchemaVersion(99)` — HTTP **400**:

```
{"code":"unsupported_schema_version","message":"unsupported schemaVersion: 99"}
```

**V-15.1 — the QUERY-path non-object-payload body (§7.1; U2; added by the register remand, F8/F9).** The
`p2` register's `P-IM-4` pins **one** transport code for a non-object `payload` on `POST /rag/query`
(`InvalidEnvelope` — `InvalidJson` is unreachable there), so its rendered bytes get their own vector. A
request envelope whose `payload` is a JSON scalar/array (e.g. `{"schemaVersion":1,"idFormat":
"opaque-string-v1","payload":5}`) — HTTP **400**, `Content-Type: application/json` (no `charset`), no
envelope wrapper:

```
{"code":"invalid_envelope","message":"envelope payload must be a JSON object"}
```

- **What the vector binds:** the **code**, the status, the exact header, and the **key set/order**
  (`code`, `message`) — the `message` text is the carried string and is pinned only in that it is
  **verbatim** (it may be empty for the four string-carrying variants — `p2` §5.5's restated message
  rule). **The literal above is a SUGGESTED string, not a pin (restated so it is not read as one):** the
  `message` for this case is the **implemented renderer's own output** — the string the U2 decoder carries
  in `InvalidEnvelope(…)` — so `v15_request_decode_error_body_exact` MUST assert the **structure**
  (`Content-Type: application/json`, no `charset`, no envelope wrapper, the exact status **400**, the
  `code`+`message` key set/order, `code == "invalid_envelope"`) **plus** the string **derived from
  the implementation** (the decoder's carried string, read from the same source), and MUST NOT assert the
  literal `"envelope payload must be a JSON object"` as a byte-exact contract token — a hand-written
  literal here would pin an implementation detail as if it were pinned wire text. The byte-binding pins are
  therefore **code + status + header + keyset**; the `message` value is derived, not dictated.
  (`p2` §5.5's `message` rule is **unchanged** by this note: the four string-carrying variants verbatim and
  MAY be empty; `UnsupportedSchemaVersion(v)` the one guaranteed-non-empty render.) V-15's two bodies,
  whose literals **are** the pinned messages of their cases, are unaffected, and the golden for this case is
  created/asserted by the conformance test **`v15_request_decode_error_body_exact`** in
  `tests/wire_conformance.rs` (naming convention of
  `v8_health_reports_exact`/`v9_decode_then_validate_routes_exact`), driven at the transport by the
  `malformed_request_returns_400`-family e2e cases. V-15's two bodies and V-15.1's one body are **U2
  goldens**; no code lands in U1.

**V-16 — the `GET /changes` cursor-first frame (§4.7; U4).** Framing is §4.4's single event:

```
event: cursor
data: {"type":"cursor","cursor":"7"}
<blank line>
```

**V-17 — one `GET /changes` change frame (§4.7; U4).** Field order is fixed by the frame table's order
(`type`, `cursor`, `wikiId`, `kind`, `nodeIds`, `edgeIds`, `timestamp`); `wikiId` is `null` when the
entry is not wiki-scoped; `nodeIds`/`edgeIds` are always present (possibly empty):

```
event: change
data: {"type":"change","cursor":"8","wikiId":"w1","kind":"create_document","nodeIds":["n1"],"edgeIds":[],"timestamp":"2026-09-16T00:00:00Z"}
<blank line>
```

**V-16/V-17 are CODEC-LEVEL vectors over a SYNTHETIC `JournalEntry` (F6; the label the pre-remand text
lacked).** Both frames are the **exact output of `encode`/frame-building for a hand-constructed
`JournalEntry`**, not an assertion about what a live engine emits:

- The `timestamp` literal above is **synthetic** (`"2026-09-16T00:00:00Z"` — a **seconds-precision**
  form). **`iso_now()` never emits that shape**: it renders **9-digit fractional seconds**
  (`format!("{y:04}-{mo:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}.{nanos:09}Z")`,
  `src/store/mod.rs:5496`), so a real committed entry's `timestamp` looks like
  `"2026-09-16T00:00:00.123456789Z"`. A TestWriter MUST NOT derive a seconds-precision expectation for
  a live entry from V-17.
- **What the vector binds:** the frame must reproduce **that `JournalEntry`'s own `timestamp` string
  verbatim** — the codec copies the field, it never parses/re-formats/normalizes it. The golden
  therefore pins **field order, key set, nullability and types**, and the **verbatim-copy rule**; the
  literal timestamp value is an opaque input, exactly as `wikiId`/`kind` are.
- **The live-entry expectation (also pinned):** for a live feed, `timestamp` is the committed entry's
  `iso_now()` output — 9-digit fractional seconds, UTC, `Z`-suffixed. A conformance test over a live
  commit asserts the **shape** (`YYYY-MM-DDThh:mm:ss.fffffffffZ`), not V-17's synthetic literal.
- `cursor "7"`/`"8"` are likewise synthetic inputs (the vector pins the **decimal-string** encoding and
  the +1 relation between the two frames, not those two values).

**V-18 — the `ragQuery` request envelope + the response body shape (§4.5; U2).**

Request (canonical; it shows **four** of the **14** keys §4.5 documents — `query`, `mode`, `topK`,
`wikiId` — and absent keys are simply omitted; F17(ii)):

```
{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"query":"q","mode":"hybrid","topK":10,"wikiId":"w1"}}
```

Response (HTTP 200): the §4.1 envelope whose `payload` is **exactly V-5's payload body** — the bare
`RagResult`, **not** the `{"type":"result","result":…}` chunk:

```
{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"query":"q","results":[…],"engine":"gnosis","citations":[…],"trace":{…},"blocked_by":null}}
```

**V-19 — the cross-family rejection (§4.7; U4-time route, but reachable today at the codec level).**
`decode_event` applied to a V-16/V-17 frame → `DecodeError::UnknownType("cursor")` /
`DecodeError::UnknownType("change")` (the catch-all at `src/wire/decode.rs:114`, exercised today by a
hand-built frame), i.e. the change family can never be mistaken for a `RagChunk` frame.

---

## 13. Valid/happy + fail states per function (TestWriter assertion guide)

| wire fn | valid/happy | fail-state |
| --- | --- | --- |
| `StoreError::wire_code()` | returns a stable, non-empty, unique code for all **22** variants (**21** pre-fold — the dated record, §11's amendment note) | none (total, pure) |
| `StoreError::from_wire` | canonical code → that variant; `validation_error` + message → `ValidationError(m)` | unknown/foreign code → `None` |
| `encode_chunk` | any `RagChunk` → envelope with canonical JSON (result body via serde) | none (serialize can't fail on our payloads) |
| `decode_chunk` | round-trips all three variant classes | `InvalidJson`, `UnknownType`, `MissingTrace`, `UnsupportedSchemaVersion`, `UnknownIdFormat`, `InvalidEnvelope`, `EventTypeMismatch`, `ValidationFailed` |
| `encode_error` | **22** variants (**21** pre-fold, the dated record) → `{"code","message"}` envelope | none |
| `decode_error` | canonical `{code,message}` → that variant | `UnknownCode` for a non-canonical code; `InvalidJson` for a bad shape |
| `encode_result` | any well-formed `RagResult` → envelope wrapping the serde body | none |
| `decode_result` | well-formed body, trace present, engine `"gnosis"` → `Ok(r)` | missing trace → `MissingTrace`; malformed → `InvalidJson`; invariant break → `ValidationFailed` |
| `validate_rag_result` | valid result → `Ok(())` | **its two landed arms**: `WrongEngine` (`engine != "gnosis"`); `BlockedByWithoutGraphTrace` — `MissingTrace` is **NOT** a `validate_rag_result` outcome (it is `decode_rag_result`'s, trace-`key`-presence-checked first, `src/wire/decode.rs:48-58`, `:63-71`; a traceless `RagResult` is not representable — `RagResult.trace` is not an `Option`). The `ValidationFailure` **enum** does carry the `MissingTrace` variant (`:36-43`), which no validator path constructs. |
| `encode_event` | any `RagChunk` → single SSE frame | none |
| `decode_event` | round-trips all three event types | frame malformed (`InvalidEnvelope`), bad JSON (`InvalidJson`), event/data type mismatch (`EventTypeMismatch`), result-body fails validation |
| `health(&EngineStatus)` | any `EngineStatus` → deterministic `HealthReport` | none (pure) — ***(U6 note, 2026-09-22 — ADDITIVE: `health` itself is untouched, but the `vector` value it projects is now the FRESHNESS predicate's (`§9.1`'s U6 note; `docs/specs/p2-gnosis-server.md` §9.5.6), so a status read on a store whose snapshot is stale reports `vector:false` — the flag is not an index-presence claim, and `health` stays a pure projection of whatever mask the store derives)*** |
| `Envelope::to_json`/`from_json` | round-trips `schema_version/id_format/payload` | `from_json`: `InvalidJson` (parse), `InvalidEnvelope` (missing/typed-weak field) |
| **(U1/U2)** the shared envelope check on the `ragQuery` path | a well-formed envelope with `schemaVersion:1` + `idFormat:"opaque-string-v1"` passes; `schemaVersion` is checked before `idFormat` | `UnsupportedSchemaVersion(v)` for any `v != 1` (checked first) → transport 400; `UnknownIdFormat(s)` for any other format → transport 400; a bare/non-object body → `InvalidJson`/`InvalidEnvelope` → 400 (**the non-object-payload half was U2-TIME and has LANDED, F13 — the shared decoder's object check makes it `InvalidEnvelope` ⇒ 400 `invalid_envelope`, `src/wire/query.rs:83-87`**; the pre-U2 tree yielded `query=""` ⇒ 400 `validation_error`) |
| **(U1/U2)** the shared token rule (`mode`/`expand`/`compression` ⇒ typed enums) | absent ⇒ `Flat` (and the documented defaults for the other two); `flat|graph|vector|hybrid`, `none|parent`, `none|filter|extract|graph` in any ASCII casing ⇒ the typed enum; a present-but-wrongly-typed value ⇒ **absent** ⇒ default (only a **string** reaches the token check — N2) | any other **string** value (incl. `""`, whitespace, unknown token) ⇒ `StoreError::ValidationError` → **400 `validation_error`** — on POST for all three tokens; on SSE (`?mode=` only, F4) **HTTP 400 + one `error` frame**; **N1:** `expand`/`compression` have **no SSE param**, so `?expand=`/`?compression=` is **ignored ⇒ that option's default, never a 400 and never an `error` frame**; **never** `DecodeError`, **never** 422; the check lives in the **U2 wire resolver** and NOT in `validate_rag_options` (F2) |
| **(U1/U2)** the `filters` mapping | the canonical §4.5.2 tokens map to the frozen store types, and the decoded `filters` is non-`None` and honored by the engine (never an all-`None` `QueryAuditFilters`) | an out-of-set `nodeKind`/`edgeType`/`state` token or a malformed `target` ⇒ 400 `validation_error`; a raw `serde_json::from_value::<QueryAuditFilters>` pass-through is **forbidden** (silent all-`None` — the GR-2 defect class) |
| **(U1/U2)** the transport decode-code mapping | the 5 request-decode variants ⇒ their documented code (§7.1), all non-empty; each code parses out of the JSON body | `None` for the other 5 `DecodeError` variants; **not** a `StoreError` (a store error keeps its §11 code); `from_wire(code, …) == None` for all five |
| **(U1/U2)** the `ragQuery` payload decoder | `query` (string) + the documented camelCase options (**14** keys, §4.5); unknown/extra keys tolerated (incl. `args`, `method`, `requester`); `query` absent/non-string ⇒ `""`; a wrongly-typed optional value ⇒ absent ⇒ default | no payload-level decode failure of its own: option-range failures are surfaced by the engine's `validate_rag_options` → 400 `validation_error`, the token failures by the wire resolver (§4.5) |
| **(U1/U2)** `encode_result` at the transport + `validate_rag_result` | any `rag_query` result today validates (engine `"gnosis"`, trace present) → 200 with the bare-`RagResult` payload | a validator-rejected body ⇒ `EngineError` → 502 (**not reachable today — the `Err` half is a U2-time totality requirement that LANDED 2026-09-17 at the pure level, `encode_result_checked`, `src/wire/query.rs:369-372`**) |
| **(U1/U4)** the change cursor accessor + `cursor` encoding | returns the current journal seq as a decimal **string**; `"0"` on a fresh store; +1 per committed entry; non-decreasing **within the retained window `(floor, head]`** *(D-D1 CLOSURE ROUND 11, 2026-09-22 — the bare *"non-decreasing"* this cell carried is scoped in place: a rewind recovery **re-presents** `seq` values (the REPEAT rule) and the floor makes an out-of-window cursor a refusal, so the claim holds only inside the window; the unscoped spelling is kept as this cell's dated record)* | none (total); it must **not** be used as a revision/validation token, and counting entries with it confers **no** store coherence (F14, §4.6) |
| **(U1/U4)** the `GET /changes` feed | a cursor-first frame, then one ordered `change` frame per committed entry; `event:` label equals the data `"type"`; `wikiId` nullable; `nodeIds`/`edgeIds` arrays (possibly empty); an **unknown `kind` is tolerated** as an opaque change (F11) | no §11-mapped fail-state on the subscribe path (no READY gate); `decode_event` (the `RagChunk` decoder) rejects a change-family frame with `UnknownType` |
| **(U1/U4)** the cursor resume token on a read route (F9) | a `cursor` field in a read request is a **resume token**; **§4.6's three in-force cases govern it**: **(i) a cursor INSIDE the pinned journal-retention window — a persisted cursor from a previous process included — is comparable and defined** (equality ⇒ caught up; `≥` ⇒ resync), so a comparable cursor resumes after it; **(iii) an uninterpretable/foreign token** (non-decimal, empty, absurdly large, another engine version's rendering, a value from a different store path) **is tolerated but defined — and *that* case yields the `first page`** (there is no floor to compare against, so *"no position I can honour, start over"* is the honest answer; `p2-gnosis-server.md` §5.7's amended bullet is the same rule) | **(ii) `cursor <= floor` ⇒ REFUSED by the pinned explicit resync-required outcome** (§2.15 clause 3; a cursor **AT** the floor included, the floor being the highest **discarded** `seq`), with **exactly ONE carve-out: `"0"` when `floor == 0` is ANSWERED** — and it is **never rendered as `"0"`, never answered with a valid-looking delta, and never given the `first page`** (the `first page` outcome belongs to case (iii) alone); **U4's spec owns the WIRE ENCODING of the refusal only, not the choice of outcome** ***(D-D1 CLOSURE ROUND 10, 2026-09-22 — the pre-fold cell this row used to carry is kept as its dated record, verbatim: "a **not-comparable** cursor (stale/foreign/larger-than-current) is **tolerated but defined** — the request yields the **first page** (never silently ignored as absent, never a failure; U4's spec owes the pin)". That reading is superseded: it stated the `first page` for a merely **stale** cursor (now case (ii) ⇒ refused/resync-required) and omitted the `"0"`-when-`floor == 0` carve-out; the record asserts no live claim.)*** |

**Cross-cutting TestWriter states:**
- **Cross-wiki:** a `RagResult` whose items/citations reference documents from a
  wiki other than the requested one is a *data* concern of the engine (already
  guaranteed by §4.5); the wire codec does **not** enforce wiki scope and must
  round-trip such a result byte-for-byte (it is transparent to scope).
- **Unknown `id_format`:** decode of an envelope with `id_format:"uuid-v4"` →
  `UnknownIdFormat` → `EngineError` outcome (the RFC-4122 seam is documented, not
  implemented).
- **Unknown `schema_version`:** decode of `schema_version:99` →
  `UnsupportedSchemaVersion(99)` → `EngineError` outcome.
- **Empty `payload`:** `InvalidEnvelope` for a result/done chunk; a `done` chunk
  with a non-`{}` payload → still `Ok(Done)` only if payload is `{"type":"done"}`
  (exact), else `InvalidEnvelope`/`UnknownType`.

**Cross-cutting TestWriter states (U1 additions).**

- **Unknown-key tolerance (both tolerance rules together).** A `ragQuery` payload carrying extra keys
  (`args`, `method`, `requester`, or any other) decodes to the same options as without them; a
  `"method":"bogus"` key is **not** an unknown-method 422 on the query surface (that code is CRUD-only).
- **Two-error-vocabulary separation.** A §11-mapped failure keeps its `StoreError::wire_code()` and its
  §11 status; a transport decode failure uses §7.1's codes and the NEW-2 400/422 statuses; the two code
  sets are pairwise disjoint and the transport set has no §11 row.
- **Mode precedence.** An unrecognized `mode` token is a 400 even when the engine is not READY (the
  token rule is a **wire-resolver** outcome, before `validate_rag_options` and before the READY gate);
  absent `mode` on a not-READY engine is a 503 (`docs/specs/p2-gnosis-server.md` §5.3/§5.4). The
  resolver — not `validate_rag_options` — owns the token check (F2).
- **SSE mode parity (status included — F4; scoped to `mode` — N1).** For the **`mode`** token the same
  inputs give the same outcome on both paths: the SSE path returns **HTTP 400** with an `error` frame
  carrying `code:"validation_error"` exactly where the POST path returns 400 `validation_error` — the
  status is pinned, not only the frame. `expand`/`compression` are **POST-only** (§4.5): the SSE surface
  has no such param, so there is **no SSE outcome to compare** and a `?expand=`/`?compression=` param is
  **ignored ⇒ default, never a 400**.
- **`filters` is not inert.** A canonically-shaped `filters` payload yields a non-`None`,
  non-all-`None` filter that reaches the engine; a camelCase-keyed payload is decoded by the mapping
  (never by serde into `QueryAuditFilters`), and a store-cased payload (`"nodeKind":"Content"`,
  `target:["d1","n1"]`) is **not** the request shape (F1).
- **Wrong-type tolerance.** A wrongly-typed optional value (`topK:"10"`, **`topK:-1`/`topK:10.5`**, `hyde:"yes"`,
  `mode:5`,
  **`expand:5`**, **`compression:null`** …)
  decodes as absent ⇒ the documented default (`mode` ⇒ `Flat`; `expand`/`compression` ⇒ `'none'`), on
  **every path that reads the key** (N1: the two `expand`/`compression` keys exist on POST only) (F5);
  `query` (⇒ `""`) and `filters` (schema-checked; `{}` is a valid all-`None` filter — N5) are the two
  exceptions. **A present number that is not a `u64` belongs to this rule** (`as_u64` does not represent a
  negative or fractional number), whereas a **present `u64` outside its pinned range** is the separate FS-3
  **400 `validation_error`** state (`topK:0`/`51`, `maxHops:0`/`6`, `binaryCandidatePool:0` with
  `binaryFirstPass:true`, `multiQuery:{enabled:true,n:0}` — `p2` §5.3's type-vs-range bullet; ruling 1,
  2026-09-16 — annotation only, no rule change). **The canonical corpus is `docs/specs/p2-gnosis-server.md` §5.3** (N2). The decoded **field** is
  `None` (layer 1, §4.5's two-layer reading), and for the two **object-valued** keys the same field-level
  reading decides a **wrongly-typed documented member** (`{"multiQuery":{"enabled":"yes"}}`,
  `{"multiQuery":{"enabled":true,"n":"3"}}`, `{"subTaskDag":{"enabled":"yes"}}` ⇒ `multi_query`/
  `sub_task_dag == None`; member-level defaults apply only inside a **well-formed** object: `{}` ⇒
  `Some({enabled:false, n:3})`, `{"enabled":true}` ⇒ `Some({enabled:true, n:3})`) — the member-type check is
  **total over the declared members** (`enabled` bool, `n` u64; ruling 2, 2026-09-16, the clause stands and is
  implemented) — the pin is `p2` §5.3
  (object-valued-option clause; U2-13 clarification, no rule change).
- **Cursor de-dup vs. revision.** Two frames with the same `cursor` are the same change (de-dup key);
  a consumer must not treat a cursor as a revision, and the payload's per-document `revision` remains
  the only concurrency token (§4.6).
- **Feed/family separation.** A change-family frame is never `RagChunk`-decodable (§4.7/V-19), and the
  retrieval `done` frame never terminates the change feed.

---

## 14. Cross-references and ownership hand-off

- **Contract authority:** `docs/specs/gnosis.md` §4.6.1, §4.1.5, §4.1.4, §4.3.4, §6.
- **U1 amendment authority (gate-1):** `docs/specs/gnosis-gr-inbound-review.md` — §The four rulings,
  §Per-GR verdicts (GR-1/GR-2/GR-3/GR-5), §Ordered workstream, §Blast radius + reconcile order,
  §Regression watch, §Appendix A (the change cursor), §Appendix B (FS-13/14/15), §Go-ahead record.
  Decisions `GNOSIS-CHANGE-CURSOR` + `SUBSYSTEM-FLAG-CAPABILITY-SEMANTICS` (`docs/decisions.md`).
- **U1 additions in this file:** the §U1 status notes (**incl. the 2026-09-16 REMAND note, the
  2026-09-16 REMAND-2 note and the 2026-09-16 U2 red-phase ambiguity-pin note**); §2 (the
  U1-pinned/units table + the two superseded guardrails, F16); §4.4 (the retrieval-family annotation,
  F10); §4.5 (incl. the corrected `filters` casing, F1, the token-check location, F2, and — 2026-09-16,
  annotation only — the **two-layer reading** of the "absent `mode` ⇒ `Flat`" / "wrongly-typed ⇒ ABSENT"
  bullets, cross-referencing `p2` §5.3's pin; **plus, 2026-09-16, the same annotation's object-valued half —
  the field-level reading of a wrongly-typed documented *member* of `multiQuery`/`subTaskDag` (non-object, or
  object-with-wrong-typed-member ⇒ the field is `None`; member defaults only inside a well-formed object),
  restated in §13's wrong-type-tolerance state — annotation only, the wire outcome unchanged, no register row
  and no rule changed; the pin is `p2` §5.3, per the blind-greens gate's U2-13 finding**); §4.6 (incl.
  the refused-vs-permitted cursor split, F9, and the coherence-token reword, F14); §4.7 (incl. the
  `kind` tolerance + rename binding, F11); §5 (the `StoreError::wire_code` table + the count restatement — **`21` is the U1-time record, `22` after the fold**, §11); §7 (the `UnknownMethod` arm,
  F12); §7.1 (incl. the exact `Content-Type`, F15, the U2-time non-object row, F13, and — 2026-09-16,
  annotation only — the **which-part-is-pinned** note naming code/status/header/keyset as the byte-binding
  pins and the `message` as the renderer's own output); §9.1 (the
  `HealthReport`-only additive scope + the frozen-`EngineSubsystems` rule, F7); §11 (the documented HTTP-status map + the `21 ⇒ 22` amendment note + the refusal note); §12 (the V-8 status, V-8.1, V-8.2, V-15..V-19, incl. the V-16/V-17 synthetic-entry label, F6);
  §13 (rows + cross-cutting states); §14/§15; §16 (incl. the §4.6.1 throw-column/hyde extension, F3).
- **Companion P2 amendment:** `docs/specs/p2-gnosis-server.md` §U1, §2, §5.2–§5.9, §7.1/§7.2, §9.5
  (**§9.5.1 = U2's rows, §9.5.2 = U3's rows, §9.5.3 = the shared execution plan**), §10,
  §11 (P-IM-3 restated + register notes), §12/§13. The route semantics + the HTTP rendering live there;
  this file pins the wire. **(U2/U3 update, 2026-09-16:)** the two code-bearing units are **authorized** and
  their typed rows are **authored in §9.5** (U2 ⇒ §9.5.1, U3 ⇒ §9.5.2) — **not** in this file's register,
  whose `P-SM-3` row stays untouched (§9.1).
- **Boundary C4 (as-of-N reconstruction):**
  `docs/research/astrographer-engine-shell-boundary.md:86` — ENGINE-owned, journal-retention, **not** a
  query route.
- **Gate record + scope guardrails:** `docs/specs/7-2-f2-review.md`
  (`F2-WIRE-CONTRACT-A1`); decision row `docs/decisions.md` `F2-WIRE-CONTRACT-A1`.
- **PBT:** `docs/specs/7-2-wire-property-register.md` (+ TestWriter's
  `tests/props_wire.rs`). **U1 adds no row there** (§9.1); the code-bearing units owe their own rows
  (named in `docs/specs/p2-gnosis-server.md` §11's register notes).
- **Conformance tests (TestWriter):** `tests/wire_conformance.rs` (the V-1..V-8 literals + fixture
  helpers are edited in **U3** with the flag change — **LANDED 2026-09-17** (`v8_health_reports_exact`,
  `:1061-1112`); **V-15/V-15.1/V-18 LANDED with U2 (2026-09-17)** —
  `v15_request_decode_error_body_exact`, `:1674` (the pre-U3 citation was `:1385`), asserts V-15's two bodies and V-15.1's query-path body
  byte-exactly, and V-18's request/response shape is asserted by the blind set's `U2-1` plus the e2e
  envelope cases — while **V-16/V-17/V-19 remain U4's**). **(Register-remand
  additions, 2026-09-16.)** Two U2/U3 obligations are homed here rather than in a property row:
  **V-15.1** (the query-path non-object-payload decode-error body — created/asserted by
  `v15_request_decode_error_body_exact`, F8 — **landed**) and **`health_report_shape_frozen`** (the frozen six-flag
  shape / `HealthReport` key set, F12 — **LANDED with U3**, `:1263`; the pre-U3 sentence read "owed by U3, not
  landed"). The U3 row ids this file's §9.1 cross-reference names are the
  **renumbered** ones (`P-IM-7`/`P-IM-8`/`P-IM-9`; F1 — see §9.1's remand paragraph).

**Owned by a later shell-integration unit** (not F2, per §2):
1. The HTTP-over-native-IPC decision + the server host (axum/hyper/tower deps).
2. The shell-side SSE client consuming the §4.4 event schema.
3. Bind-loopback + auth/TLS policy (recorded shell-owned) + loopback enforcement.
4. Full `RagStore` persistence CRUD routing.
5. The engine boot→READY lifecycle + its end-to-end transport test.
6. **Rendering** the §11 HTTP-status map (incl. `ConflictError`=409).
7. D2 engine-absent degrade **behavior** at the shell (F2 pins only the reporting).

### 14.1 REFUSED — engine query-result-shape parity (inbound `GRQ-8`); the translation duty is the CONSUMER's (2026-09-22)

**Authority.** `docs/specs/gnosis-grq-inbound-review.md` §7(v) (GRQ-8 ⇒ *"a documented REFUSAL with a named owner"*), its §14 POST-RECORD UPDATE 1 **Q4 = YES**, and reconcile-order step 6 (§15.2). **The answer to `GRQ-8` is a refusal, in terms** — a `docs`-only pass, the **justified zero-row exemption** (`PBT-GATE-MANDATORY`): no rule change, no §11 row, no register row, no red set, no `src/`/`tests/` change.

> **REFUSED: the engine does NOT emit the consumer's `ranked`/`context`/`markdown`/`lineMap`/`k` field set on its query result, and adds no engine field for it.** The engine's result shape is the canonical one and is **final** — `RagResult {query, results, engine, citations, trace, blocked_by}` (`src/store/mod.rs:757-766`) with `RagResultItem {document_id, node_id, score, snippet, source, parent, stale}` (`:688-699`); a tree-wide sweep of `src/` finds **no** `lineMap`/`markdown` field and no result-carried `ranked`/`k` (the only `ranked` tokens are internal sort vectors in `src/retrieval/mod.rs:67-75` and `src/store/mod.rs:5027-5042`). The consumer already **decided deliberately** to keep the two shapes distinct (**`DECIDED: ENGINE-RAG-RESULT-TRACE`**, a **consumer-tree decision** — cross-repo and **unverifiable from this role**), so emit-parity would add a **third result vocabulary** alongside the consumer's local fan-out shape and its proxy-specific `EngineRagResult`, plus new golden/validator surface on this side, for a render path the consumer's own decision says engine queries **never feed**. **The translation duty is the CONSUMER's**, and it is discharged consumer-side by the existing proxy-specific `EngineRagResult` mapping: the engine emits `RagResult` and nothing else. **No engine behavior changes and no engine field is added**; an engine-side parity block would require a wire-version decision and a new result-shape field, **neither of which this refusal grants**. Cross-references: record **§7(v)**; §4.5 (the pinned `ragQuery` response body — `RagResult`, unchanged); §13's `decode_result`/`validate_rag_result` rows (the shape's valid/fail states, unchanged); the consumer ask `<Astrographer>/docs/feature-requests/gnosis-engine-prerequisites.md` **GRQ-8** (its own "Fix shape" cell already permits this branch: *"a one-paragraph documented refusal naming the translation owner"*).

### 14.2 Appendix — per-route transport posture over the 11 document-CRUD request paths (inbound `GRQ-9`) (2026-09-22)

**Authority.** `docs/specs/gnosis-grq-inbound-review.md` §7(v) (GRQ-9 ⇒ *"a docs APPENDIX"*), its §14 POST-RECORD UPDATE 1 **Q4 = YES** (*"the GRQ-9 per-route GET-with-body posture appendix"*), and reconcile-order step 6. **This appendix records a posture; it changes no route behavior and adds no enforcement.** The frozen CRUD wire (paths, args, bodies) lives in `docs/specs/p1a-document-crud-wire.md` §4.2/§7/§10 and is **not** amended here.

**The 11 pinned paths are P1a's (`ENGINE_ENDPOINTS`, `p1a` §7, `:469-481`), registered verbatim in the 17-row `route_bijection()` (`src/server.rs:71-94`: 11 CRUD + the 3 retrieval-trio + U4's 3) and mounted on 8 live `router()` rows** where three rows carry two verbs each — `/documents` (`get`+`post`), `/documents/:id` (`get`+`delete`) and `/wikis` (`get`+`post`) — `src/bin/gnosis_server.rs:744-751`, with U4's three rows mounted at `:753-755`. **Every** CRUD route — read and mutating alike — is served by the **one** `crud_handler` (`src/bin/gnosis_server.rs:194`, mounted at `:744-751`), so **the request body is the only input**: no **CRUD** handler reads a `:id` path segment (the CRUD `:id` route patterns are `src/bin/gnosis_server.rs:745-749` and `:751`; the only handlers that read the segment are U4's two paged wiki reads — `Path(wiki_id)` at `:489`/`:499`, mounted at `:754-755` — which are not CRUD routes), and the method's args — including `documentId`/`wikiId` — come from the envelope's `payload.args` (`p1a` §4.2). **A body therefore is not optional on any of the 11 paths, on either verb:** an absent, empty or non-JSON body reaches `Envelope::from_json` (`src/wire/envelope.rs:41-74`) and fails as **`invalid_json`** before any method/args decision is taken.

| # | route (pinned path, verb) | body required? | served by | decode-error body (a body that fails to decode) |
| --- | --- | --- | --- | --- |
| 1 | `POST /documents` (`createDocument`) | **yes** — required envelope | `crud_handler` | **400** `{"code":"invalid_json"\|"invalid_envelope"\|"unsupported_schema_version"\|"unknown_id_format","message":"<carried>"}`, `Content-Type: application/json`; **422** `unknown_method` for a well-formed body naming no `CrudMethod` |
| 2 | **`GET /documents/:id`** (`getDocument`) | **yes** — the `documentId` is read **only** from the body | `crud_handler` | as row 1 (a body absent/empty/non-JSON ⇒ 400 `invalid_json`) |
| 3 | `POST /documents/:id/update` (`updateDocument`) | **yes** | `crud_handler` | as row 1 |
| 4 | `DELETE /documents/:id` (`deleteDocument`) | **yes** | `crud_handler` | as row 1 |
| 5 | `POST /documents/:id/publish` (`publishDocument`) | **yes** | `crud_handler` | as row 1 |
| 6 | `POST /documents/:id/unpublish` (`unpublishDocument`) | **yes** | `crud_handler` | as row 1 |
| 7 | `POST /documents/:id/archive` (`archiveDocument`) | **yes** | `crud_handler` | as row 1 |
| 8 | **`GET /documents`** (`listDocuments`) | **yes** — `wikiId` + the `ListDocumentsFilter` body live in the envelope (`p1a` §4.2; both args fields are **required**, `src/wire/crud.rs:271-276`) | `crud_handler` | as row 1 |
| 9 | `POST /wikis` (`createWiki`) | **yes** | `crud_handler` | as row 1 |
| 10 | **`GET /wikis/:id`** (`getWiki`) | **yes** — the `wikiId` is read **only** from the body | `crud_handler` | as row 1 |
| 11 | **`GET /wikis`** (`listWikis`) | **yes** — `listWikis` is the one **empty-`args`** method (`p1a` §4.2), but the **envelope** is still required | `crud_handler` | as row 1 |

**The four GET rows are rows 2, 8, 10, 11** — exactly the four **read-only** methods (`getDocument`/`listDocuments`/`getWiki`/`listWikis`, `p1a` §8). **GET-with-a-request-body is therefore the normal posture of all four**, and the engine **accepts** such a request: axum's whole-body `String` extractor (`src/bin/gnosis_server.rs:192`/`:207`) has **no verb restriction** and **no body cap** (a sweep of the bin finds **no** `DefaultBodyLimit`; the transport gap is `docs/defects.md` **P-1**, OPEN), so a GET that carries a well-formed envelope is decoded and served normally. The response-side posture is unchanged by this appendix: **`GET /engine/status` takes no body at all** (always 200, `:284-289`) and **`GET /rag/stream` is param-driven** — it reads exactly `query`/`topK`/`mode` from the query string and constructs an **empty** envelope itself (`:246-264`), so it has no GET-with-body posture to state.

**What a decode error returns (the half that is ALREADY SATISFIED).** One shared renderer serves every route that can fail to decode a request — `decode_error_response`, `src/bin/gnosis_server.rs:62-75`, pinned in **§7.1** — emitting the structured body `{"code","message"}` with `Content-Type: application/json` **exactly** (no `charset`) and the NEW-2 statuses **400/422, never 502 and never a §11 row** (`request_decode_status`, `src/server.rs:51-62`; `request_decode_code`, `src/wire/query.rs:339-350`). **The engine's side of `GRQ-9`'s ask is therefore already implemented** — this landed in **U2** (`docs/defects.md`'s U2 record; §7.1's *"code LANDED in U2 — 2026-09-17"* marker) — and this appendix only **documents** the per-route consequence. The ask's own words are discharged: a decode error is a structured JSON body, **not** `text/plain`, and the consumer's client no longer has to mask a deterministic 400 as a JSON-parse failure.

### 14.3 Appendix — the consumer-facing interface of the authorship-provenance unit (`A1`): the per-action `authorship` parameter, the authority order and its display semantics (2026-09-22)

**Authority.** `docs/specs/authorship-provenance-spec.md` **§10** (the *"consumer appendix — 7 clauses, clause-name-first, landed at `engine-wire-contract.md` §14.3"* cell, its clause/authority table, and its **§10 note 1** — the same-unit obligation on THIS file) and `docs/specs/gr8-enrich-and-shell-auth-review.md` §POST-RECORD UPDATE 1 (the user's R-B/R-C/R-D rulings) — this appendix is that cell's deliverable, landing here.

**What it is, and what it is not.** The **consumer-facing half** of `A1`, delivered in this repo as an **ask + appendix** — the `durable-store-spec.md` §8A precedent, beside §14.1/§14.2, and **never** as the shell's own spec (the shell authors its half). The **7 clauses below are `A1`'s 7 clauses**: clause *n* is `authorship-provenance-spec.md` §10 clause *n*, by clause name. **The semantics live in `A1`'s cells and are cited there, not restated here** — this appendix records **what the shell may rely on** and **which cell owns each claim**, for the half the shell must implement **after `A1` lands**. Per §10 note 2 (and §14.2's own posture rule) it adds **no route, no wire field, no error code, no §11 row, no golden and no lib-visible item**, and it changes no behaviour — so this file's section count and every census figure stand. **It is DOC-LAYER ONLY (RCA-12)** and writes no `src/`, no `tests/`, no `Cargo.toml` and no tracker.

**How the clauses are ordered (one reading rule).** Clauses **1–5** state what the engine **does** (the parameter, the order, the renderings, the map, the merge); clauses **6–7** state what the engine **does NOT do** (the negative list, and the boundary). Reading the positive half alone is how a shell comes to expect a refusal that will never arrive.

| # | clause name | what the shell may rely on (owned and defined by `A1`'s cell) | cites |
| --- | --- | --- | --- |
| **1** | **THE PER-ACTION AUTHORSHIP PARAMETER — AND ITS REQUIRED-NESS** | every call the shell makes to an enrichment / manual-override surface (and to the fact-writing surfaces) **must present** an `Authorship`; it is a **required** argument (`&Authorship`, conventionally last), **not** an option-struct field — so a caller **cannot** omit it, and there is **no default**. The shell decides *which* rank to present per action (clause 7); the engine persists the authoritative copy of what it presented. | `authorship-provenance-spec.md` §3 — the **seven** surfaces and their post-`A1` signatures (**§3 note 2**: an `Option<&Authorship>`, a defaulted parameter or a builder setter is **FORBIDDEN**; **§3 note 3**: recorded, never arbitrated; **§3 note 5**: `propose_candidate_fact` records only on the **accepted** path); `gnosis.md` §4.2.8 / §4.2.9 / §4.3.1 |
| **2** | **THE AUTHORITY ORDER — AND THAT IT IS NOT AN AUTHORIZATION CHECK TODAY** | the order is exactly `System < Agent < LlmHost < HumanJunior < HumanSenior`, and **no call is refused, gated or arbitrated by it**: the engine **records** a rank, it does not **enforce** one — no lock, no flag, no configuration to turn one on (the bin's closed read set stays **FIVE**). A shell that expects a `403`-class refusal for a low rank **will get a successful write**. | `authorship-provenance-spec.md` §2.3 (the order pinned **by an order test**, never by a doc sentence), §2.4; `docs/decisions.md`'s `AUTHORSHIP-SOURCE-PROPERTY` (the lock's default-OFF clause) |
| **3** | **THE DISPLAY SEMANTICS OF THE SIX `(source, authority)` RENDERINGS** | the shell must render **both** components and must **not** infer one from the other: the five **diagonal** renderings (`Human/HumanJunior`, `Human/HumanSenior`, `Agent/Agent`, `LlmHost/LlmHost`, `System/System`) plus the **off-diagonal** *"attribution ≠ rank"* rendering (a `source` whose `authority` is **not** that source's canonical rank — **legal and persisted verbatim**). A rendered label is **attribution**, **not** a claim of who is *allowed* to edit. The six spellings are pinned in the table immediately below. | `authorship-provenance-spec.md` §2.2 (the `AuthorshipSource`/`Authority` enums), §2.3, §3 note 4 (**verbatim persistence**); `docs/specs/authorship-source-review.md` §1 |
| **4** | **THE CANONICAL-KEYED ENTITY MAP** | resolved-entity provenance is keyed by the **canonical** `(documentId, nodeId)`, read through `entity_canonical_authorship`; an **alias** key reads `None` (never `Err` for an absent key). A shell that wants an entity's provenance **reads it for the canonical** — following `resolveEntities`' returned `canonicalId` — and `ResolutionResult` itself carries **no** authorship field. | `authorship-provenance-spec.md` §2.1/§2.5 (the key discipline + the accessor's `Result<Option<Authorship>, StoreError>` shape); `gnosis.md` §4.2.9.1 |
| **5** | **THE MERGED-FACT RULE** | a merge's record carries the **whole `Authorship` of the highest-authority member** (the `max` under clause 2's order; **ties broken by first appearance in `fact_keys`**), so a merge by a **lower**-authority caller can **never downgrade** a human-authored record. The caller's presented `authorship` does **not** set it, and the merge is **not** refused for presenting a lower rank. | `authorship-provenance-spec.md` §4.2 (the user's **R-C**) |
| **6** | **WHAT THE SHELL MUST NOT ASSUME** — no lock, no rejection, no `InsufficientAuthority` | the shell must **not** assume **(a)** that a lower-authority write is refused; **(b)** that any error code naming authority exists — **`InsufficientAuthority` is RESERVED**: no variant, no `wire_code()`, no `code_table()` row, no §11 row, no transport code, no route — so a client matching on it **can never fire**; **(c)** that provenance is a **permission**; **(d)** that `re_derive_community` re-stamps or clears provenance — it **preserves it verbatim** and takes **no** parameter; **(e)** that a **v1** store artifact is readable — the format version is bumped and an old path is **REFUSED at boot** (§14.3 note 2). | `authorship-provenance-spec.md` §2.3, §2.4 (the reservation's full negative shape; the `InsufficientAuthority` sweep), §4.3 (`re_derive_community` **preserves**, takes no parameter), §5.2 (the v1 refusal), §9 (**no** live row for `A1`) |
| **7** | **THE SHELL'S OWN AUTHORITY ↔ CALLER MAPPING STAYS SHELL-SIDE (`C5`)** | **which** caller identity corresponds to **which** `{source, authority}` pair is the **shell's** mapping and is **not** engine policy: the engine holds no user-facing credentials and does no authorization. **The engine records what it is told; the shell decides what it tells.** | the `C5` boundary record — *"authorization gate → SHELL"* (`docs/research/astrographer-engine-shell-boundary.md:87`); this file's own shell-owned cells (`:227` bind/auth/TLS + loopback enforcement, `:1979` the same item in §14's list); `gnosis.md:898-903` (the engine holds no user-facing credentials) |

**§14.3 note 1 — the citation correction in clause 7 (annotation, not a rewrite).** `A1`'s cell cites clause 7's boundary as *"`engine-wire-contract.md:227`/`:1979` (the `C5` boundary cells)"*. **Measured this pass: this file carries NO `C5` cell** — its boundary list ends at **C4** (`:1955-1957`) and the only `C5` record in the repo is `docs/research/astrographer-engine-shell-boundary.md:87` (*"C5 RBAC to selective versions | SHELL"*), with the rule restated as *"GNOSIS-RBAC-EDIT-ENFORCEMENT"*'s supersession at `docs/specs/gr8-enrich-and-shell-auth-review.md:25`. **Clause 7's *meaning* is unchanged and those two citations are confirmed correct for the shell-owned **bind/auth/TLS + loopback** items they name** — clause 7 above adds the `C5` cell's true home. **Related boundary motion, recorded so the shell is not surprised:** gate-1 moves the boundary to *"**transport authentication → ENGINE; policy authorization stays SHELL**"* (`GNOSIS-ENGINE-TRANSPORT-AUTH` superseding `GNOSIS-RBAC-EDIT-ENFORCEMENT`) — i.e. the engine may later **authenticate** the shell at the transport, while **authorization** (including anything derived from `authorship`) **stays shell-side**. **This does not make `authority` an authorization input** (clause 2 stands).

**§14.3 note 2 — the fail-closed boot the shell must expect, and surface honestly.** After `A1`, a store written by the previous build (**`FORMAT_VERSION 1`**) is **REFUSED, never migrated and never partially read**: `parse_header` → `OpenError::FormatMismatch { found, expected }` → `load_corpus` → `open_store` → the bin's **`std::process::exit(1)`**, printing `gnosis-server: the durable store could not be opened: …` with the pinned diagnostic **`store format version {found} is not the expected version {expected}`** — **before the loopback bind**, so there is **no listener, no HTTP status and no port served** (`authorship-provenance-spec.md` §5.2 items 3/4). **Consequence for the consumer, stated plainly:** the shell must **not** treat an old store path as a normal start (no retry-until-ready loop, no silent empty-store fallback, no "engine absent" degrade that hides it — this is a **refusal**, deliberately distinguishable from the D2 engine-absent state), and it must **surface the diagnostic honestly** rather than masking it as a transport error. A **v2** artifact that drops the `authorship` key is likewise **fail-closed** (the `serde_json` parse-failure class, never a minted provenance).

**§14.3 note 3 — the six renderings, pinned.** The `source` dimension has **four** variants (`Human`, `Agent`, `LlmHost`, `System`) and `authority` has **five** ranks (clause 2), so the renderable pairs are 20 — of which **six** are the ones the unit's contract requires the UI to label **distinctly**: the **five diagonals** plus **one off-diagonal class**. The `Authorship` values serialize **verbatim** (store types carry **no serde rename** and no `#[serde(default)]`), so these are the exact tokens:

| # | rendering (`source` / `authority`) | how the shell must read it |
| --- | --- | --- |
| **1** | `Human` / `HumanJunior` | a person's contribution at the **junior** rank — attribution and rank agree |
| **2** | `Human` / `HumanSenior` | a person's contribution at the **senior** rank — the **top** of the order |
| **3** | `Agent` / `Agent` | an agent's contribution — attribution and rank agree |
| **4** | `LlmHost` / `LlmHost` | the local LLM host's contribution — attribution and rank agree |
| **5** | `System` / `System` | the **engine's own** choice (the automatic path, e.g. an engine-chosen canonical) — the rank is the **floor**; read it as *"the engine, not a person, is the author"*, **never** as an empty/absent value and **never** as an error |
| **6** | **OFF-DIAGONAL** — any `(source, authority)` pair whose `authority` is **not** that source's canonical rank (a source spelling such as `Human` presented with a rank such as `System`, `Agent` or `LlmHost`; likewise a `System` source under a human rank) | **"attribution ≠ rank"**: **legal, persisted verbatim, and round-tripped**. Render **both** components; **infer neither from the other**; do not "correct" the pair, do not coalesce it into a diagonal label, and do not read it as a defect or as a forged record |

**Rendering discipline (the one rule that binds all six):** a rendered label is **attribution** — *who/what authored the record* — and it is **never** a claim about who is *allowed* to edit it (clause 6(c)). The off-diagonal row is **not** a defect class: it is the presentation the shell is most likely to render wrong, which is why clause 3 names it as one of the six.

**§14.3 note 5 — this appendix's figures, checked against the landed build (PROOFREADER gate (A1), gate 7, 2026-09-22).** The appendix's own claims were audited against the landed tree this pass, and **all of them hold**: the **clause count is 7** (the table above, clauses 1–7, one per `authorship-provenance-spec.md` §10 clause — counted directly). **The clause count, the six-rendering table and every figure it states about `A1` are unmoved** — this note corrects no figure and adds none of its own.
***(PROOFREADER gate (A1), 2026-09-22 — THREE POSITIONS THIS FILE PRINTS ELSEWHERE ARE STALE, FOUND WHILE AUDITING §14.3, AND ARE NAMED HERE RATHER THAN SILENTLY LEFT; each is kept in place above as its dated record.*** **(a) `src/wire/error.rs:990`** — cited by `authorship-provenance-spec.md` §2.4 item 3 and §13's census for `code_table()`'s **22 rows**: in the landed tree that file is **214 lines** and **`pub fn code_table()` is at `:94`** (its 22 `WireCodeRow` literals at `:96-213`), so **the row count `22` is confirmed while the `:990` anchor resolves to nothing**; `wire_code()` is at `:20-48` and `from_wire` at `:55`. **(b) `§14.3 note 2`'s `FORMAT_VERSION` half** is correct as written (`1 ⇒ 2`, refuse-not-migrate, the `FormatMismatch` → exit-1 diagnostic **before the bind**), and the landed positions behind it are `src/store/durable.rs:274` (the constant), `:326-331` (the mismatch), `:188` (the variant) and `src/bin/gnosis_server.rs:896-897` + `:1013` (the exit and the bind) — the spec's §5.2 prints the pre-landing positions, cross-walked at that file's §13 note 2. **(c) `§14.3 note 4`'s `route_bijection()`** claim — **"stays at its landed count, unmoved by `A1`"** — is confirmed: the landed table carries **17** rows (`src/server.rs:79-97`, `11` CRUD + `3` retrieval-trio + `3` U4), and **`A1` adds none**. **This note adds no route, no wire field, no code, no §11 row and no lib-visible item, and it changes no clause of §14.3.***)***

***AUTH LANDING (2026-09-22 — gate-5 fix, `RED-1`; dated record): **ONE CLAUSE OF THE `A1` MARKER ABOVE IS SUPERSEDED IN FACT, and only that one:** its *"no sentence in this file claims the residual-divergence paragraph is §14's last paragraph or the `---`'s immediate predecessor"* was true at that pass's bytes, and **after this pass it is not** — **`§14.5` (the `AUTH` consumer appendix, `engine-transport-auth-spec.md` §10's six clauses) now follows that paragraph**, so the paragraph is **not** §14's last block and the `---` that once closed the region sits **above** `### 14.5` rather than immediately after the paragraph. **Everything else in that note holds unchanged and is re-affirmed** (the `code_table()` `:94` landing, the `FORMAT_VERSION` chain, the **17**-row `route_bijection()` reading at `A1`'s time), and **this marker adds no route, no wire field, no code, no §11 row and no lib-visible item**.***

**§14.3 note 4 — the routing / wire-parameter half is NOT in this appendix (so nothing here is mistaken for it).** `A1`'s seven surfaces are **lib-only and unrouted** (`src/server.rs`'s `route_bijection()` was left at its landed 17 rows by `A1`, which adds none), and **`authorship` therefore never crosses the wire in `A1`**. The **wire-parameter half rides `A2`** — its new live row `R-L9`, the `17 ⇒ 21` route arithmetic, the verbatim-equality guard, and `authorship`'s presence in the request/response shapes of the routed methods. **In force, the `A2` half has its own appendix — the `### 14.4` subsection that follows this note** (the `A1` §14.3 precedent), which is where the shell's contract for the four `POST /graph/…` routes, the required `authorship` argument, the equality guard, the merge's at-least-once retry pin, the read-route exclusion and the commit token's meaning now lives. **This note records only the boundary between the two appendices — that §14.3 states the `A1` half and defers the routing half — so that nothing in §14.3 is mistaken for a claim about the routed routes.** ***(A2 LANDING, 2026-09-22 — TWO CLAUSES OF THIS NOTE ARE SUPERSEDED, AND THE SUPERSEDED TEXT IS KEPT VERBATIM HERE AS THIS FILE'S DATED RECORD: *"the **18** count sites"* and *"**`A2` is not authorized, not specced and not landed, and this appendix pins nothing about it**"*. **In force: the census is `22 = 13 + 9`** — **13** count sites that redden under `17 ⇒ 21` plus **9** `ENGINE_ENDPOINTS`-sourced assertions that stay green (`a2-override-routes-spec.md` §4.1/§4.2/§4.3; the `18` was the change-analysis's figure, superseded there too and kept as *its* dated record) — **and `A2` is SPECCED AND LANDED**, its gate chain having run through gate 5 (`docs/specs/a2-override-routes-spec.md`; `docs/specs/a2-override-routes-greens.md`), so the count sites are the sites `A2`'s landing re-derived to `21`/`17 + 4` and not an authorization question. **What does NOT move:** the boundary this note draws (the `A1` half is here, the routed half is §14.4), `A1`'s own seven-surface and appendix content, the `17 ⇒ 21` arithmetic, the guard, and the live row `R-L9`. **`A2` adds no count to this note's own appendix:** §14.4 states 5 clauses, no route of its own beyond the four it records, and no §11 row (the map stays **22** rows).***)** **Cross-references for the shell's own half:** the consumer ask is `docs/HANDOFF.md`'s consumer-side ask (which gains `A1`'s half per `authorship-provenance-spec.md` §11 item 4); the canonical contract `docs/specs/gnosis.md`'s §4.2.8/§4.2.9/§4.3 do **not** yet mention `authorship` (an upstream ask, §11 item 5 — this repo must not edit the canonical copy). **The shell's ask in one sentence: adopt this appendix and author your own spec for the two halves that are yours** — the **per-action authority ↔ caller mapping** (clause 7) and the **six-rendering display semantics** (clause 3) — rather than asking the engine for a patch.

### 14.4 Appendix — the consumer-facing interface of the override / traversal routes unit (`A2`): the four `POST /graph/…` routes, the required `authorship` argument and the equality guard (2026-09-22)

**Authority.** `docs/specs/a2-override-routes-spec.md` **§10** (the *"consumer appendix — 5 clauses, clause-name-first, owed at `engine-wire-contract.md` §14.4"* cell, its clause/authority table, and its **§10 note 1** — the same-unit obligation on THIS file) and `docs/specs/gr8-enrich-and-shell-auth-review.md` §POST-RECORD UPDATE 1 (the user's R-B/R-C/R-D rulings) — this appendix is that cell's deliverable, landing here. **`A2` is specced and LANDED, and its gate chain has run through gate 5** (`docs/specs/a2-override-routes-spec.md`, `docs/specs/a2-override-routes-greens.md`).

**What it is, and what it is not.** The **consumer-facing half** of `A2`, delivered in this repo as an **ask + appendix** — the §14.3 precedent, beside §14.1/§14.2/§14.3, and **never** as the shell's own spec (the shell authors its half). The **5 clauses below are `A2`'s 5 clauses**: clause *n* is `a2-override-routes-spec.md` §10 clause *n*, by clause name. **The semantics live in `A2`'s cells and are cited there, not restated here** — this appendix records **what the shell may rely on** and **which cell owns each claim**, for the half the shell must implement **after `A2` lands**. Per §10 note 2 (and §14.2/§14.3's own posture rule) it adds **no route, no wire field beyond `A2` §3.4's shapes, no variant, no error code, no §11 row, no golden and no lib-visible item**, and it changes no route behaviour — so this file's section count and every census figure stand. **It is DOC-LAYER ONLY (RCA-12)** and writes no `src/`, no `tests/`, no `Cargo.toml` and no tracker.

**The wire key convention this unit pins (one rule, stated once, because the store types and the wire bodies now differ).** The **STORE** types stay **byte-frozen and `snake_case`** (`Community`/`ResolutionResult`/`Fact`, unchanged by `A2`); the **WIRE** bodies are **`camelCase`** — `community_id ⇒ communityId`, `wiki_id ⇒ wikiId`, `canonical_id ⇒ canonicalId`, `fact_key ⇒ factKey`, `document_id ⇒ documentId`, `node_id ⇒ nodeId`, `updated_at ⇒ updatedAt` — which is the same convention `A2` §3.1 item 3 pins for the **payload/args** keys. **`authorship`'s two INNER keys do not move: they stay `source` and `authority`** (the `A1` enum spellings, verbatim, no `rename_all`, so the persisted corpus round-trips to the wire and back unchanged — which is the `A2` §3.3 reading of the two token tables).

| # | clause name | what the shell may rely on (owned and defined by `A2`'s cell) | cites |
| --- | --- | --- | --- |
| **1** | **THE FOUR OVERRIDE ROUTES AND THE REQUIRED `authorship` ARGUMENT** | four new routes exist, one per manual-override surface — `POST /graph/communities`, `POST /graph/communities/:id/summary`, `POST /graph/entities/resolve`, `POST /graph/facts/merge` — and **every** one of them **requires** `authorship` (`{"source": …, "authority": …}`, the §14.3 clause-3 token spellings) **and** `caller`; a request missing either, or carrying an unknown `source`/`authority` token, or a wrongly-typed `authorship` (not an object), is a **request-decode refusal: transport 400 `invalid_envelope`, never `invalid_json`** — so a caller **cannot** reach the engine without presenting provenance and the engine never sees a defaulted one. The route's response carries the **authored record**: a `Community` body on routes 1–2, a `Fact` body on route 4, and on `resolveEntities` the frozen `{merged, aliases, canonicalId}` tri-field body **plus** one `authorship` key carrying the value recorded for the canonical. The `caller` and the `authorship` are **distinct** and the engine compares **neither** against the other. | `a2-override-routes-spec.md` §2.2 (the four rows, verbs, paths, handlers), §3.1/§3.2 (the F2 envelope, the required-argument decode rule), §3.3 (the token spellings), §3.4 (the response shapes), §3.6 (`caller`); `engine-wire-contract.md` §14.3 clause 1 |
| **2** | **THE EQUALITY GUARD — A WRITE MUST PRESENT WHAT WILL BE RECORDED** | these four routes are **compare-and-set in the caller's terms**, and the guard is the contract's non-vacuity condition: `presented` must **equal** the value the engine will record, or the call is **400 `validation_error`** — a refused call **records no provenance, moves no revision, appends no journal entry, advances the epoch not at all and moves no `updated_at`**, and the guard is the **last** refusal and the first write. **Its client-visible consequence, which the shell must plan for: a client that wants to change or set a record's provenance on the two overwriting routes and on `resolve_entities`' caller-named branch must PRESENT THE VALUE ALREADY RECORDED (read-before-write), because a differing presentation is refused rather than honoured.** Consequences the shell must plan for: **(a)** the **read-before-write discipline** — to update an existing record the client must first **read its current authorship (lib-side, clause 4) and present exactly that**, and it holds equally for **setting** provenance on a row the shell did not write, on the two overwriting routes and on `resolve_entities`' caller-named branch; **(b)** `resolve_entities` with **no** `canonicalId` records `{System, System}` and admits **only** exactly `{System, System}`, so the client must present `System` for the engine-chosen branch; **(c)** a **merge's** recorded value is the **`max`** of the named facts' authorities (whole `Authorship`, ties by first appearance), and the client must present **that**; **(d)** this is **equality, not rank** — no ordering is consulted, so an **equal-authority** presentation is accepted whatever its rank (a matching lower rank included) while a **higher**-authority presentation that DIFFERS is **refused**: the guard refuses a *different* presentation, never a *lower* one; **(e)** it is **NOT the lock** — no rank arbitration exists, nothing is refused by rank, and `InsufficientAuthority` stays RESERVED. **No new fail-state:** the refusal is an *instance* of the landed `ValidationError`, so no variant, no `wire_code()` arm, no `code_table()` row, no transport code and no §11 row are added — **§11's map stays 22 rows**. | `a2-override-routes-spec.md` §5.1 (the hole, whose carrier is route 2), §5.2 (the per-route predicate and its ONE home), §5.3 (the refusal, its timing and the acceptance biconditional), §5.4/§5.5 (the rejected rank gate, and the residual); `engine-wire-contract.md` §14.3 clause 2 |
| **3** | **THE MERGE'S AT-LEAST-ONCE RETRY SEMANTICS** | *"a merge is **at-least-once**: retrying the same merge is safe and the merged record converges element-wise (`factKey`, `value`, `citations`, `authorship` all **equal**), but **each successful call is its own committed mutation** — so the **journal grows by one entry** and the **commit token differs**; **`updated_at` is NOT the discriminator** (the second call re-stamps it, and the two values agree only where the clock's resolution hides the interval). A client **MUST** use the **returned commit token** (never an assumption of exactly-once or of a no-op), **MUST NOT** treat a second `200` as an error, and **MUST NOT** treat a `409` as a transient failure to retry: `conflict` means *conflicting values with no resolution* — a different request. A **`503 persistence_unavailable`** is the opposite case: **nothing landed** and the same request **MAY** be retried at the same `base_revision`."* The journal/epoch observables are per-call on an in-memory store; on a durable store the delta is one entry per call until the retention window trims. **(i) the commit token on these routes — what it is and what it is not (the token's definitional facts, which this clause owns).** Each of the four responses is an **envelope, not a bare body**, and every one of them is mutating, so `resultVersion == 2` and `commitToken` is **present and required** on all four, spelled as the **decimal string** of a `u64`. **The token is the `seq` that THIS OPERATION'S OWN COMMIT published** — it is returned **by the operation that committed**, in that operation's own return value (the `seq` is the 2nd tuple term on routes 1, 2 and 4 and the 3rd on route 3), and it is **never** obtained from a handler-side read taken after the mutation. **It is never a revision and never a coherence token:** it identifies **which mutation landed**, not which state a record is in, and it is not comparable across routes as a freshness ordering. **A refused call carries NO token at all** (its refusal has no result payload) — which is exactly why the token, not the `200`, is what a client uses to decide whether a mutation landed. **This is the token the quoted rule above requires the client to use, and this sub-point is why the rule reads *"never an assumption of exactly-once or of a no-op"*: the token moves on EVERY successful call, so the returned token — not the status code alone — is what tells a caller which mutation its result belongs to.** ***(A2 LANDING, 2026-09-22 — MOVED VERBATIM, NOT REWRITTEN: this sub-point is this table's landed row 5's own content, kept word-for-word and re-homed here because `a2-override-routes-spec.md` §10's **clause 3** is the clause that speaks of the token (*"each successful call is its own committed mutation — `updated_at`, the journal head and the **commit token** all move … MUST use the returned commit token"*, above), while §10's clause 5 is the `C5` mapping. Row 5 is in force clause 5; the token's citations travelled with this text and are in this row's cites cell.***)*** | `a2-override-routes-spec.md` §6.2 (the pin), §6.3 (the observables, branch 1 and the refusal branch), §6.4 (the caller's rule; the rejected alternatives); `engine-wire-contract.md` §11's 22nd-row clause (i); **the token's own citations, moved from row 5 with the text:** `a2-override-routes-spec.md` §3.4 note 1a (the envelope and `resultVersion == 2`), §3.4 note 1a(i) (the producer, the four checked operations' return shapes and the negative — no `committed_seq()` in the four handlers), §3.4 note 1a(ii) (the carriage); `ENGINE-COMMIT-TOKEN` (`docs/decisions.md:103`) |
| **4** | **WHAT THE SHELL MUST NOT ASSUME — no read route, no lock, no fact-writing route** (and no read route returns provenance) | **(a)** **no** read route returns provenance: the traversal/community reads (`getCommunity`/`listCommunities`/`getCommunityContext`/`communityState`/`reDeriveCommunity`) and the fact and triple reads are **lib-visible and deliberately UNROUTED** — the route surface is closed at **21** rows — so a cold-starting shell **cannot read a record's authorship over the wire**, and it must read provenance **only from what a WRITE returns** (clause 1's response carriage: a shell's own last write is its own cache entry). **The remedy for a record the shell did not write is a lib-side read, or a follow-on route unit; it is NOT an error-recovery path** — the refusal's body carries only `{code, message}` and its `validation_error` message is unpinned, so the guard's 400 is **indistinguishable from any other `validation_error`** and cannot be parsed for the value. **(b)** **no** fact-writing route exists (`createFact`/`updateFact`/`proposeCandidateFact` stay lib-only), so a shell cannot mint a `Fact` over the wire — the only wire path to a `Fact` is `POST /graph/facts/merge`. ***(ER-01W W1 + ER-02 W3/W4, 2026-12-16/17 — THIS SUB-CLAUSE IS SUPERSEDED IN FACT AND IS KEPT VERBATIM AS ITS DATED RECORD: `POST /graph/facts` (row 31) mints a fact, `POST /graph/facts/:fact_key/update` (row 32) rewrites its value/citations under an optional precondition, and `POST /graph/facts/:fact_key/delete` (row 33) retires it; only `proposeCandidateFact` stays lib-only. The consumer-facing shapes are §14.8 (create) and §14.9 (lifecycle).)*** **(c)** `setReferenceState`, `declareSegment` and `addTriple` are **not** routed. **(d)** the lock is **RESERVED**: no rank arbitration exists, nothing is refused for a low rank, and no authority error code exists. **(e)** ***(A2 LANDING, 2026-09-22 — CLAUSE-NUMBERING, NOT CONTENT: this clause states `a2-override-routes-spec.md` §10's **clause 5**, landed here when this table's row 5 was the token row. In force the clause-name-first home is **clause 5 below**, and this clause is kept VERBATIM as this row's dated record — it is not withdrawn, and it asserts nothing clause 5 does not.***)*** the **`C5` mapping is unmoved and remains the shell's**: **which** caller identity corresponds to **which** `{source, authority}` pair is the shell's mapping, not engine policy — the engine records what it is told and validates only **equality with the record** (clause 2) — while **transport authentication is the engine's** and **policy authorization stays the shell's**. The shell's mapping therefore **determines** whether a given caller can update a given record: policy upstream, consistency downstream. | `a2-override-routes-spec.md` §7.1 (the read-route exclusion and its measured basis), §7.2 (the §4.2.8.1 exclusions), §7.3 (the fact-writing surfaces), §5.4 item D + §3.6 (the guard is not a rank gate; the engine compares `caller` against `authorship` nowhere), §5.5 item 3 (the residual and its only executable remedy); the `C5` record `docs/research/astrographer-engine-shell-boundary.md:87`; `GNOSIS-RBAC-EDIT-ENFORCEMENT`; `GNOSIS-ENGINE-TRANSPORT-AUTH` (§14.3 note 1's boundary motion) |
| **5** | **THE SHELL'S AUTHORITY ↔ CALLER MAPPING STAYS SHELL-SIDE (C5), AND IT DRIVES THE GUARD** | **which** caller identity corresponds to **which** `{source, authority}` pair is the **shell's** mapping and is **not** an engine policy — the engine records what it is told and validates only **equality with the record** (clause 2). The shell's mapping therefore **determines** whether a given caller can update a given record, which is the intended division: policy upstream, consistency downstream. **What the mapping drives is the guard's PRESENTATION, and never a rank arbitration:** it decides *what the shell tells the engine on a caller's behalf* (clause 1's required `authorship`), and the guard then compares that presentation against what will be recorded (clause 2) — so **the lock stays RESERVED** (clause 4(d)), no rank is consulted on these routes, and no authority error code exists. A shell that reads its own mapping as an engine-enforced permission model is wrong in exactly one direction: the engine **never refuses a presented rank**, it refuses a **presentation that DIFFERS** (clause 2(d)). ***(A2 LANDING, 2026-09-22 — RE-NAMED AND RE-CONTENTED IN PLACE, CLAUSE-NAME-FIRST: `a2-override-routes-spec.md` §10 is this appendix's authority and this row is its **clause 5**, so this row's clause-name cell is §10's clause-5 name and its content is §10 clause 5's own. **The clause-name cell this row landed with read **"THE COMMIT TOKEN ON THESE ROUTES — WHAT IT IS AND WHAT IT IS NOT"**, and its content cell carried the commit token's definitional facts; that wording is MOVED VERBATIM to **clause 3's sub-point (i)** above, where the clause that speaks of the token (its own *"each successful call is its own committed mutation — `updated_at`, the journal head and the **commit token** all move … MUST use the returned commit token"*) is the in-force home, and the token's citations moved with it. The `C5` half of §14.4 is carried by clause 5 alone in force; the mapping clause that rode clause 4 is clause 4's dated record.***)*** | `a2-override-routes-spec.md` §10 clause 5; **§5.4 item D of that file** (the chosen guard's *"NOT the lock: no rank ordering is enforced"*) and **§3.6's last sentence of that file** (*"the engine compares `caller` against `authorship` nowhere"*) — the two clauses that carry the rule §10 clause 5's `cites` cell points at (its `§5.6` spelling is the superseded pointer, §10 clause 5's own SF-5 marker); the `C5` record `docs/research/astrographer-engine-shell-boundary.md:87` (*"authorization gate → SHELL"* — the C5 boundary cell's true home, this file's own boundary list ending at C4); `GNOSIS-RBAC-EDIT-ENFORCEMENT`; this file §14.3 clause 7 (the same rule, stated for `A1`'s surfaces) |

**The residual divergence: a HOST-RUNTIME property, not a wire defect — CONSUMER-side adjudication, owner = the SHELL.** The consumer's engine client is an 11-method CRUD proxy whose read methods issue a GET-with-a-body that **Node/undici rejects while Electron/Chromium permits** — that is a property of the **consumer's HTTP client runtime**, **unverifiable from this role** (cross-repo), and it is recorded consumer-side as a host confirm-in-app item, **not** a handoff. **Consequence, stated plainly: there is nothing for the engine to fix and no enforcement change is made.** The engine cannot adjudicate it — it never sees a client that refused to send — and the divergence cannot be removed by re-classifying a route: `GET /documents/:id`, `GET /documents` and `GET /wikis/:id` carry **required** body args and `GET /wikis` carries a required envelope, so the posture is the path's, not an accident. **The engine's residual obligation is bounded to three things and nothing more:** (1) keep decode errors structured and transport-level (§7.1, landed); (2) keep this posture table accurate if a route ever changes; and (3) change the wire — a **method/route amendment unit** per `p2` §5.2's amendment rule (`route_bijection()` + the live `router()` + the `P-IM-3` conformance/property assertions **and** the 5 count assertions, `p2` §5.2:654-661) + a **P1a wire-version decision** (`p1a` §7) — **only if** the consumer asks for read routes that take no body (e.g. param- or path-carried read args) and the user authorizes it. **Until then the only consumer-side routes are: send the body from a runtime that permits it (Electron/Chromium), or restate the read methods against the existing posture.** Cross-references: `p1a` §4.2/§7/§8/§10 (the frozen wire + paths + the read/mutating split); §7.1 (the decode-error body this table's last column reuses); `docs/specs/p2-gnosis-server.md` §5.2/§5.5 (the routing amendment rule + the decode-error shape); `docs/defects.md` **P-1** (the absent body cap, OPEN); record §7(v)/§15.2 step 6.

### 14.5 Appendix — the consumer-facing interface of the transport-authentication unit (`AUTH`): the spawn-channel token, the Bearer header, the SSE reader switch, the `401` surfacing and the boundary (`2026-09-22`)

**Authority.** `docs/specs/engine-transport-auth-spec.md` **§10** (the *"consumer appendix — 6 clauses, clause-name-first, owed at `engine-wire-contract.md` §14.5"* cell, its clause/contract table, and its **§10 note 1** — the same-unit obligation on THIS file) and `docs/specs/gr8-enrich-and-shell-auth-review.md` §POST-RECORD UPDATE 1 (the user's **R-A** acceptance, `:53`: the spawn-channel exposure is **ACCEPTED and DOCUMENTED**, the `0600`-file remedy being refused as costlier) — this appendix is that cell's deliverable, landing here. **`AUTH`'s gate chain has run through gate 5** (`docs/specs/engine-transport-auth-spec.md`; `docs/specs/engine-transport-auth-greens.md`), and the engine-side contract that owns every clause below is that unit's spec.

**What it is, and what it is not.** The **consumer-facing half** of `AUTH`, delivered in this repo as an **ask + appendix** — the §14.3/§14.4 precedent, beside §14.1/§14.2/§14.3/§14.4, and **never** as the shell's own spec (the shell authors its half). The **6 clauses below are `AUTH`'s 6 clauses**: clause *n* is `engine-transport-auth-spec.md` §10 clause *n*, **by clause name**. **The semantics live in `AUTH`'s cells and are cited there, not restated here** — this appendix records **what the shell may rely on** and **which cell owns each claim**, for the half the shell must implement **after `AUTH` lands**. Per §10 note 1 (and §14.2/§14.3/§14.4's own posture rule) it adds **no route, no wire field, no error code, no §11 row, no `StoreError` variant, no `DecodeError` variant, no golden and no lib-visible item**, and it changes no route behaviour, no route count (**21** rows) and no error vocabulary (`401` + `code == "unauthenticated"` is the **transport** outcome `AUTH` owns; it is **not** a §11 row) — so this file's section count and every census figure stand. **It is DOC-LAYER ONLY (RCA-12)** and writes no `src/`, no `tests/`, no `Cargo.toml` and no tracker.

**The one wire fact this appendix's clauses rest on, stated once (because it is the only engine-side grammar they touch).** The token is presented on a **header**, not in the route's input: the request carries `Authorization: Bearer <token>` — the header name is case-insensitive per HTTP, the **scheme** is matched case-insensitively (`Bearer`/`bearer`/`BEARER`), **exactly one** space follows it, the **token is case-sensitive** (64 lower-case hex characters), and **exactly one** `Authorization` header value is required (repeated values are refused). **No query parameter, cookie, body field or custom header is a token carrier**, and **`GET /engine/status` is the only route reachable without the token**. The engine compares **equality only** — never a rank — and every failing presentation is answered by **one byte-identical response**: `401`, `Content-Type: application/json` **exactly**, body `{"code":"unauthenticated","message":"…"}` with `code` pinned and `message` **deliberately unpinned** (a client must not parse it). *(`AUTH` §4.6, §5.1/§5.2; `engine-wire-contract.md` §7.1 — the one shared transport body shape and media type.)*

| # | clause name | what the shell may rely on (owned and defined by `AUTH`'s cell) | cites |
| --- | --- | --- | --- |
| **1** | **SECRET ACQUISITION** | the engine hands the token over as **one line on the spawned process's stdout**, written and flushed **before the port answers**: `gnosis-server: transport token: <64 lower-case hex characters>`, **one line, once per boot**. The shell must **read exactly that one line, take the remainder after the fixed prefix, and treat the token as OPAQUE** — not trimmed, case-folded, decoded or re-encoded — as the **first frame-matching** stdout line (a later diagnostic line may precede it, and there is **at most one** such line per boot). It must **never log the token, never echo it, never write it to a file, a crash report, a bug-report dump or a UI diagnostic**. **A re-spawn yields a NEW token and the prior one is DEAD:** re-read the line on every spawn — a token from an earlier boot is refused, so a cached token is not a retry, it is a `401`. | `engine-transport-auth-spec.md` §3.1/§3.3 (the mechanism + the step-14b hand-over), **§7.2/§7.3** (the 64-hex encoding + the exact frame), **§7.4** (never logged/echoed/persisted), **§7.5** (per-boot regeneration); `engine-wire-contract.md` §14.3 clause 7 / §14.4 clause 5 (the boundary this does **not** move) |
| **2** | **THE BEARER HEADER** | **every** request **except** `GET /engine/status` must carry `Authorization: Bearer <token>` — **all** CRUD routes (the eleven document/wiki paths), **all** four override routes (`POST /graph/…`), `POST /rag/query`, **both** SSE paths and **both** paged reads. The header's name and form are as stated in the paragraph above (`Bearer`, one space, case-sensitive token, exactly one value). The engine validates **equality only** — never a rank — so a valid token is admitted whatever the caller's identity, and an equal-but-lower-authority presentation is never refused on that ground. `GET /engine/status` is the **only** token-less route, the correct readiness probe, and it never returns engine content. | `engine-transport-auth-spec.md` §4.1/§4.2 (one outermost per-request layer over every route, the exempt path compared byte-for-byte), **§4.6** (the header grammar and its eleven failing forms), §4.5/§13.1 `P-SM-12` (the exempt route's no-content predicate); `engine-wire-contract.md` §14.4 clause 2 (equality, not rank) |
| **3** | **THE SSE PATHS MUST STOP USING `EventSource`** | `GET /rag/stream` and `GET /changes` require the **same** header, and **`EventSource` cannot carry a custom header** — so both paths must be read with a **fetch-based reader** that sets `Authorization: Bearer <token>` explicitly, with **NO auto-reconnect**: a reconnect that does not re-attach the header answers `401`, and a browser's silent retry would turn an authentication failure into a stalled stream. On `401`, **re-handshake** (re-read the hand-over line from a fresh spawn — clause 1's new-token rule) or **fail loud**; never retry silently. The engine's half is *"refused before the stream opens"* (`AUTH` §9.2 note 2): a token-less or wrongly-tokened stream request is answered `401` with **no** `text/event-stream` and **no** frame, and the **consumer's reader** is the half no engine-side test can carry. | `engine-transport-auth-spec.md` §10 clause 3, **§9.2 (ii)/note 2** (the engine's pre-stream refusal and the consumer's half), §14 item 6 (the consumer's half has **no** engine-side proof); `docs/specs/p2-gnosis-server.md` §5.5/§7.2 (the SSE error-frame posture) |
| **4** | **ERROR SURFACING — `401` IS A HANDSHAKE FAILURE, NEVER A SILENT DEGRADATION** | a `401` whose body's `code` is **`"unauthenticated"`** means *the engine is up and did not accept this transport's token*: the remedy is **re-handshake** (re-read clause 1's line from a fresh spawn) or **fail loud** to the operator. It must **never** be swallowed, silently retried, cached as an empty result, or mapped to a *"no data"* state. The body carries `code` and `message`; **`code` is the pinned discriminable token and `message` is unpinned renderer detail that must not be parsed**. The engine's **other** transport code, `resync_required` (`400`, the paginated reads' cursor refusal), is a **different class** — do not conflate them. | `engine-transport-auth-spec.md` §5.1 (the byte-pinned outcome), **§5.2** (the `message`'s constancy and forbidden contents — the anti-oracle rule), §5.3 (the code's spelling, its `401`, and the `resync_required` distinction), §10 clause 4 |
| **5** | **THE D2-FALLBACK DISTINCTION — THREE DIFFERENT FAILURES, THREE DIFFERENT REMEDIES** | a **transport authentication failure** (`401 unauthenticated`) ≠ **`EngineUnavailable`** (the engine down or unreachable) ≠ the shell's **local `rag.*` fallback** (a deliberate offline behaviour). They are distinguishable and must be distinguished: `401` ⇒ the engine is **up** and **rejected this caller** (re-handshake or fail loud, clause 4); a connection failure ⇒ the engine is **not up** (start it, or take the documented local fallback); the local fallback ⇒ a **policy** choice the shell made, **never** an error path and **never** triggered by a `401`. A fallback that fires on `401` would silently convert an authentication failure into fabricated answers. | `engine-transport-auth-spec.md` §10 clause 5, §14 item 6; `docs/specs/gnosis.md`'s D2 engine-absent posture (the fallback is the shell's); `engine-wire-contract.md` §14.4 clause 5 (policy stays shell-side) |
| **6** | **THE AUTHORITY ↔ CALLER MAPPING STAYS THE SHELL'S (C5)** | **which** caller identity corresponds to **which** `{source, authority}` pair — and which caller may edit what — **remains the shell's policy** (§14.3 clause 7 / §14.4 clause 5). The engine now **authenticates the transport** (this unit) and still **authorizes nothing**: it holds no user-facing credentials, compares no rank, and its `caller` field is still a decode-layer presence check dropped before dispatch. **The token proves possession of the spawn channel, NOT identity** — a shell that reads a `401`-free response as *"this user is authorized"* has inverted the boundary. | `engine-transport-auth-spec.md` §10 clause 6, §0/§6.3 cell 6 (the `C5` amendment: **transport authentication → ENGINE; policy authorization stays SHELL**), §13.1 `P-IM-44`'s equality-only reading; `engine-wire-contract.md` §14.3 clause 7 + §14.4 clause 5; `docs/research/astrographer-engine-shell-boundary.md:87` |

**§14.5 note 1 — the ACCEPTED EXPOSURE (`R-A`), stated for the consumer because it is the shell's to avoid.** The spawn-channel hand-off has one **accepted, documented** residual: **a launcher that redirects the child's stdout — or an operator's terminal scrollback — leaks the token.** `AUTH`'s §3.4 and §14 item 1 record both trigger forms (a redirect to a world-readable file; an interactive start with no redirection, whence the line enters the emulator's scrollback buffer, any active session log and any screen share), the user's **acceptance** of the class, and the refusal of the `0600`-file alternative **on price**. **It is DOCUMENTED, not engineered around**, and **no engine-side test can detect either form** (the launcher and the terminal are outside this repo). The consumer-side mitigation is **clause 1's never-log / never-echo / never-persist list** — and the shell must **not** treat a leaked token as harmless: it is a bearer credential for every non-exempt route for the life of that boot. **Second half of the same note, because it is the clause that must not be over-read: the token is NOT in any response and NOT in any log.** The engine's `401` body, `Content-Type` and status are **byte-identical** across every failing presentation and carry **no** token byte (nor any prefix of one), `/engine/status` carries no store content and no token material, and the hand-over line is the token's **only** engine-side surface. *(`engine-transport-auth-spec.md` §3.4, §5.1/§5.2, §7.4, §14 item 1; the live sweep is `R-L10` criterion (vi).)*

**§14.5 note 2 — the clause count, the clause names and the placement, checked against the bytes (gate-5 pass, 2026-09-22).** The appendix's **clause count is 6** (the table above, rows `1`…`6`, one per `engine-transport-auth-spec.md` §10 clause), and the six **clause names are that §10 table's names VERBATIM AND IN ORDER, and clause-name-first** — *SECRET ACQUISITION*; *THE BEARER HEADER*; *THE SSE PATHS MUST STOP USING `EventSource`*; *ERROR SURFACING — `401` IS A HANDSHAKE FAILURE, NEVER A SILENT DEGRADATION*; *THE D2-FALLBACK DISTINCTION — THREE DIFFERENT FAILURES, THREE DIFFERENT REMEDIES*; *THE AUTHORITY ↔ CALLER MAPPING STAYS THE SHELL'S (C5)*. **Instrument:** this appendix's table read against §10's table (six names, same order, same wording), plus this file's own clause rows. **Placement:** `### 14.5` lands **after §14.4's appendix and its region-level *residual-divergence* paragraph (`:2071`)** and **before the §14.4 proofreader note, which is the last block before `## 15`** — i.e. the region's blocks in force read §14.4's appendix → the residual-divergence paragraph → **§14.5** (+ this note) → the §14.4 proofreader note → `## 15`, with the `---` this appendix landed **immediately before `### 14.5`** kept as the boundary the insertion followed (the §14.3/§14.4 precedent's position, one region down). **The one reading this supersedes, stated so no reader has to reconcile it:** the pre-insertion `---` that closed the region is retained as this file's dated record, so a reader who finds the `---` **above** `### 14.5` instead of below it has found that record, not a second region close. **What this note and this appendix do not do:** they move no heading, paragraph or figure; they add **no** route (the surface stays **21** rows *(**`U5-INDEX-AVAILABILITY` DATED-RECORD CALL-OUT, 2026-09-27 — this is a `2026-09-22` `AUTH`-time record of what that pass did and owes **no marker and no edit** (see §14.6's closing DATED RECORD paragraph); it is **superseded in fact**: the surface is **22** rows at `src/server.rs:86-126` with **19** `.route(` calls at `src/bin/gnosis_server.rs:1042-1081**)*), **no** wire field, **no** error code, **no** §11 row, **no** variant (neither `StoreError` nor `DecodeError`), **no** golden and **no** lib-visible item; and they change no clause of §14.1–§14.4. **The one thing they DO add is a section — `§14.5` — so §14's own heading list now reads §14 → (§14.1, §14.2, §14.3, §14.4, `§14.5`) → §15**, and the §14.4 note's *placement* item (whose *"the landed order in §14 is … → the residual-divergence paragraph → `---` → `## 15`"* reading is now that pass's dated record) is superseded **only as to where the `---` sits relative to a heading**, never as to any clause it audits. **`AUTH` §6.3 cell 5 is the edit that owed this appendix** (`engine-transport-auth-spec.md` §6.3 cell 5), and `docs/HANDOFF.md`'s consumer-adoption row (`:99`) carries the **ADOPT §14.5** ask (that spec's §6.3 cell 8's second half, F-15) — **no engine-side test can assert the shell's half** (`AUTH` §14 item 6).

***AUTH LANDING (2026-09-22 — gate-5 fix, `RED-1`; dated record): **THIS NOTE'S PLACEMENT ITEM IS SUPERSEDED AS TO WHERE THE REGION'S BLOCKS SIT, AND ONLY AS TO THAT.** §14.5 (the `AUTH` consumer appendix) now lands between the *residual-divergence* paragraph this note names and this note, so the note's own sentence — *"the landed order in §14 is §14.1 → §14.2 → §14.3 (+ its notes) → **§14.4** → the region-level `residual-divergence` paragraph → `---` → `## 15`"* — is that pass's dated record, not the in-force order. **In force:** §14.4's appendix → the residual-divergence paragraph → **§14.5** (+ its notes) → **this note** → `## 15`. **Everything this note AUDITS is unchanged and re-affirmed** — the five clause names of §14.4, its figures (the **21**-row route surface, `resultVersion == 2`, the required decimal `commitToken`), §14.3 note 4's two marked stale clauses, and the note's own conclusion that the residual-divergence paragraph belongs to §14.2's posture region by content — and **no clause of §14.1–§14.4 is touched by §14.5**, which adds no route, no wire field, no code, no §11 row, no variant and no lib-visible item.***

### 14.6 Appendix — the operator repair route (`POST /engine/maintenance`) is OPERATOR-ONLY: no consumer obligation, no count claim, not part of the consumer contract (2026-09-27)

Unit `U5-INDEX-AVAILABILITY` appended one route — **`POST /engine/maintenance`** — to the engine's surface, and this subsection records that it is **OPERATOR-ONLY**: it is invoked by an operator (or by the launcher supervising the process) to re-derive a running server's stale vector index without a restart, and it is **not part of any consumer interface and creates no consumer obligation of any kind**. There is **no new field, no new protocol element, no new error code, no new §11 row, no new `StoreError` variant and no new configuration read** on it, and **no consumer duty follows from it**: a conforming consumer **need not call it, must not depend on it, and must not infer from it any availability, freshness, count or lifecycle guarantee** about any surface it already consumes (the retrieval trio, the CRUD paths, the override routes, the paged reads / change feed and the SSE paths are **exactly as they were**, and their outcomes are unchanged). The route's statuses are the engine's **existing** ones (a `200` message token on the success arm; the existing `503` refusals — `vector_index_unavailable`, `engine_unavailable`, `embedding_unavailable` — on the refusal arms), so it adds **no new outcome** to the contract either. **Read this subsection as a boundary, not as an appendix of adoptable clauses:** earlier §14 subsections are consumer-facing interface appendices (the shell adopts them); this one exists so that the presence of a route **cannot be read as an interface to adopt** — the shell gets nothing to implement from it. **No count claim is made here**, in either direction: the route surface is not re-counted by this subsection, so a future unit's route growth does not falsify it and no census site moves with it.

***DATED RECORD, named so nothing here is mistaken for a live claim (2026-09-27, `U5-INDEX-AVAILABILITY`):*** §14.5's **note 2** above contains the sentence *"they add **no** route (the surface stays **21** rows)"*. That is a **`2026-09-22` `AUTH`-time record of what the `AUTH` pass did** — a note describing the pass that wrote it, not a live claim about this unit's tree — so it owes **no marker and no edit**, and the **count it carries is superseded in fact**: the in-force route surface reads **22** rows (`route_bijection()`, `src/server.rs:86-126`) with **19** `.route(` calls in the live `router()` (`src/bin/gnosis_server.rs:1042-1081`). **What this subsection may not do, and does not do, is restate that sentence as if it were in force** — the distinction, printed: *a note describing the pass that wrote it is a dated record; a clause describing the tree would be a claim — and §14.6 makes no route-count claim at all.*

**§14.4 note — this appendix's clause names, its figures and its placement, checked against the landed bytes (PROOFREADER gate (`A2`), gate 7, 2026-09-27).** Audited this pass and **all of it holds**:

1. **The clause count is 5, and the five clause names are `a2-override-routes-spec.md` §10's five names VERBATIM AND IN ORDER** — clause 1 *THE FOUR OVERRIDE ROUTES AND THE REQUIRED `authorship` ARGUMENT*, clause 2 *THE EQUALITY GUARD — A WRITE MUST PRESENT WHAT WILL BE RECORDED*, clause 3 *THE MERGE'S AT-LEAST-ONCE RETRY SEMANTICS*, clause 4 *WHAT THE SHELL MUST NOT ASSUME — no read route, no lock, no fact-writing route*, clause 5 *THE SHELL'S AUTHORITY ↔ CALLER MAPPING STAYS SHELL-SIDE (C5), AND IT DRIVES THE GUARD*. **Instrument:** §14.4's table read against §10's table (five names, same order, same wording), plus this file's own clause headings. **The one name this pass had to check hardest is clause 4:** the string *"WHAT THE SHELL MUST NOT ASSUME"* also heads §14.3's clause 6, so its presence alone is **not** evidence of this appendix — the load-bearing evidence is the **five-row table itself** (rows `1`…`5`, clause 4's cell carrying *"no read route, no lock, no fact-writing route"* and clause 5's cell carrying the `C5` half).
2. **Every census figure this appendix states is in force** — the route surface closed at **21** rows *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **this `A2`-pass figure is superseded in fact: `22` is the in-force surface** (`src/server.rs:86-126`, `U5-INDEX-AVAILABILITY`'s operator-only `POST /engine/maintenance` appended). The claim this note audits — that the appendix states its pass's own census — is unmoved.)* (clauses 1/4), `resultVersion == 2` with a required **decimal `commitToken`** on all four routes (clause 3), and no new §11 row, no new variant and no new error code (the appendix's own *"What it is, and what it is not"* paragraph). **§14.3 note 4's stale clauses are marked in force, not left bare:** its `A2 LANDING` marker names both superseded clauses verbatim — *"the **18** count sites"* and *"**`A2` is not authorized, not specced and not landed**"* — and states the in-force readings (**the census is `22 = 13 + 9`**; **`A2` is SPECCED AND LANDED**). **No unmarked stale figure survives in the §14 region:** the phrases `18 count sites` and `not authorized, not specced and not landed` resolve, in this file, only inside that dated marker (and inside §14.4's own citation of the second).
3. **The placement does not falsify a printed anchor, and the one shape worth stating is stated here.** The landed order in §14 is §14.1 → §14.2 → §14.3 (+ its notes) → **§14.4** → the region-level `residual-divergence` paragraph (`:2071`, headed *"The residual divergence: a HOST-RUNTIME property …"*) → `---` → `## 15`. **§14.4 therefore sits between §14.3's region and that paragraph, which carries no `### 14.x` heading of its own** — so by position the paragraph now trails §14.4, while by content and by its own cross-references (`p1a` §4.2/§7/§8/§10, §7.1, `p2` §5.2/§5.5) it belongs to §14.2's posture region. **Nothing printed is falsified by that:** §14.3 note 4's *"the `### 14.4` subsection that follows this note"* is true of the bytes (the `### 14.4` heading is the next heading-and-block after it), and **no sentence in this file claims the residual-divergence paragraph is §14's last paragraph or the `---`'s immediate predecessor** — recorded here because `a2-override-routes-spec.md` §8.3 row 1 / §10 note 1's pre-landing anchor list *did* read it that way, and that spec's own dated markers correct it by clause name. **What this note does not do:** it moves no heading, no paragraph and no figure; it adds no route, no wire field, no code, no §11 row and no lib-visible item; and it changes no clause of §14.3 or §14.4.

### 14.7 Appendix — the consumer-facing interface of the ontology surface (`ONTOLOGY-SURFACE`, O1–O6, 2026-12-11)

**Authority.** `docs/specs/ontology-surface-spec.md` — **§3.1** (the six routes / the 28-row table), **§3.2** (the camelCase/plain-JSON convention), **§3.4** (idempotency), **§6.5** (the status key), **§9.1** (Q1–Q6) — and its own consumer appendix at **§3.7**, which this subsection mirrors in this file's appendix sequence (the §14.3/§14.4/§14.5/§14.6 precedent). **The engine-side contract is that record**; the shell consumes it and authors its own half. **Additive only:** this subsection adds no route, no wire field, no error code, no §11 row, no `StoreError` variant and no golden, and it changes no clause of §14.1–§14.6 — §14.4's five-clause A2 table and its 22-row references stay byte-identical.

**The spelling rule, stated before the clauses (because this branch has no wire-shape §17).** The new ontology bodies are **camelCase** (`registrySchemaVersion`, `nodeTypes`, `relationshipTypes`, `properties`, `constraints`, `valueType`, `contentHash`, `pageSize`, `documentId`, `nodeId`, `edgeKey`, `commitToken`, `resultVersion`), per `ontology-surface-spec.md` §3.2 and the measured goldens. **Two neighbouring spellings are deliberately NOT camelCase and must not be generalized:** the **CRUD** result bodies stay the store's **snake_case** (`wiki_id`, `document_id` — measured, byte-frozen), and the U4 paged read's `page_size` is **not** copied by the ontology page (it uses `pageSize`).

| # | clause | what the shell may rely on | cites |
| --- | --- | --- | --- |
| **1** | **THE SIX ROUTES AND THEIR SHAPES** | six routes exist, appended as rows 23–28 of a **28-row** `route_bijection()`: `GET /ontology` (plain-JSON registry, no body), `POST /ontology/types` (`method:"declareOntologyType"`), `POST /ontology/properties` (`declareOntologyProperty`), `POST /ontology/constraints` (`declareOntologyConstraint`, `kind:"unique"\|"exists"\|"key"`), `GET /ontology/instances?type=…&page=…&pageSize=…` (plain JSON `{items,total,page,pageSize}`), `POST /ontology/instances` (`assignOntologyInstance`). Reads are `application/json` exactly; writes are the F2 envelope with `resultVersion:2` and a present decimal `commitToken`; every mutating envelope requires `caller` (400 `invalid_envelope` when absent). The instance identity is `{documentId,nodeId}` for a node and the six-term `edgeKey` for a relationship; reads project every declared property, `null` when absent. | `ontology-surface-spec.md` §3.1, §3.2, §3.7; `engine-wire-contract.md` §14.4 clause 1 (the envelope precedent) |
| **2** | **IDEMPOTENCY AND CONFLICT** | a content-identical redeclaration is **200** with the token-less `{applied:false}` read shape (no version bump); a changed definition of the same name is **409 `conflict`**; a reserved or malformed name is **400 `validation_error`**. A retried instance write commits again (at-least-once, each its own token); a `503 persistence_unavailable` landed nothing and is safe to retry. | `ontology-surface-spec.md` §3.4, §3.5; `engine-wire-contract.md` §11's 22nd-row clause (i) |
| **3** | **THE STATUS KEY** | `GET /engine/status` stays the single, 200-always status surface and gains **one** additive camelCase key: `ontology: {version, valid, counts:{nodeTypes, relationshipTypes, properties, constraints}}`. It is required; an empty registry projects zeros. `valid:false` never reads `Ready` — the producer downgrades to `Degraded` with *"the ontology registry is invalid"*, while `GET /ontology` carries `valid:false` + `errors`. `EngineStatus` and the six frozen `EngineSubsystems` flags are unchanged. | `ontology-surface-spec.md` §6.5; `engine-wire-contract.md` §12 V-8 |
| **4** | **THE TRANSPORT BOUNDARY** | all six routes require the boot's Bearer token (`Authorization: Bearer <token>`); the `GET /engine/status` exemption does not apply. A `401` is the closed transport outcome (`code == "unauthenticated"`), **not** a §11 row and **not** a policy decision. Policy authorization stays shell-side (C5); `caller` is a decode-layer presence check only. | `ontology-surface-spec.md` §3.3; `engine-wire-contract.md` §14.5 clauses 2 and 4–6 |
| **5** | **WHAT THE SHELL MUST NOT EXPECT (v1)** | no type on `GET /documents/:id` and no type filter on the existing paged reads (Q6) — typed reads use `GET /ontology/instances`; no per-wiki/per-type ontology (one global registry, Q2), so `GET /ontology` is the read surface and **no `/changes` frame** is emitted for a declaration; no drop route for a constraint/property and no in-place rename (tombstone first; hard remove is a separate breaking migration, Q4); no custom type written to `kind`/`edge.kind`; no new §11 code for an unknown ontology name (it is 400 `validation_error`). | `ontology-surface-spec.md` §3.4, §3.6, §4.4, §5.4, §6.2–§6.3, §9.1 (Q2/Q4/Q6) |

**What this subsection does not do:** it moves no heading, paragraph or figure; it re-counts nothing (the route surface is **28** rows, `ENGINE_ENDPOINTS` **11**, the wire-code table **22** — stated in `ontology-surface-spec.md` and asserted by its tests, not re-derived here); and it creates no new consumer obligation beyond the adoption of the six routes, their shapes and the status key.

### 14.8 Appendix — the fact **write** surface beside the ER-01 reads (`ER-01W`, W1, 2026-12-16)

**Authority.** `docs/specs/er-01-fact-write-review.md` — **§3** (the recommended shape), **§4** (C-3), **§8** (the three decisions), **§10** (the landed record) — and `docs/specs/er-01-fact-read-surface-review.md` §11/§13 (the reads' projection, watermark and cross-wiki marking). This subsection is the consumer-facing half of the write route, placed beside the ER-01 read surface it feeds: the **read** rows are `GET /wikis/:id/facts` and `GET /wikis/:id/facts/:fact_key` (E1/E2), and the **write** row is `POST /graph/facts` (W1). Additive only: it adds no error code, no `StoreError` variant, no `ENGINE_ENDPOINTS` row, no `/changes` schema change and no clause of §14.1–§14.7 moves.

**The wire shape, stated once.**

```
POST /graph/facts                       (route_bijection() row 31, POST-only)
payload.method = "createFact"
payload.args   = { caller, wikiId, documentId, factKey, value,
                   citations: [{documentId, nodeId}],
                   authorship: {source, authority} }
→ 200 { method: "createFact", resultVersion: 2,
        result: <the E1 FactView>, commitToken: "<decimal>" }
```

| # | clause | what the shell may rely on | cites |
| --- | --- | --- | --- |
| **1** | **THE ROUTE AND THE REQUIRED ARGUMENTS** | `POST /graph/facts` is the fact **create** route (row **31**, appended after the ER-01 read rows 29/30). `caller` and `authorship` (`{"source","authority"}`, the §14.3 token spellings) are **required**: a missing `caller`, a missing or malformed `authorship`, an unknown token or a wrongly-typed citation is **400 `invalid_envelope`**; an unknown method token is **422 `unknown_method`**. The **home `documentId` is required in v1** and must exist *(**B2, 2026-12-18: and must belong to `wikiId`; a foreign-wiki home is 400 `validation_error` — see §14.9's B2 landing; the home node may also be the optional `nodeId` of §14.8's dated W2 marker)*; the derived home node is `fact-<factKey>` when no `nodeId` is presented. `citations` is non-empty and every citation must resolve. | `er-01-fact-write-review.md` §3, §8 decisions 1/3, §10.1 |
| **2** | **THE RESPONSE IS THE E1 VIEW** | an applied create returns `resultVersion: 2`, a decimal-string `commitToken`, and in `result` the **same item projection the two fact reads serve**: `{fact_key, document_id, node_id, value, citations:[{document_id, node_id, wiki_id, cross_wiki}], updated_at, authorship}`. The citation's `wiki_id` is the **cited document's** wiki and `cross_wiki` is `wiki_id != the scoped wiki`, so a cross-wiki citation is marked on the write's response exactly as on the read. | `er-01-fact-read-surface-review.md` §11/§13; `er-01-fact-write-review.md` §10.1 |
| **3** | **THE TOKEN, THE CHANGE ROW, AND NO TOKEN ON A REFUSAL** | the response's `commitToken` is the `seq` of the `:Change` row the write commits **in the same transaction** (`kind: "create_fact"`, `wikiId` = the wiki, `nodeIds` = `["fact-<factKey>"]`, no edges): `token == :Change.seq == the feed cursor`, so `GET /changes?since=<prior>` frames this row with that cursor. The row is inside the existing closed `kind` vocabulary — **no `/changes` schema change**. **A duplicate `(wikiId, factKey)` is 409 `conflict` and carries NO token**; no refusal carries one (decision 2). | `er-01-fact-write-review.md` §4, §8 decision 2, §10.2; `engine-wire-contract.md` §11's growth clause (the closed `kind` set) |
| **4** | **THE REFUSALS** | 404 `wiki_not_found`; 404 for an unknown home document via the landed `DocumentNotFound` row, whose code is **`not_found`** (the code table stays **24** rows — `fact_not_found` belongs to the exact-key **read** only); 400 `validation_error` (empty `factKey`/`value`, empty citations, an unresolved citation); 409 `conflict` (duplicate, or a relate commit conflict); 503 as the §11 map renders it. A `401` (`code == "unauthenticated"`) means the transport layer refused before routing, not a validation outcome. | `er-01-fact-write-review.md` §3, §10.1; `engine-wire-contract.md` §11, §14.5 |
| **5** | **WHAT THE SHELL MUST NOT EXPECT (v1)** | no `updateFact`/`deleteFact` route and no `Cites` edge: `updateFact`/`proposeCandidateFact` stay **lib-only**, and this route adds no fact change rows for them. A fact create does not create a graph node for the fact's value — the home node stays the derived `fact-<factKey>` handle. The ER-01 read semantics (`watermark`, snapshot cursor, no `resync_required`, `ER-01-WATERMARK-CHURN`) are unchanged by the write. | `er-01-fact-write-review.md` §6, §10.6; `er-01-fact-read-surface-review.md` §11 |

**Count and census (as moved by W1):** `route_bijection()` 30 → **31**; live `router()` 27 → **28**; distinct paths 26 → **27**; `ENGINE_ENDPOINTS` **11** (unmoved); wire-code table **24** (unmoved); `StoreError` variants **24** (unmoved); A2's `OverrideMethod`/`OVERRIDE_ENDPOINTS` **4 / 4** (unmoved — `createFact` is not an A2 row, it carries its own codec).

***(ER-02 W2, 2026-12-17 — clause 1's "the home node is derived (`fact-<factKey>`) and is not an
input" and clause 5's "no `updateFact`/`deleteFact` route" are both superseded in fact; see §14.9.
They are kept verbatim as this subsection's dated record. In force: `args` MAY carry an optional
camelCase `nodeId` naming the fact's home node inside `documentId` (absent ⇒ the derived
`fact-<factKey>` default, unchanged), and both lifecycle routes exist.)***

### 14.9 Appendix — the fact **lifecycle** (`ER-02`, W2–W4, 2026-12-17)

**Authority.** `docs/specs/er-02-fact-lifecycle-review.md` — **§3** (C1–C6), **§4** (the recommended shape), **§7** (the four decisions), **§9** (the landed record) — with the register's rules from `docs/specs/4-3-facts-property-register.md` (P-TP-1, P-SM-3, the P-SM-4 amendment to "cites **or homes**"). **Additive only:** no error code, no `StoreError` variant, no `ENGINE_ENDPOINTS` row and no `/changes` field moves; the closed `kind` set grows by exactly the one token §11 records (`delete_fact`, 20 → 21), and §14.8's clauses 1/5 are amended above by dated marker.

**The three wire shapes, stated once.**

```
POST /graph/facts                       (route_bijection() row 31; W1; ER-02 W2's additive arg)
payload.args   = { caller, wikiId, documentId, nodeId?, factKey, value,
                   citations: [{documentId, nodeId}],
                   authorship: {source, authority} }
→ 200 { method: "createFact", resultVersion: 2,
        result: <the E1 FactView>, commitToken: "<decimal>" }

POST /graph/facts/:fact_key/update       (route_bijection() row 32, POST-only)
payload.method = "updateFact"
payload.args   = { caller, wikiId, value, citations: [{documentId, nodeId}],
                   nodeId?, authorship: {source, authority}, precondition? }
→ 200 { method: "updateFact", resultVersion: 2,
        result: <the E1 FactView>, commitToken: "<decimal>" }

POST /graph/facts/:fact_key/delete       (route_bijection() row 33, POST-only)
payload.method = "deleteFact"
payload.args   = { caller, wikiId, precondition? }
→ 200 { method: "deleteFact", resultVersion: 2,
        result: <the retired E1 FactView>, commitToken: "<decimal>" }
```

| # | clause | what the shell may rely on | cites |
| --- | --- | --- | --- |
| **1** | **THE HOME NODE (W2)** | `createFact`'s `args` gain the **optional** camelCase `nodeId`: when present it names the fact's home **inside `documentId`**, and it must resolve there (an unknown node, or a node of another document, is **400 `validation_error`** — the citation-miss class, nothing written). Absent, the derived `fact-<factKey>` default stands byte-for-byte. The stored `Fact` value type is unchanged; the change row's `nodeIds` names the actual home. | `er-02-fact-lifecycle-review.md` C1, §9.1; `4-3-facts-property-register.md` P-TP-1 |
| **2** | **THE UPDATE (W3) AND THE REGISTER'S RULES** | the key is the **path** segment (`:fact_key`) and is never rewritten; `args.wikiId` is the pair's other half (the store's natural fact key is `(wikiId, factKey)` — `P-SM-1`/`P-SM-2`). `value` and `citations` are **replaced verbatim** (a re-point is an overwrite, never an append), both must be non-empty and every citation must resolve (**400 `validation_error`**); `authorship` is **required** (**400 `invalid_envelope`** when absent/malformed); `updated_at` is **non-decreasing** (the engine stores `max(now, previous)`). The response's `result` is the same E1 FactView the reads serve. An unknown `(wikiId, factKey)` is **404 `fact_not_found`**; an unknown wiki is **404 `wiki_not_found`**. | `er-02-fact-lifecycle-review.md` C2, §9.2; `4-3-facts-property-register.md` P-TP-1, P-SM-3 |
| **3** | **THE DELETE AND THE RETIRED VIEW (W4, decision 5)** | `POST /graph/facts/:fact_key/delete` retires the fact. `result` is the **retired E1 FactView** (the last projection before removal — the key it named is gone after the call), `resultVersion` is 2, and a second delete of the same key is **404 `fact_not_found`**. Deleting a fact that a `reference` node targets is **allowed** and never silently drops the reference: the edge stays, its state flips to **`BROKEN`** (`Link`/`Crosslink`; an `Embed` goes `STALE`), and `§4.4.4`'s consistency report reads it as broken (**decision 2 — mark broken, not refuse**). | `er-02-fact-lifecycle-review.md` C3/C6, §7 decisions 2/5, §9.4 |
| **4** | **THE PRECONDITION AND THE TOKEN (C4/C5)** | each mutation's `commitToken` is the `seq` of the `:Change` row it commits **in the same transaction** — `create_fact` / `update_fact` / **`delete_fact`** (the new kind) — so `token == :Change.seq == the feed cursor` and `GET /changes?since=<prior>` frames exactly that row. The `:Fact` row stores that value as `last_seq` (create/update/delete write it in the same transaction; a lib-only write stores the sentinel `0`). `update`/`delete` accept the optional decimal-string `precondition`; it is compared to the stored `last_seq`, and a mismatch is **409 `conflict` with nothing written** (no row, no cursor move). A non-decimal `precondition` is **400 `validation_error`** (an evaluable guard is never silently dropped). No refusal carries a token. | `er-02-fact-lifecycle-review.md` C4/C5, §7 decision 3, §9.3 |
| **5** | **THE HOME-DOCUMENT GATE (W4, option A) AND WHAT DOES NOT EXIST** | `deleteDocument(D)` now refuses **409 `doc_in_use`** when a committed fact's **home** is in `D` **as well as** when it cites a node in `D` (`P-SM-4` as amended to "cites **or homes**"); the fact delete is the documented way to lift the refusal (delete the fact, then the document). ***(L3 correction, 2026-12-18 — this clause originally read `document_in_use`; there is no such wire code. The §11 spelling authority and the landed mapping are **`doc_in_use`** for `StoreError::DocumentInUse` (`src/wire/error.rs:31`, `code_table()`/`from_wire` at `:78`/`:139`), and `src/server.rs:55` renders exactly `e.wire_code()`, so a consumer must branch on `doc_in_use`. The wrong spelling is kept here only as this cell's dated record.)*** Still **not** on the wire: `proposeCandidateFact` stays lib-only, **no `Cites` edge** is added (the E3 trigger is unchanged), the fact reads' semantics (watermark, snapshot cursor, `ER-01-WATERMARK-CHURN`) are untouched, and there is no cascade — a document delete never deletes a fact. | `er-02-fact-lifecycle-review.md` C6, §7 decision 4, §7.1; `4-3-facts-property-register.md` P-SM-4 |

**Count and census (as moved by W2–W4):** `route_bijection()` 31 → **33**; live `router()` 28 → **30**; distinct paths 27 → **29**; non-exempt AUTH rows 30 → **32**; the closed `kind` set 20 → **21** (`delete_fact`); `ENGINE_ENDPOINTS` **11** (unmoved); wire-code table **24** (unmoved); `StoreError` variants **24** (unmoved); A2's `OverrideMethod`/`OVERRIDE_ENDPOINTS` **4 / 4** (unmoved — neither lifecycle row is an A2 row).

***(B2 LANDING, 2026-12-18 — `FACT-WRITE` hardening; clauses 1/2/4 are amended in force, and no route, code or census row moves.***

- **The home's wiki (M3, clause 1).** `createFact`'s home `documentId` must
  **exist and belong to `wikiId`**. A missing document remains the landed
  `DocumentNotFound` (`not_found`); a document of another wiki is **400
  `validation_error`** ("fact home document does not belong to the fact's
  wiki"). This is the same check for the in-process and wire creates.
- **The update's optional `nodeId` (A3, clause 2).** `updateFact`'s `args` MAY
  carry `nodeId`, the fact's new **home node**. It must resolve inside the fact's
  **existing** home document (and therefore its wiki); an unknown node or a node
  of another document is **400 `validation_error`** and nothing is written. The
  update stores it with the value/citations, `last_seq` and `update_fact` row in
  the **same transaction**; the change row's `nodeIds` names the effective home
  (as `createFact` names its home). **`documentId` is not an update argument and
  the document is never re-pointed** — a move to another document is out of scope.
- **The precondition (L1, clause 4).** A presented `precondition` of `"0"` is
  **400 `validation_error`** ("precondition must be a positive commit token"),
  never the lib-only-write sentinel match. `0` is never a wire token (the change
  counter starts at 1); non-numeric values keep the landed refusal. This is
  enforced at the wire parse and at the store boundary.
- **The response atomicity (M4) and the batched citations (L9).** The
  citation-wiki map is resolved **before** the commit (delete pre-reads the fact
  for its citations); the post-commit projection is pure, so a committed
  mutation's response cannot lose its token. An absent map degrades a citation
  cell to `wiki_id:null`, never a refusal. Citations are deduped **before** one
  batched existence lookup (`MATCH (n:N) WHERE n.doc_id IN $docs RETURN
  n.doc_id, n.node_id`, with the unique `(doc, node)` pairs filtered in one
  in-memory pass), shared by create/update/proposal.
*)***

### 14.10 Appendix — the **commit-batched writes** surface (`POST /batch`, `C3`+`C4`, 2026-12-19)

**Authority.** `docs/specs/commit-batched-writes-review.md` — **§3** (semantics),
**§4** (the surface), **§5** (tokens / feed / preconditions), **§12** (the
recorded decisions) — and the landed executor/validator (§8's `C1+C2` entry).
This subsection is the consumer-facing half of the batch route. **Additive
only:** it adds one route row (34), no §11 code, no `StoreError` variant, no
`/changes` field, no `ENGINE_ENDPOINTS` row and no clause of §14.1–§14.9 moves.
**Approvals (the `approveFact` op) are C4's** and are **not in C3's allowlist**;
C4 (2026-12-19) appends them to the same route's allowlist (clauses 2/3/4/8
below, amended by dated markers) — **no route, no code, no census row moves**.

**The wire shape, stated once.**

```
POST /batch                                  (route_bijection() row 34, POST-only)
{ schemaVersion: 1, idFormat: "opaque-string-v1",
  payload: { operations: [ { method, args }, … ], atomic: true, dryRun?: bool } }

→ 200 { results: [<per-op result>…], commitTokens: ["<seq>"…],
        cursor: "<last seq>", valid: true }
→ 200 { valid: true, results: [<per-op result>…] }                    (dryRun)
→ 4xx/409 { failedOp: <index>, error: { code, message }, applied: false }
```

| # | clause | what the shell may rely on | cites |
| --- | --- | --- | --- |
| **1** | **THE ROUTE AND THE ENVELOPE** | `POST /batch` is the ordered, atomic batch surface (row **34**, appended after row 33). The payload is `{operations, atomic, dryRun?}`: `operations` is an **array** of `{method, args}`; `atomic` must be **`true` or absent** (`false` is **400 `validation_error`** — there is no non-atomic mode); `dryRun` is optional (default `false`) and a non-boolean value is **400 `invalid_envelope`**. A missing `operations`/`method`/`args`, a non-object op or an unknown/disallowed method is **400 at that op's index**. | `commit-batched-writes-review.md` §4, §12 decisions 1/6 |
| **2** | **THE OP ALLOWLIST (v1, + C4)** | exactly **eight** methods, each with the **same args its single-write route takes**: `createDocument`, `updateDocument`, `deleteDocument` (the CRUD envelope args), `createFact`, `updateFact`, `deleteFact` (the fact args; `updateFact`/`deleteFact` carry `args.factKey`, because a batch has no path segment), `assignOntologyInstance` (the ontology instance args) and — **C4, appended** — `approveFact` (the fiat approval, its own args shape in clause 8; there is **no** approval route). Nothing else: no reads, no wiki ops, **no revocation op** and no ontology declarations/migrations. A later op may use an explicit id an earlier op created; there are no symbolic references. | `commit-batched-writes-review.md` §12 decisions 2/4; §14.8/§14.9 (the single-write args) |
| **3** | **THE RESULTS** | `results[i]` is **the same body the corresponding single-write route returns**: a document body; `null` for `deleteDocument`; the E1 `FactView` for `createFact`/`updateFact`; the retired E1 `FactView` for `deleteFact`; the ontology instance body (`{identity, type, properties}`) for `assignOntologyInstance`; and — **C4** — the **approved fact's E1 `FactView` carrying the additive `attestation` block** for `approveFact` (clause 8). The executor commits every op in **one** relate transaction and validates the **final** state once, so an intermediate state a single write would refuse (a rewrite that removes a fact's home/citation, then re-points or retires it, or attests it) is legal iff the final state is valid. | `commit-batched-writes-review.md` §3, §7; §14.8 clause 2 (the fact projection) |
| **4** | **TOKENS, CURSOR AND THE FEED** | `commitTokens[i]` is the decimal `seq` of that op's own `:Change` row (`token == row seq == the feed cursor`); a row-less op (`assignOntologyInstance`) returns **`"0"`**. **C4:** `approveFact` writes **two** rows in op order — the attestation's `create_document` row and the fact's `update_fact` row — and the op's token is the **fact row's** seq (the row whose `last_seq` a chained precondition uses); the `create_document` row keeps its own seq, framed by the feed. `cursor` is the batch's high-water mark — the **last row's** seq — and a batch that wrote no row leaves it at the prior cursor. `GET /changes?since=<prior>` then frames each op's row **in op order** with its own cursor; a cursor below the retained floor is the usual `resync_required`. The batch has **no token of its own**. | `commit-batched-writes-review.md` §5, §12.1 |
| **5** | **PRECONDITIONS AND REFUSALS** | each op keeps its single-write preconditions (`updateFact`/`deleteFact` `precondition` vs the fact's `last_seq`; `updateDocument` `base_revision`), compared against the **pre-batch** state — every touched fact's `last_seq` is snapshotted once before the first op (**C4b/M1**), so a prior op in the same batch (including `approveFact`'s own `update_fact` row) cannot move the value a caller presented. A fact **created earlier in the same batch** has no pre-batch `last_seq`: a precondition naming it is **409 `conflict`** (the caller could not have observed a pre-batch token). A stale precondition fails the batch at its op with **409 `conflict`** and nothing applied. Any per-op failure or post-state violation is the failure shape at the op's index with the §11 status (400/404/409/503) and **no token**; `applied` is `false` (it is `true` only when the graph transaction landed and a post-commit side effect then failed, in which case `failedOp` is the **emitting op's** index, never the flattened effect index — C4b/M4). | `commit-batched-writes-review.md` §3, §5; §14.9 clause 4 |
| **6** | **`dryRun` AND THE LIMITS** | `dryRun: true` runs the same executor and post-state pass, then **rolls back**: the response is `{valid: true, results}` with **no** `commitTokens`/`cursor`, and no row, document, fact, annotation, bookmark or feed frame persists (a preview `createDocument`/`approveFact` id does not exist afterwards; a preview approval approves nothing). **C4b/L7:** every previewed outcome's internal token is **zero** — a preview is never a chainable token. **C4b/L8:** the preview **body equals the committed body**; a re-pointed citation's `wiki_id` is the attestation document's wiki, never `null` merely because the preview document was rolled back. A refusal is the same failure shape with `applied:false`. A batch carries **at most 100 operations** and **at most 1 MiB** of request body; beyond either is **400 `validation_error`** naming the limit and the measured size. **The empty batch is the pinned no-op** (user decision, 2026-12-19 — Rule A, review §12.3): `operations: []` is a **valid** request answered `200 {results: [], commitTokens: [], cursor: <prior cursor>, valid: true}`, with nothing applied and no journal seq consumed; the shell must present it as "nothing was asked", not as a successful write. This is the **one** pinned minimum: zero. | `commit-batched-writes-review.md` §4, §12 decisions 5/6, §12.3 |
| **7** | **THE TRANSPORT BOUNDARY** | the route requires the boot's Bearer token like every non-exempt row; a token-less request is the closed `401` (`code == "unauthenticated"`), not a §11 row and not a policy decision. Policy authorization (including **who may approve**, clause 8) stays shell-side. | §14.5 clauses 2/4–6; `commit-batched-writes-review.md` §3 item 4 |
| **8** | **THE FIAT APPROVAL (`approveFact`, C4/C4b)** | `approveFact`'s args are `{caller, wikiId, factKey, reason, authorship, replaces?}`: `caller` and the A1 `authorship` are **required** (a missing/ill-formed one is **400 `invalid_envelope`** at the op's index), `reason` must be non-empty (**400 `validation_error`**), and `replaces` is **absent/`null`/`"home"`** (the default: the fact's home **and** every citation that no longer resolves at that op's point) or **exactly** `{citation: {documentId, nodeId}}` (one named citation; the home stays). **C4b/L10:** any mixed or extra-key shape (`{"citation": …, "home": true}`, an extra key inside `citation`, or `{"home": true}` alone) is **400 `invalid_envelope`** at the op's index, never a silent default. The named coordinate must be **invalid at that op's point** — a still-resolving home/citation is **400 `validation_error`**, and a pair that is not one of the fact's citations is the same refusal (a fiat attestation is for an invalidated coordinate, never a silent substitute for a real re-point/retire). The op materializes the **attestation document** in the fact's wiki (a real `:Doc`: title `Attestation: <factKey> - <reason>` capped at 200 chars on a character boundary, cosmetic tags `attestation`/`operator-assertion`, `author` = `caller`, one content node `attestation` holding the reason, a minimal doc-head/doc-end graph) and re-points the fact to it in the same transaction. **C4b/L4:** the document is **born at revision 0** — its graph is the creation's own content, so it takes no `update_document` row or revision bump (the two rows are `create_document` + `update_fact`). The record's **binding and audit fields** are written on the document by `approveFact` only: `attests_wiki` + `attests_fact` (the fact this record attests), `attests_caller`, `attests_authorship_source`/`_authority` (the approval's own provenance), `attests_replaced_document`/`_node` (the old coordinate), `attests_prior_source`/`_authority` (the replaced row's provenance) and `attests_reason`. **C4b/H1:** the tags are **not** the gate — a caller-created document carrying `attestation` is inert, and the read matches on the fact's own `(wiki, fact_key)` binding only. `result` is the approved fact's E1 view carrying `attestation: {document_id, node_id, reason, authorship, caller, at, replaced}` (the document id is the fact's new coordinate; `authorship`/`caller` are the **stored** approval values, never the live fact row's, C4b/M2; `replaced` is the old `{document_id, node_id}`, C4b/M3). The engine **records** the caller/authorship and enforces **no policy**; the shell decides who may approve. The read exposes the same block **iff this fact's coordinate was set by `approveFact` for this fact** (never merely "an attestation coordinate"); **a later re-point/approval supersedes** the coordinate (the block follows it; the old attestation document stays as the audit record — there is **no** revocation op). **C4b/L5:** the attestation document is an ordinary **deletable** document (the usual `DocumentInUse` gate still protects it while it is a live fact coordinate), so a delete can destroy a **superseded** audit record; a consumer that needs it must copy it. **A fiat approval does not satisfy a future `should have` requirement**: it clears the **hard** block and leaves the completeness signal pending (§12.2 — not implemented). | `commit-batched-writes-review.md` §12 decision 2, §12.1, §12.2 |

**Count and census (as moved by C3):** `route_bijection()` 33 → **34**; live
`router()` 30 → **31**; distinct paths 29 → **30**; non-exempt AUTH rows 32 →
**33** (the batch row is a new request-encoding class of its own);
`ENGINE_ENDPOINTS` **11** (unmoved); wire-code table **24** (unmoved);
`StoreError` variants **24** (unmoved); A2's
`OverrideMethod`/`OVERRIDE_ENDPOINTS` **4 / 4** (unmoved — the batch is not an
A2 row and carries its own codec).

**C4b (2026-12-19) moved no census row:** the batch allowlist stays **8**
(`BATCH_METHODS`), and `route_bijection()` 34, live `router()` 31, distinct
paths 30, non-exempt AUTH rows 33, `ENGINE_ENDPOINTS` 11, the §11 code table 24,
`StoreError` variants 24 and the closed `kind` set 21 are all unmoved — the pass
adds fields to the existing attestation document, not a route, method or kind.

**C4's census move (2026-12-19):** the batch **allowlist 7 → 8** (`approveFact`);
the closed `/changes` `kind` set stays **21** (the op reuses `create_document`
and `update_fact`); `route_bijection()` **34**, live `router()` **31**, distinct
paths **30**, non-exempt AUTH rows **33**, `ENGINE_ENDPOINTS` **11**, the §11
code table **24** and `StoreError` variants **24** are all **unmoved** — there is
no approval route, no revocation route and no should-have surface.

**C5 (2026-12-19) — the wire/live battery; no clause moved.** Ten cells in
`tests/batched_writes.rs` (target 39 ⇒ **49**) now pin the batch surface under
concurrency and against the live server: one winner / the rest `409` on a
same-fact precondition, a gap-free journal from the pre-round cursor, no false
conflicts across facts, `failedOp` + no seq consumption on rollback, op-order
feed framing (including `create_document` before `update_fact` inside
`approveFact`), both auth refusals writing nothing, cross-wiki citations marked
on the read while a mismatched `approveFact` `wikiId` is a fact-lookup `404
not_found`, the 100-op / 1 MiB / allowlist / args-shape refusals, `dryRun` under
load, and an end-to-end approval → chained supersession. **One open contract
question was surfaced and is not decided here:** an empty `operations` array.
Clause 1 defines `operations` as an array and clause 6 bounds it **above** at
100; no clause requires a minimum, so the landed route answers `[]` with the
batch no-op `200 {results:[], commitTokens:[], cursor:<prior>, valid:true}` and
the C5 cell pins that. Whether a batch must carry at least one operation was
left to the **user** as an open v1 shape decision — **and the user pinned Rule
A on 2026-12-19 (DECIDED, below).**
The battery was **mutation-tested** before being trusted: five temporary `src/`
mutations (the batch locks, the rollback epoch, the `approveFact` effect order,
the auth layer and `dryRun` purity) each made their cell red and were reverted,
so the ten cells are not vacuous (review §8 C5).
Census unmoved: allowlist **8**, route **34**, router **31**, paths **30**, AUTH
**33**, `ENGINE_ENDPOINTS` **11**, code table **24**, `StoreError` **24**,
kinds **21**.

**C6 (2026-12-19) — the close-out; no clause moved.** **MERGED:** the stack went
into `main` in PR **#14** (merge commit `c25b51a`; branch tip `bfeada7`), and
with it the Rule A pin in clause 6. The standalone consumer
guide is **`docs/consumer-batch-guide.md`** (the shell-facing companion to this
appendix); the canonical-contract ask is
**`docs/specs/gnosis-batch-surface-ask.md`** (this repo's copied `gnosis.md` is
**not** edited). The blind set `tests/blind_batch_greens.rs` is **27/27 green**
and the executed property layer `tests/props_batch.rs` is **`P-BW-1`…`P-BW-5`**
at caps **20/20/16/12/10 = Σ 78** (seed `0x0A17_0A17_0A17_5EED`). The blind
writer's ambiguities are reconciled as follows, and **the text below is a
clarification of the landed surface, not a new rule**: **(a)** an empty
`operations` remains an **open user decision** (do not send one; §12.3 of the
review); **(b)** a **blank** `reason` is 400 `validation_error` (clause 8),
while an **absent** `reason` is a required-arg decode failure — the landed
answer is **400 `invalid_envelope`** at the op's index; clause 8 does not name
the absent case (open wording); **(c)** a **request-level** refusal (malformed
envelope, a limit, a non-object `operations`) is the standard bare
`{code,message}` shape with **no `failedOp`/`applied`**, while an **op-level**
failure is the `{failedOp,error,applied}` shape of clause 5 — the asymmetry is
real and open as contract wording; **(d)** a malformed op object is 400
`invalid_envelope` at its index (clause 1); **(e)** preview equality (clause 6 /
C4b/L8) is compared over **op effects** with the engine clock
`updated_at`/`created_at`/`at` stripped, and a preview id is a would-be id,
never a durable reference; **(f)** the block's exact key set and **(g)**
`at == created_at` are those of clause 8 / `er-01-fact-read-surface-review.md`
§14; **(h)** the two fact-read routes are **bin-served** (the lib dispatcher is
an internal test seam, documented in `ontology-facts-blind-report.md` §2), not
a router accident and not a defect. A fiat approval still does **not** satisfy a
future `should have` requirement (clause 8; review §12.2).

**Consumer guide (the approval's presentation, C4/C4b).** The shell may rely
on: (a) `results[i].attestation` being **absent** on every unattested fact (the
landed E1 bytes are unmoved) and **present iff this fact's coordinate was set by
`approveFact` for this fact** — the document's `attests_wiki`/`attests_fact`
binding matches the fact's own `(wiki, fact_key)`, so a caller-supplied tag and
another fact's coordinate do not count (C4b/H1); (b) the block naming the
**document id** so the shell can open the record (`GET /documents/:id`) and show
the operator's reason, the timestamp and the `replaced` old coordinate (C4b/M3);
(c) the block's `authorship` and `caller` being the **stored approval** values
(C4b/M2) — never the live fact row's later writer — with the fact row's own
`authorship` read from the normal E1 field; (d) the block
disappearing/retargeting after a superseding `updateFact` or approval — the shell
should treat the attestation as **a current coordinate, not a permanent flag**,
and must never present it as completeness; (e) the batch response's
`commitTokens[i]` being the fact row (chainable as the next `precondition`),
while the attestation's own `create_document` row is available from the feed —
note that this feed row's `node_ids` is **empty**, so it is **not correlatable
by node**; use the block's `document_id` (C4b/L11); (f) the engine's
**no-policy** stance: the shell's decision to allow the call is the authority,
and the recording is the audit; (g) the attestation document being an ordinary
**deletable** document (C4b/L5) — the `DocumentInUse` gate protects it only
while it is a live fact coordinate — so a delete can destroy a **superseded**
audit record; the shell must copy any record it needs to keep.

### 14.11 Appendix — the `should`-have **rule and waiver records** (`ONTOLOGY-SHOULD-HAVE` unit 1, 2026-12-19)

**Authority.** `docs/specs/ontology-should-have-review.md` — **§4.1/§4.2/§4.6**
(the records and their params), **§4.8** (storage and uniqueness), **§5.1–§5.7**
(the wire surface), **§13's errata E1** (the ten pinned points), and clauses
**SH-1–SH-7, SH-11, SH-12, SH-15, SH-30, SH-33–SH-40, SH-42–SH-45**. This
subsection is the consumer-facing half of **unit 1 only — the six record
routes**. The seventh route (`GET /wikis/:id/incomplete`: the evaluation, the
score, the ordering and the aggregates) is **unit 2** and is not described here.
**Additive only:** six route rows (35–40), no §11 code, no `StoreError` variant,
no `/changes` `kind`, no `ENGINE_ENDPOINTS` row, no batch method, and no clause
of §14.1–§14.10 moves.

**The wire shape, stated once.**

```
POST   /wikis/:id/rules                          (declare; F2 envelope)
GET    /wikis/:id/rules?includeRetired=&limit=&offset=      (plain JSON page)
POST   /wikis/:id/rules/:rule_key/retire         (retire; F2 envelope)
POST   /wikis/:id/waivers                        (declare; F2 envelope)
GET    /wikis/:id/waivers?ruleKey=&includeRetired=&limit=&offset=  (plain JSON page)
POST   /wikis/:id/waivers/retire                 (retire; identity in args)

→ 200 { schemaVersion: 1, idFormat: "opaque-string-v1",
        payload: { method, resultVersion: 2, result: <RuleView|WaiverView>,
                   commitToken: "<decimal>" } }
→ 200 { … payload: { method, result: <view>, applied: false } }     (content no-op)
→ 409 { … payload: { method, error: { code: "conflict", message } } }
→ 400/404/503 { … payload: { method, error: { code, message } } }   (engine refusal)
→ top-level { code, message }                                       (transport refusal)
```

| # | clause | what the shell may rely on | cites |
| --- | --- | --- | --- |
| **1** | **THE ROUTES AND THE PAGING IDIOM** | the six record routes are appended as rows **35–40** (rules declare/list/retire; waivers declare/list/retire) over four paths. The two lists share **one** paging idiom with the unit-2 view: `limit` is **1..=100, default 50**; `offset` is a non-negative integer, default 0; `offset + limit` past the end is a **200 with an empty array** and every `counts`/`integrity` object present — never 404/416/400. `includeRetired` is exactly `true` or `false` (case-insensitive); any other value is **400 `validation_error`** naming the parameter. This is a deliberate divergence from the landed fact page's `page`/`pageSize` (D3-5). | review §5.1, §5.3, §5.6, SH-28, L-5 |
| **2** | **THE RULE RECORD AND ITS IDENTITY** | a rule is a first-class record scoped to exactly one wiki, identity **`(wikiId, ruleKey)`**: one row per key, no global registry and no cross-wiki rule. `ruleKey` matches **`^[a-z][a-z0-9_-]{0,63}$`** (E1-1 — deliberately not the type/property grammar; the hyphen is legal). `severity` has exactly one admissible value, **`"should"`** (any other is 400). `kind` is closed at **`required_property` / `grounded_by` / `reference_state`**. The `RuleView` carries exactly `{wikiId, ruleKey, appliesTo, kind, params, severity, authorship, caller, createdAt, retiredAt, retiredBy, contentHash}`; `retiredAt`/`retiredBy` are present-and-`null` before retirement. | SH-1, SH-2, SH-11, SH-34, SH-40, E1-1 |
| **3** | **`appliesTo`, THE SUBJECT ARMS AND ENUMERABILITY** | `appliesTo` is exactly `{subjectKind:"node", type:T}` or `{subjectKind:"fact"}` (the fact arm carries **no** `type`). `T` is a **declared custom node type** or a built-in node token **`Content`/`Fact`/`Reference`**; **`Community` is refused (400)** because a declared community is a `:Community` row with no `(documentId,nodeId)` identity — and the general rule is **enumerate-or-400**: an absent/typo'd type is 400 at declare, never a silently inert rule. `required_property` is **custom-node-type only**; `grounded_by` and `reference_state` take both arms. The view's derived `appliesTo.resolvable` is `true` for a built-in token, `true`/`false` for a custom type (absent or `deprecated` ⇒ false), **`null`** on the fact arm; the `false` case has no v1 route (hard-remove is store-level). | SH-3, SH-12, SH-44, SH-45, D3-8, E1-2/E1-8 |
| **4** | **PARAMS — AUTHORED, NEVER DEFAULT-EXPANDED** | `required_property`: `{property, nonEmpty?}`; `property` must be declared for the type (**400 naming it** otherwise) and `nonEmpty:true` needs a `string`/list declaration (**400** otherwise). `grounded_by`: `{minDistinctDocuments: integer 1..=1000, citingFilter?: {documentTag?}}`; `citingFilter.citingNodeType` is **deferred** — a declare carrying it is **400 naming it as deferred** (D3-9). `reference_state`: `{edgeKinds?: ("link"\|"crosslink"\|"embed")[]}`, default all three. Unknown keys inside `params` are **400**. **Defaults are evaluation defaults and are never materialised (E1-3):** the stored `params` and its `RuleView` echo **only the keys the caller authored**, and `contentHash` compares the authored form. **`params` is an OBJECT, never `null` (M4):** an omitted `params` and an explicit `params: null` both decode to `{}` and are stored/served as `{}` — SH-40 does not admit present-and-null for this field — so the two are **one** authored form for the idempotency branch. | SH-12, SH-13, SH-15, SH-16, E1-3, D3-9, M4 |
| **5** | **LIFECYCLE, THE CAP AND THE WAIVER** | declare is idempotent **by content** for a **live** rule: same `(wiki,key)` + same `contentHash` ⇒ **200 `applied:false`** (no commit, no token, the same view); changed content under a live key ⇒ **409 `conflict`**; a **retired rule key is terminal** ⇒ **409**. Retire is a **tombstone** (keeps `createdAt`/authorship, adds `retiredAt`/`retiredBy`); retiring twice ⇒ **200 `applied:false`**; an unknown key ⇒ **404 `not_found`**. Declarations are capped at **32 live rules** per wiki; a retire frees the slot and the 33rd declare is **400 `validation_error`** with the pinned message `"a wiki may hold at most 32 live rules; this wiki has 32 — retire one before declaring another"`. **A waiver** is identity-addressed `(wikiId, ruleKey, subjectKey)` with **at most one live row**: identical live content ⇒ `applied:false`, different content ⇒ **409**, a declare when only retired rows exist **creates a new live row** (the tombstones stay, newest-first by `createdAt`); a retire with history but no live row ⇒ `applied:false`, no row at all ⇒ **404**. **No subject-domain validation (E1-5):** a waiver for a non-live node, a deleted fact or a mismatched arm is **accepted and inert** — never a 400 — because an acceptance must be declarable ahead of the thing it accepts. **No waiver may be produced by `approveFact`** and no batch method declares one (`BATCH_METHODS` stays **8**). A waiver's `reason` is non-empty (**400**). | SH-30, SH-34, SH-35, SH-42, SH-43, E1-5, E1-9, E1-10, D3-7 |
| **6** | **THE LISTS, THE COUNTS AND `integrity`** | `GET /rules` returns `rules` ordered `ruleKey` ascending with `counts {live, retired, cap, total}`; `GET /waivers` returns `waivers` newest-first by `createdAt` with `counts {live, retired, total}` (no `cap`: no waiver cap). **`counts` describes the wiki (and, for waivers, the `ruleKey` filter) — not the page and not `includeRetired`** (E1-4); `includeRetired` filters only the returned array. `integrity.duplicateKeys` counts only rows that **violate** their record type's invariant: a rule key with more than one row, or a waiver identity with more than one **live** row; a retire→re-declare history is conforming and stays **0** (N-19). **The waiver array serves one row per identity (M1):** among an identity's live rows only the **lowest-`createdAt`** one is served (§4.8's winner), plus its retired rows when `includeRetired` is on — so a corrupt pair of live rows shows up in `integrity.duplicateKeys` and in `counts` (which counts **rows**), **never** as two rows of the page. | review §5.3, §5.6, §4.8, SH-43, E1-4, M1 |
| **7** | **THE REFUSAL NESTING AND THE TRANSPORT BOUNDARY** | an **engine** refusal on the four write routes is `payload.error = {code, message}` inside the F2 envelope (the documents/facts/ontology-instance convention, E1-6); a list read's refusal follows the landed paged-read convention (the top-level `{code, message}`, like `GET /changes`/`GET /wikis/:id/nodes`); a **transport** refusal (malformed JSON/envelope, the two schema/id codes) is top-level `{code, message}`; an unknown method is the closed **422 `unknown_method`**. The batch's root `{failedOp, error, applied}` shape is **not** used, and `applied`/`failedOp` are batch-only. All six routes require the boot's Bearer token (only `GET /engine/status` is exempt); `caller` is a decode-layer presence check and `authorship` the A1 record — the engine records, never arbitrates. An unknown wiki is **404 `wiki_not_found`** on all six. **On the four write routes `args.wikiId` is authoritative and the path `:id` is decorative** (the `POST /documents` precedent), so a path/args mismatch is **not** a refusal — the record goes to the wiki the args name. **No `/changes` row is emitted** by any of these routes (§5.1's declaration-bookmark model). | SH-33, SH-37, SH-38, SH-39, SH-40, E1-6, E1-7, M6 |

**Count and census (as moved by unit 1):** `route_bijection()` 34 → **40** (six
rows appended after row 34); live `router()` 31 → **35** (one `.route(` per new
path — the two-verb `/rules` and `/waivers` paths chain `.post().get()`, the
pinned style); distinct paths 30 → **34** (the four new paths); non-exempt AUTH
rows 33 → **39** (the six rows are non-exempt; `/engine/status` remains the one
exemption; two new request-encoding classes: the two plain-JSON record reads and
the four envelope record writes). **Unmoved:** `ENGINE_ENDPOINTS` **11**, the
§11 code table **24**, `StoreError` variants **24**, the closed `/changes` `kind`
set **21**, `BATCH_METHODS` **8**, `INIT_CONSTRAINTS` **7** and
`registrySchemaVersion` **3**. The spec's §6.2 arithmetic is re-derived for
**unit 1 only**: the seven-row proposal would have read 41 rows / 35 paths / 36
registrations, but the unit boundary (E1-7) lands the six **record** routes now,
and the seventh (`GET /wikis/:id/incomplete`) appends after row 40 in unit 2.

**Recorded residuals (not contract, recorded so they are not rediscovered).**
(a) **A re-declared waiver row shares its `uid` with its tombstone.** The `uid` is
derived from `(wikiId, ruleKey, subjectKey)` — the **identity**, not the row — so a
retire→re-declare writes a second `:ShouldWaiver` row carrying the same `uid` as the
retired one. Nothing keys on `uid` today (the rows are addressed by their properties
and the identity is the model), so this is a **latent identity collision for later
units**, not a defect of this one; it is **not** redesigned here. (b) `commitToken`
on these six routes comes from the **relate commit bookmark**, while the document and
fact writes' tokens come from the **change counter** — two value spaces, so a consumer
comparing a rule/waiver token with a document token is comparing different things
(`docs/defects.md`, `SHOULD-P1`). (c) The four write routes serialize on the store's
`ontology_lock` and therefore contend with `apply_batch` — a throughput coupling, not a
semantics change (`SHOULD-P2`). (d) `params` is persisted as a **serialised JSON
column**, so no query can filter on it (`SHOULD-P3`).

**Unit-1 boundary, stated so nothing is pre-wired.** There is **no evaluation**
here: no item, score, ordering, candidate enumeration, watermark or aggregate is
served, and the record routes never consult a rule. A `should` violation
therefore cannot refuse, delay, downgrade or annotate any write (SH-5), cannot
enter the batch post-state validator (SH-6), and produces no feed row (SH-26) —
unit 2 owns the read that observes it.

#### 14.11.1 `ONTOLOGY-SHOULD-HAVE` unit 2 — the incomplete view (`GET /wikis/:id/incomplete`, row 41)

**Authority.** `docs/specs/ontology-should-have-review.md` §4.3–§4.5, §5.5,
clauses **SH-8–SH-10, SH-13, SH-14, SH-16–SH-29, SH-31, SH-32, SH-41, SH-46,
SH-47**, decisions D3-1…D3-10 and errata **E1**, **E2**, **E3 (§15)**,
**E4 (§16)** and **E5 (§17)**.
**Additive only:** one route row (**41**), no §11 code, no `StoreError` variant,
no `/changes` `kind`, no `ENGINE_ENDPOINTS` row and no batch method.

```
GET /wikis/:id/incomplete?order=&limit=&offset=&type=&subjectKind=
                                            (plain JSON; no envelope, no cursor)

→ 200 { "wikiId": "wiki-1", "order": "interconnectedness", "watermark": "42",
        "limit": 20, "offset": 0,
        "candidates": 118, "total": 37, "waived": 4,
        "byType": { "Claim": 37 },
        "bySubjectKind": { "node": 37, "fact": 0 },
        "items": [ <EvaluationItem>, … ] }
→ 400 top-level { code: "validation_error", message }   (limit/offset/order/type/subjectKind)
→ 404 top-level { code: "wiki_not_found", message }
```

| # | clause | what the shell may rely on | cites |
| --- | --- | --- | --- |
| **1** | **THE ROUTE, THE WINDOW AND THE FILTERS** | the seventh route is **row 41**, GET-only, appended after row 40. `order` is the closed one-value set (`interconnectedness`, the default). `limit` is **1..=100, default 20**; `offset` is a non-negative integer, default 0; an `offset` past the end is a **200** with `items: []` and every aggregate present. **An unparseable `limit` is the same 400 as an out-of-range one (E3-4)**, consistent with `offset`. `subjectKind` is `node`\|`fact`; `type` is node-arm only and **implies** `subjectKind=node`, so `type` with `subjectKind=fact` is **400** and an **unknown/typo'd `type` is 400 naming it** (never a silent empty result); the one **known-but-unaddressable** token (`Community`) answers the declare path's own sentence (L-4). **The response has no `cursor`; a stray `cursor` parameter is ignored like any unknown query param (E3-3)**, and a change of `order`/`type`/`subjectKind` re-pages with `200`. **A node that instantiates two rule types is ONE subject: it reports the lexicographically first enumerated type (E4-3 / M-1), `type` selects on that reported value, and `byType` buckets it once.** Every query-param refusal is **top-level** (a plain-JSON read, E2-2). | review §5.5, SH-27, SH-28, SH-29, N-21, N-26, D3-5, E3-3, E3-4, E4-3 |
| **2** | **THE ITEM SHAPE (EXACT)** | `items[i]` is exactly `{subject, type, typeResolvable, score, components, violations}` (E3-2). `subject` is `{subjectKind, documentId, nodeId}` or `{subjectKind, wikiId, factKey}`. `type` is the type string for a node subject and **`null`** for a fact subject; `typeResolvable` is `true` for a built-in token, `true`/`false` for a custom type, **`null`** for a fact. `components` is exactly `{citationDocuments, referenceDocuments, relationPeers, communityMemberships}` — all four keys, zeros included — and `score` is exactly their weighted sum. `violations` is `ruleKey`-ascending, each `{ruleKey, kind, measuredDocuments, reason}`. | review §4.3, SH-20, SH-40, E1-2, E2-1, E3-2 |
| **3** | **THE SCORE** | `score = C + 0.5·R + 0.5·P + 0.25·M` in integer **quarter-units**, rendered as a decimal with at most two fraction digits. `C` is the score-citation count (**distinct citing documents**, the subject's own document excluded — a fact's home is its own), `R` the distinct document ids its outgoing `link`/`embed`/`crosslink` edges target, `P` its distinct `Relation` peers (same-document peers excluded), `M` its incoming `Member` edges from a `Community` node. **`R`, `P`, `M` are each capped at `C`** in both `components` and the score, so `score ≤ 2.25·C`; **`C = 0` ⇒ `score = 0.0`** (a subject with no citations cannot rank), and a **less-cited but more-connected** subject can outrank a better-cited one — `(4,4,4,4) ⇒ 9.0` above `(8,0,0,0) ⇒ 8.0` — which is the accepted trade-off (D3-4), not a defect. `components` carries the **capped** terms, so `score` is always exactly their weighted sum. | review SH-21, SH-41, SH-23, §4.5, D3-4 |
| **4** | **THE CITATION SET AND THE FIAT EXCLUSION** | citing documents are a **union deduped by document** (ten citations from one document are one, and a document that both owns a citation pair and links to the subject counts once). A fact's citations are its stored `citations` pairs plus the source documents of reference edges targeting its **home coordinate**; a node's are the source documents of reference edges targeting it plus the citation documents of any fact homed on it. **An approval credits nothing:** *every* document whose stored `(attests_wiki, attests_fact)` equals the subject's `(wikiId, factKey)` is removed from both counts — the exclusion is **set-valued** over the stored binding, never one projection and never the cosmetic `attestation` tag; and for a **node** subject the bound set is the **union over the facts homed on it**, so a fiat approval credits neither the fact nor its home node (E4-1/E4-4). `required_property` reads the instance map of the **rule's own arm type**, not the subject's reported type (E4-2). `measuredDocuments` is the rule's own count with its `citingFilter.documentTag` applied; on `required_property`/`reference_state` it is **`0`** (E3-1) and the kind-specific count is in `reason`. A stored citation counts whether or not its document still exists. | review SH-8, SH-9, SH-10, SH-13, SH-14, SH-15, SH-22, §4.4, E3-1, E4-1, E4-2, E4-4 |
| **5** | **THE ORDER AND THE AGGREGATES** | the page is the `offset`/`limit` window of a **globally ranked, complete** list — no cap, no truncation, no refusal (SH-31). Order is `score` **descending**, then the **field-wise** tuple `(subjectKind, documentId, nodeId, factKey)` ascending (`fact < node`, absent fields as the empty string) — never a concatenated key. **Every response** carries aggregates over the whole filtered evaluation: `candidates` (subjects evaluated), `total` (incomplete after waiver suppression), `waived` (would be incomplete but for a live waiver), `byType` (over the incomplete node subjects; keys bounded by the live rules' node types; no zero entry, no fact key, no top-K, no `other` bucket) and `bySubjectKind` (`{node, fact}`, both keys always present). Invariants: `total = sum(byType) + bySubjectKind.fact`; `candidates ≥ total + waived`. | review SH-25, SH-29, SH-31, SH-46, N-25 |
| **6** | **WAIVERS, DERIVATION AND READ-ONLY** | incompleteness is derived **per request**; a retired rule or waiver is excluded on the next read, and no flag is cached. A live waiver matching `(ruleKey, subject)` excludes its violation; a subject whose every violation is waived leaves `total` and is counted in `waived` (a subject with one waived and one live violation stays in `total`; a waiver on a satisfied subject is accepted, inert and counts nothing). **The read writes nothing:** no rule, waiver, cache or evaluation state persists and **no `/changes` row is emitted**. `watermark` is the commit read **at evaluation start** — a snapshot token, not a cursor — and a concurrent write during the evaluation is **not excluded** (RR-2), so a changed watermark means "restart at offset 0". | review SH-17, SH-18, SH-19, SH-26, SH-42, SH-46, E2-4, E2-6, SH-29 |

**Count and census (as moved by unit 2):** `route_bijection()` 40 → **41** (one
row appended after row 40); live `router()` 35 → **36** (one `.route(`); distinct
paths 34 → **35**; non-exempt AUTH rows 39 → **40** (`/engine/status` stays the
one exemption; the view is a new plain-JSON read, so the AUTH class sums
`11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 3 + 4 = 40`). **Unmoved:**
`ENGINE_ENDPOINTS` **11**, the §11 code table **24**, `StoreError` variants
**24**, the closed `/changes` `kind` set **21**, `BATCH_METHODS` **8**,
`INIT_CONSTRAINTS` **7** and `registrySchemaVersion` **3**.

> **The census above is unit 2's dated reading (E1b/L-7).** **The in-force
> partition is §14.15's** — rows **46**, distinct paths **39**, live `router()`
> **40**, non-exempt AUTH **45**, and the **fifteen** request-encoding terms
> summing **45** (`… + 4 + 6 + 1 + 1`, the last term `CLASS_IMPORT_WRITE`). A
> later unit's delta is recorded in its own appendix and never edits this
> paragraph (the §14.12 forward-pointer pattern).

**SH-47's measured cost (the DONE-row deliverable).** The bench
(`tests/should_have_view_bench.rs`, `#[ignore]`d) seeds **500** `Claim`
candidates with all four score terms live and **50** live waivers (450 incomplete
after suppression) and times **10** `limit=20` requests over one unchanged store
on an **AMD Ryzen 5 4500U**: **median 85.5 ms** at landing and **median 91.7 /
99.0 / 92.7 ms** over three post-U2b re-runs (min 83.5–95.3, max 95.0–137.3) —
i.e. ≈0.17–0.20 ms per candidate-evaluation, with the run-to-run spread wider
than the deltas. The numbers are recorded in the tracker's DONE row. The
evaluation walks the whole candidate set per request — the
accepted price of D3-2's complete, globally ranked view — so the per-request cost
grows with the candidate set, never with `limit`.

### 14.12 REFUSED — engine document→bytes compilation for a consumer schema (inbound `FR-GNOSIS-01`); the compile duty is the CONSUMER's (2026-12-22)

**Authority.** `docs/specs/wiki-compilation-settings-review.md` — **§3** (clauses
**R-1…R-6**, the refusal in terms) and **§10** (the five gate-1 rulings, all as
recommended, 2026-12-22) — with decision rows **`WIKI-COMPILATION-REFUSED`**
(the ruling) and **`WIKI-COMPILATION-SETTINGS`** (the opaque settings record,
approved at the same gate) in `docs/decisions.md`. **The user's ruling is
Option 0 — *"Take 0 for now"***, taken after two independent reviews of the FR
recommended refusal (engine-side **20** findings, consumer-side **16**; both
consumer-side artifacts are cross-repo). **A `docs`-only pass, the justified
zero-row exemption (`PBT-GATE-MANDATORY`): no rule change, no §11 row, no
register row, no red set, no `src/`/`tests/` change.**

> **REFUSED: the engine does NOT compile a stored document graph to bytes — or
> to text — for any consumer schema, at any version, under any route, method or
> configuration name.** There is no compile route, no renderer, no template
> evaluation and no "preview". **The three grounds, recorded:**
>
> **(a) It is a schema-agnostic backend.** The engine's model is the
> node/edge/property contract (`docs/specs/gnosis.md` §4.2.1–§4.2.3), **closed
> at four node kinds** — `content`, `fact`, `reference`, `community`
> (§4.2.8.3) — **and nine edge kinds** — the seven structural
> `link`/`embed`/`crosslink`/`doc-head`/`next-section`/`doc-end`/`doc-child`
> plus the semantic `relation` (§4.2.7.2) and the `member` edge a community is
> declared with (§4.2.8.3). **None of them is a `line` kind**, so "line nodes"
> are not an engine concept and a compiler would have to invent one, i.e. change
> the contract for one consumer's document schema.
>
> **(b) The conformance oracle would live in another repository.** Correctness
> of the emitted bytes is defined by the consumer's schema, which this repo
> cannot test against, so the engine would ship an artifact whose conformance it
> cannot judge — and a compile output is neither a graph structure nor a
> **rebuildable derived index** over one (`gnosis.md` §4.2.7.2). Every revision
> of that schema would also become a Gnosis unit, making this repo's cadence a
> function of another repo's schema history.
>
> **(c) The information is already served; the policy is what was missing.** The
> sufficient read is **`getDocument`** (`GET /documents/:id`, §14.2 row 2 — the
> `Document` body whose `graph` carries the document's nodes and edges,
> `gnosis.md` §4.1.1), with the adjacency primitives (§4.2.5), the fact reads
> (§14.8/§14.9) and the wiki's document list for traversal-shaped assembly.
> **One caveat the consumer must know (`L-7`):** that route is a **GET carrying
> an F2 body** — the `documentId` is read from `payload.args`, not from the path
> — so a proxy or client that strips a GET body turns the read into
> `400 invalid_json`. **Compilation happens in the consumer's process, against
> the consumer's schema, with the consumer's conformance vectors**; `Document`
> and the graph reads it already serves are all the engine emits.
>
> **The one wiki-scoped compilation surface the engine does expose is the
> settings record** — `docs/specs/engine-wire-contract.md`'s sibling appendix at
> `docs/specs/wiki-compilation-settings-review.md` §4–§5 (`POST`/`GET
> /wikis/:id/settings`, `POST /wikis/:id/settings/:setting_key/retire`; rows
> 42–44 — **landed 2026-12-22 as §14.13**) — and it stores the consumer's own
> settings as
> **opaque** data the engine **never interprets, validates for meaning, defaults
> or executes**. That record is where a per-wiki policy lives; it is not a
> compiler and must never be read as a partial one.

**Census — UNMOVED by this note, stated so it cannot be mistaken for a surface
change:** `route_bijection()` rows **41**, distinct paths **35**, live
`router()` registrations **36**, non-exempt AUTH rows **40**, the §11 code table
**24**, `StoreError` variants **24**, the closed `/changes` `kind` set **21**,
`ENGINE_ENDPOINTS` **11**, `BATCH_METHODS` **8**, `INIT_CONSTRAINTS` **7**,
`registrySchemaVersion` **3**. §14.1–§14.11 are untouched; the settings record's
own census delta (rows **41 → 44**, paths **35 → 37**, registrations
**36 → 38**, AUTH **40 → 43**, registers as `wiki-compilation-settings-review.md`
§6.1) belongs to **that** unit, not to this note.

**Cross-references:** `docs/specs/gnosis.md` §4.2.1–§4.2.3 (the closed kinds),
§4.2.7.2 (single source of truth; derived indexes are rebuildable), §5.5 (the
Emerald edge is graph editing, not rendering); §14.1 (the `GRQ-8` refusal
precedent); §14.2 row 2 and its *"a body is required on every path"* posture
(the `L-7` caveat); decision rows `WIKI-COMPILATION-REFUSED`,
`WIKI-COMPILATION-SETTINGS`; the FR's own "Fix shape" branch (a documented
refusal naming the duty) is what this note discharges.

### 14.13 Appendix — the **wiki compilation settings record** (`WIKI-COMPILATION-SETTINGS`, 2026-12-22)

**Authority.** `docs/specs/wiki-compilation-settings-review.md` **revision 2.1**
as amended by **errata E2** and **errata E3 (§14)** — §4 (the record: `WCS-1`…`WCS-9`),
§5 (the wire: `W-1`…`W-8`), §7 (`INV-1`…`INV-10`) and §10.2 (the five rulings
`D-1`…`D-5`, all as recommended) — with decision row
**`WIKI-COMPILATION-SETTINGS`** in `docs/decisions.md`. This subsection is the consumer-facing half of the three
routes; §14.12 is the sibling **refusal** (`FR-GNOSIS-01`): the engine compiles
nothing, and this record is where the consumer's own policy lives.
**Additive only:** three route rows (**42–44**), no §11 code, no `StoreError`
variant, no `/changes` `kind`, no `ENGINE_ENDPOINTS` row, no batch method, no
`INIT_CONSTRAINTS` row, and no clause of §14.1–§14.12 moves.

**The wire shape, stated once.**

```
POST   /wikis/:id/settings                                 (declare; F2 envelope)
GET    /wikis/:id/settings?includeRetired=&limit=&offset=  (plain JSON page)
POST   /wikis/:id/settings/:setting_key/retire             (retire; F2 envelope)

→ 200 { schemaVersion: 1, idFormat: "opaque-string-v1",
        payload: { method, resultVersion: 2, result: <WikiSettingView>,
                   commitToken: "<decimal>" } }
→ 200 { … payload: { method, result: <view>, applied: false } }     (content no-op)
→ 409 { … payload: { method, error: { code: "conflict", message } } }
→ 400/404/503 { … payload: { method, error: { code, message } } }   (engine refusal)
→ top-level { code, message }                                       (transport refusal)
```

**The record, stated once (§4.1).**

```
WikiSettingView = {
  wikiId, settingKey,                       // identity: (wikiId, settingKey)
  schemaId, schemaVersion,                  // the CONSUMER's pair — opaque
  settings,                                 // OPAQUE JSON object; never interpreted
  authorship, caller,                       // the A1 record / a presence check
  createdAt, retiredAt?, retiredBy?,        // retiredAt/retiredBy present-and-null
  contentHash                               // derived over (schemaId, version, settings)
}
SettingsPage = { wikiId, settings: [ … ], counts {live, retired, cap, total},
                 limit, offset, integrity {duplicateKeys} }
```

| # | clause | what the shell may rely on | cites |
| --- | --- | --- | --- |
| **1** | **THE ROUTES AND THE PAGING IDIOM** | three routes over **two paths**, appended as rows **42–44**: the declare and the list share `/wikis/:id/settings` (one `.post().get()` registration — the **seventh** two-verb path), and the retire is `/wikis/:id/settings/:setting_key/retire`. The list shares the record family's paging idiom: `limit` **1..=100, default 50**; `offset` a non-negative integer, default 0; `offset + limit` past the end is a **200 with an empty array** and `counts`/`integrity` present — never 404/416/400; `includeRetired` is exactly `true`/`false` (case-insensitive), anything else **400 `validation_error`** naming the parameter. **Unknown query params are ignored (E2-4):** there is **no** `schemaId` filter — a wiki holds ≤ 16 keys, so one request is the whole page. There is **no by-key GET** in v1. | review §5 W-1/W-5/W-7, WCS-6 |
| **2** | **THE RECORD AND ITS IDENTITY** | a setting is a first-class record scoped to exactly one wiki, identity **`(wikiId, settingKey)`**, with **at most one live row**: one row per key, tombstones retained, no global registry, no cross-wiki record, no inheritance and no fallback. `settingKey` matches **`^[a-z][a-z0-9_-]{0,63}$`** (byte-identical to §14.11's `ruleKey`; a dotted namespace is **not** a key). `schemaId` matches **`^[a-z][a-z0-9._-]{0,63}$`** — dots legal, **slash refused** (the version is decomposed into `schemaVersion`). `schemaVersion` is a JSON integer in **`[1, 2^31−1]`**. The view carries exactly the ten fields above; `retiredAt`/`retiredBy` are present-and-`null` before retirement. | review §4.1, §4 WCS-1/WCS-2, `D-1`/`D-2` |
| **3** | **VALIDATION IS STRUCTURAL AND CLOSED; OWNERSHIP IS NOT CONTENT** | the engine performs **nine** checks and no others (`WCS-3`): the two grammars, `schemaVersion`'s integer range, `settings` **present and an object** (never defaulted to `{}`), the canonical size cap, the 16-live cap, the decode-layer `authorship`/`caller` presence, wiki existence, and the **duplicate-member-name** refusal (a repeated name inside `settings` at any level is **400 naming the path**, compared on the **decoded** name — an escape-spelled repeat is the same name, `E3-8`; a JSON parse would silently keep the last value). It validates **nothing inside** `settings` (`WCS-4`): no key is required, forbidden, typed, ordered or compared, and `schemaId`/`schemaVersion` are an opaque tuple with no registry (`INV-1`). **Errata E2:** a **different `schemaId`** under a live key is **OWNERSHIP** ⇒ **409**, the holder unmoved, transfer = retire + declare (`E2-1`); a **changed `schemaVersion`/`settings` under the same `schemaId`** is CONTENT ⇒ the replace (`E2-1`); an **absent** `schemaVersion` is the transport's bare **`400 invalid_envelope`** while a **present** out-of-range one is the engine's **`400 validation_error` naming it** (`E2-2`); **both write routes' `args` are CLOSED** — any member beyond the declared set (the declare's seven, the retire's three) is **400 naming the offending member**, `contentHash` included (it is derived, never authored) (`E2-5`, `W-8`/`N-4`). | review §4 WCS-3/WCS-4/WCS-8, §5 W-2/W-8, errata E2 |
| **4** | **THE CANONICAL FORM AND `contentHash`** | the engine stores and serves `settings` in the **canonical** form: object keys sorted by byte order, no insignificant whitespace, `serde_json` escaping (no solidus escape, non-ASCII raw UTF-8), numbers by kind (`1` stays integral, `1.0` fractional). `contentHash = fnv1a64(schemaId ‖ 0x1e ‖ decimal(schemaVersion) ‖ 0x1e ‖ canonical(settings))`, **16 lower-case hex**. The two pinned vectors: `emerald-code-graph` / `1` / `{"template":"# {{title}}","path":"a/b","heading_start":2,"ratio":0.5,"sigil":"🚀"}` ⇒ `b0fcf23a292b85d9` (84 canonical bytes), and `{}` ⇒ `d4fd71564a2ea637`. A re-declare that changes **only** member order or whitespace is `applied:false`; the cap is measured on these bytes. **Changing the canonicaliser, the preimage or the hash is a record-format change** (`WCS-9` item 5). A consumer cannot recover its own bytes and must not try. | review §4 WCS-7/WCS-9, §4.7 |
| **5** | **THE LIFECYCLE AND THE EDIT PATH (`D-4(C)`)** | identical live content ⇒ **200 `applied:false`** (no commit, no token, the same view). A changed declare under a **live** key with the **same `schemaId`** is the **atomic replace**: one transaction writes the tombstone **and** the new live row, the response is the new view with **one** token, and no reader can observe the wiki with no live row for that key (`INV-10`). A **different `schemaId`** under a live key is **409** (clause 3). Retire is a **tombstone**: it keeps `createdAt`/`authorship`/`caller`/`contentHash`, adds `retiredAt`/`retiredBy` (the retire's authorship), never deletes; **retiring twice ⇒ `applied:false`**; a retire of a key with **no row at all** ⇒ **404 `not_found`**; a retire with only retired rows ⇒ `applied:false`. **A retired key is re-declarable** — the declare creates a new live row and the tombstones stay. **Every edit adds exactly one tombstone**, so `counts.retired` grows per edit. A failed replace (e.g. over the byte cap) leaves the old live row unchanged. | review §4 WCS-5, §5 W-4, `D-4(C)`, `INV-10` |
| **6** | **THE LIST, THE COUNTS AND `integrity`** | `GET /wikis/:id/settings` returns `settings` ordered **`settingKey` ascending**; **within one key the LIVE row first, then the retired rows newest-first by `createdAt`, then `retiredAt`, then `contentHash`** (`E2-3`, **as amended 2026-12-23**). **The third term is the content hash, not "row identity"** — a row's identity is a function of `createdAt`, so it would be degenerate on exactly the tie it exists to break — and **a `createdAt` tie is unreachable at nanosecond resolution**, so the term is a **total-order guarantee, not an exercised branch**: no test fakes a tie, and the guarantee is that the comparator never returns `Equal` for two distinct rows of one key. `counts {live, retired, cap: 16, total}` describes the **wiki**, not the page and not `includeRetired` (which filters only the array). `integrity.duplicateKeys` counts only keys with more than one **live** row; a retire→re-declare history is conforming and stays **0**. A retire **frees a live slot** (the cap counts live rows, not rows). Tombstones are not capped and are not compacted (`docs/defects.md` `WCS-P4`). | review §4 WCS-6, §5 W-5, errata E2-3 (amended 2026-12-23) |
| **7** | **REFUSALS, PLACEMENT AND THE TRANSPORT BOUNDARY** | an **engine** refusal on the two write routes is `payload.error = {code, message}` inside the F2 envelope and carries **no root `code`**; a **list-read** refusal is the top-level `{code, message}`; a **transport** refusal (malformed JSON/envelope, `unsupported_schema_version`, `unknown_id_format`, an unknown method) is **always** the bare top-level `{code, message}`, no envelope. Codes used are **all existing** (the §11 table stays **24**): `validation_error`, `invalid_envelope`, `wiki_not_found` (**404**), `not_found` (**404**, the retire of a key with no row), `conflict` (**409**), `persistence_unavailable` (**503**). An unknown method is the closed **422 `unknown_method`** on both write routes. All three routes require the boot's Bearer token (only `GET /engine/status` is exempt). **`args.wikiId` is authoritative and the path `:id` is decorative** on both writes, so a path/args mismatch is **not** a refusal (the record/tombstone lands in the args wiki); on the retire the **key is the path segment and is authoritative there**. **No consumer may parse a `message`.** | review §5 W-2/W-3/W-8, §7.1 |
| **8** | **OPACITY, INVARIANTS AND THE FEED BOUNDARY** | the engine stores and returns `settings` **value-faithfully** — every key including unknown ones, every nesting level, every string byte, every number kind — and never evaluates, interpolates, defaults, resolves, fetches, executes or redacts one (`INV-2`/`INV-3`/`INV-6`/`INV-7`). A setting is **invisible to every document path**: declaring, replacing or retiring one moves no document's `revision`/`state`/`updatedAt`, changes no `should`-have evaluation or watermark, and relates to no other record (`INV-4`/`INV-8`/`INV-9`); no document body ever carries a setting. Per-wiki isolation is total, and the 16-live cap is per wiki (`INV-5`). **A settings write emits NO `/changes` row and advances no cursor** (`W-6`/`D-3`): the closed `kind` set stays **21**, and change detection is a **re-read plus a `contentHash` comparison** — the response is read-stable, so two reads are comparable. The `commitToken` is the relate **bookmark**, never a feed cursor and never comparable with a document token (`SHOULD-P1`). | review §7 `INV-1`…`INV-10`, §5 W-6, `D-3`, `WCS-7` |

**Count and census (as moved by this unit):** `route_bijection()` 41 → **44**
(three rows appended after row 41); live `router()` 36 → **38** (one `.route(`
per new path — the two-verb `/settings` path chains `.post().get()`); distinct
paths 35 → **37**; non-exempt AUTH rows 40 → **43** (`/engine/status` stays the
one exemption; the settings list joins the plain-JSON paged-read class and the
two write routes the F2-envelope record-write class, so the partition sums
`11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 4 + 6 = 43`). **Unmoved:**
`ENGINE_ENDPOINTS` **11**, the §11 code table **24**, `StoreError` variants
**24**, the closed `/changes` `kind` set **21**, `BATCH_METHODS` **8**,
`INIT_CONSTRAINTS` **7** and `registrySchemaVersion` **3** — the canonical form
and the hash are the sibling family's, so no record-format version moves.

**Recorded residuals (not contract, recorded so they are not rediscovered).**
(a) `commitToken` on these routes comes from the **relate commit bookmark** while
document/fact tokens come from the change counter — two value spaces
(`docs/defects.md` `SHOULD-P1`); a consumer must not compare them and must not use
one as a change-feed cursor. (b) The three writes serialize on the store's
`ontology_lock` and therefore contend with `apply_batch` (`SHOULD-P2`). (c)
`settings` is persisted as a **serialised JSON column**, so no query can filter
on it (`SHOULD-P3`). (d) Tombstone growth is **per edit** and uncompacted
(`WCS-P4`). (e) A setting is **not a secret store**: the record is served in full
to any caller holding the boot token, and the engine cannot redact without
understanding the value (`INV-7`).

**Unit boundary, stated so nothing is pre-wired.** There is no compile, render,
preview, template evaluation or "dry-run compile" anywhere in this family
(§14.12, `R-1`); no `schemaId` filter; no per-document setting; no engine-side
default, inheritance or fallback; and no meaning-based validation of any kind.

### 14.14 Appendix — the per-wiki **graph export** (`WIKI-EXPORT`, `GET /wikis/:id/export`, row 45) (2026-12-23)

**Authority.** `docs/specs/wiki-export-review.md` as **REVISION 4**, with
**REVISION 5**'s E1b errata (the fix pass of 2026-12-23 — H-1/M-2/M-3's clause
3 restatement, M-4's class choice, M-5, L-5) — §3 (clauses
**WX-1…WX-13**, including **WX-13**'s divergence record), §5.1 (the census at the
post-settings base and the ordering record: this route is **row 45**), §5.2 (the
pinned assertion sites), §6 (invariants **INV-EX-1…INV-EX-9**) and §8.1 (the
decisions **D-EX-1…D-EX-7** as ruled) — with decision row
**`WIKI-EXPORT-APPROVED`** in `docs/decisions.md`. §14.13 is the sibling record
(the settings rows 42–44) and §14.12 the sibling **refusal**; this subsection is
the consumer-facing half of the export. **Additive only:** one route row
(**45**), **no §11 code**, **no `StoreError` variant**, **no `/changes` `kind`**,
**no `ENGINE_ENDPOINTS` row**, **no batch method**, **no new golden vector** (the
route has no envelope and no codec) and no clause of §14.1–§14.13 moves.

**The wire shape, stated once.**

```
GET /wikis/:id/export?limit=<1..=100>&cursor=<opaque>      (row 45, GET-only)

→ 200 { format: "provident-graph/1", format_version: 1, wiki_id: "wiki-1",
        wiki: { wiki_id: "wiki-1", name: "Field notes" },
        watermark: "<decimal>", ontology_version: 7, limit: 50,
        cursor: "<watermark>:<ordinal>" | null,
        complete: false, retry: false,
        counts: { documents: 12, facts: 40, instances: 3 },
        ontology: { version: 7, registry_schema_version: 4, wiki_id: "wiki-1",
                    wiki_term: "wiki_1", definitions: "own", valid: true, errors: [],
                    node_types: [...], relationship_types: [...],
                    properties: [...], constraints: [...],
                    counts: { node_types: 3, relationship_types: 1,
                              properties: 7, constraints: 2 },
                    versions: [...] },
        items: [ { kind: "document", document: <the `result` member of GET /documents/:id> },
                 { kind: "fact",     fact:     <the E1 FactView, verbatim> },
                 { kind: "instance", entity: "node", type: "Person",
                   identity: { documentId: "doc-1", nodeId: "n1" },
                   properties: { email: "a@b" }, wikiId: "wiki-1" } ] }
→ 200 { …, retry: true, items: [], complete: false, cursor: <the request's cursor> }
→ 400 top-level { code: "validation_error", message }        (limit; a malformed cursor; an
                                                              undecodable query string)
→ 404 top-level { code: "wiki_not_found", message }
→ 502 top-level { code: "engine_error", message }            (a row that is there and cannot
                                                              be decoded; a row that is GONE
                                                              retries instead)
→ 503 top-level { code: "persistence_unavailable", message } (the fenced handle)
→ 401 top-level { code: "unauthenticated", message }         (transport; not a §11 row)
```

| # | clause | what the shell may rely on | cites |
| --- | --- | --- | --- |
| **1** | **THE ROUTE, ITS POSITION AND THE CENSUS** | `GET /wikis/:id/export` is **one** row, appended after row 44 as **row 45**, over one new distinct path, with one `.route(` registration. It is **GET-only** (a `POST` on the path is **405**), carries **no F2 envelope**, no `method` token, no `args`, no request body and **no method family**, and `:id` is the wiki and is **authoritative** (there is no second copy of it in a body). Census in force: rows **45**, distinct paths **38**, live `router()` **39**, non-exempt AUTH rows **44**, and the identity `45 = 38 + 7` (the export is not an eighth two-verb path). | review WX-1, §4.1, §5.1 |
| **2** | **READ-ONLY, AND THE ONTOLOGY HALF OF IT** | nothing moves: no document's `revision`/`updated_at`/`state`, no `:Change` row, no `journal` sequence, no `epoch()`/`commit_epoch()`, no cursor or retention-floor move, no derived-index rebuild, no query-audit row, and **no ontology revalidation** — the export may not clear the registry's dirty flag or rewrite `valid`/`errors` to answer a question it was not asked. It opens no transaction and holds **no lock past the response**, so a second request is served while a first is in flight. An export leaves **no engine-side trace**, so "who exported what" is a shell-side audit obligation. | review WX-2, INV-EX-1, §4.3.4, T-EX-9(ii)/(iii) |
| **3** | **THE MECHANISM — WHAT THE WATERMARK CLAIMS** | `watermark` is the **committed change head** `max(Meta{name:'head'}.seq, max(:Change.seq))`, read **on the page's own connection** in the order **token → content → token**, and reported **only when the read after the content equals the read before it**. A commit on the served surface that changes a byte **the watermark claims** — the `items` (the embedded document and fact bodies included) and the `counts` — cannot land without moving it (the head is written inside the writer's transaction), so a page can never pair state `S` with token `T+1`. **What it does NOT claim — and nothing else does:** **(b)** the page's second token, **`ontology_version`** (the wiki's registry version, equal to the block's `version` inside one page), covers the **wiki's ontology block and its instance set**: a declaration **and an annotation write** bump it while `watermark` stands still, which is correct behaviour, not an exception (OW-14/H-2), and **(c)** the **`wiki` record** (`{wiki_id, name}`) is served as stored and is not a freshness claim (no served route renames a wiki; the day one does, it must move the head or this clause is wrong). **Nothing else is excluded:** the item bodies **are** inside the watermark's claim, so an export that served a document the token does not cover would be a defect, not an exception. **The pair is the pin:** two pages may be concatenated only if **both** tokens match the first page's; either moving means discard and restart (clause 10). **The second token is sandwiched too (OW-S2b/AR2-01):** the page reads `ontology_version` **before** the instance content (`o1`) and again at the tail (`o2`), and retries when `o1 != o2` — so a declaration or annotation committing inside the build is a moved window, never a page whose `items` and token disagree. **Direction of the residual (OW-S2c/NEW-A):** the second token is the served cache; a page may carry an annotation committed **after** the token was sampled, **never the reverse**, and the consumer's pair check self-corrects it on the next page. **The engine does not restart a cursor on `ontology_version` alone** — an annotation writes no committed head, so that check is the **consumer's** (OW-14's chosen reading). **A row that disappears inside the window** (a served delete committing between the ordered id-list read and the body read) is *the window moving*, so it retries; `502` is reserved for a row that is **there** and cannot be decoded. When the window keeps moving the answer is the bounded-retry `200 retry:true` (clause 7) — **never** a `503`. Across pages, coherence is the **consumer's check** (clause 10). | review WX-3, WX-4, INV-EX-2, INV-EX-9, and the E1b H-1/M-2 clause |
| **4** | **THE TOKENS AND THE CURSOR** | `watermark` is a **decimal string** over the adapter's **change sequence** (the number a `commitToken` and the feed cursor carry — never relate's `relate:<n>` bookmark). It is **monotone and restart-stable**: a max over persisted state, with the un-trimmed `Meta{head}` row as the trim guard, so a reopen cannot rewind it and a stale cursor cannot be re-accepted after a restart. `cursor` is `"<watermark>:<ordinal>"`, both terms decimal: the second is the **item ordinal already delivered**, not a page number, and the cursor is **opaque** — a consumer must not parse it beyond treating it as a string. **`ontology_version` is the second token** (OW-14): the wiki's registry version, a JSON **number** equal to the `ontology` block's `version` **inside one page**. It is a content token over the wiki's ontology — bumped by an accepted declaration **and by an applied annotation write**, without appending to the `versions` log (which stays the declaration history) — never a feed cursor. **An instance write is a write even when the row is unchanged** (OW-S2b/AR2-06): it commits and advances `version`; the token-less no-op is the **declaration** rule, not an annotation rule. Each document item carries its own `revision`; each fact item its `updated_at`. **No `last_seq` and no `commitToken`** is exported per fact (`FactView` carries neither — the stored `last_seq` is a write precondition a future restore must regenerate). | review WX-4, WX-7, §1.3; OW-14 |
| **5** | **WHAT IS IN IT** | the wiki record (`{wiki_id, name}`); **every document in the wiki**, in the order `document_id` ascending, each item's `document` being **exactly the `result` member of `GET /documents/:id`** (so an existing document decoder works unchanged once it is pointed at the member, the C4b `attests_*` binding included — a fiat attestation is an **ordinary document**, not a separate item kind); then **the wiki's facts**, in the order `fact_key` ascending, each item's `fact` being the **E1 `FactView` verbatim** (the `attestation` block included where present); then **the wiki's annotation `instance` items** (OW-14/OW-15), ordered `(entity, type, documentId, nodeId\|edgeKey)` after the document and fact families, each `{kind, entity, type, identity, properties, wikiId}` — the landed `GET /ontology/instances` item shape plus the row's entity and wiki; **an annotation whose identity no longer exists (a hand-edited out-of-band delete) still travels**, and the block's snapshot reports the wiki `valid:false` with the finding rather than silently dropping it (AR2-08); `counts {documents, facts, instances}` describing **the wiki**, not the page; and **this wiki's** `ontology` block (OW-14: `version`, `registry_schema_version`, `wiki_id`, `wiki_term`, `definitions`, that wiki's `valid`/`errors` snapshot, the four declaration arrays, the four **custom** counts and the carried `versions` log bounded at 256 — all snake_case, a property spelling **`value_type`**; this is NOT `GET /ontology`'s camelCase body). The fact set is the E1 read's own: the query joins each fact to its **home document** (`MATCH (d:Doc {doc_id: f.document_id})`), so `counts.facts` and the fact items agree with `GET /wikis/:id/facts` — the join is **defence-in-depth** (it can only drop a fact whose home document is gone, a state the served routes cannot create), never a second filter a consumer must replicate. An **empty wiki** is a `200` with `items: []` and `complete: true`, never a `404`. **The item stream is open by `kind`:** a consumer **must ignore** an item whose `kind` it does not recognise — it must not refuse the page, drop the rest of it or fail the artifact — which is what makes a later additive item family non-breaking. | review WX-5, WX-8, WX-11(e), §4.2, D-EX-1/D-EX-4; **OW-14/OW-15 (REVISION 6)**; and the E1b L-4 clause |
| **6** | **WHAT IS NOT** | **not** another wiki's *authored* vocabulary (a pre-fork copy may travel only with `forked:true`, and `definitions:"inherited"` makes it visible — C-1), **not** the store-level registry body — built-ins, `distinct`, `wikis[]` and the store migration log are `GET /ontology`'s, not this block; **not** rules/waivers, the query-audit log, the change feed, cursors/the floor, a derived artifact (vector/lexical indexes, fusion scores, the incomplete view, a community's derived state), durable-store/checkpoint bytes, document history, secrets or host state, and **not** a per-fact `last_seq`/`commitToken`. **OW-14 moves instances and the wiki block *in*:** the `instance` kind and the wiki's definitions/`valid`/`errors`/`versions` are now **carried** (clause 5), so the old "no instances, no registry body" sentence is the superseded record. | review WX-6, INV-EX-6; **OW-14/OW-15 (REVISION 6)**; C-1 |
| **7** | **PAGING, THE CURSOR'S TWO CAUSES AND THE OVER-CAP OUTCOME** | `limit` is **1..=100, default 50** (the record family's own window — one source, not a second literal pair); an unparseable, a zero and an over-100 `limit` are **one** `400 validation_error` naming the parameter and the bound, and a refused request never returns a `200` body. The request-parameter space is **closed** for `limit`/`cursor` but **unknown query params are ignored** (the paged-read rule). **The cursor's two causes are split (WX-13's divergence from §4.6 case (iii)):** a **malformed** cursor (`"abc"`, `"1:"`, `":2"`, `"1:2:3"`, `"-1:0"`, an empty `cursor=`) is **`400 validation_error`** — a silent restart on a garbage token would re-serve items already appended, duplicating content in a backup path — while a cursor whose **watermark differs** from the freshly-read one is **normal traffic** and **restarts at ordinal 0** with the current watermark; the sibling pagers (`/changes`, `/nodes`, `/edges`, `/facts`, `/incomplete`) keep case (iii) unchanged. An ordinal **at or past the end** is a `200` with `items: []`, `complete: true` and **no cursor** — never a `404`/`416`. A page carries **at most `limit` items** and the reader materialises **one document body at a time**; **there is no byte bound** (the engine has none — `P-1` is the open row for that gap, and this route inherits it rather than borrowing a *request* cap). `complete` is `true` **iff** this page contains the last item of the walk. **The `retry` outcome is not a page and not progress:** `200`, `retry: true`, `items: []`, `complete: false`, and **the cursor the request carried, echo-normalised** — canonical decimal, so `cursor=007:012` is answered `7:12` **by contract**, not by accident, and a first-page retry (no cursor in the request) answers `cursor: null`. On a retry page the **only** members that mean anything are `watermark`, `ontology_version`, `retry` and `complete`; `wiki`, `counts` and `ontology` are **advisory** reads of the attempt, never a claim about a served page. | review WX-7, WX-13, INV-EX-4, INV-EX-5, S-EX-9, S-EX-11, and the E1b L-5 clause |
| **8** | **ORDER AND DETERMINISM** | documents by `document_id` ascending, then facts by `fact_key` ascending, then annotation instances by `(entity, type, documentId, nodeId\|edgeKey)` — the store's own string order, in **one** ordinal space (a consumer resuming at ordinal *n* does not need to know which family *n* fell into). **Nothing time-varying is in the body**: no `exportedAt`, no request id, no random salt, no clock read, no map-iteration order. Therefore two exports of an **unchanged wiki** *and* an **unchanged registry and annotation set** are **byte-identical**; the scope is stated because it is real — an ontology declaration **or an applied annotation write** changes the block/`ontology_version`/`counts` and **must** change the bytes. | review WX-8, G5, INV-EX-3; OW-14 |
| **9** | **THE OUTCOME SET (CLOSED) AND THE TRANSPORT** | plain JSON, `Content-Type: application/json` exactly, **no envelope**; every refusal is **top-level** `{code, message}` (this is the plain-JSON read family, not the write families' `payload.error` nesting). The set is **closed** and made only of existing rows: **`400 validation_error`** (limit, malformed cursor), **`404 wiki_not_found`**, **`502 engine_error`** (a row that is **there** and cannot be decoded — a row that is **gone** is the retry outcome), **`503 persistence_unavailable`** (the fenced handle), the transport **`401 unauthenticated`** and the **`200 retry:true`** outcome — which is not an error at all. **A query string the transport cannot percent-decode (`cursor=%zz`) is inside the `400`**, not outside the set: the route extracts the query fallibly and renders the family's own `{code: "validation_error", message}` for it, because axum's default rejection is a **plain-text** body with no `code` and would therefore be an unclaimed outcome (E1b/M-5). **Absent, deliberately:** `engine_unavailable` (**FS-8** is "not ready"; the route never gates on READY, and contention is not unreadiness), `export_too_large` (no request is unservable — the bound is item count and one item always fits), `export_incomplete` (incompleteness is carried by `complete`), `resync_required` (the export is not the feed), `stale_revision` (§4.6's refusal stands) and `not_found`/`fact_not_found` (the route addresses a wiki). The Bearer token is required like every non-exempt row (only `GET /engine/status` is exempt). **No consumer may parse a `message`.** | review WX-9, WX-10, §14.5, and the E1b M-5 clause |
| **10** | **CONSUMER OBLIGATIONS AND THE UNIT BOUNDARY** | a consumer **may** rely on: every document item's `document` being exactly `GET /documents/:id`'s `result` member; all pages of one artifact **sharing one `watermark` and one `ontology_version` if it checks them** — and the obligation **is** the check: a page whose `watermark` **or** `ontology_version` differs from the first page's means **"discard and restart"**, never "append" (an annotation write moves the version and no head, which is why the pair exists); the concatenation from a cold start containing **each item exactly once**; `counts` describing the wiki, computed in the same window; the block being **this wiki's** registry; and the open-`kind` rule (clause 5). A consumer **must not**: treat the artifact as a source of truth or reconcile engine-ward from it; read `ontology` as the **store's** body (`distinct`/`wikis[]`/built-ins live on `GET /ontology`), or as a claim about the *enforced* schema; assume a document's `state`/reference `state` is a fresh derivation on its own store (it is the **exporter's** derivation at that watermark); **treat `retry:true` as progress**; parse a `message`. **An export is not a retention guarantee** — the engine may trim its journal and may delete documents between two exports; keep your copy. **Restore is explicitly not in this unit:** the artifact is a **portable copy, not a restorable backup**, and **whole-store restore from the durable checkpoint remains the only restore path**. Importing one wiki needs its own contract (id allocation, revision/precondition semantics, fact-key and annotation collisions, constraint validation, the per-wiki registry, feed/token meaning, document **state** transitions, the fiat attestation's **event chain**, cross-wiki citations dangling by design) and is **the required follow-up unit for the backup story** (D-EX-7). | review WX-11, WX-12, INV-EX-5…INV-EX-9, D-EX-7 |

**A citation's `cross_wiki` is only meaningful when `wiki_id` is present (I1c/Appendix D — the consumer obligation, not a defect).** A fact citation's cell is `{document_id, node_id, wiki_id, cross_wiki}`; when the cited document **is not in this store**, the projection reports **`wiki_id: null` and `cross_wiki: false`** (`src/facts/mod.rs:362-371`). A consumer **must** read that as *"the cited document is not in this store"* and **must not** read `cross_wiki: false` as *"this citation is intra-wiki"* — the two are different facts and only the first is true. **An edge is not affected:** `Edge.cross_wiki` is a **stored** field (`src/store/mod.rs:178`), written by the writer and read back verbatim, so an edge's cross-wiki marking is exact whether or not its target resolves. *(This is the import review's Appendix D text, landed with the unit that touched both files; it is deliberately **not** a `docs/defects.md` row — the projection behaves exactly as written and documented.)*

**Count and census (as moved by this unit, at its post-settings base):**
`route_bijection()` 44 → **45** (one row appended after row 44); live `router()`
38 → **39** (one `.route(`); distinct paths 37 → **38**; non-exempt AUTH rows
43 → **44** (`/engine/status` stays the one exemption; the export is its **own**
request-encoding class, so the partition is **fourteen** terms summing **44**:
`11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 4 + 6 + 1 = 44`, where the final
`+ 1` is **`CLASS_EXPORT_READ`** — see the errata below); `P-IM-44`
86 → **88** cases (cap 95 → **97**), `P-IM-48` 90 → **92** (cap 90 → **92**),
`AUTH_EXECUTED_TOTAL` 279 → **283**, and `Σ caps` held at **400** by the named
offset `P-IM-47` 49 → **45** (`97 + 40 + 31 + 45 + 92 + 40 + 55 = 400`).
**Unmoved:** `ENGINE_ENDPOINTS` **11**, the §11 code table **24**, `StoreError`
variants **24**, the closed `/changes` `kind` set **21**, `BATCH_METHODS` **8**,
`INIT_CONSTRAINTS` **7** and `registrySchemaVersion` **3** *(the record format at
this unit's base; it is **4** after `ONTOLOGY-WIKI-SCOPED` stage 1)* — no CRUD
method, no new code and no record-format change **in this unit**. **Stage 2 moves
the export's *item* kind set 2 → 3** (`+instance`); the closed `/changes` set
stays **21** and no route moves.

**Stage-2 amendment (2026-12-24 — `ONTOLOGY-WIKI-SCOPED` C-5, OW-14/OW-15;
`wiki-export-review.md` REVISION 6).** The block and item clauses above are
**in force as amended**, not as originally landed. **The block is this wiki's
registry** — `version`, `registry_schema_version`, `wiki_id`, `wiki_term`,
`definitions:"own"|"inherited"`, the wiki's non-mutating `valid`/`errors`
snapshot, the four declaration arrays and the carried (bounded, 256) `versions`
log. **The `instance` item kind travels**, ordered `(entity, type, documentId,
nodeId|edgeKey)` after documents and facts, and `counts` gains `instances`.
**The pin is the pair `(watermark, ontology_version)`**; either moving means
discard-and-restart. The engine does **not** restart a cursor on the version
alone (an annotation writes no committed head), so that check is the consumer's.
**Export item kinds move 2 → 3; `route_bijection()` stays 47 and the export stays
row 45 — no route moves.** The `versions` log remains the *declaration* history,
while the wiki's `version` (the page's `ontology_version`) is a content token
bumped by an accepted declaration **and by an applied annotation write**. Stage
3 (the import restore) is **not** in force here.

**Errata (E1b, 2026-12-23) — the class choice.** This appendix first landed the
export **joined** into `CLASS_SHOULD_READ` (`4 ⇒ 5`); the review's M-4 corrected
it and the in-force reading is **`CLASS_EXPORT_READ = 1`** with
`CLASS_SHOULD_READ` back at **4**. The reason is not arithmetic: the export is not
a `should`-have record read (that class is the rules/waivers/settings/incomplete
list family), it carries a **resume cursor** and a **non-error `200 retry:true`
outcome**, so it is its own encoding class. The partition is therefore **14 terms
summing 44**, not 13; `wiki-export-review.md` §5.2/§5.3 carry the same dated
errata, and `docs/defects.md` records the **class-naming debt** (`CLASS_SHOULD_READ`
is a name that now means "the record-list reads", not "every read"), which is
**not** renamed here because renaming it would touch five units' pinned messages
for no contract change. **No census figure moves** with the errata: rows, paths,
registrations, AUTH rows and every cap are identical either way.

**Recorded residuals (not contract, recorded so they are not rediscovered).**
(a) **The page is unbounded in bytes**: `P-1` stays OPEN (no per-document or
per-response cap anywhere in the bin), so a wiki of very large documents returns
a very large page; the write-side per-document serialized-body cap that would
restore a byte claim is its own follow-up. (b) **Watermark churn** is inherited
(`ER-01-WATERMARK-CHURN`): any change-rowing write on any wiki moves the token,
so a live export restarts, and the consumer's restart is cheap because the
artifact is deterministic (`INV-EX-3`). (c) **The mechanism's premise is about
the served surface, not the store**: the in-process plain mutators write no
change row, so "a commit that changes a claimed byte writes a change row"
assumes the served surface is the only writer (the single-writer posture).
(d) **The block is a claim at `o1`, and the page is sandwiched on it** (OW-S2b/AR2-01): the export reads `o1` before the instance content and `o2` at the tail, and retries when they differ; it is no longer "metadata outside the claim" (that was the superseded stage-1 reading — INV-EX-9 as restated by `wiki-export-review.md` REVISION 6). (e) **Each page
materialises the wiki's ordered id lists** — O(#documents + #facts) small rows
(two id columns), read once per attempt (**up to `EXPORT_SNAPSHOT_ATTEMPTS = 3`
times on a retry**), while **item bodies stay O(limit)**: the id lists are what
fix the ordinal space, so they are not paged. A very large wiki therefore pays a
small, wiki-proportional read per page rather than a page-proportional one; the
follow-up that would remove it is a persisted ordinal index, which is a **derived
artifact** (§4.2.7.2) and not this unit's. (f) **The export does not reproduce
U-7** (`docs/defects.md`): U-7's tear is `get_document`'s transaction-less
three-statement read on the *plain* accessor, and the export's sandwich excludes
it by construction — the id-list read and the per-item body read are covered by
the token, so "fixing" U-7 by wrapping the export in a transaction would be a
regression (a held lock and a write-shaped path on a read). (g) **The
store-level `ontology.version` is the max of the per-wiki versions** (OW-13), so
an annotation bump on a wiki that does not hold the max need not move the
store-level read; the **page's** `ontology_version` is the per-wiki value and
always moves (AR2-12, a stated property, not a defect). (h) **The store-level
record errors are merged into every wiki's block**, exactly as
`GET /wikis/:id/ontology` merges them (`ontology_error_messages_for`); a
store-format finding is store-wide and is not attributed to one wiki (AR2-15,
consistent with the landed read). **(i) The instance family's cost is recorded,
not hidden:** the export materialises the wiki's whole annotation family per
page and a dirty validity snapshot runs the whole-store §6.4 sweep
(`docs/defects.md::EXPORT-INSTANCE-FAMILY-O-ANNOTATIONS`,
`EXPORT-VALIDITY-WHOLE-STORE-SWEEP`); the instance items are re-sorted in Rust by
the pinned tuple (AR2-16 fixed), so the engine's `ORDER BY` is not trusted.

**Unit boundary, stated so nothing is pre-wired.** There is no import, restore,
merge or write path in this unit; no SSE transport (the parked successor); no
separate facts route; no rules/waivers; no container/zip/manifest and no checksum
field; and no `revision` selector ("the wiki as of N" is REFUSED — the watermark
is a coherence token for the page, never an as-of request). **Stage 2
(2026-12-24) adds the per-wiki ontology block and the `instance` item kind (no
route, no code, no census-row move); **stage 3 (2026-12-24) landed the import's restore
of both — §14.15 clause 9**.**

### 14.15 Appendix — the per-wiki **graph import (restore)** (`WIKI-IMPORT`, `POST /wikis/:id/import`, row 46) (2026-12-23)

**Authority.** `docs/specs/wiki-import-review.md` as **REVISION 5** (**REVISION 4**
plus the `ONTOLOGY-WIKI-SCOPED` **stage-3 amendment**, 2026-12-24 — clause 9's restore,
the `dropped` counts, the orphan arm, the projection) — §3 (clauses
**WI-1…WI-15**), §4 (the wire surface and the plumbing), §5 (the census at the
export unit's base and the site list), §6 (invariants **INV-WI-1…INV-WI-9**) and
§8.1/§8.4 (the nine decisions **D-WI-1…D-WI-9** as ruled, plus
**`D-WI-RECONSTRUCT`** and **`ONTOLOGY-WIKI-SCOPED`** — the latter decided in
principle with its own gate-1 proposal owed and **no code** following from it) —
with the decision rows in `docs/decisions.md`. §14.14 is the producer half (the
export whose body this route accepts) and §14.8/§14.9 the fact write surface the
restored rows obey. **Additive only:** one route row (**46**), **no §11 code**,
**no `StoreError` variant**, **no `/changes` `kind`**, **no `ENGINE_ENDPOINTS`
row**, **no batch method**, **no new golden vector** (a bespoke `payload`, no
method token, no codec) and no clause of §14.1–§14.14 moves.

**The wire shape, stated once.** The request's `payload` **is the export's body**
(`GET /wikis/:id/export`), plus exactly three members. Nothing is re-nested and
nothing is renamed: send the export body, add three members, delete nothing.

```
POST /wikis/:id/import                                        (row 46, POST-only)

{ "schemaVersion": 1, "idFormat": "opaque-string-v1",
  "payload": {
    // ─── the export's body, UNCHANGED ──────────────────────────────────────
    "format": "provident-graph/1", "format_version": 1,
    "wiki_id": "wiki-1",
    "wiki": { "wiki_id": "wiki-1", "name": "Field notes" },
    "watermark": "1234",                                   // provenance only
    "counts": { "documents": 12, "facts": 40 },            // REQUIRED, verified
    "ontology": { …this wiki's block (OW-14)… },            // optional; echoed AND restored
    "items": [ { "kind": "document", "document": { … } },
               { "kind": "fact",     "fact":     { … } } ],
    "limit": 50, "cursor": null, "complete": true, "retry": false,  // accepted, IGNORED
    // ─── the three members the export does not carry ──────────────────────
    "caller": "alice",
    "authorship": { "source": "Human", "authority": "HumanSenior" },
    "dryRun": false } }        // absent, false, true — or null (the absent flag)

→ 200 { "schemaVersion": 1, "idFormat": "opaque-string-v1",
        "payload": {
          "imported": { "wiki": {wiki_id, name}, "documents": 12, "facts": 40 },
          "by":       { "caller": "alice", "authorship": {…echoed…} },
          "skipped":  { "items": 0, "kinds": [] },
          "derived":  { "edge_states": 34, "revision": 0 },
          "dropped":  { "attestation_bindings": 0,
                        "annotations": 0, "instances": 0 },   // counts (stage 3, REVISION 5)
          "source":   { "watermark": "1234", "revision_max": 7,
                        "ontology": {…echoed, or null…} },
          "state_report": [ { "document_id": "doc-3", "state": "Published",
                              "unresolved": 2 },
                            { "fact_key": "license", "attestation": "not-bound" } ],
          "rows": 53, "cursor": "1287", "valid": true, "applied": true } }   // `valid` is the
                                                                 // POST-state verdict (M-1)
→ 200 (post-commit step failed) { …, "valid": true, "applied": true, "failed": "lexical" }
→ 200 (the registry reload failed) { …, "valid": false, "applied": true, "failed": "ontology" }
→ 200 (dryRun) { …, "cursor": null, "valid": true, "applied": false }   // nothing written
→ 4xx { "schemaVersion": 1, "idFormat": "opaque-string-v1",
        "payload": { "error": { "code", "message" } } }        // validation_error|conflict|
                                                               // engine_error|persistence_unavailable
→ 400 top-level { "code": "invalid_envelope", "message": … }   // the frame's own decode code
→ 401 top-level { "code": "unauthenticated", "message": … }    // transport, not a §11 row
→ 413 top-level { "code": "payload_too_large", "message": … }  // the ROUTE's own transport
                                                               // refusal: body > IMPORT_BODY_MAX_BYTES
                                                               // (67_108_864 = 64 MiB, D-WI-9 = A)
```

| # | clause | what the shell may rely on | cites |
| --- | --- | --- | --- |
| **1** | **THE ROUTE, ITS POSITION AND ITS FRAME** | `POST /wikis/:id/import` is **one** row, appended after row 45 as **row 46**, over one new distinct path, with one `.route(` registration. It is **POST-only** (a `GET` on the path is **405**) and is **not** an eighth two-verb path, so the identity is `46 rows = 39 paths + 7`. The frame is the batch's, not a method family's: the two F2 header fields plus a **bespoke `payload`** — **no `method` token, no `args`, no decoder family, no `ENGINE_ENDPOINTS` row, no golden vector**. `:id` is the wiki and is **authoritative**: `payload.wiki_id` and `payload.wiki.wiki_id` must **both** equal it, and a disagreement is **`400 validation_error`** naming the three values. **The response is the same envelope**: a write answers in the write families' frame, its §11 refusals nest at **`payload.error`**, while the frame's own decode failure and the route's transport codes stay **top-level**. `dryRun` is optional and `null` is the **absent** flag (a client that serialises an unset optional emits `null`); any other non-boolean is the frame's refusal. The route carries its **own** byte bound — `IMPORT_BODY_MAX_BYTES = 67_108_864` (64 MiB) on this path **only** — and an over-limit body is the route's own classified **`413 payload_too_large`**, never the framework's plain-text 413. **The frame-code divergence (I1b/M-6):** a wrong `schemaVersion`/`idFormat` answers this route's one decode code **`invalid_envelope`**, not the other write families' `unsupported_schema_version`/`unknown_id_format`; the divergence is deliberate — WI-13's outcome set is closed at four §11 rows + one decode code + two transport codes — and is recorded here so a consumer is not surprised. | review WI-1, §4.1, §5.1, D-WI-7, D-WI-9 |
| **2** | **WHAT AN IMPORT IS, AND ITS TWO PRECONDITIONS** | It **reconstructs one whole wiki under the artifact's own identity, into a store that does not already hold it or anything it names**. **(i)** the wiki does not exist **and** the artifact's wiki name is legal (`non-empty`, `≤ 100` chars, `createWiki`'s own rule; a violation is `400 validation_error` naming `name`); **(ii)** **no id in the artifact already exists in the store** — not just the wiki: `Doc.doc_id` is **globally unique**, so a store that minted `doc-1…` for another wiki collides with the artifact's `doc-1`, and either collision is **`409 conflict` naming the id**. *No merge, no append, no resume.* The wiki record is created by the import (`{wiki_id, name}` from `payload.wiki`), so a caller never needs a prior `POST /wikis`. A retry after a **failed** import is a clean first attempt; a retry after a **successful** one is that 409, never a duplicate. | review WI-2, WI-4, INV-WI-1, INV-WI-9, M-3, L-4 |
| **3** | **IDENTITY IS PRESERVED; THE COUNTER IS RAISED, NEVER LOWERED** | The restored wiki keeps the artifact's **`wiki_id`**, every **`document_id`** and **`node_id`**, and every **`(wiki_id, fact_key)`** — **no id is re-allocated and no reference is rewritten**: `NextSection`/`doc-head`/`doc-end` endpoints, fact citations and `attests_replaced_*` coordinates still name what they named. The allocator hands out `m.next − 1` after incrementing, so after importing scheme suffixes with maximum `N` the import writes **`m.next = max(m.next, N + 1)`** **inside the same transaction**, and **it may never lower the counter**: a store that had already issued ids keeps its own higher value, so the next allocation can re-issue neither an imported id nor a **burned (deleted)** one. **`N` folds both halves of the scheme** — the artifact's wiki id **and** every document id (I1b/C1): the allocator is one counter, so a **document-less** artifact still raises it and a later `createWiki` cannot re-mint the imported `wiki-N`. A scheme-matching id must be a **canonical decimal** inside **`0 ≤ N ≤ ID_SUFFIX_MAX = 2^63 − 3`** (`i64::MAX − 2`, I1b/M-2: the written value is `N + 1 ≤ i64::MAX − 1`, and the allocator's own next increment must still fit an `i64`); `0` is included (the allocator's first id is `doc-0`). An id outside the bound is **`400 validation_error` naming the id**, not "treated as an opaque id"; a 20-digit body is "not a scheme id" and contributes nothing (the writer never parses or clamps it). | review WI-3, INV-WI-2, D-WI-1, B-2/H-1 |
| **4** | **ONE TRANSACTION, ON THE BATCH'S PLUMBING** | The wiki, every document, every fact, every `:Change` row, the counter raise and **one** retention trim commit together or **none of them does** (the three locks in the batch's fixed order — `change_lock → fact_home_lock → ontology_lock`; the import writes no annotation and takes the ontology lock anyway, because a lock order with a hole is how the next additive item family re-orders it; the change epoch loaded once with **N contiguous `seq`s**; **one** trim after the last row). A refusal leaves **no wiki, no document, no fact, no row, no cursor move, no floor move, no counter move**. There is **no resumable cursor and no staging area**. The costs are named: the write path is held for one transaction, one row per record is written, and the request body's bound is the route's own 64 MiB. | review WI-4, INV-WI-1, D-WI-3, H-4 |
| **5** | **STATE, NOT HISTORY** | A restored document is **born at revision 0 with its graph** (the shape `approveFact` already uses: `update_document_tx(…, base_revision 0, change: None, bump_revision: false)`), takes **one `create_document` row**, **no `update_document` row** and **no revision bump**, and its `state` (`Draft`/`Published`/`Archived`) lands **as the artifact records it**, as an **initial condition**: **no `publish`/`unpublish`/`archive` replay** runs, so neither `InvalidState` nor `UnresolvedReference` can refuse an import, and `revision`/`updated_at` are not moved by a transition that never ran. The artifact's `revision` is **history**: it is echoed once as **`source.revision_max`** and never restored, so a re-export of the restored wiki shows `revision: 0` for every document. A restored fact's **`last_seq` is its own import row's `seq`** — a fresh token in the target's value space, never a value the artifact carried (`FactView` has no such field). | review WI-5, WI-6, INV-WI-3, D-WI-2 |
| **6** | **FACTS: THE PAIR, THE VALUE, THE GROUNDING AND A FRESH TOKEN** | A fact lands under the artifact's own **`(wiki_id, fact_key)`** (the store's natural key and `Fact.uid`), with its **`value`, `citations` (order and dedup preserved), `authorship`, `document_id`/`node_id` (the home) and `updated_at`** verbatim. `citations` must be **non-empty**; a duplicate `(wiki_id, fact_key)` **inside the artifact** is `400` naming the key; a home document or node that is not in the artifact is the same `400` — **except the fact's own virtual `fact-<fact_key>` home** (I1c): `createFact` with no explicit home mints that coordinate, the export carries the fact and not that node, and accepting exactly that shape is what makes every engine-produced fact-bearing artifact importable; no other absent coordinate is admitted. **Every citation must resolve, into the wikis it names:** the citation's named wiki (`wiki_id`, defaulting to the artifact's) is compared with the **resolved document's actual wiki** in **both** branches (I1b/C2 — `:Fact.citations` stores only the pair, so a mismatch would be silently re-labelled by the next export); a disagreement, an intra-wiki citation into another wiki, or a `cross_wiki: true` citation into **this** wiki is `400` naming the citation, the named wiki and the found one **and must resolve on the target** — i.e. the other wiki has already been restored — so a dangling external citation is a `400` naming the citation and the missing wiki, never a silently mislabelled `wiki_id: null, cross_wiki: false`. Nothing is ever remapped, inlined or dropped. | review WI-7, WI-8, INV-WI-4, D-WI-8, M-5 |
| **7** | **THE APPROVAL IS RECONSTRUCTED, NOT RE-RUN** (`D-WI-RECONSTRUCT`) | A fiat attestation arrives as an ordinary document carrying its ten `attests_*` binding/audit fields. The import writes them **verbatim iff, within the artifact, exactly one document the fact names (its citation set ∪ its home) carries `attests_wiki == this wiki` and `attests_fact == this fact key`**. Then the fact's read serves the **same `attestation` block** the source did and the `should have` **fiat exclusion keeps working** (the incomplete view subtracts the attestation document, so a fact that measured 2 against `should have 3` still measures 2). Otherwise — no such document, a binding naming another wiki or fact, or more than one candidate — **no binding is written**: the document lands ordinary, the fact reads without a block, the per-fact **`state_report`** names it (`attestation: "not-bound"`), `dropped.attestation_bindings` counts **every artifact document that carries a binding field and is not restored** (so a binding named by no fact is counted and reported too — I1b/M-1), and that fact's completeness may read **stronger** than its source's and cannot be repaired (the coordinate resolves, so `approveFact` refuses it). **The check proves the record agrees with the grounding, never that an approval operation ran: the event chain is not reproduced** (no row, no caller, no order). The import is a **second writer of the binding**, narrow by construction: only on a document it is creating, only from the artifact's bytes, only under that predicate. | review WI-10, INV-WI-6, D-WI-4, `D-WI-RECONSTRUCT`, H-5 |
| **8** | **DERIVED FIELDS ARE RE-DERIVED** | **(i) Edge `state`:** phase 1 writes every `:Doc`, `:N` and `:Edge` with `state = NULL`; phase 2 derives **every** reference edge's state **once, after the last node and edge of the wiki is in the transaction**, through the store's own rule — so a **forward reference** is judged against the **completed** wiki and lands `Resolved`, and a forged `Resolved` over an absent target lands the store's own `Broken`. The artifact's `state` is dropped, never imported. **(ii) Embeddings:** not exported and not imported — a restored node has **no vector**, so the vector leg is empty for the restored wiki until a re-embed pass. **(iii) The lexical sidecar:** rebuilt for the restored documents **after** the commit, in effect order; a failure there answers `200` with **`applied: true`** and **`failed: "lexical"`** (the graph already landed) and never undoes the restore — the boot rebuild is the backstop. | review WI-11, INV-WI-5, H-3, M-6, N-WI-9 |
| **9** | **ANNOTATIONS, INSTANCES AND THE REGISTRY TRAVEL — STAGE 3 LANDED (2026-12-24) *(`ONTOLOGY-WIKI-SCOPED`; the stage-1/stage-2 records below are dated)*** | **In force:** the artifact's `ontology` block is **both** provenance (**echoed verbatim** as `source.ontology`) **and** the restore's **input**. In the **same one transaction** (clause 4, unchanged) the route restores, **per wiki**, the block's **declarations** — the ordinary declaration semantics: grammar and the reserved-name check (run at decode, before any write), the **content hash recomputed** against the target's wiki term, and, for each constraint, the ordinary `CREATE CONSTRAINT`, so the **custom constraints are actually created** — then each `instance` item, as the **ordinary instance write** (the type declared in this wiki, the identity resolved on the target, every property declared and type-checked, absent values defaulted or refused, the restored constraints enforced), and finally the wiki's **`ontology.version`, taken from the block and never recomputed from `versions`** (an applied annotation write advances it and appends no log entry — OW-S2b/AR2-11), with the declaration **`versions` log** restored and bounded at **256** — an entry that names nothing restorable (a tombstone for a type the block no longer carries, a property the block does not declare) **keeps the artifact's `content_hash`** as provenance, never another declaration's (M-3). The block's `forked` flags travel; `definitions` (`"own"`/`"inherited"`) is **recomputed, never trusted** — and so are the block's **`valid`/`errors`** (M-1/M-2): a hand-assembled block claiming `valid:false` with an error string over a **self-consistent** instance set is **accepted**, and the restored wiki reads `valid:true`/`errors:[]`, because the finding names a state the artifact's own rows cannot reproduce. The response's **`payload.valid`** is the **post-state verdict** the post-commit sweep wrote, read from the same per-wiki finding set the read serves — `false` only in the one state where no verdict could be computed (the registry reload failed: `applied:true`, `failed:"ontology"`, `valid:false`), never a constant `true` the read would contradict. **A `dryRun` preview is the one exception and it is stated (M-1's reach limit):** a preview returns before the post-commit section, so its `valid` is the graph post-state's answer — and the two cannot disagree on a reachable artifact, because a block-carrying restore is valid by construction (its rows are the block's, written by the ordinary instance write) and a preview never reloads. **The refusals are the declaration surface's, each `400 validation_error` with nothing written:** an **in-artifact duplicate** declaration (a malformed artifact, never the store's `409`; the `409` "different declaration already in the target wiki" arm is **reachable only through a test seed** and is not faked); a **reserved name**; a **wiki-term collision** — the term is **recomputed on the target** from the restored id and a live wiki on that term refuses the import **before any write, naming both ids (and the shared term)**; an `instance` item whose **`type` the block does not declare**; an `instance` item whose **`wikiId` disagrees** with the imported wiki (a foreign annotation, OW-6); and an `instance` item whose **identity does not resolve** — the **orphan** arm is **REFUSE** (the re-point arm has no contract target; travel-and-flag would need a new field and is not implementable today). **The `OW-S3b` pass (2026-12-24) added two refusals and one validation, same code and same nothing-written rule: (i)** a **repeated `(entity, type, identity)` among the `instance` items** — H-1, naming **all three** members, because the restore `MERGE`s by identity and a repeat would write **one** row where the artifact carried two (the second row's values replacing the first's) while `dropped.instances` answered `0`; `counts.instances` is therefore verified against the **distinct** identities, not the item count; **(ii)** the block's **`wiki_id`/`wiki_term` must equal the path wiki and the term recomputed from it** — H-2, naming **both** values, because the block is **this wiki's registry** (OW-14) and may not be re-based onto the target (the projection includes both members, so a re-base would break it); **(iii)** the declaration log's **`op`** is §6.1's closed `add`/`tombstone` pair and every entry's **`version` is at or below the block's `version`** — M-3, naming the entry, because the log is the wiki's history and cannot post-date its content token. **A present `null` property value is normalised to absent** in an `instance` item (L-8): the export emits a key for every declared property, `null` for an absent column, so the artifact cannot express a present null — the instance **write route** still refuses one, and the divergence is stated rather than discovered. **`dropped` is three counts, not strings:** `attestation_bindings` (clause 7) and `annotations`/`instances` — each the **count of rows the import could not restore**, `0` on a clean restore, with `annotations` tracking `instances` (an annotation has no item family of its own). **A non-zero count is unreachable in this build (OW-S3b/L-4):** every unrestorable row is a refusal, so the member is the **shape** a travel-and-flag arm would fill — not a path that can silently skip a row, and not evidence that skipping is possible. The stage-2 literals `"skipped-not-restored"` (and `"not-exported"` before them) are **retired**; a consumer that receives one is reading a stage-2 report and keeps **OW-S2c/NEW-B**'s rule ("not restored, reason unknown"). **The projection (§10.1 as reopened):** after a restore the canonical declaration set (keys/names/labels/properties/value types/kinds, as a **set**), the block's **`version`**, **`definitions`**, **`valid`/`errors`**, the four custom counts, the declaration log (the content hash excluded — recomputed, and spelled differently) and the **instance rows in the pinned order** all reproduce. The **pin is the read's and the re-export's** (the export sorts the family in Rust); the **restore's write is order-independent** — each row is a `MERGE` by identity — so a hand-assembled artifact whose `instance` items are out of order restores the same rows (OW-S3b/L-3). **Allowed to differ:** `watermark`, `revision` (0), `last_seq`, edge `state`, and the **enforced schema where a constraint was `inert`** (not producible from the wire; named, never faked). `imported` stays `{wiki, documents, facts}` — **no `instances` member**. Nothing else moves: same wiki/document/fact rows, feed order, counter maximum, one trim, no settings record, **no new `:Change` kind, no new §11 code, no new `StoreError` variant**. **The superseded record (stage 1's clause, kept as the dated record):** *the import writes nothing to the ontology; the artifact's block is provenance, echoed as `source.ontology`, never applied; a restored wiki has no instance rows and `dropped.annotations`/`dropped.instances` are `"not-exported"`; the closed validation set is the seven native constraints plus the graph and fact rules.* **The stage-2 record:** *the artifact carries them and the import skips the unknown kind, names it in `skipped.kinds` and reports `"skipped-not-restored"`.* | review WI-9, INV-WI-7, §10.1, **`ontology-wiki-scoped-review.md` OW-14/OW-15 + §5.7 + errata E6/E7**, `wiki-export-review.md` **REVISION 6**; §14.16 (the per-wiki registry the block is projected from); `store.rs::import_wiki`; `tests/ontology_import.rs`; **`OW-S3b` H-1/H-2/M-1/M-2/M-3/L-3/L-4/L-8** (2026-12-24) |
| **10** | **THE ARTIFACT IS VALIDATED, NOT TRUSTED** | Before anything is written: **`format`/`format_version`** must be the pinned pair (anything else is `400` naming the pair; no `unsupported_format_version` code exists); the **path/wiki triple** must agree; the wiki name is legal; **`counts` is required and verified** (`counts.documents`/`counts.facts` must equal the item counts — **the truncated-artifact refusal** — and `counts.instances`, when present, must equal the **distinct `(entity, type, identity)`** count of the `instance` items, OW-S3b/H-1); **duplicate `document_id`s, `(wiki, fact_key)`s or `(entity, type, identity)`s inside the artifact are `400`** — the third family's refusal names **all three** members (H-1); every scheme-matching id's suffix is canonical and in bound; **each document's graph satisfies** *exactly one `doc-head` and one `doc-end`* **unless it is empty** (the legal create state); a **duplicate `node_id` inside one document** is `400` naming the document and the node id, never the `N.key` constraint's `502` (I1b/L-6); and a `relation` edge whose same-document endpoint the graph does not carry is **pruned**, never written (I1b/M-4, the `update_document_tx` rule). **The item stream is open by `kind`:** an item whose `kind` the import does not recognise is **skipped and named in `skipped.kinds`**, never a refusal — `setting` is the next family the seam names and is **not** a landed kind, so a stage-4 artifact carrying one is skipped and named and a restored wiki still cannot state its consumer `schemaId` (L-2, `OW-17`). **The `ontology` block's member set is open-and-ignored, its identity members are not:** a member outside OW-14's closed 13 is **accepted and ignored** (a later producer's addition is not a refusal), a **known** member carrying the wrong JSON type is the artifact's `400`, and the block's **`wiki_id`/`wiki_term` must equal the path wiki and the term recomputed from it** — `400` naming both on a mismatch (H-2), because a block from another wiki is not provenance to re-base and the projection includes both members. **The block's `valid`/`errors` are recomputed, not trusted** (clause 9's rule): a block claiming `valid:false` over self-consistent rows restores a wiki that reads `valid:true`/`errors:[]`. **The declaration log is validated at decode, not carried:** `op` ∈ the closed `add`/`tombstone` pair and each entry's `version <=` the block's `version`, `400` naming the entry (M-3). **The caller's item order is not relied on:** documents are written before facts whatever order the array is in, and edge states are derived at the end, so a hand-assembled artifact that lists a fact ahead of its home document restores the same wiki; the `instance` items are `MERGE`s by identity, so their order does not move a row either — the pinned order is the **read's and the re-export's**, never the write's (L-3). **Paging members are accepted and ignored** (`limit`, `cursor`, `complete`, `retry`), so a **single-page export body is postable byte-for-byte** as `payload`. | review WI-12, G5, WX-5/WX-11(e), H-2/M-9; **`OW-S3b` H-1/H-2/M-3/L-2/L-3/L-7/L-8** (2026-12-24) |
| **11** | **THE OUTCOME SET AND `dryRun`** | **Four §11 rows, nested at `payload.error`: `400 validation_error`, `409 conflict`, `502 engine_error` (an item body that cannot be decoded), `503 persistence_unavailable` (the fenced handle).** **One decode code:** `400 invalid_envelope`, top-level, for the F2 frame (and for a missing/malformed `caller`/`authorship`, the write families' posture). **Two transport codes:** `401 unauthenticated` and the route's own **`413 payload_too_large`** — both top-level, **neither a §11 row**. **Deliberately absent:** `invalid_state` and `unresolved_reference` (no transition runs) and `engine_unavailable` (the route never gates on READY). **The §11 table stays 24 rows and `StoreError` 24 variants.** `dryRun: true` runs the whole executor and the post-state pass and then **rolls back**: the body is the same modulo **`cursor: null`**, nothing persists, and a preview's ids are the ids the real import will use (they are the artifact's). **`valid` in a preview is the graph post-state's answer**, because the ontology sweep is a post-commit effect that does not run for a rolled-back transaction (OW-S3b/M-1's reach limit; a block-carrying restore is valid by construction, so the two agree on any reachable artifact). `applied` is `true` when the graph landed (including when a post-commit derived step failed, which names the step in `failed`), `false` on a refusal. **One `failed` member:** the registry reload and the lexical rebuild share it and the lexical step runs second, so if both fail `failed:"lexical"` sits beside `valid:false` — a consumer reads `valid:false` beside **any** `failed` as "the ontology verdict was not computed" (OW-S3b/M-1). | review WI-13, §11, §14.5, L-2, D-WI-9; **`OW-S3b`/M-1** |
| **12** | **THE ROWS, THE FEED, AND WHAT A CURSOR IS** | The import writes **one row per record, reusing the landed kinds — no new `kind`, the closed set stays 21**: **one `create_wiki`**, **one `create_document` per document**, **one `create_fact` per fact**, in the import's own write order (documents, then facts), each with its own **contiguously reserved `seq`** and the same row shape the equivalent single write produces. **`rows = 1 + documents + facts`** and the response's **`cursor` is the last row's `seq`**. **What the feed does:** `GET /changes` **replays the retained window from the retention floor** and then tails; a presented `since` **below** the floor is `400 resync_required`, and **any other value is replaced by the floor** — there is **no delta selector**. A consumer detects the import by **comparing its filed cursor with the head** and then **de-duplicating** the replay; the response's `cursor` is what it files. | review WI-14, M-2, H-6 |
| **13** | **AUTHORIZATION, ATTRIBUTION, AND WHAT THE ENGINE DOES NOT DECIDE** | The route requires the boot's **Bearer token** like every non-exempt row; a token-less request is the closed **`401`**, not a policy decision. `payload.caller` and `payload.authorship` (`{source, authority}`) are **required**, and a missing or malformed one is **`400 invalid_envelope`** — an import is not the one write that can be issued anonymously. The engine records **what the artifact said** and nothing about **who imported it**: a document's `author` and a fact's `authorship` are the artifact's values (written verbatim), the `:Change` rows carry no caller field, and the import's own `caller`/`authorship` are shape-checked and **echoed in `payload.by` but written to no row**. *"Who imported this wiki, and when"* is therefore a **shell-side audit obligation**; nothing may read the restored `author`/`authorship` as the importer's. | review WI-15, INV-WI-8, §14.5, §14.8 clause 1 |

**Forward note — `WI-9` and §10.1's projection: CLOSED by stage 3 (2026-12-24).**
`docs/specs/ontology-wiki-scoped-review.md` §5.7 reopened `WI-9`'s "writes nothing to the
registry" and import §10.1's projection **on the store-global assumption in terms**. All
three stages have landed: stage 1 split the registry, the fork and the two reads
(**§14.16**); stage 2 put **this wiki's** registry in the export's `ontology` block
together with the **`instance`** item kind and the `(watermark, ontology_version)` pair
(**§14.14**; `wiki-export-review.md` **REVISION 6**); and stage 3 (**this route**) restores
the declarations and the `instance` items as a **projection** — canonical
declarations/names/labels/instance rows reproduce, the enforced schema may differ where a
constraint was **inert**, and the `versions` history is copied rather than re-derived.
Clause 9 above is the in-force record; `wiki-import-review.md` **REVISION 5** is the dated
supersession (`WI-9`, `INV-WI-7`, `INV-WI-4`'s last clause, `N-WI-5`, §10.1). The stage-3
cells are `tests/ontology_import.rs` (**19** — the stage-3 fourteen plus the five the
**`OW-S3b`** fix pass added, 2026-12-24).

**Count and census (as moved by this unit, at the export unit's base):**
`route_bijection()` 45 → **46** (one row appended after row 45); live `router()`
39 → **40** (one `.route(`); distinct paths 38 → **39**; non-exempt AUTH rows
44 → **45** (`/engine/status` stays the one exemption); `P-IM-44` 97 → **99**
(cap 97 → **99**), `P-IM-48` 92 → **94** (cap 92 → **94**),
`AUTH_EXECUTED_TOTAL` 283 → **287**, and `Σ caps` held at **400** by the named
offset `P-IM-47` 45 → **41** (`99 + 40 + 31 + 41 + 94 + 40 + 55 = 400`). The
request-encoding partition gains its own term — a bespoke-payload **write** is not
a CRUD envelope, a batch or a record write — so it is **fifteen** terms summing
**45**: `11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 4 + 6 + 1 + 1 = 45`, where
the final `+ 1` is **`CLASS_IMPORT_WRITE`**. `TWO_VERB_PATHS` stays `[&str; 7]`.
**Unmoved:** `ENGINE_ENDPOINTS` **11**, the §11 code table **24**, `StoreError`
variants **24**, the closed `/changes` `kind` set **21**, `BATCH_METHODS` **8**,
`INIT_CONSTRAINTS` **7** and `registrySchemaVersion` **3** — no CRUD method, no
new code, no new kind and no record-format change.

**The reconstruction predicate, stated once (WI-10).** Let `D` be the set of the
fact's *named* documents — those its citation set or its home names, which the
artifact carries — whose fields satisfy `attests_wiki == artifact.wiki_id` **and**
`attests_fact == fact.fact_key`. `|D| == 1` ⇒ write that document's ten
`attests_*` fields **verbatim**; `|D| == 0` or `|D| > 1` ⇒ write **none** of them
on any document, and (when at least one named document carried *a* binding) report
the fact `attestation: "not-bound"` and count it in
`dropped.attestation_bindings`. A document carrying a binding that no fact names
is written ordinary and binds nothing. The predicate consults **only the
artifact** — no live store state, no `approveFact` row, no clock — which is why an
identical artifact restores identically into a store that has never seen an
approval.

**Recorded residuals (not contract, recorded so they are not rediscovered).**
(a) **The request body's bound is 64 MiB and is a promise to revisit**: a wiki
whose artifact exceeds it cannot be imported through this route until the bound
moves (a dated amendment, or the parked chunked/staged mode), and a 64 MiB body is
a 64 MiB allocation per request — the same class `P-1` already accepts, at a
larger size. (b) **A warm store cannot take an artifact whose ids it already
holds** — that is the stated precondition, not a surprise; a mirror pull into a
warm store needs the parked remap mode (a rewrite table, a second identity). (c)
**Revisions do not travel**: `revision` is the optimistic-concurrency token, not
an edit metric, so a restored document reading `0` is correct and not a loss. (d)
**The vector leg is empty** after a restore, so a hybrid query loses its dense
half for that wiki until a re-embed pass; the lexical and graph legs work
immediately. (e) **The wiki's settings, rules and waivers are not in the
artifact**, so a restored wiki has none until the shell re-applies them. (f) **A
restored approval is a record without an event**, and in the no-binding case a
restored fact can read *more complete* than its source and `approveFact` cannot
repair it — keep the source artifact as the audit record and never read a
restored wiki's completeness as the source's. (g) **A long import blocks the
store's write path** for the length of one transaction and writes one row per
record; the bench is owed before any "the import is slow" claim is answered.

**Unit boundary, stated so nothing is pre-wired.** There is no merge, append,
sync or two-way reconciliation; no id remapping; no paged/staged/resumable upload;
no whole-store checkpoint loader; no ontology **migration or tombstone** restore and no
store-level registry write *(**stage 3, 2026-12-24**: the **artifact's wiki's**
declarations, custom constraints and `instance` rows **are** restored — clause 9 — which
is the whole of the ontology surface this route writes; the store's migration log, the
`forked`-clearing provenance write and another wiki's registry stay out)*; no
rules/waivers/settings restore; no embedding provider call; no repair of a malformed
artifact (the remedy is a better artifact); and no stored importer identity. **Restore is
not a replacement for the durable checkpoint**, which remains the only restore that
brings back history.

---

### 14.16 Appendix — the **per-wiki ontology registry, the fork and the two reads** (`ONTOLOGY-WIKI-SCOPED`, `GET /wikis/:id/ontology`, row 47) (2026-12-24)

**Authority.** `docs/specs/ontology-wiki-scoped-review.md` as **REVISION 3**
(approved at gate 1, the six `C` items ruled 2026-12-23) — §3 (clauses
**OW-1…OW-17**), §4 (the two records), §5 (the fork, its state table and the
reopened set), §6 (the wire surface), §7 (the census) and §8 (invariants
**INV-OW-1…INV-OW-9**). This appendix is **stage 1** of the ruling's C-5 order:
the registry split, the store-level record, the fork, the routes and the
identity-column move. **Stage 2** (the export's ontology block, the `instance` item kind and the
two-token pin) has **landed (2026-12-24)** and is recorded in **§14.14**'s
stage-2 amendment and `wiki-export-review.md` **REVISION 6**; **stage 3** (the
import's restore of this per-wiki registry's declarations and its `instance` rows)
**also landed (2026-12-24)** — §14.15's clause 9 is the in-force consumer record, and
the restore writes **only** the artifact's own wiki's record. §14.14 and §14.15 carry
the dated stage notes above. **Additive only:**
one route row (**47**), **no §11 code**, **no `StoreError` variant**, **no
`/changes` `kind`**, **no `ENGINE_ENDPOINTS` row**, **no batch method** and no
clause of §14.1–§14.15 moves. The record format moves **3 ⇒ 4** (the one pinned
*value* that moves) and the annotation identity-column table **10 ⇒ 11**.

**The wire shape, stated once.**

```
GET /wikis/:id/ontology                                         (row 47, GET-only)

→ 200 application/json   { wikiId, wikiTerm, version, registrySchemaVersion: 4,
                           valid, errors, builtins{nodeKinds,edgeKinds,constraints},
                           nodeTypes, relationshipTypes, properties, constraints,
                           counts, versions }
→ 404 top-level { code: "wiki_not_found", message }
→ 401 top-level { code: "unauthenticated", message }               (transport)

GET /ontology                       — path, method, handler and key set UNCHANGED;
                                     the same body plus `distinct` and `wikis[]`.

GET /ontology/instances?wikiId=<id>&type=Person&page=1&pageSize=50[&documentId=…&nodeId=…]
→ 400 top-level { code: "validation_error", message }             (absent/empty wikiId,
                                                                   naming `wikiId`)

POST /ontology/{types|properties|constraints}                     — paths/methods UNCHANGED
  args … "wikiId": "<id>" …                                       (REQUIRED; absent, non-string
                                                                   or empty ⇒ 400 validation_error
                                                                   naming `wikiId` at payload.error;
                                                                   unknown wiki ⇒ 404 wiki_not_found)
```

| # | clause | what the shell may rely on | cites |
| --- | --- | --- | --- |
| **1** | **THE PER-WIKI REGISTRY** | there is **exactly one** registry per wiki, the `:Meta` pair `(name:'ontology_registry_wiki', wiki_id)`; it carries `version`, `types`, `properties`, `constraints` and `versions` and **no** format and **no** migration log. It is created lazily by the first declaration into that wiki and by the fork for every wiki that exists at fork time. A wiki with no record reads an **empty registry at the store's format** — absence is not an error and not a `404`. An unknown `wikiId` is the landed **`404 wiki_not_found`**; a reserved name is refused in **every** wiki (the reservation is store-global). | OW-1, INV-OW-1, INV-OW-4 |
| **2** | **THE STORE-LEVEL RECORD AND THE STATE TABLE** | the unchanged literal `:Meta{name:'ontology_registry'}` keeps **only** `layout:'per-wiki'`, `registry_schema_version:4` and `migrations` (one ordered log); it holds no declaration fields and no `version`. `init_schema` writes that record on a fresh store, so a store this build creates is **fresh — valid and not a fork candidate**. The open classifies the record **before anything else** against the nine-row §5.4 table, **verbatim**: **fresh** (4, `layout`, absent declarations, no per-wiki records) is **valid**; **pre-fork** (1/2/3, no `layout`, no per-wiki records) **forks**; **forked** (4, `layout`, absent declarations, per-wiki records present) is **valid**; **declarations present on the store-level record are corruption and the open refuses** — in a format-4/per-wiki-layout store **whatever the per-wiki count** (row 8), and in a pre-format-4 store **beside any per-wiki record** (row 5, verbatim); a **format-4 store with no `layout`**, an **unknown layout**, and a **format that lags the layout** also **refuse**. Two live wikis normalising to one term refuse the open. **There is no legacy/global compatibility scope**: the landed termless lib shims (hidden, test-only) resolve the store's one wiki and write its per-wiki record; they cannot write the store-level record, and the wire always names the wiki. | OW-2, §4.1, §5.4, INV-OW-5 |
| **3** | **THE FORK (FORMAT 1/2/3 ⇒ 4)** | on a durable open, at the landed label-scope migration's call site and **before** the boot validator, **one relate transaction** forks the store: **copy every declaration to every existing wiki** (the `:Wiki` rows union the `:Doc` wikis), flag each copy `forked:true`/`forkedAt`, **rewrite every `contentHash`** (declarations **and** `versions` log entries) to the wiki-bearing preimage, **re-label every annotation** by its document's wiki (`Ont_<entity>_<w>_<type>`, `wiki_id` set) and **drop/recreate every compiled constraint** (`ont_<entity>_<w>_<type>_<prop>_<kind>`). It writes **exactly one** `wikiScope` migration record (never a `labelScope`), sets `registry_schema_version:4` and `layout:'per-wiki'`, and records **`tookMs`** (a compile-time ceiling, `FORK_WALL_CLOCK_CEILING`, not a configuration key). It is **a field rewrite, never a re-declaration**: no `add` entry, no version bump, no log growth. It is **idempotent** (a forked store is a no-op) and **fail-closed** (a contradiction refuses the open). A **zero-count, zero-wiki** legacy record (declaration fields present as `'[]'`) forks and **retires the store-level declaration fields in the same statement** as the format move; otherwise the post-commit reload would read `layout + declarations` and refuse on the next open (N-1). A zero-wiki record **with** declarations refuses with the named C-3 reason. | OW-16, §5.1, §5.2, §5.6, INV-OW-2, C-3, N-1 |
| **4** | **IDENTITY CARRIES THE WIKI** | a type is keyed by `(wiki, entity, name)`, a property by `(wiki, entity, type, name)` and a constraint by `(wiki, entity, type, property, kind)`; every content-hash preimage gains the wiki term first. The compiled name is `ont_<entity>_<w>_<type>_<property>_<kind>` and the label `Ont_<entity>_<w>_<type>`, where `<w>` is the **normalised** term (`wiki-1 ⇒ wiki_1`; a collision is `400` naming both wikis; an empty term is refused). The annotation row carries `wiki_id`, and **`ANNOTATION_IDENTITY_COLUMNS` is `[&str; 11]`** (`wiki_id` is the eleventh) with **both** sweeps — the §6.4 boot validator and the rename's stored-column check — reading that one table. The reserved sets and grammars stay **store-wide**. | OW-3, OW-4, OW-5, OW-6, INV-OW-3, B-2 |
| **5** | **THE TWO READS** | `GET /wikis/:id/ontology` is **row 47**, GET-only, its own handler, plain JSON (`application/json` exactly, no envelope, no cursor), `:id` authoritative; it serves **that wiki's** body with `wikiTerm`. `GET /ontology` keeps its path, method, handler and every landed key; its `counts` now counts **declaration copies** (N × M after copy-all) and a new **`distinct`** object carries the **by-key** count; a new **`wikis[]`** array carries `{wikiId, version, valid, term, counts}` per real wiki, ordered `wikiId` ascending. The format appears once per body and is the same number everywhere. A stray `?wikiId=` on `GET /ontology` is **ignored** and does **not** filter. **`counts` and `wikis[]` cannot disagree**: `counts` sums every stored declaration copy, `wikis[]` lists every wiki with a record, and a record-less wiki contributes zero; there is **no store-level declaration scope** for the two to count differently (C-2). | OW-7, OW-13, §6.1/§6.2, M-4/C-6, M-18 |
| **6** | **THE INSTANCE READ REQUIRES `wikiId`; THE WRITE DERIVES IT** | `POST /ontology/instances` takes **no** `wikiId`: the wiki is the document's (a node) or the source document's (an edge), so a cross-wiki node annotation is not expressible. `GET /ontology/instances` **requires** `wikiId` alongside the landed `type`: absent or empty is a **top-level `400 validation_error` naming `wikiId`** on every store (single-wiki included); an unknown wiki is `404`. It returns only that wiki's rows. The write into a `valid:false` wiki refuses `503`, and a sibling's invalidity no longer refuses this wiki's writes. | OW-6, OW-9, C-2, H-4, INV-OW-7 |
| **7** | **A `should` RULE RESOLVES AGAINST ITS OWN WIKI** | at declare time `appliesTo.type` must be declared **in the rule's own wiki** (or be a built-in token; `Community` stays refused), so a rule naming a type only a sibling declared is `400`; the incomplete view's `typeResolvable` is computed against the rule's own wiki. The evaluation, the score, the order and the waivers are untouched. | OW-10, INV-OW-1 |
| **8** | **THE TWO NO-OP ARMS, AND WHAT A TOKEN MEANS** | the **pure** no-op (same key, same content, nothing to clear) keeps the landed token-less, version-free read envelope, with **`applied:false`** (the dated errata in the review's OW-8). The **provenance write** — a declare that would otherwise be that no-op but finds `forked:true` — **commits**, clears the flag, and returns the **mutating** envelope with a `commitToken`, **`applied:true`** and **`derived:{unchanged:true}`**, with **no** version bump, hash change or log entry. The two arms are distinguished by the **token's presence**. **This is the one block-visible write outside the content token:** no served route produces the pre-fork state it applies to (errata E6), and a consumer must not treat a `definitions` flip as a version change. | OW-8, OW-16/N-1, C-1; **OW-S2c/AR2-07** |

**Count and census (as moved by this unit, at the post-import base):**
`route_bijection()` 46 → **47** (one row appended after row 46); live `router()`
40 → **41** (one `.route(`); distinct paths 39 → **40**; non-exempt AUTH rows
45 → **46** (`/engine/status` stays the one exemption); `P-IM-44` 99 → **101**
(cap 99 → **101**), `P-IM-48` 94 → **96** (cap 94 → **96**),
`AUTH_EXECUTED_TOTAL` 287 → **291**, and `Σ caps` held at **400** by the named
offset `P-IM-47` 41 → **37** (`101 + 40 + 31 + 37 + 96 + 40 + 55 = 400`). The
request-encoding partition gains its own term — the plain-JSON per-wiki read —
so it is **sixteen** terms summing **46**:
`11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 4 + 6 + 1 + 1 + 1 = 46`, where the
final `+ 1` is **`CLASS_WIKI_ONTOLOGY_READ`**. `TWO_VERB_PATHS` stays `[&str; 7]`.
**Moved:** `registrySchemaVersion` 3 → **4**, the readable range `1..=3` →
**1..=4**, the migration `kind` set 3 → **4** (`wikiScope`), and
`ANNOTATION_IDENTITY_COLUMNS` 10 → **11**. **Unmoved:** `ENGINE_ENDPOINTS`
**11**, the §11 code table **24**, `StoreError` variants **24**, the closed
`/changes` `kind` set **21**, `BATCH_METHODS` **8**, `INIT_CONSTRAINTS` **7**
(`C-4` ruled the eighth out), `MAX_VERSION_ENTRIES` **256**, the 4/9 kinds and
the field set.

**Recorded residuals (not contract, recorded so they are not rediscovered).**
(a) **The fork copies N × M declarations**; there is **no declaration cap**
anywhere (only the 256-entry log bound), so the cost is carried by the bench
obligation, not assumed away. (b) **The disclosure is real**: copy-all gives
every wiki a flagged copy of vocabulary another wiki authored, which a stage-2
export can carry off the installation; the `forked` flag and the `definitions`
marker are the instrument, and `C-1` priced it. (c) **A pre-4 binary cannot read a
forked store** (the closed migration-kind enum, parsed with `?`); the operational
rule is "do not run a pre-4 binary against a format-4 store". (d) **Rollback is
operational** — copy the store directory before the first open under a format-4
build — because the relate transaction, not a snapshot, is the in-process
rollback. (e) **The pure no-op's `applied:false`** is the dated errata above, not
a second envelope.

**Recorded residuals (not contract).** (a) **`createWiki`'s normalisation
hazard:** a wiki id is a free-form string, so `wiki-1`, `Wiki-1` and `wiki_1`
can normalise to one term; a declaration into the second refuses **at declare
time**, but a caller that creates such a wiki and never declares into it leaves
the pair undetected until the first declaration. The fork refuses the open if
its live set already contains such a pair. (b) **`wiki_summaries` is
O(wikis × declarations) per store-level read** (each wiki filters the flat
declaration list); it is the simple shape, not the indexed one, and a large
multi-wiki store pays it per read. (c) **`refusedTerms` is written inside the
fork transaction**, so a refusing fork rolls it back and the field is never
observed non-empty; the refusal text is the diagnostic channel. That is a
contract gap (`§5.2` names the field but no reader can see it on a refusal),
recorded rather than invented. (d) **The five hidden single-wiki shims remain
(N-2).** They are not gated behind a `test-support` feature, because the landed
lib suites (332 call sites) still call them; they **never create a wiki** — an
empty store is the landed 400 — and they resolve only the sole `:Wiki` row. A
document whose `wiki_id` has no `:Wiki` row is therefore not served by a shim;
the wire always carries the explicit `wikiId`, and the fork's `:Wiki ∪
:Doc.wiki_id` union is the migration path. Gating the shims and moving every
landed caller is recorded as the remaining step, not half-done here. (e)
**`labels.orphans` counts distinct `(entity, document)` identities**, not raw
rows: the fork reads `RETURN DISTINCT v.entity, v.doc_id, v.src_doc`, so several
rows of one document count once. The field name is kept and the meaning is
stated here. (f) **Named conditions for the close-out, not dropped items:**
**T-OW-28** (the rename's wiki-scoped label move is new code with no cell),
**T-OW-29** (fork atomicity beyond the file-level kill) and **T-OW-52** (the
file-level SIGKILL cell) remain open conditions.

**Unit boundary, stated so nothing is pre-wired.** Stage 1 adds no export ontology
block, no `instance` item kind and no two-token export pin — **those landed as
stage 2 (2026-12-24) and are recorded in §14.14 and `wiki-export-review.md`
REVISION 6**; **stage 3 (2026-12-24) landed the import's restore of this wiki's
declarations and its `instance` rows — §14.15 clause 9 — and it writes no other wiki's
registry and no store-level record**; no `unfork`; no cross-wiki type inheritance, aliasing or shared layer; no engine
interpretation of a consumer `schemaId`; and no change to `provident-graph/1` or
the durable store's on-disk format.

---


## 15. What the TestWriter derives (red-set readiness)

- `wire_conformance.rs`: §5 table exhaustiveness + uniqueness; §6 round-trips
  across all `RagChunk`/`StoreError`/`RagResult` variants; §7 decode-then-validate
  incl. all `DecodeError` routes; §8 SSE round-trip + all `DecodeError`/frame
  fail-states; §9 health determinism; §12 golden vectors byte-for-byte.
- **Byte-for-byte golden assertions.** V-1..V-8 pin the **exact string** each codec
  must emit — the raw `serde_json::to_string`/`encode_event` output on the given
  input value (no re-formatting). They cover the two wire-defined camelCase surfaces
  (`Envelope`, `HealthReport`) and the serde-frozen body (`RagResult`/`RagTrace`/
  `RagResultItem`/`Source`/`QueryMode` — snake_case keys, PascalCase enums,
  externally-tagged trace, id newtypes as strings, `null` for absent `parent`/`stale`/
  `blocked_by`). The red tests assert equality **against these exact bytes**.
- `props_wire.rs`: the 8 invariant rows of the PBT register (FILE 2 asserts
  decoded-value `eq` against the input, **not** byte identity — it is independent of
  the literal JSON in FILE 1 and needs no change alongside the V-5/V-8 rewrites).
- The red set is derived **from this contract alone**; the implementer lands the
  least `src/wire/` code to green.

**U1 additions (per-unit red-set readiness; U1 itself writes no test and no implementation).**

- **U2's red set (from §4.5 + §7.1 + the mode rule):** **(LANDED 2026-09-17 — this red set was realized by
  `tests/props_gnosis_server.rs`'s seven U2 rows (`U2PIM4`…`U2PTP4`, layer 400 cases HELD),
  `tests/gnosis_server_e2e.rs`, `tests/wire_conformance.rs`'s `v15_request_decode_error_body_exact` and the
  blind set `tests/blind_u2_query_post_greens.rs` 24/24; the suite is 582/0. The item list below stands as the
  red-set record.)** the envelope-strict query decode (incl. the
  `schemaVersion`-before-`idFormat` precedence); the payload→`RagQueryOptions` mapping for every
  documented camelCase key; **the `filters` canonical-token mapping incl. its two negative forms**
  (a canonically-shaped `filters` — camelCase keys `nodeKind`/`edgeType`/`target`/`state` with the
  **lowercase/uppercase §4.5.2 tokens** — is never decoded into an all-`None` `QueryAuditFilters`; a
  **store-cased** `filters` (`"nodeKind":"Content"`, `target:["d1","n1"]`) is not the request shape, so
  it is either mapped per the canonical tokens or rejected — F1); the token resolver for all three
  enum-valued fields, located at the wire layer
  and not in `validate_rag_options` (F2); the **wrongly-typed ⇒ absent** corpus (F5); unknown-key
  tolerance (`args`/`method`/`requester`); **absent `mode` ⇒ `Flat` read at `p2` §5.3's two layers** —
  the **decoded** `RagQueryOptions.mode == None` (`Some(Flat)` is not a decoder output) and `Flat` is the
  **engine's query-time** reading (`mode.unwrap_or(QueryMode::Flat)`), with `Some(token)` produced only for
  a well-formed vocabulary string;
  the case-insensitive four-token match; every unrecognized-token case → `ValidationError`;
  POST/SSE parity **including the 400 status** for every token input (F4); the transport decode-code
  table + its disjointness from §11;
  the V-15/V-18 bytes **and V-15.1's binding note — its `message` is the implemented renderer's own
  output (the golden asserts code + status + header + keyset, plus the derived string), not the suggested
  literal**; the CRUD path's new JSON decode-error body (same unit).
- **U4's red set (from §4.6 + §4.7):** the cursor's type/step-1/**retained-window**/opacity discipline *(D-D1 CLOSURE ROUND 11, 2026-09-22 — this index line's older *"monotonicity"* token is the pre-fold scope LABEL, not a live claim: the in-force scope is step-1 and restart-stability **within the retained window `(floor, head]`**, per §4.6; the label is kept as this line's dated record)*; the
  cursor-first frame; one ordered `change` frame per committed entry with the pinned field set;
  `kind` ∈ the closed `op` vocabulary **and the unknown-`kind` tolerance** (F11, plus the conformance
  assertion over the `op` literals); the `decode_event` `UnknownType` cross-family rejection; the
  **resume-token** behavior for a not-comparable cursor (F9); the page-cap bounds
  (`docs/specs/p2-gnosis-server.md` §5.7).
- **U3's red set (from §9.1 + §12's V-8.1/V-8.2):** the amended literals land **with** the flag change,
  in the same unit — **REALIZED and GREEN (2026-09-17):** the flag change is the read-time derivation in
  `get_engine_status` (`src/store/mod.rs:4193-4232`) and the literal edit is
  `tests/wire_conformance.rs:1061-1112` + `boot_wiring_couples_to_the_derived_read` (`:1129`), with the
  property layer `tests/props_gnosis_server.rs`'s five `U3*` rows (127 executed ≤ 400) and the blind set
  `tests/blind_u3_status_honesty_greens.rs` **13/13**. The suite is **604 passed / 0 failed** (serial).
- **Not a U1 test target:** the FS-9 encoder path (§4.5's reachability note) and the `error` frame on
  the change feed — neither is reachable today.

---

## 16. Retrieval-semantics ruling — FS-3 vs FS-13/14/15 (U1; documentation reconcile)

**Authority.** gate-1 **ruling 5** (+ Appendix B), accepted by the go-ahead. This closes the long-open
`docs/HANDOFF.md` FS-13/14/15 row **engine-side**, and the `docs/HANDOFF.md` reconcile ask (extended by
the remand) requests that the canonical contract state the same for **FS-13/14/15, §4.5.1,
**§4.6.1's `ragQuery` throw column including its `hyde` clause**, and the canonical §4.5.2 `filters`
shape**. **No code change is required by this section** — the engine already behaves this way; the
code-bearing consequence is only U2's mode decode (§4.5). The server-side rendering table is
`docs/specs/p2-gnosis-server.md` §5.9.

**The rule: explicit-leg errors, fusion degrades.**

1. A request that **names a leg explicitly** (`mode=vector`) whose leg is **unavailable** (no vector
   index built) ⇒ **`StoreError::VectorIndexUnavailable`** (FS-14) ⇒ **503** `vector_index_unavailable`
   — honest and actionable ***(REMAND-2 SHOULD-FIX 3 / REMAND-3 SHOULD-FIX 3, 2026-09-22 — the qualifier
   `p2` §5.9's **`Precedence (pinned)` bullet** carries and this rule previously omitted: **FS-14 is
   READY-store-only.** A **non-READY** store short-circuits to **FS-8 `EngineUnavailable`** ⇒ **503
   `engine_unavailable`** (`p2` §5.9's `Precedence (pinned)` bullet,
   `docs/specs/p2-gnosis-server.md:1585-1592` — re-read this pass; the `:1582-1589` spelling this rule
   carried is **superseded** (REMAND-4 MUST-FIX 1, 2026-09-22), and the previously cited numbers are kept
   here as the record;
   rule 6 below). The unqualified reading above is superseded in place here and kept as its record; the
   FS-14 instance is a **READY** store with `vectors: None`***). **With an index built but no embedding
   provider wired, the same `mode=vector` request ⇒ `EmbeddingUnavailable` (FS-13) ⇒ 503
   `embedding_unavailable`; the **index check precedes the provider check**
   (`src/store/mod.rs:4448-4454`; the pre-U3 citation was `:4411-4417`).
2. A **fusion** request (`mode=hybrid`, and the lexical `mode=flat`) with a failing or absent leg ⇒ that
   leg **degrades to empty** and the query **succeeds** — never a hard failure
   (`src/store/mod.rs:4526-4556`, `:4493-4560`; the pre-U3 citations were `:4449-4454`, `:4489-4513`; §4.5.1's graceful degradation). The trace names the
   fused legs (`HybridTrace.legs = ["graph","vector","lexical"]`, `:4546-4556`); the frozen
   `HybridTrace` has **no** per-leg availability field, so the legs list does not record which leg was
   empty (a per-leg marker would be a change to a frozen §4.5 type — out of scope here).
   **`hyde: true` does not change this (F3 — a leg-naming condition, not a mode).** FS-13's
   "`(or with hyde: true)`" clause (`docs/specs/gnosis.md:1037`) is **not** a mode condition: `hyde`
   names **what to embed** (a generated hypothetical document), not a leg to fail on. Pinned: with
   `mode=hybrid` + `hyde: true` + `READY` + **no/unreachable provider**, the vector leg
   **degrades to empty and the query returns 200** — the provider error is absorbed by the fusion path
   (`src/store/mod.rs:4526-4556`; the pre-U3 citation was `:4503-4513`), exactly as in the unqualified hybrid case. `EmbeddingUnavailable`
   stays reachable **only** via `mode=vector`, and only when the index exists (`:4448-4454`; the pre-U3 citation was `:4411-4417`); a
   `mode=vector` + `hyde: true` request with a built index and no provider is still
   `EmbeddingUnavailable` ⇒ **503** (the explicit leg fails first). With `mode=flat`/`graph` the flag is
   **inert** — those paths never call the embedding provider (`flat_query` = the lexical leg only,
   `:4393-4419`; the pre-U3 citation was `:4370-4382`), so no `EmbeddingUnavailable` can arise. `HyDEGenerationFailed` (FS-18) is
   **untouched** and stays unreachable — the hypothetical-generation step is total
   (`:5136`; the pre-U3 citation was `:4429-4434`), so a provider failure while embedding the hypothetical surfaces as the provider
   error, which the fusion path absorbs.
3. **FS-13/14/15 therefore describe the explicit-leg case only — and the narrowing is wider than FS-13/14
   (F3).** FS-14's `mode: 'vector'`/`'hybrid'` wording (`docs/specs/gnosis.md:1038`) is read engine-side
   as explicit-leg-only; hybrid never fails for an absent/failing vector leg. **Two canonical sentences
   are narrowed by the same ruling and are named here so the reconcile is complete:**
   1. **§4.6.1's `ragQuery` throw column** (`docs/specs/gnosis.md:872`) — "`EmbeddingUnavailable` if the
      embedding provider is unreachable and a vector/hybrid/**hyde** leg requires it;
      `VectorIndexUnavailable` if the vector index is not built" — carries **no mode qualifier**, so its
      `hybrid`/`hyde` clauses and its unconditional `VectorIndexUnavailable` clause are all read
      **`mode=vector`-only** — **and that clause is additionally READY-store-only** (**REMAND-2
      SHOULD-FIX 3 / REMAND-3 SHOULD-FIX 3, 2026-09-22: a non-READY store yields FS-8
      `EngineUnavailable` ⇒ 503 `engine_unavailable` *before* any leg check, per rule 1's qualifier and
      `p2` §5.9's `Precedence (pinned)` bullet (`docs/specs/p2-gnosis-server.md:1585-1592`; re-read this
       pass — the `:1582-1589` spelling this rule carried is **superseded**, REMAND-4 MUST-FIX 1,
       2026-09-22, and is kept here as the record); the unqualified
      reading stands here as the record**). Under §6's **fail-state completeness rule**
      (`docs/specs/gnosis.md:1052-1055`) the §4.6.1 operation table **is** an authority table, so this
      sentence cannot be left standing unnamed.
   2. **FS-13's `hyde: true` clause** (`docs/specs/gnosis.md:1037`) — as pinned in rule 2 above.
4. **FS-15 is unreachable on the `ragQuery` surface.** The lexical "index" is a **live shard scan**, so
   a wiki with documents always has a lexical leg; `LexicalIndexUnavailable` surfaces **only** via the
   `bm25_search` API (reachable there when the queried wiki has no documents,
   `src/store/mod.rs:4270-4272`; the pre-U3 citation was `:4233-4234`).
5. **Invalid option values remain FS-3** — a **different condition** from an unbuilt index. An
   unrecognized `mode`/`expand`/`compression` token, or a **present `u64` numeric option outside its pinned
   range**, is
   `ValidationError` ⇒ **400 `validation_error`** (§4.5; for `expand`/`compression` that 400 is
   **POST-only** — the SSE surface reads no such param, N1), never a 503 and never a "leg unavailable"
   code. **Precision (ruling 1, 2026-09-16 — annotation only):** "out-of-range" here means a **present
   `u64`** outside its pinned range (`topK:0`/`51`, `maxHops:0`/`6`, `binaryCandidatePool:0` with
   `binaryFirstPass:true`, `multiQuery:{enabled:true,n:0}`); a present numeric value that is **not a
   `u64`** (`topK:-1`, `topK:10.5`) is **not** in this fail-state class at all — it decodes as absent ⇒
   that option's documented default, **never** a 400 (`p2` §5.3's type-vs-range bullet).
6. **Readiness precedes leg availability.** For every mode except `graph`, a not-`READY` engine returns
   `EngineUnavailable` (FS-8) ⇒ 503 **before** any leg check (`src/store/mod.rs:4078-4080`; the pre-U3 citation was `:4066-4068`); so the
   explicit-leg `VectorIndexUnavailable` outcome is only observable on a **READY** engine. `mode=graph`
   is not READY-gated (a deterministic local walk on the core store).

**Observable consequences (U2/U5 TestWriter targets, not new register rows here):** an explicit-leg
request for an unbuilt leg errors with the pinned code; a fusion request never fails because one leg is
absent; adding a leg never shrinks the result set; `mode=flat` never fails for want of an index.
**Interlock with U5:** once the boot index build lands, the explicit-leg error becomes
reachable-but-rare — the honest end state.

### 16.1 Sub-ruling (U13b, 2026-12-09) — the unusable provider is FS-13, never FS-9

**Authority.** `docs/specs/provider-capability-spec.md` (the gate-1 record,
`APPROVE-WITH-CONDITIONS` C-1…C-7) and the user's decision **option A** (extend
FS-13; no new §11 row, no new variant). This subsection is **documentation only**
— the engine already lands the rule.

**The ruling.** The variant that fires on a **provider-produced vector** that
fails the width/norm/discrimination test is **`EmbeddingUnavailable` (FS-13,
503 / `embedding_unavailable`)** — never `EngineError` (FS-9, 502). The three
rules and their named boundaries (`RelateStore::set_node_embedding`, the served
CRUD update's embed loop, `embed_query`, and the façade's `vector_search`) are
`provider-capability-spec.md` §2 R-1/R-2; the durable-boot capability probe is
R-3. A provider that answered `/api/tags` but cannot embed is a **wired,
answering, wrong** provider — the body is well-formed, so calling it "the engine
returns a malformed result" is the false-cause class U11 closed. The
mid-session case is FS-13 at the use boundary; the boot case is `Degraded` with
`vector:false`, `embedding:true` and the fixed sentence
`"the configured embedding provider cannot produce usable embeddings"`
(**V-8.3**), while the `Unreachable` cause keeps its own byte-identical sentence
(**V-8.2**).

**What does NOT move.** §11's map stays **22** rows and `code_table()` stays
**22** (`"embedding_unavailable"`/503 is unchanged, §11's row is unmoved in
count and code); `EngineState`'s four values and `EngineSubsystems`' six frozen
bools are unchanged; and rule 6 (readiness precedes leg availability) still
puts FS-8 first on a non-`Ready` engine — the served `Degraded` refusal for
`flat`/`vector`/`hybrid` is `EngineUnavailable`, and the FS-13 arm is the
mid-session (post-`Ready`) and lib-level outcome.

## 17. Wire spelling and the `trace` encoding (D-36/D-38 closure, 2026-12-10)

Two consumer reports (Provident-Demo `engine-requests/GNOSIS-WIRE-SHAPE.md`, catalogue
D-36/D-38) measured the engine's JSON against this contract's prose. Both are
**shape/naming only**; the capability and the accepted request keys are correct.
This section states the **actual** wire spelling so a consumer binds the right
names, and pins the `trace` encoding. **No wire byte changes** — a camelCase or
flattened-trace wire would break every golden and every consumer, and is available
only as a contract amendment.

### 17.1 The spelling is per-surface (the rule)

| Surface | Spelling | Examples |
|---|---|---|
| `POST /rag/query` **request** options | **camelCase** | `topK`, `maxHops`, `maxParentContext`, `multiQuery`, `binaryFirstPass`, `binaryCandidatePool`, `subTaskDag`, `wikiId` (decoded manually in `src/wire/query.rs`) |
| CRUD envelope **args** (ids/caller) | **camelCase** | `wikiId`, `documentId`, `caller` |
| CRUD **body** model fields | **snake_case** | `base_revision`, `graph.nodes[].document_id`, `graph.nodes[].node_id`, `relation_type` |
| **Result bodies** (the serialized model) | **snake_case** | `document_id`, `node_id`, `top_k`, `blocked_by`, `wiki_id`, `created_at`, `updated_at`, `fact_key` |
| `/engine/status` (`HealthReport`) | **camelCase** | `schemaVersion`, `idFormat`, `subsystems`, `lastError`, `durability` |
| `GET /changes` frames | **camelCase** | `wikiId`, `nodeIds`, `edgeIds`, `timestamp`; `kind` is the snake_case op token |
| SSE chunks | `type` + the body above | `{"type":"result","result":<RagResult>}`, `{"type":"error","code","message"}` |

So a consumer must **not** infer camelCase for result bodies: the reference prose's
`documentId`/`topK`/`blockedBy` are the API's canonical names, not the wire keys.
`blocked_by` is present and `null` when nothing blocked (not absent).

### 17.2 `trace` is an externally tagged enum

`RagTrace` has no serde tag: the variant is the object's single key, and the
variant names are the Rust enum's PascalCase tokens. `payload.trace.mode` is
**not** present on the enum wrapper.

| Mode | Wire shape |
|---|---|
| flat | `{"Flat":{"mode":"Flat","engine":"gnosis","top_k":<n>,"source":"Local"}}` |
| vector | `{"Vector":{"mode":"Vector","engine":"gnosis","top_k":<n>,"source":"Local"}}` |
| hybrid | `{"Hybrid":{"mode":"Hybrid","engine":"gnosis","legs":["graph","vector","lexical"],"top_k":<n>,"source":"Local"}}` |
| graph | `{"Graph":[{"from":[<doc>,<node>],"to":[<doc>,<node>],"edge":"Link","state":"Fresh"}]}` |

The inner `mode`/`source` tokens are PascalCase (`"Flat"`, `"Local"`); the graph
steps are an array (empty when the walk resolved nothing).

### 17.3 The decision recorded

- **D-36** — the spelling is **stated** (the table above), not renamed. The DTO
  doc comments point here; the request-side camelCase keys and the result-side
  snake_case keys are both deliberate.
- **D-38** — the tagged encoding is **documented**, not flattened, and a
  conformance test (`tests/wire_shape.rs`) pins it so it cannot drift silently.
- If a future contract version elects the camelCase/flattened wire, it must move
  the P1a/A2/U4 goldens, the shell's decoder and this section in one unit.

---

## 18. The dimension-mismatch outcome and its status cause (D-41 closure, 2026-12-14)

The consumer's engine-side report **D-41** measured that a persisted-vector
**dimension mismatch** rendered as *"the configured embedding provider is
unreachable"*. Two causes were collapsed: `check_provider_vector` returned
`EmbeddingUnavailable` for a width mismatch, and U14's runtime latch turns that
variant into the unreachable sentence — an operator re-provisions providers and
stores blindly. The closure, element by element:

- **The outcome.** `StoreError::EmbeddingDimensionMismatch { stored, provider }`
  ⇒ §11 **503** `"embedding_dimension_mismatch"`; `Display` is
  `embedding dimension mismatch: stored vector width <stored>, provider width
  <provider>`. `check_provider_vector` returns it on a **width** mismatch;
  non-finite/zero-norm vectors keep `EmbeddingUnavailable` (R-2's unusable
  class). `EmbeddingUnavailable` therefore stays the genuinely
  unreachable/refusing (and unusable) provider only.
- **The status.** A **fourth** additive `Degraded` cause
  (`set_status_incompatible(bool)`) projects `state:"Degraded"`, `vector:false`,
  `embedding:true`, `lastError:"the store's vector width does not match the
  provider's"`. Precedence: invalid ontology > width mismatch > unusable >
  unreachable. `embed_with_latch` never flips the unreachable latch on the new
  variant (a width mismatch cannot even reach it: the guard runs after a
  successful provider call); a later successful embed never clears the
  incompatible cause (it is structural).
- **The boot detection.** At the durable open the adapter reads the **persisted**
  vector index's width from relate's own catalog (`SHOW INDEXES … RETURN
  options`, `indexConfig.vector.dimensions` — the authority the ANN scan
  enforces) and adopts it as the store width; the boot compares it with the
  provider width the probe measured. On a mismatch the boot is **served** as the
  `Degraded` status above (not refused: the store's non-vector surface is intact
  and the status/error is the diagnosable surface the consumer asked for), and
  the vector leg refuses with the named 503. A store without the index (fresh)
  or without a recorded dimension uses the caller's width; a provider whose
  width probe failed is not compared (no fabricated mismatch).
- **What did not move.** The frame shape (`{code, message}`), every V-8 body key
  and JSON block, the transport decode codes, the routes, `ENGINE_ENDPOINTS`, the
  document CRUD path and the ontology surface. The map grew **22 → 23 rows**,
  `code_table()` **22 → 23**, the enum **22 → 23 variants** (22 unit +
  `ValidationError`), and the fixed status-literal set **3 → 4**.
