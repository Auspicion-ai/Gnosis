# Consumer guide — the ontology surface: custom node types, properties and constraints

- **Audience:** the Astrographer shell team (the consumer), not engine
  maintainers. This is the standalone companion to the ontology records, written
  because *"can I add my own node types?"* has a two-part answer — **yes** to
  custom types, **no** to most of the spellings a caller reaches for first — and
  the second half is the one that surprises people.
- **Status:** **LANDED, 2026-12-22.** Docs-only unit on
  `docs/consumer-ontology-guide` (off `main` at `20ffcd6`). The surface itself is
  **landed and closed**: units **O1–O6** (2026-12-11) plus the store-level
  migrations **M1** (hard remove, 2026-12-13), **M2** (rename, 2026-12-14) and
  the amendments **A1** (entity-scoped constraint names, 2026-12-17) and **B1**
  (entity-scoped annotation labels, 2026-12-18). Authority:
  `docs/specs/ontology-surface-spec.md` §3.1 (rows 23–28), §3.4, §3.5, §3.7 (the
  consumer appendix), §4, §5, §6.1, §6.4, §6.5, §9 (**Q1/Q2** and §9.1, the
  in-force decisions) and §12 (the close-out). This guide adds **no route, no
  wire code, no clause**; it is a reading order over those.
- **Cites are clause-first.** Every normative statement names the spec section,
  the `SH-n`/`E-n`/`D3-n` clause, or the code constant it comes from. Where the
  contract is silent, this guide says so instead of inventing a rule; those cases
  are in §8.
- **`[shell choice]` marks behaviour the shell must decide**, not behaviour the
  engine guarantees. The engine authenticates the transport and records `caller`;
  it performs **no** policy check (spec §3.3), so several "who may" questions have
  a correct answer that is yours.
- **Scope:** the type/property/constraint/instance records only. The **soft
  requirement** layer that reads them (`should have` rules, waivers, the
  incomplete view) is `docs/consumer-should-have-guide.md`; the batch surface is
  `docs/consumer-batch-guide.md`.

---

## 1. The question, answered up front

> **Q (verbatim, from the shell team):** *"Does Gnosis accept new node types, ex
> 'block', 'line', 'declaration'?"*
>
> **A:** **Yes for custom node types. No for those three spellings.** The type
> grammar is **capital-first**: an ASCII capital letter followed by up to 63
> ASCII alphanumerics — 64 characters maximum, **no underscores, no hyphens**
> (`validate_type_name`, `src/ontology.rs:225-244`; spec §9 **Q1**, decided in
> §9.1 and immutable once data exists). `block`, `line` and `declaration`
> therefore answer **400 `validation_error`** — *"ontology type name "block" must
> start with an ASCII capital letter"* — while `Block`, `Line` and `Declaration`
> are **accepted**, unless the name is one of the reserved 29 (§3).

| You send as `name` on `POST /ontology/types` | Outcome | What the engine says (the value is normative, the wording is not) |
| --- | --- | --- |
| `block` | **400 `validation_error`** | `must start with an ASCII capital letter` |
| `line` | **400 `validation_error`** | `must start with an ASCII capital letter` |
| `declaration` | **400 `validation_error`** | `must start with an ASCII capital letter` |
| `Block` | **200, accepted** | — (a commit; `resultVersion: 2` + `commitToken`) |
| `Line` | **200, accepted** | — |
| `Declaration` | **200, accepted** | — |
| `My_Block` | **400 `validation_error`** | `may contain only ASCII letters and digits` (the `_`) |
| `Block_1` | **400 `validation_error`** | `may contain only ASCII letters and digits` (the `_`) |
| `my-block` | **400 `validation_error`** | `must start with an ASCII capital letter` — the **first character is checked first**, so the hyphen is not what it complains about |
| `Content` / `Fact` / `Reference` / `Community` | **400 `validation_error`** | `is reserved` (§3) |
| a 65-character alphanumeric name | **400 `validation_error`** | `exceeds 64 characters` |

**The one-line rule: capitalise the first letter; nothing else.** No underscore,
no hyphen, no leading digit, no lowercase start, no `snake_case`, no `kebab-case`.
If you have a vocabulary of lowercase words — `block`, `line`, `declaration` —
the engine will not host it under those names; you capitalise it (`Block`,
`Line`, `Declaration`) or you do not use the registry.

Three things this answer does **not** claim:

1. **Accepted is not instantiated.** A declaration says the type exists; carrying
   it on a node is a second, separate write (`POST /ontology/instances`, §4) that
   also refuses an undeclared type. Nothing is inferred from a document's
   content.
2. **Accepted is not a `kind`.** The four structural node kinds and nine edge
   kinds stay closed (`builtins.nodeKinds`/`builtins.edgeKinds`); a custom type
   is a **registry declaration plus a graph label** on a separate annotation
   record, never a `kind` value (§2; spec §2.3 option C, condition **C-3**). An
   `n.kind` of `"Block"` is not something this surface can produce.
3. **The lowercase answer is not a config toggle.** The grammar is pinned by
   **Q1** and is immutable once data exists; a lowercase vocabulary would be a
   contract decision plus a migration of every annotation label, not a flag (§8).

The refusal is the **same code everywhere** it can occur — 400
`validation_error` — and it is raised as the **first step of the declare
transaction, before any read and before any write**
(`src/relate/store.rs:1493-1501`), so a bad name never touches the registry and
never returns a token.

---

## 2. The registry model

