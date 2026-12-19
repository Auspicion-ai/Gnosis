//! `ONTOLOGY-SHOULD-HAVE` unit 1 — the rule/waiver wire family.
//!
//! Contract: `docs/specs/ontology-should-have-review.md` §5 (the six record
//! routes of unit 1), SH-37/SH-40 (the fail-states and the refusal nesting) and
//! errata E1-6/E1-7. A **separate family** from `CrudMethod`/`OverrideMethod`/
//! `OntologyMethod`: no `CrudMethod` variant is added and `ENGINE_ENDPOINTS`
//! stays **11**.
//!
//! The family carries the four mutating method tokens only —
//! `declareRule`, `retireRule`, `declareWaiver`, `retireWaiver`; the two list
//! routes are plain-JSON GETs with no envelope. An **engine** refusal is
//! `payload.error = {code, message}` inside the F2 envelope (E1-6, the
//! documents/facts/ontology-instance convention); a **transport** refusal is
//! rendered top-level by the bin's shared decode renderer. The batch's root
//! `{failedOp, error, applied}` shape is **not** used here.

use serde::Deserialize;
use serde_json::Value;

use crate::relate::should::ShouldWriteOutcome;
use crate::wire::crud::RESULT_VERSION_TOKENED;
use crate::wire::decode::DecodeError;
use crate::wire::envelope::{Envelope, CURRENT_SCHEMA_VERSION, ID_FORMAT_OPAQUE_STRING_V1};
use crate::wire::graph::OverrideAuthorship;

/// The four mutating method tokens (§5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShouldMethod {
    DeclareRule,
    RetireRule,
    DeclareWaiver,
    RetireWaiver,
}

impl ShouldMethod {
    pub fn method_str(&self) -> &'static str {
        match self {
            Self::DeclareRule => "declareRule",
            Self::RetireRule => "retireRule",
            Self::DeclareWaiver => "declareWaiver",
            Self::RetireWaiver => "retireWaiver",
        }
    }

    /// Reverse lookup; an unknown token is the closed `UnknownMethod` decode
    /// outcome (transport 422, §5.7).
    pub fn from_str_token(token: &str) -> Option<Self> {
        match token {
            "declareRule" => Some(Self::DeclareRule),
            "retireRule" => Some(Self::RetireRule),
            "declareWaiver" => Some(Self::DeclareWaiver),
            "retireWaiver" => Some(Self::RetireWaiver),
            _ => None,
        }
    }
}

/// M4 — §4.1 types `params` as an **object**, and SH-40 reserves
/// present-and-null for four named fields, `params` not among them. An omitted
/// `params` therefore decodes to `{}` (the `default`), and an **explicit
/// `null`** is accepted as `{}` too: `null` is not an authored params map, so
/// the stored record and its `RuleView` carry `{}` rather than a `null` the
/// contract's type forbids.
fn empty_params() -> Value {
    Value::Object(serde_json::Map::new())
}

/// The `params` decoder behind M4: absent ⇒ `empty_params()` (the `default`),
/// explicit `null` ⇒ `{}`, anything else is passed through so the record's
/// per-kind schema check can refuse it with `400 validation_error` (SH-39).
fn params_or_empty<'de, D>(deserializer: D) -> Result<Value, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    Ok(match value {
        Value::Null => empty_params(),
        other => other,
    })
}

/// `declareRule`'s args (§5.2). `caller` and `authorship` are required and
/// typed outside the `Option`/`default` path, so an absent/wrongly-typed one is
/// `400 invalid_envelope` (SH-37). `appliesTo`, `params` and `severity` are
/// decoded as raw values so their failures are the record's
/// `400 validation_error` (SH-39), not a transport code.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DeclareRuleArgs {
    pub caller: String,
    #[serde(rename = "wikiId")]
    pub wiki_id: String,
    #[serde(rename = "ruleKey")]
    pub rule_key: String,
    #[serde(rename = "appliesTo", default)]
    pub applies_to: Value,
    pub kind: String,
    #[serde(default = "empty_params", deserialize_with = "params_or_empty")]
    pub params: Value,
    #[serde(default)]
    pub severity: Option<String>,
    pub authorship: OverrideAuthorship,
}

/// `retireRule`'s args (§5.4).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RetireRuleArgs {
    pub caller: String,
    #[serde(rename = "wikiId")]
    pub wiki_id: String,
    pub authorship: OverrideAuthorship,
}

/// `declareWaiver`'s args (§5.6).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DeclareWaiverArgs {
    pub caller: String,
    #[serde(rename = "wikiId")]
    pub wiki_id: String,
    #[serde(rename = "ruleKey")]
    pub rule_key: String,
    #[serde(default)]
    pub subject: Value,
    pub reason: String,
    pub authorship: OverrideAuthorship,
}

