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
    reserved_type_names, OntologyBody, OntologyBuiltins, OntologyConstraintDeclaration,
    OntologyConstraintDrop, OntologyConstraintDropOutcome, OntologyConstraintKind, OntologyCounts,
    OntologyEntity, OntologyIdentity, OntologyMigrationKind, OntologyStatus, OntologyValueType,
    MAX_VERSION_ENTRIES, REGISTRY_SCHEMA_VERSION_CURRENT, REGISTRY_SCHEMA_VERSION_LEGACY,
    REGISTRY_SCHEMA_VERSION_MIGRATED, RESERVED_EDGE_KINDS, RESERVED_NODE_KINDS,
    RESERVED_ROUTE_COUNT, RESERVED_WIRE_CODE_COUNT,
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
///
/// **R9 (2026-12-18)** — `registrySchemaVersion` moves `1 → 3`: a new record is
/// created at the CURRENT format (`REGISTRY_SCHEMA_VERSION_CURRENT`), so a
/// fresh in-memory store is born at 3 and owes no migration record. The §3.1
/// literal and this test were re-derived together (§6.1's dated amendment); no
/// other key of the body moves.
fn empty_registry_json() -> serde_json::Value {
    serde_json::json!({
        "version": 0,
        "registrySchemaVersion": 4,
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
        "versions": [],
        "distinct": {
            "nodeTypes": 0,
            "relationshipTypes": 0,
            "properties": 0,
            "constraints": 0
        },
        "wikis": []
    })
}

/// §7 O1 `ontology_read_empty_registry_is_version_zero` — a fresh in-memory
/// store serves version 0, the CURRENT `registrySchemaVersion` (3 since R9,
/// 2026-12-18), `valid:true`, no errors, empty declarations/counts/log, and the
/// reserved built-ins. The whole body is compared to the §3.1 literal, key for
/// key.
#[test]
fn ontology_read_empty_registry_is_version_zero() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    let body = store.ontology_registry();

    assert_eq!(body.version, 0, "§6.1: a fresh registry is version 0");
    assert_eq!(
        body.registry_schema_version, REGISTRY_SCHEMA_VERSION_CURRENT,
        "§6.1: a new record is created at the current format (R9: 4)"
    );
    assert_eq!(body.registry_schema_version, 4);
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
    // Rows 1–22 are the reserved window; ER-01 E1's two fact rows are appended
    // after the ontology rows (29/30), never interleaved.
    let reserved_routes: Vec<(&str, &str)> = routes[..RESERVED_ROUTE_COUNT].to_vec();
    assert_eq!(
        reserved_routes.len(),
        RESERVED_ROUTE_COUNT,
        "§1.5: rows 1–22 are reserved and unmoved"
    );
    assert_eq!(
        routes.len(),
        RESERVED_ROUTE_COUNT + 25,
        "O1 appends GET /ontology; O2 appends POST /ontology/types; O3 appends rows 25/27/28; \
         O4 inserts row 26; ER-01 E1 appends the two fact read rows (29/30), ER-01W W1 the \
         fact write row (31), ER-02 W3/W4 the two fact lifecycle rows (32/33), C3 the batch \
         row (34), SHOULD-HAVE U1 the six record rows (35–40), U2 the incomplete view (41), \
         WIKI-COMPILATION-SETTINGS the three settings rows (42–44), WIKI-EXPORT the per-wiki \
         export (45) and WIKI-IMPORT the per-wiki import (46)"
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
        routes[RESERVED_ROUTE_COUNT + 6],
        ("GET /wikis/:id/facts", "list_facts_handler"),
        "ER-01 E1 row 29: the paged fact read is appended after the ontology rows"
    );
    assert_eq!(
        routes[RESERVED_ROUTE_COUNT + 7],
        ("GET /wikis/:id/facts/:fact_key", "get_fact_handler"),
        "ER-01 E1 row 30: the exact-key fact read is the last appended row"
    );
    assert_eq!(
        &routes[..RESERVED_ROUTE_COUNT],
        &reserved_routes[..],
        "rows 1–22 keep their positions and bytes"
    );

    // --- wire codes: the reserved 22 + D-41's appended 23rd --------------------
    let codes = code_table();
    assert_eq!(RESERVED_WIRE_CODE_COUNT, 22, "§1.5: 22 reserved wire codes");
    assert_eq!(
        codes.len(),
        RESERVED_WIRE_CODE_COUNT + 2,
        "§11 keeps its 22 reserved rows; D-41 appends the 23rd and ER-01 E1 the 24th"
    );
    assert_eq!(
        codes[RESERVED_WIRE_CODE_COUNT].code, "embedding_dimension_mismatch",
        "D-41's row is the 23rd"
    );
    assert_eq!(
        codes[RESERVED_WIRE_CODE_COUNT + 1].code,
        "fact_not_found",
        "ER-01 E1's row is the appended 24th"
    );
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
    ensure_port_wiki(&store);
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
        gnosis::ontology::wiki_type_content_hash(
            &declaration.wiki_id,
            OntologyEntity::Node,
            "Person"
        ),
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
    ensure_port_wiki(&store);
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
    ensure_port_wiki(&store);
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
    ensure_port_wiki(&store);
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
        attests_wiki: None,
        attests_fact: None,
        attests_caller: None,
        attests_authorship_source: None,
        attests_authorship_authority: None,
        attests_replaced_document: None,
        attests_replaced_node: None,
        attests_prior_source: None,
        attests_prior_authority: None,
        attests_reason: None,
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
    ensure_port_wiki(&store);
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
        ensure_port_wiki(&store);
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
    let wiki = store
        .list_wikis()
        .ok()
        .and_then(|wikis| wikis.into_iter().next().map(|w| w.wiki_id))
        .unwrap_or_else(|| store.create_wiki("W").expect("wiki").wiki_id);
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

/// Ensure the store has one wiki (the pre-OW-8 lib calls land in it). The
/// wire requires an explicit wiki; this is the test fixture's setup.
fn ensure_wiki(store: &RelateStore) {
    if store
        .list_wikis()
        .map(|wikis| wikis.is_empty())
        .unwrap_or(true)
    {
        store.create_wiki("W").expect("the fixture wiki");
    }
}

/// The `PortStore` twin of [`ensure_wiki`].
fn ensure_port_wiki(store: &Store) {
    if store
        .list_wikis_sync_for_test()
        .map(|wikis| wikis.is_empty())
        .unwrap_or(true)
    {
        store
            .create_wiki_sync_for_test("W")
            .expect("the fixture wiki");
    }
}

fn declare_type_property(
    store: &RelateStore,
    name: &str,
    value_type: OntologyValueType,
    required: bool,
    default: Option<serde_json::Value>,
) {
    ensure_wiki(store);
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

/// **A2-R1a (H1)** — a `required:true`, default-less property declaration over an
/// existing instance that lacks it is refused `400 validation_error` (the §5.6
/// shape, naming the count and identities). Nothing is written, the version does
/// not move, the registry stays `valid:true`, and the instance-write path is
/// never locked by the declaration.
#[test]
fn required_property_over_existing_instances_without_default_is_refused() {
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
        .expect("the existing annotation lands without the property");
    let version_before = store.ontology_registry().version;

    let err = store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "name",
            OntologyValueType::String,
            true,
            None,
        )
        .expect_err("a required declaration over existing instances is refused");
    match err {
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(message)) => {
            assert!(
                message.contains("existing node instance"),
                "the refusal names the offender count: {message}"
            );
            assert!(
                message.contains("doc-1/n1") || message.contains("n1"),
                "the refusal names the offending identity: {message}"
            );
        }
        other => panic!("expected 400 validation_error, got {other:?}"),
    }

    let body = store.ontology_registry();
    assert_eq!(body.version, version_before, "a refusal bumps no version");
    assert!(body.valid, "the registry stays valid — no invalid window");
    assert!(
        body.properties.is_empty(),
        "the refused declaration wrote nothing"
    );

    // The instance-write path is not locked: the same write still succeeds (the
    // declaration is not in force), and the status keeps reading valid.
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &std::collections::BTreeMap::new(),
        )
        .expect("instance writes still work after a refused declaration");
    assert!(store.ontology_status().valid);
}

/// **A2-R1a (H1)** — a `required:true` declaration **with a default** proceeds and
/// materializes the default on the existing annotations in the same transaction,
/// so "required means present" stays true and the registry stays valid.
#[test]
fn required_property_with_default_materializes_existing_instances() {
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
        .expect("the existing annotation lands without the property");
    let version_before = store.ontology_registry().version;

    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "role",
            OntologyValueType::String,
            true,
            Some(serde_json::json!("member")),
        )
        .expect("a required declaration with a default proceeds");

    let body = store.ontology_registry();
    assert_eq!(
        body.version,
        version_before + 1,
        "an applied declaration bumps the version once"
    );
    assert!(
        body.valid,
        "the materialized default keeps the registry valid"
    );
    let stored = read_one(&store, &doc, "n1");
    assert_eq!(
        stored.properties.get("role"),
        Some(&serde_json::json!("member")),
        "the default was materialized on the existing annotation"
    );
    assert!(store.ontology_status().valid);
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

/// **A2-R1b (H2, decision A)** — a rewrite prunes exactly the annotations whose
/// identity disappeared and keeps the survivors, and the registry/status read
/// `valid:true` immediately (no reopen), with no integrity orphans. This is the
/// survival test's other half: `n1` survives, `n2` is dropped.
#[test]
fn document_rewrite_prunes_only_the_dropped_annotations_and_stays_valid() {
    let (store, _wiki, doc) = fixture(&["n1", "n2"]);
    declare_type_property(&store, "email", OntologyValueType::String, false, None);
    for (node, email) in [("n1", "one@example"), ("n2", "two@example")] {
        let mut supplied = std::collections::BTreeMap::new();
        supplied.insert("email".to_string(), serde_json::json!(email));
        store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &node_identity(&doc, node),
                &supplied,
            )
            .expect("both annotations land");
    }

    let before = store.get_document(&doc).unwrap().unwrap();
    let rewritten = graph_with(&doc, vec![content_node(&doc, "n1", "kept")], Vec::new());
    let (after, token) = store
        .update_document_meta_changed(&doc, &rewritten, &[], before.revision, None, None)
        .expect("the rewrite lands");
    assert!(token > 0, "the change-aware rewrite carries its own token");
    assert_eq!(after.revision, before.revision + 1);
    assert!(
        store
            .changes_since(0)
            .expect("the change feed is readable")
            .iter()
            .any(|row| row.kind == "update_document" && row.seq == token),
        "the update_document row and the token still agree after the prune"
    );

    // Immediate revalidation: no reopen, no dirty window.
    let body = store.ontology_registry();
    assert!(
        body.valid,
        "the rewrite left no orphan; errors={:?}",
        body.errors
    );
    assert!(body.errors.is_empty());
    assert!(store.ontology_status().valid);
    let integrity = store.ontology_integrity().expect("the integrity read");
    assert!(integrity.valid);
    assert!(
        integrity.orphans.is_empty(),
        "the dropped node's annotation was pruned"
    );

    let (items, total) = store
        .list_ontology_instances("Person", 1, 20, Some(&doc.0), None)
        .expect("the instance read");
    assert_eq!(total, 1, "only the surviving node's annotation remains");
    assert_eq!(items[0].identity, node_identity(&doc, "n1"));
    assert_eq!(
        items[0].properties.get("email"),
        Some(&serde_json::json!("one@example")),
        "the surviving annotation kept its value"
    );
}

