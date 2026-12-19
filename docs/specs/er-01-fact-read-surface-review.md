# ER-01 — a fact read surface on the wire (gate-1 review)

- **Status:** GATE-1 RECORD — **APPROVE-WITH-CONDITIONS**, 2026-12-16. This file
  reviews the downstream request; **no code is authorized** by it.
- **Request:** `ER-01` (filed 2026-12-16): P1 for `rag_impact`'s facts basis, not
  blocking Slice 0 / C1a / C1b / C5. The engine stores facts and protects their
  integrity, but no HTTP read exposes one.
- **Measured tree:** `main` at `12dd02a` (post D-41/D-43; the ontology O1–O6 stack
  and M1/M2 are separate pending merges, and none of them touches the fact
  model). Every claim below cites `file:line`.

## 1. Disposition

The gap is real, the two-coordinate fact model is the right basis for the
impact question, and a dedicated fact route family is the right shape (folding
facts into `/wikis/:id/nodes` would still need a citations projection). The
request's *design intent* is sound; the conditions below are what make it
correct rather than merely present.

**Six conditions** (all owed before code):

1. **A watermark that moves on fact writes.** The paged reads' watermark is the
   *change* sequence, and facts do not record change rows today (§3.1). A fact
   page must use the engine commit sequence (or facts must become change rows).
2. **The home filter is missing from the in-process surface** — `document_id`
   (and the cited pair) are new `ListFactsFilter` fields (§3.2), and the
   canonical `listFacts` signature grows additively (upstream ask).
3. **The reverse lookup is a scan today** — land it with a measured cost and say
   which strategy ran, or author the `Cites` index first (§3.3).
4. **The unknown-fact vocabulary** — reuse the canonical `DocumentNotFound`
   (no new code) or add `fact_not_found` (§3.4); do not invent an unlisted code.
5. **Cross-wiki citations must be visible** — per-citation wiki/cross-wiki
   marking, batched from the cited docs (§3.5).
6. **Snapshot cursor semantics** — a fact page's cursor is a snapshot token, not
   a feed position; it does not use the 256-row retention window and does not
   claim `resync_required` (§3.6).

## 2. Validity (the three measurements, re-verified)

| Claim | Measured |
| --- | --- |
| No fact route | the router's 28 rows (`src/bin/gnosis_server.rs:1321…1361`) include only `POST /graph/facts/merge` (`:1349`) — a write that requires the keys to exist |
| No fact method in the CRUD enum | 11 variants, none fact-related (`src/wire/crud.rs:36-60`) |
| `/wikis/:id/nodes` cannot see facts | the read is `MATCH (n:N {wiki_id: $wiki})` (`src/relate/store.rs:6566-6578`); facts are `:Fact` (`src/relate/store.rs:5245`) |
| Facts work in-process | `create_fact`/`get_fact`/`list_facts`/`update_fact`/`propose_candidate_fact` exist; the §4.3 register pins the invariants |
| The two coordinates are real | `Fact { fact_key, value, document_id, node_id, updated_at, citations, authorship }` (`src/store/mod.rs:385-394`) |
| Citations are not rows | stored as a flat list of `"doc\u{1f}node"` strings (`src/relate/store.rs:8948-8956`) — the reverse filter is list containment, not an index |
| The canonical reads exist | `getFact`/`listFacts` are in `docs/specs/gnosis.md:846-847`; the filter is `{state, page, pageSize}` (`src/store/mod.rs:488-492`), and an unknown fact maps to `DocumentNotFound` (`src/relate/store.rs:5225-5228`) |

So this is a **wire-surface gap**, not a capability gap; the canonical contract
already defines the reads, and the engine-side shapes need only additive fields.

## 3. Critique (where the request needs a decision)

### 3.1 The watermark is the load-bearing gap

`paged_response` uses `store.last_token()` as the watermark
(`src/relate/wire.rs:610`) and a cursor `"<watermark>:<page>"` (`:611-622`),
refusing a cursor below the change floor with `resync_required` (`:595-608`).
`last_token()` on the served `Store` is the **change sequence** (`Store::epoch`,
`src/relate/port.rs:409-411`), and fact mutations are **not** change rows (the
named U2 remainder: only the 11 CRUD routes + 4 checked overrides write rows).
A fact page carrying that watermark would report "unchanged" across fact
edits — exactly the moving-target blindness the request wants to avoid.

