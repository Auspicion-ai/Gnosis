//! `ONTOLOGY-SHOULD-HAVE` **unit 2 — the incomplete view** — **BLIND-GREENS executable set**.
//!
//! **Author-role:** `blind_test_writer`. No `src/**` file, no `tests/should_have_view.rs`, no
//! `tests/should_have_view_bench.rs`, and no `docs/specs/engine-wire-contract.md` §14.11.1 was
//! read while this set was authored. Every expectation is traceable to
//! `docs/specs/ontology-should-have-review.md`: the 47 `SH-n` clauses, decisions `D3-1…D3-10`,
//! errata `E1-1…E1-11`, `E2-1…E2-8`, `E3-1…E3-4`, `E4-1…E4-4`, and §13.1's unit boundary. Harness
//! idiom (spawn / hand-over line / HTTP / SSE) is copied from the landed spawned-server suites;
//! fixtures are declared through the landed routes. **No assertion is copied from any suite.**
//!
//! **Layer.** Unit 2 only (§13.1): `GET /wikis/:id/incomplete` — the three predicates, the score,
//! the ordering, paging, the aggregates, waiver suppression, and the two derived invariants
//! (SH-19, SH-26). Unit 1's six record routes are used to declare fixtures, never asserted here.
//!
//! **Cells: 24.** Each name carries the clause id(s) it derives from; each body repeats them.
//!
//! **Hermetic.** In-memory boot store only (`GNOSIS_SERVER_STORE_PATH` removed from the child's
//! explicit environment), loopback only, no ambient provider, every spawned child reaped by `Drop`.
//!
//! **A red cell is a finding, never an edit to this file's intent.** The one exception the author
//! reserves is a cell that misreads the record; every such reading is called out in the cell's own
//! comment and in the report.
//!
//! **Readings this set had to choose** (reported as E5 candidates; each is marked on its cell):
//! * `components` carries the **capped** terms (SH-20: the score is exactly the weighted sum of
//!   `components`; SH-21/SH-41 cap `R`/`P`/`M` at `C`), so the raw degree is not observable when
//!   it exceeds `C`. The `(0,30,10,·)` case is therefore asserted as `score 0.0` with four zero
//!   components while the fixture supplies the raw degree.
//! * `candidates` on a wiki with no live rule is `0`: SH-44's candidate set is the rules' subjects.
//! * A cross-wiki reference to a **live** target reads as the unknown (`null`) state: the record
//!   says a `null` state violates (SH-16) but does not name the route that produces it.
//! * `createFact` requires at least one citation, so a fact's measured count is never below `1`
//!   (its home); a fact is made incomplete with `minDistinctDocuments >= 2`.

use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use futures::StreamExt;
use serde_json::{json, Value};

// ---------------------------------------------------------------------------------------------
// Constants pinned by the record
// ---------------------------------------------------------------------------------------------

/// §7.3's fixed hand-over prefix (the spawned bin's transport token).
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";
const SCHEMA_VERSION: i64 = 1;
const ID_FORMAT: &str = "opaque-string-v1";

// ---------------------------------------------------------------------------------------------
// Small JSON fixtures (the wire graph's snake_case field set — §4.1 of the ontology surface)
// ---------------------------------------------------------------------------------------------

fn authorship() -> Value {
    json!({ "source": "Human", "authority": "HumanSenior" })
}

fn envelope(method: &str, args: Value) -> Value {
    json!({
        "schemaVersion": SCHEMA_VERSION,
        "idFormat": ID_FORMAT,
        "payload": { "method": method, "args": args }
    })
}

fn content_node(doc: &str, id: &str, value: Option<&str>) -> Value {
    json!({
        "document_id": doc,
        "node_id": id,
        "kind": "Content",
        "value": value,
        "fact_key": null,
        "target": null
    })
}

fn kind_node(doc: &str, id: &str, kind: &str, value: Option<&str>) -> Value {
    json!({
        "document_id": doc,
        "node_id": id,
        "kind": kind,
        "value": value,
        "fact_key": null,
        "target": null
    })
}

fn edge(
    kind: &str,
    source: (&str, &str),
    target: (&str, &str),
    state: Option<&str>,
    cross_wiki: bool,
) -> Value {
    json!({
        "source": [source.0, source.1],
        "target": [target.0, target.1],
        "kind": kind,
        "state": state,
        "cross_wiki": cross_wiki,
        "relation_type": null
    })
}

/// A valid document graph's own two structural edges (§4.2.2).
fn doc_edges(doc: &str, anchor: &str) -> Vec<Value> {
    vec![
        edge("DocHead", (doc, "ROOT"), (doc, anchor), None, false),
        edge("DocEnd", (doc, anchor), (doc, "END"), None, false),
    ]
}

fn applies_fact() -> Value {
    json!({ "subjectKind": "fact" })
}

fn applies_node(type_name: &str) -> Value {
    json!({ "subjectKind": "node", "type": type_name })
}

fn fact_subject(wiki: &str, key: &str) -> Value {
    json!({ "subjectKind": "fact", "wikiId": wiki, "factKey": key })
}

fn free_port() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    l.local_addr().expect("local_addr").port()
}

// ---------------------------------------------------------------------------------------------
// The spawned bin + an authenticated client
// ---------------------------------------------------------------------------------------------

struct Server {
    child: Child,
    base: String,
    #[allow(dead_code)]
    token: String,
    client: reqwest::Client,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    async fn spawn() -> Server {
        let port = free_port();
        #[allow(clippy::zombie_processes)]
        let mut child = Command::new(env!("CARGO_BIN_EXE_gnosis-server"))
            .arg("--port")
            .arg(port.to_string())
            .env_remove("GNOSIS_SERVER_STORE_PATH")
            .env_remove("GNOSIS_SERVER_OLLAMA_URL")
            .env_remove("GNOSIS_SERVER_OLLAMA_MODEL")
            .env_remove("GNOSIS_SERVER_OLLAMA_TIMEOUT_MS")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn gnosis-server");

        let stdout = child.stdout.take().expect("stdout is piped");
        let mut reader = BufReader::new(stdout);
        let token = loop {
            let mut line = String::new();
            let n = reader
                .read_line(&mut line)
                .expect("read the hand-over line");
            assert_ne!(n, 0, "the child closed stdout before its hand-over line");
            if let Some(t) = line.strip_prefix(FRAME_PREFIX) {
                break t.trim_end_matches(['\n', '\r']).to_string();
            }
        };

        let base = format!("http://127.0.0.1:{port}");
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::AUTHORIZATION,
            reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
                .expect("the frame's token is a header value"),
        );
        let client = reqwest::Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(30))
            .build()
            .expect("build the client");

        let server = Server {
            child,
            base,
            token,
            client,
        };
        for _ in 0..200 {
            if let Ok(r) = server
                .send(reqwest::Method::GET, "/engine/status", None)
                .await
            {
                if r.status == 200 {
                    return server;
                }
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("gnosis-server never answered GET /engine/status");
    }

    async fn send(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<String>,
    ) -> Result<Resp, reqwest::Error> {
        let mut req = self
            .client
            .request(method, format!("{}{}", self.base, path));
        if let Some(b) = body {
            req = req
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(b);
        }
        let resp = req.send().await?;
        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap_or_default();
        Ok(Resp { status, body: text })
    }

    async fn post(&self, path: &str, body: &Value) -> Resp {
        self.send(
            reqwest::Method::POST,
            path,
            Some(serde_json::to_string(body).expect("a JSON body")),
        )
        .await
        .unwrap_or_else(|e| panic!("POST {path} failed: {e}"))
    }

    async fn get(&self, path: &str) -> Resp {
        self.send(reqwest::Method::GET, path, None)
            .await
            .unwrap_or_else(|e| panic!("GET {path} failed: {e}"))
    }

    // -- fixtures through the landed routes ---------------------------------------------------

    async fn create_wiki(&self, name: &str) -> String {
        let body = envelope(
            "createWiki",
            json!({ "caller": "user:alice", "name": name }),
        );
        let r = self.post("/wikis", &body).await;
        assert_eq!(r.status, 200, "fixture createWiki refused: {}", r.body);
        r.json()
            .pointer("/payload/result/wiki_id")
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("createWiki result.wiki_id: {}", r.body))
            .to_string()
    }

    async fn create_document(&self, wiki: &str, title: &str, tags: Option<Vec<&str>>) -> String {
        let body = envelope(
            "createDocument",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "body": { "title": title, "tags": tags, "author": null }
            }),
        );
        let r = self.post("/documents", &body).await;
        assert_eq!(
            r.status, 200,
            "fixture createDocument {title} refused: {}",
            r.body
        );
        r.json()
            .pointer("/payload/result/document_id")
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("createDocument document_id: {}", r.body))
            .to_string()
    }

    async fn set_graph(&self, doc: &str, nodes: Vec<Value>, edges: Vec<Value>, base_revision: u64) {
        let body = envelope(
            "updateDocument",
            json!({
                "caller": "user:alice",
                "documentId": doc,
                "body": {
                    "base_revision": base_revision,
                    "graph": { "nodes": nodes, "edges": edges },
                    "title": null,
                    "tags": null
                }
            }),
        );
        let r = self.post(&format!("/documents/{doc}/update"), &body).await;
        assert_eq!(r.status, 200, "fixture updateDocument {doc}: {}", r.body);
    }

    async fn declare_node_type(&self, wiki: &str, name: &str) {
        let body = envelope(
            "declareOntologyType",
            json!({ "caller": "user:alice", "wikiId": wiki, "entity": "node", "name": name }),
        );
        let r = self.post("/ontology/types", &body).await;
        assert_eq!(
            r.status, 200,
            "fixture declareOntologyType {name}: {}",
            r.body
        );
    }

    async fn declare_node_property(&self, wiki: &str, type_name: &str, name: &str) {
        let body = envelope(
            "declareOntologyProperty",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "entity": "node",
                "type": type_name,
                "name": name,
                "valueType": "string",
                "required": false,
                "default": null
            }),
        );
        let r = self.post("/ontology/properties", &body).await;
        assert_eq!(
            r.status, 200,
            "fixture declareOntologyProperty {type_name}.{name}: {}",
            r.body
        );
    }

    async fn assign_instance(&self, type_name: &str, doc: &str, node: &str, properties: Value) {
        let body = envelope(
            "assignOntologyInstance",
            json!({
                "caller": "user:alice",
                "entity": "node",
                "type": type_name,
                "documentId": doc,
                "nodeId": node,
                "properties": properties
            }),
        );
        let r = self.post("/ontology/instances", &body).await;
        assert_eq!(
            r.status, 200,
            "fixture assignOntologyInstance {type_name} on {node}: {}",
            r.body
        );
    }

    async fn declare_rule(
        &self,
        wiki: &str,
        key: &str,
        applies_to: Value,
        kind: &str,
        params: Value,
    ) {
        let body = envelope(
            "declareRule",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "ruleKey": key,
                "appliesTo": applies_to,
                "kind": kind,
                "params": params,
                "severity": "should",
                "authorship": authorship()
            }),
        );
        let r = self.post(&format!("/wikis/{wiki}/rules"), &body).await;
        assert_eq!(r.status, 200, "fixture declareRule {key}: {}", r.body);
    }

    async fn declare_waiver(&self, wiki: &str, key: &str, subject: Value, reason: &str) -> Resp {
        let body = envelope(
            "declareWaiver",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "ruleKey": key,
                "subject": subject,
                "reason": reason,
                "authorship": authorship()
            }),
        );
        self.post(&format!("/wikis/{wiki}/waivers"), &body).await
    }

    async fn retire_waiver(&self, wiki: &str, key: &str, subject: Value) -> Resp {
        let body = envelope(
            "retireWaiver",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "ruleKey": key,
                "subject": subject,
                "authorship": authorship()
            }),
        );
        self.post(&format!("/wikis/{wiki}/waivers/retire"), &body)
            .await
    }

    async fn create_fact(
        &self,
        wiki: &str,
        home_doc: &str,
        home_node: &str,
        key: &str,
        citations: &[(&str, &str)],
    ) -> Resp {
        let pairs: Vec<Value> = citations
            .iter()
            .map(|(d, n)| json!({ "documentId": d, "nodeId": n }))
            .collect();
        let body = envelope(
            "createFact",
            json!({
                "caller": "user:alice",
                "authorship": authorship(),
                "wikiId": wiki,
                "documentId": home_doc,
                "nodeId": home_node,
                "factKey": key,
                "value": "v",
                "citations": pairs
            }),
        );
        self.post("/graph/facts", &body).await
    }

    async fn batch(&self, operations: Vec<Value>) -> Resp {
        let body = json!({
            "schemaVersion": SCHEMA_VERSION,
            "idFormat": ID_FORMAT,
            "payload": { "operations": operations, "atomic": true }
        });
        self.post("/batch", &body).await
    }

    /// `GET /changes?since=0` → `(head, [(cursor, kind), …])`. The live feed is a subscription
    /// that never ends, so this reads its first chunk (the retained tail is framed eagerly).
    async fn changes_head(&self) -> (u64, Vec<(u64, String)>) {
        let resp = self
            .client
            .get(format!("{}/changes?since=0", self.base))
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
                "change" => rows.push((cursor, frame["kind"].as_str().unwrap_or("").to_string())),
                _ => {}
            }
        }
        (head, rows)
    }

    // -- the view -----------------------------------------------------------------------------

    async fn view(&self, wiki: &str, query: &str) -> Resp {
        let sep = if query.is_empty() { "" } else { "?" };
        self.get(&format!("/wikis/{wiki}/incomplete{sep}{query}"))
            .await
    }
}

