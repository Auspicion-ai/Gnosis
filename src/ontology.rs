//! O1/O2/O3 — the ontology registry: the reserved built-ins as data, the read
//! surface, custom-type/property declarations, and the type-scoped annotation
//! records that carry instance values.
//!
//! Contract: `docs/specs/ontology-surface-spec.md` §2.3 (Option C — a registry
//! beside the structural kinds), §3.1/§3.2 (the `GET /ontology` body and the
//! camelCase/plain-JSON conventions), §3.4/§3.5 (content-addressed idempotency,
//! the `409`, and the reserved-name refusal), §5 (the reserved seven) and
//! §7 O1/O2.
//!
//! **The reservation is data, not prose.** [`RESERVED_NODE_KINDS`],
//! [`RESERVED_EDGE_KINDS`] and [`INIT_CONSTRAINTS`] are the one in-repo source
//! the registry serves and the adapter's `init_schema` *reads* (so an eighth
//! init-time constraint is impossible to add without moving this table and
//! reddening `tests/ontology_surface_conformance.rs`). The route/wire-code
//! counts are the **pre-existing** 22/22: the ontology family's own rows are
//! appended *after* them and are deliberately not reserved entries.
//!
//! Nothing here is a second graph model: the node/edge kinds are the real
//! `NodeKind`/`EdgeKind` variants (their wire tokens come from their own serde
//! impl), the constraints are the real init-time names, and the counts are
//! measured from the existing route/wire tables at read time.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::store::{DocumentId, EdgeIdRef, EdgeKind, NodeId, NodeKind};

/// The reserved `:Meta` node's `name` key (the adapter's metadata pattern).
pub const REGISTRY_META_NAME: &str = "ontology_registry";

/// **`ONTOLOGY-WIKI-SCOPED` OW-1** — the per-wiki registry record's `name`
/// literal. One `(:Meta {name:'ontology_registry_wiki', wiki_id})` per wiki; the
/// store-level [`REGISTRY_META_NAME`] record keeps only the format and the
/// migration log (OW-2).
pub const REGISTRY_WIKI_META_NAME: &str = "ontology_registry_wiki";

/// The registry record's JSON-text field carrying the declarations (spec
/// §6.1). Relate rejects nested lists, so the array is stored as a JSON string
/// and parsed on load — a format field, never a second source of truth.
pub const REGISTRY_TYPES_FIELD: &str = "types";

/// The append-only version log's JSON-text field (spec §6.1).
pub const REGISTRY_VERSIONS_FIELD: &str = "versions";

/// The maximum number of version-log entries `GET /ontology` returns (spec
/// §6.1: the change-retention default, `src/relate/store.rs:117`).
pub const MAX_VERSION_ENTRIES: usize = 256;

/// The **oldest** record format this build reads and the format a store written
/// before this build's migrations still carries (spec §6.1): the lower bound of
/// the readable range and the `schemaVersionFrom` of a legacy store's migration
/// record.
///
/// **R9 (2026-12-18)** — renamed from `REGISTRY_SCHEMA_VERSION`, which it was:
/// that name claimed this constant was the format a **new** store is created
/// with, and it was not (a fresh in-memory store served 1 while its labels were
/// already entity-scoped, and a fresh durable store only reached 3 by running
/// the label-scope migration over a store that had nothing legacy in it). A new
/// record is born at [`REGISTRY_SCHEMA_VERSION_CURRENT`]; this constant is the
/// migration **source** only.
pub const REGISTRY_SCHEMA_VERSION_LEGACY: u32 = 1;

/// **R9 — the record format a NEW registry record is created with** (spec §6.1):
/// in-memory and fresh durable alike. A new store is therefore born at the
/// current format and owes **no** migration record; only a store recorded at an
/// older format (1/2) is migrated, and that move is recorded (§6.3).
pub const REGISTRY_SCHEMA_VERSION_CURRENT: u32 = 4;

/// M1/B1 — the record format the breaking migrations this build can **perform**
/// write, and the upper bound of the readable range (§6.1/§6.3): format 2 added
/// the migration log with the hard remove/rename payloads (M1/M2); format 3
/// (**B1, 2026-12-18**) adds the entity-scoped annotation-label scheme and the
/// dated `labelScope` migration payload. The deltas are additive — the registry
/// gains [`REGISTRY_MIGRATIONS_FIELD`] at 2 and an entity-scoped label/record
/// shape at 3, both `serde(default)`-readable — so the reader accepts
/// `REGISTRY_SCHEMA_VERSION_LEGACY..=REGISTRY_SCHEMA_VERSION_MIGRATED`.
///
/// **R9** — this is the same number as [`REGISTRY_SCHEMA_VERSION_CURRENT`]
/// today, and the two names are deliberately kept apart: *current* is what a new
/// record is **born** at, *migrated* is what a legacy store is **moved** to. A
/// migration on a store already at the current format records `3 → 3` (the
/// record shape it already carries is the one that migration writes, so there is
/// no format to mint); minting a format above what the build reads would make
/// the store unreadable on the next open. A value above this constant is the
/// §6.4 data inconsistency (`valid:false`), never a silent accept.
pub const REGISTRY_SCHEMA_VERSION_MIGRATED: u32 = REGISTRY_SCHEMA_VERSION_CURRENT;

/// **`ONTOLOGY-WIKI-SCOPED` C-3/N-2 (decided 2026-12-23)** — the fork's
/// **bench acceptance ceiling**, a compile-time constant (never a configuration
/// read, an environment variable, a `GNOSIS-SERVER-*` key or a sixth
/// configuration form). It is **not a runtime gate**: the fork records its own
/// elapsed time (`tookMs`) in the `wikiScope` record and warns above this
/// ceiling, but the open **never refuses** — a store that exceeds the budget is
/// a return to the gate, not an unopenable store.
pub const FORK_WALL_CLOCK_CEILING: u64 = 5_000;

/// A fresh registry's `ontologyVersion` (spec §6.1: no custom entries yet; the
/// built-ins are always present and are not versioned).
pub const INITIAL_ONTOLOGY_VERSION: u64 = 0;

/// The 4 structural node kinds — reserved and immutable (spec §1.1).
pub const RESERVED_NODE_KINDS: [NodeKind; 4] = [
    NodeKind::Content,
    NodeKind::Fact,
    NodeKind::Reference,
    NodeKind::Community,
];

/// The 9 structural edge kinds — reserved and immutable (spec §1.2).
pub const RESERVED_EDGE_KINDS: [EdgeKind; 9] = [
    EdgeKind::Link,
    EdgeKind::Embed,
    EdgeKind::Crosslink,
    EdgeKind::DocHead,
    EdgeKind::NextSection,
    EdgeKind::DocEnd,
    EdgeKind::DocChild,
    EdgeKind::Relation,
    EdgeKind::Member,
];

/// The 7 init-time unique constraints as `(name, label, property)` — the one
/// source `RelateEngine::init_schema` compiles into `CREATE CONSTRAINT`
/// statements and the registry projects (spec §1.4/§5.5).
pub const INIT_CONSTRAINTS: [(&str, &str, &str); 7] = [
    ("wiki_id", "Wiki", "wiki_id"),
    ("doc_id", "Doc", "doc_id"),
    ("node_key", "N", "key"),
    ("community_id", "Community", "community_id"),
    ("alias_key", "Alias", "key"),
    ("canonical_key", "Canonical", "key"),
    ("fact_uid", "Fact", "uid"),
];

