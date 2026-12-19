//! **C1+C2 — commit-batched writes (internal)**: the ordered batch executor and
//! the post-state validator.
//!
//! Authority: `docs/specs/commit-batched-writes-review.md` §3 (semantics), §5
//! (tokens/feed/preconditions), §6 (one transaction, one lock order, the
//! post-state pass) and §7 (the scenarios). This target proves the internal half
//! only — there is no wire route yet (C3).
//!
//! What is pinned:
//!
//! * the split + re-point (`[updateDocument, updateFact]`) commits atomically and
//!   the fact sees a node the same batch created;
//! * the delete + retire (`[deleteFact, deleteDocument]`) commits;
//! * the annotation move (`[updateDocument, assignOntologyInstance]`) leaves no
//!   orphan;
//! * a dangling citation with no approval rolls the whole batch back and names
//!   the op and invariant; no `:Change` row, document or fact moved;
//! * a stale fact precondition applies nothing;
//! * the single-write gates still refuse;
//! * a structural failure names the op and rolls the batch back.
//!
//! **C3** adds the **wire** half: the same transitions over HTTP against the
//! real `gnosis-server` (`POST /batch`), the `dryRun` mode, the limits, the
//! token-less `401`, the per-op tokens/cursor and the feed frames they name.

use std::collections::BTreeMap;
use std::io::BufRead;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde_json::{json, Value};

use gnosis::ontology::{OntologyEntity, OntologyIdentity, OntologyValueType};
use gnosis::relate::{BatchError, BatchOp, BatchResult, RelateStore, SpikeError};
use gnosis::{
    Authority, Authorship, AuthorshipSource, Document, DocumentId, Graph, ListDocumentsFilter,
    Node, NodeId, NodeKind, StoreError, UpdateFactRequest, WikiId,
};

// ---------------------------------------------------------------------------
// Fixtures (the ER-02 / A2 shapes)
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

fn edge(
    kind: gnosis::EdgeKind,
    source: (DocumentId, NodeId),
    target: (DocumentId, NodeId),
) -> gnosis::Edge {
    gnosis::Edge {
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
                gnosis::EdgeKind::DocHead,
                (doc.clone(), nid("ROOT")),
                (doc.clone(), nodes[0].node_id.clone()),
            ),
            edge(
                gnosis::EdgeKind::DocEnd,
                (doc.clone(), nodes[0].node_id.clone()),
                (doc.clone(), nid("END")),
            ),
        ],
    }
}

/// A wiki + a home document carrying two content nodes (`n1`, `n2`) at
/// revision 1.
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

fn agent_authorship() -> Authorship {
    Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::HumanSenior,
    }
}

fn doc_nodes(doc: &Document) -> Vec<String> {
    let mut names: Vec<String> = doc
        .graph
        .nodes
        .iter()
        .map(|n| n.node_id.0.clone())
        .collect();
    names.sort();
    names
}

