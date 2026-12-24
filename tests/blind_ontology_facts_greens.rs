//! **Blind-greens target — A2 `R8a` (ontology registry/instances + the fact
//! reads/writes/lifecycle).**
//!
//! Authority (authored from the specs alone; no `src/` and no existing test's
//! assertions were consulted):
//!
//! * `docs/specs/ontology-surface-spec.md` §1 (the reservation), §3 (the six
//!   routes, the shapes, §3.4 idempotency, §3.5 the validation matrix), §4
//!   (properties, the value-type set, required/default, write-time validation,
//!   read projection), §5 (constraints), §6 (versioning, migrations, status),
//!   §9.1 (Q1–Q6), §12 (the landed records).
//! * `docs/specs/er-01-fact-read-surface-review.md` §4/§9/§11/§12 (the two
//!   reads, the filters, the snapshot cursor, cross-wiki marking, refusals).
//! * `docs/specs/er-01-fact-write-review.md` §3/§4/§8/§10/§11 (the create
//!   route, C-3, the token, B2's hardening).
//! * `docs/specs/er-02-fact-lifecycle-review.md` §3/§7/§9 (home node, update,
//!   delete, the precondition, P-SM-4's "cites or homes", A3).
//! * `docs/specs/4-3-facts-property-register.md` (P-SM-1…P-SM-5, P-TP-1/2,
//!   P-IM-1).
//! * `docs/specs/ontology-facts-adversarial-report.md` §2 (the findings) and
//!   **§3.2's 33 candidate invariants** — this target is one `bo_*`/`bf_*` cell
//!   per invariant (or a small group where the fixture is shared).
//! * `docs/specs/engine-wire-contract.md` §11 (the 24-row code/status map) and
//!   §14.7–§14.9 (the ontology/fact consumer appendices).
//! * the canonical `docs/specs/gnosis.md` §4.3 (fact/citation).
//!
//! Plumbing only (constructors, fixture seeding, `SHOW CONSTRAINTS`,
//! `wire_handle`): the suite's public store API and its wire dispatcher.
//! Every assertion is derived from the spec clause named at the cell.

use std::collections::BTreeSet;
use std::sync::Barrier;

use serde_json::{json, Value};

use gnosis::ontology::{
    OntologyConstraintKind, OntologyEntity, OntologyIdentity, OntologyValueType, INIT_CONSTRAINTS,
    MAX_VERSION_ENTRIES, REGISTRY_SCHEMA_VERSION_CURRENT, REGISTRY_SCHEMA_VERSION_MIGRATED,
    RESERVED_ROUTE_COUNT, RESERVED_WIRE_CODE_COUNT,
};
use gnosis::relate::{wire_handle, RelateStore, SpikeError, WireResponse};
use gnosis::server::route_bijection;
use gnosis::wire::crud::ENGINE_ENDPOINTS;
use gnosis::wire::error::code_table;
use gnosis::{
    Authority, Authorship, AuthorshipSource, DocumentId, Edge, EdgeKind, Graph, ListFactsFilter,
    Node, NodeId, NodeKind, ReferenceState, StoreError, UpdateFactRequest, WikiId,
};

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

/// A graph whose content nodes are `names`, framed by the doc-head/doc-end
/// edges the document write expects.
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

/// A document with the given content nodes plus one `Link` edge `from -> to`.
fn graph_with_link(doc: &DocumentId, names: &[&str], from: &str, to: &str) -> Graph {
    let mut graph = graph_with_nodes(doc, names);
    graph.edges.push(edge(
        EdgeKind::Link,
        (doc.clone(), nid(from)),
        (doc.clone(), nid(to)),
    ));
    graph
}

fn seeded_wiki(store: &RelateStore, name: &str) -> (WikiId, DocumentId) {
    // Reuse a wiki with this name, and the single auto-created "W" a pre-OW-8
    // lib declaration landed in; otherwise create the requested wiki (so a test
    // that seeds two named wikis still gets two).
    let wiki = match store.list_wikis() {
        Ok(wikis) => {
            if let Some(found) = wikis.iter().find(|w| w.name == name) {
                found.wiki_id.clone()
            } else if wikis.len() == 1 && wikis[0].name == "W" {
                wikis[0].wiki_id.clone()
            } else {
                store.create_wiki(name).expect("create wiki").wiki_id
            }
        }
        Err(_) => store.create_wiki(name).expect("create wiki").wiki_id,
    };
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

fn seeded_doc_with_link(
    store: &RelateStore,
    wiki: &WikiId,
    title: &str,
    nodes: &[&str],
    from: &str,
    to: &str,
) -> DocumentId {
    let doc = store
        .create_document(wiki, title, &[], None)
        .expect("create document");
    store
        .update_document_meta(
            &doc.document_id,
            &graph_with_link(&doc.document_id, nodes, from, to),
            &[],
            0,
            None,
            None,
        )
        .expect("seed the document graph with its link");
    doc.document_id
}

fn agent_authorship() -> Authorship {
    Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::HumanSenior,
    }
}

fn authorship_json() -> Value {
    json!({"source": "Agent", "authority": "HumanSenior"})
}

fn envelope(method: &str, args: Value) -> String {
    json!({
        "schemaVersion": gnosis::wire::envelope::CURRENT_SCHEMA_VERSION,
        "idFormat": gnosis::wire::envelope::ID_FORMAT_OPAQUE_STRING_V1,
        "payload": {"method": method, "args": args},
    })
    .to_string()
}

fn json_of(resp: &WireResponse) -> Value {
    serde_json::from_str(&resp.body)
        .unwrap_or_else(|e| panic!("body must be JSON ({e}): {}", resp.body))
}

/// The in-process seam the bin's six ontology handlers use: the store method plus
/// the landed ontology codecs (`encode_ontology_*`). The lib dispatcher
/// (`wire_handle`) does not route these six paths (its table is the CRUD/A2 set),
/// so the cells drive the same store seam and the same encoders the handlers do;
/// the socket layer is covered by `bo31` and the bijection by `bo32`.
fn post(store: &RelateStore, path: &str, method: &str, args: Value) -> (u16, Value) {
    match path {
        "/ontology/types" => ontology_type_write(store, &args, method),
        "/ontology/properties" => ontology_property_write(store, &args, method),
        "/ontology/constraints" => ontology_constraint_write(store, &args, method),
        "/ontology/instances" => ontology_instance_write(store, &args, method),
        _ => {
            let resp = wire_handle(store, "POST", path, &envelope(method, args));
            (resp.status, json_of(&resp))
        }
    }
}

fn get(store: &RelateStore, path_and_query: &str) -> (u16, Value) {
    match path_and_query {
        "/ontology" => (
            200,
            serde_json::to_value(store.ontology_registry()).expect("the registry body"),
        ),
        other => {
            if let Some(query) = other.strip_prefix("/ontology/instances?") {
                return instances_page(store, query);
            }
            let resp = wire_handle(store, "GET", path_and_query, "");
            (resp.status, json_of(&resp))
        }
    }
}

fn envelope_json(env: gnosis::wire::envelope::Envelope) -> Value {
    let text = env.to_json().expect("the envelope serializes");
    serde_json::from_str(&text).expect("the envelope is JSON")
}

fn validation(message: &str) -> (u16, Value) {
    (400, json!({"code": "validation_error", "message": message}))
}

fn rendered_error(err: StoreError) -> (u16, Value) {
    let status = gnosis::server::server_status(&err)
        .map(|(s, _)| s)
        .unwrap_or(500);
    (
        status,
        json!({"code": err.wire_code(), "message": err.to_string()}),
    )
}

fn wire_error(err: SpikeError) -> (u16, Value) {
    rendered_error(store_err(err))
}

fn entity_arg(args: &Value) -> Result<OntologyEntity, (u16, Value)> {
    match args.get("entity").and_then(Value::as_str) {
        Some("node") => Ok(OntologyEntity::Node),
        Some("relationship") => Ok(OntologyEntity::Relationship),
        _ => Err(validation("§3.5: entity must be node or relationship")),
    }
}

fn string_arg(args: &Value, key: &str) -> Result<String, (u16, Value)> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| validation(&format!("§3.1: {key} is required")))
}

fn first_wiki(store: &RelateStore) -> String {
    match store.list_wikis() {
        Ok(wikis) => match wikis.into_iter().next() {
            Some(wiki) => wiki.wiki_id.0,
            None => store.create_wiki("W").expect("the fixture wiki").wiki_id.0,
        },
        Err(_) => String::new(),
    }
}

fn ontology_type_write(store: &RelateStore, args: &Value, _method: &str) -> (u16, Value) {
    use gnosis::wire::ontology::{
        encode_ontology_applied, encode_ontology_noop, encode_ontology_provenance,
        ontology_result_value, OntologyMethod,
    };
    let entity = match entity_arg(args) {
        Ok(e) => e,
        Err(e) => return e,
    };
    let name = match string_arg(args, "name") {
        Ok(n) => n,
        Err(e) => return e,
    };
    match store.declare_ontology_type_in(&first_wiki(store), entity, &name) {
        Ok(gnosis::relate::OntologyDeclareOutcome::Applied { declaration, token }) => {
            let result = ontology_result_value(&declaration);
            (
                200,
                envelope_json(encode_ontology_applied(
                    OntologyMethod::DeclareOntologyType,
                    result,
                    token,
                )),
            )
        }
        Ok(gnosis::relate::OntologyDeclareOutcome::Provenance { declaration, token }) => {
            let result = ontology_result_value(&declaration);
            (
                200,
                envelope_json(encode_ontology_provenance(
                    OntologyMethod::DeclareOntologyType,
                    result,
                    token,
                )),
            )
        }
        Ok(gnosis::relate::OntologyDeclareOutcome::Unchanged { declaration }) => {
            let result = ontology_result_value(&declaration);
            (
                200,
                envelope_json(encode_ontology_noop(
                    OntologyMethod::DeclareOntologyType,
                    result,
                )),
            )
        }
        Err(e) => wire_error(e),
    }
}

fn ontology_property_write(store: &RelateStore, args: &Value, _method: &str) -> (u16, Value) {
    use gnosis::wire::ontology::{
        encode_ontology_applied, encode_ontology_noop, encode_ontology_provenance,
        ontology_result_value, OntologyMethod,
    };
    let entity = match entity_arg(args) {
        Ok(e) => e,
        Err(e) => return e,
    };
    let type_name = match string_arg(args, "type") {
        Ok(t) => t,
        Err(e) => return e,
    };
    let name = match string_arg(args, "name") {
        Ok(n) => n,
        Err(e) => return e,
    };
    let value_type = match args
        .get("valueType")
        .and_then(Value::as_str)
        .and_then(OntologyValueType::from_wire)
    {
        Some(vt) => vt,
        None => return validation("§4.1: the value-type token is closed"),
    };
    let required = args
        .get("required")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let default = match args.get("default") {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.clone()),
    };
    match store.declare_ontology_property_in(
        &first_wiki(store),
        entity,
        &type_name,
        &name,
        value_type,
        required,
        default,
    ) {
        Ok(gnosis::relate::OntologyPropertyDeclareOutcome::Applied { declaration, token }) => {
            let result = ontology_result_value(&declaration);
            (
                200,
                envelope_json(encode_ontology_applied(
                    OntologyMethod::DeclareOntologyProperty,
                    result,
                    token,
                )),
            )
        }
        Ok(gnosis::relate::OntologyPropertyDeclareOutcome::Provenance { declaration, token }) => {
            let result = ontology_result_value(&declaration);
            (
                200,
                envelope_json(encode_ontology_provenance(
                    OntologyMethod::DeclareOntologyProperty,
                    result,
                    token,
                )),
            )
        }
        Ok(gnosis::relate::OntologyPropertyDeclareOutcome::Unchanged { declaration }) => {
            let result = ontology_result_value(&declaration);
            (
                200,
                envelope_json(encode_ontology_noop(
                    OntologyMethod::DeclareOntologyProperty,
                    result,
                )),
            )
        }
        Err(e) => wire_error(e),
    }
}

fn ontology_constraint_write(store: &RelateStore, args: &Value, _method: &str) -> (u16, Value) {
    use gnosis::wire::ontology::{
        encode_ontology_applied, encode_ontology_noop, encode_ontology_provenance,
        ontology_result_value, OntologyMethod,
    };
    let entity = match entity_arg(args) {
        Ok(e) => e,
        Err(e) => return e,
    };
    let type_name = match string_arg(args, "type") {
        Ok(t) => t,
        Err(e) => return e,
    };
    let property = match string_arg(args, "property") {
        Ok(p) => p,
        Err(e) => return e,
    };
    let kind = match args
        .get("kind")
        .and_then(Value::as_str)
        .and_then(OntologyConstraintKind::from_wire)
    {
        Some(k) => k,
        None => return validation("§5.1: the constraint-kind token is closed"),
    };
    match store.declare_ontology_constraint_in(
        &first_wiki(store),
        entity,
        &type_name,
        &property,
        kind,
    ) {
        Ok(gnosis::relate::OntologyConstraintDeclareOutcome::Applied { declaration, token }) => {
            let result = ontology_result_value(&declaration);
            (
                200,
                envelope_json(encode_ontology_applied(
                    OntologyMethod::DeclareOntologyConstraint,
                    result,
                    token,
                )),
            )
        }
        Ok(gnosis::relate::OntologyConstraintDeclareOutcome::Provenance { declaration, token }) => {
            let result = ontology_result_value(&declaration);
            (
                200,
                envelope_json(encode_ontology_provenance(
                    OntologyMethod::DeclareOntologyConstraint,
                    result,
                    token,
                )),
            )
        }
        Ok(gnosis::relate::OntologyConstraintDeclareOutcome::Unchanged { declaration }) => {
            let result = ontology_result_value(&declaration);
            (
                200,
                envelope_json(encode_ontology_noop(
                    OntologyMethod::DeclareOntologyConstraint,
                    result,
                )),
            )
        }
        Err(e) => wire_error(e),
    }
}

fn edge_kind_from_wire(token: &str) -> Option<EdgeKind> {
    match token {
        "Link" => Some(EdgeKind::Link),
        "Embed" => Some(EdgeKind::Embed),
        "Crosslink" => Some(EdgeKind::Crosslink),
        "DocHead" => Some(EdgeKind::DocHead),
        "NextSection" => Some(EdgeKind::NextSection),
        "DocEnd" => Some(EdgeKind::DocEnd),
        "DocChild" => Some(EdgeKind::DocChild),
        "Relation" => Some(EdgeKind::Relation),
        "Member" => Some(EdgeKind::Member),
        _ => None,
    }
}

fn identity_arg(entity: OntologyEntity, args: &Value) -> Result<OntologyIdentity, (u16, Value)> {
    use gnosis::ontology::OntologyIdentity;
    match entity {
        OntologyEntity::Node => {
            if args.get("edgeKey").is_some() {
                return Err(validation("§3.1: a node identity is documentId+nodeId"));
            }
            let document_id = string_arg(args, "documentId")?;
            let node_id = string_arg(args, "nodeId")?;
            Ok(OntologyIdentity::Node {
                document_id,
                node_id,
            })
        }
        OntologyEntity::Relationship => {
            if args.get("documentId").is_some() || args.get("nodeId").is_some() {
                return Err(validation("§3.1: a relationship identity is the edgeKey"));
            }
            let key = args
                .get("edgeKey")
                .and_then(Value::as_array)
                .ok_or_else(|| validation("§3.1: edgeKey is required"))?;
            if key.len() != 6 {
                return Err(validation("§3.1: the edgeKey has exactly six terms"));
            }
            let term = |i: usize| -> Result<&str, (u16, Value)> {
                key[i]
                    .as_str()
                    .ok_or_else(|| validation("§3.1: an edgeKey term is a string or null"))
            };
            let kind = term(4)
                .ok()
                .and_then(edge_kind_from_wire)
                .ok_or_else(|| validation("§1.2: the edge kind token is closed"))?;
            Ok(OntologyIdentity::Relationship(gnosis::EdgeIdRef {
                source_document_id: DocumentId(term(0)?.to_string()),
                source_node_id: nid(term(1)?),
                target_document_id: DocumentId(term(2)?.to_string()),
                target_node_id: nid(term(3)?),
                kind,
                relation_type: key[5].as_str().map(str::to_string),
            }))
        }
    }
}

fn ontology_instance_write(store: &RelateStore, args: &Value, _method: &str) -> (u16, Value) {
    use gnosis::wire::ontology::{encode_ontology_applied, OntologyMethod};
    let entity = match entity_arg(args) {
        Ok(e) => e,
        Err(e) => return e,
    };
    let type_name = match string_arg(args, "type") {
        Ok(t) => t,
        Err(e) => return e,
    };
    let identity = match identity_arg(entity, args) {
        Ok(i) => i,
        Err(e) => return e,
    };
    let supplied = match args.get("properties") {
        Some(Value::Object(map)) => map
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect::<std::collections::BTreeMap<String, Value>>(),
        None | Some(Value::Null) => std::collections::BTreeMap::new(),
        Some(_) => return validation("§3.1: properties is an object"),
    };
    match store.assign_ontology_instance(entity, &type_name, &identity, &supplied) {
        Ok(outcome) => (
            200,
            envelope_json(encode_ontology_applied(
                OntologyMethod::AssignOntologyInstance,
                outcome.instance.to_wire(),
                outcome.token,
            )),
        ),
        Err(e) => wire_error(e),
    }
}

