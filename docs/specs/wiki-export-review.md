# Per-wiki graph export — gate-1 proposal review (docs-only)

*(Gate-1 proposal review (`AGENTS.md` §Process gates 1–2). **No code, no route, no
`src/`, no `tests/`, no commit of an implementation.** This document is the gate-1
input for the user's ruling; nothing in §3–§6 is in force until the owner rules
§8 and a code unit for it is separately authorized.)*

## 0. Status block

| field | value |
| --- | --- |
| document | gate-1 proposal review — *a per-wiki export of the graph* (**the artifact the sibling cloud-backup / remote-search service needs**) |
| **status** | **PROPOSAL — GATE 1 OPEN.** Seven decisions are put to the owner in **§8** (`D-EX-1`…`D-EX-7`); until they are ruled, §3's clauses are a **proposed** contract and **no code is authorized** — not even the store read. |
| branch | `spec/wiki-export`, off `main` @ `20ffcd6` (local; **nothing pushed**) |
| date | 2026-12-22 |
| author-role | spec_writer |
| shape | docs-only. This branch lands **this file**, one `docs/decisions.md` row marked **PENDING GATE-1** (Appendix A) and one `docs/pending.md` row (Appendix B). It lands **no** route, **no** wire code, **no** `StoreError` variant, **no** `/changes` kind, **no** `src/` byte and **no** test. |
| trigger | the owner's brief: a sibling service will offer *optional* cloud backup and remote search for Gnosis wikis; per-wiki backup, catalog rebuild and a local instance pulling a published wiki all need **a per-wiki export of the graph**, and the engine has none. |
| contract cross-refs | `docs/specs/gnosis.md` §4.1.1–§4.1.3 (documents), §4.1.4 (optimistic concurrency), §4.2.1–§4.2.3 (graph), §4.2.7.2 (derived-never-authoritative), §4.3.1–§4.3.2 (facts), §4.4 (consistency), §4.6.1 (the retrieval trio, *not* the persistence seam); `docs/specs/engine-wire-contract.md` §4.6 (the refused revisioned projection), §11 (the 24-row code map), §14.2 (the CRUD transport posture), §14.10/§14.11/§14.11.1 (the appendix style, the paging idioms and the census convention); `docs/specs/durable-store-spec.md` §2.4 (atomic commit), §2.5 (`open` = recover-or-refuse), §2.6/§2.13 (revision and commit-token semantics), §2.15 (retention floor); `docs/specs/er-01-fact-read-surface-review.md` §11/§13 (the snapshot-paged envelope, the watermark, `ER-01-WATERMARK-CHURN`); `docs/specs/ontology-surface-spec.md` §3.1/§3.6 (route append discipline, no new §11 row); `docs/specs/wiki-compilation-settings-review.md` §6.1 (**the model for §5.2's pinned-assertion list** — read from branch `spec/wiki-compilation-settings` at commit `6fa2a1d`; **that file does not exist on this branch's `main`**, see §7.3 U-6). |
| census **in this branch** | **nothing moves.** 41 rows / 35 paths / 36 registrations / 40 non-exempt AUTH / `ENGINE_ENDPOINTS` 11 / codes 24 / `StoreError` 24 / kinds 21 / `BATCH_METHODS` 8 / `INIT_CONSTRAINTS` 7 / `registrySchemaVersion` 3. |
| census **owed by the unit, if authorized** | rows **41 ⇒ 42**, distinct paths **35 ⇒ 36**, live `router()` **36 ⇒ 37**, non-exempt AUTH **40 ⇒ 41**; the §11 table, `StoreError`, the closed `kind` set, `ENGINE_ENDPOINTS`, `BATCH_METHODS`, `INIT_CONSTRAINTS` and `registrySchemaVersion` **unmoved**; plus the register literals of §5.2 (**AUTH executed `267 ⇒ 271`**, caps re-budgeted to stay **400**, plus the conformance target's own `+2` — **`+6` executed across the AUTH instruments**, §5.3). |
| authority for the census | `src/server.rs::route_bijection` (41 rows, counted this pass), `route_bijection()`'s own doc block, `docs/specs/engine-wire-contract.md` §14.11.1's closing paragraph, `docs/decisions.md` `ONTOLOGY-SHOULD-HAVE-U2-LANDED` (`41 / 35 / 36 / 40`). |

**One-sentence summary.** The engine can already checkpoint *the whole store*
atomically, but it cannot hand out *one wiki* as a self-describing artifact; this
proposal adds **one read-only GET route** that serves a wiki as an ordered,
size-bounded stream of pages over **one consistent snapshot**, in the same
document bytes the engine already serves, carrying enough provenance
(`format`, `format_version`, `wiki_id`, `watermark`, per-document `revision`) for a
consumer to trust the artifact and detect drift — and it does so **without
adding a §11 row, a route family, a lock, a feed row or a restore path**.

---

## 1. The problem

**1.1 What exists today, measured this pass.**

- **The whole store backs up.** `docs/specs/durable-store-spec.md` §2.4 pins the
  commit vehicle (*temp artifact → `fsync` → rename over the live artifact*, with
  the directory entry synced) and §2.5 pins the only recovery path (`open` =
  recover-or-refuse). So "back the store up" is a solved, atomic, whole-store
  operation.
- **Per-wiki granularity does not exist.** `route_bijection()`
  (`src/server.rs:149`) carries **41 rows over 35 distinct paths**; there is no
  export route among them, and no store accessor that returns "one wiki" as an
  artifact.
- **The obvious shortcut is refused by design, not by oversight.**
  `GET /snapshot?revision=` (and a `stale_revision` code) are **REFUSED, not
  parked** (`docs/specs/engine-wire-contract.md` §4.6): the engine owns **no
  consumer-visible store-wide revision** (only a per-process token that also
  moves on propagation), a consumer-held projection keyed on it would be **a
  second source of truth** (§4.2.7.2), and the store is sharded so there is **no
  point-in-time read across shards** (`SHARDED-RWLOCK-STORE`). A per-wiki export
  must therefore be **re-shaped**, not re-requested: it carries a **per-page
  coherence watermark** (the ER-01 precedent) and says plainly that it is
  **not** a point-in-time read of the store.

**1.2 Three consumers, one missing artifact.**

1. **Per-wiki backup.** The sibling service wants to store one wiki's artifact,
   re-take it later, and prove it is the same wiki. Today the only unit of
   backup is the whole store, so backing up one wiki means backing up every
   other wiki's content too.
2. **Catalog rebuild.** The service indexes titles, tags, fact keys and values
   for remote search. It needs the wiki's metadata and facts **without** a live
   engine and **without** the vector/lexical indexes (which are derived and
   rebuildable, §4.2.7.2 — and are not portable anyway).
3. **A local instance pulls a published wiki to keep it live.** A second Gnosis
   instance (or the shell) mirrors a published wiki to serve reads locally. It
   needs the *same* bytes on every pull so that "unchanged" is provable, and a
   token so that "changed" is detectable.

**1.3 The hazard the new route must not inherit — measured.**

`get_document` (`src/relate/store.rs:5712-5790`) reads a document with **three
statements on one connection and no transaction**: the `:Doc` head row
(`:5729`), then `:N` nodes (`:5746`), then `:Edge` edges (`:5753`). Two
consequences, both of which a naive export would inherit:

- **The doc head and the graph can be torn.** A concurrent `update_document`
  that commits between statement 1 and statement 2 pairs an **old `revision`**
  with **new bytes**. For a single-document read that is a narrow window and a
  consumer can notice (re-read and compare `revision`). For an **export** — an
  artifact a consumer stores and later trusts as "wiki W at watermark T" — it is
  a silent corruption: the artifact claims a state the wiki never had.
- **A wiki is many documents.** Even a per-document atomic read repeated N times
  is N snapshots, not one.

Whether the tear is a **defect of `get_document` itself** (a single-document
read can pair an old `revision` with new bytes) or an accepted narrow window is
**not ruled here**: it is recorded as §7.3 **U-7** and, if the unit reproduces
it, belongs in `docs/defects.md` **with the unit**, not with this review.

So constraint 2 of the brief is not a nicety: the export must be read under
**one** snapshot discipline per page and must say what a concurrent write does.
§3 WX-3 pins it; §7.3 U-1 states honestly that the isolation level of the
dependency's read transaction **cannot be measured from this tree**.

**1.4 Why "just compose it from the existing routes" is not the same thing.**

The existing surface can *nearly* reconstruct a wiki: `GET /wikis/:id/nodes` and
`GET /wikis/:id/edges` page the wiki's structural rows, `GET /documents/:id`
reads one document, and `GET /wikis/:id/facts` pages the facts. Three
consequences make that a different artifact: (a) the node/edge pages carry **no
document metadata, `revision` or `state`**, so a consumer cannot say which
revision it read; (b) there is **no shared token across those routes**, so
nothing detects a write between them — the composed artifact has **no
watermark**; (c) `GET /documents/:id` is a **GET whose identifier lives in the
F2 body** (§14.2 row 2), so a proxy that strips a GET body turns it into a
`400 invalid_json`, and a per-wiki export becomes N proxy-hostile requests.
§7.2 A-EX-3 records this as a refused alternative.

---

## 2. Goal and non-goals

### 2.1 Goals

- **G1 — one wiki, one artifact, one consistent snapshot.** An ordered,
  size-bounded sequence of pages that a consumer concatenates into a single
  artifact describing **one** wiki at **one** watermark (§3 WX-3, WX-4, WX-7).
- **G2 — the bytes the engine already serves.** Each document is the **landed
  `Document` body**, byte-identical to `GET /documents/:id`, so the export
  introduces **no second serialisation** of the graph (§3 WX-5, §8 D-EX-1).
- **G3 — read-only, provably.** No revision bump, no `/changes` row, no cursor
  advance, no journal sequence, no lock held after the response, no `updated_at`
  move, no derived-index rebuild (§3 WX-2, §6 INV-EX-1).
- **G4 — provenance sufficient to trust and to drift-detect.** `format`,
  `format_version`, `wiki_id`, `watermark`, per-document `revision`, and a resume
  cursor that names the watermark it belongs to (§3 WX-4, §6 INV-EX-8).
- **G5 — determinism.** Two exports of an **unchanged** wiki are **byte-identical
  — full stop**: not "apart from the timestamp", not "apart from ordering". No
  clock, no random salt, no map iteration order enters the body (§3 WX-8,
  §6 INV-EX-3).
- **G6 — boundedness.** No page requires the whole wiki in memory, and no
  request is unservable because the wiki is large (§3 WX-7, §6 INV-EX-4).

### 2.2 Non-goals (each is a refusal, not a deferral)

| # | not doing | why |
| --- | --- | --- |
| **N-EX-1** | **per-wiki *restore* / import** | §3 **WX-12**, §8 **D-EX-7**. Export alone does **not** give restore; the import contract is a different artifact with its own gate (id allocation, revision semantics, fact-key/annotation collisions, constraint validation). Whole-store restore from the durable checkpoint stays the restore path (§2.5). |
| **N-EX-2** | a revisioned projection (`?revision=`, `stale_revision`, "the wiki as of N") | REFUSED by §4.6 and by `GNOSIS-CHANGE-CURSOR`; unchanged here. The export's `watermark` is a **coherence token for this page**, never an as-of-N request. |
| **N-EX-3** | a new §11 code, a new `StoreError` variant, or a route-level code | §3 **WX-9**; every outcome maps to an existing row (§5.4). |
| **N-EX-4** | a `/changes` row, a new `kind`, or a cursor advance | §3 WX-2/WX-6; the closed `kind` set stays **21**. |
| **N-EX-5** | a method family (`ExportMethod`), a `wire/` codec module, an `ENGINE_ENDPOINTS` row | §4.1. A new family is a **real cost** — a `wire/` module, a method enum, a decoder, an `ENGINE_ENDPOINTS` guard row — bought for one read. |
| **N-EX-6** | streaming the export as SSE | **parked**, not refused (§7.2 A-EX-2): a stream is the successor if a wiki turns out to be too large to page comfortably, and it costs a new frame family. |
| **N-EX-7** | exporting derived artifacts (vector/lexical indexes, RRF scores, the incomplete view, a community's derived state) | §4.2.7.2: they are **rebuildable**, instance-local, and not part of the wiki's authoritative structure. |
| **N-EX-8** | exporting document **history** | the store keeps the **current** revision of each document, not a revision log; an export can never be a history export, and this proposal does not claim otherwise. |
| **N-EX-9** | a byte-for-byte "restore-ready" container (zip/tar, checksummed manifest) | §7.2 A-EX-8. A container format is a **restore** decision (N-EX-1) and a canonicaliser decision of its own (the cost `wiki-compilation-settings-review.md` WCS-9 prices). |
| **N-EX-10** | gating the export on policy (who may export a wiki) | the engine holds **no user-facing credentials and does no authorization** (`gnosis.md` §4.6's boundary, `:898-903`; the A1/C5 posture — *authorization gate → SHELL*). It requires the boot's transport token and records nothing; **policy is the shell's**. |

### 2.3 What a restore-less export *is* for

Stated plainly, so nobody builds it expecting import:

- **A backup artifact.** Storable, addressable by `(wikiId, watermark)`,
  re-takeable, and comparable byte-for-byte (§2.1 G5). It is a **copy of the
  wiki's authoritative bytes**, not a second authority.
- **A catalog source.** Titles, tags, authors, states, facts and citations
  arrive without a live engine and without indexes.
- **A mirror source.** A local instance pulls the same artifact to serve a
  published wiki read-locally. "Unchanged" is *provable* (identical bytes);
  "changed" is *detectable* (a different `watermark`).
- **A drift oracle.** Two instances holding the same wiki compare artifacts;
  different watermark or different bytes at the same watermark is a signal
  (the second case being a defect worth filing).

**What it is not.** It is not an import, not a merge, not a write path, and not a
source of truth. An instance that mirrors a wiki **must** keep the watermark with
the bytes and **must not** answer "is this current?" without a fresh export —
§3 WX-11 makes that a consumer obligation rather than a hope.

---

## 3. The contract clauses

**The wire shape, stated once.**

```
GET /wikis/:id/export?limit=<1..=100>&cursor=<opaque>      (route_bijection() row 42, GET-only)

→ 200 {
    "format": "provident-graph/1",
    "format_version": 1,
    "wiki_id": "wiki-1",
    "wiki": { "wiki_id": "wiki-1", "name": "Field notes" },
    "watermark": "1234",
    "limit": 50,
    "cursor": "1234:12",          // the RESUME token for the next page; absent/null when complete
    "complete": false,
    "counts": { "documents": 12, "facts": 40,
                "instances": 0,
                "ontology": { "types": 3, "properties": 7, "constraints": 2 } },
    "items": [
      { "kind": "document", "document": { …the landed Document body… } },
      { "kind": "fact",     "fact":     { …the E1 FactView, minus last_seq… } }
    ]
  }

→ 404 top-level { "code": "wiki_not_found", "message": … }
→ 400 top-level { "code": "validation_error", "message": … }        (limit, cursor shape)
→ 503 top-level { "code": "engine_unavailable", "message": … }       (§3 WX-3's retry exhaustion)
→ 401 top-level { "code": "unauthenticated", "message": … }          (transport, not a §11 row)
```

| # | clause | what the consumer may rely on | cites |
| --- | --- | --- | --- |
| **WX-1** | **THE ROUTE AND ITS POSITION** | `GET /wikis/:id/export` is **one** row, appended after row **41** as **row 42**, over **one** new distinct path, with **one** `.route(` registration in the bin's `router()`. It is GET-only and carries **no F2 envelope**, no `method` token, no `args` and **no method family** (§4.1 derives the cost of a family and why this route must not be one). `:id` is the wiki and is **authoritative** — there is no second copy to disagree with it (the write family's *"`args.wikiId` is authoritative, `:id` decorative"* rule exists because those routes carry both; this one carries one). Rows 1–41 keep their positions and bytes. | §14.11.1's append discipline; `src/server.rs::route_bijection`; §5.1 |
| **WX-2** | **READ-ONLY, NO SIDE EFFECTS** | An export **writes nothing and moves nothing**: no document's `revision`, `updated_at` or `state`; no `:Change` row; no `journal` sequence; no `epoch()`/`commit_epoch()` advance; no cursor or retention-floor move; no ontology revalidation commit; no derived-index rebuild or swap; no `state_annotations` write; no community `STALE` flip. The read may open a connection and a transaction, and it **rolls it back** — **no lock is held after the response**, and no lock is held across pages (§3 WX-3, §6 INV-EX-1). The engine's query-audit log is **not** written: its shape is `{query, filters, mode, resultCount, timestamp, requester}` (§4.3.4) and a bulk export is not a query. **The residual is stated, not hidden:** an export leaves no engine-side trace, so "who exported what" is a **shell-side** audit obligation. | §4.3.4 (audit shape); §4.2.7.2 (no derived write); `SHARDED-RWLOCK-STORE`; durable-store §2.4's "a failed commit, or an uncommitted read, changes nothing observable" discipline (§2.4.2's state rule) |
| **WX-3** | **ONE CONSISTENT SNAPSHOT PER PAGE (and what a concurrent write does)** | Every page is read under **one** snapshot discipline, and the page's `watermark` and its content describe the **same** state: **(a) preferred** — one read transaction per page: open the connection, `begin`, read the watermark and **all** of the page's content inside it, `rollback`; **(b) the named substitute** if (a)'s isolation does not hold — a **token–content–token sandwich**: read `w1`, read the content, read `w2`; if `w1 != w2` retry (bounded, **3** attempts) and then answer **503 `engine_unavailable`**. **What a concurrent write does:** it **never appears** in this export. A write that committed before the page's snapshot is in it; a write that commits while the page is being read is either wholly in or wholly out (never half a document, never an old `revision` with new bytes — the §1.3 tear is exactly what this clause exists to exclude); a write that commits after the page is not in it, and the **next** page's watermark moves, which is what tells the consumer to discard and restart (WX-7). **What this is not:** not a point-in-time read of the store (refused, §4.6) and not a guarantee that **all** pages of an export share a watermark — that is the consumer's check (WX-11), because pages are separate requests. | §1.3 (the tear, measured); §4.6's refusal; `ER-01-FACT-READ`'s per-page coherence watermark (`src/facts/mod.rs:226`); durable-store §2.4 |
| **WX-4** | **THE SNAPSHOT TOKEN SET** | the head carries **`format`** (`"provident-graph/1"`), **`format_version`** (`1`), **`wiki_id`** (the field's spelling of §4.1.1's `wikiId`), **`watermark`** (the decimal engine **raw commit sequence**, `commit_epoch()` — the ER-01 fact watermark, chosen because it also moves on a fact write, which the change sequence does not), **`limit`**, **`cursor`**, **`complete`** and **`counts`**. Each item carries its own `revision` (documents) or its fact's `updated_at` (facts). **`cursor` is `"<watermark>:<ordinal>"`** — the same `<decimal>:<decimal>` shape as the landed U4/ER-01 resume token, where the second term is the **item ordinal already delivered** (not a page number, §4.3). **No `last_seq` and no `commitToken` is exported** per fact: those are *write preconditions on this instance* in a **different value space** from the change feed's (`docs/defects.md` `SHOULD-P1`), and exporting one would invite exactly the comparison that defect records. **Accepted churn, inherited not introduced:** an unrelated wiki's committed write also moves `commit_epoch()`, so it restarts a live export (`ER-01-WATERMARK-CHURN`). | ER-01 §11/§13; `src/relate/port.rs:514` (`commit_epoch`), `:502`/`:527` (the change sequence); `src/bin/gnosis_server.rs:1006/1042` (the landed resume-token shape); `docs/defects.md` `SHOULD-P1` |
| **WX-5** | **WHAT A WIKI EXPORT CONTAINS** | **(i) the wiki record** (`{wiki_id, name}`, §4.1.2); **(ii) every document in the wiki**, in the **landed `Document` body** — `document_id`, `wiki_id`, `revision`, `state`, `graph {nodes, edges}`, `title`, `created_at`, `updated_at`, `tags`, `author`, plus the **C4b `attests_*` binding fields where present** — i.e. byte-identical to what `GET /documents/:id` serves, so a fiat attestation document is exported as an **ordinary document** (its binding rides in the body; there is no separate "reference state" item to look for); **(iii) the wiki's facts**, in the E1 `FactView` projection minus `last_seq` (WX-4); **(iv) — if `D-EX-6` rules *include* — the wiki's ontology instances** (annotations) as their own items; **(v) — if `D-EX-5` rules *snapshot* — the store-global ontology declaration set** in the **first page's** head, labelled `scope: "store"`, with `registrySchemaVersion`. **No `documents: []` is a `404`:** an empty wiki is a `200` with an empty `items` array and `complete: true`. | §4.1.1–§4.1.3; §4.3.1–§4.3.2; `src/store/mod.rs:197` (`Document` serde body); §14.10 clause 8 (the C4b binding); §8 D-EX-5/D-EX-6 |
| **WX-6** | **WHAT IT DELIBERATELY DOES NOT CONTAIN** | **excluded, each with its reason:** **rules and waivers** — consumer-authored `should` policy records (§4.9), not graph content; a mirror must not silently inherit another instance's enforcement/completeness policy (`D-EX-7`); **the query-audit log**, **the change feed**, **cursors, the retention floor** — instance-local, and a mirror's cursor is meaningless on another store; **every derived artifact** — vector/lexical indexes, fusion scores, the incomplete view, a community's derived state (rebuildable, §4.2.7.2, and not portable); **the durable store's on-disk artifacts** — checkpoint, WAL/journal files, format headers, epochs (that is whole-store restore's path, §2.5); **document history** — the store keeps the current revision only (N-EX-8); **secrets and host state** — the boot token, provider configuration, file paths, environment; **`last_seq`/`commitToken`** per fact (WX-4). **The registry is store-global, and that is a finding, not a preference:** `declare_ontology_type`/`_property`/`_constraint` are keyed by `(entity, type, …)` with **no wiki term** (`src/relate/store.rs:1372/1467/1680/1969`), so there is **no "this wiki's ontology"** to export — a per-wiki subset would have to be invented, and inventing it is how a second source of truth starts. | §4.2.7.2; §4.9; §2.5; `src/relate/store.rs:1372` (`ontology_registry` is store-wide); §8 D-EX-5 |
| **WX-7** | **THE PAGE, THE CURSOR AND THE OVER-CAP OUTCOME** | `limit` is **1..=100, default 50** — **an unparseable, a zero and an over-100 `limit` are all the same `400 validation_error` naming the parameter and the bound** (one refusal, not two). `cursor` is absent (start at ordinal 0) or `"<watermark>:<ordinal>"`; a **malformed** cursor (`"abc"`, `"1:"`, `":2"`, `"1:2:3"`, negative) is **`400 validation_error`**; a cursor whose watermark **differs** from the freshly-read watermark **restarts at ordinal 0** with the current watermark — the landed `effective_page` rule (`src/bin/gnosis_server.rs:1042`), stated here so the export inherits it deliberately rather than by accident — and the consumer **must** treat that as "discard what you have" (WX-11). **The byte ceiling:** a page is truncated **at an item boundary** when the next item would push the encoded page past **1 MiB** (the batch route's pinned figure, §14.10 clause 6), and **at least one item is always served** — so a **single document larger than the ceiling is served whole**, and the response legitimately exceeds 1 MiB in that one case. That is the documented bound: **one document is the atom**, splitting one is a different contract (N-EX-8's vicinity) and refusing it would make a wiki with one large document **unexportable**, which defeats G1. `complete` is `true` **iff** this page contains the last item of the walk. An `ordinal` at or past the end is a `200` with `items: []` and `complete: true` (the family's past-the-end rule), never a 404/416. | §14.11 clause 1 (page bounds, past-the-end), §14.10 clause 6 (the 1 MiB figure); `src/bin/gnosis_server.rs:1042`; `er-01` §3.6; §6 INV-EX-4 |
| **WX-8** | **THE ORDER AND THE DETERMINISM** | Items are ordered **documents** (`document_id` ascending, the store's string order), then **facts** (`fact_key` ascending), then **instances** (`document_id`, `node_id`, `type` ascending) — the same order the family's own reads use (`ORDER BY doc, id`). **Nothing time-varying is in the body:** no `exportedAt`, no request id, no random salt, no `HashMap` iteration order, no clock read. Therefore **two exports of an unchanged wiki are byte-identical** — head, `watermark`, `cursor`, `counts` and items — and a consumer may hash the concatenation and compare it across pulls. **`watermark` is part of that identity**, so "same bytes" is a claim about **one** wiki at **one** state, which is the only claim worth making. | ER-01 §13's stable ordering; `list_wiki_nodes`'s `ORDER BY doc, id`; §2.1 G5; §6 INV-EX-3 |
| **WX-9** | **NO NEW ERROR CODE — ARGUED** | The §11 table **stays 24 rows** and `StoreError` **24 variants**, because every outcome the export can produce is **already** representable and **no outcome is left over**: `400 validation_error` (**both** `limit` shapes and the malformed cursor — a *request-shape* failure, which is what `ValidationError` means); `404 wiki_not_found` (FS-2); `503 engine_unavailable` (FS-8 — the availability class, which is what WX-3's retry exhaustion is; it is **safe to retry**, and the export is a read, so the retry cannot land anything twice); `401 unauthenticated` (**transport**, §14.5's closed outcome, **never** a §11 row); `500`-class outcomes are the existing engine's own and are not added to by this route. **Specifically refused:** no `stale_revision` (the revisioned projection is refused, §4.6, and `RESERVED-ERRVARIANTS-DISCIPLINE` bars a variant whose generating step cannot run); no `export_too_large` (there is no unservable request — the ceiling is item-granular and one item always fits, WX-7); no `export_incomplete` (incompleteness is normal traffic, carried by `complete`, not an error); no `resync_required` (**the export is not the feed**, WX-2/WX-6, and ER-01 §3.6 sets the precedent for a snapshot pager). **The reverse lookup and the enumerators are untouched**, so `code_table()`, `from_wire`, `server_status`, the golden vectors and every hand-maintained variant list stay green. | §11 (the 24 rows), §5 (the map's closure rule); durable-store §2.14 (`RESERVED-ERRVARIANTS-DISCIPLINE`); §14.5 (the 401); er-01 §3.6 (no `resync_required`) |
| **WX-10** | **THE TRANSPORT BOUNDARY AND THE REFUSAL NESTING** | A **plain-JSON** read: `Content-Type: application/json` exactly, **no F2 envelope**, and **every** refusal is the **top-level** `{code, message}` shape (the paged-read convention: `GET /changes`, `GET /wikis/:id/nodes`, the fact reads) — the envelope's `payload.error` nesting belongs to the write families and is **not** used here. The route requires the boot's Bearer token like every non-exempt row (only `GET /engine/status` is exempt); a token-less request is the closed **`401 unauthenticated`**, not a §11 row and not a policy decision. **No consumer may parse a `message`** (its wording is unpinned, the `WCS` M-6 precedent). | §14.5; §14.11 clause 7; P1a's NEW-2 transport posture |
| **WX-11** | **CONSUMER OBLIGATIONS** | a consumer **may** rely on: (a) **every document item being exactly the `GET /documents/:id` body**, so existing decoders work unchanged; (b) **all pages of one artifact sharing one `watermark`** *if it checks it* — and the obligation is the check: **a page whose `watermark` differs from the first page's means "discard and restart", not "append"**; (c) the concatenation of all pages from a cold start containing **each item exactly once** (INV-EX-5); (d) `counts` describing **the wiki**, not the page (the E1-4 rule), computed in the same snapshot; (e) `complete: true` **iff** the walk is finished. A consumer **must not**: treat the artifact as a source of truth or reconcile *engine-ward* from it (INV-EX-7); assume a document's `state`/`reference` `state` is a *fresh* derivation on its own store (it is the **exporter's** derivation at that watermark); assume the ontology snapshot is wiki-scoped (it is `scope: "store"`, WX-5/v); assume `last_seq`/`commitToken` is anywhere in the body (it is not, WX-4); parse a `message`. **Retention:** an export is **not** a retention guarantee — the engine may trim its journal (§2.15) and may delete documents between two exports; a consumer that needs a copy **keeps its copy**. | ER-01 §13 (E1-4); §2.15; WX-4/WX-5; §6 INV-EX-5/INV-EX-7 |
| **WX-12** | **WHAT THIS UNIT DOES NOT DO — RESTORE IS NOT IN IT** | **An export is not an import, and this unit adds no restore path.** Importing a single wiki needs **its own contract**, and the six reasons are named so nobody assumes one: **(a) id allocation** — the receiver's `documentId`/`wikiId` come from the store's monotonic counter (`ID-SCHEME-RECONCILE-MONOTONIC`), so a restored document either keeps a foreign id (colliding with the receiver's `next_id` after a reopen, §2.7) or must be re-allocated, which breaks every citation and `attests_replaced_document` reference that names it; **(b) revision and precondition semantics** — a restored document lands at what `revision`, and what does a caller's `base_revision` mean across the restore (§4.1.4, §2.6's "what a revision means across a restore")? **(c) fact-key and annotation collisions** — `(wikiId, factKey)` is unique per wiki (§4.3.1) and the annotation label is entity-scoped (`Ont_<entity>_<type>`), so an import either refuses, overwrites or forks; **(d) constraint validation** — the receiver's native constraints and `INIT_CONSTRAINTS` (7) must hold over the imported rows, and `required`/`default` property declarations are validated at write time; **(e) the store-global registry** — an imported wiki's types may not exist on the receiver, and declaring them mutates **other wikis'** vocabulary (WX-6); **(f) feed and token meaning** — would an import write `:Change` rows (with which `seq`?), and what does a `commitToken` mean across a restore (§2.13)? **Whole-store restore from the durable checkpoint remains the restore path** (§2.5: `open` = recover-or-refuse, the only recovery path). **This is recorded as a future decision, not designed here** (§8 D-EX-7's second half). | §4.1.4, §2.6, §2.7, §2.13, §2.15, §2.5; §4.3.1; `decisions.md` `ID-SCHEME-RECONCILE-MONOTONIC`; §4.2.7.2 |

---

## 4. The wire surface (the owner's four questions, answered)

### 4.1 The exact route, and why a method family is a real cost

**The route is `GET /wikis/:id/export`, with the wiki in the path and the two
paging arguments (`limit`, `cursor`) in the query.**

Why not a method token (an `exportWiki` inside an F2 envelope)? Because a method
token means **a method family**, and a family is not free in this codebase:

- a **`wire/` codec module** — a request type, a response type, an encoder and a
  decode-then-validate path (`src/wire/`'s shape, §6/§7 of the wire contract);
- a **method enum** with a `FromStr`/`Display` bijection, a `UnknownMethod`
  arm and its own conformance cells (the `CrudMethod`/`OverrideMethod`/
  `BatchMethod` precedent, each of which owns a table and a codec);
- an **`ENGINE_ENDPOINTS` guard** — that table is the 11-row CRUD bijection
  (`route_bijection_crud_paths_equal_engine_endpoints`'s filter,
  `src/wire/graph.rs:57`), and a new family either widens it (an 11-row frozen
  table **moves**, with every pinned assertion that reads it) or needs a second
  guard of its own;
- **and it buys nothing.** A GET with two query parameters needs no envelope, no
  `caller`, no `authorship`, no `schemaVersion` and no request body — the
  envelope exists to carry a **method + typed args**, and this route has
  neither. The plain-JSON paged-read family already exists and already crosses
  the wire (`GET /wikis/:id/facts`, `/nodes`, `/edges`, `GET /changes`).

**The census arithmetic is what makes this a forced choice, not a taste:** one
GET path costs exactly **+1 row, +1 path, +1 registration, +1 non-exempt AUTH
row** (§5.1). A family would also cost the `ENGINE_ENDPOINTS` question, which is
a bigger change than the whole unit.

### 4.2 The response shape

The head (`format`, `format_version`, `wiki_id`, `wiki`, `watermark`, `limit`,
`cursor`, `complete`, `counts`, and — under `D-EX-5` — the first page's
`ontology` snapshot) plus a **homogeneous-by-discriminator** `items` array of
`{kind, …}` objects. The discriminator is required rather than a per-family
array because the three families share **one** cursor space: a consumer that
resumes at ordinal *n* must not have to know which family *n* fell into.

Field-name casing is the store's own (`wiki_id`, `fact_key`, `updated_at` — the
`Document`/`FactView` bodies' serde spelling, unchanged), **not** the envelope's
camelCase: this route carries no envelope, so the envelope's casing rules do not
apply to it (§14.11's plain-JSON reads already ship snake_case heads:
`page_size`, `watermark`).

### 4.3 Paging, the cursor, and the over-cap outcome

**The idiom is the ER-01 snapshot-paged envelope, with the page number replaced
by an item ordinal.** That is a deliberate, argued divergence:

- ER-01's `{"items", "total", "page", "page_size", "cursor", "watermark"}` with
  `cursor = "<watermark>:<page>"` is the landed idiom, and it is right for a
  **list** whose pages are independently meaningful.
- An export's pages are **concatenated into one artifact**, and its pages are
  bounded by **bytes as well as count** (WX-7). With page arithmetic, a size-
  truncated page silently **skips** items, because page *n+1* starts at
  `n × limit`. The two ways out are (i) redefine `page` as "the *n*-th page of a
  size-bounded walk" — which makes resuming at page *n* re-walk and re-encode
  every earlier page, turning a large export **quadratic**, or (ii) make the
  cursor carry the **position**. (ii) is chosen; the cursor keeps the family's
  `<decimal>:<decimal>` shape, so a consumer that already treats the family's
  cursor as opaque needs no new parser.
- `total` is not a term of the cursor either: `counts` gives the wiki's size,
  and the ordinal is what addresses.

**Over-cap outcome:** `limit` outside `1..=100` (or unparseable) is **one**
`400 validation_error` naming `limit` and the bound; a document that alone
exceeds the 1 MiB ceiling is **served whole** and is **not** a refusal (WX-7).
No new code — WX-9.

### 4.4 The format, and the contents boundary

**The per-document payload is the landed `Document` body, labelled
`format: "provident-graph/1"`, `format_version: 1`.** The argument is not "JSON is
nice": it is that a **second** serialisation of the same graph is a second
representation whose equivalence the engine could not establish — the same
reason §4.2.7.2 gives for derived indexes, and the same reason the settings
review refused a compiler. Whatever `GET /documents/:id` returns today **is**
what crosses this wire; the export may not disagree with it, because a consumer
that reads one document directly and the same document from an export must get
the same bytes.

**Honest gap, marked:** this repo contains **no `provident-graph/1` schema
document**. The format name is the suite's canonical push contract
(`docs/decisions.md` `GRAPH-PUSH-FORMAT`) and `gnosis.md` §4.1.1/§5.2 name it; the
**only** serialisation that exists here is the `Document` serde body. If the
suite's `provident-graph/1` is *not* that body, the reconciliation is an
**upstream ask** (`docs/HANDOFF.md`), not something this unit may invent (§7.3
U-2).

The **contents boundary** is WX-5 (included) versus WX-6 (excluded). The four
genuinely open content questions — facts inline or on their own route, the
store-global ontology snapshot, instances/annotations, rules/waivers — are
**§8 D-EX-4…D-EX-7**, because each is a real cost/benefit choice the owner
should make rather than a consequence of the model.

### 4.5 Read-only, and how a test sees it

WX-2 is stated as a set of **observables**, not a promise: `revision` per
document, `updated_at`, `epoch()`/`commit_epoch()`, `change_cursor()`,
`retention_floor()`, the `/changes` feed's length, and the incomplete view's
`watermark` are each snapshotted before and after any number of exports and must
be **unchanged** (§9 T-EX-9). The one thing a test **cannot** assert in-process
is "no lock is held after the response"; the falsifiable form is the source
census (no **lock guard** — `Mutex::lock`/`RwLock::read`/`RwLock::write` —
outlives the handler body, the `P-IM-44` source-text precedent) plus the behavioural cell that a second request
is served while a first is in flight.

---

## 5. Census delta and the pinned assertion sites

### 5.1 The delta, derived (not assumed)

| figure | now | after | derivation |
| --- | --- | --- | --- |
| `route_bijection()` rows | **41** | **42** | one row appended after row 41 (`GET /wikis/:id/export`). **The row count is the authority.** |
| distinct paths | **35** | **36** | one new path; the route is GET-only, so it is **not** a seventh two-verb path — `TWO_VERB_PATHS` stays `[&str; 6]`, and `42 − 36 = 6` holds. |
| live `router()` registrations | **36** | **37** | one `.route(` per new path (the pinned style); the pre-growth `+1` "one legacy path registered twice" term is unmoved. |
| non-exempt AUTH rows | **40** | **41** | rows − 1: `GET /engine/status` stays the single exemption. |
| `ENGINE_ENDPOINTS` | **11** | **11** | CRUD table only; no CRUD path is added (N-EX-5). |
| §11 wire codes / `code_table()` | **24** | **24** | WX-9's argument; nothing is unrepresentable. |
| `StoreError` variants | **24** | **24** | same. |
| closed `/changes` `kind` set | **21** | **21** | a read emits no row and advances no cursor (WX-2/WX-6). |
| `BATCH_METHODS` | **8** | **8** | the batch allowlist is **writes**; a read is not an op. |
| `INIT_CONSTRAINTS` | **7** | **7** | no eighth constraint. |
| `registrySchemaVersion` | **3** | **3** | no record-format change (the export reads the registry, it does not migrate it). |

**The arithmetic, stated without an invented identity:** `rows 42 = paths 36 +
6` (the six two-verb paths: `/documents`, `/documents/:id`, `/wikis`,
`/ontology/instances`, `/wikis/:id/rules`, `/wikis/:id/waivers`);
`registrations 37 = paths 36 + 1` (the one legacy path registered twice — that
`+1` is that path's registration form, not an invariant); `AUTH 41 = rows 42 −
1`.

### 5.2 The pinned assertion sites the unit must re-pin

**This is the list a unit actually goes red on**, modelled on
`wiki-compilation-settings-review.md` §6.1 (read from branch
`spec/wiki-compilation-settings` at `6fa2a1d`). It is **not** "three docs
figures": the route census is asserted in code and in tests in **fourteen files**
(two `src/`, twelve `tests/`, including one live target) plus **three docs**, and
a **name can appear twice for two different constants** — which is precisely how
a composition-only note misses a bare literal.

| site / literal | now | after | where (this pass's reading) |
| --- | --- | --- | --- |
| `route_bijection()`'s table | 41 rows | **42** | `src/server.rs:149` (the table) **and** its own doc block above it (which states 41/35/36 and the unmoved set) |
| the bin's `router()` | 36 `.route(` | **37** | `src/bin/gnosis_server.rs` (`fn router`), and the append-discipline comment block at `:2055`–`:2131` |
| `TOTAL_ROWS` | **41** | **42** | `tests/auth_transport_conformance.rs:183`, `tests/props_auth.rs:459` (**two** independent copies) |
| `NON_EXEMPT_ROWS` | **40** | **41** | `tests/auth_transport_conformance.rs:186`, `tests/props_auth.rs:462` |
| `ROUTER_ROUTE_CALLS` | **36** | **37** | `tests/auth_transport_conformance.rs:196`, `tests/props_auth.rs:467` (`tests/props_gnosis_server.rs:947` **parses** the literal from source, so it needs no edit) |
| `DISTINCT_PATHS` | **35** | **36** | `tests/auth_transport_conformance.rs:206`, `tests/props_auth.rs:473` |
| `TWO_VERB_PATHS` | `[&str; 6]` | **unmoved** | `tests/auth_transport_conformance.rs:211`, `tests/props_auth.rs` — **the export is GET-only and must not be added here**; a unit that adds it has mis-modelled the route |
| the request-encoding partition | 13 terms `= 40` | **14 terms `= 41`** | `tests/auth_transport_conformance.rs:222-273`'s `CLASS_*` constants and the `11 + 4 + … = 40` identity comments: one new class `CLASS_EXPORT_READ = 1` (a plain-JSON, size-bounded read with a resume cursor), **or** the export joins `CLASS_PAGED_READ` `2 ⇒ 3`; the new class is recommended and either way the sum is 41 |
| `P-IM-44` cases | **80** (`40 × 2`) | **82** (`41 × 2`) | `tests/props_auth.rs:1200-1206`'s message prints the corpus size; the matrix is `NON_EXEMPT_ROWS × 2`. **Its cap equals its executed count**, so the cap moves `89 ⇒ 91` |
| `P-IM-44` cap / `B_AUTH_IM44` | **89** | **91** | `tests/props_auth.rs:292` (`B_AUTH_IM44`), `:3807`'s `pinned_caps[0]` |
| `P-IM-48` cases / cap | **84** | **86** | `tests/props_auth.rs:333` (`AUTH_EXECUTED_IM48 = 84`), `:296` (`B_AUTH_IM48 = 84`), `:3807`'s `pinned_caps[4]`, and `tests/auth_transport_conformance.rs:2834`'s message |
| `AUTH_EXECUTED_TOTAL` | **267** | **271** | `tests/props_auth.rs:350` — `89 + 35 + 8 + 12 + 84 + 26 + 13 = 267`; the two matrix rows move `89 ⇒ 91` and `84 ⇒ 86`, so the total gains **4** (`267 + 2 + 2`) |
| `AUTH_CAP_TOTAL` / `pinned_caps` | **400** / `[89,40,31,61,84,40,55]` | **400** / re-budgeted (below) | `tests/props_auth.rs:360` (`AUTH_CAP_TOTAL`), `:3807` |
| the **offset** cap that holds `Σ caps = 400` | `P-IM-47` **61** | **57** | `tests/props_auth.rs:3807`'s `pinned_caps[3]` — executed `12`, so a 57-cap leaves 41 cases of headroom; **a unit that raises a cap without naming its offset lands a red register** (§5.3) |
| `IN_FORCE_ROWS` — the **composed** constant | composition, `= 41` | **`+ EXPORT_ROW_GROWTH = 1`** | `tests/a2_override_routes_conformance.rs:243-256` — the unit **adds its own term** (`EXPORT_ROW_GROWTH`), it does not hand-edit the sum |
| `IN_FORCE_ROWS` — the **bare** literal | **41** | **42** | `tests/props_a2.rs:329` (a **second, independent** constant of the same name; asserted at `:1241`, `:1586`, `:2979`, whose message text also reads "41 paths") |
| the 405-class message | `(40 − 4 − 11 = 25)` | `(41 − 4 − 11 = 26)` | `tests/a2_override_routes_conformance.rs:924-930`'s assertion message |
| `p_im_3_route_bijection`'s bare literals | `41` / `35` / `6` / `36` | `42` / `36` / `6` / `37` | `tests/props_gnosis_server.rs:784`, `:877`, `:881`, `:883`; and the parsed-literal asserts at `:935` (`props_a2.rs IN_FORCE_ROWS`) and `:939-941` (`TOTAL_ROWS` in both AUTH files) |
| `table.len() == 41` | **41** | **42** | `tests/gnosis_server_conformance.rs:346`; `tests/ontology_live.rs:972` ("all 41 rows are routed"); `tests/blind_p2_gnosis_server_greens.rs:385`; `tests/batched_writes.rs:3816`; `tests/blind_batch_greens.rs:403`; `tests/blind_a2_override_routes_greens.rs:250`, `:288`, `:298` |
| the 41-row **sum messages** (each enumerates the growth terms) | `… = 41` | `… + 1 = 42` | `tests/ontology_surface_conformance.rs:3892`, `tests/blind_a2_override_routes_greens.rs:252`, `tests/blind_batch_greens.rs:415` ("41 rows over 35 distinct paths" ⇒ 42/36) |
| the docs' own census cells | 41/35/36/40 | 42/36/37/41 | `docs/decisions.md` (the unit's row), `engine-wire-contract.md`'s **new appendix**, `docs/HANDOFF.md`'s notice |

**Two names are deliberately listed twice** (`IN_FORCE_ROWS` composed *and* bare;
`TOTAL_ROWS`/`NON_EXEMPT_ROWS`/`DISTINCT_PATHS`/`ROUTER_ROUTE_CALLS` in **both**
AUTH files) because **two different constants carry each name**. A
composition-only note reaches green and reddens a later unit.

### 5.3 The AUTH registers: **+6 executed**, and the cap re-budget

The AUTH instruments move in **three** places, and the total is **six executed
cases** — not four, and certainly not the `+6/+6` a **three-row** unit like the
settings family moves:

| instrument | row | cases now | after | capped? |
| --- | --- | --- | --- | --- |
| `tests/props_auth.rs` | `P-IM-44` (the on-path matrix, `NON_EXEMPT_ROWS × 2`) | **80** | **82** | **yes** — cap `89 ⇒ 91` |
| `tests/props_auth.rs` | `P-IM-48` (the seam/corpus row) | **84** | **86** | **yes** — cap `84 ⇒ 86` |
| `tests/auth_transport_conformance.rs` | the on-path probe (`401` + `200`, one pair per non-exempt row) | 40 pairs | **41 pairs** | **no** — the target carries no cap |

So: **`AUTH_EXECUTED_TOTAL` `267 ⇒ 271`** in the capped layer (+2 +2), and **`+2`
in the conformance target** — **`+6` executed across the AUTH instruments**, of
which **four** are inside the ≤ 400 budget.

**The re-budget, as a rule.** Two cap-equal register rows move (`P-IM-44`
`89 ⇒ 91`, `P-IM-48` `84 ⇒ 86`), adding **4** to `Σ caps`; the layer's ceiling is
`Σ caps ≤ 400` (with `AUTH_CAP_TOTAL` pinned at exactly 400), so the move is
**offset, not absorbed**: **`P-IM-47`'s cap goes `61 ⇒ 57`** (executed 12, so 41
cases of headroom remain) and `Σ caps` lands **on 400**:
`91 + 40 + 31 + 57 + 86 + 40 + 55 = 400`. The executed total and the cap total
therefore move for **different** reasons: executed `267 ⇒ 271`, caps `400 ⇒ 400`.

**The `§14.11.1`-style AUTH class sum** (13 terms `= 40`) becomes **14 terms
`= 41`** — one term, whichever class constant the unit chooses (§5.2). The docs
identity in `engine-wire-contract.md` §14.11.1 and in the new appendix must be
restated with it; **that prose is a site**, not a comment.

### 5.4 What does not move, and why (the no-new-code argument, restated as a census)

`ENGINE_ENDPOINTS` **11** (no CRUD method, N-EX-5) · §11 codes **24** and
`code_table()` **24** and `StoreError` **24** (WX-9: every outcome has a row — the
three the export actually uses, plus the transport `401`) · the
closed `kind` set **21** (a read emits no row) · `BATCH_METHODS` **8** (the
allowlist is writes) · `INIT_CONSTRAINTS` **7** · `registrySchemaVersion` **3** ·
`OVERRIDE_ENDPOINTS`/`OverrideMethod` **4 / 4** · the golden vectors (§12 of the
wire contract) — **no new literal**, because this route has no envelope and no
codec, so V-1…V-8 are untouched and no new vector is owed.

---

## 6. Invariants

| # | invariant | why / cites |
| --- | --- | --- |
| **INV-EX-1** | **An export mutates nothing and holds nothing.** For any number of exports, no document's `revision`/`state`/`updated_at`, no `epoch()`/`commit_epoch()`, no `change_cursor()`/`retention_floor()`, no `/changes` row, no derived index and no ontology validity result changes; and no lock acquired by the request outlives the response. | WX-2; §4.2.7.2; `SHARDED-RWLOCK-STORE`; T-EX-9 |
| **INV-EX-2** | **A page's token and a page's content are one state.** Within a page, `watermark` and the items describe the same committed state — never an old `revision` with new bytes (§1.3's tear). **Across** pages, coherence is the consumer's check: one watermark per artifact, or discard. | WX-3/WX-4; T-EX-7; P-EX-1 |
| **INV-EX-3** | **Determinism.** Two exports of an unchanged wiki are byte-identical — head, watermark, cursor, counts, items — for any insertion history and any hash-map iteration order. | WX-8; T-EX-10; P-EX-2 |
| **INV-EX-4** | **Boundedness.** No page carries more than `limit` items; no page's encoded size exceeds the ceiling **unless a single item does**, in which case that item is served alone; no request materialises the wiki (or more than one document at a time beyond the page's already-encoded items). | WX-7; §2.1 G6; T-EX-12; P-EX-5 |
| **INV-EX-5** | **Partition and completeness.** Concatenating all pages from a cold start yields **each item exactly once**; `complete` is `true` **iff** the last item is on that page; `counts` describes the wiki, not the page, and agrees with the concatenation. | WX-7/WX-11; T-EX-3; P-EX-4 |
| **INV-EX-6** | **Wiki isolation, with cross-wiki references marked but never followed.** Only the named wiki's documents and facts are items; a citation into another wiki carries its `wiki_id`/`cross_wiki` marking (the E1 projection) and the other wiki's content is **not** inlined. | §4.1.2, §4.2.2 (`crosslink`); ER-01 §13; T-EX-11 |
| **INV-EX-7** | **No second source of truth.** The export is a **projection**; nothing derived from it is written back, and no engine path reads it. A mirror that diverges is a **consumer defect**, and the engine's copy remains the authority. | §4.2.7.2; WX-11; §7.1 R-EX-4 |
| **INV-EX-8** | **Provenance sufficiency.** What a consumer needs to trust the artifact and detect drift is **in the body**: `format`, `format_version`, `wiki_id`, `watermark`, and a `revision` per document. Nothing requires a side channel, a header or an out-of-band note. | §2.1 G4; WX-4; T-EX-2 |

---

## 7. Risks and alternatives

### 7.1 Risks

| # | risk | mitigation / status |
| --- | --- | --- |
| **R-EX-1** | **The snapshot assumption is unverified.** WX-3(a) needs the dependency's read transaction to be a stable snapshot; that is a **relate-side** property this repo cannot read (§7.3 U-1). If it is not, the page can still tear. | WX-3(b)'s sandwich is the **named substitute**, and the unit owes a **measurement cell** (open a txn, read, commit on another connection, re-read: the token and the bytes must not move) **before** (a) is relied on. If neither holds, the unit **stops and returns to the gate** — it does not ship a best-effort export. |
| **R-EX-2** | **The export becomes a load amplifier.** A large wiki exported repeatedly is a lot of reads, and the shell may have no rate limit. | No new lock (so no writer starvation), a byte ceiling per page (WX-7), and the **bench obligation** named in §9.3. Rate limiting is **shell-side** (N-EX-10). |
| **R-EX-3** | **Watermark churn.** An unrelated wiki's write restarts a live export. | Inherited (`ER-01-WATERMARK-CHURN`), stated in WX-4, and cheap for the consumer (restart from 0 and compare bytes — the artifact is idempotent, INV-EX-3). |
| **R-EX-4** | **A trusted mirror.** A consumer stores the artifact, drifts, and answers "current" from it. | WX-11(a)–(e) + INV-EX-7: the watermark travels with the bytes, "current" requires a fresh export, and the engine stays the authority. The **HANDOFF notice** (owed by the unit) states it to the shell. |
| **R-EX-5** | **Format drift.** `provident-graph/1` is not defined in this repo (§4.4). | The exported body **is** `GET /documents/:id`'s body; a change to that body is a **`format_version` bump** and a gate-1 amendment; the reconciliation is an upstream ask (§7.3 U-2). |
| **R-EX-6** | **The attestation record is silently lost.** A mirror that reconstructs documents *without* the C4b `attests_*` fields loses the audit binding (the fields are `skip_serializing_if`-present, so a naive rebuild drops them). | WX-5(ii) exports the **landed body**, so the fields ride along by construction; T-EX-13 asserts it. |
| **R-EX-7** | **"Export implies import."** A consumer will assume the artifact restores. | WX-12 + N-EX-1 + §2.3 state it three times; the unit owes a `docs/HANDOFF.md` notice. **No response field is invented to police it** (a `restorable: false` flag would be a wire promise about a route that does not exist). |
| **R-EX-8** | **The appendix number collides.** This unit's consumer appendix should be `engine-wire-contract.md` **§14.13**, but **§14.12 is unmerged** (it lives on `spec/wiki-compilation-settings`). | §5.2/Appendix C name it **§14.13 provisionally**; the unit lands the appendix **after** the settings branch merges, or renumbers at that moment. The **number is not the contract** (the clause name is the anchor — the §8.1 precedent). |
| **R-EX-9** | **The ontology snapshot is store-global and duplicated per export.** It may also be stale relative to a *later* declaration. | It is read **in the same snapshot** (WX-3) so it cannot be stale *within* an artifact; `scope: "store"` prevents a consumer reading it as wiki-scoped (WX-5/v); `D-EX-5` offers "pointer only" for an owner who prefers not to duplicate it. |
| **R-EX-10** | **One unbounded item.** A single 200 MiB document is served whole (WX-7), so the *response* has no byte bound in that case. | Stated, not hidden: the bound is **item-granular**, the alternative (refusing) makes a wiki unexportable, and splitting a document is a **different contract** (N-EX-8's vicinity). A future "document chunking" proposal is the vehicle, not a clause here. |

### 7.2 Alternatives, and why each is refused or parked

| # | alternative | disposition |
| --- | --- | --- |
| **A-EX-1** | **One unpaged response** (the whole wiki in one body) | **Refused.** It materialises the wiki (G6), has no bound at all, and a large wiki would be unservable by any transport. |
| **A-EX-2** | **An SSE stream** (`text/event-stream`, an `export` frame family with `document`/`fact`/`done` events) | **Parked, not refused.** It is the right successor if a wiki is too large to page comfortably: it needs a new frame family (a `ChangeEvent`-like codec, a client switch, a `done` frame, an error frame) — a **bigger** cost than this unit and a **different** one (streaming semantics, reconnect, backpressure). The paged idiom is landed and the shell already reads it. |
| **A-EX-3** | **Compose it from the existing routes** (`/nodes`, `/edges`, `GET /documents/:id`, `/facts`) | **Refused.** No shared token ⇒ no watermark ⇒ no drift detection (§1.4); no document metadata/`revision`/`state` in the node/edge pages; N+1 proxy-hostile body-carrying GETs; and the composed artifact would be **unprovable** as one state. |
| **A-EX-4** | **A batch method** (`POST /batch` with an `exportWiki` op) | **Refused.** The allowlist is **eight writes**; a read in it is a second surface with a write-shaped response (`failedOp`/`applied`/`commitTokens`) that a read cannot fill truthfully. |
| **A-EX-5** | **A per-document conditional read** (`If-None-Match`, a document `ETag`) | **Parked.** It is a *diff* optimisation for a mirror, not an export; it needs an ETag definition (a canonicaliser decision, N-EX-9's cost) and does not deliver a wiki artifact. The export's watermark + determinism already gives artifact-level diffing. |
| **A-EX-6** | **Serve the durable checkpoint bytes as the artifact** | **Refused.** That is a **whole-store** artifact (every wiki plus the journal/meta head — and, after the relate cutover, no persisted derived artifact at all, `RELATE-CUTOVER-D-3-LANDED`), it is a **restore** input (§2.5), and it is not a wiki. It also hands a consumer the store's on-disk format, which is not a wire contract. |
| **A-EX-7** | **Add a §11 row** (`export_too_large`) | **Refused.** No request is unservable: the ceiling is item-granular and one item always fits (WX-7). A code whose generating step cannot run is barred by `RESERVED-ERRVARIANTS-DISCIPLINE`. |
| **A-EX-8** | **A container** (zip/tar + a manifest with a checksum) | **Refused for v1, parked with restore.** The container is a **restore** decision (N-EX-1) and the manifest's checksum is a canonicaliser decision of its own cost (WCS-9). A consumer that wants one can build it from the pages — determinism makes that safe (INV-EX-3). |

### 7.3 Unverified in this pass (marked, not assumed)

| # | item | why it could not be verified here |
| --- | --- | --- |
| **U-1** | **The read transaction's isolation level** (whether a `begin` … `rollback` window pins a snapshot against concurrent commits) | `relate` is a **git dependency** (`Cargo.toml:32`, rev `2e1b4ad8…`), not vendored in this tree; its `Connection::begin` semantics are not readable from here. WX-3 names the substitute and R-EX-1 the measurement cell. |
| **U-2** | **Whether `provident-graph/1` *is* the landed `Document` body** | no schema document for the format exists in this repo; `gnosis.md` §4.1.1/§5.2 and `docs/decisions.md` `GRAPH-PUSH-FORMAT` **name** it. §4.4 states the consequence and the upstream ask. |
| **U-3** | **`commit_epoch()` across a durable reopen** | `port.rs:527` says the adapter's **change sequence** is restored across a reopen by its own persisted head; whether relate's **raw** `last_token()` (which `commit_epoch()` reads, `port.rs:514`) is restored is **not stated**. If it is not, the token is only a **within-a-process** coherence token — which is still enough for INV-EX-2, because a reopen either restores it (unchanged) or resets it (changed), and WX-7's watermark check turns a change into a **restart**, never a splice. This row records the reading rather than assuming it. |
| **U-4** | **The per-page cost** | not measured; the unit owes a bench (§9.3), like SH-47's. |
| **U-5** | **How many ontology declarations a wiki indirectly depends on** | the registry is store-global with no per-wiki term and (as far as this pass read) no declaration cap; if a store can carry thousands of types, `D-EX-5`'s snapshot has a size question that this pass cannot quantify. |
| **U-6** | **§6.1 of `wiki-compilation-settings-review.md` as the model for §5.2** | that file exists **only on branch `spec/wiki-compilation-settings`** (commit `6fa2a1d`), not on this branch's `main`; §5.2's shape is modelled on it **as read from that commit**, and its `§14.12` is unmerged (R-EX-8). |
| **U-7** | **`get_document`'s tear, as a measured event** | §1.3 is a **structural** reading of `store.rs:5712-5790` (three statements, no transaction), not an observed interleaving. The unit's T-EX-7 turns it into a measured one (a writer committing between statements) — until then it is a defect *class*, not a reproduced defect. |

---

## 8. Decisions for the user

**Seven decisions are the owner's.** Each is a real cost/benefit choice; none is
a consequence of the model (those are settled in §8.2, listed so the owner can
see what is *not* being asked).

### 8.1 The seven

| # | question | recommendation | the alternative, priced |
| --- | --- | --- | --- |
| **D-EX-1** | **The format and the per-document payload.** | **The landed `Document` body, byte-identical to `GET /documents/:id`, labelled `format: "provident-graph/1"`, `format_version: 1`.** No second serialisation, existing decoders work, and §4.4's upstream gap is named rather than invented around. | **Author a new canonical export serialisation** (a flat node/edge list, sorted keys, its own version). Price: a second representation of the same graph — a §4.2.7.2 problem in spirit, a permanent dual-format burden, a canonicaliser + golden vectors (the WCS-9 cost), and a consumer that must support both. |
| **D-EX-2** | **Paged or single response.** | **Paged** (G6). | **Single response**: refused (A-EX-1) — it materialises the wiki and has no bound. There is no third option that is not a stream. |
| **D-EX-3** | **Streamed or paged.** | **Paged JSON** with an item-ordinal resume cursor (WX-7). | **SSE stream** (A-EX-2): parked; a new frame family + reconnect/backpressure semantics; a bigger unit. If the owner prefers it, WX-7's cursor disappears and the watermark moves into a `start` frame — a **different** unit, not a flag. |
| **D-EX-4** | **Facts: inline in the export, or a per-wiki route of their own?** | **Inline**, in the same cursor space (WX-5(iii)), carrying the E1 `FactView` minus `last_seq`. A wiki's facts are part of the wiki; one artifact that is missing them is not a backup. | **Their own route** (`GET /wikis/:id/export/facts` or reuse `GET /wikis/:id/facts` with a `cursor`): a **second artifact** to keep in step, a second cursor, and no single watermark over the pair — so "one wiki, one artifact, one state" (G1) is lost. **Omitted**: a catalog cannot be rebuilt and a backup is incomplete. |
| **D-EX-5** | **The ontology declarations (which are store-global, WX-6).** | **Snapshot them into every export's first page**, labelled `scope: "store"`, with `registrySchemaVersion`. Self-contained artifact: a remote consumer needs the type vocabulary to render instances and cannot be assumed to reach the exporter's `GET /ontology`. | **A pointer and a version only** (`registrySchemaVersion` + a count): smaller, no duplication, but the artifact is no longer self-describing and the consumer needs a **second** read against a **different** snapshot — which breaks INV-EX-2 for the artifact. **Omitted**: the same, worse. |
| **D-EX-6** | **Ontology instances (annotations): in or out?** | **In**, as their own item kind (`instance`), keyed by `(document_id, node_id, type)`. They are **authored content** (property values on a node), not derived, and a mirror that drops them renders a wiki with no properties. | **Out**: a smaller export and no instance join, but the artifact is not a copy of what the wiki *says* — only of its structure — and the mirror's rendering differs from the source's. |
| **D-EX-7** | **Rules and waivers: in or out? — and (the second half) is per-wiki restore a separate future decision?** | **Out** (WX-6): `should` policy records, §4.9; a mirror must not inherit another instance's policy, and their absence cannot corrupt the graph. **And yes: restore is its own future decision** (WX-12, N-EX-1) — recorded now, designed later, never implied by this unit. | **In**: the export becomes an artifact of *policy* as well as content, and a mirror that applies it would enforce another instance's rules — the exact cross-instance authority §4.9.2 refuses for rules. Price of either: nothing in the census (a record read is a read). |

### 8.2 Settled here, not offered to the user (so the list above is not padded)

| # | settled | why it is not a choice |
| --- | --- | --- |
| **S-EX-1** | **The route, verb, path and position**: `GET /wikis/:id/export`, row 42, one path, one registration, no family | the census arithmetic (§5.1) and N-EX-5; any envelope/method form costs a family for no gain (§4.1). |
| **S-EX-2** | **No new §11 code, no `StoreError` variant** | WX-9: every outcome is representable; adding a code would be a fabricated variant. |
| **S-EX-3** | **No `/changes` row, no `kind`, no cursor advance** | it is a read (WX-2); the closed set stays 21. |
| **S-EX-4** | **Read-only** | the brief's constraint 1 is a property of a read route, not a policy choice. |
| **S-EX-5** | **One snapshot discipline per page, and the honest statement of what a concurrent write does** | constraint 2; there is no "eventually consistent export" that a consumer could trust (INV-EX-2). |
| **S-EX-6** | **Determinism: nothing time-varying in the body** | G5/INV-EX-3. A timestamp or a nonce would make the artifact uncomparable and the mirror's "unchanged" unprovable. |
| **S-EX-7** | **No `last_seq`/`commitToken` per fact; no `exportedAt`; no hash field** | WX-4 (`SHOULD-P1`'s value-space hazard); a hash/manifest is a canonicaliser decision (N-EX-9). |
| **S-EX-8** | **Restore is out of scope** | WX-12/N-EX-1. |
| **S-EX-9** | **A stale cursor restarts at ordinal 0 (the landed `effective_page` rule) rather than answering `409 conflict`** | it is the **landed** family behaviour (`src/bin/gnosis_server.rs:1042`), and the splice hazard is closed by the watermark check the consumer owes anyway (WX-11(b)). **The owner may overrule this to a `409` at the gate** — it costs one clause and no code, and the argument on the other side is that a silent restart is a trap for a careless consumer. Flagged, not buried. |
| **S-EX-10** | **The item-granular byte ceiling with a one-item floor** | WX-7: the alternative (refuse an oversized document) makes a wiki unexportable; splitting a document is a different contract. |

---

## 9. Test-shape plan

*This branch owes no test (`PBT-GATE-MANDATORY`'s docs-only exemption;
`engine-wire-contract.md` §14.1's precedent). The authorized unit owes the cells
below, derived from §3–§6 **alone** — a TestWriter must not read §7's rationale.*

### 9.1 Red-first cells (behavioural, one clause each)

| # | cell | asserts |
| --- | --- | --- |
| **T-EX-1** | route and position (WX-1) | `route_bijection()` row 42 is exactly `("GET /wikis/:id/export", <its own handler>)`; the path is **not** in `TWO_VERB_PATHS`; the live `router()` carries one `.route(` for it; `POST /wikis/:id/export` is **405**; rows 1–41 byte-identical to their pre-unit values |
| **T-EX-2** | the first page's head (WX-4/WX-5/WX-8) | `format`, `format_version: 1`, `wiki_id`, `wiki`, a decimal-string `watermark`, `limit`, a `cursor` (when incomplete), `complete`, `counts{documents,facts,…}` are all present; the first item is the **lowest `document_id`**; a re-request with no cursor repeats the page byte-for-byte |
| **T-EX-3** | the partition (WX-7, INV-EX-5) | walking `cursor` from a cold start yields each item **exactly once**; the concatenation equals the same wiki exported at `limit=100` in one page; `complete: true` **iff** on the last page; `counts` matches the concatenation; an ordinal at/past the end is `200` with `items: []` and `complete: true` |
| **T-EX-4** | the `limit` refusals (WX-7, WX-9) | `limit=0`, `101`, `-1`, `abc` each ⇒ **one** `400 validation_error` naming `limit` and `1..=100`; `limit=1` and `limit=100` are accepted; a `200` body is never returned with a refused parameter |
| **T-EX-5** | the cursor refusals (WX-7) | `"abc"`, `"1:"`, `":2"`, `"1:2:3"`, `"-1:0"` ⇒ `400 validation_error`; `"<now>:0"` is accepted; a **cursor for another wiki** is *not* a refusal (the wiki is the path; the cursor is a position) but its watermark check still governs — asserted |
| **T-EX-6** | the stale cursor (WX-7, S-EX-9) | export page 1; commit any write; resume with the old cursor ⇒ the response's `watermark` is the **new** one and its items start at ordinal **0** (the restart); the concatenation of "old page 1 + new page 1" is **not** a valid artifact, and the cell asserts the consumer-visible signal is the watermark, not a status |
| **T-EX-7** | the snapshot under a concurrent write (WX-3, INV-EX-2) | a writer commits **between** the watermark read and the content read (a fault seam, or the sandwich's retry): every returned document's `revision` is consistent with the page's `watermark` — **never** an old `revision` with new bytes; the page is either wholly pre- or wholly post-commit; and the sandwich form retries then answers `503 engine_unavailable` when the writer never stops |
| **T-EX-8** | unknown wiki and the empty wiki (WX-1, WX-5) | an unknown `:id` ⇒ `404 wiki_not_found`, no items; a **wiki with no documents** ⇒ `200`, `items: []`, `complete: true`, `counts.documents: 0` — never a 404 |
| **T-EX-9** | read-only, measured (WX-2, INV-EX-1) | snapshot every document's `revision`/`state`/`updated_at`, `commit_epoch()`, `change_cursor()`, `retention_floor()`, the `/changes` feed length and the incomplete view's `watermark`; export **five** pages; **all** unchanged; the feed yields **no frame**; and a source census shows no lock guard outliving the handler |
| **T-EX-10** | determinism (WX-8, INV-EX-3) | two full exports of an unchanged wiki are **byte-identical** (head, watermark, cursor, counts, items); and a wiki built in two **different insertion orders** (same ids) exports to identical bytes — the ordering is by id, not by insertion |
| **T-EX-11** | contents and isolation (WX-5, WX-6, INV-EX-6) | a seeded wiki's export carries its documents (with the **landed body** shape), its facts, and — per D-EX-5/D-EX-6 — the ontology snapshot and instances; it carries **no** `rules`/`waivers`/`last_seq`/audit/derived field; a citation into **another** wiki is marked (`wiki_id`/`cross_wiki`) and **not** inlined; the other wiki's documents are absent |
| **T-EX-12** | the byte ceiling and the one-item floor (WX-7, INV-EX-4) | 50 tiny documents ⇒ the page is `limit`-bounded; add one document over the ceiling ⇒ that page carries **it alone**, `complete` is correct, and the **next** cursor addresses the item **after** it (no skip, no repeat); a document far over the ceiling is still served **whole** — no refusal exists |
| **T-EX-13** | the attestation document (WX-5(ii), R-EX-6) | an `approveFact`ed fact's attestation document appears as an **ordinary document** item whose body carries the `attests_*` binding fields; there is **no** separate `attestation`/`reference-state` item kind; and the body is byte-equal to `GET /documents/:id` for that document |
| **T-EX-14** | the transport boundary (WX-10) | no Bearer token ⇒ **401** `{code:"unauthenticated", …}` **top-level**, `Content-Type: application/json` exactly, **no** envelope, **no** frame; with the token ⇒ `200`; the route is in the non-exempt AUTH set (a `route_bijection()`-driven probe, so a later exemption turns it red) |

### 9.2 The property layer (five rows; the shape `PBT-GATE-MANDATORY` wants)

| row | property | why it is the right one |
| --- | --- | --- |
| **P-EX-1** | **snapshot coherence under arbitrary concurrent writes** — for any interleaving of a writer and a paged export, every page's items agree with that page's `watermark` (no torn document, no `revision` that postdates the watermark) | INV-EX-2 cannot be established by one interleaving; §1.3's tear is exactly the shape a generator finds and an example misses |
| **P-EX-2** | **determinism** — two cold exports of an unchanged wiki are byte-identical, for arbitrary insertion histories and arbitrary document/fact id sets | INV-EX-3; a single example cannot rule out hash-map or insertion-order leakage |
| **P-EX-3** | **read-only** — for any number of exports over any wiki, no observable state moves (revision, state, updated_at, epoch, cursor, floor, feed length, ontology validity) | INV-EX-1; the unit's whole safety argument rests on it |
| **P-EX-4** | **partition and completeness** — for arbitrary wikis and arbitrary `limit`/cursor walks, the concatenation is the item set exactly once and `counts` agrees | INV-EX-5; catches a skipped or duplicated item at a size-truncated boundary — the failure mode no hand-picked fixture has |
| **P-EX-5** | **boundedness** — no page exceeds `limit` items; no page exceeds the ceiling unless a single item does; at least one item per non-terminal page | INV-EX-4; the one-item floor and the ceiling interact in a way examples explore badly |

**Determinism of the fixtures:** fixed ids, a fixed wiki build order, a
deterministic clock for `created_at`/`updated_at` (the store's own fields, set by
the fixture), and the **landed** document body as the expected form — so a body
drift is a real failure, not fixture noise. **Caps:** each row carries its own
`≤ 100` case budget; a register sketch that fits the standing `Σ caps ≤ 400` is
`[70, 60, 60, 80, 60] = 330` — **the typed register lands with the unit** (the
`PBT-GATE-MANDATORY` artifact #1, `P-EX-n` is a free id namespace in this repo)
and the audit follows it.

### 9.3 Obligations the unit owes beyond the cells

- **A measured isolation cell** (R-EX-1): before WX-3(a) is relied on, measure
  what the read transaction actually pins; record the result in the unit's DONE
  row. If it pins nothing and the sandwich cannot close the window, **stop and
  return to this gate**.
- **A bench** (U-4): a seeded 500-document wiki, `limit=50`, ten pages, median
  and spread, recorded — the SH-47 precedent, so a later "the export is slow"
  claim has a number to argue with.
- **A live-battery row** (**`R-L11`**, the next free id): a live export of a
  seeded wiki against the booted server, paged to completion over real HTTP with
  the Bearer token, byte-compared against a second run, and a concurrent writer
  exercising T-EX-7's window.
- **A `docs/HANDOFF.md` notice** (R-EX-7): the consumer-facing statement that an
  export is not an import and that the watermark travels with the bytes.

---

## 10. Gate state

- **Gate 1: OPEN.** §8's **seven** decisions are with the owner. Until they are
  ruled, §3's clauses are **proposed**, and **no code is authorized** — not the
  store read, not the route, not the tests.
- **What this branch lands:** this review; one `docs/decisions.md` row marked
  **PENDING GATE-1** (Appendix A); one `docs/pending.md` row (Appendix B).
  **Nothing else.** No route, no wire code, no `StoreError` variant, no
  `/changes` kind, no `src/` byte, no test, no `engine-wire-contract.md` edit.
- **What approval would authorize:** §3's contract, and **only then** a code
  unit (whose go-ahead is a separate act, per the house rule that approving a
  contract is not authorizing a unit).
- **What the unit then owes:** the route row + the handler; WX-3's snapshot
  discipline and its measurement cell; the paging/cursor/ceiling behaviour; the
  §5.2 pinned-assertion list re-derived at red time (rows **41 ⇒ 42**, paths
  **35 ⇒ 36**, registrations **36 ⇒ 37**, AUTH **40 ⇒ 41**, executed **267 ⇒
  271**, caps re-budgeted to stay **400**, plus the conformance target's `+2`);
  the §9 cells; the `P-EX` register + executed layer + audit; the bench; `R-L11`;
  the `HANDOFF` notice; and the **`§14.13`** appendix (R-EX-8: land it after
  `§14.12` merges, or renumber — the number is not the contract).
- **What this branch does *not* settle, and says so:** the isolation level (U-1),
  the `provident-graph/1` identity (U-2), the raw token's reopen behaviour (U-3),
  the per-page cost (U-4), the registry's size (U-5), and `get_document`'s tear as
  a *reproduced* event (U-7). Five of those six are measurements the unit owes;
  one (**U-2**) is an upstream ask.
- **Restore is not here.** It remains a future decision (WX-12, D-EX-7's second
  half), and **whole-store restore from the durable checkpoint stays the restore
  path**.

---

## Appendix A — the `docs/decisions.md` row (landed in this pass, **PENDING**)

One row is added at the head of the Gnosis-local decisions table, **marked
PENDING** so it cannot be read as in force. Its text, verbatim:

> | **`WIKI-EXPORT-PROPOSED`** (per-wiki graph export) — **PENDING GATE-1 — NOT IN FORCE** | 2026-12-22 | **A proposal, awaiting the owner's ruling on seven decisions; nothing here governs any code.** The engine would gain **one read-only route**, `GET /wikis/:id/export` (**row 42**), serving a wiki as an ordered, size-bounded sequence of pages over **one consistent snapshot per page**: the head carries `format: "provident-graph/1"`, `format_version: 1`, `wiki_id`, a decimal **`watermark`** (the engine's raw commit sequence), `limit`, an item-ordinal **resume `cursor`**, `complete` and `counts`; the items are each document in the **landed `Document` body** (byte-identical to `GET /documents/:id`, the C4b `attests_*` binding included), the wiki's **facts** (the E1 view minus `last_seq`), and — per the owner's ruling — the wiki's **ontology instances** and the **store-global ontology snapshot** (`scope: "store"`). It carries **no** F2 envelope, **no** method family, **no** `ENGINE_ENDPOINTS` row, **no** new §11 code or `StoreError` variant, **no** `/changes` row and **no** derived artifact; it holds **no** lock after the response and moves **nothing** (no revision, no cursor, no journal seq). Two exports of an unchanged wiki are **byte-identical**. **The census is owed by the unit, not moved here:** rows 41 ⇒ **42**, distinct paths 35 ⇒ **36**, live `router()` 36 ⇒ **37**, non-exempt AUTH 40 ⇒ **41**; §11 24, `StoreError` 24, kinds 21, `ENGINE_ENDPOINTS` 11, `BATCH_METHODS` 8, `INIT_CONSTRAINTS` 7, `registrySchemaVersion` 3 all **unmoved**; the AUTH registers move **+6 executed** (`props_auth` 267 ⇒ 271 plus the conformance target's `+2`) with the cap vector re-budgeted to stay **400**. **`restore` is explicitly NOT in the unit**: an export is not an import; id allocation, revision/precondition semantics, fact-key and annotation collisions and constraint validation are a **future decision**, and whole-store restore from the durable checkpoint remains the restore path. **Authority:** `docs/specs/wiki-export-review.md` (§3 clauses **WX-1…WX-12**, §5 census and the pinned assertion sites, §6 **INV-EX-1…8**, §8 decisions **D-EX-1…D-EX-7**, §9 test shape). **Trigger:** the owner's ruling; the unit's code then needs its own go-ahead. |

## Appendix B — the `docs/pending.md` row (landed in this pass)

A `##` section is added at the head of the file, above the batched-writes
record. Its text, verbatim:

> ## `WIKI-EXPORT` — **GATE 1 OPEN** (proposal filed 2026-12-22; **no code, no route**)
>
> A **per-wiki export of the graph** is proposed at `docs/specs/wiki-export-review.md`,
> because the three consumers the sibling cloud-backup / remote-search service implies —
> per-wiki backup, catalog rebuild, and a local instance pulling a published wiki — need
> **one wiki as one artifact**, and the engine has none: `route_bijection()` is **41** rows
> with no export, `GET /snapshot?revision=` is **REFUSED by design** (`engine-wire-contract.md`
> §4.6), and the durable store's atomic checkpoint is a **whole-store** artifact only.
>
> The proposal adds `GET /wikis/:id/export` as **row 42** (GET-only, plain JSON, one path,
> one registration, **no method family**, no `ENGINE_ENDPOINTS` row), paged by an
> item-ordinal resume cursor with a **1 MiB** item-granular page ceiling and a **1..=100**
> `limit`; the payload is the **landed `Document` body** plus the wiki's facts (and, per the
> ruling, its ontology instances and the store-global registry snapshot); every outcome maps
> to an **existing** §11 row, so the table stays **24** and `StoreError` stays **24**, and a
> read emits **no `/changes` row** (the closed `kind` set stays **21**).
>
> **Two things this row exists to keep straight.** **(i)** The export is **read-only and
> non-mutating** and must be read under **one consistent snapshot per page** — the store's
> `get_document` reads a document in three statements with **no transaction**
> (`src/relate/store.rs:5712-5790`), a tear the export must not inherit; the per-page
> snapshot discipline and what a concurrent write does are pinned in the review's WX-3, and
> the read transaction's isolation level is **unverified from this tree** (the dependency is
> a git rev, not vendored), so the unit owes a measurement cell before relying on it.
> **(ii)** **Restore is NOT in this unit** — importing one wiki needs its own contract (id
> allocation, revision/precondition semantics, fact-key and annotation collisions, constraint
> validation) and is recorded as a **future decision**, with **whole-store restore from the
> durable checkpoint** remaining the restore path.
>
> **Status:** gate 1 **OPEN**; the seven decisions are with the owner — `D-EX-1` format/body,
> `D-EX-2` paged vs single, `D-EX-3` streamed vs paged, `D-EX-4` facts inline vs their own
> route, `D-EX-5` the store-global ontology snapshot, `D-EX-6` instances in or out,
> `D-EX-7` rules/waivers in or out (and restore as its own future decision). **No code is
> authorized**; the census (`41 / 35 / 36 / 40`) is **unmoved in this branch**. Census the
> unit would owe: **42 / 36 / 37 / 41**, everything else unmoved, plus the register literals
> (AUTH executed `267 ⇒ 271`, caps re-budgeted to stay `400`). **Revisit trigger:** the
> owner's ruling; then the unit's own go-ahead.

## Appendix C — the consumer appendix, drafted for the unit (**not** landed in this pass)

*(To land in `docs/specs/engine-wire-contract.md` as **§14.13** — **provisionally**,
see R-EX-8 — with the unit's code, not with this review. Kept here so the landing
pass has nothing to invent.)*

> ### 14.13 Appendix — the per-wiki **export** (`WIKI-EXPORT`, `GET /wikis/:id/export`, row 42)
>
> **Authority.** `docs/specs/wiki-export-review.md` §3 (clauses **WX-1…WX-12**),
> §5 (census and the pinned assertion sites), §6 (invariants **INV-EX-1…8**),
> §8 (the owner's decisions), §9 (the test shape). This subsection is the
> consumer-facing half of the export. **Additive only:** one route row (**42**),
> **no §11 code**, **no `StoreError` variant**, **no `/changes` `kind`**, **no
> `ENGINE_ENDPOINTS` row**, **no batch method**, **no new golden vector** (the
> route has no envelope and no codec), and no clause of §14.1–§14.12 moves.
>
> **The wire shape, stated once.**
>
> ```
> GET /wikis/:id/export?limit=<1..=100>&cursor=<opaque>   (row 42, GET-only)
>
> → 200 { format: "provident-graph/1", format_version: 1, wiki_id, wiki: {wiki_id, name},
>         watermark: "<decimal>", limit, cursor: "<watermark>:<ordinal>" | null,
>         complete: bool, counts: {documents, facts, instances, ontology:{types,properties,constraints}},
>         ontology?: <the store-global registry snapshot, scope:"store">,   (first page; per D-EX-5)
>         items: [ {kind:"document", document:<the landed Document body>},
>                  {kind:"fact",     fact:<the E1 FactView, no last_seq>},
>                  {kind:"instance", instance:<identity,type,properties>} ] }   (per D-EX-6)
> → 400/404/503 top-level { code, message }        (validation_error / wiki_not_found / engine_unavailable)
> → 401 top-level { code: "unauthenticated", message }   (transport; not a §11 row)
> ```
>
> | # | clause | what the shell may rely on | cites |
> | --- | --- | --- | --- |
> | **1** | **THE ROUTE AND THE CENSUS** | row **42**, GET-only, one new path (`35 ⇒ 36`), one registration (`36 ⇒ 37`), non-exempt AUTH `40 ⇒ 41`; `ENGINE_ENDPOINTS` **11**, the §11 map **24**, `StoreError` **24**, the closed `kind` set **21**, `BATCH_METHODS` **8**, `INIT_CONSTRAINTS` **7**, `registrySchemaVersion` **3** — all unmoved. `:id` is authoritative (no second copy exists). | review §5 |
> | **2** | **READ-ONLY** | nothing moves: no `revision`, no `updated_at`, no `:Change` row, no `epoch()`/`commit_epoch()`, no cursor/floor, no derived index, no audit row; no lock held after the response. | review WX-2, INV-EX-1 |
> | **3** | **ONE SNAPSHOT PER PAGE** | a page's `watermark` and its items are one state; a write committing during the read is wholly in or wholly out — **never** an old `revision` with new bytes; a page is **not** a point-in-time read of the store (§4.6's refusal stands); cross-page coherence is the consumer's watermark check. | review WX-3, INV-EX-2 |
> | **4** | **THE TOKENS** | `watermark` is the decimal raw commit sequence (moves on a fact write too); `cursor` is `"<watermark>:<ordinal>"` and is **opaque**; each document carries its own `revision`; **no `last_seq`/`commitToken`** is in the body. | review WX-4 |
> | **5** | **WHAT IS IN IT** | the wiki record; every document in the **landed `Document` body** (the C4b `attests_*` binding included, so an attestation is an ordinary document); the facts (E1 view minus `last_seq`); instances and the `scope:"store"` ontology snapshot **per the owner's rulings**. An empty wiki is a `200` with `items: []`. | review WX-5 |
> | **6** | **WHAT IS NOT** | no rules/waivers, no audit log, no change feed, no cursor/floor, no derived artifact (indexes, scores, the incomplete view, a community's derived state), no durable/checkpoint bytes, no document history, no secrets/host state, no `last_seq`. **The registry is store-global** — there is no "this wiki's ontology". | review WX-6 |
> | **7** | **PAGING AND THE OVER-CAP OUTCOME** | `limit` **1..=100, default 50**; an unparseable/zero/over-100 `limit` and a malformed cursor are **`400 validation_error`** naming the parameter; a cursor whose watermark differs **restarts at ordinal 0** (the family's `effective_page` rule) — discard, do not append; a page is truncated at an **item boundary** at **1 MiB**, with **at least one item** always served, so a document larger than the ceiling is served **whole** and the next cursor addresses the item **after** it; an ordinal past the end is a `200` with `items: []` and `complete: true`. | review WX-7, INV-EX-4 |
> | **8** | **ORDER AND DETERMINISM** | documents by `document_id`, then facts by `fact_key`, then instances by `(document_id, node_id, type)`; **nothing time-varying in the body**; two exports of an unchanged wiki are **byte-identical**. | review WX-8, INV-EX-3 |
> | **9** | **THE REFUSAL NESTING AND THE TRANSPORT** | plain JSON, `Content-Type: application/json` exactly, **no envelope**; every refusal is **top-level** `{code, message}`; Bearer token required (only `/engine/status` is exempt); `401 unauthenticated` is the transport's closed outcome; **no consumer may parse a `message`**. | review WX-10; §14.5; §7.1 |
> | **10** | **CONSUMER OBLIGATIONS AND THE BOUNDARY** | every document item **is** the `GET /documents/:id` body (existing decoders work); all pages must share one `watermark` **or be discarded**; the artifact is **not** a source of truth and is **not** an import (restore is a separate future decision; whole-store restore from the durable checkpoint remains the restore path); an export is **not** a retention guarantee — keep your copy. | review WX-11, WX-12, INV-EX-5…INV-EX-8 |
