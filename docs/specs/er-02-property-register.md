# ER-02 fact update/delete lifecycle — Typed Property Register (PBT gate, `R8b`)

- **Unit:** A2 `R8b` — the fact **update/delete/lifecycle** half of the property
  layer. **Surface:** `POST /graph/facts/:fact_key/update`,
  `POST /graph/facts/:fact_key/delete`, and the store methods behind them
  (`src/relate/store.rs`: `update_fact_changed`, `delete_fact`,
  `create_fact_changed`, `update_document_meta`, `delete_document`,
  `get_consistency_report`, `force_empty_citation_wikis_for_test`,
  `fail_next_commit_for_test`), plus `wire_handle` (the lib dispatcher).
- **Authority:** `docs/specs/ontology-facts-adversarial-report.md` **§3.2 items
  19 (second half), 20, 23, 28, 29, 30, 33 (update × delete)**, §2 H3/M4/L1;
  the contract is `docs/specs/er-02-fact-lifecycle-review.md` §3 (C1–C6), §4,
  §7 (decisions 1/2/3/4/5), §9 (the landed record incl. §9.4b A3's re-home);
  register rules from `docs/specs/4-3-facts-property-register.md` P-TP-1, P-SM-3,
  P-SM-4 (as amended to "cites **or homes**"); the wire shape is
  `engine-wire-contract.md` §11/§14.8/§14.9.
- **Executed layer:** `tests/props_er02.rs` (PBT-gate artifact #2).
- **Date:** 2026-12-18. **Role:** TestWriter (PBT). **Status:** artifact #1, each
  row tagged against the **current tree** (`feat/a2-pbt` at `bd86bb2` + this
  pass). The executed layer reports `held`/`broken` per row; a broken row is a
  finding, never a weakened assertion. **EXECUTED (2026-12-18): all 7 rows HELD**
  and the update × delete race leg holds — see §"Executed status".

## PBT-gate note

Deterministic pinned seed (`BASE_SEED = 0xDE1E_7E1E_1A5E_5EED`), one
`#[tokio::test]` per row, ≤ 100 generated cases/row, **Σ caps = 290 ≤ 400**,
stop-after-5, `held`/`broken` + strategy id per row. Explicit legs (the
update × delete race and the reference-marking matrix) are separate deterministic
tests outside the generated budget.

Authoring rule: `Property-id = P-<CLASS>-<N>`, `CLASS ∈ {IM, SM, TP}`, ≤ 8 rows,
ids drawn from the suite-wide sequence (no collision with `P-IM-…-54`,
`P-SM-16`, `P-TP-14`). No fail-state rows.

| Property-id | Class | Invariant | Strategy-id | Observable-as-property | Cap |
|---|---|---|---|---|---|
| `P-TP-18` | TP | **Update preserves identity, replaces content verbatim, never rewinds time.** ∀ committed `k` and ∀ accepted `update_fact(A,k,req)`: `fact_key == k` always (the key is the path, never rewritten), `document_id` is unchanged (a home **node** re-point stays inside the home document), `value` equals `req.value` verbatim, `citations` equal `req.citations` (order-preserving, duplicates deduped, **replacing** — never appending — the prior array), `updated_at >=` the prior read, and the presented `authorship` is recorded verbatim. **[GREEN]** | `er02_update_identity` | ∀ generated `(prior fact, new value, new citation set, optional new home node)`: the returned and re-read fact have `fact_key == k`, `document_id == prior.document_id`, `value == req.value`, citation vector `==` the deduped request, `updated_at >= prior.updated_at`, `authorship ==` the presented pair; an unknown key is `Err(DocumentNotFound)` and the pre-image set is unmoved. | 55 |
| `P-TP-19` | TP | **The update's token is its own `update_fact` row and its precondition is the stored `last_seq`, in one commit.** ∀ accepted update: the returned token equals the `update_fact` change row's `seq` and the feed cursor, the row names the effective home node, and `last_seq` is written in the same transaction; a presented decimal `precondition` applies **iff** it equals the fact's stored `last_seq` — a stale value is `ConflictError` with **nothing** written (fact, cursor, feed and row count unmoved); a non-decimal and the `"0"` sentinel are `ValidationError`; a forced commit failure writes nothing. **[GREEN]** | `er02_update_precondition` | ∀ update: `changes_since(token-1)` is one row, `kind == "update_fact"`, `node_ids == [effective home]`, `change_cursor() == token`; the next update under that token succeeds, under `token-1` is `Err(ConflictError)` with the pre-image, cursor and feed deep-equal; `precondition: "0"` and `"abc"` are `Err(ValidationError)`; `fail_next_commit_for_test` ⇒ `Err` with the pre-image unchanged and no new row. | 50 |
| `P-SM-21` | SM | **Delete retires the fact and writes the `delete_fact` row in one commit; a second delete is a refusal.** ∀ committed `k`: `delete_fact(A,k,pre?)}` returns the **retired** `Fact` projection and a token equal to the committed `delete_fact` row's `seq` (= feed cursor), the row is wiki-scoped with `nodeIds == [home]`, the fact is gone from both reads and a second delete is `Err(DocumentNotFound)` (the wire's `fact_not_found`) writing no row; a precondition mismatch is `ConflictError` with nothing written; a blank key is `ValidationError`. **[GREEN]** | `er02_delete_retire` | ∀ delete: the returned `(fact, seq)` has `fact.fact_key == k` and the pre-delete `value`/citations/home, `changes_since(seq-1)` is one row `kind == "delete_fact"` with `wiki_id == Some(wiki)` and `node_ids == [home]`, `get_fact` and both reads then miss `k`; the second delete is `Err(DocumentNotFound)` and `changes_since(seq)` is empty; a stale/`0`/non-decimal precondition is `Err` with the fact still present and the cursor unmoved. | 40 |
| `P-SM-22` | SM | **A reference to a retired fact is marked, kept, and reported — never silently dangling.** ∀ reference node whose target is a fact's home node: the consistency report reads `Resolved` (`Fresh` for an `Embed`) before the fact delete; after the delete it reads `BROKEN` (`Stale` for an `Embed`), the edge is **kept** in the document with its explicit state, and the report never reports the pair as both live and broken. **[GREEN]** | `er02_reference_marking` | ∀ `(EdgeKind ∈ {Link, Crosslink, Embed}, state ∈ {unset, Resolved/Fresh})`: `get_consistency_report(wiki)` yields the pair with `Resolved`/`Fresh` before and `Broken`/`Stale` after `delete_fact`, `edges_for_document` still contains the edge, and the report's state for that `(doc,node,kind,target)` is the same single value in the after-read. | 35 |
| `P-SM-23` | SM | **The P-SM-4 gate covers a fact that cites **or homes** in a document, on both the delete and the rewrite paths.** ∀ committed fact `f` citing a node of `D` **or** homed in `D`: `delete_document(D)` is `Err(DocumentInUse)` and `update_document(D, graph')` whose `graph'` drops that node is `Err(DocumentInUse)` with nothing written (document, revision, fact and edges unmoved); after `delete_fact(f)` (or re-pointing the citation with `update_fact`) the same delete/rewrite succeeds; a rewrite that **keeps** the node is allowed, and a document with no committed fact in it is deletable. **[GREEN]** | `er02_home_citation_gate` | ∀ case `(cited-only, home-only, cited+home, neither)`: the delete and the node-dropping rewrite are `Err(DocumentInUse)` exactly for the first three, with a deep-equal pre-image; after the fact delete both succeed and `get_document` is `Ok(None)`/the new revision; the keep-the-node rewrite succeeds for every case; an uncited document deletes freely. | 45 |
| `P-IM-64` | IM | **A rewrite can never leave a committed citation or home dangling without a signal.** ∀ document rewrite/deletion: if every committed fact's cited and home identities still resolve afterwards, the operation succeeded; if any would vanish, the operation is refused (`DocumentInUse`) — so the post-condition `∀ committed fact: its home document exists ∧ its home node is that document's derived/explicit home ∧ every citation `(d,n)` resolves` holds for **every** reachable post-state (refuse-or-reconcile; the landed rule is refuse). **[GREEN]** | `er02_rewrite_no_dangling` | ∀ generated rewrite (drop a random node subset, keep all, drop all) over documents that 0..n committed facts cite or home in: after the call, every committed fact's `document_id` resolves via `get_document`, its `node_id` is either the derived `fact-<key>` or a node of that document, and every citation's document+node resolve; or the call was `Err(DocumentInUse)` and the pre-image is deep-equal. | 30 |
| `P-IM-65` | IM | **A post-commit fault never makes a committed mutation indistinguishable from "nothing landed".** ∀ fact write whose commit succeeded: the token is returned and recoverable from the feed even when the **projection** read is degraded (the citation-wiki lookup seam yields `wiki_id:null`/`cross_wiki:false` on the affected citations, never a refusal and never a dropped citation); and a **forced commit failure** is the separate branch — nothing is written (no fact, no row, unmoved cursor) and the failure is a distinguishable error. **[GREEN]** | `er02_post_commit_atomicity` | ∀ create/update/delete with `force_empty_citation_wikis_for_test()`: the call is `Ok`, the token equals the committed row's seq, `changes_since(token-1)` holds the row, the fact/retired fact is readable and each citation is present with `wiki_id == null`/`cross_wiki == false` where the lookup was suppressed; with `fail_next_commit_for_test()` the call is `Err`, the fact table and feed are unmoved and the cursor is unchanged. | 35 |

**Class tally:** IM ×2, SM ×3, TP ×2 = **7 rows ≤ 8** ✔.
**Cap arithmetic:** `55 + 50 + 40 + 35 + 45 + 30 + 35 = 290 ≤ 400` ✔, every
cap ≤ 100 ✔.

---

## Executed status (2026-12-18, `tests/props_er02.rs`)

Pinned seed `0xDE1E_7E1E_1A5E_5EED`; one `#[test]` per row; stop-after-5.

| Row | Strategy-id | Cap | Executed | Status |
| --- | --- | --- | --- | --- |
| `P-TP-18` | `er02_update_identity` | 55 | 55 | **HELD** |
| `P-TP-19` | `er02_update_precondition` | 50 | 50 | **HELD** |
| `P-SM-21` | `er02_delete_retire` | 40 | 40 | **HELD** |
| `P-SM-22` | `er02_reference_marking` | 35 | 35 | **HELD** |
| `P-SM-23` | `er02_home_citation_gate` | 45 | 45 | **HELD** |
| `P-IM-64` | `er02_rewrite_no_dangling` | 30 | 30 | **HELD** |
| `P-IM-65` | `er02_post_commit_atomicity` | 35 | 35 | **HELD** |

Executed total **290 / Σ caps 290**. The update × delete race leg
(`p_er02_tp19_leg_update_delete_race`, not budgeted) holds over 10 rounds: one
winner, the loser is `ConflictError` or the gone-fact `DocumentNotFound`, and the
post-state equals the winner's.

**Engine-level failures are classified, not panicked on.** The fact write path can
fail with an engine-level `Relate` error (the forced-commit seam and a concurrent
write conflict); the layer classifies those as the landed 409 `conflict` / the
engine-unavailable class (the wire's mapping) so a refused write is observable as
a distinguishable failure rather than a test panic.

---

## Generator-coverage note (per row — boundary + adversarial shapes)

- **`P-TP-18 — er02_update_identity.`** Prior facts created with value/citation
  sets of size 1–3; the update axes are the value (same as prior, changed,
  whitespace-padded but non-blank), the citation set (identical, disjoint,
  overlapping, re-ordered) and the optional home node (absent, a different node
  of the same document). Boundary: updating to the **identical** value/citations
  (still a token and a row); updating a key immediately after its create;
  `updated_at` equality is allowed (non-decreasing, not strictly increasing).
  Adversarial: the same pair twice in the request (deduped to one, order kept);
  a re-home to another node of the same document (allowed, `document_id`
  unchanged); a re-home to a node of **another** document (refused, nothing
  written); updating a key that was never created (`DocumentNotFound`, the
  identity-preservation negative check — not a fail-state row).
- **`P-TP-19 — er02_update_precondition.`** The precondition axis: absent, the
  fact's current stored `last_seq`, `last_seq - 1`, `last_seq + 1`, `0`, and a
  non-decimal string. Boundary: the first update after create (the create's
  token is the stored `last_seq`); the second update under the first update's
  token; a create followed by an update under the **create's** token (the token
  from a different operation on the same fact still matches its `last_seq`).
  Adversarial: a stale token must not move the cursor or the feed; a stale token
  must not consume a seq; the `"0"` sentinel (the lib-only-write marker, B2's
  L1) must never satisfy a precondition; a forced failure must leave `last_seq`
  unchanged so the same token still applies afterwards.
- **`P-SM-21 — er02_delete_retire.`** Facts created (and some updated) before
  the delete; the precondition axis as above. Boundary: deleting the only fact
  of a wiki; deleting one of several; deleting immediately after create.
  Adversarial: the retired view must be the **last** projection (after an
  update, the updated value); a second delete must write no `delete_fact` row
  (feed length unmoved); a delete whose precondition is stale must leave the
  fact readable and the row count unmoved; a blank key and a key that never
  existed are both refused and write nothing.
- **`P-SM-22 — er02_reference_marking.`** The three `Link`/`Crosslink`/`Embed`
  kinds × the state axis (unset, explicitly `Resolved`/`Fresh`). Boundary: one
  reference node to the fact's home; two references from different documents;
  an `Embed` to the home. Adversarial: a reference that was already `Broken`
  before the delete; a reference to a **different** fact's home (must stay
  `Resolved`); a `Crosslink` whose target is the fact home in another wiki (the
  delete flips it too — the landed rule covers every reference kind).
