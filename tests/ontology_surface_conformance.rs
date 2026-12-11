//! O1 — the ontology surface's reservation + read conformance
//! (`tests/ontology_surface_conformance.rs`).
//!
//! Derived from `docs/specs/ontology-surface-spec.md` §2.3 (Option C — a
//! registry beside the structural kinds), §3.1/§3.2 (the `GET /ontology` body
//! and the camelCase/plain-JSON convention), §5 (the reserved seven) and §7 O1
//! (its four named tests), plus the conditions C-1/C-2/C-3/C-7 (the O1 part).
//!
//! **The reservation is measured from the tree, not restated.** The kind tokens
//! are the real `NodeKind`/`EdgeKind` variants serialized through their own
//! serde impls, the constraint names are the same table the adapter's
//! `init_schema` compiles, and the 22/22 route/wire-code counts are read off
//! `route_bijection()` / `code_table()`. O1's own appended row is the only row
//! outside the reserved 22, and it is asserted to sit **after** them.

use gnosis::ontology::{
    constraint_names, is_reserved_type_name, reserved_type_names, type_content_hash, OntologyBody,
    OntologyBuiltins, OntologyCounts, OntologyEntity, REGISTRY_SCHEMA_VERSION, RESERVED_EDGE_KINDS,
    RESERVED_NODE_KINDS, RESERVED_ROUTE_COUNT, RESERVED_WIRE_CODE_COUNT,
};
use gnosis::relate::OntologyDeclareOutcome;
use gnosis::wire::crud::{
    encode_crud_response, encode_crud_response_with_token, CrudMethod, CrudResult,
};
use gnosis::wire::error::code_table;
use gnosis::{
    route_bijection, DocState, Document, DocumentId, EdgeKind, Graph, NodeKind, Store, StoreError,
    WikiId,
};

/// A unit variant's own serde token, measured through its `Serialize` impl.
fn token<T: serde::Serialize>(value: &T) -> String {
    match serde_json::to_value(value).expect("a unit variant serializes") {
        serde_json::Value::String(s) => s,
        other => panic!("a unit variant must serialize to a bare string token, got {other:?}"),
    }
}

/// The exact §3.1 body of an empty registry (camelCase, plain JSON).
fn empty_registry_json() -> serde_json::Value {
    serde_json::json!({
        "version": 0,
        "registrySchemaVersion": 1,
        "valid": true,
        "errors": [],
        "builtins": {
            "nodeKinds": ["Content", "Fact", "Reference", "Community"],
            "edgeKinds": [
                "Link", "Embed", "Crosslink", "DocHead", "NextSection",
                "DocEnd", "DocChild", "Relation", "Member"
            ],
            "constraints": [
                "wiki_id", "doc_id", "node_key", "community_id",
                "alias_key", "canonical_key", "fact_uid"
            ]
        },
        "nodeTypes": [],
        "relationshipTypes": [],
        "properties": [],
        "constraints": [],
        "counts": {
            "nodeTypes": 0,
            "relationshipTypes": 0,
            "properties": 0,
            "constraints": 0
        },
        "versions": []
    })
}

/// §7 O1 `ontology_read_empty_registry_is_version_zero` — a fresh in-memory
/// store serves version 0, `registrySchemaVersion` 1, `valid:true`, no errors,
/// empty declarations/counts/log, and the reserved built-ins. The whole body is
/// compared to the §3.1 literal, key for key.
#[test]
fn ontology_read_empty_registry_is_version_zero() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    let body = store.ontology_registry();

    assert_eq!(body.version, 0, "§6.1: a fresh registry is version 0");
    assert_eq!(
        body.registry_schema_version, REGISTRY_SCHEMA_VERSION,
        "§6.1: the record format is 1"
    );
    assert_eq!(body.registry_schema_version, 1);
    assert!(body.valid, "§6.4: an empty registry is valid");
    assert!(body.errors.is_empty());
    assert!(body.node_types.is_empty());
    assert!(body.relationship_types.is_empty());
    assert!(body.properties.is_empty());
    assert!(body.constraints.is_empty());
    assert!(body.versions.is_empty(), "§6.1: no declarations, no log");
    assert_eq!(
        body.counts,
        OntologyCounts {
            node_types: 0,
            relationship_types: 0,
            properties: 0,
            constraints: 0,
        },
        "§3.1: counts are custom entries only"
    );
    assert_eq!(body.builtins, OntologyBuiltins::reserved());

    let served = serde_json::to_value(&body).expect("the body serializes");
    assert_eq!(
        served,
        empty_registry_json(),
        "§3.1: the served body is exactly the specified key set and values"
    );
}

