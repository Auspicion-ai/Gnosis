//! **`ONTOLOGY-WIKI-SCOPED` — stage 1's red-first cells.**
//!
//! Authority: `docs/specs/ontology-wiki-scoped-review.md` (revision 3, approved at
//! gate 1, six `C` items decided 2026-12-23). This target is **stage 1** of the
//! ruling's C-5 order (§12): the registry split + the store-level record + the
//! fork + the routes. **Stage 2** (the export's ontology block and the `instance`
//! item kind) and **stage 3** (the import's restore of both) are deliberately
//! **not** written here.
//!
//! Written from the contract alone. Every cell names the clause it reddens, and
//! every assertion below is a sentence of that clause or of the §4/§5/§6/§7
//! sections the clause delegates to. Where a clause's behaviour cannot be
//! produced on this tree through a served route, the cell is `#[ignore]`d with
//! the missing seam named in its reason — never replaced by a store-file writer.
//!
//! **The three ignored cells, and why (one seam).** A pre-fork store is a
//! store-level `:Meta{name:'ontology_registry'}` record at format ≤ 3, with **no
//! `layout`** and **no** `ontology_registry_wiki` record. No route on this tree
//! writes `registry_schema_version`, `layout`, `migrations` or a per-wiki record:
//! the only in-repo producers are lib-level seeds that reach through
//! `RelateStore::engine().connection()` and hand-write the record. That is a
//! store-file writer, and the brief withholds it, so `ow16_*` and the post-fork
//! half of `ow6_*` are skipped rather than invented. The reachable substitute for
//! the fork — a format-4-without-`layout` refusal — **is** asserted
//! (`ow2_a_format_four_store_without_a_layout_is_refused`); it needs only the
//! removal of one field from a record this build itself wrote.
//!
//! Census re-derived at red time against **this** tree (post-import base):
//! `route_bijection()` **46** rows / **39** distinct paths / **7** two-verb paths,
//! live `router()` **40** `.route(` calls, non-exempt AUTH **45**, AUTH executed
//! **287**, caps `[99, 40, 31, 41, 94, 40, 55]` summing **400**, fifteen
//! `CLASS_*` request-encoding terms summing **45**. The unit owes **47 / 40 / 7 /
//! 41 / 46 / 291 / [101, 40, 31, 37, 96, 40, 55] / 400 / sixteen terms / 46**
//! (§7.1, §7.3, H-1); the census cells assert those literals against the files
//! that carry them.

#![allow(clippy::needless_option_as_deref, clippy::assertions_on_constants)]

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde_json::{json, Value};

use gnosis::ontology::{
    OntologyConstraintKind, OntologyEntity, OntologyIdentity, OntologyValueType,
    FORK_WALL_CLOCK_CEILING, INIT_CONSTRAINTS, REGISTRY_SCHEMA_VERSION_CURRENT,
    REGISTRY_SCHEMA_VERSION_LEGACY, REGISTRY_SCHEMA_VERSION_MIGRATED,
};
use gnosis::relate::RelateStore;
use gnosis::route_bijection;
use gnosis::{Edge, EdgeKind, Graph, Node, NodeId, NodeKind, WikiId};

// ---------------------------------------------------------------------------
// Constants pinned by the contract
// ---------------------------------------------------------------------------

const FRAME_PREFIX: &str = "gnosis-server: transport token: ";
const SCHEMA_VERSION: i64 = 1;
const ID_FORMAT: &str = "opaque-string-v1";

/// OW-7/§6.1: the appended route, its row, and its contract-pinned handler name.
const PER_WIKI_ROUTE: &str = "GET /wikis/:id/ontology";
const PER_WIKI_ROUTE_INDEX: usize = 46; // row 47, 0-based
const PER_WIKI_HANDLER: &str = "wiki_ontology_read_handler";

/// §7.1: the figures this unit owes at the post-import base.
const ROWS_AFTER: usize = 47;
const PATHS_AFTER: usize = 40;
const TWO_VERB_AFTER: usize = 7;
const ROUTER_CALLS_AFTER: usize = 41;
const NON_EXEMPT_AFTER: usize = 46;
const AUTH_EXECUTED_AFTER: u64 = 291;
const CAP_TOTAL: u64 = 400;
const CLASS_TERMS_AFTER: usize = 16;

/// §5.4: the reserved built-ins a wiki may never shadow (INV-OW-4, OW-1 M-2).
const RESERVED_NODE_KINDS: [&str; 4] = ["Content", "Fact", "Reference", "Community"];
const STORAGE_LABELS: [&str; 7] = [
    "wiki_id",
    "doc_id",
    "node_key",
    "community_id",
    "alias_key",
    "canonical_key",
    "fact_uid",
];

/// OW-6/§7.2 (B-2): the one identity-column table both sweeps consult.
const ANNOTATION_IDENTITY_COLUMNS: [&str; 11] = [
    "entity",
    "doc_id",
    "node_id",
    "edge_key",
    "src_doc",
    "src_node",
    "tgt_doc",
    "tgt_node",
    "kind",
    "relation_type",
    "wiki_id",
];

/// §6.1: rows 1–46 at the post-import base, in order. The appended route lands
/// **after** them, and every one of these keeps its position and its bytes (§6.1's
/// append rule; `route_bijection_pregrowth_rows_keep_their_positions`).
const LANDED_ROWS_46: [(&str, &str); 46] = [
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
        "retire_rule_handler",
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
];

// ---------------------------------------------------------------------------
// Fixtures through the landed routes
// ---------------------------------------------------------------------------

fn envelope(method: &str, args: Value) -> Value {
    json!({
        "schemaVersion": SCHEMA_VERSION,
        "idFormat": ID_FORMAT,
        "payload": { "method": method, "args": args }
    })
}

fn authorship() -> Value {
    json!({ "source": "Human", "authority": "HumanSenior" })
}

fn free_port() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    l.local_addr().expect("local_addr").port()
}

/// OW-5's `<w>`: the wiki id lower-cased when it is already `^[a-z0-9]+(_[a-z0-9]+)*$`,
/// else every byte outside `[a-z0-9]` folded to `_`, runs collapsed and edges trimmed.
fn wiki_term(wiki_id: &str) -> String {
    let lowered = wiki_id.to_ascii_lowercase();
    let already = !lowered.is_empty()
        && lowered
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !lowered.starts_with('_')
        && !lowered.ends_with('_')
        && !lowered.contains("__");
    if already {
        return lowered;
    }
    let mut out = String::new();
    let mut last_underscore = false;
    for ch in lowered.chars() {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
            out.push(ch);
            last_underscore = false;
        } else if !last_underscore {
            out.push('_');
            last_underscore = true;
        }
    }
    out.trim_matches('_').to_string()
}

// ---------------------------------------------------------------------------
// Stage-1b instruments: forge a pre-fork store, seed a document, measure the
// native catalog. These use the engine connection the same way `ow2` already
// does; the review's "no store-file writer" premise is not a contract limit.
// ---------------------------------------------------------------------------

/// Seed a wiki document with the given content node ids and the legal
/// DocHead/NextSection/DocEnd frame.
fn seed_doc(store: &RelateStore, wiki: &str, nodes: &[&str]) -> String {
    let wiki_id = WikiId(wiki.to_string());
    let doc = store
        .create_document(&wiki_id, "T", &[], None)
        .expect("create document")
        .document_id;
    let graph_nodes: Vec<Node> = nodes
        .iter()
        .map(|n| Node {
            document_id: doc.clone(),
            node_id: NodeId((*n).to_string()),
            kind: NodeKind::Content,
            value: Some(format!("body {n}")),
            fact_key: None,
            target: None,
        })
        .collect();
    let mut edges = vec![Edge {
        source: (doc.clone(), NodeId("ROOT".to_string())),
        target: (doc.clone(), NodeId(nodes[0].to_string())),
        kind: EdgeKind::DocHead,
        state: None,
        cross_wiki: false,
        relation_type: None,
    }];
    for pair in nodes.windows(2) {
        edges.push(Edge {
            source: (doc.clone(), NodeId(pair[0].to_string())),
            target: (doc.clone(), NodeId(pair[1].to_string())),
            kind: EdgeKind::NextSection,
            state: None,
            cross_wiki: false,
            relation_type: None,
        });
    }
    edges.push(Edge {
        source: (doc.clone(), NodeId(nodes[nodes.len() - 1].to_string())),
        target: (doc.clone(), NodeId("END".to_string())),
        kind: EdgeKind::DocEnd,
        state: None,
        cross_wiki: false,
        relation_type: None,
    });
    store
        .update_document_meta(
            &doc,
            &Graph {
                nodes: graph_nodes,
                edges,
            },
            &[],
            0,
            None,
            None,
        )
        .expect("seed the graph");
    doc.0
}

/// Forge a pre-fork store from a store this build created: move its one
/// per-wiki record's declarations to the store-level record, set the recorded
/// format to `rsv`, remove `layout`, and (unless `keep_per_wiki`) delete the
/// per-wiki record — the fork input.
fn forge_prefork(store: &RelateStore, rsv: u32, keep_per_wiki: bool) {
    let wiki = store
        .list_wikis()
        .ok()
        .and_then(|wikis| wikis.into_iter().next())
        .map(|w| w.wiki_id.0);
    let mut c = store.engine().connection().expect("a connection");
    let (types, properties, constraints, versions) = match &wiki {
        Some(wiki) => {
            let mut p = BTreeMap::new();
            p.insert(
                "wiki".to_string(),
                relate::Value::String(wiki.clone().into()),
            );
            let r = c
                .query_with_params(
                    "MATCH (m:Meta {name: 'ontology_registry_wiki', wiki_id: $wiki}) \
                     RETURN m.types AS types, m.properties AS properties, \
                            m.constraints AS constraints, m.versions AS versions",
                    p,
                )
                .expect("the per-wiki record reads");
            match r.rows.first() {
                Some(row) => (
                    row[0].as_string().unwrap_or("[]").to_string(),
                    row[1].as_string().unwrap_or("[]").to_string(),
                    row[2].as_string().unwrap_or("[]").to_string(),
                    row[3].as_string().unwrap_or("[]").to_string(),
                ),
                None => (
                    "[]".to_string(),
                    "[]".to_string(),
                    "[]".to_string(),
                    "[]".to_string(),
                ),
            }
        }
        None => (
            "[]".to_string(),
            "[]".to_string(),
            "[]".to_string(),
            "[]".to_string(),
        ),
    };
    let mut params = BTreeMap::new();
    params.insert("types".to_string(), relate::Value::String(types.into()));
    params.insert(
        "properties".to_string(),
        relate::Value::String(properties.into()),
    );
    params.insert(
        "constraints".to_string(),
        relate::Value::String(constraints.into()),
    );
    params.insert(
        "versions".to_string(),
        relate::Value::String(versions.into()),
    );
    params.insert("rsv".to_string(), relate::Value::Int(i64::from(rsv)));
    c.query_with_params(
        "MATCH (m:Meta {name: 'ontology_registry'}) \
         SET m.types = $types, m.properties = $properties, m.constraints = $constraints, \
             m.versions = $versions, m.version = 0, m.registry_schema_version = $rsv, \
             m.migrations = '[]' \
         REMOVE m.layout",
        params,
    )
    .expect("the pre-fork store-level record is written");
    if !keep_per_wiki {
        c.query("MATCH (m:Meta {name: 'ontology_registry_wiki'}) DELETE m")
            .expect("the per-wiki record is removed");
    }
}

/// The native constraints currently in the schema.
fn native_names(store: &RelateStore) -> Vec<String> {
    let mut c = store.engine().connection().expect("a connection");
    let result = c.query("SHOW CONSTRAINTS").expect("SHOW CONSTRAINTS");
    let index = result
        .header
        .columns
        .iter()
        .position(|column| column == "name")
        .expect("a name column");
    result
        .rows
        .iter()
        .filter_map(|row| row[index].as_string().map(str::to_string))
        .collect()
}

// ---------------------------------------------------------------------------
// The spawned bin + the authenticated client
// ---------------------------------------------------------------------------

struct Resp {
    status: u16,
    content_type: String,
    body: String,
}