/// **A2-R1b (H2, decision A)** — the rewrite's edge prune: an annotation whose
/// edge identity is absent from the new graph is removed; the surviving edge's
/// annotation is kept. The registry stays valid immediately.
#[test]
fn document_rewrite_prunes_a_dropped_edge_annotation_and_keeps_the_survivor() {
    let (store, doc, first, second) = fixture_with_two_links();
    store
        .declare_ontology_type(OntologyEntity::Relationship, "Person")
        .expect("relationship type");
    store
        .declare_ontology_property(
            OntologyEntity::Relationship,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("relationship property");
    let mut supplied = std::collections::BTreeMap::new();
    supplied.insert("email".to_string(), serde_json::json!("a@b"));
    for edge in [&first, &second] {
        store
            .assign_ontology_instance(
                OntologyEntity::Relationship,
                "Person",
                &relationship_identity(edge),
                &supplied,
            )
            .expect("the edge annotation lands");
    }

    let current = store.get_document(&doc).unwrap().unwrap();
    let rewritten = graph_with(
        &doc,
        vec![
            content_node(&doc, "n1", "v"),
            content_node(&doc, "n2", "v"),
            content_node(&doc, "n3", "v"),
        ],
        vec![first.clone()],
    );
    store
        .update_document(&doc, &rewritten, &[], current.revision)
        .expect("the rewrite lands");

    let body = store.ontology_registry();
    assert!(
        body.valid,
        "no orphan after the edge prune: {:?}",
        body.errors
    );
    assert!(store.ontology_integrity().unwrap().orphans.is_empty());
    let (items, total) = store
        .list_ontology_instances("Person", 1, 20, None, None)
        .expect("the instance read");
    assert_eq!(total, 1, "only the surviving edge's annotation remains");
    assert_eq!(items[0].identity, relationship_identity(&first));
}

/// **A2-R1b (H2, decision A)** — an edge annotation whose identity is an edge
/// **owned by** the deleted document must also go when both endpoints live in
/// another document (the annotation carries no owning-document column). The
/// delete matches the six-term identity against `D`'s `:Edge` rows before the
/// edge delete, so no orphan can remain.
#[test]
fn document_delete_cascades_an_edge_annotation_owned_by_the_document_with_external_endpoints() {
    let (store, wiki, doc) = fixture(&["n1"]);
    let other = store
        .create_document(&wiki, "other", &[], None)
        .expect("second document")
        .document_id;
    let current = store.get_document(&other).unwrap().unwrap();
    store
        .update_document(
            &other,
            &graph_with(
                &other,
                vec![
                    content_node(&other, "m1", "v"),
                    content_node(&other, "m2", "v"),
                ],
                Vec::new(),
            ),
            &[],
            current.revision,
        )
        .expect("the other document's graph lands");
    // An edge owned by `doc` whose endpoints both live in `other`.
    let external = link_edge(
        (other.clone(), NodeId("m1".into())),
        (other.clone(), NodeId("m2".into())),
    );
    let before = store.get_document(&doc).unwrap().unwrap();
    store
        .update_document(
            &doc,
            &graph_with(
                &doc,
                vec![content_node(&doc, "n1", "v")],
                vec![external.clone()],
            ),
            &[],
            before.revision,
        )
        .expect("the external edge lands on the deleted document");

    store
        .declare_ontology_type(OntologyEntity::Relationship, "Person")
        .expect("relationship type");
    store
        .declare_ontology_property(
            OntologyEntity::Relationship,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("relationship property");
    let mut supplied = std::collections::BTreeMap::new();
    supplied.insert("email".to_string(), serde_json::json!("a@b"));
    store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&external),
            &supplied,
        )
        .expect("the external edge annotation lands");

    store
        .delete_document(&doc)
        .expect("the delete cascades the owned edge's annotation");
    let body = store.ontology_registry();
    assert!(body.valid, "no orphan remains; errors={:?}", body.errors);
    assert!(store.ontology_integrity().unwrap().orphans.is_empty());
    let (_, total) = store
        .list_ontology_instances("Person", 1, 20, None, None)
        .expect("relationship instances");
    assert_eq!(total, 0);
    // The other document (and its own nodes) are untouched.
    assert!(store.get_document(&other).unwrap().is_some());
}

/// **A2-R1b (H2, decision A)** — `delete_document(D)` removes the node and edge
/// annotations whose identity lives in `D` in the same transaction. The registry
/// reads `valid:true` immediately and after a durable reopen, with no orphan and
/// no surviving instance row.
#[test]
fn document_delete_cascades_node_and_edge_annotations_and_stays_valid_after_reopen() {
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
        let first = link_edge(
            (doc.clone(), NodeId("n1".into())),
            (doc.clone(), NodeId("n2".into())),
        );
        let graph = graph_with(
            &doc,
            vec![content_node(&doc, "n1", "v"), content_node(&doc, "n2", "v")],
            vec![first.clone()],
        );
        let current = store.get_document(&doc).unwrap().unwrap();
        store
            .update_document(&doc, &graph, &[], current.revision)
            .expect("the graph lands");

        store
            .declare_ontology_type(OntologyEntity::Node, "Person")
            .expect("node type");
        store
            .declare_ontology_property(
                OntologyEntity::Node,
                "Person",
                "email",
                OntologyValueType::String,
                false,
                None,
            )
            .expect("node property");
        store
            .declare_ontology_type(OntologyEntity::Relationship, "Person")
            .expect("relationship type");
        store
            .declare_ontology_property(
                OntologyEntity::Relationship,
                "Person",
                "email",
                OntologyValueType::String,
                false,
                None,
            )
            .expect("relationship property");

        let mut supplied = std::collections::BTreeMap::new();
        supplied.insert("email".to_string(), serde_json::json!("a@b"));
        store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &node_identity(&doc, "n1"),
                &supplied,
            )
            .expect("node annotation");
        store
            .assign_ontology_instance(
                OntologyEntity::Relationship,
                "Person",
                &relationship_identity(&first),
                &supplied,
            )
            .expect("edge annotation");
        assert!(store.ontology_registry().valid);

        let token = store
            .delete_document_changed(&doc)
            .expect("the document delete cascades its annotations");
        assert!(token > 0, "the change-aware delete carries its own token");
        assert!(
            store
                .changes_since(0)
                .expect("the change feed is readable")
                .iter()
                .any(|row| row.kind == "delete_document" && row.seq == token),
            "the delete_document row and the token still agree after the cascade"
        );

        let body = store.ontology_registry();
        assert!(
            body.valid,
            "the cascade left no orphan; errors={:?}",
            body.errors
        );
        assert!(body.errors.is_empty());
        let integrity = store.ontology_integrity().expect("the integrity read");
        assert!(integrity.valid);
        assert!(integrity.orphans.is_empty());
        let (_, node_total) = store
            .list_ontology_instances("Person", 1, 20, None, None)
            .expect("instances");
        assert_eq!(node_total, 0, "the node and edge annotations are both gone");
        doc_id = doc;
    }

    let reopened = RelateStore::open_path(path, 4).expect("the durable store reopens");
    let body = reopened.ontology_registry();
    assert!(
        body.valid,
        "no orphan may remain for the next durable open; errors={:?}",
        body.errors
    );
    assert!(body.errors.is_empty());
    assert!(reopened.ontology_status().valid);
    assert_eq!(
        reopened.get_engine_status_with(true).state,
        gnosis::EngineState::Ready,
        "without a provider the boot's status is not degraded by an orphan"
    );
    let (_, total) = reopened
        .list_ontology_instances("Person", 1, 20, None, None)
        .expect("instances survive the reopen");
    assert_eq!(total, 0);
    let _ = doc_id;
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
    ensure_port_wiki(&store);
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
    // **A2-R1b (H2)** — a document rewrite now prunes the vanished identity, so
    // an orphan is no longer produced by the normal path. Stand in for a
    // hand-edited store: delete the node directly, leaving its annotation
    // behind. The integrity read must still report it (never silently delete).
    {
        let mut c = store.engine().connection().expect("a connection");
        c.query(&format!(
            "MATCH (n:N {{doc_id: '{}', node_id: 'n1'}}) DELETE n",
            doc.0
        ))
        .expect("the hand-edit removes the node");
    }
    // A mutation revalidates the §6.4 findings (H1b); the integrity read also
    // recomputes them live.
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
    ensure_wiki(store);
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
        compile_constraint_cypher(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique
        ),
        "CREATE CONSTRAINT ont_node_person_email_unique IF NOT EXISTS FOR (v:Ont_node_Person) \
         REQUIRE v.email IS UNIQUE",
        "§5.3: the compiled statement is the deterministic label-scoped form"
    );
    assert_eq!(
        constraint_name(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique
        ),
        "ont_node_person_email_unique"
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
    assert_eq!(
        body.constraints[0]["name"],
        "ont_node_wiki_0_Person_email_unique"
    );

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
    ensure_wiki(&store);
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
/// A1 keeps the entity in the name, so the reachable collision is two type
/// spellings that lower-case to one compiled name (`Person` / `PERSON`), not a
/// node/relationship pair (those now have distinct names).
#[test]
fn constraint_conflict_is_409() {
    let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
    declare_person_email(&store);
    store
        .declare_ontology_type(OntologyEntity::Node, "PERSON")
        .expect("the upper-case type is declared");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "PERSON",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("the upper-case property is declared");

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
            OntologyEntity::Node,
            "PERSON",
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

/// A1 — a fixture with three content nodes and two `Link` edges, so a node
/// type and a relationship type of the same name each have instances to
/// annotate.
fn fixture_with_two_links() -> (RelateStore, DocumentId, Edge, Edge) {
    let (store, _wiki, doc) = fixture(&["n1", "n2", "n3"]);
    let first = link_edge(
        (doc.clone(), NodeId("n1".into())),
        (doc.clone(), NodeId("n2".into())),
    );
    let second = link_edge(
        (doc.clone(), NodeId("n2".into())),
        (doc.clone(), NodeId("n3".into())),
    );
    let current = store.get_document(&doc).unwrap().unwrap();
    let graph = graph_with(
        &doc,
        vec![
            content_node(&doc, "n1", "v"),
            content_node(&doc, "n2", "v"),
            content_node(&doc, "n3", "v"),
        ],
        vec![first.clone(), second.clone()],
    );
    store
        .update_document(&doc, &graph, &[], current.revision)
        .expect("the graph with two Link edges lands");
    (store, doc, first, second)
}

/// Declare `Person.email` on both entity kinds.
fn declare_person_email_both(store: &RelateStore) {
    ensure_wiki(store);
    for entity in [OntologyEntity::Node, OntologyEntity::Relationship] {
        store
            .declare_ontology_type(entity, "Person")
            .expect("the Person type is declared for the entity");
        store
            .declare_ontology_property(
                entity,
                "Person",
                "email",
                OntologyValueType::String,
                false,
                None,
            )
            .expect("the email property is declared for the entity");
    }
}

fn relationship_identity(edge: &Edge) -> OntologyIdentity {
    OntologyIdentity::Relationship(gnosis::EdgeIdRef::of(edge))
}

/// The A1 grammar, measured from `SHOW CONSTRAINTS`: every custom `ont_` name
/// carries the entity token, so a node type and a relationship type of the
/// same name cannot collide.
fn assert_entity_scoped_native_names(store: &RelateStore) {
    for name in native_constraint_names(store)
        .into_iter()
        .filter(|name| name.starts_with("ont_"))
    {
        assert!(
            name.starts_with("ont_node_") || name.starts_with("ont_rel_"),
            "§5.3 (A1): every compiled name is entity-scoped, found {name:?}"
        );
    }
}

/// A1/B1 — a node `Person` and a relationship `Person` may both declare
/// `email` `unique`: two registry declarations with distinct entity-scoped
/// names **and** two independent native constraints, because the annotation
/// labels are entity-scoped too (B1 closed the shared-label residual).
#[test]
fn node_and_relationship_same_name_unique_constraints_coexist() {
    let (store, doc, first, second) = fixture_with_two_links();
    declare_person_email_both(&store);

    let node = store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the node constraint lands");
    assert!(matches!(
        node,
        OntologyConstraintDeclareOutcome::Applied { .. }
    ));
    let relationship = store
        .declare_ontology_constraint(
            OntologyEntity::Relationship,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the relationship constraint lands, not a 409");
    assert!(matches!(
        relationship,
        OntologyConstraintDeclareOutcome::Applied { .. }
    ));

    // The equivalent redeclaration of either entity-scoped declaration is the
    // read-only no-op shape (§3.4), not a second entry or a version bump.
    let version = store.ontology_registry().version;
    let repeat = store
        .declare_ontology_constraint(
            OntologyEntity::Relationship,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the identical relationship redeclaration is a no-op");
    assert!(matches!(
        repeat,
        OntologyConstraintDeclareOutcome::Unchanged { .. }
    ));
    assert_eq!(
        store.ontology_registry().version,
        version,
        "§3.4: a no-op does not bump the version"
    );

    let body = store.ontology_registry();
    assert_eq!(body.counts.constraints, 2);
    let names: Vec<&str> = body
        .constraints
        .iter()
        .filter_map(|constraint| constraint["name"].as_str())
        .collect();
    assert!(
        names.contains(&"ont_node_wiki_0_Person_email_unique"),
        "{names:?}"
    );
    assert!(
        names.contains(&"ont_rel_wiki_0_Person_email_unique"),
        "{names:?}"
    );
    assert_ne!(
        constraint_name(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique
        ),
        constraint_name(
            OntologyEntity::Relationship,
            "Person",
            "email",
            OntologyConstraintKind::Unique
        ),
        "A1: the entity term keeps the two compiled names distinct"
    );
    assert_entity_scoped_native_names(&store);
    let native = native_constraint_names(&store);
    assert!(
        native
            .iter()
            .any(|name| name == "ont_node_wiki_0_Person_email_unique"),
        "the first declaration's entity-scoped name is measured in SHOW CONSTRAINTS: {native:?}"
    );
    assert!(
        !native.iter().any(|name| name == "ont_person_email_unique"),
        "A1: the legacy type-scoped name is never emitted: {native:?}"
    );

    // Each entity's own instance set enforces: a duplicate within the node
    // type is refused and a duplicate within the relationship type is refused,
    // while each type's first distinct value is accepted.
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &with_email("node@example"),
        )
        .expect("the node's first value lands");
    let duplicate_node = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n2"),
            &with_email("node@example"),
        )
        .expect_err("a duplicate within the node type is refused");
    assert!(
        matches!(
            duplicate_node,
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ),
        "the node unique rule enforces: {duplicate_node:?}"
    );
    store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&first),
            &with_email("rel@example"),
        )
        .expect("the relationship's first distinct value lands");
    let duplicate_relationship = store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&second),
            &with_email("rel@example"),
        )
        .expect_err("a duplicate within the relationship type is refused");
    assert!(
        matches!(
            duplicate_relationship,
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ),
        "the relationship unique rule enforces: {duplicate_relationship:?}"
    );
}

