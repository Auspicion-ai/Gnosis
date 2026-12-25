# Ontology surface — reserved built-ins + additive custom types (gate-1 decision record)

- **Proposal:** `ONTOLOGY-SURFACE`. **Branch:** `spec/ontology-surface` (off `main`
  at `1d951aa`). **Date:** 2026-12-11. **Role:** SpecWriter.
- **Question this record answers.** Does the engine support adding new node /
  relationship types, properties and constraints through ontology tools? **The
  measured answer is no** (§0). This file is the gate-1 decision record for the
  surface that would make the answer *yes, additively*, while reserving the
  existing graph model byte-for-byte.
- **Status:** `APPROVE-WITH-CONDITIONS` (see §10). **No unit's code is
  authorized by this pass.** Every unit's code is owed the user's go-ahead after
  the spec gate's reviewer loop returns `EMPTY`.
- **Non-goals:** no code, no tests, no `cargo`, no tracker edit, no push, no other
  file. Every current-behaviour claim below cites `file:line`; anything not read
  is marked **UNVERIFIED** (§11).

---

## 0. The question, and the measured answer

The graph model is closed at every layer a schema tool would need to touch:

| Layer | Measured state | Evidence |
| --- | --- | --- |
| Node kinds | exactly **4** — `Content`, `Fact`, `Reference`, `Community` | `src/store/mod.rs:100-113` |
| Edge kinds | exactly **9** — `Link`, `Embed`, `Crosslink`, `DocHead`, `NextSection`, `DocEnd`, `DocChild`, `Relation`, `Member` | `src/store/mod.rs:115-142` |
| Node/edge fields | a **closed set**; the model is explicitly `FROZEN` and the Implementer "must NOT add fields" | `src/store/mod.rs:157-186`, `:221-229` |
| Init-time constraints | exactly **7** named unique constraints | `src/relate/mod.rs:160-175` |
| Transport | exactly **22** `(verb, path)` routes; none is a schema route | `src/server.rs:90-130` |
| Wire codes | exactly **22**; none is "unknown type/property/constraint" | `src/wire/error.rs:94-213` |
| Custom type carrier | none; the store is schemaless at the relate layer but the adapter reads/writes only the fixed columns | `src/relate/store.rs:868-970` |

