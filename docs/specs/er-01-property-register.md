# ER-01 fact read/create surface — Typed Property Register (PBT gate, `R8b`)

- **Unit:** A2 `R8b` — the fact **read + create** half of the property layer.
  **Surface:** `GET /wikis/:id/facts`, `GET /wikis/:id/facts/:fact_key`,
  `POST /graph/facts`, and the store methods behind them
  (`src/relate/store.rs`: `create_fact_changed`, `get_fact`, `list_facts`,
  `commit_epoch`, `changes_since`), plus the read codecs in `src/facts/mod.rs`
  (`parse_fact_query`, `list_facts_page`, `get_fact_view`, `project_citations`,
  `fact_effective_page`) over `RelateStore`'s `PortStore` facade.
- **Authority:** `docs/specs/ontology-facts-adversarial-report.md` **§3.2 items
  17–19, 22–27** (the read/create half), §2 H3/M3/L9; the contract is
  `docs/specs/er-01-fact-read-surface-review.md` §11 (all six decisions in
  force) and `docs/specs/er-01-fact-write-review.md` §4/§8/§10, plus
  `engine-wire-contract.md` §11/§12/§14.8; the register rules are
  `docs/specs/4-3-facts-property-register.md` P-SM-1, P-SM-2, P-SM-3, P-IM-1,
  P-TP-2 as amended by ER-01/ER-02.
