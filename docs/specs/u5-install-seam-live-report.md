# `U5-INSTALL-SEAM-EPOCH` — **live-scenario report (gate 6)**

- **Unit:** **`U5-INSTALL-SEAM-EPOCH`** (`docs/specs/u5-install-seam-epoch.md`) — **Lane A**: the install-seam epoch
  invariant enforced inside `compose_boot_indexes` (capture → stamp with the **derived** epoch →
  **verify BEFORE the install** → `Ok(None)` on a mismatch, installing nothing); **Lane B**: the un-park conversion
  (D-D1's landing gave the bin a seedable durable store, so the boot-time build over a pre-bind corpus, the
  build-failure diagnostic and the failed-build status become **spawned-bin observations**).
- **Scenario set executed:** **`docs/specs/u5-install-seam-greens.md`** — its **14 scored scenarios** (`g01`…`g14`)
  plus its **7 NOT-VERIFIED cells** (§5 of that file, itemised in §7 here) — and the runnable embodiment
  `tests/blind_u5_install_seam_doc_greens.rs` (read for its **helper shapes** only; §2.4).
- **Gate:** **6 — live scenarios** (this artifact). **Layer (RCA-12): this report is the LIVE/ASSEMBLED evidence for
  Lane B and states plainly that Lane A cannot be live.** This repo is a **headless Rust backend with no MCP and no
  GUI surface** (`AGENTS.md` D4), so throughout this report **"live" means a spawned `gnosis-server` answering over
  raw TCP HTTP/1.1, or its own stderr file — never a rendered app**.
- **Bin:** `target/debug/gnosis-server` — `cargo build --bin gnosis-server` ⇒ `` Finished `dev` profile
  [unoptimized + debuginfo] target(s) in 0.04s ``, **exit 0**; mtime `2026-09-27 20:54:57 -0500`, size `86372152`,
  `sha256 = 14ff60d9c7f768f12d1fa8d6dc28a02dfafcb8ded525b7f8a11eec2ad66b67f7`; and
  `find src -name '*.rs' -newer target/debug/gnosis-server` ⇒ **empty**, i.e. the binary is the current build of the
  landed tree.
- **Driver:** live-scenario runner (this role). Scratch driver `/tmp/u5ise/u5ise_live.py` (+ `u5ise_extra.py`, its
  non-vacuity probe), scratch **lib seeder** `/tmp/u5ise/u5ise_seed.rs` compiled against the landed rlib
  (`rustc --extern gnosis=target/debug/libgnosis.rlib`), evidence transcripts `/tmp/u5ise/live-run-1.txt`,
  `live-run-2.txt`, `live-run-3-ambient.txt`, `extra-run-1.txt` (+ `live-results.json`, `extra-results.json`).
  **No repo file was written except this report; no `src/`, `tests/`, `Cargo.toml`, tracker or other `docs/specs/`
  byte was edited, and no live battery row was added.**
- **Date:** 2026-09-27.

## 1. Verdict summary

| | count |
| --- | --- |
| scored scenarios **live-executed** | **8** (`g01`, `g02`, `g09`, `g10`, `g11`, `g12`, `g13`, `g14`) |
| &nbsp;&nbsp;of which **spawned-bin HTTP/stderr** app observations | **7** (`g02`, `g09`…`g14`) |
| &nbsp;&nbsp;of which a fixture-level in-process probe (its cell is lib-shaped) | **1** (`g01`) |
| **PASS** | **8** |
| **FAIL** | **0** |
| **NOT-VERIFIED-LIVE** (structural, reason printed per cell in §7) | **6** (`g03`…`g08`) |
| scenarios **not executed for want of a session** | **0** — no park of that class exists in this report |

**Live contradiction of the blind-greens: NONE FOUND.** Every live observable agrees, byte-for-byte, with the
greens' expectation for the scenario it belongs to: the `P-IM-19` marker and the served `200`; the eight-term
`Degraded` status body; `503 engine_unavailable` (FS-8, never FS-14) on the failed-build boot; `Ready` +
`vector:true` + `200` with the seeded `(documentId, nodeId)` among the hits; `durability:"durable"`; and the
provider-free boot's `embedding:false`/`vector:false`/`503 engine_unavailable` with no marker. **Two documentation
drifts** (not greens contradictions) are recorded in §5 — one of them a sentence of the **unit's own contract**
that the live bytes falsify.