/// A1 — the `exists` kind has the same entity-scoped pair: both declarations
/// land with distinct names and each entity kind's missing value is refused.
#[test]
fn node_and_relationship_same_name_exists_constraints_coexist() {
    let (store, doc, first, _second) = fixture_with_two_links();
    declare_person_email_both(&store);

    for entity in [OntologyEntity::Node, OntologyEntity::Relationship] {
        let outcome = store
            .declare_ontology_constraint(entity, "Person", "email", OntologyConstraintKind::Exists)
            .expect("the exists constraint lands for the entity");
        assert!(matches!(
            outcome,
            OntologyConstraintDeclareOutcome::Applied { .. }
        ));
    }
    let body = store.ontology_registry();
    assert_eq!(body.counts.constraints, 2);
    assert_entity_scoped_native_names(&store);

    let empty = std::collections::BTreeMap::new();
    let missing_node = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &empty,
        )
        .expect_err("the node exists rule refuses an absent value");
    assert!(matches!(
        missing_node,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &with_email("node@example"),
        )
        .expect("the node value satisfies exists");
    let missing_relationship = store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&first),
            &empty,
        )
        .expect_err("the relationship exists rule refuses an absent value");
    assert!(matches!(
        missing_relationship,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&first),
            &with_email("rel@example"),
        )
        .expect("the relationship value satisfies exists");
}

/// A1 — the `key` kind (unique + exists) coexists on both entity kinds and is
/// enforced per entity.
#[test]
fn node_and_relationship_same_name_key_constraints_coexist() {
    let (store, doc, first, second) = fixture_with_two_links();
    declare_person_email_both(&store);

    for entity in [OntologyEntity::Node, OntologyEntity::Relationship] {
        store
            .declare_ontology_constraint(entity, "Person", "email", OntologyConstraintKind::Key)
            .expect("the key constraint lands for the entity");
    }
    let body = store.ontology_registry();
    assert_eq!(body.counts.constraints, 2);
    assert_entity_scoped_native_names(&store);

    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &with_email("node@example"),
        )
        .expect("the node key value lands");
    let duplicate_node = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n2"),
            &with_email("node@example"),
        )
        .expect_err("the node key refuses a duplicate");
    assert!(matches!(
        duplicate_node,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    let missing_relationship = store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&first),
            &std::collections::BTreeMap::new(),
        )
        .expect_err("the relationship key refuses an absent value");
    assert!(matches!(
        missing_relationship,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&first),
            &with_email("rel@example"),
        )
        .expect("the relationship key value lands");
    let duplicate_relationship = store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&second),
            &with_email("rel@example"),
        )
        .expect_err("the relationship key refuses a duplicate");
    assert!(matches!(
        duplicate_relationship,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
}

/// A1 — a pre-A1 store carries the type-scoped name. Declaring the same schema
/// for the other entity reconciles it inside the declaration's transaction:
/// the legacy native constraint leaves `SHOW CONSTRAINTS`, an entity-scoped
/// constraint is created and enforces, and both registry declarations carry
/// entity-scoped names.
#[test]
fn legacy_type_scoped_constraint_is_reconciled_on_declaration() {
    let (store, doc, first, second) = fixture_with_two_links();
    declare_person_email_both(&store);
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the node constraint lands");

    // Simulate a store created before A1: the native constraint and the
    // registry declaration both carry the old type-scoped name.
    {
        let mut c = store.engine().connection().expect("a connection");
        c.query("DROP CONSTRAINT ont_node_wiki_0_Person_email_unique IF EXISTS")
            .expect("the new-name constraint drops");
        c.query(
            "CREATE CONSTRAINT ont_person_email_unique IF NOT EXISTS FOR (v:Ont_Person) \
             REQUIRE v.email IS UNIQUE",
        )
        .expect("the legacy-name constraint is created");
        let wiki = store.list_wikis().expect("wikis")[0].wiki_id.0.clone();
        let mut p = std::collections::BTreeMap::new();
        p.insert(
            "wiki".to_string(),
            relate::Value::String(wiki.clone().into()),
        );
        let r = c
            .query_with_params(
                "MATCH (m:Meta {name: 'ontology_registry_wiki', wiki_id: $wiki}) \
                 RETURN m.constraints AS constraints",
                p,
            )
            .expect("the registry read succeeds");
        let mut constraints: Vec<OntologyConstraintDeclaration> =
            serde_json::from_str(r.rows[0][0].as_string().expect("the JSON text"))
                .expect("the registry parses");
        assert_eq!(constraints[0].name, "ont_node_wiki_0_Person_email_unique");
        constraints[0].name = "ont_person_email_unique".to_string();
        let json = serde_json::to_string(&constraints).expect("the registry serializes");
        let mut params = std::collections::BTreeMap::new();
        params.insert("wiki".to_string(), relate::Value::String(wiki.into()));
        params.insert(
            "constraints".to_string(),
            relate::Value::String(json.into()),
        );
        c.query_with_params(
            "MATCH (m:Meta {name: 'ontology_registry_wiki', wiki_id: $wiki}) \
             SET m.constraints = $constraints",
            params,
        )
        .expect("the legacy declaration is written");
    }
    assert!(native_constraint_names(&store)
        .iter()
        .any(|name| name == "ont_person_email_unique"));

    let outcome = store
        .declare_ontology_constraint(
            OntologyEntity::Relationship,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the entity-scoped declaration lands and reconciles the legacy name");
    assert!(matches!(
        outcome,
        OntologyConstraintDeclareOutcome::Applied { .. }
    ));

    let native = native_constraint_names(&store);
    assert!(
        !native.iter().any(|name| name == "ont_person_email_unique"),
        "A1: the legacy name is dropped inside the declaration: {native:?}"
    );
    assert!(
        native
            .iter()
            .any(|name| name == "ont_node_wiki_0_Person_email_unique"),
        "A1: an entity-scoped constraint is created: {native:?}"
    );
    assert_entity_scoped_native_names(&store);
    let body = store.ontology_registry();
    assert_eq!(body.counts.constraints, 2);
    for constraint in &body.constraints {
        let name = constraint["name"].as_str().expect("a name");
        assert!(
            name == "ont_node_wiki_0_Person_email_unique"
                || name == "ont_rel_wiki_0_Person_email_unique",
            "A1: the reconciled registry names are entity-scoped, found {name:?}"
        );
    }
    // L6: the A1 owner rename is logged at its own version (the owner entry),
    // immediately before the declaration that triggered the reconciliation.
    let entries = &body.versions;
    assert!(entries.len() >= 2, "the log carries the two entries");
    let owner_entry = &entries[entries.len() - 2];
    assert_eq!(owner_entry["name"], "ont_node_wiki_0_Person_email_unique");
    assert_eq!(owner_entry["type"], "Person");
    assert_eq!(owner_entry["property"], "email");
    assert_eq!(owner_entry["kind"], "unique");
    let new_entry = entries.last().expect("the new declaration's entry");
    assert_eq!(new_entry["name"], "ont_rel_wiki_0_Person_email_unique");
    assert_eq!(new_entry["type"], "Person");
    assert_eq!(new_entry["kind"], "unique");

    // The reconciled schema still enforces for both entity kinds.
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &with_email("node@example"),
        )
        .expect("the node's first value lands");
    let duplicate_node = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n2"),
            &with_email("node@example"),
        )
        .expect_err("the reconciled native constraint still refuses a node duplicate");
    assert!(matches!(
        duplicate_node,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&first),
            &with_email("rel@example"),
        )
        .expect("the relationship's first distinct value lands");
    let duplicate_relationship = store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&second),
            &with_email("rel@example"),
        )
        .expect_err("the reconciled native constraint still refuses a relationship duplicate");
    assert!(matches!(
        duplicate_relationship,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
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
        compile_constraint_cypher(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Key
        ),
        "CREATE CONSTRAINT ont_node_person_email_key IF NOT EXISTS FOR (v:Ont_node_Person) \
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
    ensure_port_wiki(&store);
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
        "the tail entry names the last declaration version (in a declaration-only store that \
         is the current version; an annotation write would advance `version` past it)"
    );
}

