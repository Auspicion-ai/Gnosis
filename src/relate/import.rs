//! `WIKI-IMPORT` — the **per-wiki graph import (restore)** (`POST /wikis/:id/import`,
//! `route_bijection()` row **46**).
//!
//! Contract: `docs/specs/wiki-import-review.md` (**REVISION 4**) — clauses
//! **WI-1…WI-15** (§3), invariants **INV-WI-1…INV-WI-9** (§6), the nine decisions
//! **D-WI-1…D-WI-9** as ruled (§8.1), and the two recorded decisions of §8.4
//! (`D-WI-RECONSTRUCT`, `ONTOLOGY-WIKI-SCOPED`). The consumer-facing half is
//! `docs/specs/engine-wire-contract.md` §14.15.
//!
//! This module owns the **wire shapes, the frame/artifact decode and the artifact
//! validation** only. The transactional write is
//! `src/relate/store.rs::RelateStore::import_wiki` (one transaction on the batch's
//! plumbing: `change_lock → fact_home_lock → ontology_lock`, contiguous `seq`s, one
//! retention trim after the last row).
//!
//! **The request's `payload` IS the export's body** (WI-1/H-2): the head
//! (`format`, `format_version`, `wiki_id`, `wiki`, `watermark`, `counts`,
//! `ontology?`) and `items` are the export's members, verbatim; the paging members
//! (`limit`, `cursor`, `complete`, `retry`) are **accepted and ignored**; the only
//! additions are `caller`, `authorship` and `dryRun?`.
//!
//! **The frame's own decode failure is not an artifact defect** (WI-13): a missing
//! `schemaVersion`/`idFormat`/`payload`, a missing or malformed `caller`/
//! `authorship` and a `dryRun` that is neither a boolean nor `null` are the **bare,
//! top-level** `400 invalid_envelope`. Everything the artifact itself gets wrong is
//! `400 validation_error` (or `502 engine_error` for an item body that cannot be
//! decoded) **nested at `payload.error`**.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ontology::{
    parse_edge_key_wire, OntologyConstraintKind, OntologyEntity, OntologyIdentity,
    MAX_VERSION_ENTRIES,
};
use crate::relate::export::{
    ExportConstraintDeclaration, ExportPropertyDeclaration, ExportTypeDeclaration,
    ExportVersionEntry,
};
use crate::wire::decode::DecodeError;
use crate::wire::envelope::{Envelope, CURRENT_SCHEMA_VERSION, ID_FORMAT_OPAQUE_STRING_V1};
use crate::{Authorship, Document, StoreError};

/// WI-12 — the pinned artifact format pair (`provident-graph/1`, version 1).
pub const IMPORT_FORMAT: &str = crate::relate::EXPORT_FORMAT;
pub const IMPORT_FORMAT_VERSION: u64 = crate::relate::EXPORT_FORMAT_VERSION;

/// WI-3/H-1 — the largest representable scheme suffix.
///
/// **The off-by-one (I1b/M-2).** The allocator is
/// `MERGE (m:Meta {name:'id'}) … SET m.next = m.next + 1 RETURN m.next − 1`, so
/// `m.next` is the next suffix to issue and the *next* allocation adds one to it.
/// A stored `m.next = i64::MAX` therefore overflows on the **following** call, so
/// the highest value the counter may hold is `i64::MAX − 1`, and the highest
/// suffix this route may write is **`i64::MAX − 2 = 2^63 − 3`**. (`0` is inside
/// the bound: the allocator's first id is `doc-0`.)
pub const ID_SUFFIX_MAX: u64 = (i64::MAX as u64) - 2;

/// D-WI-9 = A — the route's own body bound, on `POST /wikis/:id/import` **only**.
/// 64 MiB; an over-limit body is the route's classified `413 payload_too_large`.
pub const IMPORT_BODY_MAX_BYTES: usize = 67_108_864;

/// The route's `route_bijection()` spelling (appended as row **46**).
pub const IMPORT_ENDPOINT: &str = "POST /wikis/:id/import";

/// The route's own transport refusal (D-WI-9 = A): `413 payload_too_large`, JSON,
/// bare, beside `resync_required` — **no §11 row, no `StoreError` variant**.
pub const PAYLOAD_TOO_LARGE_CODE: &str = "payload_too_large";

/// The frame's own decode code (WI-13): `400 invalid_envelope`, JSON, bare.
pub const INVALID_ENVELOPE_CODE: &str = "invalid_envelope";

/// A decoded request: the validated artifact plus the import's own provenance and
/// the preview flag.
#[derive(Debug, Clone)]
pub struct ImportRequest {
    pub artifact: ImportArtifact,
    pub caller: String,
    pub authorship: Authorship,
    pub dry_run: bool,
}

/// The validated export body (WI-1/H-2): the head the caller posted, the item
/// stream split into its three known kinds, and the skipped-kind census.
#[derive(Debug, Clone)]
pub struct ImportArtifact {
    /// WI-3 — the artifact's own wiki id (equal to the path's and the record's).
    pub wiki_id: String,
    /// WI-2 — the wiki record's name (`createWiki`'s own rule).
    pub wiki_name: String,
    /// Echoed as `source.watermark` (provenance only, never applied).
    pub watermark: Value,
    /// Echoed as `source.ontology` (provenance, **and** — since OW-15 — the
    /// restored declaration set; the same object, read once).
    pub ontology: Value,
    /// **OW-15 (stage 3)** — the artifact's `ontology` block, decoded into the
    /// export's own block types. `None` when the artifact carries no block (a
    /// hand-assembled document+fact artifact): nothing to restore, and an
    /// `instance` item then has no block to find its type in.
    pub ontology_block: Option<ImportOntology>,
    /// The `document` items, in the artifact's own order.
    pub documents: Vec<Document>,
    /// The `fact` items, in the artifact's own order.
    pub facts: Vec<ImportFact>,
    /// **OW-14/OW-15 (stage 3)** — the `instance` items, in the artifact's own
    /// order (the pinned `(entity, type, documentId, nodeId|edgeKey)` order).
    pub instances: Vec<ImportInstance>,
    /// WI-12 — unknown-kind items skipped (never a refusal).
    pub skipped_items: u64,
    /// The distinct unknown kinds, in first-seen order.
    pub skipped_kinds: Vec<String>,
    /// WI-5 — the largest `revision` in the artifact, echoed as `source.revision_max`.
    pub revision_max: u64,
}

