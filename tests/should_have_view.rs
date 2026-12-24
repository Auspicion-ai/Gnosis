//! **`ONTOLOGY-SHOULD-HAVE` unit 2 — the incomplete view and the evaluation.**
//!
//! Authority: `docs/specs/ontology-should-have-review.md` — the 47 clauses,
//! decisions D3-1…D3-10, errata **E1** (§13) and **E2** (§14), and §13.1's unit
//! boundary. Unit 1 (the six record routes) is landed; this target declares rules
//! and waivers through those routes and reads the derived view at
//! **`GET /wikis/:id/incomplete`** (row **41** per E1-11).
//!
//! The cells are one-per-testable-clause, named after the clause they pin. What
//! each carries is in its doc comment. The four groups are: the item shape and
//! the four-term score (SH-20/SH-21/SH-24/SH-41), the citation term and the
//! fiat exclusion (SH-9/SH-10/SH-22), the three violation predicates (SH-13/
//! SH-14/SH-16), ordering/paging/filters (SH-25…SH-31), the aggregates and
//! waiver suppression (SH-42/SH-43 as consumed here, SH-46), and the
//! derived-on-read / read-writes-nothing pair (SH-17, SH-18, SH-26).
//!
//! **Clauses with no cell here, and why** (so their absence is not read as a
//! coverage gap):
//!
//! * **SH-32** — "no per-candidate reads" is a property of the engine's read
//!   *plan*; it is not observable through the HTTP surface, which sees one
//!   response either way. It is pinned by the unit's review, not by a wire cell.
//! * **SH-45**'s `false` half (`typeResolvable:false`) — `false` requires a
//!   custom type that is **absent** or **`deprecated`**, and v1 exposes **no
//!   route** that produces either (the hard-remove/rename paths are store-level
//!   M1/M2, erratum E1-8). No cell is written and no seam is invented.
//! * **SH-47** — the measured-cost obligation is a **DONE-row deliverable** (a
//!   stated candidate count, a stated live-waiver count and a measurement), not
//!   a wire assertion.
//!
//! Harness idiom (spawn, bearer token, envelope, SSE feed read) is copied from
//! `tests/batched_writes.rs`.

use std::collections::BTreeSet;
use std::io::BufRead;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde_json::{json, Value};

// ---------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------

/// The compiled server binary (Cargo sets this once the `[[bin]]` exists).
const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");

/// §AUTH §7.3 — the hand-over frame's fixed prefix.
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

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

fn envelope(method: &str, args: Value) -> Value {
    json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"method": method, "args": args},
    })
}

fn authorship() -> Value {
    json!({"source": "Human", "authority": "HumanSenior"})
}

fn batch_body(operations: Vec<Value>) -> Value {
    json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"operations": operations, "atomic": true},
    })
}

fn op(method: &str, args: Value) -> Value {
    json!({"method": method, "args": args})
}

/// The node arm of SH-4.
fn node_subject(document_id: &str, node_id: &str) -> Value {
    json!({"subjectKind": "node", "documentId": document_id, "nodeId": node_id})
}

/// The fact arm of SH-4 (the canonical identity, never the `fact-<key>` handle).
fn fact_subject(wiki_id: &str, fact_key: &str) -> Value {
    json!({"subjectKind": "fact", "wikiId": wiki_id, "factKey": fact_key})
}

/// One authored graph node (the struct's own serde shape — snake_case).
fn node(document_id: &str, node_id: &str, kind: &str, value: Option<&str>) -> Value {
    json!({
        "document_id": document_id,
        "node_id": node_id,
        "kind": kind,
        "value": value,
        "fact_key": null,
        "target": null,
    })
}

/// One authored graph edge, state left unstated so the engine derives it
/// (§4.4.2): `link` ⇒ `Resolved`/`Broken`, `embed` ⇒ `Fresh`/`Stale`, a
/// value-carrying `crosslink` ⇒ `Fresh`/`Stale`, a pointer-only one ⇒
/// `Resolved`/`Broken`.
fn edge(
    source_doc: &str,
    source_node: &str,
    target_doc: &str,
    target_node: &str,
    kind: &str,
) -> Value {
    json!({
        "source": [source_doc, source_node],
        "target": [target_doc, target_node],
        "kind": kind,
        "state": null,
        "cross_wiki": false,
        "relation_type": null,
    })
}

/// A cross-wiki edge whose state stays `null` (the derived pass skips a
/// `cross_wiki` edge, so an unstated state is stored as unknown — the `null`
/// half of SH-16's violation predicate).
fn cross_wiki_edge(
    source_doc: &str,
    source_node: &str,
    target_doc: &str,
    target_node: &str,
    kind: &str,
) -> Value {
    json!({
        "source": [source_doc, source_node],
        "target": [target_doc, target_node],
        "kind": kind,
        "state": null,
        "cross_wiki": true,
        "relation_type": null,
    })
}

/// A `Relation` edge (the triple's peer relation — P in SH-41).
fn relation_edge(
    source_doc: &str,
    source_node: &str,
    target_doc: &str,
    target_node: &str,
) -> Value {
    json!({
        "source": [source_doc, source_node],
        "target": [target_doc, target_node],
        "kind": "Relation",
        "state": null,
        "cross_wiki": false,
        "relation_type": null,
    })
}

/// A `Member` edge (community → member, SH-22/SH-41's M).
fn member_edge(
    community_doc: &str,
    community_node: &str,
    member_doc: &str,
    member_node: &str,
) -> Value {
    json!({
        "source": [community_doc, community_node],
        "target": [member_doc, member_node],
        "kind": "Member",
        "state": null,
        "cross_wiki": false,
        "relation_type": null,
    })
}

struct Api {
    _guard: ServerGuard,
    base: String,
    client: reqwest::Client,
}

impl Api {
    async fn spawn() -> Api {
        let port = free_port();
        #[allow(clippy::zombie_processes)]
        let mut child = Command::new(SERVER_BIN)
            .arg("--port")
            .arg(port.to_string())
            // Hermeticity: a machine with the durable knob set must not write
            // this test's reads into a real path.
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
                    return Api {
                        _guard: ServerGuard(child),
                        base,
                        client,
                    };
                }
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("gnosis-server did not become ready on {base}");
    }

    async fn post(&self, path: &str, body: &Value) -> (u16, Value) {
        let resp = self
            .client
            .post(format!("{}{}", self.base, path))
            .json(body)
            .send()
            .await
            .unwrap_or_else(|e| panic!("POST {path}: {e}"));
        let status = resp.status().as_u16();
        let text = resp.text().await.expect("the response body");
        let value = if text.trim().is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text)
                .unwrap_or_else(|e| panic!("POST {path} must answer JSON ({e}): {text}"))
        };
        (status, value)
    }

    async fn get(&self, path: &str) -> (u16, Value) {
        let resp = self
            .client
            .get(format!("{}{}", self.base, path))
            .send()
            .await
            .unwrap_or_else(|e| panic!("GET {path}: {e}"));
        let status = resp.status().as_u16();
        let text = resp.text().await.expect("the response body");
        // A missing route answers an empty body; keep the status the red set is
        // about instead of failing on the parse.
        let value = if text.trim().is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text).unwrap_or(Value::String(text))
        };
        (status, value)
    }

    async fn wiki(&self, name: &str) -> String {
        let (status, response) = self
            .post(
                "/wikis",
                &envelope("createWiki", json!({"caller": "user:alice", "name": name})),
            )
            .await;
        assert_eq!(status, 200, "createWiki: {response}");
        response["payload"]["result"]["wiki_id"]
            .as_str()
            .expect("the wiki id")
            .to_string()
    }

    /// A document with no body (revision 0). Used for citation targets and
    /// link endpoints whose content is irrelevant.
    async fn doc(&self, wiki: &str, title: &str, tags: Option<&[&str]>) -> String {
        let tags = match tags {
            Some(tags) => json!(tags),
            None => Value::Null,
        };
        let (status, response) = self
            .post(
                "/documents",
                &envelope(
                    "createDocument",
                    json!({
                        "caller": "user:alice",
                        "wikiId": wiki,
                        "body": {"title": title, "tags": tags, "author": null},
                    }),
                ),
            )
            .await;
        assert_eq!(status, 200, "createDocument {title}: {response}");
        response["payload"]["result"]["document_id"]
            .as_str()
            .expect("the document id")
            .to_string()
    }

    /// Replace a document's graph, adding the one doc-head and one doc-end the
    /// validator requires (`ROOT → first`, `last → END`).
    async fn set_graph(
        &self,
        document_id: &str,
        nodes: Vec<Value>,
        extra_edges: Vec<Value>,
        base_revision: u64,
    ) -> Value {
        assert!(!nodes.is_empty(), "a graph needs at least one node");
        let first = nodes[0]["node_id"].as_str().expect("node id").to_string();
        let last = nodes[nodes.len() - 1]["node_id"]
            .as_str()
            .expect("node id")
            .to_string();
        let mut edges = vec![edge(document_id, "ROOT", document_id, &first, "DocHead")];
        edges.extend(extra_edges);
        edges.push(edge(document_id, &last, document_id, "END", "DocEnd"));
        let (status, response) = self
            .post(
                &format!("/documents/{document_id}/update"),
                &envelope(
                    "updateDocument",
                    json!({
                        "caller": "user:alice",
                        "documentId": document_id,
                        "body": {
                            "base_revision": base_revision,
                            "graph": {"nodes": nodes, "edges": edges},
                            "title": null,
                            "tags": null,
                        },
                    }),
                ),
            )
            .await;
        assert_eq!(status, 200, "updateDocument {document_id}: {response}");
        response
    }

    /// Create a document and author the given `(nodeId, kind, value)` nodes.
    async fn doc_with(
        &self,
        wiki: &str,
        title: &str,
        tags: Option<&[&str]>,
        nodes: &[(&str, &str, Option<&str>)],
    ) -> String {
        let document_id = self.doc(wiki, title, tags).await;
        let nodes: Vec<Value> = nodes
            .iter()
            .map(|(id, kind, value)| node(&document_id, id, kind, *value))
            .collect();
        self.set_graph(&document_id, nodes, vec![], 0).await;
        document_id
    }

    /// A document whose one content node links to `target` with `kind`.
    async fn citing(
        &self,
        wiki: &str,
        title: &str,
        tags: Option<&[&str]>,
        target: (&str, &str),
        kind: &str,
        source_value: Option<&str>,
    ) -> String {
        let document_id = self.doc(wiki, title, tags).await;
        self.set_graph(
            &document_id,
            vec![node(&document_id, "src", "Content", source_value)],
            vec![edge(&document_id, "src", target.0, target.1, kind)],
            0,
        )
        .await;
        document_id
    }

    async fn declare_type(&self, wiki: &str, name: &str) {
        let (status, response) = self
            .post(
                "/ontology/types",
                &envelope(
                    "declareOntologyType",
                    json!({"caller": "user:alice", "wikiId": wiki, "entity": "node", "name": name}),
                ),
            )
            .await;
        assert_eq!(status, 200, "declareOntologyType {name}: {response}");
    }

    async fn declare_property(&self, wiki: &str, type_name: &str, name: &str, value_type: &str) {
        let (status, response) = self
            .post(
                "/ontology/properties",
                &envelope(
                    "declareOntologyProperty",
                    json!({
                        "caller": "user:alice", "wikiId": wiki, "entity": "node", "type": type_name,
                        "name": name, "valueType": value_type, "required": false,
                        "default": null,
                    }),
                ),
            )
            .await;
        assert_eq!(
            status, 200,
            "declareOntologyProperty {type_name}.{name}: {response}"
        );
    }

    async fn instance(&self, type_name: &str, document_id: &str, node_id: &str, properties: Value) {
        let (status, response) = self
            .post(
                "/ontology/instances",
                &envelope(
                    "assignOntologyInstance",
                    json!({
                        "caller": "user:alice", "entity": "node", "type": type_name,
                        "documentId": document_id, "nodeId": node_id,
                        "properties": properties,
                    }),
                ),
            )
            .await;
        assert_eq!(
            status, 200,
            "assignOntologyInstance {document_id}/{node_id}: {response}"
        );
    }

    async fn rule(
        &self,
        wiki: &str,
        key: &str,
        applies_to: Value,
        kind: &str,
        params: Value,
    ) -> Value {
        let (status, response) = self
            .post(
                &format!("/wikis/{wiki}/rules"),
                &envelope(
                    "declareRule",
                    json!({
                        "caller": "user:alice", "wikiId": wiki, "ruleKey": key,
                        "appliesTo": applies_to, "kind": kind, "params": params,
                        "severity": "should", "authorship": authorship(),
                    }),
                ),
            )
            .await;
        assert_eq!(status, 200, "declareRule {key}: {response}");
        response["payload"]["result"].clone()
    }

    async fn retire_rule(&self, wiki: &str, key: &str) {
        let (status, response) = self
            .post(
                &format!("/wikis/{wiki}/rules/{key}/retire"),
                &envelope(
                    "retireRule",
                    json!({
                        "caller": "user:alice", "wikiId": wiki, "authorship": authorship(),
                    }),
                ),
            )
            .await;
        assert_eq!(status, 200, "retireRule {key}: {response}");
    }

    async fn waiver(&self, wiki: &str, key: &str, subject: Value, reason: &str) -> Value {
        let (status, response) = self
            .post(
                &format!("/wikis/{wiki}/waivers"),
                &envelope(
                    "declareWaiver",
                    json!({
                        "caller": "user:alice", "wikiId": wiki, "ruleKey": key,
                        "subject": subject, "reason": reason, "authorship": authorship(),
                    }),
                ),
            )
            .await;
        assert_eq!(status, 200, "declareWaiver {key}: {response}");
        response["payload"]["result"].clone()
    }

    async fn retire_waiver(&self, wiki: &str, key: &str, subject: Value) {
        let (status, response) = self
            .post(
                &format!("/wikis/{wiki}/waivers/retire"),
                &envelope(
                    "retireWaiver",
                    json!({
                        "caller": "user:alice", "wikiId": wiki, "ruleKey": key,
                        "subject": subject, "authorship": authorship(),
                    }),
                ),
            )
            .await;
        assert_eq!(status, 200, "retireWaiver {key}: {response}");
    }

    async fn create_fact(
        &self,
        wiki: &str,
        home_doc: &str,
        home_node: &str,
        key: &str,
        citations: &[(&str, &str)],
    ) -> Value {
        let citations: Vec<Value> = citations
            .iter()
            .map(|(document_id, node_id)| json!({"documentId": document_id, "nodeId": node_id}))
            .collect();
        let (status, response) = self
            .post(
                "/graph/facts",
                &envelope(
                    "createFact",
                    json!({
                        "caller": "user:alice", "authorship": authorship(),
                        "wikiId": wiki, "documentId": home_doc, "nodeId": home_node,
                        "factKey": key, "value": "v", "citations": citations,
                    }),
                ),
            )
            .await;
        assert_eq!(status, 200, "createFact {key}: {response}");
        response["payload"]["result"].clone()
    }

    async fn update_fact_citations(
        &self,
        wiki: &str,
        key: &str,
        citations: &[(&str, &str)],
    ) -> Value {
        let citations: Vec<Value> = citations
            .iter()
            .map(|(document_id, node_id)| json!({"documentId": document_id, "nodeId": node_id}))
            .collect();
        let (status, response) = self
            .post(
                &format!("/graph/facts/{key}/update"),
                &envelope(
                    "updateFact",
                    json!({
                        "caller": "user:alice", "wikiId": wiki, "value": "v",
                        "citations": citations, "authorship": authorship(),
                    }),
                ),
            )
            .await;
        assert_eq!(status, 200, "updateFact {key}: {response}");
        response["payload"]["result"].clone()
    }

    async fn batch(&self, operations: Vec<Value>) -> Value {
        let (status, response) = self.post("/batch", &batch_body(operations)).await;
        assert_eq!(status, 200, "POST /batch: {response}");
        assert_eq!(
            response["payload"]["valid"],
            json!(true),
            "the batch must commit: {response}"
        );
        response["payload"].clone()
    }

    /// `GET /wikis/:id/incomplete` — the seventh route. Returns the status even
    /// when the body is not JSON (the red state today is a 404 with no body).
    async fn view(&self, wiki: &str, query: &str) -> (u16, Value) {
        self.get(&format!("/wikis/{wiki}/incomplete{query}")).await
    }

    async fn view_ok(&self, wiki: &str, query: &str) -> Value {
        let (status, body) = self.view(wiki, query).await;
        assert_eq!(status, 200, "GET /wikis/{wiki}/incomplete{query}: {body}");
        body
    }

    /// The feed head and the `(cursor, kind)` rows after `since`.
    async fn feed(&self, since: u64) -> (u64, Vec<(u64, String)>) {
        use futures::StreamExt;
        let resp = self
            .client
            .get(format!("{}/changes?since={since}", self.base))
            .send()
            .await
            .expect("GET /changes");
        assert_eq!(resp.status().as_u16(), 200, "the feed is 200");
        let mut stream = resp.bytes_stream();
        let mut text = String::new();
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
}