fn instances_page(store: &RelateStore, query: &str) -> (u16, Value) {
    use gnosis::ontology::OntologyInstancePage;
    let mut type_name: Option<String> = None;
    let mut page: u64 = 1;
    let mut page_size: u64 = 20;
    let mut document_id: Option<String> = None;
    let mut node_id: Option<String> = None;
    let mut wiki_id: Option<String> = None;
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        match key {
            "type" => type_name = Some(value.to_string()),
            "page" => match value.parse::<u64>() {
                Ok(v) => page = v,
                Err(_) => return validation("§3.1: page is numeric"),
            },
            "pageSize" => match value.parse::<u64>() {
                Ok(v) => page_size = v,
                Err(_) => return validation("§3.1: pageSize is numeric"),
            },
            "wikiId" => wiki_id = Some(value.to_string()),
            "documentId" => document_id = Some(value.to_string()),
            "nodeId" => node_id = Some(value.to_string()),
            // §3.1: an unknown param is ignored (the U4 rule).
            _ => {}
        }
    }
    let type_name = match type_name {
        Some(t) => t,
        None => return validation("§3.1: type is required"),
    };
    if page < 1 {
        return validation("§3.1: page >= 1");
    }
    if !(1..=100).contains(&page_size) {
        return validation("§3.1: 1 <= pageSize <= 100");
    }
    let wiki = match wiki_id {
        Some(wiki) => wiki,
        None => match store.list_wikis() {
            Ok(wikis) => match wikis.first() {
                Some(wiki) => wiki.wiki_id.0.clone(),
                None => return validation("§3.1: no wiki"),
            },
            Err(e) => return wire_error(e),
        },
    };
    match store.list_ontology_instances_scoped(
        &wiki,
        &type_name,
        page,
        page_size,
        document_id.as_deref(),
        node_id.as_deref(),
    ) {
        Ok((items, total)) => {
            let page_body = OntologyInstancePage {
                items: items.iter().map(|i| i.to_wire()).collect(),
                total,
                page,
                page_size,
            };
            (200, serde_json::to_value(page_body).expect("the page body"))
        }
        Err(e) => wire_error(e),
    }
}

/// The F2 envelope's payload; a top-level body is tolerated only where the
/// route is a read (plain JSON, §3.2).
fn payload(v: &Value) -> &Value {
    v.get("payload").unwrap_or(v)
}

/// The rendered error code: a write is the F2 envelope (`payload.error.code`),
/// a plain-JSON read carries the canonical `{code,message}` body (§4.3).
fn error_code(v: &Value) -> String {
    if let Some(code) = v.get("code").and_then(Value::as_str) {
        return code.to_string();
    }
    if let Some(code) = v.pointer("/payload/error/code").and_then(Value::as_str) {
        return code.to_string();
    }
    panic!("no rendered error code in {v}");
}

fn has_token(v: &Value) -> bool {
    payload(v).get("commitToken").is_some()
}

fn decimal_token(v: &Value) -> u64 {
    payload(v)
        .get("commitToken")
        .unwrap_or_else(|| panic!("no commitToken in {v}"))
        .as_str()
        .expect("§3.2: the commitToken is a decimal string")
        .parse()
        .expect("§3.2: the commitToken is a decimal integer")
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

fn registry(store: &RelateStore) -> Value {
    let (status, body) = get(store, "/ontology");
    assert_eq!(status, 200, "GET /ontology: {body}");
    body
}

fn ontology_version(store: &RelateStore) -> u64 {
    registry(store)["version"]
        .as_u64()
        .expect("§3.1: version is a number")
}

fn counts(store: &RelateStore) -> Value {
    registry(store)["counts"].clone()
}

fn versions(store: &RelateStore) -> Vec<Value> {
    registry(store)["versions"]
        .as_array()
        .expect("§3.1: versions is an array")
        .clone()
}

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

// -- ontology declarations over the wire ------------------------------------

fn declare_type(store: &RelateStore, entity: &str, name: &str) -> (u16, Value) {
    post(
        store,
        "/ontology/types",
        "declareOntologyType",
        json!({"caller": "blind", "entity": entity, "name": name}),
    )
}

fn declare_property(
    store: &RelateStore,
    entity: &str,
    type_name: &str,
    name: &str,
    value_type: &str,
    required: bool,
    default: Value,
) -> (u16, Value) {
    post(
        store,
        "/ontology/properties",
        "declareOntologyProperty",
        json!({
            "caller": "blind",
            "entity": entity,
            "type": type_name,
            "name": name,
            "valueType": value_type,
            "required": required,
            "default": default,
        }),
    )
}

fn declare_constraint(
    store: &RelateStore,
    entity: &str,
    type_name: &str,
    property: &str,
    kind: &str,
) -> (u16, Value) {
    post(
        store,
        "/ontology/constraints",
        "declareOntologyConstraint",
        json!({
            "caller": "blind",
            "entity": entity,
            "type": type_name,
            "property": property,
            "kind": kind,
        }),
    )
}

fn assign_node_instance(
    store: &RelateStore,
    type_name: &str,
    doc: &DocumentId,
    node: &str,
    properties: Value,
) -> (u16, Value) {
    post(
        store,
        "/ontology/instances",
        "assignOntologyInstance",
        json!({
            "caller": "blind",
            "entity": "node",
            "type": type_name,
            "documentId": doc.0,
            "nodeId": node,
            "properties": properties,
        }),
    )
}

fn list_instances(store: &RelateStore, query: &str) -> (u16, Value) {
    get(store, &format!("/ontology/instances?{query}"))
}

fn node_identity_wire(doc: &DocumentId, node: &str) -> Value {
    json!({"documentId": doc.0, "nodeId": node})
}

fn edge_key_wire(edge: &Edge) -> Value {
    json!([
        edge.source.0 .0,
        edge.source.1 .0,
        edge.target.0 .0,
        edge.target.1 .0,
        format!("{:?}", edge.kind),
        edge.relation_type,
    ])
}

// -- facts ------------------------------------------------------------------

fn create_fact_args(
    wiki: &WikiId,
    doc: &DocumentId,
    node_id: Option<&str>,
    key: &str,
    value: &str,
    citations: &[(&DocumentId, &str)],
) -> Value {
    let mut args = json!({
        "caller": "shell-1",
        "authorship": authorship_json(),
        "wikiId": wiki.0,
        "documentId": doc.0,
        "factKey": key,
        "value": value,
        "citations": citations
            .iter()
            .map(|(d, n)| json!({"documentId": d.0, "nodeId": n}))
            .collect::<Vec<_>>(),
    });
    if let Some(node) = node_id {
        args["nodeId"] = json!(node);
    }
    args
}

fn create_fact_wire(
    store: &RelateStore,
    wiki: &WikiId,
    doc: &DocumentId,
    node_id: Option<&str>,
    key: &str,
    value: &str,
    citations: &[(&DocumentId, &str)],
) -> (u16, Value) {
    post(
        store,
        "/graph/facts",
        "createFact",
        create_fact_args(wiki, doc, node_id, key, value, citations),
    )
}

fn update_fact_wire(
    store: &RelateStore,
    wiki: &WikiId,
    key: &str,
    value: &str,
    citations: &[(&DocumentId, &str)],
    node_id: Option<&str>,
    precondition: Option<&str>,
) -> (u16, Value) {
    let mut args = json!({
        "caller": "shell-1",
        "authorship": authorship_json(),
        "wikiId": wiki.0,
        "value": value,
        "citations": citations
            .iter()
            .map(|(d, n)| json!({"documentId": d.0, "nodeId": n}))
            .collect::<Vec<_>>(),
    });
    if let Some(node) = node_id {
        args["nodeId"] = json!(node);
    }
    if let Some(p) = precondition {
        args["precondition"] = json!(p);
    }
    post(
        store,
        &format!("/graph/facts/{key}/update"),
        "updateFact",
        args,
    )
}

fn delete_fact_wire(
    store: &RelateStore,
    wiki: &WikiId,
    key: &str,
    precondition: Option<&str>,
) -> (u16, Value) {
    let mut args = json!({"caller": "shell-1", "wikiId": wiki.0});
    if let Some(p) = precondition {
        args["precondition"] = json!(p);
    }
    post(
        store,
        &format!("/graph/facts/{key}/delete"),
        "deleteFact",
        args,
    )
}

fn facts_page(store: &RelateStore, wiki: &WikiId, query: &str) -> (u16, Value) {
    get(store, &format!("/wikis/{}/facts?{query}", wiki.0))
}

fn fact_view(store: &RelateStore, wiki: &WikiId, key: &str) -> (u16, Value) {
    get(store, &format!("/wikis/{}/facts/{key}", wiki.0))
}

fn stored_fact_total(store: &RelateStore, wiki: &WikiId) -> u64 {
    store
        .list_facts(wiki, &ListFactsFilter::default())
        .expect("list_facts")
        .total
}

fn store_err(e: SpikeError) -> StoreError {
    match e {
        SpikeError::Store(s) => s,
        other => panic!("not a StoreError: {other:?}"),
    }
}

/// A spawned `gnosis-server` over a **seeded durable store**: the transport is the
/// real socket, so the cells that assert a read route's shape/status/refusals are
/// black-box. `stop()` kills the child and lets the caller reopen the store for
/// the deep (store-level) assertions.
struct Live {
    child: Option<std::process::Child>,
    dir: tempfile::TempDir,
    path: String,
    port: u16,
    token: String,
}

impl Live {
    fn seeded(seed: impl FnOnce(&RelateStore)) -> Live {
        let dir = tempfile::tempdir().expect("temp store dir");
        let path = dir.path().to_str().expect("utf-8 path").to_string();
        {
            let store = RelateStore::open_path(&path, 4).expect("seed the durable store");
            seed(&store);
        }
        Self::spawn(dir, path)
    }

    fn empty() -> Live {
        Self::seeded(|_| {})
    }

    fn spawn(dir: tempfile::TempDir, path: String) -> Live {
        use std::io::BufRead;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
        let port = listener.local_addr().expect("local addr").port();
        drop(listener);
        #[allow(clippy::zombie_processes)]
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_gnosis-server"))
            .arg("--port")
            .arg(port.to_string())
            .env("GNOSIS_SERVER_STORE_PATH", &path)
            .env_remove("GNOSIS_SERVER_OLLAMA_URL")
            .env_remove("GNOSIS_SERVER_OLLAMA_MODEL")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("spawn gnosis-server");
        let stdout = child.stdout.take().expect("piped stdout");
        let mut reader = std::io::BufReader::new(stdout);
        let mut line = String::new();
        let mut token = None;
        while token.is_none() {
            line.clear();
            let read = reader
                .read_line(&mut line)
                .expect("read the child's stdout");
            assert_ne!(read, 0, "the child closed stdout before its hand-over line");
            if let Some(rest) = line.strip_prefix("gnosis-server: transport token: ") {
                token = Some(rest.trim_end().to_string());
            }
        }
        let live = Live {
            child: Some(child),
            dir,
            path,
            port,
            token: token.expect("the hand-over token"),
        };
        for _ in 0..200 {
            if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
                let (status, _) = live.get("/engine/status");
                assert_eq!(
                    status, 200,
                    "the status route answers once the port is bound"
                );
                return live;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        panic!("gnosis-server did not become ready on port {port}");
    }

    fn request(&self, method: &str, path: &str, body: Option<&str>) -> (u16, Value) {
        use std::io::{Read, Write};
        let mut stream =
            std::net::TcpStream::connect(("127.0.0.1", self.port)).expect("connect to the server");
        let body = body.unwrap_or("");
        let request = format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            self.port,
            self.token,
            body.len(),
            body
        );
        stream
            .write_all(request.as_bytes())
            .expect("write the request");
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes).expect("read the response");
        let text = String::from_utf8_lossy(&bytes).to_string();
        let (head, payload) = text.split_once("\r\n\r\n").expect("response headers");
        let status: u16 = head
            .split_whitespace()
            .nth(1)
            .expect("a status line")
            .parse()
            .expect("a numeric status");
        let chunked = head
            .to_ascii_lowercase()
            .contains("transfer-encoding: chunked");
        let payload = if chunked {
            let mut out = String::new();
            let mut rest = payload;
            loop {
                let (size_line, tail) = rest.split_once("\r\n").expect("a chunk size");
                let size = usize::from_str_radix(size_line.trim(), 16).expect("a hex chunk size");
                if size == 0 {
                    break;
                }
                out.push_str(&tail[..size]);
                rest = &tail[size + 2..];
            }
            out
        } else {
            payload.to_string()
        };
        let value = if payload.trim().is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&payload)
                .unwrap_or_else(|e| panic!("the body must be JSON ({e}): {payload}"))
        };
        (status, value)
    }

    fn get(&self, path_and_query: &str) -> (u16, Value) {
        self.request("GET", path_and_query, None)
    }

    fn post(&self, path: &str, method: &str, args: Value) -> (u16, Value) {
        self.request("POST", path, Some(&envelope(method, args)))
    }

    /// Kill the server, then reopen the store it served (the deep assertions).
    fn into_store(mut self) -> (RelateStore, tempfile::TempDir) {
        self.stop();
        let store = RelateStore::open_path(&self.path, 4).expect("reopen the served store");
        let dir = std::mem::replace(&mut self.dir, tempfile::tempdir().expect("spare dir"));
        (store, dir)
    }

    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.stop();
    }
}

// ===========================================================================
// §3.2 invariant 1 — the registry read: key set, builtins, counts, version.
// ===========================================================================

#[test]
fn bo01_registry_read_has_the_spec_key_set_and_builtins() {
    // ontology-surface-spec §3.1 (the exact body), §3.7 (the key list), §1.1–§1.4
    // (the reserved sets verbatim), and "counts are custom entries only".
    let store = RelateStore::open_memory(4).expect("adapter");

    let (status, body) = get(&store, "/ontology");
    assert_eq!(status, 200, "GET /ontology is the read surface: {body}");
    assert_eq!(
        key_set(&body),
        keyset(&[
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
        ]),
        "§3.1: the exact GET /ontology key set"
    );
    assert_eq!(body["version"], json!(0), "§6.1: an empty registry is 0");
    assert_eq!(body["valid"], json!(true));
    assert_eq!(body["errors"], json!([]));
    assert_eq!(
        body["registrySchemaVersion"],
        json!(REGISTRY_SCHEMA_VERSION_CURRENT),
        "§6.1/R9 (2026-12-18): a fresh in-memory store is created at the CURRENT \
         format (3), not the legacy floor"
    );
    assert!(
        store.ontology_migrations().is_empty(),
        "§6.1/R9: a store born at the current format owes no migration record"
    );
    for array in [
        "nodeTypes",
        "relationshipTypes",
        "properties",
        "constraints",
    ] {
        assert_eq!(body[array], json!([]), "an empty registry: {array}");
    }

    // §1.1–§1.4 / §3.1: builtins verbatim.
    assert_eq!(
        body["builtins"]["nodeKinds"],
        json!(["Content", "Fact", "Reference", "Community"])
    );
    assert_eq!(
        body["builtins"]["edgeKinds"],
        json!([
            "Link",
            "Embed",
            "Crosslink",
            "DocHead",
            "NextSection",
            "DocEnd",
            "DocChild",
            "Relation",
            "Member"
        ])
    );
    assert_eq!(
        body["builtins"]["constraints"],
        json!([
            "wiki_id",
            "doc_id",
            "node_key",
            "community_id",
            "alias_key",
            "canonical_key",
            "fact_uid"
        ])
    );
    assert_eq!(
        key_set(&body["counts"]),
        keyset(&[
            "nodeTypes",
            "relationshipTypes",
            "properties",
            "constraints"
        ]),
        "§3.1: the counts object's key set"
    );
    assert_eq!(
        body["counts"],
        json!({"nodeTypes": 0, "relationshipTypes": 0, "properties": 0, "constraints": 0}),
        "§3.1: the seven built-ins are never counted as custom"
    );

    // A read never moves the version, and a declaration counts as custom only.
    assert_eq!(ontology_version(&store), 0);
    let (s, declared) = declare_type(&store, "node", "Person");
    assert_eq!(s, 200, "{declared}");
    let after = registry(&store);
    assert_eq!(after["version"], json!(1), "§6.1: one accepted declaration");
    assert_eq!(after["counts"]["nodeTypes"], json!(1));
    assert_eq!(after["counts"]["constraints"], json!(0));
    assert_eq!(
        after["builtins"]["constraints"].as_array().map(Vec::len),
        Some(7),
        "the seven stay built-ins, never custom counts"
    );
}

// ===========================================================================
// §3.2 invariant 2 — the version log: bounded, closed `op`, one entry per
// accepted declaration, none on a no-op, and each entry identifies its
// declaration (L6).
// ===========================================================================

#[test]
fn bo02_version_log_is_append_only_and_identifies_the_declaration() {
    let store = RelateStore::open_memory(4).expect("adapter");

    let (s, body) = declare_type(&store, "node", "Person");
    assert_eq!(s, 200, "{body}");
    let (s, body) = declare_property(
        &store,
        "node",
        "Person",
        "email",
        "string",
        false,
        json!(null),
    );
    assert_eq!(s, 200, "{body}");
    let (s, body) = declare_constraint(&store, "node", "Person", "email", "unique");
    assert_eq!(s, 200, "{body}");

    let log = versions(&store);
    assert_eq!(log.len(), 3, "§6.1: one entry per accepted declaration");
    assert!(
        log.len() <= MAX_VERSION_ENTRIES,
        "§6.1: the read returns at most 256 entries"
    );
    for entry in &log {
        let op = entry["op"].as_str().expect("§6.1: op is a string");
        assert!(
            op == "add" || op == "tombstone",
            "§6.1: the op vocabulary is closed at add/tombstone, saw {op:?}"
        );
        let entity = entry["entity"].as_str().expect("the entry's entity");
        assert!(
            entity == "node" || entity == "relationship",
            "§3.7: the wire entity token, saw {entity:?}"
        );
        assert!(
            !entry["name"].as_str().unwrap_or("").is_empty(),
            "the entry names its declaration"
        );
        assert!(entry["version"].as_u64().is_some());
        assert!(entry["at"].as_str().is_some());
        assert!(entry["contentHash"].as_str().is_some(), "§6.1: contentHash");
    }
    // L6: a property/constraint entry carries its owning type (and a constraint
    // entry its property and kind), so a consumer can invalidate the right type
    // without the current registry.
    assert_eq!(
        log[0]["name"],
        json!("Person"),
        "the type entry names Person"
    );
    assert_eq!(log[1]["type"], json!("Person"), "L6: property entry's type");
    assert_eq!(
        log[2]["type"],
        json!("Person"),
        "L6: constraint entry's type"
    );
    assert_eq!(
        log[2]["property"],
        json!("email"),
        "L6: constraint property"
    );
    assert_eq!(log[2]["kind"], json!("unique"), "L6: constraint kind");

    // A no-op appends nothing.
    let (s, body) = declare_property(
        &store,
        "node",
        "Person",
        "email",
        "string",
        false,
        json!(null),
    );
    assert_eq!(s, 200, "{body}");
    assert_eq!(
        payload(&body)["applied"],
        json!(false),
        "§3.4: content-identical ⇒ applied:false"
    );
    assert_eq!(
        versions(&store).len(),
        3,
        "§6.1: a content-identical repeat adds no entry"
    );

    // A tombstone is the log's other op.
    store
        .tombstone_ontology_type(OntologyEntity::Node, "Person")
        .expect("§6.3: a tombstone is allowed");
    let log = versions(&store);
    assert_eq!(log.len(), 4);
    assert_eq!(log[3]["op"], json!("tombstone"), "§6.1: op tombstone");
    assert_eq!(log[3]["name"], json!("Person"));
}