/// **OW-15 (stage 3)** — the artifact's `ontology` block, decoded.
///
/// The block is the export's own snake_case projection of one wiki's registry
/// (OW-14), so the import decodes it into **the export's structs**
/// (`ExportTypeDeclaration` &c.): one shape, one spelling, both directions. Its
/// declaration `version`/`at`/`op` are the **source's** history and are copied,
/// not re-derived; its `content_hash`es are **recomputed** on the target (a hash
/// in an artifact is provenance, not authority).
#[derive(Debug, Clone, Default)]
pub struct ImportOntology {
    /// The wiki's `ontology.version` — a **content token**, taken verbatim and
    /// **never** recomputed from `versions` (an annotation write advances it and
    /// appends no entry; OW-S2b/AR2-11).
    pub version: u64,
    /// `node_types` then `relationship_types`, in the block's order.
    pub types: Vec<ExportTypeDeclaration>,
    pub properties: Vec<ExportPropertyDeclaration>,
    pub constraints: Vec<ExportConstraintDeclaration>,
    /// The declaration log, bounded at [`MAX_VERSION_ENTRIES`].
    pub versions: Vec<ExportVersionEntry>,
}

impl ImportOntology {
    /// Whether the block declares `(entity, name)`.
    pub fn declares_type(&self, entity: OntologyEntity, name: &str) -> bool {
        self.types
            .iter()
            .any(|declaration| declaration.entity == entity && declaration.name == name)
    }

    /// The block's declared property names for one `(entity, type)`.
    fn property_names(&self, entity: OntologyEntity, type_name: &str) -> Vec<&str> {
        self.properties
            .iter()
            .filter(|declaration| {
                declaration.entity == entity && declaration.type_name == type_name
            })
            .map(|declaration| declaration.name.as_str())
            .collect()
    }
}

/// **OW-14/OW-15 (stage 3)** — one `instance` item: the per-wiki instance read's
/// item (`{identity, type, properties}`) plus the stream's `kind` and the row's
/// `entity` and `wikiId`. `forked` is not carried by the export's item and is not
/// read here.
#[derive(Debug, Clone)]
pub struct ImportInstance {
    pub entity: OntologyEntity,
    pub type_name: String,
    pub identity: OntologyIdentity,
    /// The supplied property values, with the read's `null` (the absent column's
    /// projection) removed.
    ///
    /// **OW-S3b/L-8 — a stated divergence.** The instance **write route** refuses a
    /// *present* `null` ("omit it to mean absent", §4.1/§4.3), but the **export**
    /// always emits a key for every declared property, `null` when the column is
    /// absent, so an artifact's `properties` map cannot distinguish "absent" from
    /// "present null" without a second source. The import therefore **normalises a
    /// present `null` to absent** — the only reading the artifact's own producer
    /// supports — and the ordinary write then materialises defaults or removes the
    /// column exactly as it would for an omitted key. This is a rule about the
    /// *artifact*, not a relaxation for callers.
    pub properties: BTreeMap<String, Value>,
}

/// One `fact` item: the E1 `FactView` verbatim (`FactView` is `Serialize`-only, so
/// the import side declares its inverse shape). `last_seq` is deliberately absent
/// (WI-5/WX-4: no token can travel).
#[derive(Debug, Clone, Deserialize)]
pub struct ImportFact {
    pub fact_key: String,
    pub document_id: String,
    pub node_id: String,
    pub value: String,
    pub citations: Vec<ImportCitation>,
    pub updated_at: String,
    pub authorship: Authorship,
    /// Accepted and ignored: the read's additive `attestation` block is a
    /// projection of the *target's* binding, never an input (WI-10).
    #[serde(default)]
    #[allow(dead_code)]
    pub attestation: Option<Value>,
}

/// One citation in the artifact: the pair plus the two projection cells
/// (`wiki_id`, `cross_wiki`) that WI-8/M-5 check against the target's actual wiki.
#[derive(Debug, Clone, Deserialize)]
pub struct ImportCitation {
    pub document_id: String,
    pub node_id: String,
    #[serde(default)]
    pub wiki_id: Option<String>,
    #[serde(default)]
    pub cross_wiki: bool,
}

impl ImportFact {
    /// The citation pairs in the artifact's own order (the stored order).
    pub fn citation_pairs(&self) -> Vec<(crate::DocumentId, crate::NodeId)> {
        self.citations
            .iter()
            .map(|citation| {
                (
                    crate::DocumentId(citation.document_id.clone()),
                    crate::NodeId(citation.node_id.clone()),
                )
            })
            .collect()
    }
}

/// WI-13 — a store-side refusal: the §11 variant supplies the status and the wire
/// code (the handler renders it at `payload.error`), and `message` is the
/// renderer's detail. It exists because the two collision refusals must **name the
/// colliding id** (WI-2(ii)/M-3) while the landed `StoreError::ConflictError`
/// variant is a unit and carries no message.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportRefusal {
    pub error: StoreError,
    pub message: String,
}

impl ImportRefusal {
    pub fn validation(message: impl Into<String>) -> Self {
        let message = message.into();
        Self {
            error: StoreError::ValidationError(message.clone()),
            message,
        }
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self {
            error: StoreError::ConflictError,
            message: message.into(),
        }
    }

    pub fn from_error(error: StoreError) -> Self {
        Self {
            message: error.to_string(),
            error,
        }
    }
}

impl From<crate::relate::SpikeError> for ImportRefusal {
    fn from(error: crate::relate::SpikeError) -> Self {
        let error: StoreError = error.into();
        Self {
            message: error.to_string(),
            error,
        }
    }
}