/// The number of pre-existing routes reserved by spec §1.5. The ontology rows
/// are appended *after* these and are not part of the reserved set.
pub const RESERVED_ROUTE_COUNT: usize = 22;

// ---------------------------------------------------------------------------
// O2 — the declaration record and its validated vocabulary (§3.5 / §9 Q1)
// ---------------------------------------------------------------------------

/// The two declaration surfaces a custom type may occupy (spec §3.4's natural
/// key `(entity, name)`). The wire tokens are the lower-case `node` /
/// `relationship` of the request args; the Rust spelling is this variant set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OntologyEntity {
    Node,
    Relationship,
}

impl OntologyEntity {
    /// The wire token (`"node"` / `"relationship"`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Node => "node",
            Self::Relationship => "relationship",
        }
    }

    /// Parse the wire token. An unknown token is a `validation_error` (spec
    /// §3.5), never an `invalid_envelope`: the field decoded as a string and
    /// only its vocabulary membership fails.
    pub fn from_wire(s: &str) -> Option<Self> {
        match s {
            "node" => Some(Self::Node),
            "relationship" => Some(Self::Relationship),
            _ => None,
        }
    }

    /// The compiled **constraint-name** entity token (A1, 2026-12-17):
    /// `node` / `rel`. This is deliberately distinct from the wire token
    /// (`node` / `relationship`): a relate constraint name is a compact DDL
    /// identifier, and the relationship form is the documented short `rel`
    /// so the name grammar stays `ont_<entity>_<type>_<property>_<kind>`.
    /// Both terms are fixed vocabulary, never raw input.
    pub fn constraint_token(&self) -> &'static str {
        match self {
            Self::Node => "node",
            Self::Relationship => "rel",
        }
    }
}

/// One accepted custom type declaration, as stored in the registry's `types`
/// JSON-text field and served in `GET /ontology`'s `nodeTypes` /
/// `relationshipTypes` arrays (camelCase, spec §3.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyTypeDeclaration {
    pub entity: OntologyEntity,
    pub name: String,
    pub content_hash: String,
    pub version: u64,
    pub at: String,
    /// O5 — the tombstone marker (spec §6.3): `true` refuses **new** instances
    /// while existing instance reads and the status stay valid. `serde(default)`
    /// keeps an O1–O4 record (which predates the field) readable: a missing key
    /// is an un-tombstoned declaration, never a refused open.
    #[serde(default)]
    pub deprecated: bool,
    /// **`ONTOLOGY-WIKI-SCOPED` OW-3/§4.1** — the declaration's wiki,
    /// denormalised from the owning record's key. Every declaration is per-wiki;
    /// `skip_serializing_if` keeps a pre-proposal record's bytes unchanged on
    /// the wire.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub wiki_id: String,
    /// **OW-16/H-3** — the provenance flag: a declaration the fork copied
    /// carries `forked:true` until a provenance write (OW-8's second arm) clears
    /// it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub forked: bool,
    /// The migration timestamp a copied declaration was flagged at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forked_at: Option<String>,
}

/// One append-only version-log entry (spec §6.1):
/// `{version, op, entity, type?, name, property?, kind?, at, contentHash}`.
///
/// **L6 (2026-12-18) — the entry identifies the type.** `type` names the custom
/// type the entry concerns (for a type declaration, the type itself; for a
/// property/constraint, its owning type), and a constraint entry also carries
/// its `property` and `kind`. The fields are **additive**: every one is
/// `Option`/`serde(default)`, so a pre-L6 log (which has only the original
/// `{version, op, entity, name, at, contentHash}` keys) keeps parsing and a
/// consumer that only reads `name` is unaffected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyVersionEntry {
    pub version: u64,
    pub op: String,
    pub entity: OntologyEntity,
    pub name: String,
    /// L6 — the custom type the entry concerns (`"type"` on the wire).
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub type_name: Option<String>,
    /// L6 — a constraint entry's property.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub property: Option<String>,
    /// L6 — a constraint entry's kind (`unique`/`exists`/`key`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    pub at: String,
    pub content_hash: String,
    /// **`ONTOLOGY-WIKI-SCOPED` OW-3/§4.1** — the log entry's owning wiki (empty
    /// on a legacy record; skipped on the wire for a legacy entry).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub wiki_id: String,
}

/// The one custom-type naming grammar (spec §9 Q1, in force): a capital letter
/// followed by up to 63 ASCII alphanumerics.
pub fn validate_type_name(name: &str) -> Result<(), String> {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_uppercase() => {}
        _ => {
            return Err(format!(
                "ontology type name {name:?} must start with an ASCII capital letter"
            ))
        }
    }
    if !chars.all(|c| c.is_ascii_alphanumeric()) {
        return Err(format!(
            "ontology type name {name:?} may contain only ASCII letters and digits"
        ));
    }
    if name.len() > 64 {
        return Err(format!("ontology type name {name:?} exceeds 64 characters"));
    }
    Ok(())
}

/// The reserved labels and indexes the annotation/storage layer already owns.
/// A custom type may not shadow one of these (spec §3.5's reserved-set check).
pub const RESERVED_LABELS: [&str; 9] = [
    "Wiki",
    "Doc",
    "N",
    "Community",
    "Alias",
    "Canonical",
    "Fact",
    "Meta",
    "Change",
];

/// The two derived-index names the adapter creates at init (spec §1.4).
pub const RESERVED_INDEXES: [&str; 2] = ["node_text", "node_vec"];

/// Every name a custom type declaration may not take: the built-in kind
/// tokens, the seven init-time constraint names, the storage labels and the
/// derived-index names (spec §1.5/§3.5). Measured from the same tables the
/// reservation test reads; the annotation label prefix (`Ont_`) is added by a
/// later unit and is not a v1 declaration name.
pub fn reserved_type_names() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    names.extend(node_kind_tokens());
    names.extend(edge_kind_tokens());
    names.extend(constraint_names());
    names.extend(RESERVED_LABELS.iter().map(|s| (*s).to_string()));
    names.extend(RESERVED_INDEXES.iter().map(|s| (*s).to_string()));
    names.sort();
    names.dedup();
    names
}

/// Whether `name` collides with a reserved name (spec §3.5).
pub fn is_reserved_type_name(name: &str) -> bool {
    reserved_type_names()
        .iter()
        .any(|reserved| reserved == name)
}

/// The `skip_serializing_if` predicate for the provenance flag: a
/// non-forked declaration keeps the legacy bytes (no `forked` key).
fn is_false(value: &bool) -> bool {
    !*value
}

/// FNV-1a over a byte stream. The one hash helper for declarations (spec §3.4);
/// stable across a durable reopen and carrying no dependency (spec C-8).
fn fnv1a(bytes: impl IntoIterator<Item = u8>) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// The canonical content hash of a type declaration (spec §3.4). The canonical
/// content is the natural key `(entity, name)`; the separator is a byte that
/// cannot occur in either term.
pub fn type_content_hash(entity: OntologyEntity, name: &str) -> String {
    fnv1a(entity.as_str().bytes().chain([0x1f]).chain(name.bytes()))
}

/// The number of §11 wire codes reserved by spec §1.5 (the `StoreError`
/// variants / `code_table()` rows). O1 adds no variant and no row.
pub const RESERVED_WIRE_CODE_COUNT: usize = 22;