- **Executed layer:** `tests/props_er01.rs` (PBT-gate artifact #2).
- **Date:** 2026-12-18. **Role:** TestWriter (PBT). **Status:** artifact #1, each
  row tagged against the **current tree** (`feat/a2-pbt` at `bd86bb2` + this
  pass). The executed layer reports `held`/`broken` per row; a broken row is a
  finding, never a weakened assertion. **EXECUTED (2026-12-18): 6 rows HELD, 2
  rows BROKEN** — `P-TP-17` (finding **R8b-1**, the create × document-delete
  race leaves a dangling home) and `P-IM-63` (finding **R8b-2**, a non-ASCII
  percent-encoded key does not round-trip). See §"Executed status" and
  `docs/specs/ontology-facts-adversarial-report.md` §5/§6.
- **RE-EXECUTED (2026-12-18, unit `R8c`) — 8/8 rows HELD.** Both findings are
  closed host-side: `R8b-1` by the store's `fact_home_lock` serialization point
  plus the create's in-transaction home re-check, `R8b-2` by the dispatcher's
  byte-then-UTF-8 percent decode. **No row's invariant, strategy, observable or
  cap was weakened** — only the two rows' status words and the two explicit
  legs' outcomes changed (red → green). The R8b figures above stand as the dated
  record; the closure evidence is in §"Executed status" and
  `docs/defects.md` §FIXED.

## PBT-gate note

Deterministic pinned seed (`BASE_SEED = 0xE201_5EED_0BAD_F00D`), one
`#[tokio::test]` per row, ≤ 100 generated cases/row, **Σ caps = 325 ≤ 400**,
stop-after-5, `held`/`broken` + strategy id per row. The rows observe the
**public** store/wire surface only (`PortStore`/`RelateStore` + the landed
`gnosis::facts` codecs + `wire_handle`, which is the lib dispatcher the bin
delegates to). Explicit legs (the percent-encoded path segment, the create ×
document-delete race, the change-kind census) are separate deterministic tests
outside the generated budget.

Authoring rule: `Property-id = P-<CLASS>-<N>`, `CLASS ∈ {IM, SM, TP}`, ≤ 8 rows,
ids drawn from the suite-wide sequence (no collision with `P-IM-…-54`,
`P-SM-16`, `P-TP-14`). No fail-state rows; every invariant is TRUE of the current
implementation or is reported broken.

| Property-id | Class | Invariant | Strategy-id | Observable-as-property | Cap |
|---|---|---|---|---|---|
| `P-SM-19` | SM | **Facts are wiki-scoped and their home document is in that wiki.** ∀ `A≠B`, a fact committed under `A` is observable under `A` only (`get_fact(B, k)` is `Err`, `list_facts(B, ·)` never returns key `k`), and a create whose home document belongs to `B` while `wikiId == A` is refused `ValidationError` with nothing written. **[GREEN]** | `er01_wiki_home` | ∀ generated `(A, B, home ∈ {A-doc, B-doc}, key)` case: an `A`/`A`-doc create is `Ok` and `get_fact(A,k)` returns `document_id == home`; an `A`/`B`-doc create is `Err(ValidationError)` with `get_fact(A,k)` `Err`, `list_facts(A)` unmoved and `commit_epoch` unmoved; every `A`-committed fact is absent from `list_facts(B)` and `get_fact(B,k)` is `Err`. | 50 |
| `P-SM-20` | SM | **`(wiki, fact_key)` is unique; a duplicate never silently lands.** ∀ wiki `A`, ∀ committed key `k`: a second create of `k` under `A` returns `Err(ConflictError)`, the stored value/citations/time of `k` are unchanged, at most one `Fact` row carries `k`, and no second `create_fact` change row is committed. A concurrent create of one key yields exactly one fact and one conflict. **[GREEN]** | `er01_dedup_keys` | ∀ pre-committed `k`: `create_fact(A, ·, k, other)` ⇒ `Err(ConflictError)`; `get_fact(A,k)` deep-equals the pre-image (value/citations/updated_at); the page-walk count of `fact_key == k` is 1; the `create_fact` change rows for `k` number 1; the two-thread race (explicit leg) commits exactly one `Ok` and one `Err(ConflictError)`. | 45 |
| `P-IM-60` | IM | **Citation grounding: ≥ 1 citation, each resolving at write time, duplicates deduped.** Every accepted create has a non-empty citation set; a citation set containing an unresolvable `(documentId,nodeId)` is refused `ValidationError` and writes no fact; a repeated pair is stored **once** (first-appearance dedup preserving order); `update_fact` **replaces** the citation array (a re-point is an overwrite, never an append). **[GREEN]** | `er01_ground_cites` | ∀ generated citation set (size 0, 1, 2, 5; with 0..3 duplicate pairs; with 0..1 unresolved pair): a create with an empty set or an unresolved pair is `Err(ValidationError)` and `get_fact` is `Err` and no `create_fact` row exists; otherwise `get_fact(A,k).citations` is the first-appearance-deduped input in order, `len >= 1`; an update to a different set leaves exactly that set (never the union). | 40 |
| `P-IM-61` | IM | **The E1 projection is total and its filter algebra agrees with the page.** ∀ fact: the item projects `{factKey, documentId, nodeId, value, citations, updatedAt, authorship}`; every citation projects `{document_id, node_id, wiki_id, cross_wiki}` where `wiki_id` is the **cited document's** wiki, `cross_wiki == (wiki_id != scoped)`, and a citation whose document is missing reads `wiki_id:null`/`cross_wiki:false` and is **never dropped**; the batched lookup equals the per-document answer; and each filter (`document_id`, `cited_document_id` [+`cited_node_id`], `state`) selects exactly the facts satisfying it, with an unknown parameter ignored and a malformed one a `ValidationError`. **[GREEN]** | `er01_read_projection` | ∀ seeded fact population with mixed same-wiki / cross-wiki / missing-document citations and mixed home-document states: for every fact, the served view's citation vector equals `project_citations(scoped, wiki_ids_for_documents(…) , citations)` and the missing-document map entry yields `(None,false)` with `len` unmoved; each filter's page set equals the hand-computed predicate set; `parse_fact_query` refuses `cited_node_id` without `cited_document_id`, an empty id and a non-numeric page, and ignores an unknown key. | 40 |
| `P-IM-62` | IM | **Paging and the snapshot cursor are total, lossless and deterministic.** Stepping pages at a fixed valid `page_size` returns every fact of the wiki **exactly once**; `total` is stable across pages and calls; identical calls return identical sets; `page >= 1` and `1 <= page_size <= 100` are enforced (violations are `ValidationError`); the served cursor is `"<commit>:<next page>"` and continues at its page **only** while the presented commit equals the fresh `commit_epoch`, otherwise it restarts at page 1 (there is no `resync_required` for facts); a fact write advances the watermark; a `u64` page is total. **[GREEN]** | `er01_page_cursor` | ∀ `(fact count, page_size ∈ {1,5,100})`: the fold over pages yields the full key set exactly once, every page's `total` equals the default read's `total`, two identical page reads are equal, `page=0`/`page_size=0`/`page_size=101` are `Err(ValidationError)`; `fact_effective_page(cursor, p, commit)` is `p` for a matching commit, `1` for a stale/foreign/malformed commit, and total for `page = u64::MAX`; a create advances `watermark`. | 45 |
| `P-IM-63` | IM | **The fact key is a URL path segment and the blank inputs are refused.** A blank (`""`/whitespace-only) `factKey` or `value` is refused on create and update (`ValidationError`) and nothing is written; a key that is **not** a plain path token (`a/b`, `a b`, unicode) is a legal key and **the percent-encoded form round-trips** through the action routes: `POST /graph/facts/a%2Fb/update|delete` addresses the fact whose key is `a/b`, while an empty path segment is the router's `404`. **[GREEN — `R8c` closed `R8b-2`]**: **was BROKEN in `R8b`** — the ASCII keys round-tripped, but the dispatcher's percent-decode pushed each byte as a `char`, so a non-ASCII key's encoded form decoded to mojibake and the action route answered `404 fact_not_found` (evidence: the layer's `p_er01_im63_leg_percent_encoded_path`). **Since `R8c`** the decoder collects bytes and converts once with `String::from_utf8_lossy` (invalid UTF-8 ⇒ U+FFFD, a string that matches no stored key and answers the pinned 404), so `%C3%BC` (`ü`) addresses the fact whose key is `ü`; the leg is green and its assertion never changed. | `er01_key_grammar` | ∀ generated `(key, value)` in the blank corpus: create/update ⇒ `Err(ValidationError)`, `get_fact` `Err`, `commit_epoch` unmoved; ∀ non-blank special key `k`: create `Ok`, a `wire_handle` update/delete through `percent_encode(k)` is `200` with `result.fact_key == k` (or the retired view for delete), a raw read by `k` finds it, and `/graph/facts//update` is `404`. | 30 |
| `P-TP-16` | TP | **The create's token is its own change row's seq and the feed cursor, in one commit.** ∀ accepted create: the returned token equals the committed `:Change` row's `seq`, equals the feed cursor, the row's `kind == "create_fact"`, `wikiId` equals the wiki, and `nodeIds == [home node]`, the response projection equals the E1 read item, and the commit is atomic: a duplicate is `409` with **no** token and no row, every refusal carries no token, and a forced commit failure leaves no fact, no row and an unmoved cursor. **[GREEN]** | `er01_create_row` | ∀ accepted create `(fact, seq)`: `changes_since(seq-1)` returns exactly one row with `seq == seq`, `kind == "create_fact"`, `wiki_id == Some(wiki)`, `node_ids == [fact.node_id]`; `change_cursor() == seq`; `project_fact(...) ==` the served view; ∀ refusal: the error carries no token, no fact exists and `changes_since` has no `create_fact` row; on `fail_next_commit_for_test` the create is `Err` with no fact and no row and the cursor unmoved. | 40 |
| `P-TP-17` | TP | **The home node: presented-resolves-or-derived, named on the row, and safe against a concurrent document delete.** A presented `nodeId` must resolve **inside** the home document (an unknown node or a node of another document is `ValidationError`, nothing written); an absent `nodeId` keeps the derived `fact-<key>`; the change row names the **actual** home (never the derived value when a node was presented); and a create racing a `delete_document` of the home document has exactly one winner: either the create lands and the delete is refused `DocumentInUse`, or the delete lands and the create is refused with no fact and no `create_fact` row — never a committed fact with a dangling home. **[GREEN — `R8c` closed `R8b-1`]**: **was BROKEN in `R8b`** — the race was not excluded, both operations landed (5/5 retained iterations): the fact committed with a `create_fact` row while its home document was gone, so `get_fact` returned it but the E1 list's `Doc` join dropped it (the dangling-home shape). **Since `R8c`** the store's `fact_home_lock` serializes the fact create/update paths against the document delete/rewrite fact gates across each whole transaction, and the create re-checks its home inside its own transaction, so exactly one of the two defined winners lands; the leg is green over 20/20 rounds and its assertion never changed. | `er01_home_node` | ∀ case: a presented resolving home ⇒ `fact.node_id == n` and the row's `node_ids == [n]`; a presented unknown/foreign home ⇒ `Err(ValidationError)`, `get_fact` `Err`, `commit_epoch` unmoved; absent ⇒ `fact.node_id == "fact-<key>"`; the two-thread race (explicit leg) over 20 iterations ⇒ every outcome is one of the two defined winners, and no committed fact's home document is absent. | 35 |

