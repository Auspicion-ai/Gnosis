# Per-wiki ontology registries — gate-1 proposal review (docs-only)

*(Gate-1 proposal review (`AGENTS.md` §Process gates 1–2). **No code, no `src/`, no
`tests/`, no implementation commit.** **Gate 1 is OPEN** — this document proposes a
contract and asks the user for **nine rulings** (§10). **Nothing here is in force,
nothing is implemented, and no unit is authorised.** The in-force ontology contract
remains `docs/specs/ontology-surface-spec.md` **§9.1 Q2 — "one global registry per
engine store"** — until a ruling says otherwise. This branch lands **this file**, one
`docs/decisions.md` row marked **PROPOSED AT GATE 1 — NOT AUTHORISED** and one
`docs/pending.md` section, and nothing else.)*

---

## 0. Status block

| field | value |
| --- | --- |
| document | gate-1 proposal review — *per-wiki ontology registries, identities, constraints, annotations, migration and artifact* |
| **status** | **PROPOSED — GATE 1 OPEN.** Nine decisions are the user's (§10). **No implementation is authorised, and none exists**: there is no per-wiki registry record, no `wiki_id` term in any compiled name, no `wikiScope` migration, no `GET /wikis/:id/ontology` row and no test, on any branch. |
| branch | `spec/ontology-wiki-scoped`, off `main` @ `44e4857` |
| **base for the census** | **this branch's own tree** (`main` @ `44e4857`, PR #23 merged): `route_bijection()` **41** rows / **35** distinct paths / **6** two-verb paths; live `router()` **36** `.route(` calls; non-exempt AUTH rows **40**; §11 codes **24**; `StoreError` **24**; closed `/changes` `kind` set **21**; `ENGINE_ENDPOINTS` **11**; `BATCH_METHODS` **8**; `INIT_CONSTRAINTS` **7**; `registrySchemaVersion` **3**; `RESERVED_ROUTE_COUNT` **22**; `RESERVED_WIRE_CODE_COUNT` **22**; AUTH executed **267**; AUTH caps **400** as `[89, 40, 31, 61, 84]`. Every literal is re-derived at red time (§7.3); the **site list** is the durable artifact, not the numbers. |
| date | 2026-12-23 |
| revision | **1** |
| author-role | spec_writer |
| shape | docs-only. This branch lands **this file**, one `docs/decisions.md` row (Appendix A) and one `docs/pending.md` section (Appendix B). It lands **no** route, **no** wire code, **no** `StoreError` variant, **no** `/changes` `kind`, **no** `registrySchemaVersion` move, **no** `src/` byte and **no** test. |
| trigger | the user's ruling of **2026-12-23**, during the import review: *"Ontologies should be wiki-specific anyway."* It is recorded as decision **`ONTOLOGY-WIKI-SCOPED`** — **decided in principle, its own gate-1 proposal required** — and it lived only in the import pass's record and tracker section until now; Appendix A is where `docs/decisions.md` first states it, marked **PROPOSED AT GATE 1 — NOT AUTHORISED**. |
| supersedes | **`ontology-surface-spec.md` §9.1 Q2** (one global registry per engine store) and, by consequence, **§3.4's "the ontology is global (Q2), not wiki-scoped"**, **§3.1's store-wide `GET /ontology` body**, **§6.1's store-level `registrySchemaVersion` as the *only* version axis**, and **`engine-wire-contract.md` §14.7 clause 5** (*"no per-wiki/per-type ontology (one global registry, Q2)"*). It **reopens** `wiki-export-review.md` **D-EX-5** (summary-only) and **D-EX-6** (instances out) — both were decided **on the store-global assumption** (§8.1 of that record states it in terms). |
| contract cross-refs | `docs/specs/ontology-surface-spec.md` **§1.4** (the seven init constraints), **§1.6** (reserved means immutable), **§3.1** (rows 23–28 and the body), **§3.3** (transport-only auth), **§3.4** (idempotency and content hashing), **§3.5** (validation matrix), **§3.6** (no new §11 row), **§4.1–§4.6** (properties), **§5.1–§5.6** (constraints, **A1** and **B1**), **§6.1** (the three format constants and the readable range), **§6.3** (tombstone / hard remove / rename / **labelScope**, the migration-record kind set), **§6.4** (boot validation), **§6.5** (the status key), **§9.1 Q1–Q6**, **§12.1–§12.3** (M1/M2/A1 landed records), **§11** (UNVERIFIED discipline); `docs/specs/gnosis.md` **§4.2.1–§4.2.4** (the closed graph model), **§4.2.8** (manual override), **§4.9.2** (rules are wiki-scoped records), **§4.9.4** (the incomplete set is derived on read), **§4.9.6** (the wire appendix); `docs/specs/engine-wire-contract.md` **§14.7** (the ontology appendix, clauses 1–5), **§14.11** (clause 3 `appliesTo`, clause 7 the refusal nesting), **§14.11.1** (clauses 1/2, the item shape and `typeResolvable`), **§14.8 clause 1** and **§14.9's B2** marker (the foreign-wiki home rule — the claim pattern this proposal generalises to the ontology); `docs/specs/wiki-import-review.md` @ `b3b05f0` (**WI-9**, **D-WI-5**); `docs/specs/wiki-export-review.md` (**WX-5**, **WX-6**, **D-EX-5**, **D-EX-6**, **D-EX-7**); `docs/specs/wiki-compilation-settings-review.md` (identity `(wikiId, settingKey)`, **WCS-4**, **INV-1**). |
| authority for the base figures | `src/server.rs::route_bijection` (41 tuples, counted), `src/bin/gnosis_server.rs`'s `fn router` (36 `.route(`), `src/wire/error.rs`'s `code_table()` (24), `tests/auth_transport_conformance.rs` (`TOTAL_ROWS` 41, `NON_EXEMPT_ROWS` 40, `ROUTER_ROUTE_CALLS` 36, `DISTINCT_PATHS` 35, `TWO_VERB_PATHS` 6), `tests/props_auth.rs` (`AUTH_EXECUTED_TOTAL` 267, `AUTH_CAP_TOTAL` 400, `B_AUTH_IM44..48`), `src/ontology.rs` (`INIT_CONSTRAINTS` 7, `REGISTRY_SCHEMA_VERSION_CURRENT` 3, `RESERVED_ROUTE_COUNT` 22, `RESERVED_WIRE_CODE_COUNT` 22). |
| census **in this branch** | **nothing moves** — this branch is docs-only. |
| **census owed by the unit, if authorised** | rows **41 ⇒ 42**; distinct paths **35 ⇒ 36**; live `router()` **36 ⇒ 37**; non-exempt AUTH **40 ⇒ 41**; AUTH executed **267 ⇒ 271**, caps held at **400** via `B_AUTH_IM47` (**§7.3**); **`registrySchemaVersion` 3 ⇒ 4** (the only pinned *value* that moves); `INIT_CONSTRAINTS` **7**, `RESERVED_ROUTE_COUNT` **22**, `RESERVED_WIRE_CODE_COUNT` **22**, §11 **24**, `StoreError` **24**, closed `kind` set **21**, `ENGINE_ENDPOINTS` **11**, `BATCH_METHODS` **8** — all **unmoved**. |

**One-sentence summary (the proposed contract).** The ontology registry stops being
*the store's* and becomes *each wiki's*: a per-wiki declaration record keyed by
`(wiki_id)` beside a store-level record that keeps only the record **format** and the
**migration log**; types, properties and constraints are keyed and hashed **with the
wiki term**; the annotation label and every compiled constraint name gain the same
wiki term, so a rule declared in one wiki can never judge another wiki's rows; the
per-wiki read is a **new appended route** `GET /wikis/:id/ontology` (row **42**) that
matches the engine's per-wiki read convention, while `GET /ontology` keeps its path
and becomes the **store-level** read (built-ins, format, and a derived per-wiki
summary); an existing store is **forked at open** in one transaction from one global
registry into N per-wiki registries — *copy every declaration to every wiki*, so no
old data becomes unreadable and no `should` rule loses its type — and the fork is
recorded as a **`wikiScope`** migration under **`registrySchemaVersion` 3 → 4**; the
export and the import each gain the wiki's own **ontology definitions and its
instances**, because the reason both were excluded (`D-EX-5`/`D-EX-6`) was the
store-global registry this ruling removes. **No new §11 code, no new `StoreError`
variant, no new `/changes` kind, and no new reserved entry.**

**The word, fixed once.** This is a **contract change with a migration**, not a
parameter. It moves a *key*, a *hash preimage*, a *compiled name*, an *annotation
label*, a *record format number*, a *route*, and *two landed decisions* — and it moves
them for data that already exists. A proposal that called this "just add a `wikiId`"
would be the half-measure this document exists to refuse (§1.4).

---

## 1. The problem

### 1.1 What exists today, measured at the base

**The registry is one record with one name and no wiki term.** It is the `:Meta` node
`{name:'ontology_registry'}` (`src/ontology.rs:31`), read by one query that matches on
`name` alone (`src/relate/store.rs:908-930`) and written by one statement that matches
on `name` alone (`src/relate/store.rs:1316-1330`). It carries `version`, `types`,
`properties`, `constraints`, `versions`, `migrations` and `registry_schema_version`.
Every one of the seven other `Meta` matches in that file (`:752`, `:1068`, `:1509`,
`:1586`, `:1752`, `:1889`, `:2005`, `:2306`, `:2373`, `:2464`, `:2642`, `:2763`,
`:3221`, `:4594`, `:4607`, `:4779`) uses `{name: $name}` with no second key, and two
of them (`head`, `change_floor`) are the store's own store-level records — so `Meta`
is already *the store-global metadata pattern*, and the registry is one of its users.

**Every declaration path takes no wiki term.** `declare_ontology_type(entity, name)`
(`src/relate/store.rs:1467`), `declare_ontology_property(entity, type, name,
value_type, required, default)` (`:1680`), `declare_ontology_constraint(entity, type,
property, kind)` (`:1969`) — no `wiki_id` in any signature, no `wiki_id` in any stored
declaration, no `wiki_id` in any content hash (`src/ontology.rs:301`, `:905`, `:969`).

**The read is store-wide.** `ontology_registry()` (`:1372`) takes no argument and
revalidates the whole store before serving; the handler is three lines
(`src/bin/gnosis_server.rs:120-122`). The body's `counts` are store totals
(`src/ontology.rs:359-395`), and `GET /engine/status`'s `ontology` key is the same
projection (`src/relate/store.rs:1435`).

**Annotations are keyed by graph identity only, with no wiki on the row.** The MERGE
is `(v:Ont_node_<Type> {doc_id: $doc, node_id: $node})` or
`(v:Ont_rel_<Type> {edge_key: $key})` (`src/relate/store.rs:3630-3700`); the stored
properties are `entity`, the identity terms and the declared property columns. There
is **no `wiki_id`** on an annotation row, and the read
(`list_ontology_instances(type_name, page, page_size, document_id?, node_id?)`,
`:3752-3759`) has **no wiki parameter** — the wiki is reachable only by joining
`(:Doc {doc_id, wiki_id})` (`:5080`).

**Constraint names and labels are entity-scoped, not wiki-scoped.**
`constraint_name` is `ont_<entity>_<type>_<prop>_<kind>` (`src/ontology.rs:933-951`),
`annotation_label` is `Ont_<entity>_<type>` (`:1089-1096`), and **B1** (2026-12-18)
made both entity-scoped precisely because two *entities* sharing one physical label
let one declaration govern another's rows (`ontology-surface-spec.md` §5.3's B1 amendment; the four-cell matrix
`node_only_unique_does_not_govern_relationship_instances`). The wiki dimension is the
same hazard at a different axis, and it has not been addressed.

**The format number is store-level and its migrations are store-level.** Three
constants, one readable range `1..=3` (`src/ontology.rs:57`, `:63`, `:82`); three
migration kinds, `hardRemove` / `rename` / `labelScope`
(`src/ontology.rs:698-720`); one open-time migration that re-labels by the row's own
`entity` discriminator (`src/relate/store.rs:1035`).

**`should`-have rules are per-wiki records that resolve against the store-wide
registry.** A rule is `(wikiId, ruleKey)` and never crosses a wiki
(`gnosis.md:4.9.2`; `engine-wire-contract.md` §14.11 clause 2). But `appliesTo.type`
is resolved against `ShouldRegistry.node_types`, built from the **store-level**
snapshot `ontology_types()` (`src/relate/store.rs:12342-12360`;
`src/relate/should.rs:419-428`), so a rule declared in wiki A today enumerates a type
that only wiki B's authors ever use — and the incomplete view's `typeResolvable`
(§14.11.1 clause 2) is computed against that same store-wide list.

**The export and the import were designed on the store-global assumption, in terms.**
`WX-6` says it outright: *"the registry's scope is a finding, not a preference:
`declare_ontology_type`/`_property`/`_constraint` are keyed by `(entity, type, …)` with
**no wiki term** … so there is **no 'this wiki's ontology'** — a per-wiki subset would
have to be invented, and inventing it is how a second source of truth starts."*
`D-EX-5` ruled the artifact carries **counts only**, because the body is a **cross-wiki
disclosure** (F-5). `D-EX-6` ruled **instances out**, because the only accessor is
"type-scoped, document-filtered and **wiki-blind**" (F-6). `WI-9` then refused to write
the registry at all on import, because a declaration would *"mutate **other wikis'**
vocabulary"* (WX-6(e)). **All three of those grounds are the store-global registry.**
Remove it and the grounds go with it — which is why this proposal reopens both
decisions instead of leaving them standing.

### 1.2 What the ruling changes, stated as a delta

| surface | today (Q2, in force) | under the ruling |
| --- | --- | --- |
| registry record | one `:Meta{name:'ontology_registry'}` | one per wiki, `:Meta{name:'ontology_registry_wiki', wiki_id}` + one store-level format record |
| type / property / constraint key | `(entity, name)`, `(entity, type, name)`, `(entity, type, property, kind)` | each gains the wiki term as its first term |
| content hash preimage | the natural key | the natural key **with** the wiki term — **every stored hash is rewritten at fork** |
| compiled constraint name | `ont_<entity>_<type>_<prop>_<kind>` | `ont_<entity>_<w>_<type>_<prop>_<kind>` |
| annotation label | `Ont_<entity>_<type>` | `Ont_<entity>_<w>_<type>` |
| annotation row | identity terms + declared columns | + `wiki_id` |
| `GET /ontology` | the store's registry | the store-level view (built-ins, format, derived per-wiki summary) |
| per-wiki read | none | `GET /wikis/:id/ontology` (**row 42**) |
| declaration args | `{entity, name}` | `{wikiId, entity, name}` (`wikiId` required) |
| instance args | `{entity, type, documentId, nodeId?, edgeKey?, properties}` | unchanged — **the wiki is derived**, never an argument |
| `should` `appliesTo.type` | resolves against the store registry | resolves against **the rule's own wiki**; `typeResolvable` is per-wiki |
| record format | `registrySchemaVersion` 3, range `1..=3` | **4**, range `1..=4`, one new migration kind `wikiScope` |
| export | store-scoped counts only (`D-EX-5`), instances out (`D-EX-6`) | the wiki's **definitions + its instances** |
| import | writes no ontology (`WI-9`) | restores the wiki's definitions + annotations |

### 1.3 The structural readings that decide the design

These are readings of the landed tree, not preferences; each one removes an option a
plausible design would have taken.

1. **`Meta` has no uniqueness constraint, and adding one is forbidden.**
   `INIT_CONSTRAINTS` is exactly **7** and `ontology-surface-spec.md` §1.6 says the reserved set is immutable and
   additive-only *in the other direction* — a new entry is added **beside** them, and
   `INIT_CONSTRAINTS` is the one table `init_schema` compiles from
   (`src/ontology.rs:112-122`). A per-wiki registry cannot get a native
   `UNIQUE(wiki_id)` on `:Meta` without growing that table to 8; and the same record's §5.5
   `reserved_set_matches_the_tree` asserts the seven. **So the one-record-per-wiki rule
   is enforced by `MERGE` under the `ontology_lock` plus `ontology-surface-spec.md` §6.4-style validation — not by
   DDL.** That is a stated residual (§8, R-OW-4), not an oversight.
