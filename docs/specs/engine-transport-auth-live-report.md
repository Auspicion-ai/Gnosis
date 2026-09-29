# `AUTH` (the engine's transport authentication) — **live-scenario report (gate 6)**

- **Unit:** **`AUTH`** — the transport-authentication unit: the `gnosis-server` boot generates a per-boot `32`-byte
  CSPRNG secret, hands it to the consumer as **one framed line on the consumer's own stdout pipe, BEFORE the bind**,
  and enforces it through **one outermost per-request layer wrapping the whole `router()`** — every route, with
  **only `/engine/status` exempt**.
- **Row executed:** **`R-L10`** — `docs/specs/p2-gnosis-server-live-pending-battery.md` **§3.6's main table** (the row
  at `:223`, the sixth row of the main table; §3.6's ROW-COUNT RECONCILIATION at `:198` reads **SEVEN**), whose
  criteria are `docs/specs/engine-transport-auth-spec.md` **§9.2 (i)–(viii)** (the row's four cells are that table,
  criterion for criterion). **The row was `CONTRACT-ONLY — NOT EXECUTED`; this pass EXECUTES it.** The spec's §9.2 is
  the authority for every expectation below; §7.3 pins the frame, §5.1 the `401`'s three bytes, §4.2 (d) the
  exemption, §4.6 the header grammar, §8 the fail-closed triggers, §9.2 note 6 the durable coverage gap.
- **Also executed here (the two obligations `R-L10`'s row and the contract name as *live-runner* work):**
  **(a)** §9.2 **note 6**'s **durable-mode** gap, closed by **instrument (1)** — a durable-backed spawn
  (`GNOSIS_SERVER_STORE_PATH` set to a **fresh** runner-created directory) run through the token-less/token-carrying
  pair, so *"an auth-on durable bin refuses a token-less request"* is now **OBSERVED**, not assumed; and
  **(b)** the **`R-L9` re-run obligation** of §9.3 note 2 (F-14) — re-executed live against the **auth-aware** bin
  (§8.2 below).
- **Gate:** **6 — live scenarios** (this artifact). **Layer (RCA-12): this report is the LIVE/ASSEMBLED evidence.**
  The lib layer is the node suite, re-read **and partly re-run** this pass (§6): at the pass's opening the suite's
  reading was `1109 passed / 3 failed / 1 ignored`, whose only failing target is the blind set's three **docs-side**
  REDs; **mid-pass (04:07:28) the `engine-wire-contract.md §14.5` appendix landed from another role, so the in-force
  reading measured later in the same pass is `1110 passed / 2 failed / 1 ignored` on `56` targets and the blind set is
  `33 passed / 2 failed` (`autg34`, `autg35` — §5.1/§5.3)**; `tests/auth_transport_conformance.rs` **8/8** and
  `tests/props_auth.rs` **8/8** were **re-run by this role** (both green). **No lib-level claim is made here and no
  live verdict below is a lib-level verdict.**
- **Driver:** live-scenario runner (this role). Scratch driver `/tmp/authlive/driver.py` (python3 stdlib, both of the
  child's streams piped). Evidence: `/tmp/authlive/run-final2.log` + `stdout-final2.txt` (**primary**, the final
  instrument), `run-final.log` / `run2.log` (two earlier whole-set runs with the narrower `(vi)` sweep),
  `/tmp/authlive/lib-crosscheck.log`, `/tmp/authlive/full-suite.log`, and the `R-L9` re-run's
  `/tmp/authlive/a2rerun-final.txt`. **The only repo files this pass writes are this report and `R-L10`'s status cell
  in the battery — no file was added to `src/`, `tests/` or any other `docs/specs/*.md`.**
- **Bin:** `target/debug/gnosis-server` — `cargo build --bin gnosis-server` ⇒ `Finished dev profile … in 4.01s`,
  exit 0; binary mtime **2026-09-27 03:52:11 -0500** and verified **newer than every file under `src/`**
  (`find src -name '*.rs' -newer target/debug/gnosis-server` ⇒ empty), i.e. it is the **current build of the landed
  `AUTH` code** — whose seam is `src/auth.rs` (276 lines, 6 items) and whose bin block is
  `src/bin/gnosis_server.rs:1236-1282`. **No `src/` file changed during this pass** (re-checked at its close), so
  every live observable below belongs to the same landed code.
- **Date:** 2026-09-27.
- ***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — **THE `33 passed / 2 failed` AND `1110 passed / 2 failed` READINGS ABOVE ARE THIS PASS'S PASS-TIME RECORD AND ARE SUPERSEDED IN FACT BY THE TWO DOCS-SIDE FIXES THAT FOLLOWED IT: the in-force reading is `tests/blind_auth_transport_greens.rs` **35/35** and the suite **`1112 passed / 0 failed / 1 ignored` on `56` targets, identical in both env states**.** What closed the two REDs — both named in this report's own §5.1/§5.3 — is: **(1)** §9.2 (iii)'s strict SSE half was **carved in the contract** (§9.2 note 8's `AUTH GREEN-STAGE FIX, 2026-09-27` clause: the strict `200 + text/event-stream` half is asserted only for `/changes`; `/rag/stream` is satisfied by any non-`401` outcome), on this report's and the blind set's two independent measurements, and the pre-existing transport defect behind it is **filed** as `docs/defects.md`'s `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE` row; and **(2)** the stale target-path cell (§6.2 row 1) was reconciled to the landed `tests/auth_transport_conformance.rs` (§6.2 row 15 is the dated record of the correction). **Instrument for this marker's own figures:** the 35/35 and the `1112/0/1` on 56 targets are the gate-10 briefed readings carried with this unit (gate 6 re-ran the set; gate 8 re-read it) and are **not re-derived by this pass** — no `cargo test` run was made here, and that limit is disclosed rather than papered over. **`R-L10`'s own verdict is unmoved by any of this:** **53 PASS / 0 FAIL / 0 PARKED**, three whole-set runs, the durable leg observed, and the `R-L9` re-run at 22/0/0 — the auth-on half of `R-L9` is thereby **discharged in fact**, which is the second half of the obligation §8.2 below records and of the `A2` carrier's conditioning marker (landed this pass: `docs/specs/a2-override-routes-live-report.md` §2.4 + §7.2 item 2). **Layer statement, stated once for the whole report:** this report is the **live/assembled HTTP surface** evidence; the node suite (`auth_transport_conformance`, `props_auth`, the blind set) is the **lib/source-text** layer; the durable leg of §9.2 note 6 is a **live/spawn** observation of the durable boot; and the **consumer's** half (the `EventSource`→fetch switch, the re-handshake rule, the fallback distinction) has **no engine-side proof** and stays the shell's (§10 clauses 3–5, §14 item 6). No cell of this report should be read as a durable-store-layer proof beyond that one leg.***)***
- **Token hygiene (stated once, because this artifact is repo-visible):** §7.4 forbids writing the secret to any
  artifact. **Every token value in this report is REDACTED** (`<64 hex>`); the raw frame lines exist only in the
  runner's scratch logs under `/tmp/authlive/`, and every boot quoted here is **dead** (killed by its own pid, §2.2).
  What is quoted is the frame's **shape**, the **byte**s of the refusal, and the **negative** evidence.

