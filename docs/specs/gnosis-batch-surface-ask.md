# Upstream ask — the canonical contract has no batched-writes surface

- **Status:** **RETIRED FRAMING (2026-12-19, decision D3-6) — kept as a dated
  record.** The user's ruling: *"What upstream? This is the gnosis project."*
  `docs/specs/gnosis.md` is **this repo's contract**, not an externally owned
  copy, so there is nothing to ask and no external owner to wait on. The
  batched-writes clauses should be amended **directly** in `gnosis.md` under the
  same proposal-review path this repo uses (the gate that produced
  `docs/specs/commit-batched-writes-review.md` and
  `docs/specs/ontology-should-have-review.md`). This file's **content** — the
  clause set a canonical amendment would need — remains accurate and is the
  material for that direct amendment; only the *vehicle* (an ask to another
  repository) is withdrawn. The `ONTOLOGY-SHOULD-HAVE` proposal records the same
  ruling (`docs/specs/ontology-should-have-review.md` §9.0 D3-6) and amends
  `gnosis.md` when that unit lands.
- **Status (original, 2026-12-19, unit `C6` of `feat/batched-writes`):** UPSTREAM
  ASK / PROPOSAL — NOT A CONTRACT CHANGE IN THIS REPO. This document does
  **not** edit `docs/specs/gnosis.md`; under the framing since retired above,
  that file was treated as the **copied canonical contract** of the Auspicion
  Suite (its authority
  `../Auspicion Suite/docs/specs/gnosis.md`, per `docs/pending.md`'s UPSTREAM
  table). A change to it was treated as the suite's decision, not this repo's.
- **What this ask requests:** an **additive** canonical amendment that makes the
  landed batched-writes surface (and the fiat approval) part of the behavior
  contract the suite and the shell can derive from — without weakening any
  existing clause.
- **Why it exists:** the landed surface is real (`POST /batch`, route 34; eight
  operations; per-op tokens + cursor; preconditions; `dryRun`; the fiat
  approval; the additive attestation block; the 100-op/1 MiB limits), and its
  consumer-facing contract is `docs/specs/engine-wire-contract.md` **§14.10**
  plus `docs/specs/commit-batched-writes-review.md` **§3–§6/§12**. The canonical
  contract currently describes only **one write per call** (§4.1.3) and a fact
  model whose grounding is a citation set (§4.3.2). It has **no clause** for an
  ordered atomic batch, no post-state validation rule, no per-op token/cursor
  model, no `dryRun`, no approval operation, and no statement that an approval
  clears a hard block but not a future `should have` requirement.
- **Consequence today:** a fresh TestWriter or a shell implementer reading only
  `gnosis.md` cannot derive the batch surface; the surface is licensed by the
  local wire contract and the review's §12 decisions, not by the canonical
  behavior contract. That is the gap this ask closes.

## 1. What the canonical contract already says (and what it does not)

| Canonical clause | In force today | What it does not cover |
| --- | --- | --- |
| §4.1.3 Store operations | one operation per call; each has its own fail-state | no atomic multi-op call; no final-state validation; no per-op outcomes |
| §4.1.4 Optimistic concurrency | `updateDocument` requires `base_revision` | no batch-wide precondition snapshot; no "a fact created earlier in the batch has no pre-batch token" rule |
| §4.3.1/§4.3.2 Facts and citations | a fact has a home; a citation set is the grounding; a fact with no citation is invalid | no fiat approval, no attestation record, no re-point to an operator assertion |
| §4.4 Consistency | the consistency invariant and publish gates | no **post-state** pass over a multi-op transaction; no deferral of the single-write `DocumentInUse` fact gates |
| §4.6.1 Query surface | the retrieval seam only | no write-transaction surface in the behavior contract |
| §6 Fail-states | the catalogue of engine outcomes | no statement that the batch borrows its ops' codes and adds none |

