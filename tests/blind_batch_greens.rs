//! §14.10 — the commit-batched-writes wire surface — BLIND-GREENS set
//! (`tests/blind_batch_greens.rs`).
//!
//! Authored by the **blind_test_writer** from
//! `docs/specs/engine-wire-contract.md` §14.10 (clauses 1–8; the C5 note and the
//! consumer guide), `docs/specs/commit-batched-writes-review.md` §3–§6, §12 and
//! its C4/C4b/C5 records, `docs/specs/er-01-fact-read-surface-review.md` §14 and
//! `docs/specs/er-02-fact-lifecycle-review.md` §9.7 **ALONE**. `src/` and
//! `tests/batched_writes.rs` were NOT read.
//!
//! Each `#[test]` is one conformance cell, named by the clause(s) it cites. A
//! failing assertion is a finding (document/spec drift or an un-hardened
//! regression); it is left red. The suite runs in-process against the lib
//! dispatcher (`wire_handle`, the landed `/batch` arm) except the cells that
//! need the transport: `bb18` spawns the real `gnosis-server` because the `401`
//! is a transport layer the in-process seam does not carry, and `bb23`–`bb25`
//! spawn it because the two fact-read routes are served by the bin's router
//! rather than the lib seam (see `docs/consumer-batch-guide.md` §12 item (h)).
//!
//! **Contract ambiguity, recorded not invented — and now closed.** The
//! empty-`operations` case was left open at first (`bb13` accepted either a
//! 200 no-op or a 400 while asserting that nothing was applied, rather than
//! inventing a minimum). The user pinned **Rule A** on 2026-12-19: an empty
//! `operations` is a **200 no-op** with empty `results`/`commitTokens`, the
//! prior cursor and `valid:true` (`engine-wire-contract.md` §14.10 clause 6,
//! review §12.3). `bb13` now pins that shape instead of hedging.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use gnosis::ontology::OntologyEntity;
use gnosis::relate::{wire_handle, RelateStore, WireResponse};
use gnosis::server::route_bijection;
use gnosis::{
    DocumentId, Edge, EdgeKind, Graph, ListDocumentsFilter, ListFactsFilter, Node, NodeId,
    NodeKind, WikiId,
};

// ---------------------------------------------------------------------------
// Fixtures / plumbing (the landed blind suites' idiom)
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

/// A graph whose content nodes are `names`, framed by doc-head/doc-end edges.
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
    let wiki = store.create_wiki(name).expect("create wiki").wiki_id;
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

fn authorship_json() -> Value {
    json!({"source": "Agent", "authority": "HumanSenior"})
}

fn envelope_value(payload: Value) -> String {
    json!({
        "schemaVersion": gnosis::wire::envelope::CURRENT_SCHEMA_VERSION,
        "idFormat": gnosis::wire::envelope::ID_FORMAT_OPAQUE_STRING_V1,
        "payload": payload,
    })
    .to_string()
}

fn json_of(resp: &WireResponse) -> Value {
    let value: Value = serde_json::from_str(&resp.body)
        .unwrap_or_else(|e| panic!("body must be JSON ({e}): {}", resp.body));
    // A success body is the wire envelope; an op-level/request-level error is
    // served bare (the C5-recorded failure shape).
    match value.get("payload") {
        Some(payload) => payload.clone(),
        None => value,
    }
}

/// A single-write request through the lib dispatcher (the CRUD/fact seams).
fn post(store: &RelateStore, path: &str, method: &str, args: Value) -> (u16, Value) {
    let body = envelope_value(json!({"method": method, "args": args}));
    let resp = wire_handle(store, "POST", path, &body);
    (resp.status, json_of(&resp))
}

fn op(method: &str, args: Value) -> Value {
    json!({"method": method, "args": args})
}

/// A `POST /batch` payload. `atomic` is `Some(true)` (or `None` for absent);
/// the contract admits `true` or absent only.
fn batch_with(
    store: &RelateStore,
    ops: &[Value],
    atomic: Option<bool>,
    dry_run: Option<bool>,
) -> (u16, Value) {
    let mut payload = serde_json::Map::new();
    payload.insert("operations".to_string(), Value::Array(ops.to_vec()));
    if let Some(a) = atomic {
        payload.insert("atomic".to_string(), json!(a));
    }
    if let Some(d) = dry_run {
        payload.insert("dryRun".to_string(), json!(d));
    }
    let body = envelope_value(Value::Object(payload));
    let resp = wire_handle(store, "POST", "/batch", &body);
    (resp.status, json_of(&resp))
}

fn batch(store: &RelateStore, ops: &[Value]) -> (u16, Value) {
    batch_with(store, ops, Some(true), None)
}

fn dry_batch(store: &RelateStore, ops: &[Value]) -> (u16, Value) {
    batch_with(store, ops, Some(true), Some(true))
}

fn keyset(v: &Value) -> BTreeSet<String> {
    v.as_object()
        .unwrap_or_else(|| panic!("not a JSON object: {v}"))
        .keys()
        .cloned()
        .collect()
}

