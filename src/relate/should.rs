//! `ONTOLOGY-SHOULD-HAVE` **unit 1** — the wiki-scoped `should` rule and
//! waiver records (no evaluation).
//!
//! Contract: `docs/specs/ontology-should-have-review.md` (47 clauses
//! `SH-1`…`SH-47`, decisions D3-1…D3-10, errata E1). This module owns the
//! **record half** only: the two record types, the declare-time validation
//! (SH-3/SH-11/SH-12/SH-15/SH-30/SH-39/SH-44/SH-45), the authored-form content
//! hashes (§4.1/§4.2, E1-3) and the wire `RuleView`/`WaiverView` projections.
//! The evaluation, the score, the ordering and the aggregates are unit 2.
//!
//! **Storage class (§4.8).** A rule and a waiver are relate rows labelled by a
//! new record type (`:ShouldRule`, `:ShouldWaiver`) — the `:Fact` row's class (a
//! first-class record keyed by a natural key), never a document node. No eighth
//! native constraint is added: uniqueness is the serialized declare path
//! (`SHOULD_MAX_LIVE_RULES` and the per-record-type invariant are checked under
//! the store's declaration lock). No `/changes` row is written (§5.1's
//! ontology-declaration token model), so the closed `kind` set stays 21.

use serde::Serialize;
use serde_json::{Map, Value};

use crate::relate::SpikeError;
use crate::{Authorship, StoreError};

// ---------------------------------------------------------------------------
// Closed sets and bounds (§3.3, §4.2, SH-30)
// ---------------------------------------------------------------------------

/// SH-2 — the one admissible `severity` in v1.
pub const SHOULD_SEVERITY: &str = "should";

/// SH-11 — the closed rule-kind set, in the contract's order.
pub const SHOULD_KINDS: [&str; 3] = ["required_property", "grounded_by", "reference_state"];

/// SH-3/D3-8 — the built-in **node** kind tokens a rule may address. A declared
/// community is a `:Community` row, not an `:N` node, so it is deliberately
/// absent (its declare is a 400 naming the unenumerable set).
pub const SHOULD_BUILTIN_NODE_TOKENS: [&str; 3] = ["Content", "Fact", "Reference"];

/// SH-3/SH-44 (L-4) — the **known-but-unaddressable** token's refusal sentence.
/// `Community` has no `(documentId, nodeId)` subject set; the declare path and
/// the view's `type` filter answer with this one sentence, so a consumer reads the
/// same wording at both entry points.
pub const SHOULD_COMMUNITY_UNENUMERABLE: &str =
    "type 'Community' has no enumerable subject set: a declared community is a :Community row, not \
     an :N node";

/// SH-16 — `reference_state.edgeKinds`'s closed set.
pub const SHOULD_EDGE_KINDS: [&str; 3] = ["link", "crosslink", "embed"];

/// SH-30/D3-7 — the live-rule cap per wiki. Retired rows free their slot.
pub const SHOULD_MAX_LIVE_RULES: usize = 32;

/// SH-28/§5.3/§5.6 — the lists' shared `limit`/`offset` bounds (D3-5).
pub const SHOULD_LIST_LIMIT_DEFAULT: u64 = 50;
pub const SHOULD_LIST_LIMIT_MAX: u64 = 100;

/// SH-13 — `minDistinctDocuments`' closed range.
pub const SHOULD_MIN_DISTINCT_MIN: u64 = 1;
pub const SHOULD_MIN_DISTINCT_MAX: u64 = 1000;

// ---------------------------------------------------------------------------
// Record model
// ---------------------------------------------------------------------------

/// SH-3 — `appliesTo`'s two subject arms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleArm {
    Node { type_name: String },
    Fact,
}