/// §4.2 — the success body's `payload`: the verified counts, the provenance echo,
/// the skip/derive/drop report, the ephemeral `state_report`, and the row/cursor
/// pair. `failed` is present only when a **post-commit** derived effect failed
/// (WI-11/§14.10 clause 5: the graph already landed, `applied` stays `true`).
#[derive(Debug, Clone, Serialize)]
pub struct ImportReport {
    pub imported: ImportedRecord,
    pub by: ImportProvenance,
    pub skipped: ImportSkipped,
    pub derived: ImportDerived,
    pub dropped: ImportDropped,
    pub source: ImportSource,
    pub state_report: Vec<Value>,
    pub rows: u64,
    pub cursor: Option<String>,
    pub valid: bool,
    pub applied: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportedWiki {
    pub wiki_id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportedRecord {
    pub wiki: ImportedWiki,
    pub documents: u64,
    pub facts: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportProvenance {
    pub caller: String,
    pub authorship: Authorship,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportSkipped {
    pub items: u64,
    pub kinds: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportDerived {
    pub edge_states: u64,
    pub revision: u64,
}

/// §4.2 — what the import could not restore. **`OW-S2b`/§14.15 clause 9 (stage 3):
/// the two `"skipped-not-restored"` strings are retired and each member is a
/// count of rows the import could not restore** (the `attestation_bindings`
/// shape in the same object), `0` on a clean restore. `annotations` has no item
/// family of its own — annotations travel as `instance` items (OW-14) — so it
/// tracks `instances` and the two are always the same number.
#[derive(Debug, Clone, Serialize)]
pub struct ImportDropped {
    pub attestation_bindings: u64,
    pub annotations: u64,
    pub instances: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportSource {
    pub watermark: Value,
    pub revision_max: u64,
    pub ontology: Value,
}

/// A request refusal. `Envelope` is rendered **bare** at the top level (the frame's
/// own decode code, WI-1/L-2); `Artifact` is rendered **nested** at `payload.error`
/// at its §11 status (M-1).
#[derive(Debug, Clone, PartialEq)]
pub enum ImportRequestError {
    Envelope { code: &'static str, message: String },
    Artifact(StoreError),
}

fn envelope(message: impl Into<String>) -> ImportRequestError {
    ImportRequestError::Envelope {
        code: INVALID_ENVELOPE_CODE,
        message: message.into(),
    }
}

fn artifact(message: impl Into<String>) -> ImportRequestError {
    ImportRequestError::Artifact(StoreError::ValidationError(message.into()))
}

/// The `502 engine_error` a body that cannot be decoded into a `Document`/`ImportFact`
/// earns (WI-13). It is kept distinct from the `400 validation_error` class; the §11
/// variant is the existing `StoreError::EngineError`, so the renderer's message is
/// detail only.
fn engine_error(_what: &str) -> ImportRequestError {
    ImportRequestError::Artifact(StoreError::EngineError)
}

fn request_decode_message(error: &DecodeError) -> String {
    crate::wire::query::request_decode_message(error)
}

/// **OW-15 (stage 3) — decode the artifact's `ontology` block.**
///
/// A `null`/absent block is legal (a hand-assembled document+fact artifact) and
/// restores nothing; a present block must decode into the export's own block
/// structs and pass the **ordinary declaration validation** — grammar, the
/// reserved-name check, the in-artifact duplicate check and the
/// type-before-property/constraint rule — so an artifact the declaration surface
/// would refuse is refused here, before anything is written.
///
/// **The block's two identity members are required to agree (OW-S3b/H-2).** The
/// block is *this wiki's registry* (OW-14), so a block lifted from another wiki is
/// not provenance to re-base: `wiki_id` must equal the path's wiki and
/// `wiki_term` must equal the term **recomputed** from it, and a disagreement is
/// `400 validation_error` naming both. (The term is a derived value, so the
/// comparison is against the derivation, never against a caller's claim; a
/// mismatch means the declaration set belongs to a different wiki.)
///
/// **Members outside OW-14's closed 13 are accepted and ignored**, symmetrically
/// with the item stream's open-`kind` rule (WI-12): a member a later producer adds
/// is not a refusal, and a *known* member of the wrong JSON type is.
fn decode_ontology_block(
    value: Option<&Value>,
    path_wiki: &str,
) -> Result<Option<ImportOntology>, ImportRequestError> {
    let Some(value) = value.filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    let object = value
        .as_object()
        .ok_or_else(|| artifact("`ontology` must be a JSON object (the export's block)"))?;
    // **OW-S3b/H-2** — the block is this wiki's, and the path is authoritative.
    let block_wiki = object
        .get("wiki_id")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            artifact(format!(
                "the artifact's `ontology` block requires a string `wiki_id` equal to the \
                 imported wiki {path_wiki:?}"
            ))
        })?;
    let block_term = object
        .get("wiki_term")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            artifact(format!(
                "the artifact's `ontology` block requires a string `wiki_term` equal to the term \
                 {path_wiki:?} normalises to"
            ))
        })?;
    if block_wiki != path_wiki {
        return Err(artifact(format!(
            "the artifact's `ontology.wiki_id` is {block_wiki:?}, not the imported wiki \
             {path_wiki:?}: the block is one wiki's registry and may not be re-based onto \
             another"
        )));
    }
    let derived_term = crate::ontology::wiki_term(path_wiki).ok_or_else(|| {
        artifact(format!(
            "the imported wiki {path_wiki:?} normalises to an empty ontology term"
        ))
    })?;
    if block_term != derived_term {
        return Err(artifact(format!(
            "the artifact's `ontology.wiki_term` is {block_term:?}, but {path_wiki:?} normalises \
             to {derived_term:?}: the block is one wiki's registry and may not be re-based onto \
             another"
        )));
    }
    // `version` is the one member the restore cannot do without: it is the wiki's
    // content token, taken from the block and never recomputed (OW-S2b/AR2-11).
    let version = object
        .get("version")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            artifact(
                "the artifact's `ontology` block requires an integer `version` (the wiki's \
                 content token, taken verbatim and never recomputed from `versions`)",
            )
        })?;
    let decode_array = |key: &str| -> Result<Vec<Value>, ImportRequestError> {
        match object.get(key) {
            None | Some(Value::Null) => Ok(Vec::new()),
            Some(Value::Array(items)) => Ok(items.clone()),
            Some(_) => Err(artifact(format!(
                "the artifact's `ontology.{key}` must be an array"
            ))),
        }
    };
    let mut types: Vec<ExportTypeDeclaration> = Vec::new();
    for (key, items) in [
        ("node_types", decode_array("node_types")?),
        ("relationship_types", decode_array("relationship_types")?),
    ] {
        for item in items {
            let declaration: ExportTypeDeclaration =
                serde_json::from_value(item).map_err(|_| {
                    artifact(format!(
                        "an entry of the artifact's `ontology.{key}` is not a type declaration"
                    ))
                })?;
            types.push(declaration);
        }
    }
    let mut properties: Vec<ExportPropertyDeclaration> = Vec::new();
    for item in decode_array("properties")? {
        properties.push(serde_json::from_value(item).map_err(|_| {
            artifact(
                "an entry of the artifact's `ontology.properties` is not a property declaration",
            )
        })?);
    }
    let mut constraints: Vec<ExportConstraintDeclaration> = Vec::new();
    for item in decode_array("constraints")? {
        constraints.push(serde_json::from_value(item).map_err(|_| {
            artifact(
                "an entry of the artifact's `ontology.constraints` is not a constraint declaration",
            )
        })?);
    }
    // The log is the declaration history; the restore keeps the most recent
    // `MAX_VERSION_ENTRIES` (the producer's own bound).
    let mut versions: Vec<ExportVersionEntry> = Vec::new();
    for item in decode_array("versions")? {
        versions.push(serde_json::from_value(item).map_err(|_| {
            artifact("an entry of the artifact's `ontology.versions` is not a version-log entry")
        })?);
    }
    let skip = versions.len().saturating_sub(MAX_VERSION_ENTRIES);
    versions.drain(..skip);

    let block = ImportOntology {
        version,
        types,
        properties,
        constraints,
        versions,
    };
    validate_ontology_block(&block)?;
    Ok(Some(block))
}

/// **OW-15 (stage 3) — the declaration surface's own validation, applied to the
/// artifact's block.**
///
/// The order is the declaration path's: grammar, then the reserved-name check,
/// then the natural key (a duplicate **inside the artifact** is a malformed
/// artifact — `400 validation_error`, never the store's `409`), then the
/// type-before-property/constraint rule and the list-property/constraint-kind
/// rule. Nothing here consults the store; nothing is written.
fn validate_ontology_block(block: &ImportOntology) -> Result<(), ImportRequestError> {
    let mut type_keys: HashSet<(OntologyEntity, &str)> = HashSet::new();
    for declaration in &block.types {
        crate::ontology::validate_type_name(&declaration.name).map_err(artifact)?;
        if crate::ontology::is_reserved_type_name(&declaration.name) {
            return Err(artifact(format!(
                "the artifact declares the reserved ontology type name {:?}",
                declaration.name
            )));
        }
        if !type_keys.insert((declaration.entity, declaration.name.as_str())) {
            return Err(artifact(format!(
                "the artifact declares the {} type {:?} more than once",
                declaration.entity.as_str(),
                declaration.name
            )));
        }
    }
    let mut property_keys: HashSet<(OntologyEntity, &str, &str)> = HashSet::new();
    for declaration in &block.properties {
        crate::ontology::validate_type_name(&declaration.type_name).map_err(artifact)?;
        crate::ontology::validate_property_name(&declaration.name).map_err(artifact)?;
        if crate::ontology::is_reserved_property_name(&declaration.name) {
            return Err(artifact(format!(
                "the artifact declares the reserved ontology property name {:?}",
                declaration.name
            )));
        }
        if !block.declares_type(declaration.entity, &declaration.type_name) {
            return Err(artifact(format!(
                "the artifact declares the property {:?} on the {} type {:?}, which its \
                 `ontology` block does not declare",
                declaration.name,
                declaration.entity.as_str(),
                declaration.type_name
            )));
        }
        if !property_keys.insert((
            declaration.entity,
            declaration.type_name.as_str(),
            declaration.name.as_str(),
        )) {
            return Err(artifact(format!(
                "the artifact declares the property {:?}.{:?} of the {} surface more than once",
                declaration.type_name,
                declaration.name,
                declaration.entity.as_str()
            )));
        }
    }
    let mut constraint_keys: HashSet<(OntologyEntity, &str, &str, OntologyConstraintKind)> =
        HashSet::new();
    for declaration in &block.constraints {
        crate::ontology::validate_type_name(&declaration.type_name).map_err(artifact)?;
        crate::ontology::validate_property_name(&declaration.property).map_err(artifact)?;
        if crate::ontology::is_reserved_type_name(&declaration.type_name) {
            return Err(artifact(format!(
                "the artifact declares a constraint on the reserved ontology type {:?}",
                declaration.type_name
            )));
        }
        if crate::ontology::is_reserved_property_name(&declaration.property) {
            return Err(artifact(format!(
                "the artifact declares a constraint on the reserved ontology property {:?}",
                declaration.property
            )));
        }
        if !block.declares_type(declaration.entity, &declaration.type_name) {
            return Err(artifact(format!(
                "the artifact declares a constraint on the {} type {:?}, which its `ontology` \
                 block does not declare",
                declaration.entity.as_str(),
                declaration.type_name
            )));
        }
        let property = block
            .properties
            .iter()
            .find(|candidate| {
                candidate.entity == declaration.entity
                    && candidate.type_name == declaration.type_name
                    && candidate.name == declaration.property
            })
            .ok_or_else(|| {
                artifact(format!(
                    "the artifact declares a constraint on the property {:?}, which its \
                     `ontology` block does not declare for the type {:?}",
                    declaration.property, declaration.type_name
                ))
            })?;
        if property.value_type.is_list() && declaration.kind != OntologyConstraintKind::Exists {
            return Err(artifact(format!(
                "the artifact declares a {:?} constraint on the list property {:?}",
                declaration.kind, declaration.property
            )));
        }
        if !constraint_keys.insert((
            declaration.entity,
            declaration.type_name.as_str(),
            declaration.property.as_str(),
            declaration.kind,
        )) {
            return Err(artifact(format!(
                "the artifact declares the {:?} constraint on {:?}.{:?} more than once",
                declaration.kind, declaration.type_name, declaration.property
            )));
        }
    }
    // **OW-S3b/M-3 — the declaration log is validated, not carried.** Its `op` is
    // §6.1's closed `add`/`tombstone` pair, and its entries record the wiki's
    // declaration history, so no entry's `version` can sit above the block's own
    // content token.
    for entry in &block.versions {
        if !crate::ontology::ONTOLOGY_VERSION_OPS.contains(&entry.op.as_str()) {
            return Err(artifact(format!(
                "the artifact's `ontology.versions` carries the entry at version {} with the op \
                 {:?}; the log's closed vocabulary is {:?}",
                entry.version,
                entry.op,
                crate::ontology::ONTOLOGY_VERSION_OPS
            )));
        }
        if entry.version > block.version {
            // **REVISION 5/M-3** — both log refusals name the entry's **version and `op`**
            // (the third-op arm names both in one sentence; this arm names the entry's own
            // pair plus the block's token, so a reader can find the row without the JSON).
            return Err(artifact(format!(
                "the artifact's `ontology.versions` carries the entry at version {} with the op \
                 {:?}, above the block's own `version` {}: the log is the wiki's declaration \
                 history and cannot post-date its content token",
                entry.version, entry.op, block.version
            )));
        }
    }
    Ok(())
}

/// **OW-S3b/H-1 — one `instance` row's natural key as the artifact states it:
/// `(entity, type, identity)`.**
///
/// The document and fact families key their in-artifact duplicate refusals the same
/// way (`document_id`; `(wiki_id, fact_key)`), and this is the third: `entity` and
/// `type` are wire tokens that cannot contain the `\u{1f}` separator, a node's
/// identity is its `(documentId, nodeId)` pair, and an edge's is its canonical
/// six-term `edgeKey` — a single-line JSON array (`EdgeIdRef::encode`) that is
/// always parseable and never delimiter-ambiguous. So the key is the row's
/// identity, not a re-derivation of it.
fn instance_identity_key(instance: &ImportInstance) -> String {
    let identity = match &instance.identity {
        OntologyIdentity::Node {
            document_id,
            node_id,
        } => format!("{document_id}\u{1f}{node_id}"),
        OntologyIdentity::Relationship(edge) => edge.encode(),
    };
    format!(
        "{}\u{1f}{}\u{1f}{identity}",
        instance.entity.as_str(),
        instance.type_name
    )
}

/// **OW-S3b/H-1** — an instance identity as a refusal message spells it: a node
/// as `(documentId, nodeId)` and an edge as its canonical six-term `edgeKey` (the
/// export's own spelling), so a reader can find the duplicated row in the
/// artifact without decoding a JSON fragment out of prose.
fn describe_instance_identity(identity: &OntologyIdentity) -> String {
    match identity {
        OntologyIdentity::Node {
            document_id,
            node_id,
        } => format!("({document_id}, {node_id})"),
        OntologyIdentity::Relationship(edge) => format!("edgeKey[{}]", edge.encode()),
    }
}

/// **OW-14/OW-15 (stage 3) — decode one `instance` item.**
///
/// The identity is decoded here (and its entity checked against the item's own),
/// because a malformed identity is a malformed artifact rather than a store
/// conflict; whether the identity **resolves** is checked against the rest of
/// the artifact once every item has been read.
fn decode_instance_item(
    item: &Value,
    path_wiki: &str,
) -> Result<ImportInstance, ImportRequestError> {
    let entity_token = item
        .get("entity")
        .and_then(Value::as_str)
        .ok_or_else(|| artifact("an `instance` item requires a string `entity`"))?;
    let entity = OntologyEntity::from_wire(entity_token).ok_or_else(|| {
        artifact(format!(
            "an `instance` item's `entity` is {entity_token:?}; the declaration surfaces are \
             `node` and `relationship`"
        ))
    })?;
    let type_name = item
        .get("type")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| artifact("an `instance` item requires a non-empty string `type`"))?
        .to_string();
    let identity_value = item
        .get("identity")
        .filter(|value| value.is_object())
        .ok_or_else(|| artifact("an `instance` item requires an `identity` object"))?;
    let identity = match identity_value.get("edgeKey") {
        Some(edge_key) => {
            OntologyIdentity::Relationship(parse_edge_key_wire(edge_key).map_err(|message| {
                artifact(format!(
                    "an `instance` item's `identity.edgeKey` is not a six-term edge key: \
                     {message}"
                ))
            })?)
        }
        None => {
            let document_id = identity_value
                .get("documentId")
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty())
                .ok_or_else(|| {
                    artifact(
                        "an `instance` item's identity requires a non-empty string `documentId`",
                    )
                })?;
            let node_id = identity_value
                .get("nodeId")
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty())
                .ok_or_else(|| {
                    artifact("an `instance` item's identity requires a non-empty string `nodeId`")
                })?;
            OntologyIdentity::Node {
                document_id: document_id.to_string(),
                node_id: node_id.to_string(),
            }
        }
    };
    if identity.entity() != entity {
        return Err(artifact(format!(
            "an `instance` item names the entity {entity_token:?} but its identity is a {} \
             identity",
            identity.entity().as_str()
        )));
    }
    let wiki_id = item
        .get("wikiId")
        .and_then(Value::as_str)
        .filter(|wiki| !wiki.is_empty())
        .ok_or_else(|| artifact("an `instance` item requires a non-empty string `wikiId`"))?
        .to_string();
    // **OW-6** — an annotation is the document's wiki's; a foreign annotation
    // cannot be expressed, so a disagreeing `wikiId` is a refusal.
    if wiki_id != path_wiki {
        return Err(artifact(format!(
            "the `instance` item for type {type_name:?} names the wiki {wiki_id:?}, not the \
             artifact's {path_wiki:?}: a cross-wiki annotation cannot be expressed"
        )));
    }
    let properties = match item.get("properties") {
        None | Some(Value::Null) => BTreeMap::new(),
        Some(Value::Object(map)) => map
            .iter()
            .filter(|(_, value)| !value.is_null())
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
        Some(_) => {
            return Err(artifact(format!(
                "the `instance` item for type {type_name:?} carries a `properties` member that \
                 is not an object"
            )))
        }
    };
    Ok(ImportInstance {
        entity,
        type_name,
        identity,
        properties,
    })
}

