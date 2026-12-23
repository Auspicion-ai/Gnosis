//! `WIKI-COMPILATION-SETTINGS` — the wiki settings wire family.
//!
//! Contract: `docs/specs/wiki-compilation-settings-review.md` §5 (`W-1`…`W-8`)
//! with errata E2. A **separate family** from `CrudMethod`/`OverrideMethod`/
//! `OntologyMethod`/`ShouldMethod`: no `CrudMethod` variant is added and
//! `ENGINE_ENDPOINTS` stays **11**, the §11 code table **24**, `StoreError`
//! **24** and the `/changes` `kind` set **21**.
//!
//! The family carries the two mutating method tokens only —
//! `declareWikiSetting`, `retireWikiSetting`. The list route is a plain-JSON
//! GET with no envelope. An **engine** refusal is `payload.error = {code,
//! message}` inside the F2 envelope; a **transport** refusal is rendered
//! top-level by the bin's shared decode renderer.

use serde::Deserialize;
use serde_json::Value;

use crate::wire::crud::RESULT_VERSION_TOKENED;
use crate::wire::decode::DecodeError;
use crate::wire::envelope::{Envelope, CURRENT_SCHEMA_VERSION, ID_FORMAT_OPAQUE_STRING_V1};
use crate::wire::graph::OverrideAuthorship;

/// The two mutating method tokens (`W-2`/`W-8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingsMethod {
    Declare,
    Retire,
}

impl SettingsMethod {
    pub fn method_str(&self) -> &'static str {
        match self {
            Self::Declare => "declareWikiSetting",
            Self::Retire => "retireWikiSetting",
        }
    }

    /// Reverse lookup; an unknown token is the closed `UnknownMethod` decode
    /// outcome (transport 422, `W-3`).
    pub fn from_str_token(token: &str) -> Option<Self> {
        match token {
            "declareWikiSetting" => Some(Self::Declare),
            "retireWikiSetting" => Some(Self::Retire),
            _ => None,
        }
    }
}

/// The declare's **closed** args (`W-2`, `E2-5`). `schemaVersion` is decoded as
/// a raw value so a **present** out-of-range one is the record's
/// `400 validation_error` (`WCS-3` row 3) while an **absent** one fails the
/// decode and is the transport's bare `400 invalid_envelope` (`E2-2`).
/// `settings` is decoded as a raw value (defaulting to `null`) so an absent or
/// ill-typed member is the record's own refusal (`WCS-3` row 4), never a
/// transport code — and never a `{}` substitution (`INV-6`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DeclareWikiSettingArgs {
    pub caller: String,
    #[serde(rename = "wikiId")]
    pub wiki_id: String,
    #[serde(rename = "settingKey")]
    pub setting_key: String,
    #[serde(rename = "schemaId")]
    pub schema_id: String,
    #[serde(rename = "schemaVersion")]
    pub schema_version: Value,
    #[serde(default)]
    pub settings: Value,
    pub authorship: OverrideAuthorship,
}

/// The retire's **closed** args (`W-8`/`N-4`): `caller`, `wikiId`,
/// `authorship` — the key is the path segment and is authoritative there.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RetireWikiSettingArgs {
    pub caller: String,
    #[serde(rename = "wikiId")]
    pub wiki_id: String,
    pub authorship: OverrideAuthorship,
}

/// The typed per-method request-args surface.
#[derive(Debug, Clone, PartialEq)]
pub enum SettingsRequestArgs {
    Declare(DeclareWikiSettingArgs),
    Retire(RetireWikiSettingArgs),
}

/// `W-2`/`E2-5` — the declare's closed member set.
pub const DECLARE_SETTING_ARGS: [&str; 7] = [
    "authorship",
    "caller",
    "schemaId",
    "schemaVersion",
    "settingKey",
    "settings",
    "wikiId",
];