## 1. Verdict summary

| | count |
| --- | --- |
| verdict rows emitted (primary run `run-final2`) | **53** |
| **PASS** | **53** |
| **FAIL** | **0** |
| **PARKED** | **0** |

**Three whole-set runs** were made (`run-final`, `run2`, `run-final2` — the last with the widened `(vi)` sweep that
also covers the token-carrying `(iii)` responses: **25** responses swept instead of 18). **All three returned
`53 PASS / 0 FAIL / 0 PARKED`**; every token, port and timestamp differed per spawn, no observable verdict row
changed. The values quoted below are from `run-final2.log` unless a run is named.

**`R-L10` criterion coverage — every criterion of §9.2 (i)–(viii) executed, none skipped:**

| `R-L10` cell | verdict rows | outcome |
| --- | --- | --- |
| (i) the hand-over line is observable BEFORE the port answers | 3 (shape, ordering, cardinality) | **PASS** |
| (ii) `401` on every non-exempt class, token-less | 7 (CRUD, override, query, **both** SSE, **both** paged) | **PASS** |
| (iii) the same probes WITH the token reach the route | 11 (7 classes + the bare/query-bearing `/rag/stream` probes + the seeded CRUD probe) | **PASS** |
| (iv) the exempt route reachable WITHOUT the token | 8 (`200` + content predicate + 6 near-miss spellings + the query form) | **PASS** |
| (v) a wrong token is byte-identical to a missing one | 13 (11 failing presentation forms + byte-identity + the lib-renderer byte compare) | **PASS** |
| (vi) the token is on no response and not on stderr | 3 (response sweep, stderr sweep, stdout sweep) | **PASS** |
| (vii) a wrong verb ⇒ `401` then `405` | 4 (all four `POST /graph/…` rows) | **PASS** |
| (viii) an unpinned path ⇒ `401` then `404` | 2 (`POST /graph/nope`, `GET /no-such-route`) | **PASS** |
| §9.2 note 6 instrument (1) — a DURABLE-backed boot | 2 (frame + the `401`/not-`401` pair) | **PASS** |
| extra — `R-L9` satisfiability (an authenticated override request is admitted) | 1 | **PASS** |

**Live contradiction of the blind-greens / lib-level greens: NONE FOUND.** Every live observable agrees with the
`AUTH` clause it was derived from: the frame is the fixed prefix + 64 lower-case hex + one `\n`, **first**
frame-matching line and **the only** one, readable **before** the port answers; every token-less non-exempt probe of
every class is the pinned `401` with no SSE media type and no frame; the same probes carrying the token are never
`401`; the exempt route is `200`/`application/json` with exactly the seven keys and the six boolean subsystem keys
and no store content; all **eleven** failing presentation forms are **byte-identical** and identical to the lib
renderer's literal bytes; the token and every prefix (≥4) appear in **no** response and **nowhere** on stderr; the
`401`-then-`405` and `401`-then-`404` pairs hold on all four override rows and on the unpinned path; and a
**durable-backed** boot enforces the same layer. **Three observations (§5) are documentation-side and are reported,
not worked around; two of them are the SAME clauses the blind set's `autg34`/`autg35` REDs name, and this pass's
independent live instrument AGREES with the blind set's reading of them** — §9.2 (iii)'s strict
`/rag/stream ⇒ 200 + text/event-stream` half is unreachable on the row's own precondition (the blind set's `RED-2`,
confirmed live below), and the unit's target-path cell (`§6.2` row 1) names a file that does not exist
(`autg35`). **The blind set's third RED (`autg27`, the `engine-wire-contract.md §14.5` appendix) was an owed docs
cell that LANDED MID-PASS** (04:07:28, another role): it was red at this pass's opening and is **green in force** —
recorded in §5.3 because the tree moved under this run, and a reader must be able to see which state each figure was
measured in. **Neither of the two remaining REDs is an engine contradiction, and neither conditions any verdict of
this report.**

## 2. Exact commands and method

### 2.1 Commands

```bash
cd "/media/ryanr/Shared Files/Projects/Gnosis"
cargo build --bin gnosis-server            # exit 0, "Finished `dev` profile … in 4.01s"
python3 /tmp/authlive/driver.py run-final2.log        # the whole live set (primary evidence)
python3 /tmp/authlive/driver.py run2.log              # a second whole-set run (reproducibility)
# the lib-layer cross-check (this role re-ran these four targets):
cargo test --test blind_auth_transport_greens -- --test-threads=1     # 32 passed; 3 failed at pass-open →
                                                                      # 33 passed; 2 failed in force (§5.3)
cargo test --test auth_transport_conformance  -- --test-threads=1     # 8 passed; 0 failed
cargo test --test props_auth                  -- --test-threads=1     # 8 passed; 0 failed
cargo test --test blind_a2_override_routes_greens -- --test-threads=1 # 23 passed; 0 failed
# the R-L9 re-run (the AUTH-aware copy of the A2 live driver, §8.2):
python3 /tmp/authlive/a2-rerun.py inmemory gap durable
```

### 2.2 Spawn / teardown (exactly what was done)

1. **Spawn:** `target/debug/gnosis-server --port <ephemeral>` — the port is reserved by binding `127.0.0.1:0` and
   released (the bin binds loopback only; `TcpListener::bind("127.0.0.1:{port}")` is hard-pinned in `main`). Each
   whole-set run makes **two** spawns: **A** (in-memory, criteria (i)–(viii)) and **B** (the durable leg of §9.2
   note 6). Ports/pids of the primary run: **A** `--port 51117` (pid 3662744); **B** `--port 46409` (pid 3662775,
   `GNOSIS_SERVER_STORE_PATH=/tmp/authlive/authlive-store-yaei6slm`).
2. **Both pipes owned by the driver:** `stdout=subprocess.PIPE`, `stderr=subprocess.PIPE`, each drained by its own
   reader thread with a monotonic timestamp per line/chunk — this is what §9.2 **notes 4/5** require of the
   out-of-tree harness (the ordering half of (i) and the stderr half of (vi) ride the live driver, not any
   `cargo test` target).
3. **Hermeticity:** every spawn gets an environment with **`GNOSIS_SERVER_STORE_PATH`,
   `GNOSIS_SERVER_OLLAMA_URL`, `GNOSIS_SERVER_OLLAMA_MODEL` and `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS` REMOVED** (nothing
   is re-set for spawn A; only the fresh temp directory is set for the durable spawn B). So criteria (i)–(viii) run on
   **exactly the row's own precondition** — the **in-memory boot store (`Store::new()`), no store path, no provider,
   no shell, no `A1`/`A2`, no Astrographer app** — and `GET /engine/status` confirms it live
   (`"durability":"in-memory"`, `state:"Unavailable"`, `vector/embedding/reranker:false`).