// ===========================================================================
// §3.2 invariant 3 — same key + same content ⇒ token-less 200 {applied:false},
// changed content ⇒ 409 with no token, and no `/changes` frame either way.
// ===========================================================================

#[test]
fn bo03_identical_redeclaration_is_a_tokenless_noop_and_a_collision_is_409() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let before = store.change_cursor().expect("cursor");

    let (s, applied) = declare_type(&store, "node", "Person");
    assert_eq!(s, 200, "{applied}");
    assert_eq!(applied["schemaVersion"], json!(1), "§4.1: the F2 envelope");
    assert_eq!(applied["idFormat"], json!("opaque-string-v1"));
    let p = payload(&applied);
    assert_eq!(
        key_set(p),
        keyset(&["method", "resultVersion", "result", "commitToken"]),
        "§3.7: the mutating payload key set is exactly these four"
    );
    assert_eq!(p["resultVersion"], json!(2), "§3.2: resultVersion 2");
    assert_eq!(p["method"], json!("declareOntologyType"));
    assert!(decimal_token(&applied) > 0, "§3.4: a real commit token");

    let after_apply = store.change_cursor().expect("cursor");
    assert_eq!(
        before, after_apply,
        "§3.4: no /changes frame is emitted for an ontology declaration (the ontology is global, Q2)"
    );

    // Identical redeclaration: the read-only shape, no token, no bump.
    let (s, again) = declare_type(&store, "node", "Person");
    assert_eq!(s, 200, "{again}");
    let p = payload(&again);
    assert_eq!(p["applied"], json!(false), "§3.4: the no-op branch");
    assert_eq!(p["method"], json!("declareOntologyType"));
    assert!(
        p.get("result").is_some(),
        "§3.4: the read of the declaration"
    );
    assert!(
        p.get("resultVersion").is_none(),
        "§3.4: a no-op carries no resultVersion"
    );
    assert!(
        p.get("commitToken").is_none(),
        "§3.4: a no-op is not a mutation, so no commitToken"
    );
    assert_eq!(ontology_version(&store), 1, "§3.4: no version bump");
    assert_eq!(store.change_cursor().expect("cursor"), before);

    // Same-entity case collision: §5.3 (A1) — `Person`/`PERSON` is still a 409 at
    // the point the entity-scoped *compiled name* would collide.
    assert_eq!(
        declare_type(&store, "node", "PERSON").0,
        200,
        "Q1: types are case-sensitive"
    );
    assert_eq!(
        declare_property(
            &store,
            "node",
            "Person",
            "email",
            "string",
            false,
            json!(null)
        )
        .0,
        200
    );
    assert_eq!(
        declare_property(
            &store,
            "node",
            "PERSON",
            "email",
            "string",
            false,
            json!(null)
        )
        .0,
        200
    );
    assert_eq!(
        declare_constraint(&store, "node", "Person", "email", "unique").0,
        200
    );
    let (s, conflict) = declare_constraint(&store, "node", "PERSON", "email", "unique");
    assert_eq!(s, 409, "§5.3: a case collision is a conflict: {conflict}");
    assert_eq!(error_code(&conflict), "conflict", "§11: FS-4");
    assert!(!has_token(&conflict), "§3.4: a refusal carries no token");
    let after_conflict = ontology_version(&store);
    assert_eq!(
        registry(&store)["counts"]["constraints"],
        json!(1),
        "§3.4: a refused 409 writes nothing — one constraint survives"
    );
    assert_eq!(store.change_cursor().expect("cursor"), before);
    let _ = after_conflict;
}

// ===========================================================================
// §3.2 invariant 4 — the name grammar is total (length/case/ASCII boundaries,
// reserved names), and a refusal writes nothing.
// ===========================================================================

#[test]
fn bo04_name_grammar_and_reserved_matrix_refuse_and_write_nothing() {
    // §9.1 Q1: types `^[A-Z][A-Za-z0-9]{0,63}$`, case-sensitive; properties
    // `^[a-z][a-z0-9_]{0,62}$`. §3.5: a grammar or reserved-name refusal is
    // 400 validation_error and the reserved-set check is §1.
    let store = RelateStore::open_memory(4).expect("adapter");
    let long_type = "P".to_string() + &"a".repeat(63); // 64 chars: legal
    let longer_type = "P".to_string() + &"a".repeat(64); // 65: illegal
    let long_prop = "p".to_string() + &"a".repeat(62); // 63: legal
    let longer_prop = "p".to_string() + &"a".repeat(63); // 64: illegal

    assert_eq!(
        declare_type(&store, "node", &long_type).0,
        200,
        "64 chars is the type bound"
    );
    assert_eq!(
        declare_property(
            &store,
            "node",
            &long_type,
            &long_prop,
            "string",
            false,
            json!(null)
        )
        .0,
        200,
        "63 chars is the property bound"
    );

    for bad in [
        "",
        " ",
        " person",
        "person",
        "_Person",
        "Person_Name",
        "Person name",
        "Pérson",
        "1Person",
        "-Person",
    ] {
        let (s, body) = declare_type(&store, "node", bad);
        assert_eq!(s, 400, "§3.5: {bad:?} must be a validation_error: {body}");
        assert_eq!(error_code(&body), "validation_error", "§3.5: {bad:?}");
    }
    let (s, body) = declare_type(&store, "node", &longer_type);
    assert_eq!(s, 400, "§9.1 Q1: 65 chars exceeds the type bound: {body}");

    for bad in ["", "Email", "e-mail", "1email", "email address", "Émail"] {
        let (s, body) = declare_property(
            &store,
            "node",
            &long_type,
            bad,
            "string",
            false,
            json!(null),
        );
        assert_eq!(s, 400, "§9.1 Q1: property {bad:?}: {body}");
        assert_eq!(error_code(&body), "validation_error");
    }
    let (s, body) = declare_property(
        &store,
        "node",
        &long_type,
        &longer_prop,
        "string",
        false,
        json!(null),
    );
    assert_eq!(
        s, 400,
        "§9.1 Q1: 64 chars exceeds the property bound: {body}"
    );

    // §1/§3.5: a name colliding with a reserved kind/token/constraint/label/index
    // is refused. The four node kinds and nine edge kinds are reserved *names*
    // even though they satisfy the uppercase grammar.
    let version_before = ontology_version(&store);
    let counts_before = counts(&store);
    for reserved in [
        "Content",
        "Fact",
        "Reference",
        "Community",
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
        let (s, body) = declare_type(&store, "node", reserved);
        assert_eq!(s, 400, "§1: {reserved:?} is a reserved kind/token: {body}");
        assert_eq!(error_code(&body), "validation_error");
    }
    for reserved in [
        "wiki_id",
        "doc_id",
        "node_key",
        "community_id",
        "alias_key",
        "canonical_key",
        "fact_uid",
        "node_text",
        "node_vec",
    ] {
        let (s, body) = declare_property(
            &store,
            "node",
            &long_type,
            reserved,
            "string",
            false,
            json!(null),
        );
        assert_eq!(s, 400, "§1.4/§3.5: {reserved:?} is reserved: {body}");
        assert_eq!(error_code(&body), "validation_error");
    }
    // An unknown entity token is a validation_error, never an invalid_envelope
    // (§3.5's first row: the field decoded as a string, only its vocabulary fails).
    let (s, body) = declare_type(&store, "widget", "Person");
    assert_eq!(s, 400, "{body}");
    assert_eq!(error_code(&body), "validation_error");

    assert_eq!(
        ontology_version(&store),
        version_before,
        "§3.5: refusals write nothing"
    );
    assert_eq!(counts(&store), counts_before);
}

// ===========================================================================
// §3.2 invariant 5 — a refused declaration writes no registry byte, no native
// schema and no version.
// ===========================================================================

#[test]
fn bo05_refused_declarations_write_no_registry_byte() {
    let store = RelateStore::open_memory(4).expect("adapter");
    assert_eq!(declare_type(&store, "node", "Person").0, 200);
    assert_eq!(
        declare_property(
            &store,
            "node",
            "Person",
            "tags",
            "list<string>",
            false,
            json!(null)
        )
        .0,
        200
    );
    let version_before = ontology_version(&store);
    let counts_before = counts(&store);
    let log_before = versions(&store).len();
    let native_before = native_constraint_names(&store);

    // §3.5: a property on an unknown type; a constraint on an unknown type; a
    // constraint on an undeclared property; an unsupported constraint kind; a
    // list under unique/key (§5.1); an unknown valueType (§4.1).
    for (path, method, args) in [
        (
            "/ontology/properties",
            "declareOntologyProperty",
            json!({"caller": "blind", "entity": "node", "type": "Ghost", "name": "email", "valueType": "string", "required": false, "default": null}),
        ),
        (
            "/ontology/constraints",
            "declareOntologyConstraint",
            json!({"caller": "blind", "entity": "node", "type": "Ghost", "property": "email", "kind": "unique"}),
        ),
        (
            "/ontology/constraints",
            "declareOntologyConstraint",
            json!({"caller": "blind", "entity": "node", "type": "Person", "property": "undeclared", "kind": "unique"}),
        ),
        (
            "/ontology/constraints",
            "declareOntologyConstraint",
            json!({"caller": "blind", "entity": "node", "type": "Person", "property": "tags", "kind": "bogus"}),
        ),
        (
            "/ontology/properties",
            "declareOntologyProperty",
            json!({"caller": "blind", "entity": "node", "type": "Person", "name": "weird", "valueType": "vector", "required": false, "default": null}),
        ),
    ] {
        let (s, body) = post(&store, path, method, args);
        assert_eq!(s, 400, "§3.5: {path} refuses: {body}");
        assert_eq!(error_code(&body), "validation_error");
        assert!(!has_token(&body), "a refusal carries no token");
    }
    // §5.1: a list property may not carry unique/key (only exists).
    for kind in ["unique", "key"] {
        let (s, body) = declare_constraint(&store, "node", "Person", "tags", kind);
        assert_eq!(s, 400, "§5.1: list under {kind} is refused: {body}");
        assert_eq!(error_code(&body), "validation_error");
    }

    // §3.5/§6.1: no registry byte, no log entry, no native schema moved.
    assert_eq!(ontology_version(&store), version_before);
    assert_eq!(counts(&store), counts_before);
    assert_eq!(versions(&store).len(), log_before);
    assert_eq!(
        native_constraint_names(&store),
        native_before,
        "§3.5: a refused declaration compiles no native schema"
    );
}

// ===========================================================================
// §3.2 invariant 6 — every applied declaration's commitToken is a decimal
// bookmark and advances; an instance write's token advances per call.
// ===========================================================================

#[test]
fn bo06_commit_tokens_are_decimal_and_advance() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (_, a) = declare_type(&store, "node", "Person");
    let (_, b) = declare_property(
        &store,
        "node",
        "Person",
        "email",
        "string",
        false,
        json!(null),
    );
    let (_, c) = declare_constraint(&store, "node", "Person", "email", "unique");
    let (t1, t2, t3) = (decimal_token(&a), decimal_token(&b), decimal_token(&c));
    assert!(
        t1 > 0 && t2 > t1 && t3 > t2,
        "§3.4/§3.2: each applied declaration is its own commit with an advancing decimal token: {t1} {t2} {t3}"
    );
    assert_eq!(
        store.change_cursor().expect("cursor"),
        0,
        "§3.4: no /changes frame accompanies an ontology declaration (the ontology is global, Q2)"
    );

    let (_wiki, doc) = seeded_wiki(&store, "w1");
    let (s, first) = assign_node_instance(&store, "Person", &doc, "n1", json!({"email": "a@x"}));
    assert_eq!(s, 200, "{first}");
    let (s, second) = assign_node_instance(&store, "Person", &doc, "n2", json!({"email": "b@x"}));
    assert_eq!(s, 200, "{second}");
    let u1 = decimal_token(&first);
    let u2 = decimal_token(&second);
    assert!(
        u2 > u1,
        "§3.4: instance writes are at-least-once, each its own commit: {u1} {u2}"
    );
    assert_eq!(
        store.change_cursor().expect("cursor"),
        0,
        "§3.4: an ontology instance write emits no /changes frame either"
    );
}

// ===========================================================================
// §3.2 invariant 7 — the eight value types round-trip; ill shapes are 400,
// `list<float>` accepts an int, `list<int>` refuses a float, defaults check.
// ===========================================================================

#[test]
fn bo07_value_types_round_trip_and_ill_shapes_refuse() {
    let store = RelateStore::open_memory(4).expect("adapter");
    assert_eq!(declare_type(&store, "node", "Thing").0, 200);
    for (name, vt) in [
        ("s", "string"),
        ("i", "int"),
        ("f", "float"),
        ("b", "bool"),
        ("ls", "list<string>"),
        ("li", "list<int>"),
        ("lf", "list<float>"),
        ("lb", "list<bool>"),
    ] {
        let (s, body) = declare_property(&store, "node", "Thing", name, vt, false, json!(null));
        assert_eq!(s, 200, "§4.1: {vt} is a legal value type: {body}");
    }
    let (_wiki, doc) = seeded_wiki(&store, "w1");
    let values = json!({
        "s": "text",
        "i": 42i64,
        "f": 1.5,
        "b": true,
        "ls": ["a", "b"],
        "li": [1, 2],
        "lf": [1.0, 2.5],
        "lb": [true, false],
    });
    let (s, body) = assign_node_instance(&store, "Thing", &doc, "n1", values.clone());
    assert_eq!(s, 200, "§4.1: every value type round-trips: {body}");
    let (s, page) = list_instances(&store, &format!("type=Thing&documentId={}", doc.0));
    assert_eq!(s, 200, "{page}");
    let item = &page["items"][0];
    for (name, expected) in [
        ("s", json!("text")),
        ("i", json!(42)),
        ("f", json!(1.5)),
        ("b", json!(true)),
        ("ls", json!(["a", "b"])),
        ("li", json!([1, 2])),
        ("lb", json!([true, false])),
    ] {
        assert_eq!(
            item["properties"][name], expected,
            "§4.1 round-trip: {name}"
        );
    }
    assert_eq!(
        item["properties"]["lf"],
        json!([1.0, 2.5]),
        "§4.1 round-trip: list<float>"
    );

    // §4.1: `list<float>` accepts an int (declared explicitly by the caller).
    let (s, body) = assign_node_instance(&store, "Thing", &doc, "n2", json!({"lf": [1, 2]}));
    assert_eq!(s, 200, "§4.1: list<float> accepts an int: {body}");
    let (_, page) = list_instances(
        &store,
        &format!("type=Thing&documentId={}&nodeId=n2", doc.0),
    );
    let lf = page["items"][0]["properties"]["lf"].clone();
    let floats: Vec<f64> = lf
        .as_array()
        .expect("a list")
        .iter()
        .map(|v| v.as_f64().expect("a float"))
        .collect();
    assert_eq!(floats, vec![1.0, 2.0], "§4.1: the ints read as floats");

    // §4.1: `list<int>` carrying a float is 400, never a silent coercion.
    let (s, body) = assign_node_instance(&store, "Thing", &doc, "n3", json!({"li": [1, 2.5]}));
    assert_eq!(s, 400, "§4.1: list<int> refuses a float: {body}");
    assert_eq!(error_code(&body), "validation_error");
    assert!(!has_token(&body));

    // §4.1: a mixed list, a list with a null, a nested list, a null scalar and a
    // wrong scalar shape are each 400 validation_error (never a 502).
    for (label, props) in [
        ("mixed list", json!({"ls": ["a", 1]})),
        ("list null", json!({"ls": ["a", null]})),
        ("nested list", json!({"ls": [["a"]]})),
        ("null scalar", json!({"s": null})),
        ("wrong scalar", json!({"i": "not-an-int"})),
        ("bool for int", json!({"i": true})),
    ] {
        let node = format!("bad-{}", label.replace(' ', "-"));
        let (s, body) = assign_node_instance(&store, "Thing", &doc, &node, props);
        assert_eq!(s, 400, "§4.1: {label} must be a validation_error: {body}");
        assert_eq!(error_code(&body), "validation_error", "§4.1: {label}");
    }

    // §4.2: a default must type-check against valueType.
    let (s, body) = declare_property(
        &store,
        "node",
        "Thing",
        "bad_default",
        "int",
        false,
        json!("x"),
    );
    assert_eq!(s, 400, "§4.2: a default must type-check: {body}");
    assert_eq!(error_code(&body), "validation_error");
    // §4.1: the closed set has no second vocabulary.
    let (s, body) = declare_property(
        &store,
        "node",
        "Thing",
        "uuidish",
        "uuid",
        false,
        json!(null),
    );
    assert_eq!(s, 400, "§4.1: the value-type set is closed: {body}");
}

// ===========================================================================
// §3.2 invariant 8 — the §4.4 validation order, refusal atomicity, and the
// total required/default semantics.
// ===========================================================================