fn keys(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn code(v: &Value) -> String {
    v["error"]["code"]
        .as_str()
        .or_else(|| v["code"].as_str())
        .unwrap_or_else(|| panic!("no error.code in {v}"))
        .to_string()
}

fn message(v: &Value) -> &str {
    v["error"]["message"]
        .as_str()
        .or_else(|| v["message"].as_str())
        .unwrap_or("")
}

fn token_at(body: &Value, i: usize) -> u64 {
    body["commitTokens"][i]
        .as_str()
        .unwrap_or_else(|| panic!("commitTokens[{i}] is not a decimal string: {body}"))
        .parse()
        .expect("a decimal commit token")
}

fn cursor_of(body: &Value) -> u64 {
    body["cursor"]
        .as_str()
        .unwrap_or_else(|| panic!("no decimal-string cursor in {body}"))
        .parse()
        .expect("a decimal cursor")
}

fn doc_total(store: &RelateStore, wiki: &WikiId) -> u64 {
    store
        .list_documents(wiki, &ListDocumentsFilter::default())
        .expect("list_documents")
        .total
}

fn fact_total(store: &RelateStore, wiki: &WikiId) -> u64 {
    store
        .list_facts(wiki, &ListFactsFilter::default())
        .expect("list_facts")
        .total
}

fn doc_revision(store: &RelateStore, id: &DocumentId) -> u64 {
    store
        .get_document(id)
        .expect("get_document")
        .unwrap_or_else(|| panic!("the document {} must exist", id.0))
        .revision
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
    post(store, "/graph/facts", "createFact", args)
}

fn update_fact_args(
    wiki: &WikiId,
    key: &str,
    value: &str,
    citations: &[(&DocumentId, &str)],
    precondition: Option<&str>,
) -> Value {
    let mut args = json!({
        "caller": "shell-1",
        "authorship": authorship_json(),
        "wikiId": wiki.0,
        "factKey": key,
        "value": value,
        "citations": citations
            .iter()
            .map(|(d, n)| json!({"documentId": d.0, "nodeId": n}))
            .collect::<Vec<_>>(),
    });
    if let Some(p) = precondition {
        args["precondition"] = json!(p);
    }
    args
}

fn create_doc_op(wiki: &WikiId, title: &str) -> Value {
    op(
        "createDocument",
        json!({
            "caller": "shell-1",
            "wikiId": wiki.0,
            "body": {"title": title, "tags": [], "author": null},
        }),
    )
}

fn delete_doc_op(doc: &DocumentId) -> Value {
    op(
        "deleteDocument",
        json!({"caller": "shell-1", "documentId": doc.0}),
    )
}

fn update_doc_args(doc: &DocumentId, base_revision: u64, title: &str, nodes: &[&str]) -> Value {
    json!({
        "caller": "shell-1",
        "documentId": doc.0,
        "body": {
            "base_revision": base_revision,
            "graph": serde_json::to_value(graph_with_nodes(doc, nodes)).expect("graph JSON"),
            "title": title,
            "tags": [],
        },
    })
}

fn approval_args(
    wiki: &WikiId,
    key: &str,
    caller: &str,
    reason: Option<&str>,
    replaces: Option<Value>,
) -> Value {
    let mut args = json!({
        "caller": caller,
        "authorship": authorship_json(),
        "wikiId": wiki.0,
        "factKey": key,
    });
    if let Some(r) = reason {
        args["reason"] = json!(r);
    }
    if let Some(r) = replaces {
        args["replaces"] = r;
    }
    args
}

/// The stored fact (the read routes are bin-only; the deep state is the same
/// projection the read serves, minus the additive `attestation` block, which is
/// asserted through the real spawned-server reads in bb23/bb24/bb25).
fn fact_of(store: &RelateStore, wiki: &WikiId, key: &str) -> Option<gnosis::Fact> {
    store.get_fact(wiki, key).ok()
}

fn doc_exists(store: &RelateStore, id: &DocumentId) -> bool {
    store.get_document(id).expect("get_document").is_some()
}

fn assert_nothing_applied(store: &RelateStore, before: u64, what: &str) {
    assert_eq!(
        store.change_cursor().expect("cursor"),
        before,
        "{what}: no journal seq was consumed"
    );
    assert!(
        store.changes_since(before).expect("changes").is_empty(),
        "{what}: no feed row was emitted"
    );
}

// ---------------------------------------------------------------------------
// bb01 — the route and its POST-only registration (§14.10 clause 1, census)
// ---------------------------------------------------------------------------

#[test]
fn bb01_route_is_the_single_post_only_batch_row() {
    let rows = route_bijection();
    let batch_rows: Vec<&str> = rows
        .iter()
        .map(|(row, _)| *row)
        .filter(|row| {
            row.split_once(' ')
                .map(|(_, path)| path == "/batch")
                .unwrap_or(false)
        })
        .collect();
    assert_eq!(
        batch_rows,
        vec!["POST /batch"],
        "§14.10 clause 1: one POST-only row (row 34), no GET/other /batch verb"
    );
    assert_eq!(
        rows.len(),
        47,
        "§14.10 census: the batch row is row 34 (33 ⇒ 34); SHOULD-HAVE U1's six record rows \
         append after it, U2's view row appends at 41, WIKI-COMPILATION-SETTINGS appends \
         rows 42–44, WIKI-EXPORT appends row 45, WIKI-IMPORT appends row 46 and \
         ONTOLOGY-WIKI-SCOPED appends row 47"
    );
    let paths: BTreeSet<&str> = rows
        .iter()
        .map(|(row, _)| row.split_once(' ').map(|(_, p)| p).unwrap_or(row))
        .collect();
    assert_eq!(
        paths.len(),
        40,
        "§14.10 census: 47 rows over 40 distinct paths"
    );
}

// ---------------------------------------------------------------------------
// bb02 — the allowlist admits the seven non-approval methods; results align
// (§14.10 clauses 2/3/4)
// ---------------------------------------------------------------------------

#[test]
fn bb02_allowlist_admits_the_seven_non_approval_methods_with_aligned_results() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let victim = seeded_doc(&store, &wiki, "victim", &["v1"]);
    store
        .declare_ontology_type(OntologyEntity::Node, "Widget")
        .expect("declare the instance type");
    let vrev = doc_revision(&store, &victim);
    let before = store.change_cursor().expect("cursor");

    let ops = vec![
        create_doc_op(&wiki, "fresh"),
        op(
            "createFact",
            json!({
                "caller": "shell-1", "authorship": authorship_json(),
                "wikiId": wiki.0, "documentId": home.0, "factKey": "k",
                "value": "v",
                "citations": [{"documentId": home.0, "nodeId": "n1"}],
            }),
        ),
        op(
            "updateFact",
            update_fact_args(&wiki, "k", "v2", &[(&home, "n2")], None),
        ),
        op(
            "assignOntologyInstance",
            json!({
                "caller": "blind", "entity": "node", "type": "Widget",
                "documentId": home.0, "nodeId": "n1",
                "properties": {},
            }),
        ),
        op(
            "deleteFact",
            json!({"caller": "shell-1", "wikiId": wiki.0, "factKey": "k"}),
        ),
        op(
            "updateDocument",
            update_doc_args(&victim, vrev, "victim", &["w1"]),
        ),
        delete_doc_op(&victim),
    ];

    let (status, body) = batch(&store, &ops);
    assert_eq!(
        status, 200,
        "§14.10 clause 2: the seven methods are allowed: {body}"
    );

    let results = body["results"].as_array().expect("results is an array");
    assert_eq!(
        results.len(),
        ops.len(),
        "§14.10 clause 3: results[i] is aligned to operations[i]"
    );
    assert_eq!(
        body["commitTokens"].as_array().map(Vec::len),
        Some(ops.len()),
        "§14.10 clause 4: one token per operation"
    );
    assert_eq!(body["valid"], json!(true), "a committed batch is valid");
    assert!(
        body.get("applied").is_none(),
        "§14.10: the success body carries no `applied` key"
    );

    // The result is the corresponding single-write body (§14.10 clause 3).
    assert!(
        results[0]["document_id"].is_string(),
        "createDocument ⇒ a document body: {}",
        results[0]
    );
    assert_eq!(
        results[1]["fact_key"],
        json!("k"),
        "createFact ⇒ the E1 view"
    );
    assert_eq!(results[1]["value"], json!("v"));
    assert_eq!(results[2]["value"], json!("v2"), "updateFact ⇒ the E1 view");
    assert_eq!(
        results[3]["type"],
        json!("Widget"),
        "assignOntologyInstance ⇒ the instance body"
    );
    assert!(results[3]["properties"].is_object());
    assert_eq!(
        results[4]["value"],
        json!("v2"),
        "deleteFact ⇒ the retired E1 view"
    );
    assert_eq!(
        results[5]["document_id"],
        json!(victim.0),
        "updateDocument ⇒ a document body"
    );
    assert_eq!(results[6], Value::Null, "deleteDocument ⇒ null");

    // The row-less assign is the only zero token; the others are the batch rows.
    assert_eq!(
        body["commitTokens"][3],
        json!("0"),
        "§14.10 clause 4: a row-less op's token is \"0\""
    );
    assert!(token_at(&body, 0) > before);
    assert_eq!(
        token_at(&body, 2),
        token_at(&body, 0) + 2,
        "the createFact row then the updateFact row follow the createDocument row"
    );

    // Effects are visible.
    assert!(
        fact_of(&store, &wiki, "k").is_none(),
        "the fact was deleted"
    );
    assert!(!doc_exists(&store, &victim), "the victim document is gone");
}

// ---------------------------------------------------------------------------
// bb03 — the allowlist refuses every non-allowlisted op name at its index
// (§14.10 clauses 1/2; C5 §8's pinned invalid_envelope)
// ---------------------------------------------------------------------------

#[test]
fn bb03_forbidden_methods_are_refused_at_their_index() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let before = store.change_cursor().expect("cursor");

    let forbidden: Vec<(&str, Value)> = vec![
        (
            "publishDocument (a single-write mutator)",
            json!({"caller": "shell-1", "documentId": home.0}),
        ),
        ("getDocument (a read)", json!({"documentId": home.0})),
        (
            "createWiki (a wiki op)",
            json!({"caller": "shell-1", "name": "w2"}),
        ),
        (
            "declareOntologyType (an ontology declaration)",
            json!({"caller": "shell-1", "entity": "node", "name": "X"}),
        ),
        (
            "migrateOntology (an ontology migration)",
            json!({"caller": "shell-1", "migrations": []}),
        ),
        (
            "revokeApproval (no revocation op exists)",
            json!({"caller": "shell-1", "wikiId": wiki.0, "factKey": "k"}),
        ),
        (
            "listDocuments (a read)",
            json!({"wikiId": wiki.0, "body": {}}),
        ),
    ];

    for (name, args) in forbidden {
        let (status, body) = batch(&store, &[op(name.split_once(' ').unwrap().0, args)]);
        assert_eq!(
            status, 400,
            "§14.10 clause 1: `{name}` is refused 400 at its op index: {body}"
        );
        assert_eq!(
            body["failedOp"],
            json!(0),
            "the refusal names index 0: {body}"
        );
        assert_eq!(body["applied"], json!(false));
        assert_eq!(
            code(&body),
            "invalid_envelope",
            "C5 §8: an unknown/disallowed method is 400 invalid_envelope: {name}"
        );
        assert_nothing_applied(&store, before, name);
    }
}

// ---------------------------------------------------------------------------
// bb04 — the success body's exact shape (§14.10 clause 1/4)
// ---------------------------------------------------------------------------

