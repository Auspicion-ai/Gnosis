//! O2/O3 — the ontology wire family: type/property declarations and the
//! instance read/write rows (`POST /ontology/types`, `POST /ontology/properties`,
//! `GET /ontology/instances`, `POST /ontology/instances`).
//!
//! Contract: `docs/specs/ontology-surface-spec.md` §1.5 (wire spellings), §3.1
//! row 24, §3.2 (camelCase bodies, `caller` required), §3.4 (content-addressed
//! idempotency; **no `/changes` frame**) and §3.5 (the validation matrix).
//!
//! The family is a **NEW** module beside `crud.rs` / `graph.rs`, not a
//! `CrudMethod` and not an `ENGINE_ENDPOINTS` row: the method discriminator is
//! [`OntologyMethod`] and the only token in O2 is `declareOntologyType`.
//!
//! ## The envelope rule (§3.4)
//!
//! - An **applied** declaration is a mutation: the payload is the landed
//!   token-carrying shape `{"method", "resultVersion": 2, "result",
//!   "commitToken": "<decimal>"}` (the A2 §3.4 note 1a precedent).
//! - An **identical redeclaration** is a read of the existing declaration: the
//!   payload is the read-only V16 shape `{"method", "result", "applied": false}`
//!   — no `resultVersion`, no `commitToken`.
//! - The `commitToken` is the write's **commit bookmark** (the `relate:<n>` the
//!   operation's own transaction published), rendered as a decimal string. It is
//!   **not** a `/changes` cursor: a declaration is global (spec Q2), so no change
//!   row is written and the feed never sees it (§3.4).

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use crate::wire::crud::RESULT_VERSION_TOKENED;
use crate::wire::decode::DecodeError;
use crate::wire::envelope::{Envelope, CURRENT_SCHEMA_VERSION, ID_FORMAT_OPAQUE_STRING_V1};

// ---------------------------------------------------------------------------
// The typed discriminator (§3.1 row 24)
// ---------------------------------------------------------------------------

/// The ontology declaration method discriminator. O2 lands only
/// `declareOntologyType`; later units append their own variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OntologyMethod {
    /// `declareOntologyType` — `POST /ontology/types` (§3.1 row 24).
    DeclareOntologyType,
    /// `declareOntologyProperty` — `POST /ontology/properties` (row 25).
    DeclareOntologyProperty,
    /// `declareOntologyConstraint` — `POST /ontology/constraints` (row 26).
    DeclareOntologyConstraint,
    /// `assignOntologyInstance` — `POST /ontology/instances` (row 28).
    AssignOntologyInstance,
}

impl OntologyMethod {
    /// The camelCase wire `"method"` value.
    pub fn method_str(&self) -> &'static str {
        match self {
            Self::DeclareOntologyType => "declareOntologyType",
            Self::DeclareOntologyProperty => "declareOntologyProperty",
            Self::DeclareOntologyConstraint => "declareOntologyConstraint",
            Self::AssignOntologyInstance => "assignOntologyInstance",
        }
    }

    /// Reverse lookup; an unknown token is the family's closed `UnknownMethod`
    /// decode outcome (§3.2: no new transport code).
    pub fn from_str_token(s: &str) -> Option<Self> {
        match s {
            "declareOntologyType" => Some(Self::DeclareOntologyType),
            "declareOntologyProperty" => Some(Self::DeclareOntologyProperty),
            "declareOntologyConstraint" => Some(Self::DeclareOntologyConstraint),
            "assignOntologyInstance" => Some(Self::AssignOntologyInstance),
            _ => None,
        }
    }
}

/// `declareOntologyType`'s args (§3.1 row 24): `{caller, entity, name}`. The
/// body is camelCase (the fields are single words, so the spelling is the same
/// on the wire). `caller` is a required string — an absent or wrongly-typed one
/// fails inside `from_value` ⇒ `400 invalid_envelope` (§3.2).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DeclareOntologyTypeArgs {
    /// The shell's credential-shaped identity; required, dropped after decode.
    pub caller: String,
    /// `"node"` or `"relationship"`. Decoded as a string so an unknown token is
    /// a `validation_error` (§3.5), not an `invalid_envelope`.
    pub entity: String,
    /// **OW-8** — the declaration's wiki. Decoded as a `Value` so an absent,
    /// non-string or empty one is the family's `validation_error` naming
    /// `wikiId`, not a transport `invalid_envelope`.
    #[serde(rename = "wikiId", default)]
    pub wiki_id: Option<Value>,
    /// The type name, validated against the §9 Q1 grammar by the store.
    pub name: String,
}