#[test]
fn bo08_instance_write_validates_in_order_and_required_default_are_total() {
    let store = RelateStore::open_memory(4).expect("adapter");
    assert_eq!(declare_type(&store, "node", "Person").0, 200);
    assert_eq!(
        declare_property(
            &store,
            "node",
            "Person",
            "name",
            "string",
            true,
            json!(null)
        )
        .0,
        200
    );
    assert_eq!(
        declare_property(
            &store,
            "node",
            "Person",
            "nickname",
            "string",
            false,
            json!(null)
        )
        .0,
        200
    );
    let (_wiki, doc) = seeded_wiki(&store, "w1");
    // `m1` lives in a *second* document: presenting it while the home document is
    // the first one is the "node of another document" case.
    let _second = seeded_doc(
        &store,
        &store.create_wiki("w2").unwrap().wiki_id,
        "other",
        &["m1"],
    );

    let total = |store: &RelateStore| {
        list_instances(store, "type=Person")
            .1
            .get("total")
            .and_then(Value::as_u64)
            .expect("the page's total")
    };

    // §4.4: unknown type; identity absent from the graph; a node of another
    // document; an undeclared property; a wrong value type; required missing.
    let cases: Vec<(&str, &str, Value)> = vec![
        ("Ghost", "n1", json!({"name": "x"})),
        ("Person", "ghost-node", json!({"name": "x"})),
        ("Person", "m1", json!({"name": "x"})),
        ("Person", "n1", json!({"name": "x", "undeclared": "y"})),
        ("Person", "n1", json!({"name": 5})),
        ("Person", "n1", json!({"nickname": "nick"})),
    ];
    for (type_name, node, props) in cases {
        let (s, body) = assign_node_instance(&store, type_name, &doc, node, props);
        assert_eq!(s, 400, "§4.4: {type_name}/{node} refuses: {body}");
        assert_eq!(
            error_code(&body),
            "validation_error",
            "§4.4: {type_name}/{node}"
        );
        assert!(!has_token(&body), "§4.4: a refusal returns no token");
        assert_eq!(total(&store), 0, "§4.4: a refusal writes no annotation");
    }
    // **R8a RED (recorded, not weakened).** The report's §3.2 invariant 7 pins
    // "nulls … are 400" and §4.1's value-type set is closed (no null type); §4.3
    // promises "no implicit null-vs-absent ambiguity". This store accepts an
    // explicit `null` for a declared optional scalar and stores/reads it exactly
    // as the absent case — the two states the spec says are distinguishable.
    let (s, body) = post(
        &store,
        "/ontology/instances",
        "assignOntologyInstance",
        json!({
            "caller": "blind", "entity": "node", "type": "Person",
            "documentId": doc.0, "nodeId": "n1",
            "properties": {"name": "x", "nickname": null},
        }),
    );
    assert_eq!(
        s, 400,
        "§4.1/§4.3 + report invariant 7: a supplied null is not a value: {body}"
    );

    // A valid write lands; the optional absent property reads null (not absent).
    let (s, body) = assign_node_instance(&store, "Person", &doc, "n1", json!({"name": "Ada"}));
    assert_eq!(s, 200, "{body}");
    let (_, page) = list_instances(
        &store,
        &format!("type=Person&documentId={}&nodeId=n1", doc.0),
    );
    let item = &page["items"][0];
    assert_eq!(item["properties"]["name"], json!("Ada"));
    assert_eq!(
        item["properties"]["nickname"],
        json!(null),
        "§4.3/§4.5: every declared key is present, null when absent"
    );

    // §4.3: required:true + default ⇒ the default is materialized when omitted.
    assert_eq!(declare_type(&store, "node", "Widget").0, 200);
    assert_eq!(
        declare_property(
            &store,
            "node",
            "Widget",
            "label",
            "string",
            true,
            json!("anon")
        )
        .0,
        200
    );
    let (_w, wdoc) = seeded_wiki(&store, "W");
    let (s, body) = assign_node_instance(&store, "Widget", &wdoc, "n1", json!({}));
    assert_eq!(s, 200, "§4.3: the default is applied: {body}");
    assert_eq!(
        payload(&body)["result"]["properties"]["label"],
        json!("anon"),
        "§4.3: the default is stored, so reads are total"
    );
}

// ===========================================================================
// §3.2 invariant 9 — the instance page shape, its total paging, its bounds and
// the `u64` boundary (never a 502), and the declared-key projection.
// ===========================================================================

#[test]
fn bo09_instance_page_is_camelcase_total_and_page_bounded() {
    let store = RelateStore::open_memory(4).expect("adapter");
    assert_eq!(declare_type(&store, "node", "Person").0, 200);
    assert_eq!(
        declare_property(
            &store,
            "node",
            "Person",
            "email",
            "string",
            false,
            json!(null)
        )
        .0,
        200
    );
    let (_wiki, doc) = seeded_wiki(&store, "w1");
    for node in ["n1", "n2"] {
        assert_eq!(
            assign_node_instance(
                &store,
                "Person",
                &doc,
                node,
                json!({"email": format!("{node}@x")})
            )
            .0,
            200
        );
    }

    // §3.1: `{items,total,page,pageSize}` — the ontology family's camelCase.
    let (s, page) = list_instances(&store, "type=Person&page=1&pageSize=1");
    assert_eq!(s, 200, "{page}");
    assert_eq!(
        key_set(&page),
        keyset(&["items", "total", "page", "pageSize"]),
        "§3.1: the page shape is not U4's cursor shape"
    );
    assert_eq!(page["total"], json!(2));
    assert_eq!(page["page"], json!(1));
    assert_eq!(page["pageSize"], json!(1));
    assert_eq!(
        key_set(&page["items"][0]),
        keyset(&["identity", "type", "properties"]),
        "§3.7: each item is {{identity,type,properties}}"
    );
    assert_eq!(
        key_set(&page["items"][0]["identity"]),
        keyset(&["documentId", "nodeId"]),
        "§3.7: a node identity is {{documentId,nodeId}}"
    );
    assert_eq!(
        key_set(&page["items"][0]["properties"]),
        keyset(&["email"]),
        "§4.5: reads project every declared property"
    );
    let (_, second) = list_instances(&store, "type=Person&page=2&pageSize=1");
    assert_eq!(second["page"], json!(2));
    assert_eq!(second["items"].as_array().map(Vec::len), Some(1));
    assert_ne!(
        page["items"][0]["identity"], second["items"][0]["identity"],
        "§3.1: paging is total and lossless"
    );

    // §3.1: `type` is required; the bounds are 1..=100 (the listDocuments
    // precedent) and a refusal is the pinned ValidationError.
    for query in [
        "page=1&pageSize=10",
        "type=Person&page=0",
        "type=Person&pageSize=0",
        "type=Person&pageSize=101",
    ] {
        let (s, body) = list_instances(&store, query);
        assert_eq!(s, 400, "§3.1: {query} refuses: {body}");
        assert_eq!(error_code(&body), "validation_error", "§3.1: {query}");
    }

    // §3.1 / report L2: a `u64` page is total — the empty page, never a 502.
    let (s, body) = list_instances(
        &store,
        &format!("type=Person&page={}&pageSize=10", u64::MAX),
    );
    assert_eq!(
        s, 200,
        "§3.1: the page is total at the u64 boundary: {body}"
    );
    assert_eq!(body["items"], json!([]));
    assert_eq!(
        body["total"],
        json!(2),
        "the total is the registry's, not the page's"
    );

    // §3.1: an unknown param is ignored (the U4 rule).
    let (s, body) = list_instances(&store, "type=Person&bogus=1");
    assert_eq!(s, 200, "the U4 unknown-param rule: {body}");
    assert_eq!(body["total"], json!(2));

    // §3.1: the optional identity filters narrow the set.
    let (s, body) = list_instances(
        &store,
        &format!("type=Person&documentId={}&nodeId=n2", doc.0),
    );
    assert_eq!(s, 200, "{body}");
    assert_eq!(body["total"], json!(1));
    assert_eq!(body["items"][0]["identity"]["nodeId"], json!("n2"));
}

// ===========================================================================
// §3.2 invariant 10 — typed identities: a node is (documentId,nodeId), an edge
// is the six-term edgeKey, and an entity/identity mismatch is 400.
// ===========================================================================

#[test]
fn bo10_identities_are_typed_and_mismatches_refuse() {
    let store = RelateStore::open_memory(4).expect("adapter");
    assert_eq!(declare_type(&store, "node", "Person").0, 200);
    assert_eq!(declare_type(&store, "relationship", "Person").0, 200);
    assert_eq!(
        declare_property(
            &store,
            "relationship",
            "Person",
            "email",
            "string",
            false,
            json!(null)
        )
        .0,
        200
    );
    let (wiki, _) = seeded_wiki(&store, "w1");
    let doc = seeded_doc_with_link(&store, &wiki, "linked", &["n1", "n2"], "n1", "n2");
    let link = Edge {
        source: (doc.clone(), nid("n1")),
        target: (doc.clone(), nid("n2")),
        kind: EdgeKind::Link,
        state: None,
        cross_wiki: false,
        relation_type: None,
    };

    // A relationship instance is named by its six-term edgeKey.
    let (s, body) = post(
        &store,
        "/ontology/instances",
        "assignOntologyInstance",
        json!({
            "caller": "blind", "entity": "relationship", "type": "Person",
            "edgeKey": edge_key_wire(&link), "properties": {"email": "rel@x"},
        }),
    );
    assert_eq!(
        s, 200,
        "§3.1/§3.7: the six-term edgeKey names the edge: {body}"
    );

    // §3.1: a node instance's identity is the edgeKey-free pair.
    let node_identity = node_identity_wire(&doc, "n1");
    assert_eq!(node_identity["documentId"], json!(doc.0));

    // §4.4/§3.2: an entity/identity mismatch and a malformed edgeKey are 400.
    for (label, args) in [
        (
            "relationship named by a node pair",
            json!({"caller": "blind", "entity": "relationship", "type": "Person",
                   "documentId": doc.0, "nodeId": "n1", "properties": {}}),
        ),
        (
            "node named by an edgeKey",
            json!({"caller": "blind", "entity": "node", "type": "Person",
                   "edgeKey": edge_key_wire(&link), "properties": {}}),
        ),
        (
            "node with no nodeId",
            json!({"caller": "blind", "entity": "node", "type": "Person",
                   "documentId": doc.0, "properties": {}}),
        ),
        (
            "edgeKey of five terms",
            json!({"caller": "blind", "entity": "relationship", "type": "Person",
                   "edgeKey": [doc.0, "n1", doc.0, "n2", "Link"], "properties": {}}),
        ),
        (
            "edgeKey of seven terms",
            json!({"caller": "blind", "entity": "relationship", "type": "Person",
                   "edgeKey": [doc.0, "n1", doc.0, "n2", "Link", null, "extra"], "properties": {}}),
        ),
        (
            "edgeKey with an unknown kind",
            json!({"caller": "blind", "entity": "relationship", "type": "Person",
                   "edgeKey": [doc.0, "n1", doc.0, "n2", "Bogus", null], "properties": {}}),
        ),
    ] {
        let (s, body) = post(
            &store,
            "/ontology/instances",
            "assignOntologyInstance",
            args,
        );
        assert_eq!(s, 400, "§3.1/§3.2: {label}: {body}");
        assert_eq!(error_code(&body), "validation_error", "§3.1: {label}");
        assert!(!has_token(&body));
    }
}

// ===========================================================================
// §3.2 invariant 11 — the rewrite rule: an annotation survives iff its identity
// survives; the vanished ones are pruned with the rewrite and the registry
// stays valid.
// ===========================================================================

#[test]
fn bo11_annotations_survive_a_rewrite_and_are_pruned_with_their_identity() {
    // A2-R1b amendment (§6.4): update_document prunes exactly the annotations
    // whose identity no longer exists after the rewrite, in the rewrite's
    // transaction; the survivors keep their values.
    let store = RelateStore::open_memory(4).expect("adapter");
    assert_eq!(declare_type(&store, "node", "Person").0, 200);
    assert_eq!(
        declare_property(
            &store,
            "node",
            "Person",
            "email",
            "string",
            false,
            json!(null)
        )
        .0,
        200
    );
    let (_wiki, doc) = seeded_wiki(&store, "w1");
    for node in ["n1", "n2"] {
        assert_eq!(
            assign_node_instance(
                &store,
                "Person",
                &doc,
                node,
                json!({"email": format!("{node}@x")})
            )
            .0,
            200
        );
    }

    // Rewrite keeping only n1.
    let revision = store.get_document(&doc).unwrap().unwrap().revision;
    store
        .update_document(&doc, &graph_with_nodes(&doc, &["n1"]), &[], revision)
        .expect("the rewrite is allowed (no fact is grounded here)");
    let (_, page) = list_instances(&store, &format!("type=Person&documentId={}", doc.0));
    assert_eq!(
        page["total"],
        json!(1),
        "§6.4 (A2-R1b): only the vanished identity's annotation is pruned"
    );
    assert_eq!(page["items"][0]["identity"]["nodeId"], json!("n1"));
    assert_eq!(
        page["items"][0]["properties"]["email"],
        json!("n1@x"),
        "§6.4: a surviving annotation keeps its values"
    );
    let reg = registry(&store);
    assert_eq!(
        reg["valid"],
        json!(true),
        "§6.4: the prune keeps the registry valid"
    );
    assert_eq!(reg["errors"], json!([]));
    assert!(
        store.ontology_integrity().expect("integrity").valid,
        "§6.4: no orphan survives the rewrite"
    );
}

// ===========================================================================
// §3.2 invariant 11 (delete leg) — a document delete cascades its node and edge
// annotations and the next open is still valid.
// ===========================================================================

#[test]
fn bo11b_delete_document_cascades_annotations_and_the_reopen_is_valid() {
    let dir = tempfile::tempdir().expect("temp store dir");
    let path = dir.path().to_str().expect("utf-8 path").to_string();
    {
        let store = RelateStore::open_path(&path, 4).expect("durable adapter");
        assert_eq!(declare_type(&store, "node", "Person").0, 200);
        assert_eq!(declare_type(&store, "relationship", "Person").0, 200);
        let (wiki, _) = seeded_wiki(&store, "w1");
        let doc = seeded_doc_with_link(&store, &wiki, "linked", &["n1", "n2"], "n1", "n2");
        let edge = Edge {
            source: (doc.clone(), nid("n1")),
            target: (doc.clone(), nid("n2")),
            kind: EdgeKind::Link,
            state: None,
            cross_wiki: false,
            relation_type: None,
        };
        assert_eq!(
            assign_node_instance(&store, "Person", &doc, "n1", json!({})).0,
            200
        );
        let (s, body) = post(
            &store,
            "/ontology/instances",
            "assignOntologyInstance",
            json!({"caller": "blind", "entity": "relationship", "type": "Person",
                   "edgeKey": edge_key_wire(&edge), "properties": {}}),
        );
        assert_eq!(s, 200, "{body}");
        // §3.1: the read is by type, and a type name may carry two entity-scoped
        // labels (B1), so the un-filtered read sees both instances.
        assert_eq!(list_instances(&store, "type=Person").1["total"], json!(2));
        assert_eq!(
            list_instances(&store, &format!("type=Person&documentId={}", doc.0)).1["total"],
            json!(1),
            "the node instance is addressable by its identity"
        );

        store.delete_document(&doc).expect("the document delete");
        assert_eq!(
            list_instances(&store, "type=Person").1["total"],
            json!(0),
            "§6.4 (A2-R1b): the delete cascades every annotation whose identity lives in D"
        );
        assert_eq!(registry(&store)["valid"], json!(true));
    }
    let reopened = RelateStore::open_path(&path, 4).expect("reopen");
    let reg = registry(&reopened);
    assert_eq!(
        reg["valid"],
        json!(true),
        "§6.4: the next durable open is valid — no orphan was left behind"
    );
    assert_eq!(reg["errors"], json!([]));
    assert!(reopened.ontology_integrity().expect("integrity").valid);
}

// ===========================================================================
// §3.2 invariant 12 — the status key is required, faithful, and never green on
// an invalid registry.
// ===========================================================================

#[test]
fn bo12_status_key_is_required_faithful_and_degrades_on_invalid() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (s, status) = get(&store, "/engine/status");
    assert_eq!(s, 200, "§6.5: the status route is 200-always: {status}");
    assert!(
        status.get("ontology").is_some(),
        "§6.5: the ontology key is required"
    );
    assert_eq!(
        key_set(&status["ontology"]),
        keyset(&["version", "valid", "counts", "wikis"]),
        "§6.5: the one additive key's shape"
    );
    assert_eq!(
        status["ontology"],
        json!({"version": 0, "valid": true,
               "counts": {"nodeTypes": 0, "relationshipTypes": 0, "properties": 0, "constraints": 0},
               "wikis": []}),
        "§6.5: an empty registry projects zeros"
    );

    assert_eq!(declare_type(&store, "node", "Person").0, 200);
    let (_, status) = get(&store, "/engine/status");
    assert_eq!(
        status["ontology"]["version"],
        json!(1),
        "§6.5: the projection is the registry's own summary, not an invention"
    );
    assert_eq!(status["ontology"]["counts"]["nodeTypes"], json!(1));

    // §6.4: a data inconsistency opens/reads Degraded with the fixed sentence.
    // Construct one out of band (a hand-edited store, the only remaining way to
    // reach it now that the normal paths cascade/prune), then take a committed
    // mutation so the dirty-flag revalidation runs before the read (A2-R1b).
    let (_wiki, doc) = seeded_wiki(&store, "w1");
    assert_eq!(
        assign_node_instance(&store, "Person", &doc, "n1", json!({})).0,
        200
    );
    {
        let mut c = store.engine().connection().expect("a connection");
        c.query(&format!(
            "MATCH (n:N {{doc_id: '{}', node_id: 'n1'}}) DELETE n",
            doc.0
        ))
        .expect("the hand-edit removes the node behind the annotation");
    }
    assert_eq!(
        declare_type(&store, "node", "Probe").0,
        200,
        "§6.4: declarations remain allowed so an operator can repair"
    );
    let (_, reg) = get(&store, "/ontology");
    assert_eq!(
        reg["valid"],
        json!(false),
        "§6.4: the orphan is data inconsistency"
    );
    assert!(
        !reg["errors"].as_array().expect("errors").is_empty(),
        "§6.4: GET /ontology carries the errors"
    );
    let (_, status) = get(&store, "/engine/status");
    assert_eq!(
        status["state"],
        json!("Degraded"),
        "§6.5: valid:false never reads Ready"
    );
    assert_eq!(
        status["lastError"],
        json!("the ontology registry is invalid"),
        "§6.5: the fixed sentence"
    );
    assert_eq!(status["ontology"]["valid"], json!(false));

    // §6.5/§3.5: instance writes refuse 503 engine_unavailable while invalid.
    let (s, body) = assign_node_instance(&store, "Person", &doc, "n2", json!({}));
    assert_eq!(s, 503, "§6.5: instance writes refuse while invalid: {body}");
    assert_eq!(error_code(&body), "engine_unavailable", "§11: FS-8");
    assert!(!has_token(&body));
}