impl Resp {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or_else(|e| {
            panic!(
                "a JSON body was expected from a {} response ({e}); got {:?} — an UNREGISTERED \
                 path answers an empty 404, so an empty body here means the route is absent",
                self.status, self.body
            )
        })
    }

    fn payload(&self) -> Value {
        let body = self.json();
        body.get("payload")
            .cloned()
            .unwrap_or_else(|| panic!("the F2 envelope carries `payload`: {body}"))
    }

    fn error_code(&self) -> String {
        // The declaration family nests refusals at `payload.error`; a plain-JSON
        // read answers at the top level (§6.3).
        let body = self.json();
        body.pointer("/payload/error/code")
            .or_else(|| body.get("code"))
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("a refusal carries a code: {body}"))
            .to_string()
    }

    fn error_message(&self) -> String {
        let body = self.json();
        body.pointer("/payload/error/message")
            .or_else(|| body.get("message"))
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("a refusal carries a message: {body}"))
            .to_string()
    }
}

struct Api {
    child: Child,
    base: String,
    client: reqwest::Client,
}

impl Drop for Api {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Api {
    /// Spawn `gnosis-server` on an ephemeral loopback port, hermetically: the
    /// in-memory boot store only, no provider knobs.
    async fn spawn() -> Api {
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
            .timeout(Duration::from_secs(60))
            .build()
            .expect("build the client");

        let api = Api {
            child,
            base,
            client,
        };
        for _ in 0..200 {
            if let Ok(r) = api.send(reqwest::Method::GET, "/engine/status", None).await {
                if r.status == 200 {
                    return api;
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
        let content_type = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let text = resp.text().await.unwrap_or_default();
        Ok(Resp {
            status,
            content_type,
            body: text,
        })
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

    // -- landed fixtures -----------------------------------------------------

    async fn wiki(&self, name: &str) -> String {
        let r = self
            .post(
                "/wikis",
                &envelope(
                    "createWiki",
                    json!({ "caller": "user:alice", "name": name }),
                ),
            )
            .await;
        assert_eq!(r.status, 200, "fixture createWiki refused: {}", r.body);
        r.json()
            .pointer("/payload/result/wiki_id")
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("createWiki result.wiki_id: {}", r.body))
            .to_string()
    }

    /// One document carrying the given content node ids (the `doc-head`/`doc-end`
    /// frame the update route expects).
    async fn document_with(&self, wiki: &str, title: &str, nodes: &[&str]) -> String {
        let r = self
            .post(
                "/documents",
                &envelope(
                    "createDocument",
                    json!({
                        "caller": "user:alice",
                        "wikiId": wiki,
                        "body": { "title": title, "tags": null, "author": null }
                    }),
                ),
            )
            .await;
        assert_eq!(r.status, 200, "fixture createDocument refused: {}", r.body);
        let doc = r
            .json()
            .pointer("/payload/result/document_id")
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("createDocument document_id: {}", r.body))
            .to_string();

        let graph_nodes: Vec<Value> = nodes
            .iter()
            .map(|n| {
                json!({
                    "document_id": doc,
                    "node_id": n,
                    "kind": "Content",
                    "value": format!("body {n}"),
                    "fact_key": null,
                    "target": null,
                })
            })
            .collect();
        let mut graph_edges = vec![json!({
            "source": [doc, "ROOT"],
            "target": [doc, nodes[0]],
            "kind": "DocHead",
            "state": null,
            "cross_wiki": false,
            "relation_type": null,
        })];
        for pair in nodes.windows(2) {
            graph_edges.push(json!({
                "source": [doc, pair[0]],
                "target": [doc, pair[1]],
                "kind": "NextSection",
                "state": null,
                "cross_wiki": false,
                "relation_type": null,
            }));
        }
        graph_edges.push(json!({
            "source": [doc, nodes[nodes.len() - 1]],
            "target": [doc, "END"],
            "kind": "DocEnd",
            "state": null,
            "cross_wiki": false,
            "relation_type": null,
        }));

        let r = self
            .post(
                &format!("/documents/{doc}/update"),
                &envelope(
                    "updateDocument",
                    json!({
                        "caller": "user:alice",
                        "documentId": doc,
                        "body": {
                            "base_revision": 0,
                            "graph": { "nodes": graph_nodes, "edges": graph_edges },
                            "title": null,
                            "tags": null
                        }
                    }),
                ),
            )
            .await;
        assert_eq!(r.status, 200, "fixture updateDocument refused: {}", r.body);
        doc
    }

    // -- the ontology family, with the wiki argument ------------------------

    async fn declare_type(&self, wiki: &str, entity: &str, name: &str) -> Resp {
        self.post(
            "/ontology/types",
            &envelope(
                "declareOntologyType",
                json!({ "caller": "user:alice", "entity": entity, "wikiId": wiki, "name": name }),
            ),
        )
        .await
    }

    async fn declare_property(
        &self,
        wiki: &str,
        type_name: &str,
        name: &str,
        value_type: &str,
    ) -> Resp {
        self.post(
            "/ontology/properties",
            &envelope(
                "declareOntologyProperty",
                json!({
                    "caller": "user:alice", "entity": "node", "wikiId": wiki,
                    "type": type_name, "name": name, "valueType": value_type,
                    "required": false, "default": null,
                }),
            ),
        )
        .await
    }

    async fn declare_constraint(
        &self,
        wiki: &str,
        type_name: &str,
        property: &str,
        kind: &str,
    ) -> Resp {
        self.post(
            "/ontology/constraints",
            &envelope(
                "declareOntologyConstraint",
                json!({
                    "caller": "user:alice", "entity": "node", "wikiId": wiki,
                    "type": type_name, "property": property, "kind": kind,
                }),
            ),
        )
        .await
    }

    /// OW-9: the instance **write** takes **no** `wikiId` — the document decides.
    async fn annotate_node(&self, type_name: &str, doc: &str, node: &str) -> Resp {
        self.post(
            "/ontology/instances",
            &envelope(
                "assignOntologyInstance",
                json!({
                    "caller": "user:alice", "entity": "node", "type": type_name,
                    "documentId": doc, "nodeId": node, "properties": {},
                }),
            ),
        )
        .await
    }

    /// OW-7: `GET /wikis/:id/ontology` — plain JSON, no envelope.
    async fn wiki_ontology(&self, wiki: &str) -> Resp {
        self.get(&format!("/wikis/{wiki}/ontology")).await
    }

    /// OW-7: `GET /ontology` — the store-level read, path and shape unchanged.
    async fn store_ontology(&self, query: &str) -> Resp {
        self.get(&format!("/ontology{query}")).await
    }

    async fn instances(&self, query: &str) -> Resp {
        self.get(&format!("/ontology/instances?{query}")).await
    }

    async fn rule(&self, wiki: &str, key: &str, applies_to: Value) -> Resp {
        self.post(
            &format!("/wikis/{wiki}/rules"),
            &envelope(
                "declareRule",
                json!({
                    "caller": "user:alice", "wikiId": wiki, "ruleKey": key,
                    "appliesTo": applies_to, "kind": "grounded_by",
                    "params": { "minDistinctDocuments": 1 },
                    "severity": "should", "authorship": authorship(),
                }),
            ),
        )
        .await
    }

    async fn incomplete(&self, wiki: &str) -> Resp {
        self.get(&format!("/wikis/{wiki}/incomplete?limit=50"))
            .await
    }
}

fn names_wiki_id(message: &str) -> bool {
    message.to_ascii_lowercase().contains("wikiid")
}

fn node_type_names(body: &Value) -> Vec<String> {
    body["nodeTypes"]
        .as_array()
        .unwrap_or_else(|| panic!("nodeTypes is an array: {body}"))
        .iter()
        .map(|t| {
            t["name"]
                .as_str()
                .unwrap_or_else(|| panic!("a declaration carries its name: {t}"))
                .to_string()
        })
        .collect()
}

// ===========================================================================
// OW-1 — a registry is a wiki's, and it is identified by its wiki
// ===========================================================================

/// **OW-1 / INV-OW-1 / T-OW-1.** A declaration lands in the wiki it names and
/// is invisible to every sibling: A's write serves in `GET /wikis/A/ontology`
/// and not in B's; B keeps reading an **empty registry at the store's format**
/// (absence is not an error and is not a 404); an unknown wiki is 404
/// `wiki_not_found`.
#[tokio::test]
async fn ow1_a_declaration_is_visible_only_in_its_own_wikis_registry() {
    let api = Api::spawn().await;
    let a = api.wiki("Alpha").await;
    let b = api.wiki("Beta").await;
    let term_a = wiki_term(&a);
    let term_b = wiki_term(&b);
    assert_ne!(term_a, term_b, "the fixture's two wikis normalise apart");

    // B reads an empty registry before anything is declared anywhere.
    let before = api.wiki_ontology(&b).await;
    assert_eq!(
        before.status, 200,
        "an existing wiki with no record reads 200: {}",
        before.body
    );
    let before = before.json();
    assert_eq!(before["wikiId"], json!(b));
    assert_eq!(
        before["version"],
        json!(0),
        "an absent record is an empty registry (OW-1)"
    );
    assert_eq!(before["nodeTypes"], json!([]));
    assert_eq!(before["registrySchemaVersion"], json!(4));

    let declared = api.declare_type(&a, "node", "Person").await;
    assert_eq!(
        declared.status, 200,
        "the declaration into A lands: {}",
        declared.body
    );
    let payload = declared.payload();
    assert_eq!(
        payload["result"]["wikiId"],
        json!(a),
        "OW-8: the declaration view echoes the wiki it landed in: {payload}"
    );
    assert!(
        payload.get("commitToken").is_some(),
        "OW-8: an applied declaration carries its commit token: {payload}"
    );

    let served = api.wiki_ontology(&a).await;
    assert_eq!(
        served.status, 200,
        "GET /wikis/{a}/ontology: {}",
        served.body
    );
    assert!(
        served.content_type.starts_with("application/json"),
        "OW-7: the per-wiki read is plain JSON — no envelope, no cursor; got {:?}",
        served.content_type
    );
    let served = served.json();
    assert_eq!(served["wikiId"], json!(a));
    assert_eq!(
        served["wikiTerm"],
        json!(term_a),
        "OW-5: the term is served"
    );
    assert_eq!(
        served["registrySchemaVersion"],
        json!(4),
        "OW-2: one format, store-level"
    );
    assert_eq!(served["version"], json!(1));
    assert_eq!(node_type_names(&served), vec!["Person".to_string()]);
    assert_eq!(
        served["nodeTypes"][0]["wikiId"],
        json!(a),
        "§4.1: the declaration carries its wiki (denormalised from the record key)"
    );
    assert_eq!(
        served["builtins"]["nodeKinds"],
        json!(RESERVED_NODE_KINDS),
        "OW-7: every wiki sees the same store-global 4 kinds"
    );
    assert_eq!(
        served["builtins"]["edgeKinds"].as_array().map(Vec::len),
        Some(9)
    );
    assert_eq!(
        served["builtins"]["constraints"].as_array().map(Vec::len),
        Some(7)
    );

    // B is untouched by A's declaration — INV-OW-1's whole claim.
    let b_body = api.wiki_ontology(&b).await;
    assert_eq!(b_body.status, 200);
    let b_body = b_body.json();
    assert_eq!(
        b_body["nodeTypes"],
        json!([]),
        "OW-1: a declaration in A is invisible to B: {b_body}"
    );
    assert_eq!(b_body["version"], json!(0));
    assert_eq!(b_body["counts"]["nodeTypes"], json!(0));

    // T-OW-16's second arm: an unknown wiki is the landed 404.
    let unknown = api.wiki_ontology("wiki-does-not-exist").await;
    assert_eq!(
        unknown.status, 404,
        "an unknown wiki is not-found: {}",
        unknown.body
    );
    assert_eq!(unknown.error_code(), "wiki_not_found");
}

/// **OW-1 (M-2) / INV-OW-4 / T-OW-18.** The reservation is store-global: a wiki
/// does not get a private reserved set, so the 4 built-in kind tokens and the
/// seven storage labels are refused as names in **every** wiki, and
/// `INIT_CONSTRAINTS` stays 7 (`C-4` ruled the eighth constraint out).
#[tokio::test]
async fn ow1_the_reserved_sets_stay_store_wide() {
    assert_eq!(
        INIT_CONSTRAINTS.len(),
        7,
        "C-4 (decided 2026-12-23): INIT_CONSTRAINTS stays 7 — the per-wiki record's \
         uniqueness rests on MERGE + ontology_lock + the single-writer lease"
    );

    let api = Api::spawn().await;
    let a = api.wiki("Alpha").await;
    let b = api.wiki("Beta").await;

    for wiki in [&a, &b] {
        for reserved in RESERVED_NODE_KINDS {
            let r = api.declare_type(wiki, "node", reserved).await;
            assert_eq!(
                r.status, 400,
                "OW-1/§3.5: the reserved token {reserved:?} is refused in every wiki \
                 ({wiki}): {}",
                r.body
            );
            assert_eq!(r.error_code(), "validation_error", "{reserved:?} in {wiki}");
        }
    }

    // The storage labels are refused as **property** names too (a wiki may not
    // shadow the field set — §2.3's closed graph model).
    assert_eq!(api.declare_type(&a, "node", "Person").await.status, 200);
    assert_eq!(api.declare_type(&b, "node", "Person").await.status, 200);
    for wiki in [&a, &b] {
        for label in STORAGE_LABELS {
            let r = api.declare_property(wiki, "Person", label, "string").await;
            assert_eq!(
                r.status, 400,
                "OW-1/INV-OW-4: the storage label {label:?} is reserved in every wiki \
                 ({wiki}): {}",
                r.body
            );
            assert_eq!(r.error_code(), "validation_error", "{label:?} in {wiki}");
        }
    }
}

// ===========================================================================
// OW-2 — the store-level record keeps the format and the migration log
// ===========================================================================

/// **OW-2 / §4.1 / T-OW-4 (the B-1 cell).** A store **this build creates** is
/// born in the *fresh* state: one store-level `:Meta{name:'ontology_registry'}`
/// carrying `layout:'per-wiki'`, `registry_schema_version:4` and `migrations:'[]'`
/// and **nothing else** — the five declaration keys left the creation statement;
/// it opens, it serves `200`, and it is **not** a fork candidate (a reopen with a
/// wiki present writes no `wikiScope` record and no per-wiki record).
#[tokio::test]
async fn ow2_a_fresh_store_is_born_at_format_four_and_is_not_a_fork_candidate() {
    // -- the record itself (the B-1 fix, read at the record) ----------------
    let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
    assert_eq!(
        store.registry_schema_version(),
        4,
        "§5.1: the readable current format"
    );
    let body = store.ontology_registry();
    assert_eq!(body.registry_schema_version, 4);
    assert!(body.valid, "a fresh store is valid: {:?}", body.errors);
    assert!(
        store.ontology_migrations().is_empty(),
        "migrations:'[]' on a fresh store"
    );
    drop(store);

    let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
    let mut conn = store.engine().connection().expect("a connection");
    let read = conn
        .query(
            "MATCH (m:Meta {name: 'ontology_registry'}) RETURN m.layout, m.version, \
             m.types, m.properties, m.constraints, m.versions, \
             m.registry_schema_version, m.migrations",
        )
        .expect("the store-level record reads");
    assert_eq!(read.rows.len(), 1, "OW-2: exactly one store-level record");
    let row = &read.rows[0];
    assert_eq!(
        row[0].as_string().as_deref(),
        Some("per-wiki"),
        "§4.1: init_schema writes layout:'per-wiki' — the B-1 creation row"
    );
    for (index, field) in [
        (1usize, "version"),
        (2, "types"),
        (3, "properties"),
        (4, "constraints"),
        (5, "versions"),
    ] {
        assert!(
            matches!(row[index], relate::Value::Null),
            "§4.1: the declaration field {field:?} left the creation statement (got {:?})",
            row[index]
        );
    }
    assert!(
        matches!(row[6], relate::Value::Int(4)),
        "§4.1: registry_schema_version is 4 on a store this build creates (got {:?})",
        row[6]
    );
    assert_eq!(
        row[7].as_string().as_deref(),
        Some("[]"),
        "§4.1: migrations is the empty log on a fresh store (got {:?})",
        row[7]
    );

    // -- and it is not a fork candidate -------------------------------------
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    {
        let store = RelateStore::open_path(path, 4).expect("the durable store opens");
        store.create_wiki("Alpha").expect("a wiki exists at reopen");
        assert!(
            store.ontology_migrations().is_empty(),
            "OW-2: a fresh store owes no migration"
        );
    }
    let reopened = RelateStore::open_path(path, 4).expect("the durable store reopens");
    assert_eq!(reopened.registry_schema_version(), 4);
    assert!(
        reopened.ontology_migrations().is_empty(),
        "OW-2/§5.2: a fresh store is NOT a fork candidate — a reopen with a wiki present \
         writes no wikiScope record (the fork's precondition is format ≤ 3 and no layout)"
    );
    assert_eq!(
        reopened.ontology_registry().counts.node_types,
        0,
        "a fresh store holds no declarations, so a fork would have copied nothing"
    );

    // -- the served read is 200, not a corruption refusal -------------------
    let api = Api::spawn().await;
    let served = api.store_ontology("").await;
    assert_eq!(
        served.status, 200,
        "B-1: a fresh store's GET /ontology answers 200 (every new store was unopenable \
         before the creation row): {}",
        served.body
    );
    let served = served.json();
    assert_eq!(served["registrySchemaVersion"], json!(4));
    assert_eq!(served["valid"], json!(true));
    assert_eq!(served["nodeTypes"], json!([]));
    assert_eq!(served["counts"]["nodeTypes"], json!(0));
    assert_eq!(
        served["wikis"],
        json!([]),
        "OW-13: a store with no registry projects []"
    );
}

/// **OW-2 / §5.1 / INV-OW-5.** The readable range is `1..=4`, and the three
/// constants say so: `LEGACY = 1`, `CURRENT = 4`, `MIGRATED = 4` (the upper bound
/// of the range, **not** a trigger — H-7).
#[test]
fn ow2_the_readable_format_range_is_one_to_four() {
    assert_eq!(REGISTRY_SCHEMA_VERSION_LEGACY, 1, "§5.1: the floor stays 1");
    assert_eq!(
        REGISTRY_SCHEMA_VERSION_CURRENT, 4,
        "§5.1: a new store is born at 4"
    );
    assert_eq!(
        REGISTRY_SCHEMA_VERSION_MIGRATED, 4,
        "§5.1/H-7: MIGRATED is the upper bound of the readable range, not a trigger"
    );
    assert!(
        REGISTRY_SCHEMA_VERSION_LEGACY <= REGISTRY_SCHEMA_VERSION_CURRENT
            && REGISTRY_SCHEMA_VERSION_CURRENT == REGISTRY_SCHEMA_VERSION_MIGRATED,
        "the range 1..=4 is contiguous and its top is both the birth format and the bound"
    );
}

/// **OW-2 / §5.4 row 6.** A format-4 store with `layout` absent is the
/// contradictory state — "a format-4 store's layout is not optional" — so the
/// open refuses. (This is the one refusal arm reachable without fabricating a
/// registry: it needs only the removal of the one field this build itself
/// wrote. The other arms need a fabricated pre-fork or half-forked record set,
/// which is the seam named at the head of this file.)
#[test]
fn ow2_a_format_four_store_without_a_layout_is_refused() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    {
        let store = RelateStore::open_path(path, 4).expect("the durable store opens");
        let mut conn = store.engine().connection().expect("a connection");
        conn.query("MATCH (m:Meta {name: 'ontology_registry'}) REMOVE m.layout")
            .expect("the layout is removed — the contradictory state");
    }
    let reopened = RelateStore::open_path(path, 4);
    assert!(
        reopened.is_err(),
        "§5.4 row 6: a format-4 store with no `layout` is corruption — the open must refuse, \
         never guess which side is authoritative"
    );
}

/// **OW-2 / §5.1 / OW-16.** Format 4's closed migration `kind` set grows by
/// exactly one — `wikiScope` — while `labelScope` stays in the enum (its records
/// stay readable; no build after this one produces one).
#[test]
fn ow2_the_wiki_scope_kind_joins_the_closed_migration_set() {
    let src = read_rel("src/ontology.rs");
    let enum_region = item_region(&src, "pub enum OntologyMigrationKind");
    for variant in ["HardRemove", "Rename", "LabelScope", "WikiScope"] {
        assert!(
            enum_region.contains(variant),
            "§5.1: the closed kind enum carries {variant:?} (the set grows by exactly one, and \
             labelScope stays for its landed records)"
        );
    }
    assert!(
        src.contains("\"wikiScope\""),
        "§5.1: the served/stored token is `wikiScope` (the `as_str` arm, the landed spelling \
         mechanism) — the only new kind"
    );
    assert!(
        src.contains("\"labelScope\""),
        "§5.1/§5.6: labelScope's records stay readable — the variant is not deleted"
    );
}

// ===========================================================================
// OW-3 — a type is identified by `(wiki, entity, name)`
// ===========================================================================

/// **OW-3 / INV-OW-6 / T-OW-2/T-OW-3(a).** The same type name in two wikis is
/// **two declarations**: both succeed, both serve, and neither is the other's
/// `409`. Within one wiki an identical redeclaration is the landed token-less,
/// version-free no-op (no `resultVersion`, no `commitToken`, no version bump,
/// nothing written).
#[tokio::test]
async fn ow3_the_same_type_name_in_two_wikis_is_two_declarations() {
    let api = Api::spawn().await;
    let a = api.wiki("Alpha").await;
    let b = api.wiki("Beta").await;

    assert_eq!(
        api.declare_type(&a, "node", "Person").await.status,
        200,
        "Person lands in A"
    );
    assert_eq!(
        api.declare_type(&b, "node", "Person").await.status,
        200,
        "OW-3: the same (entity, name) in B is a second declaration, never a 409"
    );

    let a_body = api.wiki_ontology(&a).await.json();
    let b_body = api.wiki_ontology(&b).await.json();
    assert_eq!(node_type_names(&a_body), vec!["Person".to_string()]);
    assert_eq!(node_type_names(&b_body), vec!["Person".to_string()]);
    assert_ne!(
        a_body["nodeTypes"][0]["contentHash"], b_body["nodeTypes"][0]["contentHash"],
        "OW-3: the hash preimage carries the wiki term, so the two copies are distinct rows"
    );

    // The identical redeclaration inside A: the pure no-op.
    let version_before = a_body["version"].as_u64().expect("a version");
    let again = api.declare_type(&a, "node", "Person").await;
    assert_eq!(
        again.status, 200,
        "an identical redeclaration is 200: {}",
        again.body
    );
    let payload = again.payload();
    assert!(
        payload.get("commitToken").is_none(),
        "OW-8: the pure no-op is token-less — a token means something was written: {payload}"
    );
    assert!(
        payload.get("resultVersion").is_none(),
        "OW-8: the pure no-op carries no resultVersion: {payload}"
    );
    assert_ne!(
        payload.get("applied"),
        Some(&json!(true)),
        "OW-8: the pure no-op is not an applied write: {payload}"
    );
    let after = api.wiki_ontology(&a).await.json();
    assert_eq!(
        after["version"],
        json!(version_before),
        "OW-8: the no-op does not bump the version"
    );
}

// ===========================================================================
// OW-4 — a property is identified by `(wiki, entity, type, name)`
// ===========================================================================

/// **OW-4 / T-OW-6.** The same property name may carry **different value types**
/// in two wikis for the same type name — the case the store-global model could
/// not express. Inside one wiki, a changed value type is the landed `409`; a
/// sibling's declaration neither conflicts with nor constrains it.
#[tokio::test]
async fn ow4_a_property_change_is_a_conflict_inside_one_wiki_only() {
    let api = Api::spawn().await;
    let a = api.wiki("Alpha").await;
    let b = api.wiki("Beta").await;

    assert_eq!(api.declare_type(&a, "node", "Person").await.status, 200);
    assert_eq!(api.declare_type(&b, "node", "Person").await.status, 200);

    assert_eq!(
        api.declare_property(&a, "Person", "email", "string")
            .await
            .status,
        200,
        "A's Person.email : string"
    );
    assert_eq!(
        api.declare_property(&b, "Person", "email", "int")
            .await
            .status,
        200,
        "OW-4: B's Person.email : int — two declarations, two native schemas, no 409"
    );

    let a_body = api.wiki_ontology(&a).await.json();
    let b_body = api.wiki_ontology(&b).await.json();
    assert_eq!(
        a_body["properties"][0]["valueType"],
        json!("string"),
        "A serves its own value type: {a_body}"
    );
    assert_eq!(
        b_body["properties"][0]["valueType"],
        json!("int"),
        "B serves its own value type: {b_body}"
    );
    assert_eq!(a_body["properties"][0]["wikiId"], json!(a));
    assert_eq!(b_body["properties"][0]["wikiId"], json!(b));

    // A change inside A is A's conflict — and only A's.
    let changed = api.declare_property(&a, "Person", "email", "int").await;
    assert_eq!(
        changed.status, 409,
        "OW-3/OW-4: same (wiki, entity, type, name) + different content is 409: {}",
        changed.body
    );
    assert_eq!(changed.error_code(), "conflict");
    let a_after = api.wiki_ontology(&a).await.json();
    assert_eq!(
        a_after["properties"][0]["valueType"],
        json!("string"),
        "the refused redeclaration wrote nothing"
    );

    // The identical one is the no-op.
    let same = api.declare_property(&a, "Person", "email", "string").await;
    assert_eq!(
        same.status, 200,
        "an identical property redeclaration: {}",
        same.body
    );
    let same_payload = same.payload();
    assert!(
        same_payload.get("commitToken").is_none(),
        "the identical property declaration is the read-only no-op: {}",
        same.body
    );
    assert_eq!(
        b_body["properties"][0]["valueType"],
        json!("int"),
        "B's declaration is untouched by A's conflict and A's no-op"
    );
}

// ===========================================================================
// OW-5 — a constraint is identified by `(wiki, entity, type, property, kind)`
// ===========================================================================

/// **OW-5 / T-OW-10/T-OW-12.** The compiled name and the annotation label carry
/// the normalised wiki term, so one wiki's rule can never govern a sibling's
/// rows. The served declaration `name` is the wiki-scoped compiled name
/// `ont_<entity>_<w>_<type>_<property>_<kind>`, and two wikis declaring the same
/// `(entity, type, property, kind)` hold two names and two declarations.
#[tokio::test]
async fn ow5_a_constraint_carries_the_wiki_term_in_its_compiled_name() {
    let api = Api::spawn().await;
    let a = api.wiki("Alpha").await;
    let b = api.wiki("Beta").await;
    let term_a = wiki_term(&a);
    let term_b = wiki_term(&b);

    for wiki in [&a, &b] {
        assert_eq!(api.declare_type(wiki, "node", "Person").await.status, 200);
        assert_eq!(
            api.declare_property(wiki, "Person", "email", "string")
                .await
                .status,
            200
        );
    }

    let in_a = api
        .declare_constraint(&a, "Person", "email", "unique")
        .await;
    assert_eq!(in_a.status, 200, "A's constraint lands: {}", in_a.body);
    let name_a = in_a
        .json()
        .pointer("/payload/result/name")
        .and_then(Value::as_str)
        .unwrap_or_else(|| {
            panic!(
                "the constraint declaration carries its compiled name: {}",
                in_a.body
            )
        })
        .to_string();
    assert_eq!(
        name_a,
        format!("ont_node_{term_a}_Person_email_unique"),
        "OW-5: the compiled name is `ont_<entity>_<w>_<type>_<prop>_<kind>`, with the \
         normalised term — never the raw id"
    );

    let in_b = api
        .declare_constraint(&b, "Person", "email", "unique")
        .await;
    assert_eq!(
        in_b.status, 200,
        "the same (entity, type, property, kind) in B is a second declaration, not a 409: {}",
        in_b.body
    );
    let name_b = in_b
        .json()
        .pointer("/payload/result/name")
        .and_then(Value::as_str)
        .expect("B's compiled name")
        .to_string();
    assert_eq!(name_b, format!("ont_node_{term_b}_Person_email_unique"));
    assert_ne!(
        name_a, name_b,
        "INV-OW-3: the two names differ, so neither wiki's constraint governs the other's rows"
    );

    let a_body = api.wiki_ontology(&a).await.json();
    assert_eq!(
        a_body["counts"]["constraints"],
        json!(1),
        "A serves its own single constraint: {a_body}"
    );
    let b_body = api.wiki_ontology(&b).await.json();
    assert_eq!(
        b_body["counts"]["constraints"],
        json!(1),
        "B serves its own: {b_body}"
    );
    assert_eq!(a_body["constraints"][0]["name"], json!(name_a));
}

// ===========================================================================
// OW-6 — an annotation row carries its wiki (B-2)
// ===========================================================================

/// **OW-6 / §7.2 (B-2) / T-OW-48's table half.** `ANNOTATION_IDENTITY_COLUMNS`
/// goes `[&str; 10] ⇒ [&str; 11]` (the eleventh is `wiki_id`), and **both** sweeps
/// that read it — the §6.4 boot validator and the M2 rename's stored-column check
/// — move with it. The table is the one place the two are allowed to disagree
/// only by being the same table, so this cell reads the table and its two uses.
#[test]
fn ow6_b2_annotation_identity_columns_is_eleven_and_names_wiki_id() {
    let src = read_rel("src/relate/store.rs");
    let start = src
        .find("const ANNOTATION_IDENTITY_COLUMNS")
        .expect("§7.2/B-2: the one identity-column table exists");
    let rest = &src[start..];
    let len_at = rest
        .find("[&str; ")
        .expect("the table is a fixed-length array")
        + "[&str; ".len();
    let len_text: String = rest[len_at..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    assert_eq!(
        len_text, "11",
        "B-2/§7.2: ANNOTATION_IDENTITY_COLUMNS is [&str; 11] — an unlisted `wiki_id` would \
         make every annotation row an undeclared column (valid:false for every wiki)"
    );

    let eq = rest.find('=').expect("the table has an initialiser");
    let open = rest[eq..].find('[').expect("the array literal") + eq + start;
    let close = src[open..].find(']').expect("the array closes") + open;
    let listed: BTreeSet<String> = src[open + 1..close]
        .split(',')
        .filter_map(|token| {
            let token = token.trim();
            let quoted = token.strip_prefix('"')?;
            Some(quoted.trim_end_matches('"').to_string())
        })
        .collect();
    let expected: BTreeSet<String> = ANNOTATION_IDENTITY_COLUMNS
        .iter()
        .map(|c| (*c).to_string())
        .collect();
    assert_eq!(
        listed, expected,
        "B-2: the eleven identity columns are the landed ten plus `wiki_id`"
    );

    let uses = count_occurrences(&src, "ANNOTATION_IDENTITY_COLUMNS");
    assert!(
        uses >= 3,
        "B-2/§7.2: the table has its declaration plus BOTH sweeps (the §6.4 validator and \
         the M2 rename's stored-column check); found {uses} occurrences"
    );
}

/// **OW-6 / B-2 / T-OW-48.** On a **post-fork** store **with annotation rows**,
/// `GET /wikis/:id/ontology` must read `valid:true` and carry **no** `errors`
/// about `wiki_id` — the eleventh identity column is not an undeclared property.
#[test]
fn ow6_b2_a_post_fork_store_with_annotations_reads_valid() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    let wiki;
    {
        let store = RelateStore::open_path(path, 4).expect("the durable store opens");
        wiki = store.create_wiki("W").expect("wiki").wiki_id.0;
        store
            .declare_ontology_type_in(&wiki, OntologyEntity::Node, "Person")
            .expect("the type lands");
        store
            .declare_ontology_property_in(
                &wiki,
                OntologyEntity::Node,
                "Person",
                "email",
                OntologyValueType::String,
                false,
                None,
            )
            .expect("the property lands");
        let doc = seed_doc(&store, &wiki, &["n1"]);
        let mut supplied = BTreeMap::new();
        supplied.insert("email".to_string(), json!("a@b"));
        store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &OntologyIdentity::Node {
                    document_id: doc,
                    node_id: "n1".to_string(),
                },
                &supplied,
            )
            .expect("the annotation lands");
        forge_prefork(&store, 3, false);
    }
    let reopened = RelateStore::open_path(path, 4).expect("the fork opens");
    let body = reopened.wiki_ontology(&wiki).expect("the per-wiki body");
    assert!(
        body.valid,
        "B-2: a forked store with annotation rows is valid: {:?}",
        body.errors
    );
    assert!(
        !body.errors.iter().any(|error| error.contains("wiki_id")),
        "B-2: `wiki_id` is an identity column, not an undeclared property: {:?}",
        body.errors
    );
    assert_eq!(body.counts.properties, 1);
}

// ===========================================================================
// OW-7 — the two reads, and the census the new route owes
// ===========================================================================

/// **OW-7 / §6.1 (H-1) / the census cell.** `GET /wikis/:id/ontology` is row **47**
/// at the post-import base: appended after row 46, GET-only, its own handler, one
/// distinct path, one live registration. Rows 1–46 keep their positions and bytes,
/// and `47 = 40 paths + 7 two-verb paths`.
#[test]
fn ow7_the_per_wiki_ontology_read_is_row_forty_seven() {
    let table = route_bijection();
    assert_eq!(
        table.len(),
        ROWS_AFTER,
        "§6.1/§7.1: 46 ⇒ 47 rows (the appended read)"
    );
    for (index, landed) in LANDED_ROWS_46.iter().enumerate() {
        assert_eq!(
            &table[index],
            landed,
            "§6.1: row {} keeps its position and bytes — the new row is APPENDED, never \
             inserted",
            index + 1
        );
    }
    assert_eq!(
        table[PER_WIKI_ROUTE_INDEX],
        (PER_WIKI_ROUTE, PER_WIKI_HANDLER),
        "§6.1: row 47 is `GET /wikis/:id/ontology` served by `wiki_ontology_read_handler`"
    );

    // The path/verb arithmetic: rows = distinct paths + the second-verb rows.
    let mut verbs_per_path: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (verb_path, _) in table {
        let (verb, path) = verb_path
            .split_once(' ')
            .unwrap_or_else(|| panic!("a bijection row is `VERB /path`: {verb_path:?}"));
        verbs_per_path.entry(path).or_default().insert(verb);
    }
    assert_eq!(
        verbs_per_path.len(),
        PATHS_AFTER,
        "§7.1: 39 ⇒ 40 distinct paths"
    );
    let two_verb = verbs_per_path
        .values()
        .filter(|verbs| verbs.len() == 2)
        .count();
    assert_eq!(two_verb, TWO_VERB_AFTER, "§7.1: the two-verb set stays 7");
    assert_eq!(
        table.len(),
        PATHS_AFTER + TWO_VERB_AFTER,
        "§6.1: 47 = 40 paths + 7 second verbs"
    );
    assert_eq!(
        verbs_per_path["/wikis/:id/ontology"].len(),
        1,
        "§6.1: the new path carries ONE verb, so it is not an eighth two-verb path"
    );
    let handlers: BTreeSet<&str> = table.iter().map(|(_, handler)| *handler).collect();
    assert_eq!(
        handlers.len(),
        ROWS_AFTER,
        "§6.1: the handler field stays a bijection — one distinct handler for the new row"
    );

    // The live registration count is a source-text fact (`fn router`'s `.route(`).
    let bin = read_rel("src/bin/gnosis_server.rs");
    let router = item_region(&bin, "fn router(");
    assert_eq!(
        count_occurrences(router, ".route("),
        ROUTER_CALLS_AFTER,
        "§7.1: the live `router()` moves 40 ⇒ 41 registrations"
    );
    assert_eq!(
        count_occurrences(router, "/wikis/:id/ontology"),
        1,
        "§6.1: the new path is registered exactly once"
    );
}

/// **OW-7 / §7.3 / H-1 / M-3.** The AUTH census the route owes, asserted at the
/// files that carry it: non-exempt rows `45 ⇒ 46`, executed `287 ⇒ 291`, the
/// **seven** pinned caps re-budgeted so their **sum** stays `400`
/// (`P-IM-44` 99 ⇒ 101, `P-IM-48` 94 ⇒ 96, `P-IM-47` 41 ⇒ 37 absorbs the offset),
/// and the request-encoding partition gaining **one** term (the plain-JSON read)
/// — fifteen terms summing 45 ⇒ sixteen summing 46.
#[test]
fn ow7_the_auth_census_moves_one_row_and_four_cells_and_holds_its_caps() {
    let auth = read_rel("tests/auth_transport_conformance.rs");
    assert_eq!(
        int_const(&auth, "TOTAL_ROWS"),
        ROWS_AFTER as u64,
        "§7.2: `TOTAL_ROWS` 46 ⇒ 47"
    );
    assert_eq!(
        int_const(&auth, "NON_EXEMPT_ROWS"),
        NON_EXEMPT_AFTER as u64,
        "§7.2: `NON_EXEMPT_ROWS` 45 ⇒ 46 — the new read is non-exempt"
    );
    assert_eq!(
        int_const(&auth, "ROUTER_ROUTE_CALLS"),
        ROUTER_CALLS_AFTER as u64,
        "§7.2: `ROUTER_ROUTE_CALLS` 40 ⇒ 41"
    );
    assert_eq!(
        int_const(&auth, "DISTINCT_PATHS"),
        PATHS_AFTER as u64,
        "§7.2: `DISTINCT_PATHS` 39 ⇒ 40"
    );
    let two_verb_len: String = {
        let at = auth
            .find("const TWO_VERB_PATHS: [&str; ")
            .expect("the two-verb path table")
            + "const TWO_VERB_PATHS: [&str; ".len();
        auth[at..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect()
    };
    assert_eq!(
        two_verb_len,
        TWO_VERB_AFTER.to_string(),
        "§7.2: `TWO_VERB_PATHS` is unchanged at 7 — the new path carries one verb"
    );

    // The request-encoding partition gains one term, and its sum moves with the
    // row count (the partition is the identity, not the prose decomposition).
    let classes = class_constants(&auth);
    assert_eq!(
        classes.len(),
        CLASS_TERMS_AFTER,
        "§7.2: the partition gains exactly one term (the plain-JSON read); found {}: {:?}",
        classes.len(),
        classes.keys().collect::<Vec<_>>()
    );
    assert_eq!(
        classes.values().sum::<u64>(),
        NON_EXEMPT_AFTER as u64,
        "§7.2: the sixteen request-encoding classes sum to the 46 non-exempt rows"
    );

    let props = read_rel("tests/props_auth.rs");
    assert_eq!(
        int_const(&props, "NON_EXEMPT_ROWS"),
        NON_EXEMPT_AFTER as u64,
        "§7.2: props_auth's own `NON_EXEMPT_ROWS` 45 ⇒ 46"
    );
    assert_eq!(
        int_const(&props, "AUTH_EXECUTED_TOTAL"),
        AUTH_EXECUTED_AFTER,
        "§7.3: four new AUTH cells (the new read × 200/401/404/empty) take executed 287 ⇒ 291"
    );
    assert_eq!(
        int_const(&props, "AUTH_CAP_TOTAL"),
        CAP_TOTAL,
        "§7.3/M-3: the cap total stays 400"
    );
    assert_eq!(
        int_const(&props, "B_AUTH_IM44"),
        101,
        "§7.3: P-IM-44 99 ⇒ 101"
    );
    assert_eq!(
        int_const(&props, "B_AUTH_IM48"),
        96,
        "§7.3: P-IM-48 94 ⇒ 96"
    );
    assert_eq!(
        int_const(&props, "B_AUTH_IM47"),
        37,
        "§7.3: P-IM-47 absorbs the offset 41 ⇒ 37, so the seven-term sum is unchanged"
    );
    let caps = pinned_caps(&props);
    assert_eq!(
        caps,
        vec![101, 40, 31, 37, 96, 40, 55],
        "§7.3/M-3: the SEVEN pinned terms are the vector — the five B_AUTH_IM44..48 are not \
         the whole of it"
    );
    assert_eq!(
        caps.iter().sum::<u64>(),
        CAP_TOTAL,
        "§7.3: the caps are re-budgeted, not raised — Σ = 400"
    );
}

/// **OW-7 / M-4 / C-6 (T-OW-17).** `GET /ontology` keeps its path, method, handler
/// and key set, and generalises to the store's **registries**: `counts` counts
/// **declaration copies** (N × M after copy-all) and `distinct` carries the
/// **by-key** count beside it; `wikis[]` is one entry per wiki, ordered `wikiId`
/// ascending, with counts and the term and no names; the format is one number;
/// and a stray `?wikiId=` does **not** filter.
#[tokio::test]
async fn ow7_the_store_level_read_serves_copies_and_distinct() {
    let api = Api::spawn().await;
    let a = api.wiki("Alpha").await;
    let b = api.wiki("Beta").await;
    assert!(a < b, "the fixture's ids order ascending: {a} < {b}");

    for wiki in [&a, &b] {
        assert_eq!(api.declare_type(wiki, "node", "Person").await.status, 200);
    }
    assert_eq!(
        api.declare_property(&a, "Person", "email", "string")
            .await
            .status,
        200
    );
    assert_eq!(
        api.declare_property(&b, "Person", "email", "int")
            .await
            .status,
        200
    );

    let served = api.store_ontology("").await;
    assert_eq!(
        served.status, 200,
        "GET /ontology keeps its path: {}",
        served.body
    );
    let body = served.json();

    assert_eq!(
        body["registrySchemaVersion"],
        json!(4),
        "OW-2/INV-OW-5: the store body serves the one format"
    );
    assert_eq!(
        body["counts"],
        json!({
            "nodeTypes": 2,
            "relationshipTypes": 0,
            "properties": 2,
            "constraints": 0
        }),
        "M-4/C-6: `counts` counts declaration COPIES — one type per wiki reads 2 (N × M): {body}"
    );
    assert_eq!(
        body["distinct"],
        json!({
            "nodeTypes": 1,
            "relationshipTypes": 0,
            "properties": 1,
            "constraints": 0
        }),
        "M-4/C-6: `distinct` is the by-key count — one distinct type, one distinct property: {body}"
    );
    assert_eq!(
        node_type_names(&body),
        vec!["Person".to_string(), "Person".to_string()],
        "OW-7: every landed key keeps its type and reading — the array is the copies, in \
         per-wiki order: {body}"
    );

    let wikis = body["wikis"]
        .as_array()
        .unwrap_or_else(|| panic!("`wikis[]` is served: {body}"));
    assert_eq!(wikis.len(), 2, "OW-7: one entry per wiki: {body}");
    assert_eq!(
        wikis[0]["wikiId"],
        json!(a),
        "OW-7: ordered wikiId ascending"
    );
    assert_eq!(wikis[1]["wikiId"], json!(b));
    assert_eq!(wikis[0]["term"], json!(wiki_term(&a)));
    assert_eq!(wikis[1]["term"], json!(wiki_term(&b)));
    assert_eq!(
        wikis[0]["version"],
        json!(2),
        "OW-7: A's version is its own decls (Person + email = 2), not the store's"
    );
    assert_eq!(wikis[0]["valid"], json!(true));
    assert_eq!(
        wikis[0]["counts"],
        json!({
            "nodeTypes": 1,
            "relationshipTypes": 0,
            "properties": 1,
            "constraints": 0
        }),
        "OW-7: each entry carries that wiki's four counts"
    );

    // The U4 rule: a stray `wikiId` on the store-level path is ignored — it does
    // NOT filter (a filter that looks like a scope is how a caller comes to
    // believe the store read is a wiki read).
    let stray = api.store_ontology(&format!("?wikiId={a}")).await;
    assert_eq!(stray.status, 200);
    let stray = stray.json();
    assert_eq!(
        stray["counts"], body["counts"],
        "OW-7: a stray ?wikiId= does not filter the store-level read: {stray}"
    );
    assert_eq!(
        stray["wikis"], body["wikis"],
        "OW-7: the same per-wiki summary"
    );
    assert_eq!(stray["distinct"], body["distinct"]);
}

// ===========================================================================
// OW-8 — a declaration names its wiki; an absent or unknown wiki is refused
// ===========================================================================

/// **OW-8 / §6.3 (T-OW-20).** `payload.args` gains a **required** `wikiId`; an
/// absent, non-string or empty one is `400 validation_error` naming `wikiId` at
/// the family's `payload.error` nesting (the envelope decodes; the *arg* is
/// refused); an unknown wiki is the landed `404 wiki_not_found`; and the applied
/// view echoes the wiki.
#[tokio::test]
async fn ow8_a_declaration_names_its_wiki_and_an_absent_one_is_refused() {
    let api = Api::spawn().await;
    let a = api.wiki("Alpha").await;

    for (label, args) in [
        (
            "absent",
            json!({ "caller": "user:alice", "entity": "node", "name": "Person" }),
        ),
        (
            "empty",
            json!({ "caller": "user:alice", "entity": "node", "wikiId": "", "name": "Person" }),
        ),
        (
            "non-string",
            json!({ "caller": "user:alice", "entity": "node", "wikiId": 7, "name": "Person" }),
        ),
    ] {
        let r = api
            .post("/ontology/types", &envelope("declareOntologyType", args))
            .await;
        assert_eq!(
            r.status, 400,
            "OW-8: a {label} `wikiId` is 400 validation_error: {}",
            r.body
        );
        assert_eq!(r.error_code(), "validation_error", "{label} wikiId");
        assert!(
            names_wiki_id(&r.error_message()),
            "OW-8: the refusal NAMES wikiId — a silent default is the failure clause: {}",
            r.body
        );
        assert!(
            r.json().get("payload").is_some(),
            "OW-8/§14.11 clause 7: the refusal is the family's payload.error nesting, not a \
             transport invalid_envelope: {}",
            r.body
        );
    }

    let unknown = api
        .declare_type("wiki-does-not-exist", "node", "Person")
        .await;
    assert_eq!(
        unknown.status, 404,
        "OW-8: an unknown wiki is the landed 404, not a 400: {}",
        unknown.body
    );
    assert_eq!(unknown.error_code(), "wiki_not_found");

    let landed = api.declare_type(&a, "node", "Person").await;
    assert_eq!(landed.status, 200, "a named wiki lands: {}", landed.body);
    let payload = landed.payload();
    assert_eq!(
        payload["result"]["wikiId"],
        json!(a),
        "OW-8: the view echoes the wiki"
    );
    assert_eq!(
        payload["resultVersion"],
        json!(2),
        "OW-8: the mutating envelope"
    );
    assert!(
        payload["commitToken"]
            .as_str()
            .is_some_and(|t| !t.is_empty()),
        "OW-8: the applied write carries its commit token: {payload}"
    );
}

// ===========================================================================
// OW-9 — the instance write derives its wiki; the instance read requires one
// ===========================================================================

/// **OW-9 / C-2 / H-4 (T-OW-22, T-OW-53).** `GET /ontology/instances` **requires**
/// `wikiId`: absent ⇒ `400 validation_error` naming `wikiId` at the **top level**
/// (a plain-JSON read), on a two-wiki store **and** on a single-wiki store (the
/// argument is required, not conditional). With it, the page carries only that
/// wiki's rows; an unknown wiki is the landed 404. The **write** takes no
/// `wikiId` — the document's wiki decides (OW-6).
#[tokio::test]
async fn ow9_the_instance_read_requires_wiki_id_and_returns_one_wikis_rows() {
    let api = Api::spawn().await;
    let a = api.wiki("Alpha").await;
    let b = api.wiki("Beta").await;
    for wiki in [&a, &b] {
        assert_eq!(api.declare_type(wiki, "node", "Person").await.status, 200);
    }
    let doc_a = api.document_with(&a, "a", &["s"]).await;
    let doc_b = api.document_with(&b, "b", &["s"]).await;
    assert_eq!(
        api.annotate_node("Person", &doc_a, "s").await.status,
        200,
        "OW-9: the instance write takes no wikiId — the document decides"
    );
    assert_eq!(api.annotate_node("Person", &doc_b, "s").await.status, 200);

    // (a) Absent `wikiId` — 400 naming it, at the top level.
    let absent = api.instances("type=Person").await;
    assert_eq!(
        absent.status, 400,
        "OW-9/H-4: absent `wikiId` is a 400 on every store, not only an ambiguous one: {}",
        absent.body
    );
    assert_eq!(absent.error_code(), "validation_error");
    assert!(
        names_wiki_id(&absent.error_message()),
        "OW-9: the refusal names `wikiId`: {}",
        absent.body
    );
    assert!(
        absent.json().get("payload").is_none(),
        "§6.3: the instance read is plain JSON — its 400 is TOP LEVEL, not payload.error: {}",
        absent.body
    );

    // (b) With it — only that wiki's rows.
    let only_a = api.instances(&format!("wikiId={a}&type=Person")).await;
    assert_eq!(only_a.status, 200, "the per-wiki page: {}", only_a.body);
    let only_a = only_a.json();
    assert_eq!(
        only_a["total"],
        json!(1),
        "OW-9: A holds one Person annotation: {only_a}"
    );
    assert_eq!(
        only_a["items"][0]["identity"]["documentId"],
        json!(doc_a),
        "OW-9: the page is A's row, never B's"
    );
    assert_eq!(only_a["items"][0]["identity"]["nodeId"], json!("s"));

    let only_b = api.instances(&format!("wikiId={b}&type=Person")).await;
    assert_eq!(only_b.status, 200);
    let only_b = only_b.json();
    assert_eq!(only_b["total"], json!(1));
    assert_eq!(
        only_b["items"][0]["identity"]["documentId"],
        json!(doc_b),
        "OW-9: B's page is B's row"
    );

    let unknown = api
        .instances("wikiId=wiki-does-not-exist&type=Person")
        .await;
    assert_eq!(
        unknown.status, 404,
        "§6.3: an unknown wiki is a 404: {}",
        unknown.body
    );
    assert_eq!(unknown.error_code(), "wiki_not_found");

    // (c) T-OW-53: the argument is required, not conditional — a single-wiki
    // store is still 400 without it.
    let single = Api::spawn().await;
    let only = single.wiki("Only").await;
    assert_eq!(
        single.declare_type(&only, "node", "Person").await.status,
        200
    );
    let absent = single.instances("type=Person").await;
    assert_eq!(
        absent.status, 400,
        "T-OW-53: a single-wiki store is still 400 without `wikiId`: {}",
        absent.body
    );
    assert!(names_wiki_id(&absent.error_message()));
}

// ===========================================================================
// OW-10 — a `should`-have rule resolves against its own wiki
// ===========================================================================

/// **OW-10 / M-5 / T-OW-24/T-OW-25.** At declare time `appliesTo.type` must be
/// declared **in the rule's own wiki** (or be a built-in token), so a rule in A
/// naming a type only B declared is `400`. A rule naming A's own type resolves
/// (`appliesTo.resolvable:true`), the incomplete view's `typeResolvable` is
/// computed against the rule's wiki, the built-in tokens resolve in every wiki,
/// and the fact arm's `typeResolvable` is `null`.
///
/// **Reachability, stated (SH-45/E1-8):** `typeResolvable:false` still needs an
/// absent or `deprecated` type, and both removals are store-level operations with
/// **no wire route** (OW-11), so no cell here claims the `false` arm. The
/// positive arms — A's own type, a built-in token, and B's own type — are the
/// per-wiki resolution this clause moves.
#[tokio::test]
async fn ow10_a_rule_resolves_against_its_own_wikis_registry() {
    let api = Api::spawn().await;
    let a = api.wiki("Alpha").await;
    let b = api.wiki("Beta").await;

    assert_eq!(api.declare_type(&a, "node", "Person").await.status, 200);
    assert_eq!(api.declare_type(&b, "node", "OnlyB").await.status, 200);

    // (a) A rule in A naming a type only B holds: 400 naming it.
    let cross_wiki = api
        .rule(
            &a,
            "sees-b",
            json!({"subjectKind": "node", "type": "OnlyB"}),
        )
        .await;
    assert_eq!(
        cross_wiki.status, 400,
        "OW-10: A does not hold `OnlyB`, so the declare is 400 — there is no \
         resolve-against-the-sibling path: {}",
        cross_wiki.body
    );
    assert_eq!(cross_wiki.error_code(), "validation_error");
    assert!(
        cross_wiki.error_message().contains("OnlyB"),
        "OW-10/§14.11 clause 3: the refusal names the unresolvable type: {}",
        cross_wiki.body
    );

    // (b) A rule in A naming A's own type resolves.
    let own = api
        .rule(
            &a,
            "a-own",
            json!({"subjectKind": "node", "type": "Person"}),
        )
        .await;
    assert_eq!(own.status, 200, "A's own type resolves: {}", own.body);
    assert_eq!(
        own.json().pointer("/payload/result/appliesTo/resolvable"),
        Some(&json!(true)),
        "OW-10: appliesTo.resolvable is true for a live declaration in the rule's wiki"
    );

    // (c) The incomplete view's `typeResolvable` follows the rule's wiki: A's
    // Person annotation is resolvable in A, and B's OnlyB annotation in B.
    let doc_a = api.document_with(&a, "a", &["n1"]).await;
    assert_eq!(api.annotate_node("Person", &doc_a, "n1").await.status, 200);
    let view_a = api.incomplete(&a).await;
    assert_eq!(
        view_a.status, 200,
        "GET /wikis/{a}/incomplete: {}",
        view_a.body
    );
    let view_a = view_a.json();
    let item_a = view_a["items"]
        .as_array()
        .and_then(|items| {
            items.iter().find(|item| {
                item["subject"]["documentId"] == json!(doc_a)
                    && item["subject"]["nodeId"] == json!("n1")
            })
        })
        .unwrap_or_else(|| panic!("A's Person annotation is a candidate in A: {view_a}"));
    assert_eq!(item_a["type"], json!("Person"));
    assert_eq!(
        item_a["typeResolvable"],
        json!(true),
        "OW-10: typeResolvable is computed against the RULE's wiki — A holds Person"
    );

    let doc_b = api.document_with(&b, "b", &["n1"]).await;
    assert_eq!(api.annotate_node("OnlyB", &doc_b, "n1").await.status, 200);
    assert_eq!(
        api.rule(&b, "b-own", json!({"subjectKind": "node", "type": "OnlyB"}))
            .await
            .status,
        200,
        "B's own type resolves in B"
    );
    let view_b = api.incomplete(&b).await.json();
    let item_b = view_b["items"]
        .as_array()
        .and_then(|items| {
            items.iter().find(|item| {
                item["subject"]["documentId"] == json!(doc_b)
                    && item["subject"]["nodeId"] == json!("n1")
            })
        })
        .unwrap_or_else(|| panic!("B's OnlyB annotation is a candidate in B: {view_b}"));
    assert_eq!(item_b["typeResolvable"], json!(true));

    // (d) A built-in token resolves in every wiki; the fact arm is `null`.
    let builtin = api
        .rule(
            &b,
            "b-builtin",
            json!({"subjectKind": "node", "type": "Content"}),
        )
        .await;
    assert_eq!(
        builtin.status, 200,
        "a built-in token is enumeration-free: {}",
        builtin.body
    );
    assert_eq!(
        builtin
            .json()
            .pointer("/payload/result/appliesTo/resolvable"),
        Some(&json!(true))
    );
    let fact = api.rule(&b, "b-fact", json!({"subjectKind": "fact"})).await;
    assert_eq!(fact.status, 200);
    assert_eq!(
        fact.json().pointer("/payload/result/appliesTo/resolvable"),
        Some(&Value::Null),
        "OW-10: the fact arm has no type to resolve"
    );
}

// ===========================================================================
// OW-13 — status is per wiki in its values, one key in its shape
// ===========================================================================

/// **OW-13 / T-OW-31/T-OW-32.** `GET /engine/status`'s `ontology` key keeps its
/// shape and its required presence and gains **one** additive sub-key, `wikis[]`
/// — the same derived array as `GET /ontology`'s, from the same producer, so the
/// two cannot disagree. A store with no per-wiki registry projects `[]`.
#[tokio::test]
async fn ow13_the_status_projects_the_same_wikis_array() {
    let api = Api::spawn().await;
    let a = api.wiki("Alpha").await;
    let b = api.wiki("Beta").await;
    for wiki in [&a, &b] {
        assert_eq!(api.declare_type(wiki, "node", "Person").await.status, 200);
    }

    let status = api.get("/engine/status").await;
    assert_eq!(status.status, 200);
    let status = status.json();
    let ontology = &status["ontology"];
    let keys: BTreeSet<String> = ontology
        .as_object()
        .unwrap_or_else(|| panic!("the one additive key is an object: {status}"))
        .keys()
        .cloned()
        .collect();
    assert_eq!(
        keys,
        ["version", "valid", "counts", "wikis"]
            .iter()
            .map(|k| (*k).to_string())
            .collect::<BTreeSet<_>>(),
        "OW-13: the shape is `{{version, valid, counts}}` plus exactly one additive sub-key: \
         {ontology}"
    );

    let store = api.store_ontology("").await.json();
    assert_eq!(
        ontology["wikis"], store["wikis"],
        "OW-13/T-OW-31: one producer, one projection — the two `wikis[]` arrays are the same \
         bytes"
    );
    assert_eq!(
        ontology["counts"], store["counts"],
        "OW-13: the status counts are the store-level reading (the copy sum)"
    );
    assert_eq!(ontology["version"], store["version"]);
    assert_eq!(ontology["valid"], store["valid"]);
    assert_eq!(
        ontology["wikis"].as_array().map(Vec::len),
        Some(2),
        "OW-13: one entry per wiki"
    );
}

// ===========================================================================
// OW-16 — the fork (skipped: no served producer of a pre-fork store)
// ===========================================================================

/// **OW-16 / §5.2 / §5.6 / T-OW-40, T-OW-41, T-OW-42, T-OW-47, T-OW-51.** A
/// format-3 store forks in one pass: every wiki receives every declaration with
/// `forked:true`; hashes are rewritten; the legacy annotation is relabelled; the
/// compiled constraint is recreated under the wiki-scoped name; exactly one
/// `wikiScope` record exists (and no `labelScope`); the format is 4; a second
/// open is a no-op.
#[test]
fn ow16_a_format_three_store_forks_in_one_pass_and_never_half_way() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    let wiki;
    {
        let store = RelateStore::open_path(path, 4).expect("the durable store opens");
        wiki = store.create_wiki("W").expect("wiki").wiki_id.0;
        store
            .declare_ontology_type_in(&wiki, OntologyEntity::Node, "Person")
            .expect("the type lands");
        store
            .declare_ontology_property_in(
                &wiki,
                OntologyEntity::Node,
                "Person",
                "email",
                OntologyValueType::String,
                false,
                None,
            )
            .expect("the property lands");
        store
            .declare_ontology_constraint_in(
                &wiki,
                OntologyEntity::Node,
                "Person",
                "email",
                OntologyConstraintKind::Unique,
            )
            .expect("the constraint lands");
        let doc = seed_doc(&store, &wiki, &["n1"]);
        let mut supplied = BTreeMap::new();
        supplied.insert("email".to_string(), json!("a@b"));
        store
            .assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                &OntologyIdentity::Node {
                    document_id: doc,
                    node_id: "n1".to_string(),
                },
                &supplied,
            )
            .expect("the annotation lands");
        // Move the annotation to the legacy B1 label so the fork relabels it.
        let term = wiki_term(&wiki);
        let label = format!("Ont_node_{term}_Person");
        let mut c = store.engine().connection().expect("a connection");
        c.query(&format!(
            "MATCH (v:{label}) SET v:Ont_node_Person REMOVE v:{label}"
        ))
        .expect("the annotation is moved to the legacy label");
        forge_prefork(&store, 3, false);
    }

