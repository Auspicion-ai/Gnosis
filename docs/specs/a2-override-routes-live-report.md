# `A2` (the override / traversal routes) — **live-scenario report (gate 6)**

- **Unit:** **`A2`** — the **override/traversal-routes unit**: the four manual-override surfaces over the wire
  (`declareCommunity`, `updateCommunitySummary`, `resolveEntities`, `mergeFacts`) with `A1`'s required positional
  `&Authorship` reaching the caller.
- **Row executed:** **`R-L9`** — `docs/specs/p2-gnosis-server-live-pending-battery.md` **§3.6's main table**
  (the row at `:222`, the sixth row of the section's `SIX`; §3.6's count reads **SIX** at `:198`), whose criteria
  are `docs/specs/a2-override-routes-spec.md` **§9.2 (i)–(vii)** (the row's own four cells are that table,
  criterion for criterion). **The row was `CONTRACT-ONLY / PARKED — NOT EXECUTED`; this pass EXECUTES it.**
- **Also executed here (the live halves the lib layer parked by name):** `§13.1 P-IM-38`'s **wrong-verb** three-way
  split's live half (`405` on each of the four override rows — the conformance target's `A2_SKIPPED_LIVE_HTTP`) and
  `§13.1 P-IM-43`'s **closed-surface / traversal-read** live control (a read probe is **never `200`**).
- **Gate:** **6 — live scenarios** (this artifact). **Layer (RCA-12): this report is the LIVE/ASSEMBLED evidence.**
  The lib layer is the node suite (`tests/a2_override_routes_conformance.rs` 28/28, `tests/props_a2.rs` 9/9,
  `tests/blind_a2_override_routes_greens.rs` 23/23, trio `1060 passed / 0 failed / 1 ignored`, all **read, not
  re-measured by this role** except the one target re-run in §6). **No lib-level claim is made here and no
  live verdict below is a lib-level verdict.**
- **Driver:** live-scenario runner (this role). Scratch driver `/tmp/a2live/driver.py` (python3 stdlib), scratch
  evidence `/tmp/a2live/run-final.log` (primary), `run-full.log` / `run-full2.log` / `run-full3.log` (the three
  earlier whole-set runs), per-spawn `stdout`/`stderr` files in `/tmp/a2live/`. **No repo file was written except
  this report; no file was added to `src/`, `tests/` or any other `docs/specs/*.md`.**
- **Bin:** `target/debug/gnosis-server` — `cargo build --bin gnosis-server` ⇒ `Finished dev profile … in 0.04s`,
  exit 0; the binary (mtime `2026-09-26 23:13:06 -0500`) is **newer than every file under `src/`** (`find src -name
  '*.rs' -newer target/debug/gnosis-server` ⇒ empty), i.e. it is the current build of the landed `A2` code.
- **Date:** 2026-09-27.

## 1. Verdict summary

| | count |
| --- | --- |
| verdict rows emitted | **22** |
| **PASS** | **22** |
| **FAIL** | **0** |
| **PARKED** | **0** |

Four whole-set runs were made (`run-full`, `run-full2`, `run-full3`, `run-final` — the last adds three further
bonus probes); **the `R-L9` verdicts are identical in all four** (10/10 `R-L9` rows PASS each time). The observable
values quoted below are from `run-final.log`.

**`R-L9` criterion coverage — every criterion of §9.2 (i)–(vii) executed, none skipped:**

