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
        OntologyRequestArgs::DeclareOntologyType {
            entity,
            name,
            wiki_id: _,
        } => {
            assert_eq!(entity, "node");
            assert_eq!(name, "Person");
        }
        other => panic!("expected the type args, got {other:?}"),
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
    store
        .create_wiki_sync_for_test("W")
        .expect("the fixture wiki");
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
    store
        .create_wiki_sync_for_test("W")
        .expect("the fixture wiki");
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
        .create_wiki_sync_for_test("W")
        .expect("the fixture wiki");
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
    store
        .create_wiki_sync_for_test("W")
        .expect("the fixture wiki");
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

// ---------------------------------------------------------------------------
// O3 — property + instance wire family
// ---------------------------------------------------------------------------

fn property_body(args: serde_json::Value) -> String {
    envelope("declareOntologyProperty", args)
}

fn instance_body(args: serde_json::Value) -> String {
    envelope("assignOntologyInstance", args)
}

/// The O3 methods join the family's closed discriminator; the two existing
/// tokens are unmoved.
#[test]
fn ontology_method_tokens_are_closed() {
    assert_eq!(
        OntologyMethod::DeclareOntologyType.method_str(),
        "declareOntologyType"
    );
    assert_eq!(
        OntologyMethod::DeclareOntologyProperty.method_str(),
        "declareOntologyProperty"
    );
    assert_eq!(
        OntologyMethod::DeclareOntologyConstraint.method_str(),
        "declareOntologyConstraint"
    );
    assert_eq!(
        OntologyMethod::AssignOntologyInstance.method_str(),
        "assignOntologyInstance"
    );
    for method in [
        OntologyMethod::DeclareOntologyType,
        OntologyMethod::DeclareOntologyProperty,
        OntologyMethod::DeclareOntologyConstraint,
        OntologyMethod::AssignOntologyInstance,
    ] {
        assert_eq!(
            OntologyMethod::from_str_token(method.method_str()),
            Some(method)
        );
    }
    assert_eq!(OntologyMethod::from_str_token("declareSomething"), None);
}

/// §4.2 — the property args decode; `required` defaults false; a `null` default
/// is "no default"; an absent caller is `invalid_envelope`.
#[test]
fn ontology_property_request_decode_matrix() {
    let env = Envelope::from_json(&property_body(serde_json::json!({
        "caller": "shell:user:alice",
        "entity": "node",
        "type": "Person",
        "name": "email",
        "valueType": "string",
        "default": null
    })))
    .expect("the envelope parses");
    let (method, args) = decode_ontology_request(&env).expect("the request decodes");
    assert_eq!(method, OntologyMethod::DeclareOntologyProperty);
    match args {
        OntologyRequestArgs::DeclareOntologyProperty {
            entity,
            wiki_id: _,
            type_name,
            name,
            value_type,
            required,
            default,
        } => {
            assert_eq!(entity, "node");
            assert_eq!(type_name, "Person");
            assert_eq!(name, "email");
            assert_eq!(value_type, "string");
            assert!(!required, "§4.2: required defaults to false");
            assert_eq!(default, None);
        }
        other => panic!("expected the property args, got {other:?}"),
    }

    let no_caller = property_body(serde_json::json!({
        "entity": "node", "type": "Person", "name": "email", "valueType": "string"
    }));
    let env = Envelope::from_json(&no_caller).expect("the envelope parses");
    assert!(matches!(
        decode_ontology_request(&env),
        Err(DecodeError::InvalidEnvelope(_))
    ));
}

