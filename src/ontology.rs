//! O1 — the ontology registry: the reserved built-ins as data + the read surface.
//!
//! Contract: `docs/specs/ontology-surface-spec.md` §2.3 (Option C — a registry
//! beside the structural kinds), §3.1/§3.2 (the `GET /ontology` body and the
//! camelCase/plain-JSON conventions), §5 (the reserved seven) and §7 O1.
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
/// The declaration arrays are empty in O1 — no declaration route exists yet.
/// `versions` is the append-only log (§6.1), also empty at version 0.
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
        Self {
            version,
            registry_schema_version: REGISTRY_SCHEMA_VERSION,
            valid,
            errors,
            builtins: OntologyBuiltins::reserved(),
            node_types: Vec::new(),
            relationship_types: Vec::new(),
            properties: Vec::new(),
            constraints: Vec::new(),
            counts: OntologyCounts {
                node_types: 0,
                relationship_types: 0,
                properties: 0,
                constraints: 0,
            },
            versions: Vec::new(),
        }
    }
}