#[test]
fn bb04_success_body_is_results_tokens_cursor_valid() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let ops = vec![
        create_doc_op(&wiki, "a"),
        op(
            "createFact",
            json!({
                "caller": "shell-1", "authorship": authorship_json(),
                "wikiId": wiki.0, "documentId": home.0, "factKey": "k",
                "value": "v",
                "citations": [{"documentId": home.0, "nodeId": "n1"}],
            }),
        ),
        op(
            "updateFact",
            update_fact_args(&wiki, "k", "v2", &[(&home, "n2")], None),
        ),
    ];
    let (status, body) = batch(&store, &ops);
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        keyset(&body),
        keys(&["results", "commitTokens", "cursor", "valid"]),
        "§14.10: the success body's exact key set"
    );
    assert_eq!(body["results"].as_array().map(Vec::len), Some(3));
    assert_eq!(body["commitTokens"].as_array().map(Vec::len), Some(3));
    assert_eq!(
        cursor_of(&body),
        token_at(&body, 2),
        "§14.10 clause 4: cursor is the last row's seq"
    );
    assert_eq!(
        store.change_cursor().expect("cursor"),
        cursor_of(&body),
        "cursor == the feed's high-water mark"
    );
}

// ---------------------------------------------------------------------------
// bb05 — an in-envelope but invalid op: failedOp + code, nothing applied
// (§14.10 clause 5)
// ---------------------------------------------------------------------------

#[test]
fn bb05_invalid_op_names_its_index_in_the_failure_shape() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let before = store.change_cursor().expect("cursor");
    let docs_before = doc_total(&store, &wiki);

    let ops = vec![
        create_doc_op(&wiki, "would-be"),
        op(
            "createFact",
            json!({
                "caller": "shell-1", "authorship": authorship_json(),
                "wikiId": wiki.0, "documentId": home.0, "factKey": "ok",
                "value": "v",
                "citations": [{"documentId": home.0, "nodeId": "n1"}],
            }),
        ),
        // In-envelope, structurally invalid: the citation target does not exist.
        op(
            "createFact",
            json!({
                "caller": "shell-1", "authorship": authorship_json(),
                "wikiId": wiki.0, "documentId": home.0, "factKey": "bad",
                "value": "v",
                "citations": [{"documentId": "no-such-doc", "nodeId": "n1"}],
            }),
        ),
    ];
    let (status, body) = batch(&store, &ops);
    assert_eq!(status, 400, "an unresolved citation is 400: {body}");
    assert_eq!(
        keyset(&body),
        keys(&["failedOp", "error", "applied"]),
        "§14.10: the failure body's exact key set"
    );
    assert_eq!(body["failedOp"], json!(2), "the failing op's index");
    assert_eq!(
        keyset(&body["error"]),
        keys(&["code", "message"]),
        "the error object's exact key set"
    );
    assert_eq!(code(&body), "validation_error");
    assert_eq!(body["applied"], json!(false));
    assert!(
        body.get("commitTokens").is_none() && body.get("cursor").is_none(),
        "§14.10: a refusal carries no token"
    );
    assert_nothing_applied(&store, before, "the failed batch");
    assert_eq!(
        doc_total(&store, &wiki),
        docs_before,
        "op 0's create rolled back"
    );
    assert_eq!(fact_total(&store, &wiki), 0, "op 1's fact rolled back");
}

// ---------------------------------------------------------------------------
// bb06 — the 100-operation bound (§14.10 clause 6)
// ---------------------------------------------------------------------------

#[test]
fn bb06_more_than_100_operations_is_a_request_level_validation_error() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, _home) = seeded_wiki(&store, "w");
    let before = store.change_cursor().expect("cursor");
    let ops: Vec<Value> = (0..101)
        .map(|i| create_doc_op(&wiki, &format!("op-{i}")))
        .collect();
    let (status, body) = batch(&store, &ops);
    assert_eq!(status, 400, "101 ops is beyond the bound: {body}");
    assert_eq!(code(&body), "validation_error");
    let msg = message(&body);
    assert!(
        msg.contains("100") && msg.contains("101"),
        "§14.10 clause 6: the message names the limit and the measured size: {msg}"
    );
    assert_nothing_applied(&store, before, "the over-count batch");
    assert_eq!(doc_total(&store, &wiki), 1, "no document was created");
}

// ---------------------------------------------------------------------------
// bb07 — the 1 MiB body bound (§14.10 clause 6)
// ---------------------------------------------------------------------------

#[test]
fn bb07_more_than_one_mib_of_body_is_a_request_level_validation_error() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let before = store.change_cursor().expect("cursor");
    let huge = "x".repeat(1_100_000);
    let ops = vec![op(
        "deleteDocument",
        json!({"caller": "shell-1", "documentId": huge}),
    )];
    let body_len = envelope_value(json!({
        "operations": ops,
        "atomic": true,
    }))
    .len();
    let (status, body) = batch(&store, &ops);
    assert_eq!(status, 400, "a >1 MiB body is beyond the bound: {body}");
    assert_eq!(code(&body), "validation_error");
    let msg = message(&body);
    let names_limit = msg.contains("1048576") || msg.to_ascii_lowercase().contains("1 mib");
    assert!(
        names_limit && msg.contains(&body_len.to_string()),
        "§14.10 clause 6: the message names the 1 MiB limit and the measured {body_len}-byte size: {msg}"
    );
    assert_nothing_applied(&store, before, "the over-byte batch");
    assert_eq!(
        doc_total(&store, &wiki),
        1,
        "nothing was deleted or created"
    );
    assert!(doc_exists(&store, &home), "the home document survives");
}

// ---------------------------------------------------------------------------
// bb08 — per-op tokens: token == row seq; the row-less op is "0"
// (§14.10 clause 4; review §12.1)
// ---------------------------------------------------------------------------

#[test]
fn bb08_tokens_are_the_op_rows_and_a_row_less_op_is_zero() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    store
        .declare_ontology_type(OntologyEntity::Node, "Widget")
        .expect("declare type");
    let before = store.change_cursor().expect("cursor");

    let ops = vec![
        create_doc_op(&wiki, "a"),
        op(
            "assignOntologyInstance",
            json!({
                "caller": "blind", "entity": "node", "type": "Widget",
                "documentId": home.0, "nodeId": "n1", "properties": {},
            }),
        ),
        op(
            "createFact",
            json!({
                "caller": "shell-1", "authorship": authorship_json(),
                "wikiId": wiki.0, "documentId": home.0, "factKey": "k",
                "value": "v",
                "citations": [{"documentId": home.0, "nodeId": "n1"}],
            }),
        ),
    ];
    let (status, body) = batch(&store, &ops);
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["commitTokens"][1],
        json!("0"),
        "§12.1: no feed row ⇒ \"0\""
    );
    assert_eq!(token_at(&body, 0), before + 1);
    assert_eq!(token_at(&body, 2), before + 2, "no row for the assign");
    assert_eq!(
        cursor_of(&body),
        before + 2,
        "the cursor is the last written row"
    );
    assert_eq!(store.change_cursor().expect("cursor"), before + 2);

    let rows = store.changes_since(before).expect("changes");
    assert_eq!(
        rows.len(),
        2,
        "two rows for three ops (the assign is row-less)"
    );
    assert_eq!(rows[0].seq, before + 1);
    assert_eq!(rows[0].kind, "create_document");
    assert_eq!(rows[1].seq, before + 2);
    assert_eq!(rows[1].kind, "create_fact");
}

// ---------------------------------------------------------------------------
// bb09 — a batch of only row-less ops leaves the cursor at the prior value
// (§14.10 clause 4; review §12.1 "row-less operations")
// ---------------------------------------------------------------------------

#[test]
fn bb09_only_row_less_ops_leave_the_cursor_at_the_prior_value() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (_wiki, home) = seeded_wiki(&store, "w");
    store
        .declare_ontology_type(OntologyEntity::Node, "Widget")
        .expect("declare type");
    let before = store.change_cursor().expect("cursor");
    let assign = |node: &str| {
        op(
            "assignOntologyInstance",
            json!({
                "caller": "blind", "entity": "node", "type": "Widget",
                "documentId": home.0, "nodeId": node, "properties": {},
            }),
        )
    };
    let (status, body) = batch(&store, &[assign("n1"), assign("n2")]);
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["commitTokens"], json!(["0", "0"]));
    assert_eq!(
        cursor_of(&body),
        before,
        "§14.10 clause 4: a batch that wrote no row leaves the cursor at the prior value"
    );
    assert_eq!(store.change_cursor().expect("cursor"), before);
    assert!(
        store.changes_since(before).expect("changes").is_empty(),
        "no feed row"
    );
}

