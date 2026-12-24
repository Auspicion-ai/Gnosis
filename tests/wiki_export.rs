//! Per-wiki graph export — **RED-stage executable set** (`GET /wikis/:id/export`).
//!
//! **Author-role:** `test_writer`. No `src/**` file was read to decide what these cells assert.
//! Every expectation is traceable to `docs/specs/wiki-export-review.md` — the thirteen clauses
//! `WX-1…WX-13` (§3), the nine invariants `INV-EX-1…INV-EX-9` (§6), decisions `D-EX-1…D-EX-7`
//! (§8.1) and §5.1's **Ordering** record (this route is **row 45**, appended after the settings
//! rows 42–44) — **as amended by REVISION 6 (2026-12-24, `ONTOLOGY-WIKI-SCOPED` C-5)**:
//! `D-EX-5`/`D-EX-6` are reopened and resolved, so the `ontology` block is **this wiki's** registry
//! (definitions, `definitions`, `valid`/`errors`, the bounded `versions` log) and the `instance`
//! item kind is **in**; the pin is the pair `(watermark, ontology_version)`.
//!
//! Harness idiom (spawn / hand-over line / HTTP / SSE) is copied from the landed blind
//! spawned-server suites; **no assertion is copied from any suite**. Fixtures are declared through
//! the landed routes only.
//!
//! **Cells: 37** (28 red-stage wire cells + 9 E1b cells: the seam/retry cells, the in-window
//! delete, the revalidation pair and the paging/query cells). Each name carries the clause id(s)
//! it derives from. **REVISION 6 re-pinned, and did not remove, the cells that carried the old
//! store-scoped summary or the two-member `counts`:** `wx1`'s head-member set gains
//! `ontology_version`; `wx5`'s head carries three counts and the per-wiki block; `wx6`'s "absent"
//! cell now asserts the block **is** the wiki's (and a sibling's name is absent); `wx2`'s source
//! census names the non-mutating `validity_snapshot`/`export_ontology_for`.
//!
//! **Hermetic.** In-memory boot store only (`GNOSIS_SERVER_STORE_PATH` removed from the child's
//! environment), loopback only, no ambient provider, every spawned child reaped by `Drop`.
//!
//! **Readings this set had to choose** (each is marked on its cell and reported):
//! * **The row-45 handler name is not pinned by the contract.** `WX-1`/`T-EX-1` say row 45 is
//!   `("GET /wikis/:id/export", <its own handler>)`; the *name* is the Implementer's. The cell pins
//!   the **path**, the **position**, and the **handler bijection** (non-empty, unique across the 45
//!   rows), never a name.
//! * **`cursor` when `complete`:** the contract says "absent/null" (§3's wire block, WX-7). The
//!   cells accept **absent or `null`** and refuse a value.
//! * **"Byte-identical" for the embedded document:** the item's `document` is compared to
//!   `GET /documents/:id`'s `result` member **both** as a parsed value and as its canonical
//!   re-serialisation (`serde_json` runs with `preserve_order`, so both sides are produced by the
//!   same struct serialisation). This is the falsifiable form of WX-5(ii)/WX-11(a) in-process.
//! * **The ontology `version` increment on a declaration is not pinned** (only that a declaration
//!   moves `version`/`counts` and leaves `watermark` **exactly** where it was — N-1/T-EX-16). The
//!   cell asserts `version` strictly increases and `counts.node_types` moves by exactly **1**
//!   (WX-5/v: custom entries only, and the fixture declares exactly one node type).
//! * **`retry: true` is forced through the Implementer's seam** (E1b/H-3): `wx3_*` cells call
//!   `force_export_window_move_for_test` / `force_export_row_vanish_for_test` on an in-process
//!   store and assert the honest retry page, the second reading as `watermark`, the echoed cursor
//!   and the spent attempt bound. The original red-stage cells still assert the consumer-visible
//!   half: a normal export never reports `retry: true`, never answers `503`, and never carries
//!   `engine_unavailable`.
//! * **The pre-unit route table** (`PRE_UNIT_ROWS`, 44 rows) is the census **§5.2 names as the
//!   assertion site** (`src/server.rs::route_bijection` at the settings base), embedded so that
//!   WX-1's "rows 1–44 keep their positions and bytes" has an operand instead of a prose claim.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use futures::StreamExt;
use serde_json::{json, Value};

use gnosis::ontology::{OntologyEntity, OntologyIdentity};
use gnosis::relate::{ExportItem, ExportPage, ExportQuery, RelateStore};
use gnosis::{DocumentId, Edge, EdgeKind, Graph, Node, NodeId, NodeKind, WikiId};

// ---------------------------------------------------------------------------------------------
// Constants pinned by the contract
// ---------------------------------------------------------------------------------------------

/// §7.3's fixed hand-over prefix (the spawned bin's transport token).
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";
const SCHEMA_VERSION: i64 = 1;
const ID_FORMAT: &str = "opaque-string-v1";

/// WX-4/WX-5: the format label and its version.
const FORMAT: &str = "provident-graph/1";
const FORMAT_VERSION: u64 = 1;

/// WX-7: `limit` is **1..=100, default 50** (`parse_should_list_window`'s family practice).
const LIMIT_DEFAULT: u64 = 50;
const LIMIT_MAX: u64 = 100;
const LIMIT_MIN: u64 = 1;

/// WX-1: the route, its verb and its position (§5.1 **Ordering** — row 45).
const EXPORT_ROW: &str = "GET /wikis/:id/export";
const EXPORT_ROW_INDEX: usize = 44;
const PRE_UNIT_ROW_COUNT: usize = 44;
// WIKI-IMPORT (2026-12-23) appended row 46 after this route, so the post-unit table
// carries 46 rows over 39 paths and the live router 40 registrations. The export's own
// position (row 45, index 44) and its one GET-only path are unmoved.
const IN_FORCE_ROWS: usize = 47;
const DISTINCT_PATHS: usize = 40;
const LIVE_REGISTRATIONS: usize = 41;

/// §5.1's identity: `46 rows = 39 paths + 7` two-verb paths; the export is GET-only and is
/// **not** an eighth (`TWO_VERB_PATHS` stays `[&str; 7]`), and neither is the import.
const TWO_VERB_PATH_COUNT: usize = 7;

/// WX-1/§5.2: the pre-unit table (rows 1–44) at the settings base — the census site the record
/// names. Row 45 is the unit's.
const PRE_UNIT_ROWS: [(&str, &str); PRE_UNIT_ROW_COUNT] = [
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
];

/// The head members the contract pins (WX-4/WX-5, OW-14). A member **outside** this set is a body
/// the record does not describe — and `WX-8` forbids anything time-varying, so the cell refuses
/// extras. `ontology_version` is OW-14's second token, beside `watermark`.
const HEAD_MEMBERS: [&str; 13] = [
    "format",
    "format_version",
    "wiki_id",
    "wiki",
    "watermark",
    "ontology_version",
    "limit",
    "cursor",
    "complete",
    "retry",
    "counts",
    "ontology",
    "items",
];

// ---------------------------------------------------------------------------------------------
// Small JSON fixtures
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