/// §7 O1 `ontology_read_lists_every_reserved_builtin` — the three builtin
/// arrays exactly, in the tree's order.
#[test]
fn ontology_read_lists_every_reserved_builtin() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    let body: OntologyBody = store.ontology_registry();

    assert_eq!(
        body.builtins.node_kinds,
        vec!["Content", "Fact", "Reference", "Community"],
        "§1.1: the 4 node kinds, in declaration order"
    );
    assert_eq!(
        body.builtins.edge_kinds,
        vec![
            "Link",
            "Embed",
            "Crosslink",
            "DocHead",
            "NextSection",
            "DocEnd",
            "DocChild",
            "Relation",
            "Member",
        ],
        "§1.2: the 9 edge kinds, in declaration order"
    );
    assert_eq!(
        body.builtins.constraints,
        vec![
            "wiki_id",
            "doc_id",
            "node_key",
            "community_id",
            "alias_key",
            "canonical_key",
            "fact_uid",
        ],
        "§1.4: the 7 init-time constraints, in init order"
    );
}

/// §7 O1 / C-1 `reserved_set_matches_the_tree` — the 4/9/7/22/22 reservation,
/// measured from the tree: the real enum variants (via serde), the same
/// constraint table `init_schema` uses, `route_bijection()`'s rows and
/// `code_table()`'s rows. The registry's builtins must equal those measurements.
#[test]
fn reserved_set_matches_the_tree() {
    // --- node kinds: 4, enumerated from the enum's own variants ---------------
    let tree_node_kinds: Vec<String> = [
        NodeKind::Content,
        NodeKind::Fact,
        NodeKind::Reference,
        NodeKind::Community,
    ]
    .iter()
    .map(token)
    .collect();
    assert_eq!(tree_node_kinds.len(), 4, "§1.1: exactly 4 node kinds");
    assert_eq!(
        tree_node_kinds,
        RESERVED_NODE_KINDS.iter().map(token).collect::<Vec<_>>(),
        "the registry's node-kind list is the enum's own variant list"
    );

    // --- edge kinds: 9, ditto -------------------------------------------------
    let tree_edge_kinds: Vec<String> = [
        EdgeKind::Link,
        EdgeKind::Embed,
        EdgeKind::Crosslink,
        EdgeKind::DocHead,
        EdgeKind::NextSection,
        EdgeKind::DocEnd,
        EdgeKind::DocChild,
        EdgeKind::Relation,
        EdgeKind::Member,
    ]
    .iter()
    .map(token)
    .collect();
    assert_eq!(tree_edge_kinds.len(), 9, "§1.2: exactly 9 edge kinds");
    assert_eq!(
        tree_edge_kinds,
        RESERVED_EDGE_KINDS.iter().map(token).collect::<Vec<_>>(),
        "the registry's edge-kind list is the enum's own variant list"
    );

    // --- the seven init-time constraints: the same table `init_schema` reads --
    let tree_constraints: Vec<String> = gnosis::ontology::INIT_CONSTRAINTS
        .iter()
        .map(|(name, _, _)| (*name).to_string())
        .collect();
    assert_eq!(tree_constraints.len(), 7, "§1.4: exactly 7 constraints");
    assert_eq!(
        tree_constraints,
        vec![
            "wiki_id",
            "doc_id",
            "node_key",
            "community_id",
            "alias_key",
            "canonical_key",
            "fact_uid",
        ],
        "§1.4: the seven names and their order are frozen"
    );
    assert_eq!(constraint_names(), tree_constraints);

    // --- routes: the reserved 22, with the ontology family's rows appended -----
    let routes = route_bijection();
    assert_eq!(RESERVED_ROUTE_COUNT, 22, "§1.5: 22 pre-existing routes");
    let reserved_routes: Vec<(&str, &str)> = routes
        .iter()
        .copied()
        .filter(|(verb_path, _)| !verb_path.contains(" /ontology"))
        .collect();
    assert_eq!(
        reserved_routes.len(),
        RESERVED_ROUTE_COUNT,
        "§1.5: rows 1–22 are reserved and unmoved"
    );
    assert_eq!(
        routes.len(),
        RESERVED_ROUTE_COUNT + 2,
        "O1 appends GET /ontology; O2 appends POST /ontology/types after it"
    );
    assert_eq!(
        routes[RESERVED_ROUTE_COUNT],
        ("GET /ontology", "ontology_read_handler"),
        "§3.1: O1's row is the 23rd, appended (never interleaved)"
    );
    assert_eq!(
        routes[RESERVED_ROUTE_COUNT + 1],
        ("POST /ontology/types", "declare_ontology_type_handler"),
        "§3.1 row 24: O2's declaration row is appended after O1's (never interleaved)"
    );
    assert_eq!(
        &routes[..RESERVED_ROUTE_COUNT],
        &reserved_routes[..],
        "rows 1–22 keep their positions and bytes"
    );

    // --- wire codes: 22, with distinct non-empty tokens -----------------------
    let codes = code_table();
    assert_eq!(RESERVED_WIRE_CODE_COUNT, 22, "§1.5: 22 wire codes");
    assert_eq!(codes.len(), RESERVED_WIRE_CODE_COUNT, "§11 stays 22 rows");
    let mut seen_codes: Vec<&str> = Vec::new();
    for row in codes {
        assert!(!row.code.is_empty(), "§5: a wire code is non-empty");
        assert!(
            !seen_codes.contains(&row.code),
            "§5: wire code {} is pairwise distinct",
            row.code
        );
        seen_codes.push(row.code);
    }

    // --- the registry's builtins equal the tree's measurements ----------------
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    let builtins = store.ontology_registry().builtins;
    assert_eq!(builtins.node_kinds, tree_node_kinds);
    assert_eq!(builtins.edge_kinds, tree_edge_kinds);
    assert_eq!(builtins.constraints, tree_constraints);
}