**Class tally:** IM ×4, SM ×2, TP ×2 = **8 rows ≤ 8** ✔.
**Cap arithmetic:** `50 + 45 + 40 + 40 + 45 + 30 + 40 + 35 = 325 ≤ 400` ✔, every
cap ≤ 100 ✔.

---

## Executed status (2026-12-18, `tests/props_er01.rs`)

Pinned seed `0xE201_5EED_0BAD_F00D`; one `#[test]` per row; stop-after-5.

| Row | Strategy-id | Cap | Executed | Status |
| --- | --- | --- | --- | --- |
| `P-SM-19` | `er01_wiki_home` | 50 | 50 | **HELD** |
| `P-SM-20` | `er01_dedup_keys` | 45 | 45 | **HELD** |
| `P-IM-60` | `er01_ground_cites` | 40 | 40 | **HELD** |
| `P-IM-61` | `er01_read_projection` | 40 | 40 | **HELD** |
| `P-IM-62` | `er01_page_cursor` | 45 | 45 | **HELD** |
| `P-IM-63` | `er01_key_grammar` | 30 | 30 | **HELD** (`R8c`: was BROKEN (R8b-2) — the generated blank corpus held; the percent-encoded leg was the red cell, now green) |
| `P-TP-16` | `er01_create_row` | 40 | 40 | **HELD** |
| `P-TP-17` | `er01_home_node` | 35 | 35 | **HELD** (`R8c`: was BROKEN (R8b-1) — the generated home-node corpus held; the create × document-delete leg was the red cell, now green over 20/20) |