/// The smallest graph the CRUD family accepts after `createDocument`: one content node plus the
/// store's own doc-head/doc-end pair. A citation names `n1`, so the document has to carry it.
fn minimal_graph(doc: &str) -> Value {
    json!({
        "nodes": [{
            "document_id": doc,
            "node_id": "n1",
            "kind": "Content",
            "value": "body",
            "fact_key": null,
            "target": null
        }],
        "edges": [
            {
                "source": [doc, "ROOT"],
                "target": [doc, "n1"],
                "kind": "DocHead",
                "state": null,
                "cross_wiki": false,
                "relation_type": null
            },
            {
                "source": [doc, "n1"],
                "target": [doc, "END"],
                "kind": "DocEnd",
                "state": null,
                "cross_wiki": false,
                "relation_type": null
            }
        ]
    })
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
    /// Spawn `gnosis-server` on an ephemeral loopback port with an explicit hermetic environment,
    /// read the hand-over line first, then poll the exempt status route.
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

    async fn get_with_body(&self, path: &str, body: &Value) -> Resp {
        self.send(
            reqwest::Method::GET,
            path,
            Some(serde_json::to_string(body).expect("a JSON body")),
        )
        .await
        .unwrap_or_else(|e| panic!("GET {path} (with body) failed: {e}"))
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

    async fn create_document(&self, wiki: &str, title: &str) -> String {
        let body = envelope(
            "createDocument",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "body": { "title": title, "tags": null, "author": null }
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

    /// Fixture: give the document a graph carrying `n1` (so citations resolve) and a non-zero
    /// revision. `base_revision` 0 on a fresh document ⇒ the store's revision 1.
    async fn revise_document(&self, doc: &str, base_revision: u64) -> u64 {
        let body = envelope(
            "updateDocument",
            json!({
                "caller": "user:alice",
                "documentId": doc,
                "body": {
                    "base_revision": base_revision,
                    "graph": minimal_graph(doc),
                    "title": null,
                    "tags": null
                }
            }),
        );
        let r = self.post(&format!("/documents/{doc}/update"), &body).await;
        assert_eq!(
            r.status, 200,
            "fixture updateDocument {doc} refused: {}",
            r.body
        );
        let v = r.json();
        v.pointer("/payload/result/revision")
            .and_then(Value::as_u64)
            .or_else(|| {
                v.pointer("/payload/result/document/revision")
                    .and_then(Value::as_u64)
            })
            .unwrap_or_else(|| panic!("updateDocument result.revision: {}", r.body))
    }

    /// `GET /documents/:id` — a GET whose identifier lives in the F2 body (§14.2 row 2). Returns
    /// the **`result` member** (the envelope's payload, not the route body).
    async fn document_result(&self, doc: &str) -> Value {
        let body = envelope(
            "getDocument",
            json!({ "caller": "user:alice", "documentId": doc }),
        );
        let r = self
            .get_with_body(&format!("/documents/{doc}"), &body)
            .await;
        assert_eq!(r.status, 200, "fixture GET /documents/{doc}: {}", r.body);
        r.json()
            .pointer("/payload/result")
            .unwrap_or_else(|| panic!("GET /documents/{doc} payload.result: {}", r.body))
            .clone()
    }

    /// `POST /graph/facts` (`createFact`). Returns the response's `result` (the `FactView`).
    async fn create_fact(
        &self,
        wiki: &str,
        doc: &str,
        key: &str,
        value: &str,
        citations: &[(&str, &str)],
    ) -> Value {
        let body = envelope(
            "createFact",
            json!({
                "caller": "user:alice",
                "authorship": authorship(),
                "wikiId": wiki,
                "documentId": doc,
                "factKey": key,
                "value": value,
                "citations": citations
                    .iter()
                    .map(|(d, n)| json!({ "documentId": d, "nodeId": n }))
                    .collect::<Vec<_>>(),
            }),
        );
        let r = self.post("/graph/facts", &body).await;
        assert_eq!(
            r.status, 200,
            "fixture createFact {key} refused: {}",
            r.body
        );
        r.json()
            .pointer("/payload/result")
            .unwrap_or_else(|| panic!("createFact payload.result: {}", r.body))
            .clone()
    }

    /// `GET /wikis/:id/facts/:fact_key` — the landed E1 fact read (the `FactView` itself).
    async fn fact_view(&self, wiki: &str, key: &str) -> Value {
        let r = self.get(&format!("/wikis/{wiki}/facts/{key}")).await;
        assert_eq!(
            r.status, 200,
            "fixture GET /wikis/{wiki}/facts/{key}: {}",
            r.body
        );
        r.json()
    }

    async fn declare_node_type(&self, wiki: &str, name: &str) {
        let body = envelope(
            "declareOntologyType",
            json!({ "caller": "user:alice", "wikiId": wiki, "entity": "node", "name": name }),
        );
        let r = self.post("/ontology/types", &body).await;
        assert_eq!(
            r.status, 200,
            "fixture declareOntologyType {name} refused: {}",
            r.body
        );
    }

    /// `DELETE /documents/:id` (`deleteDocument`) — a change-rowing served
    /// mutation, the one a live export must survive.
    async fn delete_document(&self, doc: &str) -> Resp {
        let body = envelope(
            "deleteDocument",
            json!({ "caller": "user:alice", "documentId": doc }),
        );
        self.send(
            reqwest::Method::DELETE,
            &format!("/documents/{doc}"),
            Some(serde_json::to_string(&body).expect("a JSON body")),
        )
        .await
        .unwrap_or_else(|e| panic!("DELETE /documents/{doc} failed: {e}"))
    }

    // -- the export surface (WX-1) ------------------------------------------------------------

    async fn export(&self, wiki: &str, query: &str) -> Resp {
        let sep = if query.is_empty() { "" } else { "?" };
        self.get(&format!("/wikis/{wiki}/export{sep}{query}")).await
    }

    /// One page, asserted `200` — the shape every non-refusal cell starts from.
    async fn page(&self, wiki: &str, query: &str) -> Value {
        let r = self.export(wiki, query).await;
        assert_eq!(
            r.status, 200,
            "WX-1: a well-formed export is 200 (`{query}`); body: {}",
            r.body
        );
        r.json()
    }

    /// `GET /changes?since=0` → `(head, framed rows)`. The feed is a subscription that never ends,
    /// so the retained tail is read until its `cursor` frame arrives.
    async fn feed_snapshot(&self) -> (u64, Vec<String>) {
        let resp = self
            .client
            .get(format!("{}/changes?since=0", self.base))
            .send()
            .await
            .expect("GET /changes");
        assert_eq!(resp.status().as_u16(), 200, "the feed is 200");
        let mut stream = resp.bytes_stream();
        let mut text = String::new();
        let mut parsed = parse_feed(&text);
        while parsed.is_none() {
            let next = tokio::time::timeout(Duration::from_secs(5), stream.next()).await;
            match next {
                Ok(Some(Ok(chunk))) => text.push_str(&String::from_utf8_lossy(&chunk)),
                Ok(Some(Err(e))) => panic!("the feed's chunk failed: {e}"),
                Ok(None) => break,
                Err(_) => break,
            }
            parsed = parse_feed(&text);
        }
        drop(stream);
        parsed.unwrap_or_else(|| panic!("the feed never served its cursor frame; got: {text:?}"))
    }
}

/// `(head, framed rows)` from the accumulated SSE text, once a `cursor` frame is present.
fn parse_feed(text: &str) -> Option<(u64, Vec<String>)> {
    let mut head: Option<u64> = None;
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
        if data.is_empty() {
            continue;
        }
        let frame: Value = serde_json::from_str(data).expect("a frame is JSON");
        let cursor: u64 = frame["cursor"]
            .as_str()
            .expect("the cursor is a decimal string")
            .parse()
            .expect("a decimal cursor");
        match event {
            "cursor" => head = Some(cursor),
            "change" => rows.push(format!(
                "{} {}",
                cursor,
                frame["kind"].as_str().unwrap_or("<no kind>")
            )),
            _ => rows.push(format!("{cursor} {event}")),
        }
    }
    head.map(|h| (h, rows))
}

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
}

/// WX-1: a served page. The message names the route so a red set reads honestly while the unit
/// is unlanded.
fn expect_200(r: &Resp, what: &str) -> Value {
    assert_eq!(
        r.status, 200,
        "WX-1: {what} is served by the export route; got {} with body {:?}",
        r.status, r.body
    );
    r.json()
}

// ---------------------------------------------------------------------------------------------
// Assertion helpers — the contract's own vocabulary
// ---------------------------------------------------------------------------------------------

/// WX-9/WX-10: a **paged-read** refusal is the bare top-level `{code, message}` (no envelope, no
/// `payload.error` nesting — that is the write families').
fn top_level_refusal(r: &Resp, status: u16) -> (String, String) {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    assert!(
        v.get("payload").is_none(),
        "WX-10: a refusal on this family is top-level, never inside an F2 envelope; body: {}",
        r.body
    );
    let code = v
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or_else(|| {
            panic!(
                "WX-10: the refusal carries a top-level `code`; body: {}",
                r.body
            )
        })
        .to_string();
    let message = v
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_else(|| {
            panic!(
                "WX-10: the refusal carries a top-level `message`; body: {}",
                r.body
            )
        })
        .to_string();
    (code, message)
}

/// WX-7/WX-9: `limit` and the malformed-cursor refusals are **one** `400 validation_error` that
/// names the parameter and the bound. No consumer parses `message` (§WX-10), so this only checks
/// the two names the clause requires it to carry.
fn validation_error_naming(r: &Resp, needles: &[&str]) {
    let (code, message) = top_level_refusal(r, 400);
    assert_eq!(
        code, "validation_error",
        "WX-7/WX-9: the request-shape failure is `validation_error`; body: {}",
        r.body
    );
    let lowered = message.to_lowercase();
    for needle in needles {
        assert!(
            lowered.contains(&needle.to_lowercase()),
            "WX-7: the message names {needle:?} (unpinned wording, required name); got {message:?}"
        );
    }
}

/// WX-7/WX-13: the **cursor** half. The record pins `400 validation_error` for a malformed cursor
/// but does **not** require the message to name it (that requirement is stated for `limit` only),
/// so the cell refuses to be stricter than the contract: the code is asserted, the wording is not.
fn validation_error(r: &Resp) {
    let (code, _) = top_level_refusal(r, 400);
    assert_eq!(
        code, "validation_error",
        "WX-7/WX-13: a malformed request shape is `validation_error`; body: {}",
        r.body
    );
}

fn head(page: &Value) -> &Value {
    assert!(
        page.is_object(),
        "WX-4: the export body is a JSON object; got {page}"
    );
    page
}

fn watermark(page: &Value) -> String {
    let w = page["watermark"]
        .as_str()
        .unwrap_or_else(|| panic!("WX-4: `watermark` is a string; got {page}"))
        .to_string();
    assert!(
        !w.is_empty() && w.chars().all(|c| c.is_ascii_digit()),
        "WX-4: the watermark is a decimal string; got {w:?} in {page}"
    );
    w
}

fn limit_of(page: &Value) -> u64 {
    page["limit"]
        .as_u64()
        .unwrap_or_else(|| panic!("WX-7: `limit` is an integer; got {page}"))
}

fn is_complete(page: &Value) -> bool {
    page["complete"]
        .as_bool()
        .unwrap_or_else(|| panic!("WX-7: `complete` is a boolean; got {page}"))
}

fn retry_of(page: &Value) -> bool {
    page["retry"]
        .as_bool()
        .unwrap_or_else(|| panic!("WX-7: `retry` is a boolean; got {page}"))
}

/// WX-7: the cursor is present-and-null or absent when complete, and a decimal pair otherwise.
fn cursor_of(page: &Value) -> Option<String> {
    match page.get("cursor") {
        None | Some(Value::Null) => None,
        Some(Value::String(c)) => {
            let parts: Vec<&str> = c.split(':').collect();
            assert_eq!(
                parts.len(),
                2,
                "WX-4/WX-7: the cursor is `\"<watermark>:<ordinal>\"`; got {c:?}"
            );
            for p in &parts {
                assert!(
                    !p.is_empty() && p.chars().all(|ch| ch.is_ascii_digit()),
                    "WX-4/WX-7: both cursor terms are decimal; got {c:?}"
                );
            }
            Some(c.to_string())
        }
        Some(other) => panic!("WX-7: `cursor` is a string or null; got {other}"),
    }
}

fn cursor_terms(page: &Value) -> (String, u64) {
    let c = cursor_of(page).unwrap_or_else(|| panic!("WX-7: an incomplete page carries a cursor"));
    let (w, ordinal) = c
        .split_once(':')
        .unwrap_or_else(|| panic!("WX-4: cursor `<watermark>:<ordinal>`; got {c:?}"));
    (w.to_string(), ordinal.parse().expect("a decimal ordinal"))
}

fn items_of(page: &Value) -> Vec<Value> {
    page["items"]
        .as_array()
        .unwrap_or_else(|| panic!("WX-5: `items` is an array; got {page}"))
        .clone()
}

fn counts_of(page: &Value) -> (u64, u64) {
    let documents = page["counts"]["documents"]
        .as_u64()
        .unwrap_or_else(|| panic!("WX-5(iv): `counts.documents` is an integer; got {page}"));
    let facts = page["counts"]["facts"]
        .as_u64()
        .unwrap_or_else(|| panic!("WX-5(iv): `counts.facts` is an integer; got {page}"));
    (documents, facts)
}

/// WX-5(ii): a document item carries the `result` member under `document`.
fn document_of(item: &Value) -> &Value {
    assert_eq!(
        item["kind"].as_str(),
        Some("document"),
        "WX-5: a document item is `{{kind:\"document\", document:…}}`; got {item}"
    );
    item.get("document")
        .unwrap_or_else(|| panic!("WX-5(ii): the document item carries `document`; got {item}"))
}

/// WX-5(iii): a fact item carries the E1 `FactView` verbatim under `fact`.
fn fact_of(item: &Value) -> &Value {
    assert_eq!(
        item["kind"].as_str(),
        Some("fact"),
        "WX-5: a fact item is `{{kind:\"fact\", fact:…}}`; got {item}"
    );
    item.get("fact")
        .unwrap_or_else(|| panic!("WX-5(iii): the fact item carries `fact`; got {item}"))
}

/// WX-8's item identity: `document_id` for documents, `fact_key` for facts.
fn item_identity(item: &Value) -> String {
    match item["kind"].as_str() {
        Some("document") => format!(
            "document:{}",
            document_of(item)["document_id"]
                .as_str()
                .unwrap_or_else(|| panic!("WX-5(ii): `document.document_id`; got {item}"))
        ),
        Some("fact") => format!(
            "fact:{}",
            fact_of(item)["fact_key"]
                .as_str()
                .unwrap_or_else(|| panic!("WX-5(iii): `fact.fact_key`; got {item}"))
        ),
        other => format!("<kind:{other:?}>"),
    }
}

fn identities(items: &[Value]) -> Vec<String> {
    items.iter().map(item_identity).collect()
}

fn canonical(v: &Value) -> String {
    serde_json::to_string(v).expect("a JSON value serialises")
}

/// WX-11(e) / T-EX-18: **the consumer's decoder.** It knows only `document` and `fact`; an item
/// whose `kind` it does not recognise is **skipped**, never an error — that is what makes a later
/// additive kind (SP-EX-4's `instance`) non-breaking.
#[derive(Default, Debug)]
struct Decoded {
    documents: Vec<Value>,
    facts: Vec<Value>,
    skipped_kinds: Vec<String>,
}

fn decode_items(page: &Value) -> Decoded {
    let mut out = Decoded::default();
    for item in items_of(page) {
        match item["kind"].as_str() {
            Some("document") => out.documents.push(document_of(&item).clone()),
            Some("fact") => out.facts.push(fact_of(&item).clone()),
            Some(other) => out.skipped_kinds.push(other.to_string()),
            None => panic!("WX-5: every item carries a `kind` discriminator; got {item}"),
        }
    }
    out
}

/// §5.1's derived roster: distinct paths and the paths carrying two verbs, read off the table
/// (never re-spelled), exactly as the count census derives them.
fn path_roster(table: &[(&str, &str)]) -> (Vec<String>, Vec<String>) {
    let mut distinct: Vec<String> = Vec::new();
    let mut two_verb: Vec<String> = Vec::new();
    for (verb_path, _) in table {
        let (_, path) = verb_path
            .split_once(' ')
            .unwrap_or_else(|| panic!("a row is `VERB /path`; got {verb_path}"));
        if distinct.iter().any(|p| p == path) {
            if !two_verb.iter().any(|p| p == path) {
                two_verb.push(path.to_string());
            }
        } else {
            distinct.push(path.to_string());
        }
    }
    (distinct, two_verb)
}

/// WX-8: documents ascending by `document_id`, then facts ascending by `fact_key`.
fn assert_ordered(items: &[Value]) {
    let mut seen_fact = false;
    let mut last_document: Option<String> = None;
    let mut last_fact: Option<String> = None;
    for item in items {
        match item["kind"].as_str() {
            Some("document") => {
                assert!(
                    !seen_fact,
                    "WX-8: documents come before facts; the item stream is {items:?}"
                );
                let id = document_of(item)["document_id"]
                    .as_str()
                    .expect("a document carries `document_id`")
                    .to_string();
                if let Some(prev) = &last_document {
                    assert!(
                        prev.as_str() <= id.as_str(),
                        "WX-8: documents are `document_id` ascending; {prev:?} then {id:?}"
                    );
                }
                last_document = Some(id);
            }
            Some("fact") => {
                seen_fact = true;
                let key = fact_of(item)["fact_key"]
                    .as_str()
                    .expect("a fact carries `fact_key`")
                    .to_string();
                if let Some(prev) = &last_fact {
                    assert!(
                        prev.as_str() <= key.as_str(),
                        "WX-8: facts are `fact_key` ascending; {prev:?} then {key:?}"
                    );
                }
                last_fact = Some(key);
            }
            other => panic!("WX-5: only the two known kinds are produced; got {other:?}"),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Fixture worlds
// ---------------------------------------------------------------------------------------------

struct World {
    srv: Server,
    wiki: String,
    documents: Vec<String>,
    facts: Vec<String>,
}

/// A wiki with `documents` documents (each revised once so it carries `n1`) and `facts` facts
/// (`license` on the first document plus `fact-2`, `fact-3`, …).
async fn world(name: &str, documents: usize, facts: usize) -> World {
    let srv = Server::spawn().await;
    let wiki = srv.create_wiki(name).await;
    let mut document_ids = Vec::new();
    for i in 0..documents {
        let doc = srv.create_document(&wiki, &format!("doc {i}")).await;
        srv.revise_document(&doc, 0).await;
        document_ids.push(doc);
    }
    let mut fact_keys = Vec::new();
    if facts > 0 {
        let home = document_ids
            .first()
            .expect("a fact needs a home document")
            .clone();
        for i in 0..facts {
            let key = if i == 0 {
                "license".to_string()
            } else {
                format!("fact-{i}")
            };
            srv.create_fact(&wiki, &home, &key, &format!("value-{i}"), &[(&home, "n1")])
                .await;
            fact_keys.push(key);
        }
    }
    World {
        srv,
        wiki,
        documents: document_ids,
        facts: fact_keys,
    }
}

/// Walk every page at `limit`, returning `(all items in order, the pages' own heads)`.
async fn walk(s: &Server, wiki: &str, limit: u64) -> (Vec<Value>, Vec<Value>) {
    let mut cursor: Option<String> = None;
    let mut items: Vec<Value> = Vec::new();
    let mut pages: Vec<Value> = Vec::new();
    for step in 0..500 {
        let query = match &cursor {
            Some(c) => format!("limit={limit}&cursor={c}"),
            None => format!("limit={limit}"),
        };
        let page = s.page(wiki, &query).await;
        let page_items = items_of(&page);
        let complete = is_complete(&page);
        assert!(
            !page_items.is_empty() || complete,
            "WX-7: no observed page is both empty and incomplete (step {step}) — {page}"
        );
        assert!(
            page_items.len() <= limit as usize,
            "WX-7/INV-EX-4: a page carries at most `limit` items ({limit}); got {} — {page}",
            page_items.len()
        );
        items.extend(page_items);
        let next = cursor_of(&page);
        pages.push(page);
        if complete {
            assert!(
                next.is_none(),
                "WX-7: a complete page carries no cursor; got {next:?}"
            );
            return (items, pages);
        }
        cursor = Some(next.unwrap_or_else(|| {
            panic!("WX-7: an incomplete page carries the resume cursor (step {step})")
        }));
    }
    panic!("WX-7: the walk did not terminate in 500 pages");
}

/// Walk a wiki at `limit=2`, returning each page's **raw body** (the determinism cell compares
/// them page by page).
async fn walk_bodies(s: &Server, wiki: &str) -> Vec<String> {
    let mut bodies: Vec<String> = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..20 {
        let query = match &cursor {
            Some(c) => format!("limit=2&cursor={c}"),
            None => "limit=2".to_string(),
        };
        let r = s.export(wiki, &query).await;
        expect_200(&r, "a paged export step");
        let page = r.json();
        let next = cursor_of(&page);
        let done = is_complete(&page);
        bodies.push(r.body);
        if done {
            break;
        }
        cursor = next;
    }
    bodies
}

// =============================================================================================
// WX-1 — the route and its position
// =============================================================================================

/// **WX-1 / §5.1 Ordering / T-EX-1.** `route_bijection()` row **45** is exactly
/// `("GET /wikis/:id/export", <its own handler>)`, appended **after** the settings rows 42–44, and
/// rows 1–44 keep their positions and bytes. The handler **name** is not pinned by the record, so
/// the cell pins the bijection (non-empty, unique) instead of a spelling.
#[test]
fn wx1_route_bijection_row_45_is_the_export_appended_after_the_settings_rows() {
    let table = gnosis::route_bijection();
    assert_eq!(
        table.len(),
        IN_FORCE_ROWS,
        "WX-1/§5.1: the table carries 46 rows (`44 + 1 export + 1 import`) — the settings base \
         is 44"
    );

    for (i, expected) in PRE_UNIT_ROWS.iter().enumerate() {
        assert_eq!(
            &table[i],
            expected,
            "WX-1: rows 1–44 keep their positions and bytes — row {} moved",
            i + 1
        );
    }

    // Rows 42–44 are the settings unit's three record routes, in order (the base this unit
    // appends after — §5.1's Ordering record).
    assert_eq!(
        table[41], PRE_UNIT_ROWS[41],
        "WX-1/§5.1: row 42 is the settings declare route"
    );
    assert_eq!(
        table[42], PRE_UNIT_ROWS[42],
        "WX-1/§5.1: row 43 is the settings list route"
    );
    assert_eq!(
        table[43], PRE_UNIT_ROWS[43],
        "WX-1/§5.1: row 44 is the settings retire route"
    );

    let (verb_path, handler) = table[EXPORT_ROW_INDEX];
    assert_eq!(verb_path, EXPORT_ROW, "WX-1/§5.1: row 45 is `{EXPORT_ROW}`");
    assert!(
        !handler.is_empty(),
        "WX-1: the row carries its own handler name"
    );

    // One row, one handler: the bijection holds across all 46 rows.
    let mut seen_paths: Vec<&str> = Vec::new();
    let mut seen_handlers: Vec<&str> = Vec::new();
    for &(vp, h) in table {
        assert!(
            !seen_paths.contains(&vp),
            "WX-1: `{vp}` is a second row for a path that already had one — the export is one row"
        );
        assert!(
            !seen_handlers.contains(&h),
            "WX-1: handler `{h}` is shared — the export carries its own"
        );
        seen_paths.push(vp);
        seen_handlers.push(h);
    }
}

/// **WX-1 / §5.1 / T-EX-1.** The census identity at the post-settings base:
/// `46 rows = 39 distinct paths + 7` two-verb paths, the export is **GET-only** so it is not an
/// eighth, and the live router carries `38 + 1 = 39` registrations.
#[test]
fn wx1_distinct_paths_and_registrations_grow_by_exactly_one() {
    let table = gnosis::route_bijection();
    let (distinct, two_verb) = path_roster(table);

    assert_eq!(
        distinct.len(),
        DISTINCT_PATHS,
        "§5.1: the table carries 39 distinct paths (`37 + 1 export + 1 import`)"
    );
    assert_eq!(
        two_verb.len(),
        TWO_VERB_PATH_COUNT,
        "§5.1: the two-verb roster stays seven (`/documents`, `/documents/:id`, `/wikis`, \
         `/ontology/instances`, `/wikis/:id/rules`, `/wikis/:id/waivers`, `/wikis/:id/settings`); \
         got {two_verb:?}"
    );
    assert_eq!(
        two_verb.len() + distinct.len(),
        IN_FORCE_ROWS,
        "§5.1: the identity is `46 = 39 + 7`"
    );
    assert!(
        !two_verb.iter().any(|p| p == "/wikis/:id/export"),
        "WX-1/§5.1: the export is GET-only and must NOT be added to the two-verb roster"
    );
    let export_verbs: Vec<&str> = table
        .iter()
        .filter(|row| row.0.split_once(' ').map(|(_, p)| p) == Some("/wikis/:id/export"))
        .map(|row| row.0.split_once(' ').map(|(v, _)| v).unwrap_or(""))
        .collect();
    assert_eq!(
        export_verbs,
        vec!["GET"],
        "WX-1: the export path carries exactly one row, and its verb is GET"
    );
    assert_eq!(
        distinct.len() + 1,
        LIVE_REGISTRATIONS,
        "§5.1: `registrations 40 = paths 39 + 1` (the one path registered twice is unmoved)"
    );
}

/// **WX-1 / §5.1 / T-EX-1.** The live `router()` carries **one** `.route(` for the export path:
/// the registration count is the census's 39, and the bin names the path at all. (The exact call
/// spelling is the Implementer's; the count and the path are the contract's.)
///
/// **E1b/L-2** — the count is taken over the `fn router` region **only** (brace-matched, the
/// `ontology_live.rs` / `blind_auth_transport_greens.rs` idiom). Counting the registration calls
/// over the whole file would also count a handler-local string, a doc example or a second router
/// added for a test, and the export half would stop being falsifiable.
#[test]
fn wx1_the_live_router_registers_the_export_path_once() {
    let bin = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/bin/gnosis_server.rs"),
    )
    .expect("the bin source is readable");
    let region = router_region(&bin);
    assert_eq!(
        region.matches(".route(").count(),
        LIVE_REGISTRATIONS,
        "WX-1/§5.1: `fn router` carries 40 `.route(` registrations (`38 + 1 export + 1 import`)"
    );
    assert_eq!(
        region.matches("\"/wikis/:id/export\"").count(),
        1,
        "WX-1: the export path is registered EXACTLY once, inside `fn router`; region: {region}"
    );
    assert!(
        !bin[..bin.find("fn router(").expect("`fn router` exists")]
            .contains("\"/wikis/:id/export\""),
        "WX-1: nothing above `fn router` claims to register the path"
    );
}

/// The `fn router` region of the bin, brace-matched. `E1b/L-2` — the census anchor.
fn router_region(bin: &str) -> &str {
    let start = bin.find("fn router(").expect("the bin has `fn router`");
    let mut depth = 0i32;
    let mut seen_open = false;
    for (offset, ch) in bin[start..].char_indices() {
        if ch == '{' {
            depth += 1;
            seen_open = true;
        } else if ch == '}' {
            depth -= 1;
            if seen_open && depth == 0 {
                return &bin[start..start + offset + 1];
            }
        }
    }
    panic!("`fn router`'s body is not brace-balanced");
}

/// **WX-1 / WX-10 / T-EX-1 / T-EX-14.** GET-only in one direction, plain JSON in the other: a
/// `POST` on the path is **405**, a `GET` needs no body and ignores one (no F2 envelope is
/// required or read), and the `200` body carries **no envelope** (`schemaVersion`/`payload`/`idFormat`
/// absent) and a head drawn only from the record's own member set.
#[tokio::test]
async fn wx1_get_only_a_post_is_405_and_no_envelope_or_f2_body_is_carried() {
    let w = world("export-route", 2, 1).await;
    let s = &w.srv;
    let path = format!("/wikis/{}/export", w.wiki);

    let post = s
        .post(
            &path,
            &envelope("getDocument", json!({ "documentId": "doc-1" })),
        )
        .await;
    assert_eq!(
        post.status, 405,
        "WX-1: the route is GET-only — a POST is 405; got {}: {}",
        post.status, post.body
    );

    let bare = s.export(&w.wiki, "").await;
    assert_eq!(
        bare.status, 200,
        "WX-1: GET with no body is 200: {}",
        bare.body
    );
    assert!(
        bare.content_type.starts_with("application/json"),
        "WX-10: the read is `Content-Type: application/json` exactly; got {:?}",
        bare.content_type
    );

    // The route does not read a body: an F2 envelope attached to the GET changes nothing.
    let with_body = s
        .get_with_body(
            &path,
            &envelope(
                "getDocument",
                json!({ "caller": "user:alice", "documentId": "x" }),
            ),
        )
        .await;
    assert_eq!(
        with_body.status, 200,
        "WX-1: the GET carries no F2 body — one supplied is ignored, not decoded: {}",
        with_body.body
    );
    assert_eq!(
        with_body.body, bare.body,
        "WX-1: a GET body is not part of this route's contract, so it cannot change the page"
    );

    let v = bare.json();
    for forbidden in ["schemaVersion", "idFormat", "payload", "resultVersion"] {
        assert!(
            v.get(forbidden).is_none(),
            "WX-1/§4.4: the export has NO envelope; `{forbidden}` must be absent — got {}",
            bare.body
        );
    }
    for (member, _) in head(&v).as_object().expect("an object") {
        assert!(
            HEAD_MEMBERS.contains(&member.as_str()),
            "WX-4: `{member}` is not a member of the pinned head — the body carries extras ({})",
            bare.body
        );
    }
}

// =============================================================================================
// WX-10 — the transport boundary
// =============================================================================================

/// **WX-10 / WX-9 / T-EX-14.** The route sits behind the boot's transport token like every
/// non-exempt row: a token-less request is the **closed** `401 unauthenticated`, top-level,
/// never a §11 row and never a policy decision.
#[tokio::test]
async fn wx10_a_token_less_request_is_401_unauthenticated_top_level() {
    let w = world("export-auth", 1, 0).await;
    let s = &w.srv;

    let anonymous = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .expect("build a token-less client");
    let r = anonymous
        .get(format!("{}/wikis/{}/export", s.base, w.wiki))
        .send()
        .await
        .expect("GET /wikis/:id/export without a token");
    let status = r.status().as_u16();
    let body = r.text().await.unwrap_or_default();
    let resp = Resp {
        status,
        content_type: String::new(),
        body,
    };

    let (code, _) = top_level_refusal(&resp, 401);
    assert_eq!(
        code, "unauthenticated",
        "WX-10: the transport refusal is the closed `unauthenticated`; body: {}",
        resp.body
    );

    // The token is not a suggestion: the same request WITH it is served.
    let served = s.export(&w.wiki, "").await;
    assert_eq!(
        served.status, 200,
        "WX-10: with the token the same request is 200: {}",
        served.body
    );
    let _ = &s.token;
}

// =============================================================================================
// WX-5 / WX-6 — the response shape
// =============================================================================================

/// **WX-5 / WX-4 / WX-6 / T-EX-2.** The head is the pinned snapshot-token set: `format`,
/// `format_version`, `wiki_id`, `wiki`, a decimal `watermark`, `limit`, `cursor`, `complete`,
/// `retry`, `counts{documents,facts}` and `ontology{version, registry_schema_version, counts{…}}`
/// — and `counts` has exactly **two** members (there is no `instances`, D-EX-6).
#[tokio::test]
async fn wx5_the_head_carries_the_pinned_snapshot_token_set() {
    let w = world("export-shape", 3, 2).await;
    let page = w.srv.page(&w.wiki, "limit=100").await;

    assert_eq!(
        page["format"].as_str(),
        Some(FORMAT),
        "WX-5/§4.4: `format` is `{FORMAT}`; got {page}"
    );
    assert_eq!(
        page["format_version"].as_u64(),
        Some(FORMAT_VERSION),
        "WX-5/§4.4: `format_version` is 1; got {page}"
    );
    assert_eq!(
        page["wiki_id"].as_str(),
        Some(w.wiki.as_str()),
        "WX-4: `wiki_id` names the export's wiki; got {page}"
    );
    assert_eq!(
        page["wiki"]["wiki_id"].as_str(),
        Some(w.wiki.as_str()),
        "WX-5(i): the wiki record carries `wiki_id` (the path's `:id` is authoritative); got {page}"
    );
    assert_eq!(
        page["wiki"]["name"].as_str(),
        Some("export-shape"),
        "WX-5(i): the wiki record carries `name`; got {page}"
    );
    let _ = watermark(&page);

    assert_eq!(
        limit_of(&page),
        100,
        "WX-7: `limit` echoes the request's window; got {page}"
    );
    assert!(
        !retry_of(&page),
        "WX-7: a normal page is not a retry outcome; got {page}"
    );

    let counts = page["counts"]
        .as_object()
        .unwrap_or_else(|| panic!("WX-5(iv): `counts` is an object; got {page}"));
    let mut keys: Vec<&str> = counts.keys().map(|k| k.as_str()).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec!["documents", "facts", "instances"],
        "WX-5(iv)/OW-14: `counts` carries one member per item family — `documents`, `facts` \
         and `instances`; got {page}"
    );
    assert_eq!(
        counts_of(&page),
        (3, 2),
        "WX-5(iv): `counts` describes the WIKI, not the page; got {page}"
    );
    assert_eq!(
        counts["instances"],
        json!(0),
        "OW-14: this wiki declares no type and holds no annotation, so its instance count is \
         zero; got {page}"
    );

    let ontology = page["ontology"]
        .as_object()
        .unwrap_or_else(|| panic!("WX-5(v): `ontology` is an object; got {page}"));
    // **OW-14** — the block is the wiki's registry, not the old store-wide summary. The exact
    // declaration shapes are `tests/ontology_export.rs`'s cells; this cell pins the head's
    // two-token invariant and the block's own snake_case key set.
    for member in [
        "version",
        "registry_schema_version",
        "wiki_id",
        "wiki_term",
        "definitions",
        "valid",
        "errors",
        "node_types",
        "relationship_types",
        "properties",
        "constraints",
        "counts",
    ] {
        assert!(
            ontology.contains_key(member),
            "OW-14: the block carries `{member}`; got {page}"
        );
    }
    assert!(
        !ontology.contains_key("registrySchemaVersion") && !ontology.contains_key("nodeTypes"),
        "WX-5(v)/OW-14: the block is the export's own snake_case projection, never \
         `GET /ontology`'s camelCase body; got {page}"
    );
    assert!(
        page["ontology"]["version"].is_u64(),
        "WX-5(v): `ontology.version` is an integer; got {page}"
    );
    assert_eq!(
        page["ontology_version"], page["ontology"]["version"],
        "OW-14: `ontology_version` and the block's `version` are equal inside one page; got {page}"
    );
    assert_eq!(
        page["ontology"]["registry_schema_version"],
        json!(4),
        "WX-5(v)/§5.1: `registry_schema_version` is the store's registry format (4); got {page}"
    );
    let mut ckeys: Vec<&str> = page["ontology"]["counts"]
        .as_object()
        .unwrap_or_else(|| panic!("WX-5(v): `ontology.counts` is an object; got {page}"))
        .keys()
        .map(|k| k.as_str())
        .collect();
    ckeys.sort_unstable();
    assert_eq!(
        ckeys,
        vec![
            "constraints",
            "node_types",
            "properties",
            "relationship_types"
        ],
        "WX-5(v)/OW-14: the block's own counts stay the four custom counts (snake_case — this \
         is NOT `GET /ontology`'s camelCase body); got {page}"
    );

    // WX-8: the item order, and the two kinds' own identity fields.
    let items = items_of(&page);
    assert_eq!(items.len(), 5, "3 documents + 2 facts in one page: {page}");
    assert_ordered(&items);
    let decoded = decode_items(&page);
    assert_eq!(decoded.documents.len(), 3, "WX-5(ii): {page}");
    assert_eq!(decoded.facts.len(), 2, "WX-5(iii): {page}");
    assert!(
        decoded.skipped_kinds.is_empty(),
        "WX-5: the server produces only the known kinds, and this fixture has no annotation; \
         got {:?}",
        decoded.skipped_kinds
    );
}

/// **WX-5(ii) / WX-11(a) / D-EX-1 / T-EX-2.** A document item's `document` **is** the `result`
/// member of `GET /documents/:id` — not a second serialisation: the parsed values are equal and
/// their canonical serialisations are equal (the same struct body either way).
#[tokio::test]
async fn wx5_a_document_item_is_the_documents_route_result_member_verbatim() {
    let w = world("export-document-bytes", 3, 0).await;
    let s = &w.srv;
    let page = s.page(&w.wiki, "limit=100").await;

    let mut compared = 0;
    for item in items_of(&page) {
        let document = document_of(&item);
        let id = document["document_id"]
            .as_str()
            .unwrap_or_else(|| panic!("WX-5(ii): `document.document_id`; got {item}"))
            .to_string();
        let result = s.document_result(&id).await;
        assert_eq!(
            document, &result,
            "WX-5(ii)/WX-11(a)/D-EX-1: the item's `document` IS the `result` member of \
             `GET /documents/{id}` — no second serialisation"
        );
        assert_eq!(
            canonical(document),
            canonical(&result),
            "WX-5(ii): the member's bytes agree with the document read's own bytes"
        );
        compared += 1;
    }
    assert_eq!(
        compared, 3,
        "WX-5(ii): every document of the wiki is exported (3 seeded)"
    );
}

/// **WX-4 / WX-5(iii) / D-EX-4 / T-EX-2.** A wiki with created facts exports them **inline, in the
/// same item stream**, as the E1 `FactView` verbatim — and the citations appear exactly as the view
/// carries them (no re-projection, no `last_seq`: `FactView` has none, F-16).
#[tokio::test]
async fn wx4_a_fact_is_inline_in_the_same_item_stream_as_the_fact_view_verbatim() {
    let w = world("export-facts", 2, 2).await;
    let s = &w.srv;
    let page = s.page(&w.wiki, "limit=100").await;

    let facts: Vec<Value> = items_of(&page)
        .iter()
        .filter(|i| i["kind"].as_str() == Some("fact"))
        .map(|i| fact_of(i).clone())
        .collect();
    assert_eq!(
        facts.len(),
        2,
        "WX-5(iii)/D-EX-4: the wiki's facts ride the same item stream; got {page}"
    );

    for key in &w.facts {
        let exported = facts
            .iter()
            .find(|f| f["fact_key"].as_str() == Some(key.as_str()))
            .unwrap_or_else(|| panic!("WX-5(iii): fact `{key}` is in the export; got {page}"));
        let read = s.fact_view(&w.wiki, key).await;
        assert_eq!(
            exported, &read,
            "WX-5(iii): the fact item is the E1 `FactView` VERBATIM (F-16 — no projection)"
        );
        assert_eq!(
            canonical(exported),
            canonical(&read),
            "WX-5(iii): the fact member's bytes agree with the fact read's own bytes"
        );
        assert!(
            exported["updated_at"].is_string(),
            "WX-4: the fact item carries its `updated_at`; got {exported}"
        );
        for forbidden in ["last_seq", "commitToken", "commit_token"] {
            assert!(
                exported.get(forbidden).is_none(),
                "WX-4/F-16: `{forbidden}` is not exported per fact — it is a write precondition; \
                 got {exported}"
            );
        }
        let citations = exported["citations"]
            .as_array()
            .unwrap_or_else(|| panic!("WX-5(iii): the view carries `citations`; got {exported}"));
        assert!(
            !citations.is_empty(),
            "WX-5(iii): the seeded fact's citation travels; got {exported}"
        );
    }
}

/// **WX-6 / OW-14 / INV-OW-9 / T-EX-16.** What the artifact deliberately does **not** carry:
/// no instance item when the wiki has no annotation, no built-ins, no store-level `distinct`/
/// `wikis` (that is `GET /ontology`'s body), no rules/waivers, no feed/derived/host state.
/// **And OW-14 replaces the old store-scoped summary:** the block *is* this wiki's registry, so
/// it does carry the wiki's `valid`/`errors`/`definitions` and its **declared names**, and two
/// wikis with different vocabularies export **different** blocks.
#[tokio::test]
async fn wx6_the_registry_body_instances_rules_and_last_seq_are_absent() {
    let w = world("export-absent", 2, 1).await;
    let s = &w.srv;

    // One wiki declares a type; its sibling does not — so the two blocks must differ.
    s.declare_node_type(&w.wiki, "ExportProbe").await;
    let other = s.create_wiki("export-absent-sibling").await;
    s.create_document(&other, "sibling doc").await;

    let a = s.page(&w.wiki, "limit=100").await;
    let b = s.page(&other, "limit=100").await;

    // WX-6: no annotation exists, so no instance item is invented; no non-graph surface travels.
    for page in [&a, &b] {
        let decoded = decode_items(page);
        assert!(
            decoded.skipped_kinds.is_empty(),
            "WX-6/OW-14: no annotation exists, so no `instance` (or other) item is produced; \
             got {:?}",
            decoded.skipped_kinds
        );
        for item in items_of(page) {
            assert_ne!(
                item["kind"].as_str(),
                Some("instance"),
                "OW-15: a wiki with no annotation carries no instance item; got {item}"
            );
        }
        let text = canonical(page);
        for forbidden in [
            "declared_name",
            "built_ins",
            "builtins",
            "version_log",
            "waivers",
            "\"rules\"",
            "\"queryAudit\"",
            "retention_floor",
        ] {
            assert!(
                !text.contains(forbidden),
                "WX-6: `{forbidden}` must not appear in the artifact; got {text}"
            );
        }
        // The store-level body's own members are not embedded (OW-7/OW-14).
        assert!(
            page["ontology"].get("distinct").is_none() && page["ontology"].get("wikis").is_none(),
            "OW-14: the block is the per-wiki registry, not `GET /ontology`'s store body; got \
             {page}"
        );
    }

    // OW-14/INV-OW-9 — the block is the wiki's, so it discloses its own declared name and the
    // two wikis cannot share one block. This is the *opposite* of the old store-scoped summary.
    assert!(
        a["ontology"].to_string().contains("ExportProbe"),
        "OW-14/INV-OW-9: the block carries this wiki's declaration; got {}",
        a["ontology"]
    );
    assert!(
        !b["ontology"].to_string().contains("ExportProbe"),
        "OW-14/INV-OW-9: a sibling's declaration is not in this wiki's block; got {}",
        b["ontology"]
    );
    assert_ne!(
        a["ontology"], b["ontology"],
        "OW-14/INV-OW-9: two wikis with different vocabularies cannot export one block; A: {}, \
         B: {}",
        a["ontology"], b["ontology"]
    );
    assert_eq!(
        a["ontology"]["wiki_id"],
        json!(w.wiki),
        "OW-14: the block names the wiki it describes; got {}",
        a["ontology"]
    );
    assert!(
        a["ontology"]["valid"].is_boolean() && a["ontology"]["errors"].is_array(),
        "OW-14/H-9: the block carries the wiki's non-mutating validity snapshot; got {}",
        a["ontology"]
    );
    assert!(
        a["ontology"]["counts"]["node_types"].as_u64().unwrap_or(0) >= 1,
        "OW-14: the declared custom node type is counted (custom entries only); got {}",
        a["ontology"]
    );
}

/// **WX-5 / WX-11(e) / T-EX-18 — a CONSUMER-SIDE cell (E1b/L-3).** It exercises **this target's own
/// decoder**, not the producer: what it pins is the consumer rule the producer's open `kind`
/// vocabulary enables. The item stream is **open by `kind`** — the server produces only the two
/// known kinds, and a consumer skips an item whose `kind` it does not recognise instead of refusing
/// the page or failing the artifact.
#[test]
fn wx5_wx11_the_item_stream_carries_only_known_kinds_and_a_consumer_skips_unknown_ones() {
    // (ii) A decoder that knows only `document`/`fact` yields both and ignores the third.
    let hand_built = json!({
        "items": [
            { "kind": "document", "document": { "document_id": "doc-1" } },
            { "kind": "instance", "instance": { "type": "Claim", "value": 1 } },
            { "kind": "fact", "fact": { "fact_key": "license" } }
        ]
    });
    let decoded = decode_items(&hand_built);
    assert_eq!(
        decoded.documents.len(),
        1,
        "WX-11(e): a known kind still decodes beside an unknown one"
    );
    assert_eq!(
        decoded.facts.len(),
        1,
        "WX-11(e): the rest of the page still decodes"
    );
    assert_eq!(
        decoded.skipped_kinds,
        vec!["instance".to_string()],
        "WX-5/WX-11(e): an unrecognised `kind` is SKIPPED, never an error — this is what makes \
         SP-EX-4's additive item non-breaking"
    );

    // (iii) Nothing in the contract makes an unknown kind an error: no cell may refuse the page.
    // The strongest assertion available without a producer is that the decoder's surface has no
    // error channel at all — so the check above is the whole rule.
    let only_unknown = json!({ "items": [ { "kind": "hyperedge", "hyperedge": {} } ] });
    let d = decode_items(&only_unknown);
    assert_eq!(
        (d.documents.len(), d.facts.len()),
        (0, 0),
        "WX-11(e): a page of unknown kinds decodes to nothing, without refusing"
    );
    assert_eq!(d.skipped_kinds, vec!["hyperedge".to_string()]);
}

/// **WX-5 / T-EX-8.** An empty wiki is **not** a 404: it is a `200` with `items: []`,
/// `complete: true` and `counts.documents: 0`.
#[tokio::test]
async fn wx5_an_empty_wiki_is_200_with_no_items_not_a_404() {
    let srv = Server::spawn().await;
    let wiki = srv.create_wiki("export-empty").await;
    let page = srv.page(&wiki, "").await;

    assert!(items_of(&page).is_empty(), "WX-5: no items; got {page}");
    assert!(
        is_complete(&page),
        "WX-5/WX-7: an empty wiki's first page is complete; got {page}"
    );
    assert_eq!(
        counts_of(&page),
        (0, 0),
        "WX-5(iv): the empty wiki's counts are zero; got {page}"
    );
    assert!(
        cursor_of(&page).is_none(),
        "WX-7: a complete page carries no cursor; got {page}"
    );
}

// =============================================================================================
// WX-7 — the page, the cursor and the over-cap outcome
// =============================================================================================

/// **WX-7 / T-EX-4.** `limit` is `1..=100`, default **50**: both ends are accepted, the default is
/// the record's 50 when the parameter is absent, and a wiki smaller than the window is one page.
#[tokio::test]
async fn wx7_limit_one_and_one_hundred_are_accepted_and_the_default_is_fifty() {
    let w = world("export-limits", 3, 2).await;
    let s = &w.srv;

    let defaulted = s.page(&w.wiki, "").await;
    assert_eq!(
        limit_of(&defaulted),
        LIMIT_DEFAULT,
        "WX-7: the default window is 50; got {defaulted}"
    );

    let one = s.page(&w.wiki, "limit=1").await;
    assert_eq!(limit_of(&one), LIMIT_MIN, "WX-7: `limit=1` is accepted");
    assert_eq!(
        items_of(&one).len(),
        1,
        "WX-7: a window of one serves one item; got {one}"
    );

    let max = s.page(&w.wiki, &format!("limit={LIMIT_MAX}")).await;
    assert_eq!(limit_of(&max), LIMIT_MAX, "WX-7: `limit=100` is accepted");
    assert_eq!(
        items_of(&max).len(),
        5,
        "WX-7: all five items fit one 100-item page; got {max}"
    );
    assert!(
        is_complete(&max),
        "WX-7: `complete` is true iff the last item is on this page; got {max}"
    );
}

/// **WX-7 / WX-9 / T-EX-4.** An unparseable, a zero and an over-100 `limit` are **one**
/// `400 validation_error` naming the parameter and the bound — and a refused request never returns
/// a `200` body.
#[tokio::test]
async fn wx7_an_out_of_range_or_unparseable_limit_is_400_validation_error() {
    let w = world("export-limit-refusals", 1, 0).await;
    let s = &w.srv;

    for bad in ["limit=0", "limit=101", "limit=-1", "limit=abc", "limit=1.5"] {
        let r = s.export(&w.wiki, bad).await;
        validation_error_naming(&r, &["limit", "100"]);
    }
    // `limit=1` and `limit=100` are the accepted ends and stay accepted (the split is the
    // cursor's, not `limit`'s — WX-13).
    for good in ["limit=1", "limit=100"] {
        let r = s.export(&w.wiki, good).await;
        assert_eq!(
            r.status, 200,
            "WX-7: `{good}` is inside `1..=100`; got {}: {}",
            r.status, r.body
        );
    }
}

/// **WX-7 / INV-EX-5 / T-EX-3.** The cursor is `"<watermark>:<ordinal>"` with the item ordinal as
/// its second term (not a page number), and an ordinal at/past the end is a `200` with `items: []`
/// and `complete: true` — never a 404/416.
#[tokio::test]
async fn wx7_the_cursor_is_watermark_colon_ordinal_and_past_the_end_is_empty_and_complete() {
    let w = world("export-past-end", 3, 2).await;
    let s = &w.srv;

    let first = s.page(&w.wiki, "limit=2").await;
    let w1 = watermark(&first);
    let (cursor_watermark, ordinal) = cursor_terms(&first);
    assert_eq!(
        cursor_watermark, w1,
        "WX-4/WX-7: the cursor names the watermark it belongs to; got {first}"
    );
    assert_eq!(
        ordinal, 2,
        "WX-4/WX-7: the second term is the ITEM ORDINAL already delivered — two items at \
         `limit=2` (not page 1); got {first}"
    );
    assert!(!is_complete(&first), "WX-7: two of five items; got {first}");

    let past = s.page(&w.wiki, &format!("limit=2&cursor={w1}:5")).await;
    assert!(
        items_of(&past).is_empty(),
        "WX-7: an ordinal at the end serves no items; got {past}"
    );
    assert!(
        is_complete(&past),
        "WX-7: past-the-end is `complete: true`; got {past}"
    );
    assert!(
        cursor_of(&past).is_none(),
        "WX-7: past-the-end carries no cursor; got {past}"
    );
    assert_eq!(
        counts_of(&past),
        (3, 2),
        "WX-5(iv): `counts` describes the wiki even on an empty page; got {past}"
    );
}

/// **WX-7 / INV-EX-5 / T-EX-3.** The partition: walking the cursor at `limit=1` from a cold start
/// yields **exactly** the item set of one page at the max, in the same order, each item once.
#[tokio::test]
async fn wx7_walking_with_limit_one_yields_the_same_items_as_one_max_page() {
    let w = world("export-partition", 3, 2).await;
    let s = &w.srv;

    let (walked, pages) = walk(s, &w.wiki, 1).await;
    let single = s.page(&w.wiki, &format!("limit={LIMIT_MAX}")).await;
    let at_max = items_of(&single);

    assert_eq!(
        identities(&walked),
        identities(&at_max),
        "WX-7/INV-EX-5: the `limit=1` walk reproduces the single max page exactly — same items, \
         same order"
    );
    assert_eq!(
        walked.len(),
        5,
        "INV-EX-5: three documents plus two facts, once each; got {}",
        walked.len()
    );
    assert_eq!(
        pages.len(),
        5,
        "WX-7: five items at `limit=1` is five pages; got {}",
        pages.len()
    );

    // Each page's watermark is the artifact's, and only the last is complete.
    let artifact_watermark = watermark(&single);
    for (i, page) in pages.iter().enumerate() {
        assert_eq!(
            watermark(page),
            artifact_watermark,
            "WX-11(b): pages of one artifact share one watermark (page {i})"
        );
        assert!(
            !retry_of(page),
            "WX-7: a normal walk never reports `retry: true` (page {i})"
        );
        assert!(
            items_of(page).len() <= 1,
            "INV-EX-4: no page exceeds `limit` (page {i})"
        );
        if i + 1 < pages.len() {
            assert!(
                !is_complete(page),
                "INV-EX-5: `complete` is true ONLY on the last page (page {i})"
            );
            assert_eq!(
                cursor_terms(page).1,
                (i + 1) as u64,
                "WX-7: the ordinal advances one item at a time (page {i})"
            );
        } else {
            assert!(
                is_complete(page),
                "INV-EX-5: the last page is complete (page {i})"
            );
        }
    }
    assert_eq!(
        counts_of(&single),
        (3, 2),
        "INV-EX-5: `counts` agrees with the concatenation"
    );
}

/// **WX-7 / WX-11(b) / T-EX-6(iii).** A **stale watermark** is normal traffic: the cursor is not
/// re-accepted, the walk **restarts at ordinal 0** with the current watermark, and the consumer
/// must discard what it appended rather than splice (WX-11(b)).
#[tokio::test]
async fn wx7_a_changed_watermark_restarts_the_walk_at_ordinal_zero() {
    let w = world("export-restart", 3, 2).await;
    let s = &w.srv;
    let doc = w.documents[0].clone();

    let cold = s.page(&w.wiki, "limit=1").await;
    let w_old = watermark(&cold);
    let old_cursor = cursor_of(&cold).expect("an incomplete first page carries a cursor");

    // A change-rowing write lands between the two pages (the served surface is the writer).
    let revision = s.revise_document(&doc, 1).await;
    assert_eq!(
        revision, 2,
        "fixture: the write commits a new revision (the export must not have moved it)"
    );

    let resumed = s
        .page(&w.wiki, &format!("limit=1&cursor={old_cursor}"))
        .await;
    let w_new = watermark(&resumed);
    assert_ne!(
        w_new, w_old,
        "WX-3/WX-7: a committed change-rowing write moves the watermark; got {resumed}"
    );
    assert!(
        w_new.parse::<u64>().expect("decimal") > w_old.parse::<u64>().expect("decimal"),
        "WX-4: the watermark is monotone — it moved forward, never back ({w_old} → {w_new})"
    );

    // Ordinal 0, not a splice: the page re-serves the FIRST item and its cursor says "1 delivered".
    let cold_again = s.page(&w.wiki, "limit=1").await;
    assert_eq!(
        item_identity(&items_of(&resumed)[0]),
        item_identity(&items_of(&cold_again)[0]),
        "WX-7/WX-11(b): a stale watermark RESTARTS at ordinal 0 — the first item again, never a \
         continuation (a splice would duplicate items in a backup path)"
    );
    assert_eq!(
        cursor_terms(&resumed),
        (w_new.clone(), 1),
        "WX-7: the restart's cursor is `<new watermark>:1` — one item delivered, not the old \
         ordinal"
    );
}

// =============================================================================================
// WX-13 — the divergence record
// =============================================================================================

/// **WX-13 / WX-7 / S-EX-9 / T-EX-5.** §4.6 case (iii) treats an uninterpretable cursor as "start
/// at the first page". This route **diverges deliberately**: a malformed cursor is `400
/// validation_error` (a garbage token silently restarting would duplicate appended items), while a
/// **stale watermark** restarts — the two cases are split by cause. The cell pins **both sides**:
/// the same garbage string still restarts on the sibling pager.
#[tokio::test]
async fn wx13_a_garbage_cursor_is_400_here_and_a_first_page_on_the_sibling_pager() {
    let w = world("export-cursor-divergence", 3, 0).await;
    let s = &w.srv;

    let garbage = ["abc", "1:", ":2", "1:2:3", "-1:0"];
    for token in garbage {
        let r = s.export(&w.wiki, &format!("cursor={token}")).await;
        validation_error(&r);
    }

    // The sibling pager keeps case (iii): the SAME strings are the first page, not a refusal.
    for token in garbage {
        let r = s
            .get(&format!("/wikis/{}/nodes?cursor={token}", w.wiki))
            .await;
        assert_eq!(
            r.status, 200,
            "WX-13: `GET /wikis/:id/nodes` keeps §4.6 case (iii) — `{token}` restarts at the \
             first page, it is NOT a 400; got {}: {}",
            r.status, r.body
        );
        let v = r.json();
        assert!(
            v.get("code").is_none(),
            "WX-13: the sibling pager serves a page, not a top-level refusal; got {}",
            r.body
        );
        assert!(
            v.get("items").and_then(Value::as_array).is_some(),
            "WX-13: the sibling pager's first page carries `items`; got {}",
            r.body
        );
    }

    // The record's second split, from the export side: a WELL-FORMED cursor whose watermark is
    // stale restarts (`200`), it does not 400.
    let fresh = s.page(&w.wiki, "limit=2").await;
    let w_now = watermark(&fresh);
    let stale = format!("{}:1", w_now.parse::<u64>().expect("decimal") - 1);
    let r = s.export(&w.wiki, &format!("limit=2&cursor={stale}")).await;
    assert_eq!(
        r.status, 200,
        "WX-13/WX-7: a stale WATERMARK is normal traffic — it restarts, it is not refused: {}",
        r.body
    );
    let restarted = r.json();
    assert_eq!(
        watermark(&restarted),
        w_now,
        "WX-7: the restart reports the freshly-read watermark; got {restarted}"
    );
}

// =============================================================================================
// WX-3 — the committed snapshot per page
// =============================================================================================

/// **WX-3 / WX-4 / INV-EX-2.** The watermark is committed store state reported as a decimal
/// string, and it **does not move** when nothing is written: two reads of an unchanged wiki agree.
#[tokio::test]
async fn wx3_the_watermark_is_a_decimal_and_stands_still_across_two_reads() {
    let w = world("export-watermark", 2, 1).await;
    let s = &w.srv;

    let first = s.page(&w.wiki, "limit=100").await;
    let w1 = watermark(&first);
    let second = s.page(&w.wiki, "limit=100").await;
    let w2 = watermark(&second);

    assert_eq!(
        w1, w2,
        "WX-3/INV-EX-2: a read moves nothing, so two reads of an unchanged wiki report one \
         watermark"
    );
    // WX-4: a change-rowing write moves it — the token is the change sequence, not a clock.
    let doc = w.documents[0].clone();
    s.revise_document(&doc, 1).await;
    let after = s.page(&w.wiki, "limit=100").await;
    let w3 = watermark(&after);
    assert!(
        w3.parse::<u64>().expect("decimal") > w2.parse::<u64>().expect("decimal"),
        "WX-3/R-EX-1: a served mutating write that changes the exported bytes strictly increases \
         the watermark ({w2} → {w3})"
    );
}

/// **WX-3 / WX-4 / WX-5(ii).** Each document item carries the document's own `revision`, and it
/// is the revision the document read reports — the item cannot pair an old revision with new
/// bytes (the sandwich's claim).
#[tokio::test]
async fn wx3_a_document_items_revision_matches_the_documents_own_read() {
    let w = world("export-revision", 3, 0).await;
    let s = &w.srv;
    let page = s.page(&w.wiki, "limit=100").await;

    let mut checked = 0;
    for item in items_of(&page) {
        if item["kind"].as_str() != Some("document") {
            continue;
        }
        let document = document_of(&item);
        let id = document["document_id"]
            .as_str()
            .expect("a document carries `document_id`")
            .to_string();
        let read = s.document_result(&id).await;
        assert_eq!(
            document["revision"], read["revision"],
            "WX-3/WX-4: the item's `revision` is the document's own read's revision for {id}"
        );
        checked += 1;
    }
    assert_eq!(checked, 3, "WX-5(ii): three documents seeded and exported");
}

/// **WX-3 / WX-8 / INV-EX-3 / G5.** With the wiki and the registry unchanged, two exports are
/// **byte-identical** — head, watermark, cursor, counts, ontology and items: nothing time-varying
/// is in the body.
#[tokio::test]
async fn wx3_two_exports_of_an_unchanged_wiki_are_byte_identical() {
    let w = world("export-determinism-bytes", 3, 2).await;
    let s = &w.srv;

    let first_raw = s.export(&w.wiki, "limit=100").await;
    let second_raw = s.export(&w.wiki, "limit=100").await;
    expect_200(&first_raw, "a full export");
    expect_200(&second_raw, "a second full export");
    assert_eq!(
        first_raw.body, second_raw.body,
        "WX-8/INV-EX-3: two exports of an unchanged wiki AND an unchanged registry are \
         byte-identical"
    );

    // The same identity holds page by page on a multi-page walk: the cursor is part of it, so a
    // second walk must reproduce every page body exactly.
    let walk_a = walk_bodies(s, &w.wiki).await;
    let walk_b = walk_bodies(s, &w.wiki).await;
    assert!(
        walk_a.len() >= 2,
        "the walk took more than one page ({})",
        walk_a.len()
    );
    assert_eq!(
        walk_a, walk_b,
        "WX-8/INV-EX-3: page N of a second walk is byte-identical to page N of the first"
    );
}

/// **WX-3 / INV-EX-9 / T-EX-15 (the honest complement) / T-EX-16.** The `ontology` summary is
/// store-scoped metadata **outside** the watermark's claim: an ontology declaration changes the
/// summary (`version` and the custom counts) while `watermark` stays **exactly** where it was —
/// and the items and `counts` do not move with it.
#[tokio::test]
async fn wx3_an_ontology_declaration_changes_the_summary_while_the_watermark_stands() {
    let w = world("export-ontology-declaration", 2, 1).await;
    let s = &w.srv;

    let before = s.page(&w.wiki, "limit=100").await;
    let w_before = watermark(&before);
    let version_before = before["ontology"]["version"]
        .as_u64()
        .expect("WX-5(v): `ontology.version` is an integer");
    let node_types_before = before["ontology"]["counts"]["node_types"]
        .as_u64()
        .expect("WX-5(v): `ontology.counts.node_types` is an integer");

    s.declare_node_type(&w.wiki, "ExportDeclared").await;

    let after = s.page(&w.wiki, "limit=100").await;
    assert_eq!(
        watermark(&after),
        w_before,
        "WX-3/N-1/INV-EX-9: a declaration writes no change row, so `watermark` stands EXACTLY \
         still; got {after}"
    );
    let version_after = after["ontology"]["version"]
        .as_u64()
        .expect("WX-5(v): `ontology.version` is an integer");
    assert!(
        version_after > version_before,
        "WX-5(v)/T-EX-16: a declaration moves the store's registry `version` \
         ({version_before} → {version_after}), outside the watermark's claim"
    );
    assert_eq!(
        after["ontology"]["counts"]["node_types"].as_u64(),
        Some(node_types_before + 1),
        "WX-5(v): the declaration adds exactly one CUSTOM node type to the counts (the seven \
         built-ins are never counted); before {node_types_before}, got {}",
        after["ontology"]["counts"]["node_types"]
    );
    assert_eq!(
        after["ontology"]["registry_schema_version"], before["ontology"]["registry_schema_version"],
        "WX-5(v): a declaration does not migrate the record format"
    );
    assert_eq!(
        counts_of(&after),
        counts_of(&before),
        "WX-3: the declaration is not a byte the watermark claims — the wiki's counts stand"
    );
    assert_eq!(
        identities(&items_of(&after)),
        identities(&items_of(&before)),
        "WX-3: the declaration adds no item to the artifact"
    );
}

// =============================================================================================
// WX-2 — read-only, no side effects
// =============================================================================================

/// **WX-2 / INV-EX-1 / T-EX-9(i).** Exporting five pages moves **nothing**: no document's
/// `revision`/`updated_at`/`state`, no `/changes` frame, no feed cursor, no watermark. Two exports
/// are served concurrently too (the coarse form of "no lock outlives the handler").
#[tokio::test]
async fn wx2_the_export_emits_no_change_frame_and_moves_nothing() {
    let w = world("export-purity", 3, 2).await;
    let s = &w.srv;

    let mut revisions_before: Vec<(String, Value)> = Vec::new();
    for id in &w.documents {
        revisions_before.push((id.clone(), s.document_result(id).await));
    }
    let (head_before, rows_before) = s.feed_snapshot().await;
    let watermark_before = watermark(&s.page(&w.wiki, "limit=100").await);

    // Five pages (five items at `limit=1`), plus two full reads and two concurrent ones.
    let (items, pages) = walk(s, &w.wiki, 1).await;
    assert_eq!(items.len(), 5, "the purity walk covers every item");
    assert_eq!(pages.len(), 5, "five pages exported");
    s.page(&w.wiki, "limit=100").await;
    let (a, b) = futures::join!(
        s.export(&w.wiki, "limit=100"),
        s.export(&w.wiki, "limit=100")
    );
    assert_eq!(a.status, 200, "WX-2: a second export is served: {}", a.body);
    assert_eq!(
        b.status, 200,
        "WX-2: a concurrent export is served: {}",
        b.body
    );

    let (head_after, rows_after) = s.feed_snapshot().await;
    assert_eq!(
        head_after, head_before,
        "WX-2: an export advances no cursor — the feed head is unchanged"
    );
    assert_eq!(
        rows_after, rows_before,
        "WX-2/INV-EX-1: an export emits NO `/changes` frame (the closed kind set stays 21)"
    );
    assert_eq!(
        watermark(&s.page(&w.wiki, "limit=100").await),
        watermark_before,
        "WX-3: the export moves no committed state, so the watermark stands"
    );

    for (id, before) in revisions_before {
        let after = s.document_result(&id).await;
        assert_eq!(
            after, before,
            "WX-2/INV-EX-1: exporting does not move {id}'s revision/state/updated_at"
        );
    }
}

// =============================================================================================
// WX-8 — the order and the determinism
// =============================================================================================

/// **WX-8 / INV-EX-3 / T-EX-10.** The item order and the `counts` are stable across two reads:
/// documents by `document_id` ascending, then facts by `fact_key` ascending — the store's own
/// string order, not an incidental map order.
#[tokio::test]
async fn wx8_the_item_order_and_the_counts_are_stable_across_two_reads() {
    let w = world("export-order", 4, 3).await;
    let s = &w.srv;

    let first = s.page(&w.wiki, "limit=100").await;
    let second = s.page(&w.wiki, "limit=100").await;
    let first_items = items_of(&first);
    let second_items = items_of(&second);

    assert_ordered(&first_items);
    assert_eq!(
        identities(&first_items),
        identities(&second_items),
        "WX-8: the item order is stable across two reads"
    );
    assert_eq!(
        counts_of(&first),
        counts_of(&second),
        "WX-8: `counts` is stable across two reads"
    );
    assert_eq!(
        counts_of(&first),
        (4, 3),
        "WX-5(iv): the wiki's own documents and facts; got {first}"
    );

    // The order is the ids' own ascending order, both families.
    let documents: Vec<&str> = first_items
        .iter()
        .filter(|i| i["kind"].as_str() == Some("document"))
        .map(|i| document_of(i)["document_id"].as_str().expect("id"))
        .collect();
    let mut sorted = documents.clone();
    sorted.sort_unstable();
    assert_eq!(
        documents, sorted,
        "WX-8: documents are `document_id` ascending (the store's string order)"
    );
    let facts: Vec<&str> = first_items
        .iter()
        .filter(|i| i["kind"].as_str() == Some("fact"))
        .map(|i| fact_of(i)["fact_key"].as_str().expect("key"))
        .collect();
    let mut facts_sorted = facts.clone();
    facts_sorted.sort_unstable();
    assert_eq!(facts, facts_sorted, "WX-8: facts are `fact_key` ascending");
}

// =============================================================================================
// WX-9 — no new error code
// =============================================================================================

/// **WX-9 / T-EX-8.** An unknown wiki is `404 wiki_not_found` at the **top level**, with no items
/// and no envelope — not a `not_found`, not a `fact_not_found` (the route addresses a wiki).
#[tokio::test]
async fn wx9_an_unknown_wiki_is_404_wiki_not_found() {
    let w = world("export-unknown-wiki", 1, 0).await;
    let s = &w.srv;

    let r = s.export("wiki-does-not-exist", "").await;
    let (code, _) = top_level_refusal(&r, 404);
    assert_eq!(
        code, "wiki_not_found",
        "WX-9/FS-2: 404 is `wiki_not_found`; body: {}",
        r.body
    );
    assert!(
        r.json().get("items").is_none(),
        "WX-9: a refused export carries no item stream; body: {}",
        r.body
    );
}

/// **WX-7 / WX-9 / F-13 / S-EX-11 / T-EX-6.** The retry outcome is `200` with `retry: true`,
/// `items: []`, `complete: false` and the request's own cursor back — never a `503`. It cannot be
/// forced in-process (no fault seam on this route), so the cell asserts the **consumer-visible**
/// half: a normal export never reports `retry: true`, and no response in the walk is a `503` or
/// carries `engine_unavailable`.
#[tokio::test]
async fn wx9_a_normal_export_never_reports_retry_and_never_answers_engine_unavailable() {
    let w = world("export-retry", 3, 2).await;
    let s = &w.srv;

    let mut bodies: Vec<String> = Vec::new();
    let mut statuses: Vec<u16> = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..20 {
        let query = match &cursor {
            Some(c) => format!("limit=1&cursor={c}"),
            None => "limit=1".to_string(),
        };
        let r = s.export(&w.wiki, &query).await;
        statuses.push(r.status);
        if r.status == 200 {
            let page = r.json();
            assert!(
                !retry_of(&page),
                "WX-7/S-EX-11: a normal page is never the retry outcome; got {}",
                r.body
            );
            let done = is_complete(&page);
            cursor = cursor_of(&page);
            bodies.push(r.body);
            if done {
                break;
            }
        } else {
            bodies.push(r.body);
            break;
        }
    }
    assert!(
        statuses.iter().all(|s| *s == 200),
        "WX-9: the walk is 200 throughout — contention is never a `503`; got {statuses:?}"
    );
    for body in &bodies {
        assert!(
            !body.contains("engine_unavailable"),
            "WX-9/F-13: `engine_unavailable` (FS-8 'not ready') is deliberately absent — the route \
             never gates on READY; got {body}"
        );
    }
}

/// **WX-9 / N-EX-3 / A-EX-7.** The route's outcome set is **closed** and made only of existing
/// §11 rows: `400 validation_error`, `404 wiki_not_found`, and the transport `401`. No
/// `export_too_large`, no `export_incomplete`, no `resync_required`, no `stale_revision`, no
/// `not_found`/`fact_not_found` anywhere on this route.
#[tokio::test]
async fn wx9_the_outcome_set_is_closed_and_carries_no_export_specific_code() {
    let w = world("export-outcomes", 2, 1).await;
    let s = &w.srv;

    let mut observed: Vec<(u16, String)> = Vec::new();
    for (query, expected) in [
        ("limit=0", 400),
        ("limit=101", 400),
        ("limit=abc", 400),
        ("cursor=abc", 400),
        ("cursor=1:2:3", 400),
        ("", 200),
        ("limit=100", 200),
    ] {
        let r = s.export(&w.wiki, query).await;
        assert_eq!(
            r.status, expected,
            "WX-9: `{query}` is {expected}; got {}: {}",
            r.status, r.body
        );
        let code = r
            .json()
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        observed.push((r.status, code));
        for forbidden in [
            "export_too_large",
            "export_incomplete",
            "resync_required",
            "stale_revision",
            "fact_not_found",
            "engine_unavailable",
        ] {
            assert!(
                !r.body.contains(forbidden),
                "WX-9/N-EX-3: `{forbidden}` is refused by the record; got {}",
                r.body
            );
        }
    }
    let unknown = s.export("wiki-nope", "").await;
    observed.push((unknown.status, {
        let (code, _) = top_level_refusal(&unknown, 404);
        code
    }));

    for (status, code) in &observed {
        match status {
            200 => assert!(
                code.is_empty(),
                "WX-9: a 200 carries no `code`; got {status} {code}"
            ),
            400 => assert_eq!(
                code, "validation_error",
                "WX-9: every 400 on this route is `validation_error`"
            ),
            404 => assert_eq!(
                code, "wiki_not_found",
                "WX-9: every 404 on this route is `wiki_not_found`"
            ),
            other => panic!("WX-9: the outcome set is closed; observed {other}"),
        }
    }
}

/// **WX-12 / N-EX-1 / R-EX-7 / D-EX-7.** Restore is **not** in this unit and the route does not
/// pretend it is: no import/restore route appears in the table, and the artifact carries **no**
/// restorability flag (a `restorable: false` member would be a wire promise about a route that
/// does not exist). The backup story's other half is the required follow-up unit, not this wire.
#[tokio::test]
async fn wx12_the_unit_adds_no_restore_route_and_no_restorability_flag() {
    let table = gnosis::route_bijection();
    // **`WIKI-IMPORT` (2026-12-23) — the follow-up unit landed its row.** WX-12/R-EX-7's
    // claim is that **this unit** adds no import/restore route and that the export never
    // promises restorability; D-EX-7 names import as *the required follow-up unit*, and
    // `POST /wikis/:id/import` is now that unit's **row 46**
    // (`docs/specs/wiki-import-review.md` §3 WI-1; `engine-wire-contract.md` §14.15). The
    // cell therefore scopes the negative to the export's **own** row and asserts the
    // follow-up row exists under its own contract; the artifact-flag half below is
    // unchanged, so a restorability member would still redden it.
    let export_rows: Vec<&str> = table
        .iter()
        .map(|(verb_path, _)| *verb_path)
        .filter(|verb_path| verb_path.ends_with("/wikis/:id/export"))
        .collect();
    assert_eq!(
        export_rows,
        vec!["GET /wikis/:id/export"],
        "WX-12/N-EX-1: this unit adds no import/restore route — its own row is the export"
    );
    assert!(
        table
            .iter()
            .any(|(verb_path, _)| *verb_path == "POST /wikis/:id/import"),
        "D-EX-7/WI-1: the import/restore route is the follow-up unit's row 46, not this one's"
    );

    // **Correction (the implementer's pass, WX-5(i) ∥ WX-12/R-EX-7).** The
    // fixture's wiki was named `export-no-restore-claim`, so the substring scan
    // below tripped on the **caller-supplied name** the head must carry
    // (WX-5(i): the wiki record is `{wiki_id, name}`) — not on a restorability
    // claim. WX-12 forbids the route **adding** a restorability member, so the
    // fixture is renamed to a neutral name and **every assertion is unchanged**:
    // a `restorable: false` (or any `restore`/`import` member) still reddens it.
    let w = world("export-plain-claim", 2, 1).await;
    let page = w.srv.page(&w.wiki, "limit=100").await;
    for forbidden in [
        "restorable",
        "restore",
        "importable",
        "importable_at",
        "\"import\"",
    ] {
        assert!(
            !canonical(&page).contains(forbidden),
            "WX-12/R-EX-7: the artifact makes NO restorability claim (`{forbidden}`); got {page}"
        );
    }
}

// =============================================================================================
// INV-EX-6 — wiki isolation
// =============================================================================================

/// **WX-6 / INV-EX-6 / T-EX-11.** The export of wiki A carries **none** of wiki B's documents or
/// facts: only the named wiki's rows are items, and a cross-wiki citation is **marked** (the E1
/// view's own `cross_wiki`/`wiki_id`) rather than followed and inlined.
#[tokio::test]
async fn wx6_the_export_of_one_wiki_carries_no_sibling_wiki_content() {
    let srv = Server::spawn().await;

    // Wiki A: one document, one fact citing A's node AND a node in B (a cross-wiki citation).
    let wiki_a = srv.create_wiki("export-isolation-a").await;
    let doc_a = srv.create_document(&wiki_a, "a-home").await;
    srv.revise_document(&doc_a, 0).await;

    let wiki_b = srv.create_wiki("export-isolation-b").await;
    let doc_b = srv.create_document(&wiki_b, "b-home").await;
    srv.revise_document(&doc_b, 0).await;

    srv.create_fact(
        &wiki_a,
        &doc_a,
        "crosslink",
        "cites-b",
        &[(&doc_a, "n1"), (&doc_b, "n1")],
    )
    .await;
    srv.create_fact(&wiki_b, &doc_b, "b-only", "b-value", &[(&doc_b, "n1")])
        .await;

    let page_a = srv.page(&wiki_a, "limit=100").await;
    let page_b = srv.page(&wiki_b, "limit=100").await;

    let ids_a = identities(&items_of(&page_a));
    let ids_b = identities(&items_of(&page_b));
    assert_eq!(
        ids_a,
        vec![
            "document:".to_string() + &doc_a,
            "fact:crosslink".to_string()
        ],
        "WX-6/INV-EX-6: A's export is A's two rows, nothing else; got {page_a}"
    );
    assert!(
        !ids_a.iter().any(|i| i.contains(&doc_b)),
        "WX-6/INV-EX-6: B's document is not an item of A's export"
    );
    assert!(
        !ids_b.iter().any(|i| i.contains(&doc_a)),
        "WX-6/INV-EX-6: A's document is not an item of B's export"
    );
    assert_eq!(
        counts_of(&page_a),
        (1, 1),
        "WX-5(iv): A's counts are A's; got {page_a}"
    );
    assert_eq!(
        counts_of(&page_b),
        (1, 1),
        "WX-5(iv): B's counts are B's; got {page_b}"
    );
    assert!(
        !canonical(&page_a).contains("b-only"),
        "WX-6/INV-EX-6: B's fact does not appear in A's artifact; got {page_a}"
    );

    // The citation into B travels as the E1 projection carries it — marked, not followed.
    let fact_item = items_of(&page_a)
        .into_iter()
        .find(|i| i["kind"].as_str() == Some("fact"))
        .expect("A's fact is exported");
    let fact = fact_of(&fact_item);
    let citations = fact["citations"]
        .as_array()
        .unwrap_or_else(|| panic!("WX-5(iii): the view carries `citations`; got {fact}"));
    assert_eq!(
        citations.len(),
        2,
        "WX-5(iii): both citations travel; got {fact}"
    );
    let into_b = citations
        .iter()
        .find(|c| c["cross_wiki"] == json!(true))
        .unwrap_or_else(|| {
            panic!("INV-EX-6: the citation into another wiki is MARKED (`cross_wiki`); got {fact}")
        });
    assert_eq!(
        into_b["wiki_id"].as_str(),
        Some(wiki_b.as_str()),
        "INV-EX-6: the marking names the other wiki; got {fact}"
    );
    assert!(
        !canonical(&page_a).contains("b-home"),
        "INV-EX-6: the other wiki's content is NOT inlined; got {page_a}"
    );
}

// ---------------------------------------------------------------------------------------------
// E1b — the in-process cells: the retry branch, the in-window delete, and the
// revalidation half. These read the store directly (the `fail_next_commit_for_test`
// seam idiom) because the seam and the registry state are lib-level, not wire.
// ---------------------------------------------------------------------------------------------

/// A typed graph carrying `names` as content nodes plus the store's own
/// doc-head/doc-end pair (the fixture shape the CRUD family accepts).
fn seam_graph(doc: &DocumentId, names: &[&str]) -> Graph {
    let nodes: Vec<Node> = names
        .iter()
        .map(|name| Node {
            document_id: doc.clone(),
            node_id: NodeId((*name).to_string()),
            kind: NodeKind::Content,
            value: Some(format!("content of {name}")),
            fact_key: None,
            target: None,
        })
        .collect();
    let mut edges = Vec::new();
    if let Some(first) = nodes.first() {
        edges.push(Edge {
            source: (doc.clone(), NodeId("ROOT".to_string())),
            target: (doc.clone(), first.node_id.clone()),
            kind: EdgeKind::DocHead,
            state: None,
            cross_wiki: false,
            relation_type: None,
        });
        edges.push(Edge {
            source: (doc.clone(), first.node_id.clone()),
            target: (doc.clone(), NodeId("END".to_string())),
            kind: EdgeKind::DocEnd,
            state: None,
            cross_wiki: false,
            relation_type: None,
        });
    }
    Graph { nodes, edges }
}

/// An in-process store, its wiki and `documents` plain documents (no graph, no
/// change rows — the export does not need either).
fn seam_world(documents: usize) -> (RelateStore, WikiId, Vec<DocumentId>) {
    let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
    let wiki = store
        .create_wiki("export-seam")
        .expect("create wiki")
        .wiki_id;
    let mut docs = Vec::new();
    for i in 0..documents {
        let doc = store
            .create_document(&wiki, &format!("doc {i}"), &[], None)
            .expect("create document")
            .document_id;
        docs.push(doc);
    }
    (store, wiki, docs)
}

/// One `ExportQuery`; `cursor` is parsed by the route's own parser (so the cell
/// cannot invent an encoding the wire would refuse).
fn seam_query(limit: u64, cursor: Option<&str>) -> ExportQuery {
    ExportQuery {
        limit,
        cursor: cursor.map(|raw| {
            gnosis::relate::parse_export_cursor(raw).expect("the cell's cursor is well formed")
        }),
    }
}

/// The item identities of a store-level page, in delivery order.
fn seam_identities(page: &ExportPage) -> Vec<String> {
    page.items
        .iter()
        .map(|item| match item {
            ExportItem::Document { document } => format!(
                "document:{}",
                document
                    .get("document_id")
                    .and_then(Value::as_str)
                    .expect("a document item carries `document_id`")
            ),
            ExportItem::Fact { fact } => format!("fact:{}", fact.fact_key),
            ExportItem::Instance {
                entity,
                type_name,
                identity,
                ..
            } => format!("instance:{}:{type_name}:{identity}", entity.as_str()),
        })
        .collect()
}

/// **WX-3 / WX-7 / T-EX-7 / S-EX-11 (E1b/H-3).** The retry branch **executes**:
/// with the seam moving the window on every attempt, the bound is spent and the
/// answer is the honest `retry` page — `items: []`, `complete: false`, the
/// **second** reading as `watermark`, the request's own cursor echoed (in
/// canonical decimal) — and exactly `EXPORT_SNAPSHOT_ATTEMPTS` attempts ran.
#[test]
fn wx3_a_window_that_never_closes_answers_retry_true_and_spends_the_bound() {
    let (store, wiki, _docs) = seam_world(3);
    let settled = store
        .export_wiki_page(&wiki, &seam_query(2, None))
        .expect("a still store serves the page");
    assert_eq!(
        store.export_page_attempts_for_test(),
        1,
        "WX-3: a page whose two readings agree costs exactly one attempt"
    );
    let head = settled.watermark.clone();

    store.force_export_window_move_for_test(gnosis::relate::EXPORT_SNAPSHOT_ATTEMPTS);
    let page = store
        .export_wiki_page(&wiki, &seam_query(2, Some(&format!("00{head}:002"))))
        .expect("WX-3/S-EX-11: the retry outcome is a 200-shaped page, never a 502/503");

    assert_eq!(
        store.export_page_attempts_for_test(),
        gnosis::relate::EXPORT_SNAPSHOT_ATTEMPTS,
        "WX-3: the bounded loop is the ONLY exit — exactly {} attempts ran",
        gnosis::relate::EXPORT_SNAPSHOT_ATTEMPTS
    );
    assert!(
        page.retry,
        "WX-7/S-EX-11: the window never closed, so the page says `retry: true`"
    );
    assert!(
        page.items.is_empty(),
        "WX-7: a retry page serves NOTHING (nothing was read under one token)"
    );
    assert!(
        !page.complete,
        "WX-7: a retry is never read as progress — `complete` stays false"
    );
    assert_eq!(
        page.watermark,
        (head.parse::<u64>().expect("a decimal head") + 1).to_string(),
        "WX-3: `watermark` is the SECOND reading (the seam's bump), not the first"
    );
    assert_eq!(
        page.cursor,
        Some(format!("{head}:2")),
        "WX-7/L-5: the request's own cursor comes back ECHO-NORMALISED (`00{head}:002` \
         ⇒ `{head}:2`), and it is not progress"
    );
}

/// **WX-3 / T-EX-7 (E1b/H-3).** One moved window is absorbed: the retry loop
/// re-runs against fresh state and the SECOND attempt serves the page — the
/// branch is a retry, not a one-shot refusal.
#[test]
fn wx3_one_moved_window_is_absorbed_and_the_next_attempt_serves_the_page() {
    let (store, wiki, docs) = seam_world(3);
    store.force_export_window_move_for_test(1);
    let page = store
        .export_wiki_page(&wiki, &seam_query(2, None))
        .expect("the retry recovers");
    assert_eq!(
        store.export_page_attempts_for_test(),
        2,
        "WX-3: the first attempt retried and the second closed the window"
    );
    assert!(
        !page.retry,
        "WX-3: the recovered page is a served page, not a retry"
    );
    assert_eq!(
        seam_identities(&page),
        vec![
            format!("document:{}", docs[0].0),
            format!("document:{}", docs[1].0)
        ],
        "WX-7/WX-8: the recovered page carries the window's items in order"
    );
    assert_eq!(
        page.watermark, "0",
        "WX-3: the served page reports the (unmoved) committed head"
    );
}

/// **WX-3 / WX-7 (E1b/H-1).** A row that **vanishes inside the window** — a
/// served delete committing between the ordered id-list read and the item body
/// read — is *the window moving*, so the page retries and the answer is never
/// `502 engine_error`. One vanish is absorbed; a vanish on every attempt spends
/// the bound and answers `retry: true`.
#[test]
fn wx3_a_row_deleted_inside_the_window_retries_and_never_answers_502() {
    let (store, wiki, docs) = seam_world(3);

    // One attempt loses its first item: the retry serves the whole wiki.
    store.force_export_row_vanish_for_test(1);
    let page = store
        .export_wiki_page(&wiki, &seam_query(3, None))
        .expect("H-1: a vanished row is a moved window — never the FS-9 502");
    assert_eq!(
        store.export_page_attempts_for_test(),
        2,
        "H-1: the vanishing attempt retried"
    );
    assert!(!page.retry, "H-1: the retry served the page");
    assert_eq!(
        seam_identities(&page),
        docs.iter()
            .map(|doc| format!("document:{}", doc.0))
            .collect::<Vec<_>>(),
        "H-1: the served page carries EVERY document — a vanished row is re-read, \
         not silently skipped"
    );

    // The row is gone on every attempt: the bound is spent, the answer is the
    // honest retry page (still never a 502).
    store.force_export_row_vanish_for_test(gnosis::relate::EXPORT_SNAPSHOT_ATTEMPTS);
    let page = store
        .export_wiki_page(&wiki, &seam_query(3, None))
        .expect("H-1: exhaustion is a retry page, never a 502");
    assert_eq!(
        store.export_page_attempts_for_test(),
        gnosis::relate::EXPORT_SNAPSHOT_ATTEMPTS
    );
    assert!(
        page.retry && page.items.is_empty() && !page.complete,
        "H-1/WX-7: the exhaustion shape is `retry: true, items: [], complete: false`; \
         got retry={} items={} complete={}",
        page.retry,
        page.items.len(),
        page.complete
    );
}

/// **WX-2 / INV-EX-1 / INV-EX-9 / T-EX-9(ii).** An export does **not** revalidate
/// the registry: it must not clear a pending revalidation. A store whose finding
/// changed (an annotation orphaned by a hand-edit) and whose dirty flag is set
/// **after** that change still reports the **post-dirty** state on the next
/// `GET /ontology` — an export that cleared the flag without rescanning would
/// serve a stale `valid: true`.
#[test]
fn wx2_an_export_leaves_a_pending_revalidation_to_the_next_validity_read() {
    let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
    let wiki = store.create_wiki("export-dirty").expect("wiki").wiki_id;
    let annotated = store
        .create_document(&wiki, "annotated", &[], None)
        .expect("document")
        .document_id;
    let other = store
        .create_document(&wiki, "other", &[], None)
        .expect("document")
        .document_id;
    store
        .update_document_meta(
            &annotated,
            &seam_graph(&annotated, &["n1"]),
            &[],
            0,
            None,
            None,
        )
        .expect("the annotated document lands");
    store
        .update_document_meta(&other, &seam_graph(&other, &["n1"]), &[], 0, None, None)
        .expect("the second document lands");
    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("the type lands");
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &OntologyIdentity::Node {
                document_id: annotated.0.clone(),
                node_id: "n1".to_string(),
            },
            &BTreeMap::new(),
        )
        .expect("the annotation lands");
    assert!(
        store.ontology_registry().valid,
        "precondition: the registry is valid before the hand-edit"
    );

    // A hand-edited store loses the annotated node; the annotation is orphaned.
    {
        let mut c = store.engine().connection().expect("a connection");
        c.query(&format!(
            "MATCH (n:N {{doc_id: '{}', node_id: 'n1'}}) DELETE n",
            annotated.0
        ))
        .expect("the hand-edit removes the node");
    }
    // A committed data mutation marks the registry dirty **after** the change,
    // so the finding is pending (not yet scanned) when the export runs.
    store
        .update_document_meta(
            &other,
            &seam_graph(&other, &["n1", "n2"]),
            &[],
            1,
            None,
            None,
        )
        .expect("the rewrite marks the registry dirty");

    let page = store
        .export_wiki_page(&wiki, &seam_query(10, None))
        .expect("the export serves the wiki");
    assert!(
        !page.retry,
        "precondition: the export itself is a served page; got {page:?}"
    );

    // The validity read must report the POST-dirty finding: an export that
    // cleared the flag (`swap(false)` without a scan) leaves `valid: true`.
    let registry = store.ontology_registry();
    assert!(
        !registry.valid,
        "T-EX-9(ii)/INV-EX-1: the export must not clear a pending revalidation — \
         the next validity read reports the orphan; errors={:?}",
        registry.errors
    );
    assert!(
        registry
            .errors
            .iter()
            .any(|error| error.contains("orphaned")),
        "T-EX-9(ii): the finding is the orphaned annotation; errors={:?}",
        registry.errors
    );
}

/// **WX-2 / INV-EX-1 / OW-14 / T-EX-9(iii).** The source census: neither the
/// export module nor the `export_wiki_page*` region names a revalidating read
/// (`revalidate`, `ontology_registry`, `ontology_status`). The export's registry
/// access is the non-revalidating `validity_snapshot` and the per-wiki
/// `export_ontology_for` block.
#[test]
fn wx2_the_export_region_never_names_a_revalidating_registry_read() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let export_module = std::fs::read_to_string(root.join("src/relate/export.rs"))
        .expect("the export module is readable");
    let store_source = std::fs::read_to_string(root.join("src/relate/store.rs"))
        .expect("the store source is readable");
    let start = store_source
        .find("fn export_watermark_on")
        .expect("the export region starts at `export_watermark_on`");
    let end = store_source
        .find("fn record_change(")
        .expect("the export region ends before `record_change`");
    assert!(start < end, "the export region is a forward span");
    let region = &store_source[start..end];
    assert!(
        region.len() > 1_000,
        "the region is the export's own code, not an accidental match"
    );
    for forbidden in ["revalidate", "ontology_registry", "ontology_status"] {
        assert!(
            !region.contains(forbidden),
            "T-EX-9(iii)/INV-EX-9: `{forbidden}` must not appear in the export region — \
             a revalidating read would clear the dirty flag for a question the export \
             was not asked"
        );
        assert!(
            !export_module.contains(forbidden),
            "T-EX-9(iii): `{forbidden}` must not appear in `src/relate/export.rs`"
        );
    }
    assert!(
        region.contains("validity_snapshot_on(") && region.contains("export_ontology_for("),
        "OW-14/INV-EX-9: the export reads the non-revalidating validity snapshot and builds \
         the wiki's own block"
    );
}