    let reopened = RelateStore::open_path(path, 4).expect("the format-3 store forks at open");
    let body = reopened.wiki_ontology(&wiki).expect("the per-wiki body");
    assert!(body.valid, "the forked store is valid: {:?}", body.errors);
    assert_eq!(body.counts.node_types, 1);
    assert_eq!(
        body.node_types[0]["forked"],
        json!(true),
        "every copied declaration carries forked:true"
    );
    assert_eq!(body.node_types[0]["wikiId"], json!(wiki));
    assert_eq!(
        body.node_types[0]["contentHash"],
        json!(gnosis::ontology::wiki_type_content_hash(
            &wiki,
            OntologyEntity::Node,
            "Person"
        )),
        "the hash is rewritten to the wiki-bearing preimage"
    );
    let migrations = reopened.ontology_migrations();
    assert_eq!(
        migrations
            .iter()
            .filter(|m| m.kind == gnosis::ontology::OntologyMigrationKind::WikiScope)
            .count(),
        1,
        "exactly one wikiScope record"
    );
    assert!(
        !migrations
            .iter()
            .any(|m| m.kind == gnosis::ontology::OntologyMigrationKind::LabelScope),
        "the fork writes no labelScope record"
    );
    let scope = migrations
        .iter()
        .find(|m| m.kind == gnosis::ontology::OntologyMigrationKind::WikiScope)
        .and_then(|m| m.wiki_scope.as_ref())
        .expect("the wikiScope payload");
    assert!(scope.labels.moved >= 1, "the legacy row moved: {scope:?}");
    assert!(scope.forked[0].forked);
    assert!(scope.forked[0].instances >= 1, "instances are measured");
    let (_, total) = reopened
        .list_ontology_instances_scoped(&wiki, "Person", 1, 100, None, None)
        .expect("the relabelled rows read");
    assert_eq!(total, 1);
    let native = native_names(&reopened);
    let term = wiki_term(&wiki);
    assert!(
        native.contains(&format!("ont_node_{term}_Person_email_unique")),
        "the wiki-scoped native constraint is recreated: {native:?}"
    );
    let records = reopened.ontology_migrations().len();
    drop(reopened);
    let again = RelateStore::open_path(path, 4).expect("a second open");
    assert_eq!(
        again.ontology_migrations().len(),
        records,
        "a second open is a no-op"
    );
}