Executed total **325 / Σ caps 325**. Explicit legs: `p_er01_sm20_leg_concurrent_create_one_wins`
(green: exactly one `Ok` + one `ConflictError` and one row), `p_er01_tp16_leg_change_kind_census`
(green: the closed 21-kind set contains the three fact kinds and the lifecycle emits
exactly `create_fact`/`update_fact`/`delete_fact` in three consecutive commits),
`p_er01_im63_leg_percent_encoded_path` (**green — `R8c` closed R8b-2**, was RED in `R8b`), and
`p_er01_tp17_leg_create_document_delete_race` (**green — `R8c` closed R8b-1**, was RED in `R8b`;
20/20 rounds, re-run 5×).

### Findings (closed, not weakened)

- **R8b-1 (P-TP-17) — CLOSED 2026-12-18 by `R8c`.** `create_fact_changed` validated
  the home document **before** its transaction (`doc_wiki_of`) and never re-checked
  it inside; `delete_document` scanned committed `:Fact` rows in its own
  transaction. Interleaved, both committed: the fact's `document_id` named a
  deleted document, its `create_fact` row existed, and `get_fact` returned it while
  the E1 list's `Doc` join dropped it. Deterministic 5/5 retained iterations; the
  sequential gates (delete-then-create ⇒ `DocumentNotFound`; create-then-delete ⇒
  `DocumentInUse`) both held, so the hole was the missing in-transaction home
  re-check. **Fix:** the store-level `fact_home_lock` (the `ontology_lock`
  pattern) held across each participating transaction by the fact create/update
  paths and the document delete/rewrite fact gates — the legacy `reference_lock`
  precedent — plus `verify_fact_home_on` re-run **inside** the create's
  transaction. Severity MEDIUM (a dangling home, no data loss).
