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
    compile_constraint_cypher, constraint_name, constraint_names, is_reserved_type_name,
    reserved_type_names, type_content_hash, OntologyBody, OntologyBuiltins, OntologyConstraintDrop,
    OntologyConstraintDropOutcome, OntologyConstraintKind, OntologyCounts, OntologyEntity,
    OntologyIdentity, OntologyMigrationKind, OntologyStatus, OntologyValueType,
    MAX_VERSION_ENTRIES, REGISTRY_SCHEMA_VERSION, REGISTRY_SCHEMA_VERSION_MIGRATED,
    RESERVED_EDGE_KINDS, RESERVED_NODE_KINDS, RESERVED_ROUTE_COUNT, RESERVED_WIRE_CODE_COUNT,
};
use gnosis::relate::{
    OntologyConstraintDeclareOutcome, OntologyDeclareOutcome, OntologyPropertyDeclareOutcome,
    RelateStore,
};
use gnosis::wire::crud::{
    encode_crud_response, encode_crud_response_with_token, CrudMethod, CrudResult, ENGINE_ENDPOINTS,
};
use gnosis::wire::error::code_table;
use gnosis::{
    route_bijection, DocState, Document, DocumentId, EdgeKind, Graph, NodeKind, Store, StoreError,
    WikiId,
};
use gnosis::{Edge, Node, NodeId};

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
        RESERVED_ROUTE_COUNT + 6,
        "O1 appends GET /ontology; O2 appends POST /ontology/types; O3 appends rows 25/27/28; \
         O4 inserts row 26"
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
        routes[RESERVED_ROUTE_COUNT + 2],
        (
            "POST /ontology/properties",
            "declare_ontology_property_handler"
        ),
        "§3.1 row 25: O3's property declaration row follows O2's"
    );
    assert_eq!(
        routes[RESERVED_ROUTE_COUNT + 3],
        (
            "POST /ontology/constraints",
            "declare_ontology_constraint_handler"
        ),
        "§3.1 row 26: O4's constraint declaration row sits at its numeric path position"
    );
    assert_eq!(
        routes[RESERVED_ROUTE_COUNT + 4],
        ("GET /ontology/instances", "list_ontology_instances_handler"),
        "§3.1 row 27: O3's instance read row follows the constraint row"
    );
    assert_eq!(
        routes[RESERVED_ROUTE_COUNT + 5],
        (
            "POST /ontology/instances",
            "assign_ontology_instance_handler"
        ),
        "§3.1 row 28: O3's instance write row follows the read row"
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

// ---------------------------------------------------------------------------
// O3 — properties, instance writes and reads (§4, §6.4)
// ---------------------------------------------------------------------------

fn content_node(doc: &DocumentId, id: &str, value: &str) -> Node {
    Node {
        document_id: doc.clone(),
        node_id: NodeId(id.to_string()),
        kind: NodeKind::Content,
        value: Some(value.to_string()),
        fact_key: None,
        target: None,
    }
}

fn link_edge(source: (DocumentId, NodeId), target: (DocumentId, NodeId)) -> Edge {
    Edge {
        source,
        target,
        kind: EdgeKind::Link,
        state: None,
        cross_wiki: false,
        relation_type: None,
    }
}

/// A valid Provident graph: exactly one DocHead and one DocEnd around `nodes`.
fn graph_with(doc: &DocumentId, nodes: Vec<Node>, extra_edges: Vec<Edge>) -> Graph {
    let first = nodes
        .first()
        .map(|n| n.node_id.clone())
        .unwrap_or_else(|| NodeId("ROOT".to_string()));
    let mut edges = vec![
        Edge {
            source: (doc.clone(), NodeId("ROOT".to_string())),
            target: (doc.clone(), first.clone()),
            kind: EdgeKind::DocHead,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
        Edge {
            source: (doc.clone(), first),
            target: (doc.clone(), NodeId("END".to_string())),
            kind: EdgeKind::DocEnd,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
    ];
    edges.extend(extra_edges);
    Graph { nodes, edges }
}

/// A store with one wiki + document, rewritten once to a valid graph.
fn fixture(nodes: &[&str]) -> (RelateStore, WikiId, DocumentId) {
    let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
    let wiki = store.create_wiki("W").expect("wiki").wiki_id;
    let doc = store
        .create_document(&wiki, "T", &[], None)
        .expect("document")
        .document_id;
    let graph = graph_with(
        &doc,
        nodes.iter().map(|n| content_node(&doc, n, "v")).collect(),
        Vec::new(),
    );
    let current = store.get_document(&doc).unwrap().unwrap();
    store
        .update_document(&doc, &graph, &[], current.revision)
        .expect("the valid graph lands");
    (store, wiki, doc)
}

fn declare_type_property(
    store: &RelateStore,
    name: &str,
    value_type: OntologyValueType,
    required: bool,
    default: Option<serde_json::Value>,
) {
    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("the Person type is declared");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            name,
            value_type,
            required,
            default,
        )
        .expect("the property is declared");
}

fn node_identity(doc: &DocumentId, id: &str) -> OntologyIdentity {
    OntologyIdentity::Node {
        document_id: doc.0.clone(),
        node_id: id.to_string(),
    }
}

fn read_one(store: &RelateStore, doc: &DocumentId, id: &str) -> gnosis::ontology::OntologyInstance {
    let (items, _) = store
        .list_ontology_instances("Person", 1, 100, Some(&doc.0), Some(id))
        .expect("the instance read succeeds");
    items.into_iter().next().expect("the annotation exists")
}

/// §7 O3 `property_value_types_round_trip` — every §4.1 token round-trips, with
/// its declared scalar/list type intact.
#[test]
fn property_value_types_round_trip() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    let declared = [
        ("s", OntologyValueType::String, serde_json::json!("hello")),
        ("i", OntologyValueType::Int, serde_json::json!(42)),
        ("f", OntologyValueType::Float, serde_json::json!(1.5)),
        ("b", OntologyValueType::Bool, serde_json::json!(true)),
        (
            "ls",
            OntologyValueType::ListString,
            serde_json::json!(["a", "b"]),
        ),
        ("li", OntologyValueType::ListInt, serde_json::json!([1, 2])),
        (
            "lf",
            OntologyValueType::ListFloat,
            serde_json::json!([1.0, 2.5]),
        ),
        (
            "lb",
            OntologyValueType::ListBool,
            serde_json::json!([true, false]),
        ),
    ];
    for (name, value_type, _) in &declared {
        declare_type_property(&store, name, *value_type, false, None);
    }
    let mut supplied = std::collections::BTreeMap::new();
    for (name, _, value) in &declared {
        supplied.insert((*name).to_string(), value.clone());
    }
    let outcome = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &supplied,
        )
        .expect("the instance write lands");
    assert!(outcome.token > 0, "a write carries its own commit token");
    assert!(
        store
            .changes_since(0)
            .expect("the change feed is readable")
            .is_empty(),
        "§3.4: an instance write emits no `/changes` frame"
    );
    let stored = read_one(&store, &doc, "n1");
    for (name, _, value) in &declared {
        assert_eq!(
            stored.properties.get(*name),
            Some(value),
            "§4.1: {name} round-trips as its declared type"
        );
    }
}

/// §7 O3 `nested_list_is_validation_error_not_engine_error` — a nested list (and
/// a map) is refused at the one validation boundary, never surfaced as a relate
/// 502, and nothing is written.
#[test]
fn nested_list_is_validation_error_not_engine_error() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    declare_type_property(&store, "tags", OntologyValueType::ListString, false, None);
    for bad in [
        serde_json::json!([["nested"]]),
        serde_json::json!(["ok", ["nested"]]),
        serde_json::json!([{"a": 1}]),
    ] {
        let mut supplied = std::collections::BTreeMap::new();
        supplied.insert("tags".to_string(), bad);
        let err = store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &node_identity(&doc, "n1"),
                &supplied,
            )
            .expect_err("a nested list is refused");
        assert!(
            matches!(
                err,
                gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
            ),
            "§4.1: a nested list is 400 validation_error, not an engine error: {err:?}"
        );
    }
    // A mixed int/float list under `list<int>` is refused, not silently coerced.
    declare_type_property(&store, "numbers", OntologyValueType::ListInt, false, None);
    let mut supplied = std::collections::BTreeMap::new();
    supplied.insert("numbers".to_string(), serde_json::json!([1, 2.5]));
    let err = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &supplied,
        )
        .expect_err("a mixed list is refused");
    assert!(matches!(
        err,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));

    let (items, total) = store
        .list_ontology_instances("Person", 1, 20, None, None)
        .expect("the read succeeds");
    assert_eq!(total, 0, "a refusal writes nothing");
    assert!(items.is_empty());
}