/// §7 O1 `registry_survives_reopen` — a durable store reopens with the same
/// registry version and `valid:true`.
#[test]
fn registry_survives_reopen() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");

    let (version, served) = {
        let store = Store::open_path(path, 4).expect("the durable store opens");
        let body = store.ontology_registry();
        assert_eq!(body.version, 0, "§6.1: a fresh registry starts at 0");
        assert!(body.valid);
        (
            body.version,
            serde_json::to_value(&body).expect("the body serializes"),
        )
    };

    let reopened = Store::open_path(path, 4).expect("the durable store reopens");
    let body = reopened.ontology_registry();
    assert_eq!(
        body.version, version,
        "the persisted registry version survives the reopen"
    );
    assert_eq!(body.version, 0);
    assert!(body.valid, "§6.4: a reopened valid registry stays valid");
    assert!(body.errors.is_empty());
    assert_eq!(
        serde_json::to_value(&body).expect("the body serializes"),
        served,
        "the whole served body is identical after reopen"
    );
}

// ---------------------------------------------------------------------------
// O2 — custom types + the declaration route (spec §3.4/§3.5/§7 O2)
// ---------------------------------------------------------------------------

/// The declared node/relationship type names, in served order.
fn type_names(body: &OntologyBody, entity: OntologyEntity) -> Vec<String> {
    let array = match entity {
        OntologyEntity::Node => &body.node_types,
        OntologyEntity::Relationship => &body.relationship_types,
    };
    array
        .iter()
        .map(|v| {
            v.get("name")
                .and_then(|n| n.as_str())
                .expect("a served declaration carries its name")
                .to_string()
        })
        .collect()
}