The landed **wire** contract is additive over these: `engine-wire-contract.md`
§14.10 adds one route (`route_bijection()` 33 ⇒ **34**; live `router()` 30 ⇒
**31**; distinct paths 29 ⇒ **30**; non-exempt AUTH rows 32 ⇒ **33**), keeps
`ENGINE_ENDPOINTS` at **11**, the §11 code table at **24**, `StoreError` at
**24** and the closed `/changes` `kind` set at **21** (review §8 C3–C5;
§14.10's census lines). The canonical contract should say the same, at the
behavior level.

## 2. The exact clause shape requested

The ask is deliberately **additive and clause-shaped**, mirroring §14.10 so the
two contracts cannot drift. Proposed edit set:

### 2.1 New §4.7 — "Atomic batched writes" (the write-transaction surface)

Add a new top-level subsection after §4.6 with this shape (the wording below is
the requested shape, not a claim that it is already in force):

> **4.7.1 The batch operation.** A client may submit an ordered array of
> existing mutations as one atomic unit: `operations: [{method, args}, …]`.
> The operation is the batch write; on the served HTTP surface it is
> `POST /batch` (the mechanism-agnostic canonical text names the operation, not
> the transport). It has no read form and adds no engine endpoint method: the
> eight v1 methods are `createDocument`, `updateDocument`, `deleteDocument`,
> `createFact`, `updateFact`, `deleteFact`, `assignOntologyInstance` and
> `approveFact`. Ontology declarations/migrations, wiki operations and reads
> are not members.
>
> **4.7.2 Atomicity and the deferred gates.** All operations commit in one
> store transaction or none does. The pre-state gates that refuse an
> intermediate state — the delete/rewrite `DocumentInUse` fact scans — are
> **deferred** inside a batch; per-op structural checks still run. One
> **post-state validation pass** runs on the final state: every fact home
> exists and belongs to the fact's wiki, every citation resolves, and the
> annotation identity set is complete. A violation rolls back and names the
> operation. Reference states (`link` broken, `embed` stale) are reported,
> never blocking.
>
> **4.7.3 Tokens and the feed.** Each operation keeps its own change row, in
> operation order, with its own sequence. The response carries one token per
> operation and a cursor equal to the last row's sequence; a row-less operation
> (`assignOntologyInstance`) carries the literal token `0` and does not move
> the cursor. A batch has no token of its own. The change feed frames each
> operation's row in order.
>
> **4.7.4 Preconditions.** Each operation keeps its single-write precondition
> (`base_revision` for a document; the fact's `last_seq` for a fact update or
> delete). Preconditions are compared against the **pre-batch** state: every
> touched fact's `last_seq` is snapshotted once before the first operation, so
> a prior operation in the same batch cannot move the value a caller presented.
> A fact created earlier in the same batch has no pre-batch `last_seq`; a
> precondition naming it is a conflict. A stale precondition fails the batch at
> its operation with nothing applied.
>
> **4.7.5 The preview.** A `dryRun` request runs the same executor and the same
> post-state pass, then rolls back: it returns the per-op results and validity
> with no tokens and no cursor, writes nothing, and its ids are would-be ids,
> never durable references.
>
> **4.7.6 Limits and the failure shape.** A batch carries at most **100
> operations** and at most **1 MiB** of request body; beyond either is a
> validation error naming the limit and the measured size. A per-op failure or
> post-state violation names the failing operation's index and applies nothing;
> a request-level refusal is the standard transport error shape. The batch adds
> no §11 wire code and no `StoreError` variant.
>
> **4.7.7 The fiat approval.** `approveFact` records an operator assertion for
> a fact whose home or citation is invalid at that operation's point. The
> engine materializes an **attestation document** (a real document in the
> fact's wiki carrying the caller, the authorship, the reason and the replaced
> coordinate) and re-points the invalidated coordinate to it in the same
> transaction. The engine **records** the caller/authorship and enforces **no
> policy**; the shell decides who may approve (the A1 authority rule). The fact
> read exposes an additive `attestation` block naming the record and the
> replaced coordinate. A later real re-point or approval **supersedes** it; the
> record remains as an ordinary, deletable audit document while it is not a
> live coordinate. There is no revocation operation.
>
> **4.7.8 The `should have` boundary.** A fiat approval clears the **hard**
> block (the coordinate exists and is auditable). It does **not** satisfy a
> future `should have` requirement: the fact stays flagged as pending the
> stronger grounding until a real one is acquired. The `should have` layer is
> not implemented in v1.

### 2.2 Amend §4.3 (Facts/citations) — the fiat coordinate

Add one paragraph (or a bullet under §4.3.1) stating that an invalidated home or
citation may be re-pointed by an `approveFact` operation to an attestation
document, that the approval is **recorded, not a waiver flag**, and that the
attestation block is presented as a **current operator assertion**, never as
completeness. Cross-reference §4.3.2's minimum-citation invariant: the approval
does not invent a citation; it records an operator coordinate for an existing
fact.

### 2.3 Amend §4.4 (Consistency) — the post-state pass

Add one sentence to the consistency clause: a multi-operation batch validates
the **final** state once; the single-write gates remain unchanged, and a
single write is semantically a one-op batch with the pre-state gates. This is
the review's §11 generalization, stated so the two paths cannot diverge.

### 2.4 Amend §4.6.1 / §5.1 (the seam) — the write path

Add the batched-writes operation to the shell-facing surface list (or to §5.1's
mechanism sentence) and point at the consumer guide. The shell's write path may
use the batch operation for transitions that a single write cannot express
atomically; the shell still owns the MCP/GUI surfaces and the approval
authority.

### 2.5 Amend §6 (Fail-states) — no new code

Add one sentence: the batch borrows its operations' §11 outcomes and adds no
code of its own; the only new **shape** is the op-indexed failure
(`failedOp` + `error` + `applied`), and the transport `401` is the existing
authentication boundary. This keeps the canonical fail-state catalogue closed.

### 2.6 What must NOT be added

- No new §11 code, `StoreError` variant, `ENGINE_ENDPOINTS` row, `/changes`
  `kind`, or engine endpoint method.
- No `revokeApproval`, no new route, no new batch op.
- No `should have`/`must` vocabulary or `incomplete` flag in this amendment —
  that remains the future `ONTOLOGY-SHOULD-HAVE` feature.
- No rewrite of the single-write behavior clauses; the batch **defers** gates
  and validates the final state, it does not weaken a single write.

## 3. Why this is the right shape

1. **One contract, one validator.** The landed executor validates the same
   predicate set the single writes use; the canonical text should state the
   generalization, not a second rulebook (review §11).
2. **The shell needs it upstream.** The Astrographer shell proxies this surface;
   its own D4/MCP contract should cite a canonical clause, not a Gnosis-local
   appendix, for the approval authority split and the attestation/completeness
   distinction.
3. **The should-have boundary is a suite decision.** The user note of
   2026-12-19 (review §12.2) is explicit that a fiat approval must not satisfy a
   future `should have`; the canonical contract is the right home for that
   constraint so no later unit can quietly treat the approval as completeness.
4. **It is additive.** The proposed sections add behavior that is already
   landed and tested; they move no existing single-write clause. That is the
   smallest change that makes the canonical contract true.

## 4. The proposal-review path this must take (AGENTS.md gate 1)

`AGENTS.md`'s **proposal-review gate** applies: *"a proposal that changes the
Gnosis contract or the top-level architecture goes through validity ∥ critique
→ architecture review → change-analysis first, then lands as
`docs/specs/<proposal>-review.md` before any code. Only a passing review PLUS
the user's go-ahead may proceed."*

Because `docs/specs/gnosis.md` is a **copy of the suite's canonical contract**,
the path is:

1. **This ask** (`docs/specs/gnosis-batch-surface-ask.md`) is the local record of
   the requested upstream change. It is **not** a contract and authorizes no
   code.
2. The **suite** runs validity ∥ critique → architecture review →
   change-analysis over the ask, and lands the verdict as
   `docs/specs/<proposal>-review.md` in the suite repo (a copy may be mirrored
   here as the review record).
3. Only a **passing review plus the user's go-ahead** authorizes the canonical
   edit. The suite's `docs/specs/gnosis.md` is amended; this repo then **re-copies**
   the canonical file and reconciles the local copies (the copy is never edited
   ahead of its authority).
4. Any code implied by a *new* canonical obligation (there is none in this ask —
   the behavior is already landed) would take its own spec + red set; the ask
   itself changes no `src/`, `tests/`, `Cargo.*` or wire byte.

## 5. Recommendation on a local minimal edit (user decision)

A **minimal additive edit to this repo's copied `gnosis.md`** — a new §4.7 with
§2.1's eight clauses, plus the one-paragraph cross-references in §2.2–§2.5 —
would make the local copy match the landed behavior immediately and is the
smallest possible change. **C6 does not make it.** The file is a copied
canonical contract; editing the copy ahead of the suite's proposal-review gate
would invert the authority the copy exists to preserve. The choice is the
user's:

- **Option A (recommended):** file this ask upstream and leave the local copy
  untouched until the suite's review passes and the file is re-copied.
- **Option B:** authorize the minimal additive edit to the local copy now, with
  a dated marker stating that it is a **local mirror of the ask**, pending the
  upstream review; reconcile when the canonical file lands.

Either way, the landed behavior and this ask are the evidence; no `src/` or
wire byte moves.

## 6. Evidence map

- **Wire contract:** `docs/specs/engine-wire-contract.md` §14.10 clauses 1–8;
  the C3/C4/C4b/C5/C6 census notes.
- **Decisions/review:** `docs/specs/commit-batched-writes-review.md` §3–§6, §8's
  C1–C6 landing entries, §12 decisions 1–6, §12.1 (tokens), §12.2
  (`ONTOLOGY-SHOULD-HAVE` and the user note).
- **Approval block:** `docs/specs/er-01-fact-read-surface-review.md` §14.
- **Consumer guide:** `docs/consumer-batch-guide.md`.
- **Tests:** `tests/batched_writes.rs` (49 cells), `tests/blind_batch_greens.rs`
  (27 cells), `tests/props_batch.rs` (`P-BW-1`…`P-BW-5`, Σ caps 78).