// ---------------------------------------------------------------------------
// Item / aggregate readers
// ---------------------------------------------------------------------------

fn key_set(value: &Value) -> BTreeSet<String> {
    value
        .as_object()
        .unwrap_or_else(|| panic!("expected an object: {value}"))
        .keys()
        .cloned()
        .collect()
}

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

fn items(view: &Value) -> &[Value] {
    view["items"]
        .as_array()
        .unwrap_or_else(|| panic!("items must be an array: {view}"))
}

fn find_node<'a>(view: &'a Value, document_id: &str, node_id: &str) -> Option<&'a Value> {
    items(view).iter().find(|item| {
        let subject = &item["subject"];
        subject["subjectKind"] == json!("node")
            && subject["documentId"] == json!(document_id)
            && subject["nodeId"] == json!(node_id)
    })
}

fn find_fact<'a>(view: &'a Value, fact_key: &str) -> Option<&'a Value> {
    items(view).iter().find(|item| {
        let subject = &item["subject"];
        subject["subjectKind"] == json!("fact") && subject["factKey"] == json!(fact_key)
    })
}

fn expect_node<'a>(view: &'a Value, document_id: &str, node_id: &str) -> &'a Value {
    find_node(view, document_id, node_id)
        .unwrap_or_else(|| panic!("expected node {document_id}/{node_id} in: {view}"))
}

fn expect_fact<'a>(view: &'a Value, fact_key: &str) -> &'a Value {
    find_fact(view, fact_key).unwrap_or_else(|| panic!("expected fact {fact_key} in: {view}"))
}

fn rule_keys(item: &Value) -> Vec<String> {
    item["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("violations must be an array: {item}"))
        .iter()
        .map(|v| v["ruleKey"].as_str().expect("ruleKey").to_string())
        .collect()
}

fn violation<'a>(item: &'a Value, rule_key: &str) -> &'a Value {
    item["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("violations must be an array: {item}"))
        .iter()
        .find(|v| v["ruleKey"] == json!(rule_key))
        .unwrap_or_else(|| panic!("expected the violation {rule_key} in: {item}"))
}

fn component(item: &Value, name: &str) -> u64 {
    item["components"][name]
        .as_u64()
        .unwrap_or_else(|| panic!("components.{name} must be an integer: {item}"))
}

fn score(item: &Value) -> f64 {
    item["score"]
        .as_f64()
        .unwrap_or_else(|| panic!("score must be a number: {item}"))
}

/// SH-25's field-wise tuple — absent fields compare equal to the empty string,
/// never a concatenated key.
fn order_key(item: &Value) -> (String, String, String, String) {
    let subject = &item["subject"];
    (
        subject["subjectKind"].as_str().unwrap_or("").to_string(),
        subject["documentId"].as_str().unwrap_or("").to_string(),
        subject["nodeId"].as_str().unwrap_or("").to_string(),
        subject["factKey"].as_str().unwrap_or("").to_string(),
    )
}

/// Order by `score` descending, then by the field-wise tuple ascending (SH-25).
fn assert_ranked(view: &Value) {
    let items = items(view);
    for window in items.windows(2) {
        let (first, second) = (&window[0], &window[1]);
        let (a, b) = (score(first), score(second));
        assert!(
            a > b || (a == b && order_key(first) < order_key(second)),
            "the page is not ranked: {:?} (score {a}) before {:?} (score {b})",
            order_key(first),
            order_key(second)
        );
    }
}

fn assert_non_negative_integer(value: &Value, what: &str) {
    assert!(
        value.as_u64().is_some(),
        "{what} must be a non-negative integer: {value}"
    );
}

fn assert_reason_names(item: &Value, rule_key: &str, numbers: &[u64]) {
    let reason = violation(item, rule_key)["reason"]
        .as_str()
        .unwrap_or_else(|| panic!("reason must be a string: {item}"));
    assert!(!reason.trim().is_empty(), "a reason is required");
    for number in numbers {
        assert!(
            reason.contains(&number.to_string()),
            "the reason must name the measured/required number {number} (L-1/SH-20): {reason:?}"
        );
    }
}

// ===========================================================================
// SH-20 — the item shape
// ===========================================================================

/// SH-20 (with E1-2): both arms carry the exact six-key item; a node item
/// carries its type and a boolean `typeResolvable`; a fact item carries `null`
/// for both; `components` is the full four-term object including zeros;
/// `violations` carries `{ruleKey, kind, measuredDocuments, reason}`.
#[tokio::test]
async fn sh20_item_shape_node_and_fact_arms() {
    let api = Api::spawn().await;
    let wiki = api.wiki("shape").await;
    api.declare_type(&wiki, "Claim").await;

    let doc = api
        .doc_with(&wiki, "home", None, &[("n1", "Content", Some("x"))])
        .await;
    api.instance("Claim", &doc, "n1", json!({})).await;

    api.rule(
        &wiki,
        "node-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;
    api.rule(
        &wiki,
        "fact-cited",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 2}),
    )
    .await;
    api.create_fact(&wiki, &doc, "n1", "k1", &[(&doc, "n1")])
        .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let node_item = expect_node(&view, &doc, "n1");
    let fact_item = expect_fact(&view, "k1");

    // The exact item field set (SH-20's "Item shape (exact)").
    assert_eq!(
        key_set(node_item),
        set(&[
            "subject",
            "type",
            "typeResolvable",
            "score",
            "components",
            "violations"
        ]),
        "the node item's field set: {node_item}"
    );
    assert_eq!(
        key_set(fact_item),
        set(&[
            "subject",
            "type",
            "typeResolvable",
            "score",
            "components",
            "violations"
        ]),
        "the fact item's field set: {fact_item}"
    );
    // The subject arms (SH-4).
    assert_eq!(
        key_set(&node_item["subject"]),
        set(&["subjectKind", "documentId", "nodeId"])
    );
    assert_eq!(
        key_set(&fact_item["subject"]),
        set(&["subjectKind", "wikiId", "factKey"])
    );
    assert_eq!(node_item["subject"], node_subject(&doc, "n1"));
    assert_eq!(fact_item["subject"], fact_subject(&wiki, "k1"));

    // `type`/`typeResolvable` per E1-2/N-7.
    assert_eq!(
        node_item["type"],
        json!("Claim"),
        "a node item carries its type"
    );
    assert_eq!(
        node_item["typeResolvable"],
        json!(true),
        "a declared custom type resolves"
    );
    assert_eq!(fact_item["type"], Value::Null);
    assert_eq!(
        fact_item["typeResolvable"],
        Value::Null,
        "a fact has no type to resolve"
    );

    // `components` is the full four-term object, zeros present.
    for item in [node_item, fact_item] {
        assert_eq!(
            key_set(&item["components"]),
            set(&[
                "citationDocuments",
                "referenceDocuments",
                "relationPeers",
                "communityMemberships"
            ]),
            "components carries all four terms: {item}"
        );
        for name in [
            "citationDocuments",
            "referenceDocuments",
            "relationPeers",
            "communityMemberships",
        ] {
            assert_non_negative_integer(&item["components"][name], name);
        }
    }
    // The fact's home is its own citation document: measured 1, score-cited 0.
    assert_eq!(component(fact_item, "citationDocuments"), 0);
    assert_eq!(score(fact_item), 0.0);

    // `violations`' field set and the measured count.
    for item in [node_item, fact_item] {
        let violations = item["violations"].as_array().expect("violations");
        assert!(!violations.is_empty());
        for v in violations {
            assert_eq!(
                key_set(v),
                set(&["ruleKey", "kind", "measuredDocuments", "reason"]),
                "a violation's field set: {v}"
            );
        }
    }
    let node_violation = violation(node_item, "node-cited");
    assert_eq!(node_violation["kind"], json!("grounded_by"));
    assert_eq!(node_violation["measuredDocuments"], json!(0));
    assert_reason_names(node_item, "node-cited", &[0, 1]);
    let fact_violation = violation(fact_item, "fact-cited");
    assert_eq!(fact_violation["measuredDocuments"], json!(1));
    assert_reason_names(fact_item, "fact-cited", &[1, 2]);
}