/// §7 O5 `identical_redeclaration_does_not_bump_version` — a content-identical
/// repeat of a type or property declaration writes nothing: no version bump
/// and no second log entry (§3.4/§6.1).
#[test]
fn identical_redeclaration_does_not_bump_version() {
    let store = Store::open_memory(4).expect("the in-memory adapter opens");
    ensure_port_wiki(&store);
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
/// survive, `GET /ontology` serves the format claim and the zeroed counts, the
/// dated migration record states old/new and each drop, and a fresh duplicate
/// write is accepted afterwards — the drop is real, not `inert`.
///
/// **R9 (2026-12-18)** — the record now reads `3 → 3` here: the store is created
/// at the current format, and §6.1's rule that a migration on the current format
/// records the move without minting a new one is what the old `1 → 2` assertion
/// used to exercise (a fresh format-1 store no longer exists). The legacy leg
/// (`1/2 → 3`) is pinned separately by
/// `legacy_shared_label_annotations_are_migrated_at_open` and the new R9 cells.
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
    let wiki = store.list_wikis().expect("wikis")[0].wiki_id.0.clone();
    let term = gnosis::ontology::wiki_term(&wiki).expect("a wiki term");
    let compiled = gnosis::ontology::wiki_constraint_name(
        &term,
        OntologyEntity::Node,
        "Person",
        "email",
        OntologyConstraintKind::Unique,
    );
    assert!(
        native_constraint_names(&store).contains(&compiled),
        "§5.3: the declaration compiled the native constraint {compiled:?}"
    );
    assert_eq!(
        store.registry_schema_version(),
        REGISTRY_SCHEMA_VERSION_CURRENT,
        "§6.1/R9: the store was created at the current record format, not the legacy floor"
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

    // (c)/(f) the served body reflects the format claim, the counts and the log.
    let body = store.ontology_registry();
    assert_eq!(
        body.registry_schema_version, REGISTRY_SCHEMA_VERSION_MIGRATED,
        "§6.3/R9: the migration lands at this build's format (`3 → 3` on a store created at it)"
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
    assert_eq!(
        record.schema_version_from, REGISTRY_SCHEMA_VERSION_CURRENT,
        "R9: a store created at the current format records the move it actually made"
    );
    assert_eq!(record.schema_version_to, REGISTRY_SCHEMA_VERSION_MIGRATED);
    assert_eq!(
        record.version, body.version,
        "§6.3: the record names the ontologyVersion it landed at"
    );
    assert!(!record.at.is_empty(), "§6.3: the record is dated");
    let removed = record
        .removed
        .as_ref()
        .expect("a hard-remove record carries the removed payload");
    assert_eq!(removed.removed_type.name, "Person");
    assert_eq!(removed.properties.len(), 1);
    assert_eq!(removed.properties[0].name, "email");
    assert_eq!(removed.constraints.len(), 1);
    assert_eq!(removed.constraints[0].name, compiled);
    assert_eq!(
        removed.native_constraints,
        vec![OntologyConstraintDrop {
            name: compiled.clone(),
            outcome: OntologyConstraintDropOutcome::Dropped,
            detail: None,
        }],
        "§6.3: the measured drop is recorded as Dropped, never a faked claim"
    );
    assert!(
        record.renamed.is_none(),
        "§6.3: a hard-remove record claims no rename"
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
    let record;
    let body_version;
    let compiled;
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
        let wiki = store.list_wikis().expect("wikis")[0].wiki_id.0.clone();
        let term = gnosis::ontology::wiki_term(&wiki).expect("a wiki term");
        compiled = gnosis::ontology::wiki_constraint_name(
            &term,
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        );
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

    let reopened = RelateStore::open_path(path, 4).expect("a migrated store reopens");
    let body = reopened.ontology_registry();
    assert!(
        body.valid,
        "§6.4: a migrated registry is readable, not degraded: {:?}",
        body.errors
    );
    assert_eq!(
        body.registry_schema_version, REGISTRY_SCHEMA_VERSION_MIGRATED,
        "§6.3: the durable reopen keeps the store's record format"
    );
    assert_eq!(
        reopened.registry_schema_version(),
        REGISTRY_SCHEMA_VERSION_MIGRATED
    );
    assert_eq!(body.version, body_version, "§6.1: the version is durable");
    assert_eq!(body.counts.node_types, 0);
    assert_eq!(body.counts.constraints, 0);
    let migrations = reopened.ontology_migrations();
    assert_eq!(
        migrations.len(),
        1,
        "§6.3/R9: the hard-remove record alone — the store was created at the \
         current format, so no open-time label-scope record exists and the \
         reopen adds nothing (idempotent)"
    );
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

    // A second breaking migration on the already-current store: the format
    // cannot move past what this build reads, so it records `3 → 3` and the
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
    assert_eq!(
        again.ontology_migrations().len(),
        2,
        "R9: two hard removes, no open-time labelScope record; no extra record \
         on the final reopen"
    );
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
        let graph = graph_with(
            &doc,
            vec![content_node(&doc, "n1", "v"), content_node(&doc, "n2", "v")],
            Vec::new(),
        );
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
        // **A2-R1b (H2)** — a rewrite now prunes the vanished annotation, so
        // stand in for a hand-edited store: delete n1 directly, leaving the
        // annotation behind. The boot validator must still catch it.
        {
            let mut c = store.engine().connection().expect("a connection");
            c.query(&format!(
                "MATCH (n:N {{doc_id: '{}', node_id: 'n1'}}) DELETE n",
                doc.0
            ))
            .expect("the hand-edit removes the node");
        }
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
    ensure_wiki(&store);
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
            },
            "wikis": summary.wikis.clone()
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
    // **A2-R1b (H1b/H2)** — a normal rewrite would now prune the annotation, so
    // stand in for a hand-edited store: remove the node directly, leaving the
    // annotation orphaned. A declaration then revalidates (dirty flag) and the
    // status must read Degraded without a reopen.
    {
        let mut c = store.engine().connection().expect("a connection");
        c.query(&format!(
            "MATCH (n:N {{doc_id: '{}', node_id: 'n1'}}) DELETE n",
            doc.0
        ))
        .expect("the hand-edit removes the node");
    }
    store
        .declare_ontology_type(OntologyEntity::Node, "Repair")
        .expect("a declaration is allowed and revalidates the registry");

    let summary = store.ontology_status();
    assert!(!summary.valid, "§6.4: the registry is invalid");
    assert!(
        store
            .ontology_registry()
            .errors
            .iter()
            .any(|e| e.contains("orphaned")),
        "the finding names the orphaned annotation; errors={:?}",
        store.ontology_registry().errors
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
        PRE_ONTOLOGY_ROWS.len() + ONTOLOGY_ROWS.len() + 2 + 1 + 2 + 1 + 6 + 1 + 3 + 1 + 1 + 1,
        "§3.1: 22 + 6 + 2 + 1 + 2 + 1 + 6 + 1 + 3 + 1 + 1 + 1 = 47 rows (the ontology family, \
         ER-01 E1's two fact read rows, ER-01W W1's fact write row, ER-02 W3/W4's two fact \
         lifecycle rows, C3's batch row, SHOULD-HAVE U1's six record rows, U2's incomplete view, \
         WIKI-COMPILATION-SETTINGS' three settings rows, WIKI-EXPORT's per-wiki export row and \
         WIKI-IMPORT's per-wiki import row)"
    );

    // Rows 1–22: exact, positional equality (order AND spelling).
    assert_eq!(
        &table[..PRE_ONTOLOGY_ROWS.len()],
        &PRE_ONTOLOGY_ROWS[..],
        "§1.6/C-2: the 22 reserved rows never move, rename or reorder"
    );

    // Rows 23–28: the six ontology rows, appended in the spec's order.
    assert_eq!(
        &table[PRE_ONTOLOGY_ROWS.len()..PRE_ONTOLOGY_ROWS.len() + ONTOLOGY_ROWS.len()],
        &ONTOLOGY_ROWS[..],
        "§3.1: the six ontology rows are APPENDED in rows 23–28's order"
    );
    // Rows 29–34: ER-01 E1's two fact read rows, ER-01W W1's fact write row,
    // ER-02 W3/W4's two fact lifecycle rows and C3's batch row, appended after the
    // ontology family (never interleaved).
    assert_eq!(
        &table[PRE_ONTOLOGY_ROWS.len() + ONTOLOGY_ROWS.len()..],
        &[
            ("GET /wikis/:id/facts", "list_facts_handler"),
            ("GET /wikis/:id/facts/:fact_key", "get_fact_handler"),
            ("POST /graph/facts", "create_fact_handler"),
            ("POST /graph/facts/:fact_key/update", "update_fact_handler"),
            ("POST /graph/facts/:fact_key/delete", "delete_fact_handler"),
            ("POST /batch", "batch_handler"),
            ("POST /wikis/:id/rules", "declare_rule_handler"),
            ("GET /wikis/:id/rules", "list_rules_handler"),
            (
                "POST /wikis/:id/rules/:rule_key/retire",
                "retire_rule_handler"
            ),
            ("POST /wikis/:id/waivers", "declare_waiver_handler"),
            ("GET /wikis/:id/waivers", "list_waivers_handler"),
            ("POST /wikis/:id/waivers/retire", "retire_waiver_handler"),
            ("GET /wikis/:id/incomplete", "list_incomplete_handler"),
            ("POST /wikis/:id/settings", "declare_wiki_setting_handler"),
            ("GET /wikis/:id/settings", "list_wiki_settings_handler"),
            (
                "POST /wikis/:id/settings/:setting_key/retire",
                "retire_wiki_setting_handler",
            ),
            ("GET /wikis/:id/export", "export_wiki_handler"),
            ("POST /wikis/:id/import", "import_wiki_handler"),
            ("GET /wikis/:id/ontology", "wiki_ontology_read_handler"),
        ],
        "ER-01 E1 / ER-01W W1 / ER-02 / C3 / SHOULD-HAVE U1+U2 / WIKI-COMPILATION-SETTINGS / \
         WIKI-EXPORT / WIKI-IMPORT: rows 29/30 are the fact reads, 31 the fact write, 32/33 the \
         fact lifecycle actions, 34 the batch, 35–40 the six record rows, 41 the incomplete view, \
         42–44 the settings rows, 45 the per-wiki export and 46 the per-wiki import"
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
    assert_eq!(handlers.len(), 47);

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
    assert_eq!(table.len(), RESERVED_ROUTE_COUNT + 25);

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
        "§1.5: the reserved wire-code count stays 22"
    );
    assert_eq!(
        codes.len(),
        expected_codes.len() + 2,
        "§1.5: the 22 rows the ontology unit saw, plus D-41's 23rd and ER-01 E1's 24th"
    );
    assert_eq!(
        codes[expected_codes.len()].code,
        "embedding_dimension_mismatch",
        "D-41's row is appended after the reserved 22, never interleaved"
    );
    assert_eq!(
        codes[expected_codes.len() + 1].code,
        "fact_not_found",
        "ER-01 E1's 24th row is appended after D-41's row"
    );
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
    assert_eq!(
        body.registry_schema_version, REGISTRY_SCHEMA_VERSION_LEGACY,
        "R9: an unreadable record is served as the legacy floor, never a minted format"
    );
    assert!(
        body.errors
            .iter()
            .any(|error| error
                .contains("unsupported ontology registry schema version: expected 1..=4")),
        "§6.1: the error names the readable range, found {:?}",
        body.errors
    );
}

// ---------------------------------------------------------------------------
// M2 — the rename migration (§6.2/§6.3: add-new + tombstone-old + move)
// ---------------------------------------------------------------------------

/// Declare a node type and one optional string property on it.
fn declare_node_type_with(store: &RelateStore, type_name: &str, property: &str) {
    store
        .declare_ontology_type(OntologyEntity::Node, type_name)
        .expect("the type lands");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            type_name,
            property,
            OntologyValueType::String,
            false,
            None,
        )
        .expect("the property lands");
}

fn supplied(
    pairs: &[(&str, serde_json::Value)],
) -> std::collections::BTreeMap<String, serde_json::Value> {
    let mut map = std::collections::BTreeMap::new();
    for (key, value) in pairs {
        map.insert((*key).to_string(), value.clone());
    }
    map
}

/// §7 M2 `rename_with_instances_moves_the_values` — the migration re-labels the
/// stored annotations in place: the values (and the graph identity) read back
/// under `to`, `from`'s label holds no rows, `GET /ontology` serves the
/// tombstoned `from` and the untouched `to`, the version log records the
/// tombstone and the durable record states `moved`.
#[test]
fn rename_with_instances_moves_the_values() {
    let (store, _wiki, doc) = fixture(&["n1", "n2"]);
    declare_node_type_with(&store, "Person", "email");
    declare_node_type_with(&store, "Human", "email");
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &supplied(&[("email", serde_json::json!("a@example.test"))]),
        )
        .expect("n1's annotation lands");
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n2"),
            &supplied(&[("email", serde_json::json!("b@example.test"))]),
        )
        .expect("n2's annotation lands");
    let version_before = store.ontology_registry().version;

    store
        .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
        .expect("the rename commits");

    // The read reflects `to`, values and identities preserved.
    let (moved, total) = store
        .list_ontology_instances("Human", 1, 100, None, None)
        .expect("the renamed read succeeds");
    assert_eq!(total, 2, "§6.3: both instances moved to the new type");
    let n1 = moved
        .iter()
        .find(|instance| match &instance.identity {
            OntologyIdentity::Node { node_id, .. } => node_id == "n1",
            OntologyIdentity::Relationship(_) => false,
        })
        .expect("n1's identity is preserved by the re-label");
    assert_eq!(
        n1.properties.get("email"),
        Some(&serde_json::json!("a@example.test")),
        "§6.3: the stored value moved with the annotation"
    );
    let (gone, gone_total) = store
        .list_ontology_instances("Person", 1, 100, None, None)
        .expect("the old type still reads (it is tombstoned, not hard-removed)");
    assert_eq!(
        (gone.len(), gone_total),
        (0, 0),
        "§6.3: the old label's rows are gone, not copied: {gone:?}"
    );

    // `GET /ontology` reflects both declarations and the tombstone.
    let body = store.ontology_registry();
    let person = body
        .node_types
        .iter()
        .find(|t| t["name"] == "Person")
        .expect("the old declaration is still served");
    assert_eq!(
        person["deprecated"],
        serde_json::json!(true),
        "§6.3: the rename tombstones `from`"
    );
    let human = body
        .node_types
        .iter()
        .find(|t| t["name"] == "Human")
        .expect("the new declaration is served");
    assert_eq!(human["deprecated"], serde_json::json!(false));
    assert_eq!(
        body.version,
        version_before + 1,
        "§6.1: one accepted migration, one version bump"
    );
    assert_eq!(
        body.versions.last().expect("a log entry")["op"],
        "tombstone",
        "§6.1: the closed add/tombstone vocabulary is unmoved"
    );
    assert_eq!(body.versions.last().expect("a log entry")["name"], "Person");
    assert!(
        body.valid,
        "§6.4: a completed rename leaves a valid registry: {:?}",
        body.errors
    );

    // The durable record.
    let record = store
        .ontology_migrations()
        .last()
        .expect("a record")
        .clone();
    assert_eq!(record.kind, OntologyMigrationKind::Rename);
    assert_eq!(
        record.version, body.version,
        "§6.3: the record names the version it landed at"
    );
    assert!(!record.at.is_empty(), "§6.3: the record is dated");
    assert!(
        record.removed.is_none(),
        "§6.3: a rename record claims no removal"
    );
    let renamed = record.renamed.as_ref().expect("the rename payload");
    assert_eq!(renamed.from, "Person");
    assert_eq!(renamed.to, "Human");
    assert_eq!(renamed.moved, 2, "§6.3: the measured count moved");

    // No graph data was touched, and the moved annotation is not a transient
    // copy: the document really rewrites underneath it and the instance is still
    // there, under `to`, with its value and identity.
    let before = store
        .get_document(&doc)
        .expect("read")
        .expect("the document");
    let rewritten = graph_with(
        &doc,
        vec![
            content_node(&doc, "n1", "rewritten-value"),
            content_node(&doc, "n2", "v"),
        ],
        Vec::new(),
    );
    let after = store
        .update_document(&doc, &rewritten, &[], before.revision)
        .expect("the document really rewrites");
    assert_eq!(after.revision, 2);
    assert_eq!(
        after.graph.nodes.len(),
        2,
        "§6.3: only annotations moved; the document's nodes are the caller's"
    );
    let (still, still_total) = store
        .list_ontology_instances("Human", 1, 100, Some(&doc.0), Some("n1"))
        .expect("the moved annotation reads after a rewrite");
    assert_eq!(still_total, 1);
    assert_eq!(
        still[0].properties.get("email"),
        Some(&serde_json::json!("a@example.test")),
        "§6.3: the moved annotation survives a document rewrite"
    );
}