/// **OW-16 / N-1 / C-1 / T-OW-3(b), T-OW-40.** A copied declaration carries
/// `forked:true`; an identical redeclaration by the wiki is a **provenance
/// write** (mutating envelope, token, `applied:true`, `derived:{unchanged:true}`),
/// clears the flag, and leaves version/hash/log untouched; a second identical
/// declare is the token-less pure no-op.
#[test]
fn ow16_a_copied_declaration_clears_its_forked_flag_on_an_identical_redeclare() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    let wiki;
    {
        let store = RelateStore::open_path(path, 4).expect("the durable store opens");
        wiki = store.create_wiki("W").expect("wiki").wiki_id.0;
        store
            .declare_ontology_type_in(&wiki, OntologyEntity::Node, "Person")
            .expect("the type lands");
        forge_prefork(&store, 3, false);
    }
    let reopened = RelateStore::open_path(path, 4).expect("the fork opens");
    let before = reopened.wiki_ontology(&wiki).expect("the per-wiki body");
    assert_eq!(
        before.node_types[0]["forked"],
        json!(true),
        "the fork's copy is flagged"
    );
    let version = before.version;
    let hash = before.node_types[0]["contentHash"].clone();
    let log_len = before.versions.len();
    let outcome = reopened
        .declare_ontology_type_in(&wiki, OntologyEntity::Node, "Person")
        .expect("the provenance write commits");
    match outcome {
        gnosis::relate::OntologyDeclareOutcome::Provenance { declaration, token } => {
            assert!(token > 0, "the provenance write carries a token");
            assert!(!declaration.forked, "the flag is cleared");
            assert_eq!(declaration.version, version, "no version bump");
            assert_eq!(
                json!(declaration.content_hash),
                hash,
                "no content-hash change"
            );
        }
        other => panic!("expected the provenance write, got {other:?}"),
    }
    let after = reopened.wiki_ontology(&wiki).expect("the per-wiki body");
    assert!(
        after.node_types[0].get("forked").is_none(),
        "the cleared flag is no longer served: {:?}",
        after.node_types[0]
    );
    assert_eq!(after.version, version, "no version bump");
    assert_eq!(after.versions.len(), log_len, "no log growth");
    let second = reopened
        .declare_ontology_type_in(&wiki, OntologyEntity::Node, "Person")
        .expect("the second declare");
    assert!(
        matches!(
            second,
            gnosis::relate::OntologyDeclareOutcome::Unchanged { .. }
        ),
        "the second identical declare is the pure no-op"
    );
}

