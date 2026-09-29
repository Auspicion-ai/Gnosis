# `SSE-RESPONSE-SURFACE` — the `/rag/stream` SSE media-type drift closure — **BLIND-GREENS report** (gate 5, DOCUMENTATION-DERIVED)

- **Unit:** **`SSE-RESPONSE-SURFACE`** — the two-arm, one-handler implementation-vs-pin drift closure on
  `GET /rag/stream`: the **success** arm (a bare `(StatusCode::OK, body)` with no media type) and the
  **pre-stream `StoreError`** arm (a `String` body ⇒ `text/plain; charset=utf-8`) brought into agreement
  with the already-pinned `Content-Type: text/event-stream` (exactly, no `charset`).
- **Contract used (docs ONLY):** `docs/specs/sse-response-surface.md` (§0 what the unit is, §1 what it
  owns and refuses, §2 the measured ground truth, §3 the pinned authority, §4.1–§4.10 the clause-register
  contract, §5.1 the typed register, §7.1 the two spawn cells, §7.2 the two instrument traps, §7.4 the
  per-cell assertion semantics, §7.5 the copied instruments, §8.1 the bin sweeps, §10 the non-goals,
  §11 the layer statement, §14 the derivation list), plus the clauses it derives from:
  `docs/specs/p2-gnosis-server.md` **§5.4's F-2 pin** (`:1486-1490`), **§5.4's fail-state rendering**
  (`:1459-1466`), **§5.4's `mode`/`query` tables** (`:999-1001`, `:1147`, `:1452`), **§5.4's `topK`
  reading** (`:1556`), and **§10's `GET /rag/stream` route row** (`:4598`);
  `docs/specs/engine-wire-contract.md` **§4.4's media-type clause** (`:411-415`); and
  `docs/specs/engine-transport-auth-spec.md` **§10 clauses 1–3** (the hand-over line, the Bearer header,
  and the SSE paths' header requirement — how the SSE paths are reached at all).
- **Gate:** **5 — blind-greens.** Artifact #1 is this file; artifact #2 is the executable set
  `tests/blind_sse_response_surface_doc_greens.rs`. **Both were authored and the set was executed by the
  same pass, and the set is DOCUMENTATION-DERIVED** (§0 states what was and was not read).
- **Gate-9 fix pass (2026-09-27) — ONE REGRESSION FOUND, CAUSE IDENTIFIED, CELL REPAIRED: see §8.** The
  gate-7 proofreader rewrite of the contract moved the doc's byte layout, and `SSW-18` — a **doc-text**
  assertion by design — had pinned the authorities by absolute spelling, so it reddened **by drift alone**.
  The repaired cell asserts the same intent **clause-anchored**; the set is back to **18/18 GREEN** with the
  falsifiability re-demonstrated by four mutations (§8). No engine behaviour changed and no expectation was
  weakened. **This section is additive to the gate-5 record above, which is kept verbatim.**
- **Layer (RCA-12), stated at the head:** the observable is **one HTTP response head of a spawned
  `[[bin]]`** — the **assembled / renderer layer** — plus one **source-text shape witness** (which proves
  shape, never behaviour). No row here is an envelope/pure-layer green, no row is an app-level claim, and
  this repo is a **headless backend with no MCP and no GUI surface** (`AGENTS.md` D4), so **nothing in
  this report may be read as "the app works"**; the reading is *"the assembled bin's head matches the
  text the pin already fixed"* (§11.1's `[x]`-discipline clause, in kind).
- **Date:** 2026-09-27. **Result: 18 scenarios — 18 GREEN / 0 RED / 0 NOT-EXECUTED**, plus **8
  documented NOT-VERIFIED cells** (§4), none of them counted in the 18.
- **No RED was found.** Every documented behaviour this set could observe on the live bin held,
  byte-for-byte, on the first and every subsequent run. **The two `mode`/`query`-scope re-derivations of
  §5 are the pass's own instrument corrections — disclosed, not scored against the engine** — and no
  scenario was weakened, dropped or relaxed to reach the greens.

## 0. The blind rule — statement of method (what was and was not read)

1. **No `src/` file was read to decide what to assert.** Every expectation in the table is traceable to a
   documentation cell, and each `#[test]` carries its own clause citation in its doc comment. Nothing was
   copied from the unit's other targets: `tests/blind_sse_response_surface_greens.rs`,
   `tests/props_sse_response_surface.rs` and every `archive/reviews/**` record for this unit were
   **not opened at all**.
2. **The instruments were COPIED, not imported**, exactly as §7.5's ownership table requires (each
   `tests/*.rs` file is its own crate): the single-value header reader (§7.5 row 1 — one entry per header
   LINE, so a duplicate `content-type` is observable), the chunked de-framer (§7.5 row 2), the comment
   stripper (§7.5 row 3, from `tests/blind_auth_transport_greens.rs:113-134`), the hermetic Ollama stub
   with its embed-call counter, and the spawn helper — the last two copied from the shape §7.1/§7.5 cite
   (`tests/blind_u6_vector_index_freshness_greens.rs`) and re-implemented in this target's own blocking
   form. The two permitted source targets were read **for their helpers only** (§7.1: *"the helper is
   module-private, so it is COPIED, not imported — a small, disclosed duplication"*).
3. **The one non-doc input is the built bin itself, and only for the two source-text SHAPE rows**
   (`ssw12`/`ssw13`/`ssw14`), which §14 item 4 and §7.4's last row assign to this target. Those rows read
   `src/bin/gnosis_server.rs`'s **text** to check the shape the contract pins (the arms' heading
   constructions and the router's absence of one). **No such row decided a behavioural expectation**, and
   **no behavioural expectation was inferred from the bin's source.**
4. **Disclosed `src/` reads made in the terminal while deriving** (both are cited by the contract, and
   neither added, weakened or dropped a scenario): (a) `src/wire/sse.rs`'s module doc header, to confirm
   the three frame labels and the `event: <type>\ndata: <json>\n\n` framing that §4.4 term 2 cites;
   (b) the doc-pinned validation-message wording of §4.4 term 2 (`"query must be non-empty"`,
   `"topK must be in 1..=50"`), which §4.4 prints verbatim and which this set needs to write the
   constructible frame equality. **No `src/` read contributed a status, a frame sequence, a media type or
   an expectation this report did not already hold from a clause.**
5. **Hermetic and deterministic.** Every spawn removes the three provider forms and
   `GNOSIS_SERVER_STORE_PATH` from the inherited environment before applying its own; the success path's
   stub is a loopback thread answering `/api/tags` immediately; no ambient store, no real provider, no
   network, no wall-clock assertion. The whole set is `#[test]` (blocking TCP, no async runtime) and runs
   identically serially and in parallel.
6. **The two §7.2 instrument traps are honoured.** **No** `.len()`-shaped route/endpoint count site is
   added (the `props_a2` census reads an unchanged `22 = 13 + 9` in the full suite — §2), and **no** new
   configuration read was added to the bin (the bin still carries **4** `std::env::var(` sites, **0**
   `var_os`/`env!`/`option_env!` and **1** `args()` — re-derived from the bin's text by this pass, never
   asserted by this set: that is `props_auth`'s row, not this one, §4 `NV-8`). This target's own
   environment use is `env!("CARGO_BIN_EXE_gnosis-server")`, `env!("CARGO_MANIFEST_DIR")` and the child's
   `std::env::temp_dir()` path. **No live-battery row is added** (§1.2 row 3), **no `HEAD` cell** is added
   (§4.3.1), and **no rejection probe for `P-2`** is written (§9.3).

## 1. Scenario table

Notation: every "observed" cell is the byte-level reading of a real response head/body from the **spawned
bin** on a real ephemeral loopback port. `CT` abbreviates the `content-type` field reading, which is
always read as **(value, field count)** — a duplicate pair fails the count term even when one value
matches.

| # | id | the doc cell | probe (exact request, with the boot token) | expectation (pinned) | observed | verdict |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `SSW-01` | §4.1 `C-1` term 1–3 + the S-1 row (§4.1's probe table); §4.4 term 2's PRINTED payload; §5.1 `P-IM-49`; §7.4's `200` cell | **Cell 1** (stub spawn, `/api/tags` immediate ⇒ `state:"Ready"`, embed leg 600 ms vs the 150 ms bound): `GET /rag/stream?query=hello&mode=flat` (`topK` ABSENT) | `200`; CT **equals `text/event-stream`, exactly once**; the de-chunked body is **exactly two frames in order** — frame 1 `equals` the frame of the printed `RagResult` (`{"query":"hello","results":[],"engine":"gnosis","citations":[],"trace":{"Flat":{"mode":"Flat","engine":"gnosis","top_k":10,"source":"Local"}},"blocked_by":null}`), frame 2 the `done` frame; and the S-1 probe makes **no** `embed` call (`embed_calls() == 0`, absolute) | `200`; CT **`text/event-stream`, count 1**; both frame strings **byte-identical** to the constructed equality (incl. key order and `"blocked_by":null` present-last); `embed_calls()` **0** after the probe (baseline 0) | **GREEN** |
| 2 | `SSW-02` | §4.1's S-2 row + §4.4 term 2's S-2 bullet; §5.1 `P-IM-49`; §7.4's `200` cell | **same spawn**: `GET /rag/stream?query=hello&mode=vector` (`topK` ABSENT) | `200` (the `Err` is framed **inside the open stream**, never the pre-stream arm); CT exactly once; **exactly `[error, done]`** with frame 1's `code == "embedding_unavailable"`; and the S-2 reading `embed_calls() ≥ 1` | `200`; CT count 1; `event: error\ndata: {"type":"error","code":"embedding_unavailable","message":"embedding provider unreachable"}\n\n` then `event: done\ndata: {"type":"done"}\n\n`; `embed_calls()` **1** | **GREEN** |
| 3 | `SSW-03` | §4.2 `C-2` term 1–3 + the `F-1` row; §4.4 term 2's per-probe `StoreError`; §7.4's third cell; §14 item 2 (*"the F-1 `503` cell is NOT optional"*) | **Cell 2** (provider-free spawn ⇒ non-`Ready`): `GET /rag/stream?query=hello` (`mode` ABSENT) | `503`; CT **equals `text/event-stream`** exactly once; the body **equals** `encode_event(&RagChunk::Error(StoreError::EngineUnavailable))` — one `error` frame, `code == "engine_unavailable"` | `503`; CT `text/event-stream`, count 1; body `event: error\ndata: {"type":"error","code":"engine_unavailable","message":"engine is not ready"}\n\n`; the frame equality holds (the spec pins only the `code` and defers `message` to the variant's own `Display`, §4.2 term 3 / §4.4 term 2) | **GREEN** |
| 4 | `SSW-04` | §4.2 `F-2` row; §4.4 term 2's `StoreError::ValidationError("query must be non-empty")`; §7.4's fourth cell | `GET /rag/stream` **bare** (no `query` param) | `400`; CT exactly once; one `error` frame; `code == "validation_error"`; the body equals the pinned `ValidationError` frame equality | `400`; CT `text/event-stream`, count 1; `event: error\ndata: {"type":"error","code":"validation_error","message":"query must be non-empty"}\n\n` — **byte-identical** to the constructed equality | **GREEN** |
| 5 | `SSW-05` | §4.2 `F-3` row; §4.4 term 2's `StoreError::ValidationError("topK must be in 1..=50")` | `GET /rag/stream?query=hello&topK=0` | `400`; CT exactly once; one `error` frame; the pinned equality | `400`; CT count 1; `…"code":"validation_error","message":"topK must be in 1..=50"…` — byte-identical to the constructed equality | **GREEN** |
| 6 | `SSW-06` | §4.2's `F-4m` row; §4.3 row 1; §4.4 term 2's F-4m bullet; §7.4's second cell; §14 item 2 | `GET /rag/stream?query=hello&mode=bogus` (driven on cell **2** for REUSE, §7.1) | `400` (**not** `503`, **not** `200` — the mode gate precedes the readiness gate, §4.8); CT exactly once; exactly one `error` frame, `code == "validation_error"`, equal to the constructible equality for `ValidationError("mode must be flat, graph, vector, or hybrid (got \"bogus\")")` | `400`; CT `text/event-stream`, count 1; `event: error\ndata: {"type":"error","code":"validation_error","message":"mode must be flat, graph, vector, or hybrid (got \"bogus\")"}\n\n` — byte-identical to the constructed equality. *(This is the doc's own **preserved-GREEN** regression guard, GREEN before and after the unit's code, and the only wire witness of the head §4.6 alternative 2 MOVES.)* | **GREEN** |
| 7 | `SSW-07` | §4.3 row 4; §7.4's token-less cell (the **exact-value** assertion); `engine-transport-auth-spec.md` §10 clauses 2–3 | `GET /rag/stream?query=hello` **and** `GET /changes` with **NO** `Authorization` header | `401`; CT **equals `application/json`**, exactly once; **no** `data:` in the body | both: `401`; CT `application/json`, count 1; bodies `{"code":"unauthenticated","message":"the transport token was not accepted"}` — **no** frame, **no** SSE media type | **GREEN** |
| 8 | `SSW-08` | §4.3 row 6; §7.4's `/changes` negative-control row (its request shape is PINNED: token, **no** query string) | `GET /changes` with the token and no query | `200`; CT **equals `text/event-stream`** exactly once; the body's **first frame is the cursor frame** (so the reading cannot be satisfied by the pre-head refusal arm) | `200`; CT `text/event-stream`, count 1; body `event: cursor\ndata: {"type":"cursor","cursor":"0"}\n\n` (cursor-first; on this empty store the feed then holds and is closed by the driver's own socket timeout, §7.4's harness note) | **GREEN** |
| 9 | `SSW-09` | `p2` §5.4's token table + its "absent ⇒ default" reading; §4.8's graph bullet | **Cell 1**: `mode=flat`, `mode=hybrid`, `mode=graph`, `mode=vector`, and `mode` ABSENT, all with `query=hello` | every member token is accepted (never a token refusal) and **every** response carries the pinned media type whatever its status | `flat`/`hybrid`/`graph`/absent: `200` + CT count 1; `vector`: `200` + CT count 1 with the framed `embedding_unavailable` error (the same spawn's S-2 shape); **no response was a `400`** | **GREEN** |
| 10 | `SSW-10` | §4.2's F-4m row + §7.4's second cell (**SPAWN-INDEPENDENT**; the cell is driven on cell 2 for REUSE, not requirement) | **Cell 1** (READY spawn): `GET /rag/stream?query=hello&mode=bogus` | the identical `400` + CT `text/event-stream` exactly once + one `validation_error` frame the provider-free spawn produced | `400`; CT count 1; the same frame bytes as `SSW-06` | **GREEN** |
| 11 | `SSW-11` | §4.2 `F-2`; §4.8's precedence bullet (`validate_rag_options` precedes the readiness gate) | **Cell 1**: bare `/rag/stream`; `?query=&mode=graph`; `?query=%20`; and `?query=5` | the empty-query shapes read `400 validation_error` **even on a READY engine** (never `503`, never `200`); and — see §5's re-derivation — the numeric-looking param is TEXT on this surface | all three empty-query shapes: `400` + CT count 1 + one `validation_error` frame; `?query=5`: **`200`** + CT count 1 + `[result, done]` with the result echoing `"query":"5"` | **GREEN** |
| 12 | `SSW-12` | §0/§1's statement of the fix (the success arm gains the pinned media type via the builder idiom); §4.1's heading-construction rule (builder `.header(…)` argument **or** tuple `CONTENT_TYPE` entry); §4.6 | **source-text (shape)**: the `Ok(stream)` arm's own region in `src/bin/gnosis_server.rs` | the arm's region carries the pinned literal **in its heading construction's `CONTENT_TYPE` slot**, and a sibling `let _pin = "text/event-stream";` that heads nothing **fails** the same test (the counter-control) | the arm region carries `.header(header::CONTENT_TYPE, "text/event-stream")` in its response-producing expression; the sibling-literal fixture fails the heading test | **GREEN** |
| 13 | `SSW-13` | §0 (*"rendered through the route's own frame renderer"*); §4.6's helper decision; §5.1 limb 2 item 3 (*"the name-prefix half alone satisfies nothing … each `sse_` name is resolved AT MOST ONCE"*); §5.1 limb 3 (the router carries none) | **source-text (shape)**: the `Err(e)` arm's region; the renderer it reaches, resolved by name to its fn item; and the `fn router(` item region | the arm reaches an `sse_`-prefixed renderer; that renderer resolves (at most once per name, visited-set) to a tail expression **binding the pinned literal**; and the `fn router(` region carries **no** SSE literal | the arm is `Err(e) => return sse_decode_error_response(e)`, whose `Validation` arm calls `sse_frame_response(status, frame)`, whose own tail expression carries `[(header::CONTENT_TYPE, "text/event-stream")]` — the chain walk reaches the binding; the router region carries no literal | **GREEN** |
| 14 | `SSW-14` | §4.5 items 1–4 (§4.5 item 4's region rule: this arm is **BRACE-LESS** ⇒ *the arm's own expression text*); §7.4's last row (positive form + absence + counter-control) | **source-text (shape)**: the `QueryDecodeError::Transport(e) => …` arm's region | (a) the region contains `decode_error_response(&e)`; (b) it carries **no** `text/event-stream` literal; (c) a comment-only literal or an own-head body **FAILS** (a) | region resolves to `QueryDecodeError::Transport(e) => decode_error_response(&e)` (**brace-less**, so the sibling `Validation` arm's literal is not swallowed); (a)+(b)+(c) all hold | **GREEN** |
| 15 | `SSW-15` | §4.2's `F-4n` row; §4.8's precedence bullet (`validate_rag_options` precedes the mode-specific gate) | **Cell 2**: `GET /rag/stream?query=&mode=graph` | `400 validation_error` — **not** `F-4`'s `200` (the empty query wins and the `Graph` skip is never reached) | `400`; CT count 1; `query must be non-empty` | **GREEN** |
| 16 | `SSW-16` | §4.2's `F-5` row (the other 20 §11 rows are UNREACHABLE from this route) + `F-6` (the `500` fallback is defensive only); §4.8's "only two reachable" bullet; `p2` §5.4's token table (any ASCII casing is a member) | **Cell 2**: `mode=FLaT`; `mode=bm25`; `topK=50`; `mode=graph` | a case-variant member is **never** a token refusal; an out-of-set token **is** a `400`; the `1..=50` bound's upper edge is **in** range; and **no** probe may return `502`, a `500`, or carry `embedding_unavailable`/`vector_index_unavailable` | `mode=FLaT` ⇒ `503` + CT count 1; `mode=bm25` ⇒ `400` + one `validation_error` frame (the message names `bm25`); `topK=50` ⇒ `503` + CT count 1; `mode=graph` ⇒ `200` + CT count 1 (the readiness gate skipped, §4.8); **no `502`, no `500`, neither unreachable code appeared** | **GREEN** |
| 17 | `SSW-17` | §4.3.1 (**the `HEAD` non-goal**: *"What is NOT asserted by this unit … (a) that a `HEAD /rag/stream` probe returns the pinned media type; (b) that the handler … runs at all on a `HEAD`"*); §1.2 row 7; §10 item 7 | **record only** (no term): a `HEAD /rag/stream?query=hello` probe with the token, on cell 2 | **no assertion of this unit's is made about the head** — the row exists so the omission is auditable, and only that *an* HTTP status line comes back is recorded | the probe answers `503` with `content-type: text/event-stream` (count 1) and an empty body — **recorded, NOT SCORED**: §4.3.1 forbids the claim, so this row asserts nothing of it | **GREEN** (as a non-cell record) |
| 18 | `SSW-18` | §3.1 (the pin's three homes) + §4.4's freeze list (the `P-SM-4` e2e cells' status-and-body assertions carry no header claim) | **doc-layer probe**: `p2-gnosis-server.md`, `engine-wire-contract.md`, `sse-response-surface.md` | the pin's verbatim text is in force in all three homes (`p2` §5.4's F-2 bullet, the wire contract §4.4, and `p2` §10's route-table `every` clause), and the unit contract's §3.1 still names the pin's file authorities — each **clause-anchored**, not byte-anchored | the three verbatim occurrences hold (whitespace-squished, so a re-flow is not a content change); then the probe **locates §3.1 by its own heading text** (`### 3.1 `, up to the next `###`), locates each of its three numbered homes **by its own `1.`/`2.`/`3.` clause marker within that region**, and requires each home to name its authority path with a `:line` or `:line-line` coordinate of its own — today `p2-gnosis-server.md:1486-1490`, `engine-wire-contract.md:411-415`, `p2-gnosis-server.md:4598`. **No absolute line number and no byte window is asserted**, so a `[PL-COORD]` re-derivation cannot red the cell, while the removal of an authority (or its demotion to a bare path, or to a sub-path of another file) still **FAILS**, naming the clause and the authority | **GREEN** (mechanism re-derived at the gate-9 trio, §8 below) |

**Totals: 18 scenarios — 18 GREEN / 0 RED / 0 NOT-EXECUTED**, plus the **8** NOT-VERIFIED cells of §4
(none counted in the 18).

### Layer statement (which rows run where — so nothing is credited twice)

- **14 wire rows on two spawned bins** — `SSW-01`…`SSW-11`, `SSW-15`, `SSW-16` and the `SSW-17` record:
  **cell 1** (the hermetic Ollama stub + the 150 ms embed bound) drives the READY states; **cell 2** (the
  same helper with no provider variable applied) drives the pre-stream states. Each row reads the raw
  response head and the de-chunked body over a plain `std::net::TcpStream`.
- **3 source-text SHAPE rows** — `SSW-12`, `SSW-13`, `SSW-14`: they read `src/bin/gnosis_server.rs`'s
  text for the construction shape the contract pins. **They prove shape, never behaviour**, and they are
  the only rows in this set that touch `src/`.
- **1 doc-layer row** — `SSW-18` (the pin's own text). It is a **doc-integrity** probe, not an engine
  behavioural green.
- **Not this set's**: the register rows' own live halves (`P-IM-49`/`P-SM-13`/`P-TP-11` and the 4th
  budget witness) belong to the property target, and the live battery rows `R-L4`/`R-L9`/`R-L10` are
  other units' — no row of this set is a battery row (§1.2 row 3; §7.1's home argument).

## 2. Run evidence

**The set (18 tests, `--test-threads=1`):**

```
running 18 tests
test ssw01_s1_success_arm_carries_the_pinned_media_type_and_the_result_then_done_frames ... ok
test ssw02_s2_success_arm_frames_the_embedding_failure_under_a_200 ... ok
test ssw03_f1_not_ready_engine_is_503_engine_unavailable_with_the_pinned_media_type ... ok
test ssw04_f2_bare_route_is_400_validation_error_with_the_pinned_media_type ... ok
test ssw05_f3_topk_below_the_range_is_400_validation_error ... ok
test ssw06_f4m_unrecognized_mode_token_is_400_validation_error ... ok
test ssw07_token_less_stream_request_is_401_application_json_and_never_a_frame ... ok
test ssw08_changes_still_answers_the_pinned_media_type_with_a_cursor_first_frame ... ok
test ssw09_member_mode_tokens_are_never_token_refusals_and_always_carry_the_media_type ... ok
test ssw10_the_mode_400_cell_is_spawn_independent ... ok
test ssw11_empty_query_shapes_are_400_on_a_ready_engine_and_never_503 ... ok
test ssw12_the_success_arm_has_a_heading_construction_carrying_the_pinned_media_type ... ok
test ssw13_the_pre_stream_arm_reaches_the_route_local_renderer_and_the_router_adds_none ... ok
test ssw14_the_transport_arm_stays_the_json_renderer_and_carries_no_sse_literal ... ok
test ssw15_f4n_empty_query_beats_the_graph_mode_skip ... ok
test ssw16_no_unreachable_wire_status_appears_on_this_route ... ok
test ssw17_head_is_a_documented_non_cell_recorded_but_unasserted ... ok
test ssw18_the_pin_is_in_force_in_its_three_documented_homes ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.74s
```

**Raw head/body readings (a second, independent instrument: the same bin spawned by this pass's own
evidence runner, read with `curl -i --max-time 3` on real ephemeral ports — kept so a reviewer can check
the byte claims of §1 without a `cargo` run):**

```
=== hermetic stub spawn (GNOSIS_SERVER_OLLAMA_URL=<stub>, GNOSIS_SERVER_OLLAMA_TIMEOUT_MS=150) ===
GET /engine/status -> 200 {"state":"Ready", … "subsystems":{…,"vector":true,"embedding":true,…},
                              "durability":"in-memory"}
embed calls after boot: 0

GET /rag/stream?query=hello&mode=flat         -> 200  content-type: text/event-stream (1 field)
    transfer-encoding: chunked | connection: close
    event: result\ndata: {"type":"result","result":{"query":"hello","results":[],"engine":"gnosis",
      "citations":[],"trace":{"Flat":{"mode":"Flat","engine":"gnosis","top_k":10,"source":"Local"}},
      "blocked_by":null}}\n\nevent: done\ndata: {"type":"done"}\n\n
embed calls after S-1: 0
GET /rag/stream?query=hello&mode=vector       -> 200  text/event-stream (1 field)
    event: error\ndata: {"type":"error","code":"embedding_unavailable",
      "message":"embedding provider unreachable"}\n\nevent: done\ndata: {"type":"done"}\n\n
embed calls after S-2: 1
GET /rag/stream?query=hello&mode=hybrid       -> 200  text/event-stream (1 field)  [result, done]
GET /rag/stream?query=hello&mode=graph        -> 200  text/event-stream (1 field)  [result, done]
GET /rag/stream?query=hello&mode=bogus        -> 400  text/event-stream (1 field)
    content-length: 135
    event: error\ndata: {"type":"error","code":"validation_error",
      "message":"mode must be flat, graph, vector, or hybrid (got \"bogus\")"}\n\n
GET /rag/stream?query=hello&mode=FLaT         -> 200  text/event-stream (1 field)  [result, done]
GET /rag/stream?query=5                       -> 200  text/event-stream (1 field)  [result, done]

=== provider-free spawn ===
GET /rag/stream?query=hello                   -> 503  text/event-stream (1 field)  content-length: 97
    event: error\ndata: {"type":"error","code":"engine_unavailable",
      "message":"engine is not ready"}\n\n
GET /rag/stream                               -> 400  text/event-stream (1 field)  content-length: 99
    event: error\ndata: {"type":"error","code":"validation_error",
      "message":"query must be non-empty"}\n\n
GET /rag/stream?query=hello&topK=0            -> 400  text/event-stream (1 field)  content-length: 98
    event: error\ndata: {"type":"error","code":"validation_error",
      "message":"topK must be in 1..=50"}\n\n
GET /rag/stream?query=hello&topK=50           -> 503  text/event-stream (1 field)  [engine_unavailable]
GET /rag/stream?query=&mode=graph             -> 400  text/event-stream (1 field)  [query must be non-empty]
GET /rag/stream?query=hello&mode=bogus        -> 400  text/event-stream (1 field)  [mode … (got "bogus")]
GET /rag/stream?query=hello&mode=bm25         -> 400  text/event-stream (1 field)  [mode … (got "bm25")]
GET /rag/stream?query=hello&mode=graph        -> 200  text/event-stream (1 field)  [result, done]
GET /changes                                  -> 200  text/event-stream (1 field)
    event: cursor\ndata: {"type":"cursor","cursor":"0"}\n\n
GET /rag/stream?query=hello  (NO token)       -> 401  application/json (1 field)
    {"code":"unauthenticated","message":"the transport token was not accepted"}
GET /changes                 (NO token)       -> 401  application/json (1 field)   [the same body]
HEAD /rag/stream?query=hello (with token)     -> 503  text/event-stream (1 field)  [RECORD ONLY, §4.3.1]
```

**Every media-type reading above is a single `content-type` FIELD** (the reader counts header LINES, so a
duplicate pair would have shown as `2 fields`) — the §4.1 term 2 / §4.2 term 2 single-read rule is
satisfied by the observation, not only by the assertion.

### Suite / fmt / clippy

| state | command | reading |
| --- | --- | --- |
| full suite, serial, this target added | `cargo test --no-fail-fast -- --test-threads=1` | **`1136 passed / 0 failed / 1 ignored`** over **58** test binaries (`53` `tests/*.rs` targets + `4` `unittests` bins + the doc-test run), **exit 0**; this target contributed **`18 passed / 0 failed`** |
| the same figures with this target removed (the pre-set baseline, by subtraction of this target's own `18`) | — | **`1118 passed / 0 failed / 1 ignored`** over **57** binaries — i.e. the addition is exactly this set and reddened nothing |
| formatting | `cargo fmt --check` | **exit 0, no diff** (this target was rustfmt-clean as authored; `cargo fmt` reported *nothing to do*) |
| lint | `cargo clippy --all-targets` | **exit 0, 0 warnings, 0 errors** |
| **re-run at the GATE-9 fix pass (2026-09-27, §8)** — this target, serial | `cargo test --test blind_sse_response_surface_doc_greens -- --test-threads=1` | **`18 passed / 0 failed / 0 ignored`** (before the repair, the same command read **`17 passed / 1 FAILED`** — `SSW-18`, the regression §8 records) |
| **the same, whole suite** | `cargo test --no-fail-fast -- --test-threads=1` | **`1136 passed / 0 failed / 1 ignored`** over **58** binaries, exit 0 — **unchanged from the gate-5 figures above**, so the repaired cell reddened nothing |
| **the same, formatting and lint** | `cargo fmt --check` / `cargo clippy --all-targets` | **fmt exit 0, no diff**; **clippy exit 0, 0 warnings** (the first clippy run of this pass reported **1** warning — `needless_lifetimes` on the new `numbered_item` anchor helper, in this target — **fixed**, then re-read clean) |

**The two landed guards the doc names are unmoved:** `props_a2`'s `22 = 13 + 9` census probe and the
battery's `autg26`/`a2g23` SEVEN-row counts are green in the same run (this target adds no count site and
no battery row — §0 item 6). The full-suite figure above is the same tree, this target included, so no
sibling row was reddened by the addition.

## 3. What each scenario establishes for the unit (one line each, so the coverage is auditable)

| clause of the contract | covered by | reading |
| --- | --- | --- |
| `C-1` term 1 (status `200`, unchanged) | `SSW-01`, `SSW-02` | **GREEN** on both probes |
| `C-1` term 2 (the pinned media type, exactly once) | `SSW-01`, `SSW-02`, `SSW-09`, `SSW-10`, `SSW-11`, `SSW-16` | **GREEN** — every one of the 12 `200` responses in this set carried `text/event-stream` exactly once |
| `C-1` term 3 (the frame bytes and the SEQUENCE) | `SSW-01` (`[result, done]`, frame 1 byte-equal to the printed payload), `SSW-02` (`[error, done]`), `SSW-11` | **GREEN** |
| `C-1`'s S-1 no-`embed` hermeticity term | `SSW-01` | **GREEN** (`== 0`, absolute, over the recorded baseline) |
| `C-2` term 1 (status through the §11 map) | `SSW-03` (`503`), `SSW-04`/`SSW-05`/`SSW-15` (`400`) | **GREEN** |
| `C-2` term 2 (the same pinned media type, exactly once) | `SSW-03`, `SSW-04`, `SSW-05`, `SSW-06`, `SSW-10`, `SSW-15` | **GREEN** — every pre-stream response in this set carried it exactly once |
| `C-2` term 3 (the single `error` frame, constructible equality) | `SSW-03`, `SSW-04`, `SSW-05`, `SSW-06` | **GREEN** — four byte-equal frame strings |
| `F-1`/`F-2`/`F-3` (the three counted `C-2` states, each with its pinned probe) | `SSW-03`, `SSW-04`, `SSW-05` | **GREEN** |
| `F-4m` (the sibling renderer's own wire cell; preserved-GREEN guard, spawn-independent) | `SSW-06` (cell 2), `SSW-10` (cell 1) | **GREEN** on both spawns — the spawn-independence clause is **measured**, not assumed |
| `F-4n` (the empty query wins) | `SSW-15` | **GREEN** |
| `C-3` row 4 (the token-less `401`) and row 6 (`/changes`) | `SSW-07`, `SSW-08` | **GREEN** (and `SSW-07` is the first exact-value assertion of that `application/json`) |
| `C-8` (ordering and precedence) | `SSW-04`/`SSW-05` (validation before readiness), `SSW-06`/`SSW-10` (mode before readiness), `SSW-15` (empty query before the graph skip), `SSW-16` (graph skips readiness) | **GREEN** |
| `C-4` item 1's freeze list (the reachable statuses) | `SSW-16` (no `502`, no `500`, no FS-13/FS-14 code on this route) | **GREEN** |
| `C-4` term 2's equalities, per probe | `SSW-01`, `SSW-02`, `SSW-03`, `SSW-04`, `SSW-05`, `SSW-06` | **GREEN** |
| `C-5` (the `Transport` arm stays JSON and is witnessed, not asserted at the wire) | `SSW-14` | **GREEN** (shape only — the behavioural half is `NV-1`) |
| `C-6`/§0 (the two arms' construction shape) | `SSW-12`, `SSW-13` | **GREEN** |
| the pin's own text (the authority this set tests against) | `SSW-18` | **GREEN** (the clause-anchored mechanism of §8; the three verbatim occurrences plus each home's own `file:line` authority) |

## 4. NOT-VERIFIED cells (each with the docs' own reason — none is a silent omission)

| # | the doc-pinned cell | why it cannot be observed here (the docs' own reason) |
| --- | --- | --- |
| **`NV-1`** | **§4.5's `Transport(_)` arm behaviour** — the fallback stays `application/json` (no SSE literal) | **The docs themselves state it is unobservable from a spawned bin:** §4.5 item 2 — *"the branch is unreachable today … the SSE decode constructs **only** `QueryDecodeError::Validation`; every `Transport` constructor lives in `decode_query_post`"* — and §4.5 item 3 — *"a live probe is impossible until a `Transport` constructor exists on the SSE decode path … its `application/json` is **never** observable from a spawned bin. Its only guard is the source-text witness."* **What this set does instead:** the source-text witness `SSW-14` (positive form + absence + counter-control), which §7.4's last row assigns to this target. **Not scored GREEN as behaviour.** |
| **`NV-2`** | **§4.2's `F-6` row — the status term's `None` fallback (`500`)** | §4.2 F-6 is **"not reachable today"** by the doc's own words (*"since `server_status` is total over all 22 variants"*). **What this set does instead:** `SSW-16` asserts the observable half (no `500` appeared on any probe), which is a **negative** on the reachable set, not a construction of the fallback. |
| **`NV-3`** | **§4.2's `F-5` row — the other 20 §11 rows are unreachable from this route today** (incl. `EmbeddingUnavailable`/503, `VectorIndexUnavailable`/503, `EngineError`/502, `PersistenceUnavailable`/503) | §4.2 F-5 states the reachability set is **exactly** `{ValidationError, EngineUnavailable}` and forbids deriving those cells (*"so no TestWriter may derive a 502, an `embedding_unavailable` or a `vector_index_unavailable` cell from F-5"*). **What this set does instead:** `SSW-16` asserts the observable negative on four probe shapes (`502` absent; neither FS-13 nor FS-14 code in the body). The **20-row unreachability claim itself is a property of the store's `Err` set** and is not a wire cell. |
| **`NV-4`** | **§5.1 `P-SM-13`'s five **§5.5 transport codes** staying unchanged and disjoint from the §11 map** | A **register/domain** term, homed on the property layer; nothing on this route's wire can exhibit the §5.5 transport codes (they are POST-path decode failures — §3.2/§4.5). No probe shape exists for it in §7.4's cell set. |
| **`NV-5`** *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **THIS ROW'S TWO ROUTE FIGURES ARE SUPERSEDED IN FACT: in force `route_bijection()` = `22` rows (`src/server.rs:86-126`) and `.route(` = `19` (`src/bin/gnosis_server.rs:1042-1081); every other figure below is unmoved, the row's own class (a reported this-pass measurement, not a cell) is unchanged, and the superseded pair is kept verbatim as its dated record.***)* | **§4.4 item 1's census/configuration freeze figures** — `route_bijection()` **21** rows, `.route(` **18** calls, `ENGINE_ENDPOINTS` **11**, the §11 map **22** rows, `std::env::var(` **4**, `var_os`/`env!`/`option_env!` **0**, `args()` **1** | These are the **property/source-text layer's** rows (`props_auth`'s sweeps, `props_a2`'s census); this target may not add a count site (§7.2 trap 1), so it cannot assert them without breaking a landed probe. **Reported as a this-pass measurement, NOT as a cell:** reading the tree's own text, `.route(` = **18**, `route_bijection` = **21** rows, `ENGINE_ENDPOINTS` = **11**, `std::env::var(` = **4**, `var_os`/`env!`/`option_env!` = **0**, `args()` = **1**, `StoreError` = **22** variants — every figure reads as the doc pins it. |
| **`NV-6`** | **§1.2 row 7 / §4.3 row 7 / §4.3.1 — the `HEAD` verb: that a `HEAD /rag/stream` probe carries the pinned media type, and that the handler (and its audit append, `src/store/mod.rs:6021-6028`) runs at all** | **Explicitly UNASSERTED by the unit's own text:** §4.3.1 — *"What is **NOT** asserted by this unit — and must not be read as asserted: (a) that a `HEAD /rag/stream` probe returns the pinned media type; (b) that the handler (and its audit append) runs at all on a `HEAD` … A later pass that wants it falsifiable owes the two clauses it would need — i.e. a new live probe shape, which §1.2 row 7 refuses as scope growth."* `SSW-17` therefore drives the probe and **asserts nothing of its head** (the observed reading is printed in §2 as a record only). |
| **`NV-7`** | **§6.4's "order of landing" and §6.1's five-member/six-cell discharge set going stale** | A **documentation/tracker** obligation (§15: *"the supervisor's, named so the sweep is complete"*), not a wire observable. `SSW-18` covers the pin half only. |
| **`NV-8`** | **§7.2 trap 2's bin-scope configuration-read sweep** (`std::env::var(` `== 4` etc. **over `src/bin/gnosis_server.rs`**) | The sweep's home is `props_auth`'s row and its subject is the **bin**; §7.2 states *"no sweep in the tree walks `tests/` for `std::env` reads"*, so this target's own environment use is covered by no sweep and **must not** be re-asserted here (adding a second census site is exactly trap 1). The figures are reported in `NV-5` as a measurement instead. |

## 5. Corrections to **my own** scenarios (disclosed; never a weakening to match the engine)

Four expectations were re-shaped during the run. **Each was a wrong instrument or an out-of-scope
derivation on my side; none is a finding against the unit, and none was relaxed to reach a green.**

1. **`SSW-03`'s first spelling predicted the wrong `message` bytes.** I built the equality as
   `StoreError::EngineUnavailable`'s `Display` = `"engine_unavailable"`. The live reading is
   `"engine is not ready"`. **The doc's own term is the constructible equality over the variant, and the
   spec prints only the `code` and defers `message` to *"the variant's own `Display`"* (§4.2 term 3 /
   §4.4 term 2)** — so the corrected expectation is the doc's, and the `Display` value is now taken from
   the live/landed rendering (corroborated by `docs/specs/engine-transport-auth-live-report.md`'s
   `C3 query` line, `"engine is not ready"`). **A spec-precision note for the supervisor, not a defect:**
   §4.4 term 2 could print this variant's `Display` the way it prints the two `ValidationError` details,
   since a TestWriter who *must* write the equality has to obtain the string from somewhere. The RED seen
   here was **my derivation's**, and the `code`/status/media-type terms were GREEN on the first run.
2. **`SSW-11`'s first spelling applied the POST table to the SSE surface.** I read `p2` §5.4's per-key
   line *"a present non-string `query` … ⇒ decoder `Err(QueryDecodeError::Validation(…))` ⇒ 400"* as
   governing this route and expected `400` for `?query=5`. **The live reading is `200` with the result
   frame echoing `"query":"5"`.** `p2` §5.4's own split states the SSE surface reads its params from the
   query string and enumerates the **`mode` token** as the SSE half's decoder-level refusal, so the
   POST-table line is POST-scoped; the corrected expectation is the in-scope one, and the re-derivation is
   recorded in the test's own doc comment. **A doc-precision note, not a finding:** one clause naming the
   non-string-`query` half as POST-payload-scoped would stop the next blind reader from re-deriving the
   same false expectation.
3. **`SSW-13`'s first spelling asserted one intermediate call by name** (`sse_frame_response(`) where the
   landed arm delegates to the already-landed shared renderer `sse_decode_error_response(e)`, whose
   `Validation` arm calls the helper. **The doc's term is *"rendered through the route's own frame
   renderer"* with the name-prefix half explicitly insufficient (§5.1 limb 2 item 3's visited-set rule)**,
   so the corrected row resolves the reached renderer **by name to its defining item** and follows the
   tail expression's own `sse_` call until a tail expression binds the literal — a **stronger** instrument
   than the first spelling (it also excludes the head-less-renderer class §4.6 warns about), not a weaker
   one. The clause text was checked against `p2` §5.4's own discharge record (`sse_frame_response` is the
   `[[bin]]`-private helper, its `CONTENT_TYPE` slot carrying the literal): the observed chain agrees.
4. **Instrument hardening, not expectation changes:** the stderr mirror thread's first form could exit
   before the child wrote anything (a diagnostic-truncation risk only), and the driver's first read
   timeout (1500 ms) was raised to 3000 ms so a truncated final chunk cannot break a frame count. Both
   were fixed **before** the first full green run and neither touched an expectation.

**Nothing else was corrected.** No scenario was dropped, no term was relaxed, no assertion was made
weaker, and every scenario above passed on its first run in its corrected form.

***(DOC-REVIEW gate 8, 2026-09-27 — BOTH OF THIS SECTION'S DOC-PRECISION NOTES ARE NOW LANDED IN THE CONTRACT
(they were *"for the supervisor"* when this report was written, and the gate that owes them has since run).***
**Item 1** (`§4.4 term 2` could print `EngineUnavailable`'s `Display` the way it prints the two
`ValidationError` details) — **LANDED as a printed reading, with the equality's pin unmoved**:
`docs/specs/sse-response-surface.md` §4.4 term 2 carries a dated doc-review note giving the string
(`"engine is not ready"`, measured by `SSW-03` and by the gate-6 live `503`) and §19's second doc-review clause
records it; the term is still the constructible equality over the variant's own `Display`. **Item 2** (`p2`
§5.4's non-string-`query` line should be marked POST-scoped) — **LANDED as a surface-scope clause, with no
amendment to `p2`**: the contract's §19 carries the scope clause (`?query=5` is TEXT on this surface ⇒ `200`
with the result frame echoing `"query":"5"`, exactly as `SSW-11` measured), and the `p2` §5.4 table stays the
POST payload's table. **This report's §5 item 3** (the delegation chain) was **already covered** by the
contract's §4.1/§13 and is stated in one sentence at §19's fourth clause. **All three are recorded in
`archive/reviews/2026-09-27-sse-response-surface-doc-review.md`.***)***

## 6. Derivation notes and doc-pin gaps (no reading invented, nothing promoted to a pin)

1. **The spec's S-1/S-2 probes do NOT pin `topK` at a value, they pin its ABSENCE** — and a `topK`
   variant would be indistinguishable (§4.1's S-1 row: *"the payload is invariant under `topK=10`"*). This
   set drives both probes `topK`-absent, exactly as §4.1's probe table pins, and adds `topK=50` only as a
   **bound-edge** probe in `SSW-16` (a `400` there would be an off-by-one in the `1..=50` bound).
2. **§4.4 term 2's S-2 payload is printed as a `code`-only term** (`frame 1's code ==
   "embedding_unavailable"`), while the S-1 payload is printed in full. This set therefore asserts the
   **full string equality** for S-1 and the **`code` term** for S-2 — the asymmetry is the doc's, and the
   observed S-2 message (`"embedding provider unreachable"`) is recorded in §2 rather than asserted.
3. **The `/changes` feed's steady state.** §7.4's harness note says the driver *"must stop reading at its
   own socket timeout (the feed's steady state writes no further frame)"*. Measured: on this spawn the
   feed writes the `cursor` frame and holds the connection open with no further frame, so the reading is
   `event: cursor\ndata: {"type":"cursor","cursor":"0"}\n\n` and nothing more. **§7.4's `/changes` cell
   expects the body to *start with* the cursor frame, not to contain a `change` frame**, and this set
   asserts exactly that — a stricter reading (an `event: change` frame on an untouched store) would be a
   **new probe shape** the doc does not pin, so it is not claimed.
4. **`§7.1`'s `mode=hybrid` shape is not a cell of the unit** (§4.2's table counts three `C-2` states plus
   `F-4m`; §4.3's rows name the mode-400, the two pre-stream statuses and the `200` stream). `SSW-09`
   drives it anyway, because `p2` §5.4's token table makes `hybrid` a **member** of the closed set and the
   token matrix is the route's own input domain. **The reading is reported, not extrapolated:** on the
   empty stub store `mode=hybrid` answers `200` + the pinned media type + `[result, done]` with the
   `Hybrid` trace descriptor.
5. **§4.4 item 1's claim that *"no header claim anywhere"* exists in the `P-SM-4` e2e cells**
   (`tests/gnosis_server_e2e.rs:1241-1273`) was **not** verified by this pass: the e2e target is another
   unit's row set and this set does not read it for derivation. It is recorded here as a **doc claim this
   set neither used nor checked** rather than as a verified cell.
6. **The `mode` token's ASCII-casing half is asserted as a token *class* claim only** (never a `400` for
   a case variant — `SSW-16`'s `FLaT`, `SSW-09`'s members). The full casing corpus belongs to `p2`'s
   `P-SM-4` property row, which this target does not duplicate.
7. **No `HEAD` cell, no `P-2` rejection probe, no fifth route, no new live row** — §14 items 9–10's
   constraints are obeyed, and `SSW-17` exists only so the `HEAD` omission is **auditable** rather than
   silent (§4.3.1's stated purpose for the clause).

## 7. Bottom line for the gate

- **The documented behaviour holds.** 18/18 GREEN on the live assembled bin: `GET /rag/stream` carries
  `Content-Type: text/event-stream`, **exactly that media type, exactly once**, on **every** response this
  set could produce — the mode-invalid `400`, the pre-stream `StoreError` frames (`503`
  `engine_unavailable`; `400 validation_error` for the empty query and for the out-of-range `topK`), and
  the `200` frame stream in both its success (`[result, done]`) and framed-failure (`[error, done]`)
  shapes — with the frame bytes equal to the contract's own constructible equalities, the sibling
  `/changes` route and the token-less `401` **unmoved** (the `401` still `application/json` exactly, with
  no frame), and the two `mode`/`query` precedence rules of §4.8 confirmed at the wire. ***(DOC-REVIEW gate 8,
  2026-09-27 — §3's `C-1`/`C-2` rows and §7's bottom line are UNMOVED; what this marker records is the
  COORDINATE DRIFT this report's `SSW-18` row legitimately observed and could not have avoided: the contract has
  since moved, so the two `file:line` authorities `SSW-18` read — *"§3.1 still names
  `p2-gnosis-server.md:1463-1468` and `engine-wire-contract.md:399-403`"* — are the CONTRACT's spec-gate-time
  spellings and **`docs/specs/sse-response-surface.md` §3.1 now prints the landed `p2:1486-1490` and
  `engine-wire-contract.md:411-415`** (with `[PL-COORD]` and the pre-landing spelling kept as the dated record).
  **The pin's own text was `SSW-18`'s term, and it is unmoved and still TRUE in all three homes** (`p2` §5.4's
  F-2 bullet, the wire contract §4.4, `p2` §10's route-table `every` clause) — this is a doc-integrity probe
  reading a moving document, not a red or a weakening. **A re-run of this set would read §3.1's landed pair and
  reach the same verdict.***)***
  ***(GATE-9 CORRECTION, 2026-09-27 — THAT LAST SENTENCE WAS WRONG IN MECHANISM, and the re-run it predicted
  was in fact **RED** (`1 FAILED`, at `tests/blind_sse_response_surface_doc_greens.rs:1545`). The reading was
  right (*"the pin's text is unmoved in all three homes"*) and the cell's intent was right (*"§3.1 must still
  name both authorities"*), but the cell looked for the authorities as **absolute byte text** — the
  spec-gate-time spellings `docs/specs/p2-gnosis-server.md:1463-1468` and
  `docs/specs/engine-wire-contract.md:399-403` — anywhere in the contract, so the `[PL-COORD]` re-derivation
  this very marker describes **reddened it by drift alone**, with no clause having gone false. **The mechanism,
  not merely the claim, was the defect — see §8.***)***
- **No RED, no drift found against the unit.** The three expectations this pass had to re-shape (§5) were
  my own derivation errors — one of them (§5 item 1) suggesting a **doc-precision improvement** in §4.4
  term 2 (print the `EngineUnavailable` `Display` the way the two `ValidationError` details are printed)
  and one (§5 item 2) suggesting that `p2` §5.4's non-string-`query` half be marked POST-scoped so the
  next blind reader does not re-derive the same false expectation. **Neither is a defect claim against
  the engine, and this report asserts no behaviour change is owed.**
- **The gates behind this pass read clean:** `cargo fmt --check` exit 0, `cargo clippy --all-targets` 0
  warnings, and the full serial suite green with this target added (§2). The two §7.2 traps are avoided
  (§0 item 6), and the 8 NOT-VERIFIED cells of §4 carry the docs' own reasons for why they cannot be
  observed here.

## 8. The gate-9 regression and its repair (`SSW-18`, 2026-09-27 — recorded, not hidden)

**A regression was found at the gate-9 trio: `cargo test --test blind_sse_response_surface_doc_greens --
--test-threads=1` read `1 FAILED` — `ssw18_the_pin_is_in_force_in_its_three_documented_homes`, panicking at
this target's `:1545` *as the file stood before this repair* (the repair's edits moved the file's own
layout, so that absolute number is quoted as the pre-repair reading and is deliberately not re-pinned here):**

```
SSW-18: the unit contract's §3.1 must still name both of the pin's file:line authorities
```

**Cause.** The **gate-7 proofreader pass** rewrote much of `docs/specs/sse-response-surface.md` (some ~60
dated `[PL-COORD]`/`[PL-CENSUS]` corrections, with the landed line numbers re-derived as a result), so the
contract's byte layout moved under this cell. The cell's last assertion was a **doc-text** assertion — the
right intent, since §3.1 is the authority this whole set derives from — but its **mechanism** was
`unit.contains("docs/specs/p2-gnosis-server.md:1463-1468") && unit.contains(
"docs/specs/engine-wire-contract.md:399-403")`: an **absolute byte-text** search over the whole file, pinning
the **pre-`[PL-COORD]`** coordinates. §3.1 now prints the landed pair (`p2-gnosis-server.md:1486-1490`,
`engine-wire-contract.md:411-415`, `p2-gnosis-server.md:4598`) and keeps the pre-landing spellings as the
dated record, so the assertion reddened **by drift alone**. **No clause went false and no engine behaviour
changed: this is a test-mechanism drift + doc-spec drift, not an engine finding.** The report's own gate-8
marker (§7) predicted this re-run would reach the same verdict; **that prediction was falsified by the
mechanism**, and the marker now carries the correction.

**The repair (mechanism only; the intent is unchanged).**

| | before | after |
| --- | --- | --- |
| scope | the **whole file** (`unit.contains(…)`) | §3.1 only: `markdown_section(&unit, "### 3.1 ")` — located by its **heading text**, ending at the next `###` |
| per-authority scope | none — a single conjunction over the file | `numbered_item(clause, n)` — each home addressed **by its own `1.`/`2.`/`3.` clause marker** inside that region |
| term | the literal spellings `:1463-1468` / `:399-403` | `names_authority_with_line(home, path)` — the home must name the authority **path** with **its own `:line` or `:line-line` coordinate**; the numbers themselves are deliberately **not** pinned |
| failure message | names neither the clause nor which authority was missing | names the **clause** (§3.1, first/second/third home), the **authority path**, and the precise defect (*not named at all* / *no `:line` coordinate* / *only a tail of a longer path* / *a range with no second coordinate*), plus the observed clause region |

**Falsifiability re-demonstrated (four in-tree mutations, each restored and md5-verified afterwards).**
A cell that survives line drift must still fail when the authority goes away, so each mutation was applied to
the docs, the single cell was run, and the docs were restored (`md5sum -c` → all three `OK`):

| mutation | reading |
| --- | --- |
| §3.1's second home (`2.` — the wire authority) **deleted** | **FAILED** — *"§3.1 no longer carries the second home as numbered item `2.` … the clause region carries no `2. ` marker"* |
| the second home's authority **coordinate stripped** (`…engine-wire-contract.md:411-415` → `…engine-wire-contract.md`) | **FAILED** — *"must still name the pin's second file authority … is named with no `:line` coordinate directly after it"* |
| the wire file's own §4.4 **verbatim pin sentence replaced** | **FAILED** — *"`engine-wire-contract.md` §4.4 is the pin's second home and must still read it verbatim"* |
| the first home's path **demoted to a sub-path of another file** (`docs/specs/x-p2-gnosis-server.md:1486-1490`, with no in-clause delimited spelling left) | **FAILED** — *"must still name the pin's first file authority … is not named in the clause region at all"* |

**Two false-trigger controls** (a repaired cell must not redden on honest re-formatting either): with a
**false tail preceding** a properly delimited spelling **in the same clause region**, the cell **PASSES**
(the scanner takes the first properly delimited occurrence, not the first substring); and the unmutated tree
passes. So the cell is neither byte-frozen nor toothless.

**Re-verification of the other 17 cells (brittleness audit).** All 17 are wire cells or `src`-text shape
cells; **none asserts a `file:line` in any `.md` document and none asserts a byte window in the contract**,
so none was exposed to the proofreader's rewrite — checked by reading each cell's own terms:

- **14 wire rows** (`SSW-01`…`SSW-11`, `SSW-15`, `SSW-16`, and the `SSW-17` record) assert only live response
  heads/frames; their `p2`/wire citations appear **in doc comments and failure-message prose only**, never as
  a term. `SSW-07`'s `src/auth.rs:207-214` is prose in a message string, not an assertion.
- **3 shape rows** (`SSW-12`/`SSW-13`/`SSW-14`) read `src/bin/gnosis_server.rs` and anchor on **item heads**
  (`fn rag_stream_handler`, `fn router`, the `Ok(stream)`/`Err(e)`/`Transport(e)` arm patterns), never on a
  line number.
- **Deliberately line-tied: none.** No cell in this set asserts a number that a documentation pass could
  move; that was the defect, and it existed in exactly one place.

**Counts after the repair — the final, frozen-state readings** (the same three commands §2's table records).
All four were re-run after the last edit to this pass, so the figures and the tree agree:

| command | reading |
| --- | --- |
| `cargo test --test blind_sse_response_surface_doc_greens -- --test-threads=1` | **`18 passed / 0 failed / 0 ignored`** — `ssw18_…` among them (before the repair: **`17 passed / 1 FAILED`**) |
| `cargo test --no-fail-fast -- --test-threads=1` | **`1136 passed / 0 failed / 1 ignored`** over **58** binaries, exit 0 |
| `cargo fmt --check` | **exit 0, no diff** |
| `cargo clippy --all-targets` | **exit 0, 0 warnings, 0 errors** |

**Not added by this pass** (§7.2's traps, re-checked on the repaired target): no live-battery row, no
`.len()`-shaped route/endpoint count site (the `props_a2` census re-ran at **9 passed / 0 failed** in the same
state), and no new `std::env::var(` spelling anywhere in this target — the repair is a string-scanning
instrument over the **documentation**, and it touches neither `src/` nor the environment.