// ---------------------------------------------------------------------------
// bb10 — dryRun: nothing applied, no tokens, no cursor, a real preview
// (§14.10 clause 6; C4b/L7)
// ---------------------------------------------------------------------------

#[test]
fn bb10_dry_run_applies_nothing_and_returns_no_token_or_cursor() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let victim = seeded_doc(&store, &wiki, "victim", &["v1"]);
    let vrev = doc_revision(&store, &victim);
    let (s, created) = create_fact_wire(&store, &wiki, &home, None, "k", "v1", &[(&home, "n1")]);
    assert_eq!(s, 200, "{created}");
    let before = store.change_cursor().expect("cursor");
    let docs_before = doc_total(&store, &wiki);

    let ops = vec![
        op(
            "updateFact",
            update_fact_args(&wiki, "k", "v2", &[(&home, "n2")], None),
        ),
        op(
            "updateDocument",
            update_doc_args(&victim, vrev, "changed", &["w1"]),
        ),
        create_doc_op(&wiki, "preview-only"),
    ];
    let (status, body) = dry_batch(&store, &ops);
    assert_eq!(
        status, 200,
        "§14.10 clause 6: the dry run answers 200: {body}"
    );
    assert_eq!(
        keyset(&body),
        keys(&["valid", "results"]),
        "the dry-run body carries no commitTokens/cursor"
    );
    assert_eq!(body["valid"], json!(true));
    let results = body["results"].as_array().expect("results");
    assert_eq!(results.len(), 3);
    assert_eq!(
        results[0]["value"],
        json!("v2"),
        "the preview shows the would-be update"
    );
    assert_eq!(results[1]["title"], json!("changed"));
    let preview_id = DocumentId(
        results[2]["document_id"]
            .as_str()
            .expect("a preview document id")
            .to_string(),
    );

    // Nothing applied.
    let read = fact_of(&store, &wiki, "k").expect("the real fact exists");
    assert_eq!(read.value, "v1", "the real fact still holds v1");
    let doc = store
        .get_document(&victim)
        .expect("get_document")
        .expect("the victim document exists");
    assert_eq!(doc.title, "victim", "the real document is unmoved");
    assert_eq!(doc.revision, vrev);
    assert!(
        !doc_exists(&store, &preview_id),
        "a preview createDocument id does not exist afterwards"
    );
    assert_eq!(doc_total(&store, &wiki), docs_before);
    assert_nothing_applied(&store, before, "the dry run");
}

// ---------------------------------------------------------------------------
// bb11 — the preview body equals the committed body (C4b/L8)
// ---------------------------------------------------------------------------

/// The engine clock (`updated_at`/`created_at`/`at`) is not part of the
/// preview-equals-commit claim: it is a live timestamp, not an op effect.
fn strip_clocks(v: &Value) -> Value {
    match v {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(k, _)| !matches!(k.as_str(), "updated_at" | "created_at" | "at"))
                .map(|(k, v)| (k.clone(), strip_clocks(v)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(strip_clocks).collect()),
        other => other.clone(),
    }
}

#[test]
fn bb11_the_preview_body_equals_the_committed_body() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let victim = seeded_doc(&store, &wiki, "victim", &["v1"]);
    let vrev = doc_revision(&store, &victim);
    let (s, created) = create_fact_wire(&store, &wiki, &home, None, "k", "v1", &[(&home, "n1")]);
    assert_eq!(s, 200, "{created}");

    let ops = vec![
        op(
            "updateFact",
            update_fact_args(&wiki, "k", "v2", &[(&home, "n2")], None),
        ),
        op(
            "updateDocument",
            update_doc_args(&victim, vrev, "changed", &["w1"]),
        ),
    ];
    let (ds, preview) = dry_batch(&store, &ops);
    let (rs, committed) = batch(&store, &ops);
    assert_eq!(ds, 200, "{preview}");
    assert_eq!(rs, 200, "{committed}");
    assert_eq!(
        strip_clocks(&preview["results"]),
        strip_clocks(&committed["results"]),
        "C4b/L8: the preview body equals the committed body"
    );
    // The real op did land (otherwise equality would be vacuous).
    assert_eq!(
        fact_of(&store, &wiki, "k").expect("fact exists").value,
        "v2"
    );
    assert_eq!(
        store
            .get_document(&victim)
            .expect("get_document")
            .expect("document exists")
            .title,
        "changed"
    );
}

// ---------------------------------------------------------------------------
// bb12 — rollback: nothing applied, no journal consumption, the next token
// is the very next seq (§14.10 clause 5; review §3 item 5)
// ---------------------------------------------------------------------------

#[test]
fn bb12_rollback_applies_nothing_and_consumes_no_journal_seq() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let before = store.change_cursor().expect("cursor");
    let docs_before = doc_total(&store, &wiki);

    let ops = vec![
        create_doc_op(&wiki, "a"),
        create_doc_op(&wiki, "b"),
        op(
            "createFact",
            json!({
                "caller": "shell-1", "authorship": authorship_json(),
                "wikiId": wiki.0, "documentId": home.0, "factKey": "bad",
                "value": "v",
                "citations": [{"documentId": "missing", "nodeId": "n1"}],
            }),
        ),
    ];
    let (status, body) = batch(&store, &ops);
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["failedOp"], json!(2));
    assert_eq!(body["applied"], json!(false));
    assert_nothing_applied(&store, before, "the rollback");
    assert_eq!(doc_total(&store, &wiki), docs_before);

    // The engine's next-issued token is exactly the one the failed batch would
    // have used: no seq was burned.
    let (s, next) = batch(&store, &[create_doc_op(&wiki, "after")]);
    assert_eq!(s, 200, "{next}");
    assert_eq!(
        token_at(&next, 0),
        before + 1,
        "the failed batch consumed no seq"
    );
    assert_eq!(cursor_of(&next), before + 1);
}

// ---------------------------------------------------------------------------
// bb13 — the empty `operations` array: the pinned no-op (Rule A, user decision
// 2026-12-19; §14.10 clause 6, review §12.3). Earlier the contract stated no
// minimum and this cell accepted either a 200 no-op or a 400; the shape is now
// decided, so the cell pins it rather than hedging.
// ---------------------------------------------------------------------------

#[test]
fn bb13_empty_operations_is_the_pinned_no_op() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, _home) = seeded_wiki(&store, "w");
    let before = store.change_cursor().expect("cursor");
    let docs_before = doc_total(&store, &wiki);

    let (status, body) = batch(&store, &[]);
    // Rule A (pinned 2026-12-19): `[]` is a 200 no-op, not a refusal.
    assert_eq!(
        status, 200,
        "an empty `operations` is the pinned 200 no-op: {body}"
    );
    assert_eq!(body["results"], json!([]), "the no-op has no results");
    assert_eq!(body["commitTokens"], json!([]), "the no-op has no tokens");
    assert_eq!(body["valid"], json!(true));
    assert_eq!(
        body["cursor"]
            .as_str()
            .expect("§14.10 clause 4: a success body carries the cursor")
            .parse::<u64>()
            .expect("a decimal cursor"),
        before,
        "a batch that wrote no row leaves the prior cursor"
    );
    assert_nothing_applied(&store, before, "the empty batch");
    assert_eq!(doc_total(&store, &wiki), docs_before);
}

// ---------------------------------------------------------------------------
// bb14 — the feed frames a multi-op batch in op order; cursor = last seq
// (§14.10 clause 4; review §5)
// ---------------------------------------------------------------------------

#[test]
fn bb14_the_feed_frames_the_batch_in_op_order_and_the_cursor_is_the_last_row() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let victim = seeded_doc(&store, &wiki, "victim", &["v1"]);
    let vrev = doc_revision(&store, &victim);
    let before = store.change_cursor().expect("cursor");

    let ops = vec![
        op(
            "updateDocument",
            update_doc_args(&victim, vrev, "victim", &["w1"]),
        ),
        op(
            "createFact",
            json!({
                "caller": "shell-1", "authorship": authorship_json(),
                "wikiId": wiki.0, "documentId": home.0, "factKey": "k",
                "value": "v",
                "citations": [{"documentId": home.0, "nodeId": "n1"}],
            }),
        ),
        op(
            "updateFact",
            update_fact_args(&wiki, "k", "v2", &[(&home, "n2")], None),
        ),
    ];
    let (status, body) = batch(&store, &ops);
    assert_eq!(status, 200, "{body}");
    assert_eq!(cursor_of(&body), store.change_cursor().expect("cursor"));

    let rows = store.changes_since(before).expect("changes");
    assert_eq!(rows.len(), 3, "one row per op, in op order");
    let kinds: Vec<&str> = rows.iter().map(|r| r.kind.as_str()).collect();
    assert_eq!(kinds, vec!["update_document", "create_fact", "update_fact"]);
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(
            row.seq,
            before + 1 + i as u64,
            "the batch's rows are contiguous from the prior cursor"
        );
        assert_eq!(
            token_at(&body, i),
            row.seq,
            "§14.10 clause 4: token == row seq"
        );
    }
    assert_eq!(
        cursor_of(&body),
        rows[2].seq,
        "cursor == the last row's seq"
    );
    assert!(
        store
            .changes_since(rows[2].seq)
            .expect("changes")
            .is_empty(),
        "no row after the cursor"
    );
}