/// SH-20/SH-45 (E1-2): a built-in kind token is `typeResolvable:true` — its
/// enumeration never depends on the ontology registry.
#[tokio::test]
async fn sh20_builtin_kind_token_node_is_resolvable() {
    let api = Api::spawn().await;
    let wiki = api.wiki("builtin").await;
    let doc = api
        .doc_with(&wiki, "d", None, &[("c1", "Content", Some("x"))])
        .await;
    api.rule(
        &wiki,
        "content-cited",
        json!({"subjectKind": "node", "type": "Content"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_node(&view, &doc, "c1");
    assert_eq!(item["type"], json!("Content"));
    assert_eq!(
        item["typeResolvable"],
        json!(true),
        "a built-in token always resolves (E1-2)"
    );
}

// ===========================================================================
// SH-21 / SH-41 — the four-term score
// ===========================================================================

/// SH-21/SH-41: each of the four terms contributes its own weight and `score`
/// is exactly `C + 0.5·R + 0.5·P + 0.25·M` (quarter-units, ≤ two fraction
/// digits). Here `(2,1,1,2) ⇒ 2 + 0.5 + 0.5 + 0.5 = 3.5`.
#[tokio::test]
async fn sh21_each_term_contributes_to_the_weighted_sum() {
    let api = Api::spawn().await;
    let wiki = api.wiki("terms").await;
    api.declare_type(&wiki, "Claim").await;

    // The subject's own document: the subject + two community nodes.
    let doc = api
        .doc_with(
            &wiki,
            "subject",
            None,
            &[
                ("s", "Content", Some("canonical")),
                ("comm1", "Community", None),
                ("comm2", "Community", None),
            ],
        )
        .await;
    api.instance("Claim", &doc, "s", json!({})).await;

    // A peer document: one node that is (a) the target of the subject's
    // outgoing reference, (b) a relation peer, and (c) a citing document.
    let d1 = api
        .doc_with(&wiki, "peer", None, &[("p1", "Content", Some("y"))])
        .await;
    let d2 = api
        .doc_with(&wiki, "cite2", None, &[("q", "Content", Some("z"))])
        .await;

    // C = 2 (d1 and d2 link the subject), R = 1 (subject links d1), P = 1
    // (relation to d1/p1), M = 2 (two incoming Member edges).
    api.set_graph(
        &doc,
        vec![
            node(&doc, "s", "Content", Some("canonical")),
            node(&doc, "comm1", "Community", None),
            node(&doc, "comm2", "Community", None),
        ],
        vec![
            edge(&doc, "s", &d1, "p1", "Link"),
            relation_edge(&doc, "s", &d1, "p1"),
            member_edge(&doc, "comm1", &doc, "s"),
            member_edge(&doc, "comm2", &doc, "s"),
        ],
        1,
    )
    .await;
    api.set_graph(
        &d1,
        vec![
            node(&d1, "p1", "Content", Some("y")),
            node(&d1, "src", "Content", None),
        ],
        vec![edge(&d1, "src", &doc, "s", "Link")],
        1,
    )
    .await;
    api.set_graph(
        &d2,
        vec![
            node(&d2, "q", "Content", Some("z")),
            node(&d2, "src", "Content", None),
        ],
        vec![edge(&d2, "src", &doc, "s", "Link")],
        1,
    )
    .await;

    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 10}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_node(&view, &doc, "s");
    assert_eq!(component(item, "citationDocuments"), 2);
    assert_eq!(component(item, "referenceDocuments"), 1);
    assert_eq!(component(item, "relationPeers"), 1);
    assert_eq!(component(item, "communityMemberships"), 2);
    assert_eq!(score(item), 3.5, "2 + 0.5·1 + 0.5·1 + 0.25·2");
    // The rule's own measured count is the unfiltered citation count.
    assert_eq!(
        violation(item, "claim-cited")["measuredDocuments"],
        json!(2)
    );
}

/// SH-41's caps: `R`, `P` and `M` are each capped at `C`, so `(1,5,5,5)` reads
/// `(1,1,1,1)` and scores `2.25 = 1 + 0.5 + 0.5 + 0.25` — the `2.25·C` bound.
#[tokio::test]
async fn sh41_caps_bound_the_secondary_terms_at_the_citation_count() {
    let api = Api::spawn().await;
    let wiki = api.wiki("caps").await;
    api.declare_type(&wiki, "Claim").await;

    let doc = api
        .doc_with(
            &wiki,
            "subject",
            None,
            &[
                ("s", "Content", Some("v")),
                ("c1", "Community", None),
                ("c2", "Community", None),
                ("c3", "Community", None),
                ("c4", "Community", None),
                ("c5", "Community", None),
            ],
        )
        .await;
    api.instance("Claim", &doc, "s", json!({})).await;

    let mut targets = Vec::new();
    for _ in 0..5 {
        let t = api
            .doc_with(&wiki, "target", None, &[("t", "Content", Some("t"))])
            .await;
        targets.push(t);
    }

    // One citing document.
    let citing = api
        .citing(&wiki, "cite", None, (doc.as_str(), "s"), "Link", None)
        .await;
    assert!(!citing.is_empty());

    // Five outgoing references + five relation peers (the same five target docs).
    let mut edges = Vec::new();
    for t in &targets {
        edges.push(edge(&doc, "s", t, "t", "Link"));
        edges.push(relation_edge(&doc, "s", t, "t"));
    }
    for c in ["c1", "c2", "c3", "c4", "c5"] {
        edges.push(member_edge(&doc, c, &doc, "s"));
    }
    api.set_graph(
        &doc,
        vec![
            node(&doc, "s", "Content", Some("v")),
            node(&doc, "c1", "Community", None),
            node(&doc, "c2", "Community", None),
            node(&doc, "c3", "Community", None),
            node(&doc, "c4", "Community", None),
            node(&doc, "c5", "Community", None),
        ],
        edges,
        1,
    )
    .await;

    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 10}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_node(&view, &doc, "s");
    assert_eq!(component(item, "citationDocuments"), 1);
    assert_eq!(component(item, "referenceDocuments"), 1, "R is capped at C");
    assert_eq!(component(item, "relationPeers"), 1, "P is capped at C");
    assert_eq!(
        component(item, "communityMemberships"),
        1,
        "M is capped at C"
    );
    assert_eq!(score(item), 2.25, "the `2.25·C` bound");
}

/// SH-41 (M-5): a **fact's** `R`/`P`/`M` are read from its **home coordinate** —
/// one outgoing reference, one relation peer in another document, and one
/// incoming `Member` edge from a `Community` node — each capped at its `C`.
#[tokio::test]
async fn sh41_fact_home_coordinate_supplies_r_p_m() {
    let api = Api::spawn().await;
    let wiki = api.wiki("fact-terms").await;

    // The fact's home: a Content node plus the community that claims it.
    let home = api
        .doc_with(
            &wiki,
            "home",
            None,
            &[("h", "Content", Some("h")), ("comm", "Community", None)],
        )
        .await;
    let cited = api
        .doc_with(&wiki, "cited", None, &[("x", "Content", Some("x"))])
        .await;
    let target = api
        .doc_with(&wiki, "target", None, &[("t", "Content", Some("t"))])
        .await;
    let peer = api
        .doc_with(&wiki, "peer", None, &[("p", "Content", Some("p"))])
        .await;

    // The home coordinate carries the three secondary terms.
    api.set_graph(
        &home,
        vec![
            node(&home, "h", "Content", Some("h")),
            node(&home, "comm", "Community", None),
        ],
        vec![
            edge(&home, "h", &target, "t", "Link"),
            relation_edge(&home, "h", &peer, "p"),
            member_edge(&home, "comm", &home, "h"),
        ],
        1,
    )
    .await;

    // Cited by one document besides its home: `C = 1` (the home is the own doc).
    api.create_fact(&wiki, &home, "h", "k", &[(&home, "h"), (&cited, "x")])
        .await;

    api.rule(
        &wiki,
        "fact-by-3",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 3}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_fact(&view, "k");
    assert_eq!(component(item, "citationDocuments"), 1);
    assert_eq!(component(item, "referenceDocuments"), 1, "R from the home");
    assert_eq!(component(item, "relationPeers"), 1, "P from the home");
    assert_eq!(
        component(item, "communityMemberships"),
        1,
        "M from the home"
    );
    assert_eq!(score(item), 2.25, "1 + 0.5 + 0.5 + 0.25");
    // `measuredDocuments` includes the home: two distinct citing documents.
    assert_eq!(violation(item, "fact-by-3")["measuredDocuments"], json!(2));
    assert_reason_names(item, "fact-by-3", &[2, 3]);
}

/// SH-41's normative case `(0,30,10,·) ⇒ 0.0`: a subject with **no** citations
/// cannot rank whatever its other degree — the caps zero every secondary term.
///
/// The zeroed `components` follow SH-20's identity: `components` carries the
/// score's **terms**, and SH-21/SH-41 define those terms as `min(R,C)` etc., so
/// `score` is exactly their weighted sum. A raw-degree reading of `components`
/// would break that identity.
#[tokio::test]
async fn sh41_normative_case_no_citation_cannot_rank() {
    let api = Api::spawn().await;
    let wiki = api.wiki("zero").await;
    api.declare_type(&wiki, "Claim").await;

    let doc = api
        .doc_with(&wiki, "subject", None, &[("z", "Content", Some("v"))])
        .await;
    api.instance("Claim", &doc, "z", json!({})).await;

    // 30 outgoing links to 30 distinct documents, and 10 relation peers in 10 of
    // them. The targets are deliberately not authored: the reference term counts
    // targeted document ids, and `C = 0` caps it regardless.
    let mut links = Vec::new();
    let mut peers = Vec::new();
    for i in 0..30 {
        let target = api.doc(&wiki, &format!("target-{i}"), None).await;
        if i < 10 {
            api.set_graph(
                &target,
                vec![node(&target, "t", "Content", Some("t"))],
                vec![],
                0,
            )
            .await;
            peers.push(target.clone());
        }
        links.push((target, "t".to_string()));
    }
    let mut edges = Vec::new();
    for (target, node_id) in &links {
        edges.push(edge(&doc, "z", target, node_id, "Link"));
    }
    for target in &peers {
        edges.push(relation_edge(&doc, "z", target, "t"));
    }
    api.set_graph(&doc, vec![node(&doc, "z", "Content", Some("v"))], edges, 1)
        .await;

    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_node(&view, &doc, "z");
    assert_eq!(score(item), 0.0, "(0,30,10,·) ⇒ 0.0");
    assert_eq!(
        item["components"],
        json!({
            "citationDocuments": 0,
            "referenceDocuments": 0,
            "relationPeers": 0,
            "communityMemberships": 0,
        })
    );
    assert_eq!(
        violation(item, "claim-cited")["measuredDocuments"],
        json!(0)
    );
}

/// SH-41's normative case `(4,4,4,4) ⇒ 9.0` **outranking** `(8,0,0,0) ⇒ 8.0` —
/// asserted as intended (D3-4/SH-23), never as a defect.
#[tokio::test]
async fn sh41_normative_case_saturated_four_outranks_bare_eight() {
    let api = Api::spawn().await;
    let wiki = api.wiki("rank").await;
    api.declare_type(&wiki, "Claim").await;

    // A: four citations, saturated secondary terms.
    let doc_a = api
        .doc_with(
            &wiki,
            "a",
            None,
            &[
                ("a", "Content", Some("av")),
                ("m1", "Community", None),
                ("m2", "Community", None),
                ("m3", "Community", None),
                ("m4", "Community", None),
            ],
        )
        .await;
    api.instance("Claim", &doc_a, "a", json!({})).await;

    // B: eight citations, no secondary degree.
    let doc_b = api
        .doc_with(&wiki, "b", None, &[("b", "Content", Some("bv"))])
        .await;
    api.instance("Claim", &doc_b, "b", json!({})).await;

    // Eight citing documents; the first four also serve A's reference/peer terms.
    let mut citing_docs = Vec::new();
    for i in 0..8 {
        let d = api
            .doc_with(
                &wiki,
                &format!("x{i}"),
                None,
                &[("x", "Content", Some("x")), ("src", "Content", None)],
            )
            .await;
        let mut targets = vec![(doc_a.as_str(), "a"), (doc_b.as_str(), "b")];
        if i >= 4 {
            targets = vec![(doc_b.as_str(), "b")];
        }
        let edges: Vec<Value> = targets
            .iter()
            .map(|(target_doc, target_node)| edge(&d, "src", target_doc, target_node, "Link"))
            .collect();
        api.set_graph(
            &d,
            vec![
                node(&d, "x", "Content", Some("x")),
                node(&d, "src", "Content", None),
            ],
            edges,
            1,
        )
        .await;
        citing_docs.push(d);
    }

    // A's outgoing references + relation peers (the first four docs) and its
    // four community memberships.
    let mut a_edges = Vec::new();
    for d in citing_docs.iter().take(4) {
        a_edges.push(edge(&doc_a, "a", d, "x", "Link"));
        a_edges.push(relation_edge(&doc_a, "a", d, "x"));
    }
    for m in ["m1", "m2", "m3", "m4"] {
        a_edges.push(member_edge(&doc_a, m, &doc_a, "a"));
    }
    api.set_graph(
        &doc_a,
        vec![
            node(&doc_a, "a", "Content", Some("av")),
            node(&doc_a, "m1", "Community", None),
            node(&doc_a, "m2", "Community", None),
            node(&doc_a, "m3", "Community", None),
            node(&doc_a, "m4", "Community", None),
        ],
        a_edges,
        1,
    )
    .await;

    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 20}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item_a = expect_node(&view, &doc_a, "a");
    let item_b = expect_node(&view, &doc_b, "b");
    assert_eq!(
        item_a["components"],
        json!({
            "citationDocuments": 4,
            "referenceDocuments": 4,
            "relationPeers": 4,
            "communityMemberships": 4,
        }),
        "A is saturated: {item_a}"
    );
    assert_eq!(score(item_a), 9.0, "(4,4,4,4) ⇒ 4 + 2 + 2 + 1");
    assert_eq!(
        item_b["components"],
        json!({
            "citationDocuments": 8,
            "referenceDocuments": 0,
            "relationPeers": 0,
            "communityMemberships": 0,
        }),
        "B is bare: {item_b}"
    );
    assert_eq!(score(item_b), 8.0);
    assert_eq!(
        order_key(&items(&view)[0]).2,
        "a",
        "the saturated four-citation subject ranks first: {view}"
    );
    assert_ranked(&view);
}

/// SH-24 — the worked arithmetic on the fact arm: `home + 10 decisions ⇒ C=10`,
/// `score 10.0`, `measuredDocuments 11`; the home-only fact measures 1 and
/// scores 0.0 while still satisfying `grounded_by 1` (the B-1 fix).
#[tokio::test]
async fn sh24_worked_arithmetic_on_the_fact_arm() {
    let api = Api::spawn().await;
    let wiki = api.wiki("fact-arithmetic").await;

    let home = api
        .doc_with(
            &wiki,
            "home",
            None,
            &[("h", "Content", Some("h")), ("h2", "Content", Some("h2"))],
        )
        .await;

    let mut decisions = Vec::new();
    for i in 0..10 {
        let d = api
            .doc_with(
                &wiki,
                &format!("decision-{i}"),
                None,
                &[("x", "Content", Some("x"))],
            )
            .await;
        decisions.push(d);
    }

    api.create_fact(&wiki, &home, "h", "license", &[(&home, "h")])
        .await;
    let mut citations: Vec<(&str, &str)> = vec![(&home, "h")];
    for d in &decisions {
        citations.push((d, "x"));
    }
    api.update_fact_citations(&wiki, "license", &citations)
        .await;
    api.create_fact(&wiki, &home, "h2", "home-only", &[(&home, "h2")])
        .await;

    for (key, min) in [("fact-by-1", 1), ("fact-by-10", 10), ("fact-by-12", 12)] {
        api.rule(
            &wiki,
            key,
            json!({"subjectKind": "fact"}),
            "grounded_by",
            json!({"minDistinctDocuments": min}),
        )
        .await;
    }

    let view = api.view_ok(&wiki, "?limit=50").await;
    let cited = expect_fact(&view, "license");
    let home_only = expect_fact(&view, "home-only");

    // The 10-decision fact: 11 citing documents, 10 score-cited, 10.0.
    assert_eq!(component(cited, "citationDocuments"), 10);
    assert_eq!(score(cited), 10.0);
    assert_eq!(rule_keys(cited), vec!["fact-by-12".to_string()]);
    assert_eq!(
        violation(cited, "fact-by-12")["measuredDocuments"],
        json!(11)
    );
    assert_reason_names(cited, "fact-by-12", &[11, 12]);

    // The home-only fact: measured 1 (satisfies `grounded_by 1`), scores 0.0.
    assert_eq!(component(home_only, "citationDocuments"), 0);
    assert_eq!(score(home_only), 0.0);
    let keys = rule_keys(home_only);
    assert!(
        !keys.contains(&"fact-by-1".to_string()),
        "the home document satisfies `grounded_by 1` (the B-1 fix): {home_only}"
    );
    assert_eq!(
        keys,
        vec!["fact-by-10".to_string(), "fact-by-12".to_string()]
    );
    assert_eq!(
        violation(home_only, "fact-by-10")["measuredDocuments"],
        json!(1)
    );

    // The citation-dominant order: 10.0 above 0.0.
    assert_ranked(&view);
    assert_eq!(order_key(&items(&view)[0]).3, "license");
}

