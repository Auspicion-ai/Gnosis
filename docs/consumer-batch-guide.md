# Consumer guide — atomic batched writes (`POST /batch`)

- **Audience:** the Astrographer shell team (the consumer), not engine
  maintainers. This is the standalone companion to the wire contract, written
  because the batch surface is a transition API: it commits several writes as
  one ordered, atomic unit and judges validity on the **final** state.
- **Status:** **MERGED 2026-12-19** — PR **#14** merged `feat/batched-writes`
  (tip `bfeada7`) into `main` as merge commit `c25b51a` (C1–C6). Authority: `docs/specs/engine-wire-contract.md` **§14.10
  clauses 1–8**, `docs/specs/commit-batched-writes-review.md` **§3–§6 / §8 /
  §12** and `docs/specs/er-01-fact-read-surface-review.md` **§14**.
- **Cites are clause-first.** Every rule below names the clause it comes from.
  Where the wire contract is silent, this guide says so rather than inventing a
  rule; those cases are collected in §12 and in `docs/pending.md`.
- **Scope:** no `revokeApproval`, no new route, no new batch op, no `should have`
  layer, and no single-write byte is changed by the batch surface (§14.10
  clause 2; review §12).

---

## 1. The route and the request envelope

`POST /batch` is route **34** in `route_bijection()` (POST-only; live `router()`
31 registrations; §14.10 clause 1). It requires the boot's Bearer token like
every non-exempt route; a missing or wrong token is **401 `unauthenticated`**
(§14.10 clause 7; §14.5).

The request is the standard F2 envelope (§14.10 clause 1):

```json
{
  "schemaVersion": 1,
  "idFormat": "opaque-string-v1",
  "payload": {
    "operations": [
      { "method": "createDocument", "args": { "...": "..." } },
      { "method": "createFact", "args": { "...": "..." } }
    ],
    "atomic": true,
    "dryRun": false
  }
}
```

- `operations` is an **array** of `{ method, args }`, executed **in order**.
- `atomic` must be **`true` or absent**; `false` is a **400
  `validation_error`** — there is no non-atomic mode.
- `dryRun` is optional (default `false`); a non-boolean value is **400
  `invalid_envelope`**.
- A batch carries **at most 100 operations** and **at most 1 MiB** of request
  body; beyond either is a **400 `validation_error`** naming the limit and the
  measured size (§14.10 clause 6).
- A missing `operations` array is a **request-level 400**; a missing
  `method`/`args`, a non-object op or an unknown/disallowed method is **400 at
  that op's index** (§14.10 clause 1).

**Response framing.** A **success** body is the normal F2 envelope; the
`payload` carries `results`, `commitTokens`, `cursor` and `valid` (§14.10
clauses 3/4). A **refusal** is served **bare** — it is not wrapped in the
envelope. That distinction is real and is stated in §8; it is one of the open
wording questions in §12.

---

## 2. The eight operations

The allowlist is closed at **eight** methods (§14.10 clause 2; `BATCH_METHODS`).
Each op takes the **same args its single-write route takes**, except that a
batch has no path segment: `updateFact`/`deleteFact` carry the fact key in
`args.factKey`, and `approveFact` is batch-only.

| Method | `results[i]` is | `commitTokens[i]` is |
| --- | --- | --- |
| `createDocument` | the new document body | the `create_document` row's seq |
| `updateDocument` | the updated document body | the `update_document` row's seq |
| `deleteDocument` | `null` | the `delete_document` row's seq |
| `createFact` | the E1 `FactView` | the `create_fact` row's seq |
| `updateFact` | the E1 `FactView` | the `update_fact` row's seq |
| `deleteFact` | the retired E1 `FactView` | the `delete_fact` row's seq |
| `assignOntologyInstance` | `{identity, type, properties}` | **`"0"`** — this op writes **no** feed row |
| `approveFact` | the approved fact's E1 view **with the additive `attestation` block** | the **fact row's** (`update_fact`) seq |

