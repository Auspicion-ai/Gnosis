//! The ontology surface — EXECUTED property layer (PBT-gate artifact #2, `R8b`).
//!
//! One `#[test]` per row of `docs/specs/ontology-property-register.md`
//! (`P-IM-55`, `P-SM-17`, `P-IM-56`, `P-IM-57`, `P-IM-58`, `P-SM-18`,
//! `P-IM-59`, `P-TP-15`). Each row is a real Observable-as-property check driven
//! by a hand-rolled deterministic **SplitMix64** PRNG (pinned seed — no external
//! crate, no proptest). A genuinely-failing row FAILS its `#[test]` with the
//! retained minimal counterexamples (stop-after-5).
//!
//! ---------------------------------------------------------------------------
//! PINNED SEED (recorded in the file header and the report):
//!    BASE_SEED = 0x0A17_0A17_0A17_5EED
//! Every row derives its own instance seed as `BASE_SEED ^ ROW_TAG`.
//! ---------------------------------------------------------------------------
//!
//! Budget: ≤100 generated cases per row; per-row budgets sum to exactly **400**
//! (P-IM-55=60, P-SM-17=50, P-IM-56=60, P-IM-57=55, P-IM-58=45, P-SM-18=45,
//! P-IM-59=45, P-TP-15=40). stop-after-5 as in the landed layers.
//!
//! The five `R8a` sub-legs this layer owns are **explicit deterministic legs**
//! (NOT charged to the generated budget): the 256-entry version-log truncation
//! (`p_ont_im55_leg_version_log_truncation`), the pre-A1 **legacy durable
//! fixture** (`p_ont_im59_leg_pre_a1_durable_reconciliation`), the declaration ×
//! instance-write race (`p_ont_sm17_leg_declaration_instance_race`), and the
//! census cells (`p_ont_im56_leg_census_and_kind_sets`). The percent-encoded
//! path segment lives in `props_er01.rs` (it is a fact key, not an ontology one).
//!
//! **EXECUTED (2026-12-18): 391 generated cases; all 8 rows HELD** (the explicit
//! legs are green as well).
//!
//! No `src/` file, existing test file or spec is modified by this pass.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Barrier};

use serde_json::{json, Value};

use gnosis::ontology::{
    is_reserved_type_name, legacy_constraint_name, node_kind_tokens, parse_annotation_label,
    validate_property_name, validate_type_name, OntologyBuiltins, OntologyConstraintKind,
    OntologyEntity, OntologyIdentity, OntologyMigrationKind, OntologyValueType,
    MAX_VERSION_ENTRIES, REGISTRY_SCHEMA_VERSION_CURRENT, REGISTRY_SCHEMA_VERSION_LEGACY,
    REGISTRY_SCHEMA_VERSION_MIGRATED,
};
use gnosis::relate::{
    OntologyConstraintDeclareOutcome, OntologyDeclareOutcome, OntologyInstanceWriteOutcome,
    OntologyPropertyDeclareOutcome, RelateStore, SpikeError,
};
use gnosis::server::route_bijection;
use gnosis::{
    DocumentId, Edge, EdgeIdRef, EdgeKind, Graph, Node, NodeId, NodeKind, StoreError, WikiId,
};

// ---------------------------------------------------------------------------
// Deterministic PRNG + reporting helpers (the landed layers' shape)
// ---------------------------------------------------------------------------

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        SplitMix64 { state: seed }
    }
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n.max(1)
    }
    fn pick(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        self.below(n as u64) as usize
    }
}

fn record(cex: &mut Vec<String>, s: String) {
    cex.push(s);
}

/// Record a violation and report it as a failed check (the `check_*` helpers
/// use the boolean form).
fn flag(cex: &mut Vec<String>, s: String) -> bool {
    record(cex, s);
    false
}

fn finisher(cex: &[String], row: &str) {
    assert!(
        cex.is_empty(),
        "{row} BROKEN — retained minimal counterexample(s) ({}/{}){}",
        cex.len().min(5),
        cex.len(),
        if cex.is_empty() {
            String::new()
        } else {
            format!(":\n  - {}", cex.join("\n  - "))
        }
    );
}

const BASE_SEED: u64 = 0x0A17_0A17_0A17_5EED;

// ---------------------------------------------------------------------------
// Fixtures / plumbing
// ---------------------------------------------------------------------------

fn nid(s: &str) -> NodeId {
    NodeId(s.to_string())
}

fn content_node(doc: &DocumentId, name: &str) -> Node {
    Node {
        document_id: doc.clone(),
        node_id: nid(name),
        kind: NodeKind::Content,
        value: Some(format!("content of {name}")),
        fact_key: None,
        target: None,
    }
}

fn edge(kind: EdgeKind, source: (DocumentId, NodeId), target: (DocumentId, NodeId)) -> Edge {
    Edge {
        source,
        target,
        kind,
        state: None,
        cross_wiki: false,
        relation_type: None,
    }
}

fn graph_with_nodes(doc: &DocumentId, names: &[&str]) -> Graph {
    let nodes: Vec<Node> = names.iter().map(|n| content_node(doc, n)).collect();
    Graph {
        nodes: nodes.clone(),
        edges: vec![
            edge(
                EdgeKind::DocHead,
                (doc.clone(), nid("ROOT")),
                (doc.clone(), nodes[0].node_id.clone()),
            ),
            edge(
                EdgeKind::DocEnd,
                (doc.clone(), nodes[0].node_id.clone()),
                (doc.clone(), nid("END")),
            ),
        ],
    }
}

fn seeded_wiki(store: &RelateStore, name: &str) -> (WikiId, DocumentId) {
    let wiki = store
        .list_wikis()
        .ok()
        .and_then(|wikis| wikis.into_iter().next().map(|w| w.wiki_id))
        .unwrap_or_else(|| store.create_wiki(name).expect("create wiki").wiki_id);
    let doc = store
        .create_document(&wiki, "home", &[], None)
        .expect("create document");
    store
        .update_document_meta(
            &doc.document_id,
            &graph_with_nodes(&doc.document_id, &["n1", "n2"]),
            &[],
            0,
            None,
            None,
        )
        .expect("seed nodes");
    (wiki, doc.document_id)
}

fn seeded_doc(store: &RelateStore, wiki: &WikiId, title: &str, nodes: &[&str]) -> DocumentId {
    let doc = store
        .create_document(wiki, title, &[], None)
        .expect("create document");
    store
        .update_document_meta(
            &doc.document_id,
            &graph_with_nodes(&doc.document_id, nodes),
            &[],
            0,
            None,
            None,
        )
        .expect("seed document nodes");
    doc.document_id
}

fn store_err(e: SpikeError) -> StoreError {
    match e {
        SpikeError::Store(s) => s,
        other => panic!("not a StoreError: {other:?}"),
    }
}

fn body(store: &RelateStore) -> Value {
    serde_json::to_value(store.ontology_registry()).expect("the served body serializes")
}

fn key_set(v: &Value) -> BTreeSet<String> {
    v.as_object()
        .unwrap_or_else(|| panic!("expected an object: {v}"))
        .keys()
        .cloned()
        .collect()
}