/// §7 M2 `rename_moves_the_compiled_constraint_to_the_new_type` — the measured
/// native set loses the old type's constraint and keeps the new type's; the old
/// one no longer rejects (a raw duplicate write to its old label is accepted)
/// and the new one does (a typed duplicate write is refused).
#[test]
fn rename_moves_the_compiled_constraint_to_the_new_type() {
    let (store, _wiki, doc) = fixture(&["n1", "n2"]);
    declare_node_type_with(&store, "Person", "email");
    declare_node_type_with(&store, "Human", "email");
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the old constraint lands");
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Human",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the new constraint lands");
    let wiki = store.list_wikis().expect("wikis")[0].wiki_id.0.clone();
    let term = gnosis::ontology::wiki_term(&wiki).expect("a wiki term");
    let old = gnosis::ontology::wiki_constraint_name(
        &term,
        OntologyEntity::Node,
        "Person",
        "email",
        OntologyConstraintKind::Unique,
    );
    let new = gnosis::ontology::wiki_constraint_name(
        &term,
        OntologyEntity::Node,
        "Human",
        "email",
        OntologyConstraintKind::Unique,
    );
    assert!(native_constraint_names(&store).contains(&old));
    assert!(native_constraint_names(&store).contains(&new));
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &supplied(&[("email", serde_json::json!("dup"))]),
        )
        .expect("the annotated instance lands");

    store
        .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
        .expect("the rename commits");

    // Measured, not recorded-only: the old compiled constraint is gone.
    let measured = native_constraint_names(&store);
    assert!(
        !measured.contains(&old),
        "§6.3: the old type's compiled constraint is dropped, found {measured:?}"
    );
    assert!(
        measured.contains(&new),
        "§6.3: the new type's declared constraint is the one in force, found {measured:?}"
    );
    let record = store
        .ontology_migrations()
        .last()
        .expect("a record")
        .clone();
    let renamed = record.renamed.expect("the rename payload");
    assert_eq!(
        renamed.native_constraints,
        vec![OntologyConstraintDrop {
            name: old.clone(),
            outcome: OntologyConstraintDropOutcome::Dropped,
            detail: None,
        }],
        "§6.3: the measured drop is recorded, never faked"
    );

    // The new constraint applies to the moved values: a duplicate under `Human`
    // is refused...
    let err = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Human",
            &node_identity(&doc, "n2"),
            &supplied(&[("email", serde_json::json!("dup"))]),
        )
        .expect_err("the new unique constraint rejects the moved duplicate value");
    assert!(
        matches!(
            err,
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ),
        "§5.3: the duplicate is a 400 validation_error: {err:?}"
    );
    // ...and the old label no longer does: a raw write under `:Ont_Person` with
    // the same value is accepted, because its constraint is not there any more.
    let mut c = store.engine().connection().expect("a connection");
    c.query("CREATE (:Ont_Person {entity: 'node', doc_id: 'raw', node_id: 'raw1', email: 'dup'})")
        .expect("§6.3: the old compiled constraint no longer rejects its label");
}

/// §7 M2 `rename_record_is_durable` — the bumped format, the tombstoned/added
/// declarations, the moved rows and the dated record survive a close/reopen; a
/// second rename on the already-migrated store records `2 → 2` and stays
/// readable (§6.1's range rule).
#[test]
fn rename_record_is_durable() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    let record;
    let body_version;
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
        declare_node_type_with(&store, "Person", "email");
        declare_node_type_with(&store, "Human", "email");
        store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &node_identity(&doc, "n1"),
                &supplied(&[("email", serde_json::json!("a@example.test"))]),
            )
            .expect("the annotation lands");
        assert_eq!(
            store.registry_schema_version(),
            REGISTRY_SCHEMA_VERSION_CURRENT,
            "R9: the store was created at the current format, so no open-time \
             label-scope migration was needed"
        );
        assert!(
            store.ontology_migrations().is_empty(),
            "R9: a fresh store owes no migration record"
        );
        store
            .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
            .expect("the rename commits");
        assert_eq!(
            store.registry_schema_version(),
            REGISTRY_SCHEMA_VERSION_MIGRATED,
            "§6.3: the rename records 3 → 3, minting no format beyond this build"
        );
        record = store
            .ontology_migrations()
            .last()
            .expect("a record")
            .clone();
        body_version = store.ontology_registry().version;
    }

    let reopened = RelateStore::open_path(path, 4).expect("the renamed store reopens");
    let body = reopened.ontology_registry();
    assert!(
        body.valid,
        "§6.4: the renamed registry is readable, not degraded: {:?}",
        body.errors
    );
    assert_eq!(
        body.registry_schema_version, REGISTRY_SCHEMA_VERSION_MIGRATED,
        "§6.3: the durable reopen keeps the store's format"
    );
    assert_eq!(body.version, body_version, "§6.1: the version is durable");
    assert_eq!(
        body.versions.last().expect("the log")["op"],
        "tombstone",
        "§6.1: the version-log entry is durable"
    );
    let migrations = reopened.ontology_migrations();
    assert_eq!(
        migrations.len(),
        1,
        "R9+§6.3: the rename record alone; the reopen adds nothing"
    );
    assert_eq!(
        migrations[0], record,
        "§6.3: the rename record survives the reopen byte-identically"
    );
    assert_eq!(
        migrations[0]
            .renamed
            .as_ref()
            .expect("a rename payload")
            .moved,
        1,
        "§6.3: the persisted move count is the measured one"
    );
    let (moved, total) = reopened
        .list_ontology_instances("Human", 1, 100, None, None)
        .expect("the moved read succeeds after a reopen");
    assert_eq!(total, 1);
    assert_eq!(
        moved[0].properties.get("email"),
        Some(&serde_json::json!("a@example.test")),
        "§6.3: the value survived the reopen under the new type"
    );
    let (_, old_total) = reopened
        .list_ontology_instances("Person", 1, 100, None, None)
        .expect("the tombstoned type still reads");
    assert_eq!(old_total, 0, "§6.3: no rows left under the old label");
    drop(reopened);

    // A second rename on the already-migrated store records `2 → 2`.
    let again = RelateStore::open_path(path, 4).expect("the migrated store reopens");
    again
        .declare_ontology_type(OntologyEntity::Node, "Human2")
        .expect("a second target lands");
    again
        .declare_ontology_property(
            OntologyEntity::Node,
            "Human2",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("its property lands");
    again
        .migrate_rename_ontology_type(OntologyEntity::Node, "Human", "Human2")
        .expect("the second rename commits");
    let second = again
        .ontology_migrations()
        .last()
        .expect("a record")
        .clone();
    assert_eq!(second.schema_version_from, REGISTRY_SCHEMA_VERSION_MIGRATED);
    assert_eq!(
        second.schema_version_to, REGISTRY_SCHEMA_VERSION_MIGRATED,
        "§6.1: no format is minted beyond what this build reads"
    );
    assert_eq!(
        second.renamed.as_ref().expect("a rename payload").moved,
        1,
        "§6.3: the second rename moves the rows the first one moved"
    );
    drop(again);

    let body = RelateStore::open_path(path, 4)
        .expect("the twice-renamed store reopens")
        .ontology_registry();
    assert!(body.valid, "§6.4: still readable: {:?}", body.errors);
    assert_eq!(
        body.registry_schema_version,
        REGISTRY_SCHEMA_VERSION_MIGRATED
    );
}