// ---------------------------------------------------------------------------
// bb15 — preconditions are compared against the pre-batch token (C4b/M1)
// (§14.10 clause 5)
// ---------------------------------------------------------------------------

#[test]
fn bb15_preconditions_compare_against_the_pre_batch_last_seq() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let (s, created) = create_fact_wire(&store, &wiki, &home, None, "k", "v0", &[(&home, "n1")]);
    assert_eq!(s, 200, "{created}");
    let t1 = created["commitToken"]
        .as_str()
        .expect("a token")
        .to_string();

    // Both ops present the same PRE-BATCH token. The first op's update_fact row
    // moves the fact's stored last_seq, but the second op still compares to the
    // snapshot taken before op 0 (C4b/M1) ⇒ both succeed.
    let ops = vec![
        op(
            "updateFact",
            update_fact_args(&wiki, "k", "v2", &[(&home, "n1")], Some(&t1)),
        ),
        op(
            "updateFact",
            update_fact_args(&wiki, "k", "v3", &[(&home, "n2")], Some(&t1)),
        ),
    ];
    let (status, body) = batch(&store, &ops);
    assert_eq!(
        status, 200,
        "§14.10 clause 5 / C4b M1: a prior op in the batch cannot move the value a caller presented: {body}"
    );
    assert!(token_at(&body, 1) > token_at(&body, 0));
    assert_eq!(
        fact_of(&store, &wiki, "k").expect("the fact exists").value,
        "v3",
        "the last op's value wins"
    );
}

// ---------------------------------------------------------------------------
// bb16 — a stale precondition is 409 at its op, nothing applied
// (§14.10 clause 5; review §5)
// ---------------------------------------------------------------------------

#[test]
fn bb16_a_stale_precondition_is_409_at_its_op_with_nothing_applied() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let (s, created) = create_fact_wire(&store, &wiki, &home, None, "k", "v0", &[(&home, "n1")]);
    assert_eq!(s, 200, "{created}");
    let before = store.change_cursor().expect("cursor");
    let docs_before = doc_total(&store, &wiki);

    let ops = vec![
        create_doc_op(&wiki, "would-be"),
        op(
            "updateFact",
            update_fact_args(&wiki, "k", "v2", &[(&home, "n1")], Some("999999")),
        ),
    ];
    let (status, body) = batch(&store, &ops);
    assert_eq!(status, 409, "a stale precondition is 409 conflict: {body}");
    assert_eq!(code(&body), "conflict");
    assert_eq!(body["failedOp"], json!(1));
    assert_eq!(body["applied"], json!(false));
    assert_nothing_applied(&store, before, "the stale-precondition batch");
    assert_eq!(doc_total(&store, &wiki), docs_before);
    assert_eq!(
        fact_of(&store, &wiki, "k").expect("the fact exists").value,
        "v0",
        "the fact is unmoved"
    );
}

// ---------------------------------------------------------------------------
// bb17 — a precondition naming a fact created in the same batch is a conflict
// (C4b/M1; §14.10 clause 5)
// ---------------------------------------------------------------------------

#[test]
fn bb17_a_precondition_on_a_fact_created_in_the_batch_is_a_conflict() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let before = store.change_cursor().expect("cursor");

    let ops = vec![
        op(
            "createFact",
            json!({
                "caller": "shell-1", "authorship": authorship_json(),
                "wikiId": wiki.0, "documentId": home.0, "factKey": "new",
                "value": "v",
                "citations": [{"documentId": home.0, "nodeId": "n1"}],
            }),
        ),
        op(
            "updateFact",
            update_fact_args(&wiki, "new", "v2", &[(&home, "n1")], Some("1")),
        ),
    ];
    let (status, body) = batch(&store, &ops);
    assert_eq!(
        status, 409,
        "C4b/M1: a fact created earlier in the batch has no pre-batch last_seq ⇒ conflict: {body}"
    );
    assert_eq!(code(&body), "conflict");
    assert_eq!(body["failedOp"], json!(1));
    assert_eq!(body["applied"], json!(false));
    assert_nothing_applied(&store, before, "the in-batch-precondition batch");
    assert!(
        fact_of(&store, &wiki, "new").is_none(),
        "the create rolled back"
    );
}

// ---------------------------------------------------------------------------
// bb18 — the transport boundary: a token-less/wrong-token batch is 401 and
// consumes nothing (§14.10 clause 7; §14.5)
// ---------------------------------------------------------------------------

struct Live {
    child: Option<std::process::Child>,
    dir: tempfile::TempDir,
    path: String,
    port: u16,
    token: String,
}

impl Live {
    /// Seed the durable store and hand back whatever the seed closure returns
    /// (the engine-assigned wiki id, for the cells that must name it).
    fn seeded_with<T>(seed: impl FnOnce(&RelateStore) -> T) -> (Live, T) {
        let dir = tempfile::tempdir().expect("temp store dir");
        let path = dir.path().to_str().expect("utf-8 path").to_string();
        let value = {
            let store = RelateStore::open_path(&path, 4).expect("seed the durable store");
            seed(&store)
        };
        (Self::spawn(dir, path), value)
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
                let (status, _) = live.request("GET", "/engine/status", None, Some(&live.token));
                assert_eq!(status, 200, "the status route answers once ready");
                return live;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        panic!("gnosis-server did not become ready on port {port}");
    }

    fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<&str>,
        token: Option<&str>,
    ) -> (u16, Value) {
        use std::io::{Read, Write};
        let mut stream =
            std::net::TcpStream::connect(("127.0.0.1", self.port)).expect("connect to the server");
        let body = body.unwrap_or("");
        let auth = match token {
            Some(t) => format!("Authorization: Bearer {t}\r\n"),
            None => String::new(),
        };
        let request = format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n{auth}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            self.port,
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
            let value: Value = serde_json::from_str(&payload)
                .unwrap_or_else(|e| panic!("the body must be JSON ({e}): {payload}"));
            match value.get("payload") {
                Some(payload) => payload.clone(),
                None => value,
            }
        };
        (status, value)
    }

    fn batch(&self, ops: &[Value], token: Option<&str>) -> (u16, Value) {
        let body = envelope_value(json!({"operations": ops, "atomic": true}));
        self.request("POST", "/batch", Some(&body), token)
    }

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

#[test]
fn bb18_auth_refusals_are_401_and_consume_nothing() {
    let (live, wiki) =
        Live::seeded_with(|store| store.create_wiki("w").expect("seed wiki").wiki_id);
    let ops = vec![create_doc_op(&wiki, "one")];

    let (s1, first) = live.batch(&ops, Some(&live.token));
    assert_eq!(s1, 200, "a token-bearing batch commits: {first}");
    let c1 = cursor_of(&first);

    // §14.10 clause 7 / §14.5: the closed 401, no §11 row, no frame.
    let (s2, missing) = live.batch(&ops, None);
    assert_eq!(s2, 401, "a token-less batch is refused: {missing}");
    assert_eq!(missing["code"], json!("unauthenticated"));
    assert!(
        missing.get("commitTokens").is_none() && missing.get("cursor").is_none(),
        "the 401 carries no token: {missing}"
    );
    let (s3, wrong) = live.batch(&ops, Some("not-the-token"));
    assert_eq!(s3, 401, "a wrong token is refused: {wrong}");
    assert_eq!(wrong["code"], json!("unauthenticated"));

    // The refusals consumed nothing: the next commit's token is the very next
    // seq and the feed has exactly the two committed rows.
    let (s4, second) = live.batch(&ops, Some(&live.token));
    assert_eq!(s4, 200, "{second}");
    assert_eq!(
        token_at(&second, 0),
        c1 + 1,
        "the two 401s consumed no journal seq"
    );
    assert_eq!(cursor_of(&second), c1 + 1);

    let (store, _dir) = live.into_store();
    assert_eq!(store.change_cursor().expect("cursor"), c1 + 1);
    assert_eq!(
        store.changes_since(c1).expect("changes").len(),
        1,
        "only the second committed batch appended a row"
    );
}

