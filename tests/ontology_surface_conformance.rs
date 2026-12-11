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
    constraint_names, OntologyBody, OntologyBuiltins, OntologyCounts, REGISTRY_SCHEMA_VERSION,
    RESERVED_EDGE_KINDS, RESERVED_NODE_KINDS, RESERVED_ROUTE_COUNT, RESERVED_WIRE_CODE_COUNT,
};
use gnosis::wire::error::code_table;
use gnosis::{route_bijection, EdgeKind, NodeKind, Store};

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

    // --- routes: the reserved 22, with O1's own row appended after them -------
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
        RESERVED_ROUTE_COUNT + 1,
        "O1 appends exactly one row after the reserved 22"
    );
    assert_eq!(
        routes[RESERVED_ROUTE_COUNT],
        ("GET /ontology", "ontology_read_handler"),
        "§3.1: O1's row is the 23rd, appended (never interleaved)"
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
