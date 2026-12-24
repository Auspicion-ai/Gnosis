//! **`ONTOLOGY-SHOULD-HAVE` unit 2 — SH-47's measured-cost bench.**
//!
//! SH-47 makes the measured cost **normative**: the unit records, in its DONE
//! row, the wall-clock per request at a **stated candidate count** and a
//! **stated live-waiver count**, on the target box, before claiming any ceiling.
//! This target is that bench. It is `#[ignore]`d because it seeds a real graph
//! (it is not a correctness cell) and is run explicitly:
//!
//! ```text
//! cargo test --test should_have_view_bench -- --ignored --nocapture
//! ```
//!
//! It seeds, through the ordinary routes:
//!
//! * `CANDIDATES` `Claim` instances, each with the **four** score terms live —
//!   three citing documents (`C`), one outgoing reference (`R`), one relation
//!   peer (`P`) and two community memberships (`M`) — so the measured path is
//!   the extended evaluation D3-4 activated, not the one-term one;
//! * `WAIVERS` live waivers on distinct subjects (they suppress; the rest stay
//!   incomplete), so the waiver read and suppression pass are exercised;
//! * `REQUESTS` timed `GET /wikis/:id/incomplete?limit=20` requests over the same
//!   unchanged store.
//!
//! It prints the candidate count, the live-waiver count, the aggregate split and
//! the per-request wall-clock (min / median / mean / max), plus the box's CPU.

use std::io::BufRead;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

const CANDIDATES: usize = 500;
const WAIVERS: usize = 50;
const REQUESTS: usize = 10;
const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");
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