// ---------------------------------------------------------------------------
// bb19 — envelope refusals: atomic:false, non-boolean dryRun, and a broken op
// object at its index (§14.10 clause 1)
// ---------------------------------------------------------------------------

#[test]
fn bb19_envelope_refusals_are_at_the_op_index_or_the_request_level() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, _home) = seeded_wiki(&store, "w");
    let before = store.change_cursor().expect("cursor");
    let docs_before = doc_total(&store, &wiki);

    // `atomic:false` is a request-level 400 validation_error (no non-atomic mode).
    let (s, body) = batch_with(&store, &[create_doc_op(&wiki, "a")], Some(false), None);
    assert_eq!(s, 400, "§14.10 clause 1: atomic:false is refused: {body}");
    assert_eq!(code(&body), "validation_error");
    assert_nothing_applied(&store, before, "atomic:false");

    // A non-boolean dryRun is 400 invalid_envelope.
    let (s, body) = batch_with(&store, &[create_doc_op(&wiki, "a")], Some(true), None);
    assert_eq!(s, 200, "a control batch commits: {body}");
    let before2 = store.change_cursor().expect("cursor");
    let body2 = envelope_value(json!({
        "operations": [create_doc_op(&wiki, "b")],
        "atomic": true,
        "dryRun": "yes",
    }));
    let resp = wire_handle(&store, "POST", "/batch", &body2);
    assert_eq!(resp.status, 400, "§14.10 clause 1: dryRun is a boolean");
    let body2: Value = json_of(&resp);
    assert_eq!(code(&body2), "invalid_envelope");
    assert_nothing_applied(&store, before2, "non-boolean dryRun");

    // A broken op object is 400 at that op's index.
    let broken: Vec<(&str, Value)> = vec![
        ("missing method", json!({"args": {}})),
        ("missing args", json!({"method": "createDocument"})),
        ("non-object op", json!(7)),
    ];
    for (what, bad) in broken {
        let (s, body) = batch_with(&store, &[create_doc_op(&wiki, "ok"), bad], Some(true), None);
        assert_eq!(s, 400, "§14.10 clause 1: {what} is refused: {body}");
        assert_eq!(body["failedOp"], json!(1), "{what}: the op's index");
        assert_eq!(body["applied"], json!(false));
        assert_nothing_applied(&store, before2, what);
    }

    // A missing `operations` array is a request-level 400.
    let resp = wire_handle(
        &store,
        "POST",
        "/batch",
        &envelope_value(json!({"atomic": true})),
    );
    assert_eq!(resp.status, 400, "§14.10 clause 1: operations is required");
    assert_eq!(
        doc_total(&store, &wiki),
        docs_before + 1,
        "only the control batch's document exists"
    );
}

// ---------------------------------------------------------------------------
// bb20 — an approval of a still-live (or not-cited) coordinate is refused
// (§14.10 clause 8; review §3 item 4)
// ---------------------------------------------------------------------------

#[test]
fn bb20_approval_of_a_live_or_unlisted_coordinate_is_refused() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let (s, created) = create_fact_wire(&store, &wiki, &home, None, "k", "v", &[(&home, "n1")]);
    assert_eq!(s, 200, "{created}");
    let before = store.change_cursor().expect("cursor");
    let docs_before = doc_total(&store, &wiki);

    let forms: Vec<(&str, Option<Value>)> = vec![
        ("default (absent replaces) names the live home", None),
        ("replaces:\"home\"", Some(json!("home"))),
        ("replaces:null", Some(Value::Null)),
        (
            "a still-resolving named citation",
            Some(json!({"citation": {"documentId": home.0, "nodeId": "n1"}})),
        ),
        (
            "a pair that is not one of the fact's citations",
            Some(json!({"citation": {"documentId": home.0, "nodeId": "n2"}})),
        ),
    ];
    for (what, replaces) in forms {
        let args = approval_args(&wiki, "k", "operator:alice", Some("because"), replaces);
        let (s, body) = batch(&store, &[op("approveFact", args)]);
        assert_eq!(
            s, 400,
            "§14.10 clause 8: {what} is refused (a fiat attestation is for an invalidated coordinate): {body}"
        );
        assert_eq!(code(&body), "validation_error", "{what}: {body}");
        assert_eq!(body["applied"], json!(false));
        assert_nothing_applied(&store, before, what);
        assert_eq!(
            fact_of(&store, &wiki, "k")
                .expect("the fact exists")
                .document_id,
            home,
            "{what}: the fact's coordinate is unmoved"
        );
    }
    assert_eq!(
        doc_total(&store, &wiki),
        docs_before,
        "no attestation document was materialized"
    );
}

// ---------------------------------------------------------------------------
// bb21 — a blank or missing reason is refused; the batch rolls back
// (§14.10 clause 8)
// ---------------------------------------------------------------------------

#[test]
fn bb21_a_blank_or_missing_reason_is_refused_and_nothing_is_applied() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let (s, created) = create_fact_wire(&store, &wiki, &home, None, "k", "v", &[(&home, "n1")]);
    assert_eq!(s, 200, "{created}");
    let before = store.change_cursor().expect("cursor");

    // Blank: the clause pins 400 validation_error.
    let ops = vec![
        delete_doc_op(&home),
        op(
            "approveFact",
            approval_args(&wiki, "k", "operator:alice", Some(""), None),
        ),
    ];
    let (s, body) = batch(&store, &ops);
    assert_eq!(s, 400, "a blank reason is refused: {body}");
    assert_eq!(code(&body), "validation_error");
    assert_eq!(body["failedOp"], json!(1));
    assert_eq!(body["applied"], json!(false));
    assert_nothing_applied(&store, before, "the blank-reason batch");
    assert!(doc_exists(&store, &home), "the deleteDocument rolled back");

    // Missing: the clause only fixes the 400; the exact code is envelope-vs-value
    // (the reason is a required arg AND must be non-empty), so assert the 400.
    let ops = vec![
        delete_doc_op(&home),
        op(
            "approveFact",
            approval_args(&wiki, "k", "operator:alice", None, None),
        ),
    ];
    let (s, body) = batch(&store, &ops);
    assert_eq!(s, 400, "a missing reason is refused: {body}");
    assert!(
        matches!(
            body["error"]["code"].as_str(),
            Some("invalid_envelope") | Some("validation_error")
        ),
        "the missing-reason refusal is a 400 at the op's index: {body}"
    );
    assert_eq!(body["failedOp"], json!(1));
    assert_eq!(body["applied"], json!(false));
    assert_nothing_applied(&store, before, "the missing-reason batch");
    assert!(doc_exists(&store, &home));
    assert_eq!(
        fact_of(&store, &wiki, "k")
            .expect("the fact exists")
            .document_id,
        home,
        "the fact is unmoved"
    );
}

// ---------------------------------------------------------------------------
// bb22 — `replaces` shapes: mixed/extra keys are 400 invalid_envelope, never a
// silent default (C4b/L10; §14.10 clause 8)
// ---------------------------------------------------------------------------

#[test]
fn bb22_mixed_or_extra_replaces_shapes_are_invalid_envelope() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let (s, created) = create_fact_wire(&store, &wiki, &home, None, "k", "v", &[(&home, "n1")]);
    assert_eq!(s, 200, "{created}");
    let before = store.change_cursor().expect("cursor");

    let strict: Vec<(&str, Value)> = vec![
        (
            "citation + home mixed",
            json!({"citation": {"documentId": home.0, "nodeId": "n1"}, "home": true}),
        ),
        (
            "extra key inside citation",
            json!({"citation": {"documentId": home.0, "nodeId": "n1", "extra": 1}}),
        ),
        ("{\"home\": true} alone", json!({"home": true})),
    ];
    for (what, replaces) in strict {
        let ops = vec![
            delete_doc_op(&home),
            op(
                "approveFact",
                approval_args(&wiki, "k", "operator:alice", Some("r"), Some(replaces)),
            ),
        ];
        let (s, body) = batch(&store, &ops);
        assert_eq!(
            s, 400,
            "C4b/L10: {what} is refused, never a silent default: {body}"
        );
        assert_eq!(code(&body), "invalid_envelope", "{what}: {body}");
        assert_eq!(body["failedOp"], json!(1));
        assert_eq!(body["applied"], json!(false));
        assert_nothing_applied(&store, before, what);
        assert!(
            doc_exists(&store, &home),
            "{what}: decode refused the op before the delete executed"
        );
    }
}