// ===========================================================================
// SH-22 / §4.4 — the citation term and the fiat exclusion
// ===========================================================================

/// SH-14(SH-22): `grounded_by` counts **distinct citing documents** — ten
/// citations from one document count once.
#[tokio::test]
async fn sh22_ten_citations_from_one_document_count_once() {
    let api = Api::spawn().await;
    let wiki = api.wiki("dedup").await;
    api.declare_type(&wiki, "Claim").await;

    let doc = api
        .doc_with(&wiki, "subject", None, &[("s", "Content", Some("v"))])
        .await;
    api.instance("Claim", &doc, "s", json!({})).await;

    // One citing document with ten source nodes, each linking the subject.
    let citing = api.doc(&wiki, "ten-citations", None).await;
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for i in 0..10 {
        let id = format!("src{i}");
        nodes.push(node(&citing, &id, "Content", None));
        edges.push(edge(&citing, &id, &doc, "s", "Link"));
    }
    api.set_graph(&citing, nodes, edges, 0).await;

    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 2}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_node(&view, &doc, "s");
    assert_eq!(
        component(item, "citationDocuments"),
        1,
        "ten nodes citing from one document are one citing document"
    );
    assert_eq!(
        violation(item, "claim-cited")["measuredDocuments"],
        json!(1)
    );
    assert_reason_names(item, "claim-cited", &[1, 2]);
}

/// SH-22 (L-6): the citing set is a **union deduped by document**, so a document
/// that both owns a citation pair of the fact **and** links to the subject's home
/// counts **once** — never twice.
#[tokio::test]
async fn sh22_one_document_citing_twice_counts_once() {
    let api = Api::spawn().await;
    let wiki = api.wiki("dedup-sources").await;

    let home = api
        .doc_with(&wiki, "home", None, &[("h", "Content", Some("h"))])
        .await;
    // One document with a citation pair **and** a reference edge into the home.
    let both = api
        .doc_with(&wiki, "both", None, &[("x", "Content", Some("x"))])
        .await;
    api.set_graph(
        &both,
        vec![node(&both, "x", "Content", Some("x"))],
        vec![edge(&both, "x", &home, "h", "Link")],
        1,
    )
    .await;

    api.create_fact(&wiki, &home, "h", "k", &[(&home, "h"), (&both, "x")])
        .await;

    api.rule(
        &wiki,
        "fact-by-3",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 3}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_fact(&view, "k");
    assert_eq!(
        component(item, "citationDocuments"),
        1,
        "the pair and the edge name one document: one score citation"
    );
    assert_eq!(
        violation(item, "fact-by-3")["measuredDocuments"],
        json!(2),
        "home + `both`, counted once, not three"
    );
    assert_reason_names(item, "fact-by-3", &[2, 3]);
}

/// SH-22/§4.4 item 2: a node's **own document** is excluded from both the score
/// count and the measured count.
#[tokio::test]
async fn sh22_own_document_is_excluded_for_a_node() {
    let api = Api::spawn().await;
    let wiki = api.wiki("own-doc").await;
    api.declare_type(&wiki, "Claim").await;

    let doc = api
        .doc_with(
            &wiki,
            "subject",
            None,
            &[("s", "Content", Some("v")), ("own", "Content", None)],
        )
        .await;
    api.instance("Claim", &doc, "s", json!({})).await;
    // A second node in the subject's own document links it.
    api.set_graph(
        &doc,
        vec![
            node(&doc, "s", "Content", Some("v")),
            node(&doc, "own", "Content", None),
        ],
        vec![edge(&doc, "own", &doc, "s", "Link")],
        1,
    )
    .await;
    // One genuine citing document.
    let other = api
        .citing(&wiki, "other", None, (doc.as_str(), "s"), "Link", None)
        .await;
    assert!(!other.is_empty());

    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 2}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_node(&view, &doc, "s");
    assert_eq!(
        component(item, "citationDocuments"),
        1,
        "own document excluded"
    );
    assert_eq!(
        violation(item, "claim-cited")["measuredDocuments"],
        json!(1),
        "own document excluded from the measured count too"
    );
}

/// SH-24/§4.4 item 2: for a **fact** the measured count **includes** the home
/// document while the score count excludes it.
#[tokio::test]
async fn sh22_fact_measured_count_includes_the_home_document() {
    let api = Api::spawn().await;
    let wiki = api.wiki("fact-home").await;
    let home = api
        .doc_with(&wiki, "home", None, &[("h", "Content", Some("h"))])
        .await;
    api.create_fact(&wiki, &home, "h", "k1", &[(&home, "h")])
        .await;

    api.rule(
        &wiki,
        "by-1",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;
    api.rule(
        &wiki,
        "by-2",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 2}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_fact(&view, "k1");
    assert_eq!(
        component(item, "citationDocuments"),
        0,
        "home excluded from the score term"
    );
    assert_eq!(
        violation(item, "by-2")["measuredDocuments"],
        json!(1),
        "home included in the measured count"
    );
    assert_eq!(rule_keys(item), vec!["by-2".to_string()]);
    assert_eq!(score(item), 0.0);
}

/// SH-22(a): `citingDocs` is a union over `link`, `embed` **and** `crosslink`
/// edges whose target is the subject.
#[tokio::test]
async fn sh22_citation_union_covers_link_embed_and_crosslink() {
    let api = Api::spawn().await;
    let wiki = api.wiki("union").await;
    api.declare_type(&wiki, "Claim").await;

    let doc = api
        .doc_with(
            &wiki,
            "subject",
            None,
            &[("s", "Content", Some("canonical"))],
        )
        .await;
    api.instance("Claim", &doc, "s", json!({})).await;

    api.citing(&wiki, "link", None, (doc.as_str(), "s"), "Link", None)
        .await;
    api.citing(
        &wiki,
        "embed",
        None,
        (doc.as_str(), "s"),
        "Embed",
        Some("canonical"),
    )
    .await;
    api.citing(
        &wiki,
        "cross",
        None,
        (doc.as_str(), "s"),
        "Crosslink",
        Some("canonical"),
    )
    .await;

    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 4}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_node(&view, &doc, "s");
    assert_eq!(component(item, "citationDocuments"), 3);
    assert_eq!(
        violation(item, "claim-cited")["measuredDocuments"],
        json!(3)
    );
    assert_reason_names(item, "claim-cited", &[3, 4]);
}

/// SH-22/SH-41: membership is an **incoming `Member` edge from a `Community`
/// node** — the direction is community → member, and a non-community source
/// does not count.
///
/// Construction note: no engine route writes a `Member` edge (`declareCommunity`
/// stores its members as a property on the `:Community` row), so this cell
/// authors the edges through `updateDocument`'s graph — the graph owns its
/// edges, and the clause's definition is the edge, not the community record.
#[tokio::test]
async fn sh22_membership_counts_only_incoming_community_members() {
    let api = Api::spawn().await;
    let wiki = api.wiki("membership").await;
    api.declare_type(&wiki, "Claim").await;

    let doc = api
        .doc_with(
            &wiki,
            "subject",
            None,
            &[
                ("s", "Content", Some("v")),
                ("c1", "Community", None),
                ("c2", "Community", None),
                ("c3", "Community", None),
                ("c4", "Community", None),
                ("c5", "Community", None),
                ("not-a-community", "Content", None),
            ],
        )
        .await;
    api.instance("Claim", &doc, "s", json!({})).await;

    // Four citing documents -> C = 4 so the membership term is not capped away.
    for i in 0..4 {
        api.citing(
            &wiki,
            &format!("cite{i}"),
            None,
            (doc.as_str(), "s"),
            "Link",
            None,
        )
        .await;
    }

    // Four incoming Member edges from Community nodes; one incoming Member edge
    // from a Content node (must not count); one outgoing Member edge (must not
    // count — the subject is the member, not the community).
    api.set_graph(
        &doc,
        vec![
            node(&doc, "s", "Content", Some("v")),
            node(&doc, "c1", "Community", None),
            node(&doc, "c2", "Community", None),
            node(&doc, "c3", "Community", None),
            node(&doc, "c4", "Community", None),
            node(&doc, "c5", "Community", None),
            node(&doc, "not-a-community", "Content", None),
        ],
        vec![
            member_edge(&doc, "c1", &doc, "s"),
            member_edge(&doc, "c2", &doc, "s"),
            member_edge(&doc, "c3", &doc, "s"),
            member_edge(&doc, "c4", &doc, "s"),
            member_edge(&doc, "not-a-community", &doc, "s"),
            member_edge(&doc, "s", &doc, "c5"),
        ],
        1,
    )
    .await;

    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 10}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_node(&view, &doc, "s");
    assert_eq!(component(item, "communityMemberships"), 4);
    assert_eq!(score(item), 5.0, "4 + 0.25·4");
}

/// SH-9/SH-10: the attestation exclusion is **set-valued over every bound
/// document** — with two approvals (one superseded) and the old attestation
/// still a citation, the fact measures **1** (its home) and scores **0.0**.
#[tokio::test]
async fn sh9_sh10_two_approvals_are_excluded_as_a_set() {
    let api = Api::spawn().await;
    let wiki = api.wiki("two-approvals").await;

    let home = api
        .doc_with(&wiki, "home", None, &[("h", "Content", Some("h"))])
        .await;
    let doc_a = api
        .doc_with(&wiki, "citation-a", None, &[("a1", "Content", Some("a"))])
        .await;
    let doc_b = api
        .doc_with(&wiki, "citation-b", None, &[("b1", "Content", Some("b"))])
        .await;

    api.create_fact(
        &wiki,
        &home,
        "h",
        "license",
        &[(&home, "h"), (&doc_a, "a1"), (&doc_b, "b1")],
    )
    .await;

    // Supersede citation A: delete its document and approve it in one batch.
    let payload = api
        .batch(vec![
            op(
                "deleteDocument",
                json!({"caller": "user:alice", "documentId": doc_a}),
            ),
            op(
                "approveFact",
                json!({
                    "caller": "user:alice", "authorship": authorship(), "wikiId": wiki,
                    "factKey": "license", "reason": "first approval",
                    "replaces": {"citation": {"documentId": doc_a, "nodeId": "a1"}},
                }),
            ),
        ])
        .await;
    let att_a = payload["results"][1]["attestation"]["document_id"]
        .as_str()
        .expect("attestation A")
        .to_string();

    // Supersede citation B the same way: the first attestation stays a citation.
    let payload = api
        .batch(vec![
            op(
                "deleteDocument",
                json!({"caller": "user:alice", "documentId": doc_b}),
            ),
            op(
                "approveFact",
                json!({
                    "caller": "user:alice", "authorship": authorship(), "wikiId": wiki,
                    "factKey": "license", "reason": "second approval",
                    "replaces": {"citation": {"documentId": doc_b, "nodeId": "b1"}},
                }),
            ),
        ])
        .await;
    let att_b = payload["results"][1]["attestation"]["document_id"]
        .as_str()
        .expect("attestation B")
        .to_string();
    assert_ne!(att_a, att_b, "two distinct attestation documents");

    // Both attestations are still citations of the fact (the superseded one too).
    let (status, fact) = api.get(&format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200, "the fact read: {fact}");
    let cited_docs: BTreeSet<String> = fact["citations"]
        .as_array()
        .expect("citations")
        .iter()
        .map(|c| c["document_id"].as_str().expect("document id").to_string())
        .collect();
    assert!(
        cited_docs.contains(&att_a),
        "the first attestation stays a citation"
    );
    assert!(cited_docs.contains(&att_b));
    assert!(cited_docs.contains(&home));

    api.rule(
        &wiki,
        "fact-cited",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 2}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_fact(&view, "license");
    assert_eq!(
        component(item, "citationDocuments"),
        0,
        "no attestation is score credit"
    );
    assert_eq!(
        violation(item, "fact-cited")["measuredDocuments"],
        json!(1),
        "home counts, both attestations do not"
    );
    assert_eq!(score(item), 0.0);
    assert_reason_names(item, "fact-cited", &[1, 2]);
}

/// SH-9: a caller-created document carrying the `attestation` **tag** has no
/// stored binding: the tag is inert and the document counts as a citation.
#[tokio::test]
async fn sh9_attestation_tag_without_a_binding_is_inert() {
    let api = Api::spawn().await;
    let wiki = api.wiki("tag-inert").await;
    let home = api
        .doc_with(&wiki, "home", None, &[("h", "Content", Some("h"))])
        .await;
    api.create_fact(&wiki, &home, "h", "k1", &[(&home, "h")])
        .await;

    // A caller-created document, tagged `attestation`, that cites the fact's home.
    api.citing(
        &wiki,
        "tagged",
        Some(&["attestation"]),
        (home.as_str(), "h"),
        "Link",
        None,
    )
    .await;

    api.rule(
        &wiki,
        "by-2",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 2}),
    )
    .await;
    api.rule(
        &wiki,
        "by-3",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 3}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_fact(&view, "k1");
    assert_eq!(
        component(item, "citationDocuments"),
        1,
        "the tagged document counts"
    );
    assert_eq!(violation(item, "by-3")["measuredDocuments"], json!(2));
    assert_eq!(rule_keys(item), vec!["by-3".to_string()]);
}