4. **Fresh durable store path, and the warned-about artifact is untouched:** spawn B's path is
   `/tmp/authlive/authlive-store-yaei6slm`, created by this runner with `tempfile.mkdtemp` **per run** (the three
   runs used three different directories). **`/tmp/dd1_tw_store` was NOT read, reused or written by any leg of this
   pass** (it still carries its pre-`A1` `gnosis-derived.json`/`gnosis-store.json` bytes; a `format_version 1`
   artifact there is exactly the false-red trap the brief named, so it was avoided by construction — a fresh path
   each run is what makes the durable observable a *first* boot).
5. **Teardown:** every spawned bin is killed by **its own pid only** (`proc.kill()` on the `Popen` this runner
   created) — **no `pkill`, no `killall`, no pattern-based kill anywhere**. Verified after the runs: `pgrep -af
   gnosis-server` matches **no** `gnosis-server` process. The durable leg's temp directory is left for inspection
   under `/tmp/authlive/` (outside the repo; it contains only the artifact the boot wrote).
6. **`R-L9` re-run spawns (supplementary, §8.2):** four further spawns (`--port 34879/38993` in-memory,
   `--port 49333/60693` on `/tmp/authlive/a2rerun/durable-store` — a **fresh** directory created by that driver,
   whose artifact it deletes before writing), each killed by its own pid.

### 2.3 The requests

- **Class probes (§9.2 (ii)/(iii)) — one member of each of §2.5's five classes, with the two SSE paths and both
  paged reads as their own members:** `POST /documents` (C1 CRUD, a well-formed F2 envelope with
  `method:"createDocument"`), `POST /graph/communities` (C2 override, a `declareCommunity` envelope with
  `caller`+`authorship`), `POST /rag/query` (C3, `payload {query, args} §`), `GET /rag/stream` **and** `GET /changes`
  (C4, both), `GET /wikis/wiki-0/nodes` **and** `GET /wikis/wiki-0/edges` (C5, both). The token-less leg is byte-exact
  the same request as the token-carrying leg.
- **Envelope shape:** `{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":<token>,"args":{…}}}` —
  the shared decoder's own contract, so the token-carrying probes reach **their route's own** outcome rather than a
  decode-shaped artifact. The seeding call is the bin's own CRUD route (`POST /wikis`, → `200`, `wiki_id "wiki-0"`,
  `commitToken "1"`), so the paged reads are driven against a **non-empty** store.
- **Header forms for (v):** no header; `Bearer <64 hex, different>`; `Basic <the same 64 hex>`; empty value;
  whitespace-only; scheme-only (`Bearer`); two spaces; wrong length (63 and 65); an upper-case character; and the
  **repeated-header** form (the eleventh, sent over a raw socket so two `Authorization` values really reach the
  server) — all eleven, per §4.6/§5.1.
- **Exempt-route forms for (iv):** `/engine/status`, `/engine/status?x=1` (the query is not part of the compared
  path), and the six near-miss/variant spellings `/engine/status/`, `/Engine/Status`, `/ENGINE/STATUS`,
  `/engine/statuses`, `//engine/status`, `/engine/status/../documents`.
- **SSE handling:** the token-carrying SSE probes are read over a **raw socket** (the stream does not end): headers
  plus the first frames, with a 1.2 s read window; the token-less SSE probes complete normally (`401`), so their
  bodies are exact.

### 2.4 The auth state of this pass — the mirror image of the `A2` pass

`A2`'s live report (§2.4) had to record that the layer **did not exist** and that every probe was token-less. **This
pass runs with the layer landed and auth ON for every boot** (§8.3): the child writes the hand-over line on the pipe
this driver opened, the driver takes **all 64 characters after the fixed prefix** as an opaque token, and every
request **except** `GET /engine/status` carries `Authorization: Bearer <token>`. The A2 live report's §7.2
un-park trigger (*"when `AUTH` lands, re-run (vii) with the token and assert the `401`-then-`404` pair"*) is therefore
**fired and discharged** — §8.2 below.

## 3. Scenario table

`| criterion | the request | observed (live) | verdict |`