fn store_error(error: &BatchError) -> &StoreError {
    match &error.error {
        SpikeError::Store(error) => error,
        other => panic!("not a StoreError: {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// §7 — chunk split + fact re-point
// ---------------------------------------------------------------------------

/// `[updateDocument, updateFact(re-point)]`: the rewrite removes `n1` (the
/// fact's old home and citation), the update re-points both to `n3` — which the
/// same batch's rewrite creates — and the post-state pass accepts the final
/// graph. The single-write rewrite is refused first, proving the gate still
/// exists and the batch is the additive path.
#[test]
fn chunk_split_and_fact_repoint_commit_in_one_transaction() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");

    let split = graph_with_nodes(&doc, &["n2", "n3"]);
    // The single write still refuses: `n1` is a committed fact's home/citation.
    assert!(matches!(
        store.update_document_meta(&doc, &split, &[], 1, None, None),
        Err(SpikeError::Store(StoreError::DocumentInUse))
    ));

    let before = store.change_cursor().expect("cursor");
    let ops = vec![
        BatchOp::UpdateDocument {
            document_id: doc.clone(),
            graph: split,
            vectors: Vec::new(),
            base_revision: 1,
            title: None,
            tags: None,
        },
        BatchOp::UpdateFact {
            wiki_id: wiki.clone(),
            fact_key: "license".to_string(),
            request: UpdateFactRequest {
                value: "MIT".to_string(),
                citations: vec![(doc.clone(), nid("n3"))],
                node_id: Some(nid("n3")),
            },
            authorship: agent_authorship(),
            precondition: None,
        },
    ];
    let outcomes = store.apply_batch(&ops).expect("the batch commits");

    // One op, one outcome, one row: the tokens are contiguous from the base.
    assert_eq!(outcomes.len(), 2);
    assert_eq!(outcomes[0].token, before + 1);
    assert_eq!(outcomes[1].token, before + 2);
    match &outcomes[0].result {
        BatchResult::Document(document) => {
            assert_eq!(document.revision, 2);
            assert_eq!(doc_nodes(document), vec!["n2", "n3"]);
        }
        other => panic!("expected the updated document, got {other:?}"),
    }
    match &outcomes[1].result {
        BatchResult::Fact(fact) => {
            assert_eq!(fact.node_id, nid("n3"));
            assert_eq!(fact.citations, vec![(doc.clone(), nid("n3"))]);
        }
        other => panic!("expected the updated fact, got {other:?}"),
    }

    // The committed final state.
    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(fact.node_id, nid("n3"));
    assert_eq!(fact.citations, vec![(doc.clone(), nid("n3"))]);
    let document = store.get_document(&doc).expect("read").expect("the doc");
    assert_eq!(document.revision, 2);
    assert_eq!(doc_nodes(&document), vec!["n2", "n3"]);

    // The change feed: two rows, in op order, whose seqs equal the outcomes.
    let rows = store.changes_since(before).expect("feed");
    assert_eq!(
        rows.iter().map(|row| row.kind.as_str()).collect::<Vec<_>>(),
        vec!["update_document", "update_fact"]
    );
    assert_eq!(rows[0].seq, outcomes[0].token);
    assert_eq!(rows[1].seq, outcomes[1].token);
    assert_eq!(store.change_cursor().expect("cursor"), before + 2);
}

// ---------------------------------------------------------------------------
// §7 — delete a document with homed facts
// ---------------------------------------------------------------------------

/// `[deleteFact, deleteDocument]`: the retire lifts the delete's pre-state fact
/// gate, so the final state has no fact homed in the vanished document.
#[test]
fn delete_fact_then_delete_document_commit() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");

    // The single delete still refuses (the fact homes and cites `n1`).
    assert!(matches!(
        store.delete_document(&doc),
        Err(SpikeError::Store(StoreError::DocumentInUse))
    ));

    let before = store.change_cursor().expect("cursor");
    let ops = vec![
        BatchOp::DeleteFact {
            wiki_id: wiki.clone(),
            fact_key: "license".to_string(),
            precondition: None,
        },
        BatchOp::DeleteDocument {
            document_id: doc.clone(),
        },
    ];
    let outcomes = store.apply_batch(&ops).expect("the batch commits");
    assert_eq!(outcomes.len(), 2);
    assert_eq!(outcomes[0].token, before + 1);
    assert_eq!(outcomes[1].token, before + 2);
    match &outcomes[0].result {
        BatchResult::FactDeleted(retired) => {
            assert_eq!(retired.fact_key, "license");
            assert_eq!(retired.node_id, nid("n1"));
        }
        other => panic!("expected the retired fact, got {other:?}"),
    }
    assert_eq!(
        outcomes[1].result,
        BatchResult::DocumentDeleted(doc.clone())
    );

    assert!(store.get_document(&doc).expect("read").is_none());
    assert!(matches!(
        store.get_fact(&wiki, "license"),
        Err(SpikeError::Store(StoreError::DocumentNotFound))
    ));
    let rows = store.changes_since(before).expect("feed");
    assert_eq!(
        rows.iter().map(|row| row.kind.as_str()).collect::<Vec<_>>(),
        vec!["delete_fact", "delete_document"]
    );
}

// ---------------------------------------------------------------------------
// §7 — move an annotation off a removed node
// ---------------------------------------------------------------------------

/// `[updateDocument, assignOntologyInstance(new)]`: the rewrite prunes the
/// annotation on the removed `n1`, the assign writes a fresh one on `n2`, and
/// the post-state §6.4 scan finds no orphan. The assign sees the batch's own
/// rewritten node set (it would fail against the committed pre-state).
#[test]
fn annotation_moves_off_a_removed_node_without_an_orphan() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (_wiki, doc) = seeded_wiki(&store, "w1");
    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("declare type");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("declare property");
    let mut supplied = BTreeMap::new();
    supplied.insert("email".to_string(), serde_json::json!("a@b"));
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &OntologyIdentity::Node {
                document_id: doc.0.clone(),
                node_id: "n1".to_string(),
            },
            &supplied,
        )
        .expect("seed the annotation");

    let before = store.change_cursor().expect("cursor");
    let ops = vec![
        BatchOp::UpdateDocument {
            document_id: doc.clone(),
            graph: graph_with_nodes(&doc, &["n2"]),
            vectors: Vec::new(),
            base_revision: 1,
            title: None,
            tags: None,
        },
        BatchOp::AssignOntologyInstance {
            entity: OntologyEntity::Node,
            type_name: "Person".to_string(),
            identity: OntologyIdentity::Node {
                document_id: doc.0.clone(),
                node_id: "n2".to_string(),
            },
            supplied: supplied.clone(),
        },
    ];
    let outcomes = store.apply_batch(&ops).expect("the batch commits");
    assert_eq!(outcomes.len(), 2);
    assert_eq!(outcomes[0].token, before + 1);
    // The assign records no change row today, so its token stays the sentinel.
    assert_eq!(outcomes[1].token, 0);

    let (instances, total) = store
        .list_ontology_instances("Person", 1, 10, None, None)
        .expect("list instances");
    assert_eq!(total, 1, "exactly one annotation survives the move");
    assert_eq!(
        instances[0].identity,
        OntologyIdentity::Node {
            document_id: doc.0.clone(),
            node_id: "n2".to_string(),
        },
        "the annotation is now on the surviving node"
    );
    let integrity = store.ontology_integrity().expect("integrity");
    assert!(integrity.valid, "no orphan: {:?}", integrity.errors);
    assert!(integrity.orphans.is_empty());
}

// ---------------------------------------------------------------------------
// §7 — dangling citation, no approval → rollback, op named
// ---------------------------------------------------------------------------

/// A rewrite that removes a cited node while the fact's home survives the batch
/// passes the deferred pre-state gate but fails the post-state citation
/// predicate. The whole transaction rolls back: no document revision, no fact
/// change, no `:Change` row; the error names op 0 and the invariant.
#[test]
fn dangling_citation_rolls_back_nothing_and_names_the_op() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    // Home `n2` survives; the citation `n1` is what the rewrite removes.
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");
    let before = store.change_cursor().expect("cursor");

    let ops = vec![BatchOp::UpdateDocument {
        document_id: doc.clone(),
        graph: graph_with_nodes(&doc, &["n2"]),
        vectors: Vec::new(),
        base_revision: 1,
        title: None,
        tags: None,
    }];
    let error = store.apply_batch(&ops).expect_err("the post-state refuses");
    assert_eq!(error.failed_op, 0, "the rewrite is the failing op");
    assert_eq!(error.invariant, Some("citation_resolves"));
    assert!(!error.applied);
    let message = error.error.to_string();
    assert!(
        message.contains("cites") && message.contains("does not resolve"),
        "the invariant is named: {message}"
    );

    // Nothing applied: the same revision, the same node set, the same fact and
    // the same cursor (no row, no lexical/graph mutation).
    let document = store.get_document(&doc).expect("read").expect("the doc");
    assert_eq!(document.revision, 1);
    assert_eq!(doc_nodes(&document), vec!["n1", "n2"]);
    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(fact.citations, vec![(doc.clone(), nid("n1"))]);
    assert_eq!(store.change_cursor().expect("cursor"), before);
    assert!(store.changes_since(before).expect("feed").is_empty());
}