/// `W-8`/`N-4` — the retire's closed member set.
pub const RETIRE_SETTING_ARGS: [&str; 3] = ["authorship", "caller", "wikiId"];

/// The closed-args boundary (`W-8`/`N-4`, `E2-5`): the first member beyond the
/// allowed set, or `None`. Used at the engine layer (not the decoder) so the
/// refusal is `400 validation_error` **naming the offending member** at
/// `payload.error`, not a transport `invalid_envelope`.
pub fn closed_args_violation(args: &Value, allowed: &[&str]) -> Option<String> {
    let object = args.as_object()?;
    object
        .keys()
        .find(|key| !allowed.contains(&key.as_str()))
        .cloned()
}

/// Decode a settings request envelope → `(method, args)`.
///
/// `schemaVersion`/`idFormat` and the unknown-method outcome are the shared
/// closed transport codes; every `args` serde failure (absent `caller`, absent
/// or wrongly-typed `authorship`, absent `schemaVersion`, a non-object `args`)
/// is `InvalidEnvelope` ⇒ `400 invalid_envelope`.
pub fn decode_settings_request(
    env: &Envelope,
) -> Result<(SettingsMethod, SettingsRequestArgs), DecodeError> {
    if env.schema_version != CURRENT_SCHEMA_VERSION {
        return Err(DecodeError::UnsupportedSchemaVersion(env.schema_version));
    }
    if env.id_format != ID_FORMAT_OPAQUE_STRING_V1 {
        return Err(DecodeError::UnknownIdFormat(env.id_format.clone()));
    }
    let payload = env.payload.as_object().ok_or_else(|| {
        DecodeError::InvalidEnvelope("settings request payload must be a JSON object".to_string())
    })?;
    let method_str = payload
        .get("method")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            DecodeError::InvalidEnvelope("settings request missing string \"method\"".to_string())
        })?;
    let method = SettingsMethod::from_str_token(method_str)
        .ok_or_else(|| DecodeError::UnknownMethod(method_str.to_string()))?;
    let args = payload.get("args").ok_or_else(|| {
        DecodeError::InvalidEnvelope("settings request missing \"args\"".to_string())
    })?;
    let invalid = |e: serde_json::Error| DecodeError::InvalidEnvelope(e.to_string());
    let args = match method {
        SettingsMethod::Declare => {
            SettingsRequestArgs::Declare(serde_json::from_value(args.clone()).map_err(invalid)?)
        }
        SettingsMethod::Retire => {
            SettingsRequestArgs::Retire(serde_json::from_value(args.clone()).map_err(invalid)?)
        }
    };
    Ok((method, args))
}

/// The **applied** envelope: the token-carrying mutating shape (`resultVersion:
/// 2`, a present decimal `commitToken`).
pub fn encode_settings_applied(method: SettingsMethod, result: Value, token: u64) -> Envelope {
    Envelope::with_payload(serde_json::json!({
        "method": method.method_str(),
        "resultVersion": RESULT_VERSION_TOKENED,
        "result": result,
        "commitToken": token.to_string(),
    }))
}

/// The **no-op** envelope (`W-4`): the read-only shape plus `applied:false`; no
/// `resultVersion`, no `commitToken`.
pub fn encode_settings_noop(method: SettingsMethod, result: Value) -> Envelope {
    Envelope::with_payload(serde_json::json!({
        "method": method.method_str(),
        "result": result,
        "applied": false,
    }))
}

/// An engine-originated refusal: the canonical `{code, message}` at
/// `payload.error` in the F2 envelope (`W-3`).
pub fn encode_settings_error(method: SettingsMethod, code: &str, message: &str) -> Envelope {
    Envelope::with_payload(serde_json::json!({
        "method": method.method_str(),
        "error": {
            "code": code,
            "message": message,
        },
    }))
}

/// Render a record or page as the wire body.
pub fn settings_result_value<T: serde::Serialize>(body: &T) -> Value {
    serde_json::to_value(body).expect("a settings wire body serializes")
}
