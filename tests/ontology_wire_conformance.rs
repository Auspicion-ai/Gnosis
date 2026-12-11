//! O2 — the ontology declaration wire family (`POST /ontology/types`).
//!
//! Derived from `docs/specs/ontology-surface-spec.md` §3.1 row 24, §3.2
//! (camelCase, `caller` required), §3.4 (content-addressed idempotency and the
//! two envelope shapes) and §3.5 (the validation matrix). This target asserts
//! the **wire envelopes/tokens**; `tests/ontology_surface_conformance.rs`
//! asserts the registry semantics.
//!
//! The applied branch is the token-carrying mutating shape
//! `{method, resultVersion:2, result, commitToken:"<decimal>"}`; the identical
//! redeclaration is the read-only V16 shape `{method, result, applied:false}`
//! with **no** `resultVersion` and **no** `commitToken`. The token is the write's
//! commit bookmark, not a `/changes` cursor (§3.4).

use gnosis::ontology::OntologyEntity;
use gnosis::relate::OntologyDeclareOutcome;
use gnosis::wire::decode::DecodeError;
use gnosis::wire::envelope::Envelope;
use gnosis::wire::ontology::{
    decode_ontology_request, encode_ontology_applied, encode_ontology_error, encode_ontology_noop,
    ontology_result_value, OntologyMethod, OntologyRequestArgs,
};
use gnosis::{Store, StoreError};

fn envelope(method: &str, args: serde_json::Value) -> String {
    serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": { "method": method, "args": args }
    })
    .to_string()
}

fn valid_body(entity: &str, name: &str) -> String {
    envelope(
        "declareOntologyType",
        serde_json::json!({ "caller": "shell:user:alice", "entity": entity, "name": name }),
    )
}

/// The request family: a valid camelCase args object decodes; an absent
/// `caller` is `invalid_envelope` (the required-presence rule); an unknown
/// method is the closed `UnknownMethod`; a wrong schema is the closed decode
/// error. No new transport code (§3.2).
#[test]
fn ontology_request_decode_matrix() {
    let env = Envelope::from_json(&valid_body("node", "Person")).expect("a valid envelope parses");
    let (method, args) = decode_ontology_request(&env).expect("a valid request decodes");
    assert_eq!(method, OntologyMethod::DeclareOntologyType);
    assert_eq!(method.method_str(), "declareOntologyType");
    match args {
        OntologyRequestArgs::DeclareOntologyType { entity, name } => {
            assert_eq!(entity, "node");
            assert_eq!(name, "Person");
        }
    }

    // Absent caller ⇒ invalid_envelope (a required decode field, not a default).
    let no_caller = envelope(
        "declareOntologyType",
        serde_json::json!({ "entity": "node", "name": "Person" }),
    );
    let env = Envelope::from_json(&no_caller).expect("the envelope parses");
    assert!(matches!(
        decode_ontology_request(&env),
        Err(DecodeError::InvalidEnvelope(_))
    ));

    // Malformed envelope (missing args) ⇒ invalid_envelope.
    let no_args = serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": { "method": "declareOntologyType" }
    })
    .to_string();
    let env = Envelope::from_json(&no_args).expect("the envelope parses");
    assert!(matches!(
        decode_ontology_request(&env),
        Err(DecodeError::InvalidEnvelope(_))
    ));

    // Unknown method ⇒ the closed decode error (transport 422), no new code.
    let unknown = envelope("declareSomething", serde_json::json!({ "caller": "c" }));
    let env = Envelope::from_json(&unknown).expect("the envelope parses");
    assert!(matches!(
        decode_ontology_request(&env),
        Err(DecodeError::UnknownMethod(_))
    ));

    // Wrong schemaVersion ⇒ the closed unsupported-schema outcome.
    let wrong_schema = serde_json::json!({
        "schemaVersion": 2,
        "idFormat": "opaque-string-v1",
        "payload": { "method": "declareOntologyType", "args": {
            "caller": "c", "entity": "node", "name": "Person"
        }}
    })
    .to_string();
    let env = Envelope::from_json(&wrong_schema).expect("the envelope parses");
    assert!(matches!(
        decode_ontology_request(&env),
        Err(DecodeError::UnsupportedSchemaVersion(2))
    ));
}

/// The applied envelope: `resultVersion == 2`, a **present decimal** token that
/// is the operation's own commit bookmark, and the declaration in `result`. A
/// second declaration's token advances (§3.4).
#[test]
fn applied_declaration_carries_a_decimal_advancing_token() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    let first = store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("the first declaration lands");
    let (first_decl, first_token) = match first {
        OntologyDeclareOutcome::Applied { declaration, token } => (declaration, token),
        other => panic!("expected an applied declaration, got {other:?}"),
    };
    let env = encode_ontology_applied(
        OntologyMethod::DeclareOntologyType,
        ontology_result_value(&first_decl),
        first_token,
    );
    let payload = env.payload.as_object().expect("payload object");
    assert_eq!(
        payload.get("method").and_then(|v| v.as_str()),
        Some("declareOntologyType")
    );
    assert_eq!(
        payload.get("resultVersion").and_then(|v| v.as_u64()),
        Some(2),
        "§3.4: the applied shape carries resultVersion 2"
    );
    let token = payload
        .get("commitToken")
        .and_then(|v| v.as_str())
        .expect("§3.4: the applied shape carries a present commitToken");
    assert!(
        !token.is_empty() && token.chars().all(|c| c.is_ascii_digit()),
        "§3.4/§3.2: the token is a decimal u64 string, got {token:?}"
    );
    assert_eq!(token, first_token.to_string());
    assert_eq!(
        payload
            .get("result")
            .and_then(|r| r.get("name"))
            .and_then(|v| v.as_str()),
        Some("Person"),
        "the declaration rides in result"
    );

    let second = store
        .declare_ontology_type(OntologyEntity::Node, "Company")
        .expect("the second declaration lands");
    let second_token = match second {
        OntologyDeclareOutcome::Applied { token, .. } => token,
        other => panic!("expected an applied declaration, got {other:?}"),
    };
    assert!(
        second_token > first_token,
        "§3.4: the commit bookmark advances across writes ({first_token} -> {second_token})"
    );
}