**Supporting re-run (not a live verdict, disclosed so nothing is credited twice):**
`cargo test --test blind_u5_install_seam_doc_greens -- --test-threads=1` ⇒
**`14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s`** — the shipped set is green in this
tree, and its `g09`…`g14` half *is* a spawned-bin observation (the harness spawns the same real bin). That run is
**the shipped set's own executable**; the live verdicts of §3 are this role's **independent** drive of the same
scenarios over the same binary, and a reader must not add the two counts together.

## 2. Exact commands, spawns, token handling and teardown

### 2.1 Commands

```bash
cd "/media/ryanr/Shared Files/Projects/Gnosis"
cargo build --bin gnosis-server                    # exit 0, "Finished `dev` profile … in 0.04s"
sha256sum target/debug/gnosis-server               # 14ff60d9…b67f7
find src -name '*.rs' -newer target/debug/gnosis-server   # empty ⇒ current build

# the lib seeder (§4.1 clauses 1–4), compiled against the landed rlib:
rustc --edition 2021 -O -L dependency=target/debug/deps \
      --extern gnosis=target/debug/libgnosis.rlib \
      --extern tokio=target/debug/deps/libtokio-dcb66a808b6fc476.rlib \
      -o /tmp/u5ise/u5ise_seed /tmp/u5ise/u5ise_seed.rs

python3 /tmp/u5ise/u5ise_live.py                   # run 1 (primary)  → 8 PASS / 0 FAIL
python3 /tmp/u5ise/u5ise_live.py                   # run 2 (clean)    → identical summary
GNOSIS_SERVER_OLLAMA_URL=http://127.0.0.1:9 GNOSIS_SERVER_OLLAMA_MODEL=ambient \
GNOSIS_SERVER_OLLAMA_TIMEOUT_MS=42 \
GNOSIS_SERVER_STORE_PATH=/tmp/gnosis-u5ise-ambient-must-be-ignored \
  python3 /tmp/u5ise/u5ise_live.py                 # run 3 (ambient)  → identical summary
python3 /tmp/u5ise/u5ise_extra.py                  # the 2-node non-vacuity probe → PASS

cargo test --test blind_u5_install_seam_doc_greens -- --test-threads=1   # 14 passed; 0 failed; 0 ignored
```

### 2.2 The fixture: the unit's own lib seeder (§4.1 clauses 1–4)