/// A unit variant's own serde token (e.g. `NodeKind::Content` ⇒ `"Content"`).
fn serde_token<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(token)) => token,
        _ => String::new(),
    }
}

/// The reserved node-kind wire tokens, in the enum's declaration order.
pub fn node_kind_tokens() -> Vec<String> {
    RESERVED_NODE_KINDS.iter().map(serde_token).collect()
}

/// The reserved edge-kind wire tokens, in the enum's declaration order.
pub fn edge_kind_tokens() -> Vec<String> {
    RESERVED_EDGE_KINDS.iter().map(serde_token).collect()
}

/// The reserved init-time constraint names, in `init_schema`'s order.
pub fn constraint_names() -> Vec<String> {
    INIT_CONSTRAINTS
        .iter()
        .map(|(name, _, _)| (*name).to_string())
        .collect()
}

/// The §3.1 `builtins` object: the reserved sets projected verbatim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyBuiltins {
    pub node_kinds: Vec<String>,
    pub edge_kinds: Vec<String>,
    pub constraints: Vec<String>,
}

impl OntologyBuiltins {
    /// The reserved sets, in the tree's own order.
    pub fn reserved() -> Self {
        Self {
            node_kinds: node_kind_tokens(),
            edge_kinds: edge_kind_tokens(),
            constraints: constraint_names(),
        }
    }
}

/// The §3.1 `counts` object. **Custom entries only**: the seven built-ins stay
/// in `builtins.constraints` and are never counted here (spec §3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyCounts {
    pub node_types: u64,
    pub relationship_types: u64,
    pub properties: u64,
    pub constraints: u64,
}

impl OntologyCounts {
    /// The counts of the registry's **custom** entries (the seven built-ins are
    /// never counted, spec §3.1). O4 computed these inline in
    /// [`OntologyBody::from_parts`]; O5's status projection shares the one rule.
    pub fn custom(
        types: &[OntologyTypeDeclaration],
        properties: &[OntologyPropertyDeclaration],
        constraints: &[OntologyConstraintDeclaration],
    ) -> Self {
        Self {
            node_types: types
                .iter()
                .filter(|d| d.entity == OntologyEntity::Node)
                .count() as u64,
            relationship_types: types
                .iter()
                .filter(|d| d.entity == OntologyEntity::Relationship)
                .count() as u64,
            properties: properties.len() as u64,
            constraints: constraints.len() as u64,
        }
    }
}

/// O5 — the **status projection** of the registry (spec §6.5): the one additive
/// camelCase key `HealthReport` gains. It is an **input** to [`crate::status::health`],
/// never a default there; the producer hands it the registry's own summary so
/// the projection invents no version/count. An empty registry projects
/// `{version:0, valid:true, counts:{…0}}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyStatus {
    pub version: u64,
    pub valid: bool,
    pub counts: OntologyCounts,
    /// **`ONTOLOGY-WIKI-SCOPED` OW-13** — the one additive sub-key: the same
    /// derived per-wiki array `GET /ontology` serves (one producer, so the two
    /// cannot disagree).
    #[serde(default)]
    pub wikis: Vec<OntologyWikiSummary>,
}

/// One entry of the derived `wikis[]` array (OW-7/OW-13): the wiki's identity,
/// version, validity, normalised term and four copy counts — never a name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyWikiSummary {
    pub wiki_id: String,
    pub version: u64,
    pub valid: bool,
    pub term: String,
    pub counts: OntologyCounts,
}

impl OntologyStatus {
    /// The empty registry's status: version 0, valid, zero custom entries.
    pub fn empty() -> Self {
        Self {
            version: INITIAL_ONTOLOGY_VERSION,
            valid: true,
            counts: OntologyCounts {
                node_types: 0,
                relationship_types: 0,
                properties: 0,
                constraints: 0,
            },
            wikis: Vec::new(),
        }
    }
}

/// The exact `GET /ontology` body of spec §3.1 (camelCase, plain JSON).
///
/// O1 served an empty declaration set; O2 fills the arrays from the registry's
/// accepted declarations and its append-only version log (§6.1). The built-ins
/// and the key set are unmoved (the growth is additive).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyBody {
    pub version: u64,
    pub registry_schema_version: u32,
    pub valid: bool,
    pub errors: Vec<String>,
    pub builtins: OntologyBuiltins,
    pub node_types: Vec<serde_json::Value>,
    pub relationship_types: Vec<serde_json::Value>,
    pub properties: Vec<serde_json::Value>,
    pub constraints: Vec<serde_json::Value>,
    pub counts: OntologyCounts,
    pub versions: Vec<serde_json::Value>,
    /// **`ONTOLOGY-WIKI-SCOPED` OW-7** — the per-wiki body's wiki identity
    /// (`GET /wikis/:id/ontology` only; absent on the store-level read).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wiki_id: Option<String>,
    /// OW-5/§6.2 — the normalised wiki term, served on the per-wiki body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wiki_term: Option<String>,
    /// **M-4/C-6** — the store-level read's by-key counts, beside `counts`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distinct: Option<OntologyCounts>,
    /// **OW-7/OW-13** — the derived per-wiki summaries on the store-level read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wikis: Option<Vec<OntologyWikiSummary>>,
}

impl OntologyBody {
    /// The empty registry's body: version 0, `registrySchemaVersion`
    /// [`REGISTRY_SCHEMA_VERSION_CURRENT`] (R9: a new record is born at the
    /// current format), the reserved built-ins, and zero custom entries in
    /// every array/count.
    pub fn empty(version: u64, valid: bool, errors: Vec<String>) -> Self {
        Self::from_parts(
            version,
            REGISTRY_SCHEMA_VERSION_CURRENT,
            valid,
            errors,
            &[],
            &[],
            &[],
            &[],
        )
    }

    /// The served body from the registry's accepted declarations and version
    /// log. `nodeTypes` / `relationshipTypes` are the declaration records split
    /// by entity; `counts` are custom entries only and `versions` is bounded to
    /// the most recent [`MAX_VERSION_ENTRIES`] entries (spec §3.1/§6.1).
    ///
    /// M1 — `registry_schema_version` is the **store's own** recorded format,
    /// not this build's constant: a store migrated by a hard remove reads 2
    /// (§6.3), a store that never migrated reads 1. The projection invents no
    /// version, the §6.5 `health` rule.
    #[allow(clippy::too_many_arguments)]
    pub fn from_parts(
        version: u64,
        registry_schema_version: u32,
        valid: bool,
        errors: Vec<String>,
        types: &[OntologyTypeDeclaration],
        properties: &[OntologyPropertyDeclaration],
        constraints: &[OntologyConstraintDeclaration],
        versions: &[OntologyVersionEntry],
    ) -> Self {
        let to_value = |v: &OntologyVersionEntry| {
            serde_json::to_value(v).expect("an ontology version entry serializes")
        };
        let mut node_types = Vec::new();
        let mut relationship_types = Vec::new();
        for declaration in types {
            let value =
                serde_json::to_value(declaration).expect("an ontology type declaration serializes");
            match declaration.entity {
                OntologyEntity::Node => node_types.push(value),
                OntologyEntity::Relationship => relationship_types.push(value),
            }
        }
        let counts = OntologyCounts::custom(types, properties, constraints);
        let properties: Vec<serde_json::Value> = properties
            .iter()
            .map(|p| serde_json::to_value(p).expect("an ontology property declaration serializes"))
            .collect();
        let constraints: Vec<serde_json::Value> = constraints
            .iter()
            .map(|c| {
                serde_json::to_value(c).expect("an ontology constraint declaration serializes")
            })
            .collect();
        let skip = versions.len().saturating_sub(MAX_VERSION_ENTRIES);
        Self {
            version,
            registry_schema_version,
            valid,
            errors,
            builtins: OntologyBuiltins::reserved(),
            counts,
            node_types,
            relationship_types,
            properties,
            constraints,
            versions: versions[skip..].iter().map(to_value).collect(),
            wiki_id: None,
            wiki_term: None,
            distinct: None,
            wikis: None,
        }
    }