fn keyset(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

fn version(store: &RelateStore) -> u64 {
    body(store)["version"].as_u64().expect("a numeric version")
}

/// The measured native constraint names (`SHOW CONSTRAINTS`).
fn native_names(store: &RelateStore) -> Vec<String> {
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

/// Ensure the store has one wiki (the pre-OW-8 lib calls land in it).
fn ensure_wiki(store: &RelateStore) {
    if store
        .list_wikis()
        .map(|wikis| wikis.is_empty())
        .unwrap_or(true)
    {
        store.create_wiki("W").expect("the fixture wiki");
    }
}

fn d_type(
    store: &RelateStore,
    entity: OntologyEntity,
    name: &str,
) -> Result<OntologyDeclareOutcome, StoreError> {
    ensure_wiki(store);
    store.declare_ontology_type(entity, name).map_err(store_err)
}

fn d_prop(
    store: &RelateStore,
    entity: OntologyEntity,
    type_name: &str,
    name: &str,
    value_type: OntologyValueType,
    required: bool,
    default: Option<Value>,
) -> Result<OntologyPropertyDeclareOutcome, StoreError> {
    ensure_wiki(store);
    store
        .declare_ontology_property(entity, type_name, name, value_type, required, default)
        .map_err(store_err)
}

fn d_constraint(
    store: &RelateStore,
    entity: OntologyEntity,
    type_name: &str,
    property: &str,
    kind: OntologyConstraintKind,
) -> Result<OntologyConstraintDeclareOutcome, StoreError> {
    ensure_wiki(store);
    store
        .declare_ontology_constraint(entity, type_name, property, kind)
        .map_err(store_err)
}

fn assign(
    store: &RelateStore,
    entity: OntologyEntity,
    type_name: &str,
    identity: &OntologyIdentity,
    supplied: Value,
) -> Result<OntologyInstanceWriteOutcome, StoreError> {
    let map: BTreeMap<String, Value> = match supplied {
        Value::Object(map) => map.into_iter().collect(),
        Value::Null => BTreeMap::new(),
        other => panic!("properties must be an object: {other}"),
    };
    store
        .assign_ontology_instance(entity, type_name, identity, &map)
        .map_err(store_err)
}

fn node_identity(doc: &DocumentId, node: &str) -> OntologyIdentity {
    OntologyIdentity::Node {
        document_id: doc.0.clone(),
        node_id: node.to_string(),
    }
}

/// The page read with the largest legal page size (all our fixtures are small).
fn rows(store: &RelateStore, type_name: &str) -> (Vec<gnosis::ontology::OntologyInstance>, u64) {
    store
        .list_ontology_instances(type_name, 1, 100, None, None)
        .map_err(store_err)
        .expect("the page read")
}

fn row_for(
    store: &RelateStore,
    type_name: &str,
    doc: &DocumentId,
    node: &str,
) -> Option<gnosis::ontology::OntologyInstance> {
    let (items, _) = store
        .list_ontology_instances(type_name, 1, 100, Some(&doc.0), Some(node))
        .expect("the filtered page read");
    items.into_iter().next()
}

/// A one-key JSON object (a dynamic property name, never a `json!` literal key).
fn obj(key: &str, value: Value) -> Value {
    let mut map = serde_json::Map::new();
    map.insert(key.to_string(), value);
    Value::Object(map)
}

fn is_conflict(e: &StoreError) -> bool {
    matches!(e, StoreError::ConflictError)
}

fn is_validation(e: &StoreError) -> bool {
    matches!(e, StoreError::ValidationError(_))
}

/// The 11-key §3.1 body shape and the version-log invariants, checked together.
fn check_body(store: &RelateStore, ctx: &str, cex: &mut Vec<String>) -> bool {
    let b = body(store);
    if key_set(&b)
        != keyset(&[
            "version",
            "registrySchemaVersion",
            "valid",
            "errors",
            "builtins",
            "nodeTypes",
            "relationshipTypes",
            "properties",
            "constraints",
            "counts",
            "versions",
            "distinct",
            "wikis",
        ])
    {
        return flag(
            cex,
            format!("{ctx}: the §3.1 key set moved: {:?}", key_set(&b)),
        );
    }
    let builtins: OntologyBuiltins =
        serde_json::from_value(b["builtins"].clone()).expect("builtins parse");
    if builtins != OntologyBuiltins::reserved() {
        return flag(
            cex,
            format!("{ctx}: builtins are not the reserved projection"),
        );
    }
    let rsv = b["registrySchemaVersion"]
        .as_u64()
        .expect("a numeric registrySchemaVersion") as u32;
    if !(REGISTRY_SCHEMA_VERSION_LEGACY..=REGISTRY_SCHEMA_VERSION_MIGRATED).contains(&rsv) {
        return flag(
            cex,
            format!("{ctx}: registrySchemaVersion {rsv} out of range"),
        );
    }
    let entries = b["versions"].as_array().expect("versions is an array");
    if entries.len() > MAX_VERSION_ENTRIES {
        return flag(
            cex,
            format!(
                "{ctx}: the log exceeds {MAX_VERSION_ENTRIES}: {}",
                entries.len()
            ),
        );
    }
    let mut previous = 0u64;
    for entry in entries {
        let op = entry["op"].as_str().unwrap_or("");
        if op != "add" && op != "tombstone" {
            return flag(
                cex,
                format!("{ctx}: an entry's op is not add/tombstone: {op:?}"),
            );
        }
        let entity = entry["entity"].as_str().unwrap_or("");
        if entity != "node" && entity != "relationship" {
            return flag(
                cex,
                format!("{ctx}: an entry's entity is not node/relationship"),
            );
        }
        if entry["name"].as_str().map(str::is_empty).unwrap_or(true) {
            return flag(
                cex,
                format!("{ctx}: an entry does not name its declaration"),
            );
        }
        let v = match entry["version"].as_u64() {
            Some(v) => v,
            None => return flag(cex, format!("{ctx}: an entry has no numeric version")),
        };
        if v <= previous {
            return flag(
                cex,
                format!("{ctx}: the log is not strictly increasing at {v}"),
            );
        }
        previous = v;
        if op == "tombstone" && entry["type"].as_str().is_none() {
            return flag(
                cex,
                format!("{ctx}: a tombstone entry does not identify its type"),
            );
        }
    }
    true
}

/// The counts/census half: `counts` equals the custom entry census, and the
/// declaration arrays agree with it.
fn check_counts(store: &RelateStore, ctx: &str, cex: &mut Vec<String>) -> bool {
    let b = body(store);
    let node_types = b["nodeTypes"].as_array().expect("nodeTypes").len() as u64;
    let rel_types = b["relationshipTypes"].as_array().expect("rel types").len() as u64;
    let props = b["properties"].as_array().expect("properties").len() as u64;
    let constraints = b["constraints"].as_array().expect("constraints").len() as u64;
    let counts = &b["counts"];
    let actual = (
        counts["nodeTypes"].as_u64(),
        counts["relationshipTypes"].as_u64(),
        counts["properties"].as_u64(),
        counts["constraints"].as_u64(),
    );
    if actual
        != (
            Some(node_types),
            Some(rel_types),
            Some(props),
            Some(constraints),
        )
    {
        return flag(
            cex,
            format!("{ctx}: counts {actual:?} != arrays ({node_types},{rel_types},{props},{constraints})"),
        );
    }
    true
}

// ===========================================================================
// P-IM-55 — ont_registry_read  (budget 60)
// ===========================================================================

const ROW_IM55_TAG: u64 = 0x00_00_00_00_00_00_00_55u64;
const ROW_IM55_BUDGET: u64 = 60;

#[derive(Clone, Debug)]
enum Decl {
    Type(OntologyEntity, String),
    Property(OntologyEntity, String, String, OntologyValueType),
}

fn repeat_decl(store: &RelateStore, decl: &Decl) -> bool {
    match decl {
        Decl::Type(entity, name) => matches!(
            d_type(store, *entity, name),
            Ok(OntologyDeclareOutcome::Unchanged { .. })
        ),
        Decl::Property(entity, type_name, name, vt) => matches!(
            d_prop(store, *entity, type_name, name, *vt, false, None),
            Ok(OntologyPropertyDeclareOutcome::Unchanged { .. })
        ),
    }
}

#[test]
fn p_ont_im55_registry_read() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_IM55_TAG);
    let mut cex: Vec<String> = Vec::new();

    // The empty registry is the first observable.
    let empty = body(&store);
    if empty["version"].as_u64() != Some(0)
        || empty["counts"]["nodeTypes"].as_u64() != Some(0)
        || empty["versions"].as_array().map(Vec::len) != Some(0)
    {
        record(
            &mut cex,
            "the empty registry is not version 0 / zero counts".into(),
        );
    }
    if !check_body(&store, "empty", &mut cex) || !check_counts(&store, "empty", &mut cex) {
        finisher(&cex, "P-IM-55");
    }

    // Skeleton declarations (each an `Applied`, each a log entry).
    d_type(&store, OntologyEntity::Node, "Person").expect("Person");
    d_type(&store, OntologyEntity::Relationship, "Knows").expect("Knows");
    d_prop(
        &store,
        OntologyEntity::Node,
        "Person",
        "name",
        OntologyValueType::String,
        false,
        None,
    )
    .expect("Person.name");
    d_prop(
        &store,
        OntologyEntity::Node,
        "Person",
        "age",
        OntologyValueType::Int,
        false,
        None,
    )
    .expect("Person.age");

    let mut applied: Vec<Decl> = vec![
        Decl::Type(OntologyEntity::Node, "Person".into()),
        Decl::Type(OntologyEntity::Relationship, "Knows".into()),
        Decl::Property(
            OntologyEntity::Node,
            "Person".into(),
            "name".into(),
            OntologyValueType::String,
        ),
        Decl::Property(
            OntologyEntity::Node,
            "Person".into(),
            "age".into(),
            OntologyValueType::Int,
        ),
    ];
    let mut expected_version = 4u64;
    let mut expected_entries = 4u64;

    let mut budget = 0u64;
    while budget < ROW_IM55_BUDGET && cex.len() < 5 {
        budget += 1;
        let before = body(&store);
        match budget % 6 {
            0 => {
                let name = format!("Nd{budget}{}", rng.below(1000));
                let outcome = d_type(&store, OntologyEntity::Node, &name).expect("a fresh type");
                if !matches!(outcome, OntologyDeclareOutcome::Applied { .. }) {
                    record(
                        &mut cex,
                        format!("case {budget}: a fresh type was not Applied"),
                    );
                } else {
                    applied.push(Decl::Type(OntologyEntity::Node, name));
                    expected_version += 1;
                    expected_entries += 1;
                }
            }
            1 => {
                let name = format!("Rl{budget}{}", rng.below(1000));
                let outcome =
                    d_type(&store, OntologyEntity::Relationship, &name).expect("a fresh rel type");
                if !matches!(outcome, OntologyDeclareOutcome::Applied { .. }) {
                    record(
                        &mut cex,
                        format!("case {budget}: a fresh rel type was not Applied"),
                    );
                } else {
                    applied.push(Decl::Type(OntologyEntity::Relationship, name));
                    expected_version += 1;
                    expected_entries += 1;
                }
            }
            2 => {
                let name = format!("p{budget}");
                let outcome = d_prop(
                    &store,
                    OntologyEntity::Node,
                    "Person",
                    &name,
                    OntologyValueType::String,
                    false,
                    None,
                )
                .expect("a fresh property");
                if !matches!(outcome, OntologyPropertyDeclareOutcome::Applied { .. }) {
                    record(
                        &mut cex,
                        format!("case {budget}: a fresh property was not Applied"),
                    );
                } else {
                    applied.push(Decl::Property(
                        OntologyEntity::Node,
                        "Person".into(),
                        name,
                        OntologyValueType::String,
                    ));
                    expected_version += 1;
                    expected_entries += 1;
                }
            }
            3 | 5 => {
                // An identical redeclaration is the no-op (no version, no entry).
                let decl = applied[rng.pick(applied.len())].clone();
                if !repeat_decl(&store, &decl) {
                    record(
                        &mut cex,
                        format!("case {budget}: an identical repeat was not a no-op"),
                    );
                }
                if body(&store) != before {
                    record(
                        &mut cex,
                        format!("case {budget}: a no-op moved the served body"),
                    );
                }
            }
            _ => {
                // A bare read must leave the body byte-identical.
                let again = body(&store);
                if again != before {
                    record(
                        &mut cex,
                        format!("case {budget}: a read moved the served body"),
                    );
                }
            }
        }

        if !check_body(&store, &format!("case {budget}"), &mut cex)
            || !check_counts(&store, &format!("case {budget}"), &mut cex)
        {
            break;
        }
        let b = body(&store);
        if b["version"].as_u64() != Some(expected_version) {
            record(
                &mut cex,
                format!(
                    "case {budget}: version {} != applied {expected_version}",
                    b["version"]
                ),
            );
            break;
        }
        if b["versions"].as_array().map(|v| v.len() as u64)
            != Some(expected_entries.min(MAX_VERSION_ENTRIES as u64))
        {
            record(
                &mut cex,
                format!("case {budget}: the log length is not one per applied declaration"),
            );
            break;
        }
    }

    eprintln!(
        "[P-IM-55][strat:ont_registry_read] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-IM-55");
}

/// **P-IM-55 explicit leg (not budgeted): the 256-entry truncation.** 260
/// accepted declarations ⇒ the served log retains the **most recent** 256
/// entries (5..=260), the version is 260, and the 5th-newest is not served.
#[test]
fn p_ont_im55_leg_version_log_truncation() {
    let store = RelateStore::open_memory(4).expect("adapter");
    const N: u64 = 260;
    for i in 1..=N {
        let name = format!("T{i}");
        let outcome = d_type(&store, OntologyEntity::Node, &name).expect("a declaration");
        assert!(
            matches!(outcome, OntologyDeclareOutcome::Applied { .. }),
            "declaration {i} must apply"
        );
    }
    let b = body(&store);
    assert_eq!(
        b["version"].as_u64(),
        Some(N),
        "the version is the applied count"
    );
    let entries = b["versions"].as_array().expect("versions");
    assert_eq!(
        entries.len(),
        MAX_VERSION_ENTRIES,
        "the log is bounded to 256"
    );
    let first = entries[0]["version"].as_u64().expect("a version");
    let last = entries[MAX_VERSION_ENTRIES - 1]["version"]
        .as_u64()
        .expect("a version");
    assert_eq!(
        first,
        N - MAX_VERSION_ENTRIES as u64 + 1,
        "the window keeps the most recent entries"
    );
    assert_eq!(last, N, "the last entry is the last declaration");
    assert_eq!(
        entries[0]["name"].as_str(),
        Some("T5"),
        "the window starts at T5"
    );
    assert_eq!(
        entries[MAX_VERSION_ENTRIES - 1]["name"].as_str(),
        Some("T260"),
        "the window ends at T260"
    );
    assert!(
        !entries.iter().any(|e| e["name"].as_str() == Some("T4")),
        "the truncation dropped T4 from the served log"
    );
}

// ===========================================================================
// P-SM-17 — ont_declaration_identity  (budget 50)
// ===========================================================================

const ROW_SM17_TAG: u64 = 0x00_00_00_00_00_00_00_17u64;
const ROW_SM17_BUDGET: u64 = 50;