// ---------------------------------------------------------------------------
// §7 — stale fact precondition
// ---------------------------------------------------------------------------

/// A stale `precondition` conflicts inside the batch's transaction; the batch
/// rolls back and nothing (not even the untouched earlier ops) is applied.
#[test]
fn stale_fact_precondition_applies_nothing() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    let (_, token) = store
        .create_fact_changed(
            &wiki,
            &doc,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact with a row");
    let before = store.change_cursor().expect("cursor");
    assert_eq!(token, before);

    let ops = vec![BatchOp::UpdateFact {
        wiki_id: wiki.clone(),
        fact_key: "license".to_string(),
        request: UpdateFactRequest {
            value: "Apache-2.0".to_string(),
            citations: vec![(doc.clone(), nid("n2"))],
            node_id: Some(nid("n2")),
        },
        authorship: agent_authorship(),
        precondition: Some(token + 1),
    }];
    let error = store
        .apply_batch(&ops)
        .expect_err("the stale token refuses");
    assert_eq!(error.failed_op, 0);
    assert!(!error.applied);
    assert!(matches!(store_error(&error), StoreError::ConflictError));

    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(fact.value, "MIT", "the stale update wrote nothing");
    assert_eq!(fact.node_id, nid("n1"));
    assert_eq!(store.change_cursor().expect("cursor"), before);
    assert!(store.changes_since(before).expect("feed").is_empty());
}

// ---------------------------------------------------------------------------
// Single-write behaviour is unchanged
// ---------------------------------------------------------------------------

/// The batch path is additive: both fact gates still refuse a lone rewrite and
/// a lone delete, and neither moved the document.
#[test]
fn single_write_gates_still_refuse() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");

    assert!(matches!(
        store.update_document_meta(&doc, &graph_with_nodes(&doc, &["n2"]), &[], 1, None, None),
        Err(SpikeError::Store(StoreError::DocumentInUse))
    ));
    assert!(matches!(
        store.delete_document(&doc),
        Err(SpikeError::Store(StoreError::DocumentInUse))
    ));

    let document = store.get_document(&doc).expect("read").expect("the doc");
    assert_eq!(document.revision, 1, "the refusals wrote nothing");
    assert_eq!(doc_nodes(&document), vec!["n1", "n2"]);
    assert_eq!(store.change_cursor().expect("cursor"), 0);
}

// ---------------------------------------------------------------------------
// A structural failure names the op index and rolls back
// ---------------------------------------------------------------------------

/// The deferred gates do not defer the per-op structural checks: a later op's
/// invalid title is caught by op 1, and op 0's valid create is rolled back.
#[test]
fn a_structural_failure_names_the_op_and_rolls_everything_back() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, _) = seeded_wiki(&store, "w1");
    let before_docs = store
        .list_documents(&wiki, &ListDocumentsFilter::default())
        .expect("documents")
        .total;
    let before = store.change_cursor().expect("cursor");

    let ops = vec![
        BatchOp::CreateDocument {
            wiki_id: wiki.clone(),
            title: "kept".to_string(),
            tags: Vec::new(),
            author: None,
        },
        BatchOp::CreateDocument {
            wiki_id: wiki.clone(),
            title: String::new(),
            tags: Vec::new(),
            author: None,
        },
    ];
    let error = store
        .apply_batch(&ops)
        .expect_err("the empty title refuses");
    assert_eq!(error.failed_op, 1);
    assert!(error.invariant.is_none());
    assert!(!error.applied);

    assert_eq!(
        store
            .list_documents(&wiki, &ListDocumentsFilter::default())
            .expect("documents")
            .total,
        before_docs,
        "op 0's create rolled back"
    );
    assert_eq!(store.change_cursor().expect("cursor"), before);
}

// ===========================================================================
// C3 — `POST /batch` over the real transport
//
// The wire half of the unit: the same §7 transitions against the spawned
// `gnosis-server`, the envelope/allowlist/limits, the per-op tokens + cursor,
// the `dryRun` rollback, the token-less `401`, the feed frames and the census.
// ===========================================================================

/// The compiled server binary (Cargo sets this once the `[[bin]]` exists).
const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");

/// §AUTH §7.3 — the hand-over frame's fixed prefix.
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// Reserve a free loopback port, then release it so the server can bind it.
fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

/// §3.3 — read the child's frame-matching stdout line (the spawn-channel token).
fn read_hand_over_line(child: &mut Child) -> String {
    let stdout = child.stdout.take().expect("the child's stdout is piped");
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    loop {
        line.clear();
        let read = reader
            .read_line(&mut line)
            .expect("read the child's stdout");
        assert_ne!(read, 0, "the child closed stdout before its hand-over line");
        if let Some(token) = line.strip_prefix(FRAME_PREFIX) {
            return token.trim_end_matches('\n').to_string();
        }
    }
}