| criterion | the request | observed (live) | verdict |
| --- | --- | --- | --- |
| **(i)** the hand-over line | spawn the landed bin, `--port <ephemeral>`, stdout piped, store env removed | frame line `gnosis-server: transport token: <64 hex>\n`; **0 stdout lines before it**; remainder `re.fullmatch("[0-9a-f]{64}")`; exactly one `\n` | **PASS** |
| **(i)** ordering | read stdout **first**, then poll `GET /engine/status` (polling starts at spawn) | frame observed at **+0.0024 s**, first successful `200` at **+0.0221 s** — the frame is readable **before** the port answers | **PASS** |
| **(i)** cardinality | stdout drained to EOF after the kill | `stdout lines total: 1 ; frame-matching lines: 1` — the **first** frame-matching line is the **only** one | **PASS** |
| **(ii)** C1 CRUD | token-less `POST /documents` | `401`, `Content-Type: application/json` exactly, body `{"code":"unauthenticated","message":"the transport token was not accepted"}` | **PASS** |
| **(ii)** C2 override | token-less `POST /graph/communities` | same three bytes | **PASS** |
| **(ii)** C3 query | token-less `POST /rag/query` | same three bytes | **PASS** |
| **(ii)** C4 SSE | token-less `GET /rag/stream` | `401`, **no** `text/event-stream`, **no** frame, no partial stream | **PASS** |
| **(ii)** C4 SSE | token-less `GET /changes` | `401`, **no** `text/event-stream`, **no** frame | **PASS** |
| **(ii)** C5 paged | token-less `GET /wikis/wiki-0/nodes` | same three bytes | **PASS** |
| **(ii)** C5 paged | token-less `GET /wikis/wiki-0/edges` | same three bytes | **PASS** |
| **(iii)** seed | `POST /wikis` with the token | `200`, `{"method":"createWiki","resultVersion":2,"result":{"wiki_id":"wiki-0",…},"commitToken":"1"}` | **PASS** |
| **(iii)** C1 CRUD | `POST /documents` **with** the token | `400` `{"code":"invalid_envelope","message":"missing field \`title\`"}` — the route's own outcome, **never `401`** | **PASS** |
| **(iii)** C2 override | `POST /graph/communities` **with** the token | `400` `validation_error "a community requires at least one member node"` — its own outcome | **PASS** |
| **(iii)** C3 query | `POST /rag/query` **with** the token | `503` `engine_unavailable "engine is not ready"` — its own outcome (no provider on this row's precondition) | **PASS** |
| **(iii)** C4 SSE | `GET /rag/stream` **with** the token | `400`, `text/plain; charset=utf-8`, first frame `event: error / data: {"type":"error","code":"validation_error","message":"query must be non-empty"}` — **not `401`** (see §5.1) | **PASS** |
| **(iii)** C4 SSE | `GET /changes` **with** the token | **`200` + `text/event-stream`**, first frames `event: cursor / data: {"type":"cursor","cursor":"1"}` then `event: change …` | **PASS** |
| **(iii)** C5 paged | `GET /wikis/wiki-0/nodes` **with** the token | `200` `{"items":[],"total":0,"page":1,"page_size":20,"cursor":"1:2","watermark":"1"}` | **PASS** |
| **(iii)** C5 paged | `GET /wikis/wiki-0/edges` **with** the token | `200`, the same paged shape | **PASS** |
| **(iii)** SSE, strict half | `GET /rag/stream?query=hello` and `…&topK=1` with the token | `503` + `event: error … "engine_unavailable"` — its own outcome; a `200`+`text/event-stream` is unreachable without a READY engine (§5.1) | **PASS** |
| **(iv)** exemption | `GET /engine/status` with **no** header, from the cold child | `200`, `application/json`, keys exactly `[schemaVersion, idFormat, state, version, subsystems, lastError, durability]`, `subsystems` exactly the six `bool`s, body `{"schemaVersion":1,"idFormat":"opaque-string-v1","state":"Unavailable","version":"0.1.0","subsystems":{…},"lastError":null,"durability":"in-memory"}` — **no** id/`seq`/revision/cursor/path/token byte | **PASS** |
| **(iv)** near-miss | token-less `/engine/status/`, `/Engine/Status`, `/ENGINE/STATUS`, `/engine/statuses`, `//engine/status`, `/engine/status/../documents` | **`401`** on **all six** (byte-for-byte equality, no normalization, no case folding) | **PASS** |
| **(iv)** query form | token-less `/engine/status?x=1` | **`200`** — the query is **not** part of the compared path (§4.1 (d)), as pinned | **PASS** |
| **(v)** missing vs wrong | `POST /graph/nope`: no header / `Bearer <wrong 64 hex>` / `Basic <the same 64 hex>` | all three `401` `application/json` with the **same body** | **PASS** |
| **(v)** the other eight forms | empty, whitespace-only, scheme-only, two spaces, 63 chars, 65 chars, upper-case char, **repeated `Authorization`** | all `401` with the **same three bytes**; **1 distinct (status, Content-Type, body) triple across all eleven** | **PASS** |
| **(v)** lib byte compare | the observed body vs `src/auth.rs`'s `UNAUTHENTICATED_BODY` literal (read from the source text) | `observed == lib literal`, byte for byte: `{"code":"unauthenticated","message":"the transport token was not accepted"}` | **PASS** |
| **(vi)** responses | sweep every response of (ii), (iii), (iv) and (v) — **25** responses — for the token and **every prefix** | **no** hit at any prefix length **≥ 4** (the blind set's own convention, `blind_auth_transport_greens.rs:2121-2132`); the shortest matching prefix is **len 1**, disclosed as the trivial single-hex-digit artifact of a JSON body — §5.4 | **PASS** |
| **(vi)** stderr | the child's **piped stderr** drained to EOF after the kill | **0 bytes**; the token and every prefix are absent | **PASS** |
| **(vi)** stdout | stdout swept in full | the token byte-sequence occurs **exactly once** — in the one hand-over frame | **PASS** |
| **(vii)** wrong verb | `GET` on `/graph/communities`, `/graph/communities/x/summary`, `/graph/entities/resolve`, `/graph/facts/merge`, token-less and with the token | `401` → **`405`** on **all four**, each `405` carrying `Allow: POST` | **PASS** |
| **(viii)** unpinned path | `POST /graph/nope`, twice | `401` token-less → **`404`** with the token | **PASS** |
| **(viii)** unpinned read | token-less `GET /no-such-route` | `401` (**not** `404`) — auth precedes routing for an unknown path too | **PASS** |
| **§9.2 note 6** durable leg | spawn B with `GNOSIS_SERVER_STORE_PATH=<fresh temp dir>`; read the frame; `POST /rag/query` token-less and with the token | frame read; **`401`** token-less → **`503 engine_unavailable`** with the token; `GET /engine/status` reports `"durability":"durable"` | **PASS** |
| extra — `R-L9` satisfiability | `POST /graph/communities` with the token on the seeded store | `400 validation_error "a community requires at least one member node"` — **admitted by the layer**, i.e. the override route is reachable *through* auth | **PASS** |

## 4. Raw evidence

The load-bearing lines, verbatim from `/tmp/authlive/stdout-final2.txt` (tokens redacted, §7.4):

```
spawn A: target/debug/gnosis-server --port 51117 (pid 3662744), stdout+stderr piped, store env removed
frame line (raw): 'gnosis-server: transport token: <64 hex>\n'
stdout lines before the frame: []
(i.a) prefix='gnosis-server: transport token: ' token='<64 hex>' (len 64) one-newline=True
(i.b) frame@0.0024s poll200@0.0221s
status at first 200: {"schemaVersion":1,"idFormat":"opaque-string-v1","state":"Unavailable",
  "version":"0.1.0","subsystems":{"store":true,"graph":true,"lexical":true,"vector":false,
  "embedding":false,"reranker":false},"lastError":null,"durability":"in-memory"}

  C1 CRUD     POST   /documents          -> 401  application/json  body='{"code":"unauthenticated",
      "message":"the transport token was not accepted"}'
  C2 override POST   /graph/communities  -> 401  application/json  (same body)
  C3 query    POST   /rag/query          -> 401  application/json  (same body)
  C4 SSE      GET    /rag/stream         -> 401  application/json  (same body) (no SSE media type, no frame)
  C4 SSE      GET    /changes            -> 401  application/json  (same body) (no SSE media type, no frame)
  C5 paged    GET    /wikis/wiki-0/nodes -> 401  application/json  (same body)
  C5 paged    GET    /wikis/wiki-0/edges -> 401  application/json  (same body)

token-less GET /engine/status/             -> 401 application/json
token-less GET /Engine/Status              -> 401 application/json
token-less GET /ENGINE/STATUS              -> 401 application/json
token-less GET /engine/statuses            -> 401 application/json
token-less GET //engine/status             -> 401 application/json
token-less GET /engine/status/../documents -> 401 application/json
token-less GET /engine/status?x=1          -> 200

  missing header                     -> 401 application/json {"code":"unauthenticated","message":"the transport token was not accepted"}
  wrong token (64 hex, different)    -> 401 application/json (same)
  Basic <the same 64 hex>            -> 401 application/json (same)
  empty value                        -> 401 application/json (same)
  whitespace-only value              -> 401 application/json (same)
  scheme-only                        -> 401 application/json (same)
  two spaces                         -> 401 application/json (same)
  wrong length (63)                  -> 401 application/json (same)
  wrong length (65)                  -> 401 application/json (same)
  upper-case character               -> 401 application/json (same)
  repeated Authorization (11th form) -> 401 application/json (same)
  -> 1 distinct triple(s) across all eleven
  lib renderer literal (src/auth.rs UNAUTHENTICATED_BODY) = '{"code":"unauthenticated","message":"the transport token was not accepted"}'

  seed POST /wikis                        -> 200 {"…"result":{"wiki_id":"wiki-0","name":"auth-live"},"commitToken":"1"}}
  C1 CRUD     POST /documents             -> 400 {"code":"invalid_envelope","message":"missing field `title`"}
  C2 override POST /graph/communities     -> 400 {"…"error":{"code":"validation_error","message":"a community requires at least one member node"}}
  C3 query    POST /rag/query             -> 503 {"…"payload":{"code":"engine_unavailable","message":"engine is not ready"}}
  C4 SSE      GET  /rag/stream            -> 400 text/plain; charset=utf-8
        event: error\ndata: {"type":"error","code":"validation_error","message":"query must be non-empty"}\n\n
  C4 SSE      GET  /changes               -> 200 text/event-stream
        event: cursor\ndata: {"type":"cursor","cursor":"1"}\n\nevent: change\ndata: {"type":"change","cursor":"1","wikiId":"wiki-0","kind":"create_wiki",…}
  C5 paged    GET  /wikis/wiki-0/nodes    -> 200 {"items":[],"total":0,"page":1,"page_size":20,"cursor":"1:2","watermark":"1"}
  C5 paged    GET  /wikis/wiki-0/edges    -> 200 (the same paged shape)
  GET /rag/stream?query=hello            -> 503 text/plain; charset=utf-8  event: error … "engine_unavailable"
  GET /rag/stream?query=hello&topK=1     -> 503 text/plain; charset=utf-8  event: error … "engine_unavailable"

  GET /graph/communities           token-less -> 401   with token -> 405 (allow=POST)
  GET /graph/communities/x/summary token-less -> 401   with token -> 405 (allow=POST)
  GET /graph/entities/resolve      token-less -> 401   with token -> 405 (allow=POST)
  GET /graph/facts/merge           token-less -> 401   with token -> 405 (allow=POST)
  POST /graph/nope                 token-less -> 401   with token -> 404
  GET  /no-such-route              token-less -> 401

  POST /graph/communities with the token -> 400 validation_error "a community requires at least one member node"

responses swept: 25 ; hits at prefix len>=4: NONE
SHORTEST matching prefix: len 1 (a single hex digit occurs incidentally in any JSON body)
child stderr (raw, 0 bytes): ''

teardown of spawn A (pid 3662744, by its own pid only)
  stdout lines total: 1 ; frame-matching lines: 1
    stdout @0.0023s 'gnosis-server: transport token: <64 hex>\n'
  stderr to EOF: ''

=== §9.2 note 6, instrument (1): a DURABLE-backed boot ===
fresh durable store path (created by this runner): /tmp/authlive/authlive-store-yaei6slm
spawn B: target/debug/gnosis-server --port 46409 (pid 3662775) with GNOSIS_SERVER_STORE_PATH=/tmp/authlive/authlive-store-yaei6slm
  durable-backed boot hands the token over -- token=<64 hex>
  durable, token-less POST /rag/query -> 401
  durable, with token   POST /rag/query -> 503
  durable GET /engine/status -> 200 {…"durability":"durable"}
  durable child (pid 3662775) killed by its own pid ; stderr: ''

=== summary ===
verdict rows: 53  PASS: 53  FAIL: 0
```

**The negative that makes §7.4 falsifiable live, restated in this report's own terms:** the whole-set run made two
boots (each with its own fresh 64-hex token), swept **25** response bodies **and** response header lists across
(ii)/(iii)/(iv)/(v), read the child's stderr to EOF, and read its stdout to EOF — and the token, and every prefix of
it of four characters or more, appears **exactly once**, in the single hand-over frame on the pipe the driver itself
opened. That is the (vi) criterion, and it is the one negative a `cargo test` helper that leaves `stderr` dropped
**cannot** observe (§9.2 note 5).

## 5. Observations (documentation-side; no live contradiction, nothing silently dropped)

### 5.1 OBSERVATION — §9.2 (iii)'s strict SSE half for `/rag/stream` is unreachable on the row's own precondition (this pass's live instrument AGREES with the blind set's `RED-2`)

***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — **THIS OBSERVATION IS DISCHARGED; it is kept verbatim below as the pass's dated record, and its recommended edit was taken in a wider form.** The contract now carries the **carve-out** (§9.2 note 8's `AUTH GREEN-STAGE FIX, 2026-09-27` clause): the strict `200 + text/event-stream` half applies to **`/changes`** only, while `/rag/stream` is satisfied by **any non-`401` outcome** — on this report's and the blind set's two independent measurements, including the second, stronger one recorded here (even on a READY engine the route's success arm sends **no media type**, so the strict half is unreachable in *every* environment state, not only on the row's provider-free precondition). The pre-existing transport defect this observation identified is **filed**: `docs/defects.md`'s `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE` row (owner: the transport unit that owns the SSE surface; evidence `src/bin/gnosis_server.rs:484-490`, this pass's reading). `R-L10` (iii) therefore still scores **PASS** — the auth half (admitted, never `401`) is what the criterion proves — and the blind set is 35/35 in force.***)***