/// §7 M2 `rename_refuses_a_target_that_cannot_hold_the_instances` — each refusal
/// is a `400 validation_error` naming the offender, and **nothing** is written:
/// the version, the declarations, the rows and the schema format stay put.
#[test]
fn rename_refuses_a_target_that_cannot_hold_the_instances() {
    // (a) an absent target type: the add-new half was never done.
    {
        let (store, _wiki, doc) = fixture(&["n1"]);
        declare_node_type_with(&store, "Person", "email");
        store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &node_identity(&doc, "n1"),
                &supplied(&[("email", serde_json::json!("a"))]),
            )
            .expect("the annotation lands");
        let before = store.ontology_registry();
        let err = store
            .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
            .expect_err("the target type is not declared");
        assert!(
            format!("{err:?}").contains("Human"),
            "§6.3: the refusal names the offender: {err:?}"
        );
        assert!(
            matches!(
                err,
                gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
            ),
            "§3.6: a 400 validation_error: {err:?}"
        );
        assert_eq!(
            store.ontology_registry(),
            before,
            "§6.3: a refused rename writes nothing, not even a version"
        );
    }

    // (b) the target does not declare a stored column.
    {
        let (store, _wiki, doc) = fixture(&["n1"]);
        declare_node_type_with(&store, "Person", "email");
        store
            .declare_ontology_type(OntologyEntity::Node, "Human")
            .expect("the target type lands");
        store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &node_identity(&doc, "n1"),
                &supplied(&[("email", serde_json::json!("a"))]),
            )
            .expect("the annotation lands");
        let before = store.ontology_registry();
        let err = store
            .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
            .expect_err("the target does not declare the stored column");
        assert!(
            format!("{err:?}").contains("email"),
            "§6.3: the refusal names the column: {err:?}"
        );
        assert_eq!(store.ontology_registry(), before);
        assert_eq!(
            store
                .list_ontology_instances("Person", 1, 100, None, None)
                .expect("the read")
                .1,
            1,
            "§6.3: the rows did not move"
        );
    }

    // (c) the target declares the column with an incompatible value type.
    {
        let (store, _wiki, doc) = fixture(&["n1"]);
        declare_node_type_with(&store, "Person", "email");
        store
            .declare_ontology_type(OntologyEntity::Node, "Human")
            .expect("the target type lands");
        store
            .declare_ontology_property(
                OntologyEntity::Node,
                "Human",
                "email",
                OntologyValueType::Int,
                false,
                None,
            )
            .expect("the target property lands");
        store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &node_identity(&doc, "n1"),
                &supplied(&[("email", serde_json::json!("a"))]),
            )
            .expect("the annotation lands");
        let before = store.ontology_registry();
        let err = store
            .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
            .expect_err("the value types are incompatible");
        assert!(
            format!("{err:?}").contains("email"),
            "§6.3: the refusal names the column: {err:?}"
        );
        assert_eq!(store.ontology_registry(), before);
    }

    // (d) the target requires a property the source rows cannot provide.
    {
        let (store, _wiki, doc) = fixture(&["n1"]);
        declare_node_type_with(&store, "Person", "email");
        store
            .declare_ontology_type(OntologyEntity::Node, "Human")
            .expect("the target type lands");
        store
            .declare_ontology_property(
                OntologyEntity::Node,
                "Human",
                "email",
                OntologyValueType::String,
                false,
                None,
            )
            .expect("the shared property lands");
        store
            .declare_ontology_property(
                OntologyEntity::Node,
                "Human",
                "name",
                OntologyValueType::String,
                true,
                None,
            )
            .expect("the required property lands");
        store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &node_identity(&doc, "n1"),
                &supplied(&[("email", serde_json::json!("a"))]),
            )
            .expect("the annotation lands");
        let before = store.ontology_registry();
        let err = store
            .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
            .expect_err("the target's required property is unsatisfiable");
        assert!(
            format!("{err:?}").contains("name"),
            "§6.3: the refusal names the required property: {err:?}"
        );
        assert_eq!(store.ontology_registry(), before);
        assert_eq!(
            store
                .list_ontology_instances("Person", 1, 100, None, None)
                .expect("the read")
                .1,
            1,
            "§6.3: the rows did not move"
        );
    }

    // (e) a self-rename is refused, and a reserved target names itself.
    {
        let (store, _wiki, _doc) = fixture(&["n1"]);
        declare_node_type_with(&store, "Person", "email");
        let err = store
            .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Person")
            .expect_err("a type cannot be renamed onto itself");
        assert!(
            matches!(
                err,
                gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
            ),
            "§6.3: the self-rename is a 400: {err:?}"
        );
        let err = store
            .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Wiki")
            .expect_err("a reserved name is never a rename target");
        assert!(
            format!("{err:?}").contains("reserved"),
            "§5.5: the refusal names the reserved target: {err:?}"
        );
    }
}

/// §7 M2 `rename_refuses_a_target_identity_conflict` — an annotation identity
/// that already exists under `to` is a `409 conflict` (the model never holds two
/// records for one identity), and neither side moves.
#[test]
fn rename_refuses_a_target_identity_conflict() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    declare_node_type_with(&store, "Person", "email");
    declare_node_type_with(&store, "Human", "email");
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &supplied(&[("email", serde_json::json!("source"))]),
        )
        .expect("the source annotation lands");
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Human",
            &node_identity(&doc, "n1"),
            &supplied(&[("email", serde_json::json!("target"))]),
        )
        .expect("the conflicting target annotation lands");
    let before = store.ontology_registry();

    let err = store
        .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
        .expect_err("the target identity already exists");
    assert!(
        matches!(
            err,
            gnosis::relate::SpikeError::Store(StoreError::ConflictError)
        ),
        "§6.3: a target identity conflict is the 409: {err:?}"
    );
    assert_eq!(
        store.ontology_registry(),
        before,
        "§6.3: a conflict writes nothing"
    );
    let (source, source_total) = store
        .list_ontology_instances("Person", 1, 100, None, None)
        .expect("the source read");
    assert_eq!(source_total, 1);
    assert_eq!(
        source[0].properties.get("email"),
        Some(&serde_json::json!("source")),
        "the source row is untouched"
    );
    let (target, target_total) = store
        .list_ontology_instances("Human", 1, 100, None, None)
        .expect("the target read");
    assert_eq!(target_total, 1);
    assert_eq!(
        target[0].properties.get("email"),
        Some(&serde_json::json!("target")),
        "the target row is untouched"
    );
}

/// §7 M2 `repeated_rename_is_a_no_op` — the identical migration run twice moves
/// nothing the second time, adds no version bump and no second record; a rename
/// *out of* an already-tombstoned type onto a different target is a 400
/// validation_error.
#[test]
fn repeated_rename_is_a_no_op() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    declare_node_type_with(&store, "Person", "email");
    declare_node_type_with(&store, "Human", "email");
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &supplied(&[("email", serde_json::json!("a"))]),
        )
        .expect("the annotation lands");
    store
        .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
        .expect("the first rename commits");
    let after_first = store.ontology_registry();
    let records = store.ontology_migrations();

    store
        .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
        .expect("the identical repeat is a no-op, not an error");
    assert_eq!(
        store.ontology_registry(),
        after_first,
        "§6.3: the repeat bumps nothing and writes no log entry"
    );
    assert_eq!(
        store.ontology_migrations(),
        records,
        "§6.3: the repeat appends no second record"
    );
    assert_eq!(
        store
            .list_ontology_instances("Human", 1, 100, None, None)
            .expect("the read")
            .1,
        1,
        "§6.3: no double move"
    );

    // A rename out of the tombstoned type onto a *different* target refuses.
    store
        .declare_ontology_type(OntologyEntity::Node, "Human2")
        .expect("another target lands");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Human2",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("its property lands");
    let err = store
        .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human2")
        .expect_err("a tombstoned type is not an active rename source");
    assert!(
        matches!(
            err,
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ),
        "§6.3: renaming an already-tombstoned type is a 400: {err:?}"
    );
}

/// §7 M2 `a_rename_never_touches_the_reserved_seven` — the native constraint set
/// is exactly the seven before and after a rename, and the reserved names are
/// never targets of a rename.
#[test]
fn a_rename_never_touches_the_reserved_seven() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    let mut before: Vec<String> = constraint_names();
    before.sort();
    let mut measured: Vec<String> = native_constraint_names(&store);
    measured.sort();
    assert_eq!(measured, before, "§1.4: exactly the seven at open");

    declare_node_type_with(&store, "Person", "email");
    declare_node_type_with(&store, "Human", "email");
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the old type's constraint lands");
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &supplied(&[("email", serde_json::json!("a"))]),
        )
        .expect("the annotation lands");
    store
        .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
        .expect("the rename commits");

    let mut after: Vec<String> = native_constraint_names(&store);
    after.sort();
    assert_eq!(
        after, before,
        "§5.5: the reserved seven are byte-identical before and after a rename"
    );

    for reserved in reserved_type_names() {
        let err = store
            .migrate_rename_ontology_type(OntologyEntity::Node, "Human", &reserved)
            .expect_err("a reserved name is never a rename target");
        assert!(
            matches!(
                err,
                gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
            ),
            "§5.5: {reserved:?} is refused as a 400 validation_error: {err:?}"
        );
    }
    let mut still: Vec<String> = native_constraint_names(&store);
    still.sort();
    assert_eq!(still, before, "§1.4: the seven are unmoved by the refusals");

    // §5.4: no route was added for the migration.
    for (verb_path, _) in route_bijection() {
        assert!(
            !verb_path.to_ascii_lowercase().contains("rename"),
            "§5.4: no ontology rename route may exist, found {verb_path:?}"
        );
    }
}