/// §7 O3 `required_without_default_is_refused` — absence of a required property
/// with no default is a 400 and writes nothing; supplying it succeeds.
#[test]
fn required_without_default_is_refused() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    declare_type_property(&store, "email", OntologyValueType::String, true, None);
    let err = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &std::collections::BTreeMap::new(),
        )
        .expect_err("a missing required property is refused");
    assert!(matches!(
        err,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    let (_, total) = store
        .list_ontology_instances("Person", 1, 20, None, None)
        .unwrap();
    assert_eq!(total, 0, "nothing landed on refusal");

    let mut supplied = std::collections::BTreeMap::new();
    supplied.insert("email".to_string(), serde_json::json!("a@b"));
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &supplied,
        )
        .expect("the supplied required property lands");
}

/// §7 O3 `default_is_applied_on_instance_write` — an absent property with a
/// default is materialized and stored, so reads are total.
#[test]
fn default_is_applied_on_instance_write() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    declare_type_property(
        &store,
        "role",
        OntologyValueType::String,
        false,
        Some(serde_json::json!("member")),
    );
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &std::collections::BTreeMap::new(),
        )
        .expect("the defaulted instance lands");
    let stored = read_one(&store, &doc, "n1");
    assert_eq!(
        stored.properties.get("role"),
        Some(&serde_json::json!("member")),
        "§4.3: an absent default is materialized and stored"
    );
}

/// §7 O3 `undeclared_property_is_refused_on_write_and_ignored_on_read` — an
/// undeclared supplied key is a 400; an undeclared stored column is ignored by
/// the projection (never an error).
#[test]
fn undeclared_property_is_refused_on_write_and_ignored_on_read() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    declare_type_property(&store, "email", OntologyValueType::String, false, None);
    let mut supplied = std::collections::BTreeMap::new();
    supplied.insert("email".to_string(), serde_json::json!("a@b"));
    supplied.insert("undeclared".to_string(), serde_json::json!("nope"));
    let err = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &supplied,
        )
        .expect_err("an undeclared property is refused");
    assert!(matches!(
        err,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));

    let mut ok = std::collections::BTreeMap::new();
    ok.insert("email".to_string(), serde_json::json!("a@b"));
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &ok,
        )
        .expect("the declared property lands");
    // Stand in for a hand-edited store: an undeclared column exists.
    store
        .seed_ontology_annotation_column_for_test(
            &node_identity(&doc, "n1"),
            "Person",
            "undeclared_note",
            serde_json::json!("ignored"),
        )
        .expect("the hand-edit seed lands");
    let stored = read_one(&store, &doc, "n1");
    assert_eq!(
        stored.properties.get("email"),
        Some(&serde_json::json!("a@b"))
    );
    assert!(
        !stored.properties.contains_key("undeclared_note"),
        "§4.5: an undeclared stored column is ignored on read"
    );
}

/// §7 O3 `annotation_survives_document_rewrite` — `updateDocument` deletes and
/// recreates `:N`, but the annotation is a separate labelled record keyed by
/// identity, so the rewrite leaves it intact.
#[test]
fn annotation_survives_document_rewrite() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    declare_type_property(&store, "email", OntologyValueType::String, false, None);
    let mut supplied = std::collections::BTreeMap::new();
    supplied.insert("email".to_string(), serde_json::json!("a@b"));
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &supplied,
        )
        .expect("the annotation lands");

    let before = store.get_document(&doc).unwrap().unwrap();
    assert_eq!(before.revision, 1);
    let rewritten = graph_with(
        &doc,
        vec![
            content_node(&doc, "n1", "rewritten-value"),
            content_node(&doc, "n2", "new-node"),
        ],
        Vec::new(),
    );
    let after = store
        .update_document(&doc, &rewritten, &[], before.revision)
        .expect("the document really rewrites");
    assert_eq!(after.revision, 2, "the rewrite bumped the revision");
    assert_eq!(
        after
            .graph
            .nodes
            .iter()
            .find(|n| n.node_id.0 == "n1")
            .and_then(|n| n.value.as_deref()),
        Some("rewritten-value"),
        "the document's own :N row was genuinely recreated"
    );

    let stored = read_one(&store, &doc, "n1");
    assert_eq!(
        stored.properties.get("email"),
        Some(&serde_json::json!("a@b")),
        "§2.3/C-4: the annotation is untouched by updateDocument's :N rewrite"
    );
}

/// §7 O3 `custom_type_is_never_written_to_kind` — the annotation path never
/// writes a custom value to `n.kind`; structural kinds stay the reserved set.
#[test]
fn custom_type_is_never_written_to_kind() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    declare_type_property(&store, "email", OntologyValueType::String, false, None);
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &std::collections::BTreeMap::new(),
        )
        .expect("the annotation lands");
    let document = store.get_document(&doc).unwrap().unwrap();
    for node in &document.graph.nodes {
        assert_eq!(
            node.kind,
            NodeKind::Content,
            "C-3/C-4: the custom type is an annotation, never n.kind"
        );
    }
    assert_eq!(
        RESERVED_NODE_KINDS.iter().map(token).collect::<Vec<_>>(),
        vec!["Content", "Fact", "Reference", "Community"],
        "the structural token set is unmoved"
    );
}

/// O3 — a relationship annotation round-trips its six-term identity.
#[test]
fn relationship_instance_round_trips_six_term_identity() {
    let (store, _wiki, doc) = fixture(&["n1", "n2"]);
    let extra = link_edge(
        (doc.clone(), NodeId("n1".into())),
        (doc.clone(), NodeId("n2".into())),
    );
    let current = store.get_document(&doc).unwrap().unwrap();
    let graph = graph_with(
        &doc,
        vec![content_node(&doc, "n1", "v"), content_node(&doc, "n2", "v")],
        vec![extra.clone()],
    );
    store
        .update_document(&doc, &graph, &[], current.revision)
        .expect("the graph with a Link edge lands");
    store
        .declare_ontology_type(OntologyEntity::Relationship, "Employment")
        .expect("the relationship type is declared");
    store
        .declare_ontology_property(
            OntologyEntity::Relationship,
            "Employment",
            "role",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("the relationship property is declared");
    let identity = OntologyIdentity::Relationship(gnosis::EdgeIdRef::of(&extra));
    let mut supplied = std::collections::BTreeMap::new();
    supplied.insert("role".to_string(), serde_json::json!("engineer"));
    store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Employment",
            &identity,
            &supplied,
        )
        .expect("the edge annotation lands");
    let (items, total) = store
        .list_ontology_instances("Employment", 1, 20, None, None)
        .expect("the relationship read succeeds");
    assert_eq!(total, 1);
    assert_eq!(items[0].identity, identity);
    assert_eq!(
        items[0].properties.get("role"),
        Some(&serde_json::json!("engineer"))
    );
}

/// O3 — a property declaration is idempotent, a changed definition is a 409,
/// and the accepted declaration appears in `GET /ontology`.
#[test]
fn property_declaration_is_idempotent_and_conflicts() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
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
        .expect("the first declaration lands");
    assert!(matches!(
        first,
        OntologyPropertyDeclareOutcome::Applied { .. }
    ));
    let repeat = store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("identical redeclaration is a no-op");
    assert!(matches!(
        repeat,
        OntologyPropertyDeclareOutcome::Unchanged { .. }
    ));
    let conflict = store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::Int,
            false,
            None,
        )
        .expect_err("a changed definition is a 409");
    assert_eq!(conflict, StoreError::ConflictError);
    let body = store.ontology_registry();
    assert_eq!(body.counts.properties, 1);
    assert_eq!(body.properties[0]["entity"], "node");
    assert_eq!(body.properties[0]["type"], "Person");
    assert_eq!(body.properties[0]["name"], "email");
    assert_eq!(body.properties[0]["valueType"], "string");
    assert_eq!(
        body.versions.len(),
        2,
        "type + property, one log entry each"
    );
    assert!(
        store
            .changes_since(0)
            .expect("the change feed is readable")
            .is_empty(),
        "§3.4: property declarations emit no `/changes` frame"
    );
}