- **R8b-2 (P-IM-63) — CLOSED 2026-12-18 by `R8c`.** `percent_decode` in the lib
  dispatcher pushed each decoded byte as a `char` (`src/relate/wire.rs`), so a
  multi-byte UTF-8 key (`%C3%BC` for `ü`) became `Ã¼` and the update/delete routes
  answered `404 fact_not_found`. ASCII keys (`/`, space, `%`) round-tripped.
  **Fix:** a byte buffer plus one `String::from_utf8_lossy` conversion (defined
  invalid-UTF-8 rule: U+FFFD ⇒ no match ⇒ the pinned 404), with the hex pair read
  off the bytes so a `%` before a non-ASCII byte can no longer split a char.
  Severity LOW.

---

## Generator-coverage note (per row — boundary + adversarial shapes)

- **`P-SM-19 — er01_wiki_home.`** Two live wikis, each with its own cited
  document; the generated axes are the key (plain, case-variant, trailing
  space, long) and the **home's wiki** (same/foreign). Boundary: the same
  `fact_key` committed under both wikis; a foreign-wiki home as the very first
  create; a create under `B` while `A` already holds the same key. Adversarial:
  a citation that resolves in `A` while the home is in `B` (the refusal must fire
  regardless of citation validity); `get_fact(B, k)` must never return `A`'s
  `document_id`; the refused create must not advance the commit epoch.
- **`P-SM-20 — er01_dedup_keys.`** Pre-seed one fact per key, then attempt the
  duplicate with an identical and with a different value/citation set. Boundary:
  duplicate immediately after create; duplicate of a key differing only by
  trailing space (**observed**: the store's key equality is trailing-space-insensitive,
  so the padded second create is `ConflictError`; the invariant is uniqueness and a
  stricter equality does not violate it, so the layer asserts the pre-image is
  untouched rather than distinctness); the key at the maximum typical length. Adversarial: the duplicate must leave the pre-image's
  `updated_at`/citations untouched and must add no second change row; the
  two-thread race (explicit leg, `Barrier`-released, one `Arc<RelateStore>`)
  commits exactly one fact and one `ConflictError`.
- **`P-IM-60 — er01_ground_cites.`** Citation sets of size 0/1/2/5, built from a
  seeded node pool, with 0–3 repeated pairs and 0–1 deliberately unresolved pair
  (an unknown node in a real document, and a node in a document that does not
  exist). Boundary: exactly one citation; the same pair twice; five distinct
  pairs across two documents. Adversarial: an empty set; an unresolved **second**
  citation after a resolving first (must refuse the whole write); an update that
  shrinks a two-citation set to one (replace, not append).
- **`P-IM-61 — er01_read_projection.`** A population of facts whose citations
  mix same-wiki, cross-wiki and a document that is **absent** from the store (the
  pure projection is fed an empty map for that entry — the corrupt-store shape),
  and whose home documents span all three `DocState`s. Boundary: a fact with one
  same-wiki citation; one with a cross-wiki citation; one whose cited doc is
  missing. Adversarial: a citation list containing both a missing and a live
  document (the live one must still project its wiki); `cited_node_id` without
  `cited_document_id`; an unknown query parameter (ignored); a `state` filter
  combined with a `document_id` filter (empty intersection is an empty page, not
  an error).