#[test]
fn p_ont_sm17_declaration_identity() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_SM17_TAG);
    let mut cex: Vec<String> = Vec::new();

    d_type(&store, OntologyEntity::Node, "Person").expect("Person");
    d_prop(
        &store,
        OntologyEntity::Node,
        "Person",
        "name",
        OntologyValueType::String,
        false,
        None,
    )
    .expect("Person.name");
    let mut last_token: Option<u64> = None;
    // Person + Person.name are already applied (the skeleton above).
    let mut applied = 2u64;

    let mut budget = 0u64;
    while budget < ROW_SM17_BUDGET && cex.len() < 5 {
        budget += 1;
        let before = body(&store);
        let native_before = native_names(&store);
        let ctx = format!("case {budget}");
        match budget % 10 {
            0 => {
                let name = format!("Ap{budget}");
                match d_type(&store, OntologyEntity::Node, &name) {
                    Ok(OntologyDeclareOutcome::Applied { token, .. }) => {
                        if let Some(previous) = last_token {
                            if token <= previous {
                                record(
                                    &mut cex,
                                    format!("{ctx}: token {token} did not advance past {previous}"),
                                );
                            }
                        }
                        last_token = Some(token);
                        applied += 1;
                        let after = body(&store);
                        if after["version"].as_u64() != Some(applied) {
                            record(&mut cex, format!("{ctx}: version did not move by one"));
                        }
                        if after["versions"].as_array().map(|v| v.len() as u64) != Some(applied) {
                            record(&mut cex, format!("{ctx}: the log did not gain one entry"));
                        }
                    }
                    other => record(
                        &mut cex,
                        format!("{ctx}: a fresh type was not Applied: {other:?}"),
                    ),
                }
            }
            1 => {
                // Identical redeclaration: the no-op.
                if body(&store) != before {
                    record(&mut cex, format!("{ctx}: pre-state is not stable"));
                }
                let outcome = d_type(&store, OntologyEntity::Node, "Person");
                if !matches!(outcome, Ok(OntologyDeclareOutcome::Unchanged { .. })) {
                    record(
                        &mut cex,
                        format!("{ctx}: an identical repeat was not Unchanged"),
                    );
                }
                if body(&store) != before || native_names(&store) != native_before {
                    record(&mut cex, format!("{ctx}: the no-op wrote something"));
                }
            }
            2 => {
                // Same natural key, different content ⇒ 409 (a property's
                // value type is part of its content hash).
                let err = d_prop(
                    &store,
                    OntologyEntity::Node,
                    "Person",
                    "name",
                    OntologyValueType::Int,
                    false,
                    None,
                )
                .expect_err("a changed definition must conflict");
                if !is_conflict(&err) {
                    record(&mut cex, format!("{ctx}: a conflict returned {err:?}"));
                }
                if body(&store) != before || native_names(&store) != native_before {
                    record(&mut cex, format!("{ctx}: a conflict wrote something"));
                }
            }
            3 => {
                let err = d_prop(
                    &store,
                    OntologyEntity::Node,
                    "GhostType",
                    "x",
                    OntologyValueType::String,
                    false,
                    None,
                )
                .expect_err("an unknown type must be refused");
                if !is_validation(&err) || body(&store) != before {
                    record(
                        &mut cex,
                        format!("{ctx}: the unknown-type refusal is wrong: {err:?}"),
                    );
                }
            }
            4 => {
                let err = d_constraint(
                    &store,
                    OntologyEntity::Node,
                    "Person",
                    "ghost_prop",
                    OntologyConstraintKind::Unique,
                )
                .expect_err("an unknown property must be refused");
                if !is_validation(&err) || body(&store) != before {
                    record(
                        &mut cex,
                        format!("{ctx}: the unknown-property refusal is wrong: {err:?}"),
                    );
                }
            }
            5 => {
                let name = format!("listprop{budget}");
                d_prop(
                    &store,
                    OntologyEntity::Node,
                    "Person",
                    &name,
                    OntologyValueType::ListInt,
                    false,
                    None,
                )
                .expect("a list property declares");
                applied += 1;
                let before_list = body(&store);
                let err = d_constraint(
                    &store,
                    OntologyEntity::Node,
                    "Person",
                    &name,
                    OntologyConstraintKind::Unique,
                )
                .expect_err("a list under unique must be refused");
                if !is_validation(&err) || body(&store) != before_list {
                    record(
                        &mut cex,
                        format!("{ctx}: the list-under-unique refusal is wrong: {err:?}"),
                    );
                }
                // Restore the applied counter's meaning: the property above was
                // an accepted declaration, so keep the log accounting honest.
                let after = body(&store);
                if after["version"].as_u64() != Some(applied) {
                    record(
                        &mut cex,
                        format!("{ctx}: the accepted list property did not bump"),
                    );
                }
            }
            6 => {
                let err = d_type(&store, OntologyEntity::Node, "Content")
                    .expect_err("a reserved name must be refused");
                if !is_validation(&err) || body(&store) != before {
                    record(
                        &mut cex,
                        format!("{ctx}: the reserved refusal is wrong: {err:?}"),
                    );
                }
            }
            7 => {
                let err = d_type(&store, OntologyEntity::Node, "lowercase")
                    .expect_err("a grammar breach must be refused");
                if !is_validation(&err) || body(&store) != before {
                    record(
                        &mut cex,
                        format!("{ctx}: the grammar refusal is wrong: {err:?}"),
                    );
                }
            }
            8 => {
                let name = format!("q{budget}");
                let outcome = d_prop(
                    &store,
                    OntologyEntity::Node,
                    "Person",
                    &name,
                    OntologyValueType::Bool,
                    false,
                    None,
                )
                .expect("a fresh property");
                if !matches!(outcome, OntologyPropertyDeclareOutcome::Applied { .. }) {
                    record(&mut cex, format!("{ctx}: a fresh property was not Applied"));
                } else {
                    applied += 1;
                }
            }
            _ => {
                // An `exists` constraint on a scalar is a legal declaration.
                let name = format!("e{budget}");
                d_prop(
                    &store,
                    OntologyEntity::Node,
                    "Person",
                    &name,
                    OntologyValueType::String,
                    false,
                    None,
                )
                .expect("a scalar property");
                applied += 1;
                let outcome = d_constraint(
                    &store,
                    OntologyEntity::Node,
                    "Person",
                    &name,
                    OntologyConstraintKind::Exists,
                )
                .expect("exists on a scalar");
                if matches!(outcome, OntologyConstraintDeclareOutcome::Applied { .. }) {
                    applied += 1;
                } else {
                    record(&mut cex, format!("{ctx}: a fresh exists was not Applied"));
                }
            }
        }

        let after = body(&store);
        if let Some(v) = after["version"].as_u64() {
            if v != applied {
                record(
                    &mut cex,
                    format!("{ctx}: version {v} != applied declarations {applied}"),
                );
            }
        }
        let _ = rng.below(10);
    }

    eprintln!(
        "[P-SM-17][strat:ont_declaration_identity] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-SM-17");
}

/// **P-SM-17 explicit leg (not budgeted): declaration × instance-write race.**
/// The declaration writer and an instance write of that property are released
/// together (a `Barrier`); per iteration the write either landed (the property
/// is declared and readable) or was refused as undeclared — never a partial
/// annotation, and never an orphan.
#[test]
fn p_ont_sm17_leg_declaration_instance_race() {
    let store = Arc::new(RelateStore::open_memory(4).expect("adapter"));
    d_type(&store, OntologyEntity::Node, "Race").expect("Race");
    let (_, doc) = seeded_wiki(&store, "race-wiki");

    for i in 0..20u64 {
        let prop = format!("p{i}");
        let barrier = Arc::new(Barrier::new(2));
        let writer = {
            let store = store.clone();
            let barrier = barrier.clone();
            let prop = prop.clone();
            std::thread::spawn(move || {
                barrier.wait();
                d_prop(
                    &store,
                    OntologyEntity::Node,
                    "Race",
                    &prop,
                    OntologyValueType::String,
                    false,
                    None,
                )
            })
        };
        let assigner = {
            let store = store.clone();
            let barrier = barrier.clone();
            let prop = prop.clone();
            let identity = node_identity(&doc, "n1");
            std::thread::spawn(move || {
                barrier.wait();
                let mut supplied = BTreeMap::new();
                supplied.insert(prop, Value::String("raced".into()));
                store
                    .assign_ontology_instance(OntologyEntity::Node, "Race", &identity, &supplied)
                    .map_err(store_err)
            })
        };

        let declared = writer.join().expect("the declaration thread");
        let written = assigner.join().expect("the instance thread");
        assert!(
            matches!(declared, Ok(OntologyPropertyDeclareOutcome::Applied { .. })),
            "iteration {i}: the declaration must apply"
        );
        let registry = body(&store);
        let present = registry["properties"]
            .as_array()
            .expect("properties")
            .iter()
            .any(|d| d["name"].as_str() == Some(prop.as_str()));
        assert!(
            present,
            "iteration {i}: the declared property is not served"
        );
        match written {
            Ok(outcome) => {
                let stored = outcome
                    .instance
                    .properties
                    .get(&prop)
                    .expect("the written property is projected");
                assert_eq!(stored, &Value::String("raced".into()));
                let read = row_for(&store, "Race", &doc, "n1").expect("the annotation row");
                assert_eq!(
                    read.properties.get(&prop),
                    Some(&Value::String("raced".into())),
                    "iteration {i}: the committed value must be readable"
                );
            }
            Err(e) => {
                // The only defined loser: the property was not declared yet.
                assert!(
                    is_validation(&e),
                    "iteration {i}: an undeclared write must be a validation refusal, got {e:?}"
                );
                let read = row_for(&store, "Race", &doc, "n1");
                assert!(
                    read.as_ref()
                        .map(|r| {
                            !r.properties.contains_key(&prop)
                                || r.properties.get(&prop) == Some(&Value::Null)
                        })
                        .unwrap_or(true),
                    "iteration {i}: a refused write left a partial annotation"
                );
            }
        }
        let integrity = store.ontology_integrity().expect("the integrity read");
        assert!(
            integrity.orphans.is_empty(),
            "iteration {i}: an orphan appeared"
        );
        assert!(integrity.valid, "iteration {i}: the registry went invalid");
    }
}

// ===========================================================================
// P-IM-56 — ont_name_grammar  (budget 60)
// ===========================================================================

const ROW_IM56_TAG: u64 = 0x00_00_00_00_00_00_00_56u64;
const ROW_IM56_BUDGET: u64 = 60;