**One global registry per engine store — not one per wiki** (spec §9 **Q2**,
decided in §9.1). Types are **schema, not content**: there is no per-wiki scope
key on a declaration and no second version axis. A type declared once is
declarable-against in **every** wiki on that store, and two wikis **cannot** hold
different type sets. Per-wiki policy lives in the soft-requirement layer
(records are `(wikiId, ruleKey)`-scoped, SH-1), never in the registry.

**A custom type is a label, not a kind.** The declaration lives in the registry;
the instance values live in a **type-scoped annotation record** keyed by graph
identity — a node's `(documentId, nodeId)`, an edge's six-term `edgeKey` — under
the entity-scoped label `Ont_node_<type>` / `Ont_rel_<type>`
(`annotation_label`, `src/ontology.rs:1089-1091`; **B1**). Because the record is
joined by identity columns rather than by a relationship, a document rewrite does
not destroy it (spec §2.3, §6.4). A type appears on the wire as a declaration
`name` on `GET /ontology`, as the `type` string on the instance read/write bodies
and the version log, and as a rule's `appliesTo.type`; the annotation **label**
never appears on the wire.

**`GET /ontology` is the read surface (row 23; plain `application/json`, no
envelope, `200`).** Shape (spec §3.1/§3.7; illustrative values):

```json
{
  "version": 6,
  "registrySchemaVersion": 3,
  "valid": true,
  "errors": [],
  "builtins": {
    "nodeKinds": ["Content", "Fact", "Reference", "Community"],
    "edgeKinds": ["Link", "Embed", "Crosslink", "DocHead", "NextSection",
                  "DocEnd", "DocChild", "Relation", "Member"],
    "constraints": ["wiki_id", "doc_id", "node_key", "community_id",
                    "alias_key", "canonical_key", "fact_uid"]
  },
  "nodeTypes": [
    { "entity": "node", "name": "Block", "contentHash": "5f0c…",
      "version": 1, "at": "2026-12-22T09:00:00Z", "deprecated": false }
  ],
  "relationshipTypes": [],
  "properties": [
    { "entity": "node", "type": "Block", "name": "label",
      "valueType": "string", "required": true, "default": null,
      "contentHash": "a71e…", "version": 2, "at": "2026-12-22T09:00:04Z" }
  ],
  "constraints": [],
  "counts": { "nodeTypes": 1, "relationshipTypes": 0, "properties": 1, "constraints": 0 },
  "versions": [
    { "version": 1, "op": "add", "entity": "node", "name": "Block",
      "type": "Block", "at": "2026-12-22T09:00:00Z", "contentHash": "5f0c…" }
  ]
}
```

- `builtins` is the reservation projected verbatim: the four node kinds, the nine
  edge kinds and the seven init-time constraint names (spec §1.1–§1.4).
- `counts` counts **custom entries only** — the seven built-ins are always in
  `builtins.constraints` and are never counted (spec §3.1).
- `version` is `ontologyVersion`: `0` for an empty registry, `+1` per accepted
  declaration; a content-identical repeat does **not** bump it (spec §3.4/§6.1).
- `versions` is the append-only log, **bounded to the most recent 256 entries**;
  `op` is closed at `add`/`tombstone`. The optional `type`/`property`/`kind`
  fields (**L6**) let a poller invalidate the right type; a pre-L6 entry parses
  with them absent. Do not treat the log as a complete history.
- `valid:false` + `errors` is a **data inconsistency** (orphaned annotation,
  undeclared stored column, missing required value) — the body is still `200`.
  An unreadable registry is corruption and refuses the **open** instead
  (spec §6.4).
- **No `/changes` frame is emitted for a declaration.** The change feed's `kind`
  vocabulary is a reserved wire surface and the registry is global, so the feed
  never carries a type: **poll `GET /ontology`**, exactly as you poll the status
  route (spec §3.4). The `commitToken` a declare returns is that transaction's
  own **write bookmark**, not a feed cursor — never compare or chain the two.

**`registrySchemaVersion` is `3` on a store this build creates**, in-memory and
fresh durable alike (**R9**, 2026-12-18 — before R9 a new record was born at `1`).
The **readable range is `1..=3`**: `2` is the format that added the migration log
(M1/M2) and `3` is the entity-scoped annotation-label scheme (**B1**). A store
recorded at `1` or `2` is advanced at the **durable open** by the label-scope
migration, which runs **after** the registry load and **before** the boot
validator, moves `1/2 → 3` once, and appends one dated `labelScope` record (zero
counts when there was nothing legacy to move — the format move is stated, not
hidden); a reopen at `3` is a no-op, and a later breaking migration on a
format-`3` store records `3 → 3` rather than minting a format this build could
not read. A value above the range is the §6.4 data inconsistency, never a silent
accept (spec §6.1). `[shell choice]` Read the served number, never hard-code `3`
as "what this store is".

**The status projection** is one additive camelCase key on `GET /engine/status`:
`"ontology": {version, valid, counts:{nodeTypes, relationshipTypes, properties,
constraints}}` (spec §6.5). `valid:false` downgrades the report to `Degraded`
with the fixed sentence *"the ontology registry is invalid"*; it never reads
`Ready`. On an invalid registry **declarations stay allowed** (that is the
repair path) while **instance writes refuse** `503 engine_unavailable`.

---

## 3. The naming rules, side by side

Three grammars, deliberately different, and each difference is load-bearing:

| Surface | Grammar | Max | First char | `_` | `-` |
| --- | --- | --- | --- | --- | --- |
| Ontology **type** (`node`/`relationship` declaration `name`) | `^[A-Z][A-Za-z0-9]{0,63}$` | **64** | ASCII capital | **no** | **no** |
| Ontology **property** (`name`) | `^[a-z][a-z0-9_]{0,62}$` | **63** | ASCII lowercase | **yes** | **no** |
| Should-have **`ruleKey`** | `^[a-z][a-z0-9_-]{0,63}$` | **64** | ASCII lowercase | **yes** | **yes** |

- **Type** — `validate_type_name` (`src/ontology.rs:225-244`); spec §9 Q1.
  Case-sensitive, ASCII only.
- **Property** — `validate_property_name` (`src/ontology.rs:841-862`); spec §4.2.
  Case-sensitive, ASCII only.
- **`ruleKey`** — **E1-1** (`docs/specs/ontology-should-have-review.md` §13), and
  it is the only one of the three that admits a hyphen. It is the consumer's
  stable handle and the identity a waiver is addressed by (SH-42/SH-43).

**Why the type grammar refuses `_`.** The annotation label is built as
`Ont_<entity>_<type>` and parsed back by stripping `Ont_` and the entity token,
so the **first `_` after the entity token must be unambiguous**: a `_` inside a
type name would make the label unparseable
(`parse_annotation_label`, `src/ontology.rs:1107-1118`, whose own comment states
the rule). The type name is also interpolated into a `CREATE CONSTRAINT` label
after the grammar check (spec §5.3), which is why the grammar is enforced and not
merely advised.

**Therefore, as types: `My_Block`, `my-block` and `Block_1` are all refused** —
for two different reasons, and the message names the reason:

| Sent as a type | Refusal reason |
| --- | --- |
| `My_Block` | `may contain only ASCII letters and digits` — the underscore |
| `Block_1` | `may contain only ASCII letters and digits` — the underscore |
| `my-block` | `must start with an ASCII capital letter` — the **first character** is checked before the body, so this is a capital-first refusal, not a hyphen refusal |

### The reserved set — 29 type names, immutable

A custom type may not take a name that collides with a reserved kind, token,
constraint, storage label or index (`is_reserved_type_name`,
`src/ontology.rs:268-285`; spec §1.5/§3.5). The set is **data, not prose**, and is
asserted exhaustively by `reserved_set_matches_the_tree`:

| Group | Names |
| --- | --- |
| Node kinds (4) | `Content`, `Fact`, `Reference`, `Community` |
| Edge kinds (9) | `Link`, `Embed`, `Crosslink`, `DocHead`, `NextSection`, `DocEnd`, `DocChild`, `Relation`, `Member` |
| Init-time constraints (7) | `wiki_id`, `doc_id`, `node_key`, `community_id`, `alias_key`, `canonical_key`, `fact_uid` |
| Storage labels (9) | `Wiki`, `Doc`, `N`, `Community`, `Alias`, `Canonical`, `Fact`, `Meta`, `Change` |
| Derived indexes (2) | `node_text`, `node_vec` |

`Community` and `Fact` appear in two groups; the deduplicated union is **29**
names — **20 capitalised and 9 lowercase**. The 9 lowercase entries (the seven
constraint names and the two index names) are refused by the type grammar before
the reserved check ever runs, because the capital-first rule is checked **first**
(`validate_type_name` then `is_reserved_type_name`). The practically relevant
reserved set is therefore the 20 capitalised names: the nine storage labels, the
four node-kind tokens and the nine edge-kind tokens (`Fact` and `Community`
belong to two groups each).

**Reserved is immutable.** There is no route that un-reserves a name, no route
that renames one, and a removal or rename of a reserved entry is a separate
breaking migration, never an ontology operation (spec §1.6, **C-2**). `Meta` is
worth calling out: it is the registry's own metadata label
(`REGISTRY_META_NAME` lives on a `:Meta` node), so a type called `Meta` would
collide with the registry itself.

**A separate reserved set guards property names** (20 names:
`reserved_property_names`, `src/ontology.rs:868-900`) — the seven constraint
names, the two index names, and the annotation's own identity columns
(`doc_id`, `node_id`, `src_doc`, `src_node`, `tgt_doc`, `tgt_node`, `kind`,
`relation_type`, `edge_key`, `edge_id`, `entity`, `type`). `type` is reserved as
a property name, so you cannot declare a property literally called `type`.

---

## 4. Declaring a type, end to end

### 4.1 The six routes and their rows

| Row | Verb + path | Handler | Framing |
| --- | --- | --- | --- |
| **23** | `GET /ontology` | `ontology_read_handler` | plain JSON, no body |
| **24** | `POST /ontology/types` | `declare_ontology_type_handler` | F2 envelope in → envelope out |
| **25** | `POST /ontology/properties` | `declare_ontology_property_handler` | F2 envelope in → envelope out |
| **26** | `POST /ontology/constraints` | `declare_ontology_constraint_handler` | F2 envelope in → envelope out |
| **27** | `GET /ontology/instances` | `list_ontology_instances_handler` | query params → plain JSON page |
| **28** | `POST /ontology/instances` | `assign_ontology_instance_handler` | F2 envelope in → envelope out |

(`route_bijection()`, `src/server.rs:149-298`. The six rows land at **23–28** and
rows 1–22 kept their positions and bytes; the constraint row was **inserted** at
its numeric position — after the property row, before the instance rows — so the
O3 rows kept their identities. Rows 23–28 then kept their positions when the
later fact, batch and should-have families appended after them. The table now
carries 41 rows.)