/// **OW-2 / §5.4 / T-OW-5.** The state table refuses every contradictory shape
/// and admits the fresh, forked and pre-fork states. The cases are forged on a
/// durable store this build created.
#[test]
fn ow2_the_state_table_refuses_every_contradictory_shape() {
    // (label, mutate, expect_open)
    type Mutation = fn(&RelateStore);
    let cases: Vec<(&str, Mutation, bool)> = vec![
        (
            "format 4 with no layout",
            |store| {
                let mut c = store.engine().connection().expect("conn");
                c.query("MATCH (m:Meta {name: 'ontology_registry'}) REMOVE m.layout")
                    .expect("remove layout");
            },
            false,
        ),
        (
            "an unknown layout",
            |store| {
                let mut c = store.engine().connection().expect("conn");
                c.query("MATCH (m:Meta {name: 'ontology_registry'}) SET m.layout = 'weird'")
                    .expect("set layout");
            },
            false,
        ),
        (
            "a format that lags the layout",
            |store| {
                let mut c = store.engine().connection().expect("conn");
                c.query(
                    "MATCH (m:Meta {name: 'ontology_registry'}) SET m.registry_schema_version = 3",
                )
                .expect("set rsv");
            },
            false,
        ),
        (
            "declarations on a format-4 store-level record (C-2 row 8)",
            |store| {
                let mut c = store.engine().connection().expect("conn");
                c.query("MATCH (m:Meta {name: 'ontology_registry'}) SET m.types = '[]'")
                    .expect("set declarations");
            },
            false,
        ),
    ];
    for (label, mutate, expect_open) in cases {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("store");
        let path = path.to_str().expect("utf8 path");
        {
            let store = RelateStore::open_path(path, 4).expect("open");
            mutate(&store);
        }
        let opened = RelateStore::open_path(path, 4);
        assert_eq!(
            opened.is_ok(),
            expect_open,
            "§5.4: {label} must {}",
            if expect_open { "open" } else { "refuse" }
        );
    }

    // A pre-fork store forks (and a half-forked store refuses).
    for (keep_per_wiki, expect_open) in [(false, true), (true, false)] {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("store");
        let path = path.to_str().expect("utf8 path");
        {
            let store = RelateStore::open_path(path, 4).expect("open");
            let wiki = store.create_wiki("W").expect("wiki").wiki_id.0;
            store
                .declare_ontology_type_in(&wiki, OntologyEntity::Node, "Person")
                .expect("type");
            forge_prefork(&store, 3, keep_per_wiki);
        }
        let opened = RelateStore::open_path(path, 4);
        assert_eq!(
            opened.is_ok(),
            expect_open,
            "§5.4: pre-fork (keep per-wiki = {keep_per_wiki}) must {}",
            if expect_open { "open" } else { "refuse" }
        );
    }
}