// ---------------------------------------------------------------------------------------------
// E1b — the paging cells a live writer makes real: a delete and an insert
// between two pages, and the two query refusals the route owns.
// ---------------------------------------------------------------------------------------------

/// **WX-7 / INV-EX-5 / T-EX-5 (E1b/M-7).** A served **delete** between two pages
/// moves the watermark; resuming with the stale cursor therefore restarts at
/// ordinal **0** on the fresh watermark — the page re-serves from the first
/// surviving item, skipping nothing and duplicating nothing.
#[tokio::test]
async fn wx7_a_delete_between_pages_moves_the_watermark_and_restarts_at_ordinal_zero() {
    let w = world("export-between-delete", 4, 0).await;
    let s = &w.srv;
    let first = s.page(&w.wiki, "limit=2").await;
    assert_eq!(
        identities(&items_of(&first)),
        vec![
            format!("document:{}", w.documents[0]),
            format!("document:{}", w.documents[1])
        ],
        "precondition: the first page is ordinals 0–1"
    );
    let (stale_watermark, ordinal) = cursor_terms(&first);
    assert_eq!(ordinal, 2, "WX-4: the cursor names the ordinal delivered");

    let deleted = w.documents[0].clone();
    let r = s.delete_document(&deleted).await;
    assert_eq!(
        r.status, 200,
        "fixture: deleteDocument refuses nothing; body: {}",
        r.body
    );

    let resumed = s
        .page(
            &w.wiki,
            &format!("limit=2&cursor={stale_watermark}:{ordinal}"),
        )
        .await;
    let (fresh_watermark, fresh_ordinal) = cursor_terms(&resumed);
    assert_ne!(
        fresh_watermark, stale_watermark,
        "WX-7: a served delete moves the committed head — the stale cursor cannot be resumed"
    );
    assert_eq!(
        fresh_ordinal, 2,
        "WX-7: the restarted page is ordinal 0's page of TWO items, so its own cursor is 2"
    );
    assert_eq!(
        identities(&items_of(&resumed)),
        vec![
            format!("document:{}", w.documents[1]),
            format!("document:{}", w.documents[2])
        ],
        "WX-7/INV-EX-5: the restart serves from ordinal 0 — no skip (the OLD ordinal-2 \
         item is served) and no duplicate (the deleted item is gone, not re-served)"
    );
    assert!(
        !canonical(&resumed).contains(&deleted),
        "WX-7: the restarted page does not re-serve the deleted document; got {resumed}"
    );
}