    /// The per-wiki body (`GET /wikis/:id/ontology`, OW-7): the same landed
    /// shape plus `wikiId`/`wikiTerm`, and no store-level `distinct`/`wikis`.
    pub fn with_wiki(mut self, wiki_id: &str, wiki_term: &str) -> Self {
        self.wiki_id = Some(wiki_id.to_string());
        self.wiki_term = Some(wiki_term.to_string());
        self.distinct = None;
        self.wikis = None;
        self
    }

    /// The store-level body (`GET /ontology`, OW-7): `counts` are copies, and the
    /// by-key `distinct` plus the per-wiki `wikis[]` ride beside them.
    pub fn with_store_summary(
        mut self,
        distinct: OntologyCounts,
        wikis: Vec<OntologyWikiSummary>,
    ) -> Self {
        self.wiki_id = None;
        self.wiki_term = None;
        self.distinct = Some(distinct);
        self.wikis = Some(wikis);
        self
    }
}

// ---------------------------------------------------------------------------
// O3 — properties, value types, annotation identities and instance reads
// (spec §4.1–§4.6)
// ---------------------------------------------------------------------------

/// The closed §4.1 value-type set. The wire token is exactly the declared
/// `valueType` string; `list<…>` is one level, homogeneous and null-free.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OntologyValueType {
    #[serde(rename = "string")]
    String,
    #[serde(rename = "int")]
    Int,
    #[serde(rename = "float")]
    Float,
    #[serde(rename = "bool")]
    Bool,
    #[serde(rename = "list<string>")]
    ListString,
    #[serde(rename = "list<int>")]
    ListInt,
    #[serde(rename = "list<float>")]
    ListFloat,
    #[serde(rename = "list<bool>")]
    ListBool,
}

impl OntologyValueType {
    /// The canonical §4.1 wire token.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::String => "string",
            Self::Int => "int",
            Self::Float => "float",
            Self::Bool => "bool",
            Self::ListString => "list<string>",
            Self::ListInt => "list<int>",
            Self::ListFloat => "list<float>",
            Self::ListBool => "list<bool>",
        }
    }

    /// Parse the closed token set. Anything else is a declaration-time
    /// `validation_error` (§4.1/§3.5), never a second vocabulary.
    pub fn from_wire(token: &str) -> Option<Self> {
        match token {
            "string" => Some(Self::String),
            "int" => Some(Self::Int),
            "float" => Some(Self::Float),
            "bool" => Some(Self::Bool),
            "list<string>" => Some(Self::ListString),
            "list<int>" => Some(Self::ListInt),
            "list<float>" => Some(Self::ListFloat),
            "list<bool>" => Some(Self::ListBool),
            _ => None,
        }
    }

    /// Whether this is a list type (never a legal `unique`/`key` target, §5.1).
    pub fn is_list(&self) -> bool {
        matches!(
            self,
            Self::ListString | Self::ListInt | Self::ListFloat | Self::ListBool
        )
    }
}

/// The three creatable constraint kinds (spec §5.1): `unique` (at most one
/// instance of the type per value), `exists` (every instance has the property)
/// and `key` (`unique` + `exists`). Every kind is scalar-property-only; a list
/// property may carry only `exists` (§5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OntologyConstraintKind {
    Unique,
    Exists,
    Key,
}

impl OntologyConstraintKind {
    /// The canonical wire token.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Unique => "unique",
            Self::Exists => "exists",
            Self::Key => "key",
        }
    }

    /// Parse the closed §5.1 token set. Anything else is a declaration-time
    /// `validation_error`, never a second vocabulary.
    pub fn from_wire(token: &str) -> Option<Self> {
        match token {
            "unique" => Some(Self::Unique),
            "exists" => Some(Self::Exists),
            "key" => Some(Self::Key),
            _ => None,
        }
    }

    /// Whether the kind requires every instance to carry the property (`exists`
    /// and `key`, §5.1/§5.6).
    pub fn requires_presence(&self) -> bool {
        matches!(self, Self::Exists | Self::Key)
    }

    /// Whether the kind requires the property's values to be unique (`unique`
    /// and `key`, §5.1).
    pub fn requires_uniqueness(&self) -> bool {
        matches!(self, Self::Unique | Self::Key)
    }
}

/// One accepted custom constraint declaration, stored in the registry's
/// `constraints` JSON-text field and served in `GET /ontology`'s `constraints`
/// array (spec §3.1/§5.3). The natural key is
/// `(entity, type, property, kind)`; `name` is the deterministic compiled
/// relate constraint name (`ont_<entity>_<type>_<property>_<kind>`, A1
/// 2026-12-17 — the entity token keeps a node type and a relationship type of
/// the same name from colliding on one compiled name).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyConstraintDeclaration {
    pub entity: OntologyEntity,
    #[serde(rename = "type")]
    pub type_name: String,
    pub property: String,
    pub kind: OntologyConstraintKind,
    pub name: String,
    pub content_hash: String,
    pub version: u64,
    pub at: String,
    /// **`ONTOLOGY-WIKI-SCOPED` OW-5** — the owning wiki.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub wiki_id: String,
    /// **OW-16/H-3** — the fork's provenance flag.
    #[serde(default, skip_serializing_if = "is_false")]
    pub forked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forked_at: Option<String>,
}

/// The `constraints` registry field (spec §6.1; a JSON-text field because
/// relate rejects nested lists — a format field, never a second source of
/// truth).
pub const REGISTRY_CONSTRAINTS_FIELD: &str = "constraints";

/// One accepted custom property declaration, stored in the registry's
/// `properties` JSON-text field and served in `GET /ontology`'s `properties`
/// array (spec §3.1/§4.2). The natural key is `(entity, type, name)` and the
/// content hash covers `valueType`/`required`/`default` (§3.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyPropertyDeclaration {
    pub entity: OntologyEntity,
    #[serde(rename = "type")]
    pub type_name: String,
    pub name: String,
    pub value_type: OntologyValueType,
    pub required: bool,
    pub default: Option<serde_json::Value>,
    pub content_hash: String,
    pub version: u64,
    pub at: String,
    /// **`ONTOLOGY-WIKI-SCOPED` OW-4** — the owning wiki (empty on a legacy
    /// record; skipped on the wire for a legacy declaration).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub wiki_id: String,
    /// **OW-16/H-3** — the fork's provenance flag.
    #[serde(default, skip_serializing_if = "is_false")]
    pub forked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forked_at: Option<String>,
}

/// The `properties` registry field (spec §6.1; a JSON-text field because relate
/// rejects nested lists — a format field, never a second source of truth).
pub const REGISTRY_PROPERTIES_FIELD: &str = "properties";