/// **C-3 / §5.2 step 1.** A pre-fork store holding declarations but no wiki has
/// nowhere to copy them; the open refuses with a named reason rather than
/// stamping the format and leaving an unopenable store.
#[test]
fn ow16_zero_wiki_fork_refuses_with_a_named_reason() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    {
        let store = RelateStore::open_path(path, 4).expect("open");
        let wiki = store.create_wiki("W").expect("wiki").wiki_id.0;
        store
            .declare_ontology_type_in(&wiki, OntologyEntity::Node, "Person")
            .expect("type");
        forge_prefork(&store, 3, false);
        let mut c = store.engine().connection().expect("conn");
        c.query("MATCH (w:Wiki) DELETE w")
            .expect("remove the last wiki");
    }
    let opened = RelateStore::open_path(path, 4);
    let error = opened.err().expect("the zero-wiki fork refuses");
    let message = format!("{error}");
    assert!(
        message.contains("no wiki to fork them into"),
        "the refusal names the reason: {message}"
    );
}

/// **N-1 / OW-16 / §5.4.** A zero-count, zero-wiki legacy record (the oldest
/// upgrade path: declaration fields present as `'[]'`, no wiki) forks and then
/// opens **twice**. The zero-count branch must retire the legacy declaration
/// fields, or the just-stamped format-4 record reads `layout + declarations` and
/// the post-commit reload (and every later open) refuses.
#[test]
fn ow16_a_zero_count_zero_wiki_legacy_store_forks_and_reopens_twice() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    {
        let store = RelateStore::open_path(path, 4).expect("the durable store opens");
        // No wiki and no declarations: forge the legacy `'[]'` declaration
        // fields and the older format.
        forge_prefork(&store, 3, false);
    }
    let first = RelateStore::open_path(path, 4).expect("N-1: the first open succeeds");
    let migrations = first.ontology_migrations();
    assert_eq!(migrations.len(), 1, "one zero-count wikiScope record");
    let scope = migrations
        .iter()
        .find(|m| m.kind == gnosis::ontology::OntologyMigrationKind::WikiScope)
        .and_then(|m| m.wiki_scope.as_ref())
        .expect("the wikiScope payload");
    assert!(
        scope.forked.is_empty(),
        "the zero-count fork copies nothing"
    );
    {
        let mut c = first.engine().connection().expect("a connection");
        let r = c
            .query(
                "MATCH (m:Meta {name: 'ontology_registry'}) \
                 RETURN m.types AS types, m.properties AS properties, \
                        m.constraints AS constraints, m.versions AS versions, \
                        m.version AS version",
            )
            .expect("the store-level record reads");
        let row = &r.rows[0];
        for (index, field) in [
            (0usize, "types"),
            (1, "properties"),
            (2, "constraints"),
            (3, "versions"),
            (4, "version"),
        ] {
            assert!(
                matches!(row[index], relate::Value::Null),
                "N-1: the zero-count fork retires the legacy {field:?} field"
            );
        }
    }
    drop(first);
    let second = RelateStore::open_path(path, 4).expect("N-1: the second open succeeds");
    assert_eq!(
        second.ontology_migrations().len(),
        1,
        "N-1: the second open is a no-op"
    );
}