- All six require the boot's Bearer token; only `GET /engine/status` is exempt. A
  missing or wrong token is **401 `unauthenticated`**, decided by one outermost
  layer **before route resolution** (spec §3.3; `src/auth.rs:214-253`). **Policy
  authorization is not the engine's**: `caller` is a decode-layer presence check
  that is dropped before dispatch, and no rank is ever compared.
- A malformed request — absent `caller`, non-object `args`, a wrongly-typed
  field, a missing `schemaVersion`/`idFormat` — is the **transport** 400
  `invalid_envelope` (or the schema/id codes); an unknown `method` is the closed
  **422 `unknown_method`** (spec §3.2).
- **Writes are the F2 envelope**, reads are plain JSON. There is **no drop route**
  (spec §5.4) and no route that redefines a name.
- Writes serialize with the other declaration/migration writers and with
  `assignOntologyInstance` on one ontology lock; a declare issued during a long
  batch waits. That is correctness-preserving, not a lost write.

### 4.2 A worked declaration: `Block`, `Line`, `Declaration`

Assume a wiki `wiki-1` with an existing document `doc-1` whose nodes `n0`, `n1`
carry `:N` rows (an annotation's identity must exist in the graph — §7).

**1. Declare the three types.**

```json
POST /ontology/types
{ "schemaVersion": 1, "idFormat": "opaque-string-v1",
  "payload": { "method": "declareOntologyType",
    "args": { "caller": "shell:alice", "entity": "node", "name": "Block" } } }
```

```json
{ "schemaVersion": 1, "idFormat": "opaque-string-v1",
  "payload": { "method": "declareOntologyType", "resultVersion": 2,
    "result": { "entity": "node", "name": "Block", "contentHash": "5f0c…",
                "version": 1, "at": "2026-12-22T09:00:00Z", "deprecated": false },
    "commitToken": "51" } }
```

Repeat with `"name": "Line"` and `"name": "Declaration"` (`relationship` types
use `"entity": "relationship"`; they live in `relationshipTypes` and annotate
edges). A type with **no** properties is legal (**Q3**), so this step need not
wait for step 2.

**2. Declare the properties.** Per `(entity, type)` — never global (**Q3**):

```json
POST /ontology/properties
{ … "payload": { "method": "declareOntologyProperty",
    "args": { "caller": "shell:alice", "entity": "node", "type": "Block",
              "name": "label", "valueType": "string", "required": true } } }
```

`valueType` is the closed §4.1 set: `string`, `int`, `float`, `bool`,
`list<string>`, `list<int>`, `list<float>`, `list<bool>` (one level, homogeneous,
null-free). `required` defaults to `false`; `default` defaults to none and must
type-check against `valueType`. A `required:true` declaration is **validate-first
(A2-R1a)**: if an existing instance of the type lacks the property and no default
is given, the declaration is refused **400** naming the offenders, and nothing is
written; with a default, the default is materialized on those same rows inside
the declaration transaction.

**3. Declare a constraint — after the property it constrains.**

```json
POST /ontology/constraints
{ … "payload": { "method": "declareOntologyConstraint",
    "args": { "caller": "shell:alice", "entity": "node", "type": "Block",
              "property": "label", "kind": "unique" } } }
```

`kind` is closed at `unique` / `exists` / `key`; a list property may carry only
`exists`. The compiled relate constraint is label-scoped and entity-scoped —
`ont_node_block_label_unique` on `:Ont_node_Block`
(`constraint_name`/`compile_constraint_cypher`, `src/ontology.rs:933-1010`;
spec §5.3 + **A1**/**B1**). Declaring a constraint against an undeclared property
or an undeclared type is **400**.

**4. Attach the type to a node.**

```json
POST /ontology/instances
{ … "payload": { "method": "assignOntologyInstance",
    "args": { "caller": "shell:alice", "entity": "node", "type": "Block",
              "documentId": "doc-1", "nodeId": "n0",
              "properties": { "label": "intro" } } } }
```

```json
{ … "payload": { "method": "assignOntologyInstance", "resultVersion": 2,
    "result": { "identity": { "documentId": "doc-1", "nodeId": "n0" },
                "type": "Block", "properties": { "label": "intro" } },
    "commitToken": "57" } }
```

An edge instance names its identity by the six-term `edgeKey`
(`[srcDoc, srcNode, targetDoc, targetNode, EdgeKind, relationType|null]`, or its
canonical single-line encoding); the wire exposes no edge id. The read always
carries **every declared key**, `null` when the stored column is absent, and the
write is a **replace of that type's declared property set**: an omitted optional
key is *removed*, not left stale.

### 4.3 Idempotency, exactly

| Route | Identical re-declare | Changed content under a live name |
| --- | --- | --- |
| `POST /ontology/types` | **200 `applied:false`**, same `result`, **no `resultVersion`, no `commitToken`** | **not expressible**: the content hash is derived from `(entity, name)` only (`type_content_hash`), so the same name *is* the same content. The store's `409` branch is reachable only through a test seed |
| `POST /ontology/properties` | **200 `applied:false`** (same shape) | **409 `conflict`** — reachable, because the hash covers `valueType`/`required`/`default` (`property_content_hash`) |
| `POST /ontology/constraints` | **200 `applied:false`** | the *same-key* `409` is not expressible (the hash **is** `(entity,type,property,kind)`); the **reachable** `409` is a compiled-name collision — `Person` and `PERSON` lower-case to one name |
| `POST /ontology/instances` | each successful call is its own commit with its own token (at-least-once per call) | the write replaces the property set; there is no precondition |

- **The no-op shape is exactly `{method, result, applied:false}`** — no
  `commitToken` and no `resultVersion` (spec §3.4, the V16 read shape). A client
  that reads `payload.commitToken` unconditionally will break on a re-declare.
- **There is no un-declare.** A declaration is permanent through the wire: no
  route tombstones, renames or drops a custom type (spec §5.4/§6.3). The
  store-level operator paths (`tombstone_ontology_type`,
  `hard_remove_ontology_type`, `migrate_rename_ontology_type`) exist and have
  **no wire route** — §8.
- **Concurrency:** two identical concurrent declarations are serialized by the
  declaration lock, so the second observes the same hash and takes the no-op
  branch — 200 `applied:false`, not a 409 (spec §3.4, the **L7** correction;
  pinned by `concurrent_identical_declarations_are_one_apply_and_one_noop`).

### 4.4 The instance rule: an undeclared type is refused, never silently accepted

`assign_ontology_instance` validates in one order and **writes nothing** on any
refusal (`src/relate/store.rs:3481-3745`; spec §4.4):

1. the identity's entity matches the request's `entity`;
2. **the type is declared** for that entity — otherwise **400** *"ontology type
   "Block" is not declared for node entities"*; a **deprecated** (tombstoned)
   type is **400** *"… is deprecated and refuses new instances"*, while its
   existing instances stay readable;
3. the identity exists in the graph (an `:N` row for a node, a matching `:Edge`
   for an `edgeKey`) — otherwise **400**;
4. every supplied property is declared for the type — otherwise **400**;
5. every value matches its declared type; a supplied `null` is **400**
   (*"must not be null; omit it to mean absent"* — the value set has no null);
6. required properties are present or defaulted;
7. the declared constraints are checked;
8. then the annotation `MERGE` runs and the call commits.

Note what step 2 implies: the instance path does **not** re-run the type grammar,
it *looks the type up*. A write naming `block` therefore answers *"not declared"*,
not *"must start with a capital letter"* — the same outcome, a different message.
Never parse the message; map `status` + `code` (§7).

There is no "auto-declare on first use" and no "annotate by inference": a
document write never consults the registry and never creates a type
(spec §4.4 — the instance write is the **only** place an ontology property is
written, and the document CRUD path is untouched).

---

## 5. Multi-type nodes

**A node may carry several declared types.** Each `assignOntologyInstance` merges
its **own** annotation record — `:Ont_node_Line` for `doc-1/n1`, then
`:Ont_node_Declaration` for the same `doc-1/n1` — keyed by the same graph
identity. That is how a `Line` can also be a `Declaration`: two records, two
property sets, one node.

```json
POST /ontology/instances { … "type": "Line",        "documentId": "doc-1", "nodeId": "n1",
                           "properties": { "ordinal": 3 } }
POST /ontology/instances { … "type": "Declaration", "documentId": "doc-1", "nodeId": "n1",
                           "properties": { "symbol": "foo" } }
```

Three consequences a shell must know:

1. **The two annotations are independent.** A property declared on both types
   (say `label`) is **two stored values on two records**: writing `Line.label`
   does not touch `Declaration.label`. The instance read projects only the
   requested type's declared properties (§4.2's read rule).
2. **There is no "all types of this node" read in v1.** `GET /ontology/instances`
   takes exactly one required `type` and optionally narrows within it
   (`documentId`/`nodeId`); it is not an identity-scoped type-set read. To render
   "this node is a `Line` and a `Declaration`" you must ask **once per candidate
   type** — `[shell choice]` how you bound that set (the registry's
   `nodeTypes`, the live rules' types, or a UI-level shortlist).
3. **The soft-requirement layer reports one type per subject.** This is the
   subtle one, and it is a contract rule, not an implementation detail:
   - A `required_property` rule reads the instance map of **the rule's own arm
     type** (**E4-2**, SH-12/SH-16) — *not* the subject's reported type.
   - The incomplete view reports the **lexicographically first of the
     rule-enumerated types** (**E4-3**, **E5-5**, SH-20/SH-44/SH-46), where the
     type set is filled from the **live rules'** node arms only — a node's other
     declared annotations are not in it.
   - `?type=` on the view selects on that **reported** value.

   So with rules on both `Line` and `Declaration`, the node `doc-1/n1` is **one**
   subject, counted once, bucketed once, reporting `type: "Declaration"` (it
   sorts before `Line`), while the rule whose arm is `Line` still judges
   `Line.ordinal` against `Line`'s own map and can list a violation on that same
   item. `?type=Line` will **not** return it. A UI that reads `item.type` as "all
   the types this node has" will be wrong in both directions; read it as "the one
   rule-enumerated type this subject is filed under" (full detail:
   `docs/consumer-should-have-guide.md` §3.1, §3.3).

---

## 6. What custom types interact with

### 6.1 Soft requirements (`should have`)

A rule's `appliesTo` node arm may name **a declared custom node type** or one of
the three addressable built-in node tokens `Content`, `Fact`, `Reference`
(SH-3). Three rules govern the seam:

- **`Community` is not addressable.** A declared community is a `:Community` row,
  not an `:N` node with `kind:"Community"`, so it has no `(documentId,nodeId)`
  identity and no enumeration. Naming it is **400**, never a silently inert rule
  (SH-3, **D3-8**). The general rule is *enumerate-or-400*: a rule whose subject
  set cannot be enumerated is refused at declare time (SH-44) — and an unknown or
  typo'd custom type is **400** naming it, never `candidates: 0`.
- **`required_property` is the arm-restricted kind.** Its arm must be a node arm
  with a **declared custom type**; the fact arm and the built-in tokens
  (`Content`/`Fact`/`Reference`) are **400** — *"required_property requires a
  node arm with a declared custom type"* on the fact arm, and a built-in-specific
  sentence on a built-in token (SH-12, D3-8). A built-in kind has fixed fields
  and no declared properties, so a soft property requirement on it has no domain.
- **`grounded_by` and `reference_state`** accept a custom type as well as
  `Content`/`Fact`/`Reference`, but **not** `Community` (D3-8). `grounded_by`
  takes both arms (SH-13); `reference_state`'s domain is the node arm, and on the
  fact arm it reads the fact's **home coordinate's** outgoing edges — vacuously
  satisfied when that coordinate is not a live node (SH-16).

Two more facts a shell will hit:

- **Resolvability.** A rule's `appliesTo.resolvable` and an item's
  `typeResolvable` are `true` for a built-in token, `true`/`false` for a custom
  type (`false` iff it is absent from the registry or `deprecated:true`), and
  `null` on the fact arm (SH-45, E1-2). The `false` case is **unreachable through
  any v1 route** (E1-8) — there is no wire route that removes or tombstones a
  type — so do not build UI that depends on producing it.
- **Cost.** A rule on a custom type enumerates via the instance read, which scans
  that type's label store-wide and filters the wiki in Rust (**SHOULD-P6**). The
  cost of the incomplete view therefore grows with the **store-wide** instance
  count for the type (one store-wide type set — §2), not the wiki's.

### 6.2 The batch surface

**Custom node types are the ontology surface, not the batch surface.** The batch
allowlist is closed at **eight** methods (`BATCH_METHODS`) and admits **no**
ontology declaration or migration: no `declareOntologyType`, no
`declareOntologyProperty`, no `declareOntologyConstraint`
(`docs/specs/engine-wire-contract.md` §14.10 clause 2; batch guide §2). A batch
**can** annotate — `assignOntologyInstance` is one of the eight ops — but it
cannot mint the type that op names: if the type is not already declared, that op
is refused at **its index** with the ordinary 400. Its `commitTokens[i]` is the
literal `"0"` because the op writes no feed row (batch guide §2).

And to be plain about the structural side: **documents and facts are built-in
kinds.** A document body's nodes carry `kind: "Content"` (or `Fact`/`Reference`)
and a fact is a `:Fact` row with a `factKey`; neither is a custom type, and
declaring `Block` changes nothing about how either is written or read.

### 6.3 The fact read and the document read

Both are **unchanged by type declarations**. `FactView` carries `fact_key`,
`document_id`, `node_id`, `value`, `citations`, `updated_at`, `authorship` and
the optional `attestation` block (`src/facts/mod.rs:77-87`) — **no type field**,
and a custom annotation never enters it. `GET /documents/:id` is likewise
unchanged: there is **no typed read through the document route** and **no type
filter on the existing paged reads** (**Q6**, decided in §9.1). A typed read is a
second lookup — `GET /ontology/instances?type=…` — not a rewritten one.

---

## 7. Refusals a shell must map

**Placement follows the route family, not the error's origin** (the landed
convention, **E1-6**; spec §3.7):

| Where | Shape | Routes |
| --- | --- | --- |
| **transport / decode** | **top-level** `{code, message}` | all six: malformed JSON, `invalid_envelope`, the two schema/id codes, unknown method (422) |
| **engine refusal on a write** | `payload.error = {code, message}` **inside the F2 envelope** | rows 24, 25, 26, 28 |
| **refusal on a read** | **top-level** `{code, message}` | row 27 (plain JSON page — no envelope to nest in); `GET /ontology` (row 23) refuses only on the token |

`encode_ontology_error` builds `{"method", "error": {code, message}}` as the
envelope **payload** (`src/wire/ontology.rs:298-314`); a write's refusal is
therefore at `payload.error`, never at the body root.

| Cause | Status + code | Placement | Notes |
| --- | --- | --- | --- |
| bad **type** grammar (`block`, `My_Block`, a 65-char name) | **400 `validation_error`** | `payload.error` | first step of the declare transaction, before any read/write; message names the value and which rule |
| **reserved** type name (`Content`, `Meta`, …) | **400 `validation_error`** | `payload.error` | `… is reserved`; checked after the grammar |
| bad **property** grammar (`Label`, `my-prop`, `label!`) | **400 `validation_error`** | `payload.error` | first letter must be a lowercase ASCII letter; letters/digits/`_` only; ≤ 63 |
| reserved **property** name (`type`, `doc_id`, `node_text`, …) | **400 `validation_error`** | `payload.error` | `… is reserved` |
| **undeclared type** on a property/constraint declare | **400 `validation_error`** | `payload.error` | `ontology type "Block" is not declared for node entities` |
| **undeclared property** on a constraint declare | **400 `validation_error`** | `payload.error` | names the property **and** the type |
| **undeclared type** on an instance write | **400 `validation_error`** | `payload.error` | `… is not declared for node entities` — the instance path looks the type up and does not re-run the grammar |
| **deprecated** type on an instance write | **400 `validation_error`** | `payload.error` | `… is deprecated and refuses new instances`; reads still work |
| **undeclared property** on an instance write | **400 `validation_error`** | `payload.error` | names the property and the type |
| missing node identity (`documentId`+`nodeId`) / missing `edgeKey` | **400 `validation_error`** | `payload.error` | *"a node instance requires documentId and nodeId"* / *"a relationship instance requires edgeKey"* |
| identity does not exist in the graph | **400 `validation_error`** | `payload.error` | an `:N` row / a matching `:Edge` |
| `required` property absent with no default; a supplied `null` | **400 `validation_error`** | `payload.error` | omit the key to mean absent; never send `null` |
| duplicate **identical** declare | **200 `applied:false`** — *not an error* | — | no `resultVersion`, no `commitToken` |
| duplicate **different** content under a live name | **409 `conflict`** | `payload.error` | reachable on **properties** (valueType/required/default) and on **constraints** (the `Person`/`PERSON` compiled-name collision); not expressible on types |
| registry **invalid** (`valid:false`) | **503 `engine_unavailable`** | `payload.error` | instance writes refuse; declarations stay **allowed** (the repair path); reads still `200` |
| durable commit failure | **503 `persistence_unavailable`** | `payload.error` | nothing landed; a retry is safe |
| absent `caller` / malformed envelope | **400 `invalid_envelope`** | **top-level** | decode layer |
| unknown `method` | **422 `unknown_method`** | **top-level** | closed decode outcome |
| missing/wrong Bearer token | **401 `unauthenticated`** | **top-level** | one outermost layer; only `GET /engine/status` exempt |

On `GET /ontology/instances` (row 27) the refusals are the **read** shape:

- an absent or empty `type` is **400 `validation_error`** — *"the "type" query
  parameter is required"*;
- an **undeclared** `type` is **400 `validation_error`** — *"ontology type "Block"
  is not declared"* (the accessor refuses rather than returning an empty page;
  that is why a rule on a hard-removed type must check first, SH-44);
- `page` must be ≥ 1 and `pageSize` in `1..=100`, else **400**; a non-numeric
  `page`/`pageSize` falls back to the default (`1` / `20`) rather than erroring —
  measured in the handler, so do not rely on a refusal there;
- unknown query parameters are ignored (the U4 rule), and `pageSize` is
  **camelCase** here — this family does not copy U4's `page_size`.

**Parse nothing from the message text.** Unlike the should-have surface's one
pinned cap sentence, **this surface pins no sentence**: the field/value named is
normative and the wording around it is not (spec §3.5; SH-39/E2-7's rule applied
to this family). Read `status` + `code`, and take the family's placement from the
table above. `[shell choice]` One client helper that reads the code from the
family's place is worth writing once; guessing one nesting is the likeliest
integration bug here.

---

## 8. Known limits and open items

1. **The capital-first grammar is pinned** (spec §9 **Q1**, decided in §9.1) and
   immutable once data exists. A lowercase vocabulary (`block`, `line`,
   `declaration`) needs a **contract decision**, and — because the label embeds
   the type name and is parsed back by the first `_` — a migration of every
   annotation label. It is not a config toggle and no engine flag will produce
   it. Capitalise at the shell boundary and keep the lowercase word in your own
   UI vocabulary.
2. **Reserved names are immutable** — 29 type names, 20 property names, with no
   route that un-reserves, renames or drops one (§3; spec §1.6/§5.4). A removal or
   rename is a breaking migration, not an ontology operation.
3. **The registry is store-global** (Q2). Two wikis on one store **cannot** hold
   different type sets, and a type declared for one wiki is declarable-against in
   all of them. Per-wiki policy is the should-have layer (`(wikiId, ruleKey)`
   records, SH-1) — it constrains *subjects in a wiki*, it does not scope the
   registry.
4. **No wire route tombstones, removes or renames a custom type** (spec §5.4,
   §6.3). The three store-level operator paths —
   `tombstone_ontology_type`, `hard_remove_ontology_type` (zero instances only),
   `migrate_rename_ontology_type` (add-new + tombstone-old + move) — are **not**
   routes; a consumer cannot call them. Consequence for the shell: the
   `deprecated:true` / `resolvable:false` / `typeResolvable:false` states exist in
   the contract but are **unreachable through any v1 route** (E1-8, SH-45) — do
   not build UI whose only path to a state is a route that does not exist.
5. **No typed read on the document route and no type filter on the paged reads**
   (Q6). Typed reads are `GET /ontology/instances`, one type at a time (§5, §6.3).
   Filtering the existing paged reads by type would move U4's item shape.
6. **There is no per-identity type-set read** (§5). Rendering "all types on this
   node" costs one instance read per candidate type; how you bound that set is a
   `[shell choice]`.
7. **A declared community cannot carry a custom node type.** An annotation
   identity is an `:N` row (`(doc_id, node_id)` — `node_exists_on`,
   `src/relate/store.rs:12149-12164`); a community is a `:Community` row with a
   `community_id`, so it has no identity to annotate and no enumeration for a
   rule (SH-3; spec §1.1). Do not offer "type this community" in the UI.
8. **Type names are case-sensitive, but compiled constraint names are not.**
   `Person` and `PERSON` are two distinct declarations (two labels, two
   property sets), yet their constraint names both lower-case to
   `ont_node_person_<property>_<kind>`, so the second constraint declare is **409**
   (`constraint_name`, `src/ontology.rs:933-946`; spec §5.3's A1 note). One
   capitalisation convention per vocabulary, enforced shell-side.
9. **A `required:true` property is validate-first** (A2-R1a): declaring it over
   existing instances that lack it is **400** (naming the offenders) unless a
   default is supplied, in which case the default is materialized on those rows
   in the same transaction. A demo that wants "required, retroactively" must
   supply a default or clean the instances first.
10. **`GET /ontology` is not pushed.** No `/changes` frame, no subscription: poll
    it, and treat the `versions` log as bounded (most recent 256), not as a full
    history (§2; spec §3.4/§6.1).
11. **The engine performs no authority check** (spec §3.3). Who may declare a
    type — a human senior, an operator, an agent — is your policy, recorded only
    as `caller` (dropped after decode) and, optionally, the A1 `authorship` that
    **Q5** keeps optional on declarations. There is no route that would refuse a
    declaration on authority grounds.
12. **`registrySchemaVersion` is what the store recorded, not what this build is**
    (R9, §6.1). Read it; a value above `3` is a `valid:false` data inconsistency
    served with the legacy floor `1`.

---

## 9. Sources

- `docs/specs/ontology-surface-spec.md` — **§2.3** (option C: a registry beside
  the structural kinds; annotations keyed by graph identity), **§3.1** rows 23–28
  (the routes and the `GET /ontology` body), **§3.2** (camelCase write bodies,
  `caller`, the F2/plain-JSON split), **§3.3** (transport auth, policy stays
  shell-side), **§3.4** (content-addressed idempotency, the no-op shape, no
  `/changes` frame, the **L7** concurrency correction), **§3.5** (the validation
  matrix), **§3.7** (the consumer appendix and the measured body spellings),
  **§4** (properties, the closed value-type set, validate-first), **§5** (the
  three constraint kinds, label-scoped compilation, A1/B1, no drop route),
  **§6.1** (version model, `registrySchemaVersion` `1..=3`, R9's three
  constants), **§6.4** (data inconsistency vs corruption), **§6.5** (the status
  key and the `Degraded` rule), **§9** Q1–Q6 and **§9.1** (the in-force
  decisions), **§12** (the close-out, the landed units and their commits).
- `docs/specs/engine-wire-contract.md` — **§4.3** (the canonical
  `{code, message}`), **§11** (the status/code map; the ontology family adds no
  row — "unknown ontology type" is a 400 `validation_error`, never a new 404),
  **§14.5** (the transport token and `401`), **§14.10** (the batch surface).
- `docs/specs/ontology-should-have-review.md` — **SH-1** (wiki-scoped records),
  **SH-3**/**SH-44** (the two subject arms, `Community` unaddressable,
  enumerate-or-400), **SH-12** (`required_property` is custom-only),
  **SH-45**/E1-2 (resolvability), **SH-20**/SH-46 (the reported type and the
  aggregates), **D3-8** (built-in tokens for two kinds only), **E1-1**
  (`ruleKey` grammar), **E1-6** (refusal placement), **E1-8** (`false` is
  unreachable via v1), **E4-2** (`required_property` reads the rule's own arm
  type), **E4-3**/**E5-5** (the reported rule-enumerated type).
- `docs/specs/gnosis.md` **§4.2** (the graph model and the four node kinds) and
  **§4.2.8** (the manual override: a type, a fact, a community may be declared
  directly); **§4.9** is the soft-requirement clause set, not this surface's.
- Code constants (read-only verification for this guide):
  `src/ontology.rs:88-120` (`RESERVED_NODE_KINDS`, `RESERVED_EDGE_KINDS`,
  `INIT_CONSTRAINTS`), `:225-244` (`validate_type_name` — the capital-first
  grammar), `:246-285` (`RESERVED_LABELS`, `RESERVED_INDEXES`,
  `reserved_type_names`, `is_reserved_type_name`), `:841-900`
  (`validate_property_name`, `reserved_property_names`), `:301-303`
  (`type_content_hash`), `:933-1010` (`constraint_name`,
  `compile_constraint_cypher`), `:1089-1118` (`annotation_label`,
  `parse_annotation_label`); `src/server.rs:149-298` (the 41-row
  `route_bijection`, rows 23–28); `src/wire/ontology.rs:41-172` (the four method
  tokens and their `args`), `:266-314` (the applied/no-op/error envelopes);
  `src/relate/store.rs:1467-1650` (`declare_ontology_type`, grammar then reserved
  as the transaction's first step), `:1680-1968` (`declare_ontology_property`),
  `:1969-2150` (`declare_ontology_constraint`, the compiled-name `409`),
  `:2288` (`tombstone_ontology_type`, no wire route), `:3481-3745`
  (`assign_ontology_instance`, the validation order), `:3747-3790`
  (`list_ontology_instances`, the undeclared-type refusal),
  `:12149-12164` (`node_exists_on`, the `:N` identity); `src/auth.rs:200-253`
  (the `401` and the outermost layer); `src/facts/mod.rs:77-87` (`FactView` — no
  type field).
- Tests (the measured evidence): `tests/ontology_surface_conformance.rs`
  (the reserved set, idempotency, migrations, tombstones),
  `tests/ontology_wire_conformance.rs` (the key sets, the envelopes, the error
  classes), `tests/ontology_live.rs` (the spawned-binary roundtrip, including the
  status key), `tests/props_ontology.rs` and `tests/blind_ontology_facts_greens.rs`
  (property/adversarial cells).
- Companions: `docs/consumer-should-have-guide.md` (the soft-requirement layer
  that reads these types: rules, waivers, the incomplete view) and
  `docs/consumer-batch-guide.md` (`POST /batch`, the eight ops, and
  `assignOntologyInstance`'s `"0"` token).