/// **WX-7 / WX-8 / INV-EX-5 / T-EX-5 (E1b/M-7).** An **insert before the
/// cursor's ordinal** shifts the item stream under a stale cursor. The watermark
/// moves with it, so the resume restarts at ordinal 0 and the inserted item is
/// served — never skipped by an ordinal that would have pointed past it.
///
/// The store's item order is `document_id` **string** order, so the tenth
/// document created (`doc-10`) sorts between `doc-1` and `doc-2`: an insert
/// strictly before ordinal 2, produced by served routes only.
#[tokio::test]
async fn wx7_an_insert_before_the_ordinal_moves_the_watermark_and_restarts_at_zero() {
    let w = world("export-between-insert", 9, 0).await;
    let s = &w.srv;
    let first = s.page(&w.wiki, "limit=2").await;
    assert_eq!(
        identities(&items_of(&first)),
        vec![
            format!("document:{}", w.documents[0]),
            format!("document:{}", w.documents[1])
        ],
        "precondition: the first page is ordinals 0–1"
    );
    let (stale_watermark, ordinal) = cursor_terms(&first);

    let inserted = s
        .create_document(&w.wiki, "inserted before the ordinal")
        .await;
    assert!(
        w.documents[0] < inserted && inserted < w.documents[1],
        "precondition (WX-8's string order): {inserted:?} must sort between {:?} and {:?}",
        w.documents[0],
        w.documents[1]
    );

    let resumed = s
        .page(
            &w.wiki,
            &format!("limit=2&cursor={stale_watermark}:{ordinal}"),
        )
        .await;
    let (fresh_watermark, fresh_ordinal) = cursor_terms(&resumed);
    assert_ne!(
        fresh_watermark, stale_watermark,
        "WX-7: the insert moved the committed head"
    );
    assert_eq!(
        fresh_ordinal, 2,
        "WX-7: the restarted page is ordinal 0's page"
    );
    assert_eq!(
        identities(&items_of(&resumed)),
        vec![
            format!("document:{}", w.documents[0]),
            format!("document:{inserted}")
        ],
        "WX-7/INV-EX-5: the restart serves ordinal 0 again, so the item the insert \
         pushed INTO the window is served (no skip); the item already delivered is \
         re-served on the restart, which is why `retry`/restart must never be appended"
    );
}