2. **`WikiId` is a free-form string.** `pub struct WikiId(pub String)`
   (`src/store/mod.rs:56`) with no charset rule at this layer. A wiki term
   interpolated into a *label* or a *constraint name* is therefore **not safe as
   written**, and `compile_constraint_cypher` interpolates the label raw after
   validating only the type name (`src/ontology.rs:993-1016`). The wiki term must be a
   **normalised, validated term**, never the raw id (§3, OW-5).
3. **The in-memory registry is a store-global snapshot, held under locks.**
   `ontology_types`/`ontology_properties`/`ontology_constraints` are
   `Mutex<Vec<…>>` (`src/relate/store.rs:4512-4525`), so a per-wiki registry is a
   **map keyed by wiki** (or a lazy load per wiki) — not a second store. The status
   projection, the `should` registry and the boot validator all read that snapshot, so
   every one of them gains a wiki term (§3, OW-10/OW-13; §7).
4. **The version log's `contentHash` is part of the served declaration, and the
   idempotency branch compares it.** §3.4's rule is *same key + same hash ⇒
   `applied:false`; same key + different hash ⇒ `409`*. A wiki term in the preimage
   changes every stored hash, so **without a hash rewrite at fork, every redeclaration
   of an existing type would be a `409`** — a fork that silently breaks the whole
   declaration surface. This is the single sharpest second-order break in the design
   and it is why OW-3/OW-16 exist (§3, §5).
5. **The migration log's `kind` vocabulary is closed** at
   `hardRemove|rename|labelScope` (`src/ontology.rs:698-720`), and that record's §6.1 says the
   `versions` `op` set is closed at `add|tombstone` while *"a breaking migration's own
   record is the separate, durable migration log … not a third `op`"*. A fork is a
   fourth `kind` — therefore a **record-format change**, therefore format **4**, not a
   `3 → 3` record (§5.1).
6. **`GET /ontology`'s body is consumed by the shell and pinned by goldens.** The
   camelCase body is asserted in `tests/ontology_wire_conformance.rs`, the status key in
   `tests/wire_conformance.rs`'s V-8 literals, and the counts in
   `tests/blind_ontology_facts_greens.rs:1120`, `:2239`, `:2793`. A per-wiki body served
   from the same path would change the meaning of every one of those keys; a **new
   path** changes none of them (§3, OW-7).
7. **Every per-wiki read in this engine is path-scoped.** `GET /wikis/:id/facts`,
   `GET /wikis/:id/rules`, `GET /wikis/:id/waivers`, `GET /wikis/:id/incomplete`,
   `POST /wikis/:id/import` — the path segment *is* the wiki, and §14.11 clause 7's
   precedent ("`args.wikiId` is authoritative and the path `:id` is decorative") exists
   because the write family needed both. A `?wikiId=` query on a store-level path would
   be the only wiki term in the engine that a caller can omit (§3, OW-7).
8. **The export's item stream is open by `kind`, and the import skips unknown kinds.**
   `WX-5` (T-EX-18) and `S-WI-5` make a new item family **additive by construction**, so
   the ontology item kind this proposal adds is non-breaking to both halves — the one
   place where reopening `D-EX-5`/`D-EX-6` costs no compatibility (§3, OW-14/OW-15).

### 1.4 Why "just add a `wikiId`" is not the proposal

Three cheap readings were considered and refused, each because it leaves a *measured*
defect standing:

- **A `wikiId` argument on the declarations, everything else untouched.** The
  declarations become per-wiki; the **physical** artefacts (label, constraint name,
  compiled rule) stay store-global. Then wiki A's `Person.email exists` compiles
  `IS NOT NULL` onto the label that wiki B's `Person` rows also carry, and every one of
  B's rows is refused at write time — **the M1 defect, at the new axis**, and the same
  reasoning that forced **B1**. Half-scoping a registry into a shared physical schema is
  a correctness bug, not a staging choice.
- **A store-global index record listing per-wiki registries.** It is a *second* stored
  place where "which wikis have an ontology" lives. Either it is authoritative — then
  the per-wiki records are not — or it is derived and must be rebuildable, which nobody
  rebuilds until it drifts (a deleted document, a hard-removed type, a fork that
  crashed). §4.2.7.2's single-source rule (`gnosis.md`) refuses it, and `WX-6` already
  named this exact trap: *"inventing it is how a second source of truth starts."*
- **Per-wiki records under the same `{name:'ontology_registry'}` with no name change.**
  Every existing `MATCH (m:Meta {name:'ontology_registry'})` in `src/` and in the tests
  becomes **ambiguous** — `r.rows.first()` picks an arbitrary wiki — and an older
  binary opening a forked store would read one wiki's declarations as if they were the
  store's. A record whose *identity* changed must not keep the identity's spelling
  (§5.4, the downgrade rule).

---

## 2. Goal, non-goals, and what does not change

### 2.1 Goal

Give each wiki **its own ontology**: its own types, properties and constraints; its own
version and version log; its own tombstone and migration history; its own enforcement,
which cannot judge a sibling's rows; and its own artifact (definitions **and**
annotations) that a per-wiki export can carry and a per-wiki import can restore — while
the reserved graph model, the seven init-time constraints, the §11 code table, the
`/changes` kind set and the whole existing document/fact surface stay **byte-identical**.

### 2.2 Non-goals

- **No `Node.ontology_type`, no `NodeKind::Custom`, no open `kind`.** Option B and
  Option A of `ontology-surface-spec.md` §2.1/§2.2 stay rejected; the annotation layer
  is the carrier, unchanged (`§2.3`).
- **No per-wiki *graph* model.** Node/edge kinds, the field set and the seven
  constraints are store-global and stay so (`ontology-surface-spec.md` §1.1–§1.6).
- **No cross-wiki type inheritance, no type aliasing, no "shared" or "global" type
  layer.** A type declared in two wikis is **two declarations** that happen to share a
  name; nothing links them, and no path makes one a parent of the other.
- **No new §11 code, `StoreError` variant, `/changes` kind, `ENGINE_ENDPOINTS` row or
  batch method.** Every refusal below is an existing class (§6.3).
- **No `unfork` (re-globalising) migration in v1**, and no attempt to make an **older
  binary** read a forked store (§5.5 of this record).
- **No engine interpretation of a consumer `schemaId`**, and no joining of the settings
  namespace to the ontology namespace (§3, OW-17).
- **No change to `provident-graph/1`.** The document body carries no ontology type
  (`§4.5`, Q6), so the push contract does not move.

### 2.3 What stays store-global, and what explicitly does not change

**Stays store-global (and is *not* re-scoped by this proposal):**

| stays store-global | why | evidence |
| --- | --- | --- |
| the **4 node kinds / 9 edge kinds / the field set** | the graph model is closed and FROZEN; a wiki does not get its own graph | `store/mod.rs:100-186`; `gnosis.md:4.2.1–4.2.4`; `ontology-surface-spec.md` §1.1–§1.3, §1.6 |
| the **seven init-time constraints** and the two indexes | physical schema, one per store; unchanged in count and name | `relate/mod.rs:160-185`; `src/ontology.rs:112-122`, `:261` |
| the **reserved-name set** (kinds, tokens, labels, indexes, constraints) | a declaration in *any* wiki collides with a reserved name the same way | `src/ontology.rs:248-299`; `ontology-surface-spec.md` §3.5 |
| the **derived indexes** — `node_text`, `node_vec`, the lexical sidecar | derived, rebuildable, never authoritative; a per-wiki index would be a second source of truth | `gnosis.md:4.2.7.2`; `relate-cutover-spec.md` D-3 |
| the **constraint compiler** | one code path, one DDL site, one drop statement; only the **name** gains a term | `src/ontology.rs:993-1016`; `store.rs` `drop_compiled_constraint` (the one `DROP`) |
| the **annotation label namespace** | one relate schema; labels are store-global names even when a segment names a wiki | §3, OW-5 |
| the **wire surface** — routes, codes, envelopes, `resultVersion`, the refusal nesting | no new code, no new kind, no new envelope | §6 of this record |
| the **`/changes` feed**, cursors, retention, `commitToken` | a declaration still emits no feed row (`ontology-surface-spec.md` §3.4), so the kind set stays 21 | `§14.7` clause 5; `blind_should_have_rules_greens.rs:55` |
| the **`GET /engine/status` single-key projection shape** | one key, one shape; its *values* become per-wiki sums + a per-wiki array (OW-13) | `ontology-surface-spec.md` §6.5; `engine-wire-contract.md` §14.7 clause 3 |
| **auth** — transport-only, `caller` a presence check | unchanged; which caller may declare into which wiki is the shell's | `ontology-surface-spec.md` §3.3; `engine-transport-auth-spec.md` |

**Explicitly does not change:** every document/fact/rule/waiver route and body; the
seven reserved constraints; `INIT_CONSTRAINTS`' length; `RESERVED_ROUTE_COUNT` (22) and
`RESERVED_WIRE_CODE_COUNT` (22); the §11 table (24) and `StoreError` (24); the closed
`/changes` `kind` set (21); `ENGINE_ENDPOINTS` (11); `BATCH_METHODS` (8); the durable
store's on-disk format; `provident-graph/1`; and every existing golden **except** the
four ontology-body sites and the three status sites this proposal names by path (§7.2).

---

## 3. Clauses

Seventeen clauses. Each is a single contract sentence with its refusals, its home and
its cell. **`OW-` ids are new and are permanent**; none renumbers an `O`/`M`/`A1`/`B1`/
`SH`/`WX`/`WI` id.

**Numbering convention, because two records number their clauses independently.** A bare
`§n.m` in this document is **this record's own section** (§1–§12 as printed). A clause of
another record is **always named with its file**, e.g. `ontology-surface-spec.md` §6.4
(the boot validation this proposal scopes per wiki), `gnosis.md` §4.2.8,
`engine-wire-contract.md` §14.11. The one exception is the `*Home:*` lines of the clauses
below, which name the contract they amend by record; where a `Home:` line gives a bare
number it is that record's clause, and the record is the one the clause amends
(`ontology-surface-spec.md` for every `§3.x`/`§5.x`/`§6.x` there).

### OW-1 — A registry is a wiki's, and it is identified by its wiki

There is **exactly one** registry record per wiki, and its identity is the **pair**
`(name, wiki_id)` on the `:Meta` label:

```
(:Meta { name: 'ontology_registry_wiki', wiki_id: '<wikiId>' })
```

- **`name` is a new literal** (`ontology_registry_wiki`), never the old
  `ontology_registry` — see OW-16/§5.4 for why the spelling must move with the
  identity.
- **The record is created lazily** by the first declaration into that wiki, and by the
  fork migration (§5) for every wiki that exists at fork time. A wiki with no record
  reads an **empty registry at the store's format**, exactly as a fresh store reads
  `version:0` today — absence is not an error and is not a `404`.
- **Uniqueness** is the pair, enforced by `MERGE (m:Meta {name:$name, wiki_id:$wiki})`
  inside the declaration transaction under the `ontology_lock` — **not** by DDL, because
  a native constraint would have to join `INIT_CONSTRAINTS` (7 → 8) and the reserved set
  is immutable (§1.3 item 1). A store found holding **two records for one wiki** is the
  `ontology-surface-spec.md` §6.4 data inconsistency (`valid:false` for that wiki, the error naming the wiki), never
  a silent pick.
- **The wiki must exist** (a `:Wiki` row) for a declaration to land; an unknown
  `wikiId` is **404 `wiki_not_found`** (the landed row — `ontology-surface-spec.md` §3.6 adds no code).
- **The record's field set is the landed one**, unchanged: `version`, `types`,
  `properties`, `constraints`, `versions`, `migrations`, `registry_schema_version`
  (`src/relate/store.rs:1289-1320`). This proposal **adds no field** to it; what it
  **removes** is the store-global *meaning* of those fields.
- **No record is ever copied between wikis by a declaration.** Two wikis holding the
  same type name hold **two declarations**; nothing links them, no path reads one
  through the other, and a change in one is invisible to the other.

*Home:* this clause; `store.rs:908-930`, `:1289-1330`. *Cells:* T-OW-1, T-OW-2, T-OW-3.

### OW-2 — The store-level record keeps the format and the migration log, and nothing else

The store keeps **one** store-global record under the **unchanged** literal `name:
'ontology_registry'`:

```
(:Meta { name: 'ontology_registry',
         registry_schema_version: <u32>,
         layout: 'per-wiki',
         migrations: '<json>' })
```

- **It holds no `types`, no `properties`, no `constraints`, no `versions`, and no
  `version`.** Those live only in the per-wiki records (OW-1). The `version` field is
  deleted rather than zeroed, so a reader cannot mistake a store-level `version:0` for
  "an empty ontology".
- **`registry_schema_version` is a format number, not a content version.** It describes
  the *shape* every per-wiki record carries and the *physical scheme* the whole graph
  carries (labels, compiled names); those are store-global artefacts, so their format is
  store-global (§5.1). **There is one number, not N.**
- **`migrations` is the store-level migration log** — the landed
  `{kind, at, version, schemaVersionFrom, schemaVersionTo, …}` shape
  (`src/ontology.rs:822-840`) — because every migration this proposal adds or re-scopes
  (`wikiScope`, and the per-wiki `hardRemove`/`rename`) is a **store-level physical
  event** even when it is scoped to one wiki. Per-wiki migration *history* that is
  scoped to one wiki carries its `wikiId` in the record (§5.3); the **log** stays single
  and ordered, because a total order over physical events is what makes a reopen
  reconstructible.
- **`layout: 'per-wiki'`** is a **new required string field** on this record. Its job is
  to make a store's *layout* explicit rather than inferred from which nodes happen to
  exist: `'per-wiki'` is the only value this build writes. **Its state machine, exactly:**
  absent **and** `registry_schema_version ≤ 3` **and** no per-wiki record ⇒ a **pre-fork
  store**, which the open forks (§5.2); absent **or** unknown **while** per-wiki records
  exist, or while the recorded format is 4 ⇒ **corruption**, and the open refuses
  (fail closed, §5.4 of this record). Absence is therefore a *pre-fork* marker, never a second layout.

*Home:* this clause; `ontology-surface-spec.md` §6.1/§6.3. *Cells:* T-OW-4, T-OW-5, T-OW-41.

### OW-3 — A type is identified by `(wiki, entity, name)`, and its hash carries the wiki

- **Natural key:** `(wiki, entity, name)`, where `entity` stays the wire token
  `node`/`relationship` (`ontology-surface-spec.md` §3.4). A name that exists in two wikis is **two
  declarations**; a name that exists twice in one wiki for one entity is the landed
  `409 conflict`.
- **Content hash preimage:** `wikiId \x1f entity \x1f name` — the landed
  `type_content_hash(entity, name)` (`src/ontology.rs:301-305`) gains the wiki term as
  its **first** term, and the separator stays a byte that cannot occur in a wiki id
  **as written today** (`\x1f`; a wiki id is a `String` and is *not* charset-validated at
  this layer — the hash is a hex digest and never a filename, so a separator collision
  is a *hash-collision* question, not an injection one; it is stated, not papered over).
- **`type_content_hash` changes signature** to `type_content_hash(wiki_id, entity,
  name)`. **Every stored `contentHash` is rewritten by the fork migration** (§5.2),
  because a stale preimage would turn every redeclaration of an existing type into the
  `409` branch (§1.3 item 4). The migration record carries
  `hashes:{from:'legacy', rewritten:<n>}` so the rewrite is visible.
- **Idempotency is per wiki:** same `(wiki, entity, name)` + same hash ⇒ `200
  applied:false`; same key + different hash ⇒ `409 conflict`. **Reachable in v2 by
  construction:** two wikis may now hold the same `(entity, name)` with **different**
  property sets — that is the point of the ruling — and neither is a conflict for the
  other.
- **Tombstoning is per wiki:** `deprecated:true` in wiki A refuses new *A* instances and
  leaves A's existing instances readable; **B is untouched**, including B's ability to
  declare new instances of the same name.

*Home:* this clause; §3.4; §6.2 (a redefine is a new name). *Cells:* T-OW-2, T-OW-6,
T-OW-7.

### OW-4 — A property is identified by `(wiki, entity, type, name)`