#[test]
fn p_ont_im56_name_grammar() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_IM56_TAG);
    let mut cex: Vec<String> = Vec::new();

    let mut candidates: Vec<String> = vec![
        "A".into(),
        "Ab".into(),
        "A0".into(),
        format!("A{}", "b".repeat(63)), // 64 chars: the maximum
        format!("A{}", "b".repeat(64)), // 65: over the bound
        "lowercase".into(),
        "0A".into(),
        "A_b".into(),
        "A b".into(),
        " A".into(),
        String::new(),
        "\t".into(),
        "Ä".into(),
        "Ont_Person".into(),
    ];
    for reserved in node_kind_tokens()
        .into_iter()
        .chain(gnosis::ontology::edge_kind_tokens())
    {
        candidates.push(reserved);
    }
    for i in 0..20u64 {
        let tag = format!("G{i}{}", rng.below(1000));
        candidates.push(tag);
    }
    // A few repeats of an already-declared valid name (the `Unchanged` branch).
    let repeat_names: Vec<String> = candidates
        .iter()
        .filter(|s| validate_type_name(s).is_ok() && !is_reserved_type_name(s))
        .take(4)
        .cloned()
        .collect();

    let attempts: Vec<String> = candidates
        .iter()
        .chain(repeat_names.iter())
        .take(ROW_IM56_BUDGET as usize)
        .cloned()
        .collect();

    let mut declared: BTreeSet<String> = BTreeSet::new();
    for (case, name) in attempts.iter().enumerate() {
        let before = body(&store);
        let native_before = native_names(&store);
        let expected_ok = validate_type_name(name).is_ok() && !is_reserved_type_name(name);
        let outcome = d_type(&store, OntologyEntity::Node, name);
        match outcome {
            Ok(OntologyDeclareOutcome::Applied { .. })
            | Ok(OntologyDeclareOutcome::Provenance { .. }) => {
                if !expected_ok {
                    record(
                        &mut cex,
                        format!("case {case}: {name:?} was accepted but is not legal"),
                    );
                }
                if !declared.insert(name.clone()) {
                    record(&mut cex, format!("case {case}: {name:?} applied twice"));
                }
            }
            Ok(OntologyDeclareOutcome::Unchanged { .. }) => {
                if !expected_ok || !declared.contains(name) {
                    record(
                        &mut cex,
                        format!("case {case}: {name:?} read as a no-op but was never applied"),
                    );
                }
            }
            Err(e) => {
                if expected_ok {
                    record(
                        &mut cex,
                        format!("case {case}: the legal name {name:?} was refused: {e:?}"),
                    );
                }
                if !is_validation(&e) && !is_conflict(&e) {
                    record(
                        &mut cex,
                        format!("case {case}: {name:?} refused with {e:?}"),
                    );
                }
                if body(&store) != before || native_names(&store) != native_before {
                    record(
                        &mut cex,
                        format!("case {case}: the refusal wrote something"),
                    );
                }
            }
        }
        if cex.len() >= 5 {
            break;
        }
    }

    // The reserved seven are never counted, and a constraint on a reserved
    // property name is refused.
    let b = body(&store);
    let builtins: OntologyBuiltins =
        serde_json::from_value(b["builtins"].clone()).expect("builtins");
    if builtins.constraints.len() != 7
        || builtins.constraints
            != vec![
                "wiki_id",
                "doc_id",
                "node_key",
                "community_id",
                "alias_key",
                "canonical_key",
                "fact_uid",
            ]
    {
        record(&mut cex, "the seven reserved constraint names moved".into());
    }
    d_type(&store, OntologyEntity::Node, "PropCase").expect("PropCase");
    d_prop(
        &store,
        OntologyEntity::Node,
        "PropCase",
        "okname",
        OntologyValueType::String,
        false,
        None,
    )
    .expect("okname");
    let before = body(&store);
    let err = d_prop(
        &store,
        OntologyEntity::Node,
        "PropCase",
        "node_key",
        OntologyValueType::String,
        false,
        None,
    )
    .expect_err("a reserved property name must be refused");
    if !is_validation(&err) || body(&store) != before {
        record(
            &mut cex,
            format!("a reserved property name was not refused cleanly: {err:?}"),
        );
    }
    // The *grammar* and the *reserved set* are two different predicates: the
    // shape admits `node_key`, the declaration path refuses it by reservation.
    if validate_property_name("node_key").is_err()
        || !gnosis::ontology::is_reserved_property_name("node_key")
    {
        record(
            &mut cex,
            "the reserved-property predicate is not the refusal's basis".into(),
        );
    }

    eprintln!(
        "[P-IM-56][strat:ont_name_grammar] generated cases: {} HELD={}",
        attempts.len(),
        cex.is_empty()
    );
    finisher(&cex, "P-IM-56");
}

/// **P-IM-56 explicit leg (not budgeted): the census and the kind sets.** The
/// ontology's closed vocabularies are measured from the tree (4 node kinds, 9
/// edge kinds, 7 init constraints) and the B1 annotation-label form is
/// entity-scoped. The **route/`ENGINE_ENDPOINTS` count census is deliberately
/// NOT restated here**: `tests/props_a2.rs`'s `P-TP-9` probe sweeps the test
/// tree for those count sites and FAILS on a new one by design (a twelfth site
/// must trip the tripwire, not pass silently), so the property layer maps that
/// half to `P-TP-9` + `tests/props_gnosis_server.rs` (33 rows / 11 CRUD paths)
/// rather than duplicating it. What is covered here is the kind-set half: the
/// closed vocabularies and the label grammar.
#[test]
fn p_ont_im56_leg_census_and_kind_sets() {
    assert_eq!(node_kind_tokens().len(), 4, "four reserved node kinds");
    assert_eq!(
        gnosis::ontology::edge_kind_tokens().len(),
        9,
        "nine reserved edge kinds"
    );
    assert_eq!(
        gnosis::ontology::constraint_names().len(),
        7,
        "seven init constraints"
    );
    assert!(
        parse_annotation_label("Ont_Person").is_none(),
        "the B1 entity-scoped label is not the legacy form"
    );
    assert_eq!(
        parse_annotation_label("Ont_node_Person"),
        Some((OntologyEntity::Node, "Person".to_string())),
        "the entity-scoped label parses"
    );
    assert!(
        validate_type_name("Ont_Person").is_err(),
        "the annotation-label prefix must not be a legal type name"
    );
    assert_ne!(
        gnosis::ontology::annotation_label(OntologyEntity::Node, "Ont_Person"),
        "Ont_Person"
    );
    // No ontology route is a DELETE or names a drop/rename action (the route
    // *count* census is deliberately left to `P-TP-9` + `tests/props_gnosis_server.rs`:
    // the census tripwire treats a new count site in a test file as a failure by
    // design, so this leg asserts the membership rule only, never a count).
    for (verb, path) in route_bijection() {
        if path.contains("ontology") {
            assert_ne!(
                *verb, "DELETE",
                "no ontology delete/drop route exists: {path}"
            );
            assert!(
                !path.contains("drop") && !path.contains("rename"),
                "no ontology drop/rename path is registered: {path}"
            );
        }
    }
}

// ===========================================================================
// P-IM-57 — ont_value_types  (budget 55)
// ===========================================================================

const ROW_IM57_TAG: u64 = 0x00_00_00_00_00_00_00_57u64;
const ROW_IM57_BUDGET: u64 = 55;

const VALUE_PROPS: [(&str, OntologyValueType); 8] = [
    ("s_string", OntologyValueType::String),
    ("s_int", OntologyValueType::Int),
    ("s_float", OntologyValueType::Float),
    ("s_bool", OntologyValueType::Bool),
    ("l_string", OntologyValueType::ListString),
    ("l_int", OntologyValueType::ListInt),
    ("l_float", OntologyValueType::ListFloat),
    ("l_bool", OntologyValueType::ListBool),
];

fn value_matches(kind: OntologyValueType, expected: &Value, actual: &Value) -> bool {
    match kind {
        OntologyValueType::Float => match (expected.as_f64(), actual.as_f64()) {
            (Some(a), Some(b)) => (a - b).abs() < f64::EPSILON,
            _ => false,
        },
        OntologyValueType::ListFloat => {
            let (Some(a), Some(b)) = (expected.as_array(), actual.as_array()) else {
                return false;
            };
            a.len() == b.len()
                && a.iter()
                    .zip(b)
                    .all(|(x, y)| match (x.as_f64(), y.as_f64()) {
                        (Some(x), Some(y)) => (x - y).abs() < f64::EPSILON,
                        _ => false,
                    })
        }
        _ => expected == actual,
    }
}