/// O3 — a property declaration and its instance annotation survive a durable
/// reopen, and the read still returns every declared key.
#[test]
fn property_and_instance_survive_reopen() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    let doc_id;
    {
        let store = RelateStore::open_path(path, 4).expect("the durable store opens");
        let wiki = store.create_wiki("W").unwrap().wiki_id;
        let doc = store
            .create_document(&wiki, "T", &[], None)
            .unwrap()
            .document_id;
        let graph = graph_with(&doc, vec![content_node(&doc, "n1", "v")], Vec::new());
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
        let mut supplied = std::collections::BTreeMap::new();
        supplied.insert("email".to_string(), serde_json::json!("a@b"));
        store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &node_identity(&doc, "n1"),
                &supplied,
            )
            .unwrap();
        doc_id = doc;
    }
    let reopened = RelateStore::open_path(path, 4).expect("the durable store reopens");
    let body = reopened.ontology_registry();
    assert_eq!(body.counts.properties, 1);
    assert_eq!(body.properties[0]["name"], "email");
    let stored = read_one(&reopened, &doc_id, "n1");
    assert_eq!(
        stored.properties.get("email"),
        Some(&serde_json::json!("a@b"))
    );
}

/// O3 §6.4 — an orphan is reported by the integrity read without erroring and
/// without deleting the annotation.
#[test]
fn orphan_annotation_is_reported_without_error() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    declare_type_property(&store, "email", OntologyValueType::String, false, None);
    let mut supplied = std::collections::BTreeMap::new();
    supplied.insert("email".to_string(), serde_json::json!("a@b"));
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &supplied,
        )
        .unwrap();
    // Rewrite the document without n1: the annotation's identity is now gone.
    let before = store.get_document(&doc).unwrap().unwrap();
    let graph = graph_with(&doc, vec![content_node(&doc, "n2", "v")], Vec::new());
    store
        .update_document(&doc, &graph, &[], before.revision)
        .unwrap();
    let report = store
        .ontology_integrity()
        .expect("the integrity read never errors");
    assert!(!report.valid);
    assert_eq!(report.orphans.len(), 1);
    assert_eq!(report.orphans[0].type_name, "Person");
    // Reported, not silently deleted: the annotation row still exists.
    let (items, total) = store
        .list_ontology_instances("Person", 1, 20, None, None)
        .unwrap();
    assert_eq!(total, 1);
    assert_eq!(items.len(), 1);
}

// ---------------------------------------------------------------------------
// O4 — constraints (§5.1–§5.6)
// ---------------------------------------------------------------------------

fn declare_person_email(store: &RelateStore) {
    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("the Person type is declared");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("the email property is declared");
}

fn with_email(value: &str) -> std::collections::BTreeMap<String, serde_json::Value> {
    let mut supplied = std::collections::BTreeMap::new();
    supplied.insert("email".to_string(), serde_json::json!(value));
    supplied
}

/// §7 O4 `unique_constraint_rejects_duplicate_value` — the declaration compiles
/// the deterministic label-scoped Cypher, lands in `GET /ontology`, and a second
/// instance with the same value is refused (400, nothing written).
#[test]
fn unique_constraint_rejects_duplicate_value() {
    let (store, _wiki, doc) = fixture(&["n1", "n2"]);
    declare_person_email(&store);

    assert_eq!(
        compile_constraint_cypher("Person", "email", OntologyConstraintKind::Unique),
        "CREATE CONSTRAINT ont_person_email_unique IF NOT EXISTS FOR (v:Ont_Person) \
         REQUIRE v.email IS UNIQUE",
        "§5.3: the compiled statement is the deterministic label-scoped form"
    );
    assert_eq!(
        constraint_name("Person", "email", OntologyConstraintKind::Unique),
        "ont_person_email_unique"
    );

    let outcome = store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the unique constraint is declared");
    assert!(matches!(
        outcome,
        OntologyConstraintDeclareOutcome::Applied { .. }
    ));

    let body = store.ontology_registry();
    assert_eq!(
        body.counts.constraints, 1,
        "§3.1: the constraint is counted"
    );
    assert_eq!(body.constraints[0]["kind"], "unique");
    assert_eq!(body.constraints[0]["type"], "Person");
    assert_eq!(body.constraints[0]["property"], "email");
    assert_eq!(body.constraints[0]["name"], "ont_person_email_unique");

    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &with_email("a@b"),
        )
        .expect("the first value lands");
    let err = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n2"),
            &with_email("a@b"),
        )
        .expect_err("the duplicate value is refused");
    assert!(
        matches!(
            err,
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ),
        "§5.1: a duplicate is 400 validation_error, not a 502: {err:?}"
    );
    let (_, total) = store
        .list_ontology_instances("Person", 1, 20, None, None)
        .unwrap();
    assert_eq!(total, 1, "a refused write lands nothing");
}

/// §7 O4 `exists_constraint_rejects_missing_value` — an existing annotation that
/// lacks the property refuses the declaration (§5.6's validate-first branch,
/// listing the identity); on a clean type the `exists` lands and a later write
/// without the property is refused.
#[test]
fn exists_constraint_rejects_missing_value() {
    // (a) existing-data validation: n1 has email, n2 does not.
    let (store, _wiki, doc) = fixture(&["n1", "n2"]);
    declare_person_email(&store);
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &with_email("a@b"),
        )
        .unwrap();
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n2"),
            &std::collections::BTreeMap::new(),
        )
        .unwrap();
    let err = store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Exists,
        )
        .expect_err("an existing violating annotation refuses the declaration");
    match &err {
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(message)) => {
            assert!(
                message.contains("n2"),
                "§5.6: the refusal lists the offending identity, got {message:?}"
            );
        }
        other => panic!("expected validation_error, got {other:?}"),
    }
    assert_eq!(
        store.ontology_registry().counts.constraints,
        0,
        "§5.6: a refused declaration creates no constraint"
    );

    // (b) a clean type: the exists lands, then a missing value is refused.
    let (clean, _wiki, clean_doc) = fixture(&["n1", "n2"]);
    declare_person_email(&clean);
    clean
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Exists,
        )
        .expect("a clean type accepts the exists constraint");
    clean
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&clean_doc, "n1"),
            &with_email("a@b"),
        )
        .unwrap();
    let err = clean
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&clean_doc, "n2"),
            &std::collections::BTreeMap::new(),
        )
        .expect_err("a missing value is refused");
    assert!(
        matches!(
            err,
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ),
        "§5.1: a missing exists value is 400 validation_error: {err:?}"
    );
}

/// §7 O4 `reserved_constraint_name_is_refused` — a built-in/reserved type or
/// property is never a legal constraint target; the refusal is 400 and writes
/// nothing.
#[test]
fn reserved_constraint_name_is_refused() {
    let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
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

    for (type_name, property) in [
        ("Content", "email"),
        ("N", "email"),
        ("Doc", "email"),
        ("Person", "wiki_id"),
        ("Person", "doc_id"),
        ("Person", "node_key"),
    ] {
        let err = store
            .declare_ontology_constraint(
                OntologyEntity::Node,
                type_name,
                property,
                OntologyConstraintKind::Unique,
            )
            .expect_err("a reserved type/property is refused");
        assert!(
            matches!(
                err,
                gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
            ),
            "§5.5: {type_name}.{property} must be 400 validation_error, got {err:?}"
        );
    }
    assert_eq!(
        store.ontology_registry().counts.constraints,
        0,
        "§5.5: no reserved name creates a constraint"
    );

    // A list property may carry `exists` but never `unique`/`key` (§5.1).
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "tags",
            OntologyValueType::ListString,
            false,
            None,
        )
        .unwrap();
    for kind in [OntologyConstraintKind::Unique, OntologyConstraintKind::Key] {
        let err = store
            .declare_ontology_constraint(OntologyEntity::Node, "Person", "tags", kind)
            .expect_err("a list property refuses unique/key");
        assert!(matches!(
            err,
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ));
    }
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "tags",
            OntologyConstraintKind::Exists,
        )
        .expect("a list property may carry exists");
}