/// M1 — the registry's **migration log** field (§6.3): the append-only,
/// durable record of every breaking migration a store has had. A JSON-text
/// field beside the version log, bounded by the same
/// [`MAX_VERSION_ENTRIES`] retention; absent in a format-1 record, so a store
/// that never migrated reads an empty log. It is the **operator** record (a
/// store-level accessor, no wire key and no route): the wire `versions` log's
/// `op` vocabulary stays the closed `add`/`tombstone` pair.
pub const REGISTRY_MIGRATIONS_FIELD: &str = "migrations";

/// §6.1 — the `versions` log's **closed `op` vocabulary**, as one list.
///
/// The producer writes exactly these two tokens (the declaration write's `add`,
/// the tombstone's `tombstone`); the import re-validates an artifact's log against
/// the same list (**OW-S3b/M-3**), so a log entry carrying a third op is a
/// malformed artifact rather than a silently restored history.
pub const ONTOLOGY_VERSION_OPS: [&str; 2] = ["add", "tombstone"];

/// The migration kinds v1 knows (§6.3): a hard remove of a custom type, from M2
/// a **rename** (add-new + tombstone-old + move the instances), and from B1 the
/// open-time **label-scope** migration (re-label the shared pre-A1
/// `:Ont_<type>` annotations and recreate their native constraints on the
/// entity-scoped labels). Typed, never a stringly tag; the wire spellings are
/// `hardRemove`/`rename`/`labelScope`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OntologyMigrationKind {
    HardRemove,
    Rename,
    LabelScope,
    /// **`ONTOLOGY-WIKI-SCOPED` OW-16/§5.1** — the open-time per-wiki fork. The
    /// only new kind; `LabelScope` stays readable for its landed records and is
    /// never produced by this build.
    WikiScope,
}

impl OntologyMigrationKind {
    /// The stored/wire token (`"hardRemove"` / `"rename"` / `"labelScope"`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HardRemove => "hardRemove",
            Self::Rename => "rename",
            Self::LabelScope => "labelScope",
            Self::WikiScope => "wikiScope",
        }
    }
}

/// What became of one compiled native `ont_*` constraint during a migration.
/// [`Self::Dropped`] is the measured `DROP CONSTRAINT` success;
/// [`Self::Inert`] is the documented fallback (§5.4/§6.3) — relate refused the
/// drop, so the constraint is left in the schema, recorded as inert, never
/// claimed as dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OntologyConstraintDropOutcome {
    Dropped,
    Inert,
}

/// One compiled constraint's fate inside a migration record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyConstraintDrop {
    /// The compiled relate constraint name
    /// (`ont_<entity>_<type>_<property>_<kind>`, A1; a pre-A1 store's legacy
    /// `ont_<type>_<property>_<kind>` when reconciling).
    pub name: String,
    pub outcome: OntologyConstraintDropOutcome,
    /// The relate refusal's own text when `outcome` is `inert`; `None` on a
    /// clean drop.
    pub detail: Option<String>,
}

/// Everything a hard-remove migration removed (§6.3): the declaration, its
/// per-type properties, its per-type constraint declarations, and the fates of
/// the compiled native constraints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyMigrationRemovals {
    /// **OW-11/H-2** — the wiki the removal was scoped to. Absent on a
    /// pre-proposal record, which is read as store-wide (it was).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub wiki_id: String,
    #[serde(rename = "type")]
    pub removed_type: OntologyTypeDeclaration,
    pub properties: Vec<OntologyPropertyDeclaration>,
    pub constraints: Vec<OntologyConstraintDeclaration>,
    pub native_constraints: Vec<OntologyConstraintDrop>,
}

/// M2 — everything a **rename** migration moved and dropped (§6.3): the old and
/// new type names, the number of annotation records re-labelled, and the fate of
/// each compiled native constraint of the **old** type. The new type's
/// constraints were declared by the caller in the add-new half, so they are
/// neither recreated nor recorded here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyMigrationRename {
    /// **OW-11/H-2** — the wiki the rename was scoped to.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub wiki_id: String,
    pub from: String,
    pub to: String,
    /// The measured number of `:Ont_<from>` records re-labelled `:Ont_<to>`.
    pub moved: u64,
    /// The old type's compiled `ont_*` constraints: dropped first (measured),
    /// or left inert with relate's own refusal text (§6.3's fallback).
    pub native_constraints: Vec<OntologyConstraintDrop>,
}

/// B1 — one registry declaration whose served compiled name was reconciled from
/// the pre-A1 type-scoped form to the entity-scoped form during the open-time
/// label-scope migration (the L5 reconcile, recorded so the log is complete).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyConstraintRename {
    pub from: String,
    pub to: String,
    pub entity: OntologyEntity,
    #[serde(rename = "type")]
    pub type_name: String,
    pub property: String,
    pub kind: OntologyConstraintKind,
}

/// B1 — the label-scope migration's payload (§6.3): the pre-A1 shared labels it
/// found, the measured number of annotation rows it re-labelled, the legacy
/// native constraints it dropped, the entity-scoped native constraints it
/// ensured, and the registry names it reconciled. Zero counts are meaningful:
/// a store with no legacy data still records the migration (the format moved
/// once), so the record states that nothing was moved rather than hiding it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyMigrationLabelScope {
    /// The shared pre-A1 labels found (`Ont_<type>`), sorted.
    pub legacy_labels: Vec<String>,
    /// The measured number of annotation rows re-labelled.
    pub moved: u64,
    /// The legacy shared-label native constraints dropped (or `inert` with
    /// relate's own refusal text — never claimed as dropped).
    pub native_constraints: Vec<OntologyConstraintDrop>,
    /// The entity-scoped native constraints ensured with
    /// `CREATE CONSTRAINT … IF NOT EXISTS` (idempotent on a re-run).
    pub recreated: Vec<String>,
    /// The registry declaration names reconciled to the entity-scoped form.
    pub reconciled: Vec<OntologyConstraintRename>,
}

/// **`ONTOLOGY-WIKI-SCOPED` OW-5/§5.1** — one wiki's derived term in the fork
/// record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyWikiTermRecord {
    pub wiki_id: String,
    pub wiki_term: String,
}

/// One wiki's copied-declaration counts in the fork record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyWikiForkRecord {
    pub wiki_id: String,
    pub types: u64,
    pub properties: u64,
    pub constraints: u64,
    pub instances: u64,
    pub version: u64,
    pub forked: bool,
}

/// The fork's content-hash rewrite counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyWikiScopeHashes {
    pub from: String,
    pub rewritten_declarations: u64,
    pub rewritten_log_entries: u64,
    pub names_reconciled: u64,
}

/// The fork's label and native-constraint moves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyWikiScopeLabels {
    pub moved: u64,
    /// **M-13** — annotation **identities** (distinct `(entity, document)` pairs,
    /// not raw rows) whose document could not be resolved. They are reported,
    /// never deleted (the §6.4 orphan rule).
    #[serde(default)]
    pub orphans: u64,
    pub legacy_labels: Vec<String>,
    pub native_constraints: Vec<OntologyConstraintDrop>,
    pub recreated: Vec<String>,
    pub reconciled: Vec<OntologyConstraintRename>,
}