/// `retireWaiver`'s args (§5.6). The identity rides in the args (the A2 rule:
/// a subject is a two-arm value and is never encoded into a path segment).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RetireWaiverArgs {
    pub caller: String,
    #[serde(rename = "wikiId")]
    pub wiki_id: String,
    #[serde(rename = "ruleKey")]
    pub rule_key: String,
    #[serde(default)]
    pub subject: Value,
    pub authorship: OverrideAuthorship,
}

/// The typed per-method request-args surface.
#[derive(Debug, Clone, PartialEq)]
pub enum ShouldRequestArgs {
    DeclareRule(DeclareRuleArgs),
    RetireRule(RetireRuleArgs),
    DeclareWaiver(DeclareWaiverArgs),
    RetireWaiver(RetireWaiverArgs),
}

/// Decode a rule/waiver request envelope → `(method, args)`.
///
/// `schemaVersion`/`idFormat` and the unknown-method outcome are the shared
/// closed transport codes; every `args` serde failure (absent `caller`, absent
/// or wrongly-typed `authorship`, a non-object `args`) is `InvalidEnvelope`
/// ⇒ `400 invalid_envelope`.
pub fn decode_should_request(
    env: &Envelope,
) -> Result<(ShouldMethod, ShouldRequestArgs), DecodeError> {
    if env.schema_version != CURRENT_SCHEMA_VERSION {
        return Err(DecodeError::UnsupportedSchemaVersion(env.schema_version));
    }
    if env.id_format != ID_FORMAT_OPAQUE_STRING_V1 {
        return Err(DecodeError::UnknownIdFormat(env.id_format.clone()));
    }
    let payload = env.payload.as_object().ok_or_else(|| {
        DecodeError::InvalidEnvelope(
            "should-have request payload must be a JSON object".to_string(),
        )
    })?;
    let method_str = payload
        .get("method")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            DecodeError::InvalidEnvelope(
                "should-have request missing string \"method\"".to_string(),
            )
        })?;
    let method = ShouldMethod::from_str_token(method_str)
        .ok_or_else(|| DecodeError::UnknownMethod(method_str.to_string()))?;
    let args = payload.get("args").ok_or_else(|| {
        DecodeError::InvalidEnvelope("should-have request missing \"args\"".to_string())
    })?;
    let invalid = |e: serde_json::Error| DecodeError::InvalidEnvelope(e.to_string());
    let args = match method {
        ShouldMethod::DeclareRule => {
            ShouldRequestArgs::DeclareRule(serde_json::from_value(args.clone()).map_err(invalid)?)
        }
        ShouldMethod::RetireRule => {
            ShouldRequestArgs::RetireRule(serde_json::from_value(args.clone()).map_err(invalid)?)
        }
        ShouldMethod::DeclareWaiver => {
            ShouldRequestArgs::DeclareWaiver(serde_json::from_value(args.clone()).map_err(invalid)?)
        }
        ShouldMethod::RetireWaiver => {
            ShouldRequestArgs::RetireWaiver(serde_json::from_value(args.clone()).map_err(invalid)?)
        }
    };
    Ok((method, args))
}

/// The **applied** envelope: the token-carrying mutating shape (§5.1's F2
/// write shape; `resultVersion: 2`, a present decimal `commitToken`).
pub fn encode_should_applied(method: ShouldMethod, result: Value, token: u64) -> Envelope {
    Envelope::with_payload(serde_json::json!({
        "method": method.method_str(),
        "resultVersion": RESULT_VERSION_TOKENED,
        "result": result,
        "commitToken": token.to_string(),
    }))
}

/// The **no-op** envelope (SH-34/SH-35/SH-43): the read-only shape plus
/// `applied:false`; no `resultVersion`, no `commitToken`.
pub fn encode_should_noop(method: ShouldMethod, result: Value) -> Envelope {
    Envelope::with_payload(serde_json::json!({
        "method": method.method_str(),
        "result": result,
        "applied": false,
    }))
}

/// A refusal that originates in the engine: the canonical `{code, message}` at
/// `payload.error` in the F2 envelope (E1-6), the documents/facts/ontology
/// convention.
pub fn encode_should_error(method: ShouldMethod, code: &str, message: &str) -> Envelope {
    Envelope::with_payload(serde_json::json!({
        "method": method.method_str(),
        "error": {
            "code": code,
            "message": message,
        },
    }))
}

/// Render a record or page as the wire `result` body.
pub fn should_result_value<T: serde::Serialize>(body: &T) -> Value {
    serde_json::to_value(body).expect("a should-have wire body serializes")
}

/// Map a store outcome to `(status, envelope)` for the two refusals the record
/// layer produces without a `StoreError` variant (409 `conflict` and 404
/// `not_found`, SH-34/SH-38).
pub fn should_refusal<T>(
    method: ShouldMethod,
    outcome: &ShouldWriteOutcome<T>,
) -> Option<(u16, Envelope)> {
    match outcome {
        ShouldWriteOutcome::Conflict { message } => {
            Some((409, encode_should_error(method, "conflict", message)))
        }
        ShouldWriteOutcome::NotFound { message } => {
            Some((404, encode_should_error(method, "not_found", message)))
        }
        _ => None,
    }
}