| `R-L9` cell | verdict rows | outcome |
| --- | --- | --- |
| (i) the parameter crosses the wire and is recorded | 1 | **PASS** |
| (ii) the equality guard refuses a differing presentation, and nothing landed | 2 | **PASS** (both halves) |
| (iii) the guard accepts the matching presentation | 1 | **PASS** |
| (iv) the engine-chosen branch records and requires `System` | 2 | **PASS** (refusing + accepting probe) |
| (v) the retry semantics are observable | 1 | **PASS** (with the seeding-mechanism disclosure of §5) |
| (vi) the required-argument refusals | 2 | **PASS** (8 `invalid_envelope` probes + the `invalid_json` probe) |
| (vii) the negative control | 1 | **PASS** (`404`; two-state conditioning stated in §2.4) |
| attached live halves (`P-IM-38` wrong-verb, `P-IM-43` closed surface) | 2 | **PASS** |
| route-4 mounting evidence (needed for (v)'s boundary) | 1 | **PASS** |
| bonus probes (§5.2 notes, §5.3 items 5/6, §2.2 note 4) | 6 | **PASS** |

**Live contradiction of the blind-greens / lib-level greens: NONE FOUND.** Every live observable agrees with the
`A2` contract clause it was derived from — the four routes answer with `resultVersion == 2` and a **non-empty
decimal `commitToken`**; the guard's refusal is **`400 validation_error`** with a `commitToken`-less payload and
**no epoch movement**; the engine-chosen branch admits **exactly** `{System, System}`; a repeat merge converges and
publishes its **own** new token each call. **Two documentation drifts** (not live contradictions) are recorded in
§5: the row's precondition cell names a fact-seeding mechanism that does not exist, and `§9.2`'s table has no cell
for the wrong-verb probe that the conformance target parks to `R-L9` by name.

## 2. Exact commands and method

### 2.1 Commands

```bash
cd "/media/ryanr/Shared Files/Projects/Gnosis"
cargo build --bin gnosis-server                     # exit 0, "Finished `dev` profile … in 0.04s"
cargo test --test a2_override_routes_conformance -- --test-threads=1
                                                    # lib-layer cross-check: 28 passed; 0 failed; 0 ignored
python3 /tmp/a2live/driver.py inmemory gap durable   # the whole live set (primary evidence: run-final.log)
```

### 2.2 Spawn / teardown (exactly what was done)

1. **Spawn:** `target/debug/gnosis-server --port <ephemeral>` — the port is reserved by binding `127.0.0.1:0` and
   released (the bin binds loopback only, `parse_port()` at `src/bin/gnosis_server.rs:55-69`; the bind is
   hard-pinned to `127.0.0.1`). Each whole-set run makes **four spawns** — `inmem` (criteria (i)–(iv), (vi), (vii)),
   `gap` (the no-facts route-4 probe) and `dur1`/`dur2` (criterion (v)'s seed pass and drive pass) — and **four
   whole-set runs** were made (plus several single-phase runs during development, plus one supplementary
   verb-probe spawn for §3's `Allow` header).
2. **Hermeticity:** every spawn is given an environment with **`GNOSIS_SERVER_STORE_PATH`,
   `GNOSIS_SERVER_OLLAMA_URL`, `GNOSIS_SERVER_OLLAMA_MODEL` and `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS` REMOVED**, then
   only the knob under test is set (nothing, for the in-memory rows; the temp store directory for criterion (v)).
   So the criteria (i)–(iv)/(vi)/(vii) run on **exactly the row's own precondition** — the **in-memory boot store
   (`Store::new()`), no store path, no provider, no shell, no `A1`, no Astrographer app** — and `GET /engine/status`
   confirms it (`"durability":"in-memory"`, `embedding:false`, `vector:false`).
3. **Isolation:** the only store path ever set is **`/tmp/a2live/durable-store`**, created by this runner for
   criterion (v). **No real or ambient store was touched**; `GNOSIS_SERVER_STORE_PATH` is unset for every other
   spawn (and the unset case is the in-memory boot), so no repository or user store is read or written.
4. **Teardown:** every spawned bin is killed by **its own pid only** (`proc.kill()` on the `Popen` this runner
   created) — **no `pkill`, no `killall`, no pattern-based kill anywhere**. Verified after the run:
   `pgrep -af gnosis-server` matches **no** `gnosis-server` process (only the shell running the check).

### 2.3 The requests

Every override request is the F2 envelope `{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":
<the family's camelCase token>,"args":{…}}}`; `args` carries `caller` **and** `authorship` (`{"source":…,
"authority":…}`, the §3.3 token spellings) as siblings, exactly as §3.1 item 3 / §3.2 item 1 pin. The seeding
calls are the bin's own CRUD routes (`POST /wikis`, `POST /documents`, `POST /documents/:id/update`), so the wiki,
the document and the three nodes `n1`/`n2`/`n3` used by criteria (i)/(iii)/(iv) are **real seeded objects**, not
invented ids.

### 2.4 `AUTH` state — stated explicitly, because §9.2 note 1 admits the ordering caveat

***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — **THE STATE THIS SECTION DESCRIBES IS SUPERSEDED IN FACT AND THE SECTION IS KEPT VERBATIM AS THIS REPORT'S DATED RECORD.** At this report's date the layer was absent (the sweeps below returned zero) and the pass correctly ran auth-OFF; **in force `AUTH` is landed and every boot is auth-ON except `GET /engine/status`**, so `R-L9`'s spawns must read the hand-over line and present the token — which is exactly what §9.3 note 2's re-run obligation asked for and what was executed (`docs/specs/engine-transport-auth-live-report.md` §8.2: `22 PASS / 0 FAIL / 0 PARKED` against the auth-aware bin). **The two consequences this section draws are therefore spent:** *"the token-less probes are the only state that exists today"* and *"the `AUTH`-ON half … is NOT exercisable in this pass — the layer does not exist"* (the latter is carried again, and discharged with its evidence, in §7.2 item 2 below). **No criterion of this report moves:** every one of its 22 verdict rows was run in the auth-OFF state this section names, and the auth-ON re-run reproduced all 22 verdicts unchanged.***)***

**This pass ran in the `AUTH`-OFF state, which is the landed default.** Measured: a sweep of
`src/bin/gnosis_server.rs` for `Authorization`/`bearer`/`Bearer`/`UNAUTHORIZED` returns **zero** lines, and a
sweep of the whole `src/` tree for `unauthenticated` (the transport code the `AUTH` unit would add,
`gr8-enrich-and-shell-auth-review.md:22`) returns **zero** as well — i.e. the `AUTH` unit's outermost
per-request layer has **not landed**, and the boot default is *"the default is **in-memory, auth-OFF**"*
(`docs/specs/gr8-enrich-and-shell-auth-review.md:24`). Consequences, exactly as §9.2 (vii)'s two-state conditioning
requires: the **token-less** probes are the **only** state that exists today, so `POST /graph/nope` answered
`404` (not `401`) and no probe had to carry a token. **The `AUTH`-ON half of (vii) (an authenticated `404` plus a
token-less `401` *first*) is NOT exercisable in this pass — the layer does not exist**; it is not a failure and it
is not scored (§7.2). The row's criteria were therefore run in the state §9.2 conditions them on.

## 3. Scenario table

`| criterion | the request | observed | verdict |`

| criterion | the request (route, args that matter) | observed (live) | verdict |
| --- | --- | --- | --- |
| setup — the row's precondition | `GET /engine/status` | `200`; `"durability":"in-memory"`, `subsystems.store/graph/lexical` true, `vector/embedding` false | **PASS (setup)** |
| setup — a seeded wiki + document + 3 real nodes | `POST /wikis {caller,name}` → `POST /documents {caller,wikiId,body}` → `POST /documents/doc-1/update {caller,documentId,body:{base_revision,graph}}` | `200`/`200`/`200`; `wiki_id "wiki-0"`, `document_id "doc-1"`, `revision 1` with nodes `n1,n2,n3` and the DocHead/DocEnd edges | **PASS (setup)** |
| **(i)** the parameter crosses the wire and is RECORDED | `POST /graph/communities` — `caller`, `authorship {Human,HumanSenior}`, `nodeIds [["doc-1","n1"],["doc-1","n2"]]`, `summary "community of two"`, `wikiId "wiki-0"` | **`200`**; payload `{method:declareCommunity, resultVersion:2, result:{communityId:"comm-2", members:[["doc-1","n1"],["doc-1","n2"]], summary:"community of two", wikiId:"wiki-0", authorship:{"source":"Human","authority":"HumanSenior"}}, commitToken:"4"}` | **PASS** |
| **(ii)a** the equality guard REFUSES a differing presentation | `POST /graph/communities/comm-2/summary` — `authorship {Agent,Agent}`, `communityId "comm-2"`, `summary "silent overwrite attempt"` | **`400`**; `payload.error {code:"validation_error", message:"presented authorship does not match the record's authorship"}`; **no `commitToken`**, **no `resultVersion`**; the change feed's cursor (the epoch) reads **`4` before and `4` after** the refusal (the declare call's own token was `4`) ⇒ the refusal appended no journal entry | **PASS** |
| **(ii)b** the same-value read-back write shows the record unchanged (the criterion's own instrument, SF-4) | the **same** route — `authorship {Human,HumanSenior}` (**the pre-refusal value**) and the record's **current** `summary "community of two"` | **`200`**; result `{communityId:"comm-2", members:[["doc-1","n1"],["doc-1","n2"]], summary:"community of two", authorship:{Human,HumanSenior}}` — `communityId`/`members`/`summary` **unchanged** from the state (i)/(ii)a left, `authorship` is the **pre-refusal** value; `commitToken:"5"` and the feed cursor `5` (= `4 + 1`) ⇒ **that** write is the only one that landed | **PASS** |
| **(iii)** the guard ACCEPTS the matching presented value | the same route — `authorship` the record's **exact** `{Human,HumanSenior}` | **`200`**; returned `authorship {"source":"Human","authority":"HumanSenior"}` (equals what was presented), `resultVersion:2`, `commitToken:"6"` | **PASS** |
| **(iv)a** the engine-chosen branch (`canonicalId` ABSENT) REFUSES a non-`System` presentation | `POST /graph/entities/resolve` — `canonicalId` **absent**, `entityIds [["doc-1","n1"],["doc-1","n2"]]`, `authorship {Human,HumanSenior}` | **`400`**; `{code:"validation_error", message:"presented authorship does not match the record's authorship"}` (nothing landed) | **PASS** |
| **(iv)b** the engine-chosen branch ACCEPTS exactly `{System, System}` | the same call with `authorship {"source":"System","authority":"System"}` | **`200`**; result `{merged:[{from:["doc-1","n2"],to:["doc-1","n1"]}], aliases:[…], canonicalId:["doc-1","n1"], authorship:{"source":"System","authority":"System"}}`, `resultVersion:2`, `commitToken:"8"` — **never the presented rank, never silently accepted** | **PASS** |
| **(v)** the retry semantics are observable (merge) | `POST /graph/facts/merge` **twice**, identical: `factKeys ["k1","k2"]`, `canonicalKey "k1"`, `wikiId "wiki-0"`, `authorship {Human,HumanSenior}` (**the R-C `max`** of the two seeded facts) | **`200` / `200`**; `value "v1"`, `citations [["doc-1","n1"],["doc-1","n2"]]` and `authorship {Human,HumanSenior}` **equal between the two responses**; the tokens **differ**: `commitToken "3"` then `"4"` (both non-empty decimal strings); `updated_at` **not** asserted (§6.3's clock caveat) — the two observed values (`…21.363396153Z` / `…21.363944962Z`) happen to differ and are quoted as data, not as a criterion | **PASS** (seeding mechanism disclosed in §5.1) |
| **(vi)a** the required-argument refusals | **8 probes**: each of the four routes called twice, once with `authorship` **absent** and once with `caller` **absent**, the rest of `args` untouched and well-formed | all **8**: **`400`** with the transport shape `{"code":"invalid_envelope","message":"missing field \`authorship\`"}` / `"missing field \`caller\`"` — **never `invalid_json`**, never a `§11` StoreError envelope | **PASS** |
| **(vi)b** a non-parseable body | `POST /graph/communities` with the body `{not json at all` | **`400`** `{"code":"invalid_json","message":"key must be a string at line 1 column 2"}` | **PASS** |
| **(vii)** the exemption / negative control | `POST /graph/nope` (with the otherwise well-formed declare payload) | **`404`** — the route surface is closed | **PASS** |
| attached live half — `P-IM-38`'s wrong-verb split | `GET` on each of the four override rows (`/graph/communities`, `/graph/communities/comm-2/summary`, `/graph/entities/resolve`, `/graph/facts/merge`) | **`405`** on **all four**, with `Allow: POST` and an empty body (a supplementary probe with the same spawn method added `DELETE /graph/communities` and `PUT /graph/entities/resolve` ⇒ **`405`** too, while `POST /graph/nope` stayed **`404`**) | **PASS** |
| attached live half — `P-IM-43`'s closed surface / traversal reads ABSENT | **17** read-shaped probes over the seven §7.1-excluded families (`GET /graph/communities`; `GET /graph/communities/{comm-2,whatever}`; `GET …/{comm-2}/context`; `GET …/{comm-2}/state`; `POST /graph/communities/{rederive,list}`; `GET /communities`; `GET /graph/entities`; `GET /graph/entities/{doc-1}`; `GET /graph/entities/alias/doc-1/n1`; `GET /graph/entities/doc-1/n1/authorship`; `GET /graph/entities/canonical/doc-1/n1`; `POST /graph/entities/resolve/x`; `POST /graph/facts`; `GET /graph/facts/merge`; `GET /graph/facts`) | **not one `200`**: `404` for the unpinned shapes, `405` for the two where the method alone is wrong (`GET /graph/communities`, `GET /graph/facts/merge` — the POST-only rows). **No read route exists for `get_community`/`list_communities`/`community_state`/`get_community_context`/`re_derive_community`/`entity_alias_canonical`/`entity_canonical_authorship`** | **PASS** |
| route-4 mounting evidence (the boundary criterion (v) needs) | `POST /graph/facts/merge` on a fresh in-memory store whose wiki holds no facts | **`400`** `{code:"validation_error", message:"no facts exist in this wiki"}` — the route is mounted, reached the engine and produced the **pinned** `§3.7` refusal (§5.1) | **PASS** |
| bonus — `§2.2` note 4 (route 2's identity) | `POST /graph/communities/comm-DOES-NOT-EXIST/summary` with `args.communityId = "comm-2"` | **`200`**, `communityId "comm-2"` — the `:id` segment is **never read**; the args are authoritative and a disagreement is **not** a fail-state | **PASS** |
| bonus — route 3's `Some(c)` branch is a compare-and-set on the key's current entry | `POST /graph/entities/resolve` — `canonicalId ["doc-1","n1"]` (entry `{System,System}`), `authorship {Human,HumanSenior}` | **`400`** `validation_error` | **PASS** |
| bonus — route 3's fresh-key branch (`None => presented`) | `canonicalId ["doc-1","n3"]` (no entry yet), `authorship {Human,HumanSenior}` | **`200`**, recorded `authorship {Human,HumanSenior}` | **PASS** |
| bonus — `§5.3` item 6: the **`source`** dimension is compared too | same key, `authorship {"source":"Agent","authority":"HumanSenior"}` (equal authority, different source) | **`400`** `validation_error` | **PASS** |
| bonus — `§5.3` item 5 / `§5.4`: equality, **not** rank (the lock stays unbuilt) | same key, `authorship {System,System}` (a **higher** authority than the record's `{Human,HumanSenior}`) | **`400`** `validation_error` — a higher-authority **differing** write is refused, and no rank ordering is consulted | **PASS** |
| bonus — route 4's guard | `POST /graph/facts/merge` with `authorship {Agent,Agent}` (≠ the R-C `max` `{Human,HumanSenior}`) on the seeded store | **`400`** `{code:"validation_error", message:"presented authorship does not match the record's authorship"}` | **PASS** |

## 4. Raw evidence

Token values observed (all non-empty decimal strings, the `ENGINE-COMMIT-TOKEN` rendering of the `seq` the
operation's own commit published): the in-memory boot's commit sequence ran `1` (createWiki), `2` (createDocument),
`3` (updateDocument — the node seeding), `4` (declareCommunity, criterion (i)), `5` (the read-back write, (ii)b),
`6` (the accepted same-value write, (iii)), `7` (the bonus `:id`-segment write), `8` (resolveEntities accepted,
(iv)b), `9` (the bonus fresh-key accept) — **contiguous and strictly increasing, one token per successful call,
with the five guard refusals consuming none** (no `commitToken` key at all in their payloads, and no cursor
movement).
The seeded durable boot for criterion (v) ran `1`/`2` for its CRUD seeding and then `3`, `4` for the two merges.
**Every refusal in the run carried no token and moved no cursor.**

The load-bearing bodies, verbatim from `/tmp/a2live/run-final.log`:

```
STEP i-declare POST /graph/communities  -> 200 {"schemaVersion":1,"idFormat":"opaque-string-v1",
  "payload":{"method":"declareCommunity","resultVersion":2,
  "result":{"communityId":"comm-2","members":[["doc-1","n1"],["doc-1","n2"]],"summary":"community of two",
  "wikiId":"wiki-0","authorship":{"source":"Human","authority":"HumanSenior"}},"commitToken":"4"}}

STEP ii-refuse POST /graph/communities/comm-2/summary  -> 400 {"schemaVersion":1,"idFormat":"opaque-string-v1",
  "payload":{"method":"updateCommunitySummary","error":{"code":"validation_error",
  "message":"presented authorship does not match the record's authorship"}}}

STEP ii-readback POST /graph/communities/comm-2/summary  -> 200 {…"result":{"communityId":"comm-2",
  "members":[["doc-1","n1"],["doc-1","n2"]],"summary":"community of two","wikiId":"wiki-0",
  "authorship":{"source":"Human","authority":"HumanSenior"}},"commitToken":"5"}

STEP iv-refuse POST /graph/entities/resolve  -> 400 {…"error":{"code":"validation_error",
  "message":"presented authorship does not match the record's authorship"}}

STEP iv-accept POST /graph/entities/resolve  -> 200 {…"result":{"merged":[{"from":["doc-1","n2"],
  "to":["doc-1","n1"]}],"aliases":[{"alias":["doc-1","n2"],"canonical":["doc-1","n1"]}],
  "canonicalId":["doc-1","n1"],"authorship":{"source":"System","authority":"System"}},"commitToken":"8"}

STEP vi-nocaller-declareCommunity POST /graph/communities  -> 400 {"code":"invalid_envelope",
  "message":"missing field `caller`"}
STEP vi-noauth-mergeFacts POST /graph/facts/merge  -> 400 {"code":"invalid_envelope",
  "message":"missing field `authorship`"}
STEP vi-nonjson POST /graph/communities (non-parseable body) -> 400 {"code":"invalid_json",
  "message":"key must be a string at line 1 column 2"}

STEP vii-nope POST /graph/nope  -> 404
STEP wv-/graph/communities GET /graph/communities  -> 405
STEP wv-/graph/communities/comm-2/summary GET /graph/communities/comm-2/summary  -> 405
STEP wv-/graph/entities/resolve GET /graph/entities/resolve  -> 405
STEP wv-/graph/facts/merge GET /graph/facts/merge  -> 405

STEP v-merge-1 POST /graph/facts/merge  -> 200 {…"method":"mergeFacts","resultVersion":2,
  "result":{"factKey":"k1","value":"v1","documentId":"doc-1","nodeId":"n1",
  "updatedAt":"2026-09-27T04:16:21.363396153Z","citations":[["doc-1","n1"],["doc-1","n2"]],
  "authorship":{"source":"Human","authority":"HumanSenior"}},"commitToken":"3"}
STEP v-merge-2 POST /graph/facts/merge  -> 200 {… same result, "updatedAt":"…21.363944962Z",
  "commitToken":"4"}
STEP v-merge-bad POST /graph/facts/merge  -> 400 {…"error":{"code":"validation_error",
  "message":"presented authorship does not match the record's authorship"}}

STEP v-gap-merge POST /graph/facts/merge (fresh store, no facts)  -> 400 {…"error":
  {"code":"validation_error","message":"no facts exist in this wiki"}}

SUPPLEMENTARY (a second spawn with the same method, killed by its own pid):
  GET  /graph/communities        -> 405  headers {'allow':'POST', 'content-length':'0'}
  GET  /graph/facts/merge        -> 405  headers {'allow':'POST', 'content-length':'0'}
  DELETE /graph/communities      -> 405  headers {'allow':'POST'}
  PUT  /graph/entities/resolve   -> 405  headers {'allow':'POST'}
  POST /graph/nope               -> 404
```

**The "nothing landed" observables, in the report's own terms** (criterion (ii)'s second half and §5.3 item 2):
the refusal's payload has **no `commitToken`** and **no `resultVersion`**; the change feed's cursor — the live
rendering of the committed `seq` (`GET /changes`'s **first, cursor** frame) — **stood at `4` when the refusal
arrived** (that `4` is the declare call's own token, and the cursor read `3` before the declare) and **still read
`4` after the refusal**, so the refusal appended **no** journal entry and moved **no** epoch; the following
accepted write's token was **`5`** with the cursor then reading **`5`**. The refused call therefore left
`community_id`, `members`, `summary` and `authorship` exactly as the accepted declaration left them.

## 5. Findings (documentation drift — no live contradiction)

### 5.1 FINDING (drift, needs a same-unit doc edit): `R-L9`'s precondition names a fact-seeding mechanism that does not exist ***(DISCHARGED AS A DOC EDIT, PROOFREADER gate (`A2`), gate 7, 2026-09-27: the re-wording this finding recommends is landed — the battery's PROOFREADER block (§3.6, immediately below the main table, clause (b)) states the in-force precondition (*"a store whose `fact_store` already carries two facts — no routed surface mints a `Fact` (§7.3), so this half is seeded **out of band, in the durable store artifact's own persisted shape**"*) and keeps *"through the bin's own CRUD routes"* as the dated record; `a2-override-routes-spec.md` §9.2 (v)'s own parenthetical carries the same disclosure. The role that owns the battery's long rows still owes the same re-wording **inside the row's own `Precondition` cell**, which this pass could not reach (its ~2000-character read cap — the battery block's clause (e) discloses this). The three measured terms below are unmoved and are retained.)***

**Where:** `docs/specs/p2-gnosis-server-live-pending-battery.md` §3.6's `R-L9` row, **precondition cell**: *"for
(i)/(v) a **seeded** wiki + two seeded facts **through the bin's own CRUD routes**"*; and §9.2 (v)'s action cell's
*"after seeding two facts"*.

**Measured, three independent ways, all in the landed tree:**

1. **No CRUD method mints a `Fact`.** `CrudMethod` (`src/wire/crud.rs:36-48`) is exactly
   `CreateDocument · GetDocument · UpdateDocument · DeleteDocument · PublishDocument · UnpublishDocument ·
   ArchiveDocument · ListDocuments · CreateWiki · GetWiki · ListWikis` — **no fact-writing variant**, and
   `ENGINE_ENDPOINTS` stays `11`.
2. **No routed surface creates one.** `create_fact` is *declared* at `src/store/mod.rs:1694` and *implemented* at
   `:5273` with **no call site anywhere in `src/`** (a sweep for `create_fact(` returns those two definitions
   only); the bin (`src/bin/gnosis_server.rs`) mentions `fact` **only** in the merge route, its args and its
   `FactWireBody`.
3. **The contract says so itself.** `a2-override-routes-spec.md` **§7.3**: *"The fact-writing surfaces are NOT
   routed … `create_fact`/`update_fact`/`propose_candidate_fact` stay lib-only … **A shell therefore cannot author
   a `Fact` over the wire today at all, which is a scope statement and not a defect**"*.

**Live confirmation of the gap:** on the row's own precondition (a fresh in-memory boot), `POST /graph/facts/merge`
for a seeded wiki answered the **pinned** `400 validation_error "no facts exist in this wiki"` — i.e. the *only*
route that touches `fact_store` cannot create the entry it needs.

**What this pass did instead (disclosed, not hidden), and why criterion (v) is nevertheless reported PASS:**
criterion (v)'s **subject** is *"the retry semantics are observable"* — two identical merges both `200`,
`value`/`citations`/`authorship` equal, the two **commit tokens differing**. That subject was executed on a live
bin: pass 1 booted `gnosis-server` with `GNOSIS_SERVER_STORE_PATH=/tmp/a2live/durable-store` and seeded a wiki and
a document through the bin's own CRUD routes; the runner then added the **two facts in the store artifact's own
persisted shape** (`corpus.facts = [[wiki, [k1 {Human,HumanSenior}, k2 {Agent,Agent}]]]` — the authoritative
artifact of `src/store/durable.rs:439`, which the bin loads at boot; the load path validates identifier/version/
journal contiguity and accepts it); pass 2 booted the same path and the **live HTTP** merges were driven. **The
seeding is out-of-band, the assertion is live.** A reader must not read this as "the CRUD routes can seed facts":
they cannot. **Recommended same-unit edit:** re-word the row's precondition cell to *"a store whose `fact_store`
already carries two facts — no routed surface mints a `Fact` (§7.3), so this half is seeded through the store's own
artifact"*, keeping the `"through the bin's own CRUD routes"` phrase as the dated record.

### 5.2 FINDING (drift, needs a same-unit doc edit): the wrong-verb live probe is assigned to `R-L9` by name but has no cell in §9.2 ***(DISCHARGED, PROOFREADER gate (`A2`), gate 7, 2026-09-27, BY THE FIRST OF THE TWO REMEDIES THIS FINDING OFFERS: `a2-override-routes-spec.md` §9.2 gains criterion **(viii)** — *"a wrong-verb probe on each of the four override rows is a `405`"*, with `Allow: POST` — stated as a paragraph beside the row's criterion list (the row's own last table line exceeds this role's ~2000-character read cap, so the cell is stated by clause name and the in-place merge is owed by the role that owns that row; the battery's PROOFREADER block clause (c) records the same). **The remedy the finding's second option named — re-pointing the conformance target's ownership sentence to `P-IM-38`'s live half — was REJECTED**, and the reason is stated in the added criterion: this battery's convention is that a criterion named as a row's obligation is enumerated in that row's criterion list, and `P-IM-38`'s live half is named there, not enumerated. **The probe was already executed in fact (four `405`s, §3) and remains so; no live behaviour is in question.** The paragraph below is kept verbatim as the finding's own dated record.)***

`tests/a2_override_routes_conformance.rs`'s header parks it explicitly — *"`A2_SKIPPED_LIVE_HTTP` — the
wrong-verb/404 probes over a spawned bin are `R-L9` (vii)'s live criteria … so no integration target can execute
them"* — and `§13.1 P-IM-38`'s three-way split (405 on the four new POST-only rows) is a lib-level assertion
there. **But §9.2's table has no wrong-verb criterion cell**, and the row's `PASS` cell does not mention `405`
either. **This pass executed the live half anyway** (four probes, four `405`s — §3) so the obligation is
discharged in fact; what remains is the documentation: either §9.2 gains a (viii) cell ("a wrong-verb probe on each
of the four rows answers `405`") or the conformance target's ownership sentence is re-pointed to `P-IM-38`'s own
live half. **No live behaviour is in question.**

### 5.3 OBSERVATION (lib-layer staleness, not this gate's to fix): the conformance target's own header claims three red cells that are green

`tests/a2_override_routes_conformance.rs`'s header still says *"What runs RED in this target today, deliberately —
the §1 regressions (gate-4 F-1 and F-2) … **Three cells red** is therefore this target's honest state"*. Measured
this pass: `cargo test --test a2_override_routes_conformance -- --test-threads=1` ⇒ **`28 passed; 0 failed; 0
ignored`**, and the two named cells — `refused_resolve_leaves_every_alias_mapping_unmoved` and
`concurrent_checked_calls_return_the_seq_their_own_commit_published` — are **`ok`** (the fix pass landed; the F-1
rollback is visible at `src/store/mod.rs:6547-6569`, and the checked bodies now return their own published `seq`).
The live observables agree (`commitToken` values were strictly increasing and refusal-free of tokens). **The
header is a stale dated record; the live layer contradicts nothing.**

## 6. Layer statement (RCA-12) — what this report is, and what it is not

- **This report is the live/assembled evidence.** Everything above was observed over HTTP against a **spawned
  `gnosis-server`** process: status codes, response bodies, `resultVersion`, `commitToken` values, the change
  feed's cursor frames, and the mount/absence of routes.
- **It is APP-green for `A2`'s wire half, not ENVELOPE-green.** The four routes exist on the **assembled router**
  (not merely in the lib table), the required `authorship` crosses the wire, the guard's refusal is rendered by the
  **assembled** error path, and the merge retry's token behaviour is observed end-to-end.
- **The lib layer is the node suite, and this report claims none of it.** The counts read (not re-derived) this
  pass: `A2`'s trio `1060 passed / 0 failed / 1 ignored` on `53` targets — **conformance 28/28 (re-run by this
  role: `28 passed; 0 failed; 0 ignored` §5.3), `props_a2` 9/9, blind set 23/23**. The **table-level** facts
  (`route_bijection()` = `21` rows *(→ **`22`** in force; **`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27**)**, `ENGINE_ENDPOINTS` = `11`, the handler bijection, the append-not-interleave
  rule) are **not HTTP-observable** and are **not claimed here**; their homes are `P-IM-38`/`P-IM-43` and the
  conformance target. What the live layer adds is that the four rows are **mounted and answering** — which no
  in-process target can show (`router()` is private to the bin).
- **`A1` owns no live row and none was invented here** (`authorship-provenance-spec.md` §9); `R-L9` is `A2`'s.
- **No UI clause applies.** Gnosis is a **headless HTTP backend** with no MCP and no GUI surface
  (`AGENTS.md`); the "MCP/UI tools" this gate would drive at the shell layer are, for this repo, the HTTP routes
  above, and the MANDATORY-FOR-UI clause (RCA-11) has no subject here: there is no assembled rendered app, no
  stage↔app-graph assembly and no DOM driver in this repo. No park of that class is claimed and none was made. ***(DOC REVIEW gate (`A2`), gate 8 — THIS REPORT'S CLAIMS, VERDICTS AND LAYER STATEMENT ARE RECONCILED AGAINST THE LANDED TREE BY THIS PASS, AND THE LAYER STATEMENT IS THE ONE TO CITE.*** **Verified against the build, item by item:** the four `POST /graph/…` routes ARE on the assembled router (`src/bin/gnosis_server.rs:973-979`, appended after the 17 landed rows, `router()` spanning `:950-981`) and in the lib table (`src/server.rs:111-117`, `route_bijection()` at `:86-119` carrying **21** rows); the four handlers are `:256`/`:294`/`:332`/`:375`; the wire module is `src/wire/graph.rs` (`OverrideMethod` 4 variants at `:59-68`, `OVERRIDE_ENDPOINTS` 4 rows at `:102-113`, the four `ENDPOINT_*` constants at `:117-120`); the four `*_checked` operations are `src/store/mod.rs:6244`/`:6353`/`:6440`/`:6656`; and the red-stage feature gate is gone (`Cargo.toml:167` carries `a2-pending-impl` only inside a comment). **The layer statement in force:** `A2`'s verification is **lib + live HTTP** — the node suite (conformance **28/28**, `props_a2` **9/9** with the 8 register rows HELD + the 8th budget witness, blind **23/23`) and this report's live `R-L9` run (**22 PASS / 0 FAIL / 0 PARKED**) — and **no cell here is app-level evidence**: this repo is a **headless backend** with **no MCP and no GUI surface**, so D4 parity lives at the Astrographer shell. **The durable-path statement, in one sentence:** the carrier-guard hazard (a guard held across a commit) is covered by a **source-text** assertion (§5.2 note 2b's probe, `P-IM-41`'s named instrument) **plus** this live run's criterion (v) — which booted the bin on a durable store path and drove live merges — and **never** by a durable-store instance any `A2` target owns. **Reported, not fixed here (the TestWriter's, routed by the supervisor):** the two stale test-side claims — `tests/a2_override_routes_conformance.rs:29` (*"Three cells red is therefore this target's honest state"*; in force **28 passed / 0 failed**) and `tests/props_a2.rs:46-51` (*"Two of the eight rows are RED against today's `src/`, by design"* / *"its verdict line reads `BROKEN` until the Implementer lands the fix. The row's other 29 cases hold"*; in force all **9/9** green, so the row does not read `BROKEN`), plus a third this pass adds: `tests/props_a2.rs:15-18` (*"they call the four `*_checked` operations … which do not exist yet, so the target is **compile-red**"*; the four operations exist and the target compiles and runs).***)***

## 7. What could NOT be run, and why (nothing is silently dropped)

1. **Criterion (v)'s seeding *mechanism* as the row spells it** — see §5.1: structurally impossible (no route mints
   a `Fact`). **The criterion's assertion content WAS run** (live merges, both `200`, converged, distinct tokens),
   so (v) is scored PASS with the mechanism disclosed; the doc cell is the finding, not the criterion.
2. **`R-L9` (vii)'s `AUTH`-ON half** — an authenticated `404` plus a token-less `401` **first**. **Not exercisable:
   the `AUTH` unit's layer does not exist in the tree** (a sweep of `src/bin/gnosis_server.rs` for
   `Authorization`/`Bearer`/`UNAUTHORIZED` ⇒ **0 lines**, and a sweep of all of `src/` for `unauthenticated` ⇒
   **0 lines**; the landed boot is auth-OFF, `gr8-enrich-and-shell-auth-review.md:24`). This
   is not scored as PASS or FAIL: the criterion is **conditioned on the auth state**, and the auth-OFF state — the
   only one that exists — was run. **Un-park trigger:** when `AUTH` lands, re-run (vii) **with** the token and
   assert the `401`-then-`404` pair; no other criterion of `R-L9` changes.
   ***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — **THE UN-PARK TRIGGER HAS FIRED AND THIS OBSERVATION IS DISCHARGED IN FACT; the paragraph above is kept verbatim as this report's dated record.** `AUTH` has landed (its layer wraps the whole router at the bin's step 14b, with only `GET /engine/status` exempt), so the conditioning this item discloses is measured **false** of the tree: `src/auth.rs` exists (276 lines, the six-item seam), `src/bin/gnosis_server.rs` carries the step-14b block and the token-bearing request path, and the source sweeps this item cites now find the spellings it reported absent. **The re-run was executed** against the auth-aware bin: `docs/specs/engine-transport-auth-live-report.md` §8.2 (a scratch AUTH-aware copy of `A2`'s own driver, both pipes owned, the hand-over line read before the readiness poll, every non-exempt request carrying `Authorization: Bearer <token>`) reports **`R-L9` re-run: 22 PASS / 0 FAIL / 0 PARKED — identical to its pre-`AUTH` execution**, including the traversal-read control's clean `404`/`405` answers (which a token-less probe would have answered `401`). **The battery carrier edit §9.3 note 2 asks for has landed**: `docs/specs/p2-gnosis-server-live-pending-battery.md`'s `R-L9` row carries its dated re-run marker naming that carrier (§3.6, `:222`). **The other half of this item's own disclosure — §2.4's paragraph above (`:105-116`), which states the layer "has not landed" — is superseded in fact by the same measurement**, and both halves are recorded here rather than rewritten. **Layer statement:** this discharge is a **live/spawn** observation over the assembled binary; it says nothing about any durable-store-mode behaviour beyond the durable boot the carrier's §9.2-note-6 leg names.***)***
3. **The table-level counts** (`21` / `11`) — **not reachable over HTTP**; lib-level homes named in §6.
4. **The commit token's monotonicity across processes** (the `ENGINE-COMMIT-TOKEN` decision's `seq` rendering) — not a criterion of this row; the tokens observed
   were strictly increasing within each boot and every refusal carried none. `updated_at` was **not** used as a
   discriminator (`§6.3`'s clock caveat), as the criterion pins.
5. **No MCP/UI surface exists to drive** — recorded in §6; Gnosis is HTTP-only, so nothing of the gate's UI-driver
   class is parked, missing or refused.

## 8. `R-L9`'s status as it now stands, and what §3.6 must be updated to say

| item | observed state | needs an edit? |
| --- | --- | --- |
| **`R-L9` execution** | **EXECUTED** — four whole-set live runs, `22 PASS / 0 FAIL / 0 PARKED`, every §9.2 criterion (i)–(vii) exercised plus the two attached live halves | **YES — the row's status words** |
| `R-L9`'s status cell **now reads** | *"**CONTRACT-ONLY / PARKED — NOT EXECUTED (executed ZERO times; no criterion of this row is reported as passing)** — its park reason is **NONE** in kind … so what holds it today is `A2`'s own **code** (`A2`'s red-stage feature gate `a2-pending-impl` is in place: the four `*_checked` store operations, the four handlers and the override wire module do not exist yet)"* — **every clause of this is now false** | **YES** |
| `R-L9`'s park reason `A2`'s code is not written | **MEASURED, all four exist**: `src/wire/graph.rs` (`OverrideMethod` 4 variants, `OVERRIDE_ENDPOINTS` 4 rows), the four handlers (`src/bin/gnosis_server.rs:256/294/332/375`), the four `*_checked` operations (`src/store/mod.rs:6244/6353/6440/6656`), the four `.route()` calls (`src/bin/gnosis_server.rs:973-979`), the table's 21 rows (`src/server.rs:79-117`); and the red-stage gate is **removed** (`Cargo.toml:167` carries the feature only as a comment; both A2 targets have `0` `cfg(feature …)` heads) | **YES — replace with "executed; all criteria PASS live"** |
| `R-L9`'s precondition cell *"a running `gnosis-server` bin serving `A2`'s four routes — i.e. `A2`'s code, **which is not written yet**"* | false; the bin serves all four (measured live) | **YES** |
| `R-L9`'s precondition cell *"two seeded facts **through the bin's own CRUD routes**"* | **structurally impossible** (§5.1) — the live half had to be seeded through the store artifact | **YES** (§5.1's re-wording) |
| §3.6's **row count** | **already correct: `SIX`** (main table `R-L5`/`R-L6`/`R-L7`/`R-L8`/`R-L9` = 5 + `R-L4`'s one-row table = 6; `:198`, `:202`) | **NO** |
| §9.2's criterion table | no cell for the wrong-verb probe the conformance target parks to `R-L9` (§5.2) | **YES (optional, doc-only)** |

**Net for the supervisor: `R-L9` is a live-gate PASS that has been EXECUTED (not parked), and `§3.6`'s park reason
for it must be updated — the "`A2`'s code is not written" clause is measurably false, and the row's status words
`CONTRACT-ONLY / PARKED — NOT EXECUTED` are superseded by this pass. Two documentation drifts (§5.1, §5.2) are
attached to the same row and are the only edits this report asks for; neither is a live contradiction of the
blind-greens or the lib-level greens.**