// ===========================================================================
// §3.2 invariant 13 — constraints: the three kinds, their scalar scope, their
// existing-instance validation, and the compiled native name.
// ===========================================================================

#[test]
fn bo13_constraints_are_scalar_scoped_and_validate_existing_instances() {
    let store = RelateStore::open_memory(4).expect("adapter");
    assert_eq!(declare_type(&store, "node", "Acct").0, 200);
    assert_eq!(
        declare_property(
            &store,
            "node",
            "Acct",
            "email",
            "string",
            false,
            json!(null)
        )
        .0,
        200
    );
    assert_eq!(
        declare_property(
            &store,
            "node",
            "Acct",
            "tags",
            "list<string>",
            false,
            json!(null)
        )
        .0,
        200
    );

    // §5.6: declaring `exists` over an existing instance that lacks the property
    // is refused, naming the offender, and writes nothing.
    let (_wiki, doc) = seeded_wiki(&store, "w1");
    assert_eq!(
        assign_node_instance(&store, "Acct", &doc, "n1", json!({"tags": ["x"]})).0,
        200
    );
    let version_before = ontology_version(&store);
    let (s, body) = declare_constraint(&store, "node", "Acct", "email", "exists");
    assert_eq!(
        s, 400,
        "§5.6: exists over an unsatisfiable set is refused: {body}"
    );
    assert_eq!(error_code(&body), "validation_error");
    assert_eq!(
        ontology_version(&store),
        version_before,
        "§5.6: a refused constraint declaration writes nothing"
    );
    assert!(
        !native_constraint_names(&store)
            .iter()
            .any(|name| name == "ont_node_acct_email_exists"),
        "§5.6: no native constraint was compiled"
    );

    // §5.1: `exists` may apply to a list; unique/key may not.
    assert_eq!(
        declare_constraint(&store, "node", "Acct", "tags", "exists").0,
        200,
        "§5.1: exists is legal on a list"
    );
    for kind in ["unique", "key"] {
        let (s, body) = declare_constraint(&store, "node", "Acct", "tags", kind);
        assert_eq!(s, 400, "§5.1: a list is not a {kind} key: {body}");
    }

    // §5.3: the declaration compiles the deterministic, entity-scoped name.
    assert_eq!(
        declare_constraint(&store, "node", "Acct", "email", "unique").0,
        200
    );
    assert!(
        native_constraint_names(&store)
            .iter()
            .any(|name| name == "ont_node_wiki_0_Acct_email_unique"),
        "§5.3: the compiled name is ont_<entity>_<type>_<property>_<kind>"
    );

    // §5.1: unique refuses a duplicate and accepts a distinct value.
    assert_eq!(
        assign_node_instance(
            &store,
            "Acct",
            &doc,
            "n1",
            json!({"email": "a@x", "tags": ["x"]})
        )
        .0,
        200
    );
    let (s, body) = assign_node_instance(
        &store,
        "Acct",
        &doc,
        "n2",
        json!({"email": "a@x", "tags": ["x"]}),
    );
    assert_eq!(s, 400, "§5.1: unique rejects a duplicate: {body}");
    assert_eq!(error_code(&body), "validation_error");
    assert_eq!(
        assign_node_instance(
            &store,
            "Acct",
            &doc,
            "n2",
            json!({"email": "b@x", "tags": ["x"]})
        )
        .0,
        200
    );

    // §5.1: `exists` refuses an instance without the property.
    assert_eq!(declare_type(&store, "node", "Req").0, 200);
    assert_eq!(
        declare_property(&store, "node", "Req", "k", "string", false, json!(null)).0,
        200
    );
    assert_eq!(
        declare_constraint(&store, "node", "Req", "k", "exists").0,
        200
    );
    let (s, body) = assign_node_instance(&store, "Req", &doc, "n1", json!({}));
    assert_eq!(s, 400, "§5.1: exists rejects a missing value: {body}");

    // §5.1: `key` = unique + exists.
    assert_eq!(declare_type(&store, "node", "Keyed").0, 200);
    assert_eq!(
        declare_property(&store, "node", "Keyed", "k", "string", false, json!(null)).0,
        200
    );
    assert_eq!(
        declare_constraint(&store, "node", "Keyed", "k", "key").0,
        200
    );
    let (s, body) = assign_node_instance(&store, "Keyed", &doc, "n1", json!({}));
    assert_eq!(s, 400, "§5.1: key requires presence: {body}");
    assert_eq!(
        assign_node_instance(&store, "Keyed", &doc, "n1", json!({"k": "v"})).0,
        200
    );
    let (s, body) = assign_node_instance(&store, "Keyed", &doc, "n2", json!({"k": "v"}));
    assert_eq!(s, 400, "§5.1: key requires uniqueness: {body}");
}

// ===========================================================================
// §3.2 invariant 14 — the reserved seven are never drop targets, no drop or
// rename route exists, and a migration never touches them.
// ===========================================================================

#[test]
fn bo14_reserved_seven_and_the_route_surface_are_untouchable() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let seven: Vec<String> = INIT_CONSTRAINTS
        .iter()
        .map(|(name, _, _)| (*name).to_string())
        .collect();
    assert_eq!(
        seven,
        vec![
            "wiki_id",
            "doc_id",
            "node_key",
            "community_id",
            "alias_key",
            "canonical_key",
            "fact_uid"
        ],
        "§1.4: the seven init-time constraints, verbatim"
    );
    let native_before = native_constraint_names(&store);
    for name in &seven {
        assert!(
            native_before.iter().any(|n| n == name),
            "§1.4/§5.5: {name} is compiled at init"
        );
    }
    // §1.4: the two indexes are reserved names too.
    assert!(
        gnosis::ontology::RESERVED_INDEXES.contains(&"node_text")
            && gnosis::ontology::RESERVED_INDEXES.contains(&"node_vec"),
        "§1.4: the two derived indexes are reserved"
    );

    // §5.4: there is no drop route and no rename route in v1.
    for (path, _handler) in route_bijection() {
        assert!(
            !(path.starts_with("/ontology/constraints") && path.contains(':')),
            "§5.4: no per-constraint drop/rename route exists: {path}"
        );
        assert!(
            !path.contains("/rename") && !path.contains("/drop") && !path.contains("/tombstone"),
            "§5.4/§6.3: no ontology drop/rename/tombstone route exists: {path}"
        );
    }

    // §6.3: a hard remove never touches the seven; the migration refuses to
    // accept a reserved name as a target.
    assert_eq!(declare_type(&store, "node", "Person").0, 200);
    store
        .hard_remove_ontology_type(OntologyEntity::Node, "Person")
        .expect("§6.3: a zero-instance hard remove");
    let native_after = native_constraint_names(&store);
    for name in &seven {
        assert!(
            native_after.iter().any(|n| n == name),
            "§5.5/§6.3: the migration never touches {name}"
        );
    }
    for reserved in &seven {
        let err = store
            .migrate_rename_ontology_type(OntologyEntity::Node, "Person", reserved)
            .expect_err("§6.3: a reserved name is never a rename target");
        assert!(
            matches!(store_err(err), StoreError::ValidationError(_)),
            "§6.3: a reserved target is a validation_error"
        );
    }
    // §6.1: the migration record states the format move 1 -> 3.
    assert_eq!(
        store.registry_schema_version(),
        REGISTRY_SCHEMA_VERSION_MIGRATED,
        "§6.1: a breaking migration lands at this build's format"
    );
}

// ===========================================================================
// §3.2 invariant 15 — A1/B1: entity-scoped names *and* labels; the same-entity
// case collision is 409; a hard remove of one entity keeps the other's native
// backstop.
// ===========================================================================

#[test]
fn bo15_entity_scoped_names_and_labels_keep_the_entities_independent() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, node_doc) = seeded_wiki(&store, "w1");
    let rel_doc = seeded_doc_with_link(&store, &wiki, "rel", &["m1", "m2"], "m1", "m2");
    let rel_edge_a = Edge {
        source: (rel_doc.clone(), nid("m1")),
        target: (rel_doc.clone(), nid("m2")),
        kind: EdgeKind::Link,
        state: None,
        cross_wiki: false,
        relation_type: None,
    };
    let rel_edge_b = Edge {
        source: (rel_doc.clone(), nid("m2")),
        target: (rel_doc.clone(), nid("m1")),
        kind: EdgeKind::Link,
        state: None,
        cross_wiki: false,
        relation_type: None,
    };
    assert_eq!(declare_type(&store, "node", "Person").0, 200);
    assert_eq!(declare_type(&store, "relationship", "Person").0, 200);
    assert_eq!(
        declare_property(
            &store,
            "node",
            "Person",
            "email",
            "string",
            false,
            json!(null)
        )
        .0,
        200
    );
    assert_eq!(
        declare_property(
            &store,
            "relationship",
            "Person",
            "email",
            "string",
            false,
            json!(null)
        )
        .0,
        200
    );
    assert_eq!(
        declare_constraint(&store, "node", "Person", "email", "unique").0,
        200
    );
    assert_eq!(
        declare_constraint(&store, "relationship", "Person", "email", "unique").0,
        200,
        "§5.3 (A1): a same-named relationship constraint is a second declaration, not a 409"
    );

    // §5.3: two registry constraints with distinct entity-scoped compiled names,
    // both measured in the native catalog.
    let reg = registry(&store);
    let names: Vec<String> = reg["constraints"]
        .as_array()
        .expect("constraints")
        .iter()
        .map(|c| c["name"].as_str().expect("a compiled name").to_string())
        .collect();
    assert!(
        names.contains(&"ont_node_wiki_0_Person_email_unique".to_string()),
        "{names:?}"
    );
    assert!(
        names.contains(&"ont_rel_wiki_0_Person_email_unique".to_string()),
        "{names:?}"
    );
    let native = native_constraint_names(&store);
    assert!(
        native
            .iter()
            .any(|n| n == "ont_node_wiki_0_Person_email_unique"),
        "{native:?}"
    );
    assert!(
        native
            .iter()
            .any(|n| n == "ont_rel_wiki_0_Person_email_unique"),
        "{native:?}"
    );

    // B1: the labels are entity-scoped, so a node value and a relationship value
    // of the same string coexist.
    assert_eq!(
        assign_node_instance(
            &store,
            "Person",
            &node_doc,
            "n1",
            json!({"email": "same@x"})
        )
        .0,
        200
    );
    assert_eq!(
        post(
            &store,
            "/ontology/instances",
            "assignOntologyInstance",
            json!({"caller": "blind", "entity": "relationship", "type": "Person",
                   "edgeKey": edge_key_wire(&rel_edge_a), "properties": {"email": "same@x"}}),
        )
        .0,
        200,
        "B1: a node-only unique does not govern the relationship label"
    );
    // Each entity's own duplicate is still refused.
    let (s, body) = assign_node_instance(
        &store,
        "Person",
        &node_doc,
        "n2",
        json!({"email": "same@x"}),
    );
    assert_eq!(s, 400, "the node's own duplicate is refused: {body}");
    let (s, body) = post(
        &store,
        "/ontology/instances",
        "assignOntologyInstance",
        json!({"caller": "blind", "entity": "relationship", "type": "Person",
               "edgeKey": edge_key_wire(&rel_edge_b), "properties": {"email": "same@x"}}),
    );
    assert_eq!(
        s, 400,
        "the relationship's own duplicate is refused: {body}"
    );

    // §6.3 / M2 (B1): removing the node owner must keep the relationship's native
    // backstop. The node annotation goes with its document's delete (A2-R1b).
    store
        .delete_document(&node_doc)
        .expect("cascade the node annotation");
    store
        .hard_remove_ontology_type(OntologyEntity::Node, "Person")
        .expect("§6.3: zero node instances remain");
    let native = native_constraint_names(&store);
    assert!(
        !native
            .iter()
            .any(|n| n == "ont_node_wiki_0_Person_email_unique"),
        "the removed entity's constraint is dropped: {native:?}"
    );
    assert!(
        native
            .iter()
            .any(|n| n == "ont_rel_wiki_0_Person_email_unique"),
        "B1/M2: the survivor's native backstop is untouched: {native:?}"
    );
    let (s, body) = post(
        &store,
        "/ontology/instances",
        "assignOntologyInstance",
        json!({"caller": "blind", "entity": "relationship", "type": "Person",
               "edgeKey": edge_key_wire(&rel_edge_b), "properties": {"email": "same@x"}}),
    );
    assert_eq!(
        s, 400,
        "M2/B1: the survivor's rule still enforces after the owner's hard remove: {body}"
    );
}

// ===========================================================================
// §3.2 invariant 16 — tombstone vs hard remove, the refusal with instances, the
// format bump, the durable record and the repeat no-op.
// ===========================================================================

#[test]
fn bo16_tombstone_then_hard_remove_bumps_the_format_and_records_durably() {
    let store = RelateStore::open_memory(4).expect("adapter");
    assert_eq!(declare_type(&store, "node", "Person").0, 200);
    assert_eq!(
        declare_property(
            &store,
            "node",
            "Person",
            "name",
            "string",
            false,
            json!(null)
        )
        .0,
        200
    );
    let (_wiki, doc) = seeded_wiki(&store, "w1");
    assert_eq!(
        assign_node_instance(&store, "Person", &doc, "n1", json!({"name": "Ada"})).0,
        200
    );

    // §6.3: tombstone — new instances refused, existing reads and status valid.
    store
        .tombstone_ontology_type(OntologyEntity::Node, "Person")
        .expect("§6.3: a tombstone is allowed");
    let reg = registry(&store);
    assert_eq!(
        reg["nodeTypes"][0]["deprecated"],
        json!(true),
        "§6.3: the declaration carries deprecated:true"
    );
    assert_eq!(
        assign_node_instance(&store, "Person", &doc, "n2", json!({"name": "Bob"})).0,
        400,
        "§6.3: new instances of a tombstoned type are refused"
    );
    assert_eq!(
        list_instances(&store, "type=Person").1["total"],
        json!(1),
        "§6.3: existing instances still read"
    );
    assert_eq!(
        registry(&store)["valid"],
        json!(true),
        "§6.3: status stays valid"
    );
    let (s, status) = get(&store, "/engine/status");
    assert_eq!(s, 200);
    assert_eq!(
        status["ontology"]["valid"],
        json!(true),
        "§6.3/§6.5: a tombstone keeps the ontology summary valid"
    );

    // §6.3: a hard remove with instances is refused and writes nothing.
    let version_before = ontology_version(&store);
    let err = store
        .hard_remove_ontology_type(OntologyEntity::Node, "Person")
        .expect_err("§6.3: refused while any instance exists");
    assert!(matches!(store_err(err), StoreError::ValidationError(_)));
    assert_eq!(ontology_version(&store), version_before);
    assert!(registry(&store)["nodeTypes"]
        .as_array()
        .expect("types")
        .iter()
        .any(|t| t["name"] == json!("Person")));

    // Zero instances (the document delete cascades the annotation) ⇒ the hard
    // remove runs: the compiled constraint drops, the format moves, the record
    // is appended and the log gains its tombstone.
    store.delete_document(&doc).expect("cascade the annotation");
    store
        .hard_remove_ontology_type(OntologyEntity::Node, "Person")
        .expect("§6.3: the zero-instance hard remove");
    let reg = registry(&store);
    assert_eq!(
        reg["nodeTypes"],
        json!([]),
        "§6.3: the declaration is removed"
    );
    assert_eq!(
        reg["counts"],
        json!({"nodeTypes": 0, "relationshipTypes": 0, "properties": 0, "constraints": 0}),
        "§6.3: the per-type properties/constraints leave with it"
    );
    assert_eq!(
        reg["registrySchemaVersion"],
        json!(REGISTRY_SCHEMA_VERSION_MIGRATED),
        "§6.3: the format moves to this build's"
    );
    assert_eq!(
        store.registry_schema_version(),
        REGISTRY_SCHEMA_VERSION_MIGRATED
    );
    assert_eq!(
        versions(&store).last().map(|e| e["op"].clone()),
        Some(json!("tombstone")),
        "§6.3: the reduced registry's log entry"
    );
    assert!(
        !native_constraint_names(&store)
            .iter()
            .any(|n| n == "ont_node_wiki_0_Person_name_unique"
                || n.starts_with("ont_node_wiki_0_Person_")),
        "§6.3: the removed type's compiled constraints are dropped"
    );
    let migrations = store.ontology_migrations();
    assert_eq!(migrations.len(), 1, "§6.3: one dated migration record");
    let record = &migrations[0];
    assert!(matches!(
        record.kind,
        gnosis::ontology::OntologyMigrationKind::HardRemove
    ));
    assert_eq!(
        record.schema_version_from, REGISTRY_SCHEMA_VERSION_CURRENT,
        "R9: the store was created at the current format, so the record states \
         the move it made (`3 → 3`)"
    );
    assert_eq!(record.schema_version_to, REGISTRY_SCHEMA_VERSION_MIGRATED);
    let removed = record.removed.as_ref().expect("§6.3: the removed payload");
    assert_eq!(removed.removed_type.name, "Person");
    assert_eq!(removed.properties.len(), 1);
    for drop in &removed.native_constraints {
        assert!(
            matches!(
                drop.outcome,
                gnosis::ontology::OntologyConstraintDropOutcome::Dropped
            ),
            "§6.3: the drop is measured (dropped), not claimed inert: {drop:?}"
        );
    }

    // §6.3: a repeated migration is refused and adds no second record.
    let version_before = ontology_version(&store);
    let err = store
        .hard_remove_ontology_type(OntologyEntity::Node, "Person")
        .expect_err("§6.3: an absent type's removal is a validation_error");
    assert!(matches!(store_err(err), StoreError::ValidationError(_)));
    assert_eq!(store.ontology_migrations().len(), 1);
    assert_eq!(ontology_version(&store), version_before);
}

// ===========================================================================
// §3.2 invariant 16 (durability leg) — the record and the moved format survive
// a reopen.
// ===========================================================================