- The landed natural key `(entity, type, name)` (`§4.6`, `§3.4`) gains the wiki term
  first: **`(wiki, entity, type, name)`**. `property_content_hash` (`src/ontology.rs:
  905-928`) gains `wiki_id` as its first preimage term, with the same rewrite-at-fork
  rule (§5.2).
- **The same property name may carry different value types in two wikis** — for the
  same type name. That is the case this ruling creates and the case the store-global
  model could not express: `Person.email : string` in A, `Person.email : int` in B, two
  declarations, two labels, two native schemas (OW-5).
- **Per-type only, never per-wiki-global** (`Q3` stays: no "declared for all types"
  layer). A wiki is not a scope above the type; it is a scope *around* it.
- **Required/default semantics are per declaration** and therefore per wiki: the
  `required:true` validate-first gate (`§4.3`, A2-R1a) counts existing instances
  **of that wiki** — a sibling's instances are not candidates and cannot refuse a
  declaration they do not belong to.

*Home:* this clause; §4.1–§4.6. *Cells:* T-OW-8, T-OW-9.

### OW-5 — A constraint is identified by `(wiki, entity, type, property, kind)`; its name and its label carry a wiki term

- **Natural key:** `(wiki, entity, type, property, kind)`; `constraint_content_hash`
  (`src/ontology.rs:969-991`) gains `wiki_id` first.
- **Compiled label:** `Ont_<entity>_<w>_<type>` — the landed B1 label plus the wiki
  term. **Compiled name:** `ont_<entity>_<w>_<type>_<property>_<kind>`. `<w>` is the
  **normalised wiki term** below, never the raw id (§1.3 item 2).
- **The wiki term `<w>` is derived, validated and collision-checked:**
  1. `w = wiki_id` lower-cased if it matches `^[a-z0-9]+(_[a-z0-9]+)*$`;
  2. otherwise `w` is `wiki_id` lower-cased with every byte outside `[a-z0-9]` replaced
     by `_`, then any run of `_` collapsed, then leading/trailing `_` trimmed;
  3. a `w` of length 0, or one whose normalisation **collides with another live wiki's
     `w`**, is a **400 `validation_error` naming both wikis** at declaration time (and
     the migration refuses the open if a fork would produce such a pair — §5.4).
  The term is **served**: `GET /wikis/:id/ontology` carries `wikiTerm`, so a consumer
  can compute the label and the constraint name without re-deriving the rule.
- **The label and the name are store-global *names* with a wiki segment.** There is no
  per-wiki label space in relate; the segment is what separates them, exactly as the
  `entity` segment separates the two entities today (B1).
- **Why the label must move, stated as the reason the decision cannot be split:** a
  compiled `exists`/`key` is `REQUIRE v.<p> IS NOT NULL` on the label. On a **shared**
  label, wiki A's `exists` refuses **every** B row lacking `p` — at write time, with a
  `400` naming a property B never declared. `unique` alone is arguably tolerable (a
  missing property is not a duplicate), but a scheme whose correctness depends on
  which *kind* was declared is the M1 defect wearing a different hat. **Either the
  label carries the wiki dimension or the constraint is not per-wiki** — there is no
  third option that is safe, and this clause takes the first.
- **The compiler does not move.** One `compile_constraint_cypher`
  (`src/ontology.rs:993-1016`), one `DROP CONSTRAINT … IF EXISTS` site, one
  `IF NOT EXISTS` equivalence short-circuit; only the interpolated name and label gain
  a segment, and both segments are built from validated terms.
- **Legacy forms recognised by the migration and by the declaration path:**
  `ont_<type>_<prop>_<kind>` (pre-A1), `ont_<entity>_<type>_<prop>_<kind>` (A1),
  `Ont_<type>` (pre-B1), `Ont_<entity>_<type>` (B1). `parse_annotation_label`
  (`src/ontology.rs:1107-1121`) gains the wiki segment and returns
  `(entity, Option<term>, type)`; a legacy label returns `None` for the term.
- **Drop, rename and hard remove are per wiki** (OW-11) and **only** touch the wiki's
  own label. A sibling's same-named type keeps its native backstop — the M2 survivor
  property, now per wiki.
- **`INIT_CONSTRAINTS` stays 7.** No per-wiki constraint is ever added to the reserved
  seven; the seven remain undroppable by any ontology path (`ontology-surface-spec.md` §5.5).

*Home:* this clause; `ontology-surface-spec.md` §5.1–§5.6, A1/B1. *Cells:* T-OW-10, T-OW-11, T-OW-12, T-OW-18.

### OW-6 — An annotation row carries its wiki, and a cross-wiki annotation cannot be expressed

- **The annotation row gains `wiki_id`.** The MERGE becomes
  `(v:Ont_<entity>_<w>_<type> {wiki_id:$wiki, doc_id:$doc, node_id:$node})` (nodes) or
  `{wiki_id:$wiki, edge_key:$key}` (edges). The identity terms are unchanged; the wiki
  is an **additional stored column**, so a per-wiki read is a **label scan with a
  property filter** — no join, and the landed O(1)-per-label read shape survives (the
  L8 batching work is not undone).
- **The wiki is derived, never an argument** (OW-9): for a node annotation it is the
  wiki of the document that holds the node; for a relationship annotation it is the
  wiki of the **source** document. A document in another wiki ⇒ the type is looked up in
  *that* wiki's registry, and the annotation lands there.
- **A cross-wiki node annotation is therefore not expressible, by construction.** The
  instance route takes `documentId`; a document belongs to exactly one wiki
  (`:Doc {doc_id, wiki_id}`, `store.rs:5080`); there is no argument by which a caller
  could name a different wiki. **State the refusal that would otherwise be needed and is
  not:** there is no "wiki A annotates a node in wiki B" request to refuse, because no
  such request shape exists. The rule is *the document decides*, and the claim pattern
  is the one `§14.8` clause 1's **B2** marker already pinned for facts ("the home
  `documentId` … must belong to `wikiId`; a foreign-wiki home is 400") — applied here as
  an *identity* rather than a refusal.
- **A `Crosslink` edge (cross-wiki by definition) is annotated from its source wiki.**
  Its target document's wiki is **not** required to hold the type; the annotation is a
  claim made by the source wiki about its own edge. The alternative (refuse a crosslink
  annotation whose target wiki lacks the type) is priced and refused in D-OW-6: it would
  make the engine require that two wikis agree, which is the coupling the ruling removes.
- **Validity is per wiki.** Every §6.4 finding (an undeclared column, a missing required
  property, a tombstoned type with new instances, an orphan identity, two records for one
  wiki) is reported **against that wiki**: `GET /wikis/:id/ontology` serves `valid:false`
  and `errors` for the wiki, and the store-level read serves the conjunction (OW-13).
  **A sibling's defect never reddens a healthy wiki's write path** — the store-global
  lock (an invalid registry refuses *all* instance writes, `503 engine_unavailable`)
  becomes per-wiki: only the offending wiki's instance writes refuse.

*Home:* this clause; `ontology-surface-spec.md` §6.4; A2-R1b. *Cells:* T-OW-13, T-OW-14, T-OW-15.

### OW-7 — Two reads: `GET /wikis/:id/ontology` is the wiki's, `GET /ontology` is the store's

- **New route, appended as row 42:** `GET /wikis/:id/ontology`, GET-only, one distinct
  handler (`wiki_ontology_read_handler`), plain JSON (`application/json` exactly), **no
  body, no envelope, no cursor**, path `:id` authoritative (the `GET /documents/:id`
  precedent). It serves **the wiki's registry body**, which is the landed body shape
  with the wiki term added:

  ```json
  {
    "wikiId": "wiki-1",
    "wikiTerm": "wiki_1",
    "version": 3,
    "registrySchemaVersion": 4,
    "valid": true,
    "errors": [],
    "builtins": { "nodeKinds": [...4], "edgeKinds": [...9], "constraints": [...7] },
    "nodeTypes": [], "relationshipTypes": [], "properties": [], "constraints": [],
    "counts": { "nodeTypes": 0, "relationshipTypes": 0, "properties": 0, "constraints": 0 },
    "versions": []
  }
  ```

  `builtins` is served here **unchanged** (the seven and the 4/9 tokens are store-global
  and every wiki sees the same list) because the declaration grammar still refuses a
  reserved name in any wiki (`ontology-surface-spec.md` §3.5).
- **`GET /ontology` keeps its path, its method, its handler name and its key set**, and
  its meaning generalises from "the store's registry" to "the store's registries": every
  existing key keeps its type and its reading, with the values **summed over the wiki
  records** (`counts`, `version` = the highest per-wiki `version`, `valid` = the
  conjunction), `builtins` unchanged, and **one new key**:

  ```json
  "wikis": [ { "wikiId": "wiki-1", "version": 3, "valid": true,
               "counts": { "nodeTypes": 2, "relationshipTypes": 1,
                           "properties": 5, "constraints": 2 } } ]
  ```

  `wikis` is **derived** from the per-wiki records (one scan of the
  `ontology_registry_wiki` label, bounded by the number of wikis), never stored. It is
  ordered `wikiId` ascending; it carries **no** declaration names, so it discloses no
  vocabulary (the F-5 property the export relied on).
- **`registrySchemaVersion` appears once per body and is the same number everywhere**
  (OW-2): the store-level format. A wiki body does not invent a per-wiki format.
- **No `?wikiId=`.** The wiki is a routing input on the per-wiki route and is **not** a
  parameter that can be omitted on the store-level one. A stray `wikiId` query param on
  `GET /ontology` is **ignored** like any unknown param (the U4 rule) — it does **not**
  filter, because a filter that looks like a scope is how a caller comes to believe the
  store-level read is a wiki read.
- **The declaration routes gain no path segment.** `POST /ontology/types`,
  `/properties`, `/constraints` keep their paths and methods; the wiki is an **argument**
  (OW-8). This is the census-cheap half of the design and it is deliberate: three new
  per-wiki *write* paths would add three rows for no contract benefit, because the
  declaration body already has to name the wiki and `args.wikiId`-authoritative is the
  landed family convention (§14.11 clause 7).