/// §7 O4 `equivalent_constraint_is_idempotent` — an identical redeclaration is
/// the read-only no-op branch: no token, no version bump, no second entry.
#[test]
fn equivalent_constraint_is_idempotent() {
    let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
    declare_person_email(&store);
    let first = store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the first declaration lands");
    assert!(matches!(
        first,
        OntologyConstraintDeclareOutcome::Applied { .. }
    ));
    let version = store.ontology_registry().version;
    let repeat = store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the identical redeclaration is a no-op");
    assert!(matches!(
        repeat,
        OntologyConstraintDeclareOutcome::Unchanged { .. }
    ));
    let body = store.ontology_registry();
    assert_eq!(
        body.version, version,
        "§3.4: a no-op does not bump the version"
    );
    assert_eq!(body.counts.constraints, 1);
    assert!(
        store
            .changes_since(0)
            .expect("the change feed is readable")
            .is_empty(),
        "§3.4: a constraint declaration emits no `/changes` frame"
    );
}

/// §7 O4 `constraint_conflict_is_409` — a second declaration that owns the same
/// deterministic compiled name but a different natural key is `409 conflict`.
/// A node and relationship type with the same name share the annotation label,
/// so their same-property constraints collide by name.
#[test]
fn constraint_conflict_is_409() {
    let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
    declare_person_email(&store);
    store
        .declare_ontology_type(OntologyEntity::Relationship, "Person")
        .expect("the relationship type is declared");
    store
        .declare_ontology_property(
            OntologyEntity::Relationship,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("the relationship property is declared");

    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the first constraint lands");
    let conflict = store
        .declare_ontology_constraint(
            OntologyEntity::Relationship,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect_err("the same compiled name with a different key is refused");
    assert!(
        matches!(
            conflict,
            gnosis::relate::SpikeError::Store(StoreError::ConflictError)
        ),
        "§5.4: a same-name different-schema declaration is 409 conflict, got {conflict:?}"
    );
    assert_eq!(
        store.ontology_registry().counts.constraints,
        1,
        "a conflict lands nothing"
    );
}

/// §7 O4 `reserved_seven_are_never_droppable` — there is no drop route, the
/// seven init-time constraints stay exactly seven, and `src/` contains no drop
/// or graph-type DDL (the O1 boot re-assert remains the repair path).
#[test]
fn reserved_seven_are_never_droppable() {
    let routes = route_bijection();
    for (verb_path, _) in routes {
        let lower = verb_path.to_ascii_lowercase();
        assert!(
            !lower.contains("drop"),
            "§5.4: no ontology drop route may exist, found {verb_path:?}"
        );
        assert!(
            !verb_path.starts_with("DELETE /ontology"),
            "§5.4: the ontology family exposes no DELETE, found {verb_path:?}"
        );
    }
    assert_eq!(
        gnosis::ontology::INIT_CONSTRAINTS.len(),
        7,
        "§1.4/§5.5: exactly seven init-time constraints"
    );
    let builtins = Store::open_memory(4).unwrap().ontology_registry().builtins;
    for name in constraint_names() {
        assert!(
            builtins.constraints.contains(&name),
            "§5.5: the reserved {name:?} is never a legal target"
        );
    }

    // The measured sweep (§5.4, amended by M1 §6.3): **one** `DROP CONSTRAINT`
    // statement literal exists in `src/` — the hard-remove migration's measured
    // native drop (`src/relate/store.rs`, `drop_compiled_constraint`) — and no
    // `DROP INDEX` or `ALTER CURRENT GRAPH TYPE` anywhere. The sweep matches the
    // **quoted statement** (a leading `"`), so prose may name the verb while any
    // executable DDL string reddens the sweep: a second drop site, or any
    // index/graph-type DDL, fails it.
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    fn walk(dir: &std::path::Path, hits: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).expect("src is readable") {
            let path = entry.expect("a dir entry").path();
            if path.is_dir() {
                walk(&path, hits);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                let text = std::fs::read_to_string(&path).expect("a source file is readable");
                for needle in ["DROP CONSTRAINT", "DROP INDEX", "ALTER CURRENT GRAPH TYPE"] {
                    if text.contains(&format!("\"{needle}")) {
                        hits.push((path.display().to_string(), needle.to_string()));
                    }
                }
            }
        }
    }
    let mut hits = Vec::new();
    walk(&src, &mut hits);
    let (drops, forbidden): (Vec<_>, Vec<_>) = hits
        .into_iter()
        .partition(|(_, needle)| needle == "DROP CONSTRAINT");
    assert!(
        forbidden.is_empty(),
        "§5.4: no DROP INDEX / ALTER CURRENT GRAPH TYPE may occur in src/, found {forbidden:?}"
    );
    assert_eq!(
        drops.len(),
        1,
        "§6.3: exactly one DDL drop site — the hard-remove migration, found {drops:?}"
    );
    assert!(
        drops[0].0.ends_with("src/relate/store.rs"),
        "§6.3: the one drop site is the migration, found {:?}",
        drops[0].0
    );
}

/// O4 — the `key` kind compiles to `IS KEY` and enforces both uniqueness and
/// presence, proving the vendored relate supports the third creatable kind.
#[test]
fn key_constraint_enforces_uniqueness_and_presence() {
    let (store, _wiki, doc) = fixture(&["n1", "n2", "n3"]);
    declare_person_email(&store);
    assert_eq!(
        compile_constraint_cypher("Person", "email", OntologyConstraintKind::Key),
        "CREATE CONSTRAINT ont_person_email_key IF NOT EXISTS FOR (v:Ont_Person) \
         REQUIRE v.email IS KEY",
        "§5.3: the key kind compiles to the IS KEY form"
    );
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Key,
        )
        .expect("relate supports the key kind");

    let err = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &std::collections::BTreeMap::new(),
        )
        .expect_err("key requires presence");
    assert!(matches!(
        err,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));

    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &with_email("a@b"),
        )
        .expect("a present unique value lands");
    let err = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n2"),
            &with_email("a@b"),
        )
        .expect_err("key requires uniqueness");
    assert!(matches!(
        err,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n3"),
            &with_email("c@d"),
        )
        .expect("a distinct value lands");
}

/// O4 — a constraint declaration and its enforcement survive a durable reopen:
/// the registry still serves it and the compiled constraint still rejects a
/// duplicate on the reopened store.
#[test]
fn constraint_survives_reopen() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    let doc_id;
    {
        let store = RelateStore::open_path(path, 4).expect("the durable store opens");
        let wiki = store.create_wiki("W").unwrap().wiki_id;
        let doc = store
            .create_document(&wiki, "T", &[], None)
            .unwrap()
            .document_id;
        let graph = graph_with(
            &doc,
            vec![content_node(&doc, "n1", "v"), content_node(&doc, "n2", "v")],
            Vec::new(),
        );
        let current = store.get_document(&doc).unwrap().unwrap();
        store
            .update_document(&doc, &graph, &[], current.revision)
            .unwrap();
        declare_person_email(&store);
        store
            .declare_ontology_constraint(
                OntologyEntity::Node,
                "Person",
                "email",
                OntologyConstraintKind::Unique,
            )
            .unwrap();
        doc_id = doc;
    }
    let reopened = RelateStore::open_path(path, 4).expect("the durable store reopens");
    let body = reopened.ontology_registry();
    assert_eq!(
        body.counts.constraints, 1,
        "the constraint survives the reopen"
    );
    assert_eq!(body.constraints[0]["kind"], "unique");
    reopened
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc_id, "n1"),
            &with_email("a@b"),
        )
        .expect("the first value lands after reopen");
    let err = reopened
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc_id, "n2"),
            &with_email("a@b"),
        )
        .expect_err("the reopened constraint still rejects a duplicate");
    assert!(matches!(
        err,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
}

// ---------------------------------------------------------------------------
// O5 — versioning, migration, boot validation and the status projection
// (§6.1–§6.5, §7 O5)
// ---------------------------------------------------------------------------

/// §7 O5 `version_bumps_once_per_new_declaration` — every accepted new
/// declaration (type, property, constraint) bumps `ontologyVersion` by exactly
/// one and appends one `op:"add"` entry; the append-only log is bounded to the
/// most recent `MAX_VERSION_ENTRIES` entries (§6.1).
#[test]
fn version_bumps_once_per_new_declaration() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    assert_eq!(store.ontology_registry().version, 0);

    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("the node type lands");
    assert_eq!(store.ontology_registry().version, 1, "type add bumps once");

    store
        .declare_ontology_type(OntologyEntity::Relationship, "Employment")
        .expect("the relationship type lands");
    assert_eq!(
        store.ontology_registry().version,
        2,
        "relationship add bumps once"
    );

    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("the property lands");
    assert_eq!(
        store.ontology_registry().version,
        3,
        "property add bumps once"
    );

    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the constraint lands");
    let body = store.ontology_registry();
    assert_eq!(body.version, 4, "constraint add bumps once");
    assert_eq!(body.versions.len(), 4, "one log entry per accepted add");
    for (index, entry) in body.versions.iter().enumerate() {
        assert_eq!(entry["version"], index as u64 + 1);
        assert_eq!(entry["op"], "add");
        assert_eq!(entry["contentHash"].as_str().map(str::len), Some(16));
    }
    assert_eq!(
        body.counts,
        OntologyCounts {
            node_types: 1,
            relationship_types: 1,
            properties: 1,
            constraints: 1,
        }
    );

    // §6.1: the log is bounded to the most recent 256 entries. Declare enough
    // extra types to overflow it; the version keeps advancing and the log's
    // window keeps only the tail.
    for index in 0..(MAX_VERSION_ENTRIES + 4) {
        store
            .declare_ontology_type(OntologyEntity::Node, &format!("Bulk{index}"))
            .expect("a bulk type lands");
    }
    let body = store.ontology_registry();
    assert_eq!(
        body.versions.len(),
        MAX_VERSION_ENTRIES,
        "§6.1: the append-only log is bounded to the most recent 256 entries"
    );
    assert_eq!(
        body.version,
        4 + (MAX_VERSION_ENTRIES as u64 + 4),
        "the version keeps advancing while the log is windowed"
    );
    assert_eq!(
        body.versions.last().expect("a non-empty log")["version"],
        body.version,
        "the tail entry names the current version"
    );
}

