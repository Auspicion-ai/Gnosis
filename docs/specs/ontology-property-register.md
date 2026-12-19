# Ontology surface — Typed Property Register (PBT gate, `R8b`)

- **Unit:** A2 `R8b` — the ontology half of the property layer. **Surface:**
  `GET /ontology`, `POST /ontology/types|properties|constraints`, the two instance
  routes, and the store methods the six handlers call
  (`src/relate/store.rs`: `declare_ontology_*`, `assign_ontology_instance`,
  `list_ontology_instances`, `tombstone_ontology_type`,
  `hard_remove_ontology_type`, `ontology_registry`, `ontology_status`,
  `ontology_integrity`), plus the pure codecs in `src/ontology.rs`.
- **Authority:** `docs/specs/ontology-facts-adversarial-report.md` **§3.2 items
  1–16** (the ontology half of the 33 candidate invariants), §2 H1/H2/M1/M2/L5/L6,
  §6's decisions; the contract is `docs/specs/ontology-surface-spec.md` §1–§6,
  §9.1, §12 as amended by `docs/specs/ontology-facts-adversarial-report.md` §6;
  the read/write codecs are `src/wire/ontology.rs`.
- **Executed layer:** `tests/props_ontology.rs` (PBT-gate artifact #2).
- **Date:** 2026-12-18. **Role:** TestWriter (PBT). **Status:** artifact #1 — the
  typed property register; every row is tagged against the **current tree**
  (`feat/a2-pbt` at `bd86bb2` + this pass). The executed layer reports each row
  **held** or **broken**; a broken row is a finding recorded in
  `docs/specs/ontology-facts-adversarial-report.md` §5/§6, never a weakened test.
  **EXECUTED (2026-12-18): all 8 rows HELD** — see §"Executed status" below.

## PBT-gate note

Deterministic pinned seed (`BASE_SEED = 0x0A17_0A17_0A17_5EED`), one
`#[tokio::test]` per row, ≤ 100 generated cases per row, **Σ caps = 400 ≤ 400**,
stop-after-5 (≤ 5 retained counterexamples per row), and each row reports
`held`/`broken` together with its `Strategy-id`. Every invariant is
universally-quantified and black-box observable through the public store/wire
surface (no `src/` internals, no private accessor). The **explicit legs** (the
256-entry log truncation, the pre-A1 legacy durable fixture, the
declaration × instance-write race, and the census cells) are separate
deterministic `#[test]`s — they are **not** charged to the generated-case budget
and are labelled as such in the layer.

Authoring rule: `Property-id = P-<CLASS>-<N>`, `CLASS ∈ {IM, SM, TP}`, ≤ 8 rows.
Row ids are drawn from the suite-wide sequence (the highest landed ids are
`P-IM-54`, `P-SM-16`, `P-TP-14`), so no id in this register collides with a
register already in `docs/specs/`. No fail-state rows, no gap/parked rows.

| Property-id | Class | Invariant | Strategy-id | Observable-as-property | Cap |
|---|---|---|---|---|---|
| `P-IM-55` | IM | **Registry-read totality and honesty.** ∀ store state reached by accepted declarations only: the served body has **exactly** the §3.1 key set (`version`, `registrySchemaVersion`, `valid`, `errors`, `builtins`, `nodeTypes`, `relationshipTypes`, `properties`, `constraints`, `counts`, `versions`); `builtins` is the reserved projection verbatim (4 node kinds · 9 edge kinds · 7 init constraints); `counts` is the **custom** census and excludes the seven built-ins; `registrySchemaVersion ∈ 1..=3`; `version` is non-decreasing, moves by exactly one per **applied** declaration, and never moves on a read or a no-op; the version log is ≤ `MAX_VERSION_ENTRIES` (256), every entry's `op ∈ {add, tombstone}`, every entry names its declaration (`entity` plus a non-empty `name`, and `type` for property/constraint entries), and the log's retained `version` values are strictly increasing. **[GREEN]** | `ont_registry_read` | ∀ step in a generated declaration stream: `serde_json::to_value(store.ontology_registry())` ⇒ key set equal to the 11-key set; `builtins == OntologyBuiltins::reserved()`; `counts == (nodeTypes, relationshipTypes, properties, constraints)` recomputed from the accepted declarations; `version` equals the applied-count (0-based); `versions.len() <= 256` and every entry's `op`/`entity`/`name`/`version` satisfies the above; a bare read leaves `version` and `versions` unchanged. | 60 |
| `P-SM-17` | SM | **Declaration identity is content-addressed and atomic.** ∀ declaration attempts: same natural key + same content ⇒ `Unchanged` (a no-op: **no** token, no version bump, no log entry, no native DDL); same natural key + **different** content ⇒ `Err(ConflictError)`; an accepted new declaration ⇒ `Applied` with a decimal token that strictly advances, a `version` +1, exactly one appended `add` entry, and the native constraint compiled under the entity-scoped name; **every refusal (grammar, reserved, unknown type, unknown property, list under a constraint, conflicting redefinition) writes no registry byte, no native schema and no version** — the whole served body and the `SHOW CONSTRAINTS` name set are byte-equal to the pre-attempt snapshot. **[GREEN]** | `ont_declaration_identity` | ∀ attempt: on `Unchanged` the full `GET /ontology` body (all 11 keys incl. `versions`) deep-equals the pre-attempt body and no token exists; on `Err` the same body deep-equals the pre-attempt body **and** the native constraint-name list is unchanged; on `Applied` the token `> previous token`, `version == previous + 1`, `versions.len() == previous + 1` (below the cap), and the declaration appears once in its entity array. | 50 |
| `P-IM-56` | IM | **Name grammar and the reserved set are total, and a refusal writes nothing.** ∀ candidate type name `s`: the declaration is accepted **iff** `validate_type_name(s).is_ok() && !is_reserved_type_name(s)`; a refused name writes no registry byte, no native schema and no version. The reserved seven (`wiki_id`, `doc_id`, `node_key`, `community_id`, `alias_key`, `canonical_key`, `fact_uid`) are never drop targets and are never counted as custom entries; there is **no** drop/rename route (no `route_bijection()` row is a `DELETE` on an ontology path, and every ontology path is one of the six declared routes). **[GREEN]** | `ont_name_grammar` | ∀ `s ∈` the boundary corpus (ASCII start/case/length 1/63/64/65, empty, leading/trailing space, `_`, unicode, the 13 reserved kind tokens, the `Ont_` annotation-label prefix, valid names): `declare_ontology_type(Node, s)` is `Ok(Applied)` iff the predicate pair holds, else `Err`; every `Err` leaves `GET /ontology` deep-equal; `builtins.constraints` equals the seven and `counts.constraints` never counts them; a constraint declared on a reserved property is refused. | 60 |
| `P-IM-57` | IM | **Value typing is total and a refusal writes nothing.** The eight §4.1 value types round-trip verbatim (write → page read); an ill shape (nested list, mixed list, list null, **supplied null**, wrong scalar, wrong bool token) is `Err(ValidationError)` and writes no annotation and no token; `list<float>` accepts an integer element while `list<int>` refuses a float element; a declaration whose default does not type-check is refused; a `required:true` property is satisfied by its typed default and refused when neither supplied nor defaulted; and an **absent optional property reads `null`** on the page while remaining absent from the stored row (the §4.3 "no null-vs-absent ambiguity"). **[GREEN]** | `ont_value_types` | ∀ generated `(declared type, identity, supplied map, expectation)`: a valid write returns a token and the read-back JSON value equals the supplied value exactly; every ill write returns `Err` with the annotation count and the version unchanged; `list<float>`+`3` reads `[3.0]`; `list<int>`+`3.5` refuses; a `required` property with no supply refuses; the page projects every declared key, `null` when unsupplied. | 55 |
| `P-IM-58` | IM | **Identity and instance-read totality.** A node identity is `(documentId,nodeId)`; a relationship identity is the canonical six-term `edgeKey`; an identity whose entity disagrees with the request is refused; an unknown node/target edge is refused; an `edgeKey` with a wrong term count or an unknown kind token is refused (`validation_error`, never an engine error). The instance read is total: `{items,total,page,pageSize}`, every declared property key is projected (`null` when absent), the page walks losslessly, `page >= 1` and `1 <= pageSize <= 100` are enforced, and a page at the `u64` boundary answers the **empty page with the true total** (never a 502/overflow). **[GREEN]** | `ont_identity_read` | ∀ identity in the generated corpus: `assign_ontology_instance` is `Ok` for a resolving identity of the matching entity and `Err(ValidationError)` for a mismatch, an unknown node/edge, or a non-resolving relationship; `parse_edge_key_wire` refuses 5/7-term arrays and unknown kind tokens; ∀ pages over a seeded instance set: the folded `items` are pairwise distinct and equal the total, every item's `properties` key set equals the union of the type's declared names, and `list_ontology_instances(t, u64::MAX, 100, …)` returns `(items=[], true total)`. | 45 |
| `P-SM-18` | SM | **Annotation lifecycle cascade and status faithfulness.** An annotation survives a rewrite **iff** its identity survives; a vanished node/edge identity is pruned (no orphan left behind) and the status revalidates immediately — `valid` is `true` right after the rewrite and the store never reads `Degraded` for a correctly pruned identity; a `delete_document` removes every annotation whose identity lived in it. The status projection is exactly `{version, valid, counts}`, equals the registry's own summary (never an invented count/version), and whenever `valid:false` it carries the fixed errors and the engine status is `Degraded`. **[GREEN]** | `ont_lifecycle_cascade` | ∀ rewrite dropping a random subset of a document's annotated nodes: the read returns exactly the surviving identities, `total` equals that count, `ontology_integrity().orphans` is empty, `GET /ontology` is `valid:true`, and `version` is unmoved; after `delete_document` the type's total is 0 and the status still `valid:true`; `ontology_status()`'s key set is `{version,valid,counts}` and equals the body's triple; a hand-edited orphan (out-of-band node delete + a committed mutation) reads `valid:false`, `orphans` non-empty and status `Degraded` with the fixed sentence. | 45 |
| `P-IM-59` | IM | **Constraint semantics agree with the declaration gate and the native backstop.** `unique`/`exists`/`key` are scalar-only (a `list<…>` property under any of the three is refused); `exists` may apply to a list; declaration-time validation covers **existing** instances (a `required:true` declaration with no default over existing rows is refused with the identities and no version bump; a supplied typed default is materialized on those rows in the declaration transaction; a `unique` declaration over duplicate stored values is refused); and the native compiled constraint is the entity-scoped `Ont_node_/Ont_rel_` form that the deterministic 400 duplicates. A1's entity scoping holds: the same type name under both entities compiles two distinct native names and neither entity's declaration blocks the other; a same-entity same-name redeclaration with different content is `409`. **[GREEN]** | `ont_constraint_semantics` | ∀ `(kind, value_type, seeded rows)` case: a list-property constraint is `Err` and writes nothing; a `required`+no-default declaration over existing rows is `Err` naming the rows and leaves `version`/native names unchanged; `required`+typed default succeeds and the page shows the default on every pre-existing row; a duplicate-value `unique` declaration is refused; the compiled native name list contains `constraint_name(entity, type, prop, kind)` exactly once; node+rel same-name declarations yield two distinct native names and two independent instance sets. | 45 |
| `P-TP-15` | TP | **Tombstone and hard-remove are idempotent, recorded and format-honest.** A tombstoned type refuses **new** instances but keeps reads and the status; a hard remove with instances is refused and writes nothing; after the instances are gone the hard remove drops the declaration, lands the format at this build's format (`3 → 3` on a store this build created — **R9, 2026-12-18**; it read `1 → 2`/`2 → 2` before R9, when a fresh store was born at 1 — and `1/2 → 3` on a legacy store), appends one durable record per removal kind, and a repeated hard remove is a no-op; the served `GET /ontology` shows the moved `registrySchemaVersion`, the reduced counts and the retained log, across a durable reopen. **[GREEN]** | `ont_migration_format` | ∀ type with 0..n instances: tombstone ⇒ a new instance write is `Err` while the page read returns the existing rows and `valid` stays `true`; hard remove with instances ⇒ `Err` and the body is deep-equal; after deleting the instances the hard remove is `Ok`, `counts` drops by one, `registrySchemaVersion` is this build's format (`REGISTRY_SCHEMA_VERSION_MIGRATED`, 3 — **R9**: the row read `is 2` when a fresh store was born at 1), `ontology_migrations()` grew by one record for the removal kind, and a second hard remove is `Ok` with an unmoved format/count; a durable reopen serves the same triple. | 40 |

**Class tally:** IM ×5, SM ×2, TP ×1 = **8 rows ≤ 8** ✔.
**Cap arithmetic:** `60 + 50 + 60 + 55 + 45 + 45 + 45 + 40 = 400 ≤ 400` ✔, every
cap ≤ 100 ✔.

---

## Executed status (2026-12-18, `tests/props_ontology.rs`)

Pinned seed `0x0A17_0A17_0A17_5EED`; one `#[test]` per row; stop-after-5; the
counts below are the rows' own printed `generated cases` lines.

| Row | Strategy-id | Cap | Executed | Status |
| --- | --- | --- | --- | --- |
| `P-IM-55` | `ont_registry_read` | 60 | 60 | **HELD** |
| `P-SM-17` | `ont_declaration_identity` | 50 | 50 | **HELD** |
| `P-IM-56` | `ont_name_grammar` | 60 | 51 | **HELD** |
| `P-IM-57` | `ont_value_types` | 55 | 55 | **HELD** |
| `P-IM-58` | `ont_identity_read` | 45 | 45 | **HELD** |
| `P-SM-18` | `ont_lifecycle_cascade` | 45 | 45 | **HELD** |
| `P-IM-59` | `ont_constraint_semantics` | 45 | 45 | **HELD** |
| `P-TP-15` | `ont_migration_format` | 40 | 40 | **HELD** |

Executed total **391 / Σ caps 400** (the shortfall is `P-IM-56`'s finite corpus,
not a skipped case). Explicit legs, all green:
`p_ont_im55_leg_version_log_truncation` (260 declarations ⇒ 256 served
entries, window `T5..T260`), `p_ont_im56_leg_census_and_kind_sets`,
`p_ont_sm17_leg_declaration_instance_race` (20 rounds), `p_ont_im59_leg_pre_a1_durable_reconciliation`
(the hand-built format-1 durable fixture: served name reconciled, legacy native
dropped, scoped recreated, `1 -> 3` format move, `labelScope` record, and the
second open idempotent), `p_ont_sm18_leg_invalid_registry_degrades`.

---

## Generator-coverage note (per row — boundary + adversarial shapes)

- **`P-IM-55 — ont_registry_read.`** Seeded skeleton (`Person` with two typed
  properties, `Knows` relationship type) then a generated stream of accepted
  declarations over unique names, interspersed with identical re-declarations
  (the `Unchanged` no-op) and bare reads. Boundary: the **empty** registry
  (11-key body, version 0, zero counts); exactly one declaration; a read before
  any write. Adversarial: a no-op between two applied declarations must not add
  a log entry; a read between two applied declarations must not move the version.
  **Explicit leg (separate `#[test]`, not budgeted):** 260 accepted declarations
  ⇒ `versions.len() == 256` (the truncation retains the **most recent** window,
  the last entry is the 260th, the 5th-newest is absent) and the version number
  is 260.
- **`P-SM-17 — ont_declaration_identity.`** The attempt menu is generated from
  four families: fresh declarations (expect `Applied`), identical repeats
  (`Unchanged`), a property redeclared with a different `valueType`/`required`
  (expect `409 ConflictError`), and refused declarations (unknown type, unknown
  property, list under `unique`, grammar/reserved names). Boundary: the first
  token after open; the token exactly one after a previous token (strict
  advance); a conflict as the **very first** attempt. Adversarial: a conflict
  must not consume a version; a refused declaration between two applied ones
  must leave the log gap-free (`version == applied_count`); a native constraint
  must not be recompiled by a no-op (the `SHOW CONSTRAINTS` set is unchanged).
- **`P-IM-56 — ont_name_grammar.`** Boundary corpus as above (start char,
  length 63/64/65, empty, whitespace, underscore, unicode, `Ont_` prefix,
  every one of the **13 reserved kind tokens** (4 node kinds + 9 edge kinds),
  four known-good names) + 20 generated valid names + 4 repeats (the
  `Unchanged` branch) = **51 cases** (the cap is 60). Adversarial: a
  name that is grammar-valid but reserved; a name that is reserved **only**
  because it is an edge kind; a property named `node_key` (reserved constraint
  name) under a constraint (refused) versus as a plain property (allowed — the
  reserved sets are not the same set); the annotation-label prefix as a type
  name.
- **`P-IM-57 — ont_value_types.`** All eight types × (valid value, boundary
  value, ill value): `string` (empty string is a *value*, not a blank-key),
  `int` (0, negative, i64 extremes), `float` (0.0, negative, integral),
  `bool` (true/false, and the ill `1`/`"true"`), `list<string>`/`list<int>`/
  `list<float>`/`list<bool>` (empty list, one element, mixed list, nested list,
  `[null]`), plus a **supplied `null`** (the R8a red, fixed in `bd86bb2`).
  Adversarial: `list<float>` + `3` vs `list<int>` + `3.5`; a default whose type
  disagrees with the declaration; `required:true` with and without a default; an
  unknown property key (ignored on read, never stored).
- **`P-IM-58 — ont_identity_read.`** A seeded document with 12 content nodes and
  Link/Embed/Crosslink edges; node and relationship instances over the same
  type-name pair (`Person`/`Knows`). Boundary: `page_size` 1 and 100; a page
  exactly at the total; `page = u64::MAX`; `page = 0`; `pageSize = 0/101`.
  Adversarial: a relationship identity presented to a node type and vice versa;
  an `edgeKey` of 5 or 7 terms; an unknown kind token; a node id that exists in
  **another** document (must not resolve); an edge whose endpoints are not
  connected by an edge of that kind/relation type.
- **`P-SM-18 — ont_lifecycle_cascade.`** A document with 4 annotated nodes;
  generated rewrite subsets (all kept, all dropped, a random subset) and a
  delete. Boundary: keeping **every** identity; dropping **every** identity;
  dropping exactly one. Adversarial: an annotated edge whose identity survives a
  rewrite of both endpoints; an annotation on a node in document B while
  document A is rewritten (must survive — the identity is per document); the
  status read **between** the rewrite and the next mutation (the A2-R1b dirty
  flag); a hand-edited orphan (out-of-band) that no cascade could prune.
- **`P-IM-59 — ont_constraint_semantics.`** The three kinds × the four scalar
  types × the four list types; existing-row sets of size 0, 1, 3 (with and
  without duplicates); a `required` declaration over existing rows with a typed
  default and without one. Adversarial: a `unique` declaration over rows where
  two share a value; a `key` declaration over a nullable property; node and
  relationship types with the **same name** (B1's entity-scoped labels) and the
  same-entity collision; the native name read through `SHOW CONSTRAINTS`
  (measured, not restated). **Explicit leg (separate `#[test]`):** the pre-A1
  **legacy durable fixture** — a hand-built format-1 store whose persisted
  constraint declaration carries the type-scoped legacy name and whose native
  constraint exists under that legacy name — is reopened; the served name is
  reconciled to the entity-scoped form, a `labelScope` record names the rename,
  the legacy native constraint is dropped and the scoped one recreated.
- **`P-TP-15 — ont_migration_format.`** A type with 0, 1 and n instances;
  tombstone then a new-instance attempt then a read; hard remove before and
  after the instances are deleted; a repeated hard remove; a durable reopen.
  Adversarial: a hard remove of a type that still has **relationship** instances
  (not only node instances); a tombstone followed by a re-read of the existing
  rows; a hard remove of a never-instantiated type (a pure format move);
  `registrySchemaVersion` on a store this build created (3 — **R9, 2026-12-18**;
  the generator note read "a store that never migrated (1) versus one that did
  (2/3)" before the current-format rule) versus a hand-built legacy one that
  migrates at open (1/2 → 3, pinned by the `props_ontology` legacy leg and the
  R9 cells in `tests/a2_residual_cleanup.rs`).

---

## API notes for the executed layer

- **Seam.** `RelateStore::open_memory(4)` / `open_path(dir, 4)` (the bin's own
  constructor), the six store methods, `ontology_registry()`,
  `ontology_status()`, `ontology_integrity()`, `ontology_migrations()`,
  `registry_schema_version()`, and `store.engine().connection()` for the two
  hand-built fixtures (`SHOW CONSTRAINTS` and the out-of-band legacy registry
  edit). The wire encoders are **not** re-implemented: the registry body is the
  store's own serialized `OntologyBody` (the exact `GET /ontology` bytes), and
  the instance page is `OntologyInstancePage`.
- **Outcomes.** `OntologyDeclareOutcome` / `OntologyPropertyDeclareOutcome` /
  `OntologyConstraintDeclareOutcome` are `{Applied{declaration, token},
  Unchanged{declaration}}`; a refusal is `SpikeError::Store(StoreError)` with
  `ValidationError` (grammar/reserved/unknown property/existing-data) or
  `ConflictError` (same key, different content; concurrent declaration).
  `assign_ontology_instance` returns `OntologyInstanceWriteOutcome{instance,
  token}` or `Err`; `EngineUnavailable` (503) while the registry is invalid.
- **The 256 bound** is `MAX_VERSION_ENTRIES = 256`; the log is bounded by
  retaining the most recent window (`bound_log`).
- **Execution constraints.** Deterministic pinned seed; ≤ 100 cases/row; Σ = 400;
  stop-after-5; report `held`/`broken` + strategy id per row. Explicit legs are
  named `*_leg_*` and are not counted in the budget.
