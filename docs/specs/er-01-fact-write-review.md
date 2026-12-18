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

**A2-R2 amendment (2026-12-17).** The create-time checks above are unchanged, but
the later normal path that could dangle a committed fact — `updateDocument`'s
delete-and-recreate of the document's `:N`/`:Edge` rows — is now gated too:
`update_document` refuses `DocumentInUse` when a committed fact's citation or
home node would be removed (before any deletion, in the rewrite's transaction;
scope: every committed `:Fact`, cross-wiki citations included). The fact update
route re-points a citation first; a home-vanishing fact is retired with the fact
delete. See `docs/specs/er-02-fact-lifecycle-review.md` §7.1 and
`docs/specs/4-3-facts-property-register.md` P-SM-4.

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
  **`not_found`** — the landed `DocumentNotFound` §11 mapping; **L4 correction,
  2026-12-18**: this record originally read `document_not_found`, which the
  contract and the code have never emitted — see §10.1 and
  `engine-wire-contract.md` §14.8 clause 1; the ER-01 read's missing fact is the
  distinct 404 `fact_not_found`) — new check, so a fact cannot be created
  invisible to the list join; `factKey`/`value` non-empty and citations
  non-empty/resolvable (400 `validation_error`); a duplicate `(wikiId, factKey)`
  is **409 `conflict`**; the derived home node stays `fact-<factKey>`.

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
| 3 | **The home `documentId` is required in v1** (404 **`not_found`** — the landed `DocumentNotFound` mapping, not a `document_not_found` code; **L4 correction, 2026-12-18**: this row read `document_not_found`; see §10.1 and `engine-wire-contract.md` §14.8 clause 1. The ER-01 read's missing fact remains the distinct 404 `fact_not_found`). A wiki-level fact is a later unit at most. |

**W1 is authorized by the user's go-ahead.** Its acceptance criteria are §3–§5.

## 9. Verdict

**APPROVE-WITH-CONDITIONS.** The in-process capability is complete, the route is a
thin, C-3-compliant wrapper, and the `create_fact` kind is already reserved. W1's
acceptance criteria are §3–§5; **no unit's code is authorized by this record.**

## 10. W1 landed (2026-12-16)

**Status: LANDED-GREEN.** The user's go-ahead for W1 was given; §3–§5 are the
acceptance criteria and §8's decisions are in force. This section is the landed
shape, not a proposal: no decision moved.

### 10.1 What landed

- **Store (C-3).** `RelateStore::create_fact_changed` runs one explicit
  transaction: `begin` → the duplicate `MATCH` → `CREATE (f:Fact …)` → the
  `:Change` row (`kind: create_fact`, `wikiId` = the wiki, `nodeIds` =
  `[fact-<factKey>]`, no edges, the ISO timestamp) → `commit`. It returns
  `(Fact, u64)` where the `u64` is the row's own `seq`; the plain
  `create_fact` keeps its single-commit shape and returns the `Fact` alone
  (`create_fact_inner` is the shared body). **The home `documentId` is now
  checked in the store** (`doc_wiki_of` → `DocumentNotFound`), so the
  in-process and wire paths agree; the check is the one new validation (review
  §6). Key/value non-empty, ≥ 1 citation, each citation resolving, and the
  unique `(wikiId, factKey)` → `ConflictError` are unchanged.
- **The route (row 31).** `POST /graph/facts` with
  `payload.method = "createFact"` and
  `args = {caller, wikiId, documentId, factKey, value,
  citations:[{documentId,nodeId}], authorship:{source,authority}}`.
  `caller` and `authorship` are required; a missing `caller`, a missing or
  malformed `authorship`, an unknown `source`/`authority` token or a
  wrongly-typed citation is transport **400 `invalid_envelope`** (the A2
  decoder's rule, reused through the same `OverrideAuthorship` type); an
  unknown method token is **422 `unknown_method`**. The route is its **own**
  family member (`CREATE_FACT_METHOD` + its own args/response codec in
  `src/wire/graph.rs`): `OverrideMethod`/`OVERRIDE_ENDPOINTS` stay the four
  §2.2 rows, so the A2 family's closed cardinality is unmoved.
- **The response.** On the applied create: `{"method":"createFact",
  "resultVersion":2,"result":<the E1 FactView>,"commitToken":"<decimal>"}`.
  The `result` is the **same projection both fact reads serve**
  (`fact_key, document_id, node_id, value,
  citations:[{document_id,node_id,wiki_id,cross_wiki}], updated_at,
  authorship`), built from the just-committed fact through the same batched
  citation-wiki lookup and the same pure projection — never a second fact read.
  `commitToken` is the `:Change.seq` (== the feed cursor) and appears **only
  on an applied create** (decision 2).
- **Refusals, and what they carry.** 404 `wiki_not_found`; 404 for an unknown
  home document via the landed `DocumentNotFound` row, whose wire code is
  **`not_found`** (the §11 code table's 24 rows are unchanged; there is no
  `document_not_found` code in it — the ER-01 `fact_not_found` row is the
  distinct one); 400 `validation_error` (empty key/value, empty citations, an
  unresolved citation); 409 `conflict` (duplicate `(wikiId, factKey)`, and a
  relate commit conflict mapped through the shared adapter mapping); 503 as
  mapped. **No refusal carries a `commitToken`.**
- **The lib dispatcher.** `src/relate/wire.rs`'s `POST /graph/facts` arm is the
  same decode → store call → projection, so the adapter's own transport and the
  bin serve one shape.

### 10.2 The C-3 evidence

The new target asserts, and the implementation is, the following:

- the token equals `store.change_cursor()` (`token == :Change.seq == the feed
  cursor`), `changes_since(token - 1)` yields exactly the one `create_fact`
  row, `changes_since(token)` is empty, and the row's `wikiId`/`nodeIds`/
  `edgeIds` are the wiki, `["fact-<key>"]` and `[]`;
- `store.fail_next_commit_for_test()` makes `create_fact_changed` refuse with
  the fenced-handle `Storage` class, and **no fact and no change row remain**
  (`get_fact` is `DocumentNotFound`; `changes_since(0)` is empty; the change
  head did not move) — the row genuinely shares the create's transaction;
- the live scenario reads the same row from `GET /changes?since=<prior>` and
  finds its frame cursor equal to the response's token.

### 10.3 Tests

New target `tests/er01_fact_write_surface.rs` (8 cells):

1. `create_fact_changed_commits_the_fact_and_its_change_row_together` — the
   transaction, the row fields, `token == cursor`, the persisted fact.
2. `forced_commit_failure_leaves_no_fact_and_no_change_row` — the rollback.
3. `a_missing_home_document_is_document_not_found_on_both_store_paths` — the
   in-process and change-aware paths agree.
4. `wire_create_returns_the_e1_view_and_a_decimal_token` — the codec, the E1
   view (citations with `wiki_id`/`cross_wiki`, authorship), the reverse/home
   filters, and the `/changes` frame.
5. `wire_duplicate_is_conflict_without_a_token`.
6. `wire_create_refusals_are_the_pinned_statuses_and_never_carry_a_token` — the
   eight refusal forms (400/404 matrix, `invalid_envelope` for the missing
   `caller`/`authorship`/unknown token) and `change_cursor() == 0` after them.
7. `token_less_create_is_401` — the live transport layer.
8. `live_create_round_trips_through_both_reads_and_the_change_feed` — the
   end-to-end live scenario: create over the route, both E1 read routes, the
   home and both reverse filters, the `create_fact` frame with `cursor ==
   token`, the token-less duplicate 409, and the two 404s.

### 10.4 Count and census moves (same unit)

| site | before | after |
| --- | --- | --- |
| `route_bijection()` | 30 | **31** |
| live `router()` registrations | 27 | **28** |
| distinct route paths | 26 | **27** |
| non-exempt rows (AUTH/props-AUTH) | 29 | **30** |
| §11 wire-code rows / `code_table()` / `StoreError` variants | 24 | **24** (unmoved) |
| `ENGINE_ENDPOINTS` | 11 | **11** (unmoved) |
| A2 `OVERRIDE_ENDPOINTS` / `OverrideMethod` | 4 / 4 | **4 / 4** (unmoved) |

The moved census cells: `tests/a2_override_routes_conformance.rs` (the
in-force total and pinned roster, the wrong-verb split 405 count 15 → 16, the
`/graph/*` set — §2.2's four plus W1's row — and the removal of `create_fact`
from the fact-writer negative while the two remaining writers stay excluded);
`tests/props_a2.rs` (`IN_FORCE_ROWS`, P-IM-43's pinned roster and negatives,
P-TP-9's row-count needles 30/`17 + 13` → 31/`17 + 14`);
`tests/auth_transport_conformance.rs` (TOTAL_ROWS 30 → 31, NON_EXEMPT_ROWS
29 → 30, ROUTER_ROUTE_CALLS 27 → 28, DISTINCT_PATHS 26 → 27, the tenth
request-encoding class, P-IM-44 executed 67 → 69, P-IM-48 62 → 64, the fifth
`/graph/*` wrong-verb row); `tests/props_auth.rs` (the same totals, the caps
`67/62 ⇒ 69/64`, `Σ caps 384 ⇒ 388`, executed total `223 ⇒ 227`);
`tests/blind_a2_override_routes_greens.rs` (g01/g02's 30 → 31 counts and the
appended path); `tests/blind_auth_transport_greens.rs` (autg17/autg18's
31 rows / 27 paths / 28 registrations / 30 non-exempt);
`tests/blind_p2_gnosis_server_greens.rs`; `tests/gnosis_server_conformance.rs`;
`tests/ontology_surface_conformance.rs` (the reserved 22 + 9 roster and the
appended rows 29–31); `tests/ontology_live.rs` (28 registrations / 31 rows);
`tests/props_gnosis_server.rs` (the reconciled census).

### 10.5 Verification

- Full suite: **982 passed / 0 failed / 3 ignored** on 66 result lines (was
  **974 / 0 / 3** on 65; the delta is the **8** new cells in one new target) —
  `CARGO_BUILD_JOBS=2`, `--test-threads=1`.
- Moved targets (`scripts/test-relate.sh`'s 16): **304 / 0 / 1**, unchanged.
- `cargo build`, `cargo clippy --all-targets`, `cargo fmt --check`: green (the
  one `too_many_arguments` on the shared inner body is `#[allow]`ed, the
  file-local precedent in `src/relate/port.rs`).
- No leftover process: the live cells' `ServerGuard` kills and waits its child
  on drop.

### 10.6 What remains

- **The other fact mutations stay lib-only.** No `updateFact`/`deleteFact`
  route, no `Cites` edge, and no change row for `update_fact`/
  `propose_candidate_fact`/the other fact methods — W1 adds none (item 6).
- **E3** stays parked on its trigger: a reproducible crossing of the stated
  reverse-scan ceiling or a consumer report; then the derived `Cites` edge
  and/or fact change rows (option B).
- **The canonical `createFact` amendment** is filed upstream in
  `docs/HANDOFF.md` (the wire write shape, the required home, the `create_fact`
  token, and the still-unrouted update/delete).
- **Unchanged residuals:** `ER-01-WATERMARK-CHURN`, no `/changes` schema change
  (the `create_fact` kind was already in the closed vocabulary), no second
  writer, and the E1 read semantics are byte-unchanged.

## 11. B2 landed (2026-12-18) — the write-path hardening

The `FACT-WRITE` batch (branch `feat/fact-write-hardening`) closes the write-side
findings M3/M4/L9 and the create-adjacent half of L1. No new route, code or
census row moved.

- **The home document's wiki (M3).** §2's "the home `document_id` is stored but
  not checked for existence" and §3's "the home `documentId` must exist" are
  superseded in force: `create_fact_inner` now also requires
  `doc_wiki_of(document_id) == Some(wiki_id)`. Missing document stays
  `DocumentNotFound`; a document of another wiki is `400 validation_error`
  ("fact home document does not belong to the fact's wiki"). The check lives in
  the store, so the in-process and wire creates cannot drift. **A re-home (A3)
  is necessarily inside the fact's existing home document**, so it cannot cross
  a wiki either; see `er-02-fact-lifecycle-review.md` §9.4b.
- **The response is post-commit-infallible (M4).** The create returns a `Fact`
  built from the values it just committed instead of a post-commit `get_fact`,
  and both wire dispatchers resolve the citation-wiki map **before** the store
  call. An absent map projects `wiki_id:null` with the token still present; it
  never turns a committed create into a token-less refusal. The one-shot
  `force_empty_citation_wikis_for_test` seam pins the shape.
- **Citations are deduped before one batched resolution (L9).** The per-citation
  `node_exists` loop is gone: `resolve_citations` dedups first and runs one
  `MATCH (n:N) WHERE n.doc_id IN $docs RETURN n.doc_id AS doc, n.node_id AS node`
  query, filtering the unique `(doc, node)` pairs against that one result set in
  memory. The deduped array is the stored citations; create, both update paths and
  `proposeCandidateFact` share it. The 1k-citation measurement (37.55 s before,
  0.081 s after on the same fixture) is in the A2 report's L9 closure.
- **`precondition:"0"` (L1).** A presented `0` is `400 validation_error`
  ("precondition must be a positive commit token") at the wire parse and at the
  store boundary, so the lib-only `last_seq = 0` sentinel can never match. See
  §14.9 clause 4 and `er-02-fact-lifecycle-review.md` §9.2/§9.4b.
- **Tests:** `tests/a2_fact_hardening.rs` (6 cells: cross-wiki create, re-home
  success + row/reads/precondition, re-home refusal, 1k-citation dedup/batch,
  absent-projection token, precondition `0`) and the landed fact targets
  unchanged.