The seeder is a **standalone binary compiled against the landed rlib** and uses **only the public API** —
`gnosis::store::durable::{open_store, StoreConfig}` + the `RagStore` mutators, exactly the recipe `§4.1` clause 1
pins (and the same recipe the shipped target's `seed_durable`/`seed_corpus` helpers use):

```
StoreConfig::durable(<fresh per-scenario temp path>).with_provider_identity("ollama", "stub:latest")
open_store(&config) → create_wiki("u5ise") → create_document(...) → update_document(base_revision, graph)
   (the graph carries N value-bearing Content nodes + exactly one DocHead and one DocEnd edge)
read: durability() / epoch() / wiki_id / document_id / last_node_id
then drop the store and REOPEN the path (the §4.1 clause 2 self-check)
```

Observed, per scenario (`/tmp/u5ise/live-run-1.txt`, first lines):

```
first_open_outcome=Rebuilt { class: M4 }
durability=durable
epoch=3
wiki_id=wiki-0
document_id=doc-1
node_id=n1                 (n2 on the 2-node probe)
embeddable_nodes=1         (2 on the 2-node probe)
reopen_outcome=Rebuilt { class: M4 }
store-dir listing: ["gnosis-store.json"]
```

**Disclosed, not load-bearing:** the store-dir listing above is quoted as a *disclosure*; the **assertion** that the
derived cache is absent is the `Rebuilt { class: M4 }` reopen **plus** the behavioural discriminator (the marker and
the stub's one `POST /api/embed` on the rebuild boot — §3, `g02`). It is never used as the persist-exclusion
assertion (that is `A-5`'s, and `G-4`/`durable-store-spec.md:1411` forbids the file-name form for it). ***(PROOFREADER
gate, 2026-09-27 — COORDINATE RE-POINT: that file's `Store::persist_boot_derived_cache` row is at **`:1411`** in the
landed file (the pre-revision `:1409` this report carried is kept as the dated record); the row now also names the
landed writer at `src/store/durable.rs:892`, which is the coordinate this pass verified. **The G-4 rule this sentence
invokes is unmoved.**)***

### 2.3 Spawn, environment, token, requests, teardown

1. **Spawn:** `target/debug/gnosis-server --port <ephemeral>` — the port is reserved by binding `127.0.0.1:0` and
   released; the bin binds loopback only.
2. **Environment (hermetic by construction):** the child receives an **explicit** environment
   (`PATH` plus the scenario's `extra` pairs) — the **five documented configuration forms**
   (`GNOSIS_SERVER_OLLAMA_URL`, `GNOSIS_SERVER_OLLAMA_MODEL`, `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS`,
   `GNOSIS_SERVER_STORE_PATH`, and the `--port` CLI read) are **never inherited**. Run 3 exported all four env forms
   in the parent and the summary was identical; the ambient path `/tmp/gnosis-u5ise-ambient-must-be-ignored` was
   never created (`ls -d` ⇒ *No such file or directory*).
   - **spawn 1** (`g02`/`g09`/`g10`/`g11`): `GNOSIS_SERVER_STORE_PATH`, `GNOSIS_SERVER_OLLAMA_URL`(stub),
     `GNOSIS_SERVER_OLLAMA_MODEL=stub:latest` — **the exactly-three `extra` pairs of §4.1 clause 5's spawn-1 row**
     (no knob: neither cell bounds the probe).
   - **spawn 2** (`g12`/`g13`): the same three pairs (§4.1 clause 5's spawn-2 row).
   - **spawn 3** (`g14`): `GNOSIS_SERVER_STORE_PATH` **only**.
3. **Token:** the child's **stdout is piped** and its **first line** is read before anything is driven; the token is
   the remainder after the fixed prefix `gnosis-server: transport token: ` (`src/auth.rs:41`), and every
   authenticated request carries `Authorization: Bearer <token>` — including the readiness poll on
   `GET /engine/status`. **No request was ever sent before that line was read.**
4. **Requests:** raw `TcpStream`-style HTTP/1.1 (`Host`, `Authorization`, `Connection: close`, `Content-Type` +
   `Content-Length` for bodies), reading the **raw response bytes** and splitting head/body on `\r\n\r\n`, with
   chunked-transfer de-framing if the header asks for it. The `mode=vector` probe is the F2 envelope
   `{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"query":"alpha","mode":"vector","topK":10,
   "wikiId":"wiki-0"}}` (§3.3's parameter clause).
5. **Provider stub:** a loopback Ollama-compatible HTTP server: `/api/tags` ⇒ **`200 OK`** with
   `{"models":[{"name":"stub:latest","model":"stub:latest"}]}`; `/api/embed` ⇒ **`200 OK`** with
   `{"embedding":[1.0,0.0,0.0],"embeddings":[[1.0,0.0,0.0]]}`, or — in the fail-on-*k* mode — **`200 OK`** with
   `{"error":"stub: this embed fails"}` (a body **lacking `embeddings`**, §4.6's pinned failure shape: *vary the
   body, keep the 200*). Its call counter is used **only as the fixture diagnostic** the docs allow, never as the
   assertion (§4.6/§6 form 4).
6. **Teardown:** every child was killed by **its own `Popen` pid** (`os.kill(pid, SIGKILL)` — **no `pkill`, no
   `killall`, no pattern kill**), then `wait()`-ed and its stderr file read. Pids killed: run 1 `254109, 254162,
   254215`; run 2 `254911, 254964, 255017`; run 3 `255084, 255138, 255191`; the 2-node probe `254852`. Verified
   after the runs: `ps -eo pid,ppid,etime,cmd | grep -E "gnosis-server|u5ise"` ⇒ **no matching process**. All
   spawned store directories, stderr files and the run workdir (`/tmp/u5ise/run`) were removed; `ls -d
   /tmp/u5ise/run` ⇒ *No such file or directory*. The driver scripts and transcripts remain at `/tmp/u5ise/` for a
   later re-run and can be deleted.

### 2.4 What was reused from the shipped target, and what was re-implemented

Read for **helper shapes** only (the greens' §0 clause 2 precedent): the spawn's strip-then-apply order, the
hand-over-line read, and the stub's `/api/tags` + `/api/embed` bodies. This role's driver is its **own**
(`TcpStream`-class reader, its own stub, its own env construction, its own seeder binary); **no assertion of that
target was copied and no `src/` byte was read to decide an expectation** — the expectations above are the greens'
cells.

## 3. Scenario table (per scenario: cell · probe · expected · observed · verdict)

Byte-exact observations are quoted from `/tmp/u5ise/live-run-1.txt`; runs 2/3 are identical (`grep -c PASS` ⇒ **16**
in each transcript, i.e. the same 8 verdicts plus their summary lines). **No expectation was weakened, skipped or
re-phrased to reach a green.**

| id | the cell it derives from | exact probe (live) | expected (the pin) | observed (the bytes) | verdict |
| --- | --- | --- | --- | --- | --- |
| **`g01`** | §4.1 clauses 1–4 + clause 2's self-check | the lib seeder over a fresh durable path (public API only): `durability()`, reopen the path, list the corpus | `durability == "durable"`; reopen ⇒ `Rebuilt { M-4 }`; ≥ 1 embeddable node; no derived artifact written | `durability=durable`; `first_open_outcome=Rebuilt { class: M4 }`; `reopen_outcome=Rebuilt { class: M4 }`; `embeddable_nodes=1`; `epoch=3`; dir listing `["gnosis-store.json"]` | **PASS** *(fixture-level, in-process — its cell is lib-shaped; §6)* |
| **`g02`** | §4.1 clause 2 + §4.2 + §4.6's failure SHAPE | spawn the bin over the cache-absent seeded store with the spawn-1 `extra` set and a fail-on-**1st**-`embed` stub; `GET /engine/status`; read the child's stderr | the boot reaches the **rebuild** path (not a zero-`embed` `Loaded`): the `P-IM-19` marker is on **stderr**, the boot serves **200**, and the stub is reached ≥ 1 time | `HTTP/1.1 200 OK`; marker **present**; `stub requests = ['GET /api/tags', 'POST /api/embed']` (1 embed) | **PASS** |
| **`g03`** | `A-1` §3.1 clauses 1–5 + §2.2(iii)/(iv) | — **not live-runnable** (in-process `Arc<Store>` seam race) | — | — | **NOT-VERIFIED-LIVE** (§7.1) |
| **`g04`** | `A-2` §3.2 clauses 1–5 + §3.3's parameter clause | — **not live-runnable** | — | — | **NOT-VERIFIED-LIVE** (§7.1) |
| **`g05`** | `A-3` §3.3 clauses 1–5 + §3's preamble clause 2 | — **not live-runnable** | — | — | **NOT-VERIFIED-LIVE** (§7.1) |
| **`g06`** | `A-4` §3.4 clauses 1–4 + §3.7 | — **not live-runnable** | — | — | **NOT-VERIFIED-LIVE** (§7.1) |
| **`g07`** | `A-5` §3.5 clauses 1–4 + §2.4's persist row | — **not live-runnable** | — | — | **NOT-VERIFIED-LIVE** (§7.1) |
| **`g08`** | §2.4's persist row (non-discard direction) + §2.2(iv) limb 3 | — **not live-runnable** | — | — | **NOT-VERIFIED-LIVE** (§7.1) |
| **`g09`** | `B-1` §4.2; §4.6 `k = 1` only | **the same spawn-1 boot**: the child's stderr text + `GET /engine/status` | the literal `gnosis-server: boot vector-index build failed: ` on **spawned stderr**; the boot serves **200**; **no order asserted** | status `200`; marker **present**; stderr = 143 bytes, exactly the two lines quoted in §4 | **PASS** |
| **`g10`** | `B-2` §4.3's table + both ⚠ blocks; `p2` §5.8 (`:4033`'s always-200 row); `engine-wire-contract.md` §12 (V-8.2) | **the same boot**: the `GET /engine/status` body, element-wise | `Degraded` + core `true` + **`vector:false`** + **`embedding:true`** + `reranker:false` + the generic `lastError`, with `durability:"durable"` the **derived** eighth term | the byte-exact body of §4.1: all **eight** terms match the pin (not the `e04`/`wire_conformance:1177` probe-failure literal, which would have carried `embedding:false`) | **PASS** |
| **`g11`** | `B-3` §4.4; `p2` §5.9's precedence (`:2054`, `:2064`) + §11's map (`:1359`, `:1362`); battery F-1 note | **the same boot** (`Degraded`, not `Ready`): `POST /rag/query` with the F2 envelope and the pinned payload; read the **raw head** and the body | **`503`** with `payload.code == "engine_unavailable"` — FS-8, **never** FS-14 | `HTTP/1.1 503 Service Unavailable`; `{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"code":"engine_unavailable","message":"engine is not ready"}}` | **PASS** |
| **`g12`** | `B-4` §4.5 clauses 1–3; §3.3's parameter clause; §6 forms 7/8 | **spawn 2** over a seeded store with an all-`Ok` stub: `GET /engine/status`, then the `mode=vector` probe, then stderr | `Ready` + `vector:true`; `200` whose hits **include** the seeded identity (membership, non-empty); marker **absent** | `"state":"Ready"`, `"vector":true`, `"lastError":null`; `HTTP/1.1 200 OK` with `hits=[("doc-1","n1")]` (the seeded identity, `snippet:"alpha-1"`); marker **absent** from stderr; the stub saw `GET /api/tags` + **2** `POST /api/embed` (the build's corpus embed and the query's own embed) | **PASS** |
| **`g13`** | §4.1 clause 5's per-spawn `extra` table + clause 4 | the spawn-2 `extra` set (exactly three pairs) + `GET /engine/status` | `durability == "durable"` through the **existing fifth read**; the set is exactly three pairs | `extra = ['GNOSIS_SERVER_STORE_PATH','GNOSIS_SERVER_OLLAMA_URL','GNOSIS_SERVER_OLLAMA_MODEL']` (n=3); `"durability":"durable"` | **PASS** |
| **`g14`** | §4.1 clause 5 (*no URL ⇒ no provider at all*) + §4.4's FS-8/FS-14 split | **spawn 3** over a seeded store with **no** provider URL: status, the `mode=vector` probe, stderr | `embedding:false`; `vector:false`; probe `503 engine_unavailable`; marker **absent** | `"state":"Unavailable"`, `"embedding":false`, `"vector":false`; `HTTP/1.1 503 Service Unavailable` + `payload.code="engine_unavailable"`; stderr **0 bytes** | **PASS** |

**Additional live probe (not a scenario id; a non-vacuity strengthening of `g12`/`B-4` clause 2).** `X1`: a
**2-embeddable-node** seeded corpus (the `A-2` clause 4 non-vacuity shape), all-`Ok` stub, one spawn. Observed:
`"state":"Ready"`, `"vector":true`, `HTTP/1.1 200 OK`, and a hit set of **exactly two** entries carrying **both**
seeded identities — `[("doc-1","n1"), ("doc-1","n2")]` with `snippet` `"alpha-1"` / `"alpha-2"` (i.e. the index was
built over the seeded **pre-bind** corpus, from real persisted nodes, not an empty one). This is the `R-L3` (iii)
un-park in its strongest live form: membership is not satisfiable by a degenerate one-hit leg. **PASS**
(`/tmp/u5ise/extra-run-1.txt`).

## 4. Raw evidence (verbatim)

### 4.1 Spawn 1 — the failed-build boot (pid 254109; fixture `epoch=3`, cache absent)

Raw response head of `GET /engine/status`:

```
HTTP/1.1 200 OK
content-type: application/json
content-length: 285
connection: close
date: Mon, 28 Sep 2026 02:16:16 GMT
```

De-framed body (byte-exact, 285 bytes — the eight-term pin of `g10`):

```
{"schemaVersion":1,"idFormat":"opaque-string-v1","state":"Degraded","version":"0.1.0","subsystems":{"store":true,"graph":true,"lexical":true,"vector":false,"embedding":true,"reranker":false},"lastError":"a non-core subsystem (embedding/reranker) is unavailable","durability":"durable"}
```

Spawned **stderr** (143 bytes, in file order — **no order claim is made**, §4.2 of the contract withdrew it):

```
gnosis-server: boot vector-index build failed: embedding provider unreachable
gnosis-server: derived cache mismatch (M4), rebuilding the index
```

`POST /rag/query` raw head and body (`g11`):

```
HTTP/1.1 503 Service Unavailable
content-type: application/json
content-length: 121
connection: close
date: Mon, 28 Sep 2026 02:16:16 GMT
```
```
{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"code":"engine_unavailable","message":"engine is not ready"}}
```

Stub traffic on this boot: `GET /api/tags`, then exactly one `POST /api/embed` (which answered the failure body).

### 4.2 Spawn 2 — the all-`Ok` boot (pid 254162)

`GET /engine/status` head: `HTTP/1.1 200 OK`, `content-length: 227`.

```
{"schemaVersion":1,"idFormat":"opaque-string-v1","state":"Ready","version":"0.1.0","subsystems":{"store":true,"graph":true,"lexical":true,"vector":true,"embedding":true,"reranker":false},"lastError":null,"durability":"durable"}
```

`POST /rag/query` head: `HTTP/1.1 200 OK`, `content-length: 338`; body:

```
{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"query":"alpha","results":[{"document_id":"doc-1","node_id":"n1","score":1.0,"snippet":"alpha-1","source":"Local","parent":null,"stale":null}],"engine":"gnosis","citations":[],"trace":{"Vector":{"mode":"Vector","engine":"gnosis","top_k":10,"source":"Local"}},"blocked_by":null}}
```

Stderr: the single class line `gnosis-server: derived cache mismatch (M4), rebuilding the index` — **the marker is
absent** (`g12` clause 3), which is admissible only because the positive hits assertion above is carried with it.
Stub traffic: `GET /api/tags`, `POST /api/embed` (the build), `POST /api/embed` (the query leg's own embed through
the store's wired provider — §3's preamble clause 2, observed live).

### 4.3 Spawn 3 — the provider-free boot (pid 254215)

```
{"schemaVersion":1,"idFormat":"opaque-string-v1","state":"Unavailable","version":"0.1.0","subsystems":{"store":true,"graph":true,"lexical":true,"vector":false,"embedding":false,"reranker":false},"lastError":null,"durability":"durable"}
```
`POST /rag/query` ⇒ `HTTP/1.1 503 Service Unavailable` + `{"…","payload":{"code":"engine_unavailable","message":"engine is not ready"}}`; **stderr: 0 bytes** (no provider ⇒ no probe, no provider wired, no build, no marker).

### 4.4 The 2-node probe (pid 254852)

`POST /rag/query` body (abridged at the results array; full body in `/tmp/u5ise/extra-run-1.txt`):

```
"results":[{"document_id":"doc-1","node_id":"n1","score":1.0,"snippet":"alpha-1","source":"Local","parent":null,"stale":null},{"document_id":"doc-1","node_id":"n2","score":1.0,"snippet":"alpha-2","source":"Local","parent":null,"stale":null}]
```

## 5. Findings (documentation drift — **no live greens contradiction**)

### 5.1 FINDING (`U5`'s own contract, §4.2 — a sentence the live bytes falsify; needs a same-unit doc edit)

**Where:** `docs/specs/u5-install-seam-epoch.md` **§4.2** (the runtime-order withdrawal), clause: *"Moreover there
is **no second stderr line on this boot** to contrast with: the class diagnostic requires
`Ok(DerivedLoadOutcome::Rebuilt{..})` from `open_store` (`src/bin/gnosis_server.rs:1199-1203`) and the
**cache-absent-on-a-fresh-store** case (`M-4` at `epoch == 0`) is suppressed by `:1200`."* **This sentence is the unit contract's; the greens report does not carry it** (its §5 item 5 repeats only the
channel ground, and its `g09` row asserts presence + service and asserts no order), so nothing in the greens set
turns on it. The code's own comment at `src/bin/gnosis_server.rs:1196` names the same split — *"on a store that has
already committed — a fresh store's absence is normal"* — which is what makes the fixture's reading
single-valued below.

**Measured live, on the Lane B fixture this clause is about:** the spawn-1 boot's stderr carried **two** lines
(§4.1), the second being `gnosis-server: derived cache mismatch (M4), rebuilding the index`. The reason is visible
in the clause's own text: the suppression at `src/bin/gnosis_server.rs:1200` is `M4 && store.epoch() == 0` — i.e.
it suppresses the *fresh-store* case — while the Lane B fixture is a store the **seeder has already committed
against** (`epoch=3`), so its M-4 is **not** the `epoch == 0` case and the class line **is** printed. The premise
"cache-absent" is therefore conflated with "fresh", and on the pinned Lane B fixture the opposite holds.

**Not a greens contradiction, stated explicitly:** `B-1` asserts **presence + service and no order** (§4.2's own
withdrawal, honoured here), and the live boot satisfied exactly that — `g09` is **PASS**. The withdrawn order claim
was grounded on the three **different channels** (stdout token / stderr file / HTTP body), and *that* ground is
untouched by this finding. What is false is the **subsidiary sentence** that there is no second stderr line; the
conclusion it was used to support (the order pin stays source-text only) stands on the channel argument.
**Recommended same-unit edit:** re-word the sentence to *"the Lane B fixture's own M-4 is at `epoch = 3`, so the
class line at `:1199-1203` **is** printed beside the marker; the suppression at `:1200` covers only the
fresh-store (`epoch == 0`) case"* — keeping the present wording as the dated record. **No live behaviour is in
question, and no cell of the greens asserts the sentence.**

***(PROOFREADER gate, 2026-09-27 — THIS FINDING IS DISCHARGED AND THIS MARKER IS THE DISCHARGE RECORD.** The
recommended re-word landed in `docs/specs/u5-install-seam-epoch.md` §4.2 (its own text now reads *"And the 'no second
stderr line on this boot' claim this sentence carried is FALSE on the Lane B fixture — corrected by the live gate
(gate 6, 2026-09-27)"*), so the contract and this report now say the same thing and **no drift remains between them**.
What the proofreader pass adds by measurement, so the record is complete: the report's two producer coordinates are
**correct on the landed tree** — `:1199-1203` is the `if let Ok(gnosis::DerivedLoadOutcome::Rebuilt { class }) =
&load_outcome { … eprintln!("gnosis-server: derived cache mismatch ({class:?}), rebuilding the index") }` block, and
`:1200` is the suppression condition `if !(*class == gnosis::DerivedMismatch::M4 && store.epoch() == 0)` — and the
code's own comment at `:1196` reads *"a store that has already committed — a fresh store's absence is normal"*. **The
withdrawn order claim stays withdrawn (`B-1` asserts presence + service and no order), and the greens' `g09` verdict
stays PASS; nothing in this report's §1 verdict summary, §3 table or §7 dispositions moves.***)***

### 5.2 LATER LIVE CONFIRMATION of the greens' §6.1 doc-drift finding (the `RagResult` item's wire keys)

The greens report §6.1 discloses that `RagResultItem`'s landed serde body emits **`document_id`/`node_id`** while
the contract's wire comment (`p2` §7.5's battery cell; `engine-wire-contract.md`'s `RagResult` sketch) spells the
same fields **`documentId`/`nodeId`**. **This pass confirms it live, twice:** §4.2's body carries
`{"document_id":"doc-1","node_id":"n1",…}` and §4.4's carries both `document_id`/`node_id` pairs. **No scenario of
the greens set fails on it** — `g12`'s helper accepts either spelling and the asserted *value* (the seeded identity)
is unchanged — so this is **drift in a field name outside this unit's surface** (F2/U6 wire territory), reported
here as the same finding the greens already raised, now with live proof bytes. **A later probe of this suite must
keep the dual-spelling read** (`§7` item 1 of the greens).

## 6. Layer statement (RCA-12) — what this report is, and what it is not

- **This report is the LIVE/ASSEMBLED evidence for Lane B.** Everything in §3's `g02`/`g09`…`g14` rows was observed
  against a **spawned `gnosis-server`**: the boot's own stderr file, raw HTTP/1.1 status lines and headers, the
  de-framed bodies, and the hit identities served from a corpus that was seeded **before** the boot (so the index
  was built **before the bind**). It is **APP-green for the Lane B half** — the marker diagnostic, the failure-branch
  status, the FS-8 refusal, the seeded-corpus hits, the derived `durability` and the provider-free boundary.
- **`g01` is a fixture-level in-process observation, not an app observation.** Its probe is lib-shaped by the
  greens' own layer table (§1.1's *"Fixture self-checks"*); it was executed against the landed lib through a
  standalone binary, and it is labelled as such rather than counted as live.
- **Lane A (`g03`…`g08`) is lib/behaviour, by the contract's own assignment** — §8.1's layer table
  (*"the race cell MUST NOT be a bin cell: no route can write before the bind (`:1263` vs `:1227`), so a spawned
  cell for it would be **structurally vacuous**"*) and §2.5 item 2 (*"the `Arc<Store>` is not shared with any
  mutator until `router(store)` … which is after the swap"*). **No live verdict is claimed for them and none was
  invented**; their evidence in this tree is the shipped target's re-run (14/14, §1) at the lib layer.
- **This report does not re-score the register.** `P-IM-50`/`P-IM-51`/`P-SM-14`/`P-TP-12` are the property
  layer's rows (`tests/props_u5_install_seam.rs`), and nothing here is a register case-count.
- **No MCP/UI surface exists to drive.** Gnosis is a headless HTTP backend (`AGENTS.md` D4): there is no assembled
  rendered app, no stage↔app-graph assembly, no DOM driver and no shell — so the **MANDATORY-FOR-UI clause (RCA-11)
  has no subject here**, and **no park of that class is claimed or made**. What the gate's *"MCP/UI tools"* would be
  at the shell layer are, for this repo, the HTTP routes and the bin's stderr — exactly what §3 drives.
- **`[x]`-discipline (the unit's §8.2):** no green above — live or lib — proves the install-seam invariant. **Only
  the pin's own text does.** The correct reading of this report is *"the observed assembly agrees with the pin the
  text already fixed."*

## 7. What could NOT be run live, and why (nothing is silently dropped)

### 7.1 Lane A's six cells (`g03`…`g08`) — **NOT-VERIFIED-LIVE, structural reason**

**The reason is the contract's own, and it is structural, not an absent session.** The race these cells inject (a
mutation committing inside the seam call) can only be constructed **at the lib seam**: `compose_boot_indexes` runs
**pre-bind**, on the single boot thread, over an `Arc<Store>` that is **not shared with any mutator until
`router(store)`** (`src/bin/gnosis_server.rs:1263`, after the swap at `:1227`) — §2.5 item 2, §8.1. There is
therefore **no HTTP surface, no route and no provider call** through which a live probe could move the store's epoch
inside the build window: by the time any request can be answered, the seam call has already returned. Confirmed
live in fact: the hand-over token line (and therefore the bind) comes **after** the seam, the marker and the persist
step; every authenticated request in this run landed on a boot whose seam call was over.
- `g03` (`A-1`, the mid-build **write**), `g04` (`A-2`, the mid-build **node delete**), `g05` (`A-3`, the no-race
  control), `g06` (`A-4`, the fail-on-*k* atomicity), `g07` (`A-5`, the persist exclusion), `g08` (the persist
  row's reverse): **all six are lib cells by construction**; a spawn cannot exhibit them.
- **The load branch's discard/ordering** additionally has **no behavioural witness at all**, live or lib (§3.6 of
  the contract, and §5 item 1 of the greens).
- **Their evidence in this tree:** the shipped target's re-run (§1) — green — and the greens' own mutation
  evidence (§4 of the greens report).

### 7.2 The greens' 7 NOT-VERIFIED cells (§5 of the greens report) — disposition

| greens §5 item | status in this pass | the structural reason (unchanged) |
| --- | --- | --- |
| 1. the load branch's DISCARD/ORDERING | **stays NOT-VERIFIED** | no injectable point in the window (an `fs::read`, a `serde_json::from_slice`, a per-vector rebuild and **no provider call**); a sleep-driven race is a forbidden form (§6 form 2) |
| 2. the `P-TP-12` source-text witness | **stays NOT-VERIFIED here** | it is a **source-text** (shape) witness at its own layer; it is not a live observation and it is not this role's artifact |
| 3. the discard's SILENCE (no new spelling, no `Err`, no wire code) | **stays NOT-VERIFIED as a cell** | the discard is silent by pin; its only observable form would be a source-text marker pin. **Incidental live corroboration (not the cell):** across all four spawns of this run the stderr files carried **only two** spellings in total — the `P-IM-19` marker (spawn 1) and the `derived cache mismatch (M4), rebuilding the index` class line (spawns 1 and 2), with spawn 3's stderr empty — and **no third, new spelling** appeared anywhere |
| 4. the in-process embedding cache across a discard | **stays NOT-VERIFIED** | no falsifiable instrument at its layer (a private field; `entries()` is `pub(crate)`; the entries are the store's own) — demoted to a non-executed argument |
| 5. the runtime ORDER of the marker and the status evidence | **stays NOT-VERIFIED** | the three things arrive on **different channels** (stdout token / stderr file / HTTP body) — `B-1` asserts presence + service and asserts no order. **See §5.1**: the *subsidiary* sentence of that clause is falsified live; the withdrawal's ground is not |
| 6. FS-14 `vector_index_unavailable` through a **live** bin on a READY store | **stays NOT-VERIFIED — its live home is structurally empty, and this pass corroborates it from both sides** | the bin produces exactly one READY boot family, and it always installs an index (`Ok(Some(…))`, an empty index included), so no live boot reaches `vectors: None` while READY. Observed live: every READY boot served `200` with hits (`g12`, `X1`), and every non-READY boot answered **FS-8** (`g11`, `g14`) — never FS-14. Its home is the lib instance the contract names |
| 7. the `A-1`/`A-2` pre-fix RED reading | **stays NOT-VERIFIED** | the tree already carries the fix; the pre-fix reading (`Ok(Some(..))` with a fresh index-bearing snapshot) cannot be reproduced without mutating the engine, which this gate forbids |

**No park in this report was made because "no live session was available":** every live-capable scenario *was*
driven (three whole-set runs + one extra probe), and every cell that remains unverified carries a **structural**
reason above.

### 7.3 Net for the supervisor

- **`U5-INSTALL-SEAM-EPOCH` is live-green for every scenario the live layer can carry: `8 PASS / 0 FAIL` on this
  role's own spawned-bin drive (`7` of them true HTTP/stderr app observations), and `14 PASS / 0 FAIL` on the
  shipped set's re-run in this tree.** The unit is **NOT green** for the six Lane A cells *at the live layer* — they
  are **lib-layer** cells by the contract's own split, and this report neither parks them for convenience nor
  claims them.
- **The unit is reported as LIVE-PASS (not parked), with two documentation drifts attached:** §5.1 (a sentence of
  `u5-install-seam-epoch.md` §4.2 that the live bytes falsify — the doc-review gate's to land) and §5.2 (the greens'
  own §6.1 `RagResult` key-spelling drift, now confirmed live twice — the pass that owns that wire cell's to fix).
- **No live battery row was added by this pass**; the battery's `§3.6` count is untouched, and no criterion of any
  other row is re-scored here.