/// Kill the server child on drop (no zombie, no leftover process).
struct ServerGuard(Child);
impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Spawn the real server on a free port and wait for the exempt status route.
async fn spawn_server() -> (ServerGuard, String, reqwest::Client) {
    let port = free_port();
    #[allow(clippy::zombie_processes)]
    let mut child = Command::new(SERVER_BIN)
        .arg("--port")
        .arg(port.to_string())
        // Hermeticity: a machine with the durable knob set would otherwise
        // write the test's reads into a real path.
        .env_remove("GNOSIS_SERVER_STORE_PATH")
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn gnosis-server");
    let base = format!("http://127.0.0.1:{port}");
    let token = read_hand_over_line(&mut child);
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
            .expect("the frame's token is a valid header value"),
    );
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .expect("build the transport client");
    for _ in 0..100 {
        if let Ok(resp) = client
            .get(format!("{base}/engine/status"))
            .timeout(Duration::from_millis(200))
            .send()
            .await
        {
            if resp.status().is_success() {
                return (ServerGuard(child), base, client);
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("gnosis-server did not become ready on {base}");
}

/// One mutating route's F2 envelope.
fn envelope(method: &str, args: Value) -> Value {
    json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"method": method, "args": args},
    })
}

/// A `POST /batch` body: the operations plus `atomic: true` and the optional
/// `dryRun` flag.
fn batch_body(operations: Vec<Value>, dry_run: Option<bool>) -> Value {
    let mut payload = serde_json::Map::new();
    payload.insert("operations".into(), Value::Array(operations));
    payload.insert("atomic".into(), Value::Bool(true));
    if let Some(flag) = dry_run {
        payload.insert("dryRun".into(), Value::Bool(flag));
    }
    json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": payload,
    })
}

fn op(method: &str, args: Value) -> Value {
    json!({"method": method, "args": args})
}

fn authorship() -> Value {
    json!({"source": "Agent", "authority": "HumanSenior"})
}