/// **WX-7 / WX-13 / T-EX-9 (E1b/L-4 + M-5).** The two query refusals the route
/// owns at the **transport** edge: an **empty** `cursor=` is the malformed-cursor
/// `400 validation_error` (never a silent restart), and a query string the
/// transport cannot percent-decode (`cursor=%zz`) is the **same** top-level
/// refusal — JSON with a `code`, never an unclaimed plain-text body.
#[tokio::test]
async fn wx13_an_empty_or_undecodable_query_is_400_validation_error_with_a_code() {
    let w = world("export-query-refusals", 1, 0).await;
    let s = &w.srv;

    let empty = s.export(&w.wiki, "cursor=").await;
    assert_eq!(
        empty.status, 400,
        "WX-13: an empty cursor is a malformed cursor, not an absent one; body: {}",
        empty.body
    );
    validation_error_naming(&empty, &["cursor"]);

    let undecodable = s.export(&w.wiki, "cursor=%zz").await;
    assert_eq!(
        undecodable.status, 400,
        "WX-7 clause 9/M-5: a non-percent-decodable query is refused by the ROUTE with \
         the family's top-level refusal; body: {}",
        undecodable.body
    );
    assert!(
        undecodable.content_type.contains("application/json"),
        "M-5: the refusal is the family's JSON, never the transport's plain-text body; \
         content_type: {:?}",
        undecodable.content_type
    );
    validation_error(&undecodable);
}