/// SH-9 (cell 8c): an attestation document bound to **another** fact is not
/// excluded for this one — it counts as one distinct citing document.
#[tokio::test]
async fn sh9_another_facts_attestation_document_still_counts() {
    let api = Api::spawn().await;
    let wiki = api.wiki("other-binding").await;

    // Fact 2 is approved; its attestation document is bound to fact 2.
    let home2 = api
        .doc_with(
            &wiki,
            "home2",
            None,
            &[("h2", "Content", Some("h2")), ("c", "Content", Some("c"))],
        )
        .await;
    api.create_fact(&wiki, &home2, "h2", "other", &[(&home2, "c")])
        .await;
    let payload = api
        .batch(vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice", "documentId": home2,
                    "body": {
                        "base_revision": 1,
                        "graph": {"nodes": [node(&home2, "h2", "Content", Some("h2"))],
                                  "edges": [edge(&home2, "ROOT", &home2, "h2", "DocHead"),
                                            edge(&home2, "h2", &home2, "END", "DocEnd")]},
                        "title": null, "tags": null,
                    },
                }),
            ),
            op(
                "approveFact",
                json!({
                    "caller": "user:alice", "authorship": authorship(), "wikiId": wiki,
                    "factKey": "other", "reason": "approved",
                    "replaces": {"citation": {"documentId": home2, "nodeId": "c"}},
                }),
            ),
        ])
        .await;
    let attestation_doc = payload["results"][1]["attestation"]["document_id"]
        .as_str()
        .expect("the attestation document")
        .to_string();

    // Fact 1 is cited by that attestation document.
    let home1 = api
        .doc_with(&wiki, "home1", None, &[("h1", "Content", Some("h1"))])
        .await;
    api.create_fact(
        &wiki,
        &home1,
        "h1",
        "target",
        &[(&attestation_doc, "attestation")],
    )
    .await;

    api.rule(
        &wiki,
        "by-2",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 2}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_fact(&view, "target");
    assert_eq!(
        component(item, "citationDocuments"),
        1,
        "another fact's attestation document is an ordinary citing document here"
    );
    assert_eq!(violation(item, "by-2")["measuredDocuments"], json!(1));
}

// ===========================================================================
// SH-16 — the violation predicates
// ===========================================================================

/// SH-12/SH-16: `required_property` — absent ⇒ violated; blank with
/// `nonEmpty:true` ⇒ violated; blank with `nonEmpty` absent (evaluation default
/// false) ⇒ satisfied; non-blank ⇒ satisfied.
#[tokio::test]
async fn sh16_required_property_absent_blank_and_present() {
    let api = Api::spawn().await;
    let wiki = api.wiki("required-property").await;
    api.declare_type(&wiki, "Note").await;
    api.declare_property(&wiki, "Note", "summary", "string")
        .await;

    let doc = api
        .doc_with(
            &wiki,
            "notes",
            None,
            &[
                ("n-absent", "Content", Some("a")),
                ("n-blank", "Content", Some("b")),
                ("n-ok", "Content", Some("c")),
            ],
        )
        .await;
    api.instance("Note", &doc, "n-absent", json!({})).await;
    api.instance("Note", &doc, "n-blank", json!({"summary": "   "}))
        .await;
    api.instance("Note", &doc, "n-ok", json!({"summary": "present"}))
        .await;

    api.rule(
        &wiki,
        "prop-summary",
        json!({"subjectKind": "node", "type": "Note"}),
        "required_property",
        json!({"property": "summary"}),
    )
    .await;
    api.rule(
        &wiki,
        "prop-summary-nonempty",
        json!({"subjectKind": "node", "type": "Note"}),
        "required_property",
        json!({"property": "summary", "nonEmpty": true}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    assert!(
        find_node(&view, &doc, "n-ok").is_none(),
        "a non-blank value satisfies both rules: {view}"
    );

    let absent = expect_node(&view, &doc, "n-absent");
    assert_eq!(
        rule_keys(absent),
        vec![
            "prop-summary".to_string(),
            "prop-summary-nonempty".to_string()
        ],
        "violations are ruleKey-ascending"
    );
    for v in absent["violations"].as_array().expect("violations") {
        assert!(
            v["reason"].as_str().is_some_and(|r| r.contains("summary")),
            "the reason names the property (L-1): {v}"
        );
        // E3-1/M-3: a non-document predicate counts no citing document, so
        // `measuredDocuments` is 0 — present and zero, never the property's own
        // count (which lives in the reason).
        assert_eq!(
            v["measuredDocuments"],
            json!(0),
            "E3-1: measuredDocuments is 0 on required_property: {v}"
        );
    }

    let blank = expect_node(&view, &doc, "n-blank");
    assert_eq!(
        rule_keys(blank),
        vec!["prop-summary-nonempty".to_string()],
        "a blank value satisfies `nonEmpty:false` and violates `nonEmpty:true`: {blank}"
    );

    assert_eq!(view["total"], json!(2));
    assert_eq!(view["candidates"], json!(3));
}

/// SH-12/SH-16 (E4(b)): `required_property` reads the instance map of the
/// **rule's own arm type**, never the candidate's reported (lexicographically
/// first) type. A node annotated with two declared types carries **one property
/// map per type**; a rule on the non-minimal type that read the reported type's
/// map would report "not set" on a node that has the property, and — the mirror
/// — a false **complete** on a node that has it only under the minimal type.
#[tokio::test]
async fn sh16_required_property_reads_the_rule_arms_instance_map() {
    let api = Api::spawn().await;
    let wiki = api.wiki("two-types").await;
    api.declare_type(&wiki, "Alpha").await;
    api.declare_type(&wiki, "Beta").await;
    // The same property name is declared by both types (the register is keyed
    // `(entity, type, name)`, so this is two declarations); `Alpha` also declares
    // an always-present property so a rule on it can enumerate both nodes
    // without adding a violation.
    api.declare_property(&wiki, "Alpha", "summary", "string")
        .await;
    api.declare_property(&wiki, "Alpha", "alpha_only", "string")
        .await;
    api.declare_property(&wiki, "Beta", "summary", "string")
        .await;

    let doc = api
        .doc_with(
            &wiki,
            "d",
            None,
            &[
                ("on-beta", "Content", Some("b")),
                ("on-alpha", "Content", Some("a")),
            ],
        )
        .await;
    // `Alpha` < `Beta`, so `Alpha` is the reported (minimal) type. `on-beta`
    // carries `summary` only in Beta's map; `on-alpha` only in Alpha's.
    api.instance("Alpha", &doc, "on-beta", json!({"alpha_only": "x"}))
        .await;
    api.instance("Beta", &doc, "on-beta", json!({"summary": "present"}))
        .await;
    api.instance(
        "Alpha",
        &doc,
        "on-alpha",
        json!({"alpha_only": "x", "summary": "present"}),
    )
    .await;
    api.instance("Beta", &doc, "on-alpha", json!({})).await;

    // Two rules, so every node is enumerated under **both** types (the
    // candidate's type set is the rule types that named it, SH-44).
    api.rule(
        &wiki,
        "alpha-alpha-only",
        json!({"subjectKind": "node", "type": "Alpha"}),
        "required_property",
        json!({"property": "alpha_only"}),
    )
    .await;
    api.rule(
        &wiki,
        "beta-summary",
        json!({"subjectKind": "node", "type": "Beta"}),
        "required_property",
        json!({"property": "summary"}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    assert!(
        find_node(&view, &doc, "on-beta").is_none(),
        "Beta's map carries `summary`: the node is not incomplete: {view}"
    );
    let item = expect_node(&view, &doc, "on-alpha");
    assert_eq!(
        rule_keys(item),
        vec!["beta-summary".to_string()],
        "the property is present only under Alpha, so Beta's rule is violated: {item}"
    );
    assert_eq!(
        violation(item, "beta-summary")["measuredDocuments"],
        json!(0)
    );
    assert!(
        violation(item, "beta-summary")["reason"]
            .as_str()
            .is_some_and(|r| r.contains("summary")),
        "the reason names the property: {item}"
    );
    assert_eq!(view["total"], json!(1));
    // M-1's pin, exercised here: a node instantiating two types is **one**
    // subject whose reported type is the lexicographically first (`Alpha`), it is
    // counted once, and `byType` buckets it under that reported type.
    assert_eq!(item["type"], json!("Alpha"));
    assert_eq!(item["typeResolvable"], json!(true));
    assert_eq!(view["byType"], json!({"Alpha": 1}));
    assert_eq!(view["bySubjectKind"], json!({"node": 1, "fact": 0}));
    assert_eq!(view["candidates"], json!(2));
}

/// SH-13/SH-15: `grounded_by`'s `citingFilter.documentTag` filters
/// `measuredDocuments` only — `components.citationDocuments` stays unfiltered.
#[tokio::test]
async fn sh16_grounded_by_document_tag_filters_the_measured_count() {
    let api = Api::spawn().await;
    let wiki = api.wiki("doc-tag").await;
    let home = api
        .doc_with(&wiki, "home", None, &[("h", "Content", Some("h"))])
        .await;
    let d1 = api
        .doc_with(
            &wiki,
            "d1",
            Some(&["decision"]),
            &[("x", "Content", Some("1"))],
        )
        .await;
    let d2 = api
        .doc_with(
            &wiki,
            "d2",
            Some(&["decision"]),
            &[("x", "Content", Some("2"))],
        )
        .await;
    let d3 = api
        .doc_with(&wiki, "d3", None, &[("x", "Content", Some("3"))])
        .await;

    api.create_fact(
        &wiki,
        &home,
        "h",
        "k1",
        &[(&home, "h"), (&d1, "x"), (&d2, "x"), (&d3, "x")],
    )
    .await;

    api.rule(
        &wiki,
        "by-2",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 2}),
    )
    .await;
    api.rule(
        &wiki,
        "by-3-decisions",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 3, "citingFilter": {"documentTag": "decision"}}),
    )
    .await;
    api.rule(
        &wiki,
        "by-4",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 4}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_fact(&view, "k1");
    assert_eq!(rule_keys(item), vec!["by-3-decisions".to_string()]);
    assert_eq!(
        violation(item, "by-3-decisions")["measuredDocuments"],
        json!(2),
        "only the two `decision`-tagged documents count"
    );
    assert_eq!(
        component(item, "citationDocuments"),
        3,
        "the score term is not filtered"
    );
    assert_reason_names(item, "by-3-decisions", &[2, 3]);
}