impl RuleArm {
    pub fn subject_kind(&self) -> &'static str {
        match self {
            Self::Node { .. } => "node",
            Self::Fact => "fact",
        }
    }

    pub fn type_name(&self) -> Option<&str> {
        match self {
            Self::Node { type_name } => Some(type_name),
            Self::Fact => None,
        }
    }

    /// SH-45/E1-2 — `appliesTo.resolvable`: `null` on the fact arm, `true` for a
    /// built-in kind token, `true`/`false` for a custom type (absent or
    /// `deprecated` ⇒ `false`). Computed from the live registry, never stored.
    pub fn resolvable(&self, registry: &ShouldRegistry) -> Option<bool> {
        match self {
            Self::Fact => None,
            Self::Node { type_name } => {
                if SHOULD_BUILTIN_NODE_TOKENS.contains(&type_name.as_str()) {
                    Some(true)
                } else {
                    Some(
                        registry
                            .node_types
                            .iter()
                            .find(|(name, _)| name == type_name)
                            .map(|(_, deprecated)| !*deprecated)
                            .unwrap_or(false),
                    )
                }
            }
        }
    }
}

/// SH-4 — a waiver's subject: the exact two-arm value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleSubject {
    Node {
        document_id: String,
        node_id: String,
    },
    Fact {
        wiki_id: String,
        fact_key: String,
    },
}

impl RuleSubject {
    pub fn subject_kind(&self) -> &'static str {
        match self {
            Self::Node { .. } => "node",
            Self::Fact { .. } => "fact",
        }
    }

    /// The 404 message's subject rendering (`fact:license`, `node:doc:n1`).
    pub fn describe(&self) -> String {
        match self {
            Self::Node {
                document_id,
                node_id,
            } => format!("node:{document_id}:{node_id}"),
            Self::Fact { fact_key, .. } => format!("fact:{fact_key}"),
        }
    }

    pub fn view(&self) -> SubjectView {
        match self {
            Self::Node {
                document_id,
                node_id,
            } => SubjectView {
                subject_kind: "node".to_string(),
                wiki_id: None,
                document_id: Some(document_id.clone()),
                node_id: Some(node_id.clone()),
                fact_key: None,
            },
            Self::Fact { wiki_id, fact_key } => SubjectView {
                subject_kind: "fact".to_string(),
                wiki_id: Some(wiki_id.clone()),
                document_id: None,
                node_id: None,
                fact_key: Some(fact_key.clone()),
            },
        }
    }
}

/// §4.1/§4.6 — the retire attribution (`retiredBy`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RetireStamp {
    pub caller: String,
    pub authorship: Authorship,
}

/// One stored `:ShouldRule` row (§4.1).
#[derive(Debug, Clone, PartialEq)]
pub struct ShouldRule {
    pub wiki_id: String,
    pub rule_key: String,
    pub arm: RuleArm,
    pub kind: String,
    /// The **authored** params map, echoed as authored (E1-3: defaults are
    /// evaluation defaults and are never materialised).
    pub params: Value,
    pub severity: String,
    pub authorship: Authorship,
    pub caller: String,
    pub created_at: String,
    pub retired_at: Option<String>,
    pub retired_by: Option<RetireStamp>,
    /// Hashes `(appliesTo, kind, params, severity)`; never authoritative over
    /// the fields it hashes (§4.1, I-4).
    pub content_hash: String,
}

impl ShouldRule {
    pub fn view(&self, registry: &ShouldRegistry) -> RuleView {
        RuleView {
            wiki_id: self.wiki_id.clone(),
            rule_key: self.rule_key.clone(),
            applies_to: AppliesToView {
                subject_kind: self.arm.subject_kind().to_string(),
                type_name: self.arm.type_name().map(str::to_string),
                resolvable: self.arm.resolvable(registry),
            },
            kind: self.kind.clone(),
            params: self.params.clone(),
            severity: self.severity.clone(),
            authorship: self.authorship,
            caller: self.caller.clone(),
            created_at: self.created_at.clone(),
            retired_at: self.retired_at.clone(),
            retired_by: self.retired_by.clone(),
            content_hash: self.content_hash.clone(),
        }
    }
}