/// **C-1 / T-OW-54 / §5.2.** The fork records `tookMs`; a measured value above
/// `FORK_WALL_CLOCK_CEILING` warns and **does not refuse** the open.
#[test]
fn ow16_the_fork_records_took_ms_and_never_refuses_above_the_ceiling() {
    assert_eq!(
        FORK_WALL_CLOCK_CEILING, 5_000,
        "the ceiling is a source constant"
    );
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    {
        let store = RelateStore::open_path(path, 4).expect("open");
        let wiki = store.create_wiki("W").expect("wiki").wiki_id.0;
        store
            .declare_ontology_type_in(&wiki, OntologyEntity::Node, "Person")
            .expect("type");
        forge_prefork(&store, 3, false);
    }
    RelateStore::set_fork_slow_for_test(FORK_WALL_CLOCK_CEILING + 25);
    let reopened = RelateStore::open_path(path, 4).expect("C-1: an over-ceiling fork still opens");
    RelateStore::set_fork_slow_for_test(0);
    let scope = reopened
        .ontology_migrations()
        .iter()
        .find(|m| m.kind == gnosis::ontology::OntologyMigrationKind::WikiScope)
        .and_then(|m| m.wiki_scope.clone())
        .expect("the wikiScope record");
    assert!(
        scope.took_ms > FORK_WALL_CLOCK_CEILING,
        "the over-ceiling tookMs is recorded: {}",
        scope.took_ms
    );
}

/// **C-2.** The termless lib shim resolves the store's **one** wiki; a store
/// with several wikis refuses rather than choosing one.
#[test]
fn ow8_a_termless_call_on_a_multi_wiki_store_is_refused() {
    let store = RelateStore::open_memory(4).expect("open");
    store.create_wiki("A").expect("wiki A");
    store.create_wiki("B").expect("wiki B");
    let error = store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect_err("the termless path cannot choose a wiki");
    assert!(
        format!("{error}").contains("several wikis"),
        "the refusal names the ambiguity: {error}"
    );
}