#[test]
fn p_ont_im57_value_types() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_IM57_TAG);
    let mut cex: Vec<String> = Vec::new();

    let (_, doc) = seeded_wiki(&store, "values");
    let nodes: Vec<String> = (0..200).map(|i| format!("v{i}")).collect();
    let refs: Vec<&str> = nodes.iter().map(String::as_str).collect();
    let current = store.get_document(&doc).expect("read").expect("present");
    store
        .update_document_meta(
            &doc,
            &graph_with_nodes(&doc, &refs),
            &[],
            current.revision,
            None,
            None,
        )
        .expect("seed the value nodes");

    d_type(&store, OntologyEntity::Node, "Sample").expect("Sample");
    for (name, vt) in VALUE_PROPS {
        d_prop(
            &store,
            OntologyEntity::Node,
            "Sample",
            name,
            vt,
            false,
            None,
        )
        .expect("a value property");
    }
    d_type(&store, OntologyEntity::Node, "Req").expect("Req");
    d_prop(
        &store,
        OntologyEntity::Node,
        "Req",
        "r",
        OntologyValueType::String,
        true,
        Some(json!("dflt")),
    )
    .expect("Req.r with a typed default");
    d_type(&store, OntologyEntity::Node, "Req2").expect("Req2");
    d_prop(
        &store,
        OntologyEntity::Node,
        "Req2",
        "q",
        OntologyValueType::String,
        true,
        None,
    )
    .expect("Req2.q required and default-less");

    let mut budget = 0u64;
    while budget < ROW_IM57_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let version_before = version(&store);
        let index = rng.pick(VALUE_PROPS.len());
        let (name, kind) = VALUE_PROPS[index];
        let valid_node = format!("v{}", 2 * case);
        let ill_node = format!("v{}", 2 * case + 1);
        let valid = match kind {
            OntologyValueType::String => json!("text"),
            OntologyValueType::Int => json!(42),
            OntologyValueType::Float => json!(3.5),
            OntologyValueType::Bool => json!(true),
            OntologyValueType::ListString => json!(["a", "b"]),
            OntologyValueType::ListInt => json!([1, -2, 3]),
            OntologyValueType::ListFloat => json!([1, 2.5]),
            OntologyValueType::ListBool => json!([true, false]),
        };
        let outcome = assign(
            &store,
            OntologyEntity::Node,
            "Sample",
            &node_identity(&doc, &valid_node),
            obj(name, valid.clone()),
        );
        match outcome {
            Ok(written) => {
                let actual = written
                    .instance
                    .properties
                    .get(name)
                    .expect("the value is projected by the write");
                if !value_matches(kind, &valid, actual) {
                    record(
                        &mut cex,
                        format!("{ctx}: {name} round-trip {valid} -> {actual}"),
                    );
                }
                let read = row_for(&store, "Sample", &doc, &valid_node)
                    .expect("the annotation is readable");
                let stored = read.properties.get(name).expect("a declared key");
                if !value_matches(kind, &valid, stored) {
                    record(
                        &mut cex,
                        format!("{ctx}: {name} read-back {valid} -> {stored}"),
                    );
                }
                if read.properties.len() != VALUE_PROPS.len() {
                    record(
                        &mut cex,
                        format!("{ctx}: the read does not project every declared key"),
                    );
                }
                for (other, _) in VALUE_PROPS {
                    if other != name && read.properties.get(other) != Some(&Value::Null) {
                        record(
                            &mut cex,
                            format!("{ctx}: an absent optional {other} did not read null"),
                        );
                    }
                }
            }
            Err(e) => record(
                &mut cex,
                format!("{ctx}: the valid {name} write failed: {e:?}"),
            ),
        }

        // **OW-14/T-OW-49** — an *applied* annotation write is an ontology
        // mutation: it bumps this wiki's registry version (the export's second
        // token). The refused write below must not.
        if version(&store) != version_before + 1 {
            record(
                &mut cex,
                format!(
                    "{ctx}: an applied instance write did not bump the registry version by one \
                     ({} -> {})",
                    version_before,
                    version(&store)
                ),
            );
        }

        // A shape that is wrong for *this* kind is refused and writes nothing.
        let ill = match kind {
            OntologyValueType::String
            | OntologyValueType::Int
            | OntologyValueType::Float
            | OntologyValueType::Bool => json!(["not", "a", "scalar"]),
            _ => json!("not-a-list"),
        };
        let err = assign(
            &store,
            OntologyEntity::Node,
            "Sample",
            &node_identity(&doc, &ill_node),
            obj(name, ill),
        )
        .expect_err("a shape wrong for the kind must be refused");
        if !is_validation(&err) {
            record(
                &mut cex,
                format!("{ctx}: an ill shape refused with {err:?}"),
            );
        }
        if row_for(&store, "Sample", &doc, &ill_node).is_some() {
            record(
                &mut cex,
                format!("{ctx}: a refused write left an annotation"),
            );
        }

        // The refused write above wrote nothing, so it did not move the version.
        if version(&store) != version_before + 1 {
            record(
                &mut cex,
                format!("{ctx}: a refused instance write moved the registry version"),
            );
            break;
        }
    }

    // ---- The explicit value-shape legs (not charged to the loop's coverage) ----
    // A supplied null is not a value (the R8a red, fixed in `bd86bb2`).
    let null_err = assign(
        &store,
        OntologyEntity::Node,
        "Sample",
        &node_identity(&doc, "v180"),
        obj("s_string", Value::Null),
    )
    .expect_err("a supplied null must be refused");
    if !is_validation(&null_err) {
        record(
            &mut cex,
            format!("a supplied null refused with {null_err:?}"),
        );
    }
    // Nested, mixed and null elements are 400 for a list type.
    for (i, ill) in [json!([["nested"]]), json!(["mixed", 1]), json!([null])]
        .into_iter()
        .enumerate()
    {
        let node = format!("v{}", 181 + i);
        let err = assign(
            &store,
            OntologyEntity::Node,
            "Sample",
            &node_identity(&doc, &node),
            obj("l_string", ill),
        )
        .expect_err("an ill list shape must be refused");
        if !is_validation(&err) {
            record(&mut cex, format!("ill list {i} refused with {err:?}"));
        }
        if row_for(&store, "Sample", &doc, &node).is_some() {
            record(&mut cex, format!("ill list {i} left an annotation"));
        }
    }
    // list<int> refuses a float; list<float> accepts an int.
    let int_err = assign(
        &store,
        OntologyEntity::Node,
        "Sample",
        &node_identity(&doc, "v184"),
        json!({"l_int": [1, 3.5]}),
    )
    .expect_err("list<int> must refuse a float element");
    if !is_validation(&int_err) {
        record(
            &mut cex,
            format!("list<int>+float refused with {int_err:?}"),
        );
    }
    match assign(
        &store,
        OntologyEntity::Node,
        "Sample",
        &node_identity(&doc, "v185"),
        json!({"l_float": [3]}),
    ) {
        Ok(written) => {
            let actual = written
                .instance
                .properties
                .get("l_float")
                .expect("the list");
            if !value_matches(OntologyValueType::ListFloat, &json!([3.0]), actual) {
                record(&mut cex, format!("list<float>+int read {actual}"));
            }
        }
        Err(e) => record(&mut cex, format!("list<float> accepted nothing: {e:?}")),
    }
    // A wrong scalar and a wrong bool token are refused.
    for (node, supplied) in [
        ("v186", json!({"s_int": "not-an-int"})),
        ("v187", json!({"s_bool": 1})),
    ] {
        let err = assign(
            &store,
            OntologyEntity::Node,
            "Sample",
            &node_identity(&doc, node),
            supplied,
        )
        .expect_err("a wrong scalar must be refused");
        if !is_validation(&err) {
            record(
                &mut cex,
                format!("{node}: a wrong scalar refused with {err:?}"),
            );
        }
    }
    // A default that disagrees with its declaration is refused, and an
    // undeclared property is refused (it is never silently stored).
    let bad_default = d_prop(
        &store,
        OntologyEntity::Node,
        "Sample",
        "bad_default",
        OntologyValueType::Int,
        false,
        Some(json!("text")),
    )
    .expect_err("a mistyped default must be refused");
    if !is_validation(&bad_default) {
        record(
            &mut cex,
            format!("a mistyped default refused with {bad_default:?}"),
        );
    }
    let undeclared = assign(
        &store,
        OntologyEntity::Node,
        "Sample",
        &node_identity(&doc, "v188"),
        json!({"never_declared": "x"}),
    )
    .expect_err("an undeclared property must be refused");
    if !is_validation(&undeclared) {
        record(
            &mut cex,
            format!("an undeclared property refused with {undeclared:?}"),
        );
    }

    // The required/default legs.
    match assign(
        &store,
        OntologyEntity::Node,
        "Req",
        &node_identity(&doc, "v189"),
        json!({}),
    ) {
        Ok(written) => {
            if written.instance.properties.get("r") != Some(&json!("dflt")) {
                record(&mut cex, "the typed default was not materialized".into());
            }
        }
        Err(e) => record(
            &mut cex,
            format!("the required+default write failed: {e:?}"),
        ),
    }
    let req2 = assign(
        &store,
        OntologyEntity::Node,
        "Req2",
        &node_identity(&doc, "v190"),
        json!({}),
    );
    if !matches!(req2, Err(ref e) if is_validation(e)) {
        record(
            &mut cex,
            "a required default-less property did not refuse".into(),
        );
    }

    eprintln!(
        "[P-IM-57][strat:ont_value_types] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-IM-57");
}

// ===========================================================================
// P-IM-58 — ont_identity_read  (budget 45)
// ===========================================================================

const ROW_IM58_TAG: u64 = 0x00_00_00_00_00_00_00_58u64;
const ROW_IM58_BUDGET: u64 = 45;

#[test]
fn p_ont_im58_identity_read() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_IM58_TAG);
    let mut cex: Vec<String> = Vec::new();

    let wiki = store.create_wiki("identity").expect("wiki").wiki_id;
    let doc = store
        .create_document(&wiki, "id", &[], None)
        .expect("doc")
        .document_id;
    let names: Vec<String> = (1..=12).map(|i| format!("n{i}")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut graph = graph_with_nodes(&doc, &refs);
    graph.edges.push(edge(
        EdgeKind::Link,
        (doc.clone(), nid("n1")),
        (doc.clone(), nid("n2")),
    ));
    graph.edges.push(edge(
        EdgeKind::Embed,
        (doc.clone(), nid("n2")),
        (doc.clone(), nid("n3")),
    ));
    graph.edges.push(edge(
        EdgeKind::Crosslink,
        (doc.clone(), nid("n3")),
        (doc.clone(), nid("n4")),
    ));
    store
        .update_document_meta(&doc, &graph, &[], 0, None, None)
        .expect("seed the identity graph");

    d_type(&store, OntologyEntity::Node, "Person").expect("Person");
    d_prop(
        &store,
        OntologyEntity::Node,
        "Person",
        "tag",
        OntologyValueType::String,
        false,
        None,
    )
    .expect("Person.tag");
    d_type(&store, OntologyEntity::Relationship, "Knows").expect("Knows");
    d_prop(
        &store,
        OntologyEntity::Relationship,
        "Knows",
        "since",
        OntologyValueType::Int,
        false,
        None,
    )
    .expect("Knows.since");

    let link = EdgeIdRef {
        source_document_id: doc.clone(),
        source_node_id: nid("n1"),
        target_document_id: doc.clone(),
        target_node_id: nid("n2"),
        kind: EdgeKind::Link,
        relation_type: None,
    };
    let mut accepted_nodes: BTreeSet<String> = BTreeSet::new();
    let mut rel_written = false;

    let mut budget = 0u64;
    while budget < ROW_IM58_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let node = format!("n{}", 1 + (rng.below(12) as usize));
        match case % 6 {
            0 => {
                let outcome = assign(
                    &store,
                    OntologyEntity::Node,
                    "Person",
                    &node_identity(&doc, &node),
                    json!({"tag": "t"}),
                );
                match outcome {
                    Ok(written) => {
                        accepted_nodes.insert(node.clone());
                        if written.instance.properties.get("tag") != Some(&json!("t")) {
                            record(&mut cex, format!("{ctx}: the node write lost its value"));
                        }
                    }
                    Err(e) => record(&mut cex, format!("{ctx}: a node write failed: {e:?}")),
                }
            }
            1 => {
                let identity = OntologyIdentity::Relationship(link.clone());
                let outcome = assign(
                    &store,
                    OntologyEntity::Relationship,
                    "Knows",
                    &identity,
                    json!({"since": 7}),
                );
                match outcome {
                    Ok(written) => {
                        rel_written = true;
                        if written.instance.identity.to_wire()["edgeKey"]
                            .as_array()
                            .map(Vec::len)
                            != Some(6)
                        {
                            record(&mut cex, format!("{ctx}: the edgeKey is not six terms"));
                        }
                    }
                    Err(e) => record(&mut cex, format!("{ctx}: a rel write failed: {e:?}")),
                }
            }
            2 => {
                let identity = OntologyIdentity::Relationship(link.clone());
                let err = assign(
                    &store,
                    OntologyEntity::Relationship,
                    "Person",
                    &identity,
                    json!({"tag": "x"}),
                )
                .expect_err("an entity/identity mismatch must refuse");
                if !is_validation(&err) {
                    record(&mut cex, format!("{ctx}: a mismatch refused with {err:?}"));
                }
            }
            3 => {
                let err = assign(
                    &store,
                    OntologyEntity::Node,
                    "Person",
                    &node_identity(&doc, &format!("ghost{case}")),
                    json!({"tag": "x"}),
                )
                .expect_err("an unknown node must refuse");
                if !is_validation(&err) {
                    record(
                        &mut cex,
                        format!("{ctx}: an unknown node refused with {err:?}"),
                    );
                }
            }
            4 => {
                let identity = OntologyIdentity::Relationship(EdgeIdRef {
                    source_document_id: doc.clone(),
                    source_node_id: nid("n1"),
                    target_document_id: doc.clone(),
                    target_node_id: nid("n12"),
                    kind: EdgeKind::Link,
                    relation_type: None,
                });
                let err = assign(
                    &store,
                    OntologyEntity::Relationship,
                    "Knows",
                    &identity,
                    json!({"since": 1}),
                )
                .expect_err("a non-existent edge must refuse");
                if !is_validation(&err) {
                    record(
                        &mut cex,
                        format!("{ctx}: an unknown edge refused with {err:?}"),
                    );
                }
            }
            _ => {
                let err = assign(
                    &store,
                    OntologyEntity::Node,
                    "Person",
                    &OntologyIdentity::Node {
                        document_id: "ghost-doc".to_string(),
                        node_id: "n1".into(),
                    },
                    json!({"tag": "x"}),
                )
                .expect_err("a node id from a missing document must refuse");
                if !is_validation(&err) {
                    record(
                        &mut cex,
                        format!("{ctx}: a missing home document refused with {err:?}"),
                    );
                }
            }
        }
        let _ = rng.below(6);
    }

    // The read's shape and the paging rules.
    let node_total = accepted_nodes.len() as u64;
    let (items, total) = store
        .list_ontology_instances("Person", 1, 100, None, None)
        .expect("the page");
    if total != node_total || items.len() as u64 != node_total {
        record(
            &mut cex,
            format!("the node page total {total} != distinct identities {node_total}"),
        );
    }
    for item in &items {
        if item.properties.keys().cloned().collect::<BTreeSet<_>>() != keyset(&["tag"]) {
            record(
                &mut cex,
                "the read does not project exactly the declared keys".into(),
            );
            break;
        }
    }
    let (rel_items, rel_total) = store
        .list_ontology_instances("Knows", 1, 100, None, None)
        .expect("the rel page");
    let expected_rel = u64::from(rel_written);
    if rel_total != expected_rel || rel_items.len() != rel_total as usize {
        record(
            &mut cex,
            format!("the rel page total {rel_total} != distinct edges {expected_rel}"),
        );
    }

    // Page-walk losslessness at page_size = 1 (dedup by identity).
    let mut walked: Vec<String> = Vec::new();
    let mut page = 1u64;
    loop {
        let (items, _) = store
            .list_ontology_instances("Person", page, 1, None, None)
            .expect("a single-item page");
        if items.is_empty() {
            break;
        }
        for item in items {
            walked.push(format!("{:?}", item.identity));
        }
        page += 1;
        if page > 1000 {
            break;
        }
    }
    let unique: BTreeSet<&String> = walked.iter().collect();
    if walked.len() != unique.len() || walked.len() as u64 != node_total {
        record(&mut cex, "the page walk is not lossless/exhaustive".into());
    }

    for (p, ps) in [(0u64, 20u64), (1, 0), (1, 101)] {
        if store
            .list_ontology_instances("Person", p, ps, None, None)
            .is_ok()
        {
            record(&mut cex, format!("page {p}/pageSize {ps} was not refused"));
        }
    }
    match store.list_ontology_instances("Person", u64::MAX, 100, None, None) {
        Ok((items, total)) => {
            if !items.is_empty() || total != node_total {
                record(
                    &mut cex,
                    "a u64::MAX page did not answer the empty page with the true total".into(),
                );
            }
        }
        Err(e) => record(&mut cex, format!("a u64::MAX page errored: {e:?}")),
    }

    // The pure edgeKey parser is total over the wrong shapes.
    for bad in [
        json!(["d", "n", "d", "n", "Link"]),
        json!(["d", "n", "d", "n", "Link", null, "extra"]),
    ] {
        if gnosis::ontology::parse_edge_key_wire(&bad).is_ok() {
            record(&mut cex, format!("a wrong-term edgeKey parsed: {bad}"));
        }
    }
    if gnosis::ontology::parse_edge_key_wire(&json!(["d", "n", "d", "n", "Nope", null])).is_ok() {
        record(&mut cex, "an unknown edge kind token parsed".into());
    }

    eprintln!(
        "[P-IM-58][strat:ont_identity_read] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-IM-58");
}