- `results[i]` is the **same body the corresponding single-write route
  returns** (§14.10 clause 3; §14.8/§14.9 for the single-write shapes).
- **The row-less op.** `assignOntologyInstance` has no feed row, so its token is
  the literal string **`"0"`** and it does not move the cursor (§14.10 clause 4;
  review §12.1). Do not chain `"0"` as a precondition.
- **The approval's two rows.** `approveFact` writes the attestation
  `create_document` row first and the fact's `update_fact` row second, in op
  order; the op's `commitTokens[i]` is the **fact row's** seq because that is
  the `last_seq` a chained precondition uses. The attestation's
  `create_document` row keeps its own seq (one below) and is visible in the
  feed (§14.10 clause 4; review §12.1).
- No reads, no wiki ops, **no revocation op**, and no ontology
  declarations/migrations are admitted. A later op may use an explicit id an
  earlier op created; there are no symbolic references (§14.10 clause 2).
  **Documents and facts are built-in kinds**, and custom node types are the
  **ontology** surface, not the batch surface: `assignOntologyInstance` can
  annotate a node with a type that is already declared, but no batch op can
  declare the type, its properties or its constraints
  (`docs/consumer-ontology-guide.md` §6.2).

---

## 3. Reading a success body

A committed batch returns (inside the F2 envelope's `payload`):

```json
{
  "results": [ "...one per op..." ],
  "commitTokens": [ "41", "43" ],
  "cursor": "43",
  "valid": true
}
```

- `results[i]` — aligned to `operations[i]` (§14.10 clause 3).
- `commitTokens[i]` — one per op; a decimal string. **Token == the op's
  `:Change` row seq == the feed cursor value for that row** (§14.10 clause 4).
  A committed batch has no token of its own.
- `cursor` — the batch's high-water mark: the **last row's** seq. A batch that
  wrote no row leaves it at the prior cursor (§14.10 clause 4; review §12.1).
  `GET /changes?since=<cursor>` then frames each op's row **in op order**; a
  cursor below the retained floor is the usual `resync_required`.
- `valid` — `true` on both 200 shapes (commit and `dryRun`). The landed surface
  does **not** produce a `valid:false` 200: a preview that would fail is a 4xx
  refusal with `applied:false` (§14.10 clause 6).
- There is **no `applied` key on success** — `applied` belongs to the failure
  shape only (§14.10 clauses 4/5; the blind cell `bb04` asserts the exact key
  set).

---

## 4. Preconditions (optimistic concurrency)

Each op keeps its single-write precondition (§14.10 clause 5):

- `updateDocument` — `body.base_revision` must equal the stored `revision`.
- `updateFact` / `deleteFact` — optional `precondition` is the fact's
  `last_seq` as a decimal string (`commitToken` spelling).
- `"0"` is **not** a valid wire precondition: it is the lib-only sentinel and is
  refused as **400 `validation_error`** (the B2 rule; §14.10 clause 5).

**The pre-batch rule.** Every touched fact's `last_seq` is snapshotted **once,
before the first op** (C4b/M1). Consequences:

- A prior op in the same batch (including `approveFact`'s own `update_fact`
  row) cannot move the value a later op presented. Two ops presenting the same
  pre-batch token both succeed; the last value wins.
- A fact **created earlier in the same batch** has no pre-batch `last_seq`. A
  precondition naming it is **409 `conflict`** — the caller could not have
  observed a pre-batch token (§14.10 clause 5).
- A stale precondition fails the batch **at its op** with **409 `conflict`**
  and nothing applied.

---

## 5. Refusals, `failedOp`, and rollback

A refusal is one of two shapes.

**Op-level** (a per-op failure or a post-state violation):

```json
{
  "failedOp": 2,
  "error": { "code": "validation_error", "message": "operation 2: ..." },
  "applied": false
}
```

- `failedOp` is the **zero-based index** of the failing operation (§14.10
  clause 5).
- `applied` is `false` for every ordinary refusal: the relate transaction
  rolled back and no journal seq was consumed. In a serialized sequence, the
  next successful commit continues from the same pre-batch cursor — the
  failure creates no gap.
- `applied` is `true` **only** when the graph transaction already landed and a
  post-commit side effect (the lexical sidecar) then failed. In that case
  `failedOp` is the **emitting op's** index, never the flattened effect index
  (C4b/M4). Treat `applied:true` as “the graph write landed; do not blindly
  retry”.
- A refusal carries **no `commitTokens` and no `cursor`** (§14.10 clause 5).
- The failure body is **bare** (no envelope). A **request-level** refusal (a
  malformed envelope, a limit, a non-object `operations`) is the standard
  transport shape with **no `failedOp` and no `applied`**:
  `{ "code": "...", "message": "..." }` (§14.10 clause 1; §14.5's transport
  shape). This asymmetry is stated in §8 and flagged in §12.

---

## 6. `dryRun` — preview without writing

`dryRun: true` runs the **same** executor and the **same** post-state pass,
then rolls back (§14.10 clause 6). The response is:

```json
{ "valid": true, "results": [ "...one per op..." ] }
```

- There is **no `commitTokens` and no `cursor`**.
- Every previewed outcome's internal token is **zero**; a preview is never a
  chainable token (C4b/L7).
- Nothing persists: no row, document, fact, annotation, bookmark or feed
  frame. A preview `createDocument`/`approveFact` id **does not exist**
  afterwards; a preview approval approves nothing (C4b/L7; §14.10 clause 6).
- **Preview equality.** The preview's `valid` and `results` equal the committed
  run's (C4b/L8; §14.10 clause 6). The comparison rule is over **op effects**:
  the engine clock fields `updated_at`, `created_at` and `at` are excluded,
  because the preview and the later real run can straddle a clock tick (the C6
  property layer `P-BW-3` and the blind cell `bb11` both strip exactly those
  three keys). A preview id is a **would-be** id: the contract says it is the id
  the commit would have used at that point (clause 6), but it does not exist
  until the commit lands, and an intervening write can consume it. Do not use
  it as a durable reference or as an input to another call.
- A preview that would fail is the **failure shape** (with `applied:false`),
  not a `{valid:false}` 200 (§14.10 clause 6).

---

## 7. The approval model (`approveFact`)

`approveFact` is the **fiat approval** (§14.10 clause 8; review §12 decision 2).
It is an operation of the batch surface only — there is **no approval route**
and **no `revokeApproval`**.

### 7.1 The engine records; the shell enforces authority

The engine records the caller and the authorship and performs **no policy
check**. Who may approve is the shell's rule (A1; `engine-wire-contract.md`
§14.3). The recording is the audit; the authority is the shell's.