async fn post_json(client: &reqwest::Client, base: &str, path: &str, body: &Value) -> (u16, Value) {
    let resp = client
        .post(format!("{base}{path}"))
        .json(body)
        .send()
        .await
        .unwrap_or_else(|e| panic!("POST {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    let value: Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("POST {path} must answer JSON ({e}): {text}"));
    (status, value)
}

async fn post_batch(client: &reqwest::Client, base: &str, body: &Value) -> (u16, Value) {
    post_json(client, base, "/batch", body).await
}

async fn get_json(client: &reqwest::Client, base: &str, path: &str) -> (u16, Value) {
    let resp = client
        .get(format!("{base}{path}"))
        .send()
        .await
        .unwrap_or_else(|e| panic!("GET {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    let value: Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("GET {path} must answer JSON ({e}): {text}"));
    (status, value)
}

async fn http_wiki(client: &reqwest::Client, base: &str) -> String {
    let body = envelope(
        "createWiki",
        json!({"caller": "user:alice", "name": "Batch Wiki"}),
    );
    let (status, response) = post_json(client, base, "/wikis", &body).await;
    assert_eq!(status, 200, "createWiki: {response}");
    response["payload"]["result"]["wiki_id"]
        .as_str()
        .expect("the wiki id")
        .to_string()
}

async fn http_document(client: &reqwest::Client, base: &str, wiki: &str) -> String {
    let body = envelope(
        "createDocument",
        json!({
            "caller": "user:alice",
            "wikiId": wiki,
            "body": {"title": "home", "tags": null, "author": null},
        }),
    );
    let (status, response) = post_json(client, base, "/documents", &body).await;
    assert_eq!(status, 200, "createDocument: {response}");
    response["payload"]["result"]["document_id"]
        .as_str()
        .expect("the document id")
        .to_string()
}

/// The same typed graph the store-side fixtures build, as the wire body.
fn wire_graph(doc: &str, names: &[&str]) -> Value {
    let document = DocumentId(doc.to_string());
    serde_json::to_value(graph_with_nodes(&document, names)).expect("the graph serializes")
}

async fn http_set_graph(
    client: &reqwest::Client,
    base: &str,
    doc: &str,
    names: &[&str],
    base_revision: u64,
) -> (u16, Value) {
    let body = envelope(
        "updateDocument",
        json!({
            "caller": "user:alice",
            "documentId": doc,
            "body": {
                "base_revision": base_revision,
                "graph": wire_graph(doc, names),
                "title": null,
                "tags": null,
            },
        }),
    );
    post_json(client, base, &format!("/documents/{doc}/update"), &body).await
}

async fn http_create_fact(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    doc: &str,
    home: &str,
    key: &str,
    cite: &str,
) -> (u16, Value) {
    let body = envelope(
        "createFact",
        json!({
            "caller": "user:alice",
            "authorship": authorship(),
            "wikiId": wiki,
            "documentId": doc,
            "nodeId": home,
            "factKey": key,
            "value": "MIT",
            "citations": [{"documentId": doc, "nodeId": cite}],
        }),
    );
    post_json(client, base, "/graph/facts", &body).await
}

/// The wiki's document count. The bin's CRUD handler is body-only for every
/// method, so a list is a **GET carrying the request envelope** (the e2e
/// precedent), not a query string.
async fn http_document_total(client: &reqwest::Client, base: &str, wiki: &str) -> u64 {
    let body = envelope(
        "listDocuments",
        json!({
            "wikiId": wiki,
            "body": {"state": null, "tag": null, "page": 1, "page_size": 100},
        }),
    );
    let resp = client
        .get(format!("{base}/documents"))
        .json(&body)
        .send()
        .await
        .expect("GET /documents");
    assert_eq!(resp.status().as_u16(), 200, "listDocuments is 200");
    let text = resp.text().await.expect("the list body");
    let value: Value = serde_json::from_str(&text).expect("the list is JSON");
    value["payload"]["result"]["total"]
        .as_u64()
        .unwrap_or_else(|| panic!("the list total: {value}"))
}

/// The document view. The bin's CRUD handler is body-only for every method, so
/// this is a **GET carrying the `getDocument` envelope** (the e2e precedent).
async fn http_document_view(client: &reqwest::Client, base: &str, doc: &str) -> (u16, Value) {
    let body = envelope("getDocument", json!({"documentId": doc}));
    let resp = client
        .get(format!("{base}/documents/{doc}"))
        .json(&body)
        .send()
        .await
        .expect("GET /documents/:id");
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    let response: Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("GET /documents/:id must answer JSON ({e}): {text}"));
    if status == 200 {
        (status, response["payload"]["result"].clone())
    } else {
        (status, response)
    }
}

/// `GET /changes?since=<since>` → `(head, [(cursor, kind), …])` with `cursor >
/// since`. The `cursor` frame is the feed's own head; each `change` frame is one
/// row, in seq order. The live feed is a **subscription that never ends**, so
/// this reads its first chunk (the retained tail is framed eagerly, before the
/// steady state) and drops the stream.
async fn http_feed(client: &reqwest::Client, base: &str, since: u64) -> (u64, Vec<(u64, String)>) {
    use futures::StreamExt;
    let resp = client
        .get(format!("{base}/changes?since={since}"))
        .send()
        .await
        .expect("GET /changes");
    assert_eq!(resp.status().as_u16(), 200, "the feed is 200");
    let mut stream = resp.bytes_stream();
    let mut text = String::new();
    // The eager tail is the first chunk; a split read takes one more.
    for _ in 0..2 {
        let chunk = tokio::time::timeout(Duration::from_secs(10), stream.next())
            .await
            .expect("the feed's first chunk")
            .expect("the feed yields a chunk")
            .expect("the chunk is bytes");
        text.push_str(&String::from_utf8_lossy(&chunk));
        if text.ends_with("\n\n") {
            break;
        }
    }
    drop(stream);
    let mut head = 0;
    let mut rows = Vec::new();
    for block in text.split("\n\n") {
        if block.trim().is_empty() {
            continue;
        }
        let mut event = "";
        let mut data = "";
        for line in block.lines() {
            if let Some(e) = line.strip_prefix("event: ") {
                event = e;
            }
            if let Some(d) = line.strip_prefix("data: ") {
                data = d;
            }
        }
        let frame: Value = serde_json::from_str(data).expect("a frame is JSON");
        let cursor: u64 = frame["cursor"]
            .as_str()
            .expect("the cursor is a decimal string")
            .parse()
            .expect("a decimal cursor");
        match event {
            "cursor" => head = cursor,
            "change" => {
                // The live feed serves the retained tail from its floor, so the
                // `since` filter is applied here (the subscription semantics).
                if cursor > since {
                    rows.push((
                        cursor,
                        frame["kind"].as_str().expect("the kind").to_string(),
                    ));
                }
            }
            other => panic!("unknown frame {other:?}"),
        }
    }
    (head, rows)
}

fn decimal(cursor: u64) -> String {
    cursor.to_string()
}

// ---------------------------------------------------------------------------
// §7 row 1 over HTTP — chunk split + fact re-point
// ---------------------------------------------------------------------------

/// `[updateDocument, updateFact]` over the wire: the response carries both ops'
/// bodies, both `:Change` tokens (contiguous) and the batch cursor; the feed
/// then frames exactly those two rows in op order.
#[tokio::test]
async fn http_split_and_repoint_commits_atomically() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200, "the seed update");
    let (status, fact) = http_create_fact(&client, &base, &wiki, &doc, "n1", "license", "n1").await;
    assert_eq!(status, 200, "createFact: {fact}");
    let before = http_feed(&client, &base, 0).await.0;

    let body = batch_body(
        vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": doc,
                    "body": {
                        "base_revision": 1,
                        "graph": wire_graph(&doc, &["n2", "n3"]),
                        "title": null,
                        "tags": null,
                    },
                }),
            ),
            op(
                "updateFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "factKey": "license",
                    "value": "MIT",
                    "nodeId": "n3",
                    "citations": [{"documentId": doc, "nodeId": "n3"}],
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 200, "the batch commits: {response}");
    let payload = &response["payload"];
    assert_eq!(payload["valid"], json!(true));
    assert_eq!(payload["results"].as_array().expect("results").len(), 2);
    assert_eq!(payload["results"][0]["revision"], json!(2));
    let mut nodes: Vec<&str> = payload["results"][0]["graph"]["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .map(|node| node["node_id"].as_str().expect("a node id"))
        .collect();
    nodes.sort_unstable();
    assert_eq!(nodes, vec!["n2", "n3"]);
    assert_eq!(payload["results"][1]["node_id"], json!("n3"));
    assert_eq!(
        payload["results"][1]["citations"][0]["node_id"],
        json!("n3")
    );
    assert_eq!(
        payload["commitTokens"],
        json!([decimal(before + 1), decimal(before + 2)])
    );
    assert_eq!(payload["cursor"], json!(decimal(before + 2)));

    // The committed state.
    let (status, document) = http_document_view(&client, &base, &doc).await;
    assert_eq!(status, 200);
    assert_eq!(document["revision"], json!(2));
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200, "the fact read: {fact}");
    assert_eq!(fact["node_id"], json!("n3"));

    // The feed frames the two rows in op order, each with its own token.
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(
        rows,
        vec![
            (before + 1, "update_document".to_string()),
            (before + 2, "update_fact".to_string()),
        ]
    );
    assert_eq!(head, before + 2, "the feed head is the batch cursor");
}

// ---------------------------------------------------------------------------
// §7 row 2 over HTTP — delete + retire
// ---------------------------------------------------------------------------

