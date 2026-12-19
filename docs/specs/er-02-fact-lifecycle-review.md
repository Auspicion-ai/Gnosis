# ER-02 — the fact lifecycle: home node, update, delete (gate-1 review)

- **Status:** GATE-1 RECORD — **APPROVE-WITH-CONDITIONS**, 2026-12-17, whose
  units **W2–W4 are LANDED-GREEN** (see §9; the gate-1 text stands as the record).
  No unit's code was authorized by this file alone.
- **Request:** ER-02 (filed 2026-12-17): (1) a **settable home node** on
  `createFact` (P2); (2) **update** and **delete** routes (P1) with the register's
  rules and an optional `commitToken` precondition.
- **Measured tree:** `main` at `13f9fda` (ER-01 reads E1/E2 + the fact create W1;
  982/0/3).

## 1. Disposition

The request is right on both halves. The home node is a small, additive create
change; update is a projection of an existing in-process method; **delete is more
than a route: there is no `delete_fact` in `src/` at all** (measured:
`grep -rn delete_fact src/` → none), so the lifecycle's retire half needs an
in-process implementation, a route, and a new change kind. Conditions below.

## 2. Validity (measured)

| Claim | Measured |
| --- | --- |
| The home is synthetic | `create_fact` derives `node_id = format!("fact-{fact_key}")` (`src/relate/store.rs:5279`); the create args have no `node_id` |
| The home is load-bearing | `Fact` carries `document_id`+`node_id` (`src/store/mod.rs`); E1 exposes both; a synthetic home makes "the fact lives in this paragraph" unrepresentable (the downstream's `home:false`) |
| Update is lib-only | `update_fact`/`try_update_fact` (`src/relate/store.rs:5442`), `retry_on_conflict`, validates value/citations and resolves them; the key is never a parameter; `updated_at` is set to `now()`; no route |
| **Delete does not exist** | no `delete_fact`/`deleteFact` anywhere in `src/` — not even the lib surface; the document-delete gate `P-SM-4` (`docs/specs/4-3-facts-property-register.md:20`) refuses a document whose node a committed fact cites, and there is no way to retire the fact |
| The change kinds | the closed set has `update_fact` but **not** `delete_fact` (`engine-wire-contract.md` §…, the 20-token list) |
| The token | W1's create returns the change seq; the `Fact` stores no revision, so today's token cannot act as an update precondition |

## 3. Conditions

- **C1 (home node, P2).** `createFact` accepts an optional `nodeId`; when given it
  must resolve as a node **inside `documentId`** (the citation-miss
  `validation_error`), else the derived `fact-<key>` default. The lib signature
  gains the optional node; the W1 route gains the arg. The E1 read already
  projects `document_id`/`node_id`.
- **C2 (update, P1).** `POST /graph/facts/:fact_key/update` with `{caller,
  value, citations, authorship, precondition?}`; the register's rules are the
  contract: the key is the path and never rewritten, `citations` **replace** the
  array (a re-point is an overwrite, not an append), non-empty/resolving
  citations, `updated_at` non-decreasing (guard `max(now, previous)`), the
  authorship required.
- **C3 (delete, P1).** Implement the in-process `delete_fact` (the Fact row and
  its change row, one transaction), the route, and the **new `delete_fact`
  change kind** (20 → 21; a dated amendment of the closed set and the U4 spec; the
  consumer's unknown-kind tolerance covers older consumers). State the
  reference-to-the-fact semantics (see Q2).
- **C4 (precondition).** Store the fact's **last change sequence** on the Fact
  (`last_seq`, written by create/update/delete in the same transaction); the
  create/update/delete responses' `commitToken` is that value; an optional
  decimal `precondition` on update/delete compares to the stored value and a
  mismatch is **409 `conflict`**. Without the stored seq the token is not a
  precondition.
- **C5 (C-3).** Update and delete are wire mutations: each writes its `:Change`
  row inside its transaction (`update_fact` existing; `delete_fact` new), so the
  token == the row's seq == the feed cursor; a failure leaves no row.
- **C6 (lifecycle).** The delete retires the fact so `P-SM-4`'s document delete
  can proceed; a test proves the sequence (cite → doc delete refused → fact
  delete → doc delete succeeds). The home-document deletion when a fact lives in
  it but cites elsewhere is Q4.

## 4. Recommended shape

```
POST /graph/facts                     (W1; + optional "nodeId")
POST /graph/facts/:fact_key/update     (row 32) {caller, value, citations, authorship, precondition?}
POST /graph/facts/:fact_key/delete     (row 33) {caller, precondition?}
```

- Each returns the E1 FactView (update) / a deletion result (delete: the retired
  key, maybe the last FactView), `resultVersion:2`, and a decimal `commitToken`.
- Refusals reuse the existing codes: 404 `fact_not_found`/`wiki_not_found`, 400
  `validation_error` (rules), 409 `conflict` (precondition / reference refusal if
  chosen), 503 as mapped; **no new §11 code**.
- Census: routes 31 → 33, router 28 → 30, paths 27 → 29; the A2/AUTH matrices and
  the ER-01/ontology reservation cells by two appended rows; `ENGINE_ENDPOINTS`
  11; wire codes 24 (unchanged).
- The change kind set: `update_fact` unchanged; **`delete_fact` grows the set to
  21** (a dated contract amendment; the consumer tolerance already permits it).

## 5. Units

- **W2** (P2, small): the optional home node (lib + route + validation + tests).
- **W3** (P1): the update route + the stored `last_seq` + the precondition + the
  register-rule tests.
- **W4** (P1): the in-process delete + the route + the `delete_fact` kind + the
  P-SM-4 lifecycle test + the docs.
- **W5** (docs): the canonical `createFact`/`updateFact`/`deleteFact` amendment
  upstream ask, the wire appendix rows, the tracker close-out.

## 6. Risks

- **Precondition semantics:** a token that names a change row is only meaningful
  if the Fact stores its own latest seq (C4); a stale token's 409 is the guard.
- **Delete vs references:** a `reference` node whose target is the fact would
  dangle if the fact is deleted; the consistency report can mark it BROKEN, or
  the delete can refuse it (Q2). Do not silently delete a referenced fact.
- **The kind growth** is wire-visible; the closed-set amendment and the consumer
  tolerance must land together.
- **No second writer:** the routes are the engine's writer; the shell must not
  bypass them (the A1 "recorded, never arbitrated" rule).

## 7. Decisions (2026-12-17)

| # | Decision |
| --- | --- |
| 1 | **POST actions**: `/graph/facts/:fact_key/update` and `/graph/facts/:fact_key/delete` (the `/documents/:id/update` precedent). |
| 2 | **Mark broken**: deleting a fact that a reference node targets is allowed; the consistency report marks the reference BROKEN (no refusal). |
| 3 | **The stored `last_seq` precondition** (C4): the Fact carries its latest change sequence; update/delete accept an optional decimal `precondition`; a mismatch is 409 `conflict`. |
| 5 | **The retired `FactView`** is the delete response (the last projection before removal). |
| 4 | **Option A**: `delete_document(D)` refuses (`DocumentInUse`) when a committed fact's **home** is in D as well as on citations; `P-SM-4`'s text is amended to “cites **or homes**”, and the W4 fact delete is the mitigation. |

### 7.1 The home-document deletion question (4)

Today `P-SM-4` refuses `delete_document(D)` only when a committed fact **cites** a
node in D (`DocumentInUse`). A fact whose **home** is in D but whose citations are
elsewhere does not block the delete, leaving the fact with a dangling home: the
E1 list uses `MATCH (d:Doc {doc_id: f.document_id})`, so the fact silently drops
from the list while `get_fact` still returns it.

| Option | Behaviour | Pros | Cons |
| --- | --- | --- | --- |
| **A. Extend P-SM-4 to homes** (recommended) | `delete_document(D)` refuses when a committed fact's **home** is in D, as well as on citations | no dangling home can be created; the single-source-of-truth and refuse-not-cascade rules stay; the fact delete (W4) is the mitigation | broadens a landed invariant (the register's P-SM-4 text) and makes a home-only fact block the document delete |
| **B. Citations-only + a total read** | the document delete stays as-is; the fact list LEFT JOINs and reports the missing home (`null`/a marker), and the fact delete retires the orphan | no change to the delete gate; the read is total | the dangling home stays as data; the impact's home coordinate remains unresolved until someone deletes/repairs the fact |
| **C. Cascade home facts on the document delete** | deleting D deletes the facts homed in it | no orphans | cascading data loss; against the register's refuse-not-cascade philosophy |

**Recommendation: A.** It closes the dangling-home class at the same gate that
already protects citations, and the W4 fact delete is the documented way to
proceed. It costs a register-text amendment (`P-SM-4`: "cites **or homes**"), a
home-fact query in the delete gate, and the tests (a home-only fact blocks the
doc delete; delete the fact; the doc delete then succeeds). Optionally harden the
read with a LEFT JOIN for hand-edited stores, but with A the normal paths cannot
produce a dangling home.

**A2-R2 amendment (2026-12-17) — the same gate on `updateDocument`.** The A2
adversarial report's H3 found the remaining normal-path hole: a document rewrite
deletes and recreates the document's `:N`/`:Edge` rows without any fact gate, so
a committed fact could be left citing (or homed at) a node the rewrite dropped.
The chosen fix is **option A again** (`docs/pending.md`
`A2-ADVERSARIAL-FOLLOWUPS`): `update_document` refuses `DocumentInUse` (409
`doc_in_use`) **before any deletion, inside the rewrite's own transaction**, when
a committed fact's citation or home node is one the current document has and the
new graph drops. The scope mirrors the delete gate — every committed `:Fact`,
cross-wiki citations included. The fact update route re-points a citation first;
a fact whose home node would vanish is retired with the delete route (the home
cannot be re-pointed yet — A3 is future). *(A3 was future at this paragraph's
date; it is **LANDED** — see §9.4b. The sentence is kept as the dated record.)*
`P-SM-4`'s text is extended to the rewrite in the register (§4.3).

## 8. Verdict

**APPROVE-WITH-CONDITIONS.** The home node is additive; update is a projection;
delete is a genuine missing half of the lifecycle (no in-process method today),
so it carries the contract's one growth (`delete_fact`, 20 → 21). **No unit's code
is authorized by this record.**

## 9. W2–W4 landed (2026-12-17)

**Status: LANDED-GREEN.** The user's go-ahead for W2–W4's code was given; §3's
conditions C1–C6, §4's shape and §7's four decisions are the acceptance criteria
and are in force. This section is the landed shape, not a proposal: **no decision
moved.**

### 9.1 W2 — the home node (C1)

- **The lib signature.** `create_fact`/`create_fact_changed` take
  `node_id: Option<&NodeId>` **between the home `document_id` and `fact_key`**
  (the `RagStore` trait, the adapter, and the `PortStore` pass-through all move
  together; every in-process call site passes `None` for the derived default).
  `Some(n)` requires `n` to resolve **inside `document_id`**
  (`RelateStore::resolve_fact_home` → `node_exists`): an unknown node **and** a
  node of another document are the citation-miss `ValidationError` ("fact home
  node does not resolve in the home document"), and nothing is written. `None`
  keeps `fact-<fact_key>` byte-for-byte. The wiki check precedes the node
  resolution, so a ghost wiki stays the uniform `WikiNotFound` (P-SM-5).
- **The route.** `POST /graph/facts`'s `args` gain the optional camelCase
  `nodeId`; the change row's `nodeIds` names the **actual** home node (not the
  derived one). The response is unchanged in shape (the E1 FactView).
- **The read side is untouched:** E1 already projects `document_id`/`node_id`, so
  a content-chunk home round-trips through `get_fact`, the list page and both
  routes with no read change. **No `Cites` edge** and no second writer.

### 9.2 W3 — update (C2/C4/C5)

- **The route** (row 32): `POST /graph/facts/:fact_key/update`,
  `payload.method = "updateFact"`,
  `args = {caller, wikiId, value, citations:[{documentId,nodeId}], authorship, precondition?}`.
  **The one argument §4's shape needed (dated):** `wikiId` is required — the
  store's natural fact key is `(wiki_id, fact_key)` (P-SM-1/P-SM-2), so a
  key-only route could not name one fact and "the one match" would silently cross
  wikis; the sibling writes (`createFact`, `mergeFacts`) carry `wikiId` for the
  same reason. The **key is the path** and is never a body field.
- **The register's rules** are the contract, in `RelateStore::update_fact_changed`
  (one explicit transaction): `citations` **replace** the stored array; `value`
  and `citations` non-empty and every citation resolving (`validation_error`);
  the key never rewritten; `updated_at` = `max(now(), previous)` (non-decreasing);
  the presented `authorship` recorded verbatim. **The response** is the E1
  FactView, `resultVersion: 2`, and the decimal `commitToken` = the `update_fact`
  row's own `seq` = the feed cursor. The plain `update_fact` keeps its
  single-commit shape and now shares `validate_fact_update`.
- **C4 — the stored `last_seq`.** The `:Fact` row carries `last_seq` (a stored
  property; **the frozen `Fact` value type is unchanged** — no new struct field),
  written inside create/update/delete's own transaction. `create_fact_changed`
  and `update_fact_changed` store their row's predicted `seq`; the plain
  in-process paths (create, update, `merge_facts`) store the sentinel `0`, so an
  outstanding wire token can never be satisfied by a write the feed cannot show.
  The optional decimal-string `precondition` is compared **inside the
  transaction** to the stored value: a mismatch is `ConflictError` → **409
  `conflict` with nothing written** (no SET, no row, no cursor move). A
  non-decimal `precondition` is 400 `validation_error` (an unevaluable guard is
  never silently dropped).
- **C-3/C5.** The `update_fact` `:Change` row commits with the fact's SET and,
  on the wire, `token == row.seq == GET /changes?since=<prior>`'s frame cursor.
  No conflict retry runs on the changed path (the row's `seq` is predicted once
  under `change_lock`), so a write-write conflict surfaces as the landed 409
  rather than being silently re-numbered.

### 9.3 W4 — delete (C3/C5/C6) and the home gate (option A)

- **The in-process `delete_fact`.** `delete_fact(wiki_id, fact_key, precondition)`
  runs one explicit transaction: re-read the fact + its `last_seq` → the
  precondition check → mark the fact's incoming references →
  `MATCH (f:Fact …) DELETE f` → the **`delete_fact`** `:Change` row → commit. It
  returns `(retired Fact, seq)`: the **retired projection** is the response body
  (decision 5) and `seq` is the token.
- **Decision 2 — mark broken, never refuse.** A `Link`/`Crosslink` targeting the
  retired home node flips to **`Broken`** (an `Embed` to `Stale` — the archive
  propagation's own split), the source document's revision bumps, and the edge is
  **kept**; `get_consistency_report` reads the reference as `BROKEN` instead of a
  silently dangled `Resolved` (`target_is_live` also stops seeing the fact, so the
  derivation agrees for an edge with no stored state). Communities incorporating
  the retired location are marked stale after the commit (§4.4.1a), as an update
  does.
- **The route** (row 33): `POST /graph/facts/:fact_key/delete`,
  `payload.method = "deleteFact"`, `args = {caller, wikiId, precondition?}`;
  `result` = the **retired FactView**, `resultVersion: 2`, decimal `commitToken`.
  An unknown key is the E1 `fact_not_found` (the in-process `DocumentNotFound` is
  translated exactly as the read does); a second delete is therefore 404; no
  refusal carries a token.
- **The kind amendment (the contract's one growth).** `delete_fact` joins the
  closed `/changes` kind set **20 → 21** — a dated amendment of
  `docs/specs/engine-wire-contract.md` §11 (the set, its "all 20 `op` values"
  count, and a new §14.9 appendix) and of
  `docs/specs/u4-cursor-paged-reads.md` §3.6, landed in this unit as §11's
  growth clause requires. The consumer's unknown-kind tolerance covers an older
  consumer. No frame field and no §11 code row moves.
- **The home-document gate — option A (decision 4).** `delete_document(D)`'s gate
  now refuses `DocumentInUse` when a committed fact's **home** is in `D` **as
  well as** when a fact cites a node in it (one scan: `f.document_id` equality OR
  the citation prefix). `P-SM-4`'s register text is amended to "cites **or
  homes**" (dated), with the same adversarial note; the fact delete is the
  documented mitigation. **No cascade, no dangling home.**

### 9.4 Tests (one new target, 16 cells)

`tests/er02_fact_lifecycle.rs`:

1. `create_with_a_content_chunk_home_round_trips_through_both_reads` — the home
   through `get_fact`, the list and the change row's `nodeIds`; the derived
   default unchanged.
2. `a_home_node_outside_the_document_is_validation_error` — an unknown node and a
   node of another document; nothing written, cursor unmoved.
3. `wire_create_with_node_id_projects_the_home_and_names_it_on_the_row` — the
   route's `nodeId`, the row, and the un-tokened 400.
4. `update_replaces_value_and_citations_and_keeps_the_key` — verbatim replacement,
   the immutable key, non-decreasing `updated_at`, `update_fact` row, and the
   reverse filter moving from the old citation to the new.
5. `update_refusals_are_validation_errors_and_write_nothing` — empty citations,
   unresolved citation, blank value.
6. `a_stale_precondition_is_conflict_and_writes_nothing` — fresh token applies,
   stale token 409s with the fact, the cursor and the feed unmoved.
7. `a_forced_update_commit_failure_leaves_the_fact_unchanged_and_no_row` — the
   transaction evidence.
8. `wire_update_returns_the_e1_view_and_the_frame_cursor_matches_the_token` — the
   view, `resultVersion`, the frame, the 409, `fact_not_found`, the 400.
9. `delete_retires_the_fact_and_writes_the_delete_fact_row` — the retired
   projection, the `delete_fact` row (kind/wiki/`nodeIds`), the gone fact.
10. `a_delete_precondition_mismatch_and_a_forced_failure_leave_the_fact` — both
    refusals leave the fact and the row count.
11. `wire_delete_returns_the_retired_view_and_result_version_2` — the shape, the
    frame, the `fact_not_found` read and the 404 re-delete.
12. `a_referenced_fact_is_deletable_and_the_report_marks_the_reference_broken` —
    `Resolved` before, `BROKEN` after, the edge kept.
13. `a_home_only_fact_blocks_the_document_delete_until_it_is_deleted` — option A's
    lifecycle leg.
14. `a_citing_fact_still_blocks_the_document_delete` — P-SM-4's existing leg.
15. `token_less_update_and_delete_are_401` — the transport layer.
16. `live_lifecycle_create_update_delete_round_trips` — live create (with a home
    node) → update under the create's token → both reads → delete under the
    update's token → the `fact_not_found` read → the `update_fact`/`delete_fact`
    frames whose cursors equal the two tokens.

### 9.4b — A3 (B2, 2026-12-18): the home re-point

**A3 is landed on the update route** (`feat/fact-write-hardening`). `updateFact`'s
`args` gain the optional camelCase `nodeId`; `UpdateFactRequest` carries the same
optional field for the in-process path. The rule is the home-node rule, not a
document move:

- the presented node must resolve **inside the fact's existing home document**
  (and therefore its wiki). An unknown node, or a node of another document — even
  one in the same wiki — is `400 validation_error` ("fact home node does not
  resolve in the home document"), and nothing is written;
- the update stores the new `node_id` in the **same transaction** as the value/
  citations replacement, the `last_seq`, and the `update_fact` `:Change` row; the
  document (`document_id`) is **not** re-pointed (a move to another document is
  out of scope — it would be a different home, and this unit does not add one);
- the change row's `nodeIds` names the **effective home** (the new node, or the
  stored home when `nodeId` is absent), exactly as the create names its home; the
  frame's `nodeIds` therefore matches the response's `node_id`;
- the optional `precondition` still compares against the stored `last_seq` inside
  the transaction, so a stale token refuses the re-home with 409 and no write;
- propagation runs on both the old and the new location (a re-home makes embeds
  to the old location stale and embeds to the new one stale as well), inside the
  transaction.

**Tests** (`tests/a2_fact_hardening.rs`): `rehome_updates_the_home_the_change_row_
and_both_reads` (the success, both reads, the reverse filter, the row/frame, and
the stale-token refusal) and `rehome_outside_the_home_document_is_validation_
error` (unknown node and another document, lib + wire, cursor unmoved).

### 9.5 Count and census moves

| site | before | after |
| --- | --- | --- |
| `route_bijection()` rows | 31 | **33** |
| live `router()` registrations | 28 | **30** |
| distinct route paths | 27 | **29** |
| AUTH/props-AUTH non-exempt rows | 30 | **32** |
| the closed `/changes` kind set | 20 | **21** (`delete_fact`) |
| §11 wire-code rows / `code_table()` / `StoreError` variants | 24 | **24** (unmoved) |
| `ENGINE_ENDPOINTS` | 11 | **11** (unmoved) |
| A2 `OVERRIDE_ENDPOINTS` / `OverrideMethod` | 4 / 4 | **4 / 4** (unmoved) |

The moved census cells: `tests/a2_override_routes_conformance.rs` (the in-force
total and the pinned roster, the `/graph/*` set 5 → 7, the wrong-verb split
16 → 18, and `update_fact` removed from the named negatives while
`propose_candidate_fact` stays), `tests/props_a2.rs` (`IN_FORCE_ROWS` 33, the
P-IM-43 roster and the P-TP-9 census needles `31 / 17 + 14` → `33 / 17 + 16`, the
named-negative roster 12 → 11), `tests/auth_transport_conformance.rs`
(`TOTAL_ROWS` 33, `NON_EXEMPT_ROWS` 32, `ROUTER_ROUTE_CALLS` 30,
`DISTINCT_PATHS` 29, the tenth class 1 → 3, P-IM-44 60 → 64 matrix cases and its
executed 69 → 73, P-IM-48 executed 64 → 68, the `/graph/*` wrong-verb count
5 → 7), `tests/props_auth.rs` (the same totals, the caps `69/64 ⇒ 73/68`,
`Σ caps 388 ⇒ 396`, executed total `227 ⇒ 235`), the two AUTH blind sets,
`tests/gnosis_server_conformance.rs`, `tests/ontology_surface_conformance.rs`
(the appended-row roster and the 22 + 6 + 2 + 1 + 2 arithmetic),
`tests/ontology_live.rs` (30 registrations / 33 rows),
`tests/props_gnosis_server.rs` (the reconciled census: 33 rows / 29 paths / 30
registrations), and `tests/blind_p2_gnosis_server_greens.rs`. The ER-01 write
target and every other fact-bearing target move only by the mechanical
`None` home-node argument.

### 9.6 Verification

- Full suite **998 passed / 0 failed / 3 ignored** on 67 result lines (was
  **982 / 0 / 3** on 66; the delta is the **16** new lifecycle cells in one new
  target), `CARGO_BUILD_JOBS=2`, `--test-threads=1`, `debug = 1`.
- Moved targets (`scripts/test-relate.sh`'s 16): **304 / 0 / 1**, unchanged.
- `cargo build`, `cargo clippy --all-targets`, `cargo fmt --check`: green.
- The transaction evidence is asserted both ways: a forced commit failure leaves
  no row and no fact change for the update **and** the delete, and the
  precondition's 409 writes nothing.
- No leftover process: the live cells' `ServerGuard` kills and waits its child on
  drop.

### 9.7 What remains

***(C4 cross-reference, 2026-12-19 — `docs/specs/commit-batched-writes-review.md`
§12 decision 2.)*** A fiat approval (`approveFact`, a **batch** op only — no
route) materializes an **attestation document** in the fact's wiki and re-points
the fact's invalidated home (or one named citation) to its content node. The
fact **read** gains the additive `attestation: {document_id, node_id, reason,
authorship, at}` block for a coordinate that is an attestation; the single-write
fact mutation responses keep their byte-frozen E1 body (no fallible post-commit
read is added — the M4 rule), and the fact value type gains no field (A1's
prohibition stands). A later re-point supersedes the attestation; there is no
revocation op, and a fiat approval never satisfies a future `should have`
requirement (§12.2). Nothing in §9.1–§9.6's lifecycle contract moves.

- **The canonical ask** (`createFact(nodeId)`, `updateFact`, `deleteFact`, the
  precondition, the kind, the home gate) is filed upstream in
  `docs/HANDOFF.md`; the engine's half is landed.
- **`proposeCandidateFact` stays lib-only** and writes no change row; the other
  fact methods are unchanged.
- **E3 stays parked** on its trigger: the derived `Cites` edge and/or fact change
  rows for the remaining plain mutations — unchanged by this unit (which adds no
  `Cites` edge, no cascade and no second writer).
- **Unchanged residuals:** `ER-01-WATERMARK-CHURN`, the E1 read semantics
  (byte-unchanged beyond the documented home), no `/changes` schema change beyond
  the one dated kind, and the plain in-process paths' `last_seq = 0` sentinel
  (documented in §9.2).