/// **`ONTOLOGY-WIKI-SCOPED` OW-16/§5.1** — the `wikiScope` migration payload: the
/// derived terms, the per-wiki copies, the hash rewrites, the label moves and
/// the elapsed time (`tookMs`, C-3/N-2). The operator record; no wire key and no
/// route.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyMigrationWikiScope {
    pub terms: Vec<OntologyWikiTermRecord>,
    pub forked: Vec<OntologyWikiForkRecord>,
    pub hashes: OntologyWikiScopeHashes,
    pub labels: OntologyWikiScopeLabels,
    #[serde(default)]
    pub refused_terms: Vec<String>,
    /// C-3/N-2 — the fork's own elapsed time, recorded so an operator sees the
    /// cost (a bench acceptance, not a runtime gate).
    #[serde(default)]
    pub took_ms: u64,
}

/// M1/M2/B1 — one durable, dated breaking-migration record (§6.3). Stored in
/// the registry's [`REGISTRY_MIGRATIONS_FIELD`] array, read back by
/// [`crate::relate::RelateStore::ontology_migrations`]; the shape states the
/// old/new record format so a migration can never be inferred, only read.
///
/// The payload is the one that matches [`Self::kind`]: `removed` on a hard
/// remove, `renamed` on a rename, `labelScope` on B1's open-time label
/// migration. The others are **absent** (`None`) and are not serialized, so a
/// record never claims a change it did not make — and a hard-remove or rename
/// record's payload stays byte-identical to M1/M2's, so a store whose migrations
/// are only those reads the same as before B1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyMigrationRecord {
    pub kind: OntologyMigrationKind,
    /// The ISO-8601 timestamp the migration committed (the `now()` shape).
    pub at: String,
    /// The `ontologyVersion` this migration landed at (the version log entry it
    /// carries).
    pub version: u64,
    pub schema_version_from: u32,
    pub schema_version_to: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed: Option<OntologyMigrationRemovals>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub renamed: Option<OntologyMigrationRename>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_scope: Option<OntologyMigrationLabelScope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wiki_scope: Option<OntologyMigrationWikiScope>,
}

/// The §4.2 property-name grammar (Q1, in force): a lower-case letter followed
/// by up to 62 lower-case ASCII letters, digits or underscores.
pub fn validate_property_name(name: &str) -> Result<(), String> {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_lowercase() => {}
        _ => {
            return Err(format!(
                "ontology property name {name:?} must start with an ASCII lower-case letter"
            ))
        }
    }
    if !chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
        return Err(format!(
            "ontology property name {name:?} may contain only lower-case ASCII letters, digits and underscores"
        ));
    }
    if name.len() > 63 {
        return Err(format!(
            "ontology property name {name:?} exceeds 63 characters"
        ));
    }
    Ok(())
}

/// The annotation/storage columns plus the reserved table names a property may
/// not shadow (spec §3.5). Labels are capitalised and therefore cannot pass the
/// property grammar; the lower-case constraint/index names and the annotation's
/// own identity columns are the collision surface.
pub fn reserved_property_names() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    names.extend(constraint_names());
    names.extend(RESERVED_INDEXES.iter().map(|s| (*s).to_string()));
    names.extend(
        [
            "doc_id",
            "node_id",
            "src_doc",
            "src_node",
            "tgt_doc",
            "tgt_node",
            "kind",
            "relation_type",
            "edge_key",
            "edge_id",
            "entity",
            "type",
        ]
        .iter()
        .map(|s| (*s).to_string()),
    );
    names.sort();
    names.dedup();
    names
}

/// Whether `name` collides with a reserved property/storage name (§3.5).
pub fn is_reserved_property_name(name: &str) -> bool {
    reserved_property_names()
        .iter()
        .any(|reserved| reserved == name)
}

/// The canonical content hash of a property declaration (spec §3.4). The
/// canonical content is the natural key plus the definition terms; a changed
/// `valueType`/`required`/`default` is a different hash and therefore a `409`.
pub fn property_content_hash(
    entity: OntologyEntity,
    type_name: &str,
    name: &str,
    value_type: OntologyValueType,
    required: bool,
    default: Option<&serde_json::Value>,
) -> String {
    let canonical = serde_json::json!([
        entity.as_str(),
        type_name,
        name,
        value_type.as_str(),
        required,
        default,
    ]);
    let text = serde_json::to_string(&canonical)
        .unwrap_or_else(|_| format!("{entity:?}\u{1f}{type_name}\u{1f}{name}"));
    fnv1a(text.bytes())
}

/// The deterministic compiled constraint name (spec §5.3, amended by A1
/// 2026-12-17): `ont_<entity>_<type>_<property>_<kind>`, where `<entity>` is
/// the lower-case [`OntologyEntity::constraint_token`] (`node` / `rel`). The
/// type is lower-cased so the name matches the documented
/// `ont_node_person_email_unique` example; every term is a validated identifier
/// (never raw input). The entity term is what keeps a node type and a
/// relationship type of the same name from occupying one name.
pub fn constraint_name(
    entity: OntologyEntity,
    type_name: &str,
    property: &str,
    kind: OntologyConstraintKind,
) -> String {
    format!(
        "ont_{}_{}_{}_{}",
        entity.constraint_token(),
        type_name.to_ascii_lowercase(),
        property,
        kind.as_str()
    )
}

/// The **pre-A1** compiled name: `ont_<type>_<property>_<kind>`. A store
/// created before A1 may still carry one of these in its registry and in the
/// native schema; the declaration path uses this only to recognise and
/// reconcile that legacy name (spec §5.3's A1 amendment). It is never emitted
/// for a new declaration.
pub fn legacy_constraint_name(
    type_name: &str,
    property: &str,
    kind: OntologyConstraintKind,
) -> String {
    format!(
        "ont_{}_{}_{}",
        type_name.to_ascii_lowercase(),
        property,
        kind.as_str()
    )
}

/// The canonical content hash of a constraint declaration (spec §3.4). The
/// content is the natural key `(entity, type, property, kind)`; the separator
/// is a byte that cannot occur in any term.
pub fn constraint_content_hash(
    entity: OntologyEntity,
    type_name: &str,
    property: &str,
    kind: OntologyConstraintKind,
) -> String {
    fnv1a(
        entity
            .as_str()
            .bytes()
            .chain([0x1f])
            .chain(type_name.bytes())
            .chain([0x1f])
            .chain(property.bytes())
            .chain([0x1f])
            .chain(kind.as_str().bytes()),
    )
}

/// The compiled `CREATE CONSTRAINT` statement for a declaration (spec §5.3).
/// The label and property are interpolated only after the §9 Q1 grammar checks
/// (safe identifiers); values are always parameters (this DDL has none). The
/// name is the deterministic entity-scoped [`constraint_name`] and `IF NOT
/// EXISTS` is the equivalence short-circuit.
pub fn compile_constraint_cypher(
    entity: OntologyEntity,
    type_name: &str,
    property: &str,
    kind: OntologyConstraintKind,
) -> String {
    let name = constraint_name(entity, type_name, property, kind);
    let label = annotation_label(entity, type_name);
    let requirement = match kind {
        OntologyConstraintKind::Unique => "IS UNIQUE",
        OntologyConstraintKind::Exists => "IS NOT NULL",
        OntologyConstraintKind::Key => "IS KEY",
    };
    format!(
        "CREATE CONSTRAINT {name} IF NOT EXISTS FOR (v:{label}) \
         REQUIRE v.{property} {requirement}"
    )
}