- **`P-SM-23 — er02_home_citation_gate.`** Four cases (cited-only, home-only,
  cited+home, neither), each with a real graph so the rewrite has something to
  drop. Boundary: a rewrite that drops exactly the cited node; one that drops a
  **different** node (allowed); a delete and a rewrite of the same document in
  sequence. Adversarial: a **cross-wiki** citation in the fact (the gate scans
  every committed fact, cross-wiki included); a fact homed in `D` but citing
  only outside `D` (the ER-02 W4 leg); a rewrite that re-adds the same node id
  (identity survives → allowed); after the fact delete, the document delete and
  the node-dropping rewrite must both succeed, and the reverse order (delete
  first, fact second) must fail at the fact read rather than dangle.
- **`P-IM-64 — er02_rewrite_no_dangling.`** Rewrite axes: keep all nodes, drop
  one random node, drop the cited node, drop all nodes; fact axes: 0–2 committed
  facts citing 0–2 nodes, homed at the derived or an explicit node. Boundary:
  an empty rewrite (no facts) succeeds; a rewrite of a document nobody cites
  succeeds; a fact whose home is the rewritten document but whose citations are
  elsewhere. Adversarial: the post-condition is checked **after every call**,
  whichever branch was taken, so a partial write that leaves a dangling citation
  is caught even if the call returned `Ok`.