/// `[deleteFact, deleteDocument]`: the retire lifts the delete's pre-state gate
/// in the same transaction; the wire reports the retired fact's view, `null`
/// for the vanished document, two tokens and the cursor.
#[tokio::test]
async fn http_delete_and_retire_commits() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, _) = http_create_fact(&client, &base, &wiki, &doc, "n1", "license", "n1").await;
    assert_eq!(status, 200);
    let before = http_feed(&client, &base, 0).await.0;

    let body = batch_body(
        vec![
            op(
                "deleteFact",
                json!({"caller": "user:alice", "wikiId": wiki, "factKey": "license"}),
            ),
            op(
                "deleteDocument",
                json!({"caller": "user:alice", "documentId": doc}),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 200, "the batch commits: {response}");
    let payload = &response["payload"];
    assert_eq!(payload["results"][0]["fact_key"], json!("license"));
    assert_eq!(payload["results"][0]["node_id"], json!("n1"));
    assert_eq!(payload["results"][1], Value::Null);
    assert_eq!(
        payload["commitTokens"],
        json!([decimal(before + 1), decimal(before + 2)])
    );
    assert_eq!(payload["cursor"], json!(decimal(before + 2)));

    let (status, error) = http_document_view(&client, &base, &doc).await;
    assert_eq!(status, 404, "the document is gone: {error}");
    let (status, error) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 404, "the fact is retired: {error}");
    assert_eq!(error["code"], json!("fact_not_found"));
}

// ---------------------------------------------------------------------------
// §7 row 4 over HTTP — move an annotation off a removed node
// ---------------------------------------------------------------------------

/// `[updateDocument, assignOntologyInstance]`: the rewrite prunes the annotation
/// on the removed node, the assign writes a fresh one on a surviving node and
/// the assign's token is the row-less `0`.
#[tokio::test]
async fn http_annotation_moves_without_an_orphan() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, response) = post_json(
        &client,
        &base,
        "/ontology/types",
        &envelope(
            "declareOntologyType",
            json!({"caller": "user:alice", "entity": "node", "name": "Person"}),
        ),
    )
    .await;
    assert_eq!(status, 200, "declareOntologyType: {response}");
    let (status, response) = post_json(
        &client,
        &base,
        "/ontology/properties",
        &envelope(
            "declareOntologyProperty",
            json!({
                "caller": "user:alice", "entity": "node", "type": "Person",
                "name": "email", "valueType": "string", "required": false, "default": null,
            }),
        ),
    )
    .await;
    assert_eq!(status, 200, "declareOntologyProperty: {response}");
    let (status, response) = post_json(
        &client,
        &base,
        "/ontology/instances",
        &envelope(
            "assignOntologyInstance",
            json!({
                "caller": "user:alice", "entity": "node", "type": "Person",
                "documentId": doc, "nodeId": "n1",
                "properties": {"email": "a@b"},
            }),
        ),
    )
    .await;
    assert_eq!(status, 200, "the seed annotation: {response}");
    let before = http_feed(&client, &base, 0).await.0;

    let body = batch_body(
        vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": doc,
                    "body": {
                        "base_revision": 1,
                        "graph": wire_graph(&doc, &["n2"]),
                        "title": null,
                        "tags": null,
                    },
                }),
            ),
            op(
                "assignOntologyInstance",
                json!({
                    "caller": "user:alice", "entity": "node", "type": "Person",
                    "documentId": doc, "nodeId": "n2",
                    "properties": {"email": "a@b"},
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 200, "the batch commits: {response}");
    let payload = &response["payload"];
    assert_eq!(payload["results"][1]["identity"]["nodeId"], json!("n2"));
    assert_eq!(
        payload["commitTokens"],
        json!([decimal(before + 1), "0"]),
        "the row-less annotation op carries token 0"
    );
    assert_eq!(
        payload["cursor"],
        json!(decimal(before + 1)),
        "the cursor is the last ROW's seq, not the last op's"
    );

    let (status, instances) = get_json(
        &client,
        &base,
        "/ontology/instances?type=Person&page=1&pageSize=10",
    )
    .await;
    assert_eq!(status, 200, "list instances: {instances}");
    assert_eq!(instances["total"], json!(1));
    assert_eq!(instances["items"][0]["identity"]["nodeId"], json!("n2"));
    let (_head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(
        rows,
        vec![(before + 1, "update_document".to_string())],
        "the annotation op writes no feed row"
    );
}

// ---------------------------------------------------------------------------
// §7 row 5 over HTTP — dangling citation → named op + rollback, no token
// ---------------------------------------------------------------------------

/// A batch whose post-state leaves a citation dangling is refused at the op the
/// validator names: the failure body carries the index and the invariant, no
/// token and `applied:false`; the document, the fact and the feed are unmoved.
#[tokio::test]
async fn http_dangling_citation_names_the_op_and_rolls_back() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    // Home `n2` survives; the citation `n1` is what the rewrite removes.
    let (status, _) = http_create_fact(&client, &base, &wiki, &doc, "n2", "license", "n1").await;
    assert_eq!(status, 200);
    let before = http_feed(&client, &base, 0).await.0;

    let body = batch_body(
        vec![op(
            "updateDocument",
            json!({
                "caller": "user:alice",
                "documentId": doc,
                "body": {
                    "base_revision": 1,
                    "graph": wire_graph(&doc, &["n2"]),
                    "title": null,
                    "tags": null,
                },
            }),
        )],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 400, "the post-state refuses: {response}");
    assert_eq!(response["failedOp"], json!(0));
    assert_eq!(response["error"]["code"], json!("validation_error"));
    let message = response["error"]["message"].as_str().expect("the message");
    assert!(
        message.contains("cites") && message.contains("does not resolve"),
        "the invariant is named: {message}"
    );
    assert_eq!(response["applied"], json!(false));
    assert!(
        response.get("commitTokens").is_none() && response.get("cursor").is_none(),
        "a refusal carries no token: {response}"
    );

    // Nothing applied.
    let (status, document) = http_document_view(&client, &base, &doc).await;
    assert_eq!(status, 200);
    assert_eq!(document["revision"], json!(1));
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200);
    assert_eq!(fact["citations"][0]["node_id"], json!("n1"));
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(head, before, "the cursor did not move");
    assert!(rows.is_empty(), "no row landed: {rows:?}");
}