/// §7 O2 `declare_node_type_is_additive` — a new node type is accepted as a
/// committed mutation (version 1, a token, a version-log entry) and appears in
/// `GET /ontology` beside the byte-identical built-ins.
#[test]
fn declare_node_type_is_additive() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    let before = store.ontology_registry();
    assert_eq!(before.version, 0);

    let outcome = store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("a valid new node type is accepted");
    let (declaration, token) = match outcome {
        OntologyDeclareOutcome::Applied { declaration, token } => (declaration, token),
        other => panic!("a new declaration must be applied, got {other:?}"),
    };
    assert_eq!(declaration.entity, OntologyEntity::Node);
    assert_eq!(declaration.name, "Person");
    assert_eq!(declaration.version, 1);
    assert_eq!(
        declaration.content_hash,
        type_content_hash(OntologyEntity::Node, "Person"),
        "§3.4: the stored definition is the canonical content hash"
    );
    assert!(
        token > 0,
        "the write's commit bookmark is a decimal positive"
    );

    let body = store.ontology_registry();
    assert_eq!(
        body.version, 1,
        "§6.1: an accepted declaration bumps the version"
    );
    assert_eq!(type_names(&body, OntologyEntity::Node), vec!["Person"]);
    assert!(
        type_names(&body, OntologyEntity::Relationship).is_empty(),
        "the node declaration stays in the node array"
    );
    assert_eq!(body.counts.node_types, 1);
    assert_eq!(body.counts.relationship_types, 0);
    assert_eq!(body.versions.len(), 1, "§6.1: one append-only log entry");
    let log = &body.versions[0];
    assert_eq!(log["version"], 1);
    assert_eq!(log["op"], "add");
    assert_eq!(log["entity"], "node");
    assert_eq!(log["name"], "Person");
    assert_eq!(log["contentHash"], declaration.content_hash);
    assert_eq!(
        body.builtins,
        OntologyBuiltins::reserved(),
        "the built-ins are unmoved"
    );

    // §3.4: the ontology is global, so a declaration emits **no** `/changes`
    // frame; the commit token is a write bookmark, never a feed cursor.
    let changes = store.changes_since(0).expect("the change feed is readable");
    assert!(
        changes.is_empty(),
        "§3.4: a type declaration writes no change row, got {changes:?}"
    );
}

/// §7 O2 `declare_relationship_type_is_additive` — a new relationship type is
/// accepted and appears in `relationshipTypes`, the node array untouched.
#[test]
fn declare_relationship_type_is_additive() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    let outcome = store
        .declare_ontology_type(OntologyEntity::Relationship, "Employment")
        .expect("a valid new relationship type is accepted");
    assert!(matches!(outcome, OntologyDeclareOutcome::Applied { .. }));

    let body = store.ontology_registry();
    assert_eq!(body.version, 1);
    assert_eq!(
        type_names(&body, OntologyEntity::Relationship),
        vec!["Employment"]
    );
    assert!(type_names(&body, OntologyEntity::Node).is_empty());
    assert_eq!(body.counts.relationship_types, 1);
    assert_eq!(body.counts.node_types, 0);
    assert_eq!(body.versions.len(), 1);
    assert_eq!(body.versions[0]["entity"], "relationship");
}

/// §7 O2 `identical_redeclaration_is_a_no_op` — same key + same content hash
/// writes nothing: no token, no version bump, no second log entry.
#[test]
fn identical_redeclaration_is_a_no_op() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    let first = store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("the first declaration lands");
    assert!(matches!(first, OntologyDeclareOutcome::Applied { .. }));

    let repeat = store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("an identical redeclaration is a 200 no-op");
    match repeat {
        OntologyDeclareOutcome::Unchanged { declaration } => {
            assert_eq!(declaration.name, "Person");
            assert_eq!(declaration.version, 1);
        }
        other => panic!("an identical redeclaration must be a no-op, got {other:?}"),
    }

    let body = store.ontology_registry();
    assert_eq!(body.version, 1, "§3.4: a no-op does not bump the version");
    assert_eq!(type_names(&body, OntologyEntity::Node), vec!["Person"]);
    assert_eq!(body.versions.len(), 1, "§3.4: a no-op appends no log entry");
    assert_eq!(body.counts.node_types, 1);
}