/// One stored `:ShouldWaiver` row (§4.6). Identity
/// `(wikiId, ruleKey, subjectKey)`; at most one **live** row per identity, its
/// retired rows are history (SH-43, §4.8).
#[derive(Debug, Clone, PartialEq)]
pub struct ShouldWaiver {
    pub wiki_id: String,
    pub rule_key: String,
    pub subject: RuleSubject,
    pub reason: String,
    pub authorship: Authorship,
    pub caller: String,
    pub created_at: String,
    pub retired_at: Option<String>,
    pub retired_by: Option<RetireStamp>,
    pub content_hash: String,
}

impl ShouldWaiver {
    pub fn view(&self) -> WaiverView {
        WaiverView {
            wiki_id: self.wiki_id.clone(),
            rule_key: self.rule_key.clone(),
            subject: self.subject.view(),
            reason: self.reason.clone(),
            authorship: self.authorship,
            caller: self.caller.clone(),
            created_at: self.created_at.clone(),
            retired_at: self.retired_at.clone(),
            retired_by: self.retired_by.clone(),
            content_hash: self.content_hash.clone(),
        }
    }
}

// ---------------------------------------------------------------------------
// The wire views (§4.1, §4.6, SH-40)
// ---------------------------------------------------------------------------

/// §4.1 — the `RuleView`. Exactly the twelve keys of the record; `null` is
/// present-and-null where the record says "none" (`retiredAt`, `retiredBy`
/// before retirement, `appliesTo.resolvable` on the fact arm).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleView {
    pub wiki_id: String,
    pub rule_key: String,
    pub applies_to: AppliesToView,
    pub kind: String,
    pub params: Value,
    pub severity: String,
    pub authorship: Authorship,
    pub caller: String,
    pub created_at: String,
    pub retired_at: Option<String>,
    pub retired_by: Option<RetireStamp>,
    pub content_hash: String,
}

/// SH-3/SH-45 — one arm. The fact arm carries no `type` key (SH-3); both arms
/// carry the derived `resolvable` (E1-2).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppliesToView {
    pub subject_kind: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_name: Option<String>,
    pub resolvable: Option<bool>,
}

/// §4.6 — the `WaiverView`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WaiverView {
    pub wiki_id: String,
    pub rule_key: String,
    pub subject: SubjectView,
    pub reason: String,
    pub authorship: Authorship,
    pub caller: String,
    pub created_at: String,
    pub retired_at: Option<String>,
    pub retired_by: Option<RetireStamp>,
    pub content_hash: String,
}

/// SH-4 — one subject. Exactly the arm's fields are present.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectView {
    pub subject_kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wiki_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fact_key: Option<String>,
}

// ---------------------------------------------------------------------------
// Paged list bodies (§5.3, §5.6)
// ---------------------------------------------------------------------------

/// §5.3 — the rule list's `counts`. E1-4: the counts describe the **wiki**, not
/// the page and not the `includeRetired` filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleCounts {
    pub live: u64,
    pub retired: u64,
    pub cap: u64,
    pub total: u64,
}

/// §5.6 — the waiver list's `counts` (no cap: SH-43's no-waiver-cap rule).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WaiverCounts {
    pub live: u64,
    pub retired: u64,
    pub total: u64,
}

/// §4.8 — `integrity.duplicateKeys`: the rows that **violate** their record
/// type's invariant. A retired waiver row is history, never counted (N-19).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Integrity {
    pub duplicate_keys: u64,
}

/// §5.3 — the `GET /wikis/:id/rules` body.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RulePage {
    pub wiki_id: String,
    pub rules: Vec<RuleView>,
    pub counts: RuleCounts,
    pub limit: u64,
    pub offset: u64,
    pub integrity: Integrity,
}

/// §5.6 — the `GET /wikis/:id/waivers` body.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WaiverPage {
    pub wiki_id: String,
    pub waivers: Vec<WaiverView>,
    pub counts: WaiverCounts,
    pub limit: u64,
    pub offset: u64,
    pub integrity: Integrity,
}

// ---------------------------------------------------------------------------
// Request inputs
// ---------------------------------------------------------------------------