/// §3.1/§4.4 — the instance args decode both identity shapes (node and the
/// six-term edgeKey), and a missing caller is `invalid_envelope`.
#[test]
fn ontology_instance_request_decode_matrix() {
    let env = Envelope::from_json(&instance_body(serde_json::json!({
        "caller": "shell:user:alice",
        "entity": "node",
        "type": "Person",
        "documentId": "doc-1",
        "nodeId": "n1",
        "properties": { "email": "a@b" }
    })))
    .expect("the envelope parses");
    let (method, args) = decode_ontology_request(&env).expect("the request decodes");
    assert_eq!(method, OntologyMethod::AssignOntologyInstance);
    match args {
        OntologyRequestArgs::AssignOntologyInstance {
            entity,
            type_name,
            document_id,
            node_id,
            edge_key,
            properties,
        } => {
            assert_eq!(entity, "node");
            assert_eq!(type_name, "Person");
            assert_eq!(document_id.as_deref(), Some("doc-1"));
            assert_eq!(node_id.as_deref(), Some("n1"));
            assert!(edge_key.is_none());
            assert_eq!(properties["email"], "a@b");
        }
        other => panic!("expected the instance args, got {other:?}"),
    }

    let expected_edge_key = serde_json::json!(["d1", "n1", "d2", "n2", "Link", null]);
    let env = Envelope::from_json(&instance_body(serde_json::json!({
        "caller": "c",
        "entity": "relationship",
        "type": "Employment",
        "edgeKey": expected_edge_key.clone(),
        "properties": {}
    })))
    .expect("the envelope parses");
    let (_, args) = decode_ontology_request(&env).expect("the edge request decodes");
    match args {
        OntologyRequestArgs::AssignOntologyInstance { edge_key, .. } => {
            assert_eq!(edge_key, Some(expected_edge_key))
        }
        other => panic!("expected the instance args, got {other:?}"),
    }
}

/// A property declaration carries the token-carrying applied shape; an identical
/// redeclaration carries the read-only no-op shape (no token, no version bump).
#[test]
fn property_declaration_envelopes_match_the_two_shapes() {
    use gnosis::ontology::{OntologyEntity, OntologyValueType};
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    store
        .create_wiki_sync_for_test("W")
        .expect("the fixture wiki");
    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("type");
    let first = store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("the property lands");
    let (declaration, token) = match first {
        gnosis::relate::OntologyPropertyDeclareOutcome::Applied { declaration, token } => {
            (declaration, token)
        }
        other => panic!("expected an applied property, got {other:?}"),
    };
    let env = encode_ontology_applied(
        OntologyMethod::DeclareOntologyProperty,
        ontology_result_value(&declaration),
        token,
    );
    let payload = env.payload.as_object().expect("payload object");
    assert_eq!(payload["resultVersion"], 2);
    assert_eq!(payload["commitToken"], token.to_string());
    assert_eq!(payload["method"], "declareOntologyProperty");
    assert_eq!(payload["result"]["valueType"], "string");

    let repeat = store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("the identical redeclaration is a no-op");
    let declaration = match repeat {
        gnosis::relate::OntologyPropertyDeclareOutcome::Unchanged { declaration } => declaration,
        other => panic!("expected the unchanged property, got {other:?}"),
    };
    let env = encode_ontology_noop(
        OntologyMethod::DeclareOntologyProperty,
        ontology_result_value(&declaration),
    );
    let payload = env.payload.as_object().expect("payload object");
    assert!(!payload.contains_key("commitToken"));
    assert!(!payload.contains_key("resultVersion"));
    assert_eq!(payload["applied"], false);
}

