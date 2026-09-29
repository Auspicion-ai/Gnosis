# `U5-INDEX-AVAILABILITY` — **live-scenario report (gate 6)**

- **Unit:** **`U5-INDEX-AVAILABILITY`** (`docs/specs/u5-index-availability.md`) — the **operator-triggered repair**:
  one new lib-visible step function (`rebuild_vector_index`, defined beside `compose_boot_indexes`), one POST-only
  operator route (**`POST /engine/maintenance`** → `engine_maintenance_handler`), and the live battery row
  **`R-L11`** — *"a running process's stale index is re-derived, installed and served **without a restart**"*.
- **Scenario set executed:** **`R-L11`** (`docs/specs/p2-gnosis-server-live-pending-battery.md:224`, its four cells
  (i)–(vi), criterion for criterion) **plus the live cells the unit's contract pins**: **`R-C2`** (§6.2, steps 1–6),
  **`R-C3`**'s **spawned FS-8 arm** (§6.3), **`R-C4`**'s **spawned half** (§6.4), **`R-C7`** (§6.7, (i)–(iv) + the
  appended repair clause), **`R-C9`** (§6.9), **`R-C12`** (§6.12, steps 1/3/4 + its step-5 epoch clause), and the
  **`R-C8` clause-3 wire half** (§6.8). The runnable embodiment `tests/blind_u5_index_availability_greens.rs` was
  read for its **helper shapes** only (§2.4) and re-run as **supporting evidence** (§4), never as the live verdict.
- **Gate:** **6 — live scenarios** (this artifact). **Layer (RCA-12): this report is the LIVE/ASSEMBLED evidence.**
  This repo is a **headless Rust backend with no MCP and no GUI surface** (`AGENTS.md` D4), so throughout this report
  **"live" means a spawned `gnosis-server` answering over raw TCP HTTP/1.1, or its own stderr file — never a rendered
  app**. Where a row's evidence is a **lib-layer read over the artifact the live run wrote**, its layer is labelled
  **in the row itself** and it is never reported as a wire observation.
- **Bin:** `target/debug/gnosis-server` — `cargo build --bin gnosis-server` ⇒ ``Finished `dev` profile
  [unoptimized + debuginfo] target(s) in 0.04s``, **exit 0**; size **`86463936`**; mtime **`2026-09-28 13:44`**;
  **`sha256 = 442049adcac87a6094146ee3cf1c0667789998d669dc329eaf4f8d3c8d9b4d50`**; and
  `find src -name '*.rs' -newer target/debug/gnosis-server` ⇒ **empty** (`find tests -name '*.rs' -newer …` ⇒ empty
  too), i.e. the binary is the current build of the landed tree.
- **Driver:** live-scenario runner (this role). Scratch driver **`/tmp/u5ia/u5ia_live.py`** plus its scratch
  **lib seeder / re-opener** **`/tmp/u5ia/u5ia_seed.rs`** (compiled against the landed rlib:
  `rustc --edition 2021 -L dependency=target/debug/deps --extern gnosis=target/debug/libgnosis.rlib
  --extern tokio=target/debug/deps/libtokio-dcb66a808b6fc476.rlib -o /tmp/u5ia/u5ia_seed …`). Evidence transcripts
  `/tmp/u5ia/run4.txt` (= `run-clean.txt`), `/tmp/u5ia/run-ambient.txt`, `/tmp/u5ia/live-results.json`
  (33 machine-readable rows). **No repo file was written except this report; no `src/`, `tests/`, `Cargo.toml`,
  tracker or other `docs/specs/` byte was edited, and no live battery row was added.**
- **Date:** 2026-09-28.

---

## 1. Verdict summary

| | count |
| --- | --- |
| **live verdict rows executed** | **33** |
| &nbsp;&nbsp;**PASS** | **33** |
| &nbsp;&nbsp;**FAIL** | **0** |
| &nbsp;&nbsp;of which **spawned-bin HTTP/stderr** observations | **30** |
| &nbsp;&nbsp;of which **lib reads over the live-written artifact** (layer labelled per row) | **3** (`L13`, `L14`, `L26b`) |
| **NOT-VERIFIED-LIVE** (structural; reason printed per cell in §6) | **10** half-cells / cell-groups across the 12-cell set |
| rows parked for want of a session | **0** — no park of that class exists in this report |

**`R-L11` IS EXECUTED — `33 PASS / 0 FAIL / 0 PARKED`.** Every one of the battery row's six criteria
(i)–(vi) was driven over the wire against a spawned bin, and the run repeats **identically** across a clean re-run
and a run with all four documented configuration env forms exported in the parent (§2.3 item 2).