/// `declareOntologyProperty`'s args (§4.2): `{caller, entity, type, name,
/// valueType, required, default}`. `required` defaults to false and a `null`
/// `default` means "no default"; both are checked/typed by the store.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DeclareOntologyPropertyArgs {
    pub caller: String,
    pub entity: String,
    /// **OW-8** — the declaration's wiki (validated by the handler).
    #[serde(rename = "wikiId", default)]
    pub wiki_id: Option<Value>,
    #[serde(rename = "type")]
    pub type_name: String,
    pub name: String,
    #[serde(rename = "valueType")]
    pub value_type: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub default: Option<Value>,
}

/// `declareOntologyConstraint`'s args (§5.1/§5.3):
/// `{caller, entity, type, property, kind}`. `kind` is decoded as a string so
/// an unknown token is a `validation_error` (§5.1), not an `invalid_envelope`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DeclareOntologyConstraintArgs {
    pub caller: String,
    pub entity: String,
    /// **OW-8** — the declaration's wiki (validated by the handler).
    #[serde(rename = "wikiId", default)]
    pub wiki_id: Option<Value>,
    #[serde(rename = "type")]
    pub type_name: String,
    pub property: String,
    pub kind: String,
}

/// `assignOntologyInstance`'s args (§3.1/§4.4): a node is named by
/// `documentId`+`nodeId`; an edge by its six-term `edgeKey`. `properties` is the
/// caller's supplied map; absent optional properties are simply not keys.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AssignOntologyInstanceArgs {
    pub caller: String,
    pub entity: String,
    #[serde(rename = "type")]
    pub type_name: String,
    #[serde(rename = "documentId", default)]
    pub document_id: Option<String>,
    #[serde(rename = "nodeId", default)]
    pub node_id: Option<String>,
    #[serde(rename = "edgeKey", default)]
    pub edge_key: Option<Value>,
    #[serde(default)]
    pub properties: BTreeMap<String, Value>,
}

/// The typed per-method request-args surface. `caller` is decoded and dropped,
/// the CRUD/A2 precedent.
#[derive(Debug, Clone, PartialEq)]
pub enum OntologyRequestArgs {
    DeclareOntologyType {
        entity: String,
        wiki_id: Option<Value>,
        name: String,
    },
    DeclareOntologyProperty {
        entity: String,
        wiki_id: Option<Value>,
        type_name: String,
        name: String,
        value_type: String,
        required: bool,
        default: Option<Value>,
    },
    DeclareOntologyConstraint {
        entity: String,
        wiki_id: Option<Value>,
        type_name: String,
        property: String,
        kind: String,
    },
    AssignOntologyInstance {
        entity: String,
        type_name: String,
        document_id: Option<String>,
        node_id: Option<String>,
        edge_key: Option<Value>,
        properties: BTreeMap<String, Value>,
    },
}

// ---------------------------------------------------------------------------
// Request codec
// ---------------------------------------------------------------------------

/// Decode an ontology request envelope → `(method, args)`.
///
/// The `schemaVersion`/`idFormat` checks and the unknown-method outcome are the
/// CRUD/A2 decoder's, so decode failures reuse the closed five transport codes
/// (§3.2). Every `args` serde failure — an absent `caller`, a non-object `args`,
/// a wrongly-typed field — is `InvalidEnvelope` ⇒ `400 invalid_envelope`.
pub fn decode_ontology_request(
    env: &Envelope,
) -> Result<(OntologyMethod, OntologyRequestArgs), DecodeError> {
    if env.schema_version != CURRENT_SCHEMA_VERSION {
        return Err(DecodeError::UnsupportedSchemaVersion(env.schema_version));
    }
    if env.id_format != ID_FORMAT_OPAQUE_STRING_V1 {
        return Err(DecodeError::UnknownIdFormat(env.id_format.clone()));
    }
    let payload = env.payload.as_object().ok_or_else(|| {
        DecodeError::InvalidEnvelope("ontology request payload must be a JSON object".to_string())
    })?;
    let method_str = payload
        .get("method")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            DecodeError::InvalidEnvelope("ontology request missing string \"method\"".to_string())
        })?;
    let method = OntologyMethod::from_str_token(method_str)
        .ok_or_else(|| DecodeError::UnknownMethod(method_str.to_string()))?;
    let args = payload.get("args").ok_or_else(|| {
        DecodeError::InvalidEnvelope("ontology request missing \"args\"".to_string())
    })?;
    let args = decode_ontology_args(&method, args)?;
    Ok((method, args))
}