/// **C-4 / OW-9.** The instance write derives the document's wiki and does not
/// fall back to another wiki's declaration; a type absent there is the landed
/// 400.
#[test]
fn ow9_an_instance_write_does_not_fall_back_to_a_sibling_wiki() {
    let store = RelateStore::open_memory(4).expect("open");
    let a = store.create_wiki("A").expect("wiki A").wiki_id.0;
    let b = store.create_wiki("B").expect("wiki B").wiki_id.0;
    store
        .declare_ontology_type_in(&a, OntologyEntity::Node, "Person")
        .expect("A declares Person");
    let doc_b = seed_doc(&store, &b, &["n1"]);
    let supplied = BTreeMap::new();
    let error = store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &OntologyIdentity::Node {
                document_id: doc_b,
                node_id: "n1".to_string(),
            },
            &supplied,
        )
        .expect_err("B does not declare Person");
    assert!(
        format!("{error}").contains("not declared"),
        "the refusal is the landed not-declared 400: {error}"
    );
}

/// **H-3 / T-OW-23.** Two per-wiki records for one wiki are reported as
/// `valid:false` naming the wiki; that wiki's instance writes refuse `503`
/// while a sibling's succeed.
#[test]
fn ow6_two_records_for_one_wiki_are_reported_and_block_that_wikis_writes() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    let (a, b, doc_a, doc_b);
    {
        let store = RelateStore::open_path(path, 4).expect("open");
        a = store.create_wiki("A").expect("wiki A").wiki_id.0;
        b = store.create_wiki("B").expect("wiki B").wiki_id.0;
        for wiki in [&a, &b] {
            store
                .declare_ontology_type_in(wiki, OntologyEntity::Node, "Person")
                .expect("type");
        }
        doc_a = seed_doc(&store, &a, &["n1"]);
        doc_b = seed_doc(&store, &b, &["n1"]);
        let mut c = store.engine().connection().expect("conn");
        let mut p = BTreeMap::new();
        p.insert("a".to_string(), relate::Value::String(a.clone().into()));
        c.query_with_params(
            "MATCH (m:Meta {name: 'ontology_registry_wiki', wiki_id: $a}) \
             CREATE (d:Meta {name: 'ontology_registry_wiki', wiki_id: $a, \
                             version: m.version, types: m.types, \
                             properties: m.properties, constraints: m.constraints, \
                             versions: m.versions})",
            p,
        )
        .expect("the duplicate record is created");
    }
    let reopened = RelateStore::open_path(path, 4).expect("open with the duplicate");
    let a_body = reopened.wiki_ontology(&a).expect("A body");
    assert!(!a_body.valid, "the duplicate wiki is invalid");
    assert!(
        a_body
            .errors
            .iter()
            .any(|error| error.contains("more than one record")),
        "the duplicate is named: {:?}",
        a_body.errors
    );
    assert!(reopened.wiki_ontology(&b).expect("B body").valid);
    let supplied = BTreeMap::new();
    let a_write = reopened.assign_ontology_instance(
        OntologyEntity::Node,
        "Person",
        &OntologyIdentity::Node {
            document_id: doc_a,
            node_id: "n1".to_string(),
        },
        &supplied,
    );
    assert!(
        matches!(
            a_write,
            Err(gnosis::relate::SpikeError::Store(
                gnosis::StoreError::EngineUnavailable
            ))
        ),
        "the duplicate wiki's writes refuse 503"
    );
    reopened
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &OntologyIdentity::Node {
                document_id: doc_b,
                node_id: "n1".to_string(),
            },
            &supplied,
        )
        .expect("the sibling's write succeeds");
}

/// **H-1 / OW-6 / INV-OW-7.** A defect in wiki A makes A `valid:false` and
/// refuses A's writes; wiki B stays valid and writable.
#[test]
fn ow6_a_sibling_wikis_invalidity_does_not_block_this_wikis_writes() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    let (a, b, doc_b);
    {
        let store = RelateStore::open_path(path, 4).expect("open");
        a = store.create_wiki("A").expect("wiki A").wiki_id.0;
        b = store.create_wiki("B").expect("wiki B").wiki_id.0;
        for wiki in [&a, &b] {
            store
                .declare_ontology_type_in(wiki, OntologyEntity::Node, "Person")
                .expect("type");
        }
        doc_b = seed_doc(&store, &b, &["n1"]);
        // Hand-create one undeclared-column row under A's wiki label.
        let term = wiki_term(&a);
        let label = format!("Ont_node_{term}_Person");
        let mut c = store.engine().connection().expect("conn");
        c.query(&format!(
            "CREATE (:{label} {{entity: 'node', doc_id: 'raw', node_id: 'raw', \
             wiki_id: '{a}', bogus: 'x'}})"
        ))
        .expect("the invalid row is created");
    }
    let reopened = RelateStore::open_path(path, 4).expect("open");
    let a_body = reopened.wiki_ontology(&a).expect("A body");
    assert!(!a_body.valid, "A carries its own finding");
    let b_body = reopened.wiki_ontology(&b).expect("B body");
    assert!(b_body.valid, "B is not reddened by A: {:?}", b_body.errors);
    assert!(
        !b_body
            .errors
            .iter()
            .any(|error| error.contains("undeclared column")),
        "A's errors are not served on B: {:?}",
        b_body.errors
    );
    let supplied = BTreeMap::new();
    reopened
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &OntologyIdentity::Node {
                document_id: doc_b,
                node_id: "n1".to_string(),
            },
            &supplied,
        )
        .expect("B's write succeeds");
}

/// **H-2 / OW-11 / T-OW-26.** A tombstone in A refuses A's new instances and
/// leaves A's reads and all of B untouched.
#[test]
fn ow11_a_tombstone_is_per_wiki() {
    let store = RelateStore::open_memory(4).expect("open");
    let a = store.create_wiki("A").expect("wiki A").wiki_id.0;
    let b = store.create_wiki("B").expect("wiki B").wiki_id.0;
    for wiki in [&a, &b] {
        store
            .declare_ontology_type_in(wiki, OntologyEntity::Node, "Person")
            .expect("type");
    }
    let doc_a = seed_doc(&store, &a, &["n1"]);
    let doc_b = seed_doc(&store, &b, &["n1"]);
    store
        .tombstone_ontology_type_in(&a, OntologyEntity::Node, "Person")
        .expect("the tombstone lands");
    let supplied = BTreeMap::new();
    let a_write = store.assign_ontology_instance(
        OntologyEntity::Node,
        "Person",
        &OntologyIdentity::Node {
            document_id: doc_a,
            node_id: "n1".to_string(),
        },
        &supplied,
    );
    assert!(
        matches!(
            a_write,
            Err(gnosis::relate::SpikeError::Store(
                gnosis::StoreError::ValidationError(_)
            ))
        ),
        "A refuses new instances"
    );
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &OntologyIdentity::Node {
                document_id: doc_b,
                node_id: "n1".to_string(),
            },
            &supplied,
        )
        .expect("B is untouched");
    assert!(
        store.wiki_ontology(&a).expect("A body").valid,
        "a tombstone keeps A valid"
    );
}

/// **H-2 / OW-11 / T-OW-27.** A per-wiki hard remove with zero A instances drops
/// only A's compiled constraint, records the wiki, and leaves B's enforced.
#[test]
fn ow11_a_hard_remove_is_per_wiki() {
    let store = RelateStore::open_memory(4).expect("open");
    let a = store.create_wiki("A").expect("wiki A").wiki_id.0;
    let b = store.create_wiki("B").expect("wiki B").wiki_id.0;
    for wiki in [&a, &b] {
        store
            .declare_ontology_type_in(wiki, OntologyEntity::Node, "Person")
            .expect("type");
        store
            .declare_ontology_property_in(
                wiki,
                OntologyEntity::Node,
                "Person",
                "email",
                OntologyValueType::String,
                false,
                None,
            )
            .expect("property");
        store
            .declare_ontology_constraint_in(
                wiki,
                OntologyEntity::Node,
                "Person",
                "email",
                OntologyConstraintKind::Unique,
            )
            .expect("constraint");
    }
    let a_name = format!("ont_node_{}_Person_email_unique", wiki_term(&a));
    let b_name = format!("ont_node_{}_Person_email_unique", wiki_term(&b));
    store
        .hard_remove_ontology_type_in(&a, OntologyEntity::Node, "Person")
        .expect("A's hard remove lands");
    let native = native_names(&store);
    assert!(
        !native.contains(&a_name),
        "A's compiled constraint is dropped: {native:?}"
    );
    assert!(
        native.contains(&b_name),
        "B's compiled constraint stays: {native:?}"
    );
    let record = store
        .ontology_migrations()
        .iter()
        .rev()
        .find(|m| m.kind == gnosis::ontology::OntologyMigrationKind::HardRemove)
        .cloned()
        .expect("the hard-remove record");
    assert_eq!(
        record
            .removed
            .as_ref()
            .map(|removed| removed.wiki_id.as_str()),
        Some(a.as_str()),
        "the record names the wiki"
    );
    assert_eq!(
        store.wiki_ontology(&a).expect("A body").counts.node_types,
        0
    );
    assert_eq!(
        store.wiki_ontology(&b).expect("B body").counts.node_types,
        1
    );
}

// ===========================================================================
// Source-text instruments (the reserved-set / `P-TP-6` precedent)
// ===========================================================================

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn read_rel(rel: &str) -> String {
    let path = repo_root().join(rel);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("the source text {rel} must be readable at {path:?}: {e}"))
}

fn count_occurrences(haystack: &str, needle: &str) -> usize {
    haystack.matches(needle).count()
}

/// The brace-matched region of the item whose head is `head` (signature included).
fn item_region<'a>(src: &'a str, head: &str) -> &'a str {
    let start = src
        .find(head)
        .unwrap_or_else(|| panic!("the source carries the item {head:?}"));
    let open = src[start..]
        .find('{')
        .map(|offset| start + offset)
        .unwrap_or_else(|| panic!("the item {head:?} has a body"));
    let mut depth = 0usize;
    for (offset, ch) in src[open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &src[start..open + offset + 1];
                }
            }
            _ => {}
        }
    }
    panic!("the item {head:?} is not closed");
}

/// The integer literal of `const <name>: <type> = <n>;` in a source text.
fn int_const(src: &str, name: &str) -> u64 {
    let needle = format!("const {name}");
    let at = src
        .find(&needle)
        .unwrap_or_else(|| panic!("the source declares `const {name}`"));
    let rest = &src[at..];
    let eq = rest
        .find('=')
        .unwrap_or_else(|| panic!("`const {name}` has an initialiser"));
    let digits: String = rest[eq + 1..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits
        .parse()
        .unwrap_or_else(|_| panic!("`const {name}` carries an integer literal, got {digits:?}"))
}

/// Every `const CLASS_*: usize = n;` term of the AUTH request-encoding partition.
fn class_constants(src: &str) -> BTreeMap<String, u64> {
    let mut out = BTreeMap::new();
    for line in src.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("const CLASS_") else {
            continue;
        };
        let Some((name, tail)) = rest.split_once(':') else {
            continue;
        };
        let Some((_, value)) = tail.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_end_matches(';').trim();
        if let Ok(parsed) = value.parse::<u64>() {
            out.insert(format!("CLASS_{name}"), parsed);
        }
    }
    out
}

/// The seven pinned AUTH caps, in their declared order.
fn pinned_caps(src: &str) -> Vec<u64> {
    let at = src
        .find("let pinned_caps")
        .expect("the pinned_caps vector exists");
    let eq = src[at..].find('=').expect("the vector is initialised") + at;
    let open = src[eq..].find('[').expect("the vector literal opens") + eq;
    let close = src[open..].find(']').expect("the vector literal closes") + open;
    src[open + 1..close]
        .split(',')
        .map(|token| {
            token
                .trim()
                .parse::<u64>()
                .unwrap_or_else(|_| panic!("a cap is an integer, got {token:?}"))
        })
        .collect()
}