struct Resp {
    status: u16,
    body: String,
}

impl Resp {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body)
            .unwrap_or_else(|e| panic!("a JSON body was expected ({e}); got: {}", self.body))
    }
}

// ---------------------------------------------------------------------------------------------
// Assertion helpers
// ---------------------------------------------------------------------------------------------

/// SH-40 / E2-2: a plain-JSON read's refusal is the **top-level** `{code, message}`.
fn read_error(r: &Resp, status: u16, code: &str) {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    assert!(
        v.pointer("/payload/error").is_none(),
        "E2-2: a read refusal is top-level, not nested at payload.error; body: {}",
        r.body
    );
    assert_eq!(
        v.get("code").and_then(Value::as_str),
        Some(code),
        "SH-40: expected code {code:?}; body: {}",
        r.body
    );
    assert!(
        v.get("message").and_then(Value::as_str).is_some(),
        "SH-40: a refusal carries a message; body: {}",
        r.body
    );
}

fn view_200(r: &Resp) -> Value {
    assert_eq!(r.status, 200, "the view is 200; body: {}", r.body);
    let v = r.json();
    for key in [
        "wikiId",
        "order",
        "watermark",
        "limit",
        "offset",
        "candidates",
        "total",
        "waived",
        "byType",
        "bySubjectKind",
        "items",
    ] {
        assert!(
            v.get(key).is_some(),
            "§5.5: the view response carries `{key}`; body: {}",
            r.body
        );
    }
    assert!(
        v.get("cursor").is_none(),
        "SH-29 / E3-3: the view carries no cursor; body: {}",
        r.body
    );
    v
}

fn items(v: &Value) -> Vec<Value> {
    v["items"]
        .as_array()
        .unwrap_or_else(|| panic!("`items` must be an array: {v}"))
        .clone()
}

fn fact_key_of(item: &Value) -> Option<&str> {
    item["subject"]["factKey"].as_str()
}

fn node_of(item: &Value) -> Option<(&str, &str)> {
    match (
        item["subject"]["documentId"].as_str(),
        item["subject"]["nodeId"].as_str(),
    ) {
        (Some(d), Some(n)) => Some((d, n)),
        _ => None,
    }
}

fn find_fact<'a>(items: &'a [Value], key: &str) -> Option<&'a Value> {
    items.iter().find(|i| fact_key_of(i) == Some(key))
}

fn find_node<'a>(items: &'a [Value], doc: &str, node: &str) -> Option<&'a Value> {
    items.iter().find(|i| node_of(i) == Some((doc, node)))
}

fn expect_fact<'a>(items: &'a [Value], key: &str) -> &'a Value {
    find_fact(items, key)
        .unwrap_or_else(|| panic!("fact {key} must be in the incomplete set: {items:?}"))
}

fn expect_node<'a>(items: &'a [Value], doc: &str, node: &str) -> &'a Value {
    find_node(items, doc, node)
        .unwrap_or_else(|| panic!("node {doc}/{node} must be in the incomplete set: {items:?}"))
}

fn components(item: &Value) -> (u64, u64, u64, u64) {
    let c = &item["components"];
    (
        c["citationDocuments"].as_u64().expect("C is an integer"),
        c["referenceDocuments"].as_u64().expect("R is an integer"),
        c["relationPeers"].as_u64().expect("P is an integer"),
        c["communityMemberships"].as_u64().expect("M is an integer"),
    )
}

fn score(item: &Value) -> f64 {
    item["score"].as_f64().expect("score is a number")
}

fn violations(item: &Value) -> Vec<Value> {
    item["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("`violations` must be an array: {item}"))
        .clone()
}

fn violation_keys(item: &Value) -> Vec<String> {
    violations(item)
        .iter()
        .map(|v| v["ruleKey"].as_str().expect("a ruleKey").to_string())
        .collect()
}

fn measured(item: &Value, rule_key: &str) -> u64 {
    violations(item)
        .iter()
        .find(|v| v["ruleKey"] == json!(rule_key))
        .unwrap_or_else(|| panic!("violation {rule_key} expected: {item}"))["measuredDocuments"]
        .as_u64()
        .expect("measuredDocuments is an integer")
}

fn assert_keys(v: &Value, expected: &[&str], what: &str) {
    let obj = v
        .as_object()
        .unwrap_or_else(|| panic!("{what} must be an object: {v}"));
    let mut got: Vec<&str> = obj.keys().map(String::as_str).collect();
    got.sort_unstable();
    let mut want = expected.to_vec();
    want.sort_unstable();
    assert_eq!(got, want, "{what} must carry exactly {expected:?}: {v}");
}

/// SH-20 / E3-2: the item's six keys, `components`' four, a violation's four.
fn assert_item_shape(item: &Value) {
    assert_keys(
        item,
        &[
            "subject",
            "type",
            "typeResolvable",
            "score",
            "components",
            "violations",
        ],
        "an evaluation item",
    );
    assert_keys(
        &item["components"],
        &[
            "citationDocuments",
            "referenceDocuments",
            "relationPeers",
            "communityMemberships",
        ],
        "components",
    );
    for v in violations(item) {
        assert_keys(
            &v,
            &["ruleKey", "kind", "measuredDocuments", "reason"],
            "a violation",
        );
    }
}

fn assert_fact_item(item: &Value) {
    assert_item_shape(item);
    assert_eq!(
        item["subject"]["subjectKind"],
        json!("fact"),
        "SH-4: a fact subject; body: {item}"
    );
    assert!(
        item["type"].is_null(),
        "SH-20: a fact item's `type` is null; body: {item}"
    );
    assert!(
        item["typeResolvable"].is_null(),
        "SH-20 / E1-2: a fact item's `typeResolvable` is null; body: {item}"
    );
}

fn assert_node_item(item: &Value, expected_type: &str, resolvable: bool) {
    assert_item_shape(item);
    assert_eq!(
        item["subject"]["subjectKind"],
        json!("node"),
        "SH-4: a node subject; body: {item}"
    );
    assert_eq!(
        item["type"],
        json!(expected_type),
        "SH-20: a node item carries its type; body: {item}"
    );
    assert_eq!(
        item["typeResolvable"],
        json!(resolvable),
        "SH-20 / E1-2: a live custom type is resolvable; body: {item}"
    );
}

/// SH-46: `total = sum(byType) + bySubjectKind.fact`, `bySubjectKind` has both keys and sums to
/// `total`, and no `byType` entry is zero.
fn assert_aggregate_identities(v: &Value) {
    let total = v["total"].as_u64().expect("total is an integer");
    let waived = v["waived"].as_u64().expect("waived is an integer");
    let candidates = v["candidates"].as_u64().expect("candidates is an integer");
    let by_kind = &v["bySubjectKind"];
    let node = by_kind["node"]
        .as_u64()
        .unwrap_or_else(|| panic!("bySubjectKind.node; body: {v}"));
    let fact = by_kind["fact"]
        .as_u64()
        .unwrap_or_else(|| panic!("bySubjectKind.fact; body: {v}"));
    assert_eq!(
        node + fact,
        total,
        "SH-46: bySubjectKind sums to total; body: {v}"
    );
    let by_type = v["byType"]
        .as_object()
        .unwrap_or_else(|| panic!("byType is an object; body: {v}"));
    let type_sum: u64 = by_type.values().map(|n| n.as_u64().expect("a count")).sum();
    assert_eq!(
        type_sum + fact,
        total,
        "SH-46: total = sum(byType) + bySubjectKind.fact; body: {v}"
    );
    for (ty, count) in by_type {
        assert!(
            count.as_u64().expect("a count") > 0,
            "SH-46: byType has no zero entries ({ty}); body: {v}"
        );
    }
    assert!(
        candidates >= total + waived,
        "SH-46: candidates >= total + waived; body: {v}"
    );
}

/// The view's fixture builder: a fresh wiki on a fresh server.
struct World {
    srv: Server,
    wiki: String,
}

async fn world(name: &str) -> World {
    let srv = Server::spawn().await;
    let wiki = srv.create_wiki(name).await;
    World { srv, wiki }
}

// =============================================================================================
// SH-8 / SH-9 / SH-10 / SH-13 / SH-14 / SH-22 — approval, citations, distinctness
// =============================================================================================

/// **SH-8, SH-9, SH-10 (E4-4), SH-20, SH-17.** A fiat `approveFact` does not satisfy a should-have:
/// a fact cited by its home and one document is satisfied by `grounded_by 2`, and after the
/// approval replaces that document with the attestation coordinate the view reports the fact
/// **incomplete**, measures **1** (the home) and scores **0.0** — the approval contributes zero
/// grounding credit and is removed from both quantities by its stored binding. The item is the
/// exact six-key shape with the exact four-key `components` and four-key violation.
#[tokio::test]
async fn sh8_fiat_approval_leaves_the_fact_incomplete_under_grounded_by() {
    let w = world("sh8-fiat-fact").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "home", None).await;
    let citing = s.create_document(&w.wiki, "citing", None).await;
    s.set_graph(
        &home,
        vec![content_node(&home, "h1", Some("home"))],
        doc_edges(&home, "h1"),
        0,
    )
    .await;
    s.set_graph(
        &citing,
        vec![
            content_node(&citing, "c1", Some("c")),
            content_node(&citing, "c2", Some("c")),
        ],
        doc_edges(&citing, "c1"),
        0,
    )
    .await;
    let created = s
        .create_fact(
            &w.wiki,
            &home,
            "h1",
            "license",
            &[(&home, "h1"), (&citing, "c1")],
        )
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);

    // SH-13: both arms are valid; the fact arm's min is 2 here.
    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-2",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 2 }),
    )
    .await;

    let before = view_200(&s.view(&w.wiki, "limit=100").await);
    assert_eq!(
        before["total"],
        json!(0),
        "SH-22: home + one citing document satisfies grounded_by 2: {before}"
    );
    assert_eq!(before["candidates"], json!(1));

    // The fiat approval: the cited node is removed (the coordinate is invalidated), then the
    // approval replaces that citation with the attestation coordinate (§12 decision 2).
    let approved = s
        .batch(vec![
            json!({
                "method": "updateDocument",
                "args": { "caller": "user:alice", "documentId": citing,
                    "body": { "base_revision": 1,
                        "graph": { "nodes": [content_node(&citing, "c2", Some("c"))],
                                   "edges": doc_edges(&citing, "c2") },
                        "title": null, "tags": null } }
            }),
            json!({
                "method": "approveFact",
                "args": { "caller": "user:alice", "authorship": authorship(),
                    "wikiId": w.wiki, "factKey": "license", "reason": "accepted by fiat",
                    "replaces": { "citation": { "documentId": citing, "nodeId": "c1" } } }
            }),
        ])
        .await;
    assert_eq!(
        approved.status, 200,
        "the approval commits: {}",
        approved.body
    );

    let after = view_200(&s.view(&w.wiki, "limit=100").await);
    assert_eq!(
        after["total"],
        json!(1),
        "SH-8: a fiat approval must not satisfy the should-have: {after}"
    );
    let listed = items(&after);
    let item = expect_fact(&listed, "license");
    assert_fact_item(item);
    assert_eq!(
        components(item),
        (0, 0, 0, 0),
        "SH-10: the approved citation is not a score citation; C = 0: {item}"
    );
    assert_eq!(score(item), 0.0, "SH-21: no citations, no rank: {item}");
    assert_eq!(
        violation_keys(item),
        vec!["fact-grounded-by-2".to_string()],
        "SH-17: the one live rule is the violation: {item}"
    );
    assert_eq!(
        measured(item, "fact-grounded-by-2"),
        1,
        "SH-22: measuredDocuments includes the home and excludes the attestation: {item}"
    );
    let reason = violations(item)[0]["reason"]
        .as_str()
        .expect("a rendered reason")
        .to_lowercase();
    assert!(
        reason.contains('1') && reason.contains('2'),
        "SH-20: the reason renders both numbers; got {reason:?}"
    );
}