***(SECOND DATED MARKER (RE-DATING AMENDMENT TO AN ALREADY-DISCHARGED MARKER) — `SSE-RESPONSE-SURFACE`, 2026-09-27, the landing pass; `docs/specs/sse-response-surface.md` §6.1 member 2, this cell's range `engine-transport-auth-live-report.md:316`. The marker above is KEPT VERBATIM as the pass's dated record, per §6.1's never-delete rule. WHAT THIS SECOND MARKER CORRECTS, in one clause: the marker's own carried measurement — *"including the second, stronger one recorded here (even on a READY engine the route's success arm sends **no media type**, so the strict half is unreachable in *every* environment state, not only on the row's provider-free precondition)"* — is **FALSE IN ITS SECOND HALF** after this pass. In force: the `/rag/stream` success arm carries `Content-Type: text/event-stream` exactly (`src/bin/gnosis_server.rs:492-502`, the pinned builder chain's `.header(header::CONTENT_TYPE, "text/event-stream")` at `:498`), so `200 + text/event-stream` is **no longer unreachable by construction**; the strict half remains unreached by *this* report's probe for a different, still-live reason — the row's own provider-free precondition (§9.2 (i)) makes a READY engine impossible, so the route answers `503 engine_unavailable`. Its OTHER halves STAND and are unmoved: the `503`-half (the row's precondition, the readiness gate's own outcome) is unchanged; the observation's `400`-with-`text/plain` reading of the query-less shape is now a **dated** reading (the pre-stream arm is fixed, `src/bin/gnosis_server.rs:503-507`) while the criterion's own scoring (`R-L10` (iii) = **PASS**, the auth half is what it proves) is untouched; and the marker's **filed** pointer is **DISCHARGED — the defect is FIXED**, not filed: `docs/defects.md`'s `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE` row is **FIXED**, its evidence cell re-pointed to `src/bin/gnosis_server.rs:492-502`, and its sibling `P-5` with it.***)***

**Measured live:** on the row's precondition (in-memory boot, no provider) the engine reports `state:"Unavailable"`,
and `GET /rag/stream` **with the token** answers **`400`** with `Content-Type: text/plain; charset=utf-8` and an
SSE-shaped error frame (`query must be non-empty`); with a query string it answers **`503`** with an
`engine_unavailable` error frame. Only `GET /changes` produces the **`200` + `text/event-stream`** the strict cell
names. **The criterion as scored is a PASS**, because §9.2 (iii)'s own parenthetical governs — *"A route's own `4xx`
counts as PASS — the criterion is 'not `401`', i.e. that the layer admitted the request"* — and the refusal is
**not** a `401` and carries **no** `text/event-stream` when refused by the layer. **Where the docs are thinner than
the tree:** §9.2 (iii)'s action/pass cells read *"both SSE paths ⇒ **200** with `text/event-stream` and their own
first frames"* as an unconditional expectation, while the row's own precondition (no provider, §9.2 (i)) makes a
READY engine impossible — so `/rag/stream`'s `200` half is **structurally unreachable within `R-L10`'s own
precondition**. **This is exactly the blind set's `RED-2`** (`autg34`, "live criterion whose probe shape is
under-specified"), reproduced by this pass's independent driver: **the two instruments agree, and the fault is
docs-side, not engine-side.** **Recommended same-unit edit (doc-only):** state the SSE cell as *"`/changes` ⇒ `200` +
`text/event-stream` with its cursor/change frames; `/rag/stream` ⇒ its own outcome — `200` + `text/event-stream` on a
READY engine, else its own `400`/`503` error frame — never `401` and never a layer-produced `text/event-stream`."*

### 5.2 OBSERVATION — the spawn-site census in §2.7 predates the blind set's own driver (16 ⇒ 17 bin sites)

***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — **THIS OBSERVATION'S EDIT IS LANDED, in the form it recommended and in the contract's own convention: `engine-transport-auth-spec.md` §2.7 now carries a dated marker at its head stating the in-force census — **17** bin-target `Command::new` sites over **11** test files (**12** helper-resident + **5** inline), the blind set's own driver `tests/blind_auth_transport_greens.rs:679` being the 17th — with the `Command::new` sweep finding **19** matches (`17` bin sites + the `a1` test-binary re-exec + the `gnosis-eval` spawn) and the spec-pass `16`/`10` kept verbatim as the dated record.** This report's own §5.2 reading is corroborated and its *"13 files carry the frame prefix"* figure is confirmed by this pass's sweep (13 files, `tests/blind_auth_transport_greens.rs` included). **Two cells downstream of the census carry the same correction as pointers:** the contract's §6.2 row 12 (the obligation, discharged on all 17), §9.1 and §12 item 1, §14 item 10, §15's spawn row and §16.3's round-4 figures row. **The `17`/`11` reading also supersedes this report's own `19`-site sentence as a census figure** (19 is the raw `Command::new` sweep, not the bin-target census) — stated so the two numbers are not confused.***)***

`engine-transport-auth-spec.md` §2.7 pins **16** bin-target `Command::new` sites in **10** test files (plus the `a1`
test-binary re-exec and the `gnosis-eval` spawn, for the sweep's arithmetic of **18**). **Measured this pass:** the
`Command::new` sweep finds **19** sites — the **17** bin-target sites now include the blind set's own live driver
(`tests/blind_auth_transport_greens.rs:679`, added by the target the spec's §12 item 6 already counts as the
third new target), plus the `a1` re-exec (`:1976`) and the `gnosis-eval` spawn (`eval_harness.rs:802`). **No
behaviour is in question** (`§6.2` row 12's *"read one framed line and attach the token"* obligation is discharged by
all 17 sites — verified by source text: **13** files carry the frame prefix, the `.stdout(Stdio::null())` sites are
gone, and `blind_a2_override_routes_greens` 23/23 plus this pass's own live run exercise the spawn path), but
§2.7's *"16 sites / 10 files"* and its `16 + 1 + 1 = 18` arithmetic are the spec-pass figures and are **superseded in
fact** by the blind set's arrival. **Doc-side; no live criterion moves.**

### 5.3 OBSERVATION — the blind set's RED count moved from three to two **during this pass** (the `autg27` docs cell landed), leaving `autg34`/`autg35`

***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — **BOTH REMAINING REDs ARE NOW CLOSED AND THE SET IS `35/35` IN FORCE; the `33/2` state this section measures is kept verbatim below as the pass's dated record of a moving tree.** `autg34` was closed by the contract's §9.2 note 8 carve-out (§5.1's marker above) plus the filed defect row `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE`, and `autg35` by reconciling the pinned path to the landed `tests/auth_transport_conformance.rs` (the contract's §6.2 row 1 and §15 cells, with §6.2 row 15 as the dated record). The suite's in-force reading is `1112 passed / 0 failed / 1 ignored` on `56` targets, identical in both env states (carried from the gate-10 figures for this unit, **not re-derived by this pass**). The section's own dating convention stands and is worth keeping: **figures in a live report must be dated against the tree state they were measured in** — everything in this report other than the two docs-side observations and the blind-set counts belongs to the unchanged `src/` build of its pass.***)***

**At this pass's opening** the blind set read **32 passed / 3 failed** (`autg27`, `autg34`, `autg35`), matching the
figure this pass was briefed with. **Measured later in the same pass: 33 passed / 2 failed** — `autg27` is
**green**, because the `engine-wire-contract.md` **§14.5** consumer appendix it probes **landed mid-pass**
(file mtime **2026-09-27 04:07:28 -0500**, an in-flight edit by another role; `### 14.5 Appendix — the
consumer-facing interface of the transport-authentication unit (AUTH)` is now at `engine-wire-contract.md:2075`,
with §10's six clause names). **The two REDs in force** are `autg34` (§5.1's §9.2 (iii) SSE over-spec) and
`autg35` — the stale target path in the unit's own edit list (`§6.2` row 1 names
`tests/gnosis_server_transport_auth_conformance.rs`; the landed target is `tests/auth_transport_conformance.rs`,
and that landed target is itself **8/8** green). **Neither is an engine contradiction, neither conditions any
verdict of this report, and the suite's own reading moved with them** (`1109 passed / 3 failed / 1 ignored` at
pass-open → **`1110 passed / 2 failed / 1 ignored` on `56` targets** in force, re-measured by this role with
`cargo test --no-fail-fast -- --test-threads=1`). **The blind set's own source file was also edited mid-pass**
(`tests/blind_auth_transport_greens.rs`, mtime **04:02:20**), so a reader reconciling figures should date them:
everything before 04:02 belongs to the `32/3` state, everything after 04:07:28 to the `33/2` state. **Disclosed
because a live pass must not silently adopt a moving target:** every other figure in this report is a live
observable from a dead spawn against the unchanged `src/` build and is unaffected.

### 5.4 DISCLOSURE — the `(vi)` prefix sweep's convention, stated so the negative is not over-read

§9.2 (vi) says *"the token **and for every prefix of it**"*. A **one-character** prefix of a hex token is a single
hex digit, which occurs incidentally in any JSON body (the observed run's token began with a character that appears
in `"message"`); a literal sweep from length 1 would therefore be vacuously RED for every implementation and could
never be a pass criterion. This pass sweeps **1..=64** and reports the **shortest** matching length (**1**, trivial)
while scoring the criterion at **prefix length ≥ 4** — the same convention the landed blind set uses
(`blind_auth_transport_greens.rs:2121-2132`: *"a one-character prefix of a hex token is not an oracle"*), and the
same length class the spec's own §5.2 oracle argument requires. **No hit exists at any length 4..64.**

## 6. Layer statement (RCA-12) — what this report is, and what it is not

- **This report is the live/assembled evidence.** Everything above was observed over HTTP (and over the child's own
  two pipes) against a **spawned `gnosis-server`** process: the hand-over frame and its ordering, status codes,
  header sets, response bodies, the byte-identity of eleven failing presentations, both SSE paths' frames, the
  exempt surface, the stderr negative, and a durable-backed boot.
- **It is APP-green for `AUTH`'s assembled half.** The bin's **single** wrap call over the whole `router()` is what
  the observed `401`-matrix quantifies over, the hand-over is what the frame line evidences, and the `401` bytes are
  the **lib renderer's** bytes served through the assembled binary (byte-compared in §3 (v)) — i.e. the layer is
  applied by the boot, not merely constructible in the lib.
- **The lib layer is the node suite, and this report claims none of it.** Re-read and partly re-run this pass:
  `tests/auth_transport_conformance.rs` **8/8** and `tests/props_auth.rs` **8/8** (both **re-run by this role**,
  green), `tests/blind_auth_transport_greens.rs` **33/2 in force** (`32/3` at pass-open; its two remaining REDs are
  §5.1/§5.3's docs cells), and the suite's own reading **`1110 passed / 2 failed / 1 ignored` on `56` targets**
  (`1109/3/1` at pass-open), whose only failing target is that blind set.
- **The table-level facts** (`route_bijection()` = 21 rows *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **`22` in force** (`src/server.rs:86-126`)*), `ENGINE_ENDPOINTS` = 11, the 18 `.route()` calls *(**same marker: **`19`** in force, `src/bin/gnosis_server.rs:1042-1081`; the observation this report records is that unit's own and is re-scored by nothing here***), the
  five configuration reads, the six seam items' spellings, the constant-time comparator's source text) are **not
  HTTP-observable** and are **not claimed here**; their homes are the register's rows (`P-IM-44`…`P-IM-48`,
  `P-SM-12`, `P-TP-10`) and the conformance/blind targets.
- **§8's three fail-closed triggers are NOT exercised live, by the contract's own disclosure** (§8.2: *"A live spawn
  cannot exercise any of the three triggers on the landed bin"* — the bin always generates 32 bytes, the writer
  succeeds and the constructor is handed valid bytes). Their homes are the lib seam's `Err` arms (`autg04`,
  `autg07`, `autg09`) and the bin's call **shape** by source text (`P-IM-44` limb (c)). **This report asserts no
  live refusal for them.**