**Options:** (a) use the **engine commit sequence** (every commit advances it)
with a `<commit>:<page>` snapshot cursor and page-1 restart on change; no
`resync_required` (facts are not trimmed) — recommended for v1; or (b) record
fact mutations as change rows (a C-3 extension with new `kind` tokens — a
contract change) and use the uniform cursor; better for `rag_impact`'s event
needs, a larger unit. The request should state which.

### 3.2 The home filter is also absent

`ListFactsFilter` carries `{state, page, page_size}` only
(`src/store/mod.rs:488-492`). `?document_id=` and the cited pair are **new
fields** (additive), the adapter query needs them (`src/relate/store.rs:5231`),
and the canonical `listFacts` signature grows — the upstream ask pattern.

### 3.3 The reverse filter is an O(facts) scan

`citations` is a flat string list, so `cited_*` compiles to
`WHERE $cite IN f.citations` (or an UNWIND) over the wiki's facts — no index
today. Land the scan with a measured cost and state the strategy; the durable
index is a mirrored `Cites` edge (derived/rebuildable), a later unit.

### 3.4 Unknown fact key

The canonical `getFact` maps an unknown fact to `DocumentNotFound`
(`src/relate/store.rs:5225-5228`, `gnosis.md:846`). v1 can reuse
`document_not_found` (no new §11 row); a distinct `fact_not_found` (23→24) is
better diagnosability (the D-41 argument) but is a contract growth. Decide.

### 3.5 Cross-wiki citations

Citations are strings without a wiki. The read must resolve each cited doc's
wiki and mark `wiki_id`/`cross_wiki` (batched), so a consumer is told when a
citation leaves the scoped wiki rather than silently failing.

### 3.6 Paging and retention

Reuse the 1..=100 page bounds and `{items,total,page,page_size,cursor,watermark}`;
the fact cursor is a **snapshot** token, not a feed position; the 256-row change
window is irrelevant (facts are not trimmed). Do not claim `resync_required`.

### 3.7 Authority

Reads are harmless; expose `authorship` only if the shell needs it; no writer
path is proposed (a citation re-point must not become a second fact writer).

## 4. Recommended shape

Two routes, appended after row 28 (29, 30), wiki-scoped, read-only:

```
GET /wikis/:id/facts?document_id=&cited_document_id=&cited_node_id=&state=&page=&page_size=
  → {items, total, page, page_size, cursor, watermark}
  item: {fact_key, document_id, node_id, value,
         citations: [{document_id, node_id, wiki_id, cross_wiki}], updated_at}

GET /wikis/:id/facts/:fact_key
  → one item (same projection)
```

- `document_id` filters the fact's **home**; `cited_document_id`/`cited_node_id`
  filter a **citation**; `state` filters the home document's state (the
  canonical filter); the cited node without the cited document is
  `validation_error`.
- Ordering: `fact_key` ascending (the in-process order), stable.
- Refusals: `wiki_not_found` (unknown wiki), `validation_error` (page bounds,
  empty key, malformed filter), the chosen unknown-fact code; no
  `resync_required` (no fact retention).
- `watermark`: the engine commit sequence; `cursor` `"<commit>:<page>"`; a
  changed commit restarts at page 1 (the snapshot rule).
- Cross-wiki: per-citation `wiki_id` + `cross_wiki`, resolved in one batched
  lookup; never silently unresolved.
- No `/changes` frame for fact reads (they are reads); whether fact *writes*
  become change rows is condition 3.1(b).

## 5. Change analysis

- **Routes:** `route_bijection()` 28 → 30; live `router()` 25 → 27; rows 1–28
  keep their positions; the A2/AUTH matrices and the reservation test move by
  two appended rows.
- **Wire codes:** unchanged if the unknown-fact code reuses `document_not_found`;
  +1 (`fact_not_found`, 23 → 24) if the distinct code is chosen.
- **`ENGINE_ENDPOINTS` stays 11**; `StoreError` unchanged in the reuse branch.
- **Canonical contract:** `listFacts`'s filter grows additively (an upstream
  ask in `docs/HANDOFF.md`).