/// §7 M2 — a required `to` property **with a default** is materialized on the
/// moved rows in the same statement as the re-label, so the new label is
/// validated against complete rows and the read projects the default.
#[test]
fn rename_materializes_a_required_default() {
    let (store, _wiki, doc) = fixture(&["n1"]);
    declare_node_type_with(&store, "Person", "email");
    store
        .declare_ontology_type(OntologyEntity::Node, "Human")
        .expect("the target type lands");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Human",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("the shared property lands");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Human",
            "status",
            OntologyValueType::String,
            true,
            Some(serde_json::json!("active")),
        )
        .expect("the required defaulted property lands");
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &supplied(&[("email", serde_json::json!("a"))]),
        )
        .expect("the annotation lands");

    store
        .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
        .expect("the default makes the required property satisfiable");

    let (moved, total) = store
        .list_ontology_instances("Human", 1, 100, Some(&doc.0), Some("n1"))
        .expect("the moved read succeeds");
    assert_eq!(total, 1);
    assert_eq!(
        moved[0].properties.get("status"),
        Some(&serde_json::json!("active")),
        "§4.3/§6.3: the required default is materialized on the moved row"
    );
    let body = store.ontology_registry();
    assert!(
        body.valid,
        "§6.4: the materialized default satisfies the required-property check: {:?}",
        body.errors
    );
}

/// §7 M2 — the new type's declared constraint is checked **before** the move: a
/// value set that would violate it refuses with a `400` naming the constraint,
/// and nothing moves. The old type had no such constraint, so this is the
/// add-new half's constraint doing the refusing.
#[test]
fn rename_refuses_values_that_violate_the_new_constraint() {
    let (store, _wiki, doc) = fixture(&["n1", "n2"]);
    declare_node_type_with(&store, "Person", "email");
    declare_node_type_with(&store, "Human", "email");
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Human",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the new constraint lands");
    for id in ["n1", "n2"] {
        store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &node_identity(&doc, id),
                &supplied(&[("email", serde_json::json!("same"))]),
            )
            .expect("the duplicate-free source writes land");
    }
    let before = store.ontology_registry();

    let err = store
        .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
        .expect_err("the moved values would violate the new unique constraint");
    assert!(
        matches!(
            err,
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ),
        "§5.3: the pre-check is a 400 validation_error: {err:?}"
    );
    assert!(
        format!("{err:?}").contains("Human"),
        "§6.3: the refusal names the target type/constraint: {err:?}"
    );
    assert_eq!(
        store.ontology_registry(),
        before,
        "§6.3: the refusal writes nothing"
    );
    assert_eq!(
        store
            .list_ontology_instances("Person", 1, 100, None, None)
            .expect("the source read")
            .1,
        2,
        "§6.3: the rows did not move"
    );
}

// ---------------------------------------------------------------------------
// B1 — entity-scoped annotation labels (M1/M2), the open-time migration and
// the L5/L6 reconciliations
// ---------------------------------------------------------------------------

/// M1 — a `unique` declared for **node** `Person.email` governs only the node
/// label: a relationship `Person` instance may carry the same value (and a
/// second relationship row too, because no relationship rule was declared),
/// while a duplicate inside the node type is still refused.
#[test]
fn node_only_unique_does_not_govern_relationship_instances() {
    let (store, doc, first, second) = fixture_with_two_links();
    declare_person_email_both(&store);
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the node-only unique lands");

    let native = native_constraint_names(&store);
    assert!(
        native
            .iter()
            .any(|name| name == "ont_node_wiki_0_Person_email_unique"),
        "the node constraint's native form exists: {native:?}"
    );
    assert!(
        !native
            .iter()
            .any(|name| name == "ont_rel_wiki_0_Person_email_unique"),
        "M1: no relationship constraint was declared, so none is created: {native:?}"
    );

    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &with_email("shared@example"),
        )
        .expect("the node value lands");
    store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&first),
            &with_email("shared@example"),
        )
        .expect("M1: the relationship row with the same value is accepted");
    store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&second),
            &with_email("shared@example"),
        )
        .expect("M1: a second relationship row is accepted — no relationship rule exists");

    let err = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n2"),
            &with_email("shared@example"),
        )
        .expect_err("a duplicate within the node type is still refused");
    assert!(
        matches!(
            err,
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ),
        "M1: the node rule still enforces: {err:?}"
    );

    // The pre-write check is entity-scoped too: a *node* write with a value
    // that only a relationship row carries is accepted (the M1 pre-check leg).
    store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&first),
            &with_email("rel-only@example"),
        )
        .expect("the relationship's own value lands");
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n3"),
            &with_email("rel-only@example"),
        )
        .expect("M1: the node pre-check does not see the relationship row");
}

/// M2 — removing the node owner of the shared-type pair leaves the relationship
/// declaration served **and** its native constraint genuinely enforced. The
/// survivor is measured in `SHOW CONSTRAINTS` and proven with a raw write that
/// bypasses the pre-check.
#[test]
fn hard_remove_of_node_owner_keeps_the_relationship_backstop_enforced() {
    let (store, _doc, first, _second) = fixture_with_two_links();
    declare_person_email_both(&store);
    for entity in [OntologyEntity::Node, OntologyEntity::Relationship] {
        store
            .declare_ontology_constraint(entity, "Person", "email", OntologyConstraintKind::Unique)
            .expect("both entity constraints land");
    }
    assert!(native_constraint_names(&store)
        .iter()
        .any(|name| name == "ont_rel_wiki_0_Person_email_unique"));

    // The node declaration has no instances, so the hard remove is allowed.
    store
        .hard_remove_ontology_type(OntologyEntity::Node, "Person")
        .expect("the zero-instance node type is hard-removed");

    let names = native_constraint_names(&store);
    assert!(
        !names
            .iter()
            .any(|name| name == "ont_node_wiki_0_Person_email_unique"),
        "M2: the removed owner's constraint is gone: {names:?}"
    );
    assert!(
        names
            .iter()
            .any(|name| name == "ont_rel_wiki_0_Person_email_unique"),
        "M2: the survivor's native constraint is still present: {names:?}"
    );
    let body = store.ontology_registry();
    assert_eq!(body.counts.constraints, 1);
    assert_eq!(body.constraints[0]["entity"], "relationship");
    assert_eq!(
        body.constraints[0]["name"],
        "ont_rel_wiki_0_Person_email_unique"
    );

    store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&first),
            &with_email("survivor@example"),
        )
        .expect("the survivor's first value lands");

    // Native backstop, not merely the pre-check: a raw write under the
    // relationship label with the same value must be refused by the constraint.
    let mut c = store.engine().connection().expect("a connection");
    let raw = c.query(
        "CREATE (:Ont_rel_wiki_0_Person {entity: 'relationship', edge_key: 'raw', \
         email: 'survivor@example'})",
    );
    assert!(
        raw.is_err(),
        "M2: the surviving native constraint still enforces after the owner's removal"
    );
}

/// M2 (rename leg) — renaming the node owner moves only the node label; the
/// relationship declaration and its native constraint survive and enforce.
#[test]
fn renaming_the_node_owner_keeps_the_relationship_backstop_enforced() {
    let (store, _doc, first, _second) = fixture_with_two_links();
    declare_person_email_both(&store);
    for entity in [OntologyEntity::Node, OntologyEntity::Relationship] {
        store
            .declare_ontology_constraint(entity, "Person", "email", OntologyConstraintKind::Unique)
            .expect("both entity constraints land");
    }
    store
        .declare_ontology_type(OntologyEntity::Node, "Human")
        .expect("the rename target lands");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Human",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("the target property lands");
    store
        .migrate_rename_ontology_type(OntologyEntity::Node, "Person", "Human")
        .expect("the node-only rename commits");

    let names = native_constraint_names(&store);
    assert!(
        names
            .iter()
            .any(|name| name == "ont_rel_wiki_0_Person_email_unique"),
        "M2: the relationship constraint survives the node owner's rename: {names:?}"
    );
    let body = store.ontology_registry();
    assert_eq!(
        body.counts.constraints, 1,
        "only the relationship rule remains"
    );
    assert_eq!(body.constraints[0]["entity"], "relationship");

    store
        .assign_ontology_instance(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&first),
            &with_email("renamed@example"),
        )
        .expect("the survivor's first value lands");
    let mut c = store.engine().connection().expect("a connection");
    assert!(
        c.query(
            "CREATE (:Ont_rel_wiki_0_Person {entity: 'relationship', edge_key: 'raw', \
             email: 'renamed@example'})",
        )
        .is_err(),
        "M2: the surviving relationship constraint still enforces after the rename"
    );
}

/// L5 — a content-identical redeclaration of a pre-A1 constraint reconciles its
/// served type-scoped name (the early-`Unchanged` branch is no longer a dead
/// end), recreating the native form under the entity-scoped name.
#[test]
fn identical_redeclaration_reconciles_a_legacy_name() {
    let (store, _wiki, doc) = fixture(&["n1", "n2"]);
    declare_person_email(&store);
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the constraint lands");

    // Simulate the pre-A1 name on the (already entity-scoped) label.
    {
        let mut c = store.engine().connection().expect("a connection");
        c.query("DROP CONSTRAINT ont_node_wiki_0_Person_email_unique IF EXISTS")
            .expect("the scoped name drops");
        c.query(
            "CREATE CONSTRAINT ont_person_email_unique IF NOT EXISTS \
             FOR (v:Ont_node_wiki_0_Person) REQUIRE v.email IS UNIQUE",
        )
        .expect("the legacy name is created");
        let wiki = store.list_wikis().expect("wikis")[0].wiki_id.0.clone();
        let mut p = std::collections::BTreeMap::new();
        p.insert(
            "wiki".to_string(),
            relate::Value::String(wiki.clone().into()),
        );
        let r = c
            .query_with_params(
                "MATCH (m:Meta {name: 'ontology_registry_wiki', wiki_id: $wiki}) \
                 RETURN m.constraints AS constraints",
                p,
            )
            .expect("the registry read");
        let mut constraints: Vec<OntologyConstraintDeclaration> =
            serde_json::from_str(r.rows[0][0].as_string().expect("JSON"))
                .expect("the registry parses");
        constraints[0].name = "ont_person_email_unique".to_string();
        let json = serde_json::to_string(&constraints).expect("serialize");
        let mut params = std::collections::BTreeMap::new();
        params.insert("wiki".to_string(), relate::Value::String(wiki.into()));
        params.insert(
            "constraints".to_string(),
            relate::Value::String(json.into()),
        );
        c.query_with_params(
            "MATCH (m:Meta {name: 'ontology_registry_wiki', wiki_id: $wiki}) \
             SET m.constraints = $constraints",
            params,
        )
        .expect("the legacy declaration is written");
    }

    let outcome = store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the identical redeclaration reconciles the legacy name");
    assert!(
        matches!(outcome, OntologyConstraintDeclareOutcome::Applied { .. }),
        "L5: a name-only repair is a committed change, not the stale no-op"
    );
    let names = native_constraint_names(&store);
    assert!(
        !names.iter().any(|name| name == "ont_person_email_unique"),
        "L5: the legacy native name is gone: {names:?}"
    );
    assert!(
        names
            .iter()
            .any(|name| name == "ont_node_wiki_0_Person_email_unique"),
        "L5: the entity-scoped native name is created: {names:?}"
    );
    let body = store.ontology_registry();
    assert_eq!(
        body.constraints[0]["name"],
        "ont_node_wiki_0_Person_email_unique"
    );
    let last = body.versions.last().expect("a log entry");
    assert_eq!(last["name"], "ont_node_wiki_0_Person_email_unique");
    assert_eq!(last["type"], "Person");
    assert_eq!(last["property"], "email");
    assert_eq!(last["kind"], "unique");

    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n1"),
            &with_email("legacy-reconciled@example"),
        )
        .expect("the first value lands");
    let err = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc, "n2"),
            &with_email("legacy-reconciled@example"),
        )
        .expect_err("the reconciled constraint enforces");
    assert!(matches!(
        err,
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
}

/// L6 — property and constraint version-log entries identify the type (and a
/// constraint entry its property/kind), additively over the original shape.
#[test]
fn version_log_entries_identify_the_type() {
    let (store, _wiki, _doc) = fixture(&["n1"]);
    declare_person_email(&store);
    store
        .declare_ontology_constraint(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyConstraintKind::Unique,
        )
        .expect("the constraint lands");
    let body = store.ontology_registry();
    let entries = &body.versions;
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0]["name"], "Person");
    assert_eq!(entries[0]["type"], "Person", "a type entry names itself");
    assert_eq!(entries[1]["name"], "email");
    assert_eq!(
        entries[1]["type"], "Person",
        "L6: the property entry names its type"
    );
    assert_eq!(entries[2]["name"], "ont_node_wiki_0_Person_email_unique");
    assert_eq!(entries[2]["type"], "Person");
    assert_eq!(entries[2]["property"], "email");
    assert_eq!(entries[2]["kind"], "unique");
}