- **No MCP and no GUI clause applies.** Gnosis is a **headless HTTP backend** with **no MCP surface and no GUI
  surface** (`AGENTS.md`); D4 parity lives at the Astrographer shell. The "MCP/UI tools" this gate would drive at
  the shell layer are, for this repo, the HTTP routes above. **The MANDATORY-FOR-UI clause (RCA-11) therefore has no
  subject here**, and the same holds for the **user-flow-audit matrix** duty (D-GP-UFA): **`docs/specs/` carries no
  `user-flow-audit.md` in this tree** (measured: `ls docs/specs | grep -i user-flow` ⇒ no match), so there is no
  §5.U matrix to map and no §6.1 matrix-with-verdict report is owed by this pass — no UI-overhaul unit, no parked
  UI battery, and **no park of that class is claimed or made.**
- **What the live layer adds that no in-process target can show:** that the **boot** wraps its router and hands over
  the token **before the bind**; that a **durable-backed** boot enforces the same single layer; and that the refusal
  happens **before route resolution** for both a wrong verb (`405`) and an unknown path (`404`).

## 7. What could NOT be run, and why (nothing is silently dropped)

1. **§9.2 (iii)'s strict `/rag/stream` `200` + `text/event-stream` half** — **structurally unreachable on the row's
   own precondition**: the row spawns with `GNOSIS_SERVER_STORE_PATH` removed and no provider, so the engine is
   `Unavailable` and the route answers its own `400`/`503` error frame. The criterion was **scored PASS** as the
   layer's admission (never `401`, no layer-produced `text/event-stream`); the doc-side gap is §5.1, and it is the
   same clause the blind set's `autg34` reds. **Un-park trigger:** a `RagStore`-READY boot (a controlled provider)
   would let the same probe assert `200` + `text/event-stream` — a second precondition this row does not have.