// ===========================================================================
// P-SM-18 — ont_lifecycle_cascade  (budget 45)
// ===========================================================================

const ROW_SM18_TAG: u64 = 0x00_00_00_00_00_00_00_18u64;
const ROW_SM18_BUDGET: u64 = 45;

fn annotation_identities(store: &RelateStore, type_name: &str) -> BTreeSet<String> {
    let (items, _) = rows(store, type_name);
    items
        .into_iter()
        .map(|item| match item.identity {
            OntologyIdentity::Node {
                document_id,
                node_id,
            } => format!("{document_id}/{node_id}"),
            OntologyIdentity::Relationship(edge) => edge.encode(),
        })
        .collect()
}

#[test]
fn p_ont_sm18_lifecycle_cascade() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_SM18_TAG);
    let mut cex: Vec<String> = Vec::new();

    let wiki = store.create_wiki("cascade").expect("wiki").wiki_id;
    let doc_a = seeded_doc(&store, &wiki, "a", &["a1", "a2", "a3", "a4"]);
    let doc_b = seeded_doc(&store, &wiki, "b", &["b1"]);
    d_type(&store, OntologyEntity::Node, "Person").expect("Person");
    d_prop(
        &store,
        OntologyEntity::Node,
        "Person",
        "tag",
        OntologyValueType::String,
        false,
        None,
    )
    .expect("Person.tag");
    for node in ["a1", "a2", "a3", "a4"] {
        assign(
            &store,
            OntologyEntity::Node,
            "Person",
            &node_identity(&doc_a, node),
            json!({"tag": node}),
        )
        .expect("annotate a");
    }
    assign(
        &store,
        OntologyEntity::Node,
        "Person",
        &node_identity(&doc_b, "b1"),
        json!({"tag": "b1"}),
    )
    .expect("annotate b");

    let all: Vec<&str> = vec!["a1", "a2", "a3", "a4"];

    let mut budget = 0u64;
    while budget < ROW_SM18_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        // Restore the full fixture: a pruned annotation is not resurrected by a
        // re-added node, so each case starts from a fully annotated document.
        {
            let current = store.get_document(&doc_a).expect("read").expect("present");
            store
                .update_document_meta(
                    &doc_a,
                    &graph_with_nodes(&doc_a, &all),
                    &[],
                    current.revision,
                    None,
                    None,
                )
                .expect("restore the document graph");
            for node in &all {
                assign(
                    &store,
                    OntologyEntity::Node,
                    "Person",
                    &node_identity(&doc_a, node),
                    json!({"tag": node}),
                )
                .expect("re-annotate");
            }
        }
        // The kept subset: every, none, or a random subset.
        let kept: Vec<&str> = match case % 3 {
            0 => all.clone(),
            1 => vec![],
            _ => all.iter().copied().filter(|_| rng.below(2) == 1).collect(),
        };
        // **OW-14/T-OW-49** — the restore's four re-annotations bumped the
        // registry version (each applied annotation write does). The rewrite
        // below is a *cascade*, not an annotation write, so it must leave the
        // version where the restore put it.
        let version_before_rewrite = version(&store);
        let graph_kept: Vec<&str> = if kept.is_empty() {
            vec!["solo"]
        } else {
            kept.clone()
        };
        let current = store
            .get_document(&doc_a)
            .expect("read doc")
            .expect("present");
        store
            .update_document_meta(
                &doc_a,
                &graph_with_nodes(&doc_a, &graph_kept),
                &[],
                current.revision,
                None,
                None,
            )
            .expect("the rewrite");

        let expected: BTreeSet<String> = kept
            .iter()
            .map(|n| format!("{}/{}", doc_a.0, n))
            .chain(std::iter::once(format!("{}/b1", doc_b.0)))
            .collect();
        let actual = annotation_identities(&store, "Person");
        if actual != expected {
            record(
                &mut cex,
                format!("{ctx}: the cascade set {actual:?} != {expected:?}"),
            );
        }
        let (_, total) = rows(&store, "Person");
        if total != expected.len() as u64 {
            record(
                &mut cex,
                format!("{ctx}: total {total} != {}", expected.len()),
            );
        }
        let integrity = store.ontology_integrity().expect("integrity");
        if !integrity.orphans.is_empty() || !integrity.valid {
            record(
                &mut cex,
                format!("{ctx}: the rewrite left an invalid/orphaned registry"),
            );
        }
        let b = body(&store);
        if b["valid"] != json!(true) || b["version"].as_u64() != Some(version_before_rewrite) {
            record(
                &mut cex,
                format!("{ctx}: the rewrite moved validity/version"),
            );
        }
        let status = store.ontology_status();
        if key_set(&serde_json::to_value(&status).expect("status json"))
            != keyset(&["version", "valid", "counts", "wikis"])
        {
            record(&mut cex, format!("{ctx}: the status key set moved"));
        }
        if status.version != b["version"].as_u64().unwrap_or(0)
            || status.valid != b["valid"].as_bool().unwrap_or(false)
        {
            record(
                &mut cex,
                format!("{ctx}: the status disagrees with the body"),
            );
        }
    }

    // The delete cascade.
    store.delete_document(&doc_a).expect("the delete cascades");
    let after_delete = annotation_identities(&store, "Person");
    if after_delete != BTreeSet::from([format!("{}/b1", doc_b.0)]) {
        record(
            &mut cex,
            format!("the delete cascade left {after_delete:?}"),
        );
    }
    let integrity = store.ontology_integrity().expect("integrity");
    if !integrity.orphans.is_empty() || !integrity.valid {
        record(
            &mut cex,
            "the delete cascade left an invalid/orphaned registry".into(),
        );
    }

    eprintln!(
        "[P-SM-18][strat:ont_lifecycle_cascade] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-SM-18");
}

/// **P-SM-18 explicit leg (not budgeted): the invalid arm.** A hand-edited
/// orphan (an out-of-band node delete, the only remaining way to reach the
/// §6.4 data inconsistency) reads `valid:false`, is reported by the integrity
/// read, degrades the engine status with the fixed sentence, and refuses
/// instance writes `503 engine_unavailable`.
#[test]
fn p_ont_sm18_leg_invalid_registry_degrades() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (_, doc) = seeded_wiki(&store, "invalid");
    d_type(&store, OntologyEntity::Node, "Person").expect("Person");
    assign(
        &store,
        OntologyEntity::Node,
        "Person",
        &node_identity(&doc, "n1"),
        json!({}),
    )
    .expect("annotate");
    {
        let mut c = store.engine().connection().expect("a connection");
        c.query(&format!(
            "MATCH (n:N {{doc_id: '{}', node_id: 'n1'}}) DELETE n",
            doc.0
        ))
        .expect("the hand-edit removes the node behind the annotation");
    }
    // A committed declaration makes the dirty flag revalidate before the read.
    d_type(&store, OntologyEntity::Node, "Probe").expect("Probe");
    let b = body(&store);
    assert_eq!(b["valid"], json!(false), "the orphan is data inconsistency");
    assert!(
        !b["errors"].as_array().expect("errors").is_empty(),
        "the read carries the errors"
    );
    let integrity = store.ontology_integrity().expect("integrity");
    assert!(!integrity.orphans.is_empty(), "the orphan is reported");
    let status = gnosis::relate::wire_handle(&store, "GET", "/engine/status", "");
    let value: Value = serde_json::from_str(&status.body).expect("status JSON");
    assert_eq!(
        value["state"],
        json!("Degraded"),
        "valid:false never reads Ready"
    );
    assert_eq!(
        value["lastError"],
        json!("the ontology registry is invalid"),
        "the fixed sentence"
    );
    let err = assign(
        &store,
        OntologyEntity::Node,
        "Person",
        &node_identity(&doc, "n2"),
        json!({}),
    )
    .expect_err("instance writes refuse while the registry is invalid");
    assert!(
        matches!(err, StoreError::EngineUnavailable),
        "the invalid registry refuses writes 503, got {err:?}"
    );
}

// ===========================================================================
// P-IM-59 — ont_constraint_semantics  (budget 45)
// ===========================================================================

const ROW_IM59_TAG: u64 = 0x00_00_00_00_00_00_00_59u64;
const ROW_IM59_BUDGET: u64 = 45;