/// **SH-10 (E4-4), SH-9.** **Two** approvals are excluded **as a set**: a fact cited by its home
/// and two documents is satisfied before, and after both citations are superseded the view
/// measures **1** and scores **0.0** — no supersession order lets a second attestation count.
#[tokio::test]
async fn sh10_two_approvals_are_excluded_as_a_set() {
    let w = world("sh10-two-approvals").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "home", None).await;
    let cite_a = s.create_document(&w.wiki, "cite-a", None).await;
    let cite_b = s.create_document(&w.wiki, "cite-b", None).await;
    for (doc, anchor) in [(&home, "h1"), (&cite_a, "a1"), (&cite_b, "b1")] {
        let mut nodes = vec![content_node(doc, anchor, Some("n"))];
        if doc == &cite_a {
            nodes.push(content_node(doc, "a2", Some("n")));
        }
        if doc == &cite_b {
            nodes.push(content_node(doc, "b2", Some("n")));
        }
        s.set_graph(doc, nodes, doc_edges(doc, anchor), 0).await;
    }
    let created = s
        .create_fact(
            &w.wiki,
            &home,
            "h1",
            "license",
            &[(&home, "h1"), (&cite_a, "a1"), (&cite_b, "b1")],
        )
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);
    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-3",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 3 }),
    )
    .await;

    let before = view_200(&s.view(&w.wiki, "limit=100").await);
    assert_eq!(
        before["total"],
        json!(0),
        "measured 3 satisfies the rule: {before}"
    );

    let approved = s
        .batch(vec![
            json!({
                "method": "updateDocument",
                "args": { "caller": "user:alice", "documentId": cite_a,
                    "body": { "base_revision": 1,
                        "graph": { "nodes": [content_node(&cite_a, "a2", Some("n"))],
                                   "edges": doc_edges(&cite_a, "a2") },
                        "title": null, "tags": null } }
            }),
            json!({
                "method": "approveFact",
                "args": { "caller": "user:alice", "authorship": authorship(),
                    "wikiId": w.wiki, "factKey": "license", "reason": "fiat A",
                    "replaces": { "citation": { "documentId": cite_a, "nodeId": "a1" } } }
            }),
            json!({
                "method": "updateDocument",
                "args": { "caller": "user:alice", "documentId": cite_b,
                    "body": { "base_revision": 1,
                        "graph": { "nodes": [content_node(&cite_b, "b2", Some("n"))],
                                   "edges": doc_edges(&cite_b, "b2") },
                        "title": null, "tags": null } }
            }),
            json!({
                "method": "approveFact",
                "args": { "caller": "user:alice", "authorship": authorship(),
                    "wikiId": w.wiki, "factKey": "license", "reason": "fiat B",
                    "replaces": { "citation": { "documentId": cite_b, "nodeId": "b1" } } }
            }),
        ])
        .await;
    assert_eq!(
        approved.status, 200,
        "both approvals commit: {}",
        approved.body
    );
    let body = approved.json();
    let att_a = body["payload"]["results"][1]["attestation"]["document_id"]
        .as_str()
        .expect("the first attestation document")
        .to_string();
    let att_b = body["payload"]["results"][3]["attestation"]["document_id"]
        .as_str()
        .expect("the second attestation document")
        .to_string();
    assert_ne!(
        att_a, att_b,
        "each approval materialises its own attestation document: {}",
        approved.body
    );

    let after = view_200(&s.view(&w.wiki, "limit=100").await);
    assert_eq!(after["total"], json!(1), "{after}");
    let listed = items(&after);
    let item = expect_fact(&listed, "license");
    assert_eq!(
        measured(item, "fact-grounded-by-3"),
        1,
        "SH-10: [home, attestation A, attestation B] measures 1: {item}"
    );
    assert_eq!(
        components(item),
        (0, 0, 0, 0),
        "SH-10: two approvals count 0 score citations: {item}"
    );
    assert_eq!(score(item), 0.0, "{item}");
}

/// **SH-9 / SH-10 (E4-1).** A fiat approval credits **neither the fact nor the node that hosts
/// it**: the home node's citing set is built from the facts homed on it, so after the approval
/// replaces the only external citation the node measures **0** and is reported incomplete.
#[tokio::test]
async fn sh9_e4_fiat_approval_does_not_credit_the_home_node() {
    let w = world("sh9-e4-home-node").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "home", None).await;
    let citing = s.create_document(&w.wiki, "citing", None).await;
    s.set_graph(
        &home,
        vec![content_node(&home, "h1", Some("home"))],
        doc_edges(&home, "h1"),
        0,
    )
    .await;
    s.set_graph(
        &citing,
        vec![
            content_node(&citing, "c1", Some("c")),
            content_node(&citing, "c2", Some("c")),
        ],
        doc_edges(&citing, "c1"),
        0,
    )
    .await;
    let created = s
        .create_fact(
            &w.wiki,
            &home,
            "h1",
            "hosted-license",
            &[(&home, "h1"), (&citing, "c1")],
        )
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);

    s.declare_node_type(&w.wiki, "Claim").await;
    s.assign_instance("Claim", &home, "h1", json!({})).await;
    s.declare_rule(
        &w.wiki,
        "node-grounded-by-1",
        applies_node("Claim"),
        "grounded_by",
        json!({ "minDistinctDocuments": 1 }),
    )
    .await;

    let before = view_200(&s.view(&w.wiki, "type=Claim&limit=100").await);
    assert_eq!(
        before["total"],
        json!(0),
        "SH-22: before the approval the hosted fact's citing document credits the node: {before}"
    );

    let approved = s
        .batch(vec![
            json!({
                "method": "updateDocument",
                "args": { "caller": "user:alice", "documentId": citing,
                    "body": { "base_revision": 1,
                        "graph": { "nodes": [content_node(&citing, "c2", Some("c"))],
                                   "edges": doc_edges(&citing, "c2") },
                        "title": null, "tags": null } }
            }),
            json!({
                "method": "approveFact",
                "args": { "caller": "user:alice", "authorship": authorship(),
                    "wikiId": w.wiki, "factKey": "hosted-license", "reason": "fiat home",
                    "replaces": { "citation": { "documentId": citing, "nodeId": "c1" } } }
            }),
        ])
        .await;
    assert_eq!(
        approved.status, 200,
        "the approval commits: {}",
        approved.body
    );

    let after = view_200(&s.view(&w.wiki, "type=Claim&limit=100").await);
    assert_eq!(
        after["total"],
        json!(1),
        "E4-1: a fiat approval credits neither the fact nor its home node: {after}"
    );
    let listed = items(&after);
    let item = expect_node(&listed, &home, "h1");
    assert_node_item(item, "Claim", true);
    assert_eq!(
        measured(item, "node-grounded-by-1"),
        0,
        "E4-1: the node's bound set is the union over the facts homed on it: {item}"
    );
    assert_eq!(components(item), (0, 0, 0, 0), "{item}");
    assert_eq!(score(item), 0.0, "{item}");
}

/// **SH-9, SH-8.** The approval is recognised by its **stored binding**, never by a tag: a
/// caller-created document carrying the `attestation` tag (and no binding) is an ordinary citing
/// document, so it counts in both `measuredDocuments` and `components.citationDocuments`.
#[tokio::test]
async fn sh9_a_caller_created_attestation_tagged_document_is_inert() {
    let w = world("sh9-tag-only").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "home", None).await;
    let tagged = s
        .create_document(&w.wiki, "tagged", Some(vec!["attestation"]))
        .await;
    s.set_graph(
        &home,
        vec![content_node(&home, "h1", Some("home"))],
        doc_edges(&home, "h1"),
        0,
    )
    .await;
    s.set_graph(
        &tagged,
        vec![content_node(&tagged, "t1", Some("t"))],
        doc_edges(&tagged, "t1"),
        0,
    )
    .await;
    let created = s
        .create_fact(
            &w.wiki,
            &home,
            "h1",
            "tagged-license",
            &[(&home, "h1"), (&tagged, "t1")],
        )
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);
    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-3",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 3 }),
    )
    .await;

    let v = view_200(&s.view(&w.wiki, "subjectKind=fact&limit=100").await);
    assert_eq!(v["total"], json!(1), "{v}");
    let listed = items(&v);
    let item = expect_fact(&listed, "tagged-license");
    assert_eq!(
        measured(item, "fact-grounded-by-3"),
        2,
        "SH-9: the tag-only document is an ordinary citing document: {item}"
    );
    assert_eq!(
        components(item).0,
        1,
        "SH-9: it is also a score citation (home excluded): {item}"
    );
    assert_eq!(score(item), 1.0, "{item}");
}

/// **SH-14, SH-13.** `grounded_by` counts **distinct citing documents**: ten citations from one
/// document (ten nodes) count **once**.
#[tokio::test]
async fn sh14_ten_citations_from_one_document_count_once() {
    let w = world("sh14-ten-citations").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "home", None).await;
    let many = s.create_document(&w.wiki, "many", None).await;
    s.set_graph(
        &home,
        vec![content_node(&home, "h1", Some("home"))],
        doc_edges(&home, "h1"),
        0,
    )
    .await;
    let mut nodes = Vec::new();
    for i in 0..10 {
        nodes.push(content_node(&many, &format!("x{i}"), Some("x")));
    }
    s.set_graph(&many, nodes, doc_edges(&many, "x0"), 0).await;

    let mut citations: Vec<(&str, &str)> = vec![(&home, "h1")];
    let pairs: Vec<(String, String)> = (0..10).map(|i| (many.clone(), format!("x{i}"))).collect();
    for (d, n) in &pairs {
        citations.push((d.as_str(), n.as_str()));
    }
    let created = s
        .create_fact(&w.wiki, &home, "h1", "many-citations", &citations)
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);
    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-9",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 9 }),
    )
    .await;

    let v = view_200(&s.view(&w.wiki, "subjectKind=fact&limit=100").await);
    let listed = items(&v);
    let item = expect_fact(&listed, "many-citations");
    assert_eq!(
        measured(item, "fact-grounded-by-9"),
        2,
        "SH-14: home + the one document = 2 distinct documents, not 11: {item}"
    );
    assert_eq!(components(item).0, 1, "SH-14: C = 1, not 10: {item}");
}