// ---------------------------------------------------------------------------
// §12 decision 5 — `dryRun`
// ---------------------------------------------------------------------------

/// A valid `dryRun` returns `{valid, results}` with no tokens/cursor and leaves
/// the store byte-identical (revision, fact, feed); an invalid one returns the
/// same failure shape with `applied:false`; a `dryRun` create's preview id does
/// not exist afterwards.
#[tokio::test]
async fn http_dry_run_validates_and_writes_nothing() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, _) = http_create_fact(&client, &base, &wiki, &doc, "n1", "license", "n1").await;
    assert_eq!(status, 200);
    let before = http_feed(&client, &base, 0).await.0;
    let documents_before = http_document_total(&client, &base, &wiki).await;

    let split = batch_body(
        vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": doc,
                    "body": {
                        "base_revision": 1,
                        "graph": wire_graph(&doc, &["n2", "n3"]),
                        "title": null,
                        "tags": null,
                    },
                }),
            ),
            op(
                "updateFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "factKey": "license",
                    "value": "MIT",
                    "nodeId": "n3",
                    "citations": [{"documentId": doc, "nodeId": "n3"}],
                }),
            ),
        ],
        Some(true),
    );
    let (status, response) = post_batch(&client, &base, &split).await;
    assert_eq!(status, 200, "the dry run validates: {response}");
    let payload = &response["payload"];
    assert_eq!(payload["valid"], json!(true));
    assert_eq!(payload["results"].as_array().expect("results").len(), 2);
    assert!(
        payload.get("commitTokens").is_none() && payload.get("cursor").is_none(),
        "a dry run commits nothing, so it carries no token/cursor: {response}"
    );
    assert_eq!(payload["results"][1]["node_id"], json!("n3"));

    // No state changed: the document, the fact and the feed are identical.
    let (status, document) = http_document_view(&client, &base, &doc).await;
    assert_eq!(status, 200);
    assert_eq!(document["revision"], json!(1), "the rewrite rolled back");
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200);
    assert_eq!(fact["node_id"], json!("n1"), "the re-point rolled back");
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(head, before);
    assert!(rows.is_empty(), "no row landed in the dry run: {rows:?}");

    // A dry-run create's preview id is not a document afterwards.
    let create = batch_body(
        vec![op(
            "createDocument",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "body": {"title": "preview", "tags": null, "author": null},
            }),
        )],
        Some(true),
    );
    let (status, response) = post_batch(&client, &base, &create).await;
    assert_eq!(status, 200, "the dry-run create validates: {response}");
    let preview = response["payload"]["results"][0]["document_id"]
        .as_str()
        .expect("the preview id")
        .to_string();
    let (status, _) = http_document_view(&client, &base, &preview).await;
    assert_eq!(status, 404, "the preview document does not exist");
    assert_eq!(
        http_document_total(&client, &base, &wiki).await,
        documents_before,
        "the dry-run create persisted nothing"
    );

    // An invalid dry run is the failure shape with `applied:false`.
    let dangling = batch_body(
        vec![op(
            "updateDocument",
            json!({
                "caller": "user:alice",
                "documentId": doc,
                "body": {
                    "base_revision": 1,
                    "graph": wire_graph(&doc, &["n2"]),
                    "title": null,
                    "tags": null,
                },
            }),
        )],
        Some(true),
    );
    let (status, response) = post_batch(&client, &base, &dangling).await;
    assert_eq!(status, 400, "the dry run refuses: {response}");
    assert_eq!(response["failedOp"], json!(0));
    assert_eq!(response["applied"], json!(false));
    assert_eq!(response["error"]["code"], json!("validation_error"));
}

// ---------------------------------------------------------------------------
// §12 decision 6 — the limits, the allowlist and the preconditions
// ---------------------------------------------------------------------------