/// WI-1/WI-15/WI-12 — decode and validate a `POST /wikis/:id/import` body against
/// the path's wiki id. Nothing is written; the store re-checks the id preconditions
/// and resolves the citations inside its transaction.
pub fn decode_import_request(
    body: &str,
    path_wiki: &str,
) -> Result<ImportRequest, ImportRequestError> {
    let env =
        Envelope::from_json(body).map_err(|error| envelope(request_decode_message(&error)))?;
    // WI-13's closed outcome set: every frame-level mismatch is the one decode code,
    // so a wrong `schemaVersion`/`idFormat` cannot escape as a second code.
    if env.schema_version != CURRENT_SCHEMA_VERSION {
        return Err(envelope(format!(
            "the frame's `schemaVersion` must be {CURRENT_SCHEMA_VERSION}; got {}",
            env.schema_version
        )));
    }
    if env.id_format != ID_FORMAT_OPAQUE_STRING_V1 {
        return Err(envelope(format!(
            "the frame's `idFormat` must be {ID_FORMAT_OPAQUE_STRING_V1:?}; got {:?}",
            env.id_format
        )));
    }
    let payload = env
        .payload
        .as_object()
        .ok_or_else(|| envelope("the frame's `payload` must be a JSON object"))?;

    // WI-15 — the import takes the write family's provenance shape, and a missing or
    // malformed one is the family's `invalid_envelope` posture.
    let caller = payload
        .get("caller")
        .and_then(Value::as_str)
        .filter(|caller| !caller.is_empty())
        .ok_or_else(|| envelope("the payload requires a non-empty string `caller`"))?
        .to_string();
    let authorship: Authorship = payload
        .get("authorship")
        .ok_or_else(|| envelope("the payload requires an `authorship` object"))
        .and_then(|value| {
            serde_json::from_value(value.clone())
                .map_err(|_| envelope("`authorship` must be {source, authority}"))
        })?;
    let dry_run = match payload.get("dryRun") {
        // L-8 (I1b): `dryRun: null` is the *absent* flag (a JSON client that
        // serialises an unset optional emits `null`), never a malformed one.
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(_) => return Err(envelope("`dryRun` must be a boolean or null")),
    };

    // WI-12 — the format pair. There is no `unsupported_format_version` code.
    let format = payload
        .get("format")
        .and_then(Value::as_str)
        .ok_or_else(|| artifact("the artifact requires a string `format`"))?;
    let format_version = payload
        .get("format_version")
        .and_then(Value::as_u64)
        .ok_or_else(|| artifact("the artifact requires an integer `format_version`"))?;
    if format != IMPORT_FORMAT || format_version != IMPORT_FORMAT_VERSION {
        return Err(artifact(format!(
            "the format pair ({format:?}, {format_version}) is not supported; this engine \
             restores ({IMPORT_FORMAT:?}, {IMPORT_FORMAT_VERSION})"
        )));
    }

    // WI-1 — the path is authoritative: both spellings of the wiki id must agree
    // with it, and the refusal names the three values.
    let head_wiki = payload
        .get("wiki_id")
        .and_then(Value::as_str)
        .ok_or_else(|| artifact("the artifact requires a string `wiki_id`"))?;
    let wiki_record = payload
        .get("wiki")
        .and_then(Value::as_object)
        .ok_or_else(|| artifact("the artifact requires a `wiki` record"))?;
    let record_wiki = wiki_record
        .get("wiki_id")
        .and_then(Value::as_str)
        .ok_or_else(|| artifact("the artifact's `wiki` record requires a string `wiki_id`"))?;
    if head_wiki != path_wiki || record_wiki != path_wiki {
        return Err(artifact(format!(
            "the path names the wiki {path_wiki:?}, `payload.wiki_id` is {head_wiki:?} and \
             `payload.wiki.wiki_id` is {record_wiki:?}; all three must agree"
        )));
    }
    // WI-2/L-4 — an import may not create a wiki `POST /wikis` would refuse.
    let wiki_name = wiki_record
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| artifact("the artifact's `wiki` record requires a string `name`"))?;
    if wiki_name.is_empty() || wiki_name.chars().count() > 100 {
        return Err(artifact(
            "the wiki `name` must be non-empty and at most 100 characters",
        ));
    }

    // WI-12 — `counts` is required and is the truncated-artifact refusal.
    let counts = payload
        .get("counts")
        .and_then(Value::as_object)
        .ok_or_else(|| artifact("the artifact requires a `counts` object"))?;
    let declared_documents = counts
        .get("documents")
        .and_then(Value::as_u64)
        .ok_or_else(|| artifact("`counts.documents` must be an integer"))?;
    let declared_facts = counts
        .get("facts")
        .and_then(Value::as_u64)
        .ok_or_else(|| artifact("`counts.facts` must be an integer"))?;
    // OW-14 added `instances` to the head's counts; when the artifact carries it,
    // the truncated-artifact check covers the third family too (a stage-2 artifact
    // always carries it, an older one may not).
    let declared_instances = counts.get("instances").and_then(Value::as_u64);

    // **OW-15 (stage 3)** — the block is decoded before the items, because an
    // `instance` item's `type` must be one the block declares.
    let ontology_block = decode_ontology_block(payload.get("ontology"), path_wiki)?;

    let items = payload
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| artifact("the artifact requires an `items` array"))?;
    let mut documents: Vec<Document> = Vec::new();
    let mut facts: Vec<ImportFact> = Vec::new();
    let mut instances: Vec<ImportInstance> = Vec::new();
    // **OW-S3b/H-1** — the annotation family's in-artifact duplicate guard, the
    // third of the three `seen_*` sets (WI-12 for documents, WI-7 for facts). A
    // repeated `(entity, type, identity)` would be `MERGE`d twice by the restore and
    // the second row's values would silently replace the first's, so it is a
    // malformed artifact — never a store conflict, and never a collapse.
    let mut seen_instances: HashSet<String> = HashSet::new();
    let mut skipped_items = 0u64;
    let mut skipped_kinds: Vec<String> = Vec::new();
    let mut unknown_kinds: HashSet<String> = HashSet::new();
    for item in items {
        let kind = item.get("kind").and_then(Value::as_str).unwrap_or_default();
        match kind {
            "document" => {
                let body = item.get("document").cloned().unwrap_or(Value::Null);
                let document: Document = serde_json::from_value(body).map_err(|_| {
                    engine_error("a `document` item does not decode into a Document")
                })?;
                documents.push(document);
            }
            "fact" => {
                let body = item.get("fact").cloned().unwrap_or(Value::Null);
                let fact: ImportFact = serde_json::from_value(body)
                    .map_err(|_| engine_error("a `fact` item does not decode into a FactView"))?;
                facts.push(fact);
            }
            // **OW-14/OW-15 (stage 3)** — the third known kind. An annotation
            // travels as an `instance` item; the import restores it.
            "instance" => {
                let instance = decode_instance_item(item, path_wiki)?;
                if !seen_instances.insert(instance_identity_key(&instance)) {
                    return Err(artifact(format!(
                        "the artifact carries the {} instance {} of the type {:?} more than \
                         once: an annotation row is identified by (entity, type, identity), and a \
                         repeated identity would restore one row where the artifact carried two",
                        instance.entity.as_str(),
                        describe_instance_identity(&instance.identity),
                        instance.type_name
                    )));
                }
                instances.push(instance);
            }
            // WI-12 — the item stream is open by `kind`: an unknown one is skipped
            // and named, never a refusal (the additive-family seam).
            other => {
                skipped_items += 1;
                if unknown_kinds.insert(other.to_string()) {
                    skipped_kinds.push(other.to_string());
                }
            }
        }
    }
    if declared_documents != documents.len() as u64 || declared_facts != facts.len() as u64 {
        return Err(artifact(format!(
            "`counts` declares {declared_documents} documents and {declared_facts} facts, but the \
             artifact's items carry {} documents and {} facts",
            documents.len(),
            facts.len()
        )));
    }
    // **OW-S3b/H-1** — `counts.instances` is checked against the **distinct**
    // identities, which (the duplicate guard above having run) is the item count:
    // the two spellings agree only because a repeat is a refusal.
    if let Some(declared_instances) = declared_instances {
        let distinct_instances = seen_instances.len() as u64;
        if declared_instances != distinct_instances {
            return Err(artifact(format!(
                "`counts.instances` declares {declared_instances} instance rows, but the \
                 artifact's items carry {distinct_instances} distinct instance identities"
            )));
        }
    }

    // WI-12 — duplicate document ids inside the artifact.
    let mut seen_documents: HashSet<&str> = HashSet::with_capacity(documents.len());
    for document in &documents {
        if !seen_documents.insert(document.document_id.0.as_str()) {
            return Err(artifact(format!(
                "the artifact carries the document id {:?} more than once",
                document.document_id.0
            )));
        }
    }
    // WI-12 — a foreign document is the same 400 as a wiki-id disagreement.
    for document in &documents {
        if document.wiki_id.0 != path_wiki {
            return Err(artifact(format!(
                "the document {:?} names the wiki {:?}, not the artifact's {path_wiki:?}",
                document.document_id.0, document.wiki_id.0
            )));
        }
    }
    // WI-7 — a duplicate `(wiki_id, fact_key)` inside the artifact.
    let mut seen_facts: HashSet<&str> = HashSet::with_capacity(facts.len());
    for fact in &facts {
        if !seen_facts.insert(fact.fact_key.as_str()) {
            return Err(artifact(format!(
                "the artifact carries the fact key {:?} more than once in wiki {path_wiki:?}",
                fact.fact_key
            )));
        }
    }

    // WI-3/H-1 — every scheme-matching id's suffix is canonical and inside
    // `0 ≤ N ≤ ID_SUFFIX_MAX`, refused **naming the id**.
    check_scheme_id(head_wiki)?;
    for document in &documents {
        check_scheme_id(&document.document_id.0)?;
    }

    // WI-12 — each document's graph is the store's shape (exactly one `doc-head`
    // and one `doc-end`) **unless it is empty** (the legal create state).
    for document in &documents {
        let empty = document.graph.nodes.is_empty() && document.graph.edges.is_empty();
        if !empty {
            let heads = document
                .graph
                .edges
                .iter()
                .filter(|edge| edge.kind == crate::EdgeKind::DocHead)
                .count();
            let ends = document
                .graph
                .edges
                .iter()
                .filter(|edge| edge.kind == crate::EdgeKind::DocEnd)
                .count();
            if heads != 1 || ends != 1 {
                return Err(artifact(format!(
                    "the document {:?} does not carry exactly one `doc-head` and one `doc-end`",
                    document.document_id.0
                )));
            }
        }
    }

    // WI-7 — every fact has a non-empty citation set, its home is in the artifact,
    // and every in-artifact citation resolves. The cross-wiki agreement (WI-8/M-5)
    // also consults the store, so it runs inside the transaction.
    let documents_by_id: std::collections::HashMap<&str, &Document> = documents
        .iter()
        .map(|document| (document.document_id.0.as_str(), document))
        .collect();
    for fact in &facts {
        if fact.citations.is_empty() {
            return Err(artifact(format!(
                "the fact {:?} requires at least one citation",
                fact.fact_key
            )));
        }
        let home = documents_by_id
            .get(fact.document_id.as_str())
            .ok_or_else(|| {
                artifact(format!(
                    "the fact {:?} is homed in the document {:?}, which is not in the artifact",
                    fact.fact_key, fact.document_id
                ))
            })?;
        // **I1c — the virtual fact home is legal.** `createFact` with no explicit home
        // mints the coordinate `fact-<fact_key>` on the fact's own document, and that
        // coordinate is **not** a node in the document's graph (the artifact carries the
        // fact, not that node). The engine therefore exports facts whose home the graph
        // cannot contain, so the import must accept exactly the shape the engine creates:
        // the home resolves iff the graph carries the node **or** it is this fact's own
        // virtual coordinate. This is deliberately **not** a general "any absent node"
        // allowance — an ordinary citation, a document node and any other absent
        // coordinate stay refusals.
        let carried = home
            .graph
            .nodes
            .iter()
            .any(|node| node.node_id.0 == fact.node_id);
        let virtual_home = fact.node_id == format!("fact-{}", fact.fact_key);
        if !carried && !virtual_home {
            return Err(artifact(format!(
                "the fact {:?} is homed at the node {:?} of the document {:?}, which is \
                 neither a node of the artifact's graph nor the fact's virtual `fact-<key>` \
                 home",
                fact.fact_key, fact.node_id, fact.document_id
            )));
        }
    }

    let revision_max = documents
        .iter()
        .map(|document| document.revision)
        .max()
        .unwrap_or(0);
    // **OW-15 / OW-S2b (AR2-08) — the instance rows, checked against the artifact
    // itself.** The type must be one the block declares (the import's declarations
    // are exactly the block's), every supplied property must be declared for it,
    // and the identity must resolve **inside the artifact** — its document is in
    // the artifact and was imported, and (node arm) the graph carries the node.
    // An identity outside that set is a `400` with nothing written: the **refuse**
    // arm of "refuse or re-point", the only one this contract gives a target for
    // (a re-point needs a coordinate nobody names).
    for instance in &instances {
        let Some(block) = ontology_block.as_ref() else {
            return Err(artifact(format!(
                "the `instance` item for the type {:?} has no `ontology` block: the import's \
                 declarations are the block's, so the type could not be declared",
                instance.type_name
            )));
        };
        if !block.declares_type(instance.entity, &instance.type_name) {
            return Err(artifact(format!(
                "the `instance` item names the {} type {:?}, which the artifact's `ontology` \
                 block does not declare",
                instance.entity.as_str(),
                instance.type_name
            )));
        }
        let declared = block.property_names(instance.entity, &instance.type_name);
        for key in instance.properties.keys() {
            if !declared.iter().any(|name| name == key) {
                return Err(artifact(format!(
                    "the `instance` item for the type {:?} carries the property {key:?}, which \
                     the artifact's `ontology` block does not declare for it",
                    instance.type_name
                )));
            }
        }
        match &instance.identity {
            crate::ontology::OntologyIdentity::Node {
                document_id,
                node_id,
            } => {
                let document = documents_by_id.get(document_id.as_str()).ok_or_else(|| {
                    artifact(format!(
                        "the `instance` item annotates the node {document_id}/{node_id}, whose \
                         document is not in the artifact: the identity does not resolve on the \
                         target and the orphan arm is `refuse` (nothing written)"
                    ))
                })?;
                if !document
                    .graph
                    .nodes
                    .iter()
                    .any(|node| node.node_id.0 == *node_id)
                {
                    return Err(artifact(format!(
                        "the `instance` item annotates the node {document_id}/{node_id}, which \
                         the artifact's graph does not carry: the identity does not resolve"
                    )));
                }
            }
            crate::ontology::OntologyIdentity::Relationship(edge) => {
                for document_id in [&edge.source_document_id.0, &edge.target_document_id.0] {
                    if !documents_by_id.contains_key(document_id.as_str()) {
                        return Err(artifact(format!(
                            "the `instance` item annotates the edge {}, whose document \
                             {document_id:?} is not in the artifact: the identity does not \
                             resolve on the target",
                            edge.encode()
                        )));
                    }
                }
            }
        }
    }

    let watermark = payload.get("watermark").cloned().unwrap_or(Value::Null);
    let ontology = payload.get("ontology").cloned().unwrap_or(Value::Null);
    Ok(ImportRequest {
        artifact: ImportArtifact {
            wiki_id: path_wiki.to_string(),
            wiki_name: wiki_name.to_string(),
            watermark,
            ontology,
            ontology_block,
            documents,
            facts,
            instances,
            skipped_items,
            skipped_kinds,
            revision_max,
        },
        caller,
        authorship,
        dry_run,
    })
}