### 7.2 Args and refusals

```json
{
  "method": "approveFact",
  "args": {
    "caller": "operator:alice",
    "authorship": { "source": "Agent", "authority": "HumanSenior" },
    "wikiId": "wiki-1",
    "factKey": "claim-1",
    "reason": "the cited node moved",
    "replaces": { "citation": { "documentId": "doc-9", "nodeId": "c1" } }
  }
}
```

- `caller` and the A1 `authorship` are **required**; a missing/ill-formed one
  is **400 `invalid_envelope`** at the op's index.
- `reason` must be non-empty; a **blank** reason is **400
  `validation_error`**. A **missing** `reason` is a decode failure at the same
  op index — the landed answer is **400 `invalid_envelope`**; the wire contract
  does not name the absent case (see §12(b)).
- `replaces` is:
  - **absent / `null` / `"home"`** — the default: the fact's **home**, plus
    every citation that **no longer resolves at that op's point**; or
  - **exactly** `{ "citation": { "documentId", "nodeId" } }` — one named
    citation; the home stays.
  Any mixed or extra-key shape (`{"citation":…,"home":true}`, an extra key
  inside `citation`, or `{"home":true}` alone) is **400 `invalid_envelope`**,
  never a silent default (C4b/L10).
- The named coordinate must be **invalid at that op's point**. A
  still-resolving home/citation, or a pair that is not one of the fact's
  citations, is **400 `validation_error`**: a fiat attestation is for an
  invalidated coordinate, never a silent substitute for a real
  re-point/retire.

