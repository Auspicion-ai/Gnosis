//! O1/O2 — the ontology registry: the reserved built-ins as data + the read
//! surface + custom-type declarations.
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

use serde::{Deserialize, Serialize};

use crate::store::{EdgeKind, NodeKind};

/// The reserved `:Meta` node's `name` key (the adapter's metadata pattern).
pub const REGISTRY_META_NAME: &str = "ontology_registry";

/// The registry record's JSON-text field carrying the declarations (spec
/// §6.1). Relate rejects nested lists, so the array is stored as a JSON string
/// and parsed on load — a format field, never a second source of truth.
pub const REGISTRY_TYPES_FIELD: &str = "types";

/// The append-only version log's JSON-text field (spec §6.1).
pub const REGISTRY_VERSIONS_FIELD: &str = "versions";

/// The maximum number of version-log entries `GET /ontology` returns (spec
/// §6.1: the change-retention default, `src/relate/store.rs:117`).
pub const MAX_VERSION_ENTRIES: usize = 256;

/// The record format this build writes and validates (spec §6.1).
pub const REGISTRY_SCHEMA_VERSION: u32 = 1;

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
}

/// One append-only version-log entry (spec §6.1):
/// `{version, op, entity, name, at, contentHash}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OntologyVersionEntry {
    pub version: u64,
    pub op: String,
    pub entity: OntologyEntity,
    pub name: String,
    pub at: String,
    pub content_hash: String,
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

/// The canonical content hash of a type declaration (spec §3.4). The canonical
/// content is the natural key `(entity, name)`; the separator is a byte that
/// cannot occur in either term. FNV-1a, so the value is stable across a durable
/// reopen and carries no dependency (spec C-8).
pub fn type_content_hash(entity: OntologyEntity, name: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in entity.as_str().bytes().chain([0x1f]).chain(name.bytes()) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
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
}

impl OntologyBody {
    /// The empty registry's body: version 0, `registrySchemaVersion` 1, the
    /// reserved built-ins, and zero custom entries in every array/count.
    pub fn empty(version: u64, valid: bool, errors: Vec<String>) -> Self {
        Self::from_parts(version, valid, errors, &[], &[])
    }

    /// The served body from the registry's accepted declarations and version
    /// log. `nodeTypes` / `relationshipTypes` are the declaration records split
    /// by entity; `counts` are custom entries only and `versions` is bounded to
    /// the most recent [`MAX_VERSION_ENTRIES`] entries (spec §3.1/§6.1).
    pub fn from_parts(
        version: u64,
        valid: bool,
        errors: Vec<String>,
        types: &[OntologyTypeDeclaration],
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
        let skip = versions.len().saturating_sub(MAX_VERSION_ENTRIES);
        Self {
            version,
            registry_schema_version: REGISTRY_SCHEMA_VERSION,
            valid,
            errors,
            builtins: OntologyBuiltins::reserved(),
            counts: OntologyCounts {
                node_types: node_types.len() as u64,
                relationship_types: relationship_types.len() as u64,
                properties: 0,
                constraints: 0,
            },
            node_types,
            relationship_types,
            properties: Vec::new(),
            constraints: Vec::new(),
            versions: versions[skip..].iter().map(to_value).collect(),
        }
    }
}