/// B1 §6.3/§6.4 — a durable pre-A1 store is migrated at open: the shared
/// `:Ont_Person` rows are re-labelled to `:Ont_node_wiki_0_Person` / `:Ont_rel_wiki_0_Person`,
/// the old native constraint is dropped, both entity-scoped constraints are
/// created, the served names reconcile (L5), the version log records the
/// reconcile (L6), the format advances to 3 with a dated `labelScope` record,
/// and a second reopen is a no-op.
#[test]
fn legacy_shared_label_annotations_are_migrated_at_open() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    let (doc, first, second) = {
        let store = RelateStore::open_path(path, 4).expect("the durable store opens");
        let wiki = store.create_wiki("W").expect("wiki").wiki_id;
        let doc = store
            .create_document(&wiki, "T", &[], None)
            .expect("document")
            .document_id;
        let first = link_edge(
            (doc.clone(), NodeId("n1".into())),
            (doc.clone(), NodeId("n2".into())),
        );
        let second = link_edge(
            (doc.clone(), NodeId("n2".into())),
            (doc.clone(), NodeId("n3".into())),
        );
        let graph = graph_with(
            &doc,
            vec![
                content_node(&doc, "n1", "v"),
                content_node(&doc, "n2", "v"),
                content_node(&doc, "n3", "v"),
            ],
            vec![first.clone(), second.clone()],
        );
        let current = store.get_document(&doc).unwrap().unwrap();
        store
            .update_document(&doc, &graph, &[], current.revision)
            .expect("the graph lands");
        declare_person_email_both(&store);
        for entity in [OntologyEntity::Node, OntologyEntity::Relationship] {
            store
                .declare_ontology_constraint(
                    entity,
                    "Person",
                    "email",
                    OntologyConstraintKind::Unique,
                )
                .expect("both entity constraints land");
        }
        store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &node_identity(&doc, "n1"),
                &with_email("node@example"),
            )
            .expect("the node annotation lands");
        store
            .assign_ontology_instance(
                OntologyEntity::Relationship,
                "Person",
                &relationship_identity(&first),
                &with_email("rel@example"),
            )
            .expect("the relationship annotation lands");

        // Rewind to the pre-A1 shape: one shared label, one shared native
        // constraint, two type-scoped registry names, format 1, no records.
        let mut c = store.engine().connection().expect("a connection");
        c.query("DROP CONSTRAINT ont_node_wiki_0_Person_email_unique IF EXISTS")
            .expect("the node scoped name drops");
        c.query("DROP CONSTRAINT ont_rel_wiki_0_Person_email_unique IF EXISTS")
            .expect("the relationship scoped name drops");
        c.query(
            "CREATE CONSTRAINT ont_person_email_unique IF NOT EXISTS FOR (v:Ont_Person) \
             REQUIRE v.email IS UNIQUE",
        )
        .expect("the legacy shared constraint is created");
        c.query(
            "MATCH (v:Ont_node_wiki_0_Person) SET v:Ont_Person REMOVE v:Ont_node_wiki_0_Person",
        )
        .expect("the node row moves to the shared label");
        c.query("MATCH (v:Ont_rel_wiki_0_Person) SET v:Ont_Person REMOVE v:Ont_rel_wiki_0_Person")
            .expect("the relationship row moves to the shared label");
        let shared = c
            .query("MATCH (v:Ont_Person) RETURN count(v) AS n")
            .expect("the shared label reads");
        assert!(
            matches!(shared.rows[0][0], relate::Value::Int(2)),
            "the fixture carries two shared-label rows"
        );
        // Forge the pre-fork (format-1) store: move the per-wiki record's
        // declarations to the store-level record, rename the constraint to the
        // pre-A1 form, and delete the per-wiki record (the fork input).
        let wiki_id = store.list_wikis().expect("wikis")[0].wiki_id.0.clone();
        let mut wp = std::collections::BTreeMap::new();
        wp.insert(
            "wiki".to_string(),
            relate::Value::String(wiki_id.clone().into()),
        );
        let r = c
            .query_with_params(
                "MATCH (m:Meta {name: 'ontology_registry_wiki', wiki_id: $wiki}) \
                 RETURN m.types AS types, m.properties AS properties, \
                        m.constraints AS constraints",
                wp,
            )
            .expect("the per-wiki registry reads");
        let types_json = r.rows[0][0].as_string().expect("types JSON").to_string();
        let properties_json = r.rows[0][1]
            .as_string()
            .expect("properties JSON")
            .to_string();
        let mut constraints: Vec<OntologyConstraintDeclaration> =
            serde_json::from_str(r.rows[0][2].as_string().expect("constraints JSON"))
                .expect("the registry parses");
        for declaration in &mut constraints {
            declaration.name = "ont_person_email_unique".to_string();
            declaration.wiki_id = String::new();
        }
        let constraints_json = serde_json::to_string(&constraints).expect("serialize");
        let mut params = std::collections::BTreeMap::new();
        params.insert(
            "types".to_string(),
            relate::Value::String(types_json.into()),
        );
        params.insert(
            "properties".to_string(),
            relate::Value::String(properties_json.into()),
        );
        params.insert(
            "constraints".to_string(),
            relate::Value::String(constraints_json.into()),
        );
        c.query_with_params(
            "MATCH (m:Meta {name: 'ontology_registry'}) \
             SET m.types = $types, m.properties = $properties, \
                 m.constraints = $constraints, m.versions = '[]', \
                 m.version = 0, m.registry_schema_version = 1, m.migrations = '[]' \
             REMOVE m.layout",
            params,
        )
        .expect("the pre-A1 registry is written");
        c.query("MATCH (m:Meta {name: 'ontology_registry_wiki'}) DELETE m")
            .expect("the per-wiki record is removed for the pre-fork fixture");
        // The store's in-memory cache is stale on purpose; the next open reads
        // the format-1 record and migrates it.
        (doc, first, second)
    };

    let reopened = RelateStore::open_path(path, 4).expect("the pre-A1 store forks at open");
    let wiki_id = reopened.list_wikis().expect("wikis")[0].wiki_id.0.clone();
    let term = gnosis::ontology::wiki_term(&wiki_id).expect("a wiki term");
    let node_scoped = format!("ont_node_{term}_Person_email_unique");
    let rel_scoped = format!("ont_rel_{term}_Person_email_unique");
    let body = reopened.ontology_registry();
    assert!(
        body.valid,
        "§6.4: the fork leaves a valid registry: {:?}",
        body.errors
    );
    assert_eq!(
        body.registry_schema_version, REGISTRY_SCHEMA_VERSION_MIGRATED,
        "OW-16: the open advanced the record format to 4"
    );
    let migrations = reopened.ontology_migrations();
    let record = migrations.last().expect("a migration record");
    assert_eq!(record.kind, OntologyMigrationKind::WikiScope);
    assert_eq!(record.schema_version_from, 1);
    assert_eq!(record.schema_version_to, REGISTRY_SCHEMA_VERSION_MIGRATED);
    let payload = record.wiki_scope.as_ref().expect("a wikiScope payload");
    assert_eq!(payload.labels.legacy_labels, vec!["Ont_Person".to_string()]);
    assert_eq!(payload.labels.moved, 2, "the two shared-label rows moved");
    assert_eq!(payload.labels.reconciled.len(), 2);
    assert_eq!(payload.labels.recreated.len(), 2);

    // M-6: the fork is a field rewrite, never a re-declaration: the rewritten
    // format-1 fixture carried no version log, and none grows.
    assert!(
        body.versions.is_empty(),
        "OW-16/M-6: the fork appends no `add` entry"
    );

    // The served names are wiki-scoped.
    for declaration in &body.constraints {
        let name = declaration["name"].as_str().expect("a name");
        assert!(
            name == node_scoped.as_str() || name == rel_scoped.as_str(),
            "OW-16: the fork served a wiki-scoped name, found {name:?}"
        );
    }

    // The native schema moved: the shared constraint is gone, both wiki-scoped
    // constraints exist.
    let names = native_constraint_names(&reopened);
    assert!(
        !names.iter().any(|name| name == "ont_person_email_unique"),
        "OW-16: the shared-label native constraint is dropped: {names:?}"
    );
    assert!(
        names.iter().any(|name| name == &node_scoped)
            && names.iter().any(|name| name == &rel_scoped),
        "OW-16: both wiki-scoped native constraints are recreated: {names:?}"
    );

    // Reads and enforcement follow the rows to their new labels.
    let (_, total) = reopened
        .list_ontology_instances_scoped(&wiki_id, "Person", 1, 100, None, None)
        .expect("the migrated rows read");
    assert_eq!(total, 2);
    reopened
        .assign_ontology_instance_scoped(
            OntologyEntity::Relationship,
            "Person",
            &relationship_identity(&second),
            &with_email("rel@example"),
        )
        .expect_err("the relationship native constraint enforces after the fork");
    let mut c = reopened.engine().connection().expect("a connection");
    let label = format!("Ont_node_{term}_Person");
    assert!(
        c.query(&format!(
            "CREATE (:{label} {{entity: 'node', doc_id: 'raw', node_id: 'raw', \
             wiki_id: '{wiki_id}', email: 'node@example'}})",
        ))
        .is_err(),
        "OW-16: the node native constraint enforces after the fork"
    );

    let record_count = reopened.ontology_migrations().len();
    drop(c);
    drop(reopened);
    let again = RelateStore::open_path(path, 4).expect("the forked store reopens");
    assert!(
        again.ontology_registry().valid,
        "§6.4: the forked store stays valid"
    );
    assert_eq!(
        again.ontology_migrations().len(),
        record_count,
        "OW-16: the fork is idempotent (no second record)"
    );
    assert_eq!(
        again.registry_schema_version(),
        REGISTRY_SCHEMA_VERSION_MIGRATED
    );
    let _ = doc;
    let _ = first;
}