### 7.3 What it writes

In the batch transaction, `approveFact`:

1. materializes an **attestation document** in the fact's wiki — a real `:Doc`
   with title `Attestation: <factKey> - <reason>` (capped at 200 characters on
   a character boundary), cosmetic tags `attestation` and
   `operator-assertion`, `author` = the `caller`, one content node
   `attestation` holding the reason, and a minimal doc-head/doc-end graph —
   with its `create_document` row; and
2. re-points the fact (the default home form, or one named citation) to that
   coordinate with its `update_fact` row.

The document is **born at revision 0**: its graph is the creation's own
content, so there is no `update_document` row and no revision bump (C4b/L4).
The two rows are `create_document` + `update_fact`, in that order (§14.10
clause 4).

### 7.4 The `attestation` block

The fact read and the batch result expose the block **additively** (the E1
bytes are unmoved for unattested facts; §14.10 clause 8; ER-01 §14). The exact
**seven** keys are:

```json
{
  "document_id": "doc-12",
  "node_id": "attestation",
  "reason": "the cited node moved",
  "authorship": { "source": "Agent", "authority": "HumanSenior" },
  "caller": "operator:alice",
  "at": "2026-12-19T12:00:00.000000000Z",
  "replaced": { "document_id": "doc-9", "node_id": "c1" }
}
```

- `document_id` / `node_id` — the attestation coordinate (the fact's new
  relevant location).
- `reason` — the recorded reason.
- `authorship` / `caller` — the **stored approval** values, never the live
  fact row's later writer (C4b/M2).
- `at` — the attestation document's **`created_at`** (ER-01 §14).
- `replaced` — the old `{document_id, node_id}` pair (C4b/M3).
- **Presence rule:** the block is present **iff this fact's coordinate was set
  by `approveFact` for this fact** — the record's `attests_wiki` +
  `attests_fact` binding matches this fact's own `(wiki, fact_key)` and the
  current **home** (else the first attested citation in stored order) is that
  bound coordinate. The `attestation` tag is **not** the gate: a
  caller-created document carrying the tag is inert, and another fact citing
  the coordinate does not inherit the block (C4b/H1).
- The `create_document` feed row for the attestation has an **empty
  `node_ids`** list, so it is **not correlatable by node**; use the block's
  `document_id` (C4b/L11).

### 7.5 Supersession, deletion, and completeness

- **Supersession.** A later real `updateFact`/approval that replaces the
  fact's home or the attested citation supersedes the block: the read's block
  follows the new coordinate or disappears, and the superseded attestation
  document **remains as the audit record** (§14.10 clause 8). There is no
  revocation op.
- **Ordinary document.** The attestation document is a **deletable** document.
  The usual `DocumentInUse` gate protects it only while it is a live fact
  coordinate; deleting a **superseded** record destroys that part of the audit
  trail. If you need the record, copy it (C4b/L5).
- **Not a `should have`.** A fiat approval clears the **hard** block (the
  coordinate exists and is auditable). It does **not** satisfy a `should have`
  requirement (`ONTOLOGY-SHOULD-HAVE`, review §12.2): the fact stays pending the
  stronger grounding. That layer has since **landed** — the fact remains listed
  by `GET /wikis/:id/incomplete` under the rule the approval did not satisfy,
  and the approval credits **neither the fact nor its home node**
  (`engine-wire-contract.md` §14.11.1 clause 4; errata E4-1). No field on the
  block or the fact read claims completeness. Never present an attestation as
  completeness. **The consumer-side answer is
  `docs/consumer-should-have-guide.md` §5.**

---

## 8. Error codes the shell must map

The batch borrows its operations' §11 codes and invents none of its own
(§14.10 clauses 1/5; §11). The **shape** depends on the level:

| Level | Shape | Codes you will see |
| --- | --- | --- |
| transport | bare `{code,message}`, **401** | `unauthenticated` (missing/wrong Bearer; §14.10 clause 7) |
| request-level | bare `{code,message}`, **400** | `invalid_json`, `invalid_envelope`, `unsupported_schema_version`, `unknown_id_format`, `validation_error` (the 100-op / 1 MiB limits; `atomic:false`) |
| op-level decode | `{failedOp,error,applied:false}`, **400** | `invalid_envelope` (the one op-decode code: malformed op, unknown/disallowed method, wrong-typed args; §14.10 clause 1) |
| op-level store/post-state | `{failedOp,error,applied}`, the §11 status | `validation_error` (400), `conflict` (409), `not_found` (404), `wiki_not_found` (404), `fact_not_found` (404), `engine_unavailable` (503), `persistence_unavailable` (503), `engine_error` (502) and any other §11 code an op's own error can carry — passed through unchanged; do not assume a fixed four-code set beyond §14.10 clause 5's 400/404/409/503 sentence |

Notes:

- **`conflict` is 409** and means a stale precondition, not a validation
  failure. Nothing was applied.
- **`not_found` vs `fact_not_found` vs `wiki_not_found`** are distinct 404
  codes; `approveFact` naming another wiki for a fact that lives in this one is
  a fact-lookup miss — `404 not_found` (C5).
- **`doc_in_use` is 409** in the §11 map; inside a batch the fact-home /
  citation gates are **deferred** and the final state is validated instead, so
  a legitimate transition commits where a single write would refuse.
- **`applied:true`** (post-commit side-effect failure) is the one case where
  the graph write landed despite a non-2xx status. Do not blindly retry.

---

## 9. Limits and the empty batch

- **100 operations**, **1 MiB** request body. Beyond either: 400
  `validation_error` naming the limit and the measured size (§14.10 clause 6).
- **The empty batch is a valid no-op** (Rule A, pinned 2026-12-19;
  review §12.3). `operations: []` answers `200 {results: [], commitTokens: [],
  cursor: <prior cursor>, valid: true}` — nothing is applied and no journal seq
  is consumed. Treat it as "nothing was asked": do **not** render it as a
  successful write, and do not use it as a probe for liveness. If an empty
  selection means "the user asked for something and nothing qualified", say so
  in the UI rather than showing a success banner. The rule exists so a batch
  built from a filtered selection needs no zero-case special handling; it is
  the **only** pinned minimum.

---

## 10. Worked sequence (end to end)

Assume `wiki-1` exists, `doc-7` is home to fact `claim-1`, and the fact cites
`{doc-9, c1}`. All values below are illustrative.

**1. Read the fact to learn its token.** `GET /wikis/wiki-1/facts/claim-1`
returns the E1 view; the fact's current coordinate and `updated_at` are there.
The chained precondition token is the value returned by the last write (or the
`commitToken` of a create).