2. **§8's three fail-closed triggers (1/2/3)** — **not exercisable from a live spawn by construction** (§8.2's own
   disclosure): the bin's generated declaration is always 32 bytes, the stdout write/flush succeeds, and the CSPRNG
   call succeeds. Their instruments are lib-level (`autg04`/`autg07`/`autg09` + `P-IM-44`'s source-text limbs).
3. **The token's per-boot regeneration** (§7.4) is **observed but not claimed as a criterion**: the two boots of the
   whole-set run (and the two boots of the `R-L9` re-run's durable phase) drew **different** tokens. §7.5 assigns
   the inequality claim to `P-IM-47`'s lib-level probabilistic row and explicitly **disclaims** a live/spawn
   instrument, so it is recorded here as an observation and **not** scored.
4. **The consumer-side appendix clauses** (§10 clause 3's *"`EventSource` cannot carry a header"* and clause 4's
   *"`401` is a handshake failure, never a silent degradation"*) — **consumer obligations with no engine-side
   observable** (§9.2 note 2, §14 item 6). Not scored; nothing was invented for them.
5. **The table-level counts and the seam's spellings** — not reachable over HTTP; lib-level homes named in §6.
6. **No MCP/UI surface exists to drive** — recorded in §6; Gnosis is HTTP-only, so nothing of the gate's UI-driver
   class is parked, missing or refused, and no `user-flow-audit` matrix exists to report against.

## 8. `R-L10`'s status as it now stands, `R-L9`'s re-run, and §3.6

### 8.1 `R-L10` — EXECUTED, and the battery's status cell is updated in this same pass

| item | observed state | needs an edit? |
| --- | --- | --- |
| **`R-L10` execution** | **EXECUTED** — three whole-set live runs, **53 PASS / 0 FAIL / 0 PARKED** each, every §9.2 criterion (i)–(viii) exercised, plus §9.2 note 6's durable leg and the `R-L9` satisfiability probe | **YES — the row's status words** |
| `R-L10`'s status cell **read** | *"**CONTRACT-ONLY — NOT EXECUTED** (executed ZERO times; no criterion of this row is reported as passing)"* — now false | **YES — done in this pass** (§8.3) |
| the row's park reason *"its park reason is NONE in kind … the row holds only on this unit's own code"* | **unchanged and now discharged**: `AUTH`'s code **is landed** (`src/auth.rs`, the step-14b block at `src/bin/gnosis_server.rs:1236-1282`, `getrandom = "0.2"` at `Cargo.toml:29`) | **NO** (kept verbatim) |
| the row's precondition cell *"a running `gnosis-server` bin that serves `AUTH`'s layer — i.e. `AUTH`'s code … which is **OWED**"* | false in fact: the code is **LANDED** and the layer is served (measured live) | **YES (supervisor/doc-review: same-unit precondition re-wording — the `A2` precedent's §8 practice)** |
| §3.6's **row count** | **SEVEN, unmoved**: `R-L4`'s own one-row table (**1**, `:141`) + the main table's **six** (`R-L5` `:218`, `R-L6` `:219`, `R-L7` `:220`, `R-L8` `:221`, `R-L9` `:222`, `R-L10` `:223`) ⇒ **`1 + 6 = 7`** ✔, matching the ROW-COUNT RECONCILIATION at `:198` | **NO — stays SEVEN** |
| §9.2 (iii)'s SSE cell; §2.7's spawn census; §6.2 row 1's target path | §5.1 / §5.2 / §5.3's doc-side observations | **YES (doc-only; supervisor's routing)** |

### 8.2 `R-L9`'s re-run obligation (§9.3 note 2 / F-14) — **SATISFIABLE, and DISCHARGED this pass**

§9.3 note 2 states the obligation exactly: *"the live runner must RE-RUN `R-L9` … after `AUTH` lands, against the
auth-aware bin, and record the new counts in the carrier"*, with the §6.2 row 12 helper edit as the mechanism half.
**Measured:** the helper half is landed (13 test files carry the frame prefix; the `.stdout(Stdio::null())` pins are
replaced by `.stdout(Stdio::piped())` + a framed read; the A2 blind target is 23/23). **The re-run itself was
executed:** a scratch **AUTH-aware copy** of `A2`'s own live driver (`/tmp/authlive/a2-rerun.py`, a copy of
`/tmp/a2live/driver.py` with exactly two changes — the child's **stdout is a pipe** and the hand-over line is read
before the readiness poll, and every non-exempt request carries `Authorization: Bearer <token>`; the durable phase's
store path is a **fresh** `/tmp/authlive/a2rerun/durable-store`, never `/tmp/dd1_tw_store`) was run over all three
phases:

```
$ python3 /tmp/authlive/a2-rerun.py inmemory gap durable
SPAWN pid=… port=34879 store=(in-memory)           token=<64 hex read from stdout>
SPAWN pid=… port=38993 store=(in-memory)           token=<64 hex read from stdout>
SPAWN pid=… port=49333 store=…/a2rerun/durable-store token=<64 hex read from stdout>
SPAWN pid=… port=60693 store=…/a2rerun/durable-store token=<64 hex read from stdout>
===== SUMMARY pass=22 fail=0 parked=0 total=22 =====
```

**`R-L9` re-run: 22 PASS / 0 FAIL / 0 PARKED — identical to its pre-`AUTH` execution**, with every criterion
unchanged and every request now carrying the token (had the driver not presented it, every non-exempt probe would
have been `401` and the 22 rows would have failed; the traversal-read control's clean `404/405` answers are the
sharpest witness of that, since a token-less probe answers `401` instead). **The carrier edit §9.3 note 2 asks for
is the supervisor's** (the dated re-run marker on `R-L9`'s status text in
`docs/specs/p2-gnosis-server-live-pending-battery.md`, keeping the pre-`AUTH` counts as the dated record) — this
report supplies the counts; **`docs/specs/a2-override-routes-live-report.md` also needs its §2.4/§7.2 conditioning
marker discharged**, since the state those cells described (*"the `AUTH` unit's layer does not exist"*) is now
measured false.