/// **SH-22 (the union), SH-14.** A document that both cites a fact via a citation pair **and**
/// links the fact's home counts **once**: `citingDocs` is a set deduped by document.
#[tokio::test]
async fn sh22_a_citation_pair_and_a_link_from_one_document_count_once() {
    let w = world("sh22-pair-and-link").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "home", None).await;
    let doc_y = s.create_document(&w.wiki, "pair-and-link", None).await;
    s.set_graph(
        &home,
        vec![content_node(&home, "h1", Some("home"))],
        doc_edges(&home, "h1"),
        0,
    )
    .await;
    let mut edges = doc_edges(&doc_y, "y1");
    edges.push(edge("Link", (&doc_y, "y1"), (&home, "h1"), None, false));
    s.set_graph(
        &doc_y,
        vec![content_node(&doc_y, "y1", Some("y"))],
        edges,
        0,
    )
    .await;
    let created = s
        .create_fact(
            &w.wiki,
            &home,
            "h1",
            "pair-and-link",
            &[(&home, "h1"), (&doc_y, "y1")],
        )
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);
    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-9",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 9 }),
    )
    .await;

    let v = view_200(&s.view(&w.wiki, "subjectKind=fact&limit=100").await);
    let listed = items(&v);
    let item = expect_fact(&listed, "pair-and-link");
    assert_eq!(
        measured(item, "fact-grounded-by-9"),
        2,
        "SH-22: the pair and the link are one document; home + one = 2: {item}"
    );
    assert_eq!(components(item).0, 1, "SH-22: C = 1: {item}");
}

/// **SH-22's `Member` direction.** `communityMemberships` is incoming `Member` edges **from a
/// `Community` node**; an outgoing `Member` edge, a `Member` edge from a non-`Community` node and
/// a duplicated membership add nothing.
#[tokio::test]
async fn sh22_the_member_direction_and_duplicates() {
    let w = world("sh22-member-direction").await;
    let s = &w.srv;

    let subjects = s.create_document(&w.wiki, "subjects", None).await;
    let comm = s.create_document(&w.wiki, "communities", None).await;
    let cite_a = s.create_document(&w.wiki, "cite-a", None).await;
    let cite_b = s.create_document(&w.wiki, "cite-b", None).await;
    for (doc, anchor, id) in [(&cite_a, "c1", "c1"), (&cite_b, "c1", "c1")] {
        let _ = anchor;
        s.set_graph(
            doc,
            vec![content_node(doc, id, Some("c"))],
            doc_edges(doc, id),
            0,
        )
        .await;
    }
    s.set_graph(
        &subjects,
        vec![
            content_node(&subjects, "in", Some("i")),
            content_node(&subjects, "out", Some("o")),
        ],
        doc_edges(&subjects, "in"),
        0,
    )
    .await;
    // Incoming citations for both subjects: C = 2 each.
    for doc in [&cite_a, &cite_b] {
        let mut edges = doc_edges(doc, "c1");
        edges.push(edge("Link", (doc, "c1"), (&subjects, "in"), None, false));
        edges.push(edge("Link", (doc, "c1"), (&subjects, "out"), None, false));
        s.set_graph(doc, vec![content_node(doc, "c1", Some("c"))], edges, 1)
            .await;
    }
    // Community doc: two Community nodes with incoming Member edges to `in` (one duplicated),
    // one Member edge from a Content node, and one outgoing Member edge from `out`.
    s.set_graph(
        &comm,
        vec![
            kind_node(&comm, "cm1", "Community", Some("one")),
            kind_node(&comm, "cm2", "Community", Some("two")),
            content_node(&comm, "plain", Some("plain")),
        ],
        vec![
            edge("DocHead", (&comm, "ROOT"), (&comm, "cm1"), None, false),
            edge("DocEnd", (&comm, "cm1"), (&comm, "END"), None, false),
            edge("Member", (&comm, "cm1"), (&subjects, "in"), None, false),
            edge("Member", (&comm, "cm1"), (&subjects, "in"), None, false),
            edge("Member", (&comm, "cm2"), (&subjects, "in"), None, false),
            edge("Member", (&comm, "plain"), (&subjects, "in"), None, false),
            edge("Member", (&subjects, "out"), (&comm, "cm1"), None, true),
        ],
        0,
    )
    .await;

    s.declare_node_type(&w.wiki, "Claim").await;
    for node in ["in", "out"] {
        s.assign_instance("Claim", &subjects, node, json!({})).await;
    }
    s.declare_rule(
        &w.wiki,
        "node-grounded-by-3",
        applies_node("Claim"),
        "grounded_by",
        json!({ "minDistinctDocuments": 3 }),
    )
    .await;

    let v = view_200(&s.view(&w.wiki, "type=Claim&limit=100").await);
    let listed = items(&v);
    let inside = expect_node(&listed, &subjects, "in");
    assert_eq!(
        components(inside),
        (2, 0, 0, 2),
        "SH-22: two distinct Community sources count, the duplicate and the non-Community do not: {inside}"
    );
    let outside = expect_node(&listed, &subjects, "out");
    assert_eq!(
        components(outside),
        (2, 0, 0, 0),
        "SH-22: an outgoing Member edge is not a membership: {outside}"
    );
}

// =============================================================================================
// SH-20 / SH-21 / SH-23 / SH-24 / SH-41 — the score
// =============================================================================================

/// **SH-20, SH-21, SH-41 (caps), SH-23.** Each term contributes its weighted share, and the cap
/// bounds it at `C`: a subject with `C=1` and raw degree `R=2, P=1, M=3` scores
/// `1 + 0.5·min(2,1) + 0.5·1 + 0.25·min(3,1) = 2.25`, and `components` carries those capped terms
/// (the score is exactly their weighted sum). A second subject with only `C=2` scores `2.0`.
#[tokio::test]
async fn sh21_each_term_contributes_and_the_caps_bound_the_rest() {
    let w = world("sh21-terms-and-caps").await;
    let s = &w.srv;

    let subjects = s.create_document(&w.wiki, "subjects", None).await;
    let r0 = s.create_document(&w.wiki, "r0", None).await;
    let r1 = s.create_document(&w.wiki, "r1", None).await;
    let r2 = s.create_document(&w.wiki, "r2", None).await;
    let peer = s.create_document(&w.wiki, "peer", None).await;
    let comm = s.create_document(&w.wiki, "comm", None).await;
    for (doc, node) in [(&r0, "x"), (&r1, "x"), (&r2, "x"), (&peer, "p1")] {
        s.set_graph(
            doc,
            vec![content_node(doc, node, Some("v"))],
            doc_edges(doc, node),
            0,
        )
        .await;
    }
    s.set_graph(
        &subjects,
        vec![
            content_node(&subjects, "x", Some("x")),
            content_node(&subjects, "y", Some("y")),
        ],
        vec![
            edge(
                "DocHead",
                (&subjects, "ROOT"),
                (&subjects, "x"),
                None,
                false,
            ),
            edge("DocEnd", (&subjects, "x"), (&subjects, "END"), None, false),
            // X: R raw = 2 distinct target documents.
            edge("Link", (&subjects, "x"), (&r1, "x"), None, false),
            edge("Embed", (&subjects, "x"), (&r2, "x"), None, false),
            // X: P raw = 1 distinct relation peer (a different document).
            edge("Relation", (&subjects, "x"), (&peer, "p1"), None, true),
        ],
        0,
    )
    .await;
    // X: C = 1 (one inbound citing document); Y: C = 2 (two inbound citing documents).
    for (doc, target) in [(&r0, "x"), (&r1, "y"), (&r2, "y")] {
        let mut edges = doc_edges(doc, "x");
        edges.push(edge("Link", (doc, "x"), (&subjects, target), None, false));
        s.set_graph(doc, vec![content_node(doc, "x", Some("v"))], edges, 1)
            .await;
    }
    // X: M raw = 3 distinct communities.
    s.set_graph(
        &comm,
        vec![
            kind_node(&comm, "cm1", "Community", Some("a")),
            kind_node(&comm, "cm2", "Community", Some("b")),
            kind_node(&comm, "cm3", "Community", Some("c")),
        ],
        vec![
            edge("DocHead", (&comm, "ROOT"), (&comm, "cm1"), None, false),
            edge("DocEnd", (&comm, "cm1"), (&comm, "END"), None, false),
            edge("Member", (&comm, "cm1"), (&subjects, "x"), None, false),
            edge("Member", (&comm, "cm2"), (&subjects, "x"), None, false),
            edge("Member", (&comm, "cm3"), (&subjects, "x"), None, false),
        ],
        0,
    )
    .await;

    s.declare_node_type(&w.wiki, "Claim").await;
    for node in ["x", "y"] {
        s.assign_instance("Claim", &subjects, node, json!({})).await;
    }
    s.declare_rule(
        &w.wiki,
        "node-grounded-by-9",
        applies_node("Claim"),
        "grounded_by",
        json!({ "minDistinctDocuments": 9 }),
    )
    .await;

    let v = view_200(&s.view(&w.wiki, "type=Claim&limit=100").await);
    let listed = items(&v);
    assert_eq!(listed.len(), 2, "both subjects are incomplete: {v}");
    let x = expect_node(&listed, &subjects, "x");
    assert_eq!(
        components(x),
        (1, 1, 1, 1),
        "SH-41: raw R=2/P=1/M=3 with C=1 caps to 1/1/1: {x}"
    );
    assert_eq!(score(x), 2.25, "SH-21: 1 + 0.5 + 0.5 + 0.25 = 2.25: {x}");
    let y = expect_node(&listed, &subjects, "y");
    assert_eq!(components(y), (2, 0, 0, 0), "{y}");
    assert_eq!(score(y), 2.0, "SH-21: C = 2 alone: {y}");
    assert_eq!(
        node_of(&listed[0]),
        Some((subjects.as_str(), "x")),
        "SH-25: 2.25 outranks 2.0: {v}"
    );
}

/// **SH-41 (i), SH-23.** `(C=0, R=30, P=10) ⇒ score 0.0`: a subject with no citations cannot rank
/// whatever its other degree — the caps make every term zero, and `components` carries the capped
/// terms (so the raw degree is supplied by the fixture and is deliberately not re-read here).
#[tokio::test]
async fn sh41_zero_citations_score_zero_whatever_the_degree() {
    let w = world("sh41-zero-citations").await;
    let s = &w.srv;

    let subjects = s.create_document(&w.wiki, "subject", None).await;
    let mut targets = Vec::new();
    for i in 0..30 {
        let d = s
            .create_document(&w.wiki, &format!("target-{i}"), None)
            .await;
        s.set_graph(
            &d,
            vec![content_node(&d, "t1", Some("t"))],
            doc_edges(&d, "t1"),
            0,
        )
        .await;
        targets.push(d);
    }
    let mut edges = doc_edges(&subjects, "z");
    for d in &targets {
        // R raw = 30 distinct target documents.
        edges.push(edge("Link", (&subjects, "z"), (d, "t1"), None, false));
    }
    for d in targets.iter().take(10) {
        // P raw = 10 distinct relation peers (the same documents, a different edge kind).
        edges.push(edge("Relation", (&subjects, "z"), (d, "t1"), None, true));
    }
    s.set_graph(
        &subjects,
        vec![content_node(&subjects, "z", Some("z"))],
        edges,
        0,
    )
    .await;

    s.declare_node_type(&w.wiki, "Claim").await;
    s.assign_instance("Claim", &subjects, "z", json!({})).await;
    s.declare_rule(
        &w.wiki,
        "node-grounded-by-1",
        applies_node("Claim"),
        "grounded_by",
        json!({ "minDistinctDocuments": 1 }),
    )
    .await;

    let v = view_200(&s.view(&w.wiki, "type=Claim&limit=100").await);
    assert_eq!(v["total"], json!(1), "{v}");
    let listed = items(&v);
    let item = expect_node(&listed, &subjects, "z");
    assert_eq!(
        components(item),
        (0, 0, 0, 0),
        "SH-41: C = 0 caps R and P, and components carries the capped terms: {item}"
    );
    assert_eq!(
        score(item),
        0.0,
        "SH-41 (i): C = 0 ⇒ 0.0 whatever R/P/M: {item}"
    );
}

