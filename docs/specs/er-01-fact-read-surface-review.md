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
