# ER-01W — the fact write surface (gate-1 review)

- **Status:** GATE-1 RECORD — **APPROVE-WITH-CONDITIONS**, 2026-12-16. No code is
  authorized by this file.
- **Request:** the downstream follow-up to ER-01 (`engine-requests/ER-01-fact-read-surface.md`):
  a fact **write** route returning the same `FactView`, so the fact half of the
  impact feature can be demonstrated (today the read routes pin an answered-but-empty
  page; the reverse filters are proven served but never select).
- **Measured tree:** `main` at `ab10d6a` (ER-01 E1/E2 merged, 974/0/3; tree identical
  to the verified merge-prep).

## 1. The gap, measured

- `POST /graph/facts/merge` is the only fact-shaped route and it **merges existing
  keys** (`merge_facts_checked`); it cannot create one.
- The CRUD enum has no fact method (`src/wire/crud.rs`), and `/wikis/:id/nodes`
  reads `:N` only (`src/relate/store.rs:6566-6578`), so a `:Fact` row is invisible
  there.
- Hand-authoring the relate WAL/store would be reverse-engineering a foreign
  on-disk format — not a supported path.
- ER-01's read routes are live (`origin/main` `ab10d6a`: `/wikis/:id/facts` and
  `/wikis/:id/facts/:fact_key`), but with no writer every page is empty and the
  reverse filters (`cited_document_id/cited_node_id`) cannot select.

## 2. What already exists in-process (`create_fact`)

`RelateStore::create_fact(wiki_id, document_id, fact_key, value, citations,
authorship)` (`src/relate/store.rs:5148`):

- validates non-empty key/value and **≥ 1 citation**, and **each citation resolves**
  (`node_exists` → `ValidationError` otherwise);
- the natural key is `(wiki_id, fact_key)` (the `Fact.uid` unique constraint) → a
  duplicate is `ConflictError`;
- the home node id is derived, `fact-<fact_key>` (`:5208`); the home `document_id`
  is stored but **not checked for existence** (a fact could be created with a
  dangling home and then be dropped by the list join);
- citations are deduped (`dedup(citations)`), the `updated_at` is set, the
  authorship is stored (`auth_source`/`auth_authority`);
- it is one `engine.write` (a single auto-committed statement), **no `:Change`
  row** — the named U2/C-3 remainder for plain fact mutations.

## 3. Recommended shape

**A dedicated override route, not a CRUD method** (the CRUD enum is 11 and
`ENGINE_ENDPOINTS` is frozen at 11; the A2 override family is the precedent):

```
POST /graph/facts                (row 31, appended)
payload.method = "createFact"
args = { caller, wikiId, documentId, factKey, value,
         citations: [{documentId, nodeId}],
         authorship: {source, authority} }
→ 200, resultVersion:2, commitToken, result: <the E1 FactView>
```

- The response is exactly E1's item projection (`fact_key, document_id, node_id,
  value, citations:[{document_id,node_id,wiki_id,cross_wiki}], updated_at,
  authorship`) — the same view the reads serve.
- `caller` and `authorship` are required (the A1/A2 precedent); `wikiId` must
  exist (404 `wiki_not_found`); the **home `documentId` must exist** (404
  `document_not_found` — new check, so a fact cannot be created invisible to the
  list join); `factKey`/`value` non-empty and citations non-empty/resolvable
  (400 `validation_error`); a duplicate `(wikiId, factKey)` is **409 `conflict`**;
  the derived home node stays `fact-<factKey>`.

## 4. C-3 is the load-bearing condition

A wire-reachable mutation must be **one commit with its own `:Change` row**
(`token == :Change.seq == the feed cursor`). The change feed's `kind` vocabulary
already contains **`create_fact`** (`docs/specs/engine-wire-contract.md:832`; the
closed set is unchanged), so the row is legal without a contract growth: `kind =
create_fact`, `wikiId` = the wiki, `nodeIds` = the home node (`fact-<key>`), no
edges. The unit therefore **folds the change row into the mutation's transaction**
(the `*_changed` pattern; the current `create_fact` is a single auto-committed
statement) and returns that seq as the `commitToken`. The write then moves the
commit-sequence watermark the fact pages use, exactly as the reads expect.

## 5. Change analysis

- **Routes:** `route_bijection()` 30 → 31; live `router()` 27 → 28; rows 1–30 keep
  their identities; the A2/AUTH matrices and the ontology/ER-01 reservation cells
  move by the one appended row.
- **Codes:** no new `StoreError` (the existing `ConflictError`/`ValidationError`/
  `DocumentNotFound`/`WikiNotFound` carry the refusals); code table 24 unchanged;
  `ENGINE_ENDPOINTS` 11 unchanged.
- **Feed:** the `create_fact` row (existing kind); no schema change; the 256-row
  retention applies as usual.
- **Tests:** create → both reads return it and the reverse filters select (home
  and cited); the response is the E1 view; duplicate 409; unresolved citation 400;
  empty key/value 400; unknown wiki/home doc 404; cross-wiki citation marked;
  authorship round-trips; the change row (token == cursor, `kind:create_fact`,
  `wikiId`/`nodeIds`); token-less 401.
- **Units:** **W1** the transactional `create_fact_changed` + the route + the
  FactView + tests; **W2** docs/tracker close-out (and the upstream canonical
  `createFact` amendment ask).

## 6. Risks

- **A second writer?** No: the route is the engine's own writer; the shell must
  not bypass it (the A1 "recorded, never arbitrated" rule stays).
- **Duplicate/citation churn:** the unique constraint and the per-citation
  resolution are the guards; a concurrent create is `ConflictError`.
- **Home-doc validation** is a new check (the in-process method omits it); do not
  skip it in the route.

## 7. D-82 (out of scope here)

`set_doc_meta` / `rag_replace_in_corpus` and the corpus-busy gate are consumer
(shell) surfaces — they do not exist in this engine, and the measured competing
write was 1 ms old, i.e. the gate's coalescing window, not an engine failure. The
shell-side fix (a shorter window or a single retry inside the gate) belongs to
the downstream project; this repo proposes no engine change absent a measurement
that the engine's write latency is implicated.

## 8. Open questions — RESOLVED (2026-12-16)

| # | Decision |
| --- | --- |
| 1 | **`POST /graph/facts`** (row 31, the sibling of `/graph/facts/merge`). |
| 2 | **`commitToken` only on the applied create**; a duplicate is `409 conflict` and never carries a token. |
| 3 | **The home `documentId` is required in v1** (404 `document_not_found` when absent/unknown); a wiki-level fact is a later unit at most. |

**W1 is authorized by the user's go-ahead.** Its acceptance criteria are §3–§5.

## 9. Verdict

**APPROVE-WITH-CONDITIONS.** The in-process capability is complete, the route is a
thin, C-3-compliant wrapper, and the `create_fact` kind is already reserved. W1's
acceptance criteria are §3–§5; **no unit's code is authorized by this record.**