/// Each successful instance write is its own commit with its own advancing
/// token; a refusal renders the `validation_error` envelope with **no** token.
#[test]
fn instance_writes_carry_their_own_advancing_token() {
    use gnosis::ontology::{OntologyEntity, OntologyIdentity, OntologyValueType};
    use gnosis::relate::RelateStore;
    use gnosis::{EdgeKind, Graph, Node, NodeId};

    let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
    let wiki = store.create_wiki("W").unwrap().wiki_id;
    let doc = store
        .create_document(&wiki, "T", &[], None)
        .unwrap()
        .document_id;
    let node = Node {
        document_id: doc.clone(),
        node_id: NodeId("n1".into()),
        kind: gnosis::NodeKind::Content,
        value: Some("v".into()),
        fact_key: None,
        target: None,
    };
    let graph = Graph {
        nodes: vec![node],
        edges: vec![
            gnosis::Edge {
                source: (doc.clone(), NodeId("ROOT".into())),
                target: (doc.clone(), NodeId("n1".into())),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            gnosis::Edge {
                source: (doc.clone(), NodeId("n1".into())),
                target: (doc.clone(), NodeId("END".into())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    };
    let current = store.get_document(&doc).unwrap().unwrap();
    store
        .update_document(&doc, &graph, &[], current.revision)
        .unwrap();
    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .unwrap();
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .unwrap();
    let identity = OntologyIdentity::Node {
        document_id: doc.0.clone(),
        node_id: "n1".into(),
    };
    let mut supplied = std::collections::BTreeMap::new();
    supplied.insert("email".to_string(), serde_json::json!("a@b"));
    let first = store
        .assign_ontology_instance(OntologyEntity::Node, "Person", &identity, &supplied)
        .unwrap();
    let second = store
        .assign_ontology_instance(OntologyEntity::Node, "Person", &identity, &supplied)
        .unwrap();
    assert!(
        second.token > first.token,
        "§3.4: each instance write is its own commit ({} -> {})",
        first.token,
        second.token
    );
    assert_eq!(
        first.instance, second.instance,
        "an at-least-once identical write is a fresh commit, never a no-op"
    );

    // A refusal: no token, no write.
    let mut bad = std::collections::BTreeMap::new();
    bad.insert("undeclared".to_string(), serde_json::json!("x"));
    let err = store
        .assign_ontology_instance(OntologyEntity::Node, "Person", &identity, &bad)
        .expect_err("an undeclared property is refused");
    let err = match err {
        gnosis::relate::SpikeError::Store(e) => e,
        other => panic!("expected a validation error, got {other:?}"),
    };
    let env = encode_ontology_error(OntologyMethod::AssignOntologyInstance, err);
    let payload = env.payload.as_object().expect("payload object");
    assert!(
        !payload.contains_key("commitToken"),
        "a refusal carries no token"
    );
    assert_eq!(payload["error"]["code"], "validation_error");
}

/// A malformed `edgeKey` is a `validation_error` at the route level, not an
/// engine error; the parser itself is unit-checked here.
#[test]
fn malformed_edge_key_is_a_validation_error() {
    let good = serde_json::json!(["d1", "n1", "d2", "n2", "Link", null]);
    assert!(gnosis::ontology::parse_edge_key_wire(&good).is_ok());
    for bad in [
        serde_json::json!(["d1", "n1"]),
        serde_json::json!(["d1", "n1", "d2", "n2", "NotAKind", null]),
        serde_json::json!([1, 2, 3, 4, "Link", null]),
    ] {
        assert!(
            gnosis::ontology::parse_edge_key_wire(&bad).is_err(),
            "a malformed edgeKey is refused: {bad}"
        );
    }
}

// ---------------------------------------------------------------------------
// O4 — constraint wire family
// ---------------------------------------------------------------------------

fn constraint_body(args: serde_json::Value) -> String {
    envelope("declareOntologyConstraint", args)
}

fn declare_person_email(store: &Store) {
    use gnosis::ontology::{OntologyEntity, OntologyValueType};
    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("type");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("property");
}

/// §5.1/§5.3 — the constraint args decode; the kind is a string so an unknown
/// token is a store-side `validation_error`, and an absent `caller` is
/// `invalid_envelope`.
#[test]
fn ontology_constraint_request_decode_matrix() {
    let env = Envelope::from_json(&constraint_body(serde_json::json!({
        "caller": "shell:user:alice",
        "entity": "node",
        "type": "Person",
        "property": "email",
        "kind": "unique"
    })))
    .expect("the envelope parses");
    let (method, args) = decode_ontology_request(&env).expect("the request decodes");
    assert_eq!(method, OntologyMethod::DeclareOntologyConstraint);
    assert_eq!(method.method_str(), "declareOntologyConstraint");
    match args {
        OntologyRequestArgs::DeclareOntologyConstraint {
            entity,
            wiki_id: _,
            type_name,
            property,
            kind,
        } => {
            assert_eq!(entity, "node");
            assert_eq!(type_name, "Person");
            assert_eq!(property, "email");
            assert_eq!(kind, "unique");
        }
        other => panic!("expected the constraint args, got {other:?}"),
    }

    let no_caller = constraint_body(serde_json::json!({
        "entity": "node", "type": "Person", "property": "email", "kind": "unique"
    }));
    let env = Envelope::from_json(&no_caller).expect("the envelope parses");
    assert!(matches!(
        decode_ontology_request(&env),
        Err(DecodeError::InvalidEnvelope(_))
    ));
}

/// A constraint declaration carries the token-carrying applied shape; an
/// identical redeclaration carries the read-only no-op shape with no token and
/// no version bump (§3.4/§5.4).
#[test]
fn constraint_declaration_envelopes_match_the_two_shapes() {
    use gnosis::ontology::{OntologyConstraintKind, OntologyEntity};
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    store
        .create_wiki_sync_for_test("W")
        .expect("the fixture wiki");
    declare_person_email(&store);
    let first = store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the constraint lands");
    let (declaration, token) = match first {
        gnosis::relate::OntologyConstraintDeclareOutcome::Applied { declaration, token } => {
            (declaration, token)
        }
        other => panic!("expected an applied constraint, got {other:?}"),
    };
    let env = encode_ontology_applied(
        OntologyMethod::DeclareOntologyConstraint,
        ontology_result_value(&declaration),
        token,
    );
    let payload = env.payload.as_object().expect("payload object");
    assert_eq!(payload["method"], "declareOntologyConstraint");
    assert_eq!(payload["resultVersion"], 2);
    assert_eq!(payload["commitToken"], token.to_string());
    assert_eq!(payload["result"]["kind"], "unique");
    assert_eq!(
        payload["result"]["name"],
        "ont_node_wiki_0_Person_email_unique"
    );

    let version = store.ontology_registry().version;
    let repeat = store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the identical redeclaration is a no-op");
    let declaration = match repeat {
        gnosis::relate::OntologyConstraintDeclareOutcome::Unchanged { declaration } => declaration,
        other => panic!("expected the unchanged constraint, got {other:?}"),
    };
    let env = encode_ontology_noop(
        OntologyMethod::DeclareOntologyConstraint,
        ontology_result_value(&declaration),
    );
    let payload = env.payload.as_object().expect("payload object");
    assert!(!payload.contains_key("commitToken"));
    assert!(!payload.contains_key("resultVersion"));
    assert_eq!(payload["applied"], false);
    assert_eq!(store.ontology_registry().version, version);
}

/// §5.4 — a conflict renders the landed `conflict` code (no new §11 row).
#[test]
fn constraint_conflict_renders_conflict_code() {
    use gnosis::ontology::{OntologyConstraintKind, OntologyEntity, OntologyValueType};
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    store
        .create_wiki_sync_for_test("W")
        .expect("the fixture wiki");
    declare_person_email(&store);
    store
        .declare_ontology_type(OntologyEntity::Node, "PERSON")
        .expect("upper-case type");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "PERSON",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("upper-case property");
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("first constraint");
    let conflict = store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "PERSON",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect_err("the same compiled name conflicts");
    let env = encode_ontology_error(OntologyMethod::DeclareOntologyConstraint, conflict);
    let payload = env.payload.as_object().expect("payload object");
    assert_eq!(payload["method"], "declareOntologyConstraint");
    assert_eq!(payload["error"]["code"], "conflict");
}