/// SH-16: `reference_state` — `Stale`, `Broken` **and** `null` violate;
/// `Resolved` and `Fresh` satisfy; no selected edge is satisfied.
#[tokio::test]
async fn sh16_reference_state_stale_broken_and_null_violate() {
    let api = Api::spawn().await;
    let wiki = api.wiki("refstate").await;
    let other = api.wiki("refstate-other").await;
    api.declare_type(&wiki, "Ref").await;

    let doc = api
        .doc_with(
            &wiki,
            "subjects",
            None,
            &[
                ("r-resolved", "Content", Some("v")),
                ("r-broken", "Content", Some("v")),
                ("r-stale", "Content", Some("different")),
                ("r-fresh", "Content", Some("canonical")),
                ("r-none", "Content", Some("v")),
                ("r-null", "Content", Some("v")),
            ],
        )
        .await;
    let target = api
        .doc_with(
            &wiki,
            "target",
            None,
            &[("t", "Content", Some("canonical"))],
        )
        .await;
    let foreign = api
        .doc_with(&other, "foreign", None, &[("f", "Content", Some("f"))])
        .await;

    for n in [
        "r-resolved",
        "r-broken",
        "r-stale",
        "r-fresh",
        "r-none",
        "r-null",
    ] {
        api.instance("Ref", &doc, n, json!({})).await;
    }

    api.set_graph(
        &doc,
        vec![
            node(&doc, "r-resolved", "Content", Some("v")),
            node(&doc, "r-broken", "Content", Some("v")),
            node(&doc, "r-stale", "Content", Some("different")),
            node(&doc, "r-fresh", "Content", Some("canonical")),
            node(&doc, "r-none", "Content", Some("v")),
            node(&doc, "r-null", "Content", Some("v")),
        ],
        vec![
            edge(&doc, "r-resolved", &target, "t", "Link"), // Resolved
            edge(&doc, "r-broken", &target, "missing", "Link"), // Broken
            edge(&doc, "r-stale", &target, "t", "Embed"),   // Stale
            edge(&doc, "r-fresh", &target, "t", "Embed"),   // Fresh
            cross_wiki_edge(&doc, "r-null", &foreign, "f", "Link"), // null (cross-wiki)
        ],
        1,
    )
    .await;

    api.rule(
        &wiki,
        "ref-state",
        json!({"subjectKind": "node", "type": "Ref"}),
        "reference_state",
        json!({}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    for satisfied in ["r-resolved", "r-fresh", "r-none"] {
        assert!(
            find_node(&view, &doc, satisfied).is_none(),
            "{satisfied} is satisfied: {view}"
        );
    }
    for violated in ["r-broken", "r-stale", "r-null"] {
        let item = expect_node(&view, &doc, violated);
        assert_eq!(rule_keys(item), vec!["ref-state".to_string()]);
        assert_eq!(
            violation(item, "ref-state")["kind"],
            json!("reference_state")
        );
        // E3-1/M-3: no citing-document set of its own ⇒ `measuredDocuments` 0;
        // each of these nodes has exactly one violating reference, and the
        // reason carries both that count and the requirement.
        assert_eq!(
            violation(item, "ref-state")["measuredDocuments"],
            json!(0),
            "E3-1: measuredDocuments is 0 on reference_state: {item}"
        );
        assert_reason_names(item, "ref-state", &[1, 0]);
    }
    assert_eq!(view["total"], json!(3));
    assert_eq!(view["candidates"], json!(6));
}

/// SH-16 (N-8): a `crosslink`'s state is value-dependent, so **both** domains
/// are reachable: a value-carrying crosslink is `Fresh`/`Stale`, a pointer-only
/// one is `Resolved`/`Broken`.
#[tokio::test]
async fn sh16_crosslink_both_state_domains_are_reachable() {
    let api = Api::spawn().await;
    let wiki = api.wiki("crosslink").await;
    api.declare_type(&wiki, "XRef").await;

    let doc = api
        .doc_with(
            &wiki,
            "subjects",
            None,
            &[
                ("value-fresh", "Content", Some("same")),
                ("value-stale", "Content", Some("different")),
                ("ptr-resolved", "Content", None),
                ("ptr-broken", "Content", None),
            ],
        )
        .await;
    let target = api
        .doc_with(&wiki, "target", None, &[("t", "Content", Some("same"))])
        .await;
    for n in ["value-fresh", "value-stale", "ptr-resolved", "ptr-broken"] {
        api.instance("XRef", &doc, n, json!({})).await;
    }

    api.set_graph(
        &doc,
        vec![
            node(&doc, "value-fresh", "Content", Some("same")),
            node(&doc, "value-stale", "Content", Some("different")),
            node(&doc, "ptr-resolved", "Content", None),
            node(&doc, "ptr-broken", "Content", None),
        ],
        vec![
            edge(&doc, "value-fresh", &target, "t", "Crosslink"), // Fresh
            edge(&doc, "value-stale", &target, "t", "Crosslink"), // Stale
            edge(&doc, "ptr-resolved", &target, "t", "Crosslink"), // Resolved
            edge(&doc, "ptr-broken", &target, "missing", "Crosslink"), // Broken
        ],
        1,
    )
    .await;

    api.rule(
        &wiki,
        "xref-state",
        json!({"subjectKind": "node", "type": "XRef"}),
        "reference_state",
        json!({"edgeKinds": ["crosslink"]}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    assert!(
        find_node(&view, &doc, "value-fresh").is_none(),
        "Fresh satisfies: {view}"
    );
    assert!(
        find_node(&view, &doc, "ptr-resolved").is_none(),
        "Resolved satisfies: {view}"
    );
    expect_node(&view, &doc, "value-stale");
    expect_node(&view, &doc, "ptr-broken");
    assert_eq!(view["total"], json!(2));
}

// ===========================================================================
// SH-25 — ordering and determinism
// ===========================================================================

/// SH-25: order by `score` descending, then by the **field-wise** tuple
/// `(subjectKind, documentId, nodeId, factKey)` ascending — never a
/// concatenated key. `"fact" < "node"` and absent fields compare as `""`.
#[tokio::test]
async fn sh25_score_descending_then_field_wise_tie_break() {
    let api = Api::spawn().await;
    let wiki = api.wiki("order").await;
    api.declare_type(&wiki, "Claim").await;

    // Two documents; the first holds the high scorer, the second three tied
    // nodes (one whose nodeId contains `:` — a concatenated key would have to
    // deal with it; a document id containing `:` is not producible by any v1
    // route, so the exact collision case is not constructible here).
    let doc_a = api
        .doc_with(&wiki, "a", None, &[("high", "Content", Some("h"))])
        .await;
    let doc_b = api
        .doc_with(
            &wiki,
            "b",
            None,
            &[
                ("alpha", "Content", Some("1")),
                ("alpha:b", "Content", Some("2")),
                ("zeta", "Content", Some("3")),
            ],
        )
        .await;
    for n in ["high"] {
        api.instance("Claim", &doc_a, n, json!({})).await;
    }
    for n in ["alpha", "alpha:b", "zeta"] {
        api.instance("Claim", &doc_b, n, json!({})).await;
    }

    // The high scorer gets two citing documents (score 2.0); each tied node gets
    // one (score 1.0).
    api.citing(
        &wiki,
        "high-1",
        None,
        (doc_a.as_str(), "high"),
        "Link",
        None,
    )
    .await;
    api.citing(
        &wiki,
        "high-2",
        None,
        (doc_a.as_str(), "high"),
        "Link",
        None,
    )
    .await;
    let tie_citer = api.doc(&wiki, "tie", None).await;
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for target in ["alpha", "alpha:b", "zeta"] {
        let id = format!("src-{target}");
        nodes.push(node(&tie_citer, &id, "Content", None));
        edges.push(edge(&tie_citer, &id, &doc_b, target, "Link"));
    }
    api.set_graph(&tie_citer, nodes, edges, 0).await;

    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 10}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    assert_ranked(&view);

    let mut expected: Vec<(String, String, String)> = vec![
        ("node".into(), doc_a.clone(), "high".into()),
        ("node".into(), doc_b.clone(), "alpha".into()),
        ("node".into(), doc_b.clone(), "alpha:b".into()),
        ("node".into(), doc_b.clone(), "zeta".into()),
    ];
    expected.sort_by(|a, b| {
        let score_of = |e: &(String, String, String)| {
            if e.2 == "high" {
                2.0
            } else {
                1.0
            }
        };
        score_of(b)
            .partial_cmp(&score_of(a))
            .expect("comparable")
            .then_with(|| a.cmp(b))
    });
    let got: Vec<(String, String, String)> = items(&view)
        .iter()
        .map(|item| {
            (
                item["subject"]["subjectKind"].as_str().unwrap().to_string(),
                item["subject"]["documentId"].as_str().unwrap().to_string(),
                item["subject"]["nodeId"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        got, expected,
        "score desc, then (subjectKind, documentId, nodeId): {view}"
    );
}

/// SH-25 (L-5): at an **equal** score the cross-kind tie-break is exercised —
/// `"fact" < "node"` — so a fact subject precedes a node subject that scores the
/// same, and the tie is total (the two reads order identically).
#[tokio::test]
async fn sh25_equal_scores_order_fact_before_node() {
    let api = Api::spawn().await;
    let wiki = api.wiki("cross-kind").await;
    api.declare_type(&wiki, "Claim").await;

    // A node with one citing document: C = 1, score 1.0.
    let doc = api
        .doc_with(&wiki, "node-subject", None, &[("n", "Content", Some("v"))])
        .await;
    api.instance("Claim", &doc, "n", json!({})).await;
    api.citing(&wiki, "node-citer", None, (doc.as_str(), "n"), "Link", None)
        .await;

    // A fact with one citing document besides its home: C = 1, score 1.0.
    let home = api
        .doc_with(&wiki, "fact-home", None, &[("h", "Content", Some("h"))])
        .await;
    let cited = api
        .doc_with(&wiki, "fact-cited", None, &[("x", "Content", Some("x"))])
        .await;
    api.create_fact(&wiki, &home, "h", "k", &[(&home, "h"), (&cited, "x")])
        .await;

    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 3}),
    )
    .await;
    api.rule(
        &wiki,
        "fact-cited",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 3}),
    )
    .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    assert_ranked(&view);
    let page = items(&view);
    assert_eq!(page.len(), 2, "{view}");
    assert_eq!(score(&page[0]), score(&page[1]), "the scores are equal");
    assert_eq!(
        page[0]["subject"]["subjectKind"],
        json!("fact"),
        "`fact` < `node` at an equal score: {view}"
    );
    assert_eq!(page[1]["subject"]["subjectKind"], json!("node"));
}

/// SH-25/I-7: two identical reads over an unchanged store return the identical
/// page in the identical order.
#[tokio::test]
async fn sh25_two_reads_over_an_unchanged_store_are_identical() {
    let api = Api::spawn().await;
    let wiki = api.wiki("stable").await;
    api.declare_type(&wiki, "Claim").await;
    let doc = api
        .doc_with(
            &wiki,
            "subjects",
            None,
            &[("a", "Content", Some("1")), ("b", "Content", Some("2"))],
        )
        .await;
    for n in ["a", "b"] {
        api.instance("Claim", &doc, n, json!({})).await;
    }
    api.citing(&wiki, "c1", None, (doc.as_str(), "a"), "Link", None)
        .await;
    api.citing(&wiki, "c2", None, (doc.as_str(), "b"), "Link", None)
        .await;
    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 10}),
    )
    .await;

    let first = api.view_ok(&wiki, "?limit=1&offset=0").await;
    let second = api.view_ok(&wiki, "?limit=1&offset=0").await;
    assert_eq!(first, second, "the same read twice is byte-identical");
    assert_eq!(
        first["watermark"], second["watermark"],
        "no write happened between the reads"
    );
}

// ===========================================================================
// SH-27 / SH-28 / SH-29 — the read surface's own rules
// ===========================================================================

/// SH-28: `limit` 1..=100 (default 20), `offset` ≥ 0; out-of-range values are
/// `400 validation_error` naming the parameter.
#[tokio::test]
async fn sh28_limit_and_offset_bounds() {
    let api = Api::spawn().await;
    let wiki = api.wiki("bounds").await;
    api.declare_type(&wiki, "Claim").await;
    let doc = api
        .doc_with(&wiki, "d", None, &[("n", "Content", Some("v"))])
        .await;
    api.instance("Claim", &doc, "n", json!({})).await;
    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;

    let defaulted = api.view_ok(&wiki, "").await;
    assert_eq!(defaulted["limit"], json!(20), "limit defaults to 20");
    assert_eq!(defaulted["offset"], json!(0), "offset defaults to 0");

    for limit in ["1", "100"] {
        let (status, body) = api.view(&wiki, &format!("?limit={limit}")).await;
        assert_eq!(status, 200, "limit={limit}: {body}");
        assert_eq!(body["limit"], json!(limit.parse::<u64>().unwrap()));
    }
    // E3-4: an unparseable `limit` is the same 400 as an out-of-range one, so
    // the range and parse refusals are one loop (there is no unpinned case).
    for bad in ["0", "101", "abc", "1.5"] {
        let (status, body) = api.view(&wiki, &format!("?limit={bad}")).await;
        assert_eq!(status, 400, "limit={bad} is refused: {body}");
        assert_eq!(body["code"], json!("validation_error"), "{body}");
        assert!(
            body["message"]
                .as_str()
                .is_some_and(|m| m.contains("limit")),
            "the refusal names the parameter (L-1): {body}"
        );
    }
    for bad in ["-1", "1.5", "abc"] {
        let (status, body) = api.view(&wiki, &format!("?offset={bad}")).await;
        assert_eq!(status, 400, "offset={bad} is refused: {body}");
        assert_eq!(body["code"], json!("validation_error"), "{body}");
        assert!(
            body["message"]
                .as_str()
                .is_some_and(|m| m.contains("offset")),
            "the refusal names the parameter (L-1): {body}"
        );
    }
}

/// SH-27: `order` is a closed set of one value, `interconnectedness` (the
/// default); any other is `400 validation_error`.
#[tokio::test]
async fn sh27_order_is_a_closed_single_value() {
    let api = Api::spawn().await;
    let wiki = api.wiki("order-closed").await;

    let defaulted = api.view_ok(&wiki, "").await;
    assert_eq!(defaulted["order"], json!("interconnectedness"));
    let explicit = api.view_ok(&wiki, "?order=interconnectedness").await;
    assert_eq!(explicit["order"], json!("interconnectedness"));

    let (status, body) = api.view(&wiki, "?order=score").await;
    assert_eq!(status, 400, "an unknown order is refused: {body}");
    assert_eq!(body["code"], json!("validation_error"), "{body}");
    assert!(
        body["message"]
            .as_str()
            .is_some_and(|m| m.contains("order")),
        "the refusal names the parameter (L-1): {body}"
    );
}

/// SH-28 (N-26): an `offset` past the end is **200** with `items: []` and every
/// aggregate present — never a 404, never an error.
#[tokio::test]
async fn sh28_offset_past_the_end_is_a_valid_empty_page() {
    let api = Api::spawn().await;
    let wiki = api.wiki("past-end").await;
    api.declare_type(&wiki, "Claim").await;
    let doc = api
        .doc_with(
            &wiki,
            "subjects",
            None,
            &[("a", "Content", Some("1")), ("b", "Content", Some("2"))],
        )
        .await;
    for n in ["a", "b"] {
        api.instance("Claim", &doc, n, json!({})).await;
    }
    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;

    let baseline = api.view_ok(&wiki, "?limit=20&offset=0").await;
    let (status, past) = api.view(&wiki, "?limit=20&offset=500").await;
    assert_eq!(
        status, 200,
        "an offset past the end is a valid page: {past}"
    );
    assert_eq!(items(&past).len(), 0);
    assert_eq!(past["offset"], json!(500));
    assert_eq!(past["limit"], json!(20));
    for key in ["candidates", "total", "waived"] {
        assert_eq!(
            past[key], baseline[key],
            "aggregate {key} is over the whole evaluation"
        );
    }
    for key in ["byType", "bySubjectKind"] {
        assert_eq!(
            past[key], baseline[key],
            "aggregate {key} is over the whole evaluation"
        );
    }
    assert_eq!(baseline["total"], json!(2));
}