/// A `declareRule` request's validated-relevant inputs (the envelope's `caller`
/// and `authorship` are the A1 record, recorded and never arbitrated, SH-33).
#[derive(Debug, Clone, PartialEq)]
pub struct NewRule {
    pub rule_key: String,
    pub applies_to: Value,
    pub kind: String,
    pub params: Value,
    pub severity: Option<String>,
    pub caller: String,
    pub authorship: Authorship,
}

/// A `declareWaiver` request's inputs.
#[derive(Debug, Clone, PartialEq)]
pub struct NewWaiver {
    pub rule_key: String,
    pub subject: Value,
    pub reason: String,
    pub caller: String,
    pub authorship: Authorship,
}

/// The declaration outcome. `Conflict`/`NotFound` carry the pinned message so a
/// refusal can name the key or subject **without a new `StoreError` variant**
/// (the §11 table stays 24) and without inventing a wire code.
#[derive(Debug, Clone, PartialEq)]
pub enum ShouldWriteOutcome<T> {
    Applied { record: T, token: u64 },
    Unchanged { record: T },
    Conflict { message: String },
    NotFound { message: String },
}

// ---------------------------------------------------------------------------
// The registry view the declare-time checks read (SH-12, SH-44, SH-45)
// ---------------------------------------------------------------------------

/// The live registry facts a declare needs: the declared **node** types (with
/// their tombstone bit) and the declared properties with their value types.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShouldRegistry {
    /// `(type name, deprecated)` for `entity: node`.
    pub node_types: Vec<(String, bool)>,
    /// `(type name, property name, value-type wire token)`.
    pub properties: Vec<(String, String, String)>,
}

impl ShouldRegistry {
    fn node_type(&self, name: &str) -> Option<&(String, bool)> {
        self.node_types.iter().find(|(n, _)| n == name)
    }

    fn property(&self, type_name: &str, name: &str) -> Option<&(String, String, String)> {
        self.properties
            .iter()
            .find(|(t, p, _)| t == type_name && p == name)
    }
}

// ---------------------------------------------------------------------------
// Declare-time validation (SH-39)
// ---------------------------------------------------------------------------

fn validation(message: String) -> SpikeError {
    SpikeError::Store(StoreError::ValidationError(message))
}

/// E1-1 — the rule-key grammar `^[a-z][a-z0-9_-]{0,63}$`. It is deliberately
/// not the ontology type or property grammar: the key is the consumer's stable
/// handle and must carry hyphens.
pub fn validate_rule_key(key: &str) -> Result<(), SpikeError> {
    let mut chars = key.chars();
    let first_ok = matches!(chars.next(), Some(c) if c.is_ascii_lowercase());
    let rest_ok =
        chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
    if !first_ok || !rest_ok || key.len() > 64 {
        return Err(validation(format!(
            "ruleKey {key:?} must match ^[a-z][a-z0-9_-]{{0,63}}$"
        )));
    }
    Ok(())
}

/// Parse and validate `appliesTo` (SH-3): exactly one arm, no extra keys.
pub fn parse_arm(applies_to: &Value) -> Result<RuleArm, SpikeError> {
    let obj = applies_to
        .as_object()
        .ok_or_else(|| validation("appliesTo must be an object with a subjectKind".to_string()))?;
    let subject_kind = obj
        .get("subjectKind")
        .and_then(Value::as_str)
        .ok_or_else(|| validation("appliesTo.subjectKind is required".to_string()))?;
    match subject_kind {
        "node" => {
            for key in obj.keys() {
                if key != "subjectKind" && key != "type" {
                    return Err(validation(format!(
                        "unknown appliesTo key {key:?}: a node arm is {{subjectKind, type}}"
                    )));
                }
            }
            let type_name = obj
                .get("type")
                .and_then(Value::as_str)
                .filter(|t| !t.is_empty())
                .ok_or_else(|| {
                    validation("appliesTo.type is required on the node arm".to_string())
                })?;
            Ok(RuleArm::Node {
                type_name: type_name.to_string(),
            })
        }
        "fact" => {
            for key in obj.keys() {
                if key != "subjectKind" {
                    return Err(validation(format!(
                        "unknown appliesTo key {key:?}: the fact arm has no `type` and no other key"
                    )));
                }
            }
            Ok(RuleArm::Fact)
        }
        other => Err(validation(format!(
            "unknown appliesTo.subjectKind {other:?}: expected \"node\" or \"fact\""
        ))),
    }
}