// ---------------------------------------------------------------------------
// bb23 — approveFact materializes the attestation; the read exposes the block
// for THAT fact only (§14.10 clause 8; er-01 §14; C4b/M2/M3/L4/L11)
// ---------------------------------------------------------------------------

#[test]
fn bb23_approval_materializes_an_attestation_and_the_read_shows_it_for_this_fact_only() {
    // A durable store so the real `gnosis-server` can serve the read projection
    // (the fact reads are bin-only; the in-process dispatcher does not route them).
    let dir = tempfile::tempdir().expect("temp store dir");
    let path = dir.path().to_str().expect("utf-8 path").to_string();
    let (wiki, home, att, block) = {
        let store = RelateStore::open_path(&path, 4).expect("durable adapter");
        let (wiki, home) = seeded_wiki(&store, "w");
        // Fact B lives in its own (still valid) document: the delete of `home`
        // must not invalidate it, so the batch's post-state is valid.
        let bhome = seeded_doc(&store, &wiki, "bhome", &["bn"]);
        let (s, a) = create_fact_wire(
            &store,
            &wiki,
            &home,
            None,
            "a",
            "asserted",
            &[(&home, "n1")],
        );
        assert_eq!(s, 200, "{a}");
        let (s, b) = create_fact_wire(&store, &wiki, &bhome, None, "b", "other", &[(&bhome, "bn")]);
        assert_eq!(s, 200, "{b}");
        let before = store.change_cursor().expect("cursor");
        let caller = "operator:alice";
        let reason = "operator asserts the fact";

        let ops = vec![
            delete_doc_op(&home),
            op(
                "approveFact",
                approval_args(&wiki, "a", caller, Some(reason), None),
            ),
        ];
        let (status, body) = batch(&store, &ops);
        assert_eq!(status, 200, "§14.10 clause 8: {body}");

        // The op's wire token is the FACT row's seq; the attestation's
        // create_document row keeps its own, one below it, in op order.
        assert!(token_at(&body, 1) > token_at(&body, 0));
        assert_eq!(
            cursor_of(&body),
            token_at(&body, 1),
            "cursor == the last row (the fact row)"
        );
        let rows = store.changes_since(before).expect("changes");
        let kinds: Vec<&str> = rows.iter().map(|r| r.kind.as_str()).collect();
        assert_eq!(
            kinds,
            vec!["delete_document", "create_document", "update_fact"],
            "§14.10 clause 4: delete, then the attestation creation, then the fact row"
        );
        assert_eq!(rows[0].seq, token_at(&body, 0));
        assert_eq!(
            rows[2].seq,
            token_at(&body, 1),
            "the approval's token is the update_fact row"
        );
        assert_eq!(rows[1].seq + 1, rows[2].seq, "the two rows are contiguous");

        // The result is the approved fact's E1 view carrying the block.
        let result = &body["results"][1];
        assert_eq!(result["fact_key"], json!("a"));
        let block = &result["attestation"];
        assert_eq!(
            keyset(block),
            keys(&[
                "document_id",
                "node_id",
                "reason",
                "authorship",
                "caller",
                "at",
                "replaced"
            ]),
            "§14.10 clause 8: the attestation block's exact key set"
        );
        assert_eq!(block["reason"], json!(reason));
        assert_eq!(block["caller"], json!(caller));
        assert_eq!(
            block["authorship"],
            authorship_json(),
            "C4b/M2: the block carries the stored approval authorship"
        );
        assert_eq!(
            block["node_id"],
            json!("attestation"),
            "the attestation content node"
        );
        assert_eq!(
            block["replaced"],
            json!({"document_id": home.0, "node_id": "fact-a"}),
            "C4b/M3: the replaced coordinate"
        );
        let att = DocumentId(
            block["document_id"]
                .as_str()
                .expect("the attestation document id")
                .to_string(),
        );

        // The record is a real document in the fact's wiki, born at revision 0.
        let doc = store
            .get_document(&att)
            .expect("get_document")
            .expect("the attestation document exists");
        assert_eq!(doc.wiki_id, wiki);
        assert_eq!(
            doc.title,
            format!("Attestation: a - {reason}"),
            "§14.10 clause 8: the title shape"
        );
        assert_eq!(doc.author.as_deref(), Some(caller), "author = the caller");
        assert_eq!(doc.revision, 0, "C4b/L4: born at revision 0");
        assert!(
            doc.tags.iter().any(|t| t == "attestation"),
            "cosmetic tag: {:?}",
            doc.tags
        );
        assert!(
            doc.tags.iter().any(|t| t == "operator-assertion"),
            "cosmetic tag: {:?}",
            doc.tags
        );
        assert_eq!(
            block["at"],
            json!(doc.created_at),
            "the block's `at` is the document's created_at"
        );

        // The stored fact: the home is the attestation coordinate and the
        // citation was re-pointed.
        let fact = store.get_fact(&wiki, "a").expect("the approved fact");
        assert_eq!(
            fact.document_id, att,
            "the invalidated home is re-pointed to the attestation document"
        );
        assert_eq!(fact.node_id, nid("attestation"));
        assert_eq!(
            fact.citations,
            vec![(att.clone(), nid("attestation"))],
            "the invalidated citation is re-pointed too (the default replaces form)"
        );
        assert_eq!(fact.value, "asserted", "the value is unchanged");
        (wiki, home, att, block.clone())
    };

    // The real read: the block is present for THIS fact only.
    let live = Live::spawn(dir, path);
    let (s, read) = live.request(
        "GET",
        &format!("/wikis/{}/facts/a", wiki.0),
        None,
        Some(&live.token),
    );
    assert_eq!(s, 200, "the fact read answers: {read}");
    assert_eq!(
        read["document_id"],
        json!(att.0),
        "the read serves the re-pointed home"
    );
    assert_eq!(read["node_id"], json!("attestation"));
    assert_eq!(read["attestation"], block, "the read serves the same block");
    assert_eq!(
        read["citations"][0]["document_id"],
        json!(att.0),
        "the read serves the re-pointed citation"
    );

    let (s, read_b) = live.request(
        "GET",
        &format!("/wikis/{}/facts/b", wiki.0),
        None,
        Some(&live.token),
    );
    assert_eq!(s, 200, "{read_b}");
    assert!(
        read_b.get("attestation").is_none(),
        "another fact's read carries no attestation block (C4b/H1): {read_b}"
    );
    assert_ne!(read_b["document_id"], json!(home.0));
}

// ---------------------------------------------------------------------------
// bb24 — the `attestation` tag without the binding is inert (C4b/H1)
// ---------------------------------------------------------------------------

#[test]
fn bb24_a_user_document_with_the_attestation_tag_is_inert() {
    let dir = tempfile::tempdir().expect("temp store dir");
    let path = dir.path().to_str().expect("utf-8 path").to_string();
    let (wiki, tagged) = {
        let store = RelateStore::open_path(&path, 4).expect("durable adapter");
        let (wiki, _home) = seeded_wiki(&store, "w");

        // A caller creates a document carrying the cosmetic tag (no binding).
        let (s, body) = batch(
            &store,
            &[op(
                "createDocument",
                json!({
                    "caller": "mallory", "wikiId": wiki.0,
                    "body": {"title": "not a record", "tags": ["attestation"], "author": "mallory"},
                }),
            )],
        );
        assert_eq!(s, 200, "{body}");
        let tagged = DocumentId(
            body["results"][0]["document_id"]
                .as_str()
                .expect("document id")
                .to_string(),
        );
        let (s, body) = batch(
            &store,
            &[op(
                "updateDocument",
                update_doc_args(&tagged, 0, "not a record", &["x"]),
            )],
        );
        assert_eq!(s, 200, "{body}");

        // A real fact homes in it; the read must NOT invent a block.
        let (s, created) = create_fact_wire(
            &store,
            &wiki,
            &tagged,
            None,
            "squatter",
            "v",
            &[(&tagged, "x")],
        );
        assert_eq!(s, 200, "{created}");
        let doc = store
            .get_document(&tagged)
            .expect("get_document")
            .expect("the tagged document exists");
        assert!(
            doc.attests_fact.is_none() && doc.attests_wiki.is_none(),
            "only approveFact writes the binding fields: {doc:?}"
        );
        (wiki, tagged)
    };

    let live = Live::spawn(dir, path);
    let (s, read) = live.request(
        "GET",
        &format!("/wikis/{}/facts/squatter", wiki.0),
        None,
        Some(&live.token),
    );
    assert_eq!(s, 200, "{read}");
    assert!(
        read.get("attestation").is_none(),
        "C4b/H1: the tag is not the gate — a caller-created document is inert: {read}"
    );
    assert_eq!(read["document_id"], json!(tagged.0));
}