- **Tests:** the two reads; home/reverse/state filters; paging and snapshot
  cursor; unknown wiki/key; empty wiki; cross-wiki marking and no cross-wiki
  leak; durable reopen; token-less 401; a measured reverse-scan cost.
- **Units:** **E1** store filters + the two routes + the projection + tests;
  **E2** the commit-sequence watermark, cross-wiki resolution, the canonical
  amendment, docs; **E3** (only if measured) the `Cites` index and/or fact change
  rows.

## 6. Risks

- **Volume:** an unfiltered list over thousands of facts is expensive; the
  reverse filter and the home filter are the mitigations; the consumer may
  cache per `(revision, watermark)`.
- **O(n) reverse lookups** if the scan lands; measure and state it, or land the
  index.
- **Snapshot drift:** a fact set that changes between pages restarts at page 1;
  the consumer must be able to tell (the commit watermark + `total`).
- **Cross-wiki leakage:** the read is wiki-scoped; a citation into another wiki
  must be marked, never silently resolved or dropped.
- **Staleness:** `updated_at` is an opaque string; do not treat it as a clock.

## 7. Open questions (genuinely user-decidable)

1. **Unknown-fact code:** reuse `document_not_found` (no §11 growth) or add
   `fact_not_found` (23 → 24)?
2. **Watermark:** engine commit sequence (recommended) or fact change rows?
3. **Reverse filter shape:** allow `cited_document_id` alone (all facts citing a
   document) and/or require the pair?
4. **Cross-wiki shape:** per-citation `wiki_id`, a `cross_wiki` boolean, or both?
5. **Authorship:** expose it read-only in v1, or omit until a consumer needs it?
6. **Index now or later:** the scan with a measured cost first (recommended), or
   the `Cites` index in the first unit?

## 8. Gate-1 verdict

**`APPROVE-WITH-CONDITIONS`.** The request is valid and the route family is the
right shape; conditions 1–6 (§1) are the acceptance criteria for E1/E2, and the
canonical `listFacts` amendment is an upstream ask. **No unit's code is
authorized by this record.**

## 9. Decisions (2026-12-16)

The user answered the first review round:

| # | Decision |
| --- | --- |
| 1 | **Add a new code**: `fact_not_found` (404), §11 **23 → 24**, the wire-code table 24. The canonical `getFact`'s `DocumentNotFound` mapping stays as a dated record. |
| 4 | **Both** cross-wiki signals per citation: `wiki_id` **and** `cross_wiki`. |
| 5 | **Expose `authorship`** in the fact read (read-only; the A1 `{source, authority}` pair). |
| 2 | **Option A — the engine commit sequence** as the watermark (it moves on fact writes; the consumer accepts the snapshot restart). **Named issue:** an unrelated committed write restarts a fact pager — `ER-01-WATERMARK-CHURN`, to be revisited (option C, a fact-set revision, is the ready replacement) if paging churn becomes a consumer problem. |
| 3 | **Both allowed**: the `cited_document_id` + `cited_node_id` pair (exact chunk) and `cited_document_id` alone (document-wide); a node without a document is `validation_error`; the home and reverse filters AND when combined. |
| 6 | **Scan first, measured** (a bench at ~1k/10k facts/wiki, a stated ceiling); the derived `Cites` edge is E3 when the bench or a consumer report crosses it. |

## 10. Elaborations for the open decisions

### 10.1 The watermark (decision 2)

| Option | How it moves | Pros | Cons |
| --- | --- | --- | --- |
| **A. Engine commit sequence** | every committed write (doc, graph, fact, ontology) | no new machinery; detects fact writes; monotonic across reopen (U2b measured 3→4→5) | **over-invalidates**: any unrelated write moves it, so a fact pager restarts on unrelated churn; cannot tell a fact change from a document edit |
| **B. Fact change rows** (C-3 extension) | fact mutations write `:Change` rows in their transaction | precise; uniform with the node/edge pages and `resync_required`; **the feed gains fact events**, which `rag_impact` can subscribe to | the closed `kind` set grows (20 → 24/25) — a contract amendment + the U4 blind `KIND_SET`; ~10 fact methods fold the row into their transactions (the named C-3 remainder), with concurrency tests; the 256-row retention then applies |
| **C. A fact-set revision** | a `fact_revision` Meta bumped inside each fact transaction | precise (only fact writes move it); cheap; no contract/feed change; no retention coupling | yet another revision counter; still no feed events (consumers poll the fact page); new persisted state |