### 8.3 The `R-L10` status-cell update landed by this pass

The battery's `R-L10` row now reads, in place of *"**CONTRACT-ONLY — NOT EXECUTED** (executed ZERO times; no
criterion of this row is reported as passing)"*:

> **EXECUTED LIVE — `53 PASS / 0 FAIL / 0 PARKED`** (gate 6, 2026-09-27; carrier
> `docs/specs/engine-transport-auth-live-report.md`): every §9.2 criterion **(i)–(viii)** was exercised against a
> spawned **auth-on** bin (three whole-set runs, identical verdicts), plus **§9.2 note 6's durable leg** — instrument
> (1), now **OBSERVED** (`401` token-less / not-`401` with the token on a `durability:"durable"` boot) — and the
> **`R-L9` re-run** (`22 PASS / 0 FAIL / 0 PARKED` against the auth-aware bin). *(The superseded status text
> **"CONTRACT-ONLY — NOT EXECUTED (executed ZERO times; no criterion of this row is reported as passing)"** is kept
> here as the dated record, per this file's discipline.)*

**§3.6's row count stays SEVEN** (§8.1; `1 + 6 = 7`, re-measured by counting the row starts this pass).

## 9. Net for the supervisor

1. **`R-L10` is a live-gate PASS that has been EXECUTED — not parked**: **53/53 verdict rows PASS, 0 FAIL, 0 PARKED**
   across three whole-set runs; the durable-mode coverage gap of §9.2 note 6 is **closed by observation**; and
   `R-L9`'s re-run obligation is **discharged in fact** (22/22) with the carrier edit owed to the battery's own role.
2. **No live contradiction of the blind or lib greens was found.** The one place the two instruments could have
   disagreed — §9.2 (iii)'s strict SSE half — is a **shared docs-side reading**, not an engine defect (§5.1); the
   blind set's remaining RED (`autg35`) is a docs cell (§5.3); and its third RED (`autg27`) **went green mid-pass**
   when `engine-wire-contract.md` §14.5 landed from another role, so the suite's in-force reading is
   **`1110 passed / 2 failed / 1 ignored` on `56` targets** (§5.3).
3. **The only edits this report asks for are documentation-side:** `R-L10`'s status words (**done here**), its
   *"code OWED"* precondition clause (§8.1), §9.2 (iii)'s SSE cell (§5.1), §2.7's spawn census (§5.2), §6.2 row 1's
   target path (§5.3), the `R-L9` re-run marker + the `A2` carrier's conditioning marker (§8.2). **Nothing on this
   row is parked, and no criterion was dropped.**
