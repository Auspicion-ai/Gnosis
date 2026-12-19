# Commit-batched writes — gate-1 proposal review

- **Status:** GATE-1 RECORD — **APPROVE-WITH-CONDITIONS**, 2026-12-18. This record
  authorizes the *shape* and the first **internal** unit (C1+C2, no wire change);
  the wire route (C3), approvals (C4) and the rest await the decisions below.
  **IN FORCE (2026-12-19): C1–C6 are ALL LANDED AND MERGED into `main`** (PR #14,
  merge commit `c25b51a`; branch tip `bfeada7`) — the gate-1 sentence and each
  unit's "Not here" tail are the dated records; the landed entries below and the
  C6 DONE row are the live state.
- **Update (2026-12-19): MERGED.** PR **#14** merged `feat/batched-writes` (tip
  `bfeada7` — C6b, Rule A and the sweep script included) into `main` as merge
  commit `c25b51a`. Every branch-only / "nothing pushed" phrase in this record
  and in the C1–C6 DONE rows is now **history**, not live state.
- **Update (2026-12-18): C1+C2 ARE LANDED** (branch `feat/batched-writes`, off
  the merged A2 `main` `1d79ee3`; the gate-1 record `d9ebbcc` + the C1–C2 commit).
  No wire route, wire byte, approval, `dryRun`, limit or single-write behavior
  changed. See §8's C1+C2 entry for the landed shape, tests and totals.
- **Update (2026-12-19): C3 IS LANDED** (same branch; the decisions in §12 are
  in force). `POST /batch` (row 34) with the seven-op allowlist, the per-op
  tokens/cursor, `dryRun`, the 100-op/1 MiB limits and the census move. No
  approval op (C4), no ontology declaration/migration op, no single-write route
  or byte changed. See §8's C3 entry and `engine-wire-contract.md` §14.10.
- **Update (2026-12-19): C5 IS LANDED** (same branch). The wire/live battery for
  the batch surface: same-fact concurrency (one winner, the rest `409`), journal
  gap-freeness under concurrent writers, no false conflicts across facts,
  rollback naming + no seq consumption, feed order (including inside an
  `approveFact`), auth, cross-wiki citations and the approval's `wikiId` binding,
  the limits/shapes, `dryRun` under load, and one scripted live scenario
  (approval → chained supersession). Ten cells in `tests/batched_writes.rs`
  (target **39 ⇒ 49**); **no route, auth, allowlist or wire byte moved**. One
  **contract question** was surfaced and **not decided**: an empty
  `operations` array — see §8's C5 entry.
- **Update (2026-12-19): C4 IS LANDED** (same branch). `approveFact` joins the
  batch allowlist as its **eighth** method — the fiat approval of §12 decision 2:
  it materializes a real **attestation document** in the fact's wiki and
  re-points the invalidated home (or one named citation) to its content node, so
  the fact has a valid, auditable coordinate. The fact read exposes the block
  additively; the engine records the caller/authorship and enforces no policy;
  a later re-point/approval supersedes it. **No approval route, no
  `revokeApproval`, no `should have` layer** (the future flag stays a flag — a
  fiat approval is a weak basis, §12.2). See §8's C4 entry and
  `engine-wire-contract.md` §14.10's amended clauses.
- **Update (2026-12-19): C6 IS LANDED** (same branch, `ae37ec2` + the close-out
  commit). The **standalone consumer guide** is `docs/consumer-batch-guide.md`;
  the **canonical-contract ask** is `docs/specs/gnosis-batch-surface-ask.md`
  (the copied `gnosis.md` is **not** edited); the **blind set**
  `tests/blind_batch_greens.rs` is **27/27 green**; the **executed property
  layer** `tests/props_batch.rs` is **`P-BW-1`…`P-BW-5`** at caps
  **20/20/16/12/10 = Σ 78**, seed `0x0A17_0A17_0A17_5EED`, 14.87 s serial.
  Full suite **1152 / 0 / 3 ⇒ 1184 / 0 / 3** (+32; 76 result lines = 75
  binaries + doctest); moved **304 / 0 / 1** unchanged; no `src/` byte changed.
  The blind writer's ambiguity list is reconciled in §8's C6 entry (four
  settled by clause, three open, one documented non-defect). The **empty
  `operations`** question is **not decided**: it is an **open user decision**,
  recorded here in §12.3, in `docs/pending.md` (first) and in the guide. See §8's
  C6 entry.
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