/// **SH-41 (ii), SH-23, SH-25.** A saturated 4-citation subject scores **9.0** and outranks a bare
/// 8-citation subject at **8.0** — asserted as intended, not as a defect (D3-4).
#[tokio::test]
async fn sh41_a_saturated_four_citation_subject_outranks_a_bare_eight() {
    let w = world("sh41-four-beats-eight").await;
    let s = &w.srv;

    let a_doc = s.create_document(&w.wiki, "subject-a", None).await;
    let b_doc = s.create_document(&w.wiki, "subject-b", None).await;
    let mut cites = Vec::new();
    for i in 0..8 {
        let d = s.create_document(&w.wiki, &format!("cite-{i}"), None).await;
        s.set_graph(
            &d,
            vec![content_node(&d, "x", Some("x"))],
            doc_edges(&d, "x"),
            0,
        )
        .await;
        cites.push(d);
    }
    // A: outgoing reference edges to c0..c3 (R = 4) and relation edges to the same four
    // documents (P = 4).
    let mut a_edges = doc_edges(&a_doc, "a");
    for d in cites.iter().take(4) {
        a_edges.push(edge("Link", (&a_doc, "a"), (d, "x"), None, false));
        a_edges.push(edge("Relation", (&a_doc, "a"), (d, "x"), None, true));
    }
    s.set_graph(
        &a_doc,
        vec![content_node(&a_doc, "a", Some("a"))],
        a_edges,
        0,
    )
    .await;
    s.set_graph(
        &b_doc,
        vec![content_node(&b_doc, "b", Some("b"))],
        doc_edges(&b_doc, "b"),
        0,
    )
    .await;
    // A: C = 4 (c0..c3 cite A); B: C = 8 (c0..c7 cite B).
    for (i, d) in cites.iter().enumerate() {
        let mut edges = doc_edges(d, "x");
        if i < 4 {
            edges.push(edge("Link", (d, "x"), (&a_doc, "a"), None, false));
        }
        edges.push(edge("Link", (d, "x"), (&b_doc, "b"), None, false));
        s.set_graph(d, vec![content_node(d, "x", Some("x"))], edges, 1)
            .await;
    }
    // A: M = 4 distinct communities.
    let comm = s.create_document(&w.wiki, "comm", None).await;
    let mut comm_nodes = Vec::new();
    let mut comm_edges = Vec::new();
    for i in 0..4 {
        comm_nodes.push(kind_node(&comm, &format!("cm{i}"), "Community", Some("c")));
        comm_edges.push(edge(
            "Member",
            (&comm, &format!("cm{i}")),
            (&a_doc, "a"),
            None,
            false,
        ));
    }
    let mut all = vec![edge(
        "DocHead",
        (&comm, "ROOT"),
        (&comm, "cm0"),
        None,
        false,
    )];
    all.append(&mut comm_edges);
    all.push(edge("DocEnd", (&comm, "cm0"), (&comm, "END"), None, false));
    s.set_graph(&comm, comm_nodes, all, 0).await;

    s.declare_node_type(&w.wiki, "Claim").await;
    s.assign_instance("Claim", &a_doc, "a", json!({})).await;
    s.assign_instance("Claim", &b_doc, "b", json!({})).await;
    s.declare_rule(
        &w.wiki,
        "node-grounded-by-9",
        applies_node("Claim"),
        "grounded_by",
        json!({ "minDistinctDocuments": 9 }),
    )
    .await;

    let v = view_200(&s.view(&w.wiki, "type=Claim&limit=100").await);
    let listed = items(&v);
    let a = expect_node(&listed, &a_doc, "a");
    let b = expect_node(&listed, &b_doc, "b");
    assert_eq!(components(a), (4, 4, 4, 4), "{a}");
    assert_eq!(score(a), 9.0, "SH-41: 4 + 2 + 2 + 1 = 9.0: {a}");
    assert_eq!(components(b), (8, 0, 0, 0), "{b}");
    assert_eq!(score(b), 8.0, "SH-41: (8,0,0,0) ⇒ 8.0: {b}");
    assert_eq!(
        node_of(&listed[0]),
        Some((a_doc.as_str(), "a")),
        "SH-23/SH-41 (ii): the saturated 4-citation subject outranks the bare 8: {v}"
    );
}

/// **SH-24, SH-22 (own document), SH-21.** The user's example on the fact arm: a fact cited by its
/// home and ten decision documents scores **10.0** and measures **11**; a fact cited only by its
/// home scores **0.0** and measures **1** (and is not zero-valued for the rule).
#[tokio::test]
async fn sh24_a_fact_cited_by_ten_decisions_scores_ten() {
    let w = world("sh24-ten-decisions").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "home", None).await;
    s.set_graph(
        &home,
        vec![
            content_node(&home, "h1", Some("h")),
            content_node(&home, "h2", Some("h")),
        ],
        doc_edges(&home, "h1"),
        0,
    )
    .await;
    let mut decisions = Vec::new();
    for i in 0..10 {
        let d = s
            .create_document(&w.wiki, &format!("decision-{i}"), None)
            .await;
        s.set_graph(
            &d,
            vec![content_node(&d, "c1", Some("c"))],
            doc_edges(&d, "c1"),
            0,
        )
        .await;
        decisions.push(d);
    }

    let mut citations: Vec<(&str, &str)> = vec![(&home, "h1")];
    for d in &decisions {
        citations.push((d.as_str(), "c1"));
    }
    let created = s
        .create_fact(&w.wiki, &home, "h1", "license", &citations)
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);
    let created = s
        .create_fact(&w.wiki, &home, "h2", "home-only", &[(&home, "h2")])
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);

    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-12",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 12 }),
    )
    .await;

    let v = view_200(&s.view(&w.wiki, "subjectKind=fact&limit=100").await);
    let listed = items(&v);
    assert_eq!(listed.len(), 2, "{v}");
    let license = expect_fact(&listed, "license");
    assert_eq!(
        components(license),
        (10, 0, 0, 0),
        "SH-24: citingDocs 11 − own home = 10: {license}"
    );
    assert_eq!(score(license), 10.0, "SH-24: score 10.0: {license}");
    assert_eq!(
        measured(license, "fact-grounded-by-12"),
        11,
        "SH-24: measuredDocuments includes the home: {license}"
    );
    let home_only = expect_fact(&listed, "home-only");
    assert_eq!(components(home_only), (0, 0, 0, 0), "{home_only}");
    assert_eq!(
        score(home_only),
        0.0,
        "SH-24: cited only by its home => 0.0: {home_only}"
    );
    assert_eq!(
        measured(home_only, "fact-grounded-by-12"),
        1,
        "SH-24: measured = 1 (the B-1 shape): {home_only}"
    );
    assert_eq!(
        fact_key_of(&listed[0]),
        Some("license"),
        "SH-24: 10.0 outranks 0.0: {v}"
    );
}

// =============================================================================================
// SH-25 — the total order
// =============================================================================================

/// **SH-25, SH-20.** At equal score the order is the **field-wise** tuple
/// `(subjectKind, documentId, nodeId, factKey)` ascending — `"fact" < "node"`, then document id,
/// then node id — never a concatenated key.
#[tokio::test]
async fn sh25_equal_scores_order_fact_before_node_then_fieldwise() {
    let w = world("sh25-tie-break").await;
    let s = &w.srv;

    let fact_home = s.create_document(&w.wiki, "fact-home", None).await;
    let doc_a = s.create_document(&w.wiki, "doc-a", None).await;
    let doc_b = s.create_document(&w.wiki, "doc-b", None).await;
    s.set_graph(
        &fact_home,
        vec![
            content_node(&fact_home, "fa", Some("f")),
            content_node(&fact_home, "fz", Some("f")),
        ],
        doc_edges(&fact_home, "fa"),
        0,
    )
    .await;
    s.set_graph(
        &doc_a,
        vec![
            content_node(&doc_a, "n1", Some("a")),
            content_node(&doc_a, "n2", Some("a")),
        ],
        doc_edges(&doc_a, "n1"),
        0,
    )
    .await;
    s.set_graph(
        &doc_b,
        vec![content_node(&doc_b, "n1", Some("b"))],
        doc_edges(&doc_b, "n1"),
        0,
    )
    .await;

    for (home_node, key) in [("fa", "alpha"), ("fz", "zeta")] {
        let created = s
            .create_fact(
                &w.wiki,
                &fact_home,
                home_node,
                key,
                &[(&fact_home, home_node)],
            )
            .await;
        assert_eq!(created.status, 200, "fixture createFact: {}", created.body);
    }
    s.declare_node_type(&w.wiki, "Claim").await;
    for (doc, node) in [(&doc_a, "n1"), (&doc_a, "n2"), (&doc_b, "n1")] {
        s.assign_instance("Claim", doc, node, json!({})).await;
    }
    // Both arms at score 0.0: fact measured 1 < 2; node measured 0 < 2.
    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-2",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 2 }),
    )
    .await;
    s.declare_rule(
        &w.wiki,
        "node-grounded-by-2",
        applies_node("Claim"),
        "grounded_by",
        json!({ "minDistinctDocuments": 2 }),
    )
    .await;

    let v = view_200(&s.view(&w.wiki, "limit=100").await);
    let listed = items(&v);
    assert_eq!(listed.len(), 5, "{v}");
    for item in &listed {
        assert_eq!(score(item), 0.0, "all five score 0.0: {item}");
    }
    let order: Vec<String> = listed
        .iter()
        .map(|i| match node_of(i) {
            Some((d, n)) => format!("node:{d}:{n}"),
            None => format!("fact:{}", fact_key_of(i).unwrap_or("?")),
        })
        .collect();
    assert_eq!(
        order,
        vec![
            "fact:alpha".to_string(),
            "fact:zeta".to_string(),
            format!("node:{doc_a}:n1"),
            format!("node:{doc_a}:n2"),
            format!("node:{doc_b}:n1"),
        ],
        "SH-25: fact < node, then documentId, then nodeId: {v}"
    );
    // SH-25: two identical reads over an unchanged store are identical.
    let again = view_200(&s.view(&w.wiki, "limit=100").await);
    assert_eq!(again, v, "SH-25: the same read twice is identical");
}

// =============================================================================================
// SH-28 / SH-29 — paging, filters and the cursor
// =============================================================================================