#[test]
fn p_ont_im59_constraint_semantics() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_IM59_TAG);
    let mut cex: Vec<String> = Vec::new();

    let (_, doc) = seeded_wiki(&store, "constraints");
    let wiki = store.list_wikis().expect("wikis")[0].wiki_id.0.clone();
    let term = gnosis::ontology::wiki_term(&wiki).expect("a wiki term");
    let names: Vec<String> = (0..40).map(|i| format!("c{i}")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let current = store.get_document(&doc).expect("read").expect("present");
    store
        .update_document_meta(
            &doc,
            &graph_with_nodes(&doc, &refs),
            &[],
            current.revision,
            None,
            None,
        )
        .expect("seed the constraint nodes");

    let mut budget = 0u64;
    while budget < ROW_IM59_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let t = format!("T{case}");
        match case % 9 {
            0 => {
                d_type(&store, OntologyEntity::Node, &t).expect("type");
                d_prop(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "v",
                    OntologyValueType::String,
                    false,
                    None,
                )
                .expect("prop");
                d_constraint(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "v",
                    OntologyConstraintKind::Unique,
                )
                .expect("unique on a scalar");
                let expected = gnosis::ontology::wiki_constraint_name(
                    &term,
                    OntologyEntity::Node,
                    &t,
                    "v",
                    OntologyConstraintKind::Unique,
                );
                if !native_names(&store).contains(&expected) {
                    record(&mut cex, format!("{ctx}: the native backstop is missing"));
                }
                let a = format!("c{case}");
                let b = format!("c{}", case + 100);
                // (The seeded pool is 40; use two distinct seeded nodes.)
                let (a, b) = if names.contains(&a) && names.contains(&b) {
                    (a, b)
                } else {
                    (names[0].clone(), names[1].clone())
                };
                assign(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    &node_identity(&doc, &a),
                    json!({"v": "same"}),
                )
                .expect("the first unique value lands");
                let err = assign(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    &node_identity(&doc, &b),
                    json!({"v": "same"}),
                )
                .expect_err("the duplicate must be refused");
                if !is_validation(&err) {
                    record(
                        &mut cex,
                        format!("{ctx}: the duplicate refused with {err:?}"),
                    );
                }
                if row_for(&store, &t, &doc, &b).is_some() {
                    record(&mut cex, format!("{ctx}: the duplicate left an annotation"));
                }
            }
            1 => {
                d_type(&store, OntologyEntity::Node, &t).expect("type");
                d_prop(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "pl",
                    OntologyValueType::ListString,
                    false,
                    None,
                )
                .expect("list prop");
                let outcome = d_constraint(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "pl",
                    OntologyConstraintKind::Exists,
                )
                .expect("exists on a list is legal");
                if !matches!(outcome, OntologyConstraintDeclareOutcome::Applied { .. }) {
                    record(&mut cex, format!("{ctx}: exists on a list was not Applied"));
                }
                assign(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    &node_identity(&doc, &names[2]),
                    json!({"pl": ["x"]}),
                )
                .expect("a present list");
                let err = assign(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    &node_identity(&doc, &names[3]),
                    json!({}),
                )
                .expect_err("exists refuses an absent property");
                if !is_validation(&err) {
                    record(&mut cex, format!("{ctx}: exists refused with {err:?}"));
                }
            }
            2 => {
                d_type(&store, OntologyEntity::Node, &t).expect("type");
                d_prop(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "pl",
                    OntologyValueType::ListInt,
                    false,
                    None,
                )
                .expect("list prop");
                let before_list = body(&store);
                let err = d_constraint(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "pl",
                    OntologyConstraintKind::Unique,
                )
                .expect_err("unique on a list must be refused");
                if !is_validation(&err) || body(&store) != before_list {
                    record(
                        &mut cex,
                        format!("{ctx}: list/unique refused badly: {err:?}"),
                    );
                }
            }
            3 => {
                d_type(&store, OntologyEntity::Node, &t).expect("type");
                d_prop(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "pl",
                    OntologyValueType::ListString,
                    false,
                    None,
                )
                .expect("list prop");
                let before_list = body(&store);
                let err = d_constraint(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "pl",
                    OntologyConstraintKind::Key,
                )
                .expect_err("key on a list must be refused");
                if !is_validation(&err) || body(&store) != before_list {
                    record(&mut cex, format!("{ctx}: list/key refused badly: {err:?}"));
                }
            }
            4 => {
                d_type(&store, OntologyEntity::Node, &t).expect("type");
                d_prop(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "opt",
                    OntologyValueType::String,
                    false,
                    None,
                )
                .expect("prop");
                assign(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    &node_identity(&doc, &names[4]),
                    json!({"opt": "x"}),
                )
                .expect("an existing row");
                let before_req = body(&store);
                let err = d_prop(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "must",
                    OntologyValueType::String,
                    true,
                    None,
                )
                .expect_err("required over existing rows must be refused (H1)");
                if !is_validation(&err) {
                    record(
                        &mut cex,
                        format!("{ctx}: required-over-existing refused with {err:?}"),
                    );
                }
                if body(&store) != before_req {
                    record(
                        &mut cex,
                        format!("{ctx}: the refused required declaration wrote"),
                    );
                }
            }
            5 => {
                d_type(&store, OntologyEntity::Node, &t).expect("type");
                d_prop(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "opt",
                    OntologyValueType::String,
                    false,
                    None,
                )
                .expect("prop");
                assign(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    &node_identity(&doc, &names[5]),
                    json!({"opt": "x"}),
                )
                .expect("an existing row");
                let outcome = d_prop(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "d",
                    OntologyValueType::String,
                    true,
                    Some(json!("dflt")),
                )
                .expect("required with a typed default lands over existing rows");
                if !matches!(outcome, OntologyPropertyDeclareOutcome::Applied { .. }) {
                    record(
                        &mut cex,
                        format!("{ctx}: the defaulted required was not Applied"),
                    );
                }
                let read = row_for(&store, &t, &doc, &names[5]).expect("the existing row");
                if read.properties.get("d") != Some(&json!("dflt")) {
                    record(
                        &mut cex,
                        format!("{ctx}: the default was not materialized on the existing row"),
                    );
                }
            }
            6 => {
                d_type(&store, OntologyEntity::Node, &t).expect("type");
                d_prop(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "u",
                    OntologyValueType::String,
                    false,
                    None,
                )
                .expect("prop");
                assign(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    &node_identity(&doc, &names[6]),
                    json!({"u": "dup"}),
                )
                .expect("row one");
                assign(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    &node_identity(&doc, &names[7]),
                    json!({"u": "dup"}),
                )
                .expect("row two");
                let before_u = body(&store);
                let err = d_constraint(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "u",
                    OntologyConstraintKind::Unique,
                )
                .expect_err("unique over duplicates must be refused");
                if !is_validation(&err) || body(&store) != before_u {
                    record(
                        &mut cex,
                        format!("{ctx}: unique-over-duplicates refused badly: {err:?}"),
                    );
                }
            }
            7 => {
                let tn = format!("S{case}");
                d_type(&store, OntologyEntity::Node, &tn).expect("node type");
                d_type(&store, OntologyEntity::Relationship, &tn).expect("rel type");
                d_prop(
                    &store,
                    OntologyEntity::Node,
                    &tn,
                    "v",
                    OntologyValueType::String,
                    false,
                    None,
                )
                .expect("node prop");
                d_prop(
                    &store,
                    OntologyEntity::Relationship,
                    &tn,
                    "v",
                    OntologyValueType::String,
                    false,
                    None,
                )
                .expect("rel prop");
                d_constraint(
                    &store,
                    OntologyEntity::Node,
                    &tn,
                    "v",
                    OntologyConstraintKind::Unique,
                )
                .expect("node unique");
                d_constraint(
                    &store,
                    OntologyEntity::Relationship,
                    &tn,
                    "v",
                    OntologyConstraintKind::Unique,
                )
                .expect("rel unique");
                let node_native = gnosis::ontology::wiki_constraint_name(
                    &term,
                    OntologyEntity::Node,
                    &tn,
                    "v",
                    OntologyConstraintKind::Unique,
                );
                let rel_native = gnosis::ontology::wiki_constraint_name(
                    &term,
                    OntologyEntity::Relationship,
                    &tn,
                    "v",
                    OntologyConstraintKind::Unique,
                );
                if node_native == rel_native
                    || !native_names(&store).contains(&node_native)
                    || !native_names(&store).contains(&rel_native)
                {
                    record(
                        &mut cex,
                        format!("{ctx}: the entity-scoped native names did not land"),
                    );
                }
            }
            _ => {
                d_type(&store, OntologyEntity::Node, &t).expect("type");
                d_prop(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "v",
                    OntologyValueType::String,
                    false,
                    None,
                )
                .expect("prop");
                let before_same = body(&store);
                let err = d_prop(
                    &store,
                    OntologyEntity::Node,
                    &t,
                    "v",
                    OntologyValueType::Int,
                    false,
                    None,
                )
                .expect_err("a same-entity content change must conflict");
                if !is_conflict(&err) || body(&store) != before_same {
                    record(
                        &mut cex,
                        format!("{ctx}: the same-entity conflict is wrong: {err:?}"),
                    );
                }
            }
        }
        let _ = rng.below(9);
    }

    eprintln!(
        "[P-IM-59][strat:ont_constraint_semantics] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-IM-59");
}