fn cpu_model() -> String {
    std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|text| {
            text.lines()
                .find(|line| line.starts_with("model name"))
                .and_then(|line| line.split_once(':'))
                .map(|(_, value)| value.trim().to_string())
        })
        .unwrap_or_else(|| "unknown".to_string())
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
            serde_json::from_str(&text).unwrap_or(Value::String(text))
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

    async fn doc(&self, wiki: &str, title: &str) -> String {
        let (status, response) = self
            .post(
                "/documents",
                &envelope(
                    "createDocument",
                    json!({
                        "caller": "user:alice", "wikiId": wiki,
                        "body": {"title": title, "tags": null, "author": null},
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

    async fn set_graph(
        &self,
        document_id: &str,
        nodes: Vec<Value>,
        mut edges: Vec<Value>,
        base_revision: u64,
    ) {
        let first = nodes[0]["node_id"].as_str().expect("node id").to_string();
        let last = nodes[nodes.len() - 1]["node_id"]
            .as_str()
            .expect("node id")
            .to_string();
        edges.push(edge(document_id, "ROOT", document_id, &first, "DocHead"));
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
                            "title": null, "tags": null,
                        },
                    }),
                ),
            )
            .await;
        assert_eq!(status, 200, "updateDocument {document_id}: {response}");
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

    async fn instance(&self, type_name: &str, document_id: &str, node_id: &str) {
        let (status, response) = self
            .post(
                "/ontology/instances",
                &envelope(
                    "assignOntologyInstance",
                    json!({
                        "caller": "user:alice", "entity": "node", "type": type_name,
                        "documentId": document_id, "nodeId": node_id, "properties": {},
                    }),
                ),
            )
            .await;
        assert_eq!(status, 200, "assignOntologyInstance {node_id}: {response}");
    }

    async fn rule(&self, wiki: &str, key: &str, applies_to: Value, kind: &str, params: Value) {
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
    }

    async fn waiver(&self, wiki: &str, key: &str, document_id: &str, node_id: &str) {
        let (status, response) = self
            .post(
                &format!("/wikis/{wiki}/waivers"),
                &envelope(
                    "declareWaiver",
                    json!({
                        "caller": "user:alice", "wikiId": wiki, "ruleKey": key,
                        "subject": {
                            "subjectKind": "node",
                            "documentId": document_id,
                            "nodeId": node_id,
                        },
                        "reason": "bench acceptance",
                        "authorship": authorship(),
                    }),
                ),
            )
            .await;
        assert_eq!(status, 200, "declareWaiver {node_id}: {response}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "SH-47 bench: seeds a real graph and measures wall-clock; run explicitly"]
async fn should_have_incomplete_view_bench() {
    let api = Api::spawn().await;
    let wiki = api.wiki("bench").await;
    api.declare_type(&wiki, "Claim").await;

    // The subject document: one Claim instance per candidate, plus two Community
    // nodes per candidate (the incoming `Member` edges — the `M` term), one
    // outgoing `Link` per candidate (the `R` term) and one `Relation` peer (the
    // `P` term).
    let subject_doc = api.doc(&wiki, "subjects").await;
    let target_doc = api.doc(&wiki, "target").await;
    api.set_graph(
        &target_doc,
        vec![node(&target_doc, "t", "Content", Some("target"))],
        vec![],
        0,
    )
    .await;
    let mut nodes = Vec::with_capacity(CANDIDATES * 3);
    let mut edges = Vec::new();
    for i in 0..CANDIDATES {
        let id = format!("s{i:04}");
        nodes.push(node(&subject_doc, &id, "Content", Some("v")));
        let community = format!("c{i:04}");
        nodes.push(node(&subject_doc, &community, "Community", None));
        nodes.push(node(&subject_doc, &format!("c2{i:04}"), "Community", None));
        edges.push(edge(&subject_doc, &community, &subject_doc, &id, "Member"));
        edges.push(edge(
            &subject_doc,
            &format!("c2{i:04}"),
            &subject_doc,
            &id,
            "Member",
        ));
        edges.push(edge(&subject_doc, &id, &target_doc, "t", "Link"));
        edges.push(edge(&subject_doc, &id, &target_doc, "t", "Relation"));
    }
    api.set_graph(&subject_doc, nodes, edges, 0).await;

    // Three citing documents, each citing every candidate once (`C` = 3, deduped
    // by document).
    for c in 0..3 {
        let citing = api.doc(&wiki, &format!("cite-{c}")).await;
        let mut nodes = Vec::with_capacity(CANDIDATES);
        let mut edges = Vec::with_capacity(CANDIDATES);
        for i in 0..CANDIDATES {
            let id = format!("src{i:04}");
            nodes.push(node(&citing, &id, "Content", None));
            edges.push(edge(
                &citing,
                &id,
                &subject_doc,
                &format!("s{i:04}"),
                "Link",
            ));
        }
        api.set_graph(&citing, nodes, edges, 0).await;
    }

    for i in 0..CANDIDATES {
        api.instance("Claim", &subject_doc, &format!("s{i:04}"))
            .await;
    }

    // `minDistinctDocuments: 10` — every candidate violates (C = 3).
    api.rule(
        &wiki,
        "claim-cited",
        json!({"subjectKind": "node", "type": "Claim"}),
        "grounded_by",
        json!({"minDistinctDocuments": 10}),
    )
    .await;
    for i in 0..WAIVERS {
        api.waiver(&wiki, "claim-cited", &subject_doc, &format!("s{i:04}"))
            .await;
    }

    // Warm-up (the first request pays any lazy index work), then the timed run.
    let (status, warm) = api.get(&format!("/wikis/{wiki}/incomplete?limit=20")).await;
    assert_eq!(status, 200, "the warm-up request: {warm}");
    assert_eq!(warm["candidates"], json!(CANDIDATES), "candidates: {warm}");
    assert_eq!(warm["waived"], json!(WAIVERS), "waived: {warm}");
    assert_eq!(warm["total"], json!(CANDIDATES - WAIVERS), "total: {warm}");

    let mut samples: Vec<Duration> = Vec::with_capacity(REQUESTS);
    for _ in 0..REQUESTS {
        let started = Instant::now();
        let (status, body) = api.get(&format!("/wikis/{wiki}/incomplete?limit=20")).await;
        let elapsed = started.elapsed();
        assert_eq!(status, 200, "a timed request: {body}");
        assert_eq!(body["total"], json!(CANDIDATES - WAIVERS));
        samples.push(elapsed);
    }
    samples.sort();
    let min = samples[0];
    let median = samples[samples.len() / 2];
    let max = samples[samples.len() - 1];
    let mean: Duration = samples.iter().sum::<Duration>() / samples.len() as u32;

    println!("\n=== SH-47: GET /wikis/:id/incomplete measured cost ===");
    println!("box:            {}", cpu_model());
    println!("candidates:     {CANDIDATES}");
    println!("live waivers:   {WAIVERS}");
    println!("incomplete:     {}", CANDIDATES - WAIVERS);
    println!("requests timed: {REQUESTS} (limit=20, one unchanged store)");
    println!("min:            {:.3} ms", min.as_secs_f64() * 1000.0);
    println!("median:         {:.3} ms", median.as_secs_f64() * 1000.0);
    println!("mean:           {:.3} ms", mean.as_secs_f64() * 1000.0);
    println!("max:            {:.3} ms", max.as_secs_f64() * 1000.0);
    println!("=====================================================\n");
}