/// Validate one JSON value against a declared §4.1 type and return its
/// normalized form (floats become `f64`, `list<float>` admits integers, an
/// integer list refuses a float — never a silent mixed-list coercion).
///
/// `null` is **not** a value: it is the absence sentinel §4.3/§4.5 use. Callers
/// treat a supplied `null` as an omitted property before reaching this helper.
pub fn normalize_property_value(
    value_type: OntologyValueType,
    value: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    use serde_json::Value;
    fn float_value(f: f64) -> Result<Value, String> {
        if !f.is_finite() {
            return Err("float values must be finite".to_string());
        }
        serde_json::Number::from_f64(f)
            .map(Value::Number)
            .ok_or_else(|| "float values must be finite".to_string())
    }
    match value_type {
        OntologyValueType::String => match value {
            Value::String(s) => Ok(Value::String(s.clone())),
            _ => Err("expected a string".to_string()),
        },
        OntologyValueType::Int => match value {
            Value::Number(n) if n.as_i64().is_some() => Ok(Value::Number(n.clone())),
            _ => Err("expected a 64-bit integer".to_string()),
        },
        OntologyValueType::Float => match value {
            Value::Number(n) => n
                .as_f64()
                .ok_or_else(|| "expected a finite number".to_string())
                .and_then(float_value),
            _ => Err("expected a finite number".to_string()),
        },
        OntologyValueType::Bool => match value {
            Value::Bool(b) => Ok(Value::Bool(*b)),
            _ => Err("expected a boolean".to_string()),
        },
        OntologyValueType::ListString => normalize_list(value, OntologyValueType::String),
        OntologyValueType::ListInt => normalize_list(value, OntologyValueType::Int),
        OntologyValueType::ListFloat => normalize_list(value, OntologyValueType::Float),
        OntologyValueType::ListBool => normalize_list(value, OntologyValueType::Bool),
    }
}

fn normalize_list(
    value: &serde_json::Value,
    element: OntologyValueType,
) -> Result<serde_json::Value, String> {
    let items = match value {
        serde_json::Value::Array(items) => items,
        _ => return Err(format!("expected a {} list", element.as_str())),
    };
    let mut normalized = Vec::with_capacity(items.len());
    for item in items {
        if item.is_null() {
            return Err("list values may not contain null".to_string());
        }
        normalized.push(normalize_property_value(element, item)?);
    }
    Ok(serde_json::Value::Array(normalized))
}

/// The annotation record's Cypher label for one `(entity, type)` (Q1, amended
/// by B1 2026-12-18): `Ont_<entity>_<type>`, where `<entity>` is the lowercase
/// **compiled** token `node` / `rel` — the same token the A1 constraint name
/// carries (`OntologyEntity::constraint_token`), deliberately distinct from the
/// wire token (`node` / `relationship`). Examples: `Ont_node_Person`,
/// `Ont_rel_Person`.
///
/// The entity term is what gives a same-named node type and relationship type
/// **independent** native constraints (M1/M2): relate's native catalog is
/// label-scoped, so a constraint compiled for one entity's label cannot govern
/// the other's rows. The type name is grammar-validated before this is ever
/// interpolated; the same rule makes the property-name interpolation in the
/// store safe.
pub fn annotation_label(entity: OntologyEntity, type_name: &str) -> String {
    format!("Ont_{}_{}", entity.constraint_token(), type_name)
}

/// The **pre-B1** annotation label `Ont_<type>`, which both entity kinds shared.
/// A store created before B1 may still carry it; the open-time label-scope
/// migration recognises it as an `Ont_*` label [`parse_annotation_label`]
/// rejects and re-labels its rows under [`annotation_label`]. It is never
/// emitted for a new annotation.
pub fn legacy_annotation_label(type_name: &str) -> String {
    format!("Ont_{type_name}")
}

/// Parse an entity-scoped annotation label (`Ont_node_<type>` /
/// `Ont_rel_<type>`) back to its declaration surface and type name. Type names
/// cannot contain `_` (§9 Q1), so the first `_` after the entity token is
/// unambiguous. A legacy shared label (`Ont_<type>`) returns `None`: it is not
/// an entity-scoped annotation label.
pub fn parse_annotation_label(label: &str) -> Option<(OntologyEntity, String)> {
    let rest = label.strip_prefix("Ont_")?;
    let (entity, type_name) = if let Some(rest) = rest.strip_prefix("node_") {
        (OntologyEntity::Node, rest)
    } else {
        (OntologyEntity::Relationship, rest.strip_prefix("rel_")?)
    };
    if type_name.is_empty() {
        return None;
    }
    Some((entity, type_name.to_string()))
}