/// §7 O5 `identical_redeclaration_does_not_bump_version` — a content-identical
/// repeat of a type or property declaration writes nothing: no version bump
/// and no second log entry (§3.4/§6.1).
#[test]
fn identical_redeclaration_does_not_bump_version() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("the first declaration lands");
    assert!(matches!(
        store
            .declare_ontology_type(OntologyEntity::Node, "Person")
            .expect("the repeat is a no-op"),
        OntologyDeclareOutcome::Unchanged { .. }
    ));

    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("the property lands");
    assert!(matches!(
        store
            .declare_ontology_property(
                OntologyEntity::Node,
                "Person",
                "email",
                OntologyValueType::String,
                false,
                None,
            )
            .expect("the repeat is a no-op"),
        OntologyPropertyDeclareOutcome::Unchanged { .. }
    ));

    let body = store.ontology_registry();
    assert_eq!(body.version, 2, "§6.1: no-op repeats do not bump");
    assert_eq!(body.versions.len(), 2, "§3.4: no-op repeats append nothing");
    assert!(body.versions.iter().all(|entry| entry["op"] == "add"));
}

/// §7 O5 `tombstone_blocks_new_instances_keeps_reads` — a tombstone marks the
/// type `deprecated`, refuses **new** instances, keeps existing instance reads
/// and leaves the registry valid; the log records `op:"tombstone"` (§6.3).
#[test]
fn tombstone_blocks_new_instances_keeps_reads() {
    let (store, _wiki, doc) = fixture(&["n1", "n2"]);
    declare_type_property(&store, "email", OntologyValueType::String, false, None);
    let mut supplied = std::collections::BTreeMap::new();
    supplied.insert("email".to_string(), serde_json::json!("a@b"));
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &supplied,
        )
        .expect("the annotation lands");

    let version_before = store.ontology_registry().version;
    store
        .tombstone_ontology_type(OntologyEntity::Node, "Person")
        .expect("the tombstone is accepted");

    let body = store.ontology_registry();
    assert_eq!(
        body.version,
        version_before + 1,
        "§6.3: a tombstone is a versioned registry mutation"
    );
    assert_eq!(
        body.versions.last().expect("a log entry")["op"],
        "tombstone"
    );
    assert!(
        body.node_types[0]["deprecated"].as_bool().unwrap_or(false),
        "the declaration carries the tombstone marker"
    );
    assert!(body.valid, "§6.3: a tombstone keeps the registry valid");
    assert_eq!(body.counts.node_types, 1);

    // Existing instance reads still work.
    let stored = read_one(&store, &doc, "n1");
    assert_eq!(
        stored.properties.get("email"),
        Some(&serde_json::json!("a@b")),
        "§6.3: existing instances remain readable"
    );

    // New instances are refused.
    let err = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n2"),
            &supplied,
        )
        .expect_err("a tombstoned type refuses new instances");
    assert!(
        matches!(
            err,
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ),
        "the tombstone refusal is a 400 validation_error: {err:?}"
    );

    // A second tombstone is a no-op.
    store
        .tombstone_ontology_type(OntologyEntity::Node, "Person")
        .expect("the repeat tombstone is a no-op");
    assert_eq!(
        store.ontology_registry().version,
        version_before + 1,
        "§6.3: a repeat tombstone does not bump"
    );
}

/// §7 O5 `hard_remove_with_instances_is_refused` — a hard remove is refused
/// while any instance of the type exists; with zero instances it removes the
/// declaration and logs the migration; there is no drop route for constraints.
#[test]
fn hard_remove_with_instances_is_refused() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("the type lands");
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &std::collections::BTreeMap::new(),
        )
        .expect("the annotation lands");

    let version_before = store.ontology_registry().version;
    let err = store
        .hard_remove_ontology_type(OntologyEntity::Node, "Person")
        .expect_err("a type with instances cannot be hard-removed");
    assert!(
        matches!(
            err,
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ),
        "the refusal is a 400 validation_error: {err:?}"
    );
    let body = store.ontology_registry();
    assert_eq!(body.version, version_before, "the refusal lands nothing");
    assert_eq!(body.counts.node_types, 1, "the declaration is unmoved");

    // The zero-instance path removes the declaration and records the event.
    store
        .declare_ontology_type(OntologyEntity::Node, "Temporary")
        .expect("a fresh type lands");
    store
        .hard_remove_ontology_type(OntologyEntity::Node, "Temporary")
        .expect("a type with no instances can be removed");
    let body = store.ontology_registry();
    assert_eq!(
        body.versions.last().expect("a log entry")["op"],
        "tombstone"
    );
    assert!(
        !body.node_types.iter().any(|t| t["name"] == "Temporary"),
        "the hard remove drops the declaration"
    );

    // §5.4: no drop route exists for constraints (or types).
    for (verb_path, _) in route_bijection() {
        assert!(
            !verb_path.to_ascii_lowercase().contains("drop"),
            "§5.4: no ontology drop route may exist, found {verb_path:?}"
        );
    }
}

/// M1 — the **measured** native constraint set: `SHOW CONSTRAINTS`'s `name`
/// column over the store's own engine. The migration's drop is only claimed if
/// this set loses the compiled name, so no test can pass on the record alone.
fn native_constraint_names(store: &RelateStore) -> Vec<String> {
    let mut c = store.engine().connection().expect("a connection");
    let result = c.query("SHOW CONSTRAINTS").expect("SHOW CONSTRAINTS runs");
    let index = result
        .header
        .columns
        .iter()
        .position(|column| column == "name")
        .expect("SHOW CONSTRAINTS carries a name column");
    result
        .rows
        .iter()
        .filter_map(|row| row[index].as_string().map(str::to_string))
        .collect()
}