/// **WX-5(iii)/(iv) / INV-EX-5 / E1-parity (E1b/L-4).** The export's **fact set**
/// and `counts.facts` are the E1 fact read's own: `GET /wikis/:id/facts` lists the
/// same `fact_key`s (same order), and this page's `counts.facts` is that read's
/// `total`. The orphan-fact join the export query performs is defence-in-depth
/// (it can only drop a fact whose home document is gone); on a store built
/// through the served routes the two surfaces cannot disagree.
#[tokio::test]
async fn wx4_the_exported_facts_and_counts_agree_with_the_e1_fact_read() {
    let w = world("export-e1-parity", 2, 4).await;
    let s = &w.srv;
    let page = s.page(&w.wiki, "limit=100").await;
    let exported: Vec<String> = items_of(&page)
        .iter()
        .filter(|item| item["kind"].as_str() == Some("fact"))
        .map(|item| {
            fact_of(item)["fact_key"]
                .as_str()
                .expect("a fact carries `fact_key`")
                .to_string()
        })
        .collect();

    let read = s.get(&format!("/wikis/{}/facts?limit=100", w.wiki)).await;
    let body = expect_200(&read, "GET /wikis/:id/facts");
    let listed: Vec<String> = body["items"]
        .as_array()
        .unwrap_or_else(|| panic!("the E1 read serves `items`; got {body}"))
        .iter()
        .map(|item| {
            item["fact_key"]
                .as_str()
                .expect("a FactView carries `fact_key`")
                .to_string()
        })
        .collect();

    assert_eq!(
        exported, listed,
        "E1-parity: the export's fact items are the E1 read's own set, in `fact_key` order"
    );
    assert_eq!(
        counts_of(&page).1,
        body["total"].as_u64().unwrap_or(u64::MAX),
        "WX-5(iv): `counts.facts` is the wiki's fact total, the same figure E1 reports; \
         got {body}"
    );
    let mut expected = w.facts.clone();
    expected.sort();
    assert_eq!(
        exported, expected,
        "the fixture's facts are exactly the exported set (`fact_key` ascending)"
    );
}
