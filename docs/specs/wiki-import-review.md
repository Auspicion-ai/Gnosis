# Per-wiki graph import (restore) — gate-1 proposal review (docs-only)

*(Gate-1 proposal review (`AGENTS.md` §Process gates 1–2). **No code, no route, no
`src/`, no `tests/`, no implementation commit.** **Gate 1 is OPEN** — this document
proposes a contract and asks the user for **eight rulings** (§8). **Nothing here is
in force, nothing is implemented, and no unit is authorised.** The export's
*"portable copy, not a restorable backup"* language (`docs/specs/wiki-export-review.md`
§2.3, WX-12, D-EX-7) **stays exactly as it is** until this contract is ruled and a
unit lands.)*

---

## 0. Status block

| field | value |
| --- | --- |
| document | gate-1 proposal review — *a per-wiki restore of an exported graph* |
| **status** | **PROPOSED — GATE 1 OPEN.** Eight decisions are the user's (§8). **No implementation is authorised, and none exists**: there is no route, no handler, no store accessor, no test and no `§14.15` appendix on any branch. |
| branch | `spec/wiki-import`, off `main` @ `44e4857` |
| **base for the census** | **the export unit's landed tree**, `feat/wiki-export-unit` @ `1f36e73`: `route_bijection()` **45** rows / **38** distinct paths / live `router()` **39** / non-exempt AUTH **44** / §11 codes **24** / `StoreError` **24** / closed `kind` set **21** / `ENGINE_ENDPOINTS` **11** / `BATCH_METHODS` **8** / `INIT_CONSTRAINTS` **7** / `registrySchemaVersion` **3** / AUTH executed **283** / AUTH caps **400** as `[97,40,31,45,92,40,55]`. **`main` is not that base** (`main` still carries 41/35/36/40 — the settings and export *units* are unmerged); the derived figures below are stated against the export unit's tree and every literal is re-derived at red time (§5.2). |
| date | 2026-12-23 |
| revision | **1** |
| author-role | spec_writer |
| shape | docs-only. This branch lands **this file**, one `docs/decisions.md` row marked **PENDING GATE 1** (Appendix A) and one `docs/pending.md` row (Appendix B). It lands **no** route, **no** wire code, **no** `StoreError` variant, **no** `/changes` `kind`, **no** `src/` byte and **no** test. |
| trigger | the user's ruling **`D-EX-7`** (`wiki-export-review.md` §8.1): the **primary consumer of the export is BACKUP**, and *"a backup whose artifact cannot be restored is only half a backup"* — so **import is the required follow-up unit**, and `WX-12` lists, in nine reasons, why it is its own contract. |
| contract cross-refs | **the export's contract** `docs/specs/wiki-export-review.md` §3 (WX-1…WX-13), §5, §6 (INV-EX-1…9), §8 (D-EX-1…D-EX-7), §9 — **and, from branch `feat/wiki-export-unit` @ `1f36e73`, REVISION 5's E1b errata and §15's errata E4** (that file's REVISION 5 does **not** exist on this branch's `main`; see §7.3 U-WI-7); `docs/specs/engine-wire-contract.md` §14.14 (the export appendix) and §14.8/§14.9 (the fact write surface and its preconditions), §14.10/§14.11 (the batch and the record family — the two shapes `§14.15` would mirror), §11 (the 24-code map); `docs/specs/gnosis.md` §4.1.1–§4.1.4 (document identity, revision, state machine, optimistic concurrency), §4.2.1–§4.2.3 (node/edge kinds, the `doc-head`/`doc-end` invariant), §4.3.1–§4.3.2 (fact identity, citations, the minimum-citation rule), §4.4.1–§4.4.5 (consistency, reference states, the publish gate); `docs/specs/er-01-fact-write-review.md` §3/§8/§10 and `docs/specs/er-02-fact-lifecycle-review.md` §3/§7/§9 (the fact create/update/delete preconditions); `docs/specs/ontology-surface-spec.md` §1.4/§3/§5/§6 (the seven init constraints, the annotation layer, constraints are label-scoped, tombstones, the registry's store-global scope); `docs/specs/commit-batched-writes-review.md` §3 (the post-state discipline) and §12 (the fiat approval, its audit record, and the batch's allowlist); `docs/specs/durable-store-spec.md` §2.4/§2.5/§2.6/§2.13/§2.15 (atomic commit, `open` = recover-or-refuse, revision vs commit-token, retention). |
| authority for the base figures | `src/server.rs::route_bijection` (45 rows, counted), `src/bin/gnosis_server.rs`'s `fn router` (39 `.route(`), `tests/auth_transport_conformance.rs` (`TOTAL_ROWS` 45, `NON_EXEMPT_ROWS` 44, `ROUTER_ROUTE_CALLS` 39, `DISTINCT_PATHS` 38, `TWO_VERB_PATHS` 7, the fourteen `CLASS_*` terms), `tests/props_auth.rs` (`B_AUTH_IM44` 97, `B_AUTH_IM48` 92, `AUTH_EXECUTED_TOTAL` 283, `AUTH_CAP_TOTAL` 400, `pinned_caps`). |
| census **in this branch** | **nothing moves** — this branch is docs-only and sits on `main`, whose table is 41 rows. |
| **census owed by the unit, if authorised** | **at the export unit's base:** rows **45 ⇒ 46**, distinct paths **38 ⇒ 39**, live `router()` **39 ⇒ 40**, non-exempt AUTH **44 ⇒ 45**; §11 **24**, `StoreError` **24**, closed `kind` set **21**, `ENGINE_ENDPOINTS` **11**, `BATCH_METHODS` **8**, `INIT_CONSTRAINTS` **7**, `registrySchemaVersion` **3** — all **unmoved**; AUTH executed **283 ⇒ 287**, caps re-budgeted to stay **400** via `P-IM-47` **45 ⇒ 41** (§5.3). |

**One-sentence summary (the proposed contract).** The engine can hand out *one wiki*
as a portable artifact, but it cannot load one back; this proposal adds **one
POST-only route** (`POST /wikis/:id/import`, **row 46**) that takes the artifact the
export serves and reconstructs the wiki **in one transaction, under the artifact's
own ids, into a store that does not already hold it** — reproducing the *state* (documents
with their graphs, states, metadata and tags; facts with their values, citations
and authorship) while refusing to invent the *history* the artifact never carried
(revisions land at 0, `last_seq` is regenerated, edge states and embeddings are
re-derived, ontology annotations are absent, and an imported fiat attestation is an
inert record — because only `approveFact` may write an approval's binding) — with
**no new §11 code, no new `StoreError` variant and no new `/changes` kind**, and with
a response that **names every difference** between the artifact and what landed.

**The word, fixed once.** `docs/specs/gnosis.md` and the export call the bytes a
*portable copy*. This document calls the write **a restore** and the route **an
import**, and the distinction it turns on is: **a restore reproduces state, never
history.** Every clause below is an instance of that sentence.

---

## 1. The problem

**1.1 What exists today, measured at the base.**

- **The export exists and is green.** `GET /wikis/:id/export` is **row 45** on
  `feat/wiki-export-unit` (`849d4e7`, E1b `05ff34b`), with `engine-wire-contract.md`
  **§14.14** as its consumer half and `tests/wiki_export.rs` its cells. It serves a
  wiki as an ordered, item-bounded sequence of pages whose items are **the
  `result` member of `GET /documents/:id`** and **the E1 `FactView` verbatim**
  (WX-5).
- **Nothing loads one back.** `route_bijection()` carries **45** rows and no import
  among them; there is no store accessor that creates a wiki, a document or a fact
  from an artifact; and the only restore the engine has is **whole-store**
  (`docs/specs/durable-store-spec.md` §2.5: `open` = recover-or-refuse). A
  per-wiki artifact therefore has **no consumer** that can put it back.
- **The gap is the user's, not a suggestion.** `D-EX-7` ruled the **primary
  consumer is BACKUP**, corrected its own recommendation, and made import *"the
  required follow-up unit for the backup story — not a speculative feature and not
  'optionally later'"* (`wiki-export-review.md` §8.1, §10). `WX-12` lists the nine
  reasons it is a contract of its own: **(a)** id allocation, **(b)** revision and
  precondition semantics, **(c)** fact-key and annotation collisions, **(d)**
  constraint validation, **(e)** the store-global registry, **(f)** feed and
  token meaning, **(g)** document **state** transitions, **(h)** the fiat
  attestation's **event chain**, **(i)** **cross-wiki citations dangling by
  design**.

**1.2 The nine reasons, and which this proposal closes, prices or refuses.** A
proposal that silently answered six of nine would be the half-backup `D-EX-7`
refused, so each is accounted for by clause:

| WX-12 | the reason | what this proposal does |
| --- | --- | --- |
| **(a)** | id allocation — the receiver's `documentId`/`wikiId` come from a store-local monotonic counter (`ID-SCHEME-RECONCILE-MONOTONIC`), so a restored document either keeps a foreign id (colliding with `next_id` after a reopen) or is re-allocated, breaking citations and `attests_replaced_*` | **WI-3**: ids are **preserved**, the store's `id` counter is **advanced past every imported numeric suffix**, and any collision is a **409 with nothing written**. Remap is a *parked mode*, priced in D-WI-1. |
| **(b)** | revision and precondition semantics — what `revision` a restored document lands at, and what `base_revision` means across a restore | **WI-5**: a restored document is **born at revision 0 with its graph** (the `approveFact` shape, `store.rs:7650`), and the artifact's `revision` is **history, echoed as `source.revision_max`**, never restored. No precondition applies to an import; a precondition **after** an import is the ordinary single-write rule. |
| **(c)** | fact-key and annotation collisions — `(wikiId, factKey)` is unique per wiki; the annotation is `Ont_<entity>_<type>` | **WI-3/WI-7**: the wiki id is preserved, so `(wikiId, factKey)` is the artifact's own pair; a duplicate **inside the artifact** is a 400 and a collision **in the store** is impossible once the wiki precondition holds. **Annotations do not travel at all** (**WI-9**, D-WI-5): the export omits instances (`D-EX-6`), so there is nothing to collide with. |
| **(d)** | constraint validation — the receiver's native constraints and `INIT_CONSTRAINTS` (7) must hold over the imported rows | **WI-12**: the seven native constraints are satisfied by the id/counter rule and the fact pair; **custom ontology constraints are label-scoped to annotations** (`ontology-surface-spec.md` §5.1/§5.6, `store.rs:3566`'s doc block), so a graph alone cannot violate one — and no annotation is written. The graph shape is validated per document, exactly as `updateDocument` does (`store.rs:5471-5486`). |
| **(e)** | the store-global registry — imported types may not exist on the receiver, and declaring them mutates **other wikis'** vocabulary | **WI-9**: the import writes **nothing** to the registry — no declaration, no migration, no tombstone, no `:Ont_*` row, no dirty-flag move. The artifact's `ontology` summary is **provenance** (echoed as `source.ontology`), never applied. |
| **(f)** | feed and token meaning — would an import write `:Change` rows, with which `seq`, and what does a `commitToken` mean across a restore | **WI-14**: **one row per imported record**, reusing the landed `create_document` / `create_fact` kinds (**no new kind**), each with its own `seq`; the response's `cursor` is the **last row's seq** (the batch's high-water rule, §14.10 clause 4). No token travels **in** the artifact (`WX-4`: `FactView` has no `last_seq`), so nothing is imported *as* a token. |
| **(g)** | document **state** — `publish`/`archive` are transitions with preconditions, so a recorded `state` is not a recorded *transition* | **WI-6** + **D-WI-2**: state lands as an **initial condition** (no transition replayed, no `revision` bump, no `updated_at` move) and the response **reports** every restored document whose stored references the publish gate would now refuse. Replay is priced and refused; all-`DRAFT` is priced and refused. |
| **(h)** | the fiat attestation's **event chain** — the approval's op/caller/order is not in the artifact, and `attests_replaced_*` may name re-allocated documents | **WI-10** + **D-WI-4**: the binding (`attests_*`) is **not written by the import**, because `approveFact` is its only writer and that is what makes the record an *event*. The document lands as an **inert ordinary document** (the C4b/H1 semantics the engine already has), the fact reads **without** an `attestation` block, and the response reports the count. |
| **(i)** | cross-wiki citations dangle by design — a restored wiki points at documents that do not exist on the receiver, and the receiver's `UnresolvedReference` gate would refuse what the source answered `200` for | **WI-8** + **D-WI-8**: a citation marked `cross_wiki: true` is **never remapped and never followed**; the import requires the cited coordinate to **resolve on the target** or refuses (400, naming the wiki), because the read's projection *cannot express* "known-external" once the document is absent (§1.3, item 6). |

**1.3 The structural readings that decide the design.** These are readings of the
landed tree at `feat/wiki-export-unit` (`1f36e73`), not preferences; each one
removes an option a plausible design would have taken.

1. **A created document's graph is empty.** `create_document_tx`
   (`src/relate/store.rs:5167`) writes the `:Doc` row and **no node or edge**; the
   accepted-shape note in `durable-store-spec.md` pins the same thing from the
   fixture side: *"a freshly created document's own graph is EMPTY"*. The
   `doc-head`/`doc-end` rule is enforced on `update_document`
   (`store.rs:5471-5486`), not on create.
2. **Exactly one creator writes a graph at revision 0.** `approveFact`
   (`approve_fact_tx`, `store.rs:7650`) materializes a real `:Doc` **born at
   revision 0 with its own graph**, taking a `create_document` row and **no
   `update_document` row** (§12 decision 2's C4b/L4). That is the precedent a
   restore needs — the shape is already sanctioned, and a restore is its second
   caller.
3. **`update_document` requires vectors it cannot get.** The signature is
   `update_document(id, graph, vectors: &[(NodeId, Vec<f32>)], base_revision, …)`
   (`store.rs:5235`); the export carries no embeddings (they are derived,
   `WX-6`), so a restore that goes through `updateDocument` must supply an empty
   vector set and bump the revision — two losses (revision, vector leg) bought for
   nothing.
4. **A presented edge `state` is stored verbatim.** `derive_edge_state`
   (`store.rs:12274`) returns `edge.state` unchanged when it is `Some`; only a
   `None` is derived from the target. An artifact therefore carries a
   **derived field** in its bytes, and importing it verbatim would let a restore
   assert `Resolved` over a coordinate that is not live — the exact class
   `§4.4.2`/`§4.4.3` are about.
5. **`create_fact` refuses an unresolved citation.** `create_fact_tx`
   (`store.rs:7087`) requires a non-empty citation set, requires the home document
   and node to resolve, and resolves every citation in one batched lookup
   (§14.9's B2 landing). A cross-wiki citation into a wiki the target does not hold
   is therefore **not writable through the public route** — which is `WX-12(i)`
   stated as a mechanism rather than a worry.
6. **The read cannot say "known external".** `FactCitationView.cross_wiki` is
   computed as `cited_wiki.map(|w| w != wiki).unwrap_or(false)`
   (`src/facts/mod.rs:362-371`): when the cited document is **absent**, the cell is
   `wiki_id: null, cross_wiki: false` — i.e. a dangling external citation would be
   *misread as intra-wiki*. There is no stored flag to fix that without a
   record-format change, so **the only honest v1 rule is to require the coordinate
   to resolve** (WI-8).
7. **Only `approveFact` writes `attests_*`.** The eleven binding/audit fields on
   `Document` (`src/store/mod.rs:205-240`) are written by `approve_fact_tx` alone,
   and the C4b/H1 rule — *the record is bound, not tagged* — is what makes the
   block trustworthy. No ordinary write route accepts them; an import that wrote
   them verbatim would be a **second writer of an approval's binding**, i.e. a
   forgeable, eventless assertion (§3 WI-10, D-WI-4).
8. **The store already has the post-state discipline import needs.** `POST /batch`
   (`commit-batched-writes-review.md` §3) commits many ops in **one** relate
   transaction, validates the **final** state once, **reports** (never blocks) the
   reference states, and rolls everything back on a violation. An import is the
   same shape with a different input; it does not need a new discipline, it needs
   the existing one.

**1.4 Why "run the export backwards" is not a design.** Three tempting
short-circuits and what each costs:

- **Loop the public single-write routes** (`createDocument` → `updateDocument` →
  `publish` → `createFact`). It cannot express a faithful restore: the create
  allocates its own id and writes an empty graph (`:5167`), the update needs
  vectors the artifact does not carry (`:5235`) and bumps the revision, the fact
  create refuses a cross-wiki citation (`:7087`), no route writes `attests_*` or a
  non-now `created_at`/`updated_at`, and a `publish` replay refuses a document the
  *source* had published with a reference that has since broken. Each of those is a
  loss or a refusal; together they are a **reconstruction with a different
  identity** wearing the artifact's name. D-WI-6 prices the choice between this and
  a restore writer.
- **Post the artifact as a `/batch`** of `createDocument`/`updateDocument`/`createFact`
  ops. The batch is an **editing** surface: its allowlist is eight methods with
  their single-write args (§14.10 clause 2), it is capped at **100 ops / 1 MiB**
  (clause 6), and its per-op preconditions are compared against the pre-batch state
  (clause 5) — a restore has no pre-batch state to compare against. A 300-document
  wiki is three batches, and the first one that succeeds leaves a **partially
  restored wiki**, which is the one state a restore must not produce (D-WI-3).
- **Restore the whole-store checkpoint instead.** That is `open`
  (`durable-store-spec.md` §2.5): it restores **everything** — every wiki, the
  journal, the meta head — and it is **not portable** across stores or versions,
  and not a wire surface. It stays the *first* recovery path (it is the only one
  that restores history) and is **not** this contract (N-WI-3, §10.2 step 2).

---

## 2. Goal and non-goals

### 2.1 Goals

- **G1 — one wiki, put back, once.** An artifact the export produced becomes a
  wiki whose documents, facts, graphs, metadata and states are the artifact's, in
  **one transaction**, or nothing happens at all (**WI-2**, **WI-4**).
- **G2 — identity preserved, so references still mean what they meant.** The
  artifact's `wiki_id`, `document_id`, `node_id` and `(wiki_id, fact_key)` are the
  restored wiki's; `NextSection` edges, `doc-head`/`doc-end`, fact citations and
  `attests_replaced_*` therefore need **no rewrite table**, and the store's id
  counters are advanced past everything imported so a later allocation cannot
  collide (**WI-3**, INV-WI-2).
- **G3 — state, not history.** Every field the artifact actually carries lands;
  every field the engine *derives* is re-derived on the target; every field that
  exists only as an event (a revision, a `last_seq`, an approval's row) is **not
  fabricated** and is **named** in the response (**WI-5**, **WI-7**, **WI-10**,
  **WI-11**, INV-WI-5).
- **G4 — a refusal writes nothing, and a retry is safe.** One transaction; a
  violation rolls back the wiki, its documents, its facts, its rows, its lexical
  entries and its counter moves; a retry after a failure is a clean first attempt,
  and a retry after success is a **409** rather than a duplicate (**WI-4**,
  INV-WI-1, INV-WI-9).
- **G5 — the artifact is validated, not trusted.** `format`/`format_version`, the
  path/wiki agreement, the **required `counts` cross-check** (the truncated-artifact
  refusal), duplicate ids/keys inside the artifact, and the graph shape are checked
  before anything is written (**WI-12**).
- **G6 — the response tells the operator what did not travel.** `skipped`,
  `derived`, `dropped`, `source` and `state_report` are members of the success
  body, so "restored" never has to be read as "identical" (**WI-13**, §10.1).
- **G7 — no new surface beside the route.** No §11 code, no `StoreError` variant,
  no `/changes` kind, no `ENGINE_ENDPOINTS` row, no method family, no golden vector
  (**WI-1**, **WI-13**, **WI-14**, §5.4).
- **G8 — read-only in the ways a write must still be.** No registry write, no
  annotation write, no derived-index swap, no policy decision, no authorship
  invention (**WI-9**, **WI-15**, INV-WI-7).

### 2.2 Non-goals (each is a refusal, not a deferral)

| # | not doing | why |
| --- | --- | --- |
| **N-WI-1** | **merging an artifact into a wiki that already holds content** | A merge is a conflict-resolution contract: duplicate `(wikiId, factKey)` with different values, two documents claiming one id, two revisions of one document, and a state that is neither the source's nor the target's. v1's precondition is the opposite — **the wiki does not exist** (**WI-2**) — and a merge needs its own gate. |
| **N-WI-2** | **re-allocating ids ("remap") to import into a warm store** | It is the coherent mode for a *mirror pull*, not for a *restore*: every citation, every `NextSection` endpoint and every `attests_replaced_*` coordinate must be rewritten, `Fact.uid` changes, and a re-export can never be compared to the artifact again. **Parked as a second `id_mode`** (D-WI-1's alternative, SP-WI-2), not refused forever. |
| **N-WI-3** | **a whole-store restore, a checkpoint loader, or an "import the durable artifact" route** | That is `open` (`durable-store-spec.md` §2.5), restores **everything**, is not portable across stores or versions, and hands a consumer the on-disk format — which is not a wire contract (the export refused the same thing as A-EX-6). |
| **N-WI-4** | **declaring, migrating or importing ontology types** | §1.3 item 7 and `WX-6(e)`: the registry is **store-global** and keyed with no wiki term (`store.rs:1372`), so an import that declared a type would mutate **other wikis'** vocabulary. Annotations do not travel (**WI-9**, D-WI-5). |
| **N-WI-5** | **restoring ontology instances/annotations** | They are not in the artifact (`D-EX-6`: the accessor is type-scoped and wiki-blind) and writing an `:Ont_*` row requires the type to exist **and** the identity to exist, i.e. a declaration first — which N-WI-4 refuses. The gap is stated, not papered over. |
| **N-WI-6** | **restoring rules, waivers or the wiki's settings record** | None is in the artifact: rules/waivers are excluded by `WX-6` (§4.9 policy records), and the settings record (`:WikiSetting`, rows 42–44, landed **after** `WX-6` was written) is a `:WikiSetting` node, not a document, so the item stream does not carry it. **A restored wiki has no compilation settings until the shell re-applies them** — named in §10.2 and SP-WI-1. |
| **N-WI-7** | **re-deriving an approval's event chain, or re-running `approveFact`** | The op, the caller, the order and the replaced row's provenance *as an event* are not in the artifact (`WX-12(h)`); re-running an approval on the target would need the coordinate to be **invalid there**, which it is not. **WI-10**: the record lands inert. |
| **N-WI-8** | **restoring document history or a revision log** | The store keeps the current revision only (`N-EX-8`); the artifact carries one revision per document. A restore is a snapshot restore, never a history restore (**WI-5**). |
| **N-WI-9** | **importing embeddings, or calling an embedding provider** | Embeddings are derived and are not exported (`WX-6`); making an import depend on a provider would make restore fail exactly when a provider is missing (FS-13). **WI-11**: the vector leg is empty for a restored wiki until a later re-embed pass; the lexical sidecar **is** rebuilt by the restore writer (it is the store's own derived artifact and is rebuilt on open). |
| **N-WI-10** | **a byte cap on the request, or a per-item size bound** | The engine has none anywhere (**`P-1` OPEN**, `docs/defects.md:174`), and the export inherits the same gap on the response side. An import body is the artifact's items, so it inherits **the same** gap; inventing a cap here would be a write-side contract hidden inside a restore unit (the export's R-EX-10 argument in reverse). |
| **N-WI-11** | **paging, a resumable cursor, or a staged upload session** | A transaction cannot span requests, so a resumable import either gives up atomicity or invents a staging area — a second source of truth. **WI-4**, D-WI-3. |
| **N-WI-12** | **deciding who may import, or storing the importer** | The engine holds no user credentials and does no authorization (`gnosis.md` §4.6; the A1/C5 posture; the export's N-EX-10). It requires the boot's transport token and the family's `caller`/`authorship` **shape**, records the artifact's own per-record `author`/`authorship`, and **stores no importer identity** — a gap stated in **WI-15** and owed to the shell's audit. |
| **N-WI-13** | **repairing the artifact** | An import that "fixes" a dangling citation, a duplicate key or a missing `doc-head` would silently mutate the evidence. A malformed artifact is a **400** naming the field, and the operator's remedy is a better artifact (**WI-12**). |

### 2.3 What this is for — the missing half of the backup, and what it is *not*

- **The primary use is disaster recovery.** With import, a user who loses a store
  *and its checkpoint* can rebuild each wiki from its artifact, in
  citation-dependency order, and verify the result by re-exporting and comparing
  content (§10.2). **Without import, an artifact is a copy nobody can load**, which
  is exactly the half-backup `D-EX-7` refused.
- **The secondary use is an engine-served mirror**, which `D-EX-7` named as
  *upgradable* by import: a local instance pulls a published wiki's artifact and
  restores it, and the shell renders from **its own engine** instead of from the
  JSON. That mode is legal in v1 **only into an empty store**, because the restored
  wiki keeps the source's ids (**WI-3**); a warm store needs the parked remap mode
  (N-WI-2).
- **What it is not.** Not a merge, not a sync, not a two-way reconciliation, not a
  migration between record formats, not a re-approval, not a repair, and **not a
  byte-for-byte copy**: it reproduces **state**, and it names every field it could
  not reproduce (§10.1). It is also **not a replacement for the durable
  checkpoint**, which remains the only restore that brings back history.

---

## 3. The contract clauses

**The wire shape, stated once.**

```
POST /wikis/:id/import                                    (route_bijection() row 46, POST-only)

{ "schemaVersion": 1, "idFormat": "opaque-string-v1",
  "payload": {
    "caller": "alice",                                          // the import's OWN provenance
    "authorship": { "source": "…", "authority": "…" },           // (shape-checked, echoed, never stored)
    "format": "provident-graph/1", "format_version": 1,
    "wiki": { "wiki_id": "wiki-1", "name": "Field notes" },     // wiki_id MUST equal :id
    "watermark": "1234",                                        // provenance only
    "counts": { "documents": 12, "facts": 40 },                 // REQUIRED, verified
    "ontology": { …the export's store-scoped summary… },        // optional, echoed
    "items": [ { "kind": "document", "document": { … } },
               { "kind": "fact",     "fact":     { … } } ],     // open by kind
    "dryRun": false } }

→ 200 { "imported": { "wiki": {wiki_id, name}, "documents": 12, "facts": 40 },
        "by": { "caller": "alice", "authorship": { …echoed… } },
        "skipped": { "items": 0, "kinds": [] },
        "derived": { "edge_states": 34, "revision": 0 },
        "dropped": { "attestation_bindings": 0,
                     "annotations": "not-exported", "instances": "not-exported" },
        "source": { "watermark": "1234", "revision_max": 7,
                    "ontology": { …echoed, or null… } },
        "state_report": [ { "document_id": "doc-3", "state": "Published",
                            "unresolved": 2 } ],
        "rows": 52, "cursor": "1287", "valid": true }

→ 200 (dryRun) { …, "rows": 52, "cursor": null, "valid": true }   // nothing written
→ 400 top-level { "code": "validation_error"|"invalid_envelope", "message": … }
→ 409 top-level { "code": "conflict", "message": … }             // wiki or id or fact key exists
→ 502 top-level { "code": "engine_error", "message": … }         // an undecodable stored item
→ 503 top-level { "code": "persistence_unavailable", "message": … }  // the fenced handle
→ 401 top-level { "code": "unauthenticated", "message": … }      // transport, not a §11 row
```

| # | clause | what the consumer may rely on | cites |
| --- | --- | --- | --- |
| **WI-1** | **THE ROUTE, ITS POSITION AND ITS FRAME** | `POST /wikis/:id/import` is **one** row, appended **after row 45** as **row 46**, over **one** new distinct path, with **one** `.route(` registration in the bin's `router()`. It is **POST-only** and is **not** an eighth two-verb path (`TWO_VERB_PATHS` stays `[&str; 7]`), so the identity is **`46 rows = 39 paths + 7`**. `:id` is the wiki and is **authoritative**: the body's `payload.wiki.wiki_id` must equal it, and a mismatch is **400 `validation_error`** naming both. **The frame is the batch's, not a method family's** (§14.10 clause 1): the two F2 header fields (`schemaVersion`, `idFormat`) plus a **bespoke `payload`** — **no `method` token, no `args`, no decoder family, no `ENGINE_ENDPOINTS` row, no golden vector**. A method token would buy a `wire/import.rs`, a one-variant `ImportMethod` enum with its `FromStr`/`Display` bijection and unknown-method arm, and a conformance cell — for a route with one shape. | §14.10 clause 1; §14.11.1's append discipline; `src/server.rs::route_bijection`; §5.1 |
| **WI-2** | **WHAT AN IMPORT IS — AND THE ONE PRECONDITION** | An import **reconstructs one whole wiki, under the artifact's own identity, into a store that does not already hold that wiki.** The precondition is stated as a fact the request can check: **no wiki with `:id` exists**. If one does, the import is **409 `conflict`** with nothing written — *no merge, no append, no "resume"* (N-WI-1). The artifact must be **whole-wiki**: every document the wiki had and every fact, as the export serves them; a caller that holds only some pages of an export does not hold an artifact (**WI-12**'s `counts` check is what catches it). The wiki record is created by the import (`{wiki_id, name}` from `payload.wiki`), so a caller never needs a prior `POST /wikis`. | §14.14 clause 5; `WX-5`; §4.1.2 |
| **WI-3** | **IDENTITY IS PRESERVED, AND THE STORE'S COUNTERS MOVE PAST IT** | The restored wiki keeps the artifact's **`wiki_id`**, every **`document_id`** and **`node_id`**, and every **`(wiki_id, fact_key)`** — **no id is re-allocated and no reference is rewritten**: `NextSection`/`doc-head`/`doc-end` endpoints, fact citations and `attests_replaced_*` coordinates all still name what they named. Because the store allocates `doc-{N}`/`wiki-{N}` from a per-store monotonic `Meta{name:"id"}` counter (`src/relate/mod.rs:303`, `ID-SCHEME-RECONCILE-MONOTONIC`), the import **advances that counter** to at least `max(N)+1` over every imported id that matches the store's own scheme, inside the same transaction, so the next `createDocument` cannot collide. Any id that is **already present** in the store — a `Doc.doc_id` or a `Wiki.wiki_id` (the `doc_id`/`wiki_id` unique constraints, `ontology-surface-spec.md` §1.4) — is a **409 `conflict`** naming the id, with nothing written; an id that does not match the store's scheme needs no counter move because allocation can never produce it. | `ID-SCHEME-RECONCILE-MONOTONIC`; `store.rs:5167`/`:5054`; `src/relate/mod.rs:303`; `ontology-surface-spec.md` §1.4 |
| **WI-4** | **ONE TRANSACTION, WHOLE WIKI, NO CURSOR** | The import is **one** relate transaction over **one** request: the wiki, every document, every fact, every `:Change` row and the counter advance commit together or **none of them does**. A refusal therefore leaves **no wiki, no document, no fact, no row, no cursor move, no floor move, no lexical entry and no counter move** (INV-WI-1). **There is no resumable cursor and no staging area** (N-WI-11): a transaction cannot span requests, and a partial wiki is the one state a restore must not produce. **Retry is therefore simple and must be stated**: after a *failed* import a retry is a clean first attempt (nothing persisted); after a *successful* one a retry is **409 `conflict`** (WI-2), never a duplicate (INV-WI-9). **The cost is named, not hidden:** a large import holds the store's write path for the length of one transaction, and it writes one row per record (WI-14) — the unit owes a bench (§9.3). | `durable-store-spec.md` §2.4 (atomic commit); `commit-batched-writes-review.md` §3 item 1; §14.10 clause 3 |
| **WI-5** | **REVISION IS HISTORY, NOT STATE** | A restored document is **born at revision 0 with its graph** — the shape `approveFact` already uses for its attestation document (§12 decision 2's C4b/L4, `store.rs:7650`) — and takes **one** `create_document` row, **no** `update_document` row and **no** revision bump. The artifact's `revision` is **not restored**: it counts the source's committed changes, which the import did not replay, so writing it would assert a history that does not exist here. It is **echoed once** as `source.revision_max` (the largest `revision` in the artifact) for provenance. **Consequences, stated:** a re-export of the restored wiki shows `revision: 0` for every document (§10.1); no `base_revision` precondition applies **to** an import, and a precondition **after** it is the ordinary `§4.1.4` rule against the restored revision. A restored **fact** has a **fresh `last_seq`** — the `seq` of its own import row, never a value the artifact carried (`FactView` has no such field, `WX-4`/F-16) — so a consumer chains its first `updateFact` precondition on the **import's** token, not on anything from the source. | `gnosis.md` §4.1.1/§4.1.4; `durable-store-spec.md` §2.6; `store.rs:7650` (the born-at-0 shape); `WX-4`; `SHOULD-P1` |
| **WI-6** | **STATE IS AN INITIAL CONDITION, NOT A TRANSITION** | A document's `state` (`Draft`/`Published`/`Archived`) lands **as the artifact records it**, on the created row, with **no `publish`/`unpublish`/`archive` replay**: no `InvalidState` can arise from the artifact's own state, no `UnresolvedReference` can refuse the import, and `revision`/`updated_at` are not moved by a transition that never ran. This is legal because a restore is **not** a transition — the state machine governs *edges between* states (`gnosis.md` §4.1.1), and a restored row's state is its **initial condition**, the same argument the attestation document's birth uses. **What the import owes instead of a gate:** the response's **`state_report`** names **every restored document whose stored references the publish gate would now refuse** — a `link`/`embed`/`crosslink` edge stored `BROKEN`/`STALE`, or a non-cross-wiki reference whose target is not live (`try_publish_document`, `store.rs:6053-6206`) — with the count per document. A `PUBLISHED` restored document can therefore legitimately carry an unresolved reference **exactly as it did on the source instance**; the engine reports it rather than pretending the wiki is consistent, and the ordinary consistency reads (§4.4.4) show the same rows. **`ARCHIVED` is terminal after import** exactly as anywhere else: a later `publish` is `409 invalid_state`, and no unpublish is offered. | `gnosis.md` §4.1.1, §4.4.3; `store.rs:6053` (the gate), `:6179` (the transition); `commit-batched-writes-review.md` §3 item 3 (report, not block); D-WI-2 |
| **WI-7** | **FACTS: THE PAIR, THE VALUE, THE GROUNDING, AND A FRESH TOKEN** | A fact lands under the artifact's own identity — **`(wiki_id, fact_key)`** is the store's natural key and its `Fact.uid` (`store.rs:7172`), so no key is re-derived and no collision is possible once WI-2 holds. Its **`value`, `citations` (order and dedup preserved), `authorship` and `updated_at`** land verbatim; `citations` must be **non-empty** (the minimum-citation invariant, `gnosis.md` §4.3.2) and **every citation must resolve** — the home document and node inside the wiki, and every cited `(document, node)` inside the artifact (WI-8 for the cross-wiki case). A duplicate `(wiki_id, fact_key)` **inside the artifact** is **400 `validation_error`** naming the key; a fact whose home document or node is not in the artifact is the same refusal. `last_seq` is **regenerated** as the `seq` of the fact's own row (WI-5). **`updated_at` is the artifact's**, not `now()`: it is a stored value, it is what the source's read served, and the store's own "non-decreasing" rule for fact updates is a rule about *updates*, not about a restore. | `gnosis.md` §4.3.1/§4.3.2; `er-01-fact-write-review.md` §3/§8/§10.1; `er-02-fact-lifecycle-review.md` C1/C4; `store.rs:7087`/`:7172` |
| **WI-8** | **CROSS-WIKI CITATIONS ARE NOT FOLLOWED, NOT REMAPPED, AND MUST RESOLVE** | A citation the artifact marks **`cross_wiki: true`** names a coordinate **outside this wiki**; the import **never remaps it** (WI-3 makes that unnecessary) and **never inlines or creates** the other wiki's content. It is restorable **iff the cited `(document_id, node_id)` resolves on the target store** — i.e. the other wiki has already been restored — and otherwise the import is **400 `validation_error` naming the citation and the missing wiki**, with nothing written. **The reason is mechanical, not cautious:** the fact read computes `cross_wiki` by looking the cited document's wiki up, and an **absent** document yields `wiki_id: null, cross_wiki: false` (`src/facts/mod.rs:362-371`) — so a dangling external citation would be **mislabelled as intra-wiki**, which is worse than a refusal. **The operational consequence is stated in §10.2:** a complete disaster recovery restores wikis in **citation-dependency order**, and a 400 naming a missing wiki is the signal to restore that one first. | `src/facts/mod.rs:362-371`; `store.rs:7087` (the citation gate); `WX-12(i)`; D-WI-8 |
| **WI-9** | **ANNOTATIONS, INSTANCES AND THE REGISTRY DO NOT TRAVEL** | The import writes **nothing** to the ontology: no type/property/constraint declaration, no migration, no tombstone, no version bump, no `:Ont_*` annotation row, no dirty-flag move, and **no revalidation**. The artifact's `ontology` summary (WX-5/v) is **provenance** and is echoed as `source.ontology`; it is never applied, because the registry is **store-global** with **no wiki term** (`store.rs:1372`; `WX-6`) and a declaration would mutate **other wikis'** vocabulary. **The gap, stated plainly:** a restored wiki has **no node-type annotations and no instance rows** — the export cannot carry them (`D-EX-6`), so a mirror of a wiki renders without instance properties, and an imported document's identity is not typed. A consumer that needs them re-applies them through the ontology surface after declaring any missing type (§10.2 step 8). **Custom constraints are not a restore risk:** they are label-scoped to annotations (`ontology-surface-spec.md` §5.1/§5.6), and the import writes none — so the closed validation set for an import is the **seven native constraints** (`INIT_CONSTRAINTS`, satisfied by WI-3) plus the graph shape and the fact rules. | `WX-6`; `D-EX-6`; `ontology-surface-spec.md` §1.4, §3.1, §5, §6.4; `store.rs:1372`, `:3566` |
| **WI-10** | **AN IMPORTED ATTESTATION IS AN INERT RECORD** | A fiat attestation arrives as an **ordinary document** (WX-5(ii): `approveFact` writes a real `:Doc`), and the import restores it as **exactly that**: title, tags, graph and content node land; **the eleven `attests_*` binding/audit fields do not**. **Only `approveFact` writes them** (§12 decision 2's C4b/H1: *the record is bound, not tagged*), and an import that wrote them would be a **second writer of an approval's binding** — it could mint an assertion for **any** coordinate, with a chosen `attests_caller`/`attests_reason`/`attests_replaced_*`, and with **no approval event and no row**. That is a forgeable audit record, and the engine's whole claim about approvals rests on the binding having exactly one writer. **What a reader therefore sees after a restore:** the attestation document as a normal (deletable) document with its title, tags and reason text; and the **fact it named reads WITHOUT an `attestation` block**, because the block is derived from the coordinate's document carrying `attests_wiki`/`attests_fact` — which it no longer does. **The loss is reported** (`dropped.attestation_bindings`), it is in §10.1's "cannot" list, and D-WI-4 prices the alternatives (verbatim binding; refusing such documents; a future "imported" marker on the block). | `commit-batched-writes-review.md` §12 decision 2 (C4b H1/L4/M2/M3); `engine-wire-contract.md` §14.10 clause 8; `store.rs:7650`; `src/store/mod.rs:205-240` |
| **WI-11** | **DERIVED FIELDS ARE RE-DERIVED, NEVER IMPORTED** | Three fields are **derived**, and the import **drops what the artifact says** and lets the store produce its own: **(i) an edge's `state`** — the artifact carries the *exporter's* derivation at its watermark, so the import writes the edge with **no state** and the store derives it against the **restored** store (a target that is live here is `RESOLVED`, one that is not is `BROKEN`, an `embed` whose snapshot differs is `STALE`; `store.rs:12274`, `gnosis.md` §4.4.2). Importing the artifact's `Resolved` verbatim would assert liveness nobody checked. **(ii) embeddings** — not exported and not imported (N-WI-9): a restored node has **no vector**, so the vector leg returns nothing for the restored wiki until a re-embed pass; the response says so (`dropped: …` carries no vector claim, §10.1 states it). **(iii) the lexical sidecar** — the store's own derived index, rebuilt for the restored documents inside the import's transaction (`replace_lexical_doc`; the boot rebuild is the backstop), so BM25 finds a restored fact/document immediately. | `gnosis.md` §4.2.3, §4.4.2; `§4.2.7.2` (derived never authoritative); `store.rs:12274`; `WX-6` |
| **WI-12** | **THE ARTIFACT IS VALIDATED, NOT TRUSTED** | Before anything is written, and inside the transaction: **`format` must be `"provident-graph/1"` and `format_version` `1`** (anything else is 400 `validation_error` naming the pair — there is no `unsupported_format_version` code and none is invented); **`payload.wiki.wiki_id` must equal `:id`** and **every document's `wiki_id` must equal it** (a foreign document is the same 400); **`counts` is required and verified** — `counts.documents` must equal the number of `document` items and `counts.facts` the number of `fact` items, and a mismatch is **400** naming both numbers, which is **the truncated-artifact refusal** and the only integrity check the format affords; **duplicate `document_id`s or `(wiki, fact_key)`s inside the artifact are 400**; **each document's graph must satisfy the store's shape rule** — *exactly one `doc-head` and one `doc-end`* — **unless it is empty**, which is the legal state of a freshly created document (WI-5, §1.3 item 1), and an empty graph lands empty. **The item stream is open by `kind`**, symmetrically with the export's consumer rule (WX-11(e)): an item whose `kind` the import does not recognise is **skipped and named in `skipped.kinds`**, never a refusal — which is what lets a later item family (instances, settings) be additive. **Paging members are ignored if present** (`limit`, `cursor`, `complete`, `retry`), so a single-page export body can be posted with its head intact. | `WX-5`, `WX-11(e)`, `WX-8`; `store.rs:5471-5486`; `durable-store-spec.md` (the empty-create note); §4.3 |
| **WI-13** | **THE OUTCOME SET IS EXISTING ROWS, AND `dryRun` IS THE PREVIEW** | The §11 table **stays 24 rows** and `StoreError` **24 variants**. The set is complete for this route and every member is an existing row: **`400 validation_error`** (the artifact's shape, the format pair, the id/count/key/graph checks, and the cross-wiki miss of WI-8) and **`400 invalid_envelope`** (the F2 frame itself — the batch's own decode posture, §14.10 clause 1); **`409 conflict`** (the wiki exists, an id exists, or a precondition of the store's own commit rejects the write); **`502 engine_error`** (an item that cannot be decoded into a `Document`/`FactView`); **`503 persistence_unavailable`** (the fenced handle, `store_error`'s one mapping, `port.rs:1545-1550`); **`401 unauthenticated`** (transport, never a §11 row). **`invalid_state` and `unresolved_reference` are deliberately absent** — no transition runs (WI-6) — and **`engine_unavailable` (FS-8) is absent** because the route never gates on READY. **`dryRun: true`** runs the whole executor and the post-state pass and then **rolls back**: the body is the same modulo `cursor: null`, nothing persists, and a preview's ids are the ids the real import will use (they are the artifact's — WI-3 — so unlike the batch's preview this one is byte-meaningful). | §11; §14.5; `port.rs:1545-1550`; §14.10 clauses 1/5/6; `RESERVED-ERRVARIANTS-DISCIPLINE` |
| **WI-14** | **THE ROWS, THE FEED AND THE CURSOR** | The import writes **one `:Change` row per imported record** — `create_document` for each document and `create_fact` for each fact, in artifact order (documents then facts, `WX-8`), each with its own `seq` and **the same row shape the equivalent single write produces** (`create_document`'s row names no nodes or edges — it is a creation; `create_fact`'s row names the fact's home node) — **inside the import's transaction**, reusing the landed kinds: **no new `kind` is added and the closed set stays 21**. **Why per record and not one row:** a single import row would need a new kind (a `/changes` schema change), a `nodeIds` list of every node in the wiki, and it would tell a connected shell *"something happened"* without telling it what — where per-record rows let `GET /changes?since=<prior>` frame the creates the import actually performed (§14.10 clause 4's rule, applied to a restore). **The response's `cursor` is the last row's `seq`** (the batch's high-water mark) and `rows` is the count. **The cost is stated:** an import that writes more rows than the retention window (**256**) moves the floor past them, so any live cursor on that store gets the ordinary **`resync_required`** on its next read — correct behaviour for a burst of writes, and the reason a connected shell must be told the import happened at all. | `store.rs:4850` (`write_change_on`); §14.10 clause 4; `durable-store-spec.md` §2.15; `WX-2`'s row-vocabulary; `er-01`/`er-02`'s kind set |
| **WI-15** | **AUTHORIZATION, ATTRIBUTION, AND WHAT THE ENGINE DOES NOT DECIDE** | The route requires the boot's **Bearer token** like every non-exempt row (only `GET /engine/status` is exempt); a token-less request is the closed **`401 unauthenticated`** and **not** a policy decision. **The import takes the family's provenance shape:** `payload.caller` and the A1 `payload.authorship` (`{source, authority}`) are **required**, and a missing or malformed one is **400 `invalid_envelope`** — the same posture `createFact`/`approveFact` take (§14.8 clause 1, §14.10 clause 8), so an import is not the one write that can be issued anonymously. **The engine records what the artifact said and nothing about who imported it:** a document's `author` and a fact's `authorship` are the artifact's own values (restored verbatim, WI-3/WI-7); the `:Change` rows carry no caller field; and the import's `caller`/`authorship` are **shape-checked and echoed back** in the response's `by` member **but written to no row** — like the CRUD family's `caller`, which is accepted and not persisted. **So "who imported this wiki, and when" is a shell-side audit obligation** — the export's `WX-2` residual, in the write direction — and the one place a future unit could add a stored field if the shell needs it (SP-WI-3). **Nothing in this contract implies the engine decides who may import**, and nothing may read the restored `author`/`authorship` as the importer's. | `gnosis.md` §4.6; `engine-wire-contract.md` §14.5, §14.8 clause 1, §14.10 clause 8; `WX-2`'s residual; `commit-batched-writes-review.md` §3 item 4 |

---

## 4. The wire surface (the design's questions, answered)

### 4.1 Why this route, and why not a batch op or a family

**The route is `POST /wikis/:id/import`, with the wiki in the path.** Three
alternatives were real and each is refused for a reason the codebase supplies:

- **An `importWiki` op on `POST /batch`.** The batch is the **editing** surface:
  eight methods, each with its single-write args, per-op preconditions compared to
  the **pre-batch** state, ≤ 100 ops / 1 MiB (`§14.10` clauses 2/5/6). A restore has
  no pre-batch state, cannot express "create at revision 0 with a graph" or "state
  as an initial condition", and a 300-document wiki would span three batches — the
  first of which leaves a partially restored wiki (D-WI-3). **And the batch would
  not save a census row:** it is already row 34; adding the op widens `BATCH_METHODS`
  (8 → 9), a contract change of its own, for a semantics the batch cannot hold.
- **A method token / a `wire/import.rs` family.** A family costs an enum with a
  `FromStr`/`Display` bijection, an unknown-method arm, a codec and conformance
  cells — the export refused the same cost for a read (§4.1 there). Here the
  *frame* (an F2 envelope's two header fields) is worth having and the *method
  token* is not, and `POST /batch` is the landed proof that the frame alone is
  legal: `{schemaVersion, idFormat, payload:{…}}` with a bespoke `payload`.
- **`POST /wikis/import` (a static path beside `/wikis/:id`).** A static segment
  next to a parameter segment is a routing hazard with no benefit, and it loses the
  property the family has everywhere else: **the path names the resource, and the
  body must agree with it** (WI-1's `:id` check).

**One path, one registration, one row, one AUTH row** — the census arithmetic of
§5.1 is the mechanical form of "one POST route", not a preference.

### 4.2 The request and the response

**The request is the artifact, assembled — plus the family's provenance.** A caller
holding an export's pages concatenates them into **one head** plus **the union of the
items**, keeps `format`, `format_version`, `wiki`, `watermark`, `counts` and
(optionally) `ontology`, and posts that with exactly one thing that is **not** from
the artifact: the import's own `caller`/`authorship` (WI-15 — the family's shape, so an
import is not the one write that can be issued anonymously, and the one field pair the
response echoes rather than stores). The paging members are accepted and ignored
(WI-12), so a **single-page** export body can be posted nearly as-is. Nothing else is
invented: every other key is one the artifact already has, which is what makes "the
export's consumer is the import's producer" true rather than aspirational.

**`counts` is required, and it is the one integrity check the format affords.**
`counts.documents`/`counts.facts` are the **wiki's** numbers, computed in the export's
own window (`WX-5(iv)`, the E1-4 rule), so comparing them to the assembled items
catches the failure that matters in a backup path — a **truncated artifact**, one
page missing — at the cost of one integer comparison. It cannot catch a corrupted
*body* (there is no checksum; that is `N-EX-9`'s canonicaliser decision and is not
this contract), and the document says so.

**The response reports the five differences, by name** (G6):

| member | what it says |
| --- | --- |
| `imported` | the wiki (`wiki_id`, `name`) and the counts that landed — equal to the verified `counts`. |
| `by` | the import's own `caller`/`authorship`, **echoed back for the shell's audit** and stored nowhere (WI-15). |
| `skipped` | items whose `kind` the import does not know (WI-12) and their kinds — the additive-family seam, made visible. |
| `derived` | how many edge states the store re-derived (WI-11) and the `revision` every document landed at (**0**). |
| `dropped` | the **count** of attestation bindings not written (WI-10), and the two fixed strings `"not-exported"` for annotations and instances — so "the artifact never carried them" is distinguishable from "the import lost them". |
| `source` | the artifact's `watermark`, its largest `revision` (`revision_max`) and its `ontology` summary — **provenance**, echoed so a consumer can file the artifact against its restore. |
| `state_report` | one row per restored document whose stored references the publish gate would refuse (WI-6), with the unresolved count — **empty** is the normal case, and a non-empty one is a statement about the *source*, not a failure. |

`rows` (the number of `:Change` rows) and `cursor` (the last row's `seq`) close the
body; `valid: true` is the batch's word for "the post-state pass ran and passed"
(§14.10 clause 3), kept because the same discipline is what makes a refused import
leave nothing.

### 4.3 The artifact as the input, and what is not a promise

**The input is the export's output, minus the paging.** That is the whole
compatibility claim, and it has three consequences worth pinning:

1. **The item bodies are the export's bodies.** A document item is the **`result`
   member of `GET /documents/:id`** (the C4b `attests_*` fields included — which is
   *how* WI-10 can see them and drop them); a fact item is the **E1 `FactView`**
   (`FactView` has no `last_seq`, which is why WI-5 regenerates one). No second
   serialisation exists on either side — the import decodes what the export
   encoded, with the same decoders (`D-EX-1`'s argument, in the other direction).
2. **`kind` is open on both sides.** The export tells consumers to ignore an
   unknown kind (`WX-11(e)`, `T-EX-18`); the import **skips** one and names it. A
   later `instance` or `settings` item family therefore ships **additively on both
   halves at once** (SP-WI-1).
3. **The artifact is not authoritative about anything derived.** `state` on an
   edge, `last_seq`, embeddings, annotations and the ontology body are all excluded
   or re-derived (WI-11). A consumer that treats the artifact as a store dump will
   be wrong in exactly those five places — which is the same sentence as `INV-EX-7`
   (*no second source of truth*) read from the write side.

### 4.4 Identity, and what happens to every internal reference

**Nothing is rewritten, because nothing is re-allocated** (WI-3). Stated per
reference class, because "no rewrite table" is a claim that must be checkable:

| reference | what a restore does | why nothing can break |
| --- | --- | --- |
| `doc-head` / `doc-end` edges | restored as the artifact's edges, with their endpoints | both endpoints are nodes of the **same** document, which lands whole; the shape rule is validated (WI-12) |
| `NextSection` (and every intra-document edge) | restored verbatim | the document id and node ids are unchanged, and `N.key` is `doc_id/node_id` (`store.rs:5566`), so the key is the artifact's |
| fact **home** (`Fact.document_id`/`node_id`) | restored verbatim | the document and node are in the artifact; a home that is not is a 400 (WI-7) |
| fact **citations** (intra-wiki) | restored verbatim, order and dedup preserved | the cited `(doc, node)` is in the artifact; a miss is a 400 (WI-7) |
| fact **citations** (`cross_wiki: true`) | restored verbatim, **never followed, never remapped** | the coordinate must resolve on the target or the import refuses (WI-8) |
| `attests_replaced_document`/`_node` | **not written at all** (WI-10) | there is no binding to dangle; the values are reported as dropped |
| `Fact.uid` (`wiki\u{1f}fact_key`) | the artifact's own pair (WI-3) | the wiki id and the key are preserved, so the uid is unchanged |
| `Doc.doc_id` / `Wiki.wiki_id` | the artifact's own ids (WI-3) | unique-constraint collisions are a 409 before anything is written |

**The counter, precisely.** After the import, `Meta{name:"id"}` must be
`≥ max(N)+1` for every imported id of the form `doc-{N}` or `wiki-{N}`; the import
advances it with the same `MERGE … SET m.next = …` shape the allocator uses
(`src/relate/mod.rs:303-315`), inside the transaction, in one write. An imported id
that does **not** match the scheme (a future `uuid-v4` artifact) needs no move,
because the allocator can never produce it — the counter is a *scheme-specific*
guard, and the clause says so rather than pretending the counter is a global
namespace.

### 4.5 State, and what the store's own gate would say

**Landed as recorded, reported where the gate would object** (WI-6). The reason is
not convenience: `publish`'s gate reads the **stored** reference states
(`try_publish_document`), and a source instance can hold a `PUBLISHED` document
whose `link` has since gone `BROKEN` (delete the target, the edge flips, the
document stays published — `§4.4.3`). **A replay would make exactly those wikis
unrestorable**, i.e. the backup would fail for the state that most needs recovering.
So the import lands the state and reports the objection, and the operator sees a
`state_report` they can act on (fix the reference, unpublish, or accept that the
restored wiki reproduces the source's own inconsistency). The two rejected
alternatives are priced in D-WI-2.

### 4.6 Facts, and the two things a restore must not invent

**A restored fact's `last_seq` is its own import row's `seq`** (WI-5) — a **fresh
token** in the target's value space. The artifact cannot carry one (`FactView` has
no such field) and `SHOULD-P1` says why it must not: `last_seq` and a `commitToken`
live in two value spaces, and a token that travelled between stores would let a
precondition "succeed" against a row it never observed. **A restored fact's
`updated_at` is the artifact's**, which is the one timestamp a restore *can* keep
(it is a stored field, and the store's non-decreasing rule is an update rule). The
same holds for a document's `created_at`/`updated_at`: the restore writer writes the
artifact's values, because they are content-adjacent provenance and nothing in the
engine derives them from a clock it must re-read.

**Citations are the grounding set, and a restore may not thin it.** WI-7 keeps the
set and its order; WI-8 refuses rather than dropping a cross-wiki entry. The
alternative — restore the fact without the unresolvable citation — would silently
change the fact's grounding evidence, which is a **value change**, and a restore
that changes values is not a restore.

### 4.7 `dryRun`, and why a preview is meaningful here

The batch's `dryRun` (§14.10 clause 6) validates, rolls back and returns zero
tokens; the import's is the same, **and more useful**, because the ids are the
artifact's (WI-3): a preview's `imported`/`state_report` are the ones the real call
will produce, so an operator can see the state report, the skipped kinds and the
dropped bindings **before** committing a destructive whole-wiki write. The preview
carries `cursor: null` (there is no row) and the same `rows` count it *would* write.

---

## 5. Census delta and the pinned assertion sites

### 5.1 The delta at the import unit's own base (the export unit's tree)

**The base is the export unit's landed tree, not `main`.** `feat/wiki-export-unit`
@ `1f36e73` carries **45 rows / 38 distinct paths / 39 live registrations / 44
non-exempt AUTH**, executed **283**, caps **400** as `[97,40,31,45,92,40,55]`. The
settings unit's rows 42–44 and the export's row 45 are **in that tree**, so this
route is **row 46** and the figures below are stated against it. *(If the landing
order changes — e.g. this unit is authorised before the export merges — the unit
re-derives every figure from its own base; §5.2's site list is the durable artifact,
the numbers are a dated reading.)*

| figure | at base | after | derivation |
| --- | --- | --- | --- |
| `route_bijection()` rows | **45** | **46** | one row appended after row 45 (`POST /wikis/:id/import`). **The row count is the authority.** |
| distinct paths | **38** | **39** | one new path; the route is POST-only, so it is **not** an eighth two-verb path — `TWO_VERB_PATHS` stays `[&str; 7]`, and `46 − 39 = 7` holds. |
| live `router()` registrations | **39** | **40** | one `.route(` per new path; the pre-growth `+1` "one legacy path registered twice" term is unmoved. |
| non-exempt AUTH rows | **44** | **45** | rows − 1 (`GET /engine/status` stays the single exemption). |
| `ENGINE_ENDPOINTS` | **11** | **11** | CRUD table only; no CRUD path is added (WI-1). |
| §11 wire codes / `code_table()` | **24** | **24** | WI-13's argument; every outcome is an existing row. |
| `StoreError` variants | **24** | **24** | same. |
| closed `/changes` `kind` set | **21** | **21** | WI-14 reuses `create_document`/`create_fact`; no kind is added. |
| `BATCH_METHODS` | **8** | **8** | the batch allowlist is untouched; import is not an op (D-WI-7's refused alternative). |
| `INIT_CONSTRAINTS` | **7** | **7** | no eighth constraint. |
| `registrySchemaVersion` | **3** | **3** | no record-format change (WI-9 writes no registry state). |
| `P-IM-44` cases / executed / cap | **97** / **97** / **97** | **99** / **99** / **99** | the matrix is `NON_EXEMPT_ROWS × 2` plus its near-miss corpus; one new row is **one more column**, i.e. `+2`; the row is **cap-equal**, so its cap follows its executed count (§5.3). |
| `P-IM-48` cases / executed / cap | **92** / **92** / **92** | **94** / **94** / **94** | `+2` on the seam/corpus row; cap-equal again. |
| `AUTH_EXECUTED_TOTAL` | **283** | **287** | `+2 +2` in the capped layer (`283 + 4`), plus the conformance target's uncapped `+2` ⇒ **`+6` across the instruments** (§5.3). |
| `AUTH_CAP_TOTAL` / `pinned_caps` | **400** / `[97,40,31,45,92,40,55]` | **400** / `[99,40,31,41,94,40,55]` | the two cap-equal rows move and `P-IM-47` is the offset: `99+40+31+41+94+40+55 = **400**` (§5.3). |

**The arithmetic, checked rather than invented:** **`rows 46 = paths 39 + 7`**
two-verb paths — `/documents`, `/documents/:id`, `/wikis`, `/ontology/instances`,
`/wikis/:id/rules`, `/wikis/:id/waivers`, `/wikis/:id/settings`
(`TWO_VERB_PATHS` `[&str; 7]`). Import adds **one POST-only path**, so the
difference stays **7**; then **`registrations 40 = paths 39 + 1`** (the one legacy
path registered twice) and **`AUTH 45 = rows 46 − 1`**.

### 5.2 The pinned assertion sites the unit must re-pin

**This is the list a unit actually goes red on**, modelled on
`wiki-export-review.md` §5.2 (which is itself modelled on the settings review's
§6.1). It is **not** "three docs figures": the route census is asserted in code and
in tests across the files below, and **a name can appear twice for two different
constants** — which is how a composition-only note misses a bare literal. **Line
numbers are this pass's readings at the base** (the export unit's tree, `1f36e73`);
the *symbol* is the durable anchor and the Implementer re-derives the number.

| site / literal | now | after | where (reading at the base) |
| --- | --- | --- | --- |
| `route_bijection()`'s table | 45 rows | **46** | `src/server.rs::route_bijection` (the table) **and** its own doc block above it (which states 45/38/39/44 and the unmoved set) |
| the bin's `router()` | 39 `.route(` | **40** | **`fn router`, `src/bin/gnosis_server.rs`** (the counted registration span; the export's own append comment is the last one today) |
| `TOTAL_ROWS` | **45** | **46** | `tests/auth_transport_conformance.rs:183`, `tests/props_auth.rs` (**two** independent copies) |
| `NON_EXEMPT_ROWS` | **44** | **45** | `tests/auth_transport_conformance.rs:187`, `tests/props_auth.rs` |
| `NON_EXEMPT_ROWS`, **parsed from source** | **44** | **45** | `tests/props_gnosis_server.rs:942-945` (the census probe asserts the literal for **both** AUTH files) |
| `ROUTER_ROUTE_CALLS` | **39** | **40** | `tests/auth_transport_conformance.rs:198`, `tests/props_auth.rs` (`props_gnosis_server.rs` **parses** it from source, so it needs no edit) |
| `DISTINCT_PATHS` | **38** | **39** | `tests/auth_transport_conformance.rs:210`, `tests/props_auth.rs` |
| `TWO_VERB_PATHS` | `[&str; 7]` | **unmoved** | `tests/auth_transport_conformance.rs:216` — **the import is POST-only and must not be added here**; a unit that adds it has mis-modelled the route |
| the request-encoding partition | 14 terms `= 44` (`… + CLASS_EXPORT_READ = 1`) | **15 terms `= 45`**, one new class **`CLASS_IMPORT_WRITE = 1`** | `tests/auth_transport_conformance.rs`'s `CLASS_*` constants and the identity assertion (a bespoke-payload **write** is not a CRUD envelope, a batch or a record write; the batch has its own class, so an import does too) |
| `P-IM-44` cases | **97** | **99** | `tests/props_auth.rs`'s corpus-size message; the matrix is `NON_EXEMPT_ROWS × 2` plus the near-miss corpus, and its cap equals its executed count |
| `P-IM-44` cap / `B_AUTH_IM44` | **97** | **99** | `tests/props_auth.rs:313`, and `pinned_caps[0]` at `:3846` |
| `P-IM-48` cases / cap | **92** | **94** | `tests/props_auth.rs:317` (`B_AUTH_IM48`), `:356` (`AUTH_EXECUTED_IM48`), `pinned_caps[4]`, and `tests/auth_transport_conformance.rs`'s message |
| `AUTH_EXECUTED_TOTAL` | **283** | **287** | `tests/props_auth.rs:376` — the sum reads `97 + 35 + 8 + 12 + 92 + 26 + 13 = 283`; the two matrix rows move, so the total gains **4** |
| `AUTH_CAP_TOTAL` / `pinned_caps` | **400** / `[97,40,31,45,92,40,55]` | **400** / `[99,40,31,41,94,40,55]` | `tests/props_auth.rs:387`, `:3846` |
| the **offset** cap that holds `Σ caps = 400` | `P-IM-47` **45** | **41** | `pinned_caps[3]` — executed `12`, so a 41-cap leaves 29 cases of headroom; **a unit that raises a cap without naming its offset lands a red register** (§5.3) |
| `IN_FORCE_ROWS` — the **composed** constant | composition, `= 45` after `EXPORT_ROW_GROWTH` | **`+ IMPORT_ROW_GROWTH = 1`** | `tests/a2_override_routes_conformance.rs:243-258` — the unit **adds its own term** (`IMPORT_ROW_GROWTH`), it does not hand-edit the sum |
| `IN_FORCE_ROWS` — the **bare** literal | **45** | **46** | `tests/props_a2.rs:331` (a **second, independent** constant of the same name; asserted at `:1261`, `:1606`, and in the message text that also reads the path count) |
| the 405-class message | `(44 − 4 − 11 = 29)` | `(45 − 4 − 11 = 30)` | `tests/a2_override_routes_conformance.rs:951-959`'s assertion message |
| `p_im_3`'s bare literals | `45` / `38` / `7` / `39` | `46` / `39` / `7` / `40` | `tests/props_gnosis_server.rs`'s route-bijection probe |
| `table.len() == 45` | **45** | **46** | `tests/gnosis_server_conformance.rs`, `tests/ontology_live.rs`, `tests/blind_p2_gnosis_server_greens.rs`, `tests/batched_writes.rs`, `tests/blind_batch_greens.rs`, `tests/blind_a2_override_routes_greens.rs`, `tests/blind_auth_transport_greens.rs`, `tests/blind_wiki_export_greens.rs` |
| the **derived-sum** site | expression `… + 1` (after `WIKI-EXPORT`) | **the expression gains `+ 1`** and the message reads `46` | `tests/ontology_surface_conformance.rs:3888-3896` — the expected value is a **sum** (`PRE_ONTOLOGY_ROWS.len() + … + WIKI_EXPORT_ROW_GROWTH`), so **only the expression gains this unit's term and only the message text is stale**; it is **not** a pinned row count and must not be "fixed" as one |
| the other row **sum messages** | `… = 45` | `… + 1 = 46` | `tests/blind_a2_override_routes_greens.rs:265`, `tests/blind_batch_greens.rs:416`, `tests/blind_auth_transport_greens.rs:1434-1477`, `tests/blind_ontology_facts_greens.rs:4133-4144` |
| the docs' own census cells | 45/38/39/44 | 46/39/40/45 | `docs/decisions.md` (this unit's row), `engine-wire-contract.md`'s **new `§14.15` appendix**, `docs/HANDOFF.md`'s notice |

**Two names are deliberately listed twice** (`IN_FORCE_ROWS` composed *and* bare;
`TOTAL_ROWS`/`NON_EXEMPT_ROWS`/`DISTINCT_PATHS`/`ROUTER_ROUTE_CALLS` in **both** AUTH
files) because **two different constants carry each name**, and `NON_EXEMPT_ROWS`
appears **three** times once the parsed probe is counted. A composition-only note
reaches green and reddens a later unit — which is exactly what happened to the
export's E1b pass (§5.2 there).

### 5.3 The AUTH registers: **+4 in the capped layer, +6 across the instruments**

The base is the **export unit's** vector, so this unit's move is the same size the
export's was:

| instrument | row | cases at base | after | capped? |
| --- | --- | --- | --- | --- |
| `tests/props_auth.rs` | `P-IM-44` (the on-path matrix, `NON_EXEMPT_ROWS × 2` + corpus) | **97** | **99** | **yes** — cap `97 ⇒ 99` |
| `tests/props_auth.rs` | `P-IM-48` (the seam/corpus row) | **92** | **94** | **yes** — cap `92 ⇒ 94` |
| `tests/auth_transport_conformance.rs` | the on-path probe (`401` + `200`, one pair per non-exempt row) | 44 pairs | **45 pairs** | **no** — the target carries no cap |

So: **`AUTH_EXECUTED_TOTAL` `283 ⇒ 287`** in the capped layer (`+2 +2`), and
**`+2`** in the conformance target — **`+6` executed across the AUTH instruments**,
of which **four** are inside the ≤ 400 budget.

**The re-budget, as a rule and as arithmetic.** Two cap-equal register rows move
(`P-IM-44` `97 ⇒ 99`, `P-IM-48` `92 ⇒ 94`), adding **4** to `Σ caps`; the layer's
ceiling is `Σ caps = 400` (with `AUTH_CAP_TOTAL` pinned at exactly 400), so the move
is **offset, not absorbed**: **`P-IM-47`'s cap goes `45 ⇒ 41`** (executed `12`, so 29
cases of headroom remain) and the vector lands **on 400** — checked, term by term:

`99 + 40 + 31 + 41 + 94 + 40 + 55 = 400` ✔

The executed total and the cap total therefore move for **different** reasons:
executed `283 ⇒ 287`, caps `400 ⇒ 400`. **A unit that raises a cap without naming
its offset lands a RED register** — the PBT audit reads the sum.

**The AUTH class sum** (`§14.11.1`'s identity, as the export's E1b errata restated
it) becomes **fifteen terms `= 45`** — one new term, **`CLASS_IMPORT_WRITE = 1`**,
written out:

`11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 4 + 6 + 1 + 1 = 45`

The docs identity in `engine-wire-contract.md` `§14.11.1` and in the new `§14.15`
must be restated with it; **that prose is a site**, not a comment.

### 5.4 What does not move, and why (the no-new-code argument, restated as a census)

`ENGINE_ENDPOINTS` **11** (no CRUD method, WI-1) · §11 codes **24** and `code_table()`
**24** and `StoreError` **24** (WI-13: every outcome has a row — the five the import
uses, plus the envelope's own `invalid_envelope` decode code and the transport `401`)
· the closed `kind` set **21** (WI-14 reuses two landed kinds) · `BATCH_METHODS` **8**
(the allowlist is untouched) · `INIT_CONSTRAINTS` **7** · `registrySchemaVersion` **3**
· `OVERRIDE_ENDPOINTS`/`OverrideMethod` **4 / 4** · the golden vectors (§12 of the
wire contract) — **no new literal**, because this route has **no method token and no
codec**, so V-1…V-8 are untouched and no new vector is owed.

---

## 6. Invariants

| # | invariant | why / cites |
| --- | --- | --- |
| **INV-WI-1** | **A refused import writes nothing at all.** For any refusal, the entire observable set — the wiki list, every document, every fact, the `/changes` length, `change_cursor()`, `retention_floor()`, the ontology's `version`/counts/`valid`/`errors`, and the lexical leg — is **bit-identical** to the pre-request state, and no id counter moved. | WI-4; `durable-store-spec.md` §2.4; T-WI-14, T-WI-19; P-WI-3 |
| **INV-WI-2** | **Identity is the artifact's, and the store's counters can never collide with it.** After a successful import, every `wiki_id`/`document_id`/`node_id`/`(wiki_id, fact_key)` is the artifact's; `Meta{name:"id"}` is `≥ max(N)+1` over every imported scheme-matching id; and no allocation that happens afterwards can produce an imported id. | WI-3; `ID-SCHEME-RECONCILE-MONOTONIC`; T-WI-4; P-WI-1 |
| **INV-WI-3** | **State is restored; history is not.** A restored document sits at `revision 0`; a restored fact's `last_seq` is its own row's `seq`; the artifact's `revision` and any token exist only as echoed provenance (`source.revision_max`). | WI-5; §4.1.4; T-WI-5; P-WI-2 |
| **INV-WI-4** | **No gate is skipped by being "a restore".** Every document satisfies the store's graph shape (or is empty by creation); every fact's home and every intra-wiki citation resolves; every cross-wiki citation either resolves or the import refused; the seven native constraints hold; nothing in the ontology registry changed. | WI-7/WI-8/WI-9/WI-12; `commit-batched-writes-review.md` §3 item 3; T-WI-8, T-WI-9, T-WI-18 |
| **INV-WI-5** | **Derived fields are re-derived; stored fields are restored.** Edge `state`, embeddings and the lexical sidecar are the **target's**; `created_at`, `updated_at`, `title`, `tags`, `author`, `state`, the graph and a fact's `value`/`citations`/`authorship` are the **artifact's**. A field in neither list is a **defect in this contract**, not a judgement call for the Implementer. | WI-5/WI-11; §4.2.7.2; T-WI-11; P-WI-5 |
| **INV-WI-6** | **An imported approval is not an event.** No `attests_*` field is written by an import; an imported attestation document is an ordinary document; and a fact whose coordinate is one reads **without** an `attestation` block. | WI-10; §12 decision 2 (C4b/H1); T-WI-10 |
| **INV-WI-7** | **The ontology is untouched.** No declaration, migration, tombstone, annotation write, version bump or dirty-flag move; the registry before and after is identical. | WI-9; `store.rs:1372`; T-WI-18; P-WI-5 |
| **INV-WI-8** | **Attribution is the artifact's; the importer's identity is not stored.** A restored document's `author` and a fact's `authorship` are the source's values; the import's own `caller`/`authorship` are **required, shape-checked and echoed**, and written to **no** row; the engine makes **no** policy decision. | WI-15; `gnosis.md` §4.6; T-WI-20 |
| **INV-WI-9** | **Idempotence by refusal.** A second import of the same artifact into the same store is `409 conflict` with nothing written; a retry after a **failed** import is a clean first attempt. There is no path by which one artifact produces two wikis or a duplicated record. | WI-2/WI-4; T-WI-22 |

---

## 7. Risks and alternatives

### 7.1 Risks

| # | risk | mitigation / status |
| --- | --- | --- |
| **R-WI-1** | **The restore writer is a second writer of `Doc`/`Fact` rows**, so it can produce a state the single-write routes would refuse (a `PUBLISHED` document with a broken reference; a revision-0 document with a full graph). | That state is **reachable today** (`approveFact` births a revision-0 document with its graph; a published document goes `BROKEN` when its target is deleted), so the writer is not inventing a state class — it is reproducing one. It reuses the transaction-aware helpers for the shape/home/citation checks and runs the batch's post-state pass; the states the gates would object to are **reported** (WI-6). If a later unit finds a state the engine cannot represent, the import must refuse rather than extend the range. |
| **R-WI-2** | **A long import blocks the store's write path.** One transaction over a large wiki holds the write lock for its duration, and WI-14 writes one row per record. | Named, not mitigated: the unit owes a bench (§9.3). The alternative is non-atomic (refused, D-WI-3) or a staging area (a second source of truth, refused). An operator restoring a 10 000-document wiki should expect a pause and a floor jump. |
| **R-WI-3** | **Retention churn.** An import of *n* records writes *n* rows; with retention 256, the floor can jump past every live cursor, so a connected shell gets `resync_required`. | Correct behaviour for a burst of writes (`durable-store-spec.md` §2.15), and the reason a shell must be told an import happened. Stated in WI-14; the response's `cursor` lets the shell resume **after** the import rather than at the floor. |
| **R-WI-4** | **The truncated artifact.** A caller assembles pages by hand; a missing page is a wiki with a hole. | WI-12's **required `counts` check** is the only defence the format affords, and it catches exactly this class. It cannot catch a corrupted body (no checksum; that is `N-EX-9`'s canonicaliser decision, out of scope). The recovery story (§10.2) makes "verify `counts`" a step. |
| **R-WI-5** | **The artifact is not authoritative about derived fields, and a consumer may treat it as a dump.** | §4.3 item 3 + WI-11: every field the artifact is **not** authoritative about is named (edge `state`, `last_seq`, embeddings, annotations, the ontology body), the response lists what it re-derived or could not apply, and the consumer obligation in the drafted appendix (§14.15) says so. |
| **R-WI-6** | **Cross-wiki restore order is a dependency the operator must discover.** | WI-8 makes the failure **loud and nameable** (400 naming the missing wiki) rather than silent (a mislabelled citation), and §10.2 gives the order as a step. The alternative — accepting a dangling citation — is refused because the read cannot represent it honestly (§1.3 item 6). |
| **R-WI-7** | **A restored approval looks exactly like a local one** to a reader who has the fact's view but not the import's response. | WI-10 removes the binding entirely, so the fact reads **without** a block (there is nothing to mistake); the document survives as an inert record. The remaining confusion is only "why is this document here?", which its title (`Attestation: …`) answers. The alternative (verbatim binding) is the one that would create a forgeable look-alike. |
| **R-WI-8** | **The vector leg is empty after a restore**, so a hybrid query silently loses its dense half. | N-WI-9/WI-11: stated in the response, in §10.1 and in the recovery story; the lexical and graph legs work immediately (the sidecar is rebuilt). A re-embed unit is the follow-up, and it is **not** this one (a provider dependency in a restore path would fail exactly when a provider is missing). |
| **R-WI-9** | **The wiki's settings, rules and waivers are not in the artifact**, so a restored wiki has none. | N-WI-6 states it; §10.2 step 8 makes re-applying them a step; SP-WI-1 records the additive fix (a `settings` item kind, legal now that the item stream is open). **This is a gap this proposal found, not one it creates** — `WX-6` predates the settings unit's landing. |
| **R-WI-10** | **Id preservation makes the import unusable in a warm store.** | That is the **stated precondition** (WI-2/WI-3), not a surprise: a warm-store import needs the parked remap mode (N-WI-2, SP-WI-2). The disaster case — the primary consumer — is always a cold store. |
| **R-WI-11** | **A caller can mint arbitrary documents and facts** through the import (it is a write with a bearer token). | True of every write route and unchanged: the engine records, the shell authorizes (WI-15). What the import does **not** add is the ability to mint an **approval** (WI-10) or an **ontology declaration** (WI-9) — those two are the capabilities whose single-writer property carries the trust. |
| **R-WI-12** | **`revision: 0` on every restored document may surprise a consumer** that used `revision` as "how edited this is". | Stated in WI-5/§10.1 and echoed in the response (`derived.revision`). `revision` was never a content metric — it is the optimistic-concurrency token (§4.1.4) — and a restore is not an edit history. |

### 7.2 Alternatives, and why each is refused or parked

| # | alternative | disposition |
| --- | --- | --- |
| **A-WI-1** | **Replay the public single-write routes** (`createDocument` → `updateDocument` → `publish` → `createFact`) inside one transaction | **Refused as v1's mechanism** (D-WI-6): it cannot preserve ids, revisions, timestamps, state-as-initial-condition or `author`/`authorship` beyond what the routes accept, it **requires vectors** the artifact does not carry, its fact route **refuses** a cross-wiki citation, and a `publish` replay makes a published-but-broken source wiki **unrestorable**. It remains the honest *reconstruction* mode if the user prefers "no second writer" over fidelity — which is exactly the trade D-WI-6 asks about. |
| **A-WI-2** | **An `importWiki` op on `POST /batch`** | **Refused.** The batch is an editing surface: 8-method allowlist, ≤ 100 ops / 1 MiB, preconditions against pre-batch state. A restore has no pre-batch state, and > 100 records needs several batches → a partially restored wiki (§4.1). |
| **A-WI-3** | **A paged upload with a staging area or a resumable cursor** | **Refused for v1.** A transaction cannot span requests; a staging area is a second source of truth; a per-document cursor gives up atomicity (D-WI-3). Parked, not refused forever, if a wiki is ever too large for one body (SP-WI-4). |
| **A-WI-4** | **Stream the artifact in as SSE or chunked frames** | **Parked.** It is a transport for the *same* body and would add a frame family for a write — a bigger contract than this one, and the export's own SSE stream is parked for the same reason (A-EX-2). |
| **A-WI-5** | **Import into an existing wiki, merging** | **Refused** (N-WI-1). A merge is a conflict-resolution contract: duplicate keys with different values, two revisions of one document, a state that is neither side's. |
| **A-WI-6** | **Remap ids so the import works in any store** | **Parked as a second `id_mode`** (D-WI-1, SP-WI-2). It is the coherent mode for a mirror pull into a warm store, and it is a different contract: a bijection table, a rewrite of every internal reference, and a re-export that can never be byte-compared. |
| **A-WI-7** | **Import the artifact's edge `state`, `last_seq`, embeddings and annotations verbatim ("the artifact is the truth")** | **Refused** (WI-11). Those fields are derived on the exporter, and the export itself says they are not part of the wiki's authoritative structure (`WX-6`, §4.2.7.2). Writing them would assert liveness, freshness and grounding nobody checked on the target. |
| **A-WI-8** | **Refuse any wiki whose artifact contains an attestation document** | **Refused** (D-WI-4's third option). It makes exactly the wikis that carry a fiat approval — i.e. the ones with an audit trail worth keeping — **unrestorable**, which is the worst possible gap for a backup. |
| **A-WI-9** | **A container (zip/tar + a manifest + a checksum) as the import's input** | **Parked with the export's A-EX-8.** A container is a canonicaliser decision of its own cost (`WCS-9`) and a restore-format decision; the paged artifact is the contract, and a consumer may wrap it. |
| **A-WI-10** | **Serve the import as a `POST /wikis/:id/restore`**, on the theory that "restore" is the honest word | **Refused on a census and a habit, not on taste:** the wire family's verbs are its own vocabulary (`import` is what the artifact's consumers say, and `D-EX-7` named the unit "import"); a second path for a synonym would cost a row and a path for nothing. The document uses "restore" for the **operation** and "import" for the **route**, and says so once (§0). |

### 7.3 Unverified in this pass (marked, not assumed)

| # | item | why it could not be verified here |
| --- | --- | --- |
| **U-WI-1** | **That a restore writer can reuse the transaction-aware validation helpers as-is** (`create_document_tx`'s shape check, `create_fact_tx`'s home/citation resolution, `derive_edge_state`) rather than reimplementing them | a code reading of `store.rs:5167`, `:5471`, `:7087`, `:12274` says the helpers take a `&mut Connection` and are callable inside the import's transaction; this pass **did not write or run** the composition. If a helper turns out to allocate ids or take the change lock internally, the unit must factor it, and that is a code-shape finding, not a contract change. |
| **U-WI-2** | **The cost of one transaction with *n* `write_change_on` calls and *n* trims** | not measured; the bench is owed (§9.3). `write_change_on` computes a predicted seq and trims per call (`store.rs:4850`), and 1 000 calls in one transaction is the number the unit must produce before any "the import is slow" claim is answered. |
| **U-WI-3** | **Whether `Meta{name:"id"}`'s `MERGE … SET m.next = …` inside a caller's transaction is safe against a concurrent writer** | the allocator's doc block says `:memory:` is single-writer and the durable path is one writer per store (`src/relate/mod.rs:294-301`), i.e. the **single-writer posture** the export's R-EX-1 also assumes. A second writer process would break both; the unit's cell must at least assert the counter after a restart. |
| **U-WI-4** | **Whether a lexical-sidecar write inside the import transaction is visible after a crash-reopen** | the sidecar is rebuilt at open (the relate cutover's `RELATE-CUTOVER-D-3-LANDED`), so the *backstop* is a rebuild, not a restore guarantee; the cell can only assert the immediate in-process read. |
| **U-WI-5** | **The `state_report`'s exact predicate** | this pass read `try_publish_document` (`store.rs:6053-6206`): stored `BROKEN`/`STALE` on a reference edge, a non-cross-wiki reference whose target is not live, and a `STALE` community containing one of the document's nodes. The last term depends on community state, which the export does not carry (communities are derived) — so a restored document **cannot** reproduce a community-staleness block, and the unit must decide whether to report it as "unknown". Flagged, not decided here. |
| **U-WI-6** | **That `updated_at` on a restored fact can be older than `created_at` on its document** | the store never compares the two; a source instance can already produce that ordering (a fact created before its home document was last updated). Stated so a test does not invent an ordering invariant the engine does not have. |
| **U-WI-7** | **The export's contract text at this branch's `main`** | `docs/specs/wiki-export-review.md` on `main` is **revision 4**; **REVISION 5** (the E1b fix pass and errata **E4**, §15) exists only on `feat/wiki-export-unit` @ `1f36e73`. This proposal cites the clause ids (stable) and reads the errata from that branch, the same way the export review read the settings review from `spec/wiki-compilation-settings` at `6fa2a1d` (its U-6). |

---

## 8. Decisions for the user

**Eight decisions are the owner's.** Each is stated as the question, the
**recommended** answer first, and **the cost of the alternative** — because a
recommendation without its price is not a decision aid. The items this document
settles itself are listed in §8.2 so the list above is not padded.

### 8.1 The eight

| # | question | **recommended** | the alternative, and its cost |
| --- | --- | --- | --- |
| **D-WI-1** | **Identity: preserve the artifact's ids, or re-allocate them?** (And with it: does an import target an **absent** wiki or an **existing** one?) | **Preserve.** `wiki_id`, `document_id`, `node_id` and `(wiki_id, fact_key)` land unchanged; the store's `id` counter advances past every imported scheme-matching id; the target wiki must **not exist** and any id collision is a 409 (WI-2/WI-3). **Why:** a restore's job is to make the artifact's references mean the same thing, and preservation is what lets `NextSection`, `doc-head`/`doc-end`, citations and `attests_replaced_*` survive with **no rewrite table** and no provenance loss. It is also the only mode that lets a consumer **verify** a restore by re-exporting and comparing (§10.1). **Cost accepted:** the import cannot be used in a warm store (R-WI-10). | **Remap.** Every reference is rewritten through a bijection (edge endpoints, citations, `Fact.uid`, and `attests_replaced_*` — which may name a document that is not in the artifact and must then dangle). **The price:** the engine must either **store** the mapping (a second identity = a second source of truth, `§4.2.7.2`) or return it and let the consumer hold it; a re-export can never be compared to the artifact again (every id differs), so the drift oracle and the round-trip check both die; and the rewrite is a new failure class (a missed reference is a silent corruption). **It is the right mode for a mirror pull into a warm store**, which is why it is parked as a mode (SP-WI-2), not refused forever. |
| **D-WI-2** | **Document state: replay the transitions, land everything `DRAFT`, or land the recorded state as an initial condition?** | **Land the recorded state as an initial condition, and report the gate's objections** (WI-6). No transition runs; `revision`/`updated_at` do not move; the response's `state_report` names every restored document whose stored references the publish gate would now refuse. **Why:** `PUBLISHED` and `ARCHIVED` are part of the state a backup exists to preserve, and a **published-but-broken** document is a state the source instance can genuinely hold (§4.4.3) — replaying would make exactly those wikis unrestorable. The engine already reports rather than blocks reference states in the one multi-write surface it has (`commit-batched-writes-review.md` §3 item 3). | **(a) Replay.** Create at `DRAFT`, then `publish`/`archive` in document order. **The price:** a source wiki with one published document whose link broke **cannot be restored at all** (`UnresolvedReference` aborts the whole transaction); every restored document gains **two more revisions** and a `updated_at` of *now*; and the state you get is the gate's opinion, not the source's. **(b) All `DRAFT`.** **The price:** the restored wiki is a **draft** wiki — publishing is the Astral-push precondition (§4.1.1), so a restored "live" corpus silently becomes un-pushed, and the operator must re-publish every document by hand (and a broken one will refuse then, which is the delay, not the fix). |
| **D-WI-3** | **Atomicity: one transaction for the whole wiki, or per-document with a resumable cursor?** | **Whole wiki, one transaction, no cursor** (WI-4). A refusal leaves nothing; a retry after failure is a clean attempt; a retry after success is a 409. **Why:** a restore that stops halfway leaves a wiki that is neither the source's nor a valid target — every citation may dangle, counts lie, and no consumer can tell how far it got. Atomicity is also what makes "verify by re-export" possible at all. | **Per-document with a cursor.** **The price:** a failed import leaves a **partially restored wiki** that looks like a real one (documents exist, facts may dangle, `counts` disagree); the caller must reconstruct progress from a cursor the engine has no record of; and each document's write is a separate commit, so a "restored" wiki can be observed half-written by any reader — including a `GET /wikis/:id/export`, which would serve a corrupt artifact to the next backup. The only thing it buys is a smaller transaction (R-WI-2), which is a performance concern with a bench, not a correctness one. |
| **D-WI-4** | **Fiat attestations: restore the binding verbatim, import as an inert record, or refuse such documents?** | **Import as an inert record** (WI-10). The document lands; the eleven `attests_*` fields do not; the fact reads **without** an `attestation` block; the response counts what was dropped. **Why:** only `approveFact` writes the binding, and that single-writer property is what makes the record mean *"an operator approved this, here, then"*. An import that wrote it could mint an approval for **any** coordinate with a chosen approver and a chosen `attests_replaced_*`, with **no event** — a forgeable audit record in a surface every consumer trusts. **Cost accepted:** a restored wiki loses its fiat assertions (the fact reads as ordinary), and the reason/replaced coordinate survive only as the document's own text. | **(a) Verbatim binding.** **The price:** the import becomes a second writer of an approval's binding, i.e. a **fabrication path** (R-WI-11), and the C4b/H1 rule — *the record is bound, not tagged* — stops being true. Acceptable only if import is **operator-only** (like `POST /engine/maintenance`, part of no consumer interface) **or** the read gains an `imported` marker so a reader can tell a local approval from a restored one — both are bigger contracts than this one (SP-WI-3). **(b) Refuse.** **The price:** a wiki that ever used a fiat approval becomes **unrestorable** — the backup fails for exactly the wikis whose audit trail matters most. |
| **D-WI-5** | **Annotations: what does a restored wiki do about node types and instance properties?** | **Nothing in v1 — they do not travel, and the response says so** (WI-9). The artifact carries no instances (`D-EX-6`) and only an ontology **summary** (`D-EX-5`), and writing an `:Ont_*` row would require a type declaration, which would mutate **other wikis'** vocabulary (`WX-6(e)`). **Cost accepted:** a restored wiki renders **without** instance properties, and its identities are untyped until the consumer re-applies them through the ontology surface after declaring any missing type (§10.2 step 7). | **Import them.** **The price:** it needs (i) the export to carry them (**a new accessor with a wiki term, a join, a pinned order and a count** — the work `D-EX-6` priced and deferred), (ii) **declarations** on the target for every type used, which is a cross-wiki mutation of the store-global registry (`WX-6(e)`), and (iii) a new item kind on both halves. It is a unit of its own, and it lands **after** the export can serve them (SP-WI-1). |
| **D-WI-6** | **Does the import write through the normal single-write routes, or through a new transactional restore surface?** | **A new transactional restore surface at the store layer** (`import_wiki_tx`), reusing the landed transaction-aware validation helpers and the batch's post-state discipline — **not** a new *wire* surface (the route is the only wire addition). **Why:** §1.3's six readings are each a thing the public routes **cannot express** (ids, a graph at creation, `created_at`/`updated_at`, state as an initial condition, a cross-wiki citation, `attests_*`); a restore built out of them is a *different* wiki wearing the artifact's name. The new writer is not a licence to skip gates: it **calls the same checks** and is the **second** caller of a shape the engine already has (born-at-revision-0-with-a-graph, `approveFact`). | **Replay the public routes** (A-WI-1). **The price, item by item:** ids re-allocated (so D-WI-1's preserve answer becomes impossible, and every reference is rewritten); no graph at creation → a `create` + an `update` per document, needing **vectors the artifact has no source for**; `revision 1` instead of `0`; `created_at`/`updated_at` = now; state replayed (so D-WI-2(b) or (a)'s price applies); facts with cross-wiki citations **refused**; `author`/`authorship` partly lost. Its one real merit — **no second writer** — is why it is the honest choice if the user prefers a *reconstruction* over a restore; the trade is fidelity for a smaller write surface. |
| **D-WI-7** | **The wire shape: one POST, a batch op, or a paged/staged upload?** | **One POST, batch-shaped frame (`schemaVersion` + `idFormat` + a bespoke `payload`), no method token, no cursor** (WI-1, §4.1). One row, one path, one registration, one AUTH row; `dryRun` included. **Why:** it is the only shape the landed surfaces support without inventing a family (the export's argument, mirrored), and it is the only one that can be atomic. | **(a) A batch op.** **The price:** `BATCH_METHODS` 8 → 9, a semantics the batch cannot hold (pre-batch preconditions, ≤ 100 ops, 1 MiB), and a partially restored wiki for any wiki over the op cap. **(b) A paged/staged upload.** **The price:** a staging area (a second source of truth) or a non-atomic import (D-WI-3's price), plus a new state machine for the session, plus a second route to poll it. |
| **D-WI-8** | **Cross-wiki citations: require the cited coordinate to resolve, restore it dangling, or drop it?** | **Require it to resolve; otherwise refuse the import with a 400 naming the citation and the missing wiki** (WI-8). **Why:** the fact read computes `cross_wiki` from the cited document's wiki, and an **absent** document yields `cross_wiki: false` — so a dangling external citation is **mislabelled as intra-wiki** (`src/facts/mod.rs:362-371`), which is a false statement rather than a gap. A refusal is loud, nameable and actionable (restore the dependency first). **Cost accepted:** a wiki that cites another wiki is restorable only after that wiki, so a full recovery has an **order** (§10.2). | **(a) Restore dangling.** **The price:** every such citation reads `wiki_id: null, cross_wiki: false` — an intra-wiki claim about a document that does not exist; the consistency surface and any consumer that branches on `cross_wiki` are then wrong. **(b) Drop the citation.** **The price:** the fact's **grounding set** changes — a value change, which is not a restore (WI-7). The honest fix for (a) is a stored cross-wiki flag on the citation, a **record-format change** of its own, which is why it is not smuggled in here. |

### 8.2 Settled here, not offered to the user (so the list above is not padded)

| # | settled | why it is not a choice |
| --- | --- | --- |
| **S-WI-1** | **The route and position**: `POST /wikis/:id/import`, **row 46**, one path, one registration, no family | the census arithmetic (§5.1) and §4.1's cost argument; any other shape costs more for the same semantics. |
| **S-WI-2** | **No new §11 code, no `StoreError` variant, no new `/changes` kind** | WI-13/WI-14: every outcome is representable, and the two landed kinds are the truthful ones. A new kind would be a `/changes` schema change for a burst of creates. |
| **S-WI-3** | **The route is not a read and does not claim read-only** | it writes; WI-2/WI-4 say what it writes and what it refuses to write (the registry, annotations, bindings, embeddings). |
| **S-WI-4** | **`counts` is required and verified; a mismatch is a 400** | it is the only integrity check the format affords, and a backup path without it cannot detect the truncated artifact (R-WI-4). |
| **S-WI-5** | **The item stream is open by `kind` on the way in as well as out** | symmetry with WX-11(e) is what makes a later family additive **on both halves at once**; a consumer that refuses an unknown kind would fork the format. |
| **S-WI-6** | **Paging members are accepted and ignored; the body is `payload`-shaped** | so a single-page export body is postable and a multi-page one is assembled by dropping `cursor`/`complete`; no new head keys are invented. |
| **S-WI-7** | **`dryRun` is in v1** | the batch's precedent (§14.10 clause 6) and the fact that a preview's ids are real (WI-3), so it is more informative than the batch's. A destructive whole-wiki write with no preview would be indefensible. |
| **S-WI-8** | **The importer is not recorded; the artifact's attribution is** | WI-15: the engine records, never arbitrates (`gnosis.md` §4.6), and adding a caller field to `:Change` is a `/changes` schema change (SP-WI-3). |
| **S-WI-9** | **No provider call, no embedding, no re-embed in this unit** | N-WI-9: a restore that needs a provider fails when the provider is missing (FS-13), which is the state a disaster recovery is most likely in. |
| **S-WI-10** | **A `PUBLISHED` restored document may carry an unresolved reference, and the response says which** | D-WI-2's recommendation; the alternative makes the wikis that need recovery most the ones that cannot be recovered. |

### 8.3 Future speculative features (the reversible additions)

**Recorded as speculative, not as open decisions.** Each is **additive**: it adds a
member, an item kind or a mode, and **none changes an existing clause, key or item
kind**. None is scoped, priced or promised here.

| # | feature | what would be added | why it is additive |
| --- | --- | --- | --- |
| **SP-WI-1** | **Instances, settings, rules and waivers as item kinds** | new `kind`s in the export's item stream (`instance`, `settings`, `rule`, `waiver`) and their import handling — the export work `D-EX-6` priced, plus the settings/rules records `WX-6`/R-WI-9 leave out | the item stream is **open by `kind`** on **both** halves (S-WI-5), so an unknown kind is skipped and named today; a later producer makes it meaningful with no breaking change. **This is where a restored wiki gets its annotations and its compilation settings back.** |
| **SP-WI-2** | **A remap `id_mode` for a warm-store mirror pull** | `payload.id_mode: "remap"` plus a bijection over document ids, a rewrite of every internal reference, and the mapping in the response (never in the store) | it is **additive to the body** (a new member with a default) and it changes no existing clause; it is a different **mode**, and D-WI-1 preserves the default. |
| **SP-WI-3** | **Recording the importer** | a caller/`authorship` on the import's rows or on an import record — a `/changes` or record-format decision of its own | it adds a field; it changes no count, kind or clause of this contract. Until it lands, the shell's audit is the record (S-WI-8). |
| **SP-WI-4** | **A paged or streamed upload with a staging surface** | a session/staging state and a second route to poll it, or an SSE frame family for the body | the **content** is unchanged (the same items), so it is an additive transport — parked for the day a wiki is too large for one body (A-WI-3/A-WI-4), never refused in principle. |
| **SP-WI-5** | **A container (zip/tar + manifest + checksum) as the artifact** | a wrapper format with a manifest and a checksum, produced by the consumer or by a later route | it wraps the pages; it changes nothing in the item bodies. It is the fix for R-WI-4's "cannot catch a corrupted body", and it is the export's A-EX-8 parked with it. |

**What is *not* in this list, and why:** D-WI-1's remap *as the default*, D-WI-3's
per-document cursor, D-WI-6's replay through the public routes and D-WI-4's verbatim
binding are **refused**, not speculative, because each one changes **what a
restored wiki is** — its identity, its atomicity, its gates or its audit record —
so re-opening one is a new gate-1 review, not an additive feature.

---

## 9. Test-shape plan

*This branch owes no test (`PBT-GATE-MANDATORY`'s docs-only exemption;
`engine-wire-contract.md` §14.1's precedent). The authorised unit owes the cells
below, derived from §3–§6 **alone** — a TestWriter must not read §7's rationale.*
**Namespace:** `T-WI-n` and `P-WI-n`, chosen because **`P-IM-nn` is the AUTH
register's namespace** (`P-IM-44`…`P-IM-48`) and a property row named `P-IM-*` would
collide with a cap row in exactly the way the export review's §5.2 warns about.

### 9.1 Red-first cells (behavioural, one clause each)

| # | cell | asserts |
| --- | --- | --- |
| **T-WI-1** | route and position (WI-1) | `route_bijection()` row **46** is exactly `("POST /wikis/:id/import", <its own handler>)`; row **45** is still the export and 42–44 the settings rows; the path is **not** in `TWO_VERB_PATHS` (`[&str; 7]`); the live `router()` carries one `.route(` for it; `GET /wikis/:id/import` is **405**; rows 1–45 byte-identical to their pre-unit values |
| **T-WI-2** | the minimal round-trip (WI-2, WI-5, WI-7; G1/G2) | an artifact of one document (a graph with one `doc-head`, one `doc-end`, two nodes, one `NextSection`) and one fact restores into an empty store; `GET /wikis/:id` and `GET /documents/:id` return the artifact's ids, graph, title, tags, author, state and `created_at`/`updated_at`; `GET /wikis/:id/facts/:key` returns the artifact's value, citations and `authorship`; the document's `revision` is **0**; a re-export's **content projection** equals the artifact's |
| **T-WI-3** | the target precondition (WI-2) | an existing `:id` ⇒ **409 `conflict`**, nothing written (the wiki's documents/facts unchanged, no row); `payload.wiki.wiki_id` ≠ `:id` ⇒ **400 `validation_error`** naming both; a document whose `wiki_id` ≠ `:id` ⇒ the same 400 |
| **T-WI-4** | identity and the counter (WI-3, INV-WI-2) | after importing an artifact whose ids are `wiki-7`/`doc-9`/`doc-10`, `createDocument` on the same wiki allocates **above** `doc-10`, and a second import of an artifact containing an existing `doc_id` is **409**; a store that already holds `doc-9` refuses, with nothing written |
| **T-WI-5** | revision and tokens (WI-5, INV-WI-3) | a source document at `revision: 7` lands at **0**; there is **no** `update_document` row for it in the feed; the response's `source.revision_max` is 7 and `derived.revision` is 0; a fact's `last_seq` equals its import row's `seq` (an `updateFact` with `precondition` = that seq succeeds; with `"0"` is 400) |
| **T-WI-6** | state as an initial condition (WI-6, D-WI-2) | three documents at `Draft`/`Published`/`Archived` land with exactly those states and `revision: 0`, with **no** transition row and **no** `updated_at` move; a `Published` document whose restored `link` target is absent lands `Published` **and** appears in `state_report` with `unresolved: 1`, while a `Published` document with live references does **not** appear |
| **T-WI-7** | `ARCHIVED` is terminal after import (WI-6) | a restored `Archived` document refuses `publish` with **409 `invalid_state`**; a restored `Published` document accepts `unpublish` and then refuses `publish` while its restored reference is broken (**422 `unresolved_reference`**) |
| **T-WI-8** | facts: home, grounding, duplicates (WI-7, INV-WI-4) | a fact whose home document/node is not in the artifact ⇒ **400**; an empty citation set ⇒ **400**; two items with the same `(wiki, fact_key)` ⇒ **400** naming the key; a valid fact lands with its citation **order** preserved and reads back identically (modulo `last_seq`, which is not in the view) |
| **T-WI-9** | cross-wiki citations (WI-8, D-WI-8) | (i) with the cited wiki **already restored**, a `cross_wiki: true` citation restores and reads `wiki_id` = the cited wiki, `cross_wiki: true`; (ii) with the cited wiki **absent**, the import is **400** naming the citation **and the missing wiki**, nothing written; (iii) the stored citation pair is never rewritten to the target's own wiki |
| **T-WI-10** | the attestation is inert (WI-10, INV-WI-6) | an artifact carrying an attestation document (title/tags/graph + all eleven `attests_*` fields, and a fact whose coordinate is that document's content node) restores the **document** with title, tags and graph; `GET /documents/:id` for it carries **no** `attests_*` field; the fact's view has **no** `attestation` block; `dropped.attestation_bindings` is 1; a raw-body scan for `attests_` over the stored document finds none |
| **T-WI-11** | derived fields (WI-11, INV-WI-5) | an artifact edge carrying `"state": "Resolved"` whose target is **absent** on the target lands with the store's own derivation (`BROKEN`), not `Resolved`; a restored document's nodes have **no** embedding (the vector leg returns nothing for the wiki); the lexical leg finds a restored document's title and a restored fact's key immediately after the commit |
| **T-WI-12** | artifact validation (WI-12, G5, R-WI-4) | `format: "other/1"` and `format_version: 2` ⇒ **400** naming the pair; `counts.documents: 3` with **two** document items ⇒ **400** naming both numbers (the truncated-artifact case); a document whose graph has **two** `doc-head` edges ⇒ **400**; a document with an **empty** graph ⇒ **200** (the legal create state); a body with `cursor`/`complete` present ⇒ accepted, members ignored |
| **T-WI-13** | the open kind (WI-12, S-WI-5) | an artifact whose items include `{"kind":"instance", …}` restores the documents and facts, **skips** the unknown item, and names the kind in `skipped.kinds`; the import never refuses the page for it |
| **T-WI-14** | atomicity (WI-4, INV-WI-1) | with a fault seam armed on the **last** fact, a five-record import leaves **no** wiki, **no** document, **no** fact, **no** `/changes` row, **no** cursor/floor move and **no** counter move; a retry with the seam disarmed then succeeds (**200**) |
| **T-WI-15** | `dryRun` (WI-13, S-WI-7) | `dryRun: true` returns the same `imported`/`state_report`/`skipped`/`dropped` body with `cursor: null`, and nothing persists (the wiki is 404 after it); the following real import returns the **same** body with a non-null `cursor` and `rows` |
| **T-WI-16** | the outcome set (WI-13) | a malformed F2 frame ⇒ **400 `invalid_envelope`**; a bad artifact ⇒ **400 `validation_error`**; an existing wiki/id ⇒ **409 `conflict`**; a fenced handle ⇒ **503 `persistence_unavailable`**; an undecodable item ⇒ **502 `engine_error`**; token-less ⇒ **401 `{code:"unauthenticated"}`** top-level; the §11 table still has **24** rows and `StoreError` still **24** variants (an enumerator assertion, not a grep) |
| **T-WI-17** | the feed and the cursor (WI-14) | after importing 3 documents and 2 facts, `GET /changes?since=<prior>` frames **five** rows — three `create_document`, two `create_fact`, in artifact order — each with its own cursor; the response's `cursor` equals the last row's `seq`; the closed `kind` set is still **21** |
| **T-WI-18** | the registry is untouched (WI-9, INV-WI-7) | `GET /ontology` before and after an import is **identical** (`version`, all four counts, `valid`, `errors`, the versions log); the import path contains **no** call to a declaration, a migration or `revalidate`; a `GET /ontology/instances` for every declared type returns nothing new |
| **T-WI-19** | no mutation on refusal, measured (INV-WI-1, P-WI-3) | for **each** refusal class (400/409/502/503) the full observable set — wikis, documents, facts, `/changes` length, `commit_epoch()`, `change_cursor()`, `retention_floor()`, the ontology block, the lexical hit list — is unchanged, and no counter moved |
| **T-WI-20** | attribution and the transport (WI-15, INV-WI-8) | a token-less request is **401**; a missing/malformed `caller` or `authorship` is **400 `invalid_envelope`**; the response echoes `by.caller`/`by.authorship`; a document's `author` and a fact's `authorship` after a restore are the **artifact's** values, not the caller's, and no stored row (document, fact, `:Change`, wiki) carries the importing caller; the route is in the non-exempt AUTH set (a `route_bijection()`-driven probe, so a later exemption turns it red) |
| **T-WI-21** | the empty artifact (WI-2, WI-12) | `items: []` with `counts: {documents: 0, facts: 0}` restores a wiki with **no** documents (`200`, `imported.documents: 0`), and the empty wiki is a legal state (the export's own empty-wiki rule, `WX-5`) |
| **T-WI-22** | idempotence and retry (INV-WI-9) | a second import of the same artifact into the same store ⇒ **409 `conflict`** with nothing written (the first restore is byte-identical before and after); a retry after a **failed** import ⇒ **200** with the same result as the first success would have had |

### 9.2 The property layer (five rows; the shape `PBT-GATE-MANDATORY` wants)

| row | property | why it is the right one |
| --- | --- | --- |
| **P-WI-1** | **identity and counter monotonicity** — for any artifact and any pre-existing store state, after a successful import every id is the artifact's, `Meta{name:"id"}` is strictly above every imported scheme-matching suffix, and a subsequent allocation never collides; for any *refused* import, no counter moved | INV-WI-2 cannot be established by one example: the collision class is a function of the store's prior history and the artifact's id set, which a generator can vary independently |
| **P-WI-2** | **round-trip content equality** — for any wiki the generator builds from the landed write routes, `export → import (empty store) → export` yields an item set equal on the **content projection** (§10.1) and differing only on the declared volatile set (`revision`, `watermark`, edge `state`, attestation blocks, `last_seq`); and the document set is never a strict subset | G1/G3/INV-WI-3; a single fixture cannot rule out a field class the projection forgot, and the *definition* of the projection is the thing to falsify |
| **P-WI-3** | **atomic refusal** — for any malformed artifact (a shape, count, id, key, graph or citation violation), the store's entire observable set is bit-identical to its pre-request state | INV-WI-1; the unit's whole safety argument rests on it, and the failure mode (a partial wiki) is invisible to a happy-path fixture |
| **P-WI-4** | **grounding** — for any artifact, every restored fact's citation list is exactly the artifact's (same members, same order, same dedup) and every intra-wiki citation resolves; no citation is dropped, added or re-pointed | WI-7/WI-8; a "helpful" restore that drops an unresolvable citation is a value change, and a generator that builds facts with mixed intra- and cross-wiki citations finds it |
| **P-WI-5** | **derived/stored discipline** — no imported edge `state`, `last_seq`, embedding, annotation or registry entry is ever written verbatim; and every field in INV-WI-5's *stored* list is restored exactly | INV-WI-5/INV-WI-7; the two lists are the contract, and the one failure a reviewer cannot see by reading a diff is a field that quietly moved from one list to the other |

**Determinism of the fixtures:** fixed ids in the artifact (the ids are the input, so
this is natural), a fixed item order, no clock dependence **except** through the
store's own `updated_at` on a document created by the fixture (the restore
overwrites it with the artifact's, so the cell must assert the artifact's value, not
"now"), and the **`counts`** field built from the item list so a generator cannot
produce a self-inconsistent artifact by accident.

**Caps:** each row carries its own `≤ 100` case budget; a register sketch that fits
the standing `Σ caps ≤ 400` is `[60, 70, 70, 60, 60] = 320` — **the typed register
lands with the unit** (`PBT-GATE-MANDATORY` artifact #1; `P-WI-n` is a free id
namespace in this repo) and the audit follows it.

### 9.3 Obligations the unit owes beyond the cells

- **A bench** (U-WI-2/R-WI-2): a 500-document, 2 000-fact import, wall time and
  spread, plus the transaction's row count and the retention floor's move —
  recorded, so a later "the import is slow" or "the import resets my cursor" claim
  has a number to argue with.
- **A live-battery row** (**`R-L12`**, the next free id after the export's `R-L11`):
  a live import of a seeded wiki's artifact against the booted server over real
  HTTP with the Bearer token, a byte comparison of the pre-import artifact against
  the re-export's content projection, and a `dryRun` followed by the real call.
- **A `docs/HANDOFF.md` notice** (R-WI-7/R-WI-9): the consumer-facing statement that
  an import restores **state, not history**; that a restored wiki has no
  annotations, no compilation settings, no rules/waivers and no vector leg; and that
  an imported attestation document is an **inert record**.
- **The `§14.15` consumer appendix** (Appendix C, drafted here): the shell-facing
  half, landing **with** the unit.
- **The recovery procedure** (§10.2) copied into the user guide set, since it is
  the only place the *order* of a multi-wiki restore is written down.

---

## 10. Round-trip, recovery, and what is genuinely unrecoverable

### 10.1 What `export → import → export` must guarantee, and what it cannot

**The guarantee is a *content projection*, defined here so a test can assert it.**
After restoring artifact `A` into an empty store and re-exporting the same wiki as
`A′`, the two must agree **exactly** on:

- the **document set** (`document_id`, `wiki_id`), the **node set** (ids, `kind`,
  `value`, `fact_key`, `target`), and the **edge set** (source, target, `kind`,
  `cross_wiki`, `relation_type`) — including every `doc-head`/`doc-end`/`NextSection`
  endpoint, unchanged;
- each document's **`title`, `tags`, `author`, `state`, `created_at`,
  `updated_at`**;
- the **fact set**: `(wiki_id, fact_key)`, `value`, the citation list in order, and
  `authorship`;
- the **`counts`** (`documents`, `facts`) of the wiki.

**It cannot guarantee, and must not be read as guaranteeing:**

| field | why it cannot round-trip |
| --- | --- |
| **`watermark`** | it is the **source store's** committed change sequence (`WX-3`/`WX-4`). The target's sequence counts the target's commits; the two spaces are unrelated, and the import echoes the artifact's as `source.watermark` only so a consumer can file them together. |
| **`revision`** | restored at **0** (WI-5). It counts committed changes the import did not replay; writing it would assert a history. The artifact's maximum travels as `source.revision_max`. |
| **`last_seq`** | regenerated as the import row's `seq` (WI-5). It is a **write token in the target's value space**, not content (`SHOULD-P1`), and a value that travelled would let a precondition match a row it never observed. |
| **edge `state`** | re-derived on the target (WI-11). It is the **exporter's** derivation at its watermark; a restore that copied it would assert liveness nobody checked — and where the two differ, the *restored* value is the truthful one. |
| **annotations / instance rows** | not in the artifact (`D-EX-6`), not written by the import (WI-9). A re-export's `ontology` block is the **target's** registry summary, so it differs whenever the two stores' vocabularies differ — by design (`WX-5(v)` is store-scoped metadata, `INV-EX-9`). |
| **the ontology body** | the export carries **counts + version + registry format only** (`D-EX-5`); there is no definitions/built-ins/validity/versions log to restore, and the import writes no registry state (WI-9). |
| **attestation blocks** | the **binding** is dropped (WI-10), so a fact that read with an `attestation` block on the source reads **without** one after a restore, and the attestation document has no `attests_*` fields. |
| **cross-wiki citation cells** | they round-trip **iff the cited wiki is restored too** (WI-8). If it is absent the import refuses rather than landing a mislabel. |
| **embeddings, the vector leg** | derived, not exported, not imported (N-WI-9): empty until a re-embed pass. |
| **settings, rules, waivers** | not in the artifact at all (N-WI-6). |

**Determinism, and its use.** The export is deterministic for an unchanged wiki
**and** registry (`INV-EX-3`), so the content projection is a stable comparator: a
consumer can restore into a scratch store, re-export, and diff the projection to
prove the restore. That is the **verification story** (§10.2 step 7) and the reason
D-WI-1's preserve answer matters — a remap mode would make every id differ and the
diff unusable.

### 10.2 The recovery story, step by step

**The situation.** A store is lost (disk, host, a refused `open`). What the user has
is a set of per-wiki artifacts, each produced by `GET /wikis/:id/export`, plus
whatever checkpoint copies survived.

1. **Stop writing.** No engine process, no second writer. (The single-writer
   posture is what makes every rule below hold; a live second writer invalidates
   WI-3's counter argument and the export's `WX-3` alike.)
2. **If the durable checkpoint survived, use it first.** `open` is
   recover-or-refuse (`durable-store-spec.md` §2.5) and it is the **only** path that
   restores **everything** — every wiki, the journal, the meta head, and the history.
   Import is **not** a replacement for it and is never the first choice when it is
   available and healthy.
3. **If it did not: boot an empty store.** Import targets a store that does not hold
   the wiki (WI-2), so a fresh store is the clean starting point. A store that
   already holds some wikis is fine **for the wikis it does not hold**.
4. **Restore in citation-dependency order.** Wikis with no cross-wiki citations
   first; then the ones that cite them. A **400 naming a missing wiki** (WI-8) is the
   signal that a dependency is missing, not a corrupt artifact.
5. **Per wiki: assemble and check the artifact.** One head (`format`,
   `format_version`, `wiki`, `watermark`, `counts`, optionally `ontology`) plus the
   **union of pages' items**, in the pages' own order. Confirm `counts` matches what
   you assembled — if it does not, **a page is missing** (WI-12) and the artifact is
   incomplete; fetch it again from wherever it is stored.
6. **`POST /wikis/:id/import` — `dryRun: true` first.** Read `imported`,
   `state_report`, `skipped`, `dropped` and `source`. The preview's ids are the real
   ones, so a preview is a true rehearsal (WI-13/S-WI-7). Then post again with
   `dryRun: false`.
7. **Verify by re-exporting.** `GET /wikis/:id/export` and diff the **content
   projection** (§10.1) against the stored artifact. The expected differences are
   exactly the volatile set; anything else is a finding, not a tolerable drift.
8. **Re-apply what the artifact cannot carry.** In this order:
   **(a)** declare any ontology types the wiki used (the registry is store-global and
   the import declared nothing, WI-9); **(b)** re-assign the node-type annotations
   through `POST /ontology/instances`; **(c)** re-declare the wiki's compilation
   settings (`POST /wikis/:id/settings`) and any rules/waivers — none of which is in
   the artifact (N-WI-6); **(d)** re-run whatever embedding pass the deployment has, so
   the vector leg is no longer empty (N-WI-9).
9. **Accept what is gone.** The history is gone (§10.3). A restored wiki is the
   wiki's **state** at the artifact's watermark — no more, and the operator should
   say so in the incident record.

**What an operator must not expect:** that import restores the store's journal (it
writes new rows), that it restores `revision` or timestamps of *edits* (only
`created_at`/`updated_at` of the document), that it restores an approval **as an
approval** (WI-10), or that a wiki with cross-wiki citations can go first (WI-8).

### 10.3 What is unrecoverable, stated once

1. **Document history** — the revision log (the store keeps the current revision
   only; `N-EX-8`).
2. **The event chain of an approval** — which op, which caller, which order
   (`WX-12(h)`); the record survives as text, the event does not (WI-10).
3. **Any change committed after the artifact was taken** — the artifact is a
   point-in-time copy at its watermark, not a continuous backup; changes between two
   artifacts taken at different times are recoverable only from an artifact taken
   after them.
4. **The store's own journal/change feed** for the lost window — import writes new
   rows; the old ones are gone with the store.
5. **Ontology instances and annotations**, the **registry body**, **rules and
   waivers**, and the **wiki's compilation settings** — never in the artifact
   (N-WI-5/N-WI-6).
6. **Embeddings** — derived, never exported, and not re-derived by this unit.
7. **Any wiki that was never exported** — which is why the export's own consumer
   obligation still stands: *a consumer that needs a copy keeps its copy*
   (`WX-11`, retention).

---

## 11. Gate state

- **Gate 1: OPEN.** This document proposes a contract and asks **eight** questions
  (§8.1). **No clause, invariant, cell or decision here is in force**, and
  **nothing is implemented**: there is no route, no handler, no store accessor, no
  test and no `§14.15` appendix on any branch. The `docs/decisions.md` row
  (Appendix A) is marked **PENDING GATE 1** for exactly that reason.
- **What the user's rulings would settle:** D-WI-1…D-WI-8. On a ruling, §3–§6 become
  the contract, §8.1 is restated as **DECIDED**, the rejected alternatives are marked
  **REJECTED** (not speculative, because each changes what a restored wiki is), and
  §8.3's five items are recorded as **future speculative features**.
- **What the approval would *not* do:** it would **not** authorise a unit. The
  import unit needs its own go-ahead, exactly as the export unit did after `D-EX-7`
  closed gate 1 (`wiki-export-review.md` §10's load-bearing sentence).
- **The export's language does not change on this branch.** `WX-12`, `N-EX-1`,
  `§2.3` and `D-EX-7` say the artifact is **a portable copy, not a restorable
  backup**, and that whole-store restore from the durable checkpoint remains the
  only restore path. **Those sentences stay true, and stay in force, until this
  contract is ruled *and* an import unit lands and goes green.** This branch changes
  none of them — it prepares the document that will, when it lands.
- **What the import unit would owe:** the route row + handler; the restore writer
  (`import_wiki_tx`) with WI-3's counter move, WI-5's born-at-0 shape, WI-6's state
  report, WI-7's fact writes, WI-10's binding drop, WI-11's derivation and lexical
  rebuild; WI-12's validation set; WI-13's outcome set and `dryRun`; WI-14's rows and
  cursor; the §5.2 pinned-assertion list re-derived at red time **against the export
  unit's base** (rows **45 ⇒ 46**, paths **38 ⇒ 39**, registrations **39 ⇒ 40**, AUTH
  **44 ⇒ 45**, executed **283 ⇒ 287**, caps re-budgeted to stay **400** via `P-IM-47`
  `45 ⇒ 41`, plus the conformance target's `+2`, plus the **parsed `NON_EXEMPT_ROWS`**
  site); the §9 cells; the `P-WI` register + executed layer + audit; the bench;
  `R-L12`; the `HANDOFF` notice; the recovery procedure in the guide set; and the
  **`§14.15`** appendix (Appendix C).
- **What this document does *not* settle, and says so:** whether the restore writer
  can reuse the transaction-aware helpers as-is (U-WI-1), the one-transaction cost
  with *n* rows (U-WI-2), the allocator's safety under a second writer (U-WI-3, a
  posture assumption it inherits), the sidecar's crash behaviour (U-WI-4), the
  `state_report`'s community term (U-WI-5), the timestamp ordering (U-WI-6), and the
  export contract's revision on `main` (U-WI-7). Five are measurements the unit owes;
  two are readings that must be confirmed before the unit's first red.

---

## Appendix A — the `docs/decisions.md` row (landed in this pass, **PENDING GATE 1**)

One row is added at the head of the Gnosis-local decisions table, **marked PENDING
GATE 1** so it cannot be read as in force. Its text, verbatim:

> | **`WIKI-IMPORT-PROPOSED`** (per-wiki graph import/restore — **gate 1 OPEN**) | 2026-12-23 | **PROPOSED — PENDING GATE 1. NOTHING IS IN FORCE, AND NOTHING IS IMPLEMENTED.** This row records a proposal (`docs/specs/wiki-import-review.md`, revision 1) that answers `WX-12`'s nine reasons and asks the user **eight** questions; it authorises no route, no code, no test and no appendix. **The trigger:** `D-EX-7`'s ruling that the export's **primary consumer is BACKUP** and that *"a backup whose artifact cannot be restored is only half a backup"*, which makes import the required follow-up (`WIKI-EXPORT-APPROVED`). **The proposed contract, in one sentence:** the engine gains **one POST-only route**, `POST /wikis/:id/import` (**row 46**, appended after the export's row 45), that takes the artifact the export serves (`{schemaVersion, idFormat, payload:{format, format_version, wiki, watermark, counts, ontology?, items[], dryRun?}}` — the **batch's frame**, a bespoke payload, **no method token, no family**) and **reconstructs one whole wiki in one transaction, under the artifact's own ids, into a store that does not already hold it** (`:id` must be absent; a mismatch between `:id` and `payload.wiki.wiki_id` is a 400; an existing wiki or id is a 409). **The recommended answers to the eight (all reversible only by a new gate-1 review if refused):** **(D-WI-1) preserve ids** (`wiki_id`/`document_id`/`node_id`/`(wiki_id, fact_key)` land unchanged; the store's `id` counter advances past every imported scheme-matching suffix, so a later allocation cannot collide; collision ⇒ 409, nothing written) — the alternative (remap) is parked as a warm-store mirror mode, because a bijection rewrites every reference and kills the re-export comparison; **(D-WI-2) state lands as an INITIAL CONDITION, not a replayed transition** (no `publish`/`archive` replay, no `InvalidState`, no `UnresolvedReference` abort; a `PUBLISHED` restored document may legitimately carry a broken reference exactly as the source did, and the response's `state_report` **names** every restored document whose stored references the publish gate would now refuse) — replay makes a published-but-broken source wiki unrestorable, and all-`DRAFT` silently un-publishes a live corpus; **(D-WI-3) one transaction for the whole wiki, no cursor** (a refusal writes nothing: no wiki, document, fact, row, cursor move, floor move or counter move; a retry after failure is a clean attempt, after success a 409) — a per-document cursor leaves a partially restored wiki that looks real; **(D-WI-4) an imported fiat attestation is an INERT RECORD** (the eleven `attests_*` binding/audit fields are **not** written, because only `approveFact` writes them and that single-writer property is what makes an approval an event; the document survives as an ordinary deletable document and the fact reads **without** an `attestation` block; the count is reported) — a verbatim binding is a forgeable, eventless assertion, and refusing such documents makes the wikis with an audit trail the ones that cannot be recovered; **(D-WI-5) annotations, instances and the registry do NOT travel** (the artifact carries none of the instances and only a store-scoped summary; the import writes no declaration, migration, tombstone, `:Ont_*` row, version bump or dirty-flag move) — importing them needs a declaration on the target, i.e. a mutation of **other wikis'** vocabulary; **(D-WI-6) a new TRANSACTIONAL RESTORE WRITER at the store layer** (`import_wiki_tx`, reusing the transaction-aware shape/home/citation helpers, the `approveFact` born-at-revision-0-with-a-graph shape and the batch's post-state pass), **not** a replay of the public single-write routes — replay cannot preserve ids, revisions, timestamps or state, **requires vectors the artifact does not carry**, refuses a cross-wiki citation, and cannot write `attests_*`; **(D-WI-7) one POST, batch-shaped frame, `dryRun` included** — a `/batch` op would widen `BATCH_METHODS` (8 → 9) for a semantics the batch cannot hold, and a paged/staged upload gives up atomicity or invents a second source of truth; **(D-WI-8) a `cross_wiki: true` citation must RESOLVE on the target or the import refuses (400, naming the citation and the missing wiki)** — the fact read computes `cross_wiki` from the cited document's wiki, so an absent document reads `wiki_id: null, cross_wiki: false`, i.e. a dangling external citation would be **mislabelled as intra-wiki**; dropping it would change the fact's grounding set, which is a value change. **The rest of the contract (in force only if ruled):** a restored document sits at **`revision 0`** (the artifact's revision is echoed as `source.revision_max`, never restored — it is history); a restored fact's **`last_seq` is regenerated** as its own row's `seq` (a token is not content, `SHOULD-P1`); edge **`state`, embeddings and annotations are re-derived or absent, never imported**; the **lexical sidecar is rebuilt** for the restored documents; `created_at`/`updated_at`/`title`/`tags`/`author`/`state`/graph and a fact's `value`/`citations`/`authorship` are the artifact's; **`counts` is required and verified** (the truncated-artifact refusal); the item stream is **open by `kind`** on the way in as well as out (an unknown kind is skipped and named); refusals are **400/409/502/503 plus the transport 401** and the envelope's own `invalid_envelope` — **no new §11 code and no new `StoreError` variant** — and the import writes **one `:Change` row per imported record** (`create_document`/`create_fact`, in artifact order, each with its own `seq`, the response's `cursor` = the last row's seq), so the **closed `kind` set stays 21** and the import is framed by the feed as the creates it is. **The import takes the family's provenance shape** (`payload.caller` + the A1 `payload.authorship` are **required**; a missing/malformed one is 400 `invalid_envelope`) **but records no importer**: each restored record's `author`/`authorship` is the artifact's, the `:Change` rows carry no caller field, and the import's own `caller`/`authorship` are **echoed in the response's `by` member and written to no row** — so "who imported this wiki" is a shell-side audit obligation, and the engine decides nothing about who may import (`gnosis.md` §4.6). and **the export's "portable copy, not a restorable backup" language is unchanged by this row** — it changes only when this contract is ruled **and** an import unit lands green. **Census owed by the unit, not moved here (at the export unit's base, `feat/wiki-export-unit` @ `1f36e73`):** rows 45 ⇒ **46**, distinct paths 38 ⇒ **39**, live `router()` 39 ⇒ **40**, non-exempt AUTH 44 ⇒ **45**; §11 24, `StoreError` 24, kinds 21, `ENGINE_ENDPOINTS` 11, `BATCH_METHODS` 8, `INIT_CONSTRAINTS` 7, `registrySchemaVersion` 3 all **unmoved**; the AUTH registers move **+6 executed** (`props_auth` 283 ⇒ 287 plus the conformance target's `+2`) with the cap vector re-budgeted to stay **400** via `P-IM-47` `45 ⇒ 41`, and the request-encoding partition gains one class (`CLASS_IMPORT_WRITE = 1`), so it is **fifteen terms summing 45**. **Authority:** `docs/specs/wiki-import-review.md` (§3 clauses **WI-1…WI-15**, §5 census and pinned assertion sites, §6 **INV-WI-1…9**, §8 decisions **D-WI-1…D-WI-8**, §9 test shape, §10 round-trip/recovery). **Revisit trigger:** the user's rulings on D-WI-1…D-WI-8; then the import unit's own go-ahead. |

## Appendix B — the `docs/pending.md` row (landed in this pass)

A `##` section is added at the head of the file, above the `WIKI-EXPORT` record. Its
text, verbatim:

> ## `WIKI-IMPORT` — **PROPOSED AT GATE 1 — NOT APPROVED, NOT AUTHORISED, NOT IMPLEMENTED** (2026-12-23)
>
> ## `WIKI-IMPORT` — **PROPOSED AT GATE 1 — NOT APPROVED, NOT AUTHORISED, NOT IMPLEMENTED** (2026-12-23)
>
> **What this row is.** A **proposal** for the per-wiki **import/restore** that
> `D-EX-7` made the required follow-up to the export: *"a backup whose artifact cannot
> be restored is only half a backup."* The contract is
> `docs/specs/wiki-import-review.md` (**revision 1**); **gate 1 is OPEN** and **eight
> decisions are the user's** (D-WI-1…D-WI-8, §8.1 there). **Nothing is in force and
> nothing is implemented** — no route, no handler, no store accessor, no test, no
> `engine-wire-contract.md` `§14.15`.
>
> **The proposed surface.** `POST /wikis/:id/import` as **row 46** (POST-only; the
> export's row 45 stays; one new path, one registration, one non-exempt AUTH row; the
> **batch's frame** — `schemaVersion` + `idFormat` + a bespoke `payload` — **no method
> token, no method family, no `ENGINE_ENDPOINTS` row**), taking the artifact the export
> serves (`format`, `format_version`, `wiki`, `watermark`, **required `counts`**,
> optional `ontology`, `items[]`, `dryRun?`) and reconstructing **one whole wiki in one
> transaction, under the artifact's own ids, into a store that does not already hold
> it**. Every outcome maps to an **existing** §11 row (400 `validation_error` /
> `invalid_envelope`, 409 `conflict`, 502 `engine_error`, 503
> `persistence_unavailable`) plus the transport `401`; **the §11 table stays 24,
> `StoreError` stays 24, and the import adds no `/changes` kind** (it writes one
> `create_document`/`create_fact` row per imported record, so the closed set stays
> **21**). Census owed **by the unit, at the export unit's base and unmoved here**:
> **46 / 39 / 40 / 45** (from `45 / 38 / 39 / 44`), executed `283 ⇒ 287`, caps
> re-budgeted to stay `400` (`P-IM-47` `45 ⇒ 41`).
>
> **What it restores, and what it cannot.** It restores **state**: documents with their
> graphs, ids, titles, tags, authors, states and `created_at`/`updated_at`; facts with
> their keys, values, citation lists and `authorship`; the wiki record. It does **not**
> restore **history**: a restored document sits at **`revision 0`** (the artifact's
> revision is echoed as `source.revision_max`), a restored fact's **`last_seq` is
> regenerated** from its own row, edge **`state` and embeddings are re-derived** (the
> vector leg is empty until a re-embed pass), **annotations/instances and the registry
> do not travel at all**, an imported fiat **attestation is an inert record** (its
> `attests_*` binding is not written, so the fact reads without an `attestation`
> block), and **the wiki's compilation settings, rules and waivers are not in the
> artifact** — the consumer re-applies them after a restore.
>
> **The recovery consequence, stated so nobody plans around the wrong path.** Import
> is **not** a replacement for the durable checkpoint: `open` = recover-or-refuse
> remains the **only** restore that brings back **everything**, including history, and
> it is the **first** step of the written recovery procedure (§10.2). Import is the
> path when the checkpoint is gone, and it has an **order** — wikis with no cross-wiki
> citations first, because a `cross_wiki: true` citation must resolve on the target or
> the import refuses with a 400 naming the missing wiki.
>
> **The export's wording is unchanged by this row.** `WX-12`/`N-EX-1`/§2.3/D-EX-7's
> *"portable copy, not a restorable backup"* and *"whole-store restore from the durable
> checkpoint remains the only restore path"* **stay in force** and stay true until
> this contract is **ruled** *and* an import unit **lands green**.
>
> **Status:** **PROPOSED — GATE 1 OPEN. NOT APPROVED. NOT AUTHORISED. NOT
> IMPLEMENTED.** **Revisit trigger:** the user's rulings on D-WI-1…D-WI-8; then the
> import unit's own go-ahead.

## Appendix C — the consumer appendix, drafted for the unit (**not** landed in this pass)

*(**Drafted, NOT landed — it lands WITH the unit.** The number is **`§14.15`**: §14.14
is the export's, and a later unit that inserts between them renumbers with a dated
note — the number is not the contract (the export review's R-EX-8 discipline).
**`engine-wire-contract.md` is deliberately untouched by this commit.** Kept here so
the landing pass has nothing to invent.)*

> ### 14.15 Appendix — the per-wiki **import/restore** (`WIKI-IMPORT`, `POST /wikis/:id/import`, row 46)
>
> **Authority.** `docs/specs/wiki-import-review.md` §3 (clauses **WI-1…WI-15**), §5
> (census and the pinned assertion sites), §6 (invariants **INV-WI-1…9**), §8 (the
> owner's decisions), §9 (the test shape), §10 (round-trip and recovery). **Additive
> only:** one route row (**46**), **no §11 code**, **no `StoreError` variant**, **no
> `/changes` `kind`**, **no `ENGINE_ENDPOINTS` row**, **no batch method**, **no new
> golden vector**, and no clause of §14.1–§14.14 moves.
>
> **The wire shape, stated once.**
>
> ```
> POST /wikis/:id/import                                   (row 46, POST-only)
> { schemaVersion: 1, idFormat: "opaque-string-v1",
>   payload: { caller, authorship: {source, authority},      // the import's OWN provenance
>              format: "provident-graph/1", format_version: 1,
>              wiki: {wiki_id, name},          // wiki_id MUST equal :id
>              watermark: "<decimal>",         // provenance only
>              counts: {documents, facts},     // REQUIRED, verified
>              ontology?: {…},                 // echoed, never applied
>              items: [ {kind:"document", document:…}, {kind:"fact", fact:…} ],
>              dryRun?: false } }
>
> → 200 { imported: {wiki, documents, facts}, by: {caller, authorship},
>         skipped: {items, kinds},
>         derived: {edge_states, revision},
>         dropped: {attestation_bindings, annotations, instances},
>         source: {watermark, revision_max, ontology},
>         state_report: [ {document_id, state, unresolved} ],
>         rows: n, cursor: "<last row seq>", valid: true }
> → 200 (dryRun) { …, cursor: null, valid: true }        (nothing written)
> → 400/409/502/503 top-level { code, message }   (validation_error|invalid_envelope / conflict / engine_error / persistence_unavailable)
> → 401 top-level { code: "unauthenticated", message }   (transport; not a §11 row)
> ```
>
> | # | clause | what the shell may rely on | cites |
> | --- | --- | --- | --- |
> | **1** | **THE ROUTE AND THE CENSUS** | row **46** (appended after the export's 45), POST-only, one new path (`38 ⇒ 39`), one registration (`39 ⇒ 40`), non-exempt AUTH `44 ⇒ 45`; `ENGINE_ENDPOINTS` **11**, the §11 map **24**, `StoreError` **24**, the closed `kind` set **21**, `BATCH_METHODS` **8**, `INIT_CONSTRAINTS` **7**, `registrySchemaVersion` **3** — all unmoved. `:id` is authoritative and must equal `payload.wiki.wiki_id`. | review §5 |
> | **2** | **THE PRECONDITION** | the wiki **must not exist**; an existing wiki or a colliding `document_id` is **409 `conflict`** with nothing written. **No merge, no append, no resume.** | review WI-2/WI-3 |
> | **3** | **ATOMICITY** | the whole wiki lands in **one** transaction; a refusal writes **nothing** (no wiki, document, fact, row, cursor/floor move, counter move); a retry after a failure is clean, after a success a 409. | review WI-4, INV-WI-1 |
> | **4** | **IDENTITY** | the artifact's `wiki_id`/`document_id`/`node_id`/`(wiki_id, fact_key)` are the restored wiki's; the store's `id` counter is advanced past them; **no reference is rewritten**. | review WI-3, INV-WI-2 |
> | **5** | **STATE, NOT HISTORY** | `revision` is **0** on every restored document; a fact's `last_seq` is its **own import row's** seq; the artifact's `revision` is echoed as `source.revision_max`; edge `state`, embeddings and annotations are **re-derived or absent**, never imported. | review WI-5/WI-11, INV-WI-3, INV-WI-5 |
> | **6** | **DOCUMENT STATE** | `Draft`/`Published`/`Archived` land **as the artifact records them**, with no transition replayed; `state_report` names every restored document whose stored references the publish gate would now refuse; `ARCHIVED` is terminal afterwards. | review WI-6 |
> | **7** | **FACTS** | `(wiki, fact_key)`, `value`, citation list (order preserved) and `authorship` are the artifact's; every intra-wiki citation resolves; a `cross_wiki: true` citation must resolve on the target or the import is a **400 naming the missing wiki** (restore that wiki first). | review WI-7/WI-8 |
> | **8** | **WHAT DOES NOT TRAVEL** | no ontology declaration, migration, tombstone, annotation or instance row, no version bump, no revalidation; no rule, waiver or **settings** record (none is in the artifact); **no `attests_*` binding** — an imported attestation document is an **inert ordinary document** and its fact reads without an `attestation` block. | review WI-9/WI-10, N-WI-6 |
> | **9** | **THE ARTIFACT IS VALIDATED** | `format`/`format_version` pinned; `counts` **required and verified** (a mismatch is the truncated-artifact 400); duplicate document ids / fact keys refused; a non-empty graph must have **exactly one `doc-head` and one `doc-end`**; paging members ignored; an **unknown item `kind` is skipped and named**, never refused. | review WI-12 |
> | **10** | **THE TRANSPORT, `dryRun`, AND THE BOUNDARY** | plain-JSON envelope frame, top-level refusals; Bearer token required (only `/engine/status` is exempt); `caller`/`authorship` **required** and **echoed, never stored**; `dryRun` previews with **real ids** and writes nothing; the engine records the **artifact's** attribution and **decides no** policy; an import restores **state, not history**, and is **not** a replacement for the durable checkpoint. | review WI-13/WI-15, §10 |

## Appendix D — the `docs/defects.md` row this proposal would file (**drafted, not filed here**)

*(Drafted so the landing pass can file it with one edit; **not filed by this
branch**, because a docs-only proposal that edits the defect register is claiming a
finding it has not costed. It is recorded here because it is a fact this proposal
discovered and no clause may hide.)*

> | **`CROSS-WIKI-CITATION-LABEL` — a citation whose document is absent reads `cross_wiki: false`** | `src/facts/mod.rs:362-371` (`FactCitationView`'s projection: `cross_wiki = cited_wiki.as_deref().map(|c| c != wiki).unwrap_or(false)` — an **absent** cited document yields `wiki_id: null, cross_wiki: false`), versus `docs/specs/wiki-export-review.md`'s `INV-EX-6` and `WX-11`, which treat `cross_wiki` as the marking a consumer may rely on. | **OPEN (2026-12-23, discovered by `WIKI-IMPORT`'s gate-1 review, §1.3 item 6).** For a **live** store the case is narrow (a citation to a deleted document), but for a **restored** one it is the whole cross-wiki story: a dangling external citation would be **mislabelled as intra-wiki**, which is a false statement rather than a gap, and it is the reason this proposal's **WI-8** requires a cross-wiki citation to **resolve** on the target instead of landing dangling. **No test is red today** — the projection is behaving as written, and the only consumer that could be wrong is one that branches on `cross_wiki` for an absent target. **Disposition: OPEN — owner = the fact-read surface's next unit (or `WIKI-IMPORT` if it lands first, which would have to state the refusal in its own clauses); trigger = any unit that restores, migrates or deletes a cited document, or any consumer that branches on `cross_wiki`.** Cross-refs: `docs/specs/wiki-import-review.md` §1.3/§8.1 `D-WI-8`/`WI-8`; `er-01-fact-read-surface-review.md` §11/§13. |