/// §7 O5/M1 `hard_remove_with_zero_instances_drops_the_constraint_and_bumps_schema`
/// — the breaking migration, measured at the native layer: the compiled
/// `ont_*` constraint is **gone from `SHOW CONSTRAINTS`**, the reserved seven
/// survive, `GET /ontology` serves the bumped `registrySchemaVersion` and the
/// zeroed counts, the dated migration record states old/new and each drop, and
/// a fresh duplicate write is accepted afterwards — the drop is real, not
/// `inert`.
#[test]
fn hard_remove_with_zero_instances_drops_the_constraint_and_bumps_schema() {
    let (store, _wiki, doc) = fixture(&["n1", "n2"]);
    declare_person_email(&store);
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the unique constraint lands");
    let compiled = constraint_name("Person", "email", OntologyConstraintKind::Unique);
    assert!(
        native_constraint_names(&store).contains(&compiled),
        "§5.3: the declaration compiled the native constraint {compiled:?}"
    );
    assert_eq!(
        store.registry_schema_version(),
        REGISTRY_SCHEMA_VERSION,
        "§6.1: an un-migrated store carries the base record format"
    );

    store
        .hard_remove_ontology_type(OntologyEntity::Node, "Person")
        .expect("a zero-instance type can be hard-removed");

    // (b) the native constraint is dropped, and only it: the reserved seven
    // are all still there.
    let remaining = native_constraint_names(&store);
    assert!(
        !remaining.contains(&compiled),
        "§6.3: the compiled constraint must be dropped first, found {remaining:?}"
    );
    let mut reserved_sorted = remaining.clone();
    reserved_sorted.sort();
    let mut expected: Vec<String> = constraint_names();
    expected.sort();
    assert_eq!(
        reserved_sorted, expected,
        "§5.5: the reserved seven are never dropped by a migration"
    );

    // (c)/(f) the served body reflects the bump, the counts and the log.
    let body = store.ontology_registry();
    assert_eq!(
        body.registry_schema_version, REGISTRY_SCHEMA_VERSION_MIGRATED,
        "§6.3: the migration bumps registrySchemaVersion by 1"
    );
    assert_eq!(body.counts.node_types, 0);
    assert_eq!(body.counts.properties, 0);
    assert_eq!(body.counts.constraints, 0);
    assert_eq!(
        body.versions.last().expect("a log entry")["op"],
        "tombstone",
        "§6.1: the version log keeps its closed add/tombstone vocabulary"
    );
    assert!(
        body.valid,
        "§6.4: a completed migration leaves a valid registry"
    );

    // (d) the durable migration record, in full.
    let migrations = store.ontology_migrations();
    assert_eq!(
        migrations.len(),
        1,
        "§6.3: one breaking migration, one record"
    );
    let record = &migrations[0];
    assert_eq!(record.kind, OntologyMigrationKind::HardRemove);
    assert_eq!(record.schema_version_from, REGISTRY_SCHEMA_VERSION);
    assert_eq!(record.schema_version_to, REGISTRY_SCHEMA_VERSION_MIGRATED);
    assert_eq!(
        record.version, body.version,
        "§6.3: the record names the ontologyVersion it landed at"
    );
    assert!(!record.at.is_empty(), "§6.3: the record is dated");
    assert_eq!(record.removed.removed_type.name, "Person");
    assert_eq!(record.removed.properties.len(), 1);
    assert_eq!(record.removed.properties[0].name, "email");
    assert_eq!(record.removed.constraints.len(), 1);
    assert_eq!(record.removed.constraints[0].name, compiled);
    assert_eq!(
        record.removed.native_constraints,
        vec![OntologyConstraintDrop {
            name: compiled.clone(),
            outcome: OntologyConstraintDropOutcome::Dropped,
            detail: None,
        }],
        "§6.3: the measured drop is recorded as Dropped, never a faked claim"
    );

    // Real, not recorded-only: with the type and property re-declared but the
    // constraint *not*, the same value twice is accepted — the native
    // constraint that used to reject it is gone.
    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("the type re-declares");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("the property re-declares");
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &with_email("dup"),
        )
        .expect("the first write lands");
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n2"),
            &with_email("dup"),
        )
        .expect("§6.3: the dropped constraint no longer rejects a fresh duplicate write");
}

/// §7 O5/M1 `hard_remove_migration_record_is_durable` — the bumped
/// `registrySchemaVersion`, the dated migration record and the **native** drop
/// all survive a durable close/reopen (a format-2 store is readable by this
/// build), and a second migration on the already-migrated store records
/// `2 → 2` rather than minting a format the reader would refuse.
#[test]
fn hard_remove_migration_record_is_durable() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    let compiled = constraint_name("Person", "email", OntologyConstraintKind::Unique);
    let record;
    let body_version;
    {
        let store = RelateStore::open_path(path, 4).expect("the durable store opens");
        declare_person_email(&store);
        store
            .declare_ontology_constraint(
                OntologyEntity::Node,
                "Person",
                "email",
                OntologyConstraintKind::Unique,
            )
            .expect("the unique constraint lands");
        assert!(native_constraint_names(&store).contains(&compiled));
        store
            .hard_remove_ontology_type(OntologyEntity::Node, "Person")
            .expect("the migration commits");
        assert!(!native_constraint_names(&store).contains(&compiled));
        record = store
            .ontology_migrations()
            .last()
            .expect("the migration record")
            .clone();
        body_version = store.ontology_registry().version;
    }

    let reopened = RelateStore::open_path(path, 4).expect("a format-2 store reopens");
    let body = reopened.ontology_registry();
    assert!(
        body.valid,
        "§6.4: a migrated registry is readable, not degraded: {:?}",
        body.errors
    );
    assert_eq!(
        body.registry_schema_version, REGISTRY_SCHEMA_VERSION_MIGRATED,
        "§6.3: the durable reopen keeps the bumped record format"
    );
    assert_eq!(
        reopened.registry_schema_version(),
        REGISTRY_SCHEMA_VERSION_MIGRATED
    );
    assert_eq!(body.version, body_version, "§6.1: the version is durable");
    assert_eq!(body.counts.node_types, 0);
    assert_eq!(body.counts.constraints, 0);
    let migrations = reopened.ontology_migrations();
    assert_eq!(migrations.len(), 1);
    assert_eq!(
        migrations[0], record,
        "§6.3: the migration record survives the reopen byte-identically"
    );
    let names = native_constraint_names(&reopened);
    assert!(
        !names.contains(&compiled),
        "§6.3: the DDL drop is durable, found {names:?}"
    );
    for name in constraint_names() {
        assert!(names.contains(&name), "§5.5: {name:?} survives a reopen");
    }

    // A second breaking migration on the already-migrated store: the format
    // cannot move past what this build reads, so it records `2 → 2` and the
    // store stays readable — the trap this rule exists to prevent.
    reopened
        .declare_ontology_type(OntologyEntity::Relationship, "Temporary")
        .expect("a fresh relationship type lands");
    reopened
        .declare_ontology_property(
            OntologyEntity::Relationship,
            "Temporary",
            "label",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("its property lands");
    reopened
        .declare_ontology_constraint(
            OntologyEntity::Relationship,
            "Temporary",
            "label",
            OntologyConstraintKind::Unique,
        )
        .expect("its unique constraint lands");
    reopened
        .hard_remove_ontology_type(OntologyEntity::Relationship, "Temporary")
        .expect("the second migration commits");
    let second = reopened
        .ontology_migrations()
        .last()
        .expect("the second record")
        .clone();
    assert_eq!(second.schema_version_from, REGISTRY_SCHEMA_VERSION_MIGRATED);
    assert_eq!(
        second.schema_version_to, REGISTRY_SCHEMA_VERSION_MIGRATED,
        "§6.1: no format is minted beyond what this build reads"
    );
    drop(reopened);

    let again = RelateStore::open_path(path, 4).expect("the twice-migrated store reopens");
    let body = again.ontology_registry();
    assert!(
        body.valid,
        "§6.4: the second migration never makes the store unreadable: {:?}",
        body.errors
    );
    assert_eq!(
        body.registry_schema_version,
        REGISTRY_SCHEMA_VERSION_MIGRATED
    );
    assert_eq!(again.ontology_migrations().len(), 2);
}

/// M1 control — a migration is **not** a licence to touch the reserved seven:
/// the native constraint set is exactly the seven before and after, and a hard
/// remove aimed at a reserved name refuses (there is no declaration to remove).
#[test]
fn a_migration_never_touches_the_reserved_seven() {
    let (store, _wiki, _doc) = fixture(&["n1"]);
    let mut before: Vec<String> = constraint_names();
    before.sort();
    let mut measured: Vec<String> = native_constraint_names(&store);
    measured.sort();
    assert_eq!(measured, before, "§1.4: exactly the seven at open");

    declare_person_email(&store);
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the unique constraint lands");
    store
        .hard_remove_ontology_type(OntologyEntity::Node, "Person")
        .expect("the migration commits");

    let mut after: Vec<String> = native_constraint_names(&store);
    after.sort();
    assert_eq!(
        after, before,
        "§5.5: the reserved seven are byte-identical before and after a migration"
    );

    let err = store
        .hard_remove_ontology_type(OntologyEntity::Node, "Wiki")
        .expect_err("a reserved name is never a declared type");
    assert!(
        matches!(
            err,
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ),
        "§5.5: the refusal is a 400 validation_error: {err:?}"
    );
    let mut still: Vec<String> = native_constraint_names(&store);
    still.sort();
    assert_eq!(still, before, "§1.4: the seven are unmoved by the refusal");
}