A client cannot mint a kind: an unknown `kind` token fails the request decode
(the enum's serde expects the closed variant set, `src/store/mod.rs:101`, `:121`),
and an unknown **stored** token is **silently coerced** on read
(`parse_node_kind` → `Content`, `parse_edge_kind` → `Link`,
`src/relate/store.rs:5764-5770`, `:5787-5798`). There is no declaration surface, no
registry, and no place for a type name to live.

**Therefore the only honest shape of the ask is additive**: reserve the existing
set, let new entries be added beside it, and never let an addition redefine,
rename or drop a reserved entry.

**Two brief references do not resolve, and are corrected here (measured):**

- `docs/specs/gnosis.md` has **no §11**; its sections end at §8 (`:1164`). The
  graph model is §4.2 (`:256-292`), the manual-override rule §4.2.8 (`:394-443`),
  and the fail-state catalogue §6 (`:1018-1050`).
- `docs/specs/engine-wire-contract.md` has **no §17**; it ends at §16.1 (`:2330`).
  The spelling authorities are §4.2/§4.5 (canonical shapes), §11 (the 22-code
  status map, `:1473-1543`), §12 (goldens, `:1545-1902`) and the landed goldens.

---

## 1. The reservation (what is frozen, and the rule)

### 1.1 Node kinds — 4

`src/store/mod.rs:100-113`; wire tokens `src/relate/store.rs:5755-5762`; the tokens
are pinned on the wire by `tests/relate_wire_paged.rs:254-260`.

| Variant | Wire token | Contract |
| --- | --- | --- |
| `NodeKind::Content` | `Content` | `gnosis.md:258-260` |
| `NodeKind::Fact` | `Fact` | `gnosis.md:260-262` |
| `NodeKind::Reference` | `Reference` | `gnosis.md:262-264` |
| `NodeKind::Community` | `Community` | `gnosis.md:422-430` (`community` node) |

### 1.2 Edge kinds — 9

`src/store/mod.rs:115-142`; wire tokens `src/relate/store.rs:5773-5785`.

| Variant | Wire token | Contract |
| --- | --- | --- |
| `EdgeKind::Link` | `Link` | `gnosis.md:267-269` |
| `EdgeKind::Embed` | `Embed` | `gnosis.md:270-273` |
| `EdgeKind::Crosslink` | `Crosslink` | `gnosis.md:274-276` |
| `EdgeKind::DocHead` | `DocHead` | `gnosis.md:277-278` |
| `EdgeKind::NextSection` | `NextSection` | `gnosis.md:279-280` |
| `EdgeKind::DocEnd` | `DocEnd` | `gnosis.md:281-282` |
| `EdgeKind::DocChild` | `DocChild` | `gnosis.md:283-284` |
| `EdgeKind::Relation` | `Relation` | `gnosis.md:348-354` (the triple edge) |
| `EdgeKind::Member` | `Member` | `gnosis.md:422-430` (community membership) |

Related closed token sets that travel with them: reference states
`Fresh`/`Stale`/`Resolved`/`Broken` (`src/relate/store.rs:5801-5807`; contract
`gnosis.md:290-292`), document states `Draft`/`Published`/`Archived`
(`src/relate/store.rs:5828-5834`), and the **lower-case filter grammar**
`content`/`fact`/`reference` and `link`/`embed`/`crosslink` (`src/wire/query.rs:218-245`).
Note the asymmetry: `Community` is a node kind but is **not** accepted by
`filters.nodeKind` (the decoder refuses it, `src/wire/query.rs:224-234`); the
filter grammar is a reserved **subset**, not a mirror.

### 1.3 The field set

**`Node`** (`src/store/mod.rs:157-169`): `document_id`, `node_id`, `kind`,
`value`, `fact_key`, `target`. **`Edge`** (`src/store/mod.rs:171-186`): `source`,
`target`, `kind`, `state`, `cross_wiki`, `relation_type`.

The persisted columns are likewise fixed: nodes carry `key`, `wiki_id`, `doc_id`,
`node_id`, `kind`, `value`, `fact_key`, `target_doc`, `target_node`, `ord`, plus
`embedding` / `binary_sig` when embedded (`src/relate/store.rs:868-970`); edges
carry `edge_id`, `doc_id`, `wiki_id`, `src_doc`, `src_node`, `tgt_doc`,
`tgt_node`, `kind`, `state`, `cross_wiki`, `relation_type`, `ord`, `created_at`
(`src/relate/store.rs:826-865`, `:997-1001`). There is **no generic property bag**
and no `*` projection on any adapter read.

### 1.4 The seven init-time unique constraints

`src/relate/mod.rs:160-175`, re-asserted with `IF NOT EXISTS` on every open
(`src/relate/mod.rs:136-155`):

| # | Name | Label.prop |
| --- | --- | --- |
| 1 | `wiki_id` | `Wiki.wiki_id` |
| 2 | `doc_id` | `Doc.doc_id` |
| 3 | `node_key` | `N.key` |
| 4 | `community_id` | `Community.community_id` |
| 5 | `alias_key` | `Alias.key` |
| 6 | `canonical_key` | `Canonical.key` |
| 7 | `fact_uid` | `Fact.uid` |

The two indexes created beside them (`node_text`, `node_vec`,
`src/relate/mod.rs:176-185`) are also reserved names.

### 1.5 The wire spellings

- Envelope: `schemaVersion: 1`, `idFormat: "opaque-string-v1"`
  (`src/wire/envelope.rs:21-24`); a mutating result carries `resultVersion: 2` and
  a `commitToken` (`src/wire/crud.rs:430`; `docs/specs/a2-override-routes-spec.md`
  §3.4 note 1a, §6.2).
- Document bodies are **snake_case** with **PascalCase** enum tokens; V11/V16
  pin the exact bytes (`tests/crud_wire_conformance.rs:487`, `:492`).
- The 22 route rows are `src/server.rs:90-130`; the live `router()` has 19
  `.route(` registrations (`src/bin/gnosis_server.rs:942-980`).
- The 22 `§11` wire codes are `src/wire/error.rs:94-213`; `StoreError` has 22
  variants (`src/store/mod.rs:1091-1166`).

### 1.6 The rule

> **Reserved means immutable and additive-only.** The 4 node kinds, 9 edge kinds,
> the field set, the 7 constraints, the 22 routes, the 22 wire codes, and the
> tokens/spellings above **may not be redefined, renamed, re-typed or dropped**
> by any ontology unit. New ontology entries are **added beside** them. A
> removal or rename of a reserved entry is a **separate breaking migration**,
> never an ontology operation.

Corollary: an ontology declaration whose name collides with a reserved name/token
is refused (§3.5); a reserved entry is never a legal target of a custom
constraint's "drop" (§5.4).

---

## 2. Representation — options and recommendation

### 2.1 Option A — open variants (`NodeKind::Custom(String)` / `EdgeKind::Custom(String)`)

- `NodeKind` and `EdgeKind` are `Copy` (`src/store/mod.rs:101`, `:121`); a
  `String` payload removes `Copy` and the enum is used as a `Copy` value and a
  `HashMap` key throughout (`src/relate/store.rs:48`, `:55`, `:751`).
- An externally-tagged newtype variant serializes as `{"Custom":"Person"}`, not a
  bare string; the built-ins would need a hand-written codec to stay
  byte-identical, and every consumer must then accept a union of string/object.
- Unknown-token coercion is already silent (`parse_node_kind` → `Content`,
  `:5764-5770`); an open enum makes "unknown" a legal state instead of a defect.
- Opening `kind` makes the **document write path** registry-dependent (an unknown
  custom kind must now be refused on `updateDocument`), changing existing CRUD
  semantics that are currently closed and byte-pinned.
- **Verdict: reject.** It buys first-class types at the cost of the `Copy` type,
  the byte-goldens, the filter grammar, and every existing write's contract.

### 2.2 Option B — `ontology_type: Option<String>` on `Node` / `Edge`

- The model is explicitly `FROZEN` against exactly this change
  (`src/store/mod.rs:224-227`: "the Implementer must NOT add fields to them").
- Measured blast radius: a word-boundary sweep finds **99** `Node {` and **104**
  `Edge {` occurrences in `tests/` (struct definitions included), plus 6 and 31 in
  `src/`; every construction must name the new field, and `#[serde(default)]`
  does not help a Rust struct literal.
- V11/V16 pin the Document body bytes (`tests/crud_wire_conformance.rs:487`,
  `:492`), and a new field would appear on every node in every response.
- It is a canonical `gnosis.md` §4.1/§4.2 type change — the canonical contract is
  copied from the suite repo and is not edited here (`AGENTS.md`; the
  transport-auth record states the same posture at
  `docs/specs/engine-transport-auth-spec.md:1705`).
- **Verdict: reject as v1.** The cost is large, the benefit (typing rides the
  document body) does not justify a FROZEN-model amendment before the registry
  exists.

### 2.3 Option C — a registry/annotation layer beside the structural kinds (**recommended**)

- The structural `kind` stays exactly the 4/9 built-in token. A custom type is a
  **declaration** in a Gnosis-owned registry, and an instance's optional type is
  an **annotation keyed by graph identity** (`(document_id, node_id)` or the
  six-term `EdgeIdRef`) in a separate, type-scoped node record — never a
  `Node`/`Edge` field, never a new `NodeKind`/`EdgeKind`, never a write to
  `n.kind`.
- The registry and annotations use the **same auxiliary-label pattern** the engine
  already uses for `:Fact`, `:Community`, `:Alias`, `:Canonical`
  (`src/relate/store.rs:1938`, `:2991`, `:3243`, `:3268`) — labels are metadata
  carriers, and a label is not a `NodeKind`.
- Because the annotation is a separate labelled record **joined by identity
  columns, not by a relationship**, a **document rewrite does not destroy it**.
  `updateDocument` deletes and recreates every `:N`/`:Edge` row
  (`src/relate/store.rs:934-970`); a `DETACH DELETE` on `:N` cannot reach a node
  that is not labelled `:N`, the annotation is untouched, and identity is
  re-joined by `(doc, node)`.
- Because each custom `(entity, type)` gets its own annotation label (e.g.
  `:Ont_node_Person`, `:Ont_rel_Person`; **B1**, §5.3), relate's constraints
  become **label-scoped** and per-type **and per-entity**: a node type and a
  relationship type of the same name occupy two independent labels, so neither
  can enforce on the other's rows. The internal entity token is the A1
  constraint token `node` / `rel`; the **wire** token stays `node` /
  `relationship`. Whether a shared marker label can be created in one statement
  is **UNVERIFIED**; the entity-scoped label alone is sufficient.
- **`relation_type` is not this surface's carrier.** A `Relation` edge's
  `relation_type` is the triple's semantic verb (`gnosis.md:341-354`) and stays
  free-form and untouched; a custom relationship type is an annotation on the
  edge. v1 does not require the two to agree (aligning them would change triple
  writes and is a later unit).
- Wire compatibility: the Document/Node/Edge bodies are byte-identical; existing
  kinds/tokens are unchanged; the only new wire is the `/ontology` family (§3).
- **Cost:** typed reads are a join; annotations can orphan when a document drops
  a node (handled by §6.4); the shell cannot see a node's type in
  `GET /documents/:id` and must use `GET /ontology/instances`.
- **Verdict: recommend.**

### 2.4 Option D — relate's native ontology (`db.ontology.*` + graph types)

Measured, and worth naming because it exists in the vendored fork: relate exposes
`db.ontology.set/get/drop/apply` (`relate/relate/relate-executor/src/exec/procedures/ontology.rs:1-40`,
`:87-92`), a validated Ontology Graph Spec 1.1.0 document model
(`relate/relate/relate-ontology/src/model.rs:1-40`), and `apply` derives a graph
type + constraints (`procedures/ontology.rs:243-289`). But:

- `apply` maps node types to **labels**; Gnosis stores every structural node as
  `:N` with a `kind` **property** (`src/relate/store.rs:951-970`), so the derived
  constraints would cover labels no data carries, and adopting it would introduce
  a **second schema vocabulary** (relate's document) beside the registry.
- It is a larger dependency surface (the ontology crate is compiled into the
  executor but no Gnosis path calls it; a sweep of `src/` finds no `db.ontology`
  use).
- **Verdict: reject for v1.** Keep it as a possible compilation target for the
  registry later (the registry's declaration model is a strict subset of
  relate's), not as the owner of Gnosis's contract.

### 2.5 Scorecard

| Criterion | A: open variants | B: field addition | C: registry + annotation | D: relate ontology |
| --- | --- | --- | --- | --- |
| Built-in wire bytes | at risk (newtype serde) | broken (new field) | **unchanged** | unchanged |
| Existing goldens | V11/V16 at risk | V11/V16 + node bodies | **unchanged** | unchanged |
| FROZEN model | `Copy` lost, enum opened | **field addition, forbidden** | **no change** | no change |
| CRUD write semantics | becomes registry-dependent | becomes registry-dependent | **unchanged** | unchanged |
| Validation home | every write | every write | **ontology write path** | relate `apply` |
| Query path | native `kind` | native field | identity join | label/graph type |
| Per-type constraints | not expressible | not expressible on `:N` | **label-scoped** | label-scoped |
| Cost | high/wide | high (~200 literal sites) | **moderate/contained** | high/new vocabulary |

**Recommendation: C.** The model in one paragraph:

> The registry is authoritative for **declarations** (types, properties,
> constraints) and version. Annotations are authoritative for **instance typing
> and property values** and are stored as type-scoped records keyed by graph
> identity. The graph remains authoritative for structure. No reserved token,
> field, constraint, route or code moves. `n.kind` and `e.kind` never carry a
> custom value, so the silent coercion at `src/relate/store.rs:5764-5798` is never
> load-bearing for this surface.

### 2.6 Query paths under C

- `GET /ontology` reads the registry only — no graph scan.
- `GET /ontology/instances?type=…` scans one type's annotation label (paginated).
- `GET /documents/:id` and the U4 paged reads are **unchanged**; a typed read is a
  second lookup, not a rewritten one.
- Filtering the existing paged reads by type is **out of v1** (it would change
  U4's page-item shape, `docs/specs/u4-cursor-paged-reads.md:265-271`).

### 2.7 Single source of truth

Declarations live only in the registry; instance typing/values live only in the
annotation record; structural data lives only in the graph. No derived index is
required. If a type-count index is ever added it is a **derived, rebuildable**
artifact, the same rule as the triple index (`docs/specs/gnosis.md:363-369`).

---

## 3. The surface

### 3.1 Routes (6 new rows, appended after row 22)

All paths are static and none shadows a landed path (`src/server.rs:90-130`); the
`/ontology` prefix is unclaimed. Route growth is form (a)/(b)/(c) of the routing
amendment rule (`docs/specs/p2-gnosis-server.md:936-960`;
`docs/specs/a2-override-routes-spec.md:656-697`).

| # | verb + path | handler (distinct) | mutating | request | success body |
| --- | --- | --- | --- | --- | --- |
| 23 | `GET /ontology` | `ontology_read_handler` | no | none (no body) | plain JSON registry (§3.2) |
| 24 | `POST /ontology/types` | `declare_ontology_type_handler` | yes | F2 envelope | envelope + `commitToken` |
| 25 | `POST /ontology/properties` | `declare_ontology_property_handler` | yes | F2 envelope | envelope + `commitToken` |
| 26 | `POST /ontology/constraints` | `declare_ontology_constraint_handler` | yes | F2 envelope | envelope + `commitToken` |
| 27 | `GET /ontology/instances` | `list_ontology_instances_handler` | no | query params | plain JSON page |
| 28 | `POST /ontology/instances` | `assign_ontology_instance_handler` | yes | F2 envelope | envelope + `commitToken` |

`route_bijection()`: **22 → 28**. Live `router()`: **19 → 24** `.route(` calls
(`/ontology/instances` carries two verbs on one path). The six rows are
**appended**, never interleaved, so the positional guard
(`tests/u4_cursor_paged_reads_conformance.rs:2445-2466`) and the membership guard
(`tests/gnosis_server_conformance.rs:366-391`) stay true.

`GET /ontology` body:

```json
{
  "version": 0,
  "registrySchemaVersion": 3,
  "valid": true,
  "errors": [],
  "builtins": {
    "nodeKinds": ["Content", "Fact", "Reference", "Community"],
    "edgeKinds": ["Link", "Embed", "Crosslink", "DocHead", "NextSection", "DocEnd", "DocChild", "Relation", "Member"],
    "constraints": ["wiki_id", "doc_id", "node_key", "community_id", "alias_key", "canonical_key", "fact_uid"]
  },
  "nodeTypes": [],
  "relationshipTypes": [],
  "properties": [],
  "constraints": [],
  "counts": { "nodeTypes": 0, "relationshipTypes": 0, "properties": 0, "constraints": 0 },
  "versions": []
}
```

The `counts` are **custom entries only**; the seven built-ins are always in
`builtins.constraints` and are never counted as custom. `registrySchemaVersion`
above is the **store's** recorded format (M1/B1, §6.1): **3** on a store this
build creates — in-memory and fresh durable alike (**R9, 2026-12-18**: a new
record is born at `REGISTRY_SCHEMA_VERSION_CURRENT`; before R9 this literal read
**1** and a fresh durable store only reached 3 through the open-time
label-scope migration) — and 3 after any breaking migration this build performs
(which records `3 → 3`). A legacy store reads its own older format until the
open-time migration advances it (`1/2 → 3`). The literal block is the fresh
in-memory store's body.

`GET /ontology/instances` page shape: `{items,total,page,pageSize}` — the
`DocumentList` four fields (`src/store/mod.rs:965-970`) in the ontology family's
camelCase spelling, not U4's cursor shape, because instances are not
journal-ordered. Params: `type` (required), `page`/`pageSize` (the `1..=100`
bounds and the pinned `ValidationError` message, the `listDocuments` precedent),
and optional identity filters
`documentId`/`nodeId`; edge instances are listed by `type` and carry their
six-term identity in each item (there is no per-edge query param in v1, because
the wire has no edge id). An unknown param is ignored (the U4 rule,
`src/bin/gnosis_server.rs:720-721`).

`POST /ontology/instances` body (args): `{entity:"node"|"relationship", type,
documentId, nodeId?, edgeKey?, properties:{…}}` — a node is named by
`documentId`+`nodeId`; an edge by its canonical six-term identity `edgeKey`
(`[srcDoc, srcNode, targetDoc, targetNode, EdgeKind, relationType|null]`,
`src/store/mod.rs:972-976`) — the wire exposes no edge id. Response: the stored
annotation with the same identity terms and `properties` (every declared property
present, `null` when absent).

### 3.2 Conventions

- **Reads are plain JSON** (`application/json` exactly), the U4 precedent
  (`src/bin/gnosis_server.rs:797-817`); **writes are the F2 envelope**, with
  `resultVersion: 2` and a present `commitToken` (decimal `u64` string), the A2
  precedent (`docs/specs/a2-override-routes-spec.md` §3.4 note 1a, §6.2).
- **`caller` is required** on every mutating envelope; an absent `caller` is a
  transport `400 invalid_envelope`, the CRUD/A2 precedent
  (`docs/specs/a2-override-routes-spec.md:410-420`, §3.6).
- **New ontology bodies are camelCase** (the A2 §3.4 note 3 convention for new
  wire bodies, `engine-wire-contract.md:2131`); the U4 page's snake_case
  `page_size` is deliberately **not** copied, so one family has one spelling.
- Unknown/extra payload keys are tolerated and ignored (no `deny_unknown_fields`
  in `src/wire/`), the CRUD precedent.
- No new transport code: decode failures reuse the closed five
  (`invalid_json`, `invalid_envelope`, `unknown_method`,
  `unsupported_schema_version`, `unknown_id_format`).

### 3.3 Auth boundary

**Transport authentication only; policy authorization stays shell-side.** Every
route except `GET /engine/status` requires the boot's Bearer token
(`docs/specs/engine-transport-auth-spec.md:1686`; the boundary ruling at `:124`).
The engine "holds no authority mapping" and compares no rank (`:223`, `:1690`).
The six ontology routes therefore require the token and carry **no** policy
check; which caller may declare a type is the shell's decision. `caller` is a
decode-layer presence check only and is never compared to anything
(`docs/specs/a2-override-routes-spec.md` §3.6).

### 3.4 Idempotency

- **Declarations are content-addressed and idempotent.** The natural key is
  `(entity, name)` for types, `(entity, type, name)` for properties, and
  `(entity, type, property, kind)` for constraints. The canonical content hash is
  part of the key.
  - Same key + same hash ⇒ **200, `applied:false`**, no commit, no version bump.
    The response uses the **read-only envelope shape** (the V16 shape: no
    `resultVersion`, no `commitToken`), because a no-op is a read of the existing
    declaration, not a mutation. The A2 "every successful call is its own
    committed mutation" rule (`docs/specs/a2-override-routes-spec.md:926-994`)
    applies to mutations only; this is the explicit non-mutating branch.
  - Same key + different hash ⇒ **409 `conflict`** (a redefine is refused; a new
    definition is a new name, §6.2).
- **Instance writes are at-least-once per successful call**, each its own commit
  with its own token; a retry after a `503 persistence_unavailable` is safe
  because nothing landed (`docs/specs/engine-wire-contract.md:1473-1543`, the 22nd
  row's clause (i)).
- Concurrent declarations of the same key: relate's write-write conflict maps to
  `409 conflict` (`docs/specs/relate-cutover-spec.md:814-828`); one wins, the
  other is refused, and the loser's retry resolves to the idempotent branch.
  ***(L7 correction, 2026-12-18 — the in-force rule under the landed
  `ontology_lock`:** two **identical** declarations released concurrently are
  serialized by that lock, so the second observes the same content hash and takes
  the **`Unchanged`** branch — **200, `applied:false`**, no commit and no version
  bump. That is the idempotency rule, not a 409. **Same key + different content is
  not reachable from the wire** (the content hash is derived from the key), so the
  409 branch is reachable only through the test seed; the loser's re-send is the
  no-op. Pinned by
  `concurrent_identical_declarations_are_one_apply_and_one_noop`
  (`tests/a2_fact_hardening.rs`).)***
- **No `/changes` frame is emitted for an ontology declaration.** The change
  feed's `kind` vocabulary is part of the reserved wire surface
  (`src/relate/store.rs:4263-4270`; `docs/specs/engine-wire-contract.md:754-800`),
  and the ontology is global (Q2), not wiki-scoped. `GET /ontology` is the read
  surface; a consumer polls it, exactly as it polls the status route.

***(OW-S2b amendment, 2026-12-24 — `ONTOLOGY-WIKI-SCOPED` stage 2 / AR2-11.)***
The wiki-scoped ruling makes `version` a **content token**, not a
declaration-only counter. In force from the stage-2 export landing:
**`ontology.version` advances by one on every applied ontology mutation** — an
accepted declaration (as before) **and an applied annotation (instance) write**
(the write commits, even when the row is unchanged); **the `versions` log stays
the declaration history** and gains no annotation entry. The two facts are
deliberate and must not be conflated: `version` is what the export's second token
(`ontology_version`) reports, while `versions` is what a restore replays. **A
restore therefore takes `version` from the artifact's block** (OW-15), **never
recomputing it from `versions`** — the log's tail is the last *declaration*, and
the difference is exactly the annotation writes. The declaration/no-op rules
above are unchanged: a content-identical **declaration** is still the token-less
`applied:false` no-op; an **instance** re-assign is a write (§3.4's
"at-least-once per successful call"). The export's consumer obligations and the
block's shape live in `wiki-export-review.md` **REVISION 6** and
`engine-wire-contract.md` **§14.14**.

### 3.5 Validation matrix

| Case | Outcome | Home |
| --- | --- | --- |
| `entity` not `node`/`relationship` | 400 `validation_error` | decode/validate |
| name fails the grammar (§9 Q1) | 400 `validation_error` | declaration validate |
| name collides with a reserved kind/token/constraint/label/index | 400 `validation_error` | reserved-set check (§1) |
| duplicate, identical content | 200, `applied:false`, no version bump | §3.4 |
| duplicate, different content | 409 `conflict` | §3.4 |
| property value type unknown / not in §4.1 | 400 `validation_error` | §4.1 |
| required property missing on instance write | 400 `validation_error` | §4.4 |
| property not declared for the type | 400 `validation_error` | §4.4 |
| constraint references an unknown type/property | 400 `validation_error` | §5 |
| constraint kind unsupported | 400 `validation_error` | §5.1 |
| unknown type/property/constraint **on read** | 400 `validation_error` | §3.6 |
| registry invalid | instance mutation → 503 `engine_unavailable`; declaration → allowed (repair); read → 200 `valid:false` | §6.5 |
| durable commit failure | 503 `persistence_unavailable` | `engine-wire-contract.md` §11, 22nd row |
| no/malformed token | 401 `unauthenticated` | §3.3 |
| absent `caller` / malformed envelope | 400 `invalid_envelope` | §3.2 |

### 3.6 Errors: no new §11 row

Every engine failure above is an **instance of an existing class**:
`ValidationError` (400), `ConflictError` (409), `EngineUnavailable` (503),
`PersistenceUnavailable` (503). `StoreError` stays **22** variants, `code_table()`
stays **22** rows, `wire_code()` gains no arm
(`src/wire/error.rs:94-213`; the discipline is
`docs/specs/a2-override-routes-spec.md:436-495`). "Unknown ontology type" is a
**400 `validation_error`**, not a 404 with a new code: a new `ontology_not_found`
row would move the §11 map for a naming error, and the record refuses that trade.

### 3.7 Consumer appendix — the six routes, the read/write shapes and the status key (O6, 2026-12-11)

**Authority and scope.** This subsection is the consumer-facing half of the surface
§3.1 defines, owed by O6 and additive only: it adds no route, no wire field, no
error code, no §11 row, no `StoreError` variant and no golden, and it changes no
clause of §3.1–§3.6. **The engine-side contract remains this record** (§3.1 rows
23–28, §3.2 conventions, §3.4 idempotency, §6.5 status); the shell consumes it and
authors its own half. **Spelling authority on this branch:** there is **no §17** of
the wire-shape work on `ontology/o6` (the spec's §0 notes that the file's §16.1 is
its last section), so the in-force spellings are **§3.2's** (new ontology bodies
are **camelCase**) plus the **measured goldens** — `tests/ontology_wire_conformance.rs`
(the write envelopes and their key sets) and `tests/ontology_live.rs` (the live
roundtrip). Two neighbouring spellings are deliberately **not** camelCase and are
called out below so a consumer does not generalize the family rule too far.

**The six routes (spec §3.1 rows 23–28; `route_bijection()` = 28 rows;
`ENGINE_ENDPOINTS` stays 11; the live `router()` = 25 registrations).** All six
require the boot's Bearer token (§3.3: policy authorization stays shell-side; the
`GET /engine/status` exemption does not apply to any of them). Reads are plain
`application/json`; writes are the F2 envelope with `resultVersion: 2` and a
present decimal `commitToken` (§3.2/§3.4).

| # | verb + path | request | success body |
| --- | --- | --- | --- |
| 23 | `GET /ontology` | none (no body) | the plain-JSON registry (`version`, `registrySchemaVersion`, `valid`, `errors`, `builtins`, the four declaration arrays, `counts`, `versions`) |
| 24 | `POST /ontology/types` | F2 envelope, `method:"declareOntologyType"`, args `{caller, entity:"node"\|"relationship", name}` | envelope + `resultVersion:2` + `commitToken`; result `{entity, name, version, contentHash, deprecated, …}`; an identical redeclaration is the token-less `{applied:false}` read shape |
| 25 | `POST /ontology/properties` | envelope, `method:"declareOntologyProperty"`, args `{caller, entity, type, name, valueType, required, default}` | envelope + token; result `{entity, type, name, valueType, required, default, contentHash, …}` |
| 26 | `POST /ontology/constraints` | envelope, `method:"declareOntologyConstraint"`, args `{caller, entity, type, property, kind:"unique"\|"exists"\|"key"}` | envelope + token; result `{entity, type, property, kind, name, contentHash, …}` (`name` is the compiled `ont_<entity>_<type>_<property>_<kind>`, A1 2026-12-17) |
| 27 | `GET /ontology/instances?type=…&page=…&pageSize=…` | query params; `type` required, `page`/`pageSize` bounded `1..=100`; optional `documentId`/`nodeId`; unknown params ignored | plain JSON `{items,total,page,pageSize}`; each item `{identity,type,properties}` |
| 28 | `POST /ontology/instances` | envelope, `method:"assignOntologyInstance"`, args `{caller, entity, type, documentId, nodeId? \| edgeKey?, properties:{…}}` | envelope + token; result `{identity,type,properties}` — every declared property present, `null` when absent |

**The read shape (route 23), camelCase.** `version` (`u64`, 0 for an empty
registry), `registrySchemaVersion` (`u32`, **3** on a store this build creates
(**R9, 2026-12-18**: a new record is born at the current format, so a fresh
store needs no migration record) and 3 after a breaking migration; a legacy
store reads 1/2 until the open-time label-scope migration advances it — the
store's own recorded format, §6.1: the readable range is `1..=3`), `valid`
(bool), `errors`
(array of strings), `builtins: {nodeKinds, edgeKinds, constraints}` (the four node
kinds, nine edge kinds and the seven init-time constraint names, verbatim), the
four declaration arrays (`nodeTypes`, `relationshipTypes`, `properties`,
`constraints`), `counts: {nodeTypes, relationshipTypes, properties, constraints}`
(**custom entries only** — the seven built-ins are never counted), and `versions`
(the append-only log, most recent 256): `{version, op:"add"|"tombstone", entity,
type?, name, property?, kind?, at, contentHash}` (the optional L6 fields are
absent on a pre-L6 entry).

**The write shape (routes 24–26).** The envelope is the landed F2 shape
(`schemaVersion:1`, `idFormat:"opaque-string-v1"`, `payload:{method,args}`); the
mutating response's payload key set is exactly `{method, resultVersion, result,
commitToken}` (measured). `commitToken` is a **decimal `u64` string**. An
identical redeclaration answers **200** with `{method, applied:false, result}` and
**no** `resultVersion`/`commitToken`; a changed definition is **409 `conflict`**;
a reserved name or a malformed identifier is **400 `validation_error`** (§3.4/§3.5).
No `/changes` frame is emitted — the ontology is global (Q2), and `GET /ontology`
is the read surface (§3.4).

> **Dated marker (2026-12-24, `ONTOLOGY-WIKI-SCOPED` stage 1).** The sentence above
> is **narrowed, not repealed**: the **pure** no-op remains token-less and
> version-free (it carries `applied:false`, the landed envelope), but a declare
> that finds a copied declaration's **`forked:true`** is a **provenance write** and
> returns a token with `applied:true` and `derived:{unchanged:true}`, no version
> bump and no hash change (the review's OW-8 second arm / OW-16). The **`global
> (Q2)`** half is **superseded**: the registry is per wiki, and the store-level
> record keeps only the format and the migration log. See
> `docs/specs/ontology-wiki-scoped-review.md` §3/§5.7 and
> `engine-wire-contract.md` §14.16.

**The instance shapes (routes 27–28), camelCase.** A node instance's `identity` is
`{documentId, nodeId}`; a relationship instance's is the six-term `edgeKey`
(`[srcDoc, srcNode, targetDoc, targetNode, EdgeKind, relationType|null]`) — there is
no per-edge query param in v1 because the wire exposes no edge id. `properties` is
an object keyed by declared property name; a read carries every declared key,
`null` when absent. The page's fields are `items`/`total`/`page`/`pageSize` (the
ontology family's camelCase — U4's `page_size` is deliberately not copied).

**Two non-camelCase spellings, stated so the family rule is not over-generalized.**
(1) The **CRUD** result bodies remain the store's **snake_case** (`wiki_id`,
`document_id`) — measured and byte-frozen by the landed goldens; the ontology
family never re-keys them, and a consumer that creates the document to annotate
reads `payload.result.document_id` as it always has. (2) The **instance page**
uses `pageSize` (camelCase), unlike U4's `page_size`; the ontology family has one
spelling, and it is not the U4 page's.

**The status key (§6.5), camelCase, additive on `HealthReport`.**
`GET /engine/status` stays the single status surface and stays 200-always; the one
new key is:

```json
"ontology": {
  "version": 3,
  "valid": true,
  "counts": { "nodeTypes": 1, "relationshipTypes": 0, "properties": 1, "constraints": 1 }
}
```

The key is **required**; an empty registry projects `{version:0, valid:true,
counts:{…0}}`. `valid:false` (data inconsistency, §6.4) never reads `Ready`: the
producer downgrades the state to `Degraded` with the fixed sentence *"the ontology
registry is invalid"*, while `GET /ontology` carries `valid:false` + `errors`.
`EngineStatus` and the frozen six `EngineSubsystems` flags are unchanged.

**What the shell must not expect (v1).** No typed read through
`GET /documents/:id` and no type filter on the existing paged reads (Q6); no
per-type/per-wiki ontology (one global registry, Q2); no constraint/property drop
route and no in-place rename (§5.4/§6.3); no custom type written to `kind`
(§2.3/C-3). **The measured evidence for every shape above** is
`tests/ontology_wire_conformance.rs` (key sets, tokens, error classes) and
`tests/ontology_live.rs::live_ontology_roundtrip` (the spawned-binary lifecycle,
including the status key).

---

## 4. Properties

### 4.1 The value-type set

The surface exposes a **closed** set (a superset would import relate's whole
vocabulary and its serialization rules):

| Type token | Stored as | Notes |
| --- | --- | --- |
| `string` | `Value::String` | UTF-8 |
| `int` | `Value::Int(i64)` | 64-bit only |
| `float` | `Value::Float(f64)` | finite only |
| `bool` | `Value::Bool` | |
| `list<string>` / `list<int>` / `list<float>` / `list<bool>` | homogeneous `Value::List` | one level; no nulls; no nested lists |

Relate itself can store temporal/point/uuid/vector values and rejects
null-bearing lists, nested lists and maps
(`relate/relate/relate-executor/src/props.rs:71-108`); the ontology surface
**refuses** those shapes at declaration/write time with `400 validation_error`,
so a bad ontology write never becomes a 502 `engine_error`. Relate coerces a mixed
int/float list to all floats (`props.rs:41-49`); the ontology surface **refuses a
mixed list at write time** — a declared `list<int>` carrying a float is `400
validation_error`, never a silent coercion. A caller wanting mixed numerics
declares `list<float>` explicitly.

### 4.2 Declaration shape

```
POST /ontology/properties
{ "entity":"node"|"relationship", "type":"Person",
  "name":"email", "valueType":"string",
  "required":true, "default":null }
```

- `name` is a validated identifier (the same grammar as §9 Q1).
- `valueType` is one of §4.1's tokens.
- `default`, if present, must type-check against `valueType`.
- Declaration is per **`(entity, type)`**, not global (§4.5).

### 4.3 Required / default semantics

On an instance write, for each declared property of the instance's type:

1. present and type-correct ⇒ store it;
2. absent and `default` present ⇒ materialize the default (and store it, so reads
   are total);
3. absent and `required` and no default ⇒ `400 validation_error`;
4. absent and optional and no default ⇒ **absent** (not `null`): a read returns
   `null` for the key, and the stored record has no such column.

`required:true` + `default` is legal and means "always present; the default is the
value when the caller omits it". No implicit `null`-vs-absent ambiguity is
created: the read shape always carries every declared key, `null` for absent.

**A2-R1a amendment (2026-12-17) — a required declaration is validate-first.** A
`required:true` property is an implicit `exists`, so the declaration runs the
same §5.6 gate **before it commits** (the existing-instance check the constraint
path already had):

1. **Default-less `required:true`:** if any existing annotation of the type
   (for the declaration's entity) lacks the property, the declaration is refused
   `400 validation_error`, naming the offender count and identities; nothing is
   written and no version is bumped. This is the deliberate alternative to
   committing an invalid registry that would 503-lock the only repair path.
2. **`required:true` with `default`:** the declaration proceeds and the default is
   **materialized on those same rows inside the declaration transaction**, so
   the §6.4 "required means present" finding cannot appear.

The declaration lock never blocks the instance-write path: a refused declaration
is simply not in force, and a defaulted one lands the data it requires.

### 4.4 Write-time validation

One boundary: `assign_ontology_instance`. It validates, in order: the type exists
and is not tombstoned; the identity exists in the graph (a node id in a document,
or an edge matching its six-term `EdgeIdRef`); every supplied property is declared for the type; every value
matches its declared type; required properties are present or defaulted; then the
declared constraints (§5) are checked. A refusal writes nothing and returns no
token. This is the **only** place an ontology property is written; the document
CRUD path is untouched.

### 4.5 Read-time unknown properties

Reads project only the **declared** properties of the instance's type. A stored
column that is not declared is **ignored on read** (never an error) and is
reported by the integrity check of §6.4, so a hand-edited store is diagnosable
without breaking reads. `GET /ontology/instances` returns `{identity, type,
properties}` with every declared key present (`null` when absent).

### 4.6 Per-type vs global

Properties are **per-type** (`(entity, type, name)` unique). The same name may be
declared for two types with different value types; the annotation labels differ,
so the storage columns and any relate constraint are scoped correctly. A "global
property declared for all types" is **not v1** (Q3). A custom type does carry
properties — that is the point of the declaration; whether a type with **no**
properties is legal is a Q3 sub-question, and this record recommends "yes, legal".

---

## 5. Constraints

### 5.1 Creatable kinds

| Kind | Meaning | Scope |
| --- | --- | --- |
| `unique` | at most one instance of the type per value | scalar property only |
| `exists` | every instance of the type has the property | scalar property only |
| `key` | `unique` + `exists` | scalar property only |

`propertyType` is **not** a separate creatable constraint in v1: the property
declaration already pins the value type, and a second schema object for the same
rule would be a second source of truth. List properties may not carry
`unique`/`key` (a list is not a unique key in the relate catalog).

### 5.2 What relate's `CREATE CONSTRAINT` supports (measured)

The vendored relate supports named `CREATE CONSTRAINT` with the kinds `unique`,
`key`, `exists` and `propertyType` (`relate/relate/relate-model/src/schema.rs:13-41`),
`IS TYPED` on exactly one property
(`relate/relate/relate-executor/src/exec/catalog_schema.rs:84-88`), and a create
gate that handles duplicate name, schema equivalence, same-schema conflict,
graph-type dependence and index-backed conflict
(`relate/relate/relate-executor/src/exec/catalog_schema.rs:181-240`). `IF NOT EXISTS` is the equivalence
short-circuit; a differing same-name schema is `ConstraintConflict`; a
graph-type-derived schema is refused as `IncompatibleGraphTypeDependence`.

### 5.3 Compilation

A declaration compiles to a **label-scoped** relate constraint on the type's
annotation label, with a deterministic, reserved-prefix name:

```cypher
CREATE CONSTRAINT ont_node_person_email_unique IF NOT EXISTS
FOR (v:Ont_node_Person) REQUIRE v.email IS UNIQUE
```

Existence uses `REQUIRE v.email IS NOT NULL`. The name and identifiers are built
from **validated** names (never raw input); values are always parameters. This is
what makes per-type constraints expressible without touching `:N`: a constraint on
the shared `:N` label would apply to **every** structural node, and an
`IS NOT NULL` there would reject every existing node that lacks the column — the
hard reason existence cannot be compiled onto `:N` (measured shape:
`src/relate/store.rs:951-970`).

**A1 amendment (2026-12-17) — the name is entity-scoped.** The compiled name is
`ont_<entity>_<type>_<property>_<kind>`, where `<entity>` is the lower-case
compiled token `node` / `rel` (`OntologyEntity::constraint_token`; the **wire**
token stays `node` / `relationship`, and both compiled terms are fixed
vocabulary, never raw input). A node `Person` and a relationship `Person` now
declare two registry constraints with distinct names —
`ont_node_person_email_unique` and `ont_rel_person_email_unique` — instead of
colliding on the pre-A1 `ont_person_email_unique`; the natural key stays
`(entity, type, property, kind)`, and a same-entity case collision (`Person` /
`PERSON`) is still a `409 conflict`.

**B1 amendment (2026-12-18) — the label is entity-scoped too (M1/M2 closed).**
The A1 amendment fixed the *name* collision but left both entity kinds sharing
the `:Ont_<type>` label; relate's create gate compares a constraint's
**name-free schema**, so the second declaration was coalesced onto the first
native constraint and the node rule governed relationship rows that declared
nothing (M1), while a hard remove/rename of the owner dropped the survivor's
physical backstop (M2). The label is now `Ont_<entity>_<type>` with the **same**
`node` / `rel` token as the constraint name. A node `Person` and a relationship
`Person` therefore have two labels — `:Ont_node_Person` and `:Ont_rel_Person` —
and two independent native constraints; the declaration-time check and the
pre-write duplicate query are entity-scoped as well. The four-cell matrix
(node-only, relationship-only, both, neither) is measured in
`node_only_unique_does_not_govern_relationship_instances`, and the survivor
legs in `hard_remove_of_node_owner_keeps_the_relationship_backstop_enforced`
and `renaming_the_node_owner_keeps_the_relationship_backstop_enforced` (a raw
write proves the native form, not merely the pre-check).

**Legacy stores (pre-A1 / pre-B1).** A store created before A1 may carry the
type-scoped *name*; a store created before B1 may also carry the shared
`:Ont_<type>` *label* and a native constraint compiled on it. The open-time
**label-scope migration** (§6.3) runs after the registry load and before the boot
validator: it re-labels every shared-label row by its `entity` discriminator,
drops the shared-label native constraint through M1's measured
`DROP CONSTRAINT <name> IF EXISTS` (`RelateStore::drop_compiled_constraint` —
still the only DDL drop site), recreates the entity-scoped constraints with
`CREATE CONSTRAINT … IF NOT EXISTS`, and reconciles every served declaration name
to the entity-scoped form (L5), logging each reconciled name as an `add` entry
whose `type`/`property`/`kind` identify it (L6). The declaration path still
reconciles a legacy **name** inside a declaration transaction (including an
identical redeclaration, which is no longer an early-return dead end) and logs
the owner rename; the enforced rule (label, property, kind) is unchanged. A
relate *policy* refusal to drop leaves the legacy name owning the schema, and the
declaration is refused as **`409 conflict`** — never a silent skip. A fresh store
needs no reconciliation and emits no legacy name or shared label.

### 5.4 Idempotency, conflict, drop

- **Idempotent**: `IF NOT EXISTS` + the §3.4 content hash. An equivalent schema is
  a no-op; a different same-name schema is `409 conflict`.
- **Conflict**: `ConstraintAlreadyExists` (same name, different schema) and
  `ConstraintConflict` (same schema, different name/options) are **409
  `conflict`**; `IncompatibleGraphTypeDependence` and a syntax/shape error are
  **400 `validation_error`**. Never a 502.
- **Drop**: **there is no drop route in v1.** A custom constraint may only be
  dropped by the store-level hard-remove migration (§6.3, closed by **M1**); the
  reserved seven are never droppable by any ontology path. Measured: exactly
  **one** `DROP CONSTRAINT` statement exists in `src/` (`src/relate/store.rs`,
  `RelateStore::drop_compiled_constraint`, the migration's step (b)) and no
  `DROP INDEX` or `ALTER CURRENT GRAPH TYPE` occurs anywhere — the §5.4 sweep in
  `reserved_seven_are_never_droppable` matches the quoted statement literal, so a
  second DDL site reddens it.

### 5.5 The reserved seven

The seven of §1.4 are never legal targets of a declaration, never shadowable by
name, and never droppable. O1 lands an **exhaustive reservation test** (the
reserved list is data, not prose): the 4/9 kinds, the 7 names, the tokens and the
22/22 counts are asserted against the tree. The boot re-asserts the seven with
`IF NOT EXISTS` (`src/relate/mod.rs:160-175`), so a drop is repaired on the next
open; at runtime the registry refuses the name.

### 5.6 Existence caveat

An `exists` constraint is created **before** instances or after validating
existing ones: creating `IS NOT NULL` on a type that already has an instance
without the property would fail at create time. O4 validates the existing instance
set first and returns `400 validation_error` listing the offending identities,
rather than surfacing a raw relate error. **A2-R1a (2026-12-17):** a
`required:true` property declaration uses the same gate — an implicit `exists` —
refusing when the existing set cannot satisfy it, or materializing the supplied
default on those rows (§4.3).

---

## 6. Versioning, migration, status

### 6.1 Version model

- `ontologyVersion: u64`, starting at **0** (no custom entries; the built-ins are
  always present and are not versioned).
- `registrySchemaVersion: u32` — the record format; migrations are additive.
  **A new store is created at the CURRENT format, 3** (**R9, 2026-12-18**; before
  R9 a fresh store was created at **1** in memory and only reached 3 by running
  the label-scope migration over a store that carried nothing legacy). The
  **readable range** is `1..=3`, where 2 is the record format after the pre-B1
  breaking migrations (M1's hard remove, M2's rename; §6.3: the migration log
  and its typed `hardRemove`/`rename` payloads) and **3** is the B1 format (the
  entity-scoped annotation-label scheme plus the dated `labelScope` migration
  payload), which is also the current format. So:
  - a store this build **creates** — in-memory and fresh durable alike — is born
    at 3 and carries **no** migration record (the record states moves that
    happened; a store with nothing to move has none);
  - a store recorded at an **older** format (1 or 2) is advanced at the durable
    open by the label-scope migration, **after** the registry load and **before**
    the boot validator; it moves `1/2 → 3` once and appends one `labelScope`
    record (zero counts when there was nothing legacy to move — the format move
    is stated, not hidden), and a reopen at 3 is a no-op;
  - a store's served `registrySchemaVersion` is therefore the format its record
    was **born** at or the format a migration **wrote**; a breaking migration on
    a store already at 3 (a hard remove or a rename) records `3 → 3`: the record
    shape it already carries is the one that migration writes, so there is no
    format to mint. Minting a format above what the build reads would make the
    store unreadable on the next open — the trap the range rule exists to
    prevent.

  A value above the range is the §6.4 data inconsistency (`valid:false`, the
  error naming the range, and the served value is the legacy floor 1), never a
  silent accept. There are **three** constants and each answers a different
  question (**R9**): `REGISTRY_SCHEMA_VERSION_CURRENT = 3` is what a **new** record
  is created with, `REGISTRY_SCHEMA_VERSION_MIGRATED = 3` is what a migration
  **writes** (the same number today — kept apart because "born current" and
  "moved to current" are different obligations), and
  `REGISTRY_SCHEMA_VERSION_LEGACY = 1` is the oldest readable format and the
  migration **source** (it was named `REGISTRY_SCHEMA_VERSION` before R9, when
  that name wrongly claimed it was the fresh-store format).
- Each **accepted new declaration** (type/property/constraint) bumps
  `ontologyVersion` by 1. A content-identical repeat does **not** (§3.4), except
  the one-time L5 repair: an identical redeclaration whose served name is still
  the pre-A1 type-scoped form reconciles that name, commits, and bumps once.
- ***(OW-S2b amendment, 2026-12-24 — `ONTOLOGY-WIKI-SCOPED` stage 2 / AR2-11.)***
  An **applied annotation (instance) write also bumps `ontologyVersion` by 1**
  (the write commits even when the row is unchanged), so `version` is a content
  token over declarations **and** annotations; the `versions` log remains the
  **declaration** history (it gains no annotation entry). A restore takes
  `version` from the artifact's block, never recomputing it from `versions`. See
  §3.4's amendment and `wiki-export-review.md` **REVISION 6**.
- The `versions` array of the `GET /ontology` body (§3.1) is the append-only log:
  `{version, op:"add"|"tombstone", entity, type?, name, property?, kind?, at,
  contentHash}`. **L6 (2026-12-18):** a property/constraint entry carries its
  owning `type` (a constraint entry also `property` and `kind`), so a consumer
  polling `versions` can invalidate the right type and map a compiled constraint
  name without the current declaration. The fields are additive/optional: a
  pre-L6 entry parses with them absent, and the original key set is unchanged.
  The open-time label-scope migration logs each reconciled declaration name as an
  `add` entry under its new entity-scoped name (the A1 owner rename is logged as
  well), so the log and the registry never diverge. The read returns at most the
  **most recent 256** entries (the change-retention default,
  `src/relate/store.rs:117`), so the read is bounded. The `op` vocabulary is
  **closed** at `add`/`tombstone`: a breaking migration's own record is the
  separate, durable **migration log** (§6.3), not a third `op`.
### 6.2 Additive evolution

New types, properties and constraints may be added at any time. A **changed
definition** of an existing name is refused (§3.4); the supported path is a new
name plus a tombstone of the old one. This is what "reserved means immutable"
means for custom entries too: no in-place redefine.

### 6.3 Removal / rename cost

- **Tombstone** (`deprecated:true`): allowed; new instances refused, existing
  instances still read, status still valid.
- **Hard remove**: refused while any instance exists. Once none exists, it is a
  **breaking migration** — the store-level operator path
  `RelateStore::hard_remove_ontology_type` (**no wire route**, §5.4), which in one
  relate transaction: **(a)** refuses if any instance of the type exists
  (unchanged); **(b)** drops each compiled `ont_*` constraint for the type
  **first** — only the removed entity's entity-scoped label constraints, so a
  same-named other entity's native backstop is untouched (M2); **(c)** moves
  `registrySchemaVersion` to this build's format (§6.1: `1/2 → 3`, `3 → 3` — on a
  store this build created, the move is the `3 → 3` record, **R9**);
  **(d)** appends a dated migration record to the registry's durable
  migration log; **(e)** removes the declaration plus its per-type
  properties/constraints (and deletes **no** graph data — the zero-instance gate
  is what makes that true); **(f)** leaves `GET /ontology` serving the new
  `registrySchemaVersion`, the reduced counts and the `op:"tombstone"` log entry.
  The schema DDL and the registry write share the transaction, so a rollback
  restores a dropped constraint.
- **The migration record** (`REGISTRY_MIGRATIONS_FIELD`, `m.migrations`, a
  JSON-text field beside `m.versions`, bounded by the same 256-entry retention):
  `{kind:"hardRemove"|"rename"|"labelScope", at, version, schemaVersionFrom,
  schemaVersionTo, removed?|renamed?|labelScope?}`: a hard remove carries
  `removed:{type, properties[], constraints[], nativeConstraints[]}`, a rename
  carries `renamed:{from, to, moved, nativeConstraints[]}`, and **B1**'s
  label-scope migration carries
  `labelScope:{legacyLabels[], moved, nativeConstraints[],
  recreated[], reconciled[]}`, where each `nativeConstraints` entry is
  `{name, outcome:"dropped"|"inert", detail}` and each `reconciled` entry is
  `{from, to, entity, type, property, kind}`. It is the **operator** record —
  read by `RelateStore::ontology_migrations()`; it adds **no** `GET /ontology`
  key and **no** route.
- **What relate's `DROP CONSTRAINT` actually does (M1, measured on the vendored
  relate).** The statement exists — `DROP CONSTRAINT <name> [IF EXISTS]`,
  parsed at `relate/relate/relate-parser/src/parser/clauses.rs:394-412`,
  executed by `catalog_drop_constraint` →
  `exec_drop_constraint` (`relate/relate/relate-executor/src/exec/catalog_schema.rs:299-330`,
  `:exec/ddl.rs:500-517`). Measured shape, executed, not inferred:
  1. **Name-addressed, not label-addressed** — the constraint name is the whole
     selector. It needs no empty label and no zero-instance precondition:
     dropping an `ont_*` unique constraint over a label with live rows succeeds
     and the next duplicate write is accepted. The zero-instance gate in (a) is
     **our** policy (§9.1 Q4), not a relate restriction.
  2. **Not graph-type-gated for our constraints** — a constraint the current
     graph type derives is refused
     (`DependentConstraintManagedIndividually`); the `ont_*` constraints are
     plain `CREATE CONSTRAINT` ones, never derived, so they drop directly.
  3. **Transactional** — inside an explicit transaction the drop is applied with
     the transaction (`constraints_removed: 1`), and a `rollback()` leaves the
     constraint in place. The migration therefore drops inside its own
     transaction, before the registry write.
  4. **Backing index goes with it** — `exec_drop_constraint` drops an
     index-backed constraint's index too, so no orphan index is left.
  5. `IF EXISTS` makes a repeated migration a no-op; without it a missing name is
     `semantic error: ConstraintNotFound`. We always use `IF EXISTS`.
  6. `SHOW CONSTRAINTS` is the observable surface (9 columns; `name`,
     `labelsOrTypes`, `properties` are the ones the tests read), so a drop is
     asserted against the schema, never against our own record alone.
- **Fallback, if relate cannot drop** (stated, never faked): a relate **policy**
  refusal — a graph-type-dependent constraint, or a syntax refusal from a build
  without the DDL — records the constraint as `outcome:"inert"` with relate's own
  text in `detail` and leaves it in the schema. That is the documented
  inert-constraint behaviour of §5.4, and the record says so. Any **other**
  fault aborts the migration (rollback): nothing is claimed that was not
  measured. On this vendored relate the drop succeeds, so the inert branch is
  the fallback and not the observed path.
- **Rename** (M2, landed 2026-12-14): add-new + tombstone-old + migrate the
  instances; there is **no in-place rename**. The store-level operator path
  `RelateStore::migrate_rename_ontology_type(entity, from, to)` (**no wire
  route**, §5.4) assumes the caller has already declared `to` and its
  properties/constraints (the add-new half) and performs the rest in **one
  relate transaction**:
  1. **Refusals first — a refusal writes nothing** (`400 validation_error` unless
     named otherwise): `from == to`; `to` one of the reserved names (the seven
     never are, and no rename may mint one); either declaration absent; `from`
     already tombstoned (except the exact recorded repeat below); `to`
     tombstoned; a stored column of `:Ont_<entity>_<from>` that `to` does not declare, one
     that `from` itself never declares (so its value type cannot be proven), or
     a shared column whose **value type differs** (the offender is named); a
     required `to` property that is neither present on the moved rows nor
     defaulted; a moved value set that would violate one of `to`'s
     already-declared `unique`/`exists`/`key` constraints (the constraint is
     named); and **a target annotation identity that already exists under `to`**
     — that last one is the `409 conflict`, because the model never holds two
     annotation records for one graph identity and a rename never merges them.
  2. **Drop `from`'s compiled `ont_*` constraints first**, through M1's measured
     `DROP CONSTRAINT <name> IF EXISTS` (below), each recorded `dropped` with a
     measured drop or `inert` with relate's own refusal text. `to`'s constraints
     are the ones the caller already declared in the add-new half: they are
     **not** dropped and **not** re-created (`IF NOT EXISTS` would be a no-op),
     so a rename never duplicates a constraint.
  3. **Move** — one statement re-labels the type's annotation rows
     (`SET v:Ont_<entity>_<to>, … REMOVE v:Ont_<entity>_<from>`), preserving the graph identity,
     the node/edge ids and every stored value: this is a **re-label, not a copy
     and not a delete/re-create**, and a required `to` property's default is
     materialized in the same `SET` so the new label is validated against
     complete rows. The statement's own `count(v)` is the record's `moved`.
     **What moves is the annotation record and nothing else**: `:Doc`/`:N`/`:E`
     rows, document bodies, edges and the `/changes` feed are untouched, and
     `GET /ontology/instances` for `from` reads **0** afterwards because those
     rows now sit under `to` — there is no second copy left behind.
  4. **Tombstone `from`** (`deprecated:true`, one `op:"tombstone"` version-log
     entry, one `ontologyVersion` bump): new `from` instances are refused, and
     `from`'s **constraint declarations leave the registry** with their DDL (the
     migration record keeps them — serving a constraint whose native form was
     dropped would claim enforcement that no longer exists), while its property
     declarations stay (the type still exists, deprecated; §6.3's tombstone keeps
     the declaration).
  5. **Format + record** — `registrySchemaVersion` moves to this build's format
     (§6.1: `1/2 → 3` below it, `3 → 3` on one already there; no new format is
     minted) and a dated record joins the durable migration log:
     `{kind:"rename", at, version, schemaVersionFrom, schemaVersionTo,
     renamed:{from, to, moved, nativeConstraints:[{name, outcome, detail}]}}`.
     The rename payload is additive beside M1's `removed` payload; a record
     carries exactly the one its `kind` names.
  6. **Idempotency and refusals**: a **repeated identical** migration is a
     no-op — the `from` type is already tombstoned by a record naming the same
     `to`, so no row moves, no version bumps and no second record is appended —
     while a rename of an absent type, or of one tombstoned by anything else, is
     `400 validation_error`. `GET /ontology` then serves the tombstoned `from`,
     the untouched `to`, the reduced constraint list and the record's version.
- **The cost** is stated plainly: a rename touches data, not just metadata, and
  is never an ontology "edit". The data it touches is exactly the type's
  annotation rows (plus the materialized defaults) — the migration never rewrites
  a document, a node, an edge or a stored value it was not given a default for.
- **Label scope (B1, 2026-12-18)** — the **open-time** migration
  `RelateStore::migrate_legacy_annotation_labels` (no wire route, no caller) runs
  on a durable open **after** the registry load and **before** the §6.4 boot
  validator, when the recorded format is below 3. In one relate transaction it:
  1. finds every remaining shared `:Ont_<type>` label and re-labels its rows by
     the row's own `entity` discriminator to `:Ont_node_<type>` /
     `:Ont_rel_<type>` (`SET v:<scoped> REMOVE v:<shared>`, a re-label — identity
     and values preserved);
  2. drops each native constraint compiled on the old shared label through the
     one `DROP CONSTRAINT … IF EXISTS` site (recorded `dropped`/`inert`), and
     ensures every constraint declaration's entity-scoped native form with
     `CREATE CONSTRAINT … IF NOT EXISTS`;
  3. reconciles every served declaration name from the pre-A1 type-scoped form to
     the entity-scoped form (**L5**) even when the declaration was never
     re-declared, logging each with an `add` entry under the new name and its
     `type`/`property`/`kind` (**L6**);
  4. advances `registrySchemaVersion` to 3 and appends one dated
     `{kind:"labelScope", …, labelScope:{legacyLabels, moved, nativeConstraints,
     recreated, reconciled}}` record — with zero counts when there was nothing
     legacy to move.
  It is **idempotent** (a format-3 store is a no-op, and the statement/`CREATE …
  IF NOT EXISTS` forms tolerate a re-run) and **fail-closed** (any non-inert
  fault rolls back and refuses the open). A registry the loader could not read
  (the §6.4 data inconsistency) is never migrated.

### 6.4 Existing-data validation

On the durable open, after the label-scope migration, the registry validates:

1. every annotation label is entity-scoped (`Ont_node_<type>` /
   `Ont_rel_<type>`), its `type` exists for that **same** entity and is not
   hard-removed, and each row's `entity` discriminator matches the label;
2. every stored column is declared for that `(entity, type)`;
3. every required property is present (or has a materialized default);
4. every annotation's identity exists in the graph (no orphan).

(1)-(4) are **data inconsistency**: the engine opens `Degraded` with
`valid:false`, declarations remain allowed so an operator can re-declare a type
and repair, and **instance writes refuse** `503 engine_unavailable`. A registry
that cannot be read at all is **corruption**: the open refuses (fail closed), the
durable-store precedent. Orphans are reported by `GET /ontology` and may be pruned
by a later maintenance unit, not silently deleted.

**A2-R1b amendment (2026-12-17) — the cascade and immediate revalidation.** The
normal document paths can no longer create an orphan:

- `delete_document(D)` removes, **in the same transaction as the document
  delete**, every `:Ont_*` annotation whose identity lives in `D` (a node
  annotation with `doc_id == D`, or an edge annotation whose identity references
  `D` through either endpoint document). No orphan survives the delete.
- `update_document(D)` prunes, **in the rewrite's transaction**, exactly the
  annotations whose identity no longer exists after the rewrite (a node id absent
  from the new graph, or an edge identity with no matching `:Edge` row); an
  annotation whose identity survives is kept. The prune uses the validator's own
  edge-existence predicate, so the two cannot disagree.
- Validity is revalidated **immediately**: the property-declaration and migration
  paths re-scan inline (they already hold the declaration lock), while
  type/constraint/tombstone declarations and instance writes and document
  delete/rewrite set a dirty flag that the next validity read — `GET /ontology`,
  the status producer, the instance-write guard, or the integrity read —
  recomputes before serving. A committed mutation therefore cannot keep reading
  `valid:true`/`Ready` until a reopen. The cost is one O(annotations) §6.4 sweep
  per property declaration/migration, and one per burst of other writes on the
  next validity read (coalesced, never on the write itself).

**L8 amendment (2026-12-18) — the §6.4 sweep is batched, and its cost is
bounded.** The per-row identity check was an N+1 (one new connection + one
`MATCH` per annotation) and measured **15.67 s at 1k / 1109.75 s at 10k**
annotations on the reference debug box (`debug = 1`, 7 GiB, `--test-threads=1`).
It is now **one** `MATCH (n:N) WHERE n.doc_id IN $docs` and **one**
`MATCH (e:Edge) WHERE e.src_doc IN $docs AND e.tgt_doc IN $docs` lookup per
label, with the per-row membership checked in memory; the error set, wording and
order are unchanged. Re-measured: **0.17 s at 1k / 2.17 s at 10k** (validation
delta over a same-node, zero-annotation control). **Budget:** ≤ **250 ms** at 1k
and ≤ **5 s** at 10k annotations on the reference box; crossing it is the
trigger for a further join/`UNWIND`-batch change, not a silent slow boot. Bench:
`ontology_boot_validation_bench_1k_and_10k` (ignored by default); the report's L8
closure carries the full table.

### 6.5 Status projection

`GET /engine/status` remains the **single** status surface (`engine-wire-contract.md:1439`).
It gains **one additive camelCase key** on `HealthReport`, the D-D1 precedent
(one additive key, landed with its golden/trip-wire movement in the same unit,
`engine-wire-contract.md:1356-1363`; `docs/specs/relate-cutover-spec.md:1490-1502`):

```json
"ontology": {
  "version": 3,
  "valid": true,
  "counts": { "nodeTypes": 2, "relationshipTypes": 1, "properties": 5, "constraints": 2 }
}
```

- Projection: `health(status, ontology)` — the ontology summary is an **input**,
  not a default, so the projection stays faithful (it invents no version/count).
  The key is **required** on `HealthReport`; an empty registry projects
  `{version:0, valid:true, counts:{…0}}`.
- **The goldens move in the same unit**, as the F2 additive permission requires
  (`engine-wire-contract.md:1356-1363`): the three V-8 literals
  (`tests/wire_conformance.rs:1159-1210`) gain the key, and
  `health_report_shape_frozen`'s expected top-level key set grows from 7 to 8
  (`tests/wire_conformance.rs:1278-1306`); the three live key-set assertions move
  in the same unit: `tests/auth_transport_conformance.rs:2836-2853`,
  `tests/props_auth.rs:2924-2941`,
  `tests/blind_auth_transport_greens.rs:1911-1929`. `EngineStatus` is untouched;
  only `HealthReport` and its producers move.
- **Never green on an invalid registry:** the status producer downgrades to
  `state:"Degraded"` with the fixed sentence
  `"the ontology registry is invalid"` when `valid:false`. The downgrade is in
  the producer, not in `health` (the projection stays faithful). `GET /ontology`
  carries `valid:false` + `errors`; **instance writes** refuse 503, while
  declarations remain allowed so an operator can re-declare a missing type and
  repair (§6.4). **A2-R1b (2026-12-17):** the producer reads the validity through
  the same dirty-flag revalidation as `GET /ontology`, so a committed instance
  write or document delete/rewrite cannot leave a green `valid:false` window.
- `EngineSubsystems` gains **no** seventh flag (it is frozen; adding one breaks
  ~23 literals, `engine-wire-contract.md:1365-1382`).

---

## 7. Units (RCA-5: per-unit delegation)

Six units. Each is delegable only after its contract exists and the reviewer loop
returns empty. **O3 is the largest and is split-ready into O3a (property
declarations + validation) and O3b (instance writes) if its budget exceeds 50%.**
A seventh, **M1**, is the Q4 migration the six units left as a named residual
(§12); it adds no route and changes no O-unit contract.

### O1 — registry + read surface

- **Contract:** registry storage (metadata nodes + `registrySchemaVersion`), the
  reserved-set data table, boot load + validation, `GET /ontology`. Version 0,
  `valid:true`, `builtins` projected verbatim. No write route yet.
- **Named tests:** `tests/ontology_surface_conformance.rs::ontology_read_empty_registry_is_version_zero`;
  `::ontology_read_lists_every_reserved_builtin`;
  `::reserved_set_matches_the_tree` (4/9/7/22/22, tokens, grammar);
  `::registry_survives_reopen`.
- **Does not change:** no `Node`/`Edge` field, no kind, no constraint, no route
  before row 22, no `StoreError` variant, no §11 row, no `n.kind` write.

### O2 — custom types + wire + goldens

- **Contract:** `POST /ontology/types` for node and relationship types; reserved
  name refusal; content-hash idempotency; `409` conflicts; types appear in
  `GET /ontology`. No instance writes yet.
- **Named tests:** `::declare_node_type_is_additive`;
  `::declare_relationship_type_is_additive`;
  `::identical_redeclaration_is_a_no_op`; `::reserved_kind_name_is_refused`;
  `::duplicate_type_different_definition_is_409`;
  `::builtin_kind_tokens_are_byte_identical` (re-assert V11/V16 and the node/edge
  tokens).
- **Does not change:** `NodeKind`/`EdgeKind` (including their `Copy` derive),
  the document body bytes, `filters` grammar, `ENGINE_ENDPOINTS`.

### O3 — properties + instance writes

- **Contract:** `POST /ontology/properties`; `POST /ontology/instances`;
  `GET /ontology/instances`; the §4 value-type set, required/default, write-time
  validation, read projection, the rewrite-survival rule, orphan detection.
- **Named tests:** `::property_value_types_round_trip`;
  `::nested_list_is_validation_error_not_engine_error`;
  `::required_without_default_is_refused`;
  `::default_is_applied_on_instance_write`;
  `::required_property_over_existing_instances_without_default_is_refused`
  (A2-R1a); `::required_property_with_default_materializes_existing_instances`
  (A2-R1a);
  `::undeclared_property_is_refused_on_write_and_ignored_on_read`;
  `::annotation_survives_document_rewrite`;
  `::document_rewrite_prunes_only_the_dropped_annotations_and_stays_valid`
  (A2-R1b/H2);
  `::document_delete_cascades_node_and_edge_annotations_and_stays_valid_after_reopen`
  (A2-R1b/H2); `::custom_type_is_never_written_to_kind`.
- **Does not change:** the document body bytes, the annotation storage (still a
  separate labelled record), the U4 page shape, the 7 constraints. **A2-R1b
  amendment:** `updateDocument`/`deleteDocument` now prune the annotations whose
  identity they remove (same transaction) and mark the registry for immediate
  revalidation; the graph rewrite itself is otherwise untouched.

### O4 — constraints

- **Contract:** `POST /ontology/constraints`; `unique`/`exists`/`key`;
  label-scoped compilation; `IF NOT EXISTS` idempotency; `409` conflicts; the
  reserved seven are never targets; no drop route.
- **Named tests:** `::unique_constraint_rejects_duplicate_value`;
  `::exists_constraint_rejects_missing_value`;
  `::reserved_constraint_name_is_refused`;
  `::equivalent_constraint_is_idempotent`;
  `::constraint_conflict_is_409`;
  `::reserved_seven_are_never_droppable`.
- **Does not change:** `init_schema`'s seven (no eighth init-time constraint),
  `:N`/`:Edge` columns, the §11 map.

### O5 — versioning, migration, status

- **Contract:** `ontologyVersion` + `registrySchemaVersion`; the version log;
  tombstone vs hard-remove; boot validation of §6.4; the additive `ontology`
  status key; the Degraded-on-invalid rule; the V-8-literal, trip-wire and
  live-key-set moves; the `health`-signature call-site updates
  (`src/relate/wire.rs:448` and the tests that call `status::health`).
- **Named tests:** `::version_bumps_once_per_new_declaration`;
  `::identical_redeclaration_does_not_bump_version`;
  `::tombstone_blocks_new_instances_keeps_reads`;
  `::hard_remove_with_instances_is_refused`;
  `::boot_detects_orphaned_annotation_and_reads_degraded`;
  `::status_reports_ontology_version_and_counts`;
  `::status_is_never_ready_on_an_invalid_registry`;
  `::v8_goldens_admit_the_ontology_key`.
- **Does not change:** `EngineStatus`, `EngineSubsystems`, the two existing
  provider `lastError` sentences, `GET /engine/status`'s 200-always rule. The new
  `"the ontology registry is invalid"` sentence is the **third** fixed literal, so
  the literal set in `tests/props_auth.rs:3010-3012` and
  `docs/specs/engine-transport-auth-spec.md` §2.6 grows from two to three in this
  unit.

### O6 — route bijection, goldens, tracker close-out

- **Contract:** `route_bijection()` 22 → 28, `router()` 19 → 24, the count-site
  census re-derived, the six handler names distinct, consumer appendix, tracker/
  DONE-row/archival close-out (supervisor-owned).
- **Named tests:** `::route_bijection_appends_six_rows`;
  `::router_registrations_match_the_bijection`;
  `::p_im_3_count_census_reconciled`; `::engine_endpoints_and_wire_codes_unmoved`;
  `::ontology_routes_require_the_bearer_token`;
  `tests/ontology_live.rs::live_ontology_roundtrip` (spawn, declare, annotate,
  read, status).
- **Does not change:** rows 1-22 (order or spelling), `ENGINE_ENDPOINTS` (11),
  the 22 §11 rows, the 22 `StoreError` variants.

**Sequencing:** O1 → O2 → O3 → O4 → O5 → O6. O3 must not start instance writes
before O1's reservation test is green; O4 must not compile a constraint before O1's
reserved-name test is green.

### M1 — the hard-remove migration (store-level, **no route**; landed 2026-12-13)

- **Contract:** §6.3's full sequence in `RelateStore::hard_remove_ontology_type` —
  the zero-instance refusal (unchanged), the compiled `ont_*` drop first (the
  measured `DROP CONSTRAINT`, its shape and its inert fallback, §6.3), the
  `registrySchemaVersion` bump with its readable range (§6.1), the dated durable
  migration record (§6.3), the declaration + per-type property/constraint
  removal, and `GET /ontology` serving the moved schema version/counts/log.
- **Named tests:** `::hard_remove_with_instances_is_refused` (kept);
  `::hard_remove_with_zero_instances_drops_the_constraint_and_bumps_schema` (the
  native drop measured through `SHOW CONSTRAINTS` + a fresh duplicate write
  accepted afterwards); `::hard_remove_migration_record_is_durable` (the bumped
  format, the record and the drop survive a reopen; a second migration records
  `3 → 3` and stays readable — B1's label-scope record precedes it);
  `::a_migration_never_touches_the_reserved_seven`;
  `::a_format_beyond_this_build_is_data_inconsistency` (the range guard).
- **Does not change:** `route_bijection()` (28), the router, `ENGINE_ENDPOINTS`
  (11), the wire codes (22), `StoreError` (22), the reserved seven, the
  `GET /ontology` key set (no new key), the document CRUD path, the `versions`
  `op` vocabulary, or any existing golden. The one `src/` DDL statement literal
  is the migration's drop site (§5.4's sweep pins it to `src/relate/store.rs`).

### M2 — the rename migration (store-level, **no route**; landed 2026-12-14)

- **Contract:** §6.2/§6.3's rename path in
  `RelateStore::migrate_rename_ontology_type(entity, from, to)` — the caller
  supplies the add-new half (`to` + its properties/constraints), then one relate
  transaction: the refusal set (writes nothing), the old type's compiled `ont_*`
  drop first (M1's measured DDL), the in-place re-label of the annotation rows
  with materialized required defaults, the tombstone of `from`, the
  `registrySchemaVersion` bump (§6.1), the dated durable record (§6.3), and
  `GET /ontology` serving the tombstoned `from`, the untouched `to` and the
  record's version. The `moved` count is the move statement's own `count(v)`.
- **Named tests** (`tests/ontology_surface_conformance.rs`):
  `::rename_with_instances_moves_the_values`;
  `::rename_moves_the_compiled_constraint_to_the_new_type` (the old name leaves
  `SHOW CONSTRAINTS`, the new one rejects a duplicate, a raw write to the old
  label is accepted); `::rename_materializes_a_required_default`;
  `::rename_record_is_durable` (the bumped format, the record and the moved rows
  survive a reopen; a second rename records `3 → 3` after B1's label-scope
  record);
  `::rename_refuses_a_target_that_cannot_hold_the_instances`;
  `::rename_refuses_values_that_violate_the_new_constraint`;
  `::rename_refuses_a_target_identity_conflict` (the `409`);
  `::repeated_rename_is_a_no_op`; `::a_rename_never_touches_the_reserved_seven`.
- **Does not change:** `route_bijection()` (28), the live router (25),
  `ENGINE_ENDPOINTS` (11), the wire codes (22 on a branch without D-41),
  `StoreError` (22), the reserved seven, the `GET /ontology` key set, the
  document CRUD path, the `versions` `op` vocabulary, or any existing golden.
  The one `src/` DDL statement literal stays M1's drop site — M2 adds **no**
  second DDL site.

---

## 8. Risks and the tests that catch them

| # | Risk | Test that catches it |
| --- | --- | --- |
| R1 | **Reserved-set drift** — a kind/token/constraint/route/code changes while the registry's reserved list does not | `reserved_set_matches_the_tree` (O1): exact 4/9/7/22/22, token arrays, names; the boot assertion re-runs it |
| R2 | **Wire/golden breakage** — a built-in token or Document body moves | `builtin_kind_tokens_are_byte_identical` (O2) re-asserts V11/V16 (`tests/crud_wire_conformance.rs:487`, `:492`) and the node/edge tokens (`tests/relate_wire_paged.rs:254-260`) |
| R3 | **Unknown-kind silent coercion** — a hand-edited `n.kind="Person"` reads as `Content` | `custom_type_is_never_written_to_kind` (O3) and `boot_detects_orphaned_annotation_and_reads_degraded` (O5); the ontology path never uses `n.kind` |
| R4 | **Constraint conflict** — duplicate name, same-schema conflict, reserved name | `constraint_conflict_is_409`, `reserved_constraint_name_is_refused`, `reserved_seven_are_never_droppable` (O4) |
| R5 | **Migration/data loss** — a tombstone, hard remove or rename strands or loses instances | `tombstone_blocks_new_instances_keeps_reads`, `hard_remove_with_instances_is_refused`, `hard_remove_with_zero_instances_drops_the_constraint_and_bumps_schema`, `hard_remove_migration_record_is_durable`, `a_migration_never_touches_the_reserved_seven`, `a_format_beyond_this_build_is_data_inconsistency`, `annotation_survives_document_rewrite` (O3/O5/M1); `rename_with_instances_moves_the_values`, `rename_moves_the_compiled_constraint_to_the_new_type`, `rename_materializes_a_required_default`, `rename_record_is_durable`, `rename_refuses_a_target_that_cannot_hold_the_instances`, `rename_refuses_values_that_violate_the_new_constraint`, `rename_refuses_a_target_identity_conflict`, `repeated_rename_is_a_no_op`, `a_rename_never_touches_the_reserved_seven` (M2) |
| R6 | **Performance** — an added query on the document write path, or an N+1 typed read | `document_write_adds_no_registry_query` (O3, instrumented at the store seam: the rewrite path is unchanged) and `typed_read_is_page_bounded` (O3); wall-clock is **UNVERIFIED** (no cargo) |
| R7 | **Second-source drift** — an annotation's identity no longer exists | `every_annotation_identity_exists` + orphan listing in `GET /ontology` (O5) |
| R8 | **Concurrent declaration race** — two writers mint the same name | `concurrent_declarations_one_wins_one_409` (O2/O4), driven against a durable store |
| R9 | **Route-count regression** — a new row reorders a landed row | `route_bijection_appends_six_rows` + the positional guard (`tests/u4_cursor_paged_reads_conformance.rs:2445-2466`) and membership guard (`tests/gnosis_server_conformance.rs:366-391`) |
| R10 | **Status dishonesty** — `Ready` while the registry is invalid | `status_is_never_ready_on_an_invalid_registry` (O5) |

---

## 9. Open questions (genuinely user-decidable)

- **Q1 — custom type naming grammar and case.** Recommended: types match
  `^[A-Z][A-Za-z0-9]{0,63}$` and are case-sensitive; properties match
  `^[a-z][a-z0-9_]{0,62}$`; the annotation label is derived (`Ont_` + the type).
  The user must choose the grammar (it becomes immutable once data exists).
- **Q2 — global vs per-wiki ontology.** Recommended: **global per engine store**
  (one registry, like the 7 constraints), because types are schema, not content.
  Per-wiki would require a scope key on every declaration and a second version
  axis. The user decides.
- **Q3 — property scoping.** Recommended: **per-type** only; a "global property"
  (declared for all types) is deferred, and a type with no properties is legal.
  The user decides whether a global layer is needed in v1.
- **Q4 — deletion policy.** Recommended: tombstone-first, hard remove only after
  zero instances, as a breaking migration. The user decides whether a hard
  remove-with-cascade should exist at all.
- **Q5 — `authorship` on declarations.** `caller` is required (CRUD/A2
  precedent); the A1 `authorship` argument is **optional** in v1. The user
  decides whether ontology declarations must carry the A1 `{source, authority}`
  provenance and the equality guard (which would expand A1's scope).
- **Q6 — custom types in the existing filters.** Recommended: **no** in v1
  (it would move `filters.nodeKind`/`edgeType`'s closed grammar and U4's item
  shape); typed reads use `GET /ontology/instances`. The user decides whether the
  filters must accept custom names now.

---

## 10. Gate-1 verdict

**`APPROVE-WITH-CONDITIONS`.** Option C is the only representation that keeps the
reserved set byte-identical while making custom types, properties and constraints
first-class. The surface is six appended routes, one additive status key, and a
registry whose reserved list is data.

**Conditions (all owed by the units named):**

- **C-1 (O1).** The reservation is a **test**, not prose: `reserved_set_matches_the_tree`
  must enumerate the 4 node kinds, 9 edge kinds, the Node/Edge field set, the 7
  constraint names, the 22 routes and the 22 wire codes from the tree, before any
  declaration route lands.
- **C-2 (all).** No unit changes a reserved entry. No `NodeKind`/`EdgeKind`
  variant, `Node`/`Edge` field, init-time constraint, route row 1-22, `StoreError`
  variant or §11 row moves. A removal/rename is a separate breaking migration.
- **C-3 (O1/O2).** The custom-type carrier is an **annotation**, never `n.kind` or
  `e.kind`; `custom_type_is_never_written_to_kind` is green before O3.
- **C-4 (O3).** The document rewrite path is **not modified**; the annotation must
  survive `updateDocument` by construction, and the survival test is green before
  any instance write is declared usable.
- **C-5 (O4).** Per-type constraints compile to **label-scoped** relate
  constraints under the `ont_` prefix; the 7 init-time constraints stay exactly 7,
  and no drop route exists.
- **C-6 (O5).** The status key is **one** additive camelCase key; it lands with
  the three V-8 literals, the `health_report_shape_frozen` key set and the three
  live key-set assertions in the same unit; the fixed `lastError` literal set
  grows from two to three; `EngineStatus` and `EngineSubsystems` are untouched;
  `valid:false` never reads `Ready`.
- **C-7 (O6).** Route growth is `22 → 28` appended; the count-site census is
  re-derived in the same unit; `ENGINE_ENDPOINTS` stays 11; the six handler names
  are pairwise distinct.
- **C-8 (all).** No new dependency: relate's `db.ontology.*` / ontology crate is
  **not** adopted; only `CREATE CONSTRAINT` through the existing engine is used.
- **C-9 (supervisor).** The canonical `docs/specs/gnosis.md` amendment (an
  additive §4.2.10 for this surface) is an **upstream ask** via `docs/HANDOFF.md`;
  this repo does not edit the canonical file. The engine-side contract is this
  record.

**No unit's code is authorized by this pass.** The next action is the spec gate's
reviewer loop (validity ∥ critique → architecture → change-analysis) against this
file; only then may the user authorize O1.

---

## 11. What was not measured (UNVERIFIED), and provenance

- **No `cargo` was run** (the rules forbid it): all wall-clock/performance claims
  are UNVERIFIED; the query-count budgets in §8 are design obligations, not
  measurements.
- **Relate identifier interpolation** for dynamic labels/property names was read
  (`relate/relate/relate-executor/src/exec/catalog_schema.rs:84-240`,
  `:exec/props.rs:71-108`), not executed; the validated-grammar rule is the
  mitigation, and O4 must prove it with adversarial names.
- **The shell's consumption** of `GET /ontology` / `GET /ontology/instances` is
  cross-repo and **UNVERIFIED** from this role.
- **The exact cost of the annotation join** on a large store is UNVERIFIED.
- Files read for behaviour claims: `docs/specs/gnosis.md` (§4.1/§4.2/§4.2.8/§6),
  `docs/specs/engine-wire-contract.md` (§4, §9.1, §11, §12, §14.4, §16.1),
  `docs/specs/a2-override-routes-spec.md` (§2-§7, §13),
  `docs/specs/relate-cutover-spec.md` (§18, §21, §24.1, §25.3),
  `docs/specs/p2-gnosis-server.md` (§5.2 amendment rule, §9.5),
  `docs/specs/engine-transport-auth-spec.md` (§2, §4, §14),
  `docs/specs/u4-cursor-paged-reads.md` (page shapes),
  `src/store/mod.rs`, `src/relate/mod.rs`, `src/relate/store.rs`,
  `src/bin/gnosis_server.rs`, `src/server.rs`, `src/wire/*.rs`,
  the vendored `relate/relate/relate-model`, `-executor` (catalog/props),
  `-ontology` (model) and `-executor/src/exec/procedures/ontology.rs`, and the
  named tests.

## 9.1 Decisions (2026-12-11) — Q1–Q6 resolved

The user accepted all six recommendations; they are now the contract:

| Q | Decision (in force) |
|---|---|
| Q1 | Types match `^[A-Z][A-Za-z0-9]{0,63}$`, case-sensitive; properties match `^[a-z][a-z0-9_]{0,62}$`; the annotation label derives from the `(entity, type)` pair — `Ont_<entity>_<type>` with the internal entity token `node`/`rel` (B1) — and the wire entity token stays `node`/`relationship`. Immutable once data exists. |
| Q2 | **One global registry per engine store** (schema, not content); no per-wiki scope key, no second version axis. **SUPERSEDED 2026-12-24 by `ONTOLOGY-WIKI-SCOPED` stage 1** — the registry is per wiki (`:Meta{name:'ontology_registry_wiki', wiki_id}`) and the store-level record keeps only the format and the migration log; see `docs/specs/ontology-wiki-scoped-review.md` and `engine-wire-contract.md` §14.16. |
| Q3 | **Per-type properties only**; a type with no properties is legal; a global property layer is deferred. |
| Q4 | **Tombstone-first** deletion; a hard remove is a separate breaking migration and only after zero instances. |
| Q5 | `caller` is required; the A1 `{source, authority}` provenance is **optional** in v1 (no equality guard). |
| Q6 | Custom types are **not** added to the `filters` grammar in v1; typed reads use `GET /ontology/instances`. |

The gate-1 verdict stands (`APPROVE-WITH-CONDITIONS`); conditions C-1…C-9 are the
units' acceptance criteria, and **O1 is the first unit**. No unit's code is yet
authorized by this record.

---

## 12. O6 close-out — the ontology program's final state (2026-12-11)

**Status: LANDED AND CLOSED.** The six units ran in order on branches cut
`ontology/o1` … `ontology/o6` (nothing pushed; `main` untouched). Every gate for
each unit passed in its own pass; O6 is the conformance-and-close-out pass.

| Unit | Commit | What landed |
| --- | --- | --- |
| **O1** | `6727473` | the registry (metadata declarations + `registrySchemaVersion`), the reserved-set data table, boot load/validation, `GET /ontology` (§3.1 row 23); tests `reserved_set_matches_the_tree`, `ontology_read_empty_registry_is_version_zero`, `ontology_read_lists_every_reserved_builtin`, `registry_survives_reopen` |
| **O2** | `a02f31d` | the custom node/relationship types + `POST /ontology/types` (row 24); reserved-name refusal, content-hash idempotency, 409 conflicts, the byte-identical builtin tokens (§3.1/§3.4/§3.5) |
| **O3** | `a697598` | the §4 value-type set, per-type properties + `POST /ontology/properties` (row 25), the instance read/write rows (27/28), required/default semantics, write-time validation, read projection, rewrite survival, orphan detection |
| **O4** | `a9bd785` | `unique`/`exists`/`key` constraints + `POST /ontology/constraints` (row 26), label-scoped `ont_<type>_<property>_<kind>` compilation, `IF NOT EXISTS` idempotency, 409 conflicts, the reserved seven untouchable, no drop route (§5). **AMENDED 2026-12-17 (A1):** the compiled name is now **entity-scoped** (`ont_<entity>_<type>_<property>_<kind>`), closing the node/relationship same-name collision M2 found; see §5.3's A1 amendment and §12.3. |
| **O5** | `dc2efda` | `ontologyVersion` + the bounded version log, tombstone vs hard remove, the §6.4 boot validation, the additive `ontology` status key, the Degraded-on-invalid rule, and the V-8/live-key-set golden moves (§6) |
| **O6** | this commit (`O6:`) | the route bijection/goldens/census close-out, the consumer appendix (§3.7), the C-9 upstream ask, the tracker/DONE rows and this close-out |

**What the program landed, in terms.** A **global, engine-owned registry** (Q2)
of custom node/relationship types, per-type properties (Q3) and per-type
`unique`/`exists`/`key` constraints (Q1/Q4/Q5), stored as **annotations keyed by
graph identity** rather than as `Node`/`Edge` fields — so `NodeKind`/`EdgeKind`
(the 4/9 `Copy` enums), the `Node`/`Edge` field sets, the document body bytes,
`ENGINE_ENDPOINTS` (11), the 22 wire codes and the seven init-time constraints
never moved (C-2/C-3/C-8). Six routes were **appended** to `route_bijection()`
(**22 → 28**), the live `router()` carries **25** registrations, and one additive
camelCase `ontology` key joined `HealthReport` (§6.5, C-6). The reserved set is a
**test**, not prose (`reserved_set_matches_the_tree`), and the six handlers are
pairwise distinct (C-7).

**Totals at close-out** (7 GiB box: `CARGO_BUILD_JOBS=2`, `--test-threads=1`):
**full suite 928 passed / 0 failed / 1 ignored** (the O5 total **922** plus O6's
six named tests; O6 is tests + docs only and changes no `src/` byte), the moved
targets **302 / 0 / 1**; `cargo build`, `cargo fmt --check` and
`cargo clippy --all-targets` clean. The six closed sets are asserted unmoved:
`route_bijection()` 28, `ENGINE_ENDPOINTS` 11, the wire-code table 22,
`StoreError` 22, the seven init-time constraints, and the six route handlers.
**One census moved with the close-out, by design:** the `P-TP-9` probe's
surviving-set count-site census moved **`9 = 3 + 6` → `11 = 4 + 7`** for the two
new count sites the close-out test adds (`p_im_3_count_census_reconciled`); the
probe reddened on the addition rather than passing silently, and the move is
recorded in `a2-override-routes-spec.md` §4.1's O6 call-out.

**Residuals, stated rather than hidden.**

1. ~~**The Q4 hard-remove migration is a separate unit.**~~ **CLOSED by M1
   (2026-12-13, branch `ontology/migration`).** `hard_remove_ontology_type` now
   performs the full §6.3 sequence with **zero instances**: it refuses with
   instances (unchanged), drops each compiled `ont_*` constraint **first**
   (`DROP CONSTRAINT <name> IF EXISTS`, measured: name-addressed, no empty-label
   requirement, transactional, backing index dropped with it, and *not*
   graph-type-dependent for our constraints), bumps `registrySchemaVersion`
   to this build's format (`1/2 → 3`; a store already at 3 records `3 → 3`),
   appends the dated durable migration record (removed declaration,
   properties, constraint declarations, per-constraint `dropped`/`inert` fate),
   and removes the declaration + its per-type entries. `GET /ontology` serves the
   new `registrySchemaVersion`, counts and `op:"tombstone"` log entry; there is
   still **no drop route** — the store-level method is the documented operator
   path. **The fallback is stated, not hidden:** a relate *policy* refusal (a
   graph-type-dependent constraint, or a build without the DDL) records the
   constraint as `inert` and leaves it in the schema — never a claimed drop; any
   other fault rolls the migration back. On this vendored relate the drop
   succeeds (`Dropped` is the observed outcome). The **data move a rename
   implies** remains out of scope (a rename is still add + tombstone + migrate).
2. **The canonical `gnosis.md` amendment is an upstream ask (C-9).** This repo does
   not edit the canonical file. The ask — an additive §4.2.10 for the ontology
   surface — is filed in `docs/HANDOFF.md`; the engine-side contract is **this
   record**. M1 adds no canonical obligation beyond §4.2.10's existing
   "hard remove only after zero instances and as a separate breaking migration",
   which the §6.3 amendment now describes concretely (a store-level operator path,
   no route).
3. **The ontology is global (Q2), so `GET /ontology` is the read surface.** No
   `/changes` frame is emitted for a declaration (the change feed's `kind`
   vocabulary is reserved and the ontology is not wiki-scoped); a consumer polls
   `GET /ontology`, exactly as it polls the status route (§3.4). The migration
   log is likewise polled nowhere — it is an operator record, not a wire surface.
4. **No typed read through `GET /documents/:id`, and no custom token in the
   `filters` grammar (Q6).** Typed reads use `GET /ontology/instances`.
5. **`authorship` is optional on declarations (Q5).** `caller` is required; the A1
   `{source, authority}` provenance and its equality guard are not part of v1.

### 12.1 M1 — the hard-remove migration surface (2026-12-13)

| Gate | Result |
| --- | --- |
| **Contract** | §6.1 (the format range), §6.3 (the sequence, the record shape, the measured DDL), §5.4 (no route; one drop site), this §12.1 |
| **Named tests** | `hard_remove_with_instances_is_refused` (kept) · `hard_remove_with_zero_instances_drops_the_constraint_and_bumps_schema` · `hard_remove_migration_record_is_durable` · `a_migration_never_touches_the_reserved_seven` · `a_format_beyond_this_build_is_data_inconsistency` |
| **Measured DDL** | `DROP CONSTRAINT <name> [IF EXISTS]` exists and works on the vendored relate: name-addressed, no empty-label gate, transactional (a rollback restores it), backing index dropped with it, `if_exists` no-op, `ConstraintNotFound` without it; refused only for a graph-type-**derived** constraint (`DependentConstraintManagedIndividually`), which ours never are. `SHOW CONSTRAINTS` (9 columns) is the assertion surface. |
| **Fallback** | relate policy refusal → the constraint stays **inert**, recorded `outcome:"inert"` + relate's text in `detail`; any other fault rolls back. Not the observed path on this relate. |
| **Wire** | no route, no `GET /ontology` key, no wire code, no `StoreError` variant; `route_bijection()` 28, `ENGINE_ENDPOINTS` 11, wire codes 22, `StoreError` 22 all unmoved |
| **Totals** | full suite **933 → 937 / 0 / 1** (+4 M1 tests); moved targets **303 / 0 / 1** (unchanged by M1; the 302 in the O6 row is the pre-U14 figure — U14's witness moved it 302 → 303, `docs/specs/relate-cutover-spec.md` §25); `cargo build`, `cargo fmt --check`, `cargo clippy --all-targets` clean |

**Archival.** Nothing moves. This spec, the six O-unit commits and the M1 commit
remain the program's record; `archive/` is gitignored and holds no ontology
artifact. The branch `ontology/o6` carries the close-out commit and
`ontology/migration` carries M1.

### 12.2 M2 — the rename migration (2026-12-14)

| Gate | Result |
| --- | --- |
| **Contract** | §6.1 (one format, two typed record kinds), §6.3 (the rename path, its refusal set, the drop→move→tombstone→bump→record order, the record shape), §5.4 (no route), this §12.2 |
| **Surface** | `RelateStore::migrate_rename_ontology_type(entity, from, to)` — store-level, **no wire route**, the caller supplies the add-new half (`to` + its properties/constraints) |
| **Named tests** (9, `tests/ontology_surface_conformance.rs`) | `rename_with_instances_moves_the_values` (values + identity read under `to`, `from` reads 0, a document rewrite leaves the moved annotation intact) · `rename_moves_the_compiled_constraint_to_the_new_type` (measured: the old name leaves `SHOW CONSTRAINTS`, the new one rejects a duplicate, a raw write to the old label is accepted) · `rename_materializes_a_required_default` · `rename_record_is_durable` (bumped format, record and rows survive a reopen; a second rename records `3 → 3` after B1's label-scope record) · `rename_refuses_a_target_that_cannot_hold_the_instances` (absent type, undeclared column, incompatible value type, unsatisfiable required property, self-rename, reserved target — each names the offender and writes nothing) · `rename_refuses_values_that_violate_the_new_constraint` · `rename_refuses_a_target_identity_conflict` (the `409`) · `repeated_rename_is_a_no_op` (no double move, no bump, no second record; a foreign tombstone is a `400`) · `a_rename_never_touches_the_reserved_seven` (seven byte-identical; every reserved name refused as a target; no rename route) |
| **Measured, not recorded-only** | the relabel is real (a read under `to` shows the moved values/identities and `from` reads 0; a document rewrite does not disturb it); the old type's compiled constraint is **gone from `SHOW CONSTRAINTS`** and the new type's rejects a duplicate; the `moved` count is the statement's own `count(v)`; the record survives a close/reopen byte-identically |
| **Order** | refusals (writes nothing) → **drop `from`'s compiled `ont_*` constraints** → **move** (one `SET`/`REMOVE` statement, required defaults materialized in it) → **tombstone `from`** (one version bump, its constraint declarations leave the registry) → **format bump** (`1→2`/`2→2`) → **dated record**; all inside one relate transaction, so a fault rolls back the drop and the data move together |
| **Record** | `{kind:"rename", at, version, schemaVersionFrom, schemaVersionTo, renamed:{from, to, moved, nativeConstraints:[{name, outcome:"dropped"\|"inert", detail}]}}` in `m.migrations`, read by `ontology_migrations()`; the `removed` payload is absent on a rename and `renamed` is absent on a hard remove, so a record claims exactly the change it made |
| **Wire** | no route, no `GET /ontology` key, no wire code, no `StoreError` variant: `route_bijection()` **28**, live router **25**, `ENGINE_ENDPOINTS` **11**, wire codes **22** (this branch does not carry D-41's 23rd), `StoreError` **22**, the reserved seven and the `versions` `op` vocabulary all unmoved |
| **Totals** | full suite **937 → 946 / 0 / 1** (+9 M2 tests); moved targets **303 / 0 / 1** (unchanged); `cargo build`, `cargo fmt --check`, `cargo clippy --all-targets` clean |
| **Residuals** | a conflicting target identity is a `409`, never a merge (the model holds one annotation per identity); `from`'s property declarations stay as tombstoned metadata (its constraint declarations do not — the record keeps those); there is still **no wire route** for a rename (§5.4), so the operator path is the store method, and no `/changes` frame is emitted (the ontology is global, Q2) |


### 12.3 A1 — the entity-scoped constraint name (2026-12-17)

| Gate | Result |
| --- | --- |
| **Contract** | §5.3's A1 amendment (the grammar, the schema-addressed native catalog, the legacy reconciliation), §5.4 (the one measured DDL drop site), this §12.3 |
| **Gap closed** | The compiled name was type-name-scoped (`ont_<type>_<property>_<kind>`), so a node type and a relationship type sharing a name and a property collided on one name and the second declaration was a `409`. M2 found it while landing the rename migration. A1 makes the name entity-scoped. |
| **Surface** | `constraint_name(entity, type, property, kind)` and `compile_constraint_cypher(entity, …)` now take the entity; `OntologyEntity::constraint_token()` is the fixed compiled token (`node` / `rel`, distinct from the unchanged wire token `node` / `relationship`). The registry declaration and its `add` version entry carry `ont_<entity>_<type>_<property>_<kind>`; `Person.email.unique` is `ont_node_person_email_unique` / `ont_rel_person_email_unique`. |
| **Legacy handling** | Inside the declaration's transaction, a legacy type-scoped name that is actually present in `SHOW CONSTRAINTS` is dropped through the one M1-measured `DROP CONSTRAINT … IF EXISTS` site, the schema is recreated under an entity-scoped name (the existing owner's own name where one owns the legacy name, otherwise the new declaration's), and the owning registry declaration's `name` is reconciled. A relate policy refusal to drop is an honest `409`, never a silent skip. The enforced rule is unchanged, so no `registrySchemaVersion` bump and no migration record is written; the declaration's `add` entry records the new name. A fresh store emits no legacy name. A same-natural-key redeclaration of a legacy declaration remains the read-only no-op (the collision only arises when the entity-scoped declaration is actually made). |
| **Named tests** | `node_and_relationship_same_name_unique_constraints_coexist` (two declarations, distinct entity-scoped registry names, both entity kinds' duplicates refused) · `node_and_relationship_same_name_exists_constraints_coexist` · `node_and_relationship_same_name_key_constraints_coexist` · `legacy_type_scoped_constraint_is_reconciled_on_declaration` (legacy native name gone, entity-scoped name present and enforcing, both registry names reconciled). The reachable same-name conflict is re-pinned on the same-entity case collision (`Person` / `PERSON`) in `constraint_conflict_is_409` and `constraint_conflict_renders_conflict_code`. |
| **Wire** | no route, no wire code, no `StoreError` variant, no `ENGINE_ENDPOINTS` entry, no reserved-seven change: `route_bijection()` **28**, live router **25**, `ENGINE_ENDPOINTS` **11**, wire codes **22**, `StoreError` **22**. Only the served/declared `name` value changes, by the contract above. |
| **Totals** | full suite **998 → 1002 / 0 / 3** (+4 A1 tests; the conflict tests are assertion-retargeted, not added); moved targets **304 / 0 / 1** (unchanged — `tests/ontology_surface_conformance.rs` is not a moved target); `cargo build`, `cargo fmt --check`, `cargo clippy --all-targets` clean |
| **Residuals** | **CLOSED by B1 (2026-12-18).** A1's residual — both entity kinds sharing the `Ont_<type>` label, so two entity-scoped declarations were served by one schema-equivalent native constraint and an owner hard-remove/rename dropped the survivor's backstop — is gone: the label is `Ont_<entity>_<type>`, each entity has its own native constraint, and the open-time label-scope migration moves a pre-B1 store (§6.3). The M1 over-refusal and M2 survivor loss are asserted closed in `node_only_unique_does_not_govern_relationship_instances` and the two `*_keeps_the_relationship_backstop_enforced` tests. |