**Recommendation:** if `rag_impact` is **event-driven** (it wants to react to fact
changes), choose **B** — it is the durable answer and finishes the named C-3
remainder. If it only needs **snapshot paging**, choose **C** — precise at a
similar cost, without A's spurious restarts. A is the smallest change but its
over-invalidation is a real usability problem for a pager; it is acceptable only
as a v0 bridge.

### 10.2 The reverse filter (decision 3)

| Option | Meaning | Cost |
| --- | --- | --- |
| **Pair required** (`cited_document_id` + `cited_node_id`) | "facts citing this exact chunk" — the impact basis | exact string containment over the flat citation list (O(facts)) |
| **Doc alone** | "facts citing any node of this document" — a document-level view | prefix containment (`doc\u{1f}`) over the same list (O(facts)) |
| **Both allowed** (node requires doc) | the exact chunk when the node is given, the document-wide set otherwise | same class; no extra schema |
| **Neither** (list only) | the consumer pages and filters | the per-impact page-everything problem the request names |

The **home** `document_id` and the reverse filters **AND** when combined (facts
that both live in and cite the document) — document that; a consumer answering
"home or cited" issues the two calls (home, cited).

**Recommendation: both allowed** (node requires the document; a node without a
document is `validation_error`). It preserves the exact-chunk impact query and
adds the document-level view for free; both are the same scan class.

### 10.3 Index now or scan first (decision 6)

| Option | Shape | Pros | Cons |
| --- | --- | --- | --- |
| **Scan** | `WHERE $cite IN f.citations` over the wiki's facts | no new schema; correct; simple | O(facts) per impact query; needs a measured ceiling and consumer caching |
| **`Cites` edge** | a derived edge `(:Fact)-[:CITES]->(:N)` (or a `(doc,node)→facts` adapter map), rebuilt from the citation arrays at open and maintained in the fact transaction | indexed traversal: O(degree) instead of O(facts) | every fact mutation maintains the edges (C-3-shaped transactions); a rebuild sweep at open; a derived artifact that must equal the arrays (tests) |
| **Relate list index** | an index on `f.citations` | none of the write-path cost | relate v1.5.0 does not index list containment; not available |

The request's "the response should say which it did" is best served by the
**contract + a measured bench**, not a per-response implementation key (the wire
stays stable; a `lookup` field would leak a strategy that may change per store).

**Recommendation:** **scan first, measured**, with a bench at ~1k/10k facts per
wiki and a stated ceiling; land the `Cites` edge in E3 when the bench or a
consumer report crosses it. If `rag_impact` is P1 and the expected fact volume is
already high, build the edge in E1 instead and skip the scan phase.


## 11. Final shape (all six decisions in force)

- **Routes** (appended 29, 30): `GET /wikis/:id/facts` and
  `GET /wikis/:id/facts/:fact_key`; the wiki-scoped paged envelope
  `{items, total, page, page_size, cursor, watermark}`.
- **Item**: `{fact_key, document_id, node_id, value, citations:[{document_id,
  node_id, wiki_id, cross_wiki}], updated_at, authorship:{source, authority}}`.
