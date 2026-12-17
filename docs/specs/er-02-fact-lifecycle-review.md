# ER-02 — the fact lifecycle: home node, update, delete (gate-1 review)

- **Status:** GATE-1 RECORD — **APPROVE-WITH-CONDITIONS**, 2026-12-17. No code is
  authorized by this file.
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

## 8. Verdict

**APPROVE-WITH-CONDITIONS.** The home node is additive; update is a projection;
delete is a genuine missing half of the lifecycle (no in-process method today),
so it carries the contract's one growth (`delete_fact`, 20 → 21). **No unit's code
is authorized by this record.**
