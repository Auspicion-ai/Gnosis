# `SSE-RESPONSE-SURFACE` — **live-scenario report (gate 6)**

- **Unit:** **`SSE-RESPONSE-SURFACE`** — the two-arm, one-handler implementation-vs-pin drift closure on
  `GET /rag/stream`: the **success** arm (a bare `(StatusCode::OK, body)` with no media type) and the
  **pre-stream `StoreError`** arm (a `String` body ⇒ `text/plain; charset=utf-8`) brought into agreement with
  the already-pinned `Content-Type: text/event-stream` (exactly, no `charset`).
- **Scenario set executed:** `docs/specs/sse-response-surface-greens.md` — **18 scenarios** (`SSW-01`…`SSW-18`),
  whose expectations are derived from `docs/specs/sse-response-surface.md` (§4.1's probe table, §4.2's state
  tables incl. `F-4m`/`F-4n`, §4.2's reachable-`Err` set, §4.3/§4.3.1, §4.4 term 2's constructible equalities,
  §4.5, §4.6, §4.8's precedence rules, §5.1's register, §7.4's cells), `docs/specs/p2-gnosis-server.md` §5.4
  (the `F-2` pin) and §10's route row, `docs/specs/engine-wire-contract.md` §4.4, and
  `docs/specs/engine-transport-auth-spec.md` §10 clauses 1–3.
- **Gate:** **6 — live scenarios.** **Layer (RCA-12): this report is the LIVE/ASSEMBLED evidence, and NOTHING
  MORE.** The observable here is **one HTTP response head of a spawned `[[bin]]`**, read by a plain blocking
  client — 14 of the 18 rows are wire rows on two spawned bins — plus **three source-text shape witnesses**
  (`SSW-12`/`SSW-13`/`SSW-14`: shape, never behaviour) and **one doc-layer** probe (`SSW-18`).
  **This repo is a headless Rust backend with no MCP surface and no GUI surface** (`AGENTS.md` D4), so **no row
  below is an app-level or rendered-UI observation, and "live" here means exactly "the spawned bin answering
  real HTTP requests"** — never a rendered app. The gate-5 blind-greens set was **not** re-executed by this role
  (`cargo test` is not this gate's instrument); this report is an **independent second instrument** over the
  same claims, and it is what the gate-5 report's §2 already asked for ("a reviewer can check the byte claims of
  §1").
- **Driver:** live-scenario runner (this role). Scratch driver `/tmp/sselive/driver.py` (python3 stdlib,
  blocking sockets), scratch evidence `/tmp/sselive/driver.log` (primary, whole set), `driver-run2.log`
  (the second whole-set run — verdict rows **identical**), `driver-run*.log`, the stub's own request journal
  `/tmp/sselive/stub.jsonl`, per-spawn stdout/stderr at `/tmp/sselive/cell{1,2}.stderr`, and a second,
  independent hand-shaped instrument `/tmp/sselive/curl_probe.sh` (`curl -s -i` over the same spawn shape).
  **No repo file was written except this report; nothing was added to `src/`, `tests/` or any other
  `docs/specs/*.md`, and no live battery row was added.**
- **Bin:** `/media/ryanr/Shared Files/Projects/Gnosis/target/debug/gnosis-server` —
  `cargo build --bin gnosis-server` ⇒ `Finished dev profile [unoptimized + debuginfo] target(s) in 0.05s`,
  **exit 0**; `md5 2e7fb4761072ccc97369974f0adacff4`, mtime `2026-09-27 14:52:25 -0500`, and
  `find src -name '*.rs' -newer target/debug/gnosis-server` ⇒ **empty** (the binary is the current build of the
  landed code, not a stale artifact).
- **Date:** 2026-09-27. **Result: 18 scenarios — 18 PASS / 0 FAIL / 0 PARKED**, plus the **8** NOT-VERIFIED
  cells of the set's §4, which **stay NOT-VERIFIED for the docs' own structural reasons** (§5 below), plus
  **4 recorded negative controls**.

## 1. Verdict summary

| | count |
| --- | --- |
| **scenario rows** (the unit's 18) | **18** |
| **PASS** | **18** (`SSW-01`…`SSW-16`, `SSW-18` scored; `SSW-17` PASS **as a non-cell record**, §4.3.1) |
| **FAIL** | **0** |
| **PARKED** | **0** |
| extra recorded negative controls (§3.1) | 4 |
| rows left **NOT-VERIFIED** (the set's own §4 cells) | 8 — all with the docs' structural reason (§5) |

**Live contradiction of the blind-greens set: NONE FOUND.** Every observable the set pins held byte-for-byte
on the live bin, in **two whole-set runs** with identical verdict rows, and the three disclosures the set's own
§5 records as *its* instrument corrections were reproduced exactly: the `EngineUnavailable` rendering is
`"engine is not ready"` (not the variant name), `?query=5` is **text** on this surface (`200`, result frame
echoing `"query":"5"`), and the mode-400 path resolves `sse_decode_error_response` → `sse_frame_response` (the
renderer whose own `CONTENT_TYPE` slot carries the literal). **The engine is the pass's; no scenario was
weakened and no probe shape was invented.**

**The unit's own fix — the two moved heads — is GREEN at the wire:**

| the arm the unit moved | live head |
| --- | --- |
| **success arm** (`Ok(stream)`, `200`) | `content-type: text/event-stream`, **exactly that value, exactly one field**, on both its shapes (`[result, done]` and `[error, done]`) |
| **pre-stream `StoreError` arm** (the route-local renderer) | `content-type: text/event-stream`, **one field**, on `503 engine_unavailable` and on `400 validation_error` (empty query / out-of-range `topK`) |

## 2. Exact commands and method

### 2.1 Commands

```bash
cd "/media/ryanr/Shared Files/Projects/Gnosis"
cargo build --bin gnosis-server                 # exit 0, "Finished `dev` profile … in 0.05s"
bash /tmp/sselive/curl_probe.sh                 # the hand-shaped second instrument (curl -s -i)
python3 /tmp/sselive/driver.py > /tmp/sselive/driver.log 2>&1        # the whole live set (primary evidence)
python3 /tmp/sselive/driver.py > /tmp/sselive/driver-run2.log 2>&1   # the repeat run (identical verdict rows)
pgrep -af gnosis-server                         # teardown check (see §2.4)
```

### 2.2 Spawn / teardown (exactly what was done)

1. **Two spawns for the whole set** (not two per scenario — the set's own §7.1 reuse rule), driven by the
   driver's one spawn helper:
   - **cell 1 (hermetic stub provider)** — `target/debug/gnosis-server --port 55905`, with
     `GNOSIS_SERVER_OLLAMA_URL=http://127.0.0.1:41893` and `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS=150`, where the URL is
     a **loopback stub this runner started itself** (an Ollama-compatible `/api/tags` + `/api/embed` responder,
     tags immediate, embed delayed **600 ms** past the `150` ms bound — the shape the set's §7.1 cites). pid
     **4050958**.
   - **cell 2 (provider-free)** — `target/debug/gnosis-server --port 53823`, the three provider variables and
     `GNOSIS_SERVER_STORE_PATH` **not set** (no store path ⇒ the in-memory boot). pid **4050985**.
   - No third (durable) spawn was needed: no scenario of the set requires a durable store, and the set's own
     §7.1 names the two cells. `durability` reads `"in-memory"` in both status readings below.
2. **Hermeticity:** every spawn had `GNOSIS_SERVER_OLLAMA_URL`, `GNOSIS_SERVER_OLLAMA_MODEL`,
   `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS` and `GNOSIS_SERVER_STORE_PATH` **removed from the inherited environment
   before its own knobs were applied**, exactly as the set's §0 item 5 pins. **No ambient, user or repository
   store was read or written** (the only store is the in-memory boot store), **no real provider was contacted**
   (the only network endpoints are `127.0.0.1`), and the stub journal shows exactly `['/api/tags',
   '/api/embed', '/api/embed', '/api/embed']` for the whole set.
3. **The readiness gate, and the token order:** the driver reads the child's stdout line-by-line **before**
   polling the port; the hand-over line arrived in both spawns with
   `token_at < bound_at ⇒ True`, i.e. **the hand-over line is readable BEFORE the port answers**
   `engine-transport-auth-spec.md` §10 clause 1 / §9.2 criterion (i). Both stdout streams carried
   **exactly one** line and it was the framed token line:
   `'gnosis-server: transport token: 8882bb94…afafc0'` (cell 1) and `'… 5005dcbb…8640ab'` (cell 2), each
   **64 lower-case hex characters**. Readiness = `GET /engine/status` (the ONE token-less route) answering `200`.
4. **Teardown:** both children were killed **by their own pid only** (`Popen.kill()` on the process this runner
   created) — **no `pkill`, no `killall`, no pattern kill anywhere**. The stub's listener was closed by the
   driver. `pgrep -af gnosis-server` after the set matches **one foreign process, pid `4032919`
   (`--port 38485`, started `15:22:15`, parent pid `1997`) that this runner did not spawn and did NOT touch** —
   it predates this pass (the binary is `14:52`, this pass's spawns are pids `40509xx`) and is left alone,
   recorded here so the teardown record is not read as "no process exists".

### 2.3 The token-handling method (stated explicitly, because every authenticated cell depends on it)

- **Read:** `stdout` is piped; the driver reads it on a background thread and takes the line prefixed
  `gnosis-server: transport token: ` — the remainder is treated as **opaque** (never trimmed, case-folded,
  decoded or re-encoded; the length was checked as a witness, never used to parse).
- **Applied:** `Authorization: Bearer <token>` on **every** request except the one exempt route
  (`GET /engine/status`), which is driven token-less on purpose and answered `200` (`§10 clause 2`).
- **Negative form:** `SSW-07` and one control drive the authenticated routes **with no `Authorization` header
  at all**, and one control drives `GET /rag/stream` with a **well-formed but wrong** token (`0`×64).
- **Not logged:** the tokens appear in this report and the driver log **only** as the spawn's own stdout
  capture lines; they are per-boot, already dead (both processes killed), and no response body, header or
  stderr line of either spawn carried any part of either token (checked by inspection of the captured
  stdout/stderr and every recorded head/body).

### 2.4 The readings that condition every row

```
cell 1 (stub) pid=4050958 port=55905  stub url=http://127.0.0.1:41893 (embed 600 ms vs bound 150 ms)
  GET /engine/status (token-less) -> 200
     {"schemaVersion":1,"idFormat":"opaque-string-v1","state":"Ready","version":"0.1.0",
      "subsystems":{"store":true,"graph":true,"lexical":true,"vector":true,"embedding":true,
      "reranker":false},"lastError":null,"durability":"in-memory"}
  stub journal before any scenario: ['/api/tags']   embed_calls=0
cell 2 (provider-free) pid=4050985 port=53823
  GET /engine/status (token-less) -> 200
     {"…","state":"Unavailable","…","subsystems":{"store":true,"graph":true,"lexical":true,
      "vector":false,"embedding":false,"reranker":false},"lastError":null,"durability":"in-memory"}
```

Both states are exactly the set's own preconditions: cell 1 is the READY stub spawn (so the success arm and
the S-2 framed-`Err` arm are reachable), cell 2 is the non-`Ready` spawn (so the readiness gate answers `503`).
Every media-type reading below is reported as **(value, field count)** — the reader keeps **one entry per header
LINE**, so a duplicate `content-type` pair would show as `fields=2`; **every response in this set read
`fields=1`**.

## 3. Scenario table (live)

Notation: every "observed" cell is the byte-level reading of a real response head/body from the **spawned bin**
on a real ephemeral loopback port, read over a raw `TcpStream` (de-chunked body, one header entry per line).
`CT` = the `content-type` reading as (value, fields).

| # | id | the doc cell | the exact request | expected (pinned) | **observed** (live bytes) | verdict |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `SSW-01` | §4.1 `C-1` terms 1–3 + the S-1 probe row; §4.4 term 2's printed payload; §5.1 `P-IM-49`; §7.4's `200` cell | **cell 1**: `GET /rag/stream?query=hello&mode=flat` + `Bearer <token>` | `200`; CT **exactly** `text/event-stream`, once; body **exactly** `[result, done]`, frame 1 byte-equal to the printed payload (incl. key order, `"top_k":10`, `"source":"Local"`, `"blocked_by":null` present-last); S-1 makes **no** `embed` call | `200`; CT `'text/event-stream' fields=1`; head `['content-type: text/event-stream', 'connection: close', 'transfer-encoding: chunked', 'date: …']`; body `event: result\ndata: {"type":"result","result":{"query":"hello","results":[],"engine":"gnosis","citations":[],"trace":{"Flat":{"mode":"Flat","engine":"gnosis","top_k":10,"source":"Local"}},"blocked_by":null}}\n\nevent: done\ndata: {"type":"done"}\n\n`; both frames **byte-equal** to the constructed equality; `embed_calls=0` (baseline `0`) | **PASS** |
| 2 | `SSW-02` | §4.1's S-2 probe row + §4.4 term 2's S-2 bullet; §5.1 `P-IM-49`; §7.4's `200` cell | **cell 1**: `GET /rag/stream?query=hello&mode=vector` + token (`topK` absent; embed leg 600 ms vs bound 150 ms) | `200`; CT once; **exactly** `[error, done]`, frame 1 `code == "embedding_unavailable"`; `embed_calls() ≥ 1` | `200`; CT `'text/event-stream' fields=1`; body `event: error\ndata: {"type":"error","code":"embedding_unavailable","message":"embedding provider unreachable"}\n\nevent: done\ndata: {"type":"done"}\n\n`; frame 1 `code='embedding_unavailable'`; frame 2 == the `done` frame; `embed_calls=1` (delta 1) | **PASS** |
| 3 | `SSW-03` | §4.2 `C-2` terms 1–3 + the `F-1` row; §4.4 term 2's per-probe `StoreError`; §14 item 2 | **cell 2**: `GET /rag/stream?query=hello` + token (`mode` ABSENT) | `503`; CT **equals** `text/event-stream` once; body **equals** `encode_event(&RagChunk::Error(StoreError::EngineUnavailable))` — one `error` frame, `code == "engine_unavailable"` | `503`; CT `'text/event-stream' fields=1`; head `['content-type: text/event-stream', 'content-length: 97', 'connection: close', 'date: …']`; body `event: error\ndata: {"type":"error","code":"engine_unavailable","message":"engine is not ready"}\n\n` — **equal to the constructed equality (`equal=True`)** | **PASS** |
| 4 | `SSW-04` | §4.2 `F-2`; §4.4 term 2's `ValidationError("query must be non-empty")`; §7.4's fourth cell | **cell 2**: `GET /rag/stream` **bare** + token | `400`; CT once; one `error` frame; the pinned equality | `400`; CT `'text/event-stream' fields=1`; `content-length: 99`; body `event: error\ndata: {"type":"error","code":"validation_error","message":"query must be non-empty"}\n\n` — **byte-identical (`equal=True`)** | **PASS** |
| 5 | `SSW-05` | §4.2 `F-3`; §4.4 term 2's `ValidationError("topK must be in 1..=50")` | **cell 2**: `GET /rag/stream?query=hello&topK=0` + token | `400`; CT once; one `error` frame; the pinned equality | `400`; CT `'text/event-stream' fields=1`; `content-length: 98`; body `…"code":"validation_error","message":"topK must be in 1..=50"…` — **byte-identical (`equal=True`)** | **PASS** |
| 6 | `SSW-06` | §4.2's `F-4m` row; §4.3 row 1; §4.4 term 2's F-4m bullet; §7.4's second cell; §14 item 2; §4.8 (mode gate precedes readiness) | **cell 2**: `GET /rag/stream?query=hello&mode=bogus` + token | `400` (**not** `503`, **not** `200`); CT once; one `validation_error` frame equal to `ValidationError("mode must be flat, graph, vector, or hybrid (got \"bogus\")")` | `400`; CT `'text/event-stream' fields=1`; body `event: error\ndata: {"type":"error","code":"validation_error","message":"mode must be flat, graph, vector, or hybrid (got \"bogus\")"}\n\n` — **byte-identical (`equal=True`)**; one frame | **PASS** |
| 7 | `SSW-07` | §4.3 row 4; §7.4's token-less cell (the exact-value assertion); `engine-transport-auth-spec.md` §10 clauses 2–3 | **cell 2**: `GET /rag/stream?query=hello` **and** `GET /changes`, both with **NO** `Authorization` header | `401`; CT **equals** `application/json` once; **no** `data:` in the body | both: `401`; CT `'application/json' fields=1`; both bodies `{"code":"unauthenticated","message":"the transport token was not accepted"}`; `has_data=False` for both | **PASS** |
| 8 | `SSW-08` | §4.3 row 6; §7.4's `/changes` negative control (request shape **pinned**: token, no query string) | **cell 2**: `GET /changes` + token, no query string | `200`; CT once; the body's **first frame is the cursor frame** | `200`; CT `'text/event-stream' fields=1`; body `event: cursor\ndata: {"type":"cursor","cursor":"0"}\n\n` — the feed then holds (the driver closes at its own socket timeout, §7.4's harness note); **no further frame** | **PASS** |
| 9 | `SSW-09` | `p2` §5.4's token table + its "absent ⇒ default" reading; §4.8's graph bullet | **cell 1**: `mode=flat`, `mode=hybrid`, `mode=graph`, `mode=vector`, and `mode` ABSENT, all with `query=hello` | every member token accepted (never a token refusal) and **every** response carries the pinned media type whatever its status; **no `400`** | `flat` → `200`, frames `[event: result, event: done]`; `hybrid` → `200`, `[result, done]`; `graph` → `200`, `[result, done]`; `vector` → `200`, `[error, done]` with `"code":"embedding_unavailable"`; absent → `200`, `[result, done]`. **All five**: CT `'text/event-stream' fields=1`; **no response was a `400`** | **PASS** |
| 10 | `SSW-10` | §4.2's `F-4m` row + §7.4's second cell (**spawn-independent**) | **cell 1** (READY): `GET /rag/stream?query=hello&mode=bogus` + token | the identical `400` + CT once + one `validation_error` frame the provider-free spawn produced | `400`; CT `'text/event-stream' fields=1`; body **byte-identical to `SSW-06`'s** (`equal=True`) — the spawn-independence clause is **measured** | **PASS** |
| 11 | `SSW-11` | §4.2 `F-2`; §4.8's precedence bullet | **cell 1**: bare `/rag/stream`; `?query=&mode=graph`; `?query=%20`; `?query=5` (+ token) | the three empty-query shapes read `400 validation_error` even on a READY engine (never `503`, never `200`); `?query=5` is **text** here ⇒ `200` + `[result, done]` echoing `"query":"5"` | bare → `400`, `query must be non-empty`; `?query=&mode=graph` → `400`, same; `?query=%20` → `400`, same; `?query=5` → `200`, CT `'text/event-stream' fields=1`, body `event: result\ndata: {"type":"result","result":{"query":"5","results":[],…,"trace":{"Flat":{…}},"blocked_by":null}}\n\nevent: done\ndata: {"type":"done"}\n\n`; every one `fields=1` | **PASS** |
| 12 | `SSW-12` | §0/§1's statement of the fix; §4.1's heading-construction rule; §4.6 | **source-text (shape)**: the `Ok(stream)` arm's own region in `src/bin/gnosis_server.rs` (`:492-502`) | the arm's region carries the pinned literal **in its heading construction's `CONTENT_TYPE` slot**; a sibling `let _pin = "text/event-stream";` heading nothing **fails** the same test (counter-control) | the region reads `Ok(stream) => { let body = Body::from_stream(…encode_event(&chunk)…); Response::builder().status(StatusCode::OK).header(header::CONTENT_TYPE, "text/event-stream").body(body).unwrap_or_else(\|_\| StatusCode::INTERNAL_SERVER_ERROR.into_response()).into_response() }` — literal **in the `CONTENT_TYPE` slot**, builder tail ends `.into_response()`; no head-less `let _pin` construct in the region. **Shape only, never behaviour** | **PASS** |
| 13 | `SSW-13` | §0 ("rendered through the route's own frame renderer"); §4.6's helper decision; §5.1 limb 2 item 3; §5.1 limb 3 | **source-text (shape)**: the pre-stream arm's region; the renderer it reaches, resolved by name to its fn item; the `fn router(` item region | the arm reaches an `sse_`-prefixed renderer; that renderer resolves to a tail expression binding the pinned literal; and the `fn router(` region carries **no** SSE literal | the decode arm is `Err(e) => return sse_decode_error_response(e)` (`:489`); `fn sse_decode_error_response` (`:131`) `Validation` arm calls `sse_frame_response(status, frame)` (`:138`); `fn sse_frame_response` (`:117`) tail carries `[(header::CONTENT_TYPE, "text/event-stream")]` (`:120`). The same renderer is reached from the `Err(e)` **pre-stream `StoreError` arm at `:503-507`** (`server_status(&e)` → `encode_event(&RagChunk::Error(e))` → `sse_frame_response(status, frame)`), so the `C-2` head is the helper's own. `fn router(` (`:968-999` on the landed tree — **`[PROOFREADER gate 7, 2026-09-27]` this cell printed *"`fn router(` (`:963`'s enclosing item, 32 lines)"*, and `:963` is the `/changes` builder's header line, which is **not** inside `fn router(`; the fn item is `:968-999`, 32 lines, and the `/rag/stream` row inside it is `:971`** ) carries **0** occurrences of the literal; its `/rag/stream` row is `.route("/rag/stream", get(rag_stream_handler))` (`:971`), no head-term. **Shape only** | **PASS** |
| 14 | `SSW-14` | §4.5 items 1–4 (§4.5 item 4's region rule: **brace-less** ⇒ the arm's own expression text); §7.4's last row | **source-text (shape)**: the `QueryDecodeError::Transport(e) => …` arm's region | (a) contains `decode_error_response(&e)`; (b) carries **no** `text/event-stream` literal; (c) a comment-only literal or an own-head body **fails** (a) | arm text `QueryDecodeError::Transport(e) => decode_error_response(&e),` — brace-less, JSON renderer, **no** SSE literal in the arm, no `sse_` renderer on the path. **Shape only** (its behavioural half is `NV-1`, §5) | **PASS** |
| 15 | `SSW-15` | §4.2's `F-4n` row; §4.8's precedence bullet | **cell 2**: `GET /rag/stream?query=&mode=graph` + token | `400 validation_error` — **not** `F-4`'s `200` | `400`; CT `'text/event-stream' fields=1`; body `event: error\ndata: {"type":"error","code":"validation_error","message":"query must be non-empty"}\n\n` — **equal to the `F-2` equality (`equal=True`)** | **PASS** |
| 16 | `SSW-16` | §4.2's `F-5` row + `F-6`; §4.8's "only two reachable" bullet; `p2` §5.4's token table | **cell 2**: `mode=FLaT`; `mode=bm25`; `topK=50`; `mode=graph` (+ token) | a case-variant member is **never** a token refusal; an out-of-set token **is** a `400`; the `1..=50` upper edge is **in** range; **no** `502`/`500` and neither unreachable code | `mode=FLaT` → `503` + `engine_unavailable` (not a token refusal); `mode=bm25` → `400` + `mode must be flat, graph, vector, or hybrid (got "bm25")`; `topK=50` → `503` + `engine_unavailable` (inside the bound); `mode=graph` → `200` with `event: result\ndata: {"type":"result","result":{"query":"hello","results":[],"engine":"gnosis","citations":[],"trace":{"Graph":[]},"blocked_by":null}}\n\nevent: done\ndata: {"type":"done"}\n\n` (readiness skipped). Every probe: `fields=1`, **no `502`, no `500`, neither `embedding_unavailable` nor `vector_index_unavailable`** | **PASS** |
| 17 | `SSW-17` | §4.3.1 (the `HEAD` non-goal — `(a)` the pinned media type on `HEAD` and `(b)` that the handler runs at all are **explicitly UNASSERTED**); §1.2 row 7; §10 item 7 | **cell 2**: `HEAD /rag/stream?query=hello` + token — **record only, no term** | **no assertion of this unit's is made about the head**; only that **an** HTTP status line comes back is recorded | **RECORD ONLY, NOT SCORED**: `503`; CT `'text/event-stream' fields=1`; head `['content-type: text/event-stream', 'content-length: 97', 'connection: close', …]`; **body empty (len 0)**, as HTTP requires of a `HEAD`. **No claim about the pinned media type or the handler's run is read from this row** (§4.3.1 forbids it; `NV-6` in §5) | **PASS** (as a non-cell record) |
| 18 | `SSW-18` | §3.1 (the pin's three homes) + §4.4's freeze list | **doc-layer probe**: `p2-gnosis-server.md`, `engine-wire-contract.md`, `sse-response-surface.md` | the pin's verbatim text is in force in all three homes and the unit contract still names both `file:line` authorities | `p2` `:1486-1490` reads *"**Every SSE response carries `Content-Type: text/event-stream` — exactly that media type, with no `charset` parameter:** …"*; the wire contract `:411-415` reads the same verbatim; `p2` §10's route row carries *"every response carries `Content-Type: text/event-stream` exactly"*; `sse-response-surface.md` still names `p2-gnosis-server.md:1463-1468` and `engine-wire-contract.md:399-403` | **PASS** |

**Totals: 18 scenarios — 18 PASS / 0 FAIL / 0 PARKED; no row was skipped, weakened or parked.**

### 3.1 The four recorded negative controls (§4.3 rows 4–6 — the neighbours this unit must not move)

| probe | observed |
| --- | --- |
| `POST /rag/stream?query=hello` + token (wrong verb) | `405`; no `content-type`; empty body (axum's own) |
| `GET /no/such/route` + token (unknown path) | `404`; no `content-type`; empty body (axum's own) |
| `GET /rag/stream?query=hello` + a **well-formed but wrong** token (`0`×64) | `401`; `content-type: application/json` (1 field); `{"code":"unauthenticated","message":"the transport token was not accepted"}` — **no frame** |
| `GET /engine/status` **token-less** (the ONE exempt route) | `200`; `content-type: application/json`; the health report (this is the readiness gate every spawn used) |

## 4. What each group of rows establishes for the unit

| clause of the contract | live rows | reading |
| --- | --- | --- |
| `C-1` term 1 (status `200` unchanged) | `SSW-01`, `SSW-02`, `SSW-08`, `SSW-09`, `SSW-11`, `SSW-16` | **GREEN** |
| `C-1` term 2 (the pinned media type, **exactly once**) | every `200` above | **GREEN** — all read `text/event-stream`, `fields=1` |
| `C-1` term 3 (frame bytes and **sequence**) | `SSW-01` (`[result, done]`, frame 1 byte-equal to the printed payload), `SSW-02` (`[error, done]`) | **GREEN** |
| `C-1`'s S-1 no-`embed` hermeticity term | `SSW-01` (`embed_calls=0`, absolute) | **GREEN** |
| `C-2` term 1 (status through the §11 map) | `SSW-03` (`503`), `SSW-04`/`SSW-05`/`SSW-15` (`400`) | **GREEN** |
| `C-2` term 2 (the same pinned media type, exactly once) | `SSW-03`…`SSW-06`, `SSW-10`, `SSW-15` | **GREEN** |
| `C-2` term 3 (one `error` frame, the constructible equality) | `SSW-03`, `SSW-04`, `SSW-05`, `SSW-06` — four **byte-equal** frame strings | **GREEN** |
| `F-1`/`F-2`/`F-3` (the three counted `C-2` states, each with its pinned probe) | `SSW-03`, `SSW-04`, `SSW-05` | **GREEN** |
| `F-4m` (the sibling renderer's own wire cell; spawn-independent) | `SSW-06` (cell 2) **and** `SSW-10` (cell 1) — identical bytes | **GREEN** |
| `F-4n` (the empty query wins) | `SSW-15` | **GREEN** |
| `F-5`/`F-6` (the unreachable set) | `SSW-16` — no `502`, no `500`, neither unreachable code | **GREEN** (negative on the reachable set only) |
| `C-3` row 4 (token-less `401`) and row 6 (`/changes`) | `SSW-07`, `SSW-08` | **GREEN** |
| `C-8` (ordering and precedence) | `SSW-04`/`SSW-05` (validation before readiness), `SSW-06`/`SSW-10` (mode before readiness), `SSW-11`/`SSW-15` (empty query wins), `SSW-16` (`graph` skips readiness) | **GREEN** — the precedence rules are **measured**, not assumed |
| `C-5` (the `Transport` arm stays JSON — **shape only**) | `SSW-14` | **GREEN** as shape; its behaviour is `NV-1` (§5) |
| `C-6`/§0 (the two arms' construction shape) | `SSW-12`, `SSW-13` | **GREEN** as shape only |
| the pin's own text (the authority tested against) | `SSW-18` | **GREEN** (doc integrity, not an engine behaviour) |
| the auth layer's own clauses (§10 clauses 1–3) | the token order of §2.2 item 3 (`token<ready: True` on both spawns), the token-less `401`s, the exempt `/engine/status` | **GREEN** |

## 5. The NOT-VERIFIED cells — which stay NOT-VERIFIED, and **why** (none is a silent omission)

The set's own §4 lists 8 cells. **All 8 stay NOT-VERIFIED, each for its documented structural reason — and this
pass adds a measured corroboration where one exists.** No `NV` cell was promoted to a green, and none was
counted in the 18.

| # | the doc-pinned cell | status after this live pass (the structural reason) |
| --- | --- | --- |
| **`NV-1`** | §4.5's `Transport(_)` arm behaviour (stays `application/json`) | **STILL NOT-VERIFIED — structurally unobservable from a spawned bin.** §4.5 items 2–3: the branch is unreachable today (the SSE decode constructs only `QueryDecodeError::Validation`; every `Transport` constructor lives in `decode_query_post`), so its `application/json` is never observable at the wire. **Live corroboration added:** the arm was read as text (`SSW-14`) and carries no SSE literal; no probe of this set can make it run, and this pass **invented no probe shape** to try. |
| **`NV-2`** | §4.2's `F-6` row (the status term's `None` fallback ⇒ `500`, defensive only) | **STILL NOT-VERIFIED** — §4.2 F-6's own words: not reachable today (`server_status` is total over all 22 variants). **Live half covered:** `SSW-16` observed **no `500`** on any probe, which is a negative on the reachable set, never a construction of the fallback. |
| **`NV-3`** | §4.2's `F-5` row — the other 20 §11 rows are unreachable from this route | **STILL NOT-VERIFIED as a cell** — §4.2 F-5 forbids deriving `502`/`embedding_unavailable`/`vector_index_unavailable` cells for this route. **Live half covered:** `SSW-16`'s four probes observed none of them. The 20-row unreachability claim is a **property of the store's `Err` set**, not a wire cell. |
| **`NV-4`** | §5.1 `P-SM-13`'s five §5.5 transport codes staying unchanged and disjoint | **STILL NOT-VERIFIED — a register/domain term homed on the property layer**; the codes are POST-path decode failures, and no probe shape of §7.4's cell set can exhibit them on this route. Not exercised here, not scored. |
| **`NV-5`** | §4.4 item 1's census/configuration freeze figures | **STILL NOT-VERIFIED as a cell** (its homes are `props_auth`/`props_a2`; §7.2 trap 1 forbids this unit adding a count site). **Reported as this pass's own text reading, not a cell:** `.route(` = **18**, `std::env::var(` = **4**, `var_os(`/`env!(`/`option_env!(` = **0**, `args()` = **1**, `route_bijection()` rows are the doc's figure (not re-derived here), and the `text/event-stream` literal occurs **4** times in `src/bin/gnosis_server.rs` (`:120` the helper's tuple entry, `:498` the success arm's `.header(…)`, `:963` the `/changes` builder, and one doc comment at `:891`). |
| **`NV-6`** | §1.2 row 7 / §4.3 row 7 / §4.3.1 — the `HEAD` verb: the media type on `HEAD`, and that the handler (and its audit append) runs at all | **STILL NOT-VERIFIED — and explicitly UNASSERTED by the unit's own text** (§4.3.1: both halves *"must not be read as asserted"*; a later pass wanting them falsifiable owes two new clauses and a new probe shape, refused as scope growth by §1.2 row 7). **Live half recorded only:** `SSW-17` answers `503` with `content-type: text/event-stream` (1 field) and an empty body — **recorded, NOT SCORED**, and no claim is read from it. |
| **`NV-7`** | §6.4's "order of landing" and §6.1's five-member/six-cell discharge set going stale | **STILL NOT-VERIFIED — a documentation/tracker obligation (§15: the supervisor's), not a wire observable.** `SSW-18` covers the pin half only. |
| **`NV-8`** | §7.2 trap 2's bin-scope configuration-read sweep (`std::env::var(` `== 4` over `src/bin/gnosis_server.rs`) | **STILL NOT-VERIFIED — its home is `props_auth`'s row and its subject is the bin**; §7.2 states no sweep walks `tests/` for `std::env` reads, so re-asserting it here would be exactly trap 1 (adding a second census site). Measured in `NV-5` as a figure, not asserted as a cell. |

**No cell could not run for lack of a live session** — the live session existed (two spawned bins, real HTTP) and
was used for all 14 wire rows. **The four shape/doc rows (`SSW-12`…`SSW-14`, `SSW-18`) and the `SSW-17` record
ran in their own layers by the set's own §1 layer split, and no row of this report claims a UI, MCP or
app-level observation.**

## 6. Findings

**No FAIL, and no live contradiction of the blind-greens set.** Three observations are reported for the
supervisor, none of them an engine defect:

1. **The set's §5 item 1's doc-precision note is confirmed live, not a defect.** The landed
   `StoreError::EngineUnavailable` rendering is the message `"engine is not ready"` (the live `503` frame),
   while §4.4 term 2 of the unit contract prints only the `code` and defers `message` to the variant's `Display`.
   A TestWriter who must build the equality has to obtain that string from somewhere; the set's own disclosure
   (its §5 item 1) already records this, and the live bytes agree with the set's corrected expectation.
2. **The set's §5 item 2's surface-split reading is confirmed live.** `GET /rag/stream?query=5` answers `200`
   with the result frame echoing `"query":"5"` — i.e. the numeric-looking param is **text** on the SSE surface,
   and `p2` §5.4's non-string-`query` refusal line is POST-payload-scoped. This pass invented no expectation here:
   it drove the set's corrected shape and reproduced its bytes.
3. **The doc's `F-4m` chain is reached live through the same helper as `C-2`.** §4.6's route-local renderer
   `sse_frame_response` (its `CONTENT_TYPE` slot carrying the literal at `:120`) is reached by the decode-error
   arm (`:489` → `:138`) **and** by the pre-stream `StoreError` arm itself (`:503-507`); the `Ok(stream)` arm
   carries its own `.header(…)` at `:498`. So the mode-400 cell (`F-4m`) and the `C-2` cells share one
   head-construction site in force — worth the supervisor's notice when the next pass re-reads §4.6's
   alternative-2 decision, and **not** a contradiction of any clause (the set's §5 item 3 describes exactly this
   chain).

**Nothing else is flagged.** Every other pinned observable — statuses, media types and their field counts, the
frame bytes and sequences, the precedence rules, the token-less `401`, the `/changes` cursor frame, the
negative controls — held on the live bin, twice, with no drift.

***(DOC-REVIEW gate 8, 2026-09-27 — ALL THREE FINDINGS ARE NOW DISCHARGED IN THE CONTRACT; this report's §6 is
kept verbatim as the gate-6 record.*** ***What the gate-8 pass landed, item by item:*** **note 1**
(`EngineUnavailable`'s `Display` spelling, `"engine is not ready"`) — **landed as a printed reading** in
`docs/specs/sse-response-surface.md` §4.4 term 2 and §19 (the equality's pin unmoved: the `message` term is
still the variant's own `Display`); **note 2** (`p2` §5.4's non-string-`query` line is POST-scoped on this
surface, so `?query=5` is text and answers `200`) — **landed as a surface-scope clause in the contract's §19,
with `p2` §5.4 unamended** (the table stays the POST payload's table; the SSE half is the `mode` token, and
`SSW-11` is the measurement); **note 3** (the pre-stream `StoreError` arm reaches the shared head site through the route's own sibling
renderer **`sse_decode_error_response`** rather than by calling `sse_frame_response` directly) — **already
covered** by the contract's §4.1 signature bullet and §13's CITATION block and now stated in one sentence at
§19's fourth clause. **A name note, so the record is exact:** the renderer's landed name is
**`sse_decode_error_response`** (`src/bin/gnosis_server.rs:131-141`, its `Validation` arm calling
`sse_frame_response` at `:138`) — this report's own §6 note 3 below spells it correctly, and the name is
recorded here only because the live report's §6 item 3 is the one place a reader might meet the chain without
the function's name. **No reading of the gate-6 pass is affected — the chain it observed is the landed one.***)***

## 7. Bottom line for the gate

- **The unit is LIVE-GREEN on its own layer.** `GET /rag/stream` carries `Content-Type: text/event-stream` —
  **exactly that media type, exactly once** — on **every** response this pass could produce: the mode-invalid
  `400`, the pre-stream `StoreError` frames (`503 engine_unavailable`; `400 validation_error` for the empty
  query and the out-of-range `topK`), and the `200` frame stream in both its success (`[result, done]`) and
  framed-failure (`[error, done]`) shapes, with frame bytes **equal to the contract's own constructible
  equalities**; the sibling `/changes` route and the token-less `401` are **unmoved** (`application/json`
  exactly, no frame); and §4.8's two precedence rules are **measured** at the wire.
- **18/18 PASS, 0 FAIL, 0 PARKED** across two whole-set runs with identical verdict rows, and **no
  live contradiction of the blind-greens set**.
- **The 8 NOT-VERIFIED cells stay NOT-VERIFIED**, each with the docs' own structural reason (§5) — **not one of
  them because "no live session was available"**: the session existed and drove every cell the wire can reach.
- **Not this report's to claim:** the lib/property-layer rows (`P-IM-49`, `P-SM-13`, `P-TP-11`, the census
  sweeps) and any app-level or rendered observation — this is a **headless backend**, and the reading here is
  only *"the spawned bin's head matches the text the pin already fixed"*.