/// SH-29 (N-21/N-27): `type` implies `subjectKind=node`; `type` with
/// `subjectKind=fact` is a contradiction; an unknown/typo'd `type` is **400
/// naming it** (never a silent empty result).
#[tokio::test]
async fn sh29_type_filter_implies_node_and_rejects_contradictions() {
    let api = Api::spawn().await;
    let wiki = api.wiki("filters").await;
    api.declare_type(&wiki, "Claim").await;
    api.declare_type(&wiki, "Note").await;

    let doc = api
        .doc_with(
            &wiki,
            "nodes",
            None,
            &[
                ("claim", "Content", Some("1")),
                ("note", "Content", Some("2")),
            ],
        )
        .await;
    api.instance("Claim", &doc, "claim", json!({})).await;
    api.instance("Note", &doc, "note", json!({})).await;
    let home = api
        .doc_with(&wiki, "home", None, &[("h", "Content", Some("h"))])
        .await;
    api.create_fact(&wiki, &home, "h", "f1", &[(&home, "h")])
        .await;

    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 10}),
    )
    .await;
    api.rule(
        &wiki,
        "note-cited",
        json!({"subjectKind": "node", "type": "Note"}),
        "grounded_by",
        json!({"minDistinctDocuments": 10}),
    )
    .await;
    api.rule(
        &wiki,
        "fact-cited",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 10}),
    )
    .await;

    // `type=Claim` yields a single-key byType and no fact subjects.
    let claims = api.view_ok(&wiki, "?type=Claim").await;
    assert_eq!(claims["byType"], json!({"Claim": 1}));
    assert_eq!(claims["bySubjectKind"], json!({"node": 1, "fact": 0}));
    assert_eq!(claims["total"], json!(1));
    assert_eq!(claims["candidates"], json!(1));
    for item in items(&claims) {
        assert_eq!(item["type"], json!("Claim"));
        assert_eq!(item["subject"]["subjectKind"], json!("node"));
    }
    // `type=Claim&subjectKind=node` agrees with the implication.
    let agreed = api.view_ok(&wiki, "?type=Claim&subjectKind=node").await;
    assert_eq!(items(&agreed), items(&claims));

    // `subjectKind=fact` yields only facts and an empty byType.
    let facts = api.view_ok(&wiki, "?subjectKind=fact").await;
    assert_eq!(facts["byType"], json!({}));
    assert_eq!(facts["bySubjectKind"], json!({"node": 0, "fact": 1}));
    assert_eq!(facts["total"], json!(1));
    for item in items(&facts) {
        assert_eq!(item["subject"]["subjectKind"], json!("fact"));
    }

    // A contradiction is 400.
    let (status, body) = api.view(&wiki, "?type=Claim&subjectKind=fact").await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["code"], json!("validation_error"), "{body}");

    // A typo is 400 naming the unknown type (E1-7/E2, N-21).
    let (status, body) = api.view(&wiki, "?type=Cniam").await;
    assert_eq!(status, 400, "an unknown type is refused: {body}");
    assert_eq!(body["code"], json!("validation_error"), "{body}");
    assert!(
        body["message"]
            .as_str()
            .is_some_and(|m| m.contains("Cniam")),
        "the refusal names the unknown type (L-1): {body}"
    );

    // L-4: the one **known-but-unaddressable** token answers the declare path's
    // own sentence rather than the unknown-type one.
    let (status, body) = api.view(&wiki, "?type=Community").await;
    assert_eq!(status, 400, "`Community` is not addressable: {body}");
    assert_eq!(body["code"], json!("validation_error"), "{body}");
    assert!(
        body["message"].as_str().is_some_and(
            |m| m.contains("no enumerable subject set") && m.contains(":Community row")
        ),
        "the refusal reuses the declare path's wording (L-4): {body}"
    );
}

/// SH-29: the view has **no cursor** — paging is `limit` + `offset`, and a
/// changed `type`/`subjectKind`/`order` simply re-pages.
#[tokio::test]
async fn sh29_no_cursor_and_filters_repage() {
    let api = Api::spawn().await;
    let wiki = api.wiki("no-cursor").await;
    api.declare_type(&wiki, "Claim").await;
    api.declare_type(&wiki, "Note").await;
    let doc = api
        .doc_with(
            &wiki,
            "nodes",
            None,
            &[
                ("claim", "Content", Some("1")),
                ("note", "Content", Some("2")),
            ],
        )
        .await;
    api.instance("Claim", &doc, "claim", json!({})).await;
    api.instance("Note", &doc, "note", json!({})).await;
    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 10}),
    )
    .await;
    api.rule(
        &wiki,
        "note-cited",
        json!({"subjectKind": "node", "type": "Note"}),
        "grounded_by",
        json!({"minDistinctDocuments": 10}),
    )
    .await;

    let claims = api.view_ok(&wiki, "?type=Claim&limit=1").await;
    assert!(
        claims.get("cursor").is_none(),
        "SH-29: the view has no cursor: {claims}"
    );
    assert!(
        claims["watermark"]
            .as_str()
            .is_some_and(|w| w.parse::<u64>().is_ok()),
        "the watermark is the commit at evaluation start: {claims}"
    );
    // A changed filter re-pages with the same limit/offset and no cursor.
    let notes = api.view_ok(&wiki, "?type=Note&limit=1").await;
    assert_eq!(notes["byType"], json!({"Note": 1}));
    assert_eq!(items(&claims).len(), 1);
    assert_eq!(items(&notes).len(), 1);
    assert_ne!(
        order_key(&items(&claims)[0]),
        order_key(&items(&notes)[0]),
        "the two filters page different subjects"
    );
    // A changed `order` (the one legal value) re-pages identically.
    let ordered = api
        .view_ok(&wiki, "?type=Claim&limit=1&order=interconnectedness")
        .await;
    assert_eq!(items(&ordered), items(&claims));
}

/// SH-29 (E3-3/L-7): a stray `cursor` is ignored like any unknown query param —
/// the page is the same one the same request without it returns.
#[tokio::test]
async fn sh29_a_stray_cursor_is_ignored() {
    let api = Api::spawn().await;
    let wiki = api.wiki("stray-cursor").await;
    api.declare_type(&wiki, "Claim").await;
    let doc = api
        .doc_with(
            &wiki,
            "subjects",
            None,
            &[("a", "Content", Some("1")), ("b", "Content", Some("2"))],
        )
        .await;
    for n in ["a", "b"] {
        api.instance("Claim", &doc, n, json!({})).await;
    }
    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;

    let plain = api.view_ok(&wiki, "?limit=50").await;
    let stray = api.view_ok(&wiki, "?limit=50&cursor=zzz").await;
    assert!(
        stray.get("cursor").is_none(),
        "the response still carries no cursor: {stray}"
    );
    assert_eq!(
        items(&stray),
        items(&plain),
        "a stray cursor changes no item (E3-3): {stray}"
    );
    assert_eq!(stray["total"], plain["total"]);
    assert_eq!(stray["candidates"], plain["candidates"]);
}

/// SH-31: the evaluation is complete over the candidate set — 25 incomplete
/// subjects, a 5-item window, and no cap/truncation: the pages concatenate to
/// the full ranking and every page reports the same whole-evaluation counts.
#[tokio::test]
async fn sh31_evaluation_is_complete_over_the_candidate_set() {
    let api = Api::spawn().await;
    let wiki = api.wiki("complete").await;
    api.declare_type(&wiki, "Claim").await;

    let mut names = Vec::new();
    let nodes: Vec<(String, String, Option<String>)> = (0..25)
        .map(|i| {
            let id = format!("s{i:02}");
            names.push(id.clone());
            (id, "Content".to_string(), Some("v".to_string()))
        })
        .collect();
    let borrowed: Vec<(&str, &str, Option<&str>)> = nodes
        .iter()
        .map(|(id, kind, value)| (id.as_str(), kind.as_str(), value.as_deref()))
        .collect();
    let doc = api.doc_with(&wiki, "subjects", None, &borrowed).await;
    for name in &names {
        api.instance("Claim", &doc, name, json!({})).await;
    }

    // One citing document with 25 source nodes, one per subject.
    let citer = api.doc(&wiki, "citer", None).await;
    let mut citer_nodes = Vec::new();
    let mut citer_edges = Vec::new();
    for name in &names {
        let id = format!("src-{name}");
        citer_nodes.push(node(&citer, &id, "Content", None));
        citer_edges.push(edge(&citer, &id, &doc, name, "Link"));
    }
    api.set_graph(&citer, citer_nodes, citer_edges, 0).await;

    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 10}),
    )
    .await;

    let full = api.view_ok(&wiki, "?limit=100").await;
    assert_eq!(
        full["total"],
        json!(25),
        "every candidate is evaluated: {full}"
    );
    assert_eq!(full["candidates"], json!(25));
    assert_eq!(items(&full).len(), 25, "no truncation at the page size");
    assert_ranked(&full);

    let mut paged = Vec::new();
    for offset in (0..25).step_by(5) {
        let page = api
            .view_ok(&wiki, &format!("?limit=5&offset={offset}"))
            .await;
        assert_eq!(
            page["total"],
            json!(25),
            "counts are over the whole evaluation"
        );
        assert_eq!(page["candidates"], json!(25));
        assert_eq!(items(&page).len(), 5, "the window is the requested slice");
        paged.extend(items(&page).iter().cloned());
    }
    assert_eq!(
        paged,
        items(&full),
        "the pages concatenate to the full ranking"
    );
}

// ===========================================================================
// SH-46 — the aggregates
// ===========================================================================

/// SH-46: `total`, `candidates`, `waived`, `byType`, `bySubjectKind` — the
/// invariants `total = sum(byType) + bySubjectKind.fact`, `candidates ≥ total +
/// waived`, no zero `byType` entry, no fact key in `byType`, and `byType`'s key
/// set bounded by the **live rules'** node types.
#[tokio::test]
async fn sh46_aggregates_and_their_invariants() {
    let api = Api::spawn().await;
    let wiki = api.wiki("aggregates").await;
    api.declare_type(&wiki, "Claim").await;
    api.declare_type(&wiki, "Note").await;

    let doc = api
        .doc_with(
            &wiki,
            "nodes",
            None,
            &[
                ("c1", "Content", Some("1")),
                ("c2", "Content", Some("2")),
                ("n1", "Content", Some("3")),
            ],
        )
        .await;
    for n in ["c1", "c2"] {
        api.instance("Claim", &doc, n, json!({})).await;
    }
    api.instance("Note", &doc, "n1", json!({})).await;

    let home = api
        .doc_with(&wiki, "home", None, &[("h", "Content", Some("h"))])
        .await;
    api.create_fact(&wiki, &home, "h", "f1", &[(&home, "h")])
        .await;

    for (key, applies_to) in [
        (
            "claim-cited",
            json!({"subjectKind": "node", "type": "Claim"}),
        ),
        ("note-cited", json!({"subjectKind": "node", "type": "Note"})),
        ("fact-cited", json!({"subjectKind": "fact"})),
    ] {
        api.rule(
            &wiki,
            key,
            applies_to,
            "grounded_by",
            json!({"minDistinctDocuments": 10}),
        )
        .await;
    }

    let view = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(view["total"], json!(4));
    assert_eq!(view["candidates"], json!(4));
    assert_eq!(view["waived"], json!(0));
    assert_eq!(view["byType"], json!({"Claim": 2, "Note": 1}));
    assert_eq!(view["bySubjectKind"], json!({"node": 3, "fact": 1}));

    let by_type = view["byType"].as_object().expect("byType object");
    let by_kind = view["bySubjectKind"]
        .as_object()
        .expect("bySubjectKind object");
    let type_sum: u64 = by_type.values().map(|v| v.as_u64().expect("a count")).sum();
    assert_eq!(
        type_sum + by_kind["fact"].as_u64().unwrap(),
        view["total"].as_u64().unwrap(),
        "total = sum(byType) + bySubjectKind.fact"
    );
    assert!(
        view["candidates"].as_u64().unwrap()
            >= view["total"].as_u64().unwrap() + view["waived"].as_u64().unwrap(),
        "candidates >= total + waived"
    );
    for (key, value) in by_type {
        assert_ne!(value.as_u64(), Some(0), "no zero byType entry: {key}");
        assert!(
            key == "Claim" || key == "Note",
            "byType is bounded by the live rules' node types: {key}"
        );
    }

    // Retiring the Note rule removes its type from the bound on the next read.
    api.retire_rule(&wiki, "note-cited").await;
    let after = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(after["total"], json!(3));
    assert_eq!(after["byType"], json!({"Claim": 2}));
    for key in after["byType"].as_object().expect("byType").keys() {
        assert_eq!(key, "Claim", "the retired rule's type no longer appears");
    }
}

/// SH-42/SH-46 (consumed here): a live waiver removes a suppressed subject from
/// `total` and adds it to `waived`; a retired waiver restores it on the next
/// read (SH-18).
#[tokio::test]
async fn sh46_waived_subjects_leave_total_and_count_in_waived() {
    let api = Api::spawn().await;
    let wiki = api.wiki("suppression").await;
    api.declare_type(&wiki, "Claim").await;
    let doc = api
        .doc_with(&wiki, "d", None, &[("s", "Content", Some("v"))])
        .await;
    api.instance("Claim", &doc, "s", json!({})).await;
    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;

    let before = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(before["total"], json!(1));
    assert_eq!(before["waived"], json!(0));

    api.waiver(
        &wiki,
        "claim-cited",
        node_subject(&doc, "s"),
        "accepted gap",
    )
    .await;
    let waived = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(
        waived["total"],
        json!(0),
        "the suppressed subject leaves total"
    );
    assert_eq!(waived["waived"], json!(1), "and is counted in waived");
    assert_eq!(items(&waived).len(), 0);
    assert!(
        waived["candidates"].as_u64().unwrap() >= 1,
        "the subject is still a candidate: {waived}"
    );

    api.retire_waiver(&wiki, "claim-cited", node_subject(&doc, "s"))
        .await;
    let restored = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(
        restored["total"],
        json!(1),
        "a retired waiver restores the subject"
    );
    assert_eq!(restored["waived"], json!(0));
}

/// SH-42 (N-17/E2-4): a waiver on a currently **satisfied** subject is accepted
/// and inert — it is not counted in `waived` until it suppresses something.
#[tokio::test]
async fn sh46_waiver_on_a_satisfied_subject_counts_nothing() {
    let api = Api::spawn().await;
    let wiki = api.wiki("satisfied-waiver").await;
    api.declare_type(&wiki, "Claim").await;
    let doc = api
        .doc_with(&wiki, "d", None, &[("s", "Content", Some("v"))])
        .await;
    api.instance("Claim", &doc, "s", json!({})).await;
    api.citing(&wiki, "cite", None, (doc.as_str(), "s"), "Link", None)
        .await;
    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;

    let satisfied = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(satisfied["total"], json!(0));

    api.waiver(
        &wiki,
        "claim-cited",
        node_subject(&doc, "s"),
        "standing acceptance",
    )
    .await;
    let after = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(after["total"], json!(0));
    assert_eq!(
        after["waived"],
        json!(0),
        "an inert waiver is not counted in waived (SH-42/SH-46)"
    );
}