/// **`ONTOLOGY-WIKI-SCOPED` OW-5** — the normalised wiki term `<w>`: the wiki id
/// lower-cased when it is already `^[a-z0-9]+(_[a-z0-9]+)*$`, else folded to
/// `[a-z0-9_]`, runs collapsed and edges trimmed. A term of length 0 is
/// `None` and is refused at declaration time (OW-5).
pub fn wiki_term(wiki_id: &str) -> Option<String> {
    let lowered = wiki_id.to_ascii_lowercase();
    let already = !lowered.is_empty()
        && lowered
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !lowered.starts_with('_')
        && !lowered.ends_with('_')
        && !lowered.contains("__");
    if already {
        return Some(lowered);
    }
    let mut out = String::new();
    let mut last_underscore = false;
    for ch in lowered.chars() {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
            out.push(ch);
            last_underscore = false;
        } else if !last_underscore {
            out.push('_');
            last_underscore = true;
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// **OW-5** — the wiki-scoped annotation label `Ont_<entity>_<w>_<type>`.
pub fn wiki_annotation_label(term: &str, entity: OntologyEntity, type_name: &str) -> String {
    format!("Ont_{}_{}_{}", entity.constraint_token(), term, type_name)
}

/// **OW-5** — the wiki-scoped compiled constraint name
/// `ont_<entity>_<w>_<type>_<property>_<kind>`.
pub fn wiki_constraint_name(
    term: &str,
    entity: OntologyEntity,
    type_name: &str,
    property: &str,
    kind: OntologyConstraintKind,
) -> String {
    format!(
        "ont_{}_{}_{}_{}_{}",
        entity.constraint_token(),
        term,
        type_name,
        property,
        kind.as_str()
    )
}

/// **OW-5** — the wiki-scoped `CREATE CONSTRAINT` statement.
pub fn wiki_compile_constraint_cypher(
    term: &str,
    entity: OntologyEntity,
    type_name: &str,
    property: &str,
    kind: OntologyConstraintKind,
) -> String {
    let name = wiki_constraint_name(term, entity, type_name, property, kind);
    let label = wiki_annotation_label(term, entity, type_name);
    let requirement = match kind {
        OntologyConstraintKind::Unique => "IS UNIQUE",
        OntologyConstraintKind::Exists => "IS NOT NULL",
        OntologyConstraintKind::Key => "IS KEY",
    };
    format!(
        "CREATE CONSTRAINT {name} IF NOT EXISTS FOR (v:{label}) \
         REQUIRE v.{property} {requirement}"
    )
}

/// **OW-3** — the wiki-bearing type content hash: `wikiId \x1f entity \x1f name`.
pub fn wiki_type_content_hash(wiki_id: &str, entity: OntologyEntity, name: &str) -> String {
    fnv1a(
        wiki_id
            .bytes()
            .chain([0x1f])
            .chain(entity.as_str().bytes())
            .chain([0x1f])
            .chain(name.bytes()),
    )
}

/// **OW-4** — the wiki-bearing property content hash.
pub fn wiki_property_content_hash(
    wiki_id: &str,
    entity: OntologyEntity,
    type_name: &str,
    name: &str,
    value_type: OntologyValueType,
    required: bool,
    default: Option<&serde_json::Value>,
) -> String {
    let canonical = serde_json::json!([
        wiki_id,
        entity.as_str(),
        type_name,
        name,
        value_type.as_str(),
        required,
        default,
    ]);
    let text = serde_json::to_string(&canonical)
        .unwrap_or_else(|_| format!("{wiki_id}\u{1f}{entity:?}\u{1f}{type_name}\u{1f}{name}"));
    fnv1a(text.bytes())
}

/// **OW-5** — the wiki-bearing constraint content hash.
pub fn wiki_constraint_content_hash(
    wiki_id: &str,
    entity: OntologyEntity,
    type_name: &str,
    property: &str,
    kind: OntologyConstraintKind,
) -> String {
    fnv1a(
        wiki_id
            .bytes()
            .chain([0x1f])
            .chain(entity.as_str().bytes())
            .chain([0x1f])
            .chain(type_name.bytes())
            .chain([0x1f])
            .chain(property.bytes())
            .chain([0x1f])
            .chain(kind.as_str().bytes()),
    )
}

/// **OW-5/§5.6** — parse a label that may carry a wiki term:
/// `(entity, Option<term>, type)`. A legacy B1 label (`Ont_node_<type>`) returns
/// `None` for the term; a shared pre-B1 label (`Ont_<type>`) returns `None` for
/// the whole tuple. Type names carry no `_`, so the last `_` separates the term
/// from the type.
pub fn parse_scoped_annotation_label(
    label: &str,
) -> Option<(OntologyEntity, Option<String>, String)> {
    let rest = label.strip_prefix("Ont_")?;
    let (entity, rest) = if let Some(rest) = rest.strip_prefix("node_") {
        (OntologyEntity::Node, rest)
    } else {
        (OntologyEntity::Relationship, rest.strip_prefix("rel_")?)
    };
    if rest.is_empty() {
        return None;
    }
    match rest.rsplit_once('_') {
        Some((term, type_name)) if !term.is_empty() && !type_name.is_empty() => {
            Some((entity, Some(term.to_string()), type_name.to_string()))
        }
        _ => Some((entity, None, rest.to_string())),
    }
}

/// A graph identity an annotation is keyed by (spec §2.3): a node's
/// `(documentId, nodeId)` or an edge's canonical six-term `EdgeIdRef`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OntologyIdentity {
    Node {
        document_id: String,
        node_id: String,
    },
    Relationship(EdgeIdRef),
}

impl OntologyIdentity {
    /// The declaration surface this identity belongs to.
    pub fn entity(&self) -> OntologyEntity {
        match self {
            Self::Node { .. } => OntologyEntity::Node,
            Self::Relationship(_) => OntologyEntity::Relationship,
        }
    }

    /// The §3.1 wire identity: `{documentId,nodeId}` or `{edgeKey:[…six…]}`.
    pub fn to_wire(&self) -> serde_json::Value {
        match self {
            Self::Node {
                document_id,
                node_id,
            } => serde_json::json!({
                "documentId": document_id,
                "nodeId": node_id,
            }),
            Self::Relationship(edge) => serde_json::json!({
                "edgeKey": [
                    edge.source_document_id.0,
                    edge.source_node_id.0,
                    edge.target_document_id.0,
                    edge.target_node_id.0,
                    edge.kind,
                    edge.relation_type,
                ],
            }),
        }
    }
}

/// One stored annotation as the read/write wire projects it: every declared
/// property key present (`null` when the stored column is absent) and the
/// identity/type terms (spec §4.5).
#[derive(Debug, Clone, PartialEq)]
pub struct OntologyInstance {
    pub identity: OntologyIdentity,
    pub type_name: String,
    pub properties: BTreeMap<String, serde_json::Value>,
}

impl OntologyInstance {
    /// The §3.1/§4.5 wire body `{identity, type, properties}` (camelCase).
    pub fn to_wire(&self) -> serde_json::Value {
        let properties: serde_json::Map<String, serde_json::Value> = self
            .properties
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        serde_json::json!({
            "identity": self.identity.to_wire(),
            "type": self.type_name,
            "properties": properties,
        })
    }
}

/// The §3.1/§4.5 page shape `{items,total,page,pageSize}` — the `DocumentList`
/// four fields in the ontology family's camelCase spelling, never U4's cursor
/// shape (instances are not journal-ordered).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyInstancePage {
    pub items: Vec<serde_json::Value>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
}

/// One orphaned annotation reported by the §6.4 integrity read. An orphan is an
/// annotation whose identity no longer exists in the graph (a dropped node or a
/// rewritten edge); it is **reported, never silently deleted**.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyOrphan {
    pub entity: OntologyEntity,
    #[serde(rename = "type")]
    pub type_name: String,
    pub identity: serde_json::Value,
}

/// The §6.4 integrity read: orphans plus the registry's own validity. It never
/// errors on an orphan — it reports it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyIntegrityReport {
    pub valid: bool,
    pub errors: Vec<String>,
    pub orphans: Vec<OntologyOrphan>,
}

/// Parse the §3.1 `edgeKey` identity: either the six-term JSON array or its
/// canonical single-line encoding (`EdgeIdRef::encode()`). Every term is
/// validated before the identity is used; an unknown `EdgeKind` token or a
/// wrong term count is a `validation_error`, never an engine error.
pub fn parse_edge_key_wire(value: &serde_json::Value) -> Result<EdgeIdRef, String> {
    let parsed;
    let array = match value {
        serde_json::Value::Array(items) => items,
        serde_json::Value::String(text) => {
            parsed = serde_json::from_str::<serde_json::Value>(text)
                .map_err(|e| format!("edgeKey is not a canonical JSON array: {e}"))?;
            match &parsed {
                serde_json::Value::Array(items) => items,
                _ => return Err("edgeKey must be a six-term JSON array".to_string()),
            }
        }
        _ => return Err("edgeKey must be a six-term JSON array".to_string()),
    };
    if array.len() != 6 {
        return Err("edgeKey must carry exactly six terms".to_string());
    }
    let string_term = |index: usize, name: &str| -> Result<String, String> {
        array[index]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| format!("edgeKey term {name} must be a string"))
    };
    let source_document_id = DocumentId(string_term(0, "srcDoc")?);
    let source_node_id = NodeId(string_term(1, "srcNode")?);
    let target_document_id = DocumentId(string_term(2, "targetDoc")?);
    let target_node_id = NodeId(string_term(3, "targetNode")?);
    let kind_token = string_term(4, "kind")?;
    let kind: EdgeKind = serde_json::from_value(serde_json::Value::String(kind_token.clone()))
        .map_err(|_| format!("edgeKey kind {kind_token:?} is not an edge kind token"))?;
    let relation_type = match &array[5] {
        serde_json::Value::Null => None,
        serde_json::Value::String(s) => Some(s.clone()),
        _ => return Err("edgeKey relationType must be a string or null".to_string()),
    };
    Ok(EdgeIdRef {
        source_document_id,
        source_node_id,
        target_document_id,
        target_node_id,
        kind,
        relation_type,
    })
}
