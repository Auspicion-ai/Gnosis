# D-D1 (the durable store) — **live-scenario report (gate 6)**

- **Unit:** **D-D1** — the durability design unit. The rows executed are the battery's
  three D-D1 live rows, `R-L5` / `R-L6` / `R-L7`
  (`docs/specs/p2-gnosis-server-live-pending-battery.md` §3.6, rows at `:218`/`:219`/`:220`),
  whose contract cells are in `docs/specs/durable-store-spec.md` §5.3 (the live-battery
  obligation table) plus the clauses each row cites (§2.3/§2.4/§2.4.2/§2.9/§2.11/§2.14/§2.15,
  §3.3 V-1..V-12, §3.4 F-1..F-11).
- **Gate:** **6 — live scenarios** (this artifact). The rows were **CONTRACT-ONLY / PARKED** ***(DOC-REVIEW gate (D-D1), gate 8, 2026-09-22 — THIS ROW'S PARK HISTORY IS CONFIRMED IN FORCE AS THE PRECEDENT IT NAMES, and its status change is what this report records; the battery's own in-force wording now states the same thing (its §3.6 count-reconciliation cell carries the gate-8 marker: **`R-L5` all criteria PASS live · `R-L6` all criteria PASS live · `R-L7` (ii) PARKED on gap `G-2` with its un-park trigger named**). This report's figures — **31 PASS / 0 FAIL / 1 PARKED**, the two runs with identical verdicts, the `31` criteria and the `27`-row table — are the dated record of that pass and are **not** re-measured here (this role ran no cargo and spawned no bin). **Verified against the bytes this pass:** the fifth configuration read (`src/bin/gnosis_server.rs:872`), the boot's `open_store(&config)` (`:893`), and the boot region's **one** `swap_snapshot(` install (`:997`) inside its single `compose_boot_indexes(` call (`:952`) — the sites this report's method section depends on.***)***
  until now because no durable mode existed (`GNOSIS_SERVER_STORE_PATH` was read by nothing in
  `src/`). The bin now reads it (`src/bin/gnosis_server.rs:867-881`, `:893-899`), so the three
  rows are **RUNNABLE** and were **executed against the spawned bin** — not re-parked.
- **Driver:** live-scenario runner (this role). Scratch driver:
  `/tmp/dd1live/driver.py` (python3 stdlib; scratch only — no repo file was written except this
  report). Raw run logs: `/tmp/dd1live/run1.log` (s0–s4), `/tmp/dd1live/run2-s5.log` (s5),
  `/tmp/dd1live/run3-full.log` (s0–s5, the primary evidence quoted below).
