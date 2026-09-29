# §7.2 **U4** — the change cursor, the `GET /changes` feed and the paged wiki-scoped reads — **BLIND-GREENS SET (gate 5)**

- **Artifact:** `docs/specs/u4-cursor-paged-reads-greens.md` (this report) + the blind set it
  records: `tests/blind_u4_cursor_paged_reads_greens.rs` (40 scenarios, 40 `#[test]`/
  `#[tokio::test]` functions, one scenario per function).
- **Author-role:** blind_test_writer. **Docs-only derivation. No implementation file was read.**
  Stated explicitly, because the gate turns on it:
  - **No `src/` file was read** for any expectation, for any symbol's *semantics*, or for any
    observable. The symbol names/arity used for compilation (`Store::change_cursor`,
    `Store::retention_floor`, `Store::journal_entries_after`, `Store::retention_floor_advance`,
    `Store::cursor_retention`, `CursorRetention`, `classify_cursor`, `gnosis::wire::sse::{decode_change_event,
    encode_event, decode_event}`, `gnosis::wire::crud::ENGINE_ENDPOINTS`, `gnosis::server::route_bijection`,
    `gnosis::wire::error::from_wire`) are the ones **the contract pins** (§2.1, §2.3, §4.1 S4, §7) plus
    the doc-pinned module paths of `engine-wire-contract.md` §2's module table and `p1a-document-crud-wire.md`
    §7 — a `src/` file was never opened to discover them. Where a documented path did **not** resolve
    (`gnosis::server::ENGINE_ENDPOINTS` → `gnosis::wire::crud::ENGINE_ENDPOINTS`), the resolution was
    made by **compilation and the generated-rustdoc item list**, never by reading a source file.
  - **No existing `tests/` file was read.** In particular `tests/u4_cursor_paged_reads_conformance.rs`
    and `tests/props_u4.rs` (the unit's own TestWriter red set) were **not** opened, so this set is
    not a self-verification of them.
  - **No implementation behaviour was consulted before writing an expectation.** Every expectation
    below quotes its doc cell first; the *observed* column was filled in by running the set.
    Two expectations were **corrected** after a first run (recorded in §"Corrections made during the
    run"): `u4g20`'s family-refusal instances used a *label/type-mismatched* frame rather than a
    *family* frame, and `u4r08`'s no-duplicate probe keyed on `node_id` instead of the documented
    entity key `(document_id, node_id)`. Both were **my** scenario bugs against the docs, fixed by
    re-reading the doc cells (§2.3/§3.6, §3.3 item 5) — not by weakening an expectation to match the
    engine. No observation was re-labelled to turn a failure into a pass.
- **Sources (docs ONLY):** `docs/specs/u4-cursor-paged-reads.md` — **§2.1** (the cursor accessor, the
  floor seam, `CursorRetention`, `classify_cursor`, the `JournalEntry` extension), **§2.2** (the two
  paged route rows, the page shape, the resume-token encoding), **§2.3** (`GET /changes`, the event
  family, `decode_change_event`), **§3.1–§3.11** (the semantics), **§4.1/§4.3/§4.4** (the same-unit
  obligations, the NINE count sites, the negative list), **§5.2/§5.4** (`P-IM-26`…`P-IM-32`, the
  corpora), **§6.1–§6.4** (the states), **§7** (the count paragraph), **§8C** (the red-stage
  amendment, G1–G4); `docs/specs/engine-wire-contract.md` **§4.6** (the cursor, the three cases) and
  **§4.7** (the frames, the field table, the `kind` closed set, the ordering/staleness contract);
  `docs/specs/p2-gnosis-server.md` **§5.2** (the amendment rule), **§5.6** (the route + staleness
  contract), **§5.7** (the bounds discipline + the discriminator), **§10** (the per-endpoint
  valid/fail table, incl. the `GET /changes` row); `docs/specs/p2-gnosis-server-live-pending-battery.md`
  **§3.6's `R-L8`** (the live row's criteria, FAIL set and park reason); `docs/specs/p1a-document-crud-wire.md`
  **§4.1/§4.2/§7** (the envelope + the CRUD paths, used only to seed a corpus and to read
  `ENGINE_ENDPOINTS`); `docs/specs/durable-store-spec.md` **§2.15 clause 3** (the outcome the refusal
  encodes, cited clause-name-first through `p2` §5.7).
- **Run (this record, after the re-score):**
  `CARGO_HOME="$PWD/.cargo-home" cargo test --test blind_u4_cursor_paged_reads_greens -- --test-threads=1`
  — **40 scenarios: 40 GREEN / 0 RED / 0 NOT-VERIFIED-as-scored** (3 further doc cells are
  **NOT-VERIFIED** and are *not* scored as scenarios: §"Not verified — with the reason"). The suite's
  own tail: `test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in
  7.72s` (run 1), `… 7.72s` (run 2) and `… 7.69s` (run 3) — **identical in all three runs**, on a
  binary rebuilt from this file (source mtime `17:36:44`, test binary mtime `17:36:46`; the run that
  follows a `BLIND RE-SCORE` edit is never a cached-binary run). Two further runs after the final
  (comment-only) edit — source mtime `17:38:52`, binary mtime `17:38:59`, md5
  `84492154692d4f541fc7bcf00c2be7e1` — printed `… 7.67s` / `… 7.69s`, both `0 failed`.
  The lib-level scenarios are 18 (`u4g01`–`u4g13` plus `u4g19`–`u4g24`); the live scenarios (22) spawn the
  **real bin** (`CARGO_BIN_EXE_gnosis-server`) with `--port <ephemeral loopback>` and
  `.env_remove` on the three provider env vars (hermeticity), and drive it over plain HTTP/1.1
  (no new dev-dependency).
- **Superseded run (kept as the dated record — never deleted):** before the re-score below, this set
  read **40 scenarios: 39 GREEN / 1 RED**, with the suite's own tail `test result: FAILED. 39 passed; 1
  failed` (three runs, identical, `… 7.68s` / `… 7.70s` / `… 7.69s`). The RED was `u4r11b`, and it was
  **a doc-lag against a clause the contract itself has since superseded** (see §"BLIND RE-SCORE") — not
  an engine falsification and not a weakened expectation.
- **Live-vs-lib statement.** Wire-level criteria (page JSON, headers, statuses, SSE framing, route
  reachability) are asserted **only** against the spawned bin; lib-level criteria (the accessor, the
  tail read, the seam, the classifier, the codec, the two constants) are asserted **only** through
  the public surface the contract names. Nothing is credited twice.
- **Date:** 2026-09-25.
- **Gate result for the supervisor:** **the unit is GREEN under this blind set — 40/40 scenarios**, plus
  the 3 park-bound NOT-VERIFIED cells (N1 restart stability, N2 the refused cursor's HTTP bytes, N3
  `wikiId: null` as a live state) which are **not** scored as scenarios and are **not** claimed lifted.
  The one previous falsification (`u4r11b`) was **re-scored against the clarified contract cell** after
  the supervisor's adjudication (`U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22`): the RED was **doc-lag
  against a superseded clause**, and the derivation of the new expectation — not an observation
  re-labelled to fit the engine — is shown in §"BLIND RE-SCORE". **Both arms of the clarified rule now
  carry at least one scenario each** (`u4r11b` the continuation arm, `u4r11`/`u4r09` the first-page arm),
  so neither reading is hidden by a PASS. No expectation was weakened and no scenario was deleted.

---

## Scenario table

Every row: **id** — the **doc cell** it derives from — the **expected outcome** — the **observed
evidence** — **result**.

### The cursor accessor, the `+1` step, and the tail read (§2.1, §3.1, §6.3)

| # | id | doc cell | expected | observed evidence | result |
| --- | --- | --- | --- | --- | --- |
| 1 | `u4g01` | §2.1 `change_cursor` row; §3.1 item 1; §6.3 "valid — accessor" | fresh store ⇒ `"0"`; repeated reads equal; after the *k*-th commit ⇒ `"k"` | lib: `"0"`, `"0"=="0"`, then `"1"`,`"2"`,`"3"`,`"4"` over four `create_wiki` commits | **PASS** |
| 2 | `u4g02` | §2.1 value-equality caveat; §5.2 `P-IM-26`; §6.3 | `+1` per committed entry, never decreasing, and `change_cursor() == epoch().to_string() == journal_len().to_string()` on a floor-0 store | lib: `0→1→2→3`, equality held at every step; `retention_floor() == 0` | **PASS** |
| 3 | `u4g04` | §2.1 `journal_entries_after` row; §6.3 | fresh ⇒ empty; after 3 commits ⇒ exactly the entries with `seq > seq`, ascending; `seq >= head` ⇒ empty | lib: `[]`; then `[1,2,3]`; `after(2) == [3]`; `after(3) == []`; `after(103) == []` | **PASS** |
| 4 | `u4g05` | §2.1 `JournalEntry` extension (E2); §3.6; §3.8 | `kind` is the append site's own `op` literal (closed 20-token set), the entry is wiki-scoped (`wiki_id.is_some()`), and no entry is removed by a tail read | lib: `op == "create_wiki"` ∈ the 20-token set; `seq == 1`; `wiki_id.is_some()`; `journal_entries_after(0).len() == journal_len()` | **PASS** |
| — | (3) | §3.1 item 3 (restart stability) | "re-opening the same store path yields the same cursor value" | **unobservable in-repo**: the bin's store is in-memory (`Store::new()`), `GNOSIS_SERVER_STORE_PATH` appears nowhere in `src/`, and §6.3 marks the case *documented-but-unreachable* | **NOT-VERIFIED** (not scored; see §"Not verified") |

### The floor seam and the three cursor cases (§2.1 G1, §3.2, §6.3, §5.4)

| # | id | doc cell | expected | observed evidence | result |
| --- | --- | --- | --- | --- | --- |
| 5 | `u4g06` | §2.1 `retention_floor_advance` row; §6.3 | effective floor `max(current, min(input, head))`, returned to the caller; monotonic; never above the head; a raise at/below the current floor is a no-op | lib (head 3): `advance(1) == 1`; `advance(100) == 3 == head`; `advance(0) == 3`; `advance(1) == 3`; `floor <= epoch()` | **PASS** |
| 6 | `u4g07` | §2.1 seam block; §5.4 `P-IM-26` note | the seam moves no journal entry: `epoch()`, `journal_len()`, the cursor value are unchanged and no entry disappears | lib: all three unchanged across `advance(2)`; `journal_entries_after(0).len() == 2` still | **PASS** |
| 7 | `u4g08` | §2.1 consequences 1–2; §3.2 case (ii); §3.9 | at `floor == head == 2`: `cursor == floor` ⇒ `Refused`, `cursor < floor` ⇒ `Refused`, and `"0"` ⇒ `Refused{0, 2}` | lib: `Refused{cursor:2,floor:2}`, `Refused{cursor:1,floor:2}`, `Refused{cursor:0,floor:2}` | **PASS** |
| 8 | `u4g09` | §2.1 consequence 3; §3.2 carve-out | `Store::new().cursor_retention("0") == Ahead{cursor:0}` and `classify_cursor("0",0)` agrees | lib: both `Ahead { cursor: 0 }` | **PASS** |
| 9 | `u4g10` | §2.1 consequence 4 + negative control; §5.4 `P-IM-29` | at `floor == head == 3`: `head+1` ⇒ `Ahead` (never a refusal), and the seam observable equals `classify_cursor(token, floor)` | lib: `Ahead{cursor:4}`; equality with the pure function held; `"3"` still `Refused` | **PASS** |
| 10 | `u4g11` | §3.2's pinned parse rule + its per-token consequences; §5.4 | `"007"`,`"00"`,`"01"`,`"-1"`,`"+1"`,`" 1"`,`"1 "`,`"1.5"`,`""`,`"abc"`,`"1:2"`,`"0x1"`, a 30-digit value, `>u64::MAX`, `"1_000"`, a non-ASCII digit ⇒ **case (iii) first page on any floor**; `"0"`,`"1"`,`"7"`,`u64::MAX` are canonical; `"7"` at floor 3 ⇒ `Ahead`, at floor 7 ⇒ `Refused` | lib: every listed token `== FirstPage` at floors 0 and 5; `"7"@3 == Ahead{7}`, `"7"@7 == Refused{7,7}` | **PASS** |
| 11 | `u4g12` | §3.2 third discriminator clause; §5.2 `P-IM-29` ("no token is undecidable") | for 16 tokens × 5 floors, the classification equals the pinned grammar's outcome, exactly one of the three closed variants; `"007"` never collides with `"7"` | lib: 80/80 outcomes matched the independently-coded grammar; the negative probe held | **PASS** |
| 12 | `u4g13` | §3.2 carve-out; §5.2's two mandatory boundary instances | `"0"` at floor 0 ⇒ `Ahead`; `"0"` at every floor 1..4 ⇒ `Refused` | lib: `Ahead{0}`; four `Refused{0, f}` | **PASS** |
| — | (3) | §2.1 residual; §3.9; battery `R-L8` (ii) | the refused cursor's **HTTP bytes** through the bin: `400` + `application/json` + `{"code":"resync_required","message":…}`, pre-head | the bin's store is in-memory with `floor == 0`, so **no refused cursor can be presented to any route**; the doc itself names this residue ("the case (ii) **HTTP** instance needs a caller-supplied store at the route seam") | **NOT-VERIFIED** (see §"Not verified") |

### The paged reads on the live bin (§2.2, §3.3, §3.4, §3.5, §6.2)

| # | id | doc cell | expected | observed evidence | result |
| --- | --- | --- | --- | --- | --- |
| 13 | `u4r01` | §2.2 page shape; §3.4 defaults | `200` + `application/json`; **exactly** `items,total,page,page_size,cursor,watermark` (snake_case); empty wiki ⇒ `total 0`; defaults `page 1`/`page_size 20` echoed; `cursor == "<watermark>:<page+1>"`; `watermark` decimal | live: `200`, `content-type: application/json`, keys in that exact order; empty wiki after one `createWiki` ⇒ body `{"items":[],"total":0,"page":1,"page_size":20,"cursor":"1:2","watermark":"1"}` | **PASS** |
| 14 | `u4r02` | §3.4; §5.2 `P-IM-28`; §6.2 bounds fail-state | `page=0`, `page_size=0/101/1000/u64::MAX` ⇒ **400 `validation_error`** with the pinned message, never a truncation; in-range ⇒ 200 | live: five 400s, each body `{"code":"validation_error","message":"page must be >= 1 and page_size must be in 1..=100"}`; `page_size=1/100` ⇒ 200 with `len(items) <= 100` | **PASS** |
| 15 | `u4r03` | §3.3 clause 3; §6.2 "beyond the last page" | `page > last` and `page=999` ⇒ **200**, `items: []`, the correct `total`, effective `page` echoed | live (1 node seeded): `total 3`… body of `page=total+1` ⇒ `{"items":[],"total":3,"page":4,…}`; `page=999` ⇒ same shape | **PASS** |
| 16 | `u4r04` | §2.2 request clause; §6.2 unknown-params row | unknown params (`bogus`, `since=7`, `other=`) are **ignored ⇒ that value's default**, never a 400; the result is unaffected | live: five params, all 200, `page`/`page_size`/`total` identical to the base request | **PASS** |
| 17 | `u4r05` | §3.4; §6.2 unknown-wiki row (FS-2) | unknown wiki ⇒ **404 `wiki_not_found`**, `application/json`, on **both** routes | live nodes + edges: `404`, body `{"code":"wiki_not_found","message":"wiki not found"}` | **PASS** |
| 18 | `u4r06` | §2.2; §5.2 `P-IM-27` | both routes share the page shape; `0 <= len(items) <= page_size <= 100`; `total >= len(items)`; `watermark` decimal | live: edges route at `page_size 1` and `100`, pages 1–3, both documents' edges; all bounds held | **PASS** |
| 19 | `u4r07` | §3.3 clauses 1–2; §5.2 `P-IM-27` | `watermark` parses; `total == |T(watermark)|`; a commit between reads moves the watermark (per page, not per walk) | live: `watermark 1 / total 0` before, `watermark 3 / total 1` after one seeded document update | **PASS** |
| 20 | `u4r08` | §2.2 resume encoding; §3.3 clause 3; §3.3 item 5 | the handed-out token continues the walk at the **same** watermark (`page + 1` honored, `page_size` not carried by the token); a quiescent walk never repeats an **entity** (`(document_id, node_id)`) | live (3 docs, `page_size 1`): `p1 page 1 cursor "3:2"` → `p2 page 2 wm 3 cursor "3:3"`, items `doc-1` then `doc-2` — disjoint | **PASS** |
| 21 | `u4r09` | §3.2 case (iii) **as clarified** (`U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22` clause + its input/outcome cells' qualified form); §3.2's pinned parse rule + per-token consequences; §3.5's page/resume-position row; §6.2 case-(iii) row; §3.4's page predicate (for the segments) | every token that yields no decimal `seq`, and every **page-token-shaped** token that **fails the continuation predicate**, ⇒ **the first page**, **never** the refusal and **never a request failure for that reason alone** (200, never a 4xx): bare `abc`/`""`/`007`/`-1`/`1.5`/30-digit, plus the page-shaped tokens with a **matching watermark segment** and a **non-canonical page segment** (`"<wm>:007"`, `"<wm>: 1"`, `"<wm>:0"`, `"<wm>:-1"`, `"<wm>:u64::MAX+1"`, `"<wm>:abc"`, `"<wm>:"`) — §3.2's clarification enumerates exactly this class, and `page < 1` is page 1 **not a 400** — plus one **mismatched-watermark** token (`"<wm+7>:2"`, canonical page) | live (3 commits, served wm `7`, 1 node): 14 probes — 7 bare/non-decimal tokens (`abc`, `""`, `007`, `-1`, `1.5`, 30-digit) and 7 page-shaped tokens (6 with a **matching** watermark + non-canonical segment, 1 with a **mismatched** watermark + canonical segment) — **all `200`**, all `page == 1`, all `page_size 1` echoed, all `total == 1`, and **no `code` key** on any response. Exact body of every probe: `{"items":[{"document_id":"doc-1",…}],"total":1,"page":1,"page_size":1,"cursor":"3:2","watermark":"3"}` | **PASS** |
| 22 | `u4r10` | §3.2 carve-out; §3.9 ("never the first sync's outcome") | `?cursor=0` on a floor-0 store ⇒ **answered** (`200`), never the refusal | live: `200`, `page 1`, no `code` key | **PASS** |
| 23 | `u4r11` | §3.2's case (iii) input cell **as clarified** — arm (a) of the continuation predicate fails (a **mismatched watermark**); §3.3 item 3; §6.2 case-(iii) row | a page-token-shaped token whose **watermark segment is not** the freshly-read watermark ⇒ **case (iii) ⇒ the first page**, and its caller-chosen page index (canonical `"2"`) is **not** honored | live: `"12352:2"` (served wm `7` + 12345) ⇒ `200`, `page 1`, `watermark "7"` (the served one — the first page of the token's target snapshot), `page != 2`, body `{"items":[{"document_id":"doc-1",…}],"total":3,"page":1,"page_size":1,"cursor":"7:2","watermark":"7"}` | **PASS** |
| 24 | **`u4r11b`** (RE-DERIVED, `BLIND RE-SCORE, 2026-09-22`) | §3.2's `U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22` clause (a) ∧ (b): *"a token of the pinned shape `"<watermark>:<page>"` … **CONTINUES the walk at that page**"*, on a **watermark-matching, canonical-page** token; §2.2's resume-position encoding (*"the **resume token** to send as the next request's `cursor`"* / *"a page position, never a snapshot selector"*); §3.3 item 3 (*"continued at the same watermark"*); §3.5's page/resume-position row; §6.2 case-(iii) row (*"neither the first page nor a failure"*) | arm (a) **and** arm (b) hold ⇒ the token **continues the walk at that page**: `"<served watermark>:3"` ⇒ **`200`, `page == 3` echoed** (the request's own `page=1` does **not** override it — §2.2 pins no such override and the token is the resume position), `watermark` **unchanged**, the response's **own `cursor` advances** to `"<wm>:4"` (§2.2), and the same string sent back **alone** names page 3 again — one served outcome, **neither the first page nor a failure** | live (3 docs, `page_size 1`, served wm `7`): `GET …?page=1&page_size=1&cursor=7:3` ⇒ `200` body `{"items":[{"document_id":"doc-3","node_id":"n1","kind":"Content","value":"text","fact_key":null,"target":null}],"total":3,"page":3,"page_size":1,"cursor":"7:4","watermark":"7"}`; the token alone (`?page_size=1&cursor=7:3`) ⇒ the **byte-identical** body (`page 3`, `cursor "7:4"`, `watermark "7"`), so the `page=1` query param does not override the token's page position | **PASS** |
| 25 | `u4r12` | §2.2 resume encoding ("`page + 1` when the page is full-or-partial-and-not-last") | the handed-out token, re-sent with the page it names, continues the walk at the same watermark and hands out page 3 | live (4 docs): `page1 cursor "W:2"` → `page2 wm W cursor "W:3"`, `total` unchanged | **PASS** |
| 26 | `u4g26` | §2.2 G2; §4.4 item 12; §6.2 | the paged states are **route-observable only** (no store-side paged accessor): empty wiki, bounds fail-state, unknown wiki on **both** routes | live: both routes gave the four §6.2 states (200/0/1/20, 400 `validation_error`, 404 `wiki_not_found`) | **PASS** |

### The `GET /changes` feed on the live bin (§2.3, §3.5, §3.6, §3.7, §3.8, §3.10, §6.1)

| # | id | doc cell | expected | observed evidence | result |
| --- | --- | --- | --- | --- | --- |
| 27 | `u4g14` | §2.3 media type; §3.5 cursor-first; §6.1 valid row | `200` + **`text/event-stream` exactly** (no charset); frame 1 is the `cursor` frame on **every** connection incl. cold start; no `id:`/`retry:`; LF endings; the label equals the data's `type`; the frame carries exactly `{type,cursor}` | live: `200`, `content-type: text/event-stream`, raw `event: cursor\ndata: {"type":"cursor","cursor":"0"}\n\n`, no `\r`, no `id:`/`retry:` | **PASS** |
| 28 | `u4g15` | §3.6 frame table + field discipline; §3.6 `kind` closed set; §6.1 | every change frame's key set is **exactly** `type,cursor,wikiId,kind,nodeIds,edgeIds,timestamp` (camelCase); `kind` ∈ the 20 tokens; `wikiId` string-or-null; `nodeIds`/`edgeIds` arrays of strings; `timestamp` ISO-8601 | live (3 commits): three change frames, all seven keys in that order; kinds `create_wiki`,`create_document`,`update_document`; `nodeIds:["n1"]`; `edgeIds` two strings; timestamps `2026-09-25T…Z` | **PASS** |
| 29 | `u4g16` | §3.6 frames 2..n; §3.10 item 4 (no coalescing, no gap, commit order) | **one frame per committed entry**, in commit order, strictly increasing, **`+1` between consecutive frames within the window**, and entries committed **after** the subscription opened are framed | live: subscribed at cursor 1, then two CRUD commits ⇒ change frames for cursors 2,3,4 (`sorted == observed`, `+1` steps, `span == frame count`) | **PASS** |
| 30 | `u4g17` | §2.3 ("`done` never terminates this feed"); §6.1 | only `cursor`/`change` frames; no `done`/`result`/`error` frame; the connection is not terminated by the feed | live: 1.5 s of stream, frames all `cursor`/`change`; the raw text contains no `event: done`/`result`/`error` | **PASS** |
| 31 | `u4g18` | §3.10 item 2; §5.2 `P-IM-32`; §3.10 item 1 | `?since=` (an unknown param) is **ignored**, never honored, never a 400 for the param; no backfilled frame set; the feed is served with **no READY gate** | live: `200` with and without `since=1`, identical cursor-first frame and identical frame counts; `GET /engine/status` also 200 in the same session | **PASS** |
| 32 | `u4g27` | §3.7 (`edgeIds` identity) | every `edgeIds` element parses as a **6-element canonical JSON array** `[srcDoc,srcNode,targetDoc,targetNode,EdgeKind,relationType|null]`; `EdgeKind` is the enum's own PascalCase token; `relationType` null for non-`Relation`; `state`/`cross_wiki` are not terms; two distinct edges never share an identity | live: two elements `["doc-1","n1","doc-1","n1","DocHead",null]` and `[…,"DocEnd",null]`; 6 terms each; kinds in the pinned set; both unique | **PASS** |
| 33 | `u4g28` | §3.6 (`kind` = `op` verbatim); §3.8 (`wikiId` nullability, no fabrication) | `kind` is the op literal (lowercase snake token, no re-casing/prefix) from the closed set; `wikiId` is a **string** for every commit reachable through the CRUD routes — `null` is permitted but **not** fabricated | live: kinds `create_wiki`/`create_document`/`update_document`, all in the set, no `CreateWiki`-style re-casing; every frame's `wikiId` a string | **PASS** |

### The change-family codec (§2.3, §3.6)

| # | id | doc cell | expected | observed evidence | result |
| --- | --- | --- | --- | --- | --- |
| 34 | `u4g19` | §2.3 `decode_change_event` signature; §3.6 round-trip; §3.8 | the two well-formed frames decode to the closed two-variant family; the change variant's `cursor/wiki_id/kind/node_ids/edge_ids/timestamp` are the wire values element-wise; `wikiId: null` is preserved; repeated decodes are equal | lib: `ChangeEvent::Cursor{..}` and `Change{ cursor:"7", wiki_id:Some("w1"), kind:"update_document", node_ids:["n1"], edge_ids:1 element, timestamp… }`; the null frame ⇒ `wiki_id.is_none()`; repeat equality held | **PASS** |
| 35 | `u4g20` | §2.3; §3.6 negative rules | a label/type mismatch ⇒ `EventTypeMismatch`; a **`result`/`done`/`error`** frame ⇒ `UnknownType`; malformed JSON ⇒ `InvalidJson`; a frame violating the exact field set is **never** `Ok`; never a panic | lib: `EventTypeMismatch{..}`; `UnknownType("result"/"done"/"error")` for the *matching-label* retrieval frames; `InvalidJson(_)`; four field-set-violating frames each `Err` | **PASS** |
| 36 | `u4g21` | §2.3; §3.6 (`decode_event` MUST reject the new family) | the `RagChunk` decoder rejects `cursor`/`change` as `UnknownType`; the retrieval family still round-trips through its own codec; the change decoder rejects a `done` frame too | lib: `UnknownType("cursor")`, `UnknownType("change")`; `decode_event(encode_event(RagChunk::Done)) == Ok(Done)` and the frame starts `event: done\n`; the change decoder refuses that frame | **PASS** |

### The refusal's wire encoding and the §11 map (§3.9, E11)

| # | id | doc cell | expected | observed evidence | result |
| --- | --- | --- | --- | --- | --- |
| 37 | `u4g22` | §3.9 rendering table; G4; §3.2 carve-out | on a floor-0 store the refusal is **unreachable** and `?cursor=0` is **answered** (`200`, `application/json`), with no `resync_required` code — the reachable half of the rendering contract | live: `200`, `content-type: application/json`, body has no `code` (the paged page body) | **PASS** |
| 38 | `u4g23` | §3.9 + E11 + §5.2 `P-IM-32` | `StoreError::from_wire("resync_required", _) == None` (transport-level, absent from the §11 map); the five request-decode codes likewise `None`; an existing §11 row still resolves | lib: `from_wire("resync_required")` ⇒ `None`; five transport codes ⇒ `None`; `from_wire("wiki_not_found")` ⇒ `Some(..)` | **PASS** |

### The route table (§2.2, §4.1 S4, §4.3, §7)

| # | id | doc cell | expected | observed evidence | result |
| --- | --- | --- | --- | --- | --- |
| 39 | `u4g24` | §2.2; §4.1 S4; §7 ("landed `14 + 3 = 17`"; "`ENGINE_ENDPOINTS` stays 11") | `route_bijection()` carries **17** rows (`14 + 3`), includes `/changes`, `/wikis/:id/nodes`, `/wikis/:id/edges`; `ENGINE_ENDPOINTS.len() == 11` | lib: `17 == 17 == 14+3`; the three U4 paths present in the table's rows; `ENGINE_ENDPOINTS.len() == 11` | **PASS** |
| 40 | `u4g25` | §2.2 amendment rule (b); §4.3; §6.2 | the three U4 rows are in `route_bijection()` **and** the live `router()`, consistently: each of the pinned 17 `(verb,path)` rows is **routed** on the bin (a wrong-verb probe answers 405, or 400 for the CRUD paths' single verb-agnostic handler), and an unpinned path stays 404 | live: 17/17 probes answered 405/400; `/nope/nope` answered **404** | **PASS** |

**DOC-REVIEW gate, 2026-09-22 (gate 8) — reconciliation note (ADDITIVE; no scenario row, count, verdict, NOT-VERIFIED entry or run tail above is changed).** The report's accounting was re-read against the landed tree by the documentation reviewer: **(a)** `tests/blind_u4_cursor_paged_reads_greens.rs` carries **exactly 40** test-attribute functions, split **12 `#[tokio::test]` + 28 `#[test]`** — the report's figures hold; **(b)** the layering statement's **18 lib + 22 live = 40** and the id groupings (`u4g01`–`u4g13`, `u4g19`–`u4g24`; `u4g14`–`u4g18`, `u4g25`–`u4g28`, `u4r01`–`u4r12`) are consistent with the table's row count; **(c)** the `u4-pending-impl` gate is **gone**: `Cargo.toml` no longer declares it (the declaration is commented out at `Cargo.toml:57`, and the two test targets' gate lines are removed with dated comments — `tests/props_u4.rs:217`, `tests/u4_cursor_paged_reads_conformance.rs:198`), exactly as the report's last line claims; **(d)** the report carries **no untrue count**: it makes no full-suite/trio claim at all (the trio figure belongs to `docs/next-steps.md`'s handover block and the U4 DONE row), and its `40 GREEN / 0 RED` verdict is the unit's recorded blind-greens result; **(e)** the 3 NOT-VERIFIED cells (N1/N2/N3) match the landed reasons — N1's in-memory store (`GNOSIS_SERVER_STORE_PATH` appears nowhere in `src/`), N2's floor-`0`-forever bin (see `docs/specs/u4-cursor-paged-reads.md` §2.1's residual and §10's gate-8 marker), N3's §3.8 no-fabrication rule ***(PROOFREADER gate (D-D1), 2026-09-22 — THE N1 PARENTHETICAL'S BYTES ARE NOW A DATED RECORD, NOT A LIVE FACT: D-D1's landing put `GNOSIS_SERVER_STORE_PATH` **in** `src/` — the bin's fifth configuration read, `std::env::var("GNOSIS_SERVER_STORE_PATH")`, `src/bin/gnosis_server.rs:872` (unset ⇒ the in-memory store, so the N1 cell's *reported* reason still describes a default boot, which is why the review's `(e)` conclusion is not overturned — only its supporting clause is stale). The gate-8 reconciliation's own findings (a)–(d), its disclosed reach and the 40/40 verdict are untouched by this note.***)***. **Not re-verified here (recorded, not re-run — disclosed reach):** the run tails' timings, the binary/source mtimes and the md5 `84492154692d4f541fc7bcf00c2be7e1` are the blind set's own executed records and were **not** recomputed by this pass (the reviewer holds no shell for hashing); the `40/40` result itself is taken as recorded from the gate-5/6 runs, consistent with the unit's trio.

---

## BLIND RE-SCORE, 2026-09-22 — the single RED (`u4r11b`) was **doc-lag against a superseded clause**, scored now against the clarified one

**What is re-scored, and against which cell.** `u4r11b` was RED against the **pre-clarification, unconditional**
wording of `docs/specs/u4-cursor-paged-reads.md` §3.2 (its case (iii) input cell read *"a page-token-shaped
string on the cursor path"* ⇒ *"tolerated but DEFINED — it yields the `first page`"*). The supervisor's
adjudication (`U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22`, now §3.2's dated clause, with the
correspondingly qualified §3.2 (iii) input/outcome cells, §3.5's page/resume-position row and §6.2's case-(iii)
row) **overturns that unconditional half** and is *"the single statement of the in-force rule"*. This report's
own previous text (`§FAIL` in the superseded version, kept in the dated record below) had itself flagged the
two readings for the supervisor's adjudication rather than asserting one. The adjudication chose the
**continuation** reading; this scenario is therefore **re-derived from the clarified cell**, not re-labelled
from the observation.

**The in-force rule, quoted (one sentence, then split into the two arms the corpus must cover):**
*"a token of the pinned shape **`"<watermark>:<page>"`** … **CONTINUES the walk at that page** … **iff BOTH
hold**: (a) its **watermark segment** is the **canonical decimal rendering of the freshly-read watermark** …
and (b) its **page segment** is the **pinned canonical 1-based decimal** per **§3.4's page predicate** …
**Otherwise** — a **mismatched watermark**, or a **non-canonical segment** (`"007"`, `" 1"`, `"0"`, `"-1"`,
`u64::MAX + 1`, a non-decimal) — the token **is case (iii) ⇒ the `first page`**, and per **§3.5** it **MUST NOT
be a request failure for that reason alone**"* (§3.2, the dated clause; §3.5's row and §6.2's case-(iii) row
restate the qualified form).

| arm | (a) watermark segment | (b) page segment | in-force outcome | scenario(s) that carry it |
| --- | --- | --- | --- | --- |
| **continuation** | matches the freshly-read watermark (canonical decimal) | canonical 1-based decimal (`page >= 1`) | **continue the walk at that page**; that page is echoed, the watermark holds, the response's own `cursor` advances | **`u4r11b`** |
| **first page** | matches, but segment (b) is non-canonical (`"007"`, `" 1"`, `"0"`, `"-1"`, `u64::MAX+1`, non-decimal, empty) | — | **case (iii) ⇒ the first page**, `200`, never a 4xx | **`u4r09`** (6 such tokens) |
| **first page** | mismatched | canonical or any | **case (iii) ⇒ the first page** (a page that does not continue the walk it was asked to continue — §3.3 item 3) | **`u4r11`** (canonical `"2"`), **`u4r09`** (1 mismatched token) |
| **non-page-shaped** | — (no separator) | — | **case (iii) ⇒ the first page** (the pinned parse rule; unchanged) | **`u4r09`** (7 bare tokens) |

**So neither arm is hidden by a PASS:** every arm above has at least one live scenario, and the
non-continuation arms are the majority of the corpus — a PASS on `u4r11b` cannot make the first-page arms
vacuous, and the first-page arms cannot make the continuation arm vacuous. **The lib-level classification is
unchanged and still total** (it takes no watermark argument): `u4g11`/`u4g12` still assert
`classify_cursor("1:2", f) == FirstPage` on floors 0 and 5 and across 80 generated pairs — which is exactly
what §3.2's clause and §8D's `C1` row require (*"the classification **as a cursor** stays total and unchanged"*,
while *"the continuation predicate … is the paged route's own page-position read of the same string"*).

**The re-derived expectation and the observed values (with the citation for each element).**

| element | doc cell | expected | observed (live) | result |
| --- | --- | --- | --- | --- |
| the token | §3.2's clause (a) ∧ (b); §2.2's resume-position encoding | `"<served watermark>:3"` is a **page position**, and both arms hold | served `watermark` `7` (3 docs, `page_size 1`); token built as `"7:3"` | — |
| served page | §3.2's clause (*"CONTINUES the walk at that page"*); §6.2's case-(iii) row (*"neither the first page nor a failure"*); §2.2 (*"the **effective** values … each echoed so a consumer never guesses what the engine applied"*) | `page == 3` (the token's page echoed; the request's own `page=1` does not override the token's page position) | `page == 3`; `items == [doc-3]` (page 3 of the walk) | **PASS** |
| watermark | §3.3 item 3 (*"continued at the **same** watermark"*) | `watermark == "7"` (the store did not move, so no restart) | `watermark == "7"` | **PASS** |
| the walk's own continuation | §2.2 (*"the response's `cursor` is **`"<watermark>:<next_page>"`**"*) | `cursor == "7:4"` (page + 1) | `cursor == "7:4"` | **PASS** |
| the same string sent back **alone** | §2.2 (*"the **resume token** to send as the next request's `cursor`"*) | the byte-identical continuation response — the token needs no `page` param to name its page | byte-identical body on `?page_size=1&cursor=7:3` | **PASS** |
| the walk is not a repeat | §3.3 item 5 (*"`page 2` never repeats `page 1`'s entity while the walk's watermark holds"*) + §2.2 (*"the decimal, 1-based page number the consumer should request **next**"*) | with `page_size 2` on 4 docs: page 1 hands out `"9:2"`, and re-sending that token (`?page=2&page_size=2&cursor=9:2`, **and** `?page_size=2&cursor=9:2`) serves the **non-overlapping** second half (`doc-3`,`doc-4`) — the engine's own handed-out token continues, it does not repeat | `page 2`, `items == [doc-3, doc-4]`, `cursor "9:3"` — both forms, and the same on `edges` | **PASS** |

**What was checked so this is not a PASS bought by a weaker assertion** (disclosed because it was checked and
then *excluded* as a scenario, not because it failed):

- **A `page`+/`cursor` disagreement probe.** `?page=1&page_size=1&cursor=7:3` returns `page 3` — the token
  wins over the query param. §2.2 pins no override and the token is the resume position (*"the token alone
  names page 3"*), so the continuation reading is the one that makes `page` an echo of what the engine
  applied rather than a second, competing position. The observation is consistent with the clause.
- **A suspected off-by-one in the handed-out token was investigated and is NOT one.** On a **1-entity** wiki,
  the page-1 token `"3:2"` re-sent alone returns `page 2` with `items: []`; on 3 entities with `page_size 1`
  the page-1 token `"7:2"` returns `doc-2`; on 4 entities with `page_size 2` it returns `doc-3`,`doc-4`.
  All three agree with the no-token response for the same page (`?page=2&page_size=1` on the 1-entity wiki is
  also `items: []`), so the token is **1-based and exact** — the empty page-2 result was the legitimate
  beyond-the-end state (§3.3 clause 3 / §6.2 *"valid — beyond the last page"*), not a defect. **No RED is
  filed for this**, and the reason is recorded here so the next round does not re-open it.
- **No expectation was weakened, no scenario deleted, no scenario re-labelled from its observation.** The
  scenario ids `u4r09`/`u4r11`/`u4r11b` are unchanged (row 23/24's **function names** were renamed to describe
  the arm they now assert: `u4r11` = mismatched watermark, `u4r11b` = continuation); `u4r09` was **widened**
  (7 → 14 probes) to carry the clarified rule's non-canonical-segment items explicitly, and `u4r11b` gained the
  `cursor`-advance and token-only assertions the clarified clause requires.

**Superseded text, kept verbatim as this report's dated record (never deleted)** — the previous `§FAIL`
section, whose finding was *"either an un-hardened regression or a contract gap that needs a §3.2/§2.2
amendment"*: the amendment has now landed, and the RED is therefore re-scored from the clarified cell.

> ### `u4r11b` — the route layer honors the page part of a **page-token-shaped** cursor whose watermark part matches the served watermark, instead of the contract's case (iii) `first page`
>
> - **Contract clause falsified:** §3.2's PINNED parse rule (with §3.2's third discriminator clause and §3.2's per-token consequence), restated in `p2-gnosis-server.md` §5.7's MUST-FIX 3 + SHOULD-FIX 4 note: *"A token is **parseable** … **iff it is exactly the decimal grammar of the cursor value** … **no decimal point, no separator, no exponent** … **Anything else ⇒ no decimal `seq` ⇒ case (iii).**"*
> - **Exact falsification (reproduced twice, identically):** `GET /wikis/<W>/nodes?page=1&page_size=1&cursor=7:3` ⇒ **HTTP 200** with `{"items":[{"document_id":"doc-3",…}],"total":3,"page":3,"page_size":1,"cursor":"7:4","watermark":"7"}` — the token `"7:3"` was read as **the page position 3**, and the caller's `page=1` was ignored.
> - **Why the passing sibling rows do not cover it:** `u4r09`/`u4r11` pass because their page-shaped tokens carry a watermark part that is **not** the served one, so the served result is the first page for a *different* reason (§3.3 clause 3).
> - **Alternative reading, flagged for the supervisor's adjudication (documented, not assumed):** §2.2's resume-position paragraph says the cursor's page component is *"the decimal, 1-based page number the consumer should request next"* and that the engine *"resolves it against the current store"*. A reader who treats §2.2 as governing **all** page-shaped tokens would call the observed behavior conformant … **This is therefore either an un-hardened regression or a contract gap that needs a §3.2/§2.2 amendment stating which clause governs a page token whose watermark part equals the served watermark.** It is reported as a **FAIL**, not silently re-read. *(Adjudicated 2026-09-22: the continuation reading is in force — see the table above.)*
> - **The pure discriminator is NOT at fault (evidence):** lib-level `u4g11`/`u4g12` show `classify_cursor` returning `FirstPage` for every page-token-shaped token; `u4g10` shows `Store::cursor_retention` **is** `classify_cursor(token, retention_floor())`. *(Still true and still asserted — the clause keeps the classification total and unchanged.)*

---

## Not verified — with the reason (never scored as PASS)

| # | doc cell | why it cannot be run here | what *is* verified instead |
| --- | --- | --- | --- |
| N1 | §2.1 `change_cursor` semantics — **restart stability** ("re-opening the same store path yields the same cursor value"); §3.1 item 3; §5.2 `P-IM-26`'s restart half; battery `R-L8`'s restart-equality criterion | **The doc parks it and the tree confirms it**: the bin builds an in-memory store (`Store::new()`), `GNOSIS_SERVER_STORE_PATH` appears nowhere in the source, and there is no re-open path to drive. §3.1 item 3 itself: *"on this surface the property is stated and **unobservable today** — its lib-level home is D-D1's `P-SM-9` and its live home is the battery's `R-L7`"*, and §5.4: *"**Do NOT** generate a durable/restart path on the in-memory bin … and **do NOT** assert a restart claim on this surface."* Re-stated rather than asserted, exactly as the contract requires. | the value/`+1`-step/no-decrease halves inside the retained window (scenarios 1, 2, 5–9) |
| N2 | §3.9's refusal bytes on the **bin** (`400` + `application/json` + key order `code`,`message` + `code == "resync_required"`, **pre-head**, no `cursor` frame); battery `R-L8` (ii) | the bin's floor is `0` forever (in-memory store, no trim, no seam reachable from a route), so **no refused cursor can be presented to any route**; §2.1's residual names this exactly: *"the case (ii) **HTTP** instance needs a caller-supplied store at the route seam"*, and a route-level injection point is a `[[bin]]`/`src/server.rs` decision §4.4 item 11 forbids the seam from becoming. **No route bytes were invented or downgraded to a lib assertion.** | the refusal's **engine state** in-process: `Refused{cursor, floor}` at `cursor == floor > 0` and `cursor < floor` (scenario 7); the classification/observable identity with `classify_cursor` (scenario 9); the carve-out's live **answer** (`?cursor=0` ⇒ 200, no code) (scenarios 22, 37); `from_wire("resync_required") == None` (scenario 38) |
| N3 | §3.8's `wikiId: null` as a **live** feed state | §3.8/§6.3: *"**all 20** `op` values appended today are wiki-scoped … `null` is a **U4-time possibility the contract permits, not a live state** … **U4 MUST NOT invent a non-wiki-scoped entry merely to exercise `null`**"* — so a generated live `null` case would itself be the violation. | the `Option`-shaped, **null-preserving round-trip** on the codec (scenario 34: the `wikiId: null` frame decodes with `wiki_id.is_none()`), and the live no-fabrication half (scenario 33: every reachable frame's `wikiId` is a string) |

---

## Doc cells that could not be turned into a runnable scenario (findings for the supervisor)

1. **`P-IM-26`'s / `P-IM-30`'s "recovery re-presents a served `seq`" (REPEAT) instances.** §5.4's
   corpora require a *"recovery that **re-presents** a served `seq`"*, and §3.10 item 5 pins the
   `REPEAT`-never-gap rule. There is **no recovery vehicle** reachable in this repo (in-memory store,
   no durable path — the same park as N1), and no public seam is pinned for injecting a re-presented
   `seq`. **Reason: the state is unreachable in-repo, and the contract pins no seam for it** (unlike
   case (ii), which G1 made reachable). Sibling coverage exists: the ordering/`+1`/bijection halves
   (scenario 29).
2. **`P-IM-27`'s mutation-interleaved walk instances ("a commit between the watermark read and the
   page materialization", "a wiki whose set is emptied by a delete between pages").** §5.4 marks
   these as adversarial instances of the pinned **weak** half. The contract pins the *observable*
   ("no response ever mixes two watermarks inside one page"; "a page following the commit is either
   continued or restarted") but exposes **no seam to force the interleaving** — the window between a
   page's watermark read and its materialization cannot be opened from outside the process, so a
   scenario would either be timing-lucky (non-deterministic) or assert nothing. **Reason: no pinned
   injection seam for an in-page mutation; a timing-based assertion would not be derivable from the
   docs.** Covered instead: the cross-page watermark movement (scenario 19) and the token/watermark
   continuation-vs-restart behavior (scenarios 20, 23).
3. **`P-IM-32`'s "no per-subscriber feed budget / no concurrency limit / no throttling" negative
   probes.** These quantify over **absences** the contract states as engine-side bounds. A test can
   spawn N concurrent feeds and observe that they are served, but it can never prove the absence of a
   budget; and §4.4 item 11/§5.2's excluded list forbids asserting a throttling behaviour. **Reason:
   the claim is a negative over an unbounded domain — not falsifiable by a finite scenario** (the
   register's own `P-IM-32` observable bounds it to *"the engine's only pinned bound is
   `page_size <= 100`"*). Covered instead: the observable positive halves — `?since=` ignored
   (scenario 31), the over-cap `ValidationError` (scenario 14), the 17-route/11-endpoint counts
   (scenario 39).
4. **§4.3's NINE count sites and the verbatim-equality guard.** §4.3 sites **1–4** assert
   `route_bijection().len()`, which scenario 39 covers at **17**; `ENGINE_ENDPOINTS.len() == 11`
   (sites 5–9) is covered at the lib level (scenario 39) and its **live** surface via scenario 40
   (all 11 CRUD paths routed). **What is *not* asserted:** the nine *test files'* own literals, the
   guard's verbatim-equality reading, and the "no reordering" half — asserting them would require
   **reading `tests/`**, which the blind convention forbids (and `tests/blind_u5_boot_vector_index_greens.rs`
   site 9 sits in another blind file, whose re-scope §4.3 assigns to a supervisor/TestWriter edit).
   **Reason: reach limit of the blind role, not a missing observable.** The `trio`/conformance run is
   the right home for the nine sites.
5. **§3.3's "deterministic order" as an assertion of *which* order.** §3.3 item 5 pins *stability*
   ("stable across two reads of an unchanged store"), explicitly leaving the comparator to the unit.
   Scenario 20 asserts the derivable half (no entity repeats across two reads of a quiescent store);
   asserting a *specific* comparator is **not derivable** and §9 item 2 keeps it an open question.
6. **§3.7's `EdgeKind::Relation` + non-null `relationType` instance.** §5.4's `P-IM-31` corpus asks
   for *"every `EdgeKind` variant and `relationType` `None` **and** `Some` (the `Relation` case)"*.
   The live corpus I can seed through the CRUD routes (a doc-head/doc-end `Graph`) yields only
   `DocHead`/`DocEnd` with `relationType: null`; producing a `Relation` edge needs a *triple* mutation
   (`add_triple`), which is **not** one of the 11 CRUD envelope methods exposed by the wire (the §5.2
   table has no triple route), and no other route is authorized. **Reason: no wire-reachable
   seeding surface for a `Relation` edge in this repo's bin.** Covered instead: the six-term shape,
   term order, PascalCase token, null-for-non-`Relation`, and uniqueness (scenario 32), plus
   `u4g19`'s `None`-preserving codec round-trip. (The `Some`-`relationType` half is reachable only
   through a lib-level store seeding path that the contract does **not** pin for the paged/feed
   surface — §2.2 G2 explicitly forbids inventing a store-side accessor for it.)
7. **§3.9's refusal rendering asserted as *bytes* on the paged route.** Parked at §2.1's residual
   (N2 above). Reported as NOT-VERIFIED, not as a scenario.

**No doc cell was dropped silently:** every §5.2 row (`P-IM-26`…`P-IM-32`) and every §6.1/§6.2/§6.3
state is either scored above, or named in this list with its reason, or named in the NOT-VERIFIED
table.

---

## Corrections made during the run (disclosed so the set's provenance is auditable)

Two of my scenarios were wrong **against the docs** and were fixed by re-reading the doc cells — no
expectation was weakened to accommodate an observation:

1. `u4g20`'s family-refusal instances first sent `event: result` with `{"type":"done"}` (a
   **label/type mismatch**), so the engine answered `EventTypeMismatch` — which §2.3/§3.6 pin for
   exactly that input (`"the label/type equality is enforced"`). Fixed: the families are now sent with
   **matching** labels (so the *family* rule is what must fire) and the mismatch case is asserted
   separately, both as the docs state.
2. `u4r08`'s no-duplicate probe keyed on `node_id`, which **repeats** across documents (every seeded
   document has a node `n1`). §3.3 item 5 speaks of "no duplicate **entity**", and the entity key on
   the nodes route is `(document_id, node_id)`. Fixed: the probe now keys on the pair. (Before the
   fix the assertion fired on a correctly-differing page.)

Also disclosed (superseded record, kept verbatim): **`u4r09` was narrowed** — its original corpus included
the page-shaped token `"<served watermark>:2"`, which is honored by the engine, so it was asserted where it
belonged, as the then-failing `u4r11b`. *(**BLIND RE-SCORE, 2026-09-22:** that reading is now the clarified
contract's continuation arm, `u4r11b` is re-derived as a **PASS** on it, and `u4r09` was **widened** — from 7
to 14 probes — to carry the clarification's own non-canonical-segment items (`"<wm>:007"`, `"<wm>: 1"`,
`"<wm>:0"`, `"<wm>:-1"`, `"<wm>:u64::MAX+1"`, `"<wm>:abc"`, `"<wm>:"`) plus one mismatched-watermark token.
The narrowing is therefore no longer in force, and the widening is disclosed here rather than left implicit.)*