/// WI-3/H-1 — an id that matches the scheme (`doc-`/`wiki-` + 1..=19 ASCII digits)
/// must be a **canonical** decimal inside `0 ≤ N ≤ ID_SUFFIX_MAX`. An id that does
/// not match the scheme at all is legal and needs no counter move (the allocator can
/// never produce it; a 20-digit body is likewise "not a scheme id").
pub fn check_scheme_id(id: &str) -> Result<Option<u64>, ImportRequestError> {
    let Some(rest) = id.strip_prefix("doc-").or_else(|| id.strip_prefix("wiki-")) else {
        return Ok(None);
    };
    if rest.is_empty() || rest.len() > 19 || !rest.bytes().all(|byte| byte.is_ascii_digit()) {
        return Ok(None);
    }
    if rest.len() > 1 && rest.starts_with('0') {
        return Err(artifact(format!(
            "the id {id:?} is not a canonical decimal scheme id (no leading zero)"
        )));
    }
    match rest.parse::<u64>() {
        Ok(n) if n <= ID_SUFFIX_MAX => Ok(Some(n)),
        _ => Err(artifact(format!(
            "the id {id:?} has a suffix outside 0..={ID_SUFFIX_MAX} (2^63 − 3: the written \
             counter value is N + 1 and the allocator's own increment must still fit)"
        ))),
    }
}