/// §7 O5 `boot_detects_orphaned_annotation_and_reads_degraded` — a durable
/// reopen detects (1)-(4) of §6.4. An orphaned annotation is data
/// inconsistency: the engine opens `Degraded`, the registry reads `valid:false`
/// with the orphan in `errors`, instance writes refuse `503
/// engine_unavailable`, declarations stay allowed (repair), and the orphan is
/// reported, never silently deleted.
#[test]
fn boot_detects_orphaned_annotation_and_reads_degraded() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    let doc_id;
    {
        let store = RelateStore::open_path(path, 4).expect("the durable store opens");
        let wiki = store.create_wiki("W").expect("wiki").wiki_id;
        let doc = store
            .create_document(&wiki, "T", &[], None)
            .expect("document")
            .document_id;
        let graph = graph_with(&doc, vec![content_node(&doc, "n1", "v")], Vec::new());
        let current = store.get_document(&doc).unwrap().unwrap();
        store
            .update_document(&doc, &graph, &[], current.revision)
            .expect("the graph lands");
        store
            .declare_ontology_type(OntologyEntity::Node, "Person")
            .expect("the type lands");
        store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &node_identity(&doc, "n1"),
                &std::collections::BTreeMap::new(),
            )
            .expect("the annotation lands");
        // Rewrite n1 away: the annotation's identity is now gone.
        let before = store.get_document(&doc).unwrap().unwrap();
        let rewritten = graph_with(&doc, vec![content_node(&doc, "n2", "v")], Vec::new());
        store
            .update_document(&doc, &rewritten, &[], before.revision)
            .expect("the rewrite lands");
        doc_id = doc;
    }

    let reopened = RelateStore::open_path(path, 4).expect("a readable registry reopens");
    let body = reopened.ontology_registry();
    assert!(
        !body.valid,
        "§6.4: an orphaned annotation is data inconsistency"
    );
    assert!(
        body.errors.iter().any(|e| e.contains("orphaned")),
        "§6.4: GET /ontology reports the orphan; errors={:?}",
        body.errors
    );
    assert_eq!(body.counts.node_types, 1, "the registry is still served");

    let summary = reopened.ontology_status();
    assert!(!summary.valid);
    let status = reopened.get_engine_status_with(true);
    assert_eq!(
        status.state,
        gnosis::EngineState::Degraded,
        "§6.5: an invalid registry never reads Ready"
    );
    assert_eq!(
        status.last_error.as_deref(),
        Some("the ontology registry is invalid"),
        "§6.5: the third fixed lastError sentence"
    );
    let report = gnosis::status::health(&status, &summary);
    assert_eq!(report.state, gnosis::EngineState::Degraded);
    assert!(!report.ontology.valid);

    // Instance writes refuse 503 engine_unavailable (the identity exists, so
    // only the invalid registry can cause the refusal).
    let err = reopened
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc_id, "n2"),
            &std::collections::BTreeMap::new(),
        )
        .expect_err("instance writes refuse on an invalid registry");
    assert!(matches!(
        err,
        gnosis::relate::SpikeError::Store(StoreError::EngineUnavailable)
    ));

    // Declarations remain allowed (the repair path).
    reopened
        .declare_ontology_type(OntologyEntity::Node, "Repair")
        .expect("a declaration is still allowed so an operator can repair");
    assert_eq!(reopened.ontology_registry().counts.node_types, 2);

    // Reported, never silently deleted: the orphan annotation still reads.
    let (items, total) = reopened
        .list_ontology_instances("Person", 1, 20, None, None)
        .expect("the orphan annotation is still served");
    assert_eq!(total, 1);
    assert_eq!(items.len(), 1);
}

/// §7 O5 `status_reports_ontology_version_and_counts` — the status projection is
/// `{version, valid, counts}` from the registry; an empty registry projects
/// zeros and `health(status, ontology)` carries the summary verbatim.
#[test]
fn status_reports_ontology_version_and_counts() {
    let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
    assert_eq!(
        store.ontology_status(),
        OntologyStatus::empty(),
        "§6.5: an empty registry projects version 0/valid/zero counts"
    );

    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("node type");
    store
        .declare_ontology_type(OntologyEntity::Relationship, "Employment")
        .expect("relationship type");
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
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("constraint");

    let summary = store.ontology_status();
    assert_eq!(summary.version, 4);
    assert!(summary.valid);
    assert_eq!(
        summary.counts,
        OntologyCounts {
            node_types: 1,
            relationship_types: 1,
            properties: 1,
            constraints: 1,
        }
    );

    let status = store.get_engine_status_with(true);
    let report = gnosis::status::health(&status, &summary);
    assert_eq!(
        report.ontology, summary,
        "the summary is projected verbatim"
    );
    let json = serde_json::to_value(&report).expect("HealthReport is Serialize");
    assert_eq!(
        json["ontology"],
        serde_json::json!({
            "version": 4,
            "valid": true,
            "counts": {
                "nodeTypes": 1,
                "relationshipTypes": 1,
                "properties": 1,
                "constraints": 1
            }
        }),
        "§6.5: the additive key's camelCase shape"
    );
}

/// §7 O5 `status_is_never_ready_on_an_invalid_registry` — data inconsistency
/// (§6.4 item 3) downgrades the producer's state to `Degraded` with the fixed
/// sentence; `health` stays a faithful projection; instance writes refuse 503
/// and declarations remain allowed.
#[test]
fn status_is_never_ready_on_an_invalid_registry() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("the type lands");
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &std::collections::BTreeMap::new(),
        )
        .expect("the annotation lands");
    // Adding a required property with no default leaves the existing annotation
    // missing a required value: §6.4 item (3), data inconsistency.
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::String,
            true,
            None,
        )
        .expect("the declaration itself is accepted");

    let summary = store.ontology_status();
    assert!(!summary.valid, "§6.4: the registry is invalid");
    assert!(
        store
            .ontology_registry()
            .errors
            .iter()
            .any(|e| e.contains("required")),
        "the finding names the missing required property"
    );

    let status = store.get_engine_status_with(true);
    assert_eq!(
        status.state,
        gnosis::EngineState::Degraded,
        "§6.5: valid:false never reads Ready"
    );
    assert_eq!(
        status.last_error.as_deref(),
        Some("the ontology registry is invalid")
    );
    let report = gnosis::status::health(&status, &summary);
    assert_eq!(
        report.state,
        gnosis::EngineState::Degraded,
        "the producer performs the downgrade; health stays faithful"
    );

    let err = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &std::collections::BTreeMap::new(),
        )
        .expect_err("instance writes refuse on an invalid registry");
    assert!(matches!(
        err,
        gnosis::relate::SpikeError::Store(StoreError::EngineUnavailable)
    ));

    // Declarations remain allowed (the repair path), even while invalid.
    store
        .declare_ontology_type(OntologyEntity::Node, "Repair")
        .expect("a declaration is still allowed");
}

// ---------------------------------------------------------------------------
// O6 — the route bijection, the six appended rows and the unmoved closed sets
// (spec §3.1, §7 O6, §8 R9, condition C-7)
// ---------------------------------------------------------------------------

/// The exact 22 landed rows, in order and spelling, before the ontology family.
/// This table is the reserved record §1.6 freezes: no ontology unit may move,
/// rename or reorder one of them.
const PRE_ONTOLOGY_ROWS: [(&str, &str); 22] = [
    ("POST /documents", "create_document"),
    ("GET /documents/:id", "get_document"),
    ("POST /documents/:id/update", "update_document"),
    ("DELETE /documents/:id", "delete_document"),
    ("POST /documents/:id/publish", "publish_document"),
    ("POST /documents/:id/unpublish", "unpublish_document"),
    ("POST /documents/:id/archive", "archive_document"),
    ("GET /documents", "list_documents"),
    ("POST /wikis", "create_wiki"),
    ("GET /wikis/:id", "get_wiki"),
    ("GET /wikis", "list_wikis"),
    ("POST /rag/query", "rag_query"),
    ("GET /rag/stream", "rag_stream"),
    ("GET /engine/status", "engine_status"),
    ("GET /changes", "changes_feed"),
    ("GET /wikis/:id/nodes", "list_wiki_nodes"),
    ("GET /wikis/:id/edges", "list_wiki_edges"),
    ("POST /graph/communities", "declare_community_handler"),
    (
        "POST /graph/communities/:id/summary",
        "update_community_summary_handler",
    ),
    ("POST /graph/entities/resolve", "resolve_entities_handler"),
    ("POST /graph/facts/merge", "merge_facts_handler"),
    ("POST /engine/maintenance", "engine_maintenance_handler"),
];