#[test]
fn bo16b_hard_remove_record_survives_a_reopen() {
    let dir = tempfile::tempdir().expect("temp store dir");
    let path = dir.path().to_str().expect("utf-8 path").to_string();
    {
        let store = RelateStore::open_path(&path, 4).expect("durable adapter");
        assert_eq!(declare_type(&store, "node", "Person").0, 200);
        store
            .hard_remove_ontology_type(OntologyEntity::Node, "Person")
            .expect("§6.3: the zero-instance hard remove");
        assert!(
            store
                .ontology_migrations()
                .iter()
                .any(|m| matches!(m.kind, gnosis::ontology::OntologyMigrationKind::HardRemove)),
            "§6.3: the hard-remove record is appended"
        );
    }
    let reopened = RelateStore::open_path(&path, 4).expect("reopen");
    assert_eq!(
        reopened.registry_schema_version(),
        REGISTRY_SCHEMA_VERSION_MIGRATED,
        "§6.3: the bumped format survives the reopen"
    );
    let reg = registry(&reopened);
    assert_eq!(
        reg["registrySchemaVersion"],
        json!(REGISTRY_SCHEMA_VERSION_MIGRATED)
    );
    assert_eq!(reg["valid"], json!(true));
    assert_eq!(reg["counts"]["nodeTypes"], json!(0));
    let migrations = reopened.ontology_migrations();
    // §6.3/§6.1: the first durable open of a format-1 store appends its own
    // `labelScope` record (the format move is stated, not hidden), and the
    // hard-remove record is beside it.
    let hard_remove = migrations
        .iter()
        .find(|m| matches!(m.kind, gnosis::ontology::OntologyMigrationKind::HardRemove))
        .expect("§6.3: the hard-remove record is durable");
    assert_eq!(
        hard_remove.schema_version_to,
        REGISTRY_SCHEMA_VERSION_MIGRATED
    );
    assert!(
        hard_remove.removed.is_some(),
        "§6.3: a hard-remove record carries the removed payload"
    );
    assert!(
        migrations.iter().all(|m| !m.at.is_empty()),
        "§6.3: every record is dated"
    );
    assert!(
        migrations
            .iter()
            .all(|m| m.schema_version_from <= m.schema_version_to),
        "§6.3: a record states its format move"
    );
}

// ===========================================================================
// §3.2 invariant 17 — P-SM-1: facts are wiki-scoped and their home document is
// in that wiki.
// ===========================================================================

#[test]
fn bf17_facts_are_wiki_scoped_and_the_home_must_belong_to_the_wiki() {
    let ids = std::cell::RefCell::new(None);
    let live = Live::seeded(|store| {
        let (wa, da) = seeded_wiki(store, "wA");
        let (wb, db) = seeded_wiki(store, "wB");
        *ids.borrow_mut() = Some((wa, da, wb, db));
    });
    let (wiki_a, doc_a, wiki_b, doc_b) = ids.into_inner().expect("the seeded ids");

    // §4.3 (P-SM-1): a fact under A is observable under A only.
    let created = live.post(
        "/graph/facts",
        "createFact",
        create_fact_args(&wiki_a, &doc_a, None, "k", "v", &[(&doc_a, "n1")]),
    );
    assert_eq!(created.0, 200, "{}", created.1);
    let (s, page) = live.get(&format!("/wikis/{}/facts?page=1&page_size=10", wiki_a.0));
    assert_eq!(s, 200, "{page}");
    assert_eq!(page["total"], json!(1));
    assert_eq!(page["items"][0]["fact_key"], json!("k"));
    let (s, page) = live.get(&format!("/wikis/{}/facts?page=1&page_size=10", wiki_b.0));
    assert_eq!(s, 200, "{page}");
    assert_eq!(page["total"], json!(0), "P-SM-1: no cross-wiki leak");
    let (s, body) = live.get(&format!("/wikis/{}/facts/k", wiki_b.0));
    assert_eq!(s, 404, "P-SM-1: B cannot read A's fact: {body}");
    assert_eq!(error_code(&body), "fact_not_found");

    // M3/B2 (§14.9): the home document must belong to the fact's wiki.
    let (s, body) = live.post(
        "/graph/facts",
        "createFact",
        create_fact_args(&wiki_b, &doc_a, None, "cross", "v", &[(&doc_b, "n1")]),
    );
    assert_eq!(
        s, 400,
        "M3/B2: a home document of another wiki is refused: {body}"
    );
    assert_eq!(error_code(&body), "validation_error");
    assert!(!has_token(&body));
    let (_, page) = live.get(&format!("/wikis/{}/facts?page=1&page_size=10", wiki_b.0));
    assert_eq!(page["total"], json!(0), "nothing landed");
    // A missing home document remains the landed `not_found` (§14.8 clause 4).
    let ghost = DocumentId("no-such-doc".to_string());
    let (s, body) = live.post(
        "/graph/facts",
        "createFact",
        create_fact_args(&wiki_b, &ghost, None, "ghost", "v", &[(&doc_b, "n1")]),
    );
    assert_eq!(s, 404, "§14.8: the missing home is a 404: {body}");
    assert_eq!(error_code(&body), "not_found");
}

// ===========================================================================
// §3.2 invariant 18 — P-SM-2: (wiki,fact_key) is unique; a duplicate is 409 and
// no silent duplicate exists.
// ===========================================================================

#[test]
fn bf18_duplicate_key_is_conflict_with_no_duplicate() {
    let ids = std::cell::RefCell::new(None);
    let live = Live::seeded(|store| {
        *ids.borrow_mut() = Some(seeded_wiki(store, "w1"));
    });
    let (wiki, doc) = ids.into_inner().expect("the seeded ids");

    let (s, body) = live.post(
        "/graph/facts",
        "createFact",
        create_fact_args(&wiki, &doc, None, "k", "first", &[(&doc, "n1")]),
    );
    assert_eq!(s, 200, "{body}");
    let (s, body) = live.post(
        "/graph/facts",
        "createFact",
        create_fact_args(&wiki, &doc, None, "k", "second", &[(&doc, "n2")]),
    );
    assert_eq!(s, 409, "P-SM-2: a duplicate key is a conflict: {body}");
    assert_eq!(error_code(&body), "conflict", "§11: FS-4");
    assert!(!has_token(&body), "§14.8: a refusal carries no token");

    let (_, page) = live.get(&format!("/wikis/{}/facts?page=1&page_size=10", wiki.0));
    assert_eq!(page["total"], json!(1), "P-SM-2: no silent duplicate");
    assert_eq!(
        page["items"][0]["value"],
        json!("first"),
        "the committed value is unmodified"
    );
}

// ===========================================================================
// §3.2 invariant 19 — P-SM-3: ≥1 citation, every citation resolves, duplicates
// dedup, update replaces, and a rewrite cannot dangle a committed citation.
// ===========================================================================

#[test]
fn bf19_citations_ground_replace_and_a_rewrite_cannot_dangle_them() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");

    // §4.3.2: a fact must have ≥ 1 citation, and each must resolve.
    let (s, body) = create_fact_wire(&store, &wiki, &doc, None, "empty", "v", &[]);
    assert_eq!(s, 400, "§4.3.2: the minimum-citation invariant: {body}");
    assert_eq!(error_code(&body), "validation_error");
    let (s, body) = create_fact_wire(
        &store,
        &wiki,
        &doc,
        None,
        "dangling",
        "v",
        &[(&doc, "ghost")],
    );
    assert_eq!(s, 400, "§4.3.2: a dangling citation is refused: {body}");
    assert_eq!(error_code(&body), "validation_error");
    assert_eq!(stored_fact_total(&store, &wiki), 0, "nothing committed");
    let ghost_doc = DocumentId("no-doc".to_string());
    let (s, body) = create_fact_wire(
        &store,
        &wiki,
        &doc,
        None,
        "dangling-doc",
        "v",
        &[(&ghost_doc, "n1")],
    );
    assert_eq!(
        s, 400,
        "§4.3.2: a citation to a missing document is refused: {body}"
    );

    // Duplicates are deduped (first-appearance order).
    let (s, body) = create_fact_wire(
        &store,
        &wiki,
        &doc,
        None,
        "dup",
        "v",
        &[(&doc, "n1"), (&doc, "n1"), (&doc, "n2")],
    );
    assert_eq!(s, 200, "{body}");
    assert_eq!(
        payload(&body)["result"]["citations"]
            .as_array()
            .map(Vec::len),
        Some(2),
        "§4.3.2: order by first appearance, duplicates removed"
    );

    // Update replaces the citation array (never appends).
    let (s, updated) = update_fact_wire(&store, &wiki, "dup", "v2", &[(&doc, "n2")], None, None);
    assert_eq!(s, 200, "{updated}");
    let citations = payload(&updated)["result"]["citations"]
        .as_array()
        .expect("citations");
    assert_eq!(citations.len(), 1, "§9.2: citations replace, not append");
    assert_eq!(citations[0]["node_id"], json!("n2"));

    // P-SM-4 / A2-R2: a rewrite that drops a committed fact's cited node is
    // refused `doc_in_use` before any deletion, and nothing is written.
    let before = store.get_document(&doc).unwrap().unwrap();
    let err = store
        .update_document(&doc, &graph_with_nodes(&doc, &["n1"]), &[], before.revision)
        .expect_err("P-SM-4: the rewrite would dangle a citation");
    assert!(matches!(store_err(err), StoreError::DocumentInUse));
    assert_eq!(
        store.get_document(&doc).unwrap().unwrap().revision,
        before.revision,
        "P-SM-4: nothing was written"
    );
    assert_eq!(
        store.get_fact(&wiki, "dup").unwrap().citations,
        vec![(doc.clone(), nid("n2"))],
        "the citation is intact"
    );
    // After re-pointing the citation the same rewrite is allowed.
    assert_eq!(
        update_fact_wire(&store, &wiki, "dup", "v2", &[(&doc, "n1")], None, None).0,
        200
    );
    store
        .update_document(&doc, &graph_with_nodes(&doc, &["n1"]), &[], before.revision)
        .expect("P-SM-4: the re-pointed citation no longer blocks the rewrite");
}

// ===========================================================================
// §3.2 invariant 20 — P-SM-4: a fact that cites *or homes* in D blocks deleting
// D; the fact delete is the mitigation.
// ===========================================================================

#[test]
fn bf20_a_citing_or_homed_fact_blocks_the_document_delete_until_deleted() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, citing_doc) = seeded_wiki(&store, "w1");
    let home_doc = seeded_doc(&store, &wiki, "home", &["m1"]);
    let elsewhere = seeded_doc(&store, &wiki, "elsewhere", &["x1"]);

    // A citing fact blocks its cited document's delete.
    assert_eq!(
        create_fact_wire(
            &store,
            &wiki,
            &elsewhere,
            None,
            "citer",
            "v",
            &[(&citing_doc, "n1")]
        )
        .0,
        200
    );
    let err = store
        .delete_document(&citing_doc)
        .expect_err("P-SM-4: a citing fact blocks the delete");
    assert!(matches!(store_err(err), StoreError::DocumentInUse));
    assert!(store.get_document(&citing_doc).unwrap().is_some());

    // A home-only fact (home in D, citations elsewhere) blocks it too.
    assert_eq!(
        create_fact_wire(
            &store,
            &wiki,
            &home_doc,
            None,
            "homed",
            "v",
            &[(&elsewhere, "x1")]
        )
        .0,
        200
    );
    let err = store
        .delete_document(&home_doc)
        .expect_err("P-SM-4 (W4 option A): the home also blocks the delete");
    assert!(matches!(store_err(err), StoreError::DocumentInUse));

    // The fact delete is the mitigation: after it, the deletes proceed.
    assert_eq!(delete_fact_wire(&store, &wiki, "homed", None).0, 200);
    store
        .delete_document(&home_doc)
        .expect("P-SM-4: the gate lifts after the fact is retired");
    assert!(store.get_document(&home_doc).unwrap().is_none());
    assert_eq!(delete_fact_wire(&store, &wiki, "citer", None).0, 200);
    store
        .delete_document(&citing_doc)
        .expect("P-SM-4: the citing fact's retirement lifts its gate too");
}

// ===========================================================================
// §3.2 invariant 21 — P-SM-5: every fact operation on a ghost wiki is
// WikiNotFound and commits nothing.
// ===========================================================================

#[test]
fn bf21_ghost_wiki_is_wiki_not_found_everywhere() {
    let ids = std::cell::RefCell::new(None);
    let live = Live::seeded(|store| {
        *ids.borrow_mut() = Some(seeded_wiki(store, "real"));
    });
    let (wiki, doc) = ids.into_inner().expect("the seeded ids");
    let ghost = WikiId("never-created".to_string());

    let (s, body) = live.get(&format!("/wikis/{}/facts?page=1&page_size=10", ghost.0));
    assert_eq!(s, 404, "P-SM-5: {body}");
    assert_eq!(error_code(&body), "wiki_not_found", "§11: FS-2");
    let (s, body) = live.get(&format!("/wikis/{}/facts/k", ghost.0));
    assert_eq!(s, 404, "P-SM-5: {body}");
    assert_eq!(error_code(&body), "wiki_not_found");
    let (s, body) = live.post(
        "/graph/facts",
        "createFact",
        create_fact_args(&ghost, &doc, None, "k", "v", &[(&doc, "n1")]),
    );
    assert_eq!(s, 404, "P-SM-5: {body}");
    assert_eq!(error_code(&body), "wiki_not_found");
    let (s, body) = live.post(
        "/graph/facts/k/update",
        "updateFact",
        json!({"caller": "shell-1", "authorship": authorship_json(), "wikiId": ghost.0,
               "value": "v", "citations": [{"documentId": doc.0, "nodeId": "n1"}]}),
    );
    assert_eq!(s, 404, "P-SM-5: {body}");
    assert_eq!(error_code(&body), "wiki_not_found");
    let (s, body) = live.post(
        "/graph/facts/k/delete",
        "deleteFact",
        json!({"caller": "shell-1", "wikiId": ghost.0}),
    );
    assert_eq!(s, 404, "P-SM-5: {body}");
    assert_eq!(error_code(&body), "wiki_not_found");

    // Nothing was committed under the real wiki either.
    let (_, page) = live.get(&format!("/wikis/{}/facts?page=1&page_size=10", wiki.0));
    assert_eq!(page["total"], json!(0));
}

// ===========================================================================
// §3.2 invariant 22 — P-IM-1: blank keys/values are refused and write nothing.
// (SKIPPED leg: the "key is a URL path segment" percent-encoding round-trip is
// transport-owned — §12.1 "URL-decoding is the transport's" — and needs a
// live server with seeded CRUD; see the report's skipped list.)
// ===========================================================================

#[test]
fn bf22_blank_inputs_are_refused_and_write_nothing() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    let cursor = store.change_cursor().expect("cursor");

    for (label, key, value) in [
        ("empty key", "", "v"),
        ("space key", " ", "v"),
        ("tab key", "\t", "v"),
        ("empty value", "k", ""),
        ("space value", "k", " "),
        ("tab value", "k2", "\t"),
    ] {
        let (s, body) = create_fact_wire(&store, &wiki, &doc, None, key, value, &[(&doc, "n1")]);
        assert_eq!(s, 400, "P-IM-1: {label} is refused: {body}");
        assert_eq!(error_code(&body), "validation_error", "P-IM-1: {label}");
        assert!(!has_token(&body));
    }
    assert_eq!(stored_fact_total(&store, &wiki), 0);
    assert_eq!(store.change_cursor().expect("cursor"), cursor);

    // A blank update value leaves the stored fact unchanged.
    assert_eq!(
        create_fact_wire(&store, &wiki, &doc, None, "keep", "v", &[(&doc, "n1")]).0,
        200
    );
    let before = store.get_fact(&wiki, "keep").unwrap();
    let (s, body) = update_fact_wire(&store, &wiki, "keep", " ", &[(&doc, "n1")], None, None);
    assert_eq!(s, 400, "P-IM-1: a blank update value is refused: {body}");
    assert_eq!(
        store.get_fact(&wiki, "keep").unwrap().value,
        before.value,
        "the stored fact is unchanged"
    );

    // §4.3.2a.3: the manual declaration still passes the gate — a non-blank value
    // with surrounding spaces is not trimmed into emptiness.
    assert_eq!(
        create_fact_wire(&store, &wiki, &doc, None, "spaced", " a ", &[(&doc, "n1")]).0,
        200,
        "a non-blank value is accepted"
    );
}

// ===========================================================================
// §3.2 invariant 23 — P-TP-1: the key is immutable, `updated_at` is
// non-decreasing, values/citations are verbatim, the home is preserved.
// ===========================================================================

#[test]
fn bf23_update_preserves_identity_and_moves_updated_at_forward() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    let home = nid("n1");
    assert_eq!(
        create_fact_wire(&store, &wiki, &doc, Some("n1"), "k", "v1", &[(&doc, "n1")]).0,
        200
    );
    let before = store.get_fact(&wiki, "k").unwrap();
    assert_eq!(before.node_id, home, "the presented home is preserved");

    let (s, body) = update_fact_wire(&store, &wiki, "k", "v2", &[(&doc, "n2")], None, None);
    assert_eq!(s, 200, "{body}");
    let result = &payload(&body)["result"];
    assert_eq!(
        result["fact_key"],
        json!("k"),
        "P-TP-1: the key is immutable"
    );
    assert_eq!(result["value"], json!("v2"), "P-TP-1: value verbatim");
    assert_eq!(
        result["document_id"],
        json!(doc.0),
        "P-TP-1: the home document is preserved"
    );
    assert_eq!(
        result["node_id"],
        json!("n1"),
        "P-TP-1: the home node is preserved"
    );
    let after = store.get_fact(&wiki, "k").unwrap();
    assert_eq!(after.fact_key, "k");
    assert_eq!(after.value, "v2");
    assert_eq!(after.citations, vec![(doc.clone(), nid("n2"))]);
    assert!(
        after.updated_at >= before.updated_at,
        "P-TP-1: updated_at never decreases ({} -> {})",
        before.updated_at,
        after.updated_at
    );

    // The update's optional nodeId re-homes inside the existing home document
    // (A3/B2); the document is never re-pointed.
    let (s, body) = update_fact_wire(&store, &wiki, "k", "v3", &[(&doc, "n2")], Some("n2"), None);
    assert_eq!(s, 200, "{body}");
    let after = store.get_fact(&wiki, "k").unwrap();
    assert_eq!(after.node_id, nid("n2"), "A3: the re-home is stored");
    assert_eq!(after.document_id, doc, "A3: the document is not re-pointed");
}