/// SH-3/SH-44 — the declare-time enumeration check: a custom type must be
/// declared (and not hard-removed), a built-in token must have a defined
/// enumeration, and **`Community` is refused** (a `:Community` row is not an
/// `:N` node). A rule whose subject set cannot be enumerated is a 400, never a
/// silently inert rule.
fn check_enumerable(arm: &RuleArm, registry: &ShouldRegistry) -> Result<(), SpikeError> {
    let RuleArm::Node { type_name } = arm else {
        return Ok(());
    };
    if type_name == "Community" {
        return Err(validation(SHOULD_COMMUNITY_UNENUMERABLE.to_string()));
    }
    if SHOULD_BUILTIN_NODE_TOKENS.contains(&type_name.as_str()) {
        return Ok(());
    }
    match registry.node_type(type_name) {
        Some(_) => Ok(()),
        None => Err(validation(format!(
            "unknown appliesTo.type {type_name:?}: no such declared node type (its subject set \
             cannot be enumerated)"
        ))),
    }
}

fn params_object(params: &Value, kind: &str) -> Result<Map<String, Value>, SpikeError> {
    match params {
        Value::Null => Ok(Map::new()),
        Value::Object(map) => Ok(map.clone()),
        _ => Err(validation(format!(
            "params must be an object for kind {kind:?}"
        ))),
    }
}

fn reject_unknown_params(
    map: &Map<String, Value>,
    allowed: &[&str],
    kind: &str,
) -> Result<(), SpikeError> {
    for key in map.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(validation(format!(
                "unknown params key {key:?} for kind {kind:?}"
            )));
        }
    }
    Ok(())
}

fn validate_required_property(
    params: &Value,
    arm: &RuleArm,
    registry: &ShouldRegistry,
) -> Result<(), SpikeError> {
    let map = params_object(params, "required_property")?;
    reject_unknown_params(&map, &["property", "nonEmpty"], "required_property")?;
    match arm {
        RuleArm::Fact => {
            return Err(validation(
                "required_property requires a node arm with a declared custom type; the fact arm \
                 has no declared properties"
                    .to_string(),
            ))
        }
        RuleArm::Node { type_name } if SHOULD_BUILTIN_NODE_TOKENS.contains(&type_name.as_str()) => {
            return Err(validation(format!(
                "required_property requires a declared custom type; the built-in token \
                 {type_name:?} has fixed fields and no declared properties"
            )))
        }
        RuleArm::Node { .. } => {}
    }
    let RuleArm::Node { type_name } = arm else {
        unreachable!()
    };
    let property = map
        .get("property")
        .and_then(Value::as_str)
        .filter(|p| !p.is_empty())
        .ok_or_else(|| {
            validation(
                "required_property.property is required and must be a non-empty string".to_string(),
            )
        })?;
    let declaration = registry.property(type_name, property).ok_or_else(|| {
        validation(format!(
            "required_property.property '{property}' is not declared for type '{type_name}'"
        ))
    })?;
    if let Some(non_empty) = map.get("nonEmpty") {
        let flag = non_empty.as_bool().ok_or_else(|| {
            validation("required_property.nonEmpty must be a boolean".to_string())
        })?;
        let value_type = &declaration.2;
        let string_or_list = value_type == "string" || value_type.starts_with("list<");
        if flag && !string_or_list {
            return Err(validation(format!(
                "required_property.nonEmpty requires a string or list property; '{property}' is \
                 '{value_type}'"
            )));
        }
    }
    Ok(())
}