fn decode_ontology_args(
    method: &OntologyMethod,
    args: &Value,
) -> Result<OntologyRequestArgs, DecodeError> {
    let invalid = |e: serde_json::Error| DecodeError::InvalidEnvelope(e.to_string());
    match method {
        OntologyMethod::DeclareOntologyType => {
            let a: DeclareOntologyTypeArgs =
                serde_json::from_value(args.clone()).map_err(invalid)?;
            Ok(OntologyRequestArgs::DeclareOntologyType {
                entity: a.entity,
                wiki_id: a.wiki_id,
                name: a.name,
            })
        }
        OntologyMethod::DeclareOntologyProperty => {
            let a: DeclareOntologyPropertyArgs =
                serde_json::from_value(args.clone()).map_err(invalid)?;
            Ok(OntologyRequestArgs::DeclareOntologyProperty {
                entity: a.entity,
                wiki_id: a.wiki_id,
                type_name: a.type_name,
                name: a.name,
                value_type: a.value_type,
                required: a.required,
                default: a.default,
            })
        }
        OntologyMethod::DeclareOntologyConstraint => {
            let a: DeclareOntologyConstraintArgs =
                serde_json::from_value(args.clone()).map_err(invalid)?;
            Ok(OntologyRequestArgs::DeclareOntologyConstraint {
                entity: a.entity,
                wiki_id: a.wiki_id,
                type_name: a.type_name,
                property: a.property,
                kind: a.kind,
            })
        }
        OntologyMethod::AssignOntologyInstance => {
            let a: AssignOntologyInstanceArgs =
                serde_json::from_value(args.clone()).map_err(invalid)?;
            Ok(OntologyRequestArgs::AssignOntologyInstance {
                entity: a.entity,
                type_name: a.type_name,
                document_id: a.document_id,
                node_id: a.node_id,
                edge_key: a.edge_key,
                properties: a.properties,
            })
        }
    }
}

// ---------------------------------------------------------------------------
// Response codecs (§3.4)
// ---------------------------------------------------------------------------

/// The **applied** declaration envelope: the token-carrying mutating shape
/// `{"method", "resultVersion": 2, "result", "commitToken": "<decimal>"}`. The
/// token is the operation's own commit bookmark, passed in — a route layer never
/// re-reads the store head (§3.4).
pub fn encode_ontology_applied(method: OntologyMethod, result: Value, token: u64) -> Envelope {
    let payload = serde_json::json!({
        "method": method.method_str(),
        "resultVersion": RESULT_VERSION_TOKENED,
        "result": result,
        "commitToken": token.to_string(),
    });
    Envelope::with_payload(payload)
}

/// **OW-16/N-1** — the provenance write's envelope: the mutating shape carrying
/// a token and `applied:true`, plus `derived:{unchanged:true}` (the derived
/// content — hash, version, log — did not move).
pub fn encode_ontology_provenance(method: OntologyMethod, result: Value, token: u64) -> Envelope {
    let payload = serde_json::json!({
        "method": method.method_str(),
        "resultVersion": RESULT_VERSION_TOKENED,
        "result": result,
        "commitToken": token.to_string(),
        "applied": true,
        "derived": { "unchanged": true },
    });
    Envelope::with_payload(payload)
}

/// The **no-op** declaration envelope: the read-only V16 shape plus the
/// explicit `applied:false`. No `resultVersion`, no `commitToken` — a no-op is a
/// read of the existing declaration, not a mutation (§3.4).
pub fn encode_ontology_noop(method: OntologyMethod, result: Value) -> Envelope {
    let payload = serde_json::json!({
        "method": method.method_str(),
        "result": result,
        "applied": false,
    });
    Envelope::with_payload(payload)
}

/// Render a declaration as the wire `result` body. Infallible for the record
/// type (plain scalars and the camelCase `OntologyEntity` token).
pub fn ontology_result_value<T: serde::Serialize>(body: &T) -> Value {
    serde_json::to_value(body).expect("an ontology wire body serializes")
}

/// Encode a `StoreError` into the family's error envelope
/// `{"method", "error": {code, message}}`, the landed CRUD/A2 shape with this
/// family's method token — no new §11 code and no new status.
pub fn encode_ontology_error<T: Into<crate::store::StoreError>>(
    method: OntologyMethod,
    err: T,
) -> Envelope {
    let err: crate::store::StoreError = err.into();
    let payload = serde_json::json!({
        "method": method.method_str(),
        "error": {
            "code": err.wire_code(),
            "message": format!("{}", err),
        },
    });
    Envelope::with_payload(payload)
}
