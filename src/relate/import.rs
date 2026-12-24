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

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;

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
/// stream split into its two known kinds, and the skipped-kind census.
#[derive(Debug, Clone)]
pub struct ImportArtifact {
    /// WI-3 — the artifact's own wiki id (equal to the path's and the record's).
    pub wiki_id: String,
    /// WI-2 — the wiki record's name (`createWiki`'s own rule).
    pub wiki_name: String,
    /// Echoed as `source.watermark` (provenance only, never applied).
    pub watermark: Value,
    /// Echoed as `source.ontology` (provenance only, never applied — WI-9).
    pub ontology: Value,
    /// The `document` items, in the artifact's own order.
    pub documents: Vec<Document>,
    /// The `fact` items, in the artifact's own order.
    pub facts: Vec<ImportFact>,
    /// WI-12 — unknown-kind items skipped (never a refusal).
    pub skipped_items: u64,
    /// The distinct unknown kinds, in first-seen order.
    pub skipped_kinds: Vec<String>,
    /// WI-5 — the largest `revision` in the artifact, echoed as `source.revision_max`.
    pub revision_max: u64,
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

#[derive(Debug, Clone, Serialize)]
pub struct ImportDropped {
    pub attestation_bindings: u64,
    pub annotations: &'static str,
    pub instances: &'static str,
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

    let items = payload
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| artifact("the artifact requires an `items` array"))?;
    let mut documents: Vec<Document> = Vec::new();
    let mut facts: Vec<ImportFact> = Vec::new();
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
    let watermark = payload.get("watermark").cloned().unwrap_or(Value::Null);
    let ontology = payload.get("ontology").cloned().unwrap_or(Value::Null);
    Ok(ImportRequest {
        artifact: ImportArtifact {
            wiki_id: path_wiki.to_string(),
            wiki_name: wiki_name.to_string(),
            watermark,
            ontology,
            documents,
            facts,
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