*Home:* this clause; §14.7 clause 1; §3.1. *Cells:* T-OW-16, T-OW-17. (T-OW-19 is
§7.1's reservation cell, not a route cell.)

### OW-8 — A declaration names its wiki; an absent or unknown wiki is refused

- `payload.args` for the three declaration methods gains a **required** `wikiId`:

  ```
  { "entity":"node"|"relationship", "wikiId":"wiki-1", "name":"Person" }
  { … , "type":"Person", "name":"email", "valueType":"string", "required":true, "default":null }
  { … , "type":"Person", "property":"email", "kind":"unique" }
  ```

- **Absent `wikiId`, a non-string, or an empty string ⇒ 400 `validation_error` naming
  `wikiId`.** The envelope decodes; the *arg* is what is refused, so the refusal is the
  family's `payload.error` nesting (§14.11 clause 7), not a transport `invalid_envelope`.
- **An unknown wiki ⇒ 404 `wiki_not_found`** (the landed row; `ontology-surface-spec.md` §3.6 adds no code).
- **A reserved name is refused exactly as today**, in every wiki: the reservation is
  store-global (OW-1's last bullet, §2.3), and a wiki does **not** get to shadow a
  reserved token.
- **`caller` stays required and un-compared**; **`authorship` stays optional** (`Q5`
  unchanged). Adding a wiki term does not touch the authority boundary (§3.3).
- **The response body is unchanged in shape**: the F2 envelope, `resultVersion:2`, a
  decimal `commitToken`, and the declaration view — which now also echoes `wikiId`.
  The token is the relate commit bookmark (the landed behaviour; the `SHOULD-P1`
  two-value-spaces defect is not this proposal's to fix).
- **Idempotency, conflict and the `409` are per `(wiki, …)`** (OW-3/OW-4/OW-5), and the
  `applied:false` branch remains token-less and version-free.

*Home:* this clause; §3.5; §14.7 clause 2. *Cells:* T-OW-20, T-OW-21.

### OW-9 — The instance routes keep their args; the wiki is derived

- `POST /ontology/instances` keeps
  `{entity, type, documentId, nodeId?, edgeKey?, properties:{…}}` — **no `wikiId` arg**.
  The wiki is **the document's** (node) or **the source document's** (edge), per OW-6.
- `GET /ontology/instances` keeps `type` (required) + `page`/`pageSize` +
  `documentId`/`nodeId`, and gains **no** `wikiId`: the wiki is implied by the
  `documentId` filter when present, and the read is **type-scoped within a wiki** —
  which means the *type argument must resolve in exactly one wiki*, and an ambiguous
  name (declared in two wikis) **requires** a `documentId` filter; without one it is
  **400 `validation_error` naming the two wikis**. This is the one place the per-wiki
  split makes a previously unambiguous read ambiguous, and it is refused rather than
  guessed.
- **The per-wiki instance read is a first-class accessor**:
  `list_ontology_instances(wiki, type_name, page, page_size, document_id?, node_id?)`
  — the landed signature (`store.rs:3752-3759`) plus the wiki term. **This accessor is
  the thing `D-EX-6` priced and deferred**, and this proposal requires it (§3, OW-14).
- **A write into a wiki with `valid:false` refuses `503 engine_unavailable`** (the landed
  class), and **a sibling's `valid:false` no longer refuses this wiki's writes**
  (OW-6).
- **A tombstoned type refuses new instances in its wiki only**; existing annotations
  there stay readable (`ontology-surface-spec.md` §6.3).

*Home:* this clause; `ontology-surface-spec.md` §3.1 row 27/28, §4.4. *Cells:* T-OW-13, T-OW-22, T-OW-23.

### OW-10 — A `should`-have rule resolves against its own wiki

- **At declare time**, `appliesTo.type` must be **declared in the rule's own wiki** (or
  be a built-in token `Content`/`Fact`/`Reference`; `Community` stays refused). An
  absent or typo'd type is **400** at declare ("enumerate-or-400", §14.11 clause 3) —
  and under this proposal the enumeration is the *wiki's* registry, not the store's.
- **`required_property`'s `property` must be declared for that type in that wiki**
  (§14.11 clause 4, §14.11.1's E4-2 reading) — the same sentence, with the wiki term.
- **The derived `appliesTo.resolvable`** (§14.11 clause 3) and the view's
  **`typeResolvable`** (§14.11.1 clause 2) are computed against the **rule's own wiki**:
  `true` for a built-in token, `true`/`false` for a custom type per that wiki's
  declaration (absent or `deprecated:true` ⇒ `false`), `null` on the fact arm
  (unchanged).
- **A rule copied between wikis is not a copy of the type.** `(wikiId, ruleKey)` is
  per-wiki and terminal per key (`gnosis.md` §4.9.2); a declare in wiki B that names a type B does
  not hold is **400**, so a copy must be preceded by B declaring the type — and if B
  declares it with a **different property set**, a `required_property` rule naming a
  property B does not declare is **400**. There is **no silent inheritance and no
  "resolve against the sibling"** path.
- **Reachability, restated honestly.** `typeResolvable:false` was *unreachable through
  any v1 route* (`SH-45` E1-8) because the only way to remove a type is a store-level
  migration. Under per-wiki scope it becomes reachable **only** the same way (a
  per-wiki hard remove — OW-11), and it gains one new reachable case that is **not** a
  route: an annotation imported (§OW-15) or hand-edited into a wiki whose registry does
  not declare its type, which the import refuses up front and the boot validator reports
  as `valid:false` (OW-6).
- **The evaluation is unchanged.** The incomplete set stays derived per read
  (`gnosis.md:4.9.4`), the score, the order, the aggregates and the waiver rules are
  untouched; only **which registry the rule's type is resolved in** moves. The
  evaluator's `ShouldRegistry` (`src/relate/should.rs:419-428`) is built per wiki,
  from that wiki's declarations (`store.rs:12342-12360`), and a rule evaluation for wiki
  W reads only W's registry.

*Home:* this clause; §4.9.2/§4.9.4; §14.11 clause 3; §14.11.1 clause 2; SH-45. *Cells:*
T-OW-24, T-OW-25.

### OW-11 — Tombstone, hard remove and rename are per wiki, and the zero-instance gate counts that wiki

- **Tombstone** (`deprecated:true`): allowed per wiki; new instances **of that wiki**
  refused; that wiki's existing instances still read; `valid` stays true for it. A
  sibling's declaration of the same name is unaffected.
- **Hard remove** — the store-level operator path
  `RelateStore::hard_remove_ontology_type(wiki, entity, type)` (**no wire route**,
  §5.4) — gains the wiki term and:
  1. **refuses if any instance of the type exists in that wiki** (unchanged rule,
     narrowed to the wiki: an instance in a sibling is a *different declaration* and does
     **not** block);
  2. drops **that wiki's** compiled `ont_<entity>_<w>_<type>_*` constraints first, through
     the one measured `DROP CONSTRAINT … IF EXISTS` site;
  3. appends a migration record carrying `wikiId` beside the landed `removed:{…}`
     payload (the record shape is otherwise unchanged);
  4. removes the declaration plus its per-type properties/constraints **from that wiki's
     record only**;
  5. leaves `GET /wikis/:id/ontology` serving the reduced counts, and
     `GET /ontology`'s `wikis[]` entry reflecting them.
  The schema DDL and the registry write share one transaction, so a rollback restores
  the dropped constraint.
- **Rename** — `migrate_rename_ontology_type(wiki, entity, from, to)` — gains the wiki
  term; the re-label statement moves rows **from and to the wiki-scoped labels**
  (`Ont_<entity>_<w>_<from>` → `…_<to>`), the refusal set is unchanged (including the
  target-identity `409`), and the "target identity already exists under `to`" check is
  per wiki: the same graph identity cannot hold **two** annotations in one wiki, but a
  sibling's annotation of the same identity is a different row under a different label
  and is untouched.
- **The reserved seven remain undroppable and un-shadowable by any wiki**
  (`ontology-surface-spec.md` §5.5, unchanged). A wiki does not get a private reserved set.
- **The migration-record `kind` set grows by exactly one** (`wikiScope`, §5.1). The
  `removed` and `renamed` payloads gain a `wikiId` field **additively**: a record without
  one is a pre-proposal record and is read as store-wide (it was). `labelScope` is
  **no longer produced** — `wikiScope` performs its step (§5.6) — and its existing
  records stay readable.

*Home:* this clause; `ontology-surface-spec.md` §6.2–§6.3, §12.1/§12.2. *Cells:* T-OW-26, T-OW-27, T-OW-28.

### OW-12 — `§4.2.8`'s manual override is per wiki, and it is what "declare an ontology" means

- **Declaring a type, a property or a constraint *is* the manual declaration** of a
  schema fact: no automatic computation proposes one, none can overwrite one, and
  there is no inference surface that could derive a type. `§4.2.8`'s rule
  (`gnosis.md:394-443`) therefore applies exactly, with the wiki as the declaration's
  scope: **an agent/user declares the ontology of one wiki, and no automatic path
  (including an import, a fork or a sibling's declaration) can overwrite it.**
- **The fork is the one exception and it is not an override of a declaration** — it
  *moves* an existing store-global declaration into each wiki, once, at open, recording
  it (OW-16). After the fork, no path re-reads the store-level record for declarations.
- **The import restores a wiki's ontology** (OW-15) and is the second caller that writes
  declarations *in bulk*; it obeys the same rules as a declaration (reserved names,
  grammar, the `409`, the content hash) and **refuses rather than overwrites** a
  declaration that already exists with different content.
- **Manual override precedence** (`gnosis.md` §4.2.8.4) is per wiki: a wiki's declaration wins over
  anything the store-level or a sibling's state might suggest, and the only way a
  sibling's vocabulary reaches this wiki is the fork (once) or an operator running the
  same declaration there.

*Home:* this clause; `gnosis.md:4.2.8`, §4.9.3. *Cells:* **none of its own**, and that is
stated rather than padded: it is a *characterisation* of the declaration surface, whose
cells are T-OW-2 (a declaration is per wiki and no sibling sees it), T-OW-7 (a
redeclaration is a no-op, never an overwrite) and T-OW-40 (a fork copies; it does not
overwrite).

### OW-13 — Status is per wiki in its *values*, one key in its *shape*

- `GET /engine/status`'s `ontology` key **keeps its shape and its required presence**
  (`{version, valid, counts}`), and gains **one additive sub-key**:
  `wikis:[{wikiId, version, valid, counts}]`, the same derived array as OW-7's store
  read (one producer, one projection, so the two cannot disagree).
- **The values are the store-level reading** of OW-7: `version` = the highest per-wiki
  version, `valid` = the conjunction, `counts` = the four per-wiki sums. A store with no
  wiki registry projects `{version:0, valid:true, counts:{…0}, wikis:[]}` — the landed
  empty-registry projection, with one more key.
- **The `Degraded` rule becomes per wiki and the producer states which:** `state:
  "Degraded"` with the fixed sentence *"the ontology registry is invalid"* is emitted
  when **any** wiki is invalid, and the `ontology.wikis[]` entry names the offending
  wiki. A healthy wiki's own read stays `valid:true`; the **engine** is Degraded because
  the store contains an invalid registry — that is a store-level honesty claim, and it
  is what keeps `Ready` from meaning "some wikis are fine".
- `EngineStatus` and the six frozen `EngineSubsystems` flags are **untouched** (`ontology-surface-spec.md` §6.5);
  no seventh flag.
- **The four golden sites move in the same unit** as the additive key: the three V-8
  literals in `tests/wire_conformance.rs:1159-1210`, the
  `health_report_shape_frozen` key set (`:1278-1306`), and the three live key-set
  assertions (`tests/auth_transport_conformance.rs:2836-2853`,
  `tests/props_auth.rs:2924-2941`,
  `tests/blind_auth_transport_greens.rs:1911-1929`).

*Home:* this clause; `ontology-surface-spec.md` §6.5; `engine-wire-contract.md` §14.7 clause 3. *Cells:* T-OW-31, T-OW-32.

### OW-14 — The export carries this wiki's ontology definitions **and** its instances

*(This clause **reopens** `D-EX-5` and `D-EX-6`; both are dated records from the moment
this clause is ruled, and neither is amended in place.)*

- **What replaces the store-scoped summary:** the artifact's `ontology` block becomes
  **the wiki's own registry**, in the export's **own snake_case head** (the divergence
  WX-5(v) pinned stays pinned — the `GET /ontology` body is camelCase and this is not
  it):

  ```json
  "ontology": {
    "version": 3, "registry_schema_version": 4, "wiki_term": "wiki_1", "valid": true,
    "node_types": [...], "relationship_types": [...], "properties": [...],
    "constraints": [...], "counts": {...}
  }
  ```

  with **every declaration's name and definition** — because under OW-1 this is *this
  wiki's* vocabulary and carrying it discloses nothing about another wiki. That is
  exactly the ground F-5 removed it on, and it is now gone.
- **`valid`/`errors`:** the block carries `valid` and (when false) `errors` — the wiki's
  own — because a consumer restoring the artifact must know whether it is restoring a
  sound schema. This reverses WX-6's "no `valid`, no `errors`" **for the per-wiki read
  only**, and the reason is the same one: it is no longer a cross-wiki disclosure, and a
  definition set without its validity is a claim the artifact cannot support.
- **Instances travel**, as a **new item kind** `instance` in the item stream (legal
  because the stream is open by `kind` — `WX-5`/T-EX-18; a consumer that does not know
  `kind` ignores the item, and today's consumers do exactly that). Each item carries
  `{kind:"instance", entity, type, identity:{documentId,nodeId}|{edgeKey}, properties,
  wikiId}` — the `GET /ontology/instances` item shape plus the wiki — read through the
  **new per-wiki accessor** OW-9/§1.1 requires.
- **Order:** items are ordered by `(entity, type, documentId, nodeId|edgeKey)` — a
  **pinned order** the accessor must provide (the `D-EX-6` repricing named "a pinned
  order" as owed work; this is the pin).
- **`counts`** gains `instances` **only because the accessor can now count it**; the
  landed `counts{documents,facts}` is unchanged and the ontology block's own counts stay
  the four custom counts.
- **What still does not travel:** another wiki's ontology (there is none to travel), the
  store-level migration log, `registrySchemaVersion`'s *history*, derived indexes,
  embeddings, the feed, cursors. The artifact is still a **portable copy, not a restore**
  until the import lands (D-EX-7's sentence, unchanged).

*Home:* this clause; `wiki-export-review.md` WX-5/WX-6, T-EX-18.
*Cells:* T-OW-33, T-OW-34, T-OW-35, T-OW-46.

### OW-15 — The import restores the wiki's ontology and annotations, and refuses to guess

*(This clause **reopens** `WI-9`'s "writes nothing to the registry", and `D-WI-5`.)*

- **The import now writes ontology**, in the import's **one transaction** (WI-4): for
  each declaration in the artifact's `ontology` block it performs the ordinary
  declaration (reserved-name check, grammar, content hash) in the target wiki; for each
  `instance` item it performs the ordinary instance write.
- **Its refusals are the declaration surface's, not new ones:**
  - a declaration that collides with an existing **different** declaration **in the
    target wiki** ⇒ **409 `conflict`**, nothing written. In v1 this branch is reachable
    only through a **test seed**, because WI-2's precondition refuses an import into a
    wiki that already exists; the reachable case is the **in-artifact** duplicate — two
    declarations of one key **inside the artifact** — which is **400
    `validation_error`** (a malformed artifact, not a conflict with the store);
  - a name that is **reserved** ⇒ 400 (a store with an artifact that mints `:N` is
    refused);
  - a **wiki term collision** (the artifact's `wiki_term` normalises onto an existing
    live wiki's term) ⇒ **400 naming both**;
  - an `instance` item whose `type` is not in the artifact's ontology block, or whose
    identity does not resolve on the target (the document is in the artifact and was
    imported), ⇒ 400 with nothing written;
  - an `instance` item whose `wikiId` disagrees with the imported wiki ⇒ 400 (it is a
    foreign annotation, and OW-6 says it cannot be expressed).
- **It does not re-derive, re-hash or re-version silently:** the restored
  `ontologyVersion` is the artifact's `version`, the restored `versions` log is the
  artifact's (bounded at 256), and the **content hashes are recomputed** from the
  restored declarations — they are a function of the key, so recomputation is the only
  sound choice and it is stated (a hash carried in an artifact is provenance, not
  authority).
- **`wiki_term` is recomputed on the target** from the restored `wikiId`; if the target
  already holds a wiki with that term, the import refuses **before** writing (the
  precondition, not a rename).
- **The labels and compiled constraints are created by the ordinary declaration path**,
  so the import cannot create a native schema the declaration surface would not.
- **`INIT_CONSTRAINTS` are satisfied by the import's id/counter rules** (WI-3,
  unchanged); custom constraints are now created *by* the import, so the closed
  validation set for an import gains the **custom** constraints — and that is the one
  place where the import's validation set grows, stated rather than discovered.

*Home:* this clause; `wiki-import-review.md` WI-4/WI-9/WI-12. *Cells:* T-OW-35, T-OW-36,
T-OW-37, T-OW-38, T-OW-39.

### OW-16 — An existing store is forked at open, in one transaction, and recorded

*(The migration algorithm, its rules, its refusals and its rollback are §5; this clause
is the contract sentence.)*

- On a **durable open**, after the registry load and **before** the boot validator
  (`store.rs:822-885`'s order), when the store-level record says `layout:'per-wiki'`
  and **no** per-wiki record exists, the engine **forks**: for every wiki in the store it
  writes one `ontology_registry_wiki` record carrying **a full copy** of the landed
  declarations (types, properties, constraints, `versions`, `version`), **rewrites every
  `contentHash`** to the wiki-bearing preimage, and **re-labels every annotation row**
  and **re-creates every compiled constraint** under the wiki-scoped label/name scheme
  (§5.2). Then it records **one** `wikiScope` migration and writes the format **4**.
- **It is one relate transaction**: a fault rolls back the records, the relabels and the
  DDL together, and the next open is a clean first attempt (the `labelScope` precedent,
  §6.3).
- **It is idempotent**: a store already at `layout:'per-wiki'` **with** per-wiki records
  is a no-op (no second fork, no second record, no version bump).
- **It is fail-closed**: a store where a per-wiki record exists **and** the store-level
  record still carries declarations (a half-forked store, or a fork that was interrupted
  by a build that did not share the transaction) is **corruption** — the open refuses,
  the durable-store precedent (§2.5: `open` = recover-or-refuse). It never guesses which
  side is authoritative.
- **The fork refuses to lose a declaration, a rule's target, or an annotation.** The
  rule is *copy every declaration to every wiki that exists at fork time* (§5.2), so a
  type that has instances in one wiki — or in two — or in **none** but is the target of a
  `should` rule — exists in every wiki afterwards, and no old read changes its answer.
- **`provident-graph/1` and the durable-store format do not move.** This is a **registry
  record-format bump (3 → 4)** and a **data migration at open**, not a change to the
  store's on-disk format and not a change to the pushed document body.

*Home:* this clause; §5 of this record; `ontology-surface-spec.md` §6.1/§6.3; `durable-store-spec.md` §2.5. *Cells:* T-OW-40,
T-OW-41, T-OW-42, T-OW-47.

### OW-17 — The settings namespace and the ontology namespace stay separate

- A settings record's identity is **`(wikiId, settingKey)`** and its `schemaId` is an
  **opaque consumer string** the engine compares for equality and nothing else
  (`wiki-compilation-settings-review.md` **WCS-4**/**INV-1**). The ontology's identity is
  `(wikiId, entity, name)`. **They are two namespaces with two grammars, and no engine
  path joins them.**
- **The only `schemaId` collision that can exist is within a wiki**, and it is not a
  collision at all: the unique key is `(wikiId, settingKey)`, so two keys may carry the
  same `schemaId` in one wiki and a `schemaId` in wiki A cannot collide with one in wiki
  B. That was true **before** this proposal (the settings record was already
  wiki-scoped) and this proposal does not change it.
- **They must not be reconciled.** Making `schemaId` name an ontology entry would (i)
  make the engine interpret a consumer schema — refused by `WIKI-COMPILATION-REFUSED`
  (§14.12) — and (ii) create a second source of truth for "what this wiki's schema is".
  The consequence is stated: **a consumer cannot infer "this wiki's ontology implements
  schema X" from a settings record**, and must not try.
- **The per-wiki ontology does make one new question askable and it is refused:** whether
  a settings record may *constrain* the ontology (a per-wiki default property, a
  required type). **No** — settings are consumer payload; the ontology is the engine's
  declarations; nothing in v1 reads one to validate the other.

*Home:* this clause; `wiki-compilation-settings-review.md` WCS-4/INV-1; §14.12. *Cells:*
T-OW-45.

---

## 4. Data model

### 4.1 The two records

| record | label / key | fields | written by |
| --- | --- | --- | --- |
| **per-wiki registry** | `:Meta{name:'ontology_registry_wiki', wiki_id}` — one per wiki | `version`, `types`, `properties`, `constraints`, `versions`, `migrations` (each a JSON text field), `registry_schema_version` | the declaration path, the instance path (dirty flag only), the three store-level migrations, the import, the fork |
| **store-level record** | `:Meta{name:'ontology_registry'}` — exactly one | `registry_schema_version`, `layout`, `migrations` | the fork, every migration, the open's format check |

**The per-wiki record keeps the landed field set and the landed JSON shapes** — the
`OntologyTypeDeclaration` / `OntologyPropertyDeclaration` /
`OntologyConstraintDeclaration` / `OntologyVersionEntry` serde shapes
(`src/ontology.rs:179-224`, `:641-686`, `:205-224`) — with **one addition**: every
declaration gains a `wikiId` field. It is not a compatibility risk: **no per-wiki record
exists before the fork**, so there is no older per-wiki form to parse, and the store-level
record's declarations are read by the fork (which rewrites them) and by nothing else
afterwards. The `wikiId` on a *declaration* is denormalised from the record's key; it is
**not** a second source of truth, and §6.4's validator asserts the two agree.

### 4.2 Identity, uniqueness, and what is derived

| thing | identity | uniqueness enforced by | derived? |
| --- | --- | --- | --- |
| per-wiki registry | `(name, wiki_id)` | `MERGE` under `ontology_lock` + §6.4 duplicate detection (**no DDL**, §1.3 item 1) | no |
| type declaration | `(wiki, entity, name)` | the record's own array + the declaration's transaction | no |
| property declaration | `(wiki, entity, type, name)` | same | no |
| constraint declaration | `(wiki, entity, type, property, kind)` | same + relate's native create gate | no |
| annotation row | `(wiki, entity, label, identity)` | the `MERGE`'s identity pattern | no |
| compiled native constraint | the name `ont_<entity>_<w>_<type>_<prop>_<kind>` | relate's catalog | **derived, rebuildable from the declaration** |
| `versions` log (per wiki) | append-only, bounded 256 | the record | no |
| store-level `wikis[]` array | `wikiId` | — | **derived per read** (one label scan) |
| status `ontology` | — | — | **derived per read** from the same producer |
| the wiki term `<w>` | derived from `wiki_id` (OW-5) | collision check at declare/fork | **derived, cached in the record's `wikiTerm` echo only on the wire** |

**No new stored index.** The `wikis[]` array and the status projection scan the
`ontology_registry_wiki` label; the annotation reads scan one wiki-scoped label. If a
`(wiki, type)` count index is ever wanted it is a derived, rebuildable artifact under
`§4.2.7.2`'s rule — not this proposal.

### 4.3 The in-memory shape

The three `Mutex<Vec<…>>` snapshots (`store.rs:4512-4525`) become
`Mutex<BTreeMap<WikiId, WikiRegistry>>` (or an equivalent lazy per-wiki load), because
three callers read them and every one of them is wiki-scoped after this proposal:

- `ontology_registry()` → the store-level body (sum + `wikis[]`) — one pass over the map;
- `ontology_status()` → the same values, so the route and the status cannot disagree
  (the landed property, `ontology-surface-spec.md` §6.5);
- `should_registry(wiki)` → that wiki's `node_types`/`properties` (OW-10);
- the boot validator → per wiki (OW-6);
- the dirty flag → **per wiki** (`ontology_dirty: BTreeSet<WikiId>`), so one wiki's write
  never re-sweeps a sibling's annotations. The L8 budget (≤250 ms at 1k, ≤5 s at 10k per
  sweep) is **per wiki** afterwards, which is strictly cheaper in a multi-wiki store and
  unchanged single-wiki.

---

## 5. Migration

### 5.1 The format, the kind, and the range

- **`registrySchemaVersion` 3 → 4.** Format 4 is: the per-wiki record layout (OW-1), the
  wiki-bearing preimage (OW-3/4/5), the wiki-scoped label and compiled name (OW-5), the
  `wiki_id` column on annotations (OW-6), and the `wikiScope` migration kind.
- **The readable range becomes `1..=4`**: `REGISTRY_SCHEMA_VERSION_LEGACY` stays **1**;
  `REGISTRY_SCHEMA_VERSION_CURRENT` and `…_MIGRATED` become **4**. A store recorded at
  1/2/3 is advanced at open; a **4 → 4** record is written by a later per-wiki hard
  remove or rename (the R9 rule, unchanged).
- **A new migration kind `wikiScope`** joins `hardRemove|rename|labelScope`
  (`src/ontology.rs:698-720`). It is the **only** new `kind`; the `versions` `op` set
  stays `add|tombstone` (`ontology-surface-spec.md` §6.1's rule that a migration is not a third `op`).
- **The payload** (additive beside the landed three):

  ```
  { kind:"wikiScope", at, schemaVersionFrom:3, schemaVersionTo:4,
    wikiScope: {
      terms:        [{wikiId, wikiTerm}],
      forked:       [{wikiId, types, properties, constraints, instances, version}],
      hashes:       { from:"legacy", rewritten: <n> },
      labels:       { moved: <n>, legacyLabels: [...],
                      nativeConstraints: [{name, outcome:"dropped"|"inert", detail}],
                      recreated: [...], reconciled: [{from, to, wikiId, entity, type, property, kind}] },
      refusedTerms: []            // non-empty only on a refusing open
    } }
  ```

  It is the **operator** record — read by `RelateStore::ontology_migrations()`, adding
  **no `GET` key and no route** (§6.3's posture).

### 5.2 The fork algorithm (one transaction, at open, before the validator)

**Preconditions.** The store-level record exists and reads `layout` absent-or-`'per-wiki'`
and `registry_schema_version ∈ 1..=3`; **no** `ontology_registry_wiki` record exists; the
landed store-global record carries a declarations payload (a store with nothing to fork
still writes the layout and format but records zero counts — the `labelScope` zero-count
precedent).

1. **Enumerate the wikis.** Every `:Wiki` row **union** every `wiki_id` appearing on a
   `:Doc` row. The union is **defensive, not measured**: the landed create path refuses a
   document without its wiki (`create_document_tx` calls `require_wiki_on`,
   `store.rs:5064`), so the two sets are equal on any store this build wrote. The union is
   there because a **hand-edited or older store** can hold a `:Doc` whose `:Wiki` row was
   removed while its rows remain, and a fork that dropped those wikis' vocabulary would
   strand their data — the one error a fork cannot make. Zero wikis ⇒ no per-wiki record
   is written, the format still moves and the record still states the move (zero counts).
2. **Derive every term** (OW-5) and **refuse the open** if two live wikis normalise onto
   one term — the one case the normalisation rule cannot resolve without renaming a
   wiki, which is out of scope (`refusedTerms` names both).
3. **Copy every declaration to every wiki** — `types`, `properties`, `constraints`,
   `version`, `versions` (bounded 256). **The rule is copy-all, and the three reasons are
   decisive:**
   - *fork-per-use* (only the types a wiki's instances use) **strands every type that has
     no instances but is the target of a `should` rule**, turning a live rule's
     `appliesTo.resolvable` from `true` to `false` and silently changing what the
     incomplete view reports — an old read changing its answer, which a fork must never
     do;
   - *fork-per-instance with a refusal for a type that has instances in two wikis* makes
     old data **unreadable** in one of the two wikis (the type exists in A, not in B, but
     B holds annotations of it) — the fork would produce a `valid:false` wiki from a
     `valid:true` store, which is data loss by migration;
   - *copy-all* loses **nothing**, costs **N × the registry bytes** (a bounded, small
     number: declarations are metadata, and the 256-entry log is the largest term), and
     leaves **no wiki holding a vocabulary it did not already have** — every wiki could
     use every declaration before the fork, and every wiki still can.
   The cost, stated: each wiki inherits vocabulary it does not use and can prune with a
   tombstone or a hard remove at its own pace. That is an **operator** choice, not a
   silent asymmetry.

   **And the state the question is really about — "a type that is now only in one wiki" —
   cannot be produced by the fork, and is not an error afterwards.** Because the fork
   copies all, the post-fork store has no wiki whose annotations reference a type it does
   not hold. The state can arise **later** in exactly two ways, and both are defined:
   (i) a per-wiki **hard remove** in wiki B — which refuses while any **B** instance
   exists (OW-11), so it cannot strand an annotation, and leaves A's declaration and A's
   annotations untouched; (ii) a **new** declaration in A after the fork, which B simply
   does not have — and B holds no annotations of it, because an annotation's wiki is the
   document's and an annotation written through the instance route resolves its type in
   that same wiki. The only way to reach "annotations without a declaration" is a hand-
   edited store or an out-of-band import fragment, and that is the `ontology-surface-spec.md`
   §6.4 data inconsistency (`valid:false` for that wiki), reported, never silently repaired.
4. **Rewrite every content hash** to the wiki-bearing preimage (OW-3/4/5) and count the
   rewrites for `hashes.rewritten` (§1.3 item 4 — a stale preimage would make every
   redeclaration a `409`).
5. **Re-label every annotation row** by its *document's* wiki: read the row's identity,
   resolve the document (a node annotation's `doc_id`; an edge's `src_doc`), then

   ```cypher
   MATCH (v:<legacy label> { …identity… })
   SET   v:<wiki-scoped label>, v.wiki_id = $wiki
   REMOVE v:<legacy label>
   ```

   — a re-label, so identity and values are preserved (the M2/B1 shape). A row whose
   document cannot be resolved is an **orphan**: it has no wiki to be assigned to, so it
   cannot be relabelled and is **reported at the store level**, not deleted (`ontology-surface-spec.md` §6.4's
   orphan rule, unchanged: *"orphans are reported … not silently deleted"*).
6. **Drop and recreate the native constraints.** Every legacy compiled name
   (`ont_<type>_…`, `ont_<entity>_<type>_…`) is dropped through the one measured
   `DROP CONSTRAINT … IF EXISTS` site and recreated as
   `ont_<entity>_<w>_<type>_<prop>_<kind>`, each recorded `dropped`/`inert` — **inert is
   the honest fallback** (a relate policy refusal leaves the old name owning the schema
   and the record says so; §5.4's inert rule, unchanged). A **`unique`/`exists`/`key`
   that cannot be recreated under the new name does not silently vanish**: the
   declaration is served with the constraint and the record's `inert` entry names it —
   the declaration is never dropped to make the migration green.
7. **Write the per-wiki records**, the store-level record (`layout:'per-wiki'`,
   `registry_schema_version:4`, `types`/`properties`/`constraints`/`versions`/`version`
   **removed** from it), the `wikiScope` record, and bump the format — all in the same
   transaction.

**Idempotency:** a reopen after step 7 sees `layout:'per-wiki'` + per-wiki records ⇒
no-op. A reopen after a **rollback** sees the pre-fork state ⇒ a clean first attempt.

### 5.3 What the operator sees

An operator gets five independent views, and they are stated so that "the migration
worked" is checkable without reading `src/`:

1. **`ontology_migrations()`** — the `wikiScope` record's `forked[]` (per-wiki counts),
   `hashes.rewritten`, `labels.moved`, `nativeConstraints[]`, `reconciled[]`.
2. **`GET /ontology`** — the store-level `wikis[]` array with each wiki's `version`,
   `valid` and four counts; `registrySchemaVersion: 4`.
3. **`GET /wikis/:id/ontology`** — one wiki's full body, including `wikiTerm` and
   `errors`.
4. **`GET /engine/status`** — `ontology.wikis[]`, and `Degraded` (with the fixed
   sentence) iff any wiki is invalid.
5. **`SHOW CONSTRAINTS`** — the physical truth: the legacy `ont_*` names are gone, the
   wiki-scoped ones are present, and an `inert` entry in the record names any constraint
   that could not be replaced.

**A `state_report`-style summary, spelled:** the record answers *what moved* (per-wiki
copies, relabelled rows, hash rewrites), the reads answer *what is now true*, and
`SHOW CONSTRAINTS` answers *what is enforced*. A migration that claims a relabel without
the row count, or a recreate without the catalog, is not acceptable — the M1/M2
precedent ("the drop is asserted against the schema, never against our own record
alone").

### 5.4 Refusals, and the half-forked store

| condition | outcome |
| --- | --- |
| `layout` absent while per-wiki records exist | **corruption** — refuse the open |
| recorded format **4** while `layout` is absent | **corruption** — refuse the open (a format-4 store's layout is not optional) |
| `layout:'per-wiki'` while the store-level record still carries `types`/`properties`/`constraints` | **corruption** — refuse the open (a half-forked store; never guess which side is authoritative) |
| two live wikis normalise to one wiki term | **refuse the open**, `refusedTerms` names both; a wiki rename is out of scope |
| an annotation row whose document cannot be resolved (orphan) | **not fatal** — reported; the row is left in place (the §6.4 orphan rule) |
| two per-wiki records for one wiki | **data inconsistency** for that wiki (`valid:false`), not a refused open (the store is readable; the record says which wiki) |
| a `DROP CONSTRAINT` policy refusal | **inert**, recorded with relate's own text; the open proceeds and the declaration is served with the record naming it |
| any other DDL or write fault | **rollback**; the open refuses; the next open is a clean first attempt |

### 5.5 Rollback, and the downgrade rule

- **Rollback is restore-the-checkpoint.** The durable store's `open` is
  recover-or-refuse (`durable-store-spec.md` §2.5) and the checkpoint taken before the
  unit's first forked open is the only rollback artefact. A forked store's pre-fork shape
  is **not** reconstructed by any code in v1.
- **A downgrade is unsupported, and the mechanism is stated, not assumed.** An older
  binary opening a forked store reads the store-level record at
  `registry_schema_version: 4`, which is above its readable range, so it serves the §6.4
  data inconsistency (`valid:false`, the legacy floor 1) rather than accepting a value
  above the range — and its declaration queries match `name:'ontology_registry'`, which
  after the fork carries **no declarations**, so it cannot read a *partial* registry as
  if it were complete. What it **can** do is accept a declaration into a store-level
  record that this build ignores. That is a **recorded residual (R-OW-7)**, and the
  operational rule is: **never run a pre-4 binary against a forked store**; the format
  number detects the mistake, it does not prevent it.
- **`unfork` is refused in v1** and priced as A-OW-6: a re-globalising migration would
  have to reconcile N declarations of one name into one — refusing on disagreement, which
  is exactly the case the fork exists to allow. It would be a lossy migration by
  construction.

### 5.6 The landed migrations this subsumes, and the per-wiki story for each

A store can arrive at this proposal in four states, and the fork must be correct for all
four. The rule is: **`wikiScope` is the only producer, and it performs every earlier
migration's work in its own pass.**

| arriving state | what the fork does | what happens to the landed record |
| --- | --- | --- |
| **format 3** (entity-scoped labels, the `labelScope` migration already run) | fork + wiki-scope relabel + hash rewrite | `labelScope` records stay **readable** in the log; no new one is written |
| **format 1 or 2** (the pre-B1 shared `:Ont_<type>` label, possibly pre-A1 type-scoped constraint names) | fork + **entity-scope** relabel **and** wiki-scope relabel in one pass (the row's own `entity` discriminator still decides `node`/`rel`), + hash rewrite + legacy-name reconcile (pre-A1, A1, pre-B1 and B1 forms) | the store never records a separate `labelScope`: **`wikiScope`'s `labels.legacyLabels` names every legacy form it moved, so the move the 3→3 record used to state is stated here at 1/2 → 4** |
| **`layout:'per-wiki'` with per-wiki records** | **no-op** (idempotent) | unchanged |
| **half-forked** (per-wiki records **and** a store-level record still carrying declarations) | **refused open** (§5.4) | — |

- **`labelScope` is subsumed, not deleted.** Its `kind` stays in the enum and its records
  stay readable — a log entry is history and deleting it would be a second, silent
  migration. What changes is that **no build after this proposal produces one**: the
  entity-scope move is one of the steps `wikiScope` performs, so a format-1/2 store's
  first open writes **one** record (`1/2 → 4`) instead of two (`1/2 → 3`, then `3 → 4`).
  A store already at 3 keeps its old `labelScope` record and gains a `wikiScope` one
  (`3 → 4`).
- **The two constants' semantics are unchanged and their values move together**:
  `REGISTRY_SCHEMA_VERSION_CURRENT` is what a **new** store's record is born at (4), and
  `REGISTRY_SCHEMA_VERSION_MIGRATED` is what a migration **writes** (4) — the R9
  distinction ("born current" ≠ "moved to current") survives, with both reading 4. The
  readable range is `LEGACY(1)..=MIGRATED(4)`.
- **A `3 → 4` on a later per-wiki hard remove or rename is still `4 → 4`** (the R9 rule:
  a migration on a store already at the current format records the same number, because
  the record shape it writes is the one it already carries).
- **The per-wiki story for each landed record payload:** `removed` gains `wikiId`;
  `renamed` gains `wikiId` and its `moved` counts only that wiki's relabelled rows;
  `labelScope` is produced no more; `wikiScope` is new and carries `terms`, `forked`,
  `hashes`, `labels`. All four remain readable by `ontology_migrations()`; a record with
  no `wikiId` is a pre-proposal record and is read as store-wide (it was).

---

## 6. Wire surface

### 6.1 The route table delta

| # | verb + path | handler | mutating | request | success body |
| --- | --- | --- | --- | --- | --- |
| 42 | `GET /wikis/:id/ontology` | `wiki_ontology_read_handler` | no | none (no body) | plain JSON, the wiki's registry (OW-7) |

**Row numbering is relative, and it is stated before the table.** Every number here is
**this branch's tree** (41 rows). `GET /wikis/:id/export` — **approved at gate 1,
unit pending authorisation** — also nominates **row 42** on this same tree
(`docs/decisions.md`'s `WIKI-EXPORT-APPROVED` row; `wiki-export-review.md` §3), and
`POST /wikis/:id/import` nominates row 46 on the export unit's tree. **Whichever unit
lands first takes the next free row**, and this proposal's route becomes 43 if the
export lands first (the export review's own F-18 ordering rule). The **delta** is
invariant — `+1` row, `+1` distinct path, `+1` registration, `+1` non-exempt AUTH row,
`+4` executed — while the absolute numbers are not; the unit re-derives them at red time
and this record's literals are marked **relative to 41**.

Appended after the last landed row, so every landed row keeps its position and bytes. The
guards that exist on this branch are: `route_bijection_table_size`'s `table.len() == 41`
(`tests/gnosis_server_conformance.rs:347`) — **⇒ 42**;
`route_bijection_paths_pairwise_distinct` (`:352`) — still a bijection, since the new
path carries one verb; and
`route_bijection_pregrowth_rows_keep_their_positions`
(`tests/a2_override_routes_conformance.rs:668`), which asserts the append rule. **Note on
a dangling reference:** that guard's docstring points at
`tests/u4_cursor_paged_reads_conformance.rs:2445-2466` for the index-wise half, and **that
file is not present on this branch** — a pre-existing test-record defect, not this
proposal's to fix, recorded here so a reader does not go looking for it and conclude the
guard was lost. `route_bijection()` **41 → 42**; live `router()` **36 → 37**; distinct
paths **35 → 36**; non-exempt AUTH rows **40 → 41**. **`ENGINE_ENDPOINTS` stays 11** (this
is not a CRUD path and not an override row).

**The six landed ontology rows do not move.** `GET /ontology` keeps row 23 and its
position; the three declaration rows (24/25/26) and the two instance rows (27/28) keep
their paths, methods and handler names; their **args** gain `wikiId` (declarations) or
nothing (instances).

### 6.2 Bodies and spellings

- **New bodies stay camelCase** (§3.2's rule for new wire bodies); the export's
  ontology block stays **snake_case** (the WX-5(v) divergence, unchanged).
- **`wikiId` is camelCase on the wire and `wiki_id` in the store** — the landed
  `wiki_id`/`wikiId` split, unchanged.
- **`wikiTerm`** is a new camelCase key, served on the per-wiki body and in the
  export's ontology block as `wiki_term`.
- **`GET /ontology`** keeps every landed key and gains `wikis` (§OW-7). Its
  `registrySchemaVersion` moves to **4**.
- **An unknown query param is ignored** (the U4 rule); a stray `wikiId` on
  `GET /ontology` does not filter (§OW-7).

### 6.3 Refusals: no new §11 row, and the placement rule

| case | outcome | home |
| --- | --- | --- |
| absent/empty/non-string `wikiId` on a declaration | 400 `validation_error` naming `wikiId` | `payload.error` in the F2 envelope |
| unknown `wikiId` | 404 `wiki_not_found` | the landed row |
| declaration into a wiki whose registry is `valid:false` | **allowed** (repair path, §6.4) | — |
| instance write into a `valid:false` wiki | 503 `engine_unavailable` | the landed class |
| instance write whose type is tombstoned **in that wiki** | 400 `validation_error` | §6.3 |
| `GET /ontology/instances` with a type name declared in two wikis and no `documentId` | 400 `validation_error` naming both wikis | OW-9 |
| a `should` rule naming a type absent **from its own wiki** | 400 `validation_error` | §14.11 clause 3 |
| a wiki-term normalisation collision | 400 `validation_error` naming both wikis | OW-5 |
| durable commit failure | 503 `persistence_unavailable` | §11's 22nd row |

**`StoreError` stays 24 variants, `code_table()` stays 24 rows, `wire_code()` gains no
arm.** "Unknown wiki" is the landed `wiki_not_found`; "no wiki term" is a
`ValidationError`. No new code — the discipline §3.6 already fixed.

### 6.4 One consumer obligation, stated

`GET /ontology`'s body gains `wikis[]` and its counts change **meaning** (store totals
over per-wiki registries instead of one registry's). A consumer that read
`counts.nodeTypes` as "the store's types" gets **the same number** in the common case (one
wiki) and a **sum** in the multi-wiki case — which is the honest reading of the same key.
The obligation is: **a consumer that wants one wiki's ontology must call
`GET /wikis/:id/ontology`**, and a consumer that reads `counts` must not treat it as
disjoint from the built-ins. This is recorded in the wire appendix's next revision
(§14.7 gains a clause; this branch does not edit it — the unit does, in the same commit
as the route, per the F2 additive-goldens rule).

---

## 7. Census

### 7.1 Every figure that moves

| figure | before | after | why |
| --- | --- | --- | --- |
| `route_bijection()` rows | **41** | **42** | OW-7's appended read |
| distinct paths | **35** | **36** | one new path |
| live `router()` `.route(` | **36** | **37** | one registration |
| non-exempt AUTH rows | **40** | **41** | the new read is non-exempt |
| AUTH executed | **267** | **271** | four new cells (§7.3) |
| AUTH caps | **400** | **400** | re-budgeted, `B_AUTH_IM47` (§7.3) |
| `registrySchemaVersion` | **3** | **4** | OW-5/OW-16 |
| readable format range | `1..=3` | `1..=4` | §6.1 |
| migration `kind` set | 3 | **4** (`wikiScope`) | OW-16 |
| per-wiki registry records | 0 | **one per wiki** | OW-1 |
| annotation labels | `Ont_<entity>_<type>` | `Ont_<entity>_<w>_<type>` | OW-5 |
| compiled constraint names | `ont_<entity>_<type>_<prop>_<kind>` | `ont_<entity>_<w>_<type>_<prop>_<kind>` | OW-5 |
| export item kinds | 2 (`document`, `fact`) | **3** (`+instance`) | OW-14 |

**Unmoved, and asserted as unmoved:** `INIT_CONSTRAINTS` **7**; `RESERVED_ROUTE_COUNT`
**22**; `RESERVED_WIRE_CODE_COUNT` **22**; §11 code table **24**; `StoreError` **24**;
closed `/changes` `kind` set **21**; `ENGINE_ENDPOINTS` **11**; `BATCH_METHODS` **8**;
`MAX_VERSION_ENTRIES` **256**.

**`RESERVED_ROUTE_COUNT` / `RESERVED_WIRE_CODE_COUNT` do not move, and no code is
added.** The reserved 22/22 are the *pre-ontology* set the constants pin
(`src/ontology.rs:124`, `:307`); the ontology family appended its rows beside them and
this proposal appends one more beside them. **Prefer none, and none is needed:** every
refusal above is an existing class (§6.3).

### 7.2 The test sites that count, assert or assume the global registry

The durable artifact is this list, not the numbers.

**Route / auth census (parsed literals and loops):**

- `tests/auth_transport_conformance.rs` — `TOTAL_ROWS` (:183) `41 ⇒ 42`, `NON_EXEMPT_ROWS`
  (:186) `40 ⇒ 41`, `ROUTER_ROUTE_CALLS` (:196) `36 ⇒ 37`, `DISTINCT_PATHS` (:206)
  `35 ⇒ 36`, the `TWO_VERB_PATHS` array (:211) is **unchanged** (the new path carries one
  verb), and the request-encoding class sums (:229-247) gain **one** in the plain-JSON
  read class.
- `tests/props_auth.rs` — `NON_EXEMPT_ROWS` (:462) `40 ⇒ 41`, `AUTH_EXECUTED_TOTAL`
  (:350) `267 ⇒ 271`, the five `B_AUTH_IM44..48` caps (:292-296) re-derived so their
  **sum** still reaches `AUTH_CAP_TOTAL` (:360) **400** — the `P-IM-47` precedent (a cap
  row moves, the total does not).
- `tests/gnosis_server_conformance.rs` — `route_bijection_table_size`'s
  `table.len() == 41` (:347) `⇒ 42`; the two pairwise-distinct guards (:352, :366) stay
  true.
- `tests/a2_override_routes_conformance.rs` — the append-rule guard (:668) and its
  `IN_FORCE_ROWS` floor stay true (the new row is appended after row 41); **its
  docstring's pointer to `tests/u4_cursor_paged_reads_conformance.rs:2445-2466` is a
  dangling reference on this branch** (§6.1) and is a pre-existing defect. 

**The registry's store-global assumption (the largest set):**

- `tests/ontology_surface_conformance.rs` — **88** `.ontology_registry()` calls, of
  which every one that asserts a *store-wide* count, name or version must be retargeted
  to a wiki; the six **direct** `:Meta{name:'ontology_registry'}` reads/writes at
  `:2598`, `:2612`, `:5322`, `:5335`, `:5515`, `:5530` seed and corrupt the store-level
  record and must move to the per-wiki one (or deliberately keep the store-level record
  to test the corruption path); `reserved_set_matches_the_tree` (:176) is **unchanged**
  (the reservation is store-global); `ontology_read_empty_registry_is_version_zero`
  (:92) and `ontology_read_lists_every_reserved_builtin` (:132) are retargeted to the
  per-wiki body; `registry_survives_reopen` (:350) becomes **per wiki**;
  `legacy_shared_label_annotations_are_migrated_at_open` (:5431) gains the wiki-scoped
  label as the **second** legacy form; `hard_remove_migration_record_is_durable`
  (:3378), `a_migration_never_touches_the_reserved_seven` (:3515) and
  `status_is_never_ready_on_an_invalid_registry` (:3748) gain the wiki term.
- `tests/a2_residual_cleanup.rs` — `:494` (`registrySchemaVersion == 3` on a fresh
  store) becomes **4**; `:559`'s direct `:Meta{name:'ontology_registry'}` format write
  moves to the store-level record; `:573` (`REGISTRY_SCHEMA_VERSION_CURRENT`) and `:577`
  (`counts.node_types`) follow the new constants.
- `tests/props_ontology.rs` — `:2745`'s direct `:Meta{name:'ontology_registry'}` seed
  moves to the per-wiki record; every property of the declaration/idempotency layer gains
  the wiki term in its generator.
- `tests/a2_fact_hardening.rs` — `:764`/`:768`'s `counts.node_types` assertions gain a
  wiki.
- `tests/ontology_wire_conformance.rs` — every `GET /ontology` body assertion gains
  `wikis[]` and the format 4; the *declaration* bodies gain `wikiId`.
- `tests/ontology_live.rs` — `:1218`'s `nodeTypes` literal and the live declaration
  sequence gain the wiki argument.
- `tests/blind_ontology_facts_greens.rs` — `:1042`/`:1059` (`registrySchemaVersion`
  in a key set), `:1120`/`:2239`/`:2793` (the four-count literal), `:2802`/`:2877`/
  `:2883` (the schema-version pin) all move.
- `tests/wire_conformance.rs` — the three V-8 literals (`:1159-1210`) and
  `health_report_shape_frozen` (`:1278-1306`) gain `ontology.wikis[]`.
- `tests/blind_a2_override_routes_greens.rs`, `tests/a2_override_routes_conformance.rs`,
  `tests/a2_residual_cleanup.rs` — the status-key set assertions (`ontology-surface-spec.md` §6.5's three
  live sites) gain the sub-key.

**Explicitly unmoved (assert them unmoved):** `tests/blind_should_have_rules_greens.rs`
`:55` (`CHANGE_KINDS` 21), `tests/props_er01.rs` `:1763`, `tests/should_have_rules.rs`
`:4724` (no new `/changes` kind); every `INIT_CONSTRAINTS`-7 assertion; the
`RESERVED_*` constants; the `INIT_CONSTRAINTS` row of `reserved_set_matches_the_tree`.

### 7.3 The budget, and how the caps are held

Four new AUTH cells (the new read × the four request classes it can meet: authenticated
200, 401, 404 unknown wiki, 200 empty-wiki). `267 ⇒ 271`. The caps are held at **400** by
re-budgeting the five `B_AUTH_IM*` rows — the `P-IM-47` precedent (a cap row moves, the
total does not). The **unit** re-derives every literal at red time; this document states
the *sites*, and a reader who finds a sixth site has found a gap in this list, which is a
finding against **this** record.

---

## 8. Invariants

| # | invariant | home |
| --- | --- | --- |
| **INV-OW-1** | **One wiki, one registry, one vocabulary.** A declaration in wiki A is invisible to every read, rule, validation and write in wiki B — no route, projection, status key or migration path crosses the boundary except the fork (once) and an export/import of A's own artifact. | OW-1, OW-3–OW-6 |
| **INV-OW-2** | **No declaration is lost, and no old read changes its answer** across the fork. Every type in the pre-fork record exists in every post-fork wiki; every rule that resolved `true` still resolves `true`; every annotation reads under the same identity with the same values. | OW-16, §5.2 |
| **INV-OW-3** | **A physical rule governs only its own wiki's rows.** For any two wikis holding the same `(entity, type)` with different declarations, neither wiki's compiled `unique`/`exists`/`key` is violated, refused or made inert by the other's rows. | OW-5, OW-6 |
| **INV-OW-4** | **Reserved means reserved, in every wiki.** The 4/9 kinds, the field set, the 7 constraints, the 22 reserved routes and 22 reserved codes are identical in every wiki's reading; no wiki shadows, redefines or drops one. | OW-1, §2.3, `ontology-surface-spec.md` §5.5 |
| **INV-OW-5** | **The format is one number.** Every per-wiki body and the store-level body serve the same `registrySchemaVersion`; no wiki invents a format; a value above the readable range is `valid:false`, never a silent accept. | OW-2, §5.1 |
| **INV-OW-6** | **Idempotency survives the fork.** For every type, property and constraint that existed pre-fork, an identical redeclaration post-fork is `200 applied:false` — never a `409` — because the hash preimage moved **with** the rewrite. | OW-3, OW-4, OW-5, §5.2 step 4 |
| **INV-OW-7** | **`valid` is per wiki, and `Degraded` is store-level.** A wiki's `valid:false` never refuses a sibling's instance write; the engine still reads `Degraded` while any wiki is invalid. | OW-6, OW-13 |
| **INV-OW-8** | **The wire is unmoved except where named.** No new §11 code, `StoreError` variant, `/changes` kind, `ENGINE_ENDPOINTS` row or batch method; the six landed ontology routes keep their rows, paths, methods and handler names. | §6 |
| **INV-OW-9** | **The artifact is the wiki's.** An export of wiki W contains W's definitions, W's instances and no other wiki's name, type, property, constraint or annotation; a re-export after a successful import of that artifact is byte-identical. | OW-14, OW-15 |

---

## 9. Risks and alternatives

### 9.1 Risks

| # | risk | mitigation |
| --- | --- | --- |
| **R-OW-1** | **The hash rewrite is skipped or partial**, so every redeclaration of a pre-fork type is a `409` and the declaration surface appears broken. | INV-OW-6 is a cell over an arbitrary pre-fork store (P-OW-2); `hashes.rewritten` is asserted equal to the declaration count at fork. |
| **R-OW-2** | **The relabel misses a row** (an edge annotation whose `src_doc` is in another wiki, a node annotation on a document that was deleted between reads), leaving a legacy label that a later read never scans. | The relabel reads the **whole** `Ont_*` label space, not a per-wiki subset; the record's `moved` is the statement's own `count(v)`; a post-migration scan asserts zero legacy labels remain; orphans are reported (not deleted). |
| **R-OW-3** | **A native constraint cannot be recreated** under the wiki-scoped name (a relate policy refusal), so a wiki silently loses enforcement. | `inert` is recorded with relate's own text and served beside the declaration; the migration never drops a declaration to go green; a cell asserts the inert entry is present and the declaration still reads. |
| **R-OW-4** | **Two per-wiki records for one wiki** (no native uniqueness constraint — §1.3 item 1), so a write lands in one and a read serves the other. | The write is `MERGE` under `ontology_lock`; the boot validator and every validity read detect duplicates and serve `valid:false` naming the wiki; a cell seeds the duplicate. |
| **R-OW-5** | **Wiki-term collisions** (`wiki-1`, `wiki_1`, `Wiki-1` normalise to one term) make two wikis share a label and reintroduce the very coupling OW-5 removes. | The normalisation rule plus a collision refusal at declare and at fork; a cell drives the collision through both paths. |
| **R-OW-6** | **The fork is O(declarations × wikis) plus a full annotation relabel**, so a large store's open becomes slow or memory-heavy. | The relabel is one statement per label (the M2/B1 shape, `SET`/`REMOVE`, no per-row loop); the record counts what it moved; **a bench is owed** (§11.3) — the L8 precedent (15.67 s → 0.17 s at 1k) is the baseline to beat, and a budget is stated rather than assumed. |
| **R-OW-7** | **A pre-4 binary opens a forked store** and writes a declaration into the store-level record this build ignores — silent divergence. | The format number makes the old build serve `valid:false`; the per-wiki records use a **different name** so it cannot read a partial registry as complete; the operational rule is "never run a pre-4 binary against a forked store", and `unfork` is refused. **Recorded, not prevented.** |
| **R-OW-8** | **`GET /ontology`'s counts change meaning** (one registry's counts → a sum over wikis), so a consumer's "the store has 3 types" becomes "the store's wikis hold 3 types between them". | The key keeps its type and its reading; §6.4 states the consumer obligation; the `wikis[]` array makes the decomposition available; the goldens move in the same unit. |
| **R-OW-9** | **The per-wiki `should` registry** breaks a rule that a *store-wide* enumeration used to satisfy — a rule in A targeting a type only B declared, which today declares fine. | That declare becomes a **400 in A** — the intended correction (A cannot target what A does not hold), but it is a **behaviour change for existing rules**: the fork copies every declaration to every wiki, so **no existing rule loses its target** (INV-OW-2); only a *new* rule in A naming a B-only type is refused, and after the fork A holds every type, so even that resolves. Stated so the difference between "existing" and "new" is visible. |
| **R-OW-10** | **`D-EX-5`/`D-EX-6` reopening invalidates a landed, approved contract** (export gate 1 is CLOSED, 2026-12-22) and an in-flight unit. | The reopening is **explicit and dated** (§OW-14/OW-15 open with a supersession note), the old decisions stay verbatim as records, and the export unit's own census/goldens are re-derived in the unit that lands the change — with the item stream's `kind` openness making the addition **non-breaking by construction** (§1.3 item 8). |

### 9.2 Alternatives (priced, and refused or parked)

| # | alternative | why it is not taken |
| --- | --- | --- |
| **A-OW-1** | **`?wikiId=` on `GET /ontology`** instead of a new path | Zero census movement — and the wiki becomes an **optional filter** on a store-level path, so an omitted parameter silently means "all wikis". Every other per-wiki read in the engine is path-scoped (§1.3 item 7); the cheapness buys the one ambiguity the ruling exists to remove. **Parked, not refused:** if the route census is the binding constraint, this is the fallback, and the cost is the ambiguity. |
| **A-OW-2** | **Store-global constraints, per-wiki types/properties** (format stays 3, no physical migration) | Cheapest of all — and wrong: one wiki's `exists`/`key` judges a sibling's rows (OW-5's reason). It is the M1 defect at the wiki axis, and B1's landing is the precedent that says a shared physical artefact must carry the discriminator. |
| **A-OW-3** | **Fork-per-use** (each wiki gets only the types its instances use) | Smaller records, and it **strands a type that has no instances but is a `should` rule's target** — a live rule's `resolvable` flips to `false`, silently changing what the incomplete view reports. An old read changing its answer is exactly what a fork must not do (INV-OW-2). |
| **A-OW-4** | **Refuse the fork when a type has instances in two wikis** | "Cleanest" and worst: one of the two wikis becomes `valid:false` **because of the migration**, i.e. data loss by migration. |
| **A-OW-5** | **A store-global index record** listing per-wiki registries | A second stored place where "which wikis have an ontology" lives; either authoritative (so the per-wiki records are not) or derived-and-drifting. `§4.2.7.2`, and `WX-6`'s own warning. |
| **A-OW-6** | **An `unfork` migration** (re-globalise by union) | It must reconcile N declarations of one name into one, refusing on disagreement — the case per-wiki scope exists to permit. Lossy by construction; rollback is the checkpoint (§5.5 of this record). |
| **A-OW-7** | **Make the annotation label `<wiki>` only** (`Ontw_<wiki>`) with no type segment, one label per wiki | Fewer labels, and it destroys the per-type read (`GET /ontology/instances?type=…` would scan every annotation in the wiki) and every per-type constraint (a constraint is label+property, so two types' `email` collide). Refused. |
| **A-OW-8** | **Reconcile `schemaId` with the ontology namespace** (a settings record naming a declared type) | Makes the engine interpret a consumer schema — refused by `WIKI-COMPILATION-REFUSED` (§14.12) — and creates a second source of truth for "what this wiki's schema is" (OW-17). |
| **A-OW-9** | **Carry the ontology in export/import in v2** (definitions now, instances later) | Legitimate and cheaper: it leaves a restored wiki **without its annotations**, which is the half-backup `D-EX-7` refused — now for the part the ruling just made wiki-specific. Priced in D-OW-7; the recommendation is v1 for both. |

---

## 10. Decisions the user must rule

Nine. Each: **recommendation first**, then the alternative and **what it costs**. Nothing
below is in force. **No code is authorised by this document, and none may be until these
are ruled.**

| # | question | **recommended** | the alternative, and its cost |
| --- | --- | --- | --- |
| **D-OW-1** | **The registry key shape.** | **Per-wiki records under a new name** — `:Meta{name:'ontology_registry_wiki', wiki_id}` — **plus one store-level record** `:Meta{name:'ontology_registry'}` holding only `registry_schema_version`, `layout:'per-wiki'` and the migration log. Identity is `(name, wiki_id)`; uniqueness by `MERGE` under the lock + validation (no DDL, because the reserved seven are immutable). The new literal is what stops an older binary matching N rows. | **(a) `:Meta{name:'ontology_registry', wiki_id}`** (same name, second key): every existing `MATCH … {name}` in `src/` (15 registry sites in `src/relate/store.rs`, 16 across `src/`) and in the tests (**8 sites across three files**: `ontology_surface_conformance.rs` 6, `a2_residual_cleanup.rs` 1, `props_ontology.rs` 1) becomes ambiguous, an older build picks an arbitrary wiki, and there is nowhere to put the store-level format. **(b) A store-global index record**: a second source of truth (A-OW-5), which the suite's constitution refuses. **(c) A per-wiki node beside `:Wiki`** (`(:Wiki)-[:HasRegistry]->(:OntologyRegistry)`): a new label and a relationship the model does not have, for a record `:Meta` already models — and it makes the registry reachable only through the wiki row, so a store whose `:Wiki` row is missing (which §5.2's union exists to survive — not to assume) loses the registry entirely. |
| **D-OW-2** | **Type / property / constraint identity and the content hash.** | **The wiki term is the first term of every natural key and every preimage**: `(wiki, entity, name)`, `(wiki, entity, type, name)`, `(wiki, entity, type, property, kind)`; `type_content_hash`/`property_content_hash`/`constraint_content_hash` gain `wiki_id` first, and **the fork rewrites every stored `contentHash`** (with `hashes.rewritten` in the record). | **Keep the hashes wiki-free** (the key gains the wiki, the hash does not): the version log then cannot distinguish two wikis' declarations of one name, and an identical redeclaration in another wiki looks like the same content — so the `applied:false`/`409` branch answers the wrong question. **Cost of the recommendation:** a store-wide hash rewrite at fork, and a signature change on three public functions (a `src/` change the unit owns, not this document). |
| **D-OW-3** | **The migration rule for a type with instances in two wikis.** | **Copy every declaration to every wiki that exists at fork time** — no refusal, no per-use split; each wiki's record is a complete snapshot of the vocabulary it had access to; `version` and the `versions` log travel with it (bounded 256). Cost: N × the registry bytes, and each wiki inherits vocabulary it can prune later. | **(a) Fork-per-use**: strands a `should` rule's zero-instance target, flipping `resolvable` to `false` and changing what the incomplete view reports (A-OW-3). **(b) Refuse a shared type**: makes old data **unreadable** in one wiki — `valid:false` produced by the migration itself (A-OW-4). **(c) Copy only to the wikis with instances, and to the others mark the type "unresolvable"**: that is (a) with an extra state, and the state is a second source of truth about a declaration. |
| **D-OW-4** | **`GET /ontology`: a wiki term, or a per-wiki route?** | **A per-wiki route**: `GET /wikis/:id/ontology` appended as **row 42**, and `GET /ontology` keeps its path and becomes the store-level read (same keys, summed values, one additive `wikis[]`). The wiki is a **routing input**, not an omittable filter. Cost: rows **41 ⇒ 42**, paths **35 ⇒ 36**, router **36 ⇒ 37**, AUTH **40 ⇒ 41**, executed **267 ⇒ 271**, caps re-budgeted at **400**. | **`GET /ontology?wikiId=`**: **zero** census movement, and an omitted parameter silently means "all wikis" — the one ambiguity the ruling exists to remove (A-OW-1). It is the fallback if the census is binding, and it is recorded as such. |
| **D-OW-5** | **Do constraints become wiki-scoped?** | **Yes** — `(wiki, …)` key, the compiled name `ont_<entity>_<w>_<type>_<prop>_<kind>`, the label `Ont_<entity>_<w>_<type>`, and **`registrySchemaVersion` 3 ⇒ 4** with a physical re-label + recreate migration. The physical artefact carries the discriminator, exactly as B1 made it carry the entity. Cost: a format bump, a full annotation relabel and constraint recreate at open, and a *served-name* change for every compiled constraint. | **Constraints stay store-global** (format 3, no physical migration): one wiki's `exists`/`key` refuses a sibling's rows — the M1 defect at the wiki axis (A-OW-2). The middle option — *`unique` may stay global because a missing property is not a duplicate, but `exists`/`key` are refused for a name held by two wikis* — is **refused**: it makes correctness depend on which *kind* was declared, and a scheme whose safety is a per-kind argument will be got wrong by the first person who adds a kind. |
| **D-OW-6** | **Annotations: a wiki column on the row, or a read-time join?** | **A `wiki_id` column on the annotation row, and the wiki-scoped label.** The wiki is **derived** (the document's, the source document's for an edge), so a cross-wiki annotation **cannot be expressed** — no refusal is needed because no such request shape exists. A `Crosslink` edge is annotated from its source wiki; the target's wiki need not hold the type. | **Keep the label global + join `(:Doc)` on read**: forces D-OW-5's alternative (a global label cannot carry per-wiki constraints), and moves the O(1)-per-label read into a join the L8 batching work was measured to fix (15.67 s → 0.17 s at 1k). Also: a per-wiki read of a wiki with no documents would scan every annotation in the store. |
| **D-OW-7** | **Do export and import carry the ontology in v1?** | **Yes — the wiki's definitions *and* its instances**, with the item stream's new `instance` kind, the per-wiki instance accessor, and the pinned order `(entity, type, documentId, nodeId|edgeKey)`. The round-trip guarantee becomes available: **export(import(export(W))) is byte-identical for the ontology family**, and a restore now reproduces the schema the annotations need. `D-EX-5`/`D-EX-6` become **dated records**; `WI-9`'s "writes nothing to the registry" is **reopened**. Cost: the accessor work `D-EX-6` priced (a wiki term, a pinned order, a count), and an export that grows by one item family. | **Definitions in v1, instances in v2**: cheaper, and leaves a restored wiki **without annotations** — half a backup for exactly the part the ruling made wiki-specific, which `D-EX-7` refused in principle (A-OW-9). **Both in v2**: leaves the export/import units to land against a store-global assumption that will be false, forcing a second reopening. **Neither** (leave `D-EX-5`/`D-EX-6` standing): the artifact would carry counts of a registry that is no longer the store's, which is not even the old contract. |
| **D-OW-8** | **`should`-have resolution and `typeResolvable`.** | **Resolve against the rule's own wiki.** `appliesTo.type` must be declared in that wiki (or be a built-in token); `required_property`'s property must be declared there; `appliesTo.resolvable` and the item's `typeResolvable` are per-wiki; a rule copied to another wiki must be re-declared against that wiki's registry, and is **400** until the type exists there. `typeResolvable:false` stays reachable **only** through a per-wiki hard remove (and through a hand-edited/imported annotation, reported as `valid:false`). | **Resolve against the store (today)** — i.e. leave the `should` layer alone: a rule in wiki A enumerates a type only B declares, which is the cross-wiki coupling the ruling removes, and the rule's `resolvable` would disagree with its own wiki's registry. **Cost of the recommendation:** `SH-45`'s "unreachable in v1" sentence gains a wiki term and the rule-declare path gains a per-wiki enumeration; no `SH` clause is renumbered. |
| **D-OW-9** | **The settings `schemaId` namespace.** | **Stay separate — no reconciliation.** A `schemaId` collision is possible only **within** a wiki, and it is not a collision: the key is `(wikiId, settingKey)`, so two keys may share a `schemaId`. That was already true (the settings record is wiki-scoped) and this proposal does not change it. The engine never compares a `schemaId` to a type name. | **Reconcile** (a settings record naming a declared type, or a type carrying its `schemaId`): makes the engine interpret a consumer schema — refused by `WIKI-COMPILATION-REFUSED` (§14.12) — and creates a second source of truth for "what this wiki's schema is" (A-OW-8). **Cost of the recommendation:** a consumer cannot infer "this wiki's ontology implements schema X" from a settings record; that is stated, not hidden. |

**What is *not* offered, and why.** The user is not being asked whether the ruling applies
— it is ruled. The questions above are only the *shape*: which key, which rule, which
route, whether the physical scheme moves, and whether the artifact carries it. A reader
who wants a tenth question ("should the store-level record exist at all?") has the answer
in D-OW-1's recommendation: something must hold the format and the migration log, and it
is not any wiki's record.

---

## 11. Test-shape plan

### 11.1 Red-first cells (behavioural, one clause each)

Every cell is written **before** the code, from this document alone, and each names the
clause it reddens.

| cell | what it drives | clause |
| --- | --- | --- |
| **T-OW-1** | **after** the fork, a **new** declaration into wiki A serves in `GET /wikis/A/ontology` and **not** in `GET /wikis/B/ontology`; B's body is unchanged by it. (The fork's copy-all is T-OW-40's claim, so this cell must be built **after** a fork — otherwise "B is empty" would contradict INV-OW-2.) | OW-1, INV-OW-1 |
| **T-OW-2** | the same `(entity, name)` declared in A and B with **different** property sets is two declarations; neither is a `409`; both serve | OW-1, OW-3 |
| **T-OW-3** | an **identical** declaration in A and B is `applied:false` in each, with **no** shared version bump | OW-1, OW-3 |
| **T-OW-4** | the store-level record holds no `types`/`properties`/`constraints`/`versions`/`version`; `layout:'per-wiki'` present; `registrySchemaVersion` 4 | OW-2 |
| **T-OW-5** | a store-level record with `layout` absent while per-wiki records exist ⇒ the open **refuses** | OW-2, §5.4 |
| **T-OW-6** | the same type name in A and B with different `valueType` for one property serves two bodies; the annotation of each wiki validates against **its** declaration | OW-3, OW-4 |
| **T-OW-7** | a redeclaration after the fork is `200 applied:false` (the hash rewrite) — **the R-OW-1 cell** | OW-3, INV-OW-6 |
| **T-OW-8** | a `required:true` property declared in A is refused when an **A** instance lacks it, and **never** counted against a B instance | OW-4 |
| **T-OW-9** | a property declared in A with a default materialises on A's rows only | OW-4 |
| **T-OW-10** | A's `Person.email exists` and B's `Person` rows: **A's rule never refuses a B write** — the INV-OW-3 cell (the two-entity matrix's shape, at the wiki axis) | OW-5 |
| **T-OW-11** | a raw write to A's wiki-scoped label is refused by A's native constraint; a raw write to B's label is governed by **B's** schema only | OW-5 |
| **T-OW-12** | `wikiTerm` normalisation: `wiki-1` ⇒ `wiki_1`; a second wiki normalising to the same term is **400 naming both** | OW-5 |
| **T-OW-13** | a node annotation in A stores `wiki_id`; a B annotation of the **same document** is impossible (the document decides); a foreign-wiki request shape does not decode | OW-6, OW-9 |
| **T-OW-14** | a `Crosslink` edge annotated from its source wiki where the target wiki does not hold the type | OW-6 |
| **T-OW-15** | A's registry invalid ⇒ A's instance writes `503`, **B's succeed**; `GET /engine/status` still reads `Degraded` | OW-6, OW-13, INV-OW-7 |
| **T-OW-16** | `GET /wikis/:id/ontology` serves the wiki body; an unknown wiki is **404 `wiki_not_found`** | OW-7 |
| **T-OW-17** | `GET /ontology` keeps every landed key, gains `wikis[]`, sums the counts, and a stray `?wikiId=` **does not filter** | OW-7, §6.2 |
| **T-OW-18** | the reserved seven are refused as names **in every wiki**; `INIT_CONSTRAINTS` still 7 | OW-5, INV-OW-4 |
| **T-OW-19** | `reserved_set_matches_the_tree` re-derived: 4/9/7/22/22 unmoved with the new route present | §2.3, §7.1 |
| **T-OW-20** | a declaration with **no** `wikiId` is 400 naming it (not a transport `invalid_envelope`); an unknown `wikiId` is 404 | OW-8 |
| **T-OW-21** | two concurrent identical declarations in one wiki serialise to one apply + one no-op (the L7 rule, per wiki) | OW-8 |
| **T-OW-22** | `GET /ontology/instances` with a type declared in A and B and **no** `documentId` is 400 naming both; with one, it serves that wiki's page only | OW-9 |
| **T-OW-23** | an instance write into a wiki with two registry records is `503` and the duplicate is named | OW-6, R-OW-4 |
| **T-OW-24** | a rule in A naming a type only B holds is **400** — the store must be one the fork has **not** run on, or one where A never declared it (the fork copies every declaration, so a forked store cannot produce this state); after A declares it, the rule is accepted and `resolvable:true` | OW-10 |
| **T-OW-25** | the incomplete view's `typeResolvable` is computed against the rule's wiki: a type tombstoned in A is `false` there and **`true` in B** | OW-10 |
| **T-OW-26** | a tombstone in A refuses A's new instances and leaves A's reads and **all** of B untouched | OW-11 |
| **T-OW-27** | a per-wiki hard remove with zero **A** instances succeeds, drops **only** A's compiled constraints, records `wikiId`, and leaves B's native backstop enforced | OW-11 |
| **T-OW-28** | a per-wiki rename moves A's annotation rows to A's new label, leaves B's rows, and records `wikiId` | OW-11 |
| **T-OW-29** | the fork is **one** transaction: a fault in the relabel leaves **no** per-wiki record, no relabel, no format move | OW-16, §5.2 |
| **T-OW-30** | the fork is idempotent: a second open is a no-op (no second record, no version bump) | OW-16 |
| **T-OW-31** | `GET /engine/status`'s `ontology.wikis[]` and `GET /ontology`'s `wikis[]` agree byte-for-byte for the same store | OW-13 |
| **T-OW-32** | a store with no wiki registry projects `{version:0, valid:true, counts:0…, wikis:[]}` | OW-13 |
| **T-OW-33** | the export carries A's definitions and **no** B name/type/property/constraint | OW-14, INV-OW-9 |
| **T-OW-34** | the export's `instance` items are ordered by the pinned tuple and page-partition exactly once | OW-14 |
| **T-OW-35** | export → import → export is **byte-identical** for the ontology family | OW-14, OW-15, INV-OW-9 |
| **T-OW-36** | an artifact declaring a **reserved** name is refused 400 with nothing written | OW-15 |
| **T-OW-37** | an artifact whose `wiki_term` collides with a live wiki is refused **before** any write | OW-15 |
| **T-OW-38** | an `instance` item whose `type` is absent from the artifact's ontology block is 400 with nothing written | OW-15 |
| **T-OW-39** | the import's custom constraints are **created** (not assumed), and a duplicate inside the artifact is 400 | OW-15 |
| **T-OW-40** | the fork copies **every** declaration to **every** wiki, including a zero-instance type that is a rule's target — and that rule still resolves `true` | OW-16, INV-OW-2, D-OW-3 |
| **T-OW-41** | the format is one number: every per-wiki body and the store body serve `registrySchemaVersion: 4`; a legacy store reads `3` until the open moves it | OW-2, INV-OW-5 |
| **T-OW-42** | a legacy store's annotations are relabelled to the wiki-scoped labels with `wiki_id` set; **zero** legacy labels remain; the record's `moved` equals the rows moved | OW-16, R-OW-2 |
| **T-OW-43** | a `should` rule in A whose type A hard-removes reports `resolvable:false` and no candidates; the rules view still serves it | OW-10, OW-11 |
| **T-OW-44** | a declaration into an **invalid** wiki is **allowed** (the repair path) while an instance write is `503` | §6.4 |
| **T-OW-45** | the settings `schemaId` namespace is untouched: a `(wikiId, settingKey)` record neither reads nor is read by any ontology path; no route joins them | OW-17 |
| **T-OW-46** | the export's ontology block is **snake_case** while `GET /wikis/:id/ontology` is camelCase — the divergence asserted, not tolerated | §6.2 |
| **T-OW-47** | a half-forked store (per-wiki record **and** a store-level record still carrying declarations) **refuses the open** | §5.4, R-OW-7 |

**Count:** 47 cells; 4 new AUTH cells (T-OW-16's 200/401/404/empty-wiki arms) are the
reason executed moves `267 ⇒ 271`; the rest are behaviour cells.

### 11.2 The property layer (five rows; the shape `PBT-GATE-MANDATORY` wants)

| row | property | why it is the right one |
| --- | --- | --- |
| **P-OW-1** | **isolation** — for any store, any set of wikis, any declarations and any instance writes, **no** read, validation, rule evaluation or write in wiki W observes a declaration or annotation of wiki V ≠ W; and the only exception (the fork) is a **single, recorded, pre-read** event | INV-OW-1/INV-OW-3 cannot be established by one hand-picked pair; a generator finds the *combination* that leaks — the sibling's `exists`, the shared name, the shared property — and the fork exception must be tested in both directions (before: visible; after: not) |
| **P-OW-2** | **fork soundness** — for any pre-fork store (any declarations, any annotation set, any wiki set, any legacy label mix): the fork is atomic, idempotent, loses no declaration, changes no read's answer, rewrites every hash so every redeclaration is `applied:false`, and leaves zero legacy labels | INV-OW-2/INV-OW-6; the migration is a total function over an arbitrary store, and a single example cannot cover the legacy-label × entity × wiki matrix — this is the row that catches R-OW-1 and R-OW-2 |
| **P-OW-3** | **determinism** — two cold reads of an unchanged wiki (and of the store) are byte-identical for arbitrary insertion orders, wiki-id sets and declaration orders; `wikis[]` is ordered `wikiId` ascending, never insertion- or hash-map-ordered | §6.2, OW-7, OW-13; a map-backed per-wiki registry is the obvious implementation and the obvious place for order leakage |
| **P-OW-4** | **idempotency and conflict, per wiki** — for any declarations: same key + same content is `applied:false` with no version bump; same key + different content is `409`; **no** pair across two wikis is either, whatever the content | OW-3/OW-4/OW-5, INV-OW-6; the cross-wiki "no conflict" direction is the new claim and the one an implementation gets wrong by hashing without the wiki |
| **P-OW-5** | **read-only** — for any number of reads of either surface, no observable state moves (version, `valid`, dirty flag, migration log, catalog, feed length, cursor, floor) | INV-OW-7 and `ontology-surface-spec.md` §6.5; `GET /ontology` already revalidates and clears a dirty flag today, so "a read is read-only" is exactly the kind of premise an example cannot falsify |

**Determinism of the fixtures:** fixed wiki ids and a fixed build order, fixed declaration
ids/names, a deterministic clock for `at`/`createdAt`, and the **same** expected bodies
that the goldens carry, so a body drift is a real failure and not fixture noise.

**Caps:** each row carries its own `≤`-budget; a sketch that fits the standing
**`Σ caps ≤ 400`** is `[90, 90, 70, 80, 70] = 400`. **The typed register lands with the
unit** (`P-OW-n` is a free id namespace in this repo) and the audit follows it. The caps
are stated here so a later "the layer is thin" claim has a number to argue with.

### 11.3 Obligations the unit owes beyond the cells

- **The bench that matters** (R-OW-6): a seeded store with **N wikis × M declarations × K
  annotations**, forked at open, with the wall clock, the row counts and the constraint
  count recorded — the L8 precedent (15.67 s → 0.17 s at 1k annotations) is the baseline,
  and a budget (e.g. ≤ 5 s per 10k annotations across all wikis on the reference box) is
  stated rather than discovered. If the fork cannot meet it in **one** transaction, that
  is a **return to this gate**, not a background job.
- **A live-battery row** (`R-L12`, the next free id): a booted server, two wikis, a
  declaration in each with the same type name and different properties, an instance in
  each, an export of one, an import into a fresh store, and a byte-comparison of the
  re-export — over real HTTP with the Bearer token.
- **A `docs/HANDOFF.md` notice**: the consumer obligation that `GET /ontology`'s `counts`
  are store-level sums and the per-wiki read is the new route, with the `wikis[]` shape.
- **The wire appendix** (`engine-wire-contract.md` §14.7) gains **one clause** for the new
  route and the `wikis[]` key, in the same unit as the route, per the F2 additive-goldens
  rule. This branch does not edit it.
- **`docs/decisions.md`'s `ONTOLOGY-WIKI-SCOPED` row** moves from **PROPOSED AT GATE 1**
  to **ACTIVE** only at the unit's close-out — never at this gate, and never at the
  reviewer loop's `EMPTY` (Appendix A keeps it PROPOSED, and the ruling-in-principle stays
  a direction rather than a landed fact until code is green).

### 11.4 What was not measured (UNVERIFIED), and three citation corrections

- **No `cargo` was run** (the rules forbid it). Every wall-clock claim is an obligation,
  not a measurement: the fork's cost (R-OW-6), the per-wiki sweep (the L8 budget carried
  forward from `ontology-surface-spec.md` §6.4), the in-memory `BTreeMap` shape, and the
  export's page cost under the new item family.
- **Two relate behaviours are read, not executed.** (i) Whether `unique` on a property a
  row does not carry permits multiple such rows — OW-5's **reason** does not depend on the
  answer (it stands on `exists`/`key` alone), but the sentence that names `unique` as
  "arguably tolerable" does; a unit must measure it before repeating that phrase.
  (ii) Whether a label with a normalised term (`Ont_node_wiki_1_Person`) is accepted by
  the vendored relate's identifier grammar, and at what length; the term's `[a-z0-9_]`
  charset is chosen to be the safe subset, and the unit proves it with adversarial names
  (the `§5.3`/O4 precedent).
- **Three citations the brief expects, and their state on this branch — stated because a
  reader will look for them.** (a) `docs/specs/engine-wire-contract.md` has **no §14.13
  and no §14.14** on this branch: its §14 region ends at **§14.12** (`:2659`) with §14.11.1
  as the last nested appendix. The export's and the import's appendices live on their own
  unit branches, so this proposal cites **`wiki-export-review.md` / `wiki-import-review.md`
  directly** and the record-family claim patterns that do exist here (§14.8 clause 1,
  §14.9's **B2** marker, §14.11 clause 7). (b) `docs/specs/wiki-import-review.md` **is not
  on `main`**; it lives at commit **`b3b05f0`** and is cited as such. (c)
  `tests/u4_cursor_paged_reads_conformance.rs` — named by a landed docstring — **does not
  exist** on this branch (§6.1).
- **The shell's consumption is cross-repo and UNVERIFIED** from this role: whether the
  shell reads `GET /ontology` at all, whether it can adopt `GET /wikis/:id/ontology` in
  the same release, and whether its ontology UI is per-wiki today. §6.4's consumer
  obligation is a contract statement, not a migration plan for a consumer this repo
  cannot read.

---

## 12. Gate state

**`PROPOSED — GATE 1 OPEN.`** This record proposes a contract; it does not approve one.

- **No code is authorised.** Not the registry split, not the hash term, not the label
  term, not the route, not the migration, not the export/import delta. Nothing exists:
  no per-wiki record, no `wikiScope` kind, no `GET /wikis/:id/ontology`, no test.
- **The nine decisions are the user's** (§10). Until they are ruled, the in-force contract
  is still `ontology-surface-spec.md` §9.1 **Q2** ("one global registry per engine store"),
  and every consumer may rely on it.
- **This is a contract change with a migration, not a parameter.** It moves a key, a hash
  preimage, a compiled name, an annotation label, a record format, a route, two landed
  export decisions and one landed import clause — for data that already exists. It
  therefore owes: a gate-1 reviewer loop (validity ∥ critique → architecture →
  change-analysis) over **this file**; a canonical `gnosis.md` amendment (§4.2's closed
  model is **not** touched, but §4.9's rules and the new per-wiki ontology paragraph are —
  §4.9.2 already says rules are wiki-scoped, so the amendment is an **ontology** paragraph
  beside it); and, **for the reopened export/import clauses**, the export and import
  records' own gate state re-stated as **dated supersessions** (OW-14/OW-15), not as silent
  edits.
- **What the next action is.** The spec gate's reviewer loop against this file. If it
  returns `EMPTY` **and** the user has ruled the nine decisions **and** the user has
  authorised the unit, the units run in this order: **(1) the registry split + the
  store-level record + the read routes** (the route and the body move together, with their
  goldens); **(2) the identity/hash term + the wiki-scoped label and compiled name + the
  `wikiScope` migration** (one unit, because the format bump and the physical migration
  cannot be split without a store that serves format 4 with format-3 labels);
  **(3) the `should`-have resolution + the status key**; **(4) the per-wiki instance
  accessor + the export/import delta**. Each is delegable only after its own contract
  exists and its reviewer loop returns empty (`AGENTS.md` §Process gates 2–3).

---

## Appendix A — `docs/decisions.md`: the `ONTOLOGY-WIKI-SCOPED` row (PROPOSED AT GATE 1 — NOT AUTHORISED)

The row that lands with this document. It **creates the decision-table record** for the
ruling — `docs/decisions.md` did not carry one before (the ruling lived in the import
pass's record and tracker section) — and marks it **PROPOSED AT GATE 1 — NOT
AUTHORISED**. It does **not** make it ACTIVE, which is the unit's close-out.

| Decision | Date | What it pins |
| --- | --- | --- |
| **`ONTOLOGY-WIKI-SCOPED` — PROPOSED AT GATE 1, NOT AUTHORISED** | 2026-12-23 (ruling); proposal at gate 1 | **The ruling (verbatim, 2026-12-23, during the import review): *"Ontologies should be wiki-specific anyway."*** It **supersedes `ontology-surface-spec.md` §9.1 Q2** (*one global registry per engine store*) and, by consequence, §3.4's *"the ontology is global (Q2)"*, §3.1's store-wide body, and `engine-wire-contract.md` §14.7 clause 5; it **reopens** `wiki-export-review.md` **D-EX-5**/**D-EX-6** and `wiki-import-review.md`'s **WI-9**, all of which were decided **on the store-global assumption in terms**. **The proposal is `docs/specs/ontology-wiki-scoped-review.md`** (17 clauses OW-1…OW-17, 9 invariants, 47 red-first cells, a 5-row property layer, and **nine decisions, D-OW-1…D-OW-9, all OPEN**). **Status: PROPOSED — GATE 1 OPEN. No code is authorised and none exists**; the in-force reading is still Q2 until the user rules §10 and the spec gate's reviewer loop returns `EMPTY`. **This is a contract change with a migration** (registry key, content-hash preimage, compiled constraint name, annotation label, record format 3 ⇒ 4, one appended route, two reopened export decisions, one reopened import clause), **not a parameter**. |

## Appendix B — `docs/pending.md`: the `ONTOLOGY-WIKI-SCOPED` section

The section that lands with this document, above the `WIKI-EXPORT` section, in the
tracker's own voice: the ruling, the proposal's one-sentence contract, the nine open
decisions, **the plain statement that no code is authorised**, the census the unit would
owe (`41 ⇒ 42` rows, `35 ⇒ 36` paths, `36 ⇒ 37` registrations, `40 ⇒ 41` AUTH,
`267 ⇒ 271` executed, caps `400`, **`registrySchemaVersion` `3 ⇒ 4`**, everything else
unmoved), the reopening of `D-EX-5`/`D-EX-6`/`WI-9` with a dated supersession pointer, and
the revisit trigger ("the user's rulings on D-OW-1…D-OW-9; then the spec gate's reviewer
loop").