// ===========================================================================
// §3.2 invariant 24 — P-TP-2: the page walk is lossless/bounded/deterministic,
// the cursor is a snapshot (no resync_required), and a u64 page is total.
// ===========================================================================

#[test]
fn bf24_fact_page_walk_is_lossless_bounded_and_snapshot_cursored() {
    let ids = std::cell::RefCell::new(None);
    let live = Live::seeded(|store| {
        let (wiki, doc) = seeded_wiki(store, "w1");
        for i in 0..5 {
            store
                .create_fact_changed(
                    &wiki,
                    &doc,
                    None,
                    &format!("k{i}"),
                    "v",
                    &[(doc.clone(), nid("n1"))],
                    &agent_authorship(),
                )
                .expect("seed a fact");
        }
        *ids.borrow_mut() = Some((wiki, doc));
    });
    let (wiki, doc) = ids.into_inner().expect("the seeded ids");

    // Exhaustive, lossless, `fact_key` ascending, stable `total`.
    let mut seen: Vec<String> = Vec::new();
    let mut page = 1u64;
    loop {
        let (s, body) = live.get(&format!("/wikis/{}/facts?page={page}&page_size=2", wiki.0));
        assert_eq!(s, 200, "{body}");
        assert_eq!(body["total"], json!(5), "P-TP-2: total is stable");
        let items = body["items"].as_array().expect("items");
        if items.is_empty() {
            break;
        }
        let keys: Vec<String> = items
            .iter()
            .map(|i| i["fact_key"].as_str().unwrap().to_string())
            .collect();
        assert!(keys.windows(2).all(|w| w[0] < w[1]), "P-TP-2: ascending");
        seen.extend(keys);
        page += 1;
    }
    assert_eq!(
        seen,
        vec!["k0", "k1", "k2", "k3", "k4"],
        "P-TP-2: each fact exactly once, in order"
    );
    let (_, first) = live.get(&format!("/wikis/{}/facts?page=1&page_size=2", wiki.0));
    let (_, again) = live.get(&format!("/wikis/{}/facts?page=1&page_size=2", wiki.0));
    assert_eq!(first, again, "P-TP-2: identical calls, identical sets");
    assert_eq!(
        key_set(&first),
        keyset(&["items", "total", "page", "page_size", "cursor", "watermark"]),
        "§11: the wiki-scoped paged envelope"
    );
    assert_eq!(first["page_size"], json!(2), "§11: page_size, not pageSize");

    // Bounds.
    for query in [
        "page=0&page_size=2",
        "page=1&page_size=0",
        "page=1&page_size=101",
    ] {
        let (s, body) = live.get(&format!("/wikis/{}/facts?{}", wiki.0, query));
        assert_eq!(s, 400, "P-TP-2: {query} refuses: {body}");
        assert_eq!(error_code(&body), "validation_error");
    }
    // A u64 page is total (the empty page, never an engine error).
    let (s, body) = live.get(&format!(
        "/wikis/{}/facts?page={}&page_size=10",
        wiki.0,
        u64::MAX
    ));
    assert_eq!(s, 200, "P-TP-2: a total page at the u64 boundary: {body}");
    assert_eq!(body["items"], json!([]));

    // The snapshot cursor: `"<commit>:<page>"`, no resync_required, and a moved
    // commit restarts at page 1.
    let cursor = first["cursor"].as_str().expect("§11: a cursor").to_string();
    let (commit, cursor_page) = cursor.split_once(':').expect("the <commit>:<page> form");
    assert!(
        commit.parse::<u64>().is_ok(),
        "the cursor's commit is decimal"
    );
    assert_eq!(
        first["watermark"],
        json!(commit),
        "§11: the watermark is the engine commit sequence"
    );
    assert!(
        first.get("resync_required").is_none(),
        "§11: facts are never trimmed, so there is no resync_required"
    );
    assert!(
        cursor_page.parse::<u64>().is_ok(),
        "U4 §2.2: the cursor's second term is the decimal resume page"
    );
    assert_eq!(
        first["page"],
        json!(1),
        "the response's own page number is 1"
    );
    // An unrelated committed write moves the watermark.
    let created = live.post(
        "/graph/facts",
        "createFact",
        create_fact_args(&wiki, &doc, None, "k9", "v", &[(&doc, "n1")]),
    );
    assert_eq!(created.0, 200, "{}", created.1);
    let (s, restarted) = live.get(&format!(
        "/wikis/{}/facts?page=2&page_size=2&cursor={cursor}",
        wiki.0
    ));
    assert_eq!(s, 200, "{restarted}");
    assert_eq!(
        restarted["page"],
        json!(1),
        "§11: a presented cursor whose commit differs restarts at page 1"
    );
    assert_eq!(restarted["items"], first["items"]);
    assert!(restarted.get("resync_required").is_none());
}

// ===========================================================================
// §3.2 invariant 25 — the E1 projection: the citation's wiki, `cross_wiki`, and
// a missing cited document never dropped.
// ===========================================================================

#[test]
fn bf25_citation_projection_marks_wiki_and_cross_wiki_and_never_drops() {
    let ids = std::cell::RefCell::new(None);
    let live = Live::seeded(|store| {
        let (wa, da) = seeded_wiki(store, "wA");
        let (wb, db) = seeded_wiki(store, "wB");
        *ids.borrow_mut() = Some((wa, da, wb, db));
    });
    let (wiki_a, doc_a, wiki_b, doc_b) = ids.into_inner().expect("the seeded ids");

    // §11/§13: a citation's wiki_id is the cited document's wiki, and cross_wiki
    // is `wiki_id != the scoped wiki`.
    let (s, body) = live.post(
        "/graph/facts",
        "createFact",
        create_fact_args(
            &wiki_a,
            &doc_a,
            None,
            "mixed",
            "v",
            &[(&doc_a, "n1"), (&doc_b, "n1")],
        ),
    );
    assert_eq!(s, 200, "{body}");
    let (s, view) = live.get(&format!("/wikis/{}/facts/mixed", wiki_a.0));
    assert_eq!(s, 200, "{view}");
    assert_eq!(
        key_set(&view["citations"][0]),
        keyset(&["document_id", "node_id", "wiki_id", "cross_wiki"]),
        "§11: the citation projection's four keys"
    );
    assert_eq!(view["citations"][0]["wiki_id"], json!(wiki_a.0));
    assert_eq!(view["citations"][0]["cross_wiki"], json!(false));
    assert_eq!(view["citations"][1]["wiki_id"], json!(wiki_b.0));
    assert_eq!(
        view["citations"][1]["cross_wiki"],
        json!(true),
        "§11: a cross-wiki citation is marked, never silently resolved"
    );
    assert_eq!(
        view["citations"].as_array().map(Vec::len),
        Some(2),
        "§11: no citation is ever dropped"
    );
    let (_, page) = live.get(&format!("/wikis/{}/facts?page=1&page_size=10", wiki_a.0));
    assert_eq!(
        page["items"][0]["citations"][1]["cross_wiki"],
        json!(true),
        "the page projection agrees with the exact-key read"
    );
    // The reverse filter selects by the cited document, cross-wiki included.
    let (s, page) = live.get(&format!(
        "/wikis/{}/facts?cited_document_id={}&page=1&page_size=10",
        wiki_a.0, doc_b.0
    ));
    assert_eq!(s, 200, "{page}");
    assert_eq!(page["total"], json!(1));
}

// ===========================================================================
// §3.2 invariant 26 — W1: the create's token == the change row's seq == the feed
// cursor; the row names the home; the response is the E1 view; a duplicate is
// 409; every refusal carries no token; a forced failure lands nothing.
// ===========================================================================

#[test]
fn bf26_create_token_equals_the_change_row_and_the_feed_cursor() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    let (s, body) = create_fact_wire(&store, &wiki, &doc, None, "k", "v", &[(&doc, "n1")]);
    assert_eq!(s, 200, "{body}");
    let token = decimal_token(&body);
    assert_eq!(
        store.change_cursor().expect("cursor"),
        token,
        "W1/C-3: token == :Change.seq == the feed cursor"
    );
    let rows = store.changes_since(token - 1).expect("changes");
    assert_eq!(rows.len(), 1, "exactly one create_fact row");
    let row = &rows[0];
    assert_eq!(row.seq, token);
    assert_eq!(row.kind, "create_fact", "the closed kind vocabulary");
    assert_eq!(row.wiki_id.as_deref(), Some(wiki.0.as_str()));
    assert_eq!(
        row.node_ids,
        vec!["fact-k".to_string()],
        "W1: the home node"
    );
    assert!(row.edge_ids.is_empty());
    assert!(
        store.changes_since(token).expect("changes").is_empty(),
        "the cursor has consumed the row"
    );

    // The response is the E1 view.
    let result = &payload(&body)["result"];
    assert_eq!(
        key_set(result),
        keyset(&[
            "fact_key",
            "document_id",
            "node_id",
            "value",
            "citations",
            "updated_at",
            "authorship"
        ]),
        "§14.8 clause 2: the same item projection the reads serve"
    );
    assert_eq!(result["authorship"], authorship_json());
    assert_eq!(result["node_id"], json!("fact-k"));

    // A refusal never carries a token: the eight refusal forms (400/404/422).
    let refusals: Vec<(&str, u16, (u16, Value))> = vec![
        (
            "missing caller",
            400,
            post(
                &store,
                "/graph/facts",
                "createFact",
                json!({"authorship": authorship_json(), "wikiId": wiki.0, "documentId": doc.0,
                       "factKey": "x", "value": "v", "citations": [{"documentId": doc.0, "nodeId": "n1"}]}),
            ),
        ),
        (
            "missing authorship",
            400,
            post(
                &store,
                "/graph/facts",
                "createFact",
                json!({"caller": "c", "wikiId": wiki.0, "documentId": doc.0,
                       "factKey": "x", "value": "v", "citations": [{"documentId": doc.0, "nodeId": "n1"}]}),
            ),
        ),
        (
            "unknown authorship token",
            400,
            post(
                &store,
                "/graph/facts",
                "createFact",
                json!({"caller": "c", "authorship": {"source": "Robot", "authority": "Agent"},
                       "wikiId": wiki.0, "documentId": doc.0, "factKey": "x", "value": "v",
                       "citations": [{"documentId": doc.0, "nodeId": "n1"}]}),
            ),
        ),
        (
            "wrongly-typed citation",
            400,
            post(
                &store,
                "/graph/facts",
                "createFact",
                json!({"caller": "c", "authorship": authorship_json(), "wikiId": wiki.0,
                       "documentId": doc.0, "factKey": "x", "value": "v", "citations": ["n1"]}),
            ),
        ),
        (
            "empty factKey",
            400,
            create_fact_wire(&store, &wiki, &doc, None, "", "v", &[(&doc, "n1")]),
        ),
        (
            "empty value",
            400,
            create_fact_wire(&store, &wiki, &doc, None, "x", "", &[(&doc, "n1")]),
        ),
        (
            "empty citations",
            400,
            create_fact_wire(&store, &wiki, &doc, None, "x", "v", &[]),
        ),
        (
            "unresolved citation",
            400,
            create_fact_wire(&store, &wiki, &doc, None, "x", "v", &[(&doc, "ghost")]),
        ),
        (
            "unknown home document",
            404,
            create_fact_wire(
                &store,
                &wiki,
                &DocumentId("ghost".to_string()),
                None,
                "x",
                "v",
                &[(&doc, "n1")],
            ),
        ),
        (
            "duplicate key",
            409,
            create_fact_wire(&store, &wiki, &doc, None, "k", "v2", &[(&doc, "n1")]),
        ),
    ];
    for (label, expected, (status, body)) in refusals {
        assert_eq!(status, expected, "§14.8: {label}: {body}");
        assert!(
            !has_token(&body),
            "§14.8 clause 3: {label} carries no token"
        );
    }

    // A forced commit failure leaves no fact and no change row (§11 22nd row (i)).
    let cursor = store.change_cursor().expect("cursor");
    store.fail_next_commit_for_test();
    let err = store
        .create_fact_changed(
            &wiki,
            &doc,
            None,
            "boom",
            "v",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect_err("the forced commit failure refuses the write");
    // §11: at the store seam the fenced-handle fault is the `Storage` class; the
    // wire renders it as the 503 `persistence_unavailable` row (bf30 asserts that).
    assert!(
        !matches!(
            err,
            SpikeError::Store(_) | SpikeError::Tantivy(_) | SpikeError::Io(_)
        ) || matches!(err, SpikeError::Store(StoreError::PersistenceUnavailable)),
        "the forced fault is the storage class: {err:?}"
    );
    assert!(store.get_fact(&wiki, "boom").is_err(), "nothing landed");
    assert_eq!(
        store.change_cursor().expect("cursor"),
        cursor,
        "no row, no cursor move"
    );
    assert!(store.changes_since(cursor).expect("changes").is_empty());
}

// ===========================================================================
// §3.2 invariant 27 — W2: a presented home node resolves inside the home
// document; absent ⇒ `fact-<key>`; the change row names the actual home.
// ===========================================================================

#[test]
fn bf27_home_node_resolves_inside_the_home_document() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    let _other = seeded_doc(&store, &wiki, "other", &["m1"]);

    // Absent ⇒ the derived home, byte-for-byte.
    let (s, body) = create_fact_wire(&store, &wiki, &doc, None, "derived", "v", &[(&doc, "n1")]);
    assert_eq!(s, 200, "{body}");
    assert_eq!(payload(&body)["result"]["node_id"], json!("fact-derived"));
    let rows = store
        .changes_since(decimal_token(&body) - 1)
        .expect("changes");
    assert_eq!(rows[0].node_ids, vec!["fact-derived".to_string()]);

    // Present ⇒ the content-chunk home, and the change row names it.
    let (s, body) = create_fact_wire(
        &store,
        &wiki,
        &doc,
        Some("n1"),
        "homed",
        "v",
        &[(&doc, "n1")],
    );
    assert_eq!(s, 200, "{body}");
    assert_eq!(payload(&body)["result"]["node_id"], json!("n1"));
    let rows = store
        .changes_since(decimal_token(&body) - 1)
        .expect("changes");
    assert_eq!(
        rows[0].node_ids,
        vec!["n1".to_string()],
        "W2: the row names the actual home"
    );

    // An unknown node and a node of another document are 400, nothing written.
    let cursor = store.change_cursor().expect("cursor");
    let before = stored_fact_total(&store, &wiki);
    for (label, node) in [
        ("unknown node", "ghost"),
        ("node of another document", "m1"),
    ] {
        let (s, body) =
            create_fact_wire(&store, &wiki, &doc, Some(node), "x", "v", &[(&doc, "n1")]);
        assert_eq!(s, 400, "W2: {label} is a validation_error: {body}");
        assert_eq!(error_code(&body), "validation_error", "W2: {label}");
        assert_eq!(
            stored_fact_total(&store, &wiki),
            before,
            "W2: {label} writes nothing"
        );
        assert_eq!(store.change_cursor().expect("cursor"), cursor);
    }
}

// ===========================================================================
// §3.2 invariant 28 — W3: update replaces, keeps the key, writes last_seq and
// the update_fact row in one commit; a stale precondition is 409 with nothing
// written; a non-decimal precondition is 400.
// ===========================================================================

#[test]
fn bf28_update_precondition_and_the_update_fact_row() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    let (_, created) = create_fact_wire(&store, &wiki, &doc, None, "k", "v1", &[(&doc, "n1")]);
    let create_token = decimal_token(&created);

    let (s, updated) = update_fact_wire(
        &store,
        &wiki,
        "k",
        "v2",
        &[(&doc, "n2")],
        None,
        Some(&create_token.to_string()),
    );
    assert_eq!(s, 200, "{updated}");
    let update_token = decimal_token(&updated);
    assert_eq!(
        store.change_cursor().expect("cursor"),
        update_token,
        "W3/C-3: the update token is the row's seq"
    );
    let rows = store.changes_since(update_token - 1).expect("changes");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, "update_fact", "the reserved kind");
    assert_eq!(rows[0].seq, update_token);
    assert_eq!(rows[0].wiki_id.as_deref(), Some(wiki.0.as_str()));
    assert_eq!(rows[0].node_ids, vec!["fact-k".to_string()]);
    let fact = store.get_fact(&wiki, "k").unwrap();
    assert_eq!(fact.value, "v2", "W3: the value replaced");
    assert_eq!(
        fact.citations,
        vec![(doc.clone(), nid("n2"))],
        "W3: replaced, not appended"
    );
    assert_eq!(fact.fact_key, "k", "W3: the key is never rewritten");

    // A stale precondition is 409 with nothing written.
    let cursor = store.change_cursor().expect("cursor");
    let (s, body) = update_fact_wire(
        &store,
        &wiki,
        "k",
        "v3",
        &[(&doc, "n1")],
        None,
        Some(&create_token.to_string()),
    );
    assert_eq!(s, 409, "W3: a stale token is a conflict: {body}");
    assert_eq!(error_code(&body), "conflict");
    assert!(!has_token(&body));
    assert_eq!(store.get_fact(&wiki, "k").unwrap().value, "v2");
    assert_eq!(
        store.change_cursor().expect("cursor"),
        cursor,
        "nothing written"
    );
    let (s, body) = delete_fact_wire(&store, &wiki, "k", Some(&create_token.to_string()));
    assert_eq!(
        s, 409,
        "W4: the delete's stale token is a conflict too: {body}"
    );

    // A non-decimal precondition is 400 (an evaluable guard is never dropped).
    let (s, body) = update_fact_wire(
        &store,
        &wiki,
        "k",
        "v3",
        &[(&doc, "n1")],
        None,
        Some("not-a-number"),
    );
    assert_eq!(s, 400, "W3: {body}");
    assert_eq!(error_code(&body), "validation_error");
    // L1/B2: a presented "0" is 400, never the lib-only sentinel match.
    let (s, body) = update_fact_wire(&store, &wiki, "k", "v3", &[(&doc, "n1")], None, Some("0"));
    assert_eq!(s, 400, "L1: precondition 0 is refused: {body}");
    assert_eq!(error_code(&body), "validation_error");
    let (s, body) = delete_fact_wire(&store, &wiki, "k", Some("0"));
    assert_eq!(s, 400, "L1: the delete refuses 0 too: {body}");

    // Refusals for validation and identity.
    let (s, body) = update_fact_wire(&store, &wiki, "k", "", &[(&doc, "n1")], None, None);
    assert_eq!(s, 400, "W3: a blank value is refused: {body}");
    let (s, body) = update_fact_wire(&store, &wiki, "k", "v", &[(&doc, "ghost")], None, None);
    assert_eq!(s, 400, "W3: an unresolved citation is refused: {body}");
    let (s, body) = update_fact_wire(&store, &wiki, "absent", "v", &[(&doc, "n1")], None, None);
    assert_eq!(s, 404, "W3: an unknown key: {body}");
    assert_eq!(error_code(&body), "fact_not_found", "§11: the distinct 404");
}