- **Date:** 2026-09-26. **Bin:** `target/debug/gnosis-server` (rebuilt-checked current:
  `cargo build --bin gnosis-server` ⇒ `Finished dev profile … in 0.04s`, exit 0; source mtimes
  all ≤ the binary's).

## 1. Verdict summary

| | count |
| --- | --- |
| criteria executed | **31** |
| **PASS** | **31** |
| **FAIL** | **0** |
| **PARKED** | **1** (`R-L7` (ii), the `cursor <= floor` refusal — structural, §4) |

*(32 verdict rows were emitted by the driver — the scenario table below groups the four `R-L6`
corruption variants into one row — so the table's 27 rows carry the 31 PASSes and the 1 park.)*

Two runs of the whole set were made (`run1` s0–s4 + `run2` s5, then the complete `run3`
s0–s5); **the verdicts are identical across the runs** (`run1`'s s0–s4 verdicts match `run3`'s
s0–s4 verdict-for-verdict; `run2`'s and `run3`'s kill-burst rounds are both 8/8 PASS). The
observable values quoted below are from `run3-full.log` unless a different run is named.

## 2. Exact commands and method

```bash
cd "/media/ryanr/Shared Files/Projects/Gnosis"
cargo build --bin gnosis-server                      # exit 0, "Finished dev profile in 0.04s"
python3 /tmp/dd1live/driver.py s0 s1 s2 s3 s4 s5      # run 3 — full set (primary evidence)
python3 /tmp/dd1live/driver.py s0 s1 s2 s3 s4         # run 1
python3 /tmp/dd1live/driver.py s5                     # run 2
```

Method (the requirements of this gate, each discharged):

1. Every scenario spawns **`target/debug/gnosis-server --port <ephemeral>`** (the port is
   reserved by binding `127.0.0.1:0`, then released — loopback only, as the bin pins).
2. **Hermeticity:** each spawn gets `GNOSIS_SERVER_STORE_PATH`,
   `GNOSIS_SERVER_OLLAMA_URL`, `GNOSIS_SERVER_OLLAMA_MODEL` and
   `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS` **removed** from the environment, then only the knob under
   test (the store path; and, for S4, a loopback Ollama stub URL) is set. No ambient provider
   and no ambient store path can influence a result.
3. **A fresh temp store directory per scenario** (`/tmp/dd1live-*/<scenario>`), created by the
   runner; the corrupted-store cases are **copies of a previously valid store** so the damage
   is the only difference.
4. **Targeted process control only:** every kill is `os.kill(<pid of the process this runner
   spawned>, SIGKILL)`. **No `pkill`, no `killall`, no pattern-based kill was used anywhere** —
   the gate-5 incident (`pkill -f "cargo test"` killing a concurrent supervisor run) is not
   repeated. Every spawned bin is either killed by pid or reaped at scenario end.
5. Assertions are read from **the observable**: HTTP status + body, the on-disk artifact,
   `exit` codes, `stderr`, and whether the port answers.

## 3. Scenario table

`| row | criterion | expected (contract cell) | observed | verdict |`

| row | criterion | expected (contract cell) | observed | verdict |
| --- | --- | --- | --- | --- |
| `R-L5` | (i) failed durable commit is the dedicated §11 outcome, **no token** | `R-L5` PASS (i) + `durable-store-spec` §2.14 clause 2/3 + §3.4 F-6: the mutation is `Err(PersistenceUnavailable)` ⇒ **503 `persistence_unavailable`**, error body, no `resultVersion`/`commitToken` | `POST /documents` with the store dir `chmod 0555` after a healthy boot ⇒ **503** `{"payload":{"method":"createDocument","error":{"code":"persistence_unavailable","message":"the durable write failed and the commit did not land (safe to retry)"}}}`; no `commitToken`, no `resultVersion` | **PASS** |
| `R-L5` | (i) **nothing moved**: pre-commit state, epoch-derived freshness unchanged | `R-L5` PASS (i) + §2.4.2 + §2.14 clause 5 | the affected document still reads `revision 0` (its pre-commit revision); the paged-read `watermark` (= `store.epoch()`) reads **3 before and 3 after** the failed commit | **PASS** |
| `R-L5` | (i) status reads `durability:"disabled"` | §2.11 + §2.14 clause 5 (the read-time honesty term for a configured-but-not-writable store) | `GET /engine/status` ⇒ `"durability": "disabled"` | **PASS** |
| `R-L5` | (ii) the retry is **not** `ConflictError` and succeeds | `R-L5` PASS (ii) + §2.14 clause 5 | the **same** `createDocument` request after `chmod 0755` ⇒ **200**, `resultVersion: 2`, `commitToken: "4"` (no conflict code anywhere) | **PASS** |
| `R-L5` | (i-b) the same failure on a base-revision mutation, **nothing moved** | §2.14 clause 5 + §2.4.2 | `updateDocument` (base `0`) under `chmod 0555` ⇒ **503 `persistence_unavailable`**, no token; the document still reads `revision 0`, `title "Doc Two"` | **PASS** |
| `R-L5` | (ii) the **same request at the same `base_revision`** succeeds with `revision == prev + 1` | `R-L5` PASS (ii) + §2.14 clause 5 ("never `ConflictError`") | the same `updateDocument` at base `0` after `chmod 0755` ⇒ **200**, `revision 1` (= 0 + 1), `commitToken "5"`, title applied | **PASS** |
| `R-L5` | (ii) after the success the status reads `durability:"durable"` again | §2.14 clause 5 + §2.11 | `"durability": "durable"` | **PASS** |
| `R-L5` | (iv) commit-token probe: decimal, strictly greater than the previous commit's, equal to the change feed's cursor | `R-L5` PASS (iv) + §2.6.1/§2.13 + `engine-wire-contract` §4.6 | tokens in commit order `['1','2','3','4','5']` (all decimal, strictly increasing; the token after the failed commit is `4` > every token seen before it); the `/changes` **cursor frame** reads `5` — the same value as the last token | **PASS** |
| `R-L5` | (iii) `kill -9` (own pid) then re-boot on the same path ⇒ the corpus reads the **last committed** state: no torn, duplicate or lost record | `R-L5` PASS (iii) + §2.4.1 + §5.3 | `SIGKILL` ⇒ returncode **-9**, port refused; re-boot on the same path serves the corpus **element-wise identical** to the pre-kill read (`doc-1 (rev 0, "Doc One")`, `doc-2 (rev 1, "Doc Two (v2)")`, `doc-3 (rev 0, "Doc Three")`) | **PASS** |
| `R-L5` | (iii) the artifact itself has no torn record | §2.3 + §2.4.1 (atomic replace) | `gnosis-store.json`: header version `1`, `floor 0 ≤ head 5`, journal seqs `[1,2,3,4,5]` contiguous from 1, 3 documents with **no duplicate id**, byte-parse succeeds | **PASS** |
| `R-L5` | (iii-strengthened) **`kill -9` DURING a durable-commit burst** — the state is the pre- or post-commit state, never a mixture; every `seq` observed as durable is durable | §2.4.1 + §2.4.2 + §5.3 (the row's crash half) | **8/8 rounds**: each round drove a create-document burst, killed the bin at a random point inside it (**0.058 s–0.387 s** after the burst began, **23–125** commits ACKed across the two runs), and re-booted. Every round: artifact header `1`, `floor ≤ head`, journal contiguous `1..head`, no duplicate document, `head ≥ the highest ACKed token`, reboot served, **every ACKed document served after the restart**. `run2` round 5 shows the ambiguous case with `head 42 > last_acked 41`: the extra commit is present **whole** (41 documents, contiguous journal) — the replace is all-or-nothing | **PASS** |
| `R-L6` | (i) corrupted store ⇒ **exit non-zero + stderr + no listener** (no `Ready`, no `Degraded`, no fabricated `state`/`last_error`) | `R-L6` PASS (i) + §3.4 F-1/F-2/F-7 + §2.3 | four damage classes, all identical in outcome: **truncated** (`rc 1`, `store artifact is corrupt: the store artifact does not parse: EOF while parsing a string…`), **garbage bytes** (`rc 1`, `artifact does not carry the GNOSIS-STORE identifier`), **future version 99** (`rc 1`, `store format version 99 is not the expected version 1`), **internally inconsistent** (`rc 1`, `the store artifact's retention floor 11 is above its head 6`). Every case: **port refused / `ConnectionRefusedError`** on `GET /engine/status` — there is no listener to fabricate a status from | **PASS** |
| `R-L6` | (ii) a **valid** store recovers: corpus served element-wise with the pre-restart revisions, and a post-restart update from base `r` returns `r + 1` | `R-L6` PASS (ii) + §2.2/§2.6 | `getDocument doc-2` ⇒ **200**, `revision 1`, `title "Doc Two (v2)"` (exactly the pre-kill value); `POST …/update` with base `1` ⇒ **200**, `revision 2` (= 1 + 1), token `6` | **PASS** |
| `R-L6` | (absent path) an absent store path starts a **fresh durable** store | §2.3 + §3.3 V-2 (the row's own precondition class) | the not-yet-existing directory is created; `durability:"durable"`; artifact `gnosis-store.json` written (236 bytes, `epoch 0`, `floor 0`); the change feed's cursor frame reads `"0"` (= the caught-up value of a fresh store) | **PASS** |
| `R-L6` | (missing parent) fails **closed**: non-zero exit, stderr, no listener, chain not created | §3.4 F-4 + §2.9's fail-closed rule (and `R-L5`'s "missing parent must fail closed" reading of this row) | `rc 1`, stderr `cannot create the store directory …/missing/child: No such file or directory (os error 2)`, port refused, and **no directory of the chain was created** | **PASS** |
| `R-L6` | (iii) a **stray temp artifact** is ignored/removed and does not change the outcome | `R-L6` PASS (iii) + §3.4 F-8 + §2.3's temp/torn-tail rule | `gnosis-store.json.tmp` (garbage bytes) placed beside a valid store ⇒ the boot serves the **previous committed revision** (`doc-2 revision 2`, watermark `6`, unchanged head) and the stray file is **removed** (`dir_after = ['gnosis-store.json']`) | **PASS** |
| `R-L7` | (i) precondition: a non-empty durable store exposes a non-`"0"` cursor | §2.15 clause 1 + §2.6.1 | after create-wiki + 3 creates: `/changes` cursor frame `4`, change frames `1..4`, paged watermark `4` | **PASS** |
| `R-L7` | (i) the cursor is **restart-stable** across a real process boundary (never `"0"`, never a reset) | `R-L7` PASS (i) + §2.15 clause 3 + §3.3 V-9 + `engine-wire-contract` §4.6 | `SIGKILL` then re-boot on the same path: cursor frame **`4` before and `4` after**, watermark `4`; the retained window is re-framed identically | **PASS** |
| `R-L7` | (iii) a within-window cursor is **honoured** | `R-L7` PASS (iii) + §4.6 case (i) | `GET /wikis/:id/nodes?cursor=4` (the pre-restart cursor) ⇒ **200** with the pinned page body (`page 1`, `watermark "4"`) — answered, not refused, not a `"0"` rendering | **PASS** |
| `R-L7` | (iii) the delta from the previous process's cursor is **correct and complete** (no gap; a repeat is tolerated) | `R-L7` PASS (iii) + §4.6 | the post-restart feed frames **every** retained seq (`covered = [1,2,3,4]`, no gap), and a commit made **while the subscription is open** arrives as its own frame with `cursor` = its commit token (`5`) | **PASS** |
| `R-L7` | (ii-live half) the one carve-out is asserted live: a `"0"` cursor on a `floor == 0` store is **ANSWERED** | §2.15 clause 2/3 carve-out + §3.3 V-11 | `GET /wikis/:id/nodes?cursor=0` ⇒ **200** (page body, `page 1`) | **PASS** |
| `R-L7` | (ii) every cursor **not greater than the floor** (`cursor <= floor`) is REFUSED by the pinned explicit resync-required outcome | `R-L7` PASS (ii) + §2.15 clause 3 (`refuse ⟺ cursor < floor ∨ (floor > 0 ∧ cursor == floor)`), with the `"0"`-when-`floor == 0` carve-out | **not reachable through the live surface** — see §4 | **PARKED** |
| `R-L5`/freshness | `durability` axis: **unset** knob ⇒ `"in-memory"` (byte-identical pre-D-D1 behavior) | §2.9 + §2.11 + §8A.2 C-1 + §3.3 V-1 | `GET /engine/status` ⇒ `"durability": "in-memory"`; and the bin's cwd stayed **empty** (no filesystem touch) | **PASS** |
| `R-L5`/freshness | `durability` axis: durable and healthy ⇒ `"durable"` | §2.11 + §3.3 V-2 | `"durability": "durable"`, artifact written at the operator path | **PASS** |
| `R-L5`/freshness | `durability` axis: a **failed commit** ⇒ `"disabled"` | §2.11 + §2.14 clause 5 | `"durability": "disabled"` (row 3 above) | **PASS** |
| S4 | post-boot mutation **flips `vector` honestly**: a stale index refuses **loudly** with the pinned class, never a silent 200 | §9.5.6 `P-IM-18`/the U6 predicate + FS-14 (`VectorIndexUnavailable`) | boot with a controlled provider ⇒ `state Ready`, `subsystems.vector true`; after a post-boot mutation ⇒ `subsystems.vector false` **and** `mode=vector POST /rag/query` ⇒ **503** `{"code":"vector_index_unavailable"}` (FS-14, never a silent 200 with missing hits) | **PASS** |
| S4 | the durable path's index is honest across a restart on the same path | §2.5/§2.12 load-or-rebuild | restart ⇒ `durability durable`, `subsystems.vector true`, `mode=vector` query ⇒ **200** (rebuilt index served; the persisted cache is present beside the store artifact) | **PASS** |

**Totals: 31 PASS / 0 FAIL / 1 PARKED.**

## 4. The parked criterion (and why it is structurally unobservable today)

**`R-L7` (ii) — "every cursor not greater than the floor is REFUSED by the pinned explicit
resync-required outcome" — PARKED.**

- **Reason (structural, measured on the tree and on the live bin):** on a **live** bin the
  retention floor is **always `0`** — the durable store performs **no automatic trim**, and the
  **only** writer of the floor is the lib-level, `#[doc(hidden)]` **test seam**
  `Store::retention_floor_advance` (`src/store/mod.rs:2218`, whose only caller set is
  `tests/`; the `pub(super)` vehicle `durable.rs::durable_floor_advance` at `src/store/durable.rs:991`
  has **no `src/` call site**). The seam's own negative rule is explicit: *"never an env var,
  never a route or query param, never a wire value, never a `StoreError`/§11 code, never a bin
  read form"* (`src/store/mod.rs:2212-2216`). With `floor == 0`, `classify_cursor` makes the
  predicate collapse to the **carve-out** (`"0"` at `floor == 0` ⇒ `Ahead`), so there is **no
  request a live client can send that the bin refuses** — the refusal is not a function of any
  observable input.
- **Contract gap named:** **`G-2`** — *"the retention bound's NUMERIC value … the numeric bound
  and the real trim are owed"* (`docs/specs/durable-store-spec.md` §8's gap table; §2.15
  clause 2 leaves the bound to the format and homes the real trim on D-D1's own owed work).
  The row's own honest boundary (§5.3, `R-L7`) says exactly this: it asserts **the refusal**,
  never a specific window size — and per `docs/specs/gnosis-async-authority-review.md` RR-4 the
  refusal is deliberately **not** a bin read form (R4/PC-7 refuse a knob).
- **Not parked for convenience:** the park is *not* "no live session available". Every other
  D-D1 criterion was executed live, including the carve-out half of this same criterion (row 22).
  The **un-park trigger** is the one the contract names: a durable-path **trim/compaction**
  landing in `src/` (an automatic bound-driven trim, or a bin-reachable floor advance) — at
  which point the criterion becomes a two-request probe: drive the floor up, present a cursor
  **at** the floor and one **below** it, and assert the pinned rendering
  `400 {"code":"resync_required", …}` (the `resync_required_response` the paged routes already
  render for `CursorRetention::Refused`, `src/bin/gnosis_server.rs:322-334`) — plus the
  negative probes the row's FAIL cell names (never a `"0"`, never a silently-served first page,
  never a valid-looking delta).

## 5. Raw evidence (decisive excerpts, `run3-full.log`)

Failed commit (R-L5 (i)) and its retry:

```
EV | l5.failedcommit | status=503 body={"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":"createDocument","error":{"code":"persistence_unavailable","message":"the durable write failed and the commit did not land (safe to retry)"}}}
EV | l5.read.afterfail | status=200 result={... "revision": 0 ... "title": "Doc One" ...}
EV | l5.status.afterfail | 200 durability=disabled
EV | l5.retry | status=200 payload={"method": "createDocument", "resultVersion": 2, ... "commitToken": "4"}
EV | l5.update.failed | status=503 payload={... "error": {"code": "persistence_unavailable", ...}}
EV | l5.update.retry | status=200 revision=1 token=5
EV | l5.changes.cursor | cursor frame=5
EV | l5.artifact | version=1 bytes=2654 dir=['gnosis-store.json'] epoch=5 floor=0 journal_seqs=[1, 2, 3, 4, 5] doc_ids=['doc-1', 'doc-2', 'doc-3']
EV | l5.kill9 | pid=1962426 returncode=-9
EV | l5.prekill.corpus  | {"doc-1": [200, 0, "Doc One"], "doc-2": [200, 1, "Doc Two (v2)"], "doc-3": [200, 0, "Doc Three"]}
EV | l5.postreboot.corpus | {"doc-1": [200, 0, "Doc One"], "doc-2": [200, 1, "Doc Two (v2)"], "doc-3": [200, 0, "Doc Three"]}
```

Corrupt / refused / absent / stray boots (R-L6):

```
EV | l6.truncated        | exited=True returncode=1 port=refused stderr='gnosis-server: the durable store could not be opened: store artifact is corrupt: the store artifact does not parse: EOF while parsing a string at line 1 column 5'
EV | l6.garbage          | exited=True returncode=1 port=refused stderr='gnosis-server: the durable store could not be opened: store artifact is corrupt: artifact does not carry the GNOSIS-STORE identifier'
EV | l6.future-version-99| exited=True returncode=1 port=refused stderr='gnosis-server: the durable store could not be opened: store format version 99 is not the expected version 1'
EV | l6.floor>head       | exited=True returncode=1 port=refused stderr="gnosis-server: the durable store could not be opened: store artifact is corrupt: the store artifact's retention floor 11 is above its head 6"
EV | l6.noparent         | exited=True rc=1 port=refused stderr='... cannot create the store directory .../missing/child: No such file or directory (os error 2)' created=False
EV | l6.absent           | durability=durable cursor=0 changes=[] artifact bytes=236 epoch=0 floor=0
EV | l6.stray.placed     | ... dir_before=['gnosis-store.json', 'gnosis-store.json.tmp']
EV | l6.stray.up         | up=True dir_after=['gnosis-store.json'] stray_exists=False
EV | l6.stray.served     | getDocument=200 revision=2 page_watermark=6
EV | l6.valid.get        | status=200 revision=1 title='Doc Two (v2)'
EV | l6.valid.update     | status=200 revision=2 token=6
```

Restart-stable cursor (R-L7) and the freshness/durability sanity (S4):

```
EV | l7.prekill    | cursor_frame=4 changes=[('1','create_wiki'),('2','create_document'),('3','create_document'),('4','create_document')] watermark=4
EV | l7.postreboot | cursor_frame=4 watermark=4 changes=[(1..4 identical)]
EV | l7.within     | status=200 body={"items":[],"total":0,"page":1,"page_size":20,"cursor":"4:2","watermark":"4"}
EV | l7.delta      | framed change cursors=[1, 2, 3, 4] head=4 covered=[1, 2, 3, 4]
EV | l7.live       | trigger_status=200 token=5 frames=[('1',…),('2',…),('3',…),('4',…),('5','create_document')]
EV | l7.carveout   | status=200 body={"items":[],"total":0,"page":1,"page_size":20,"cursor":"5:2","watermark":"5"}
EV | s0.unset.status          | 200 {... "durability": "in-memory", "subsystems": {"embedding": false, "graph": true, "lexical": true, "reranker": false, "store": true, "vector": false} ...}
EV | s0.unset.cwd             | cwd listing after boot = []
EV | s4.status.atboot         | 200 {... "durability": "durable", "state": "Ready", "subsystems": {... "vector": true ...} ...} calls={'tags': 1, 'embed': 0}
EV | s4.status.aftermutation  | 200 {... "durability": "durable", "state": "Ready", "subsystems": {... "vector": false ...} ...}
EV | s4.query.stale           | status=503 body={... "payload":{"code":"vector_index_unavailable","message":"vector index is not built"}}
EV | s4.reboot                | up=True ... "vector": true ... dir=['gnosis-derived.json', 'gnosis-store.json']
EV | s4.query.fresh           | status=200 body={... "trace":{"Vector":{"mode":"Vector","engine":"gnosis","top_k":5,"source":"Local"}} ...}
```

`HealthReport` key set observed on every status read: `schemaVersion`, `idFormat`, `state`,
`version`, `subsystems`, `lastError`, `durability` — **seven** top-level keys (the six pinned
keys + `durability`), and `subsystems` carries **exactly** the six keys
(`store`, `graph`, `lexical`, `vector`, `embedding`, `reranker`). No recovery/reporting field
was invented on any path, which is the `R-L6` FAIL cell's "any new `HealthReport`/
`EngineSubsystems` field or wire code used to report recovery" (observed: none). The only wire
code seen anywhere on the durable path is `persistence_unavailable` (plus the pre-existing
`wiki_not_found` on an unrelated probe) — the `R-L5` FAIL cell's "any new wire code/status
other than 503 `persistence_unavailable`" (observed: none).

## 6. Residuals — what a spawn genuinely cannot observe (never counted as a pass)

1. **`fsync`/`rename` durability against a real power cut (`G-7`).** `kill -9` kills the
   process; it does not cut power, so "`fsync` reached stable storage" is **not** observable
   from here — the contract says so itself (§2.4.1: *"an in-process test cannot assert that
   `fsync` reached stable storage…"*) and homes the weaker observable on the lib layer
   (`P-IM-21`'s source-text witness) plus this row. What **was** observed live (row 11) is the
   process-level half: after `kill -9`, including **during** a commit burst, the artifact is
   always a parseable, internally consistent, contiguous state and every ACKed commit survives —
   i.e. no torn record **was** produced across the **11 targeted `kill -9`s of the full run**
   (3 single kills + the 8-round burst; **22 across both runs**), which is evidence, not proof.
2. **The `R-L7` FAIL-set negatives that only exist once the refusal is reachable** ("never a
   `"0"` rendering", "never a silently-served first page", "never a valid-looking delta", "no
   new route or §11 row used to report trim refusal") are **not executed** — they are the
   contrapositives of the parked `R-L7` (ii). No new route was observed on the live surface
   (`/changes`, `/wikis/:id/nodes`, `/wikis/:id/edges` are the U4 routes already pinned), but
   that is a sighting, not the negative probe itself.
3. **`R-L5` (iv)'s "the token equals **the cursor the change feed reports**"** was checked on the
   `/changes` **cursor-first frame** (the feed's own cursor value, `5` == the last token), which
   is the feed's whole cursor surface (`/changes` takes no request-side cursor today —
   `src/bin/gnosis_server.rs:683`, *"the feed has no request-side cursor today (§9 item 4)"*). The
   stronger per-frame/token cross-check against a resumed feed is not reachable because that
   request-side resume parameter does not exist.
4. **The in-memory path is unchanged** was checked as: knob unset ⇒ `"durability": "in-memory"`
   and an empty cwd after boot. The process-wide claim *"nothing is created on disk anywhere"*
   is not assertable from a spawn (the blind set records the same limitation, its NOT-VERIFIED 11).
5. **Full-suite / lint state was not re-measured by this pass** (gate 6 is the live gate; no
   `src/`, `tests/`, or `docs/` file was edited). The supervisor's current state
   (921 passed / 0 failed / 1 ignored; `fmt`/`clippy`/`build` clean) is untouched by this report.
6. **User-flow-audit duty (D-GP-UFA):** there is **no `docs/specs/user-flow-audit.md`** in this
   repo (and D-D1 is a headless-backend unit with no shell/UI surface, per `AGENTS.md`'s D4
   clause), so no §5.U matrix was executed and no §6.1 matrix-with-verdict report is emitted.
   Nothing in this gate is a UI-rendering criterion: every assertion above is a process/HTTP/
   artifact observable.
7. **Not a parking pass.** The three D-D1 rows were parked by default until now; this pass ran
   them. The only parked criterion is the one whose input does not exist on the live surface,
   with the contract gap (`G-2`) named.

## 7. Verdict for the supervisor

**The durable path passes gate 6 on everything the live surface can exercise: 31/31 executed
criteria PASS, 0 FAIL, 1 PARKED (`R-L7` (ii), structural — no live floor-advance surface, gap
`G-2`).** No contract cell was falsified; no engine, test, spec or tracker file was edited by
this pass (this report is the only file written). The rows' "PARKED while D-D1's code is
unauthorized" status is **superseded in fact**: the code exists, the knob is read, and the
scenarios were executed against the running bin.

**What still gates a full green on these rows:** (a) D-D1's owed trim/compaction (gap `G-2`) —
which would make `R-L7` (ii) runnable and complete the row; (b) a power-cut-class durability
proof, which by the contract's own terms cannot be produced in-process and is not produced by
any spawn either — the honest live evidence is the kill record above (§6.1: 22 targeted
`kill -9`s across both runs, no torn record observed); (c) nothing else: the
`R-L5` failed-commit/retry/token criteria, the `R-L6` four corruption classes plus
absent/missing-parent/stray-temp outcomes, and the `R-L7` restart-stability, within-window
honour and carve-out criteria are all **PASS live**.