/// **SH-28, E3-4, SH-31.** `limit` is `1..=100` with default **20**; the window is the ranked
/// slice; `offset + limit > total` is a **200** empty page with every aggregate; unparseable or
/// out-of-range values are the top-level 400 `validation_error`.
#[tokio::test]
async fn sh28_limit_bounds_the_default_and_a_page_past_the_end() {
    let w = world("sh28-paging").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "homes", None).await;
    let mut nodes = Vec::new();
    let mut edges = vec![edge(
        "DocHead",
        (&home, "ROOT"),
        (&home, "f00"),
        None,
        false,
    )];
    for i in 0..21 {
        nodes.push(content_node(&home, &format!("f{i:02}"), Some("h")));
    }
    for i in 0..21 {
        edges.push(edge(
            "DocEnd",
            (&home, &format!("f{i:02}")),
            (&home, "END"),
            None,
            false,
        ));
    }
    // A minimal valid graph: one doc-end edge from the first node is enough; the rest are nodes.
    edges.truncate(2);
    s.set_graph(&home, nodes, edges, 0).await;
    for i in 0..21 {
        let created = s
            .create_fact(
                &w.wiki,
                &home,
                &format!("f{i:02}"),
                &format!("f{i:02}"),
                &[(&home, &format!("f{i:02}"))],
            )
            .await;
        assert_eq!(
            created.status, 200,
            "fixture createFact f{i:02}: {}",
            created.body
        );
    }
    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-2",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 2 }),
    )
    .await;

    let default = view_200(&s.view(&w.wiki, "").await);
    assert_eq!(
        default["limit"],
        json!(20),
        "SH-28: the default limit is 20"
    );
    assert_eq!(default["offset"], json!(0));
    assert_eq!(default["total"], json!(21), "{default}");
    assert_eq!(
        items(&default).len(),
        20,
        "SH-28: the window is bounded by limit: {default}"
    );

    let window = view_200(&s.view(&w.wiki, "limit=1&offset=20").await);
    assert_eq!(window["total"], json!(21));
    let page = items(&window);
    assert_eq!(page.len(), 1, "{window}");
    assert_eq!(
        fact_key_of(&page[0]),
        Some("f20"),
        "SH-28/SH-25: the last rank is f20 (equal scores, factKey ascending): {window}"
    );

    let past = view_200(&s.view(&w.wiki, "limit=5&offset=100").await);
    assert_eq!(
        items(&past).len(),
        0,
        "SH-28: past the end is an empty page"
    );
    assert_eq!(
        past["total"],
        json!(21),
        "SH-28: aggregates are present: {past}"
    );
    assert_eq!(past["candidates"], json!(21));
    assert_eq!(past["waived"], json!(0));
    assert_eq!(past["byType"], json!({}));
    assert_eq!(past["bySubjectKind"], json!({ "node": 0, "fact": 21 }));
    assert_aggregate_identities(&past);

    for query in ["limit=0", "limit=101", "limit=abc"] {
        read_error(&s.view(&w.wiki, query).await, 400, "validation_error");
    }
    for query in ["offset=-1", "offset=abc"] {
        read_error(&s.view(&w.wiki, query).await, 400, "validation_error");
    }
}

/// **SH-29, E3-3, SH-27.** The view has **no cursor**: a stray `cursor` query parameter is ignored
/// like any unknown query parameter, `order` is the one-value closed set, and a change of
/// `subjectKind` simply re-pages with 200.
#[tokio::test]
async fn sh29_a_stray_cursor_is_ignored_and_filters_repage() {
    let w = world("sh29-cursor").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "home", None).await;
    let node_doc = s.create_document(&w.wiki, "node-doc", None).await;
    s.set_graph(
        &home,
        vec![content_node(&home, "h1", Some("h"))],
        doc_edges(&home, "h1"),
        0,
    )
    .await;
    s.set_graph(
        &node_doc,
        vec![content_node(&node_doc, "n1", Some("n"))],
        doc_edges(&node_doc, "n1"),
        0,
    )
    .await;
    let created = s
        .create_fact(&w.wiki, &home, "h1", "fact-one", &[(&home, "h1")])
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);
    s.declare_node_type(&w.wiki, "Claim").await;
    s.assign_instance("Claim", &node_doc, "n1", json!({})).await;
    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-2",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 2 }),
    )
    .await;
    s.declare_rule(
        &w.wiki,
        "node-grounded-by-2",
        applies_node("Claim"),
        "grounded_by",
        json!({ "minDistinctDocuments": 2 }),
    )
    .await;

    let baseline = view_200(&s.view(&w.wiki, "limit=100").await);
    assert_eq!(baseline["total"], json!(2), "{baseline}");

    let stray = view_200(&s.view(&w.wiki, "limit=100&cursor=not-a-cursor").await);
    assert_eq!(
        stray, baseline,
        "E3-3: a stray cursor parameter is ignored, not honoured"
    );
    let ordered = view_200(&s.view(&w.wiki, "limit=100&order=interconnectedness").await);
    assert_eq!(
        ordered, baseline,
        "SH-27: the one `order` value is the default behaviour"
    );

    let facts = view_200(&s.view(&w.wiki, "limit=100&subjectKind=fact").await);
    assert_eq!(facts["total"], json!(1), "{facts}");
    assert_eq!(facts["candidates"], json!(1));
    assert_eq!(facts["bySubjectKind"], json!({ "node": 0, "fact": 1 }));
    assert_eq!(facts["byType"], json!({}));
    assert_eq!(fact_key_of(&items(&facts)[0]), Some("fact-one"), "{facts}");

    let nodes = view_200(&s.view(&w.wiki, "limit=100&subjectKind=node").await);
    assert_eq!(nodes["total"], json!(1), "{nodes}");
    assert_eq!(nodes["bySubjectKind"], json!({ "node": 1, "fact": 0 }));
    assert_eq!(nodes["byType"], json!({ "Claim": 1 }));
    assert_eq!(
        node_of(&items(&nodes)[0]),
        Some((node_doc.as_str(), "n1")),
        "{nodes}"
    );

    read_error(
        &s.view(&w.wiki, "order=bogus").await,
        400,
        "validation_error",
    );
}

/// **SH-29 (N-21, N-27), SH-46.** `type` implies `subjectKind=node`; `type` with
/// `subjectKind=fact` is a 400 contradiction; an unknown/typo'd `type` is a 400 naming it; and the
/// filtered aggregates are computed over the filtered candidate set with a single `byType` key.
#[tokio::test]
async fn sh29_type_implies_subjectkind_node_and_a_contradiction_is_refused() {
    let w = world("sh29-type-filter").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "home", None).await;
    let node_doc = s.create_document(&w.wiki, "node-doc", None).await;
    s.set_graph(
        &home,
        vec![content_node(&home, "h1", Some("h"))],
        doc_edges(&home, "h1"),
        0,
    )
    .await;
    s.set_graph(
        &node_doc,
        vec![content_node(&node_doc, "n1", Some("n"))],
        doc_edges(&node_doc, "n1"),
        0,
    )
    .await;
    let created = s
        .create_fact(&w.wiki, &home, "h1", "fact-one", &[(&home, "h1")])
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);
    s.declare_node_type(&w.wiki, "Claim").await;
    s.assign_instance("Claim", &node_doc, "n1", json!({})).await;
    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-2",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 2 }),
    )
    .await;
    s.declare_rule(
        &w.wiki,
        "node-grounded-by-2",
        applies_node("Claim"),
        "grounded_by",
        json!({ "minDistinctDocuments": 2 }),
    )
    .await;

    let filtered = view_200(&s.view(&w.wiki, "type=Claim&limit=100").await);
    assert_eq!(
        filtered["bySubjectKind"],
        json!({ "node": 1, "fact": 0 }),
        "N-27: type excludes fact subjects by construction: {filtered}"
    );
    assert_eq!(filtered["byType"], json!({ "Claim": 1 }), "{filtered}");
    assert_eq!(filtered["total"], json!(1));
    assert_eq!(
        filtered["candidates"],
        json!(1),
        "SH-46: post-filter candidates"
    );
    assert_aggregate_identities(&filtered);

    // An explicit and consistent subjectKind is accepted.
    let explicit = view_200(
        &s.view(&w.wiki, "type=Claim&subjectKind=node&limit=100")
            .await,
    );
    assert_eq!(explicit["total"], json!(1), "{explicit}");

    read_error(
        &s.view(&w.wiki, "type=Claim&subjectKind=fact&limit=100")
            .await,
        400,
        "validation_error",
    );
    let unknown = s.view(&w.wiki, "type=Cniam&limit=100").await;
    read_error(&unknown, 400, "validation_error");
    assert!(
        unknown
            .json()
            .get("message")
            .and_then(Value::as_str)
            .is_some_and(|m| m.to_lowercase().contains("cniam")),
        "N-21: an unknown type is 400 naming it; body: {}",
        unknown.body
    );
}

// =============================================================================================
// SH-46 — the aggregates
// =============================================================================================

/// **SH-46, SH-19, SH-17, SH-42 (suppression).** The aggregates are over the **whole** evaluation:
/// `candidates = total + waived + complete` by the fixtures' construction, `total` and `waived` are
/// disjoint, `byType` buckets the incomplete node subjects (a type with no incomplete subject is
/// absent, and a type with no rule is not a candidate), and `bySubjectKind` sums to `total`.
#[tokio::test]
async fn sh46_aggregates_partition_candidates_into_incomplete_waived_and_complete() {
    let w = world("sh46-aggregates").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "homes", None).await;
    let citing = s.create_document(&w.wiki, "citing", None).await;
    let doc_a = s.create_document(&w.wiki, "doc-a", None).await;
    let doc_b = s.create_document(&w.wiki, "doc-b", None).await;
    let doc_g = s.create_document(&w.wiki, "doc-g", None).await;
    let mut home_nodes = Vec::new();
    for i in 0..5 {
        home_nodes.push(content_node(&home, &format!("h{i}"), Some("h")));
    }
    s.set_graph(&home, home_nodes, doc_edges(&home, "h0"), 0)
        .await;
    s.set_graph(
        &citing,
        vec![content_node(&citing, "c1", Some("c"))],
        doc_edges(&citing, "c1"),
        0,
    )
    .await;
    s.set_graph(
        &doc_a,
        vec![content_node(&doc_a, "n_a", Some("a"))],
        doc_edges(&doc_a, "n_a"),
        0,
    )
    .await;
    s.set_graph(
        &doc_b,
        vec![content_node(&doc_b, "n_b", Some("b"))],
        doc_edges(&doc_b, "n_b"),
        0,
    )
    .await;
    s.set_graph(
        &doc_g,
        vec![content_node(&doc_g, "n_g", Some("g"))],
        doc_edges(&doc_g, "n_g"),
        0,
    )
    .await;

    // Five facts: two incomplete, one complete, two waived-incomplete.
    for (key, home_node, citations) in [
        ("f-inc-1", "h0", vec![(home.as_str(), "h0")]),
        ("f-inc-2", "h1", vec![(home.as_str(), "h1")]),
        (
            "f-complete",
            "h2",
            vec![(home.as_str(), "h2"), (citing.as_str(), "c1")],
        ),
        ("f-waived-1", "h3", vec![(home.as_str(), "h3")]),
        ("f-waived-2", "h4", vec![(home.as_str(), "h4")]),
    ] {
        let created = s
            .create_fact(&w.wiki, &home, home_node, key, &citations)
            .await;
        assert_eq!(
            created.status, 200,
            "fixture createFact {key}: {}",
            created.body
        );
    }
    s.declare_node_type(&w.wiki, "Alpha").await;
    s.declare_node_type(&w.wiki, "Beta").await;
    s.declare_node_type(&w.wiki, "Gamma").await;
    s.assign_instance("Alpha", &doc_a, "n_a", json!({})).await;
    s.assign_instance("Beta", &doc_b, "n_b", json!({})).await;
    s.assign_instance("Gamma", &doc_g, "n_g", json!({})).await;

    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-2",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 2 }),
    )
    .await;
    s.declare_rule(
        &w.wiki,
        "alpha-grounded-by-1",
        applies_node("Alpha"),
        "grounded_by",
        json!({ "minDistinctDocuments": 1 }),
    )
    .await;
    s.declare_rule(
        &w.wiki,
        "beta-grounded-by-1",
        applies_node("Beta"),
        "grounded_by",
        json!({ "minDistinctDocuments": 1 }),
    )
    .await;
    for key in ["f-waived-1", "f-waived-2"] {
        let waived = s
            .declare_waiver(
                &w.wiki,
                "fact-grounded-by-2",
                fact_subject(&w.wiki, key),
                "accepted gap",
            )
            .await;
        assert_eq!(
            waived.status, 200,
            "fixture declareWaiver {key}: {}",
            waived.body
        );
    }

    let v = view_200(&s.view(&w.wiki, "limit=100").await);
    assert_eq!(
        v["candidates"],
        json!(7),
        "SH-46: 5 facts + Alpha + Beta (Gamma has no rule): {v}"
    );
    assert_eq!(
        v["total"],
        json!(4),
        "SH-46: 2 incomplete facts + 2 incomplete nodes: {v}"
    );
    assert_eq!(v["waived"], json!(2), "SH-46: two suppressed subjects: {v}");
    assert_eq!(
        v["candidates"].as_u64().unwrap(),
        v["total"].as_u64().unwrap() + v["waived"].as_u64().unwrap() + 1,
        "SH-46: candidates = total + waived + the one complete fact: {v}"
    );
    assert_eq!(
        v["byType"],
        json!({ "Alpha": 1, "Beta": 1 }),
        "SH-46: byType over incomplete node types only, no Gamma and no zero entries: {v}"
    );
    assert_eq!(
        v["bySubjectKind"],
        json!({ "node": 2, "fact": 2 }),
        "SH-46: both keys, summing to total: {v}"
    );
    assert_aggregate_identities(&v);

    let listed = items(&v);
    assert_eq!(
        listed.len(),
        4,
        "SH-46: the page is the incomplete set: {v}"
    );
    let fact_keys: Vec<&str> = listed.iter().filter_map(fact_key_of).collect();
    assert_eq!(
        fact_keys,
        vec!["f-inc-1", "f-inc-2"],
        "SH-17/SH-42: only the unwaived incomplete facts are listed: {v}"
    );
    assert!(
        listed.iter().all(|i| fact_key_of(i) != Some("f-complete")),
        "SH-17: a satisfied subject is not incomplete"
    );
    let node_ids: Vec<(&str, &str)> = listed.iter().filter_map(node_of).collect();
    assert!(
        node_ids.contains(&(doc_a.as_str(), "n_a")) && node_ids.contains(&(doc_b.as_str(), "n_b")),
        "SH-44: the two rule types' candidates are evaluated: {v}"
    );
    // `waived` and `total` are disjoint: no item's factKey is a waived subject.
    for item in &listed {
        if let Some(key) = fact_key_of(item) {
            assert!(
                !key.starts_with("f-waived"),
                "SH-46: a waived subject is not in total: {item}"
            );
        }
    }
}