fn validate_grounded_by(params: &Value) -> Result<(), SpikeError> {
    let map = params_object(params, "grounded_by")?;
    reject_unknown_params(
        &map,
        &["minDistinctDocuments", "citingFilter"],
        "grounded_by",
    )?;
    let min = map
        .get("minDistinctDocuments")
        .ok_or_else(|| {
            validation(
                "grounded_by.minDistinctDocuments is required (an integer in 1..=1000)".to_string(),
            )
        })?
        .as_u64()
        .ok_or_else(|| {
            validation(
                "grounded_by.minDistinctDocuments must be an integer in 1..=1000".to_string(),
            )
        })?;
    if !(SHOULD_MIN_DISTINCT_MIN..=SHOULD_MIN_DISTINCT_MAX).contains(&min) {
        return Err(validation(
            "grounded_by.minDistinctDocuments must be an integer in 1..=1000".to_string(),
        ));
    }
    if let Some(filter) = map.get("citingFilter") {
        let filter = filter
            .as_object()
            .ok_or_else(|| validation("grounded_by.citingFilter must be an object".to_string()))?;
        for key in filter.keys() {
            if key == "citingNodeType" {
                // D3-9 — deferred, not a typo: a distinct message so it reads as
                // planned and returns as a future param under the same kind.
                return Err(validation(
                    "grounded_by.citingFilter.citingNodeType is deferred: it needs a per-citing-node \
                     ontology lookup for every cited document, which the v1 read does not batch"
                        .to_string(),
                ));
            }
            if key != "documentTag" {
                return Err(validation(format!(
                    "unknown params key {key:?} in grounded_by.citingFilter"
                )));
            }
        }
        if let Some(tag) = filter.get("documentTag") {
            if !tag.is_string() {
                return Err(validation(
                    "grounded_by.citingFilter.documentTag must be a string".to_string(),
                ));
            }
        }
    }
    Ok(())
}

fn validate_reference_state(params: &Value) -> Result<(), SpikeError> {
    let map = params_object(params, "reference_state")?;
    reject_unknown_params(&map, &["edgeKinds"], "reference_state")?;
    if let Some(kinds) = map.get("edgeKinds") {
        let kinds = kinds.as_array().ok_or_else(|| {
            validation(
                "reference_state.edgeKinds must be an array of edge-kind strings".to_string(),
            )
        })?;
        for kind in kinds {
            let kind = kind.as_str().ok_or_else(|| {
                validation(
                    "reference_state.edgeKinds must be an array of edge-kind strings".to_string(),
                )
            })?;
            if !SHOULD_EDGE_KINDS.contains(&kind) {
                return Err(validation(format!(
                    "unknown reference_state.edgeKinds member {kind:?}: expected one of \
                     \"link\", \"crosslink\", \"embed\""
                )));
            }
        }
    }
    Ok(())
}

/// The one declare-time rule validation (SH-39). Returns the arm the params were
/// validated against; the authored values are stored unchanged.
pub fn validate_new_rule(new: &NewRule, registry: &ShouldRegistry) -> Result<RuleArm, SpikeError> {
    validate_rule_key(&new.rule_key)?;
    if new.severity.as_deref() != Some(SHOULD_SEVERITY) {
        return Err(validation(format!(
            "severity must be \"should\" (the only admissible value in v1), got {:?}",
            new.severity
        )));
    }
    let arm = parse_arm(&new.applies_to)?;
    check_enumerable(&arm, registry)?;
    if !SHOULD_KINDS.contains(&new.kind.as_str()) {
        return Err(validation(format!(
            "unknown rule kind {:?}: expected one of \"required_property\", \"grounded_by\", \
             \"reference_state\"",
            new.kind
        )));
    }
    match new.kind.as_str() {
        "required_property" => validate_required_property(&new.params, &arm, registry)?,
        "grounded_by" => validate_grounded_by(&new.params)?,
        "reference_state" => validate_reference_state(&new.params)?,
        _ => unreachable!(),
    }
    Ok(arm)
}