- **C1+C2 (internal, authorized) — LANDED 2026-12-18.** The batch executor, the
  transaction-aware op variants, the gate deferral, the fixed lock order and the
  post-state validator. **No wire change** (C3 owns the route, the envelope, the
  tokens/cursor surface, `dryRun` and the limits; C4 the approval op).
  **Shape:** `RelateStore::apply_batch(&[BatchOp]) -> Result<Vec<BatchOutcome>,
  BatchError>`. v1 ops: `CreateDocument`, `UpdateDocument`, `DeleteDocument`,
  `CreateFact`, `UpdateFact`, `DeleteFact`, `AssignOntologyInstance` (typed args
  mirroring the existing request surfaces; no declarations/migrations). Each op
  delegates to a `*_tx` variant that runs on the **shared** connection and does
  not lock or commit (`create_document_tx`, `update_document_tx`,
  `delete_document_tx`, `create_fact_tx`, `update_fact_tx`, `delete_fact_tx`,
  `assign_ontology_instance_tx`); the public single-write methods keep their
  locks, transactions, gates and post-commit side effects, now delegating to
  those same bodies. The executor takes `change_lock → fact_home_lock →
  ontology_lock` **once** (fixed order, no nesting), opens **one** relate
  transaction, and writes each op's `:Change` row (where the op has one today)
  in that transaction with a contiguous journal sequence; the outcomes carry
  each row's own `seq` (`0` for `assignOntologyInstance`, whose single-write
  token is a relate bookmark, not a journal entry — the wire token model is
  C3's). **Deferral:** inside a batch the delete/rewrite `DocumentInUse` fact
  scans are skipped for intermediate states (the annotation cascade/prune still
  runs); per-op structural checks (decode/title/graph shape, key/value,
  citations, base revision and precondition shape, the identity existence check)
  still run and roll back naming the op index. **C2:** one post-state pass on the
  final transaction state — every fact's home document exists and its wiki
  matches; a presented home node resolves (the derived `fact-<key>` synthetic
  location stays legal); every citation resolves (the L9 predicate reused); the
  §6.4 annotation scan runs on the open transaction (its one identity predicate,
  reused). Native constraints/reserved sets are relate's apply-time enforcement;
  reference states are reported, never blocking. A violation rolls back and
  names the op/invariant. **Tests:** the new target `tests/batched_writes.rs`
  (7 cells — the §7 split/re-point, delete/retire, annotation move, dangling
  citation rollback, stale precondition, single-write gates, structural
  failure), plus the source lock census (`a2_residual_cleanup.rs`) gained
  `apply_batch` as a member and the pre-existing `a2_fact_hardening.rs`
  concurrency cell's `keep_home` expectation was corrected to the derived
  `fact-license` home (the test was latently flaky: a `None` home keeps the
  derived location). **Totals:** full suite **1110 / 0 / 3** (baseline
  **1103 / 0 / 3** + the 7 new cells); moved targets **304 / 0 / 1** unchanged;
  `cargo build` clean · `cargo clippy --all-targets` 0 warnings · `cargo fmt
  --check` exit 0. **Not here:** C3–C6.
- **C3 — LANDED 2026-12-19.** `POST /batch` (a new row appended after the last;
  never interleaved), the envelope/results/tokens/cursor, `dryRun`, the
  100-op/1 MiB limits and the route census. **Shape:** the route row 34
  (`route_bijection()` 33 ⇒ 34; the live `router()` 30 ⇒ 31 registrations), the
  wire module `src/wire/batch.rs` (`decode_batch_request`, the seven-method
  allowlist `BATCH_METHODS`, `MAX_BATCH_OPERATIONS = 100`,
  `MAX_BATCH_BODY_BYTES = 1 MiB`, the two success renderings and the failure
  body), the bin's `batch_handler` and the lib dispatcher's `/batch` arm.
  **Decode:** the outer envelope is the landed F2/CRUD seam; each op is decoded
  by **its single-write decoder** through a synthesized envelope (the CRUD
  codec for the three document ops, the fact decoders for the three fact ops,
  the ontology instance decoder for the annotation op). `atomic:false` is a
  400 `validation_error`; an unknown/disallowed method (including every C4
  approval and every ontology declaration) is a 400 at that op's index;
  `updateFact`/`deleteFact` take the path-borne fact key from `args.factKey`.
  **Store:** `RelateStore::validate_batch` is the `dryRun` mode of the same
  executor (`apply_batch_mode(ops, dry_run)`): the one lock order, every op,
  the C2 post-state pass, then **rollback** — no commit, no trim, no
  bookmark/epoch/floor move and no post-commit side effect. The committed path
  is byte-for-byte C1's. **Response:** `{results, commitTokens, cursor, valid}`
  where `results[i]` is the single-write body, `commitTokens[i]` is the op's
  `:Change` seq (`"0"` for the row-less assign) and `cursor` is the last row's
  seq (the prior cursor when no row was written); `dryRun` returns
  `{valid, results}` with no token/cursor; a refusal is
  `{failedOp, error:{code,message}, applied:false}` at the §11 status and
  carries **no token**. **Tests:** the C3 half of `tests/batched_writes.rs`
  (10 new cells over the spawned server — split/re-point, delete/retire,
  annotation move, dangling-citation rollback with the op index and an empty
  feed, the valid/invalid `dryRun` with no state change, the limits/allowlist,
  a stale precondition's 409 at its op, the token-less 401, the feed's
  frames/cursors and the route census). **Census:** `ENGINE_ENDPOINTS` **11**
  and the wire-code table **24** unmoved; the AUTH/A2 matrices and the
  reservation/live row counts move with the 34th row. **Not here:** C4's
  approvals.