// ===========================================================================
// §3.2 invariant 29 — W4: delete returns the retired view, writes delete_fact in
// the same commit, a second delete is 404, a reference flips BROKEN and is kept.
// ===========================================================================

#[test]
fn bf29_delete_retires_the_fact_and_marks_references_broken() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, _) = seeded_wiki(&store, "w1");
    let doc = seeded_doc_with_link(&store, &wiki, "ref", &["n1", "n2"], "n1", "fact-k");
    assert_eq!(
        store
            .set_reference_state(&doc, &nid("n1"), &nid("fact-k"), "Resolved")
            .expect("the reference starts resolved")
            .state,
        Some(ReferenceState::Resolved)
    );

    let (s, created) =
        create_fact_wire(&store, &wiki, &doc, None, "k", "retire-me", &[(&doc, "n1")]);
    assert_eq!(s, 200, "{created}");
    let retired_before = payload(&created)["result"].clone();

    let (s, deleted) = delete_fact_wire(&store, &wiki, "k", None);
    assert_eq!(s, 200, "{deleted}");
    let token = decimal_token(&deleted);
    let retired = &payload(&deleted)["result"];
    assert_eq!(
        retired["fact_key"],
        json!("k"),
        "W4 decision 5: the retired FactView is the response"
    );
    assert_eq!(retired["value"], retired_before["value"]);
    assert_eq!(
        store.change_cursor().expect("cursor"),
        token,
        "W4: delete's token is the row's seq"
    );
    let rows = store.changes_since(token - 1).expect("changes");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, "delete_fact", "§11: the grown kind set");
    assert_eq!(rows[0].node_ids, vec!["fact-k".to_string()]);
    assert!(store.get_fact(&wiki, "k").is_err(), "the fact is retired");

    // The reference is marked broken and kept (decision 2 — never silently
    // dropped).
    let edges = store.edges_for_document(&doc).expect("edges");
    let reference = edges
        .iter()
        .find(|e| e.target.1 == nid("fact-k"))
        .expect("W4: the edge is kept");
    assert_eq!(
        reference.state,
        Some(ReferenceState::Broken),
        "W4/decision 2: a Link targeting a retired fact flips BROKEN"
    );

    // A second delete is 404 fact_not_found.
    let (s, body) = delete_fact_wire(&store, &wiki, "k", None);
    assert_eq!(s, 404, "W4: a second delete is 404: {body}");
    assert_eq!(error_code(&body), "fact_not_found");
    // The read agrees (the in-process surface reads it as DocumentNotFound; the
    // wire translates that one variant to `fact_not_found`, §11).
    assert!(matches!(
        store
            .get_fact(&wiki, "k")
            .expect_err("the retired key is gone"),
        SpikeError::Store(StoreError::DocumentNotFound)
    ));
}

// ===========================================================================
// §3.2 invariant 30 — a post-commit fault never makes a landed mutation
// indistinguishable from "nothing landed"; an absent projection input degrades a
// citation cell, never the token.
// ===========================================================================

#[test]
fn bf30_a_landed_write_keeps_its_token_and_degrades_only_the_projection() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store.force_empty_citation_wikis_for_test();
    let (s, body) = create_fact_wire(&store, &wiki, &doc, None, "k", "v", &[(&doc, "n1")]);
    assert_eq!(
        s, 200,
        "M4: an absent citation-wiki map never turns a committed create into a refusal: {body}"
    );
    assert!(
        has_token(&body),
        "M4: the token accompanies the committed write"
    );
    let citations = payload(&body)["result"]["citations"]
        .as_array()
        .expect("citations");
    assert_eq!(citations.len(), 1, "M4: the citation is never dropped");
    assert_eq!(
        citations[0]["wiki_id"],
        json!(null),
        "M4: the cell degrades to null"
    );
    assert_eq!(citations[0]["cross_wiki"], json!(false));
    assert!(store.get_fact(&wiki, "k").is_ok(), "the write landed");

    // The other half: a forced commit failure is a discriminated 503 that landed
    // nothing (§11's 22nd row clause (i)) — its retry is safe and does not 409.
    let cursor = store.change_cursor().expect("cursor");
    store.fail_next_commit_for_test();
    let (s, body) = create_fact_wire(&store, &wiki, &doc, None, "retryme", "v", &[(&doc, "n1")]);
    assert_eq!(s, 503, "M4: the failed commit is the 503 class: {body}");
    assert_eq!(error_code(&body), "persistence_unavailable");
    assert!(!has_token(&body));
    assert_eq!(
        store.change_cursor().expect("cursor"),
        cursor,
        "nothing landed"
    );
    // The retry at the same call succeeds and does not answer a conflict.
    let (s, body) = create_fact_wire(&store, &wiki, &doc, None, "retryme", "v", &[(&doc, "n1")]);
    assert_eq!(s, 200, "§11: the retry is safe (not a 409): {body}");
}

// ===========================================================================
// §3.2 invariant 31 — every new route requires the boot's Bearer token; the
// status route stays exempt.
// ===========================================================================

mod live {
    use std::io::BufRead;
    use std::net::TcpListener;
    use std::process::{Child, Command, Stdio};
    use std::time::Duration;

    use serde_json::{json, Value};

    const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");
    const FRAME_PREFIX: &str = "gnosis-server: transport token: ";

    fn free_port() -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
        listener.local_addr().expect("local addr").port()
    }

    fn read_hand_over_line(child: &mut Child) -> String {
        let stdout = child.stdout.take().expect("piped stdout");
        let mut reader = std::io::BufReader::new(stdout);
        let mut line = String::new();
        loop {
            line.clear();
            let read = reader.read_line(&mut line).expect("read stdout");
            assert_ne!(read, 0, "the child closed stdout before its hand-over line");
            if let Some(token) = line.strip_prefix(FRAME_PREFIX) {
                return token.trim_end_matches('\n').to_string();
            }
        }
    }

    struct ServerGuard(Child);
    impl Drop for ServerGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    async fn spawn_server() -> (ServerGuard, String) {
        let port = free_port();
        #[allow(clippy::zombie_processes)]
        let mut child = Command::new(SERVER_BIN)
            .arg("--port")
            .arg(port.to_string())
            .env_remove("GNOSIS_SERVER_STORE_PATH")
            .stdout(Stdio::piped())
            .spawn()
            .expect("spawn gnosis-server");
        let base = format!("http://127.0.0.1:{port}");
        let _token = read_hand_over_line(&mut child);
        let client = reqwest::Client::new();
        for _ in 0..100 {
            if let Ok(resp) = client
                .get(format!("{base}/engine/status"))
                .timeout(Duration::from_millis(200))
                .send()
                .await
            {
                if resp.status().is_success() {
                    return (ServerGuard(child), base);
                }
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("gnosis-server did not become ready on {base}");
    }

    fn envelope(method: &str) -> Value {
        json!({
            "schemaVersion": 1,
            "idFormat": "opaque-string-v1",
            "payload": {"method": method, "args": {"caller": "blind"}},
        })
    }

    #[tokio::test]
    async fn bo31_every_new_route_requires_the_bearer_token() {
        let (_guard, base) = spawn_server().await;
        let client = reqwest::Client::new();

        // §3.3 / §14.7 clause 4: all six ontology routes and the five fact routes
        // require the token; the status exemption does not extend to any of them.
        let posts = [
            ("/ontology/types", "declareOntologyType"),
            ("/ontology/properties", "declareOntologyProperty"),
            ("/ontology/constraints", "declareOntologyConstraint"),
            ("/ontology/instances", "assignOntologyInstance"),
            ("/graph/facts", "createFact"),
            ("/graph/facts/any-key/update", "updateFact"),
            ("/graph/facts/any-key/delete", "deleteFact"),
        ];
        for (path, method) in posts {
            let resp = client
                .post(format!("{base}{path}"))
                .json(&envelope(method))
                .send()
                .await
                .expect("POST without a token");
            assert_eq!(
                resp.status().as_u16(),
                401,
                "§3.3: {path} requires the token"
            );
            let body: Value = resp.json().await.expect("a JSON error body");
            assert_eq!(
                body["code"],
                json!("unauthenticated"),
                "§14.7 clause 4: the 401 is the closed transport outcome: {path}"
            );
        }
        let gets = [
            "/ontology",
            "/ontology/instances?type=Person",
            "/wikis/any/facts?page=1&page_size=10",
            "/wikis/any/facts/any-key",
        ];
        for path in gets {
            let resp = client
                .get(format!("{base}{path}"))
                .send()
                .await
                .expect("GET without a token");
            assert_eq!(
                resp.status().as_u16(),
                401,
                "§3.3: {path} requires the token"
            );
            let body: Value = resp.json().await.expect("a JSON error body");
            assert_eq!(body["code"], json!("unauthenticated"), "{path}");
        }
        // The one exemption still holds.
        let status = client
            .get(format!("{base}/engine/status"))
            .send()
            .await
            .expect("GET /engine/status without a token");
        assert_eq!(status.status().as_u16(), 200, "§3.3: the status exemption");
    }
}

// ===========================================================================
// §3.2 invariant 32 — the appended route surface and the closed code table.
// ===========================================================================

#[test]
fn bo32_route_and_code_censuses_are_the_specs() {
    let rows = route_bijection();
    assert_eq!(
        rows.len(),
        47,
        "§11/report §3: 47 rows after the appends (C3 appended POST /batch; SHOULD-HAVE U1 \
         appended its six record rows, U2 the incomplete view, WIKI-COMPILATION-SETTINGS its \
         three settings rows, WIKI-EXPORT the per-wiki export and WIKI-IMPORT the per-wiki \
         import)"
    );
    let paths: BTreeSet<&str> = rows
        .iter()
        .map(|(row, _)| row.split_once(' ').map(|(_, path)| path).unwrap_or(row))
        .collect();
    assert_eq!(
        paths.len(),
        40,
        "40 distinct route paths (47 rows, seven two-verb paths)"
    );
    let handlers: BTreeSet<&str> = rows.iter().map(|(_, handler)| *handler).collect();
    assert_eq!(handlers.len(), rows.len(), "C-7: every handler is distinct");
    assert_eq!(
        ENGINE_ENDPOINTS.len(),
        11,
        "§11: ENGINE_ENDPOINTS stays 11 (unmoved)"
    );
    assert_eq!(code_table().len(), 24, "§11: the 24-row code table");
    assert_eq!(
        RESERVED_ROUTE_COUNT, 22,
        "§1.5/§1.6: the 22 pre-growth rows stay reserved"
    );
    assert_eq!(
        RESERVED_WIRE_CODE_COUNT, 22,
        "§1.5: the 22 pre-growth wire codes stay reserved"
    );

    // §3.1 rows 23–28, appended (never interleaved), with their spec handler names.
    let expected_ontology = [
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
    for (offset, (expected, handler)) in expected_ontology.iter().enumerate() {
        let actual = rows[RESERVED_ROUTE_COUNT + offset];
        assert_eq!(
            actual.0,
            *expected,
            "§3.1: row {} is the ontology row",
            23 + offset
        );
        assert_eq!(actual.1, *handler, "§3.1: the handler for {expected}");
    }
    // The fact rows are appended after them (rows 29–33), then C3's batch row (34).
    let appended: Vec<&str> = rows[RESERVED_ROUTE_COUNT + 6..]
        .iter()
        .map(|(path, _)| *path)
        .collect();
    assert_eq!(
        appended,
        vec![
            "GET /wikis/:id/facts",
            "GET /wikis/:id/facts/:fact_key",
            "POST /graph/facts",
            "POST /graph/facts/:fact_key/update",
            "POST /graph/facts/:fact_key/delete",
            "POST /batch",
            "POST /wikis/:id/rules",
            "GET /wikis/:id/rules",
            "POST /wikis/:id/rules/:rule_key/retire",
            "POST /wikis/:id/waivers",
            "GET /wikis/:id/waivers",
            "POST /wikis/:id/waivers/retire",
            "GET /wikis/:id/incomplete",
            "POST /wikis/:id/settings",
            "GET /wikis/:id/settings",
            "POST /wikis/:id/settings/:setting_key/retire",
            "GET /wikis/:id/export",
            "POST /wikis/:id/import",
            "GET /wikis/:id/ontology",
        ],
        "§14.8/§14.9/§14.10/§14.11/§14.13/§14.14/§14.15/§14.16: the fact rows, the batch row, \
         SHOULD-HAVE U1's six record rows, U2's incomplete view, WIKI-COMPILATION-SETTINGS' three \
         settings rows, WIKI-EXPORT's per-wiki export and WIKI-IMPORT's per-wiki import are \
         appended after the ontology rows"
    );
    // No pre-growth row moved into the new families (note `/graph/facts/merge` is
    // a pre-growth row of the A2 family, not one of the appended ones).
    let appended_rows: BTreeSet<&str> = rows[RESERVED_ROUTE_COUNT..]
        .iter()
        .map(|(row, _)| *row)
        .collect();
    for (row, _) in &rows[..RESERVED_ROUTE_COUNT] {
        assert!(
            !row.starts_with("GET /ontology")
                && !row.starts_with("POST /ontology")
                && !row.starts_with("GET /wikis/:id/facts")
                && !row.starts_with("POST /graph/facts ")
                && !row.starts_with("POST /graph/facts/:fact_key")
                && !row.starts_with("POST /graph/facts/merge "),
            "§1.6: no pre-growth row moved: {row}"
        );
        assert!(
            !appended_rows.contains(row),
            "§1.6: an appended row appears before row 23: {row}"
        );
    }
}

// ===========================================================================
// §3.2 invariant 33 — concurrency: a defined winner/loser and no partial state.
// ===========================================================================

#[test]
fn bo33_concurrent_races_have_one_winner() {
    // Two identical declarations: serialized by the ontology lock, so one is
    // Applied and the second observes the same content hash ⇒ Unchanged
    // (§3.4's L7 correction), never two applied versions.
    let store = RelateStore::open_memory(4).expect("adapter");
    store.create_wiki("W").expect("the fixture wiki");
    let barrier = Barrier::new(2);
    let store_ref = &store;
    let barrier_ref = &barrier;
    let outcomes = std::thread::scope(|s| {
        let a = s.spawn(move || {
            barrier_ref.wait();
            store_ref.declare_ontology_type(OntologyEntity::Node, "Person")
        });
        let b = s.spawn(move || {
            barrier_ref.wait();
            store_ref.declare_ontology_type(OntologyEntity::Node, "Person")
        });
        [a.join().expect("thread a"), b.join().expect("thread b")]
    });
    let mut applied = 0;
    let mut unchanged = 0;
    for outcome in outcomes {
        match outcome.expect("a declaration outcome") {
            gnosis::relate::OntologyDeclareOutcome::Applied { .. }
            | gnosis::relate::OntologyDeclareOutcome::Provenance { .. } => applied += 1,
            gnosis::relate::OntologyDeclareOutcome::Unchanged { .. } => unchanged += 1,
        }
    }
    assert_eq!(applied, 1, "§3.4: exactly one declaration commits");
    assert_eq!(
        unchanged, 1,
        "§3.4: the loser's retry resolves to the no-op"
    );
    assert_eq!(ontology_version(&store), 1, "one version bump");
    assert_eq!(registry(&store)["counts"]["nodeTypes"], json!(1));

    // update × delete under one precondition token: exactly one wins, and the
    // state is the winner's (no partial write).
    let (wiki, doc) = seeded_wiki(&store, "w1");
    let (_, created) = create_fact_wire(&store, &wiki, &doc, None, "race", "v1", &[(&doc, "n1")]);
    let token = decimal_token(&created);
    let barrier = Barrier::new(2);
    let store_ref = &store;
    let barrier_ref = &barrier;
    let wiki_ref = &wiki;
    let doc_ref = &doc;
    let precondition = Some(token);
    let results = std::thread::scope(|s| {
        let updater = s.spawn(move || {
            barrier_ref.wait();
            store_ref.update_fact_changed(
                wiki_ref,
                "race",
                &UpdateFactRequest {
                    value: "v2".to_string(),
                    citations: vec![(doc_ref.clone(), nid("n1"))],
                    node_id: None,
                },
                &agent_authorship(),
                precondition,
            )
        });
        let deleter = s.spawn(move || {
            barrier_ref.wait();
            store_ref.delete_fact(wiki_ref, "race", precondition)
        });
        [
            updater.join().expect("updater"),
            deleter.join().expect("deleter"),
        ]
    });
    let winners = results.iter().filter(|r| r.is_ok()).count();
    assert_eq!(
        winners, 1,
        "§3.2 report invariant 33: update × delete under one token has exactly one winner"
    );
    match &results[0] {
        Ok(_) => {
            // The update won: the fact carries the new value and still exists.
            let fact = store.get_fact(&wiki, "race").expect("the update won");
            assert_eq!(fact.value, "v2", "no partial write");
        }
        Err(_) => {
            // The delete won: the fact is gone and the key is not resurrected.
            assert!(store.get_fact(&wiki, "race").is_err(), "the delete won");
        }
    }
}