/// **SH-42, SH-46 (waived), SH-18.** A live waiver moves a subject from `total` to `waived` and out
/// of the page; retiring it takes effect on the next read and restores the subject.
#[tokio::test]
async fn sh42_a_live_waiver_moves_a_subject_to_waived_and_retiring_restores_it() {
    let w = world("sh42-waiver-move").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "home", None).await;
    s.set_graph(
        &home,
        vec![content_node(&home, "h1", Some("h"))],
        doc_edges(&home, "h1"),
        0,
    )
    .await;
    let created = s
        .create_fact(&w.wiki, &home, "h1", "gap", &[(&home, "h1")])
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);
    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-2",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 2 }),
    )
    .await;

    let before = view_200(&s.view(&w.wiki, "subjectKind=fact&limit=100").await);
    assert_eq!(before["total"], json!(1), "{before}");
    assert_eq!(before["waived"], json!(0));
    assert_eq!(before["candidates"], json!(1));
    assert_eq!(items(&before).len(), 1);

    let declared = s
        .declare_waiver(
            &w.wiki,
            "fact-grounded-by-2",
            fact_subject(&w.wiki, "gap"),
            "accepted: the annex is scanned",
        )
        .await;
    assert_eq!(
        declared.status, 200,
        "the waiver declares: {}",
        declared.body
    );
    let waived = view_200(&s.view(&w.wiki, "subjectKind=fact&limit=100").await);
    assert_eq!(
        waived["total"],
        json!(0),
        "SH-17/SH-42: the waived subject leaves the incomplete set: {waived}"
    );
    assert_eq!(
        waived["waived"],
        json!(1),
        "SH-46: suppression is counted in waived: {waived}"
    );
    assert_eq!(waived["candidates"], json!(1), "{waived}");
    assert_eq!(items(&waived).len(), 0, "{waived}");

    let retired = s
        .retire_waiver(&w.wiki, "fact-grounded-by-2", fact_subject(&w.wiki, "gap"))
        .await;
    assert_eq!(retired.status, 200, "the waiver retires: {}", retired.body);
    let restored = view_200(&s.view(&w.wiki, "subjectKind=fact&limit=100").await);
    assert_eq!(
        restored["total"],
        json!(1),
        "SH-18/SH-42: a retired waiver restores the subject on the next read: {restored}"
    );
    assert_eq!(restored["waived"], json!(0), "{restored}");
    assert_eq!(fact_key_of(&items(&restored)[0]), Some("gap"), "{restored}");
}

/// **SH-42 (a satisfied subject), SH-46, E2-4.** A waiver on a currently satisfied subject is
/// accepted and **inert**: it suppresses no violation and is **not** counted in `waived`.
#[tokio::test]
async fn sh42_a_waiver_on_a_satisfied_subject_counts_nothing() {
    let w = world("sh42-satisfied-waiver").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "home", None).await;
    let citing = s.create_document(&w.wiki, "citing", None).await;
    s.set_graph(
        &home,
        vec![content_node(&home, "h1", Some("h"))],
        doc_edges(&home, "h1"),
        0,
    )
    .await;
    s.set_graph(
        &citing,
        vec![content_node(&citing, "c1", Some("c"))],
        doc_edges(&citing, "c1"),
        0,
    )
    .await;
    let created = s
        .create_fact(
            &w.wiki,
            &home,
            "h1",
            "complete-fact",
            &[(&home, "h1"), (&citing, "c1")],
        )
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);
    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-2",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 2 }),
    )
    .await;

    let before = view_200(&s.view(&w.wiki, "subjectKind=fact&limit=100").await);
    assert_eq!(before["candidates"], json!(1), "{before}");
    assert_eq!(before["total"], json!(0));
    assert_eq!(before["waived"], json!(0));

    let declared = s
        .declare_waiver(
            &w.wiki,
            "fact-grounded-by-2",
            fact_subject(&w.wiki, "complete-fact"),
            "standing acceptance",
        )
        .await;
    assert_eq!(
        declared.status, 200,
        "SH-42/E1-5: a waiver on a satisfied subject is accepted: {}",
        declared.body
    );

    let after = view_200(&s.view(&w.wiki, "subjectKind=fact&limit=100").await);
    assert_eq!(
        after["total"],
        json!(0),
        "SH-42: no violation is suppressed: {after}"
    );
    assert_eq!(
        after["waived"],
        json!(0),
        "SH-46: an inert waiver is not counted in waived: {after}"
    );
    assert_eq!(
        after["candidates"],
        json!(1),
        "the subject is still a candidate"
    );
    assert_eq!(items(&after).len(), 0);
}

/// **SH-46, SH-42, SH-20.** `waived` counts **suppression**, never waiver rows: a subject with one
/// waived and one live violation stays in `total` (with the live violation only and the violations
/// still `ruleKey`-ascending), and only a subject whose every violation is waived moves to
/// `waived`.
#[tokio::test]
async fn sh46_waived_counts_suppressed_subjects_not_partially_waived_ones() {
    let w = world("sh46-partial-waiver").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "homes", None).await;
    s.set_graph(
        &home,
        vec![
            content_node(&home, "h1", Some("h")),
            content_node(&home, "h2", Some("h")),
        ],
        doc_edges(&home, "h1"),
        0,
    )
    .await;
    for (home_node, key) in [("h1", "p"), ("h2", "q")] {
        let created = s
            .create_fact(&w.wiki, &home, home_node, key, &[(&home, home_node)])
            .await;
        assert_eq!(
            created.status, 200,
            "fixture createFact {key}: {}",
            created.body
        );
    }
    // Two live rules, both violated by both facts: keys order "aaa" < "zzz".
    s.declare_rule(
        &w.wiki,
        "aaa-grounded-by-9",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 9 }),
    )
    .await;
    s.declare_rule(
        &w.wiki,
        "zzz-grounded-by-2",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 2 }),
    )
    .await;

    let all = view_200(&s.view(&w.wiki, "subjectKind=fact&limit=100").await);
    assert_eq!(all["total"], json!(2), "{all}");
    assert_eq!(all["waived"], json!(0));
    let listed = items(&all);
    let q = expect_fact(&listed, "q");
    assert_eq!(
        violation_keys(q),
        vec![
            "aaa-grounded-by-9".to_string(),
            "zzz-grounded-by-2".to_string()
        ],
        "SH-20: violations are ruleKey-ascending: {q}"
    );

    // Waive one of P's two violations: P stays incomplete under the live one.
    let declared = s
        .declare_waiver(
            &w.wiki,
            "zzz-grounded-by-2",
            fact_subject(&w.wiki, "p"),
            "one gap accepted",
        )
        .await;
    assert_eq!(declared.status, 200, "{}", declared.body);

    let partial = view_200(&s.view(&w.wiki, "subjectKind=fact&limit=100").await);
    assert_eq!(
        partial["total"],
        json!(2),
        "SH-46: a partially waived subject is incomplete and in total: {partial}"
    );
    assert_eq!(
        partial["waived"],
        json!(0),
        "SH-46: waived counts suppression only: {partial}"
    );
    let listed_partial = items(&partial);
    let p = expect_fact(&listed_partial, "p");
    assert_eq!(
        violation_keys(p),
        vec!["aaa-grounded-by-9".to_string()],
        "SH-42: the waived violation is excluded from the item: {p}"
    );

    // Waive its second violation: now every violation is waived and P is suppressed.
    let declared = s
        .declare_waiver(
            &w.wiki,
            "aaa-grounded-by-9",
            fact_subject(&w.wiki, "p"),
            "both gaps accepted",
        )
        .await;
    assert_eq!(declared.status, 200, "{}", declared.body);

    let suppressed = view_200(&s.view(&w.wiki, "subjectKind=fact&limit=100").await);
    assert_eq!(
        suppressed["total"],
        json!(1),
        "SH-42: P leaves the incomplete set: {suppressed}"
    );
    assert_eq!(
        suppressed["waived"],
        json!(1),
        "SH-46: P is the one suppressed subject: {suppressed}"
    );
    assert_eq!(
        fact_key_of(&items(&suppressed)[0]),
        Some("q"),
        "SH-17: only Q remains: {suppressed}"
    );
}

// =============================================================================================
// SH-12 / SH-16 — the two non-document predicates
// =============================================================================================

/// **SH-12 (E4-2, E4-3), SH-20.** `required_property` reads the instance map of the **rule's arm
/// type**: with rules on both `Alpha` and `Beta`, a node annotated with both and the `Beta` property
/// present is complete, while the node whose `Beta` map is empty is incomplete — even though its
/// *reported* (lexicographically first, `Alpha`) map carries the property name. The multi-type node
/// is one subject, reports `Alpha`, and `?type=Beta` does not return it.
#[tokio::test]
async fn sh12_required_property_reads_the_rules_arm_type_on_a_multi_type_node() {
    let w = world("sh12-multi-type").await;
    let s = &w.srv;

    let doc = s.create_document(&w.wiki, "multi", None).await;
    s.set_graph(
        &doc,
        vec![
            content_node(&doc, "m1", Some("m")),
            content_node(&doc, "m2", Some("m")),
        ],
        doc_edges(&doc, "m1"),
        0,
    )
    .await;
    s.declare_node_type(&w.wiki, "Alpha").await;
    s.declare_node_type(&w.wiki, "Beta").await;
    s.declare_node_property(&w.wiki, "Alpha", "alpha_only")
        .await;
    s.declare_node_property(&w.wiki, "Alpha", "shared").await;
    s.declare_node_property(&w.wiki, "Beta", "shared").await;
    // m1: Beta's map has `shared`; m2: only the reported Alpha map has it.
    s.assign_instance("Alpha", &doc, "m1", json!({ "alpha_only": "a" }))
        .await;
    s.assign_instance("Beta", &doc, "m1", json!({ "shared": "b" }))
        .await;
    s.assign_instance(
        "Alpha",
        &doc,
        "m2",
        json!({ "alpha_only": "a", "shared": "a" }),
    )
    .await;
    s.assign_instance("Beta", &doc, "m2", json!({})).await;

    s.declare_rule(
        &w.wiki,
        "alpha-requires-alpha-only",
        applies_node("Alpha"),
        "required_property",
        json!({ "property": "alpha_only" }),
    )
    .await;
    s.declare_rule(
        &w.wiki,
        "beta-requires-shared",
        applies_node("Beta"),
        "required_property",
        json!({ "property": "shared" }),
    )
    .await;

    let all = view_200(&s.view(&w.wiki, "limit=100").await);
    assert_eq!(
        all["candidates"],
        json!(2),
        "SH-44/E4-3: both multi-typed nodes are one subject each: {all}"
    );
    assert_eq!(
        all["total"],
        json!(1),
        "E4-2: m1 satisfies both arms; m2 violates the Beta arm: {all}"
    );
    let listed = items(&all);
    assert!(
        find_node(&listed, &doc, "m1").is_none(),
        "E4-2: the node whose Beta map carries `shared` is complete: {all}"
    );
    let m2 = expect_node(&listed, &doc, "m2");
    assert_node_item(m2, "Alpha", true);
    assert_eq!(
        violation_keys(m2),
        vec!["beta-requires-shared".to_string()],
        "E4-2: the arm-type map decides (Alpha's `shared` does not satisfy a Beta rule): {m2}"
    );
    assert_eq!(
        measured(m2, "beta-requires-shared"),
        0,
        "E3-1: a non-document predicate carries measuredDocuments 0: {m2}"
    );
    let reason = violations(m2)[0]["reason"]
        .as_str()
        .expect("a rendered reason")
        .to_lowercase();
    assert!(
        reason.contains("shared"),
        "SH-20: the reason names the property; got {reason:?}"
    );
    assert_eq!(
        all["byType"],
        json!({ "Alpha": 1 }),
        "E4-3: a multi-type node is bucketed once, under its reported type: {all}"
    );

    let alpha = view_200(&s.view(&w.wiki, "type=Alpha&limit=100").await);
    assert_eq!(
        alpha["total"],
        json!(1),
        "E4-3: ?type= selects the reported type: {alpha}"
    );
    let beta = view_200(&s.view(&w.wiki, "type=Beta&limit=100").await);
    assert_eq!(
        beta["total"],
        json!(0),
        "E4-3: a node filed under Alpha is not returned for ?type=Beta: {beta}"
    );
}