/// The no-op envelope: the read-only V16 shape plus `applied:false`; it carries
/// **no** `resultVersion` and **no** `commitToken`, and the store's version and
/// log are unmoved (§3.4).
#[test]
fn identical_redeclaration_envelope_is_the_read_only_shape() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    let first = store
        .declare_ontology_type(OntologyEntity::Relationship, "Employment")
        .expect("the first declaration lands");
    assert!(matches!(first, OntologyDeclareOutcome::Applied { .. }));
    let version_after_first = store.ontology_registry().version;

    let repeat = store
        .declare_ontology_type(OntologyEntity::Relationship, "Employment")
        .expect("the identical redeclaration is a no-op");
    let declaration = match repeat {
        OntologyDeclareOutcome::Unchanged { declaration } => declaration,
        other => panic!("expected the unchanged branch, got {other:?}"),
    };
    let env = encode_ontology_noop(
        OntologyMethod::DeclareOntologyType,
        ontology_result_value(&declaration),
    );
    let payload = env.payload.as_object().expect("payload object");
    assert!(
        !payload.contains_key("resultVersion"),
        "§3.4: a no-op is a read, not a mutation — no resultVersion"
    );
    assert!(
        !payload.contains_key("commitToken"),
        "§3.4: a no-op commits nothing — no commitToken"
    );
    assert_eq!(
        payload.get("applied").and_then(|v| v.as_bool()),
        Some(false),
        "§3.4: the no-op branch answers applied:false"
    );
    assert_eq!(
        payload
            .get("result")
            .and_then(|r| r.get("name"))
            .and_then(|v| v.as_str()),
        Some("Employment")
    );
    assert_eq!(
        store.ontology_registry().version,
        version_after_first,
        "§3.4: the no-op does not bump the version"
    );
    assert_eq!(store.ontology_registry().versions.len(), 1);
}

/// A refusal renders the family's `{method, error:{code,message}}` envelope with
/// the landed §11 code — a different definition is `conflict`, a reserved name is
/// `validation_error` (§3.5/§3.6: no new code).
#[test]
fn refusals_render_the_landed_error_codes() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    store
        .seed_ontology_type_for_test(OntologyEntity::Node, "Person", "planted-hash")
        .expect("the test seed lands");
    let conflict = store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect_err("a redefine is refused");
    let env = encode_ontology_error(OntologyMethod::DeclareOntologyType, conflict);
    let payload = env.payload.as_object().expect("payload object");
    assert_eq!(
        payload.get("method").and_then(|v| v.as_str()),
        Some("declareOntologyType")
    );
    assert_eq!(
        payload
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(|v| v.as_str()),
        Some("conflict"),
        "§3.5/§3.6: a same-key/different-content repeat is the landed 409 conflict"
    );

    let reserved = store
        .declare_ontology_type(OntologyEntity::Node, "Content")
        .expect_err("a built-in kind token is reserved");
    assert!(matches!(reserved, StoreError::ValidationError(_)));
    let env = encode_ontology_error(OntologyMethod::DeclareOntologyType, reserved);
    let payload = env.payload.as_object().expect("payload object");
    assert_eq!(
        payload
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(|v| v.as_str()),
        Some("validation_error"),
        "§3.5: a reserved name is 400 validation_error"
    );
}

/// The decode + applied + no-op shapes use **exactly** the documented key sets
/// (no stray token, no nested version key inside the declaration).
#[test]
fn ontology_envelope_key_sets_are_exact() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    let outcome = store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("the declaration lands");
    let (declaration, token) = match outcome {
        OntologyDeclareOutcome::Applied { declaration, token } => (declaration, token),
        other => panic!("expected an applied declaration, got {other:?}"),
    };
    let applied = encode_ontology_applied(
        OntologyMethod::DeclareOntologyType,
        ontology_result_value(&declaration),
        token,
    );
    let mut applied_keys: Vec<&str> = applied
        .payload
        .as_object()
        .expect("payload object")
        .keys()
        .map(String::as_str)
        .collect();
    applied_keys.sort();
    assert_eq!(
        applied_keys,
        vec!["commitToken", "method", "result", "resultVersion"],
        "§3.4 note 1a: the applied payload is exactly the four keys"
    );
    let result = applied
        .payload
        .get("result")
        .and_then(|v| v.as_object())
        .unwrap();
    assert!(!result.contains_key("resultVersion"));
    assert!(!result.contains_key("commitToken"));
    assert_eq!(
        result.get("entity").and_then(|v| v.as_str()),
        Some("node"),
        "§3.2: the declaration body is camelCase with the lower-case entity token"
    );
    assert!(result.contains_key("contentHash"));

    let noop = encode_ontology_noop(
        OntologyMethod::DeclareOntologyType,
        ontology_result_value(&declaration),
    );
    let mut noop_keys: Vec<&str> = noop
        .payload
        .as_object()
        .expect("payload object")
        .keys()
        .map(String::as_str)
        .collect();
    noop_keys.sort();
    assert_eq!(
        noop_keys,
        vec!["applied", "method", "result"],
        "§3.4: the no-op payload is the read-only shape plus applied:false"
    );
}