**LIVE CONTRADICTION OF THE BLIND-GREENS: NONE FOUND.** Every live observable agrees, byte-for-byte, with the
contract's expectation for the scenario it belongs to: the `Ready`+`vector:true` fresh boot and its seeded hits; the
post-mutation `vector:false` + `503 vector_index_unavailable` (FS-14); **`POST /engine/maintenance` ⇒ `200`
`{"code":"index_rebuilt",…}`**; the post-repair joint read (`vector:true`, `mode=vector` `200` with the hits
including **the node the mutation added after the boot**); the `mode=hybrid` `200`/`engine:"gnosis"` tail preserved
on both sides of the repair; the idempotent second `200`; `401 unauthenticated` without the token; **`405` with
`allow: POST`** for the wrong verb; the `Degraded`-boot sequence (`Ok(true)` + flag `true` + the served leg **still**
`503 engine_unavailable`, FS-8); the unwired boot's honest `503 engine_unavailable`; the build-`Err` arm's `503
embedding_unavailable`; the persist read (`Loaded` after a repair, the seeded hits served on a **restart with zero
embed calls**, and `Rebuilt { class: M2 }` once the store moves).

Three **documentation drifts** (not greens contradictions) are recorded in §5.

---

## 2. Exact commands, spawns, token handling and teardown

### 2.1 Commands

```bash
cd "/media/ryanr/Shared Files/Projects/Gnosis"
cargo build --bin gnosis-server                    # exit 0, "Finished `dev` profile … in 0.04s"
sha256sum target/debug/gnosis-server               # 442049adcac87a6094146ee3cf1c0667789998d669dc329eaf4f8d3c8d9b4d50
find src -name '*.rs' -newer target/debug/gnosis-server   # empty ⇒ current build

# the lib seeder / re-opener (§2.2), compiled against the landed rlib:
rustc --edition 2021 -L dependency=target/debug/deps \
      --extern gnosis=target/debug/libgnosis.rlib \
      --extern tokio=target/debug/deps/libtokio-dcb66a808b6fc476.rlib \
      -o /tmp/u5ia/u5ia_seed /tmp/u5ia/u5ia_seed.rs

python3 /tmp/u5ia/u5ia_live.py                     # run 1 (clean)   → 33 PASS / 0 FAIL
GNOSIS_SERVER_OLLAMA_URL=http://127.0.0.1:9 GNOSIS_SERVER_OLLAMA_MODEL=ambient \
GNOSIS_SERVER_OLLAMA_TIMEOUT_MS=42 \
GNOSIS_SERVER_STORE_PATH=/tmp/u5ia/ambient-must-be-ignored \
  python3 /tmp/u5ia/u5ia_live.py                   # run 2 (ambient) → IDENTICAL verdict vector
ls -d /tmp/u5ia/ambient-must-be-ignored            # No such file or directory (never created)

# supporting (NOT a live verdict — §4):
cargo test --test blind_u5_index_availability_greens -- --test-threads=1   # 10 passed; 0 failed
cargo test --test props_u5_index_availability -- --test-threads=1          # 4 passed; 0 failed
```

### 2.2 The fixture: the lib seeder (§6.2's own seeder shape, public API only)

`/tmp/u5ia/u5ia_seed.rs` uses **only public API** — `gnosis::open_store(&StoreConfig::durable(path)
.with_provider_identity("ollama","stub:latest"))` + the `RagStore` mutators (`create_wiki` → `create_document` →
`update_document` with a graph carrying **two** value-bearing `Content` nodes + one `DocHead` and one `DocEnd` edge),
and it **never** calls a persist — so the derived cache is **absent** and the boot takes the rebuild path.
Observed, per scenario (`run4.txt`, first lines of each scenario):

```
SEED: first_open_outcome=Rebuilt { class: M4 }     ← the cache-absent class (the fixture's own precondition)
SEED: durability=Durable
SEED: epoch_at_seed=0
SEED: epoch_after_seed=3                            ← the seeder's three commits
SEED: embeddable_nodes=2                            ← §6.4's GROUNDED n
SEED: wiki_id=wiki-0      SEED: document_id=doc-1      SEED: node_id=n2
```

The **re-open** mode prints `open_store`'s own `DerivedLoadOutcome` (`Loaded` / `Rebuilt { class: … }`) plus the
epoch — the §6.6 layer rule (never a file name, a listing or a layout).

### 2.3 Spawn, environment, token, requests

1. **Spawn:** `target/debug/gnosis-server --port <ephemeral>` — the port is reserved by binding `127.0.0.1:0` and
   released; the bin binds loopback only. Six spawns this pass:
   **`914814`** (R-L11/R-C2/R-C7/R-C9 spine), **`914842`** (the restart read), **`914871`** (R-C12), **`914900`**
   (R-C4 spawned half), **`914942`** (R-C3 FS-8 arm), **`914969`** (R-C8 clause-3 wire control). The ambient run's
   six pids are `915006, 915046, 915076, 915104, 915131, 915158`.
2. **Environment (hermetic by construction):** each child receives an **explicit** environment (only `PATH` plus the
   scenario's own pairs) — the **four documented env forms** (`GNOSIS_SERVER_OLLAMA_URL`,
   `GNOSIS_SERVER_OLLAMA_MODEL`, `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS`, `GNOSIS_SERVER_STORE_PATH`) are never inherited.
   Run 2 exported all four in the parent and the **verdict vector was identical** while the ambient store path was
   never created.