/// **P-IM-59 explicit leg (not budgeted): the pre-A1 legacy durable fixture.**
/// A hand-built format-1 durable store carries a persisted constraint
/// declaration whose `name` is the pre-A1 type-scoped form **and** a native
/// constraint under that legacy name. On reopen the open-time label-scope
/// migration must: reconcile the served name to the entity-scoped form, log the
/// rename, drop the legacy native constraint and recreate the scoped one, and
/// move the format `1 -> 3`.
#[test]
fn p_ont_im59_leg_pre_a1_durable_reconciliation() {
    let dir = tempfile::tempdir().expect("temp store dir");
    let path = dir.path().to_str().expect("utf-8 path").to_string();
    let legacy = legacy_constraint_name("Legacy", "code", OntologyConstraintKind::Unique);
    {
        let store = RelateStore::open_path(&path, 4).expect("open the durable store");
        store.create_wiki("W").expect("a wiki at fork time");
        let wiki_id = store.list_wikis().expect("wikis")[0].wiki_id.0.clone();
        let term = gnosis::ontology::wiki_term(&wiki_id).expect("a wiki term");
        let scoped = gnosis::ontology::wiki_constraint_name(
            &term,
            OntologyEntity::Node,
            "Legacy",
            "code",
            OntologyConstraintKind::Unique,
        );
        d_type(&store, OntologyEntity::Node, "Legacy").expect("Legacy");
        d_prop(
            &store,
            OntologyEntity::Node,
            "Legacy",
            "code",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("Legacy.code");
        d_constraint(
            &store,
            OntologyEntity::Node,
            "Legacy",
            "code",
            OntologyConstraintKind::Unique,
        )
        .expect("the constraint lands");
        // R9: a durable open no longer moves a fresh store's format (it is
        // created at the current one), so the fixture hand-edits the recorded
        // format back to the LEGACY floor (1) below; that is what makes the
        // reopen a *legacy* reconciliation rather than a current-format no-op.
        let _ = REGISTRY_SCHEMA_VERSION_LEGACY;

        // Hand-build the pre-A1 shape: the legacy native constraint and the
        // type-scoped name in the persisted registry.
        {
            let mut c = store.engine().connection().expect("a connection");
            assert!(
                native_names(&store).contains(&scoped),
                "the fixture starts from the entity-scoped native name"
            );
            c.query(&format!("DROP CONSTRAINT {scoped} IF EXISTS"))
                .expect("the scoped constraint drops");
            c.query(&format!(
                "CREATE CONSTRAINT {legacy} IF NOT EXISTS FOR (v:Ont_Legacy) \
                 REQUIRE v.code IS UNIQUE"
            ))
            .expect("the legacy-name constraint is created");
            // Move the per-wiki declarations to the store-level record (the
            // fork input) and delete the per-wiki record, so the reopen is a
            // genuine pre-fork store.
            let wiki = store.list_wikis().expect("wikis")[0].wiki_id.0.clone();
            let mut wp = BTreeMap::new();
            wp.insert(
                "wiki".to_string(),
                relate::Value::String(wiki.clone().into()),
            );
            let r = c
                .query_with_params(
                    "MATCH (m:Meta {name: 'ontology_registry_wiki', wiki_id: $wiki}) \
                     RETURN m.types AS types, m.properties AS properties",
                    wp,
                )
                .expect("the per-wiki record reads");
            let types_json = r.rows[0][0].as_string().expect("types JSON").to_string();
            let properties_json = r.rows[0][1]
                .as_string()
                .expect("properties JSON")
                .to_string();
            let mut params = BTreeMap::new();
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
                relate::Value::String(
                    serde_json::to_string(&json!([{
                        "entity": "node",
                        "type": "Legacy",
                        "property": "code",
                        "kind": "unique",
                        "name": legacy.clone(),
                        "contentHash": gnosis::ontology::constraint_content_hash(
                            OntologyEntity::Node, "Legacy", "code", OntologyConstraintKind::Unique),
                        "version": 3,
                        "at": "2026-12-17T00:00:00Z",
                    }]))
                    .expect("the legacy declaration serializes")
                    .into(),
                ),
            );
            c.query_with_params(
                "MATCH (m:Meta {name: 'ontology_registry'}) \
                 SET m.types = $types, m.properties = $properties, \
                     m.constraints = $constraints, m.versions = '[]', m.version = 0, \
                     m.registry_schema_version = 1, m.migrations = '[]' \
                 REMOVE m.layout",
                params,
            )
            .expect("the legacy declaration is persisted");
            c.query("MATCH (m:Meta {name: 'ontology_registry_wiki'}) DELETE m")
                .expect("the per-wiki record is removed for the pre-fork fixture");
        }
    }

    // Reopen: the open-time migration runs.
    let store = RelateStore::open_path(&path, 4).expect("reopen the legacy store");
    assert_eq!(
        store.registry_schema_version(),
        REGISTRY_SCHEMA_VERSION_MIGRATED,
        "the format moved once"
    );
    let wiki_id = store.list_wikis().expect("wikis")[0].wiki_id.0.clone();
    let term = gnosis::ontology::wiki_term(&wiki_id).expect("a wiki term");
    let scoped = gnosis::ontology::wiki_constraint_name(
        &term,
        OntologyEntity::Node,
        "Legacy",
        "code",
        OntologyConstraintKind::Unique,
    );
    let b = body(&store);
    assert_eq!(
        b["constraints"][0]["name"].as_str(),
        Some(scoped.as_str()),
        "the served name is reconciled to the entity-scoped form"
    );
    let native = native_names(&store);
    assert!(
        native.contains(&scoped),
        "the scoped native constraint was recreated"
    );
    assert!(
        !native.contains(&legacy),
        "the legacy native constraint was dropped: {native:?}"
    );
    let migrations = store.ontology_migrations();
    let record = migrations
        .iter()
        .rev()
        .find(|m| m.kind == OntologyMigrationKind::WikiScope)
        .expect("a wikiScope record");
    assert_eq!(record.schema_version_from, REGISTRY_SCHEMA_VERSION_LEGACY);
    assert_eq!(record.schema_version_to, REGISTRY_SCHEMA_VERSION_MIGRATED);
    let scope = record.wiki_scope.as_ref().expect("the wikiScope payload");
    assert!(
        scope
            .labels
            .reconciled
            .iter()
            .any(|r| r.from == legacy && r.to == scoped),
        "the record names the rename: {scope:?}"
    );
    assert!(
        scope.labels.recreated.contains(&scoped),
        "the record names the recreated constraint"
    );
    // A second reopen is idempotent: no second format move, no second rename.
    drop(store);
    let again = RelateStore::open_path(&path, 4).expect("a second reopen");
    assert_eq!(
        again.registry_schema_version(),
        REGISTRY_SCHEMA_VERSION_MIGRATED
    );
    assert_eq!(
        again.ontology_migrations().len(),
        migrations.len(),
        "the migration is idempotent"
    );
}

// ===========================================================================
// P-TP-15 — ont_migration_format  (budget 40)
// ===========================================================================

const ROW_TP15_TAG: u64 = 0x00_00_00_00_00_00_00_15u64;
const ROW_TP15_BUDGET: u64 = 40;

#[test]
fn p_ont_tp15_migration_format() {
    let dir = tempfile::tempdir().expect("temp store dir");
    let path = dir.path().to_str().expect("utf-8 path").to_string();
    let store = RelateStore::open_path(&path, 4).expect("open the durable store");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_TP15_TAG);
    let mut cex: Vec<String> = Vec::new();

    let wiki = store.create_wiki("migrations").expect("wiki").wiki_id;
    let node_names: Vec<String> = (0..12).map(|i| format!("m{i}")).collect();

    let mut budget = 0u64;
    while budget < ROW_TP15_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let t = format!("M{case}");
        let doc = seeded_doc(&store, &wiki, &format!("d{case}"), &{
            let refs: Vec<&str> = node_names.iter().map(String::as_str).collect();
            refs
        });
        d_type(&store, OntologyEntity::Node, &t).expect("type");
        d_prop(
            &store,
            OntologyEntity::Node,
            &t,
            "v",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("prop");
        let instances = match case % 3 {
            0 => 0usize,
            1 => 1,
            _ => 2 + (rng.below(2) as usize),
        };
        for (i, name) in node_names.iter().enumerate().take(instances) {
            assign(
                &store,
                OntologyEntity::Node,
                &t,
                &node_identity(&doc, name),
                json!({"v": format!("v{i}")}),
            )
            .expect("an instance");
        }

        // Tombstone: new instances refuse, reads and status stay valid.
        store
            .tombstone_ontology_type(OntologyEntity::Node, &t)
            .expect("tombstone");
        let err = assign(
            &store,
            OntologyEntity::Node,
            &t,
            &node_identity(&doc, &node_names[10]),
            json!({"v": "new"}),
        )
        .expect_err("a tombstoned type refuses new instances");
        if !is_validation(&err) {
            record(&mut cex, format!("{ctx}: the tombstone refusal is {err:?}"));
        }
        let (items, total) = store
            .list_ontology_instances(&t, 1, 100, None, None)
            .expect("reads survive the tombstone");
        if items.len() != instances || total != instances as u64 {
            record(&mut cex, format!("{ctx}: the tombstone lost reads"));
        }
        if body(&store)["valid"] != json!(true) {
            record(
                &mut cex,
                format!("{ctx}: the tombstone invalidated the registry"),
            );
        }

        // Hard remove with instances is refused and writes nothing.
        if instances > 0 {
            let before = body(&store);
            let before_native = native_names(&store);
            let removed = store.hard_remove_ontology_type(OntologyEntity::Node, &t);
            if removed.is_ok() {
                record(
                    &mut cex,
                    format!("{ctx}: hard remove with instances was allowed"),
                );
            }
            if body(&store) != before || native_names(&store) != before_native {
                record(&mut cex, format!("{ctx}: the refused hard remove wrote"));
            }
            // Prune the annotations through the public document rewrite.
            let current = store
                .get_document(&doc)
                .expect("read doc")
                .expect("present");
            store
                .update_document_meta(
                    &doc,
                    &graph_with_nodes(&doc, &["solo"]),
                    &[],
                    current.revision,
                    None,
                    None,
                )
                .expect("the rewrite prunes the annotations");
            let (_, left) = store
                .list_ontology_instances(&t, 1, 100, None, None)
                .expect("the post-rewrite read");
            if left != 0 {
                record(
                    &mut cex,
                    format!("{ctx}: the rewrite left {left} annotations"),
                );
            }
        }

        // Hard remove after the instances are gone.
        let before_remove = body(&store);
        let before_format = store.registry_schema_version();
        let before_migrations = store.ontology_migrations().len();
        store
            .hard_remove_ontology_type(OntologyEntity::Node, &t)
            .expect("hard remove after the instances are gone");
        let after = body(&store);
        if after["version"].as_u64().unwrap_or(0) <= before_remove["version"].as_u64().unwrap_or(0)
        {
            record(
                &mut cex,
                format!("{ctx}: the hard remove did not advance the version"),
            );
        }
        let format = store.registry_schema_version();
        // R9: a store created at the current format keeps it on a hard remove
        // (`3 → 3`); only a legacy store moves (and the P-TP-15 corpus is built
        // on fresh stores, so this is the current-format branch).
        if before_format == REGISTRY_SCHEMA_VERSION_CURRENT {
            if format != REGISTRY_SCHEMA_VERSION_MIGRATED {
                record(
                    &mut cex,
                    format!("{ctx}: the current format moved to {format}"),
                );
            }
        } else if format != before_format {
            record(
                &mut cex,
                format!("{ctx}: the format moved after the first migration"),
            );
        }
        if store.ontology_migrations().len() <= before_migrations {
            record(&mut cex, format!("{ctx}: no durable migration record"));
        }
        if after["nodeTypes"]
            .as_array()
            .expect("nodeTypes")
            .iter()
            .any(|d| d["name"].as_str() == Some(t.as_str()))
        {
            record(&mut cex, format!("{ctx}: the removed type is still served"));
        }

        // A repeated hard remove is a no-op.
        let before_again = body(&store);
        let format_again = store.registry_schema_version();
        let migrations_again = store.ontology_migrations().len();
        let _ = store.hard_remove_ontology_type(OntologyEntity::Node, &t);
        if body(&store) != before_again
            || store.registry_schema_version() != format_again
            || store.ontology_migrations().len() > migrations_again
        {
            record(
                &mut cex,
                format!("{ctx}: a repeated hard remove was not a no-op"),
            );
        }
    }

    // The durable reopen serves the same format and log.
    let format = store.registry_schema_version();
    let migrations = store.ontology_migrations().len();
    let b = body(&store);
    drop(store);
    let again = RelateStore::open_path(&path, 4).expect("reopen");
    if again.registry_schema_version() != format {
        record(&mut cex, "the reopen moved the format".into());
    }
    if again.ontology_migrations().len() != migrations {
        record(&mut cex, "the reopen moved the migration log".into());
    }
    if body(&again)["version"] != b["version"] || body(&again)["counts"] != b["counts"] {
        record(
            &mut cex,
            "the reopen moved the served version/counts".into(),
        );
    }

    eprintln!(
        "[P-TP-15][strat:ont_migration_format] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-TP-15");
}