/// **The counter's own input (I1b/C1 + M-2).** The suffix an id contributes to
/// `m.next`, or `None` for an id that cannot be a scheme id.
///
/// This is deliberately the **same** `≤ 19`-digit canonical test
/// [`check_scheme_id`] applies, so the writer can never parse a 20-digit body the
/// validator called "not a scheme id" and clamp it to an `i64` that overflows on
/// the next allocation. **Both halves of the scheme** (`doc-` and `wiki-`) count:
/// the allocator is one counter, so a later `createWiki` could otherwise re-mint an
/// imported `wiki-N` (C1).
pub fn counter_suffix(id: &str) -> Option<u64> {
    let rest = id
        .strip_prefix("doc-")
        .or_else(|| id.strip_prefix("wiki-"))?;
    if rest.is_empty() || rest.len() > 19 || !rest.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    if rest.len() > 1 && rest.starts_with('0') {
        return None;
    }
    rest.parse::<u64>().ok().filter(|n| *n <= ID_SUFFIX_MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_suffix_bound_is_canonical_decimal_and_inclusive_of_zero() {
        // I1b/M-2: the bound is `i64::MAX − 2` (`2^63 − 3`), because the *next*
        // allocation adds one to the stored value and must still fit an `i64`.
        assert_eq!(ID_SUFFIX_MAX, 9_223_372_036_854_775_805);
        assert_eq!(check_scheme_id("doc-0").unwrap(), Some(0));
        assert_eq!(check_scheme_id("wiki-12").unwrap(), Some(12));
        assert_eq!(
            check_scheme_id("doc-9223372036854775805").unwrap(),
            Some(ID_SUFFIX_MAX)
        );
        // Not scheme-matching at all: legal, no counter move. A 20-digit body is
        // "not a scheme id" (the validator), and the counter's own reader agrees
        // (it must never clamp such a value into `m.next`).
        for not_scheme in [
            "doc-abc",
            "wiki-other",
            "page-1",
            "doc-18446744073709551615",
        ] {
            assert_eq!(check_scheme_id(not_scheme).unwrap(), None);
            assert_eq!(counter_suffix(not_scheme), None);
        }
        // Scheme-matching but non-canonical / out of bound.
        for refused in [
            "doc-007",
            "doc-9223372036854775806",
            "doc-9223372036854775807",
        ] {
            match check_scheme_id(refused) {
                Err(ImportRequestError::Artifact(StoreError::ValidationError(message))) => {
                    assert!(message.contains(refused), "{refused:?} → {message}")
                }
                other => panic!("{refused:?} must be refused, got {other:?}"),
            }
        }
        // The counter folds both halves and only canonical in-bound suffixes.
        assert_eq!(counter_suffix("wiki-88"), Some(88));
        assert_eq!(counter_suffix("doc-10"), Some(10));
        assert_eq!(counter_suffix("doc-0"), Some(0));
    }
}