3. **Token:** the child's **stdout is piped** and its **first line is read before any request is sent**; the token is
   the remainder after the fixed prefix `gnosis-server: transport token: ` — e.g. spawn `914814`'s line read before
   anything was driven: `963c3c5a9323441f3dd674d84c70802d111c39f6053b6860c5c519f842dda702`. Every authenticated
   request carries `Authorization: Bearer <token>` — **including the wrong-verb `405` probe** (§7.1 (vi)) and the
   readiness poll on the exempt `GET /engine/status`.
4. **Requests:** raw `TcpStream`-style HTTP/1.1 (`Host`, `Authorization`, `Connection: close`, `Content-Type` +
   `Content-Length` where a body exists), reading the **raw response bytes** and splitting head/body on `\r\n\r\n`,
   with chunked-transfer de-framing if the header asks for it. The `mode=vector`/`mode=hybrid` probes are the F2
   envelope `{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"query":"alpha","mode":"…","topK":10,
   "wikiId":"wiki-0"}}`; the CRUD mutations are the §4.2 envelope (`method`/`args`).
5. **Provider stub:** a loopback Ollama-compatible HTTP server — `/api/tags` ⇒ **`200`** with
   `{"models":[{"name":"stub:latest","model":"stub:latest"}]}`; `/api/embed` ⇒ **`200`** with
   `{"embedding":[1.0,0.0,0.0],"embeddings":[[1.0,0.0,0.0]]}`, or — in the failure modes — **`200`** with
   `{"error":"stub: this embed fails"}` (**a body LACKING `embeddings`**: vary the body, keep the `200`). Modes
   driven: **all-`Ok`** (`R-L11`/`R-C2`/`R-C7`/`R-C9`/`R-C8`), **fail-the-first** (`R-C12`'s `Degraded` shape), and
   **fail-on-the-`(n+1)`-th-and-onward** (`R-C4`'s grounded `k = n + 1` shape: the boot's build succeeds, the
   repair's own first `embed` is the failing one). Its call counter is used **only as a fixture diagnostic**
   (§10.3 form 4), never as an assertion.
6. **Teardown:** every child was killed by **its own `Popen` pid** (`proc.kill()` — **no `pkill`, no `killall`, no
   pattern kill**) and `wait()`-ed, then its stderr file read. Verified after the runs:
   `pgrep -x gnosis-server` ⇒ **(no gnosis-server process running)**; the per-scenario temp stores and stderr files
   (`/tmp/u5ia/work/…`) were removed (`rm -rf /tmp/u5ia/work`) and only this pass's own scratch drivers/transcripts
   remain under `/tmp/u5ia/`. **Disclosed, not hidden:** the *shipped* targets' own fixtures under
   `/tmp/gnosis-u5ia-*` (tag `rc2b` and friends — created by `tests/blind_u5_index_availability_greens.rs`'s own
   `unique_path` seeder, not by this driver, whose stores live under `/tmp/u5ia/work/`) accumulate across every
   run of those targets by any pass, including the supporting runs of §4; they are the shipped cells' own
   fixtures and this report neither claims them nor deletes a shared `/tmp` namespace that other sessions' test
   runs also use.

### 2.4 What the shipped target was used for

Read for **helper shapes only** — the `Seeded`/`spawn_extra`/`Stub`/`Spawned`/raw-`TcpStream` shapes and the
`(documentId, nodeId)` hit-membership reading. The live verdicts of §3 are this role's **independent** drive of the
same clauses over the same binary; a reader must **not** add §4's counts to §1's.

---

## 3. The live scenarios, byte-exact

Legend for the **clause** column: `R-L11 (x)` = the battery row's criterion letter; `§n.m` = the unit contract.
`R-Cn` = the contract's cell. The `layer` column is `wire` (spawned-bin HTTP/stderr) unless stated.

| id | clause | layer | the request | expected | observed (byte-exact) | verdict |
| --- | --- | --- | --- | --- | --- | --- |
| **L1** | `R-L11` (i) / `R-C7` (i) / `R-C2` step 2-pre | wire | `GET /engine/status` (authed) on the fresh seeded boot | `200`; `state:"Ready"`; `subsystems.vector == true` | `200`; body `{"schemaVersion": 1, "idFormat": "opaque-string-v1", "state": "Ready", "version": "0.1.0", "subsystems": {"store": true, "graph": true, "lexical": true, "vector": true, "embedding": true, "reranker": false}, "lastError": null, "durability": "durable"}` | **PASS** |
| **L1b** | `R-L11` (i) / `§4.6(3)` | wire | `POST /rag/query` `mode=vector`, wiki-0 | `200`; non-empty hits including the seeded identity `(doc-1, n2)` | `200`; hits `[('doc-1', 'n1'), ('doc-1', 'n2')]` | **PASS** |
| **L2** | `R-L11` (ii) / `R-C7` (ii) / `R-C2` step 1 | wire | `POST /wikis` `{"method":"createWiki","args":{"caller":"u5ia-live","name":"post-boot"}}` | `< 400` (the mutation commits and the epoch moves) | `200`; `{"…","payload":{"method":"createWiki","resultVersion":2,"result":{"wiki_id":"wiki-2","name":"post-boot"},"commitToken":"4"}}` | **PASS** |
| **L2b** | `R-L11` (ii) "or equivalent" / `R-C2` step 1 — **the post-mutation node** | wire | `POST /documents` (`createDocument`) then `POST /documents/doc-3/update` with a graph carrying the new node `pm1` | both `< 400`: the corpus now carries a node the **boot's** index never saw | `200` `document_id='doc-3'`; update `200` | **PASS** |
| **L3** | `R-L11` (ii) / `R-C7` (iii) / `R-C2` step 2 | wire | `GET /engine/status` after the mutation | `200`; `subsystems.vector == false` | `200`; `state='Ready'`; `subsystems.vector=False` | **PASS** |
| **L4** | `R-L11` (ii) / `R-C7` (iii) / `R-C2` step 2 / FS-14 | wire | `POST /rag/query` `mode=vector` (stale store) | `503`; code `vector_index_unavailable` | `503 Service Unavailable`; body `{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"code":"vector_index_unavailable","message":"vector index is not built"}}` | **PASS** |
| **L5** | `R-C9` pre-repair / `R-C7` (iv) / `P-SM-15(d)` | wire | `POST /rag/query` `mode=hybrid` (stale store) | `200`; `payload.engine == "gnosis"`; no refusal | `200`; `engine='gnosis'`; hits `[('doc-1', 'n1')]` | **PASS** |
| **L6** | `R-L11` (iii) / `R-C2` step 3 / `§4.4` / `R-C11` clause 4 | wire | `POST /engine/maintenance` (token, **no body**) | `200`; body `{"code":"index_rebuilt","message":…}`, not envelope-wrapped | head `HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 100\r\nconnection: close\r\ndate: Mon, 28 Sep 2026 18:49:18 GMT`; body `{"code":"index_rebuilt","message":"the derived vector index was re-derived, verified and installed"}` | **PASS** |
| **L7** | `R-L11` (iv) / `R-C2` step 4 / `§4.6(1)` | wire | `GET /engine/status` immediately after the repair | `200`; `subsystems.vector == true` | `200`; `subsystems.vector=True` | **PASS** |
| **L8** | `R-L11` (iv) / `R-C2` step 4 / `§4.6(3)` / `P-IM-52` non-vacuity | wire | `POST /rag/query` `mode=vector` after the repair | `200`; hits include the seeded `(doc-1, n2)` **and** the post-mutation node `(doc-3, pm1)` | `200`; hits `[('doc-1', 'n1'), ('doc-1', 'n2'), ('doc-3', 'pm1')]` | **PASS** |
| **L9** | `R-L11` (iv) / `R-C9` post-repair / `P-SM-15(d)` | wire | `POST /rag/query` `mode=hybrid` after the repair | `200`; `engine == "gnosis"` (the tail is not narrowed) | `200`; `engine='gnosis'`; hits `[('doc-1','n1'), ('doc-1','n2'), ('doc-3','pm1')]` | **PASS** |
| **L10** | `R-L11` (v) / `R-C2` step 5 / `§4.7` | wire | **second** `POST /engine/maintenance` on the now-fresh index | `200` again; `code == "index_rebuilt"`; flag still `true`; probe still serves the seeded **and** post-mutation hits | `200`; `code='index_rebuilt'`; flag `True`; probe `200`; hits `[('doc-1','n1'), ('doc-1','n2'), ('doc-3','pm1')]` | **PASS** |
| **L11** | `R-L11` (vi) / `§4.5` row 5 / `§4.2` item 5 | wire | `POST /engine/maintenance` **without** `Authorization` | `401`; code `unauthenticated` | `401`; body `{"code":"unauthenticated","message":"the transport token was not accepted"}` | **PASS** |
| **L12** | `R-L11` (vi) / `§4.5` row 4 / `§4.1` verb | wire | `GET /engine/maintenance` **with** the boot's token | `405` (the row is POST-only) | `405 Method Not Allowed`; head `HTTP/1.1 405 Method Not Allowed\r\nallow: POST\r\nconnection: close\r\ncontent-length: 0\r\ndate: Mon, 28 Sep 2026 18:49:18 GMT`; body `''` | **PASS** |
| **L12b** | `§4.2` item 5 (the layer runs **first** — the ordering control) | wire | `GET /engine/maintenance` **without** the token | `401` (never `405`) | `401`; body `{"code":"unauthenticated","message":"the transport token was not accepted"}` | **PASS** |
| **L12c** | `§4.1` (no envelope read, no body parameter) | wire | `POST /engine/maintenance` **with** a JSON body | `200 index_rebuilt` (the body is ignored; no decode failure is possible) | `200`; body `{"code":"index_rebuilt","message":"the derived vector index was re-derived, verified and installed"}` | **PASS** |
| **L13** | `§2.2(b)` / `R-C6` clause 1 | **lib read** over the live-written artifact | `u5ia_seed reopen <store-l11>` after the repaired bin was killed | `Loaded` (the artifact was written under the epoch the store still sits at) | `outcome=Loaded`; `epoch=6` | **PASS** |
| **L13b** | `§3.1` outcome 1 (the `Loaded` fast path **served**) / `R-C6` clause 1 | wire (with a stub `embed`-counter diagnostic) | boot #2 on the same durable path, then `GET /engine/status` + `mode=vector` | `vector == true` and `200` with the seeded hits, with **no rebuild** (0 embed calls) | `200`; `state='Ready'`; `vector=True`; `embeds_at_boot=0`; probe `200`; hits `[('doc-1','n1'), ('doc-1','n2'), ('doc-3','pm1')]` | **PASS** |
| **L14** | `§6.6` clause 2 / `§2.2(a)(1)` (the over-stamp exclusion) | **lib read** over the live-written artifact | one mutation committed after the artifact was written, then `u5ia_seed reopen` | `Rebuilt { class: M2 }` — an epoch-moved artifact is never a false `Loaded` | `outcome=Rebuilt { class: M2 }`; `epoch=7` | **PASS** |
| **L15** | `R-C12` step 1 (preconditions) | wire | `GET /engine/status` on the `Degraded` boot (provider wired, boot build failed) | `state != "Ready"`; `subsystems.vector == false` | `200`; `state='Degraded'`; `vector=False`; **`embedding=True`** | **PASS** |
| **L16** | `R-C12` step 1 / round-7 REMAND / FS-8 | wire | `POST /rag/query` `mode=vector` (Degraded boot) | `503`; code `engine_unavailable` | `503`; `{"…","payload":{"code":"engine_unavailable","message":"engine is not ready"}}` | **PASS** |
| **L17** | `R-C12` step 3 / `§4.5` row 1b (engine-state axis) | wire | `POST /engine/maintenance` (authed) on the `Degraded` boot | `503 engine_unavailable` — **NOT** `200`, **NOT** `embedding_unavailable` | `503`; body `{"code":"engine_unavailable","message":"engine is not ready"}`; boot stderr carried `gnosis-server: boot vector-index build failed: embedding provider unreachable`; embeds before/after `1 / 3` (the repair's build **succeeded**) | **PASS** |
| **L18** | `R-C12` step 4 — **THE JOINT-READ-FALSE WITNESS** / `§4.6(3)` / `P-SM-15(b)` | wire | `GET /engine/status` + `mode=vector`, same process, after the repair | `vector == true`, `state` still `Degraded`, the served leg **still** `503 engine_unavailable` (so `§4.6`'s joint read does **not** hold while the entry point returned `Ok(true)`) | `200`; `state='Degraded'`; `vector=True`; probe `503`; code `engine_unavailable` | **PASS** |
| **L19** | `R-C4` spawned half / `§6.4` (grounded `k = n + 1`) | wire | `GET /engine/status` on the `k = n + 1` fixture, before the repair | the **boot's** build succeeded: `embedding true`, `vector true`, exactly `n = 2` embeds consumed, **no** failure marker | `200`; `state='Ready'`; `embedding=True`; `vector=True`; `embeds_consumed_by_boot=2`; marker present: `False` | **PASS** |
| **L20** | `R-C4` / `§4.5` row 3 / FS-13 | wire | `POST /engine/maintenance` with the stub failing the `(n+1)`-th embed | `503`; code `embedding_unavailable` | `503`; body `{"code":"embedding_unavailable","message":"embedding provider unreachable"}` | **PASS** |
| **L21** | `R-C4` / `P-IM-52` limb build-`Err` ("nothing partial is published") | wire | `GET /engine/status` + probe after the failed repair (quiescent fixture) | the flag is **UNMOVED** across the failed call (the installed snapshot is the boot's own) | `vector=True` (pre-call `True`); probe `503`; probe code `embedding_unavailable` (see the row's note) | **PASS** |
| **L21b** | `R-C4` / `§6.4` (the stale fixture's triple) / FS-14 | wire | `POST /wikis`, then the failing repair, then the joint read | `503 embedding_unavailable` **AND** the flag **stays** `false` **AND** the leg refuses FS-14 | mutation `200`; pre-repair flag `False`; repair `503 code='embedding_unavailable'`; post-repair flag `False`; probe `503 code='vector_index_unavailable'` | **PASS** |
| **L22** | `R-C3` FS-8 arm (precondition) | wire | `GET /engine/status` on the `Absent`-provider boot (`STORE_PATH` only) | `subsystems.embedding == false`; `subsystems.vector == false` | `200`; `state='Unavailable'`; `embedding=False`; `vector=False` | **PASS** |
| **L23** | `R-C3` FS-8 arm / FS-8 | wire | `POST /rag/query` `mode=vector` (unwired boot) | `503 engine_unavailable` | `503`; code `engine_unavailable` | **PASS** |
| **L24** | `R-C3` spawned arm / `§4.5` row 2 / `§1.2` item 1 | wire | `POST /engine/maintenance` (authed) on the unwired boot | `503 engine_unavailable`; never a fabricated `200` | `503`; body `{"code":"engine_unavailable","message":"engine is not ready"}` | **PASS** |
| **L25** | `R-C3` / `§1.2` item 1 (never a state change) | wire | `GET /engine/status` after the refused repair | the flag is still `false` | `vector=False` | **PASS** |
| **L26** | `R-C2` step 6 / `R-C8` clause 3 (wire negative control) | wire | `POST /wikis`, then **four** `GET /engine/status`, then the probe | the status reads never repair: flag stays `false`, the leg still refuses FS-14 | four reads → `[False, False, False, False]`; probe `503 code='vector_index_unavailable'` | **PASS** |
| **L26b** | `R-C2` step 1 (the **epoch-delta** clause), read at the lib layer | **lib read** after the bin was killed | `u5ia_seed reopen <store-rc8>` after the one mutation | `store.epoch()` moved **past** the seeded epoch | `epoch=4` (seeded `3`); `outcome=Rebuilt { class: M2 }` | **PASS** |

**Rows needing a note, stated so nothing is over-read:**

1. **L8's strongest form.** The boot's index (pre-mutation) served exactly `[('doc-1','n1'), ('doc-1','n2')]` (L1b).
   The mutation then added the document `doc-3` carrying the value-bearing node `pm1` **through the bin's own CRUD
   routes** (L2b), and the repaired index served `[('doc-1','n1'), ('doc-1','n2'), ('doc-3','pm1')]` (L8). The
   repaired index therefore **covers the corpus as it stands at answer time** — the node the walk had never seen
   before the mutation is served, which is the non-vacuity term `§10.3` form 11 demands of a `200`.
2. **L10's "stamp unmoved".** The stamp is not wire-readable. Its honest witnesses here are: (a) the flag stays
   `true`; and (b) the store's epoch after the **whole** scenario is `6` = the seeded `3` + exactly the three
   mutation commits — the **two** repair calls added **none** — and the next `open_store` reads **`Loaded`** (L13),
   not `M-2`. An implementation that moved the store's epoch to satisfy its own rule would have produced `M-2`.
3. **L21's disclosed limit.** On that fixture the stub fails **every** embed from `n+1` onward, so the *query's own*
   embed fails too: the probe's `503` there carries `embedding_unavailable` (a provider failure on the query path),
   **not** an index-leg refusal. The served-leg term is therefore **not available** on the quiescent arm; the
   atomicity witness at this layer is the flag (`True → True`, unmoved) **plus** L21b's stale arm, where the leg
   does refuse (`vector_index_unavailable`, FS-14) and the flag does stay `false`.
4. **L5's and L9's `hits`.** `§6.9` says the vector leg is empty while the index is stale, but the wire's `RagResult`
   does not report **which** leg produced a hit, and on a stale store the fusion leg still has its lexical half — so
   L5 asserts the **status + `engine`** pair only (exactly as the shipped cell does and as `§10.3` form 16
   requires); the hit **membership** is asserted on the post-repair read (L8), where it is single-valued.
5. **The refusal renderings are two different shapes by design, and this is NOT a contradiction.** The maintenance
   route's own refusals render the bare `{"code","message"}` body (`§4.4`: L11 `{"code":"unauthenticated",…}`,
   L17/L20/L24 `{"code":"engine_unavailable"|"embedding_unavailable",…}`). The **served leg's** refusals
   (`/rag/query`) render the **F2 envelope** (`{"schemaVersion":…,"payload":{"code":…,"message":…}}`, L4/L16/L23) —
   that is the U4/query route's own landed rendering, not the maintenance route's; `§4.4`'s "not envelope-wrapped"
   clause is about **this** route's arms and is confirmed by L11/L17/L20/L24.
6. **L26b's and L13/L14's layer.** These three rows are **lib reads** (`gnosis::open_store`) taken over the artifact
   the live run wrote, after the bin was killed — the only layer at which a `DerivedLoadOutcome` or `store.epoch()`
   is reachable (the spawned fixture holds no `Arc<Store>`). They are labelled as such and are **not** counted as
   wire observations.

---

## 4. Supporting re-runs (NOT live verdicts — do not add these to §1)

The shipped set's own executables were re-run in this tree so the reader can see that the landed tests agree with
the live drive. **These are the shipped cells' own runs, not this role's independent observations**, and their
counts must not be added to §1's:

```
cargo test --test blind_u5_index_availability_greens -- --test-threads=1
  running 10 tests
  test r_c1_the_handler_region_and_the_router_route_count ... ok
  test r_c1_the_route_is_post_only_and_the_unrouted_path_stays_404 ... ok
  test r_c1_the_route_row_is_present_verbatim_and_the_table_carries_22_rows ... ok
  test r_c2_the_repair_maps_200_and_the_joint_flag_leg_hits_read_holds ... ok
  test r_c3_the_unwired_boot_refuses_fs8_and_never_fabricates_a_200 ... ok
  test r_c4_the_build_err_boot_refuses_embedding_unavailable ... ok
  test r_c8_the_marker_literal_is_once_only ... ok
  test r_c9_the_fusion_tail_is_preserved_before_and_after_the_repair ... ok
  test r_c11_the_body_token_is_disjoint_from_the_wire_map ... ok
  test r_c12_the_degraded_boot_answers_503_with_the_index_fresh ... ok
  test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s

cargo test --test props_u5_index_availability -- --test-threads=1
  running 4 tests
  test p_im_52_the_repair_is_totally_mapped_outcome_to_observable ... ok
  test p_sm_15_the_projection_stays_element_wise_consistent ... ok
  test p_tp_13_the_shape_and_the_binding_trace ... ok
  test u5ia_layer_budget_discipline ... ok
  test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
```

---

## 5. Findings, and the documentation drifts this pass records

**Live contradictions of the contract: NONE.** The three items below are **documentation drifts** (a status word
and two fixture-dependent wordings), reported for the supervisor rather than reconciled here — this pass is
read-only and may author only this file.

1. **DRIFT-1 (status word, owed an in-place marker by the doc-review gate).** The battery's `R-L11` row still
   carries `**The row lands `CONTRACT-ONLY — NOT EXECUTED` and its status word moves only when a live pass runs
   it.**` (`docs/specs/p2-gnosis-server-live-pending-battery.md:224`). **A live pass has now run it:** in force
   `R-L11` is **EXECUTED — `33 PASS / 0 FAIL / 0 PARKED`**, carrier **this report**. Its `PARK REASON: NONE in
   kind` clause is confirmed (the criteria needed only the landed bin, a loopback stub and a lib-seeded durable
   store). The row's own §3.6 count already reads **EIGHT** with the `SEVEN ⇒ EIGHT` reconciliation at `:198` and
   the additive note at `:236` — both verified present this pass — so no count moves with this drift.
2. **DRIFT-2 (`§6.4`'s spawned-half wording is fixture-dependent).** `§6.4`'s assertion list ends *"… **AND** the
   flag stays `false`"*. On the **stale-fixture** arm that is exactly what happens (L21b: flag `False → False`).
   On the `k = n + 1` fixture **as the shipped cell and this pass drive it** the boot's own build **succeeded**, so
   the pre-call flag is `true` and the honest assertion is that it is **UNMOVED** (`True → True`, L21) — which is
   what `tests/blind_u5_index_availability_greens.rs`'s `r_c4` already asserts in those words (`"the flag is
   UNMOVED across the failed repair"`). **The contract's clause is not contradicted** — the "nothing partial is
   published" claim holds on both arms — but a reader who takes "stays `false`" as the fixture-independent wording
   would mis-derive the cell. *(Disclosed because this pass's own first derivation of L21 made exactly that
   mistake and was corrected against the landed cell and the live bytes.)*
3. **DRIFT-3 (`§6.2` step 1's "observe the epoch moved" is not a wire observable).** The spawned half holds no
   `Arc<Store>`; the epoch move is witnessed at the wire only through the **flag flip + the loud refusal** (L3/L4),
   and the epoch **value** was read at the lib layer (L26b: `3 ⇒ 4`). The contract itself says this (§6.2 step 4's
   NOTE (b)); it is listed here only so no reader takes L3/L4 as a direct epoch read.

**Two live observations that could be mis-read as findings, and are not (recorded so they are not re-filed):**
the `Degraded` boot's refusal code is **`engine_unavailable` (FS-8)** even though its `subsystems.vector` is `false`
(L16) — this is the round-7/round-8 by-axis rule (the pre-READY gate precedes the freshness leg), exactly as
`§4.5`'s row 1b and `§6.12`'s REMAND pins; and the `mode=vector` refusal body is envelope-wrapped (L4) while the
maintenance route's refusals are bare (see §3 note 5).

---

## 6. NOT-VERIFIED-LIVE — every cell (or half-cell) this pass could not exercise over the wire, with its **structural** reason

| cell / half | why it is not live-verifiable | structural? | the live proxy this pass did drive |
| --- | --- | --- | --- |
| **`R-C1`** (all clauses: the `route_bijection()` membership/`len()` half, the nine path/handler sweeps, `fn router`'s 19 `.route(` calls, the handler's placement outside `boot_region`, the `.swap_snapshot(` census) | the cell's subject is **source text** and a lib table; only a compiled tree has those bytes, and no route reports them | **YES** (layer, not session) | the route is **mounted and POST-only**: `405` with `allow: POST` (L12) falsifies "the row is absent", and the token-less `401` (L12b) proves the layer covers it; the source-text clauses are the shipped `r_c1`/`r_c8` targets' (§4) |
| **`R-C2` step 4's *predicate* term** (`vector_index_is_fresh(&store.snapshot(), store.epoch())`) | a **direct store read**; the spawned fixture holds no `Arc<Store>` and no route returns the predicate or the snapshot (§6.2 step 4's own NOTE (b)) | **YES** (layer) | the **wire** terms of the same joint read: the flag (L7) and the leg + hits membership (L8) |
| **`R-C3`'s FS-14 arm** (`Ready` **and** no provider) | the bin writes `EngineState` **only** from `boot_wiring`, which returns `Ready` **only** for `BootProvider::Reachable` — the one path that also **wires** the provider — and the bin has no route or read that writes `engine_state`. So *"`Ready` and no provider"* exists at **no reachable state of the assembled bin** | **YES** (structurally unreachable — this is the contract's own round-4 ruling, §6.3) | the arm that **is** reachable: the FS-8 arm (L22–L25), driven live |
| **`R-C4`'s lib half** (the previous snapshot is `Arc::ptr_eq`-identical) | an `Arc`-identity assertion needs the store handle | **YES** (layer) | the **flag** terms on both arms (L21 `True→True`; L21b `False→False`) plus the route's `503 embedding_unavailable` (L20) |
| **`R-C5`** (raced-and-discarded + the quiescent inverse + the round-4 post-mutation read) | lib-only; the epoch-axis instrument is **struck by the contract itself** (`§6.2a`: no seam, no yield, no test-reachable handle between the verify and the handler's read), and the spawned half holds no store handle | **YES** (structurally instrument-less — the contract's own non-executed argument) | none claimed. What **is** witnessable at the boundary was driven: the epoch is unmoved by repair calls and moved only by mutations (L13/L13b/L26b), and the route's refusal on the moved store is FS-14 (L4/L26) |
| **`R-C6` clause 3** (the binding trace) | source-text | **YES** (layer) | clauses 1–2 **were** driven over the live-written artifact (L13/L13b/L14) |
| **`R-C8` clauses 1, 2, 4** (placement/region; `P-IM-19`'s marker once-only; the kept-green boot-region pins) | source-text and kept-green pins | **YES** (layer) | clause 3's **wire** half driven (L26: four status reads, no repair) |
| **`R-C10`** (the register/budget witness) | const-level reads of the unit's own register constants; no store, no wire | **YES** (layer) | the shipped `u5ia_layer_budget_discipline` (§4) |
| **`R-C11` clauses 1–3** (`code_table()` = 22 and distinct; `index_rebuilt ∉ code_table()`; `from_wire` ⇒ `None`) | lib/const-level | **YES** (layer) | **clause 4** (the membership half) driven live: the `200` body's `code` **is** `index_rebuilt` (L6) |
| **`R-C12` step 2's lib companion half** (`embedding_provider().is_some()` + `subsystems.vector == false` on the same fixture) | lib-only by the contract's own naming (the spawned half holds no `Arc<Store>`) | **YES** (layer) | the **same pair at the wire**: `embedding=True` + `vector=False` on the `Degraded` boot (L15), plus the full R-C12 sequence (L16–L18) |

**Zero cells are parked for want of a live session** — every cell the assembled bin can exhibit was driven. No cell
above is reported as passing.

---

## 7. What this report claims, and what it does not

1. **Claims:** `R-L11` is **EXECUTED** with all six criteria passing live; the live cells the contract pins at the
   **assembled-bin** layer (`R-C2`, `R-C3`'s FS-8 arm, `R-C4`'s spawned half, `R-C7`, `R-C9`, `R-C12`) are driven
   and pass byte-for-byte against the contract's expected statuses/bodies; the persist half is observable through
   the public `DerivedLoadOutcome` (`Loaded` after a repair, `M-2` after the store moves); the wire negative control
   holds (a status read never repairs).
2. **Does not claim:** any source-text, lib-layer or const-level cell as live (they are listed in §6 with their
   structural reasons); the epoch-axis interleaving (struck by the contract); the `Arc`-identity and predicate
   terms (lib-only); nor any figure from §4's supporting re-runs as this role's own observation.
3. **Read-only statement:** the **only** file this pass authored is `docs/specs/u5-index-availability-live-report.md`
   (this file). No engine byte was patched, no test edited, no live battery row added, no tracker moved; the battery
   row's status word (§5 DRIFT-1) is left for its own doc-review pass to mark in place.
4. **Reproducibility:** two whole-set runs (clean and ambient-env) produced **identical** verdict vectors
   (`33 PASS / 0 FAIL`), with no leftover `gnosis-server` process and no leftover temp store (§2.6).