- **`P-IM-62 — er01_page_cursor.`** Fact counts 0/1/5/`page_size`/`2×page_size`,
  `page_size` ∈ {1,5,100}. Boundary: an empty wiki (`total == 0`, `items == []`);
  a last page exactly full and exactly one-off; `page_size=1`; `page_size=100`.
  Adversarial: the cursor from page 1 continues at page 2 while the commit is
  unchanged; after an unrelated create the same cursor restarts at page 1 (the
  `ER-01-WATERMARK-CHURN` accepted cost); a malformed cursor and a foreign
  `<commit>:<page>` restart at 1 with **no** error; `page = u64::MAX` returns the
  empty page with the true total.
- **`P-IM-63 — er01_key_grammar.`** The blank corpus (`""`, `" "`, `"\t"`,
  multi-space) on `factKey` and on `value`, on create and update. The
  path-segment corpus: `a/b`, `a b`, `a%20b` (a literal percent), `ü`, a long
  key. Boundary: a key of exactly `"a"`; a value of exactly `" "` (blank,
  refused) versus `" a "` (non-blank, accepted verbatim — the trimmed
  round-trip is **not** asserted). Adversarial: the route percent-decodes
  `%2F` to `/` (the key genuinely contains a slash and a naive `%2F`-only
  encoding must not double-decode); the delete arm through the encoded path; an
  update through the **raw** path segment where the key contains `/` is not the
  same route (`fact_action_key` takes the whole middle segment, so the assertion
  is on the encoded form).
- **`P-TP-16 — er01_create_row.`** Accepted creates over several keys; a
  duplicate; each refusal class (blank key, empty citation, unresolved citation,
  foreign-wiki home); and a forced commit failure (the test seam
  `fail_next_commit_for_test`). Boundary: the **first** create after open (the
  token's floor); a create immediately after a `create_wiki`/`create_document`
  (the token is the row's own seq, not the store head). Adversarial: no refusal
  may carry a token or a row; the forced failure must leave the cursor and the
  fact table unmoved and the next create must succeed with the next seq.
- **`P-TP-17 — er01_home_node.`** A seeded document with several content nodes
  and a **second** document in the same wiki. Boundary: a home on the first
  node; a home on the last node; the derived default. Adversarial: a node id
  that exists in the **other** document (refused); a node id that exists in
  another **wiki** (refused); the create × document-delete race (explicit leg)
  with a `Barrier`, 20 fresh documents, asserting the two-winner disjunction and
  the no-dangling-home invariant.

---

## API notes for the executed layer

- **Seam.** `PortStore::open_memory(2)` / `PortStore::open_path(dir, 2)` for the
  read surface (`gnosis::facts::{list_facts_page, get_fact_view,
  parse_fact_query, project_citations, fact_effective_page}`), and
  `RelateStore` where a raw `wire_handle` path is needed (the percent-encoded
  leg). `wire_handle` is the **lib dispatcher** the bin's handlers delegate to;
  the read routes are reached through the `gnosis::facts` codecs (the same code
  the bin handlers call).
- **Create.** `PortStore::create_fact(&wiki, &document, Option<&NodeId>, key,
  value, &[(DocumentId, NodeId)], &Authorship) -> Fact` (the plain path, no
  change row, `last_seq = 0`) versus `create_fact_changed(...) -> (Fact, u64)`
  (the wire path, the change row). The change row is read with
  `changes_since(seq - 1)`; the feed cursor with `change_cursor()`.
- **Reads.** `get_fact` returns the canonical record and reads an unknown key as
  `DocumentNotFound`; `get_fact_view` translates **that one** variant to
  `FactNotFound`. `list_facts` takes `ListFactsFilter{state, page, page_size,
  document_id, cited_document_id, cited_node_id}`; `list_facts_page` adds the
  cursor/watermark.
- **Execution constraints.** Deterministic pinned seed; ≤ 100 cases/row; Σ = 325;
  stop-after-5; report `held`/`broken` + strategy id. Explicit legs are named
  `*_leg_*` and are not counted in the budget.