/// §7 O2 `reserved_kind_name_is_refused` — every built-in kind token, the seven
/// constraint names, the storage labels and the two indexes are refused as
/// `400 validation_error` (the reservation is data, §1.5/§3.5).
#[test]
fn reserved_kind_name_is_refused() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    let reserved = reserved_type_names();
    // The reservation is measured, not re-spelled: all 4+9 kind tokens, the 7
    // constraint names, the 9 labels and the 2 indexes are present.
    for token in ["Content", "Fact", "Reference", "Community"] {
        assert!(
            reserved.contains(&token.to_string()),
            "{token} is a reserved kind"
        );
    }
    for token in [
        "Link",
        "Embed",
        "Crosslink",
        "DocHead",
        "NextSection",
        "DocEnd",
        "DocChild",
        "Relation",
        "Member",
    ] {
        assert!(
            reserved.contains(&token.to_string()),
            "{token} is a reserved kind"
        );
    }
    for name in [
        "wiki_id",
        "doc_id",
        "node_key",
        "community_id",
        "alias_key",
        "canonical_key",
        "fact_uid",
    ] {
        assert!(
            reserved.contains(&name.to_string()),
            "{name} is a reserved constraint"
        );
    }
    for name in [
        "Wiki",
        "Doc",
        "N",
        "Community",
        "Alias",
        "Canonical",
        "Fact",
        "Meta",
        "Change",
    ] {
        assert!(
            reserved.contains(&name.to_string()),
            "{name} is a reserved label"
        );
    }
    for name in ["node_text", "node_vec"] {
        assert!(
            reserved.contains(&name.to_string()),
            "{name} is a reserved index"
        );
    }

    for name in reserved {
        let err = store
            .declare_ontology_type(OntologyEntity::Node, &name)
            .expect_err("a reserved name must be refused");
        assert!(
            matches!(err, StoreError::ValidationError(_)),
            "reserved name {name:?} is a validation_error, got {err:?}"
        );
    }
    assert_eq!(
        store.ontology_registry().version,
        0,
        "a refusal writes nothing and bumps nothing"
    );
    assert!(is_reserved_type_name("Content"));
    assert!(!is_reserved_type_name("Person"));
}

/// §7 O2 `duplicate_type_different_definition_is_409` — the same natural key
/// with a different content hash is a redefine and is refused as `409 conflict`,
/// leaving the version and the stored definition unmoved.
#[test]
fn duplicate_type_different_definition_is_409() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    // Seed a declaration whose stored content hash is not the canonical one: the
    // seed stands in for a hand-edited/legacy record, so the conflict branch is
    // reachable without adding a definition term to the wire (§3.4).
    store
        .seed_ontology_type_for_test(OntologyEntity::Node, "Person", "not-the-canonical-hash")
        .expect("the test seed lands one declaration");

    let err = store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect_err("a different definition under the same key is refused");
    assert_eq!(
        err,
        StoreError::ConflictError,
        "§3.4: a redefine is 409 conflict"
    );

    let body = store.ontology_registry();
    assert_eq!(
        body.version, 1,
        "the refused redefine does not bump the version"
    );
    assert_eq!(body.versions.len(), 1);
    assert_eq!(
        body.node_types[0]["contentHash"], "not-the-canonical-hash",
        "the stored definition is unmoved"
    );
}