## Layer / reachability statement (so nothing is credited twice)

- **Lib-level rows (18)** — no live bin involved, all through the crate's public surface:
  the 12 async rows `u4g01`,`u4g02`,`u4g04`–`u4g13` (accessor, tail read, seam, classifier,
  carve-out — the corpus is seeded through the async `RagStore` members) **plus** the 6 sync rows
  `u4g19`–`u4g24` (the change-family codec, the `from_wire` refusal map, and the two pure
  constants `route_bijection()`/`ENGINE_ENDPOINTS`).
- **Live rows (22)** — each spawning the real `gnosis-server` on an ephemeral loopback port with the
  three provider env vars removed and driving it over plain HTTP/1.1 (status line, headers and
  de-chunked body inspected): `u4g14`–`u4g18` (the feed), `u4g25`–`u4g28` (route reachability, the
  both-routes state sweep, `edgeIds`, `kind`/`wikiId`), `u4r01`–`u4r12` (the paged reads).
- **Split total: 18 + 22 = 40 = the scenario table's row count = the file's 40 test functions**
  (`grep -c` over the two attribute forms: **12 `#[tokio::test]` + 28 `#[test]`** — the attribute
  split is orthogonal to this surface split).
- **Unreachable-by-park (3, not scored):** N1 (restart equality — durable-path park), N2 (the refused
  cursor's HTTP bytes — route-seam park), N3 (`wikiId: null` as a live state — a fabrication the
  contract forbids).
- **`R-L8` park status:** unchanged and **not** claimed lifted. Nothing in this set asserts the
  durable/live-bin halves the battery parks on D-D1 and the consumer's O-8.
- **Commands (exact):**
  `CARGO_HOME="$PWD/.cargo-home" cargo test --test blind_u4_cursor_paged_reads_greens -- --test-threads=1`
  ⇒ **`40 passed; 0 failed`** (five runs after the `BLIND RE-SCORE`, all identical to `0 failed`: `7.72s`,
  `7.72s`, `7.68s`, `7.67s`, `7.69s`),
  on `tests/blind_u4_cursor_paged_reads_greens.rs` md5 `84492154692d4f541fc7bcf00c2be7e1` (**40** `#[test]`/
  `#[tokio::test]` functions; **12 `#[tokio::test]` + 28 `#[test]`**). Compilation of the target requires no
  feature gate (U4's red-stage `u4-pending-impl` gate is gone per `Cargo.toml`'s dated note).
  **Superseded command result, kept as the dated record:** before the re-score, the same command printed
  `39 passed; 1 failed` (three runs, identical).
