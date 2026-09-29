# `AUTH` — the engine transport-authentication unit — **BLIND-GREENS report** (gate 5)

- **Unit:** **`AUTH`** — the engine's transport-authentication unit: the `gnosis-server` boot generates a per-boot
  `32`-byte CSPRNG secret, hands it to the consumer as **one framed line on the consumer's own stdout pipe, BEFORE
  the bind**, and enforces it through **one outermost per-request layer wrapping the whole `router()`** — every route,
  with **only `/engine/status` exempt**.
- **Contract used (docs ONLY):** `docs/specs/engine-transport-auth-spec.md` — §0 (the seam pin + the SEAM-ITEM
  NUMBERS marker), §2 (the measured tree ground truth: the boot order, the 21/18 route census, the FIVE configuration
  reads), §3 (the hand-over mechanism + step 14b), §4 (the layer, the comparator, the hermeticity plan, the exemption,
  the header grammar), §5 (the `401`'s bytes + §5.3's spelling census), §7 (the secret's lifecycle), §8 (the three
  fail-closed triggers + the FIVE-move order), §9 (`R-L10` + the battery's `SIX ⇒ SEVEN`), §10 (the 6-clause consumer
  appendix), §12 (red-set readiness), §13 (the typed register + the executed vector), §15 (the census) — plus the two
  documents its cells name: `p2-gnosis-server-live-pending-battery.md` **§3.6** and `engine-wire-contract.md` **§14**.
- **Gate:** **5 — blind greens.** Artifact #1 is this file; artifact #2 is the executable set
  `tests/blind_auth_transport_greens.rs` (**35 scenarios**). **Both were authored and the set was executed by the
  same pass.** The third new target of `AUTH`'s contract (§6.2 row 3, `53 ⇒ 56`) is artifact #2's own arrival.
- **Layer (RCA-12):** **lib + source-text + live/spawn + doc-probe.**
  **28** non-spawn scenarios: **9 source-text** rows over `src/auth.rs` / `src/bin/gnosis_server.rs` (the instruments
  `P-IM-44` limb (c)/(d), `P-IM-46` and `P-TP-10` themselves pin), **6 pure-lib** rows, **8 lib/HTTP** rows (a real
  `axum::Router` built from the lib-visible `route_bijection()` with stub handlers and wrapped by the ONE wrap seam,
  driven over an ephemeral loopback port), and **5 doc-probe** rows. **7** scenarios are **live/spawn**: the landed
  `gnosis-server` binary, spawned through `CARGO_BIN_EXE_gnosis-server` with both pipes owned by this driver, driven by
  a hand-rolled HTTP/1.1 client — `R-L10`'s criteria **(i)–(viii)**, §9.2 note 6's durable half, and the lib-vs-bin
  byte comparison. Every spawn-observable claim the report marks GREEN was **observed**, never assumed. **`AUTH` is a
  headless backend: there is no MCP and no GUI surface in this repo** (D4 parity lives at the Astrographer shell).
