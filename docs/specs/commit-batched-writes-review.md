# Commit-batched writes — gate-1 proposal review

- **Status:** GATE-1 RECORD — **APPROVE-WITH-CONDITIONS**, 2026-12-18. This record
  authorizes the *shape* and the first **internal** unit (C1+C2, no wire change);
  the wire route (C3), approvals (C4) and the rest await the decisions below.
- **Request:** allow a client to submit an ordered batch of existing mutations
  that commits **atomically**, with the validity checks run once on the
  **post-commit state**, so an otherwise-blocking action proceeds iff the batch
  makes the final state valid (e.g. rewrite a document removing a cited node and
  re-point/retire the facts in the same batch, or record an explicit approval).
- **Inputs:** the A2 adversarial report and R1/R2 (the H2 cascade vs H3 refuse
  semantics), the ER-01/ER-02 reviews, the fact lifecycle, `P-SM-3/P-SM-4`, the
  ontology §6.4 validator, the change-feed C-3 rule, the A1/A2 lock order.

## 1. Problem

Every mutation validates against the **pre-state** and commits alone. The fact
gates (`P-SM-4` on delete, H3 on rewrite) refuse `DocumentInUse` when a removed
node is a committed fact's **home** or **citation**. That is right for a single
write, but it makes legitimate **transitions** impossible atomically: a chunk
split needs the rewrite **and** a fact re-point; a delete needs the retirement;
an annotation move needs the rewrite **and** a re-assign. Sequencing cannot start,
and relaxing the gates per-write would let an interrupted sequence commit an
invalid intermediate state.

## 2. Goal / non-goals

**Goal:** an ordered, atomic batch whose validity is judged on the final state.
**Non-goals:** distributed/cross-store batches, changing the single-write gates,
cascading facts (the annotation cascade H2 stays), a second source of truth.

## 3. Semantics

1. **Atomic:** all ops commit in one relate transaction, or none.
2. **Deferred pre-state gates inside a batch:** the gates that refuse an
   intermediate state (`DocumentInUse` from the delete/rewrite fact check, the
   annotation-orphan check) are deferred; per-op structural checks (decode,
   schema, value types, key grammar, precondition shape) still run.
3. **One post-state validation pass** on the final state: every fact home exists
   and is in the fact's wiki; every citation resolves; every annotation identity
   exists (or was cascaded/re-assigned); the native constraints and reserved sets
   hold; the reference states (a `link` may be `Broken`, an `embed` `Stale`) are
   **reported**, not blocking. Any failure rolls back and names the op.
4. **Approval is explicit and recorded:** an `approve` op (caller, authorship,
   reason) marks a fact valid with the new data; it is stored/audited and never
   silently substitutes for a re-point/retire.
5. **Results:** one outcome; per-op results in order; a failure names the index
   and applies nothing.

## 4. Surface (C3, conditional)

```
POST /batch
{ payload: { operations: [ { method, args }, ... ], atomic: true, dryRun?: bool } }
→ 200 { results: [...], commitTokens: ["<seq>", ...], cursor: "<last>", valid: true }
→ 4xx/409 { failedOp: <index>, error: { code, message }, applied: false }
```

- Operations reuse the **existing codecs** (documents, facts, annotations; no
  ontology declarations/migrations in v1). Order matters; a later op may use
  explicit ids created earlier; no symbolic references in v1.
- `dryRun` runs the batch + post-state validation, then rolls back (the shell's
  preview). Limits: ≤100 ops / 1 MiB, a validation error beyond.

## 5. Tokens / feed / preconditions

Each op keeps its own `:Change` row inside the batch transaction (C-3), with its
own kind/seq; the feed emits them in order. The response returns per-op tokens
and a `cursor` (the last seq). Per-op preconditions (fact `last_seq`, document
`base_revision`) must **all** hold or the batch is `409` with nothing applied.

## 6. Concurrency / plumbing

The batch executor opens **one** transaction and calls transaction-aware variants
of each op (`*_changed` precedent), so ops share the connection. The locks are
taken **once** in the fixed order (`change_lock → fact_home_lock →
ontology_lock`), no per-op re-lock. The post-state validator runs in the same
transaction before commit. Single-writer process semantics unchanged.

## 7. Scenarios

| Scenario | Batch | Result |
| --- | --- | --- |
| Chunk split + fact re-point | `[updateDocument, updateFact(re-point)]` | post-state citation resolves → commit |
| Delete a document with homed facts | `[deleteFact, deleteDocument]` | no fact homed there → commit |
| Delete a document, keep the facts | `[deleteDocument, approveFact(reason)]` | approval makes it valid, recorded |
| Move an annotation off a removed node | `[updateDocument, assignOntologyInstance(new)]` | no orphan in the final state |
| Dangling citation, no approval | — | rollback, `failedOp` + `citation does not resolve` |
| Stale fact precondition | — | 409, nothing applied |

## 8. Units (RCA-5)

- **C1+C2 (internal, authorized):** the batch executor + transaction-aware op
  variants + the post-state validator + the gate deferral + the lock order;
  proven in-process by the split/re-point, delete/retire, annotation-move and
  rollback scenarios. No wire change.
- **C3:** `POST /batch`, the envelope/results/tokens/cursor, `dryRun`, limits,
  the route census.
- **C4:** the `approve` op (caller/authorship/reason, storage/audit, the
  post-state treatment, the authority rule).
- **C5:** the wire scenarios, rollback/no-token, concurrency/preconditions, feed
  order, auth, census.
- **C6:** the wire contract appendix, the consumer guide, the canonical
  `gnosis.md` ask, the tracker rows, the blind/PBT extension.

## 9. Risks

The validator's completeness is the crux (reuse the existing predicates); the
single-write and batch contracts must share one predicate set; approvals are
authority-bearing; relate's transaction limits/performance; the feed/token order;
`dryRun` rollback hygiene.

## 10. Open questions (user-decidable)

1. **Surface:** `POST /batch` (recommended) vs `/transactions`; array-only vs
   streaming.
2. **Approval authority/scope:** who may approve (the shell's policy over the
   transport auth + the caller/authorship, recommended), the scope (a fact/a
   citation/a home), revocation.
3. **Token model:** per-op tokens + cursor (recommended) vs one batch token.
4. **v1 op set:** documents + facts + annotations (recommended); no ontology
   declarations/migrations.
5. **`dryRun`:** v1 (recommended) or later.
6. **Limits:** ≤100 ops / 1 MiB (recommended) and whether any write route may
   appear in a batch.

## 11. Verdict

**APPROVE-WITH-CONDITIONS.** C1+C2 are the first internal unit (no wire change)
and may proceed; C3–C6 await the decisions above. The design **generalizes** the
existing gates rather than weakening them: a single write is a one-op batch with
the pre-state gates; a multi-op batch defers them and validates the final state —
one contract, one validator, atomic auditable transitions.