/// The six ontology rows, appended after row 22 in the spec's order (§3.1
/// rows 23–28). Each handler name is distinct, and the two instances rows share
/// one path but carry distinct verbs and handlers.
const ONTOLOGY_ROWS: [(&str, &str); 6] = [
    ("GET /ontology", "ontology_read_handler"),
    ("POST /ontology/types", "declare_ontology_type_handler"),
    (
        "POST /ontology/properties",
        "declare_ontology_property_handler",
    ),
    (
        "POST /ontology/constraints",
        "declare_ontology_constraint_handler",
    ),
    ("GET /ontology/instances", "list_ontology_instances_handler"),
    (
        "POST /ontology/instances",
        "assign_ontology_instance_handler",
    ),
];

/// §7 O6 `route_bijection_appends_six_rows` — the table is 28 rows: rows 1–22
/// keep their exact order/spelling, rows 23–28 are the six ontology rows in the
/// spec's order, and every handler is pairwise distinct (the O4 insertion of the
/// constraint row does not disturb the identities).
#[test]
fn route_bijection_appends_six_rows() {
    let table = route_bijection();
    assert_eq!(
        table.len(),
        PRE_ONTOLOGY_ROWS.len() + ONTOLOGY_ROWS.len(),
        "§3.1: 22 + 6 = 28 rows"
    );

    // Rows 1–22: exact, positional equality (order AND spelling).
    assert_eq!(
        &table[..PRE_ONTOLOGY_ROWS.len()],
        &PRE_ONTOLOGY_ROWS[..],
        "§1.6/C-2: the 22 reserved rows never move, rename or reorder"
    );

    // Rows 23–28: the six ontology rows, appended in the spec's order.
    assert_eq!(
        &table[PRE_ONTOLOGY_ROWS.len()..],
        &ONTOLOGY_ROWS[..],
        "§3.1: the six ontology rows are APPENDED in rows 23–28's order"
    );

    // The handler bijection holds over the whole 28-row table.
    let mut handlers: Vec<&str> = Vec::new();
    for (verb_path, handler) in table {
        assert!(
            !handlers.contains(handler),
            "§2.3: handler {handler} of {verb_path} is duplicated, so the table is not a bijection"
        );
        handlers.push(handler);
    }
    assert_eq!(handlers.len(), 28);

    // The six ontology handlers are pairwise distinct from each other and from
    // every landed handler (C-7's "pairwise distinct" clause).
    for (_, ontology_handler) in ONTOLOGY_ROWS {
        let count = table
            .iter()
            .filter(|(_, handler)| *handler == ontology_handler)
            .count();
        assert_eq!(count, 1, "C-7: {ontology_handler} names exactly one row");
        assert!(
            !PRE_ONTOLOGY_ROWS
                .iter()
                .any(|(_, handler)| *handler == ontology_handler),
            "C-7: {ontology_handler} is a new, distinct handler"
        );
    }

    // The `(verb, path)` keys are pairwise distinct: `/ontology/instances`
    // carries GET and POST, which are two rows, not one duplicated row.
    let mut verb_paths: Vec<&str> = Vec::new();
    for (verb_path, _) in table {
        assert!(
            !verb_paths.contains(verb_path),
            "§3.1: the verb+path key {verb_path} is duplicated"
        );
        verb_paths.push(verb_path);
    }

    // §1.5's reserved count is still 22, and the ontology family is exactly 6.
    assert_eq!(RESERVED_ROUTE_COUNT, 22);
    assert_eq!(table.len(), RESERVED_ROUTE_COUNT + 6);

    // §5.4: no drop route, ever.
    for (verb_path, _) in table {
        assert!(
            !verb_path.to_ascii_lowercase().contains("drop"),
            "§5.4: no ontology drop route may exist, found {verb_path:?}"
        );
    }
}

/// §7 O6 `engine_endpoints_and_wire_codes_unmoved` — `ENGINE_ENDPOINTS` is 11
/// rows in its landed order (and none is an ontology row), and `code_table()` is
/// the same 22 codes in the same order. The six ontology routes add no CRUD
/// method, no wire code, no `StoreError` variant and no §11 row (§3.6, C-8).
#[test]
fn engine_endpoints_and_wire_codes_unmoved() {
    use CrudMethod::*;

    // --- ENGINE_ENDPOINTS: exactly the 11 CRUD paths, verbatim, in order ------
    assert_eq!(
        ENGINE_ENDPOINTS.len(),
        11,
        "§1.5: ENGINE_ENDPOINTS stays 11"
    );
    let expected_endpoints = [
        ("POST /documents", CreateDocument),
        ("GET /documents/:id", GetDocument),
        ("POST /documents/:id/update", UpdateDocument),
        ("DELETE /documents/:id", DeleteDocument),
        ("POST /documents/:id/publish", PublishDocument),
        ("POST /documents/:id/unpublish", UnpublishDocument),
        ("POST /documents/:id/archive", ArchiveDocument),
        ("GET /documents", ListDocuments),
        ("POST /wikis", CreateWiki),
        ("GET /wikis/:id", GetWiki),
        ("GET /wikis", ListWikis),
    ];
    assert_eq!(
        ENGINE_ENDPOINTS,
        &expected_endpoints[..],
        "§1.5/C-2: the 11 CRUD rows and their method tokens are unmoved"
    );
    for (verb_path, _) in ENGINE_ENDPOINTS {
        assert!(
            !verb_path.contains("/ontology"),
            "§3.6: no ontology route is a CRUD endpoint, found {verb_path:?}"
        );
    }

    // --- the 22-code table, byte-identical and in order -----------------------
    let expected_codes = [
        "not_found",
        "wiki_not_found",
        "validation_error",
        "conflict",
        "doc_in_use",
        "invalid_state",
        "unresolved_reference",
        "engine_unavailable",
        "engine_error",
        "trace_unavailable",
        "hop_limit_exceeded",
        "cycle_detected",
        "embedding_unavailable",
        "vector_index_unavailable",
        "lexical_index_unavailable",
        "reranker_unavailable",
        "compression_failed",
        "hyde_generation_failed",
        "multi_query_expansion_failed",
        "community_not_found",
        "sub_task_dag_failed",
        "persistence_unavailable",
    ];
    let codes = code_table();
    assert_eq!(
        RESERVED_WIRE_CODE_COUNT, 22,
        "§1.5: the wire-code count is frozen at 22"
    );
    assert_eq!(codes.len(), expected_codes.len(), "§1.5: 22 rows");
    for (row, expected) in codes.iter().zip(expected_codes) {
        assert_eq!(
            row.code, expected,
            "§1.5/C-2: the 22nd-row fold is in force and no code moved"
        );
        assert!(
            !row.variant_name.is_empty() && !row.display.is_empty(),
            "§5: every row carries a variant name and a display label"
        );
    }

    // --- no ontology wire code and no new §11 row ----------------------------
    for row in codes {
        let lower = row.code.to_ascii_lowercase();
        assert!(
            !lower.contains("ontolog"),
            "§3.6: the ontology family adds no wire code, found {:?}",
            row.code
        );
    }
}

/// M1 — the readable-range guard: a store whose recorded format is **beyond**
/// what this build reads is the §6.4 data inconsistency (`valid:false` with the
/// range named), never a silent accept. The migration's range acceptance must
/// not become an "any integer is fine" path.
#[test]
fn a_format_beyond_this_build_is_data_inconsistency() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    {
        let store = RelateStore::open_path(path, 4).expect("the durable store opens");
        let mut c = store.engine().connection().expect("a connection");
        c.query(&format!(
            "MATCH (m:Meta {{name: '{}'}}) SET m.registry_schema_version = {}",
            "ontology_registry",
            REGISTRY_SCHEMA_VERSION_MIGRATED + 1
        ))
        .expect("the handed-in format lands");
    }

    let reopened = RelateStore::open_path(path, 4).expect("an unreadable format still opens");
    let body = reopened.ontology_registry();
    assert!(
        !body.valid,
        "§6.4: an unreadable record format is data inconsistency, not a silent accept"
    );
    assert_eq!(body.registry_schema_version, REGISTRY_SCHEMA_VERSION);
    assert!(
        body.errors
            .iter()
            .any(|error| error
                .contains("unsupported ontology registry schema version: expected 1..=2")),
        "§6.1: the error names the readable range, found {:?}",
        body.errors
    );
}