/// SH-4/SH-39 — parse a waiver subject. No subject-domain validation is done
/// (E1-5: a non-live node, a deleted fact and a mismatched arm are accepted and
/// inert); the **shape** is validated because it is the identity.
pub fn parse_subject(subject: &Value) -> Result<RuleSubject, SpikeError> {
    let obj = subject
        .as_object()
        .ok_or_else(|| validation("waiver.subject must be an object".to_string()))?;
    let subject_kind = obj
        .get("subjectKind")
        .and_then(Value::as_str)
        .ok_or_else(|| validation("waiver.subject.subjectKind is required".to_string()))?;
    match subject_kind {
        "node" => {
            let document_id = obj
                .get("documentId")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    validation("a node subject requires documentId and nodeId".to_string())
                })?;
            let node_id = obj
                .get("nodeId")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    validation("a node subject requires documentId and nodeId".to_string())
                })?;
            Ok(RuleSubject::Node {
                document_id: document_id.to_string(),
                node_id: node_id.to_string(),
            })
        }
        "fact" => {
            let wiki_id = obj
                .get("wikiId")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    validation("a fact subject requires wikiId and factKey".to_string())
                })?;
            let fact_key = obj
                .get("factKey")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    validation("a fact subject requires wikiId and factKey".to_string())
                })?;
            Ok(RuleSubject::Fact {
                wiki_id: wiki_id.to_string(),
                fact_key: fact_key.to_string(),
            })
        }
        other => Err(validation(format!(
            "unknown waiver.subject.subjectKind {other:?}: expected \"node\" or \"fact\""
        ))),
    }
}

/// SH-39/SH-42 — a waiver's own validation: the rule-key grammar and a
/// non-blank reason. The subject's **existence and arm are never checked**
/// (E1-5).
pub fn validate_new_waiver(new: &NewWaiver) -> Result<RuleSubject, SpikeError> {
    validate_rule_key(&new.rule_key)?;
    if new.reason.trim().is_empty() {
        return Err(validation(
            "waiver.reason must be a non-empty string".to_string(),
        ));
    }
    parse_subject(&new.subject)
}

// ---------------------------------------------------------------------------
// Content hashes (§4.1/§4.6, E1-3)
// ---------------------------------------------------------------------------

/// FNV-1a over a byte stream (the adapter's declaration-hash shape). Shared
/// with the settings record family (`WCS-9`): one hash function in the engine.
pub(crate) fn fnv1a(bytes: impl IntoIterator<Item = u8>) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Canonical JSON: object keys sorted, so the authored form's hash is stable
/// regardless of the wire's key order. **Shared by name** with the wiki
/// settings family (`WCS-9` item 1 — one canonical form in the engine).
pub(crate) fn canonical_json(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let body = keys
                .into_iter()
                .map(|key| {
                    format!(
                        "{}:{}",
                        serde_json::to_string(key).unwrap_or_default(),
                        canonical_json(&map[key])
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!("{{{body}}}")
        }
        Value::Array(values) => format!(
            "[{}]",
            values
                .iter()
                .map(canonical_json)
                .collect::<Vec<_>>()
                .join(",")
        ),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

/// §4.1 — hashes `(appliesTo, kind, params, severity)`, never the key, and
/// compares the **authored** params form (E1-3: a default the caller omitted is
/// not materialised).
pub fn rule_content_hash(arm: &RuleArm, kind: &str, params: &Value, severity: &str) -> String {
    let arm_text = match arm {
        RuleArm::Node { type_name } => format!("node\u{1f}{type_name}"),
        RuleArm::Fact => "fact".to_string(),
    };
    let canonical = format!(
        "{arm_text}\u{1e}{kind}\u{1e}{}\u{1e}{severity}",
        canonical_json(params)
    );
    fnv1a(canonical.bytes())
}

/// §4.6 — hashes the waiver's declaration content `(subject, reason)`; the
/// rule key is identity, and `createdAt`/`retiredAt` are the row's life, not its
/// content.
pub fn waiver_content_hash(subject: &RuleSubject, reason: &str) -> String {
    let subject_text = match subject {
        RuleSubject::Node {
            document_id,
            node_id,
        } => format!("node\u{1f}{document_id}\u{1f}{node_id}"),
        RuleSubject::Fact { wiki_id, fact_key } => {
            format!("fact\u{1f}{wiki_id}\u{1f}{fact_key}")
        }
    };
    fnv1a(format!("{subject_text}\u{1e}{reason}").bytes())
}