/// **SH-16 (N-8), E3-1.** `reference_state` is stated over the four states directly: `Fresh` and
/// `Resolved` satisfy; `Stale`, `Broken` and a `null`/unknown state violate. Both halves of the
/// crosslink's value-dependence are exercised (a value-carrying crosslink's `Stale` half and a
/// pointer-only crosslink's `Resolved`/`Broken` half), and the unknown state is the cross-wiki
/// reference the read does not validate (see the header reading).
#[tokio::test]
async fn sh16_reference_state_all_four_states_and_an_unknown_state() {
    let w = world("sh16-reference-state").await;
    let s = &w.srv;

    let subjects = s.create_document(&w.wiki, "subjects", None).await;
    let target = s.create_document(&w.wiki, "target", None).await;
    s.set_graph(
        &target,
        vec![content_node(&target, "t1", Some("hello"))],
        doc_edges(&target, "t1"),
        0,
    )
    .await;
    // The foreign wiki's live target: the cross-wiki reference is not validated, so its state is
    // the unknown (`null`) state SH-16 makes a violation.
    let foreign_wiki = s.create_wiki("sh16-foreign").await;
    let foreign = s.create_document(&foreign_wiki, "foreign", None).await;
    s.set_graph(
        &foreign,
        vec![content_node(&foreign, "f1", Some("far"))],
        doc_edges(&foreign, "f1"),
        0,
    )
    .await;

    let mut nodes = Vec::new();
    for (id, value) in [
        ("s_fresh", Some("hello")),
        ("s_resolved", Some("x")),
        ("s_stale", Some("zzz")),
        ("s_broken", Some("x")),
        ("s_cross_value_stale", Some("zzz")),
        ("s_cross_ptr_resolved", None),
        ("s_cross_ptr_broken", None),
        ("s_unknown", Some("x")),
    ] {
        nodes.push(content_node(&subjects, id, value));
    }
    let mut edges = vec![edge(
        "DocHead",
        (&subjects, "ROOT"),
        (&subjects, "s_fresh"),
        None,
        false,
    )];
    edges.push(edge(
        "DocEnd",
        (&subjects, "s_fresh"),
        (&subjects, "END"),
        None,
        false,
    ));
    // Fresh (embed whose snapshot equals the canonical value).
    edges.push(edge(
        "Embed",
        (&subjects, "s_fresh"),
        (&target, "t1"),
        None,
        false,
    ));
    // Resolved (link to a live target).
    edges.push(edge(
        "Link",
        (&subjects, "s_resolved"),
        (&target, "t1"),
        None,
        false,
    ));
    // Stale (embed whose snapshot differs).
    edges.push(edge(
        "Embed",
        (&subjects, "s_stale"),
        (&target, "t1"),
        None,
        false,
    ));
    // Broken (link to a missing target).
    edges.push(edge(
        "Link",
        (&subjects, "s_broken"),
        ("ghost-doc", "gone"),
        None,
        false,
    ));
    // Value-carrying crosslink in its Fresh/Stale half (value differs → Stale).
    edges.push(edge(
        "Crosslink",
        (&subjects, "s_cross_value_stale"),
        (&target, "t1"),
        None,
        false,
    ));
    // Pointer-only crosslink in its Resolved/Broken half.
    edges.push(edge(
        "Crosslink",
        (&subjects, "s_cross_ptr_resolved"),
        (&target, "t1"),
        None,
        false,
    ));
    edges.push(edge(
        "Crosslink",
        (&subjects, "s_cross_ptr_broken"),
        ("ghost-doc", "gone"),
        None,
        false,
    ));
    // Cross-wiki live target: unknown (null).
    edges.push(edge(
        "Link",
        (&subjects, "s_unknown"),
        (&foreign, "f1"),
        None,
        true,
    ));
    s.set_graph(&subjects, nodes, edges, 0).await;

    s.declare_node_type(&w.wiki, "Claim").await;
    for (id, _) in [
        ("s_fresh", 0),
        ("s_resolved", 0),
        ("s_stale", 0),
        ("s_broken", 0),
        ("s_cross_value_stale", 0),
        ("s_cross_ptr_resolved", 0),
        ("s_cross_ptr_broken", 0),
        ("s_unknown", 0),
    ] {
        s.assign_instance("Claim", &subjects, id, json!({})).await;
    }
    s.declare_rule(
        &w.wiki,
        "reference-state",
        applies_node("Claim"),
        "reference_state",
        json!({}),
    )
    .await;

    let v = view_200(&s.view(&w.wiki, "type=Claim&limit=100").await);
    assert_eq!(v["candidates"], json!(8), "{v}");
    assert_eq!(
        v["total"],
        json!(5),
        "SH-16: Stale, Broken and null violate; Fresh and Resolved satisfy: {v}"
    );
    let listed = items(&v);
    for (id, why) in [
        ("s_stale", "a Stale embed violates"),
        ("s_broken", "a Broken link violates"),
        (
            "s_cross_value_stale",
            "a value-carrying crosslink's Stale half violates",
        ),
        (
            "s_cross_ptr_broken",
            "a pointer-only crosslink's Broken half violates",
        ),
        ("s_unknown", "an unknown (null) state violates"),
    ] {
        let item = expect_node(&listed, &subjects, id);
        assert_eq!(
            violation_keys(item),
            vec!["reference-state".to_string()],
            "SH-16: {why}: {item}"
        );
        assert_eq!(
            measured(item, "reference-state"),
            0,
            "E3-1: a non-document predicate carries measuredDocuments 0: {item}"
        );
    }
    for (id, why) in [
        ("s_fresh", "Fresh satisfies"),
        ("s_resolved", "Resolved satisfies"),
        (
            "s_cross_ptr_resolved",
            "a pointer-only crosslink's Resolved half satisfies",
        ),
    ] {
        assert!(
            find_node(&listed, &subjects, id).is_none(),
            "SH-16: {why}; got {v}"
        );
    }
}

// =============================================================================================
// SH-19 / SH-26 / SH-37 — the derived, read-only surface
// =============================================================================================

/// **SH-19.** A wiki with **no live rule** is complete: 200 with `items: []`, `total: 0` and the
/// other aggregates zeroed — an empty result, never an error.
#[tokio::test]
async fn sh19_a_wiki_with_no_live_rule_is_complete_and_empty() {
    let w = world("sh19-empty").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "home", None).await;
    s.set_graph(
        &home,
        vec![content_node(&home, "h1", Some("h"))],
        doc_edges(&home, "h1"),
        0,
    )
    .await;
    let created = s
        .create_fact(&w.wiki, &home, "h1", "anything", &[(&home, "h1")])
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);

    // No query at all: this cell also observes SH-28's documented default of 20.
    let v = view_200(&s.view(&w.wiki, "").await);
    assert_eq!(
        v["items"],
        json!([]),
        "SH-19: an empty result, never an error"
    );
    assert_eq!(v["total"], json!(0));
    assert_eq!(v["waived"], json!(0));
    assert_eq!(
        v["candidates"],
        json!(0),
        "SH-19/SH-44: the candidate set is the live rules' subjects, so it is empty: {v}"
    );
    assert_eq!(v["byType"], json!({}));
    assert_eq!(
        v["bySubjectKind"],
        json!({ "node": 0, "fact": 0 }),
        "SH-46: both keys are always present: {v}"
    );
    assert_eq!(v["order"], json!("interconnectedness"));
    assert_eq!(v["limit"], json!(20), "SH-28: the default is 20");
    assert_eq!(v["offset"], json!(0));
    assert!(
        v["watermark"].as_str().is_some(),
        "SH-29: the view reports the evaluation's watermark: {v}"
    );
}

/// **SH-26 (E2-6).** The view never writes: no `/changes` row is emitted, no cursor moves, and two
/// identical reads over an unchanged store are identical.
#[tokio::test]
async fn sh26_the_view_writes_nothing() {
    let w = world("sh26-read-only").await;
    let s = &w.srv;

    let home = s.create_document(&w.wiki, "home", None).await;
    s.set_graph(
        &home,
        vec![content_node(&home, "h1", Some("h"))],
        doc_edges(&home, "h1"),
        0,
    )
    .await;
    let created = s
        .create_fact(&w.wiki, &home, "h1", "gap", &[(&home, "h1")])
        .await;
    assert_eq!(created.status, 200, "fixture createFact: {}", created.body);
    s.declare_rule(
        &w.wiki,
        "fact-grounded-by-2",
        applies_fact(),
        "grounded_by",
        json!({ "minDistinctDocuments": 2 }),
    )
    .await;
    let declared = s
        .declare_waiver(
            &w.wiki,
            "fact-grounded-by-2",
            fact_subject(&w.wiki, "gap"),
            "standing acceptance",
        )
        .await;
    assert_eq!(declared.status, 200, "{}", declared.body);

    let (head_before, rows_before) = s.changes_head().await;
    let first = view_200(&s.view(&w.wiki, "limit=100").await);
    let second = view_200(&s.view(&w.wiki, "limit=100").await);
    let (head_after, rows_after) = s.changes_head().await;

    assert_eq!(
        first, second,
        "SH-25/SH-26: two identical reads over an unchanged store are identical"
    );
    assert_eq!(
        head_after, head_before,
        "SH-26: the view moves no cursor; before {head_before}, after {head_after}"
    );
    assert_eq!(
        rows_after, rows_before,
        "SH-26: the view emits no `/changes` row"
    );
    assert!(
        rows_after
            .iter()
            .all(|(_, kind)| kind != "should_have_view"),
        "SH-26: no evaluation-state row is framed"
    );
}

/// **SH-37 (E1-7).** The seventh route's unknown wiki is 404 `wiki_not_found` — asserted here,
/// because `GET /wikis/:id/incomplete` is unit 2's route.
#[tokio::test]
async fn sh37_an_unknown_wiki_is_404_on_the_view() {
    let s = Server::spawn().await;
    let r = s.get("/wikis/no-such-wiki/incomplete").await;
    read_error(&r, 404, "wiki_not_found");
}