/// §7 O2 / R2 `builtin_kind_tokens_are_byte_identical` — re-assert V11/V16 and
/// the node/edge tokens. The custom-type surface changes no structural token and
/// no document-body byte.
#[test]
fn builtin_kind_tokens_are_byte_identical() {
    const V11: &str = r#"{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":"createDocument","resultVersion":2,"result":{"document_id":"d1","wiki_id":"w1","revision":0,"state":"Draft","graph":{"nodes":[],"edges":[]},"title":"Getting Started","created_at":"2026-09-09T00:00:00Z","updated_at":"2026-09-09T00:00:00Z","tags":["guide"],"author":"alice"},"commitToken":"1"}}"#;
    const V16: &str = r#"{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":"getDocument","result":{"document_id":"d1","wiki_id":"w1","revision":0,"state":"Draft","graph":{"nodes":[],"edges":[]},"title":"Getting Started","created_at":"2026-09-09T00:00:00Z","updated_at":"2026-09-09T00:00:00Z","tags":["guide"],"author":"alice"}}}"#;

    let doc = Document {
        document_id: DocumentId("d1".to_string()),
        wiki_id: WikiId("w1".to_string()),
        revision: 0,
        state: DocState::Draft,
        graph: Graph {
            nodes: Vec::new(),
            edges: Vec::new(),
        },
        title: "Getting Started".to_string(),
        created_at: "2026-09-09T00:00:00Z".to_string(),
        updated_at: "2026-09-09T00:00:00Z".to_string(),
        tags: vec!["guide".to_string()],
        author: Some("alice".to_string()),
    };
    let v11 = encode_crud_response_with_token(
        CrudMethod::CreateDocument,
        CrudResult::Document(doc.clone()),
        Some(1),
    );
    assert_eq!(
        v11.to_json().expect("V11 serializes"),
        V11,
        "V11 bytes unmoved"
    );
    let v16 = encode_crud_response(CrudMethod::GetDocument, CrudResult::Document(doc));
    assert_eq!(
        v16.to_json().expect("V16 serializes"),
        V16,
        "V16 bytes unmoved"
    );

    assert_eq!(
        RESERVED_NODE_KINDS.iter().map(token).collect::<Vec<_>>(),
        vec!["Content", "Fact", "Reference", "Community"],
        "§1.1: the 4 node-kind tokens are byte-identical"
    );
    assert_eq!(
        RESERVED_EDGE_KINDS.iter().map(token).collect::<Vec<_>>(),
        vec![
            "Link",
            "Embed",
            "Crosslink",
            "DocHead",
            "NextSection",
            "DocEnd",
            "DocChild",
            "Relation",
            "Member",
        ],
        "§1.2: the 9 edge-kind tokens are byte-identical"
    );
    // A custom declaration never writes n.kind/e.kind: the tokens above are the
    // only structural vocabulary the surface can produce (C-3).
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    let _ = store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("a custom type is a registry entry");
    assert_eq!(
        RESERVED_NODE_KINDS.iter().map(token).collect::<Vec<_>>(),
        vec!["Content", "Fact", "Reference", "Community"],
        "a declaration moves no structural token"
    );
}

/// O2 durable reopen — a declared type (and its version/log) survives a reopen,
/// and the redeclaration is still the idempotent branch.
#[test]
fn declared_type_survives_reopen() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");

    let (hash, body_before) = {
        let store = Store::open_path(path, 4).expect("the durable store opens");
        let outcome = store
            .declare_ontology_type(OntologyEntity::Relationship, "Employment")
            .expect("the declaration lands durably");
        let hash = match outcome {
            OntologyDeclareOutcome::Applied { declaration, .. } => declaration.content_hash,
            other => panic!("expected an applied declaration, got {other:?}"),
        };
        (hash, store.ontology_registry())
    };
    assert_eq!(body_before.version, 1);

    let reopened = Store::open_path(path, 4).expect("the durable store reopens");
    let body = reopened.ontology_registry();
    assert_eq!(body.version, 1, "the declared version survives the reopen");
    assert_eq!(
        type_names(&body, OntologyEntity::Relationship),
        vec!["Employment"],
        "the declared type survives the reopen"
    );
    assert_eq!(body.node_types, body_before.node_types);
    assert_eq!(body.relationship_types, body_before.relationship_types);
    assert_eq!(body.versions, body_before.versions);
    assert_eq!(body.counts, body_before.counts);
    assert_eq!(body.versions[0]["contentHash"], hash);

    let repeat = reopened
        .declare_ontology_type(OntologyEntity::Relationship, "Employment")
        .expect("the reopened declaration is still idempotent");
    assert!(matches!(repeat, OntologyDeclareOutcome::Unchanged { .. }));
    assert_eq!(reopened.ontology_registry().version, 1);
}