- **Date:** 2026-09-22. **Result: 35 scenarios — 32 GREEN / 3 RED / 0 NOT-EXECUTED**, plus **8 documented
  NOT-VERIFIED cells** (§3, none counted in the 35). **No RED is an engine contradiction:** one is an un-discharged
  **docs** obligation (§14.5), one is a **live criterion whose probe shape is under-specified** (§9.2 (iii)'s SSE half),
  and one is a **stale path cell** in the unit's own edit list (§6.2 row 1). All three are reported with their clause,
  their observed-vs-expected values and the side I believe is wrong (§4).
- ***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — **ALL THREE REDs ARE RESOLVED AND THE SET IS `35/35` IN FORCE; the `32 GREEN / 3 RED` reading above is this report's pass-time record and is kept verbatim.** What closed each one, by clause: **`RED-1`** (`autg27`, the `engine-wire-contract.md` §14.5 consumer appendix) — the appendix **landed at `:2075`** (`### 14.5 Appendix — the consumer-facing interface of the transport-authentication unit (AUTH)`), carrying §10's six clause names; measured this pass. **`RED-2`** (`autg34`, §9.2 (iii)'s strict SSE half) — **carved in the contract**: §9.2 note 8's `AUTH GREEN-STAGE FIX, 2026-09-27` clause states that the strict `200 + text/event-stream` half is asserted **only for `/changes`**, while `/rag/stream` is satisfied by *any non-`401` outcome*, on **two independent measurements** (this set and the live runner) that the route cannot satisfy the strict half in any environment state (its success arm sends no media type). The pre-existing transport defect behind it is now **filed**: `docs/defects.md`'s `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE` row. **`RED-3`** (`autg35`, the pinned target path) — the contract's §6.2 row 1 / §15 cells were reconciled to the** landed name `tests/auth_transport_conformance.rs`**, and §6.2 row 15 is the dated record of the correction. **Two further pass-time figures in this report are superseded in fact and are stated here so a reader does not take them as current:** §2's *"the ONLY failing target is `blind_auth_transport_greens`"* / `1109 passed / 3 failed / 1 ignored` — **the in-force reading is `1112 passed / 0 failed / 1 ignored` on `56` targets, identical in both env states** (instrument: gate 6's re-run recorded in `docs/specs/engine-transport-auth-live-report.md` §6, corroborated by the gate-10 figures this pass was briefed with and not re-measured here — **not re-derived by this pass**, disclosed as such); and this report's §6 item 6 (*"the `53 ⇒ 56` target count needs its unit stated"*) — the counting unit is now stated in the contract's §12 item 6 (55 `Running` target lines + the `Doc-tests gnosis` target = 56 at the blind set's landing; 54 + 1 = 55 at the green pass). Nothing else in this report moves: the 35 scenario rows, the 8 NOT-VERIFIED cells, the layer statement of §1.1 and the §5 self-corrections stand as the pass's own record.***)***

***(SECOND DATED MARKER ON THIS IN-FORCE CELL — `SSE-RESPONSE-SURFACE`, 2026-09-27, the landing pass; `docs/specs/sse-response-surface.md` §6.1 member 2, this cell's range `engine-transport-auth-greens.md:31`. The cell above is KEPT VERBATIM as the pass's dated record, per §6.1's never-delete rule; this marker is an amendment to an IN-FORCE cell, not a rewrite.*** ***WHAT GOES FALSE IN IT, in one clause: the `RED-2` resolution's carried measurement — *"on **two independent measurements** (this set and the live runner) that the route **cannot** satisfy the strict half in any environment state (its success arm sends no media type)"* — is **FALSE IN ITS SECOND HALF** after this pass: the `/rag/stream` success arm now carries `Content-Type: text/event-stream` exactly (`src/bin/gnosis_server.rs:492-502`, the pinned builder chain's `.header(header::CONTENT_TYPE, "text/event-stream")` at `:498`), so the route **can** satisfy the strict half on a READY engine — the strict half is unreachable for **this set's own probe** only because its spawn is provider-free (`503 engine_unavailable`), exactly as §9.2 note 8's clause (a) already states.*** ***WHAT STANDS AND IS UNMOVED:*** ***the `RED-2` resolution itself — §9.2 note 8's carve-out (the strict `200 + text/event-stream` half asserted **only for `/changes`**; `/rag/stream` satisfied by *any non-`401` outcome*) — is **still in force and still valid**, because clause (a) still holds; the resolution of `RED-1` and `RED-3`, the two superseded pass-time figures, and every other part of the cell are untouched.*** ***AND the cell's **filed** clause is **DISCHARGED — the defect is FIXED**, not filed: `docs/defects.md`'s `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE` row is **FIXED** (evidence cell re-pointed to `src/bin/gnosis_server.rs:492-502`), its sibling `P-5` (`src/bin/gnosis_server.rs:503-507`, rendered through `sse_frame_response` `:114-124`) with it, and `autg34`'s second `/rag/stream` assertion is **re-derived to the positive exact-media-type form** in that same pass (the landed cell now asserts `content_type == Some("text/event-stream")` on the `503` probe, §6.3 R-1/R-1a). This report's scenario count, its 8 NOT-VERIFIED cells and its §5 self-corrections are unmoved.***)***

## 0. The blind rule — statement of method (what was and was not read)

1. **No `src/**` file was read** — for any symbol, semantics, body, shape or byte layout. Every expectation is
   traceable to a clause, and each `#[test]` carries its clause citation. The **source-text** rows read `src/` only
   *at run time, inside the probe*, and only through needles the contract itself spells (the pinned `pub fn` signatures
   of §4.4's six items, `generate_declared_secret`, `try_from_declared_bytes`, `write_secret_line`,
   `TcpListener::bind`, `std::env::args()` / `std::env::var(`, the four configuration literals of §2.3, the
   `"unauthenticated"` spelling of §5.3, and `.route(`). Comments are stripped before matching, so a doc comment that
   *quotes* a spelling can neither satisfy nor falsify a needle.
2. **No existing `tests/**` file was read.** Only the **target-name list** was enumerated (`ls tests/`) and one
   `cargo test` **run** of a sibling target was observed (§2) — a run, never a read. This set is therefore an
   independent derivation, not a copy.
3. **The one non-doc input is the public API's signature surface**, resolved from the **generated rustdoc**
   (`cargo doc --no-deps --lib`), the `A2` blind set's disclosed instrument. **No body was read.** The signatures and
   paths thus resolved — *disclosed as rustdoc-resolved rather than clause-pinned* — are:
   `server::route_bijection() -> &'static [(&'static str, &'static str)]`,
   `auth::*` (the six seam items, which the contract also pins verbatim; plus
   `auth::unauthenticated_response() -> Response`, the lib's `401` renderer, which §6.1 row 1 declares *not* an entry
   point), `wire::error::code_table() -> &'static [WireCodeRow]` with `WireCodeRow { code, variant_name, display }`,
   `wire::error::from_wire(&str, Option<&str>) -> Option<StoreError>`, `server::server_status(&StoreError) -> Option<(u16, &'static str)>`,
   `store::StoreError`'s 22-variant list, and `wire::decode::DecodeError`'s 10-variant list. **Every expectation about
   behaviour, byte, count or class comes from a clause; rustdoc supplied only the names and types needed to compile a
   call.**
4. **Hermetic and deterministic:** no network beyond loopback; no ambient environment dependence (the spawned child is
   given an **explicit** environment — `GNOSIS_SERVER_STORE_PATH` removed, the three provider variables removed); no
   timing/wall-clock assertion; no shared mutable state between scenarios. The only filesystem writes are the
   **durable-mode leg's** own temporary directory (`autg33`), which the scenario removes, and a fresh directory is
   used per run. Verified in **both** `GNOSIS_SERVER_OLLAMA_URL` states and both serially and in parallel (§2), and
   verified **not** to honour an ambient `GNOSIS_SERVER_STORE_PATH` by planting a unique marker path (§2).
5. **Needle discipline (the `A2` §0 item 6 precedent).** `A2`'s landed `P-TP-9` census probe counts the
   `route_bijection()`/`ENGINE_ENDPOINTS` count sites over the `tests/` tree and expects **exactly** 13 class-1 + 9
   class-2 = 22. This set therefore carries **no** count site of that shape: its one row-count read is behind
   `fn route_table_size()` and taken with `.iter().count()`. **Measured: the census reports 0 sites from this file
   and `props_a2` is GREEN** (the first draft of this set added two sites and reddened that probe — §5 item 3).


***(`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **THIS SECTION'S LIVE FIGURES ARE SUPERSEDED IN FACT AND ARE KEPT VERBATIM AS THE `AUTH`-LANDING-TIME RECORD; every `autg` id, verdict and criterion below is unmoved, and no cell of this file is re-scored.*** The superseded set, element-wise: the route surface **`21` rows** and the **`18`** `.route(` calls (rows `17`, `18`, `20`, `26`; in force **`22`** rows at `src/server.rs:86-126` and **`19`** registrations at `src/bin/gnosis_server.rs:1042-1081`), the non-exempt row count **`20`** (in force **`21`**, — `NON_EXEMPT_ROWS`, with the unit's operator-only `POST /engine/maintenance` row in the partition), the battery row count **`SEVEN`**/**`1 + 6 = 7`** (in force **`EIGHT`**/**`1 + 7 = 8`** with the unit's `R-L11`), and the register's executed/caps pair **`187`**/**`350`** with the cap vector `[50, 40, 45, 75, 45, 40, 55]` (in force **`191`**/**`352`** with `[51, 40, 45, 75, 46, 40, 55]`; the `U5-INDEX-AVAILABILITY` CAP AMENDMENT printed in `docs/specs/engine-transport-auth-spec.md`'s §13 region is the authority for the pair, and `tests/props_auth.rs:52-63`'s landed literals are its machine-asserted home). **Why this file keeps its figures:** this is the `AUTH` gate-5 battery's own record of what it observed on the tree of `2026-09-22`; a later unit's route does not retro-falsify an observation, so the figures are a **dated record** with **no re-scoring owed** — but they may not be cited as the current census, hence this marker.***)***
## 1. Scenario table

| # | id | the doc cell | observation | expectation | verdict |
| --- | --- | --- | --- | --- | --- |
| 1 | `autg01` | §7.4 + §13.1 `P-IM-48` item (1) | `src/auth.rs`'s `AuthToken` declaration and its trait surface | `pub struct AuthToken` present; **no** `Clone`/`Debug`/`Display`/`LowerHex`/`Serialize`/`Deserialize` impl; **no** `derive(...)` above the declaration; **no** public byte accessor (`pub fn as_bytes`/`bytes`/`as_slice`/…) ⇒ the only ways out of the type are the hand-over line and the comparison | **GREEN** |
| 2 | `autg02` | §4.4's item list + visibility rule + §13.1 `P-IM-48` | the SIX pinned spellings in `src/auth.rs` | (1) `pub struct AuthToken`; (2) `pub fn try_from_declared_bytes(bytes: &[u8]) -> Result<AuthToken, TransportAuthError>`; (3) `pub fn generate_declared_secret() -> Result<[u8; 32], TransportAuthError>`; (4) `pub fn write_secret_line` generic over `std::io::Write`, taking `&AuthToken`, error channel `std::io::Error`; (6) `pub fn wrap_with_transport_auth(<router>, token: AuthToken) -> Result<…, TransportAuthError>` (**fallible**); (5) the comparator located **by its pinned shape** (`&AuthToken` + `&[u8]`) and **not** `pub` | **GREEN** |
| 3 | `autg03` | §4.3 + §13.1 `P-IM-46` | the comparator fn's own body (found by shape, comment-free) | exactly **one** such fn; no `break`, no `starts_with`, no `count()`/`position(`/`enumerate()`/`.find(`; the wrong-length case **handled** (a `len()` read); a `return`, if present, only as the body's final statement | **GREEN** |
| 4 | `autg04` | §4.4 item (2) + §8.1 trigger 1 | `try_from_declared_bytes` over `32`, `0`, `1`, `31`, `33`, `64` bytes | `32` ⇒ `Ok`; each other length ⇒ `Err(TransportAuthError::UnusableToken)` (never a panic, never a partial token) | **GREEN** |
| 5 | `autg05` | §7.1 + §7.5 | two draws through `generate_declared_secret` | the type-level `[u8; 32]`; two generations **differ**; the drawn value is not the all-zero buffer; `32 × 2 = 64` | **GREEN** |
| 6 | `autg06` | §6.1 row 2(b) + §7.1 | the lib module's CSPRNG use vs the bin's | the CSPRNG call lives in `src/auth.rs`; the bin contains **no** `use getrandom` and no `getrandom::getrandom(`; the bin has **exactly one** `generate_declared_secret(` call ⇒ ONE generation site | **GREEN** |
| 7 | `autg07` | §7.1 + §8.1 trigger 3 + §12 item 5 | the generator fn's body | it reaches the CSPRNG and maps the failure to `TransportAuthError::CspRngUnavailable`; **no** `panic!` / `.expect(` / `unwrap_or_default` (the refused arms); no failure-injection seam is added | **GREEN** |
| 8 | `autg08` | §7.2/§7.3 + §13.1 `P-IM-47` | `write_secret_line` into a capture buffer, for a freshly drawn token | the bytes are **exactly** `gnosis-server: transport token: ` + the token's own 64 lower-case hex characters + one `\n` (the write and flush complete) | **GREEN** |
| 9 | `autg09` | §8.1 trigger 2 + §8.2's observable | `write_secret_line` handed a deliberately failing writer | `Err` (the writer's own `std::io::Error`) — an uncompleted hand-over is never swallowed | **GREEN** |
| 10 | `autg10` | §4.4 + §15 | the `TransportAuthError` declaration | **exactly two** variants, `UnusableToken` and `CspRngUnavailable`, both **unit** variants (no token bytes, no length, no presented value, no path) | **GREEN** |
| 11 | `autg11` | §4.1 (a) + §4.4 item (6) | the wrapper's `Ok` arm, served | the returned router carries the ONE layer: a token-less request ⇒ `401`, the same request with the wrapped token ⇒ not `401` | **GREEN** |
| 12 | `autg12` | §5.1 + §5.2 | two non-exempt probes' full response bytes | `401`; `Content-Type: application/json` **exactly**; body key set/order `{code, message}` with `code == "unauthenticated"`; **no** `WWW-Authenticate`; **never** envelope-wrapped; the message carries no token/prefix/length/path/method | **GREEN** |
| 13 | `autg13` | §4.6 + §5.1 + §13.1 `P-IM-45` | the **ten** observable presentation failures (missing; empty; whitespace-only; scheme-only; non-`Bearer`; two spaces; wrong length; upper-case character; well-formed-but-wrong; **repeated header** — the eleventh form of §4.6) | every one is the pinned `401` shape and **all ten are byte-identical** (status, `Content-Type`, body) ⇒ no oracle; the repeated-header form is refused rather than resolved by picking a value | **GREEN** |
| 14 | `autg14` | §4.6's trailing-whitespace member | `Authorization: Bearer <the valid token> ` over the wire | the form is **unobservable at the layer**: the HTTP parser strips trailing OWS (RFC 7230) before the header map is read, and the layer then sees the correct token — observed **`200`** (admitted). The assertion kept is the derivable one: **no third outcome** occurs (§3 `NV-1`) | **GREEN** (the §4.6 member itself: **NOT-VERIFIED**, `NV-1`) |
| 15 | `autg15` | §4.1 (c) | token-less `POST /graph/nope`, `GET /no-such-route`, `GET /documents/1/head` | each answers **`401` first**, never `404`/`405`; each with the token reaches routing (not `401`) ⇒ the layer runs before route resolution | **GREEN** |
| 16 | `autg16` | §4.2 (d) + §13.1 `P-SM-12` | `/engine/status`, `/engine/status?x=1`, and the five near-miss spellings | the two first are **exempt** (`200`); `/engine/status/`, `/Engine/Status`, `/engine/statuses`, `//engine/status`, `/engine/status/../documents` are each **`401`** token-less and not-`401` with the token ⇒ one exempt byte-string, a **path** comparison, no normalization | **GREEN** |
| 17 | `autg17` | §2.5 + §13.1 `P-IM-44` | all **20** non-exempt `(verb, path)` rows of `route_bijection()`, both states | token-less ⇒ the pinned `401`; with the token ⇒ **not `401`** for every row; the partition reproduces (`20` non-exempt, **1** C3 query row, **both** SSE rows, **both** paged rows) ⇒ the layer covers every route class | **GREEN** |
| 18 | `autg18` | §1 + §2.2 + §13.1 `P-IM-44` | the route table and the bin's `fn router` region | **21** `(verb, path)` rows, pairwise distinct, over **18** distinct paths (= the `.route()` call count, three paths carrying two verbs); **no** row's path names auth/token/secret/bearer; `fn router`'s region holds **18** `.route(` calls and **none** of them names a wrapper/guard/layer ⇒ the layer is not a route and no per-route guard exists | **GREEN** |
| 19 | `autg19` | §8.3 + §13.1 `P-IM-44` limbs (c)/(d) | the bin's textual order of the five moves | `generate_declared_secret` → `try_from_declared_bytes` (**first** occurrence) → `wrap_with_transport_auth` → `write_secret_line` → `TcpListener::bind`; the constructor occurs **exactly twice**, the first **before** the wrap and the second **after** the wrap and **before** the hand-over; **one** encode site; the bind **last** ⇒ no token byte before a successful wrap, refusal before the write and the bind | **GREEN** |
| 20 | `autg20` | §4.1 (a)/(b) + §15 | the bin's call sites | **one** `wrap_with_transport_auth(` call, **one** `generate_declared_secret(` call, and the wrap call sits **after** the last `.route(` call ⇒ the ONE layer is applied outside the whole route set | **GREEN** |
| 21 | `autg21` | §5.3 + §12 item 8 + §13.1 `P-TP-10` | the code spelling across `src/` and in the bin | exactly **one** `src/` file carries the spelling — `src/auth.rs` (the lib's renderer); the bin carries **zero** ⇒ "produced by exactly one site", in the lib (§6's derivation note records the needle's spelling divergence) | **GREEN** |
| 22 | `autg22` | §5.3 + §15 + §13.1 `P-TP-10` | the closed sets | `code_table()` = **22** rows with 22 distinct codes; none of the **seven** transport spellings is a §11 code; `from_wire("unauthenticated", …) == None` **and** a known §11 code still resolves (the positive control); `StoreError` = **22** variants, **none** of which maps to status `401`; `request_decode_code` is `None` for response-side variants ⇒ the decode domain did not grow | **GREEN** |
| 23 | `autg23` | §4.4 + §2.3 + §15 | an **unwrapped** test-owned router, and the bin's read census | the default path is **auth-OFF** (a token-less request is admitted); the bin reads `std::env::args()` **once** and `std::env::var(` **four** times, each of the four literals **once in the code** ⇒ the closed set stays **FIVE**, `AUTH` adds no configuration read | **GREEN** |
| 24 | `autg24` | §13.1 + §13.2 | the spec's own register table | **7** rows `P-IM-44`…`P-IM-48`/`P-SM-12`/`P-TP-10`; kinds `IM 5 · SM 1 · TP 1`; caps `[50, 40, 45, 75, 45, 40, 55]`; `Σ caps = 350 ≤ 400`; max `75 ≤ 100`; the seven `strat:` ids and the seven tags, each read off its **own row's column** | **GREEN** |
| 25 | `autg25` | §13.2 + §13.5 + §16.6 | the executed vector in force | terms `49, 35, 8, 12, 44, 26, 13`, `Σ = 187 ≤ Σ caps = 350 ≤ 400`, every case ≤ its own cap, and the **9th** budget-discipline witness + its pinned `187` literal are printed by the spec | **GREEN** (the register's **executable** half is `NV-2`, corroborated by the executed sibling target — §2) |
| 26 | `autg26` | §9.3 (both edits) + §9.3 note 1 | the battery's §3.6 | the **`R-L10`** row is landed as a main-table row, the ROW-COUNT RECONCILIATION reads **SEVEN**, the arithmetic `1 + 6 = 7` reproduces, and all seven rows `R-L4`…`R-L10` are present ⇒ the `SIX ⇒ SEVEN` obligation is discharged | **GREEN** |
| 27 | `autg27` | §6.3 cell 5 + §10 + §11 row 3 | `engine-wire-contract.md`'s §14 region | a **§14.5** subsection carrying §10's six clause names. **Observed: no `14.5` occurs anywhere in the file and none of the six clause names is present** (§4 `RED-1`) | **RED** |
| 28 | `autg28` | §3.3 + §7.3 + §9.2 (i)/(iv) | the spawned bin: the hand-over line, then `GET /engine/status` **without** a header | the frame is **exactly** the prefix + 64 lower-case hex + one `\n`; it is the **first frame-matching** line and occurs **at most once**; it is read **before** the first status poll; the exempt route answers **`200`/`application/json`** with the **exactly seven** top-level keys, the **six** boolean subsystems keys, `version == CARGO_PKG_VERSION`, `lastError` `null`-or-the-one-literal, `durability` one of three literals, no content-derived variable-length value, and **no** token byte or prefix (criterion (i) **and** (iv)) | **GREEN** |
| 29 | `autg29` | §9.2 (ii)+(v) + §14 item 2 | the spawned bin: one member of each of §2.5's five classes token-less (both SSE paths and both paged reads included), then the three presentation probes | every probe is the pinned `401` and **byte-identical** across the classes; the two SSE refusals carry **no** `text/event-stream` and **no** frame; missing vs wrong vs non-`Bearer` are byte-identical; and the live bytes are **identical to the lib-level render** (the bin serves the LIB's renderer, §14 item 2) | **GREEN** |
| 30 | `autg30` | §9.2 (iii) — the admission half | the same seven probes **with** `Authorization: Bearer <the line's token>` | each probe reaches its own outcome and is **never `401`**; an admitted SSE path carries `text/event-stream` | **GREEN** |
| 31 | `autg31` | §9.2 (vi) + §7.4 | six responses (token-less, token-carrying, wrong-token) plus the child's **stderr** to EOF | the token **and every prefix of four characters or more** appears in **no** response body, **no** response header and **nowhere** on stderr | **GREEN** |
| 32 | `autg32` | §9.2 (vii)+(viii) | wrong-verb probes on the pinned `POST /graph/…` rows and `POST /graph/nope`, both states | `401` token-less and **`405`** with the token (three rows); `401` token-less and **`404`** with the token for the unpinned path ⇒ auth precedes routing, live | **GREEN** |
| 33 | `autg33` | §9.2 note 6 (the durable-mode gap, instrument 1) | a **durable-backed** boot (`GNOSIS_SERVER_STORE_PATH` set to a fresh temporary directory): the token-less / token-carrying pair | `401` token-less and **not `401`** with the token ⇒ the durable branch reaches the **one** wrap site, so *"auth-on in durable mode"* is now **observed**, not assumed | **GREEN** |
| 34 | `autg34` | §9.2 (iii) — the strict SSE half | the same bare probes with the token, asserted as §9.2 (iii) spells them | both SSE paths ⇒ **`200` + `text/event-stream`**. **Observed: `/changes` ⇒ `200` + `text/event-stream` with a `cursor` frame as pinned; `/rag/stream` ⇒ `400`** with `Content-Type: text/plain; charset=utf-8` and an SSE-shaped `validation_error` frame (*"query must be non-empty"*) (§4 `RED-2`) | **RED** |
| 35 | `autg35` | §6.2 rows 1–3 + §15's new-target cell | the three new targets at the paths the contract pins | all three exist. **Observed: `tests/gnosis_server_transport_auth_conformance.rs` does not exist** (the landed tree carries that target as `tests/auth_transport_conformance.rs`, which `Cargo.toml`'s own `AUTH` block names); `tests/props_auth.rs` and this set exist (§4 `RED-3`) | **RED** |

**Totals: 35 scenarios — 32 GREEN / 3 RED / 0 NOT-EXECUTED**, plus the 8 NOT-VERIFIED cells of §3.

### 1.1 Layer statement (which rows run where — stated so nothing is credited twice)

- **9 source-text rows** — `autg01`, `autg02`, `autg03`, `autg06`, `autg07`, `autg18`, `autg19`, `autg20`, `autg21`
  (plus the source-text halves of `autg10` and `autg23`). They read `src/auth.rs` / `src/bin/gnosis_server.rs` (and,
  for `autg21`, every `.rs` under `src/`) **at run time**, through spec-pinned needles, with comments stripped.
- **6 pure-lib rows** — `autg04`, `autg05`, `autg08`, `autg09`, `autg10`, `autg22`: the seam's behaviour
  (constructor, generator, frame round trip, failing writer, error type) and the closed sets, with no server and no
  HTTP.
- **8 lib/HTTP rows** — `autg11`…`autg17`, `autg23`: each builds its **own** router from the lib-visible
  `route_bijection()` (21 rows, stub handlers, `:param` paths registered verbatim), wraps it with
  `gnosis::wrap_with_transport_auth`, serves it on an ephemeral loopback port, and drives it with the raw HTTP client.
  **No bin, no provider, no store, no env var.**
- **5 doc-probe rows** — `autg24`…`autg27`, `autg35`: they read `engine-transport-auth-spec.md`,
  `p2-gnosis-server-live-pending-battery.md` and `engine-wire-contract.md` through `env!("CARGO_MANIFEST_DIR")` (the
  `P-TP-6`/`P-IM-18` anchor form). They are **doc-integrity** probes: the register's shape, the executed vector, the
  battery's count, the owed appendix, and the unit's target paths.
- **7 live/spawn rows** — `autg28`…`autg34` (one spawn each, 7 spawns in total), plus the lib-vs-bin comparison inside
  `autg29`. **This driver owns both of the child's pipes**, which is what §9.2 notes 4/5 require of the (out-of-tree)
  live harness.

## 2. Run evidence

```
$ cargo test --test blind_auth_transport_greens
running 35 tests
test result: FAILED. 32 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.34s
```

The three failures are `autg27`, `autg34` and `autg35` — the documented findings of §4, not engine contradictions.

| run | environment | result tail |
| --- | --- | --- |
| 1 | clean, `-- --test-threads=1` | `FAILED. 32 passed; 3 failed; 0 ignored` |
| 2 | clean, parallel (default) | `FAILED. 32 passed; 3 failed; 0 ignored` |
| 3 | `GNOSIS_SERVER_OLLAMA_URL=http://127.0.0.1:11434` **and** an ambient `GNOSIS_SERVER_STORE_PATH` marker, serial | identical 32/3 |
| 4 | after `rustfmt`, parallel | identical 32/3 |

**Hermeticity, measured (not asserted):** with `GNOSIS_SERVER_STORE_PATH=/tmp/gnosis-auth-blind-envstate-<pid>` exported
for the run, **that path was never created** (`ls ⇒ No such file or directory`), and the durable-mode leg's own
temporary directories are removed by the scenario (`ls /tmp/gnosis-auth-blind-* ⇒ no such file`). **Identical in both
environment states**, because the spawned child is given an explicit, fixed environment.

**The sibling `#[test]`s the contract pins (executed, never read — `NV-2`):**

```
$ cargo test --test props_auth -- --test-threads=1 --nocapture
running 8 tests
test result: ok. 8 passed; 0 failed; 0 ignored
    [AUTH-layer] rows: 7/7 reported a verdict
    [AUTH-layer] caps: [50, 40, 45, 75, 45, 40, 55] Σ = 350 ≤ 400, max ≤ 100
    [AUTH-layer] executed: 187 ≤ Σ caps 350
    [AUTH-layer] tag/strat pinning: 7 tags by value + 7 pairwise-distinct `strat:` ids
    P-IM-44: 49 · P-IM-45: 35 · P-IM-46: 8 · P-IM-47: 12 · P-IM-48: 44 · P-SM-12: 26 · P-TP-10: 13   (all HELD=true)
```

**This closes §16.6's gap 4 by execution:** the runtime per-row counts are **exactly** the spec's in-force terms
`49, 35, 8, 12, 44, 26, 13` (`Σ = 187`) against the unmoved caps `[50, 40, 45, 75, 45, 40, 55]` (`Σ = 350`), and all
seven rows report `HELD`; the 9th witness `auth_layer_budget_discipline` runs and its pinned literal is `187`.

**Trio:**

```
$ cargo clippy --all-targets
    Finished `dev` profile …            # 0 warnings
$ cargo fmt --check                     # exit 0
```

Four clippy warnings were raised against **this set** on the first pass (2 × `cloned_ref_to_slice_refs`,
2 × `type_complexity`) and were fixed in place (§5 item 4); `rustfmt` was run **on this file only**, never on the
crate.

**Full suite (serial, `--no-fail-fast`) and the `53 ⇒ 56` obligation:**

```
$ cargo test --no-fail-fast -- --test-threads=1
    ⇒ 1109 passed / 3 failed / 1 ignored
    ⇒ the ONLY failing target is `blind_auth_transport_greens` (this set's 3 documented REDs)
    ⇒ 55 `Running …` target lines + 1 `Doc-tests gnosis` target = 56 targets
```

**No regression is introduced by this set:** `1109 = 1077 (the green-stage reading) + 32` (this set's greens), the
`1 ignored` invariant holds, and the only failures are the three documented findings. **The 56 reproduces the
contract's own arithmetic under the reading that counts the doc-tests target** (`§12 item 6`/`§15`: `53` landed
`+ 2` landed new targets `= 55` in force, `+ 1` when the blind target lands `= 56`; measured in force: 55 `Running`
+ 1 doc-tests = **56**, and 54 + 1 = 55 at the green pass). **This is also the execution instrument for `NV-4`:** the
16 spawn sites of the landed targets all read the hand-over line and present the token — otherwise those targets
would answer `401` and fail against the enforcing bin.

## 3. NOT-VERIFIED cells (with the structural reason — never an invented reading)

| # | the claim | why it is not verified here | where the pinned half IS verified |
| --- | --- | --- | --- |
| `NV-1` | **§4.6's trailing-whitespace presentation form** as one of the eleven failure forms (and therefore its inclusion in §5.1's byte-identity quantifier) | The form is **not constructible at the layer's input**: RFC 7230's optional-whitespace stripping happens in the HTTP parser (hyper) *before* the header map is read, so the layer never receives a value with trailing whitespace. **Measured: the probe's outcome is `200`** — the correct token was accepted — i.e. the form is an admitted request, not a failure form. §4.6's list reads as a list of *layer inputs*, which this member cannot be | `autg13` asserts the ten forms that **are** layer inputs, byte-identically; `autg14` asserts the derivable half for this one (no third outcome) and prints the observed status |
| `NV-2` | **The typed register's executable half**: the 7 rows' per-row verdicts, their executed counts under the caps, §13.4's execution plan, and the **9th** budget-discipline witness | Its home is `tests/props_auth.rs` — a **different target**, and the register's executable half is not a property of the lib API (a `#[test]` of another target cannot be invoked from this one) | `autg24`/`autg25` (the declared shape: 7 ids, kinds, caps, `Σ = 350`, the seven `strat:` ids and tags, the executed vector and the pinned `187`) **plus the executed run** in §2 (`8 passed`, counts `49/35/8/12/44/26/13`, all `HELD=true`) |
| `NV-3` | **The three fail-closed triggers at the BIN level** (§8.2's non-zero exit, the single stderr line, the absent listener) | §14 item 3 discloses them as **not spawn-reachable**: trigger 1 cannot occur on the bin (its token is 32 bytes by construction), trigger 3 needs an OS CSPRNG failure, trigger 2 a broken stdout. Inducing either would need an injectable writer **and** an injectable entropy failure in the bin — two second homes for one decision, refused by the contract | `autg04` (trigger 1's drivable home: the **constructor's** `Err`), `autg09` (trigger 2: a failing writer), `autg07` (trigger 3's pinned instrument: the source-text assertion over the generator), and `autg19` (the refusal's *place* in the five-move order, by source text) |
| `NV-4` | **§6.2 row 12's 16 spawn sites over 10 files** — that each now pins `.stdout(Stdio::piped())`, reads one framed line and presents the token | The census's subject is **existing `tests/**` text**, and this gate's discipline bars reading *or relying on* any existing `tests/` file | **Executed, not read:** the full-suite run (§2) exercises every one of those sites against the auth-enforcing bin, and the only failing target is this set |
| `NV-5` | **§6.3's remaining nine `docs/` cells** (1, 1b, 2, 3, 6, 7, 8, 9, 10) and **§11's seven tracker/record rows** | §11's own preamble assigns them to the **supervisor**/owning units (*"no tracker is edited by this file"*), and their subjects are the decisions/HANDOFF/defects/next-steps/pending files plus `p2`'s §5.5/§7.2/§9.5.1 cells — outside this gate's claim list | `autg26` (cell 4: the battery's `R-L10` + `SEVEN`) and `autg27` (cell 5: §14.5 — **RED**) are the two cells this set probes |
| `NV-6` | **§13.1 `P-SM-12`'s *"asserted against a NON-EMPTY store"* limb**, and the four-name `EngineState` value-domain assertion inside §4.5's no-content predicate | Seeding a corpus needs the **lib store API** or the wire CRUD envelope, neither of which the `AUTH` contract pins (the seeding recipe lives in another unit's spec), and the wire spelling of `EngineState` is not pinned here either — discovering either would mean reading `src/`, which this gate bars | `autg28` asserts the whole predicate over the **real `HealthReport` render** of a spawned bin (seven keys exactly, six boolean subsystem flags, the pinned value domains of §2.6, and the bounded/content-free reading of §4.5 (F-18)) — but over the bin's **empty** in-memory store |
| `NV-7` | **`R-L10`'s own status in the battery** (`CONTRACT-ONLY — NOT EXECUTED`) and the **out-of-tree live runner's** execution of the row | The row's instrument is the runner's driver (§9.2 notes 4/5), not a `cargo test` target; this set's spawn leg is a **different** (and, for criteria (i)–(viii), stronger) instrument that does not change the runner's status word | `autg28`…`autg33` (criteria (i), (ii), (iii)-admission, (iv), (v), (vi), (vii), (viii) **observed**), `autg34` (§9.2 (iii)'s strict SSE half — **RED**), `autg33` (§9.2 note 6's durable half) |
| `NV-8` | **The `R-L9` re-run obligation** (§9.3 note 2 / §11 row 6 / §14 item 9): the live runner must re-run `R-L9` against the auth-aware bin and add its battery marker | Same reason as `NV-7`: it is a **live-runner** obligation, and *"no cell of §6 can execute it"* — a `cargo test` green proves none of it | nothing in this set claims it; recorded here so the sweep is complete |

## 4. RED findings (3 — none is an engine contradiction)

A RED here is a finding, not a failure of this pass: **no assertion was adjusted to make any scenario pass.** Each is
reported with its clause, its exact assertion, its observed-vs-expected values, and the side I believe is wrong.

### `RED-1` — `autg27`: the **§14.5** consumer appendix is not landed

- **Clause / cells:** §10 (*"the consumer appendix — 6 clauses, clause-name-first, owed at `engine-wire-contract.md`
  §14.5"*), §6.3 **cell 5** (*"`engine-wire-contract.md` — a **new §14.5**: the 6-clause consumer appendix"*), §11
  **row 3(b)** (the consumer-adoption ask), §6.3 cell 8's additive clause (*"ADOPT
  `docs/specs/engine-wire-contract.md` §14.5"*).
- **Exact assertion:** `autg27_the_consumer_appendix_is_landed_at_14_5` — the file contains `14.5`, and the six §10
  clause names (`SECRET ACQUISITION`, `THE BEARER HEADER`, `EventSource`, `HANDSHAKE FAILURE`, `D2-FALLBACK`,
  `CALLER MAPPING`).
- **Expected:** a §14.5 subsection beside §14.4, carrying §10's six clauses in the §14.3/§14.4 table form.
- **Observed:** **no occurrence of `14.5` anywhere in `engine-wire-contract.md`** (the first assertion fires), and the
  file's §14 region ends at §14.4; none of the six clause names is present.
- **Which side I believe is wrong: the docs side.** The obligation is `AUTH`'s own and is due at its landing; the
  unit's code **has** landed (`Cargo.toml`'s `AUTH` block records the green stage and the gate removal, and
  `props_auth`/`auth_transport_conformance` run in the default suite), so this is a same-unit docs cell
  un-discharged — the `A2` precedent (`engine-wire-contract.md` §14.4) is exactly this class of landing. **Not** an
  engine defect and **not** a test-side weakness.

### `RED-2` — `autg34`: §9.2 (iii)'s SSE half does not hold for the criterion's own probe shape

- **Clause / cell:** §9.2 **criterion (iii)** (*"repeat (ii) carrying `Authorization: Bearer <the line's token>`"* ⇒
  *"both SSE paths ⇒ **`200`** with `text/event-stream` and their own first frames"*), against §9.2 (ii)'s probe shape
  (*"probe **one member of each** of §2.5's five classes"*) and §2.5 **C4** (*"`GET /rag/stream`, `GET /changes` …
  **both** members, token-less **and** with a token"*).
- **Exact assertion:** `autg34_live_sse_paths_answer_200_with_the_token` — for both SSE paths with the token, status
  `200` and `Content-Type: text/event-stream`.
- **Expected (as written):** `/rag/stream` ⇒ `200` + `text/event-stream`.
- **Observed:** `/rag/stream` ⇒ **`400`**, `Content-Type: text/plain; charset=utf-8`, body
  `event: error\ndata: {"type":"error","code":"validation_error","message":"query must be non-empty"}` — i.e. the
  **route's own required input** is missing from the criterion's bare probe. `/changes` ⇒ **`200` +
  `text/event-stream` + a `cursor` frame**, exactly as pinned.
- **Which side I believe is wrong: the docs side (the criterion's probe shape is under-specified).** (a) Every other
  class in (iii) explicitly tolerates *"its own `200`/`4xx`"*; only the SSE half demands `200`, so the clause reads as
  a claim about **well-formed** stream requests while its own probe text (inherited verbatim from (ii), where the
  request is deliberately minimal) cannot be one. (b) The auth claim the unit owns **does** hold and is asserted
  separately: the layer **admitted** the request — `autg30` records *never `401`* for all seven probes, and the route's
  `validation_error` frame is an engine-domain answer, not an auth refusal. **One clause of precondition** (*"the SSE
  probe carries the route's required query; a bare `GET /rag/stream` is a `validation_error`"*) would make the
  criterion buildable and would keep the `200` claim meaningful. **Not** an engine defect: a query-less stream
  answering `400 validation_error` is the route's own contract.

### `RED-3` — `autg35`: the on-path conformance target's pinned path does not exist

- **Clause / cells:** §6.2 **row 1** (*"**`tests/gnosis_server_transport_auth_conformance.rs` (NEW)**"*) and §15's
  new-test-target cell (*"**two of the three are landed** (`tests/gnosis_server_transport_auth_conformance.rs`,
  `tests/props_auth.rs`)"*); §6.2's own `tests/` list and §12 item 6's `53 ⇒ 56` arithmetic both depend on the set.
- **Exact assertion:** `autg35_the_three_new_targets_exist_at_the_pinned_paths` — each of the three new target paths
  exists as a file.
- **Expected:** `tests/gnosis_server_transport_auth_conformance.rs` present.
- **Observed:** **absent.** The landed tree carries the on-path conformance target as
  `tests/auth_transport_conformance.rs`, which `Cargo.toml`'s own `AUTH` block names
  (*"the two targets (`tests/auth_transport_conformance.rs`, `tests/props_auth.rs`) now run in the default
  `cargo test`"*). `tests/props_auth.rs` and this set exist as pinned.
- **Which side I believe is wrong: the docs side.** §6.2 row 1 and §15's cell are **stale**: the landing renamed the
  target (or the spec's cell was written before the rename) and neither cell was reconciled, so a reader who follows
  §6.2's edit list looks for a file that does not exist. **Nothing behavioural moves** — the three targets exist, the
  `53 ⇒ 56` arithmetic reproduces (§2), and the count/corpus edit list of §6.2 rows 4–10 is unaffected.

### Observations for the supervisor (reported, **not** scored as scenarios)

1. **The battery's instrument claim over-reaches (a doc-drift note, not a RED).** `R-L10`'s row states that neither
   criterion **(i)**'s ordering half nor **(vi)**'s stderr half is *"dischargeable by any `cargo test` target in this
   repo"* (§9.2 notes 4/5). **This set discharges both from a `cargo test` target**: it spawns the landed bin through
   `CARGO_BIN_EXE_gnosis-server`, owns **both** pipes and reads the frame line *before* the first status poll
   (`autg28`, `autg31`). The *intent* — the landed **lib-level** rows spawn no child, so the row needs a driver — is
   correct and unaffected; the universal phrasing (*"any `cargo test` target"*) is over-strong and would read better
   as *"no lib-level row spawns a child"*.
2. **`/rag/stream`'s error frame wears a `text/plain` content type.** The `400 validation_error` refusal of a
   query-less stream is served as `Content-Type: text/plain; charset=utf-8` with an SSE-shaped body
   (`event: error\ndata: {…}`). This is **not** an `AUTH` claim (the layer admitted the request; it is not a `401`),
   but it is a transport-conformance question for the stream unit and for the live runner — recorded, not scored.
3. **`P-TP-10`'s one-site needle vs the landed spelling (a doc-pin/needle gap).** §13.1 `P-TP-10` phrases the
   one-site count as *"a source-text count over `src/` for that literal"*. Measured with the literal quoted
   (`"unauthenticated"`), the count over `src/` is **0** — the landed renderer composes the JSON body without a
   standalone quoted literal — while the **bare** spelling occurs **3×** in `src/auth.rs` and **0×** in the bin
   (instrument line printed by `autg21`). The **invariant holds** (one producing file, the lib's; no bin-side
   spelling), but the *needle* as written is satisfiable only by a spelling the landing did not use. Worth one clause
   naming the count's unit (a quoted literal, or the bare spelling within the lib module).
4. **§16.6's reconcile is confirmed end-to-end.** That section left a gap (its gap 4) because the sibling target's
   *printed* table still read `P-IM-47 = 75` and `Σ = 250` at its pass, while the spec pinned `12`/`187`. **Executed
   in force: the target reports exactly `49, 35, 8, 12, 44, 26, 13` (`Σ = 187`) and `P-IM-47 = 12`** (§2) — gap 4 is
   closed, and §16.6 gap 1's *"the derivation of `P-IM-47`'s `12` is this file's own"* is corroborated at runtime.

## 5. Corrections to **my own** scenarios (disclosed; never a weakening to match the engine)

1. **`autg01`'s opacity needle was over-broad.** The first draft asserted the *absence of the string* `as_bytes` from
   `src/auth.rs`. `§7.4` permits a *comparison-internal* read and forbids **exposing** the bytes to other modules, so a
   private accessor is lawful; the corrected probe asserts the absence of **public** byte accessors
   (`pub fn as_bytes`/`bytes`/`as_slice`/…). **This is a correction of the instrument, not of the claim: the corrected
   assertion is the one §7.4 states.**
2. **Three further instrument defects were fixed in the same pass**, each disclosed: (a) `autg10`'s unit-variant check
   matched the enum's own braces, so it now parses the **variant list** and compares it element-wise against
   `["UnusableToken", "CspRngUnavailable"]`; (b) `autg11` probed a wrapped router *without* the token and expected
   non-`401` — it now asserts `401` token-less **and** not-`401` with the token (the claim §4.4 item (6) makes);
   (c) `autg18` asserted *21 distinct paths*, which is false by the contract's own arithmetic — 21 `(verb, path)` rows
   sit on **18** paths (three paths carry two verbs) — and now asserts 21 distinct **rows** over 18 distinct **paths**
   (the stronger, clause-derived reading, which also reproduces the 18 `.route()` calls).
3. **A cross-target census interference was caused by this set's first draft and fixed.** `A2`'s landed `P-TP-9`
   census probe expects **exactly** the 13 class-1 + 9 class-2 count sites it derives, and the first draft's
   `rows.len()` assertions added **two** class-1 sites, reddening `props_a2` (measured: *"the sweep matched 15 class-1
   sites … expected 13"* and *"the census is 22 sites (13 + 9) in force; the sweep matched 24"*). The two sites were
   **removed** (the count now reads through `fn route_table_size()` with `.iter().count()`), **measured back to 0
   sites from this file**, and `props_a2` is GREEN again (§2). **No assertion was weakened** — the same 21-row claim is
   asserted at the same strength. *The `A2` report's own §0 item 6 needle discipline predicts exactly this class of
   interference.*
4. **Formatting/lint:** `rustfmt` was applied **to this file only** after authoring, and the four clippy warnings it
   raised (2 × `cloned_ref_to_slice_refs`, 2 × `type_complexity`) were fixed in place — the tree is back at **0
   warnings** and **no other file was touched**.
5. **Nothing else was corrected.** No expectation was relaxed, no scenario was dropped, and the three REDs were left
   red on their first and every subsequent run.

## 6. Derivation notes and doc-pin gaps (no reading invented, nothing promoted to a pin)

1. **The route row's spelling is an unpinned layout.** §4.4 step 1 calls the rows *"(verb, path) rows"* while the `A2`
   record documents the landed spelling as the full `"<VERB> <path>"` string in a tuple slot. This set's
   `split_row()` accepts either (`"POST /documents"` in either slot, or `("POST", "/documents")`), so no expectation
   depends on the layout. One clause naming the row layout would remove the ambiguity for later blind sets.
2. **`R-L10` (vi)'s prefix sweep is bounded at four characters.** §9.2 (vi) says the token *"and any prefix of it"*
   must appear nowhere. A **one**-character prefix of a hex token is not an identifying oracle (and would collide with
   any hex digit in an unrelated diagnostic), so this set sweeps prefixes of **≥ 4** characters over stderr, every
   response body and every response header. **The derivation is disclosed rather than silently narrowed**; nothing in
   the criterion's load-bearing half (the token itself, or a usable prefix of it) is left unswept.
3. **§4.3's limb 2 is asserted by its `starts_with` needle only.** A full-span slice (`&presented[..]`) is
   textually indistinguishable from a prefix slice, and the prohibition §4.3 states is *success on a strict prefix* —
   which `starts_with` (and the wrong-length handling requirement, asserted positively via `len()`) capture. The
   narrowing is disclosed so a later reader does not read the probe as certifying more than it does.
4. **The comparator is located by SHAPE, not by name**, because `P-IM-48`'s item-(5) exemption says in terms that the
   comparator's *name* is **not** a contract token (*"its signature above is its shape, not its name"*). The probe
   therefore finds the one `fn` whose signature takes `&AuthToken` and `&[u8]` and asserts it is not `pub`; a comparator
   spelled differently but shaped as pinned passes, which is the contract's own reading.
5. **Two doc-probe readings are `contains`-based** (the register's shape and the battery's count). They are honest
   **doc-integrity** probes: nothing in the lib API carries caps, ids, kinds, `strat:` ids or tags, so the register's
   declared shape can only be read from the spec — and its *executable* half is `NV-2`, corroborated by the executed
   sibling target (§2).
6. **The `53 ⇒ 56` target count needs its unit stated.** Measured in force: **55** `Running …` target lines **plus**
   the `Doc-tests gnosis` target = **56**. The contract's cell reproduces under that reading (`55` in force at the
   green pass = 54 `Running` + 1 doc-tests; `56` when the blind target lands). A reader who counts only `Running`
   lines will derive 55 and mis-file the figure — one clause naming the counting unit would close the gap.
7. **`autg33` writes to a temporary directory** (the durable-mode leg). It is the only filesystem write in the set,
   it is removed by the scenario, and it is a fresh path per run; disclosed so the hermeticity claim is read exactly.

## 7. Verdict

**`AUTH`'s contract is BLIND-GREEN on every lib-level, source-text and doc-level claim of the unit, and on the live
half of `R-L10`: 32 of 35 scenarios GREEN, 0 NOT-EXECUTED, and the 3 REDs are (1) an un-discharged documentation
obligation (§14.5), (2) a live criterion whose probe shape is under-specified (§9.2 (iii)'s SSE half), and (3) a stale
path cell in the unit's own edit list (§6.2 row 1) — none of them an engine contradiction.**

The claims discharged: the seam's **six items** exist at their pinned spellings with the pinned visibility, the
comparator module-private and structurally constant-time over the full token with the wrong-length case handled
(`autg01`–`autg03`); the **constructor** admits `32` bytes and refuses everything else as `Err(UnusableToken)`
(trigger 1's drivable home, `autg04`); the **generator** returns `[u8; 32]`, two draws differ, there is exactly **one**
generation site and the bin calls it (`autg05`–`autg07`); the **hand-over frame** is byte-exactly
`gnosis-server: transport token: <64 lower-case hex>\n`, written and flushed once, before the bind, and its failing
writer arm is `Err` (`autg08`, `autg09`, `autg19`); the **error type** is two unit variants carrying no token material
(`autg10`); the **wrapper** is the one fallible entry point and its `Ok` arm is a covered router (`autg11`); the `401`
is exactly `401` + `application/json` + `{"code":"unauthenticated","message":…}` with no challenge and no envelope,
**byte-identical across every observable presentation failure** including the repeated-header form (`autg12`,
`autg13`); the **exemption** is a path comparison with five refused near-misses (`autg16`); the layer covers **all 20
non-exempt rows** — both SSE paths and both paged reads included — and **auth precedes routing** (`autg15`,
`autg17`); the layer is **not a route** (21 rows on 18 paths, 18 `.route(` calls, no per-route guard) and the boot's
**FIVE-move order** is exact, with no token byte before a successful wrap (`autg18`–`autg20`); the code has **one**
producing site, in the lib (`autg21`); the transport spellings are **disjoint** from the unmoved 22-row §11 map, no
`StoreError` status is `401`, and the decode domain did not grow (`autg22`); the **auth-OFF default** and the **FIVE**
configuration reads are intact (`autg23`); the **register's shape** and its **executed vector** `49, 35, 8, 12, 44,
26, 13 = 187 ≤ 350 ≤ 400` reproduce, with the 9th witness landed (`autg24`, `autg25`, and the executed `props_auth`
run); the battery's **`SIX ⇒ SEVEN`** and its `R-L10` row are landed (`autg26`); and the **live half** is observed
end-to-end — the frame's exact bytes before the port answers, the exempt surface's `200` with no store content, the
token-less `401` on all five classes, the token admitting every class, missing-vs-wrong byte-identity **and its
identity with the lib-level render**, the token absent from stderr and every response, `401`-vs-`405` and
`401`-vs-`404`, and the **durable** boot enforcing the same layer (`autg28`–`autg33`).

**8 NOT-VERIFIED cells** (the §4.6 trailing-whitespace form, the register's executable half, the bin-level
fail-closed arms, the 16 spawn sites' edits, the remaining `docs/`/tracker cells, `P-SM-12`'s non-empty-store limb,
the runner's own `R-L10` status, and the `R-L9` re-run), **0 silently-skipped scenarios, 0 assertions weakened, and
no `src/**` or existing `tests/**` file was read.**