- **C4 — LANDED 2026-12-19.** The `approveFact` batch op — the **fiat
  approval** of §12 decision 2. **Shape:** appending the **eighth** method to
  the batch allowlist (no route; `route_bijection()` stays **34**, live
  `router()` **31**, `ENGINE_ENDPOINTS` **11**, the §11 code table **24**, the
  closed `kind` set **21** — the op reuses `create_document` and `update_fact`,
  no new `kind`). Args:
  `{ caller, wikiId, factKey, reason, authorship, replaces? }` where `replaces`
  is absent/`null`/`"home"` (the **default**: the fact's home, plus every
  citation that no longer resolves at the op's point in the batch) or
  `{citation: {documentId, nodeId}}` (one named citation; the home stays).
  `caller` and `authorship` are required (a missing/ill-formed one is 400
  `invalid_envelope`, the fact family's rule), `reason` must be non-empty (400
  `validation_error`) and the named coordinate must be **invalid at that op's
  point** (a still-resolving home/citation is 400 `validation_error`: a fiat
  attestation is for an invalidated coordinate, never a silent substitute for a
  real re-point/retire — §3 item 4). **What it writes, in the batch transaction:**
  (1) the **attestation document** — a real `:Doc` in the fact's wiki, title
  `Attestation: <factKey> - <reason>` (≤200 chars on a character boundary), tags
  `attestation` + `operator-assertion`, `author` = the `caller`, and a minimal
  valid graph (one content node `attestation` whose value is the reason, one
  `doc-head`, one `doc-end`) — with its `create_document` row; (2) the fact's
  `update_fact` row and SET: the value is unchanged, the coordinate is the
  attestation's `(documentId, nodeId)`, the citations are re-pointed, and
  `updated_at`/`last_seq`/`auth_source`/`auth_authority` follow the update
  rules (the non-decreasing `updated_at`, the row's own seq, the approval's
  authorship). Two rows per op, mirroring §12.1; the op's wire token
  (`commitTokens[i]`) is the **fact row's** seq (the row a chained precondition
  uses) and the attestation's `create_document` row keeps its own. **The record
  and the read:** the attestation document + node are the record (the engine
  adds no fact field — `Fact` keeps A1's prohibition); the fact read
  (`GET /wikis/:id/facts[...]`) projects an additive
  `attestation: {document_id, node_id, reason, authorship, at}` block derived
  from that document/node (the node's value = the reason, the doc's
  `created_at` = `at`, the fact's recorded authorship = `authorship`), present
  iff the fact's current home or citation is an attestation coordinate — its
  presence is the operator-assertion marker, never a silently healthy fact. The
  batch's `results[i]` for `approveFact` is the same E1 view carrying the block.
  **Authority:** the engine records the `caller` (the document's `author`) and
  the `authorship` (the fact row); it performs **no policy check** — who may
  approve is the shell's rule (A1). **Supersession (no revocation op):** a later
  `updateFact`/approval that replaces the fact's home/citation coordinate
  supersedes the attestation — the read's block then names the new coordinate (or
  disappears) and the superseded attestation document remains as the audit
  record; `revokeApproval` stays deferred (§12 decision 2). **Not a waiver, and
  not a `should have`:** the post-state validator sees a resolved coordinate, so
  the fact is valid; the future `should have` flag (§12.2) is **not
  implemented** and an approval must not satisfy it — the fact stays
  conceptually pending the stronger basis. **Tests:** the C4 half of
  `tests/batched_writes.rs` (9 cells: `[updateDocument` removing the cited node,
  `approveFact(citation)]` with the doc/title/tags/author/node/block/rows; the
  `home` form after `[deleteDocument, approveFact]`; supersession by a later real
  re-point; the dry run approving nothing; the recorded authority + the
  live-coordinate/blank-reason refusals; over HTTP the materialized attestation +
  read exposure + tokens/feed, the deleted-home form, the dry run/refusal set,
  and the allowlist admitting `approveFact` while `declareOntologyType` stays
  out; plus the §12.2 doc assertion). **Census:** the batch allowlist 7 ⇒ **8**;
  `route_bijection()` **34**, `router()` **31**, distinct paths **30**,
  `ENGINE_ENDPOINTS` **11**, code table **24**, `StoreError` variants **24** and
  the closed `kind` set **21** all unmoved. **Totals:** full suite
  **1119 / 0 / 3 ⇒ 1128 / 0 / 3** (+9); moved targets **304 / 0 / 1** unchanged;
  `cargo build` clean · `cargo clippy --all-targets` 0 warnings · `cargo fmt
  --check` exit 0. **Not here:** C5 (the wire/live battery) and C6 (the
  standalone consumer guide, the canonical `gnosis.md` ask, the blind/PBT
  extension).
- **C4b — the adversarial-fix pass (LANDED 2026-12-19).** The reviewer's **H1
  (blocking)** is cleared by **binding**, not by a tag: `approveFact` is the only
  writer of `attests_wiki` + `attests_fact` (and the M2/M3 audit fields) on the
  attestation `:Doc`, and the read's `attestation_of` matches **this fact's**
  `(wiki, fact_key)`; a user-created document carrying the `attestation` tag and
  a fact citing another fact's attested coordinate are both inert. **M1:**
  preconditions compare against the fact's **pre-batch** `last_seq` (snapshotted
  once before the first op); a fact created earlier in the same batch has no
  pre-batch snapshot, so a precondition naming it is a conflict. **M2:** the
  block's `authorship`/`caller` are the stored approval values, never the live
  fact row's. **M3:** the replaced `{document_id, node_id}`, the replaced row's
  prior `auth_source`/`auth_authority` and the reason are stored on the record,
  and `replaced` is exposed additively. **M4:** a post-commit effect failure
  reports the **emitting op** (`failedOp == 1` for the second of two ops), never
  the flattened effect index. **L4** the document is born at revision 0 (no
  `update_document` row); **L6** a citation-form approval does not stale the
  home; **L7** dry-run tokens are zero; **L8** the preview body equals the
  committed body; **L10** mixed/extra-key `replaces` shapes are 400; **L11**
  the `create_document` feed row's empty `node_ids` is not correlatable (use the
  block's `document_id`); **L13** the document lookup is always-on on the frozen
  read surface; **L5** attestation documents are ordinary deletable documents.
  **Tests:** the C4b cells of `tests/batched_writes.rs` (target 25 ⇒ **39**):
  the four-step forgery, the cross-fact citation, the legitimate block,
  `[approveFact, updateFact(precondition: t0)]` (and the created-in-batch
  conflict), the stored-authorship read, the two-citation projection rule, the
  replaced pair after both approval forms, the post-commit op index, the dry-run
  zero tokens/preview body, the strict `replaces` shapes, the live/foreign
  citation refusals, the home-form mixed-citation branch, and the multi-byte
  title cap. No census row moved (allowlist stays 8; route 34, router 31, paths
  30, AUTH 33, `ENGINE_ENDPOINTS` 11, code table 24, `StoreError` 24, kinds 21).
  **Totals:** see the DONE row in `docs/next-steps.md`.
- **C4 (pre-landing scope, kept as the dated record):** the `approve` op
  (caller/authorship/reason, storage/audit, the post-state treatment, the
  authority rule) — superseded in fact by the landed entry above.
- **C5 — LANDED 2026-12-19.** The **wire/live battery** for the batch surface:
  concurrency and journal integrity, rollback naming, feed order, auth,
  cross-wiki behaviour, the limits/shapes, `dryRun` under load and one scripted
  live scenario. **Shape:** ten cells appended to the existing wire target
  `tests/batched_writes.rs` (target **39 ⇒ 49**) against the spawned
  `gnosis-server` — the process-spawning fixtures are reused, so no second
  integration target was created. **(1) Same-fact concurrency:** eight
  concurrent `/batch` callers present the **same** fact precondition; exactly one
  commits, the other seven are `409 conflict` (none `500`), the final fact value
  is the winner's, and the winner's token chains into a later serialized commit.
  **(2) Journal integrity:** a concurrent round of eight distinct-fact writers
  yields eight distinct `commitTokens`; `GET /changes?since=<before>` is
  strictly increasing and gap-free (`before+1 … before+8`), each row once, every
  caller token present, and each one-op batch's `cursor` equals the row it wrote.
  **(3) No false conflicts:** two concurrent batches updating two different facts
  of the same wiki both commit. **(4) Rollback naming + cleanliness:** a 3-op
  batch failing at index 2 (a citation to a missing node) returns
  `failedOp: 2` / `400 validation_error`, applies nothing, appends no row, and
  the next successful batch reuses `before+1…` (no seq consumption).
  **(5) Feed order:** a `[createDocument, updateDocument, approveFact]` batch is
  framed in op order, and inside the approval `create_document` precedes
  `update_fact`; the approval's token is the fact row's seq (clause 4).
  **(6) Auth:** a missing token and a wrong token are both `401
  unauthenticated`, write no row and consume no seq; the model is the single
  bearer token — a batch op is **not** per-wiki scoped (the same token writes a
  second wiki, and a document op naming an unknown wiki is `404
  wiki_not_found`; there is no per-wiki auth gate), which the contract does not
  claim otherwise. **(7) Cross-wiki:** a fact in wiki A
  citing a wiki-B node commits and the read marks `wiki_id`/`cross_wiki` (the
  batch post-state validator accepts the same); an `approveFact` naming wiki B
  for a fact that lives in A is a fact-lookup miss — `404 not_found` (the
  C4-pinned code), nothing applied, no attestation document in B.
  **(8) Limits/shapes:** 101 ops and a >1 MiB body are request-level
  `400 validation_error`s; an unknown method and an array `args` are
  `400 invalid_envelope` at the op index; none consumes a journal seq.
  **(9) `dryRun` under load:** a concurrent real batch and `dryRun` both return
  200 within the bound, only the real row lands, the preview carries no
  token/cursor, and a subsequent chained write succeeds. **(10) Live scenario:**
  boot the real server, seed wiki/document/fact, run
  `[updateDocument(removing the cited node), approveFact]`, assert the read's
  attestation block + re-pointed coordinate, then chain the approval's token
  into `updateFact`; the block disappears and the attestation document survives.
  **Red evidence (mutation pass).** The first-run red set was **empty** — the
  cells characterize already-landed C1–C4b behaviour — so the battery was
  mutation-tested before being trusted. Five small **temporary** `src/`
  mutations, each run against only its cell and then reverted (`git diff --stat
  -- src/` empty): **(1)** remove the batch's change/fact-home/ontology locks →
  still green: relate's in-memory engine serializes the transactions underneath,
  so the adapter locks are not the only exclusion point; the **precondition
  conflict rule itself** was then disabled (`if false && …`) and the cell went
  red (`exactly one contender commits: 8 vs 1`); **(2)** advance the persisted
  journal epoch on the per-op rollback path → cell 4 red (`the failed batch
  consumed no journal seq: ["5","6"] vs ["4","5"]`); **(3)** swap the two effect
  kinds in `approveFact` → cell 5 red (`create_document precedes update_fact:
  [(…,update_fact),(…,create_document)] vs [(…,create_document),(…,update_fact)]`);
  **(4)** exempt `/batch` from the bearer layer → cell 6 red (`a token-less
  batch is refused: 200 vs 401`); **(5)** make `dryRun` commit its transaction
  and advance the epoch → cell 9 red (two feed rows where one was expected).
  Every mutation was reverted and the target re-ran **49 / 0 / 0**. The
  mutations are not landed and **no production defect surfaced** (no `src/`
  change in the commit). **Contract question (not decided):** the
  brief asked for `[]` (`operations: []`) to be **refused**, but §14.10 clause 1
  defines `operations` as an array and clause 6 bounds it **above** at 100; no
  clause requires a minimum. The landed route answers it as a `200` no-op
  (`results:[]`, `commitTokens:[]`, `cursor` = prior). The cell pins that
  contract-conforming behaviour and the C5 report records the refusal
  expectation as an **open contract question** for the user — it was not
  silently added to the wire. **C6 (2026-12-19) does not decide it either:**
  §12.3 records both candidate rules and their costs, and the guide says not to
  send an empty batch. **Totals:** full suite **1142 / 0 / 3 ⇒ 1152 / 0 /
  3** (+10; 74 result lines — 73 binaries + the doctest run, serial on the 7 GiB
  box with `CARGO_BUILD_JOBS=1`); moved targets (`scripts/test-relate.sh`, 16)
  **304 / 0 / 1** unchanged; `cargo build` clean · `cargo clippy --all-targets`
  **0 new warnings** (only the pre-existing `blind_ontology_facts_greens`
  dead-code warnings) · `cargo fmt --check` exit 0. **Census:** unmoved —
  `route_bijection()` 34, live `router()` 31, distinct paths 30, non-exempt AUTH
  rows 33, `ENGINE_ENDPOINTS` 11, the §11 code table 24, `StoreError` 24, the
  closed `kind` set 21 and `BATCH_METHODS` 8. **Not here:** C6 (the standalone
  consumer guide, the canonical `gnosis.md` ask, the blind/PBT extension).
- **C6 — LANDED 2026-12-19.** The **close-out**: the standalone consumer guide
  (`docs/consumer-batch-guide.md`), the canonical-contract ask
  (`docs/specs/gnosis-batch-surface-ask.md`; `gnosis.md` not edited), the blind
  set and the executed property layer, and the tracker/spec reconciliation.
  **Blind:** `tests/blind_batch_greens.rs` — **27 cells `bb01`–`bb27`, all
  green**, authored from the contract alone (the test file's header records the
  sources and the empty-`operations` non-decision). **PBT:**
  `tests/props_batch.rs` — `P-BW-1` atomicity (20), `P-BW-2` token monotonicity
  (20), `P-BW-3` dry-run equivalence (16), `P-BW-4` precondition symmetry (12),
  `P-BW-5` rollback idempotence (10); **Σ caps = 78 ≤ 400**, 5 rows executed,
  seed `0x0A17_0A17_0A17_5EED`, 14.87 s serial. The batch layer's **Σ 78 is its
  own per-unit layer and does not join the five-unit `1592` binary ledger**
  (`400 + 400 + 127 + 355 + 310`; a binary total is a sum of per-unit layers,
  so this unit owes no `1592` cell). **Census:** the `P-TP-9` probe
  (`tests/props_a2.rs`) registers `blind_batch_greens.rs` in `EXCLUDED` by name
  (the post-`A2` file contributes one class-1 site, `rows.len() == 34`), so the
  pinned **`11 = 4 + 7`** stands (unregistered: `12 = 5 + 7`); `props_batch.rs`
  contributes no census site. **Totals:** full suite **1152 / 0 / 3 ⇒ 1184 / 0 /
  3** (+32 = 27 + 5; **76 result lines = 75 binaries + doctest**); moved
  **304 / 0 / 1** unchanged; `batched_writes` **49** cells unchanged; build
  clean · clippy no new warnings · fmt exit 0. One lint-only edit in the new
  property target (an unnecessary `as u64` cast removed; no assertion, cap,
  seed or case count moved). **No `src/` change; no route, op, revocation,
  should-have layer or single-write byte moved.**
  **Ambiguity reconciliation (the blind writer's list).** **(a)** empty
  `operations` — **open user decision** (§12.3; `bb13` accepts 200 or 400;
  guide: do not send one). **(b)** a missing `reason` — the landed answer is
  400 `invalid_envelope` (the required-arg decode rule); a **blank** reason is
  400 `validation_error` (clause 8); the contract does not name the absent case
  (open wording). **(c)** request-level refusals are the bare `{code,message}`
  shape with no `failedOp`/`applied`, while op-level failures are op-indexed —
  real, stated in the guide, and open as contract wording (clause 5 pins only
  the op-level shape). **(d)** a malformed op object is 400
  `invalid_envelope` at its index (clause 1; `bb19`). **(e)** preview equality is
  over op effects with `updated_at`/`created_at`/`at` stripped (clause 6 +
  C4b/L8; `bb11`, `P-BW-3`). **(f)** the block's exact keys are the seven of
  clause 8 / ER-01 §14 (`bb23`). **(g)** `at` is the attestation document's
  `created_at` (ER-01 §14; `bb23`). **(h)** the fact-read routes are **bin-level
  by design** — the lib dispatcher is a test seam and the bin serves the two
  routes (documented in `ontology-facts-blind-report.md` §2); not a defect, no
  `defects.md` row. **Open decisions:** §12.3 (empty `operations`, first), the
  absent-`reason` code and the failure-shape asymmetry (wording), and the
  canonical ask's local-copy choice (user).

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

## 12. Decisions (2026-12-19)

| # | Decision |
| --- | --- |
| 1 | **`POST /batch`, array-only** (`payload.operations`, `atomic`, `dryRun?`). |
| 2 | **Approvals as recommended, with the fiat semantics**: an approval is not a waiver flag. When a fact's home/citation is invalidated, the `approveFact` operation **materializes a new relevant document** (an attestation record carrying the caller, authorship, reason, timestamp, and the waived invariants) and the fact's home or the unresolved citation is **re-pointed to that new relevant document/node**, so the fact has a valid, auditable coordinate — "the operator asserts the fact by fiat." The post-state validator treats that coordinate as resolved; the read exposes the attestation; the consistency surface can still name it as an operator assertion. The engine records, the shell enforces who may approve (the A1 rule); a later re-point supersedes the attestation; a `revokeApproval` is deferred unless the shell needs it. ***(C4 LANDED 2026-12-19; C4b HARDENED 2026-12-19 — the shape, as built and bound: args `{caller, wikiId, factKey, reason, authorship, replaces?}` on the batch allowlist (no route); `replaces` = `"home"` (default) or exactly `{citation: {documentId, nodeId}}` (mixed/extra-key shapes are 400, L10); the attestation document is a real `:Doc` (title `Attestation: <factKey> - <reason>` capped on characters, cosmetic tags `attestation`/`operator-assertion`, `author` = caller, one content node `attestation` holding the reason, a valid doc-head/doc-end graph) created in the fact's wiki with a `create_document` row — **born at revision 0**, its graph being the creation's own content (no `update_document` row; L4) — and the fact takes its `update_fact` row (the approve op's wire token is the fact row's seq). The named coordinate must be invalid at that op's point (400 otherwise); a pair that is not one of the fact's citations is the same refusal. **H1 — the record is bound, not tagged:** only `approveFact` writes `attests_wiki` + `attests_fact` (and `attests_caller`, `attests_authorship_*`, `attests_replaced_*`, `attests_prior_*`, `attests_reason`) on the document, and the read matches **this fact's** `(wiki, fact_key)`; a caller-supplied `attestation` tag and another fact's attested coordinate are both inert (the four-step forgery reads no block). The read projects `attestation: {document_id, node_id, reason, authorship, caller, at, replaced}`; `authorship`/`caller` are the **stored approval** values (M2 — a later `updateFact` moves the fact row, never the block), and `replaced` is the old `{document_id, node_id}` (M3). **M1:** a precondition compares against the fact's **pre-batch** `last_seq` (snapshotted once before the first op), so `[approveFact, updateFact(precondition: t0)]` applies; a fact created earlier in the same batch has no pre-batch snapshot and a precondition naming it is a conflict. The engine records, never arbitrates. Supersession: a later re-point/approval replaces the coordinate (the read's block follows the new coordinate; the old attestation document stays as the audit record) — **no** revocation op. **The "waived invariants" are now recorded, not implicit:** the attestation document stores the replaced `{document_id, node_id}`, the replaced row's prior `auth_source`/`auth_authority` and the `reason` (M3), so the old pair stays recoverable after `[deleteDocument, approveFact(home)]` and after the citation form. **L5:** the attestation document is an ordinary **deletable** document — a delete can destroy a superseded audit record; the engine offers no retention guarantee, and a consumer that needs the record must copy it. **L7:** a `dryRun` preview's outcomes carry zero tokens; **L8:** the preview body equals the committed body (a re-pointed citation's wiki is never `null`). The validator only ever sees a resolved state.)*** |
| 4 | **v1 operations: documents + facts + annotations**; no ontology declarations/migrations; an explicit allowlist (no arbitrary routes). |
| 5 | **`dryRun` in v1** (locks + post-state validation, then rollback; a `valid`/blocker response). |
| 6 | **Limits ≤100 ops / 1 MiB**; per-op preconditions; no nested batches; the explicit op allowlist. |
| 3 | **Per-op tokens + cursor** (elaborated in §12.1; the model is the recommendation and is the C3 token contract unless the user changes it). |

**Decision 2 record (C4b).** An approval's audit record is the attestation
document's stored fields, not an inference from a tag: the binding
(`attests_wiki`, `attests_fact`), the approval's own caller/authorship, the
replaced coordinate, the replaced row's prior provenance and the reason are all
written at approval time. The read reports those stored values (so a later write
cannot rewrite the approver), matches only this fact's coordinate, and exposes
the old pair additively as `replaced`. The record is an ordinary deletable
document (subject to the same `DocumentInUse` gate while it is a live fact
coordinate): deleting a superseded record deletes the audit trail, which the
consumer guide states.

### 12.1 Token use (decision 3 elaboration)

- **What a token is.** The decimal `commitToken` of an operation is that operation's
  `:Change` row's journal **sequence** (the C-3 identity: token == row seq == the
  change feed's cursor). The batch returns `commitTokens[i]` per operation and a
  `cursor` = the last row's seq (the batch's high-water mark). An operation that
  writes no row (`assignOntologyInstance`) returns **`0`** ("no feed row"), and a
  batch with only row-less operations leaves the `cursor` at the prior value.
- **Feed resume.** `GET /changes?since=<cursor>` resumes after the batch; each
  operation's row appears as its own `change` frame with its own cursor. A cursor
  below the 256-row retained floor is the usual `resync_required`.
- **Optimistic preconditions.** A later single write or batch passes
  `precondition = <the fact's last_seq>` (fact update/delete) or `base_revision`
  (document). The token returned by an earlier create/re-point **is** that fact's
  `last_seq`, so a consumer can chain: create a fact (token `t1`), then re-point it
  with `precondition: t1`; a stale token is `409` with nothing applied. Inside a
  batch, preconditions are the **pre-batch** tokens (the operations' own tokens are
  only known after commit); ordering/identity uses explicit ids, not tokens.
- **Correlation/audit.** Each token names its row in the feed and the audit; a
  consumer can tie a result to its change event. A batch has no separate token —
  the `cursor` is its high-water mark.
- **Approvals.** The `approveFact` operation materializes the attestation document
  (a `create_document` row) and re-points the fact (an `update_fact` row), so it
  carries per-op tokens like any other transition; the attestation's document id is
  the fact's new relevant coordinate. ***(C4 LANDED 2026-12-19: the op's
  `commitTokens[i]` is the **fact row's** seq — the row whose `last_seq` a
  consumer chains its next `updateFact` precondition on — and the
  `create_document` row keeps its own seq one below it, both framed by the feed
  in op order. The graph of the attestation is written as part of that creation
  (no separate `update_document` row), so §12.1's two-row enumeration is the
  exact row set.)***
- **Row-less operations.** `assignOntologyInstance` has no feed row and no cursor
  token; the ontology instance read is its surface. (If the shell later needs a
  token there, a contract unit can make the ontology instance writes record rows.)

### 12.2 Future (not this pass): the `should have` ontology

Recorded as a future feature (`ONTOLOGY-SHOULD-HAVE`): a declaration may carry
**hard** requirements (`must`: e.g. a fact must have a home) and **soft**
requirements (`should`: e.g. X supporting citations, Y relevant use cases). An
instance that misses a `should` is **not invalid** — it is **flagged**
(`incomplete`, with the missing soft requirements named) to the consumer as
incomplete work/next steps, and the status/read surface exposes the flag. This is
a completeness signal, not a new fail-state; the approval-as-new-relevant (decision
2) is one way an operator can satisfy a missing coordinate by fiat.

**User note (2026-12-19): a fiat approval must NOT count toward a `should have`
requirement.** The attestation satisfies the **hard** requirement (the coordinate
exists and is auditable), but it is a weak basis: the fact must still be **flagged
as pending** the stronger grounding (the `should` citations/use cases) until a real
one is acquired. The approval clears the block, not the completeness signal.

***(C4 restatement, 2026-12-19 — no implementation.)** C4 implements the **hard**
half only: the approval materializes the attestation and re-points the coordinate,
and the read names it (`attestation`). The **`should have` layer is not
implemented**: there is no `should`/`must` requirement vocabulary, no
`incomplete` flag, and no field on the attestation block or the fact read that
claims completeness. An approval therefore **clears the block and leaves the
completeness signal pending** — exactly this note's rule — and the tests pin the
note itself and the absence of a completeness field rather than a behavior that
does not exist.***

### 12.3 An empty `operations` array — **DECIDED 2026-12-19: Rule A**

**Status: decided by the user (2026-12-19).** Clause 1 defines `operations` as
an array; clause 6 bounds it **above** at 100; no clause states a minimum. The
C5 brief asked for `[]` to be refused, the landed route answers it as a **200
no-op** (`results:[]`, `commitTokens:[]`, `cursor` = the prior cursor,
`valid:true`), and `bb13` (C6) initially accepted **either** shape and asserted
only that nothing was applied. The supervisor surfaced the question instead of
deciding it; **the user then pinned Rule A.**

- **The pinned rule (Rule A) — accept `[]` as a 200 no-op.** `operations: []`
  is a valid request: `200 {results: [], commitTokens: [], cursor: <prior>,
  valid: true}`, nothing applied, no journal seq consumed. Cost, accepted: one
  more accepted request shape, a consumer bug that builds an empty batch
  succeeds with `valid:true`, and the shell must present "nothing was asked" as
  a no-op rather than a write. Benefit, taken: no special-casing for a filtered
  selection that happens to be empty, and no new error path.
- **Rule B (rejected) — refuse `[]` with 400 `validation_error`.** Rejected
  because it forces every consumer building a batch from a filtered selection
  to special-case zero, and adds a minimum rule plus a refusal code for a case
  that is not a mistake in itself. Its costs (a re-derived `bb13`, a rewritten
  clause 6) are moot under Rule A.

**What landed with the decision:** §14.10 clause 6 now states the zero minimum
and the exact no-op shape; `bb13` was tightened from "accepts either" to
pinning the 200 no-op (including a required `cursor` equal to the prior
cursor); the HTTP cell `c5_request_shapes_and_limits_consume_no_journal` keeps
its byte-level pin and its comment now cites the decision; the consumer guide
(§1, §9, §12 item (a)) states the rule; `docs/pending.md` moves the item from
the open-decision list to the decided record. **No `src/` change was needed** —
the landed route already behaved this way; this is a contract pin, not a
behaviour change.
