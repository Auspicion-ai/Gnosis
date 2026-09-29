# D-D2 (the retention trim + the numeric bound) — **live-scenario report (gate 6)**

- **Unit:** **D-D2** — the durability follow-on closing gap **`G-2`**: **the retention trim and the
  numeric bound** (`docs/specs/durable-store-spec.md` §2.15.A; landed and green: `cargo test` **934
  passed / 0 failed / 1 ignored** in both env states). **This unit is what makes the battery's `R-L7`
  criterion (ii) runnable for the first time** — the floor can now advance **on its own**. ***(DOC-REVIEW gate (D-D2), gate 8, 2026-09-22 — THIS REPORT'S FIGURES ARE THE DATED RECORD OF ITS OWN RUN (the `934` green figure it quotes is that gate's pass-time measurement, superseded as the current total by `cargo test` **954 passed / 0 failed / 1 ignored** in both env states, carrier `docs/specs/dd2-retention-trim-greens.md`'s suite cell; **no verdict, criterion or count inside this report moves**). **Its live outcome is CONFIRMED in force and is the in-force reading:** `R-L7` (i)/(ii)/(iii) **PASSED LIVE** (the floor advanced **by itself** to `26` at `head 282`, the refusal's pinned bytes observed at and below the floor), `R-L5` and `R-L6` re-confirmed **like-for-like** against the D-D2 bin, **38 verdict rows: 38 PASS / 0 FAIL / 0 row criteria PARKED** with **one sub-observable parked** (the feed-side refusal bytes — structurally unobservable, this report's §5). The battery's own §3.6 row and §4 note carry the same un-park; the parked sub-observable's un-park trigger is a **contract** change (a request-side cursor on `GET /changes`), not a defect of this unit.***)***
- **Rows executed (the contract cells are the contract):**
  - **`R-L7`** — the retention window and the restart-stable cursor on a live bin
    (`docs/specs/p2-gnosis-server-live-pending-battery.md` §3.6, row at `:220`; contract
    `docs/specs/durable-store-spec.md` §5.3 + §2.15 clause 1/1a/2/3 + §2.15.A A.1/A.2).
  - **`R-L5`** — re-confirmed **after the trim landed** (the trim adds one checkpoint write per
    over-bound commit): §5.3 + §2.14/§2.4.2 + §2.15.A A.2 clause 4A.
  - **`R-L6`** — re-confirmed: §5.3 + §2.5/§3.4 F-1/F-2/F-3/F-5/F-6.
- **Gate:** **6 — live scenarios** (this artifact).
- **Date:** 2026-09-26. **Driver:** live-scenario runner (this role). Scratch driver:
  `/tmp/dd2live/driver.py` (python3 stdlib; the D-D1 helper library `/tmp/dd1live/driver.py` is
  **imported verbatim**, so the `R-L5`/`R-L6` legs are the *same code* the D-D1 pass ran, plus new
  trim-aware legs). Raw logs: `/tmp/dd2live/run1-l7.log`, `/tmp/dd2live/run2-l5b-legacy.log`,
  `/tmp/dd2live/run3-l5c.log`, `/tmp/dd2live/run4-raw.log`.
- **Bin:** `target/debug/gnosis-server` (rebuilt-checked current: `cargo build --bin gnosis-server`
  ⇒ `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.04s`, **exit 0**; the binary's
  mtime is later than `src/store/durable.rs` and `src/bin/gnosis_server.rs`).
- **Only file written in the repo:** this report. Everything else is scratch under `/tmp/dd2live*`.

## 1. Verdict summary

| | count |
| --- | --- |
| **verdict rows emitted (criteria executed)** | **38** |
| **PASS** | **38** |
| **FAIL** | **0** |
| **row criteria PARKED** | **0** |
| **sub-observables PARKED** (not a row criterion) | **1** (`R-L7` (ii)'s *feed-side* refusal bytes — structurally unobservable, §5) |

`R-L7`'s **eleven** executed criteria include the one this unit un-parks: **the `cursor <= floor`
refusal, both AT the floor and below it, as the pinned `400 application/json
{"code":"resync_required", …}` bytes, with the floor advanced by the store itself** through
**282 CRUD mutations** and **no seam, no override, no env var**.

## 2. Exact commands and method

```bash
cd "/media/ryanr/Shared Files/Projects/Gnosis"
cargo build --bin gnosis-server                       # exit 0, "Finished `dev` profile … in 0.04s"
python3 /tmp/dd2live/driver.py l7                     # run 1 — R-L7 (11 verdicts)   exit 0
python3 /tmp/dd2live/driver.py l5b legacy             # run 2 — 26 verdicts          exit 0
python3 /tmp/dd2live/driver.py l5c                    # run 3 — the recovery filter  exit 0
python3 /tmp/dd2live/raw_refusal.py                   # run 4 — verbatim refusal bytes, exit 0
# (run 2's `legacy` section calls /tmp/dd1live/driver.py's s0/s1/s2/s4/s5 verbatim)
```

Method (each requirement of this gate, discharged):

1. **Really run, against the spawned bin.** Every scenario spawns
   `target/debug/gnosis-server --port <ephemeral>`; the port is reserved by binding `127.0.0.1:0`
   then released (loopback only). **No cargo test was run** (not this gate's business) and **no
   engine or test file was read-only-violated**: the repo's `src/` and `tests/` were not touched.
2. **Hermeticity.** Each spawn's environment has `GNOSIS_SERVER_STORE_PATH`,
   `GNOSIS_SERVER_OLLAMA_URL`, `GNOSIS_SERVER_OLLAMA_MODEL` and `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS`
   **removed**; only the knob under test (`GNOSIS_SERVER_STORE_PATH`) is set, to the scenario's own
   fresh temp directory. No ambient provider, no ambient store path.
3. **A fresh temp store directory per scenario** (`/tmp/dd2live-*/<scenario>`, created by the
   runner); the corruption/recovery cases start from a copy of a previously valid store.
4. **Targeted process control only.** Every kill is `os.kill(<the pid this runner spawned>,
   SIGKILL)`. **No `pkill`, no `killall`, no pattern-based kill was used anywhere** — the gate-5
   incident (`pkill -f "cargo test"`) is not repeated. Process hygiene is disclosed in §6 item 6.
5. **Assertions read from the observable:** HTTP status line + headers + body bytes, the SSE frames,
   the on-disk artifact (`gnosis-store.json`: `epoch`, `retention_floor`, the journal), process exit
   codes, stderr, and whether a port answers.
6. **The floor is never assumed from the constant.** The bin exposes no floor field on the wire, so
   the floor is **read off the wire's own governed predicate**: cursors are **bisected** against the
   refusal boundary (`refuse(c) ⟺ c <= floor`), so `max{refused cursor}` **is** the served floor.
   The window size is then reported as an **observation**, never asserted (the row's honest
   boundary: *the numeric bound is the format's to pin*).

**Cost of (ii) — the pinned `> 256` driver is practical as written.** The pinned driver is
"`> 256` committed mutations **through the CRUD routes**". Measured: **282 committed mutations in
0.60 s (≈ 467 commits/s)** via `createWiki` + `createDocument` + 280 × `updateDocument`, all
`200`-acknowledged with strictly increasing `commitToken`s. **No documented alternative and no seam
was used** — the row forbids them (*no seam, no override, no env var*), and none was needed. The
floor advanced **by itself** from `0` to `26`.

## 3. Scenario table

`| row | criterion | expected (contract cell) | observed | PASS/FAIL/PARKED |`

### 3.1 `R-L7` — the retention window and the restart-stable cursor (run 1: `/tmp/dd2live/run1-l7.log`)

| row | criterion | expected (contract cell) | observed | verdict |
| --- | --- | --- | --- | --- |
| `R-L7` | (i) precondition: the change surface exposes a **non-`"0"`** cursor on a seeded store | `R-L7` PASS (i) + §2.15 clause 1a pin 2 / §3.1 `V-12` (fresh `0`; non-zero once committed) | cursor-first frame `'282'`; paged `watermark` `282`; highest ACKed `commitToken` `282` | **PASS** |
| `R-L7` | (ii) **the floor advances BY ITSELF** on `> 256` committed mutations through the CRUD routes (no seam/override/env var) | §2.15.A A.1 pins 2/3 (`DURABLE_JOURNAL_RETENTION_MAX_ENTRIES = 256`, trim on the durable commit path, target `max(0, head − 256)`) | **282 CRUD mutations** (0.60 s) → `head = 282`; **refusal-boundary bisection ⇒ served floor = 26** = `head − 256`; first accepted `27`; **10 probes**: `0→400, 17→400, 26→400, 27→200, 28→200, 30→200, 35→200, 70→200, 141→200, 282→200` | **PASS** |
| `R-L7` | (ii) a cursor **AT** the floor is refused by the pinned explicit resync-required outcome | `R-L7` PASS (ii) + D-D1 §2.15 clause 3 (`refuse ⟺ cursor < floor ∨ (floor > 0 ∧ cursor == floor)`); U4 §3.9 bytes | `GET /wikis/:id/nodes?cursor=26` ⇒ **HTTP 400**, `Content-Type: application/json` **exactly**, body `{"code":"resync_required","message":"the presented cursor names a sequence outside the retained window; re-read the affected entities through the ordinary read routes and resume de-dup"}` (key set `{"code","message"}`, in that order) | **PASS** |
| `R-L7` | (ii) a cursor **BELOW** the floor is refused by the same outcome (incl. `"0"` naming a discarded seq) | same cell; §2.15 clause 3's carve-out does **not** apply when `floor > 0` | `cursor=25` ⇒ **400** same bytes; `cursor=19` ⇒ **400**; `cursor=0` ⇒ **400** (floor `26 > 0`) | **PASS** |
| `R-L7` | (ii) within-window cursors are **honoured** (never refused, never rendered `"0"`) | `R-L7` PASS (ii): *"the within-window cursor is honoured (equality ⇒ caught up; ≥ ⇒ the correct delta)"* | `cursor=27` ⇒ **200** `page=1 watermark=282`; `cursor=28` ⇒ **200**; `cursor=282` (= head, caught up) ⇒ **200** | **PASS** |
| `R-L7` | (ii) the **one carve-out**: `"0"` on a store with `floor == 0` is **ANSWERED** | §2.15 clause 3 + `V-11`/`P-IM-29` (`"0" ∧ floor == 0` ⇒ answered) | fresh empty store: `cursor=0` ⇒ **HTTP 404 `wiki_not_found`** — *the route's ordinary FS-2 read error, **not** the `resync_required` refusal* (`refused=False`); the same store after one commit (`floor == 0`, `head = 1`): `cursor=0` ⇒ **200**, page 1 | **PASS** |
| `R-L7` | (i) the cursor is **restart-stable** across a real process boundary | `R-L7` PASS (i): *same decimal value after the re-boot; never `"0"`, never a reset* | pre-restart cursor `'282'` → **`kill -9` the pid we spawned** (`pid 2222772`, rc `-9`) → re-boot **same path** → post-restart cursor `'282'`, `watermark 282` (equal, non-zero) | **PASS** |
| `R-L7` | (ii) after the restart the AT-floor cursor is **still** refused and the floor did **not** move | §2.15 clause 1a pin 3 (the floor is **persisted** with its checkpoint; never lowered) + clause 3 | post-restart bisection ⇒ served floor **26** (`==` pre-restart `26`); `cursor=26` ⇒ **400** `{"code":"resync_required",…}` | **PASS** |
| `R-L7` | (iii) the **pre-restart cursor is honoured** after the restart (inside the window) | `R-L7` PASS (iii) | `GET /wikis/:id/nodes?cursor=282` on the re-booted bin ⇒ **200**, the wiki's nodes in the body | **PASS** |
| `R-L7` | (iii) the feed frames **every retained `seq` contiguously (no gap)** and reaches the head | `R-L7` PASS (iii) + U4 §2.1/§3.6 (`journal_entries_after(floor)` ⇒ one frame per retained entry) | `GET /changes` framed **256** change frames, cursors **`[27..282]`**, `contiguous=True`, `oldest == floor+1` (`27`), `newest == head` (`282`) — *(256 is reported as an **observation** of the window, not asserted)* | **PASS** |
| `R-L7` | (iii) a **live commit** arrives as **its own frame**, and the delta from the previous process's cursor is **correct and complete** | `R-L7` PASS (iii): *"the delta from that cursor … correct and complete … a REPEAT — not a gap — tolerated"* | cursor persisted pre-restart `282`; two post-restart commits returned tokens `283`, `284`; the frames above that cursor were **exactly `[283, 284]`** (one frame per commit, no gap, none missing) | **PASS** |

### 3.2 `R-L5` — re-confirmed after the trim landed (run 2 + run 3)

| row | criterion | expected (contract cell) | observed | verdict |
| --- | --- | --- | --- | --- |
| `R-L5/freshness` | durability axis, knob **unset** | §2.11 (in-memory) | `durability='in-memory'`, `state=Unavailable`, keys unchanged | **PASS** |
| `R-L5/freshness` | durability axis, durable healthy | §2.11 (`"durable"`) | `durability='durable'`, artifact version 1 | **PASS** |
| `R-L5` | (i) a failed durable write ⇒ the dedicated §11 outcome, **no token** | §2.14 / A.2 clause 4A: `Err(PersistenceUnavailable)` ⇒ **503 `persistence_unavailable`**, no `resultVersion`/`commitToken` | `createDocument` under `chmod 0555` ⇒ **503** `{"code":"persistence_unavailable","message":"the durable write failed and the commit did not land (safe to retry)"}` | **PASS** |
| `R-L5` | (i) **nothing moved** (pre-commit state; `epoch`-derived freshness unchanged) | §2.4.2 | document still `revision 0`; paged `watermark` **3 before / 3 after**; graph unchanged | **PASS** |
| `R-L5` | (i) `GET /engine/status` reads `durability:"disabled"` | §2.11/§2.14 clause 5 | `"durability": "disabled"` | **PASS** |
| `R-L5` | (i-b) the same failure on a base-revision mutation | §2.14 clause 5 | `updateDocument` (base `0`) under `chmod 0555` ⇒ **503 `persistence_unavailable`**, no token | **PASS** |
| `R-L5` | (ii) the retry is **not** `ConflictError` and succeeds | §2.14 clause 5 | same request after `chmod 0755` ⇒ **200**, `resultVersion 2`, `commitToken "4"` | **PASS** |
| `R-L5` | (ii) the same request at the same `base_revision` ⇒ `revision == prev + 1` | §2.14 clause 5 | ⇒ **200**, `revision 1` (`= 0 + 1`), `commitToken "5"` | **PASS** |
| `R-L5` | (ii) after the success the status reads `durability:"durable"` again | §2.14 clause 5 + §2.11 | `"durability": "durable"` | **PASS** |
| `R-L5` | (iv) the token is a decimal string, strictly greater than the previous commit's, and equals the change feed's cursor | §2.13 + §2.6.1 + F2 §4.6 | tokens `['1','2','3','4','5']`; `/changes` cursor-first frame `5` | **PASS** |
| `R-L5` | (iii) `kill -9` really kills (own pid) and leaves no listener | §2.4.1 | `returncode -9`, `port=refused` | **PASS** |
| `R-L5` | (iii) after the re-boot the corpus reads the **last committed** state (no torn/lost/duplicated record) | §2.4.1 | pre == post for all 3 documents (`doc-1` r0, `doc-2` r1, `doc-3` r0) | **PASS** |
| `R-L5` | (iii) the artifact carries no torn record (`floor <= head`, contiguous journal, no duplicate doc) | §2.3 | `version 1 floor 0 head 5 journal [1..5] contiguous=True`, docs unique | **PASS** |
| `R-L5` | (iii-strengthened) **8 × `kill -9` during a durable-commit burst** (D-D1's driver, re-run verbatim against the D-D2 bin) | §2.4.1/§2.4.2 | rounds ok **8/8**: acked 32–113; every round `version 1`, `floor 0 <= head`, journal contiguous `1..head`, head ≥ highest ACKed token, re-boot up, **all ACKed documents served** (e.g. `93/93`, `113/113`) | **PASS** |
| `R-L5` | (iii-strengthened, **TRIM ENGAGED**) 3 × `kill -9` during an **over-bound** commit burst — the kill lands in the window that now contains the **trim's own checkpoint write** | §2.15.A A.2 (the trim runs on the durable commit path, after the commit's own write, inside its critical section; `write_atomic` = temp→fsync→rename) + §2.4.1 | rounds ok **3/3**, every round `floor > 0` (trim really engaged): `(head 312, floor 56, retained 256, 311/311 served)`, `(head 309, floor 52, retained 257, 307/307)`, `(head 316, floor 59, retained 257, 314/314)`; each artifact `version 1`, `floor <= head`, journal a **contiguous window** (`[57..312]`, `[53..309]`, `[60..316]`), no duplicate document, `head >= highest ACKed token`, re-boot up, and the **AT-floor cursor still refused after the restart** | **PASS** |
| `R-L5`/`R-L7` | (recovery filter) a kill between a commit's write and its trim leaves the artifact **at/over the bound**; after the re-boot the **served** floor is re-derived to `>= head − 256` and never lowered | §2.15 clause 1a pin 2's **recovery-time filter** / A.2 (b) `max(restored_floor, head − 256)` (a **raise** is conformant, a lowering forbidden — `V-12` (iii)/`I6`) | rounds ok **4/4**; **1/4** caught the pre-trim window: artifact `head 306, floor 49, retained 257` ⇒ re-boot ⇒ **served floor 50 = head − 256** (a **raise** from 49, never a lowering); other rounds `(316/60/256)`, `(312/56/256)`, `(310/54/256)` unchanged | **PASS** |

### 3.3 `R-L6` — recovery-or-refuse, re-confirmed (run 2)

| row | criterion | expected (contract cell) | observed | verdict |
| --- | --- | --- | --- | --- |
| `R-L6` | (ii) a **valid** store recovers: corpus served element-wise; a post-restart `update` from base `r` ⇒ `r + 1` | §2.5/§3.4 F-1..F-3 | `getDocument` ⇒ 200 `rev 1`; `update` from base 1 ⇒ 200 `rev 2` (`expected 2`) | **PASS** |
| `R-L6` | (i) **truncated** artifact ⇒ exit non-zero + stderr, **no listener**, no fabricated `state`/`Ready`/`Degraded` | §3.4 F-1; `R-L6` PASS (i) | `rc=1`, stderr `gnosis-server: the durable store could not be opened: store artifact is corrupt: the store artifact does not parse: EOF while parsing a string at line 1 column 5`, `port=refused` | **PASS** |
| `R-L6` | (i) **garbage** artifact ⇒ same refusal | §3.4 F-1 | `rc=1`, stderr `… artifact does not carry the GNOSIS-STORE identifier`, `port=refused` | **PASS** |
| `R-L6` | (i) **future format version** ⇒ same refusal | §3.4 F-2/§2.3 | `rc=1`, stderr `… store format version 99 is not the expected version 1`, `port=refused` | **PASS** |
| `R-L6` | (i) **`floor > head`** artifact ⇒ same refusal (a D-D2-relevant corruption class) | §2.15 clause 1a pin 2 + §2.3 fail-closed | `rc=1`, stderr `… the store artifact's retention floor 11 is above its head 6`, `port=refused` | **PASS** |
| `R-L6` | (absent path) starts fresh | §2.3/§2.15.A A.1 pin 6 (`V-12` (i)) | `durability=durable`, `epoch 0`, `floor 0`, cursor `0`, artifact 236 bytes | **PASS** |
| `R-L6` | (missing parent) fails closed, chain not created | §2.3 (no silent directory creation) | `rc=1`, stderr `… cannot create the store directory … No such file or directory (os error 2)`, `port=refused`, `path_created=False` | **PASS** |
| `R-L6` | (iii) a **stray temp artifact** is ignored/removed and the boot serves the previous committed revision | §2.4.1 (the two halves of the corruption policy) | `epoch` before/after **6/6**, stray file gone (`dir=['gnosis-store.json']`), served `revision 2` | **PASS** |

### 3.4 Freshness/honesty sanity on the durable path (`S4`, D-D1's extra section, re-run)

| row | criterion | expected | observed | verdict |
| --- | --- | --- | --- | --- |
| `S4` | durable boot with a controlled provider | §2.12 | `durability=durable`, `state=Ready`, `subsystems.vector=True`, `calls={'tags':1,'embed':0}` | **PASS** |
| `S4` | post-boot mutation flips the vector axis honestly (stale index refuses loudly) | U6/FS-14 | `subsystems.vector=False`; `mode=vector` ⇒ **503 `vector_index_unavailable`** (never a silent 200) | **PASS** |
| `S4` | restart on the same path: the rebuilt index is fresh and the vector leg serves | §2.12 `Loaded`/rebuild | `subsystems.vector=True`; `mode=vector` ⇒ **200** (`embed_calls 1`), derived artifact present | **PASS** |

## 4. Raw evidence

**The floor advanced by itself, and it is the refusal boundary** (`run1-l7.log`):

```
EV | l7.burst | commits_acked=282 highest_acked_token=282 seconds=0.60 (467 commits/s) final_revision=280
EV | l7.pre | cursor_frame=282 watermark=282 highest_acked=282
EV | l7.floor | observed floor=26 first_accepted=27 head=282 probes=[(282, 200, False), (0, 400, True),
    (141, 200, False), (70, 200, False), (35, 200, False), (17, 400, True), (26, 400, True),
    (30, 200, False), (28, 200, False), (27, 200, False)]
EV | l7.floor_formula | head - 256 = 26 (contract A.1 pin 3 target)
```

**The refusal's exact bytes**, verbatim from a live spawn (`run4-raw.log`; the 270-commit store,
`head(watermark)=272`, derived floor `16`):

```
--- AT the floor: GET /wikis/:id/nodes?cursor=16 -> HTTP 400 Content-Type='application/json' Content-Length=186
    body: {"code":"resync_required","message":"the presented cursor names a sequence outside the retained window; re-read the affected entities through the ordinary read routes and resume de-dup"}
--- BELOW the floor: GET /wikis/:id/nodes?cursor=15 -> HTTP 400 Content-Type='application/json' Content-Length=186
    body: {"code":"resync_required","message":"…"}
--- INSIDE the window: GET /wikis/:id/nodes?cursor=17 -> HTTP 200 Content-Type='application/json' Content-Length=284
    body: {"items":[{"document_id":"doc-1","node_id":"n1",…}],"total":2,"page":1…
--- artifact: version=1 epoch(head)=272 retention_floor=16 journal_entries=256 span=[17..272] len==head-floor=True
--- kill: pid=2224733 rc=-9
```

**The cursor is restart-stable and the persisted floor is restored** (`run1-l7.log`):

```
VERDICT | R-L7 | (i) the cursor is RESTART-STABLE … | PASS | pre-restart cursor='282' (watermark 282)
  -> kill -9 pid 2222772 (rc -9) -> re-boot same path -> post-restart cursor='282' (watermark 282);
  equal=True; non-zero=True
EV | l7.floor_post | observed floor=26 (pre-restart 26) first_accepted=27 probes=[… (26, 400, True) …]
VERDICT | R-L7 | (ii) after the restart the AT-floor cursor is STILL refused and the floor did not move … | PASS
  | post-restart observed floor=26 == pre-restart floor=26; GET ?cursor=26 => HTTP 400 ct='application/json'
  body={"code":"resync_required",…}
```

**The feed and the delta** (`run1-l7.log`):

```
EV | l7.feed | cursor frame=282 framed=256 range=[27..282] contiguous=True
  oldest==floor+1=True newest==head=True
EV | l7.live | trigger=[(200, 'doc-2', '283'), (200, 'doc-3', '284')]
  live framed seqs=[27 … 284] delta_after_cursor=[283, 284] expected=[283, 284]
```

**The trim-engaged crash rounds** (`run2-l5b-legacy.log`, `run3-l5c.log`):

```
EV | l5b.0 | kill_after_acks=311 rc=-9 artifact(version=1 head=312 floor=56 retained=256
  journal_span=[57..312] contig=True docs=311) reboot_up=True restored_acked_docs=311/311
  post_restart_AT_floor_refused=True (HTTP 400 '{"code":"resync_required",…') ok=True
EV | l5b.1 | head=309 floor=52 retained=257 … restored_acked_docs=307/307 ok=True
EV | l5b.2 | head=316 floor=59 retained=257 … restored_acked_docs=314/314 ok=True
EV | l5c.1 | rc=-9 acked=304 artifact(head=306 floor=49 retained=257 over_bound=True) -> reboot_up=True
  served_floor=50 (head-256=50, pre-restart floor=49) first_accepted=51 probes=11 ok=True
```

**`R-L6` stderr excerpts** (the three corruption classes + the missing-parent class) are quoted
verbatim in §3.3; each is `rc=1` with `port=refused`.

## 5. Parked criteria (and the one parked sub-observable)

**No row criterion is parked.** All **eleven** `R-L7` criteria, all **sixteen** `R-L5`-family
criteria, and all **eight** `R-L6` criteria were **executed against a live spawn** (the previous
park of `R-L7` (ii) — *"no live floor-advance surface exists: `retention_floor` is `0` on every live
bin"* — is discharged in fact by this unit: the floor is now `26`/`28`/`56`/`59` on real durable
stores, advanced by the store's own commit-path trim).

**One PARKED sub-observable — `R-L7` (ii)'s *feed-side* refusal bytes — structural:**

- **What cannot be observed:** a `resync_required` refusal rendered by **`GET /changes`** itself.
- **Why it is structural (the contract gap named):** **the change feed takes no request-side
  cursor** — U4's contract pins *"**no `?since=`, no replay log, no READY gate**"* (`docs/specs/
  u4-cursor-paged-reads.md` §3.10 item 4; §3.4's refusal list; the landed handler's own doc comment:
  *"the feed has no request-side cursor today (§9 item 4)"*), and U4 §3.9 states the feed's refusal
  bytes are asserted *"as rendered **wherever a refused cursor can be presented**"*. On the live
  surface **no cursor can be presented to the feed at all**, so this rendering has no live input.
  The refusal's **pinned encoding is nevertheless asserted live** on the surface that *does* accept
  a cursor — the paged reads (`§4`, verbatim bytes) — which is the same encoding U4 §3.9 pins for
  both (`400` / `application/json` exactly / `{"code":"resync_required"}`).
- **Not a convenience park:** this is not "no live session available" (every other criterion of every
  row ran), and the un-park trigger is not a code change in this unit — it is a **contract change**:
  a request-side cursor (or a `?since=`) on the feed. Until that exists, no spawn can produce these
  bytes.

## 6. Residuals / honest limits

1. **No `R-L7` criterion is claimed beyond what the spawn shows.** The row's honest boundary is
   respected: **the window size is never asserted** — `head − floor` was asserted only as
   `contiguous`, `oldest == floor+1`, `newest == head`, with the size (256) printed as an
   **observation**, and the refusal boundary was **measured**, not assumed from the constant.
2. **The floor is read off the wire's own predicate, not from a field.** The bin exposes no
   `retention_floor` field (§2.11's `HealthReport` gains none), so the served floor is obtained by
   **bisecting the refusal boundary** — which is exactly the contract's governed predicate
   (`refuse(c) ⟺ c <= floor`). Cross-checked against the on-disk artifact (`epoch`,
   `retention_floor`, journal span, `len == head − floor`).
3. **The "`0`-at-`floor == 0` carve-out" on a *truly empty* store returns the route's ordinary
   `404 wiki_not_found`, not a page.** On a store with no wiki there is nothing to read, so the
   paged route's own FS-2 outcome (`u4` §3.7/`FS-2`: unknown wiki ⇒ `404 wiki_not_found`) is what a
   spawn observes. The carve-out's decisive reading — **the cursor is not refused** — holds
   (`refused=False`), and with one commit present the same `"0"` cursor is **answered `200`**
   (`floor` still `0`). Recorded so a later reader does not mistake the `404` for a refusal.
4. **A rewind-induced `REPEAT` was not produced live.** The row *tolerates* a repeat after a
   recovery that rewound to a checkpoint; it does not require one. Every `kill -9` round's artifact
   had `head` equal to the highest committed entry with a contiguous window, so no already-served
   `seq` was re-presented. The repeat-tolerance half is therefore **not claimed as observed** (the
   D-D1 report's same limitation is unchanged).
5. **The pre-trim crash window is a real, contract-permitted state, not a finding.** One crash round
   left an artifact with `head − floor = 257` (one entry over the bound): the kill landed **after
   the commit's durable write published the head and before the trim's checkpoint write** — the
   ordering §2.15.A A.2 pins (`trim AFTER the commit's head is published, inside the same critical
   section`). The next `open` re-derived the served floor to `max(restored_floor, head − 256)`
   (`49 → 50`, a **raise**, conformant; a lowering is forbidden) — the recovery-time filter's own
   reason to exist, asserted live in run 3. **No contract cell is falsified.**
6. **Process hygiene (disclosed, with the fix).** Four of **my own** spawns leaked and were cleaned
   up: three `l5b` *reboot* servers (my `l5b` section killed `srv` but not `srv2` — fixed in the
   `l5c` section) and the first aborted `l7` run's server (the run raised before its kill). Each
   leaked pid was **attributed from my own logs** (its `pid=`/`port=`/`store=` spawn line, e.g.
   `pid=2222955 port=39759 store=/tmp/dd2live-vlztas4u/l5b-0`) and killed **by explicit pid**
   (`kill -9 <pid>`), one at a time — **no `pkill`, no `killall`, no pattern kill, and no
   unattributed pid was ever signalled** (a `ps` sweep after the cleanup shows **no** `gnosis-server`
   process left). The leaked servers were never queried again and share no store path or port with
   any later scenario, so they cannot have influenced a verdict.
7. **Scope of what was executed.** The repo was not modified by this pass except for this report
   (`git status --porcelain` is in §7); no `cargo test`/`clippy`/`fmt` run belongs to gate 6 and
   none was run (the unit's own `934 passed / 0 failed / 1 ignored` is the supervisor's record).
   The `R-L5`/`R-L6` legs are the D-D1 driver **re-run verbatim**, so their re-confirmation is
   like-for-like against the D-D2 bin; the new legs (`l7`, `l5b`, `l5c`) are trim-aware **additions**
   (the D-D1 driver's `s3` section is superseded by `l7` — its former park is now discharged, and
   its `range(1, head+1)` contiguity assertion is replaced by a floor-aware one).

## 7. Gate-6 verdict

**`R-L7` (all eleven criteria) — PASS live. `R-L5` (sixteen criteria, including the trim-engaged
crash rounds) — PASS live. `R-L6` (eight criteria) — PASS live. 38 verdict rows: 38 PASS / 0 FAIL /
0 row criteria PARKED (1 sub-observable parked, structural, §5).**

**No live result contradicts the `*-greens.md` set or the contract cells above.** `D-D2` (and the
re-confirmed `R-L5`/`R-L6`) **passes gate 6**. Nothing needs to change for these rows; the only
outstanding item is the parked sub-observable (§5), whose un-park trigger is a **contract** change
(a request-side cursor on `GET /changes`), not a defect in this unit.

`git status --porcelain` — **snapshot taken 2026-09-26T21:02:00Z, 60 entries** (the in-flight units'
working-tree changes, **plus this report as the single file this pass wrote**; the tree is **moving
under this pass** — a concurrent unit landed `tests/blind_dd2_retention_trim_greens.rs` between the
first and the last `git status` of this pass, so the count is a timestamped snapshot, not a fixed
figure). **This pass modified no `src/`, no `tests/`, no `Cargo.toml` and no tracker**: the only
entry attributable to it is
`?? docs/specs/dd2-durable-store-live-report.md`.

```
 M AGENTS.md
 M Cargo.toml
 M docs/HANDOFF.md
 M docs/decisions.md
 M docs/defects.md
 M docs/next-steps.md
 M docs/pending.md
 M docs/specs/7-2-wire-live-pending-battery.md
 M docs/specs/7-2-wire-property-register.md
 M docs/specs/engine-wire-contract.md
 M docs/specs/gnosis-gr-inbound-review.md
 M docs/specs/gnosis-grq-inbound-review.md
 M docs/specs/p1a-document-crud-wire-live-pending-battery.md
 M docs/specs/p1a-document-crud-wire.md
 M docs/specs/p2-gnosis-server-live-pending-battery.md
 M docs/specs/p2-gnosis-server.md
 M src/bin/gnosis_server.rs
 M src/lib.rs
 M src/server.rs
 M src/store/mod.rs
 M src/wire/crud.rs
 M src/wire/error.rs
 M src/wire/sse.rs
 M src/wire/status.rs
 M tests/blind_p1a_crud_wire_greens.rs
 M tests/blind_p2_gnosis_server_greens.rs
 M tests/blind_u3_status_honesty_greens.rs
 M tests/blind_u5_boot_vector_index_greens.rs
 M tests/crud_wire_conformance.rs
 M tests/gnosis_server_conformance.rs
 M tests/gnosis_server_e2e.rs
 M tests/props_consistency.rs
 M tests/props_gnosis_server.rs
 M tests/props_retrieval.rs
 M tests/props_wire.rs
 M tests/rag_query_integration.rs
 M tests/retrieval_stack_integration.rs
 M tests/u5_boot_vector_index_conformance.rs
 M tests/wire_conformance.rs
?? docs/specs/dd1-durable-store-greens.md
?? docs/specs/dd1-durable-store-live-report.md
?? docs/specs/dd2-durable-store-live-report.md      <-- this pass (the only repo file written)
?? docs/specs/durable-store-spec.md
?? docs/specs/gnosis-async-authority-review.md
?? docs/specs/u4-cursor-paged-reads-greens.md
?? docs/specs/u4-cursor-paged-reads.md
?? docs/specs/u6-vector-index-freshness-greens.md
?? src/provider.rs
?? src/store/durable.rs
?? tests/blind_dd1_durable_store_greens.rs
?? tests/blind_dd2_retention_trim_greens.rs         <-- landed by a concurrent unit during this pass
?? tests/blind_u4_cursor_paged_reads_greens.rs
?? tests/blind_u6_vector_index_freshness_greens.rs
?? tests/dd1_durable_store_conformance.rs
?? tests/dd1_gate4_host_findings.rs
?? tests/dd2_retention_trim_conformance.rs
?? tests/props_dd1.rs
?? tests/props_u4.rs
?? tests/u4_cursor_paged_reads_conformance.rs
?? tests/u6_vector_freshness_conformance.rs
```