**2. Preview the transition.** Send a `dryRun` batch that removes the cited
node `c1` from `doc-9` (**not** from the fact's home `doc-7`) and attests the
now-invalid citation:

```json
{
  "schemaVersion": 1,
  "idFormat": "opaque-string-v1",
  "payload": {
    "atomic": true,
    "dryRun": true,
    "operations": [
      {
        "method": "updateDocument",
        "args": {
          "caller": "shell-1",
          "documentId": "doc-9",
          "body": {
            "base_revision": 2,
            "title": "Cited",
            "tags": [],
            "graph": { "…": "the updated doc-9 graph: c1 removed, w1 kept" }
          }
        }
      },
      {
        "method": "approveFact",
        "args": {
          "caller": "operator:alice",
          "authorship": { "source": "Agent", "authority": "HumanSenior" },
          "wikiId": "wiki-1",
          "factKey": "claim-1",
          "reason": "the cited node moved",
          "replaces": { "citation": { "documentId": "doc-9", "nodeId": "c1" } }
        }
      }
    ]
  }
}
```

The 200 response carries only `valid:true` and `results` (no tokens/cursor).
Nothing is written; the preview attestation id is not a real document.

**3. Commit the same operations.** Re-send with `dryRun` removed (or `false`).
A 200 response (inside the envelope's `payload`) looks like:

```json
{
  "results": [
    { "document_id": "doc-9", "revision": 3, "...": "..." },
    { "fact_key": "claim-1", "value": "v", "citations": [ "..." ],
      "attestation": {
        "document_id": "doc-12",
        "node_id": "attestation",
        "reason": "the cited node moved",
        "authorship": { "source": "Agent", "authority": "HumanSenior" },
        "caller": "operator:alice",
        "at": "2026-12-19T12:00:00.000000000Z",
        "replaced": { "document_id": "doc-9", "node_id": "c1" }
      } }
  ],
  "commitTokens": [ "41", "43" ],
  "cursor": "43",
  "valid": true
}
```

`commitTokens[0]` is the `update_document` row (`41`); `commitTokens[1]` is the
**fact** row (`43`); the attestation's `create_document` row is `42` and is
visible in `GET /changes?since=40` between them. `cursor` is the last row,
`43`.

**4. Read the fact.** `GET /wikis/wiki-1/facts/claim-1` now serves the
re-pointed citation (`doc-12`) and the same seven-key `attestation` block. The
attestation document is a real `:Doc` (`GET /documents/doc-12`); it is born at
revision 0.

**5. Supersede it with a real re-point.** A later `updateFact` that replaces
the attested citation with the live `{doc-9, w1}` pair, chained on
`precondition: "43"`, commits and returns its own token. The read then
**drops** the `attestation` block, the fact's coordinate moves back to the live
citation, and `doc-12` **still exists** as the audit record. Deleting `doc-12`
now deletes that record (the `DocumentInUse` gate no longer protects it).

**Failure path.** If op 1 in step 3 had cited a missing document, the response
would be the bare `{failedOp:1, error:{code:"validation_error", message:"…"},
applied:false}`; op 0's document update would roll back, no journal seq would
be consumed, and the next serialized commit would continue from the pre-batch
cursor.

---

## 11. A one-page checklist for the shell

- [ ] Send `POST /batch` with the Bearer token; map **401** as a handshake
  failure.
- [ ] Wrap the request in the F2 envelope; `atomic` is `true` or absent.
- [ ] Understand that `operations: []` is a valid **no-op** (`200`, empty
  `results`/`commitTokens`, cursor = prior) and present it as "nothing was
  asked", not as a write.
- [ ] Send each op with its single-write args; put `factKey` in `args` for
  `updateFact`/`deleteFact`.
- [ ] Treat `results[i]` as the single-write body, `commitTokens[i]` as the
  row token (`"0"` means no row), and `cursor` as the last row.
- [ ] Compare a preview with the commit over effects, stripping
  `updated_at`/`created_at`/`at`; never persist a preview id.
- [ ] Map the two failure shapes separately: bare request-level
  `{code,message}` vs op-indexed `{failedOp,error,applied}`.
- [ ] Treat `applied:false` as “nothing landed, safe to correct and retry” and
  `applied:true` as “the graph write landed”.
- [ ] Enforce approval authority in the shell; the engine only records it.
- [ ] Render the `attestation` block as a current operator assertion, never as
  completeness; copy any record you must keep (the document is deletable).
- [ ] Remember that a fiat approval does not satisfy a `should have`
  requirement — see `docs/consumer-should-have-guide.md` §5.

---

## 12. Ambiguities, settled and open

The blind writer's ambiguity list, reconciled against the landed tree. Each
item is either settled by a clause (cited) or left open (and recorded in
`docs/pending.md`).

| # | Item | Status |
| --- | --- | --- |
| **(a)** | Empty `operations` | **DECIDED 2026-12-19 — Rule A.** `[]` is a valid **200 no-op**: `results:[]`, `commitTokens:[]`, cursor = the prior cursor, `valid:true`, nothing applied (`engine-wire-contract.md` §14.10 clause 6; review §12.3). `bb13` was tightened from "accepts either" to pin exactly that shape, including a required `cursor` equal to the prior cursor. Rule B (400 `validation_error`) was rejected: it forces a zero-case on every filtered selection. |
| **(b)** | Missing `reason` — `invalid_envelope` vs `validation_error` | **Settled in behaviour, open in wording.** A **blank** reason is **400 `validation_error`** (clause 8). A **missing** reason is a required-arg decode failure; the landed decoder answers **400 `invalid_envelope`** at the op index (the same rule clause 8 states for missing `caller`/`authorship`). The wire contract does not name the absent case; recorded as an open wording question in `docs/pending.md`. `bb21` pins the status for both and accepts the contract-implied code for the absent case. |
| **(c)** | Request-level refusals are bare `{code,message}` with no `failedOp`/`applied`, while op-level failures are op-indexed | **Real and stated here.** Clause 5 pins only the op-level shape; clause 1 pins the request-level 400 without its body shape. The guide states both shapes (§5/§8). The asymmetry is listed as an open contract-wording question in `docs/pending.md`. |
| **(d)** | Code for a malformed op object | **Settled.** Clause 1: a non-object op / missing `method`/`args` is 400 **at that op's index**; the batch's one op-decode code is **`invalid_envelope`** (`src/wire/batch.rs`; `bb19`). |
| **(e)** | Preview-vs-commit equality over effects with the clock stripped | **Settled by clause 6 + C4b/L8.** The comparison is over op effects; the engine clock fields `updated_at`/`created_at`/`at` are excluded (the two runs can straddle a tick). Stated in §6; pinned by `bb11` and `P-BW-3`. |
| **(f)** | The block's exact keys | **Settled by clause 8 / ER-01 §14:** `document_id`, `node_id`, `reason`, `authorship`, `caller`, `at`, `replaced` — seven keys, no more. Pinned by `bb23`. |
| **(g)** | `at` == the attestation document's `created_at` | **Settled by ER-01 §14** (the block's `at` is the attestation document's `created_at`). Pinned by `bb23`. |
| **(h)** | The fact-read routes being bin-level | **Not a defect; a documented seam fact.** `GET /wikis/:id/facts[/:fact_key]` are route_bijection rows 29/30 and the **bin's** router serves them; the lib dispatcher `gnosis::relate::wire_handle` is an internal test seam that routes the CRUD/A2 table, the fact **writes** and the batch arm, but **not** the two fact reads (documented in `docs/specs/ontology-facts-blind-report.md` §2; ER-01 §11 says URL decoding is the transport's and the lib seam receives decoded values). The shell talks to the server, so this does not affect the consumer surface. No defect row is filed. |

No ambiguity was silently papered over: (a)–(c) are open and named; (d)–(g)
are settled with the clause cited; (h) is a documented seam fact, not a
contract defect.

---

## 13. Sources

- `docs/specs/engine-wire-contract.md` §14.10 clauses 1–8 (the batch surface);
  §14.8/§14.9 (the single-write fact/document shapes); §14.5 (the transport
  token and `401`); §11 (the code/status map); §14.3 (authorship).
- `docs/specs/commit-batched-writes-review.md` §3–§6 (semantics, surface,
  tokens/feed/preconditions, concurrency), §8 (the C1–C6 landing records), §12
  (the decisions, §12.1 the token model, §12.2 the future `should have` layer).
- `docs/specs/er-01-fact-read-surface-review.md` §14 (the additive attestation
  block: binding, stored authorship/caller, `replaced`, `at`, deletability).
- `docs/specs/ontology-facts-blind-report.md` §2 (the lib-seam vs bin-served
  read routes).
- Tests: `tests/batched_writes.rs` (49 cells), `tests/blind_batch_greens.rs`
  (the 27 blind cells `bb01`–`bb27`), `tests/props_batch.rs` (`P-BW-1`…
  `P-BW-5`, Σ caps 78).