/// SH-46: a subject with **one waived and one live** violation is incomplete —
/// it counts in `total`, not in `waived`; only when every violation is waived
/// does it move.
#[tokio::test]
async fn sh46_one_waived_and_one_live_violation_stays_in_total() {
    let api = Api::spawn().await;
    let wiki = api.wiki("partial-waiver").await;
    api.declare_type(&wiki, "Claim").await;
    let doc = api
        .doc_with(&wiki, "d", None, &[("s", "Content", Some("v"))])
        .await;
    api.instance("Claim", &doc, "s", json!({})).await;

    // One broken outgoing reference: `ref` is violated; `cited` is violated too.
    api.set_graph(
        &doc,
        vec![node(&doc, "s", "Content", Some("v"))],
        vec![edge(&doc, "s", &doc, "missing", "Link")],
        1,
    )
    .await;
    api.rule(
        &wiki,
        "cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 10}),
    )
    .await;
    api.rule(
        &wiki,
        "ref",
        json!({"subjectKind": "node", "type": "Claim"}),
        "reference_state",
        json!({}),
    )
    .await;

    api.waiver(
        &wiki,
        "cited",
        node_subject(&doc, "s"),
        "accepted citations",
    )
    .await;
    let partial = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(
        partial["total"],
        json!(1),
        "one live violation keeps it incomplete"
    );
    assert_eq!(partial["waived"], json!(0));
    let item = expect_node(&partial, &doc, "s");
    assert_eq!(rule_keys(item), vec!["ref".to_string()]);

    api.waiver(&wiki, "ref", node_subject(&doc, "s"), "accepted reference")
        .await;
    let fully_waived = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(fully_waived["total"], json!(0));
    assert_eq!(fully_waived["waived"], json!(1));
}

// ===========================================================================
// SH-19 — the empty wiki / no live rule
// ===========================================================================

/// SH-19: a wiki with **no live rule** is every-subject-complete — **200** with
/// `items: []`, `total: 0` and the other aggregates zeroed, never an error.
#[tokio::test]
async fn sh19_empty_wiki_with_no_rules_is_a_zeroed_empty_page() {
    let api = Api::spawn().await;
    let wiki = api.wiki("empty").await;
    // Content exists; the *rules* are what make a candidate set.
    api.doc_with(&wiki, "d", None, &[("n", "Content", Some("v"))])
        .await;

    let view = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(items(&view).len(), 0);
    assert_eq!(view["total"], json!(0));
    assert_eq!(view["waived"], json!(0));
    assert_eq!(view["candidates"], json!(0), "no rule, no candidate set");
    assert_eq!(view["byType"], json!({}));
    assert_eq!(view["bySubjectKind"], json!({"node": 0, "fact": 0}));
}

/// SH-37 (E1-7's unit-2 half): the seventh route's unknown wiki is **404
/// `wiki_not_found`**, the same canonical refusal as the six record routes.
#[tokio::test]
async fn sh37_unknown_wiki_is_404_wiki_not_found() {
    let api = Api::spawn().await;
    let (status, body) = api.view("wiki-does-not-exist", "?limit=20").await;
    assert_eq!(status, 404, "an unknown wiki: {body}");
    assert_eq!(body["code"], json!("wiki_not_found"), "{body}");
}

// ===========================================================================
// SH-8 / SH-9 — the fiat boundary, end to end through the real routes
// ===========================================================================

/// **SH-8/SH-9 — the clause set's headline invariant.** A fact approved by fiat
/// is **not** credited: the approval clears the hard block only, its attestation
/// document is excluded from the citation set by its stored binding, and the
/// fact remains **incomplete** under `grounded_by 1` — read through the real
/// view route. The approval also produces no waiver row (SH-42).
#[tokio::test]
async fn sh8_fiat_approval_does_not_credit_the_fact() {
    let api = Api::spawn().await;
    let wiki = api.wiki("fiat").await;

    let home = api
        .doc_with(&wiki, "home", None, &[("h", "Content", Some("home"))])
        .await;
    let cited = api
        .doc_with(
            &wiki,
            "cited",
            None,
            &[("c1", "Content", Some("c")), ("keep", "Content", Some("k"))],
        )
        .await;
    api.create_fact(&wiki, &home, "h", "license", &[(&cited, "c1")])
        .await;
    api.rule(
        &wiki,
        "fact-cited",
        json!({"subjectKind": "fact"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;

    // Before the approval the citation document satisfies the rule.
    let before = api.view_ok(&wiki, "?limit=50").await;
    assert!(
        find_fact(&before, "license").is_none(),
        "the cited fact is complete before the rewrite: {before}"
    );

    // Remove the cited node and approve the fact by fiat in one batch.
    let payload = api
        .batch(vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice", "documentId": cited,
                    "body": {
                        "base_revision": 1,
                        "graph": {"nodes": [node(&cited, "keep", "Content", Some("k"))],
                                  "edges": [edge(&cited, "ROOT", &cited, "keep", "DocHead"),
                                            edge(&cited, "keep", &cited, "END", "DocEnd")]},
                        "title": null, "tags": null,
                    },
                }),
            ),
            op(
                "approveFact",
                json!({
                    "caller": "user:alice", "authorship": authorship(), "wikiId": wiki,
                    "factKey": "license", "reason": "operator accepts by fiat",
                    "replaces": {"citation": {"documentId": cited, "nodeId": "c1"}},
                }),
            ),
        ])
        .await;
    let attestation = payload["results"][1]["attestation"]["document_id"]
        .as_str()
        .expect("the attestation document")
        .to_string();
    assert_eq!(
        payload["results"][1]["citations"][0]["document_id"],
        json!(attestation)
    );

    // The view: still incomplete under grounded_by 1, measured 0, score 0.0.
    let after = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_fact(&after, "license");
    assert_eq!(
        rule_keys(item),
        vec!["fact-cited".to_string()],
        "a fiat approval does not satisfy a should-have: {item}"
    );
    assert_eq!(violation(item, "fact-cited")["measuredDocuments"], json!(0));
    assert_eq!(component(item, "citationDocuments"), 0);
    assert_eq!(score(item), 0.0);
    assert_reason_names(item, "fact-cited", &[0, 1]);

    // The approval produced no waiver row (SH-42/I-2).
    let (status, waivers) = api.get(&format!("/wikis/{wiki}/waivers")).await;
    assert_eq!(status, 200, "the waiver list: {waivers}");
    assert_eq!(
        waivers["counts"]["total"],
        json!(0),
        "approveFact writes no waiver: {waivers}"
    );
}

/// **SH-9/SH-10 (E4) — the node arm credits no fiat approval either.** A node
/// hosts a fact; that fact is cited only by `d2/x2`; a `grounded_by 1` **node**
/// rule sees the node as complete *before* the approval (the fact's citation
/// credits it). Approving the **citation** form re-points the fact's citation to
/// the attestation document — which would credit the node unless the node's bound
/// set is the union over its facts: after the approval the node measures **0**,
/// scores **0.0** and is still incomplete.
#[tokio::test]
async fn sh8_fiat_approval_does_not_credit_the_home_node() {
    let api = Api::spawn().await;
    let wiki = api.wiki("fiat-node").await;
    api.declare_type(&wiki, "Claim").await;

    // The node subject: a Claim instance on a Content node, which also hosts the
    // fact below.
    let doc = api
        .doc_with(&wiki, "d", None, &[("n", "Content", Some("n"))])
        .await;
    api.instance("Claim", &doc, "n", json!({})).await;

    // The fact's only citation: a node in another document.
    let d2 = api
        .doc_with(
            &wiki,
            "d2",
            None,
            &[("x2", "Content", Some("c")), ("keep", "Content", Some("k"))],
        )
        .await;
    api.create_fact(&wiki, &doc, "n", "k", &[(&d2, "x2")]).await;

    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;

    // The fact's citation credits its home node: complete before the approval.
    let before = api.view_ok(&wiki, "?limit=50").await;
    assert!(
        find_node(&before, &doc, "n").is_none(),
        "the citing document credits the node before the fiat rewrite: {before}"
    );

    // Remove the cited node, then approve that citation by fiat — the fact's
    // citations become the attestation coordinate.
    let payload = api
        .batch(vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice", "documentId": d2,
                    "body": {
                        "base_revision": 1,
                        "graph": {"nodes": [node(&d2, "keep", "Content", Some("k"))],
                                  "edges": [edge(&d2, "ROOT", &d2, "keep", "DocHead"),
                                            edge(&d2, "keep", &d2, "END", "DocEnd")]},
                        "title": null, "tags": null,
                    },
                }),
            ),
            op(
                "approveFact",
                json!({
                    "caller": "user:alice", "authorship": authorship(), "wikiId": wiki,
                    "factKey": "k", "reason": "operator accepts by fiat",
                    "replaces": {"citation": {"documentId": d2, "nodeId": "x2"}},
                }),
            ),
        ])
        .await;
    let attestation = payload["results"][1]["attestation"]["document_id"]
        .as_str()
        .expect("the attestation document")
        .to_string();
    assert_eq!(
        payload["results"][1]["citations"][0]["document_id"],
        json!(attestation),
        "the citation form re-points the named pair to the attestation"
    );

    let after = api.view_ok(&wiki, "?limit=50").await;
    let item = expect_node(&after, &doc, "n");
    assert_eq!(
        rule_keys(item),
        vec!["claim-cited".to_string()],
        "E4: the approval credits neither the fact nor its home node: {item}"
    );
    assert_eq!(
        violation(item, "claim-cited")["measuredDocuments"],
        json!(0),
        "the attestation coordinate is excluded from the node's measured set"
    );
    assert_eq!(
        component(item, "citationDocuments"),
        0,
        "and from its score-citation set"
    );
    assert_eq!(score(item), 0.0);
    assert_reason_names(item, "claim-cited", &[0, 1]);
}

// ===========================================================================
// SH-17 / SH-18 / SH-26 — derived on read, and a read writes nothing
// ===========================================================================

/// SH-17: incompleteness is derived per subject **on read** — nothing is
/// authored or cached; a new rule and a new citation both take effect on the
/// next read with no invalidation op.
#[tokio::test]
async fn sh17_incompleteness_is_derived_per_read() {
    let api = Api::spawn().await;
    let wiki = api.wiki("derived").await;
    api.declare_type(&wiki, "Claim").await;
    let doc = api
        .doc_with(&wiki, "d", None, &[("s", "Content", Some("v"))])
        .await;
    api.instance("Claim", &doc, "s", json!({})).await;
    api.citing(&wiki, "c1", None, (doc.as_str(), "s"), "Link", None)
        .await;
    api.rule(
        &wiki,
        "by-1",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;

    let complete = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(
        complete["total"],
        json!(0),
        "one citation satisfies `grounded_by 1`"
    );

    api.rule(
        &wiki,
        "by-2",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 2}),
    )
    .await;
    let now_incomplete = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(
        now_incomplete["total"],
        json!(1),
        "a new rule applies on the next read"
    );
    assert_eq!(
        violation(expect_node(&now_incomplete, &doc, "s"), "by-2")["measuredDocuments"],
        json!(1)
    );

    // Adding the second citation satisfies it on the next read — no flag to clear.
    api.citing(&wiki, "c2", None, (doc.as_str(), "s"), "Link", None)
        .await;
    let complete_again = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(
        complete_again["total"],
        json!(0),
        "the evaluation is recomputed"
    );
}

/// SH-18: a retired rule is excluded from every evaluation and takes effect on
/// the next read — no invalidation op, no rebuild.
#[tokio::test]
async fn sh18_retired_rule_stops_flagging_on_the_next_read() {
    let api = Api::spawn().await;
    let wiki = api.wiki("retire-rule").await;
    api.declare_type(&wiki, "Claim").await;
    let doc = api
        .doc_with(&wiki, "d", None, &[("s", "Content", Some("v"))])
        .await;
    api.instance("Claim", &doc, "s", json!({})).await;
    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;

    let flagged = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(flagged["total"], json!(1));

    api.retire_rule(&wiki, "claim-cited").await;
    let after = api.view_ok(&wiki, "?limit=50").await;
    assert_eq!(
        after["total"],
        json!(0),
        "the retired rule evaluates nothing"
    );
    assert_eq!(items(&after).len(), 0);
    assert_eq!(
        after["candidates"],
        json!(0),
        "no live rule, no candidate set"
    );
}

/// SH-26 (E2-6's read half): reading the view **writes nothing** — no `/changes`
/// row and no cursor advance, and the watermark does not move.
#[tokio::test]
async fn sh26_reading_the_view_writes_nothing() {
    let api = Api::spawn().await;
    let wiki = api.wiki("read-only").await;
    api.declare_type(&wiki, "Claim").await;
    let doc = api
        .doc_with(&wiki, "d", None, &[("s", "Content", Some("v"))])
        .await;
    api.instance("Claim", &doc, "s", json!({})).await;
    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    )
    .await;

    let (head_before, _) = api.feed(0).await;
    let first = api.view_ok(&wiki, "?limit=50").await;
    let second = api.view_ok(&wiki, "?limit=50").await;
    let (head_after, rows) = api.feed(head_before).await;

    assert!(
        rows.is_empty(),
        "a view read emits no `/changes` row: {rows:?}"
    );
    assert_eq!(head_after, head_before, "the cursor did not advance");
    assert_eq!(
        first["watermark"], second["watermark"],
        "the view's watermark is the store's commit at evaluation start"
    );
    assert_eq!(
        first["watermark"].as_str().unwrap().parse::<u64>().unwrap(),
        head_after,
        "the watermark names the observed commit"
    );
}