- **Filters**: `document_id` (home), `cited_document_id` (+ optional
  `cited_node_id`), `state` (the home document's state); page/page_size
  `1..=100`; the filters AND.
- **Refusals**: `wiki_not_found` (404), `validation_error` (page bounds, empty
  key, node without document), **`fact_not_found`** (404; §11 23 → 24, wire
  codes 24), no `resync_required` (the fact cursor is a snapshot, not a feed
  position).
- **Watermark**: the engine commit sequence; cursor `"<commit>:<page>"`; a
  changed commit restarts at page 1. **`ER-01-WATERMARK-CHURN`**: unrelated
  committed writes also restart the pager (accepted for v1; option C is the
  replacement if it bites).
- **Reverse lookup**: the flat-list containment scan first (measured ceiling);
  the `Cites` edge (derived, rebuildable) is E3.
- **Contract moves**: `route_bijection()` 28 → 30; live `router()` 25 → 27; the
  A2/AUTH matrices and the reservation test move by two appended rows; the wire
  codes 23 → 24; `ENGINE_ENDPOINTS` stays 11; the canonical `listFacts` filter
  grows additively (upstream ask).
- **Units**: **E1** store filters + the two routes + the projection + the scan +
  tests; **E2** cross-wiki batching, the watermark accessor, the canonical
  amendment, docs; **E3** the `Cites` edge and/or fact change rows (option B) if
  the bench or the feed needs them.

**Gate-1 verdict stands:** the decisions resolve the six conditions; **E1's code
still needs the user's go-ahead.**

## 12. E1 landed (2026-12-16)

**Status: LANDED-GREEN.** The user's go-ahead for E1's code was given; the unit
below is the landed shape, not a proposal. §11 remains the authority and no
decision moved.

### 12.1 What landed

- **Store filters (additive).** `ListFactsFilter` gained `document_id` (the
  fact's **home** document), `cited_document_id` (the reverse document filter)
  and `cited_node_id` (the exact cited chunk, meaningful only with its
  document). The adapter ANDs them with the existing `state` filter and with
  paging, keeps `fact_key` ascending, and refuses `cited_node_id` without
  `cited_document_id` as `ValidationError` ("cited_node_id requires
  cited_document_id"). The reverse predicate is the flat `"<doc>\u{1f}<node>"`
  containment scan over the wiki's facts — the E1 strategy; the derived `Cites`
  edge is E3.
- **The commit-sequence watermark.** `PortStore::commit_epoch()` is the engine's
  **raw** commit sequence (`RelateEngine::last_token`), not the change sequence
  (`epoch()`/`committed_seq()`, which does not move on a plain fact write). The
  fact page's `watermark` is its decimal string; the cursor is
  `"<commit>:<page>"`; a presented cursor whose commit differs from the live one
  restarts at page 1. There is **no** `resync_required` and no change-floor
  check for facts. `ER-01-WATERMARK-CHURN` remains the accepted residual: an
  unrelated committed write restarts a fact pager (option C is the replacement
  if it bites).
- **The routes (29 and 30, appended, never interleaved).**
  - `GET /wikis/:id/facts` — `document_id`, `cited_document_id`,
    `cited_node_id`, `state`, `page`, `page_size`, `cursor`; returns
    `{items,total,page,page_size,cursor,watermark}`.
  - `GET /wikis/:id/facts/:fact_key` — one item in the same projection.
  - The item is `{fact_key,document_id,node_id,value,citations:[{document_id,
    node_id,wiki_id,cross_wiki}],updated_at,authorship:{source,authority}}`.
  - `wiki_not_found` (404), `validation_error` (400; page bounds, an empty
    filter value, a malformed `state`/numeric filter, a cited node without its
    document), and the new **`fact_not_found`** (404).
  - A citation's `wiki_id` is the **cited document's** wiki; `cross_wiki` is
    `wiki_id != the scoped wiki`. A citation whose document is missing from the
    store is projected with `wiki_id: null` and `cross_wiki: false`, never
    silently dropped. Citations are resolved per citation (correctness first);
    batching is E2.
  - `authorship` is the A1 `{source, authority}` record, read-only.
  - URL-decoding is the transport's (`axum`'s `Path`/`Query`); the lib seam
    receives decoded values. An empty path segment (`/facts/`) never reaches the
    handler (the router's 404); a decoded empty/whitespace key is the pinned 400.
- **The new code.** `StoreError::FactNotFound` is the enum's 24th variant,
  `wire_code()`/`from_wire()` carry `fact_not_found`, `code_table()` appends the
  24th row (after D-41's), and `server_status()` maps it to 404. The in-process
  `PortStore::get_fact` keeps its canonical `DocumentNotFound` record; only the
  served projection translates that one variant (the documented divergence the
  decision chose). The data-bearing variant set stays the **two**
  (`ValidationError`, `EmbeddingDimensionMismatch`).

### 12.2 The measured reverse scan

The bench (`tests/er01_fact_read_surface.rs`,
`er01_reverse_scan_bench_1k_and_10k`) seeds one wiki and times
`list_facts` with `cited_document_id` over the whole set, including the
adapter's per-row document-state join, in the `debug=1` profile on the 7 GiB
box:

| facts/wiki | measured |
| --- | --- |
| 1 000 | **179.7 ms** |
| 10 000 | **1.760 s** |

**Stated ceiling for E1: 1k ≤ 250 ms and 10k ≤ 2.5 s** (the measured numbers sit
inside it). The E3 trigger is a bench that crosses this ceiling or a consumer
report that the O(facts) scan is the bottleneck; the derived, rebuildable
`Cites` edge (and/or fact change rows) then lands as its own unit.

### 12.3 Count and census moves (same unit)

| site | before | after |
| --- | --- | --- |
| `route_bijection()` | 28 | **30** |
| live `router()` registrations | 25 | **27** |
| distinct route paths | 24 | **26** |
| AUTH/props-AUTH non-exempt rows | 27 | **29** |
| §11 wire-code rows / `code_table()` / `StoreError` variants | 23 | **24** |
| `ENGINE_ENDPOINTS` | 11 | **11** (unmoved) |

The moved census cells: `tests/a2_override_routes_conformance.rs` (the A2
matrix and the closed-roster closure), `tests/auth_transport_conformance.rs`
(the P-IM-44/P-IM-48 matrix terms and the P-TP-10 sweep widths),
`tests/props_auth.rs` (caps/executed totals and the sweep widths),
`tests/props_a2.rs` (the route-count census needles and the P-IM-43 roster),
`tests/props_gnosis_server.rs`'s `p_im_3_count_census_reconciled`,
`tests/ontology_surface_conformance.rs`'s appended-row/code expectations,
`tests/ontology_live.rs`'s live-registration/row counts, the A1 blind `a1g14`
variant/table counts, and the code-table counts in `tests/wire_conformance.rs`,
`tests/props_wire.rs`, `tests/props_a1.rs`, `tests/crud_wire_conformance.rs`,
the P1a/A2/AUTH blind sets, and `tests/gnosis_server_conformance.rs` /
`tests/blind_p2_gnosis_server_greens.rs`.

### 12.4 Verification

- Full suite: **960 passed / 0 failed / 2 ignored** (was **942 / 0 / 1**; the
  delta is the **18** new E1 conformance cells plus the **1** new ignored scan
  bench).
- Moved targets: **304 / 0 / 1**, unchanged (E1 adds a new target, not a moved
  one).
- `cargo build`, `cargo clippy --all-targets`, `cargo fmt --check`: green.
- The new code is distinct from `document_not_found` (`fact_not_found`), and
  the in-process/canonical divergence is asserted.
- No leftover process: the one live test kills and waits its child on drop.

### 12.5 What remains

*(The E1-time record; **E2 has since landed — see §13**, which closes the
batching half and leaves the rest below in force.)*

- **E2:** cross-wiki citation **batching** (the per-citation document lookup is
  correctness-first today); the canonical `listFacts`/`getFact` additive
  amendment (the upstream ask filed in `docs/HANDOFF.md`); any further docs.
- **E3 (only if measured):** the derived `Cites` edge and/or fact change rows
  (option B) when the bench crosses the ceiling or `rag_impact` needs feed
  events.
- **Unchanged residuals:** `ER-01-WATERMARK-CHURN` (unrelated commits restart a
  fact pager; option C is the ready replacement), no `Cites` edge, no fact
  change rows, no `/changes` frame for fact reads, and no fact writer.

## 13. E2 landed (2026-12-16)

**Status: LANDED-GREEN — the batching unit, no behaviour change.** §11 remains
the authority: no decision moved, no route/census row moved, no wire byte
changed. E2 replaces the per-citation citation-wiki lookup with one lookup per
page (and one per exact-key read).

### 13.1 The batching shape

- The page path (`facts::list_facts_page`) collects the **unique** cited
  `document_id`s across the page's facts, resolves them with **one** store call
  (`RelateStore::wiki_ids_for_documents`, exposed on `PortStore`), and projects
  every citation from that map. The exact query:
  `MATCH (d:Doc) WHERE d.doc_id IN $docs RETURN d.doc_id AS doc, d.wiki_id AS wiki`.
- The exact-key path (`facts::get_fact_view`) uses the same helper over its one
  fact's citations — also one lookup, not N.
- The pure half of the projection is `facts::project_citations` (map + citations
  → `FactCitationView`s); `project_fact` only adds the fact fields around it.
- **Semantics unchanged:** a citation whose document is missing from the store
  has no row in the map and projects `wiki_id: null`, `cross_wiki: false`,
  never dropped; a resolved citation names its document's wiki; `cross_wiki` is
  `wiki_id != the scoped wiki`; the empty-citation case issues no query at all.
  No wire field, route, status code or ordering moved.

### 13.2 The measured before/after

Same bench, `debug = 1`, 7 GiB box, `CARGO_BUILD_JOBS=2`,
`--test-threads=1`, one wiki, facts citing one document, `cited_document_id`
over the whole set. E1's bench timed the store scan only; E2 adds the **served
page leg** (`list_facts_page`, i.e. the same scan plus the citation-wiki
projection), because that is where the N+1 lived. Three page samples per size:

| facts/wiki | scan before | scan after | page before (median) | page after (median) | delta |
| --- | --- | --- | --- | --- | --- |
| 1 000 | 260.1 ms | 253.5 ms | **620.3 ms** | **282.9 ms** | **−337.4 ms (−54.4 %)** |
| 10 000 | 2.4506 s | 2.5260 s | **2.4110 s** | **2.3715 s** | **−39.5 ms (−1.6 %)** |

The 10k page leg is scan-dominated: its run-to-run spread (2.33–2.53 s) exceeds
the projection delta, so that cell does not resolve the batching. The isolated
probe does: **100 facts × 3 citations (300 projections) over a trivial scan**,
same box/profile:

| 300 citation projections | samples | median |
| --- | --- | --- |
| before (300 `get_document` reads) | 941.1 / 1 037.8 / 1 168.5 ms | **1 037.8 ms** |
| after (one `IN $docs` lookup) | 34.0 / 30.8 / 31.1 ms | **31.0 ms** |

**Delta: −1 006.8 ms (−97.0 %), ~33×.** The N+1 is gone; the projection is now
one query plus an in-memory map walk.

**The stated ceiling does not move:** 1k ≤ 250 ms and 10k ≤ 2.5 s (the E1
figure). E2 touches only the projection, and the scan leg's code is unchanged;
today the scan samples on this box read 232–260 ms (1k) and 2.383–2.526 s (10k)
against E1's recorded 179.7 ms / 1.760 s — the box is running ~30 % slower this
session, and the 10k scan straddles the 2.5 s line on cold-run variance alone.
That drift is **not** an E2 regression and does not move the ceiling; it is
flagged for the supervisor because the E3 trigger is a measured crossing, and a
reproducible 10k crossing would still be E3's (the scan's) to answer.

### 13.3 Tests and verification

- One new conformance cell:
  `batched_citation_wikis_stay_correct_across_many_facts` — 20 facts × 3
  citations (home, same-wiki and cross-wiki) through `list_facts_page`, plus the
  pure null case (`project_citations` with a cited document absent from the map
  ⇒ `wiki_id: null`, `cross_wiki: false`, two citations, none dropped).
- One new ignored projection bench:
  `er01_projection_bench_300_citations`; the E1 scan bench keeps its name and
  gains the page leg.
- Full suite: **961 / 0 / 3** on 65 result lines (E1: 960 / 0 / 2; the delta is
  the one new conformance cell and the one new ignored projection bench, on the
  same targets — E2 adds no target). Moved targets: **304 / 0 / 1** on the 16
  `relate_*`/durable targets, unchanged.
- `cargo build`, `cargo clippy --all-targets`, `cargo fmt --check`: green.

### 13.4 What remains

- **E3's trigger** is unchanged: a bench crossing the stated scan ceiling
  (reproducibly, past the box variance above) or a consumer report that the
  O(facts) reverse scan is the bottleneck — then the derived, rebuildable
  `Cites` edge and/or fact change rows (option B) lands as its own unit.
- **Unchanged residuals:** `ER-01-WATERMARK-CHURN`, no `Cites` edge, no fact
  change rows, no `/changes` frame for fact reads, no fact writer, and the
  canonical `listFacts`/`getFact` amendment still an upstream ask (filed in
  `docs/HANDOFF.md`; E2 does not duplicate it).

### 13.1 Quiet re-baseline (2026-12-16) — the ceiling holds; E3 stays parked

E2 flagged that its scan samples ran ~30 % above E1's recorded numbers on box
variance (one 10k sample straddling 2.5 s). A quiet re-run of the ignored benches
(`cargo test --test er01_fact_read_surface -- --ignored --nocapture`, debug=1)
measures:

| case | measured | ceiling |
| --- | --- | --- |
| 1k facts, reverse scan | **223.5 ms** (page+projection 220.0–233.4 ms) | 250 ms |
| 10k facts, reverse scan | **2.130 s** (page+projection 2.102–2.154 s) | 2.5 s |
| 300 citation projections | **26.1–26.5 ms** | — |

Both legs are within the stated ceiling; the earlier 2.4–2.5 s samples were box
variance, not a reproducible crossing. **E3's trigger (a reproducible crossing or
a consumer report) is therefore not fired**: the O(facts) scan stays, the derived
`Cites` edge and fact change rows remain parked, and no code changes here.

## 14. Additive exposure: the fiat attestation (C4, 2026-12-19)

**Authority:** `docs/specs/commit-batched-writes-review.md` §12 decision 2 and
its C4 landing record. The E1 item gains **one optional key**:

```
attestation?: { document_id, node_id, reason, authorship, caller, at, replaced }
```

- It is present **iff this fact's coordinate was set by `approveFact` for this
  fact** — i.e. the attestation document carries the approval's stored binding
  `attests_wiki` + `attests_fact` equal to **this fact's** `(wiki, fact_key)` —
  and the current **home** (else the first attested citation in stored order) is
  that bound coordinate. The match is never on the `attestation` tag alone and
  never on a `(document_id, node_id)` pair alone (**C4b/H1**): a caller-created
  document carrying the tag is inert, and fact B citing fact A's attested
  coordinate does not inherit A's record. Only `approveFact` writes the binding.
- The block names the coordinate (the attestation document's content node), the
  operator's recorded reason, the **stored** approving `authorship` and `caller`
  (**C4b/M2** — a later `updateFact` moves the fact row, never the record), the
  attestation document's `created_at` (`at`) and the `replaced` old
  `(document_id, node_id)` pair (**C4b/M3**).
- It is **absent** on every ordinary fact and serializes **no key** (the landed
  E1 bytes are unmoved). A later re-point/approval supersedes the coordinate; the
  block then follows the new coordinate or disappears, and the superseded
  attestation document remains as the audit record. Attestation documents are
  **ordinary deletable documents** (**C4b/L5**), subject to the usual
  `DocumentInUse` gate while the coordinate is live: a delete can destroy a
  **superseded** audit record, so a consumer that needs the record must copy it
  (the engine offers no retention guarantee beyond the document's own lifetime).
- The lookup is **batched**: one `IN $docs` query for the page's distinct
  home+citation documents — **always-on** for a non-empty candidate set, the one
  additive document lookup on this otherwise frozen read surface (**C4b/L13**) —
  and, **only when at least one document carries the binding**, one `IN $docs`
  node query (`PortStore::attestations_at` /
  `RelateStore::attestations_at`). The E2 batching law is otherwise unchanged.
- The single-write fact **mutation** responses keep their landed body (no
  fallible post-commit read is added — the M4 rule); a consumer reads the block
  from this read surface. A fiat approval never counts toward a future
  `should have` requirement (§12.2 — not implemented).

**C6 pin (2026-12-19).** The blind set's `bb23`
(`tests/blind_batch_greens.rs`) pins this section's **exact seven-key block**
(`document_id`, `node_id`, `reason`, `authorship`, `caller`, `at`, `replaced`)
end to end against the spawned server, including **`at` == the attestation
document's `created_at`** and the stored `authorship`/`caller`; `bb24` pins the
inert-tag rule; `bb25` pins supersession and the surviving audit document. The
two fact-read routes are **bin-served**; the lib dispatcher is an internal test
seam (documented in `ontology-facts-blind-report.md` §2), so the read cells use
the real server. The consumer-facing guide is `docs/consumer-batch-guide.md`.