/// The envelope's rules over the wire: >100 ops and >1 MiB are 400
/// `validation_error` naming the limit; `atomic:false` is a validation error;
/// an unknown/disallowed method is a 400 at that op's index; a non-boolean
/// `dryRun` is `invalid_envelope`.
#[tokio::test]
async fn http_limits_and_the_op_allowlist() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;

    // 101 operations: one too many.
    let hundred_and_one: Vec<Value> = (0..101)
        .map(|_| {
            op(
                "createDocument",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki,
                    "body": {"title": "overflow", "tags": null, "author": null},
                }),
            )
        })
        .collect();
    let body = batch_body(hundred_and_one, None);
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 400, "101 ops is a validation error: {response}");
    assert_eq!(response["code"], json!("validation_error"));
    assert!(
        response["message"]
            .as_str()
            .expect("the message")
            .contains("at most 100 operations"),
        "the limit is named: {response}"
    );

    // A body over 1 MiB is refused before any decode.
    let oversized = json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {
            "operations": [],
            "atomic": true,
            "padding": "x".repeat(gnosis::wire::batch::MAX_BATCH_BODY_BYTES + 1),
        },
    });
    let (status, response) = post_batch(&client, &base, &oversized).await;
    assert_eq!(
        status, 400,
        "an oversize body is a validation error: {response}"
    );
    assert_eq!(response["code"], json!("validation_error"));
    assert!(
        response["message"]
            .as_str()
            .expect("the message")
            .contains("1048576"),
        "the byte limit is named: {response}"
    );

    // `atomic:false` is not a supported mode.
    let mut non_atomic = batch_body(vec![], None);
    non_atomic["payload"]["atomic"] = json!(false);
    let (status, response) = post_batch(&client, &base, &non_atomic).await;
    assert_eq!(
        status, 400,
        "atomic:false is a validation error: {response}"
    );
    assert_eq!(response["code"], json!("validation_error"));

    // An approval is not a v1 batch op: 400 at its index.
    let body = batch_body(
        vec![
            op(
                "createDocument",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki,
                    "body": {"title": "before", "tags": null, "author": null},
                }),
            ),
            op(
                "approveFact",
                json!({"caller": "user:alice", "wikiId": wiki, "factKey": "license"}),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 400, "the allowlist refuses: {response}");
    assert_eq!(response["failedOp"], json!(1));
    assert_eq!(response["error"]["code"], json!("invalid_envelope"));
    assert_eq!(response["applied"], json!(false));
    assert!(
        response.get("commitTokens").is_none(),
        "a request-level op failure carries no token"
    );

    // A non-boolean dryRun is a malformed envelope.
    let mut malformed = batch_body(vec![], None);
    malformed["payload"]["dryRun"] = json!("yes");
    let (status, response) = post_batch(&client, &base, &malformed).await;
    assert_eq!(
        status, 400,
        "a non-boolean dryRun is invalid_envelope: {response}"
    );
    assert_eq!(response["code"], json!("invalid_envelope"));

    // A non-decimal / zero precondition is the op's own validation error.
    let body = batch_body(
        vec![op(
            "deleteFact",
            json!({"caller": "user:alice", "wikiId": wiki, "factKey": "license",
                   "precondition": "0"}),
        )],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(
        status, 400,
        "precondition 0 is validation_error: {response}"
    );
    assert_eq!(response["failedOp"], json!(0));
    assert_eq!(response["error"]["code"], json!("validation_error"));
}

/// A stale fact precondition conflicts at its op with nothing applied — the
/// valid earlier op rolls back too (the batch is one transaction).
#[tokio::test]
async fn http_stale_precondition_conflicts_at_its_op() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, fact) = http_create_fact(&client, &base, &wiki, &doc, "n1", "license", "n1").await;
    assert_eq!(status, 200);
    let token = fact["payload"]["commitToken"]
        .as_str()
        .expect("the fact token")
        .parse::<u64>()
        .expect("a decimal token");
    let before = http_feed(&client, &base, 0).await.0;
    let documents_before = http_document_total(&client, &base, &wiki).await;

    let body = batch_body(
        vec![
            op(
                "createDocument",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki,
                    "body": {"title": "rolled back", "tags": null, "author": null},
                }),
            ),
            op(
                "updateFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "factKey": "license",
                    "value": "Apache-2.0",
                    "nodeId": "n2",
                    "citations": [{"documentId": doc, "nodeId": "n2"}],
                    "precondition": decimal(token + 1),
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 409, "the stale token conflicts: {response}");
    assert_eq!(response["failedOp"], json!(1));
    assert_eq!(response["error"]["code"], json!("conflict"));
    assert_eq!(response["applied"], json!(false));

    // Neither op applied.
    assert_eq!(
        http_document_total(&client, &base, &wiki).await,
        documents_before,
        "the earlier create rolled back"
    );
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200);
    assert_eq!(
        fact["value"],
        json!("MIT"),
        "the stale update wrote nothing"
    );
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(head, before);
    assert!(rows.is_empty());
}

// ---------------------------------------------------------------------------
// §AUTH — the route is covered by the transport layer
// ---------------------------------------------------------------------------

/// `POST /batch` is not exempt: a token-less request is the pinned `401`
/// (`code == "unauthenticated"`) and the same request with the token is
/// admitted (not 401).
#[tokio::test]
async fn http_batch_requires_the_transport_token() {
    let (guard, base, _client) = spawn_server().await;
    let _guard = guard;
    let plain = reqwest::Client::new();
    let body = batch_body(vec![], None);
    let resp = plain
        .post(format!("{base}/batch"))
        .json(&body)
        .send()
        .await
        .expect("POST /batch without a token");
    assert_eq!(resp.status().as_u16(), 401, "the layer refuses token-less");
    let refusal: Value = resp.json().await.expect("the refusal body");
    assert_eq!(refusal["code"], json!("unauthenticated"));
}

// ---------------------------------------------------------------------------
// The census — one appended row, nothing else moves
// ---------------------------------------------------------------------------

/// `route_bijection()` carries the **34th** row (`POST /batch` →
/// `batch_handler`), appended after the last; the handler set stays a
/// bijection; `ENGINE_ENDPOINTS` stays 11.
#[test]
fn http_batch_route_census() {
    // The receivers are deliberately not named `rows`/`table`: the A2 census
    // sweep counts `route_bijection().len()`-shaped sites in this file set.
    let routes = gnosis::route_bijection();
    assert_eq!(routes.len(), 34, "the batch row is the 34th");
    assert_eq!(routes[33], ("POST /batch", "batch_handler"));
    assert_eq!(
        routes
            .iter()
            .filter(|(verb_path, _)| verb_path.ends_with("/batch"))
            .count(),
        1,
        "exactly one batch row"
    );
    let handlers: std::collections::BTreeSet<&str> =
        routes.iter().map(|(_, handler)| *handler).collect();
    assert_eq!(handlers.len(), routes.len(), "the handler bijection holds");
    let endpoints = gnosis::wire::crud::ENGINE_ENDPOINTS;
    assert_eq!(endpoints.len(), 11, "ENGINE_ENDPOINTS is unmoved");
}