// ---------------------------------------------------------------------------
// bb25 — supersession: a later real re-point retires the block; the record
// survives; a foreign fact citing the coordinate inherits nothing
// (§14.10 clause 8; er-01 §14; C4b/M3/L5/H1)
// ---------------------------------------------------------------------------

#[test]
fn bb25_a_later_real_repoint_supersedes_the_block_and_the_record_survives() {
    let dir = tempfile::tempdir().expect("temp store dir");
    let path = dir.path().to_str().expect("utf-8 path").to_string();
    let (wiki, home, cited, att) = {
        let store = RelateStore::open_path(&path, 4).expect("durable adapter");
        let (wiki, home) = seeded_wiki(&store, "w");
        let cited = seeded_doc(&store, &wiki, "cited", &["c1", "c2"]);
        let (s, created) =
            create_fact_wire(&store, &wiki, &home, None, "f", "v", &[(&cited, "c1")]);
        assert_eq!(s, 200, "{created}");
        let crev = doc_revision(&store, &cited);

        // Remove the cited node, then attest that one citation.
        let ops = vec![
            op(
                "updateDocument",
                update_doc_args(&cited, crev, "cited", &["w1"]),
            ),
            op(
                "approveFact",
                approval_args(
                    &wiki,
                    "f",
                    "operator:alice",
                    Some("the cited node moved"),
                    Some(json!({"citation": {"documentId": cited.0, "nodeId": "c1"}})),
                ),
            ),
        ];
        let (status, body) = batch(&store, &ops);
        assert_eq!(status, 200, "§14.10 clause 8: {body}");
        let approved = &body["results"][1];
        let att = DocumentId(
            approved["attestation"]["document_id"]
                .as_str()
                .expect("attestation id")
                .to_string(),
        );
        assert_eq!(
            approved["document_id"],
            json!(home.0),
            "C4b/L6: the citation form does not stale the home"
        );
        assert_eq!(
            approved["citations"][0]["document_id"],
            json!(att.0),
            "the named citation is re-pointed to the record"
        );

        // A later real re-point supersedes the coordinate.
        let (s, body) = batch(
            &store,
            &[op(
                "updateFact",
                update_fact_args(&wiki, "f", "v", &[(&cited, "w1")], None),
            )],
        );
        assert_eq!(s, 200, "{body}");
        let fact = store.get_fact(&wiki, "f").expect("the fact exists");
        assert_eq!(fact.document_id, home);
        assert_eq!(fact.citations, vec![(cited.clone(), nid("w1"))]);

        // A foreign fact citing the attested coordinate.
        let (s, _) = create_fact_wire(&store, &wiki, &home, None, "g", "v", &[(&home, "n1")]);
        assert_eq!(s, 200);
        let (s, body) = batch(
            &store,
            &[op(
                "updateFact",
                update_fact_args(&wiki, "g", "v", &[(&att, "attestation")], None),
            )],
        );
        assert_eq!(s, 200, "{body}");
        (wiki, home, cited, att)
    };

    let live = Live::spawn(dir, path);
    let (s, read) = live.request(
        "GET",
        &format!("/wikis/{}/facts/f", wiki.0),
        None,
        Some(&live.token),
    );
    assert_eq!(s, 200, "{read}");
    assert!(
        read.get("attestation").is_none(),
        "C4b: a superseding real re-point retires the block: {read}"
    );
    assert_eq!(read["document_id"], json!(home.0));
    assert_eq!(read["citations"][0]["document_id"], json!(cited.0));

    let (s, read_g) = live.request(
        "GET",
        &format!("/wikis/{}/facts/g", wiki.0),
        None,
        Some(&live.token),
    );
    assert_eq!(s, 200, "{read_g}");
    assert!(
        read_g.get("attestation").is_none(),
        "C4b/H1: fact G citing F's attested coordinate does not inherit F's record: {read_g}"
    );
    assert_eq!(read_g["citations"][0]["document_id"], json!(att.0));

    // The superseded attestation document remains the audit record.
    let (store, _dir) = live.into_store();
    assert!(
        store.get_document(&att).expect("get_document").is_some(),
        "C4b/L5/decision 2: the superseded record survives"
    );
}

// ---------------------------------------------------------------------------
// bb26 — the deferred pre-state gate: a single write refuses, the batch that
// removes the fact first commits (§14.10 clause 3; review §3 item 2, §7 row 2)
// ---------------------------------------------------------------------------

#[test]
fn bb26_the_document_in_use_gate_defers_inside_a_batch() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let (s, created) = create_fact_wire(&store, &wiki, &home, None, "k", "v", &[(&home, "n1")]);
    assert_eq!(s, 200, "{created}");

    // The single write refuses: the fact homes in the document (P-SM-4).
    match store.delete_document(&home) {
        Err(gnosis::relate::SpikeError::Store(e)) => assert_eq!(
            e.wire_code(),
            "doc_in_use",
            "§14.9 clause 5: the single-write gate refuses the homed document"
        ),
        Err(other) => panic!("not a StoreError: {other:?}"),
        Ok(()) => panic!("§14.9 clause 5: the single-write gate must refuse the homed document"),
    }

    // The batch defers the intermediate state and validates the final one.
    let ops = vec![
        op(
            "deleteFact",
            json!({"caller": "shell-1", "wikiId": wiki.0, "factKey": "k"}),
        ),
        delete_doc_op(&home),
    ];
    let (status, body) = batch(&store, &ops);
    assert_eq!(
        status, 200,
        "§14.10 clause 3: [deleteFact, deleteDocument] commits (no fact homed there in the final state): {body}"
    );
    assert_eq!(body["results"][1], Value::Null);
    assert!(!doc_exists(&store, &home));
    assert!(fact_of(&store, &wiki, "k").is_none());
}

// ---------------------------------------------------------------------------
// bb27 — a preview approval approves nothing: the dry-run block is a preview,
// the delete and the re-point roll back (§14.10 clause 6; C4b/L7/L8)
// ---------------------------------------------------------------------------

#[test]
fn bb27_a_preview_approval_approves_nothing() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    let (s, created) = create_fact_wire(
        &store,
        &wiki,
        &home,
        None,
        "a",
        "asserted",
        &[(&home, "n1")],
    );
    assert_eq!(s, 200, "{created}");
    let before = store.change_cursor().expect("cursor");
    let docs_before = doc_total(&store, &wiki);

    let ops = vec![
        delete_doc_op(&home),
        op(
            "approveFact",
            approval_args(&wiki, "a", "operator:alice", Some("preview only"), None),
        ),
    ];
    let (status, body) = dry_batch(&store, &ops);
    assert_eq!(status, 200, "§14.10 clause 6: {body}");
    assert_eq!(
        keyset(&body),
        keys(&["valid", "results"]),
        "the dry-run body carries no tokens/cursor (L7)"
    );
    let block = &body["results"][1]["attestation"];
    assert_eq!(
        block["reason"],
        json!("preview only"),
        "the preview body carries the would-be block"
    );
    let preview_id = DocumentId(
        block["document_id"]
            .as_str()
            .expect("the preview attestation id")
            .to_string(),
    );

    // Nothing was applied: the delete rolled back, the fact is unmoved, the
    // preview document does not exist and no seq was consumed.
    assert!(doc_exists(&store, &home), "the delete rolled back");
    assert_eq!(
        fact_of(&store, &wiki, "a")
            .expect("the fact exists")
            .document_id,
        home,
        "the fact was not re-pointed"
    );
    assert!(
        !doc_exists(&store, &preview_id),
        "a preview approveFact id does not exist afterwards"
    );
    assert_eq!(doc_total(&store, &wiki), docs_before);
    assert_nothing_applied(&store, before, "the preview approval");
}