- **`P-IM-65 — er02_post_commit_atomicity.`** The two seams cross the axis: the
  projection-fault seam on each of create/update/delete; the commit-fault seam on
  the same three. Boundary: a fact whose citations are all in the same wiki
  (the degraded map empties it too — the seam suppresses **all** wikis, so the
  test asserts the documented degraded shape, not "only cross-wiki"); a fact
  with an empty projection input. Adversarial: the projection fault must never
  drop a citation and never refuse the write; the commit fault must land nothing
  and must be distinguishable (an `Err`), and the next write must succeed.

---

## API notes for the executed layer

- **Seam.** `RelateStore::open_memory(4)` for the store and `wire_handle` for the
  two action routes (the lib dispatcher the bin delegates to). `Fact` reads use
  `get_fact`; the retired response uses `project_fact`/`get_fact_view`; the
  change rows use `changes_since(seq-1)` and `change_cursor()`; the reference
  state uses `edges_for_document` + `get_consistency_report` +
  `set_reference_state`; the two fault seams are
  `fail_next_commit_for_test()` and `force_empty_citation_wikis_for_test()`.
- **Rules.** `UpdateFactRequest { value, citations, node_id? }` (A3's optional
  home re-point); non-empty and resolving citations (`ValidationError`), the key
  is immutable, `citations` replace, `updated_at = max(now, previous)`, the
  authorship is recorded verbatim; `precondition` compares to the stored
  `last_seq`, `0` is refused as the lib-only sentinel, a non-decimal is
  `ValidationError`, a mismatch is `ConflictError`; delete returns
  `(retired Fact, seq)` and a second delete is `DocumentNotFound` (the wire's
  `fact_not_found`).
- **Execution constraints.** Deterministic pinned seed; ≤ 100 cases/row; Σ = 290;
  stop-after-5; report `held`/`broken` + strategy id. Explicit legs are named
  `*_leg_*` and are not counted in the budget.
