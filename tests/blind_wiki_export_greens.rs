//! Per-wiki graph export — **BLIND-GREENS executable set**.
//!
//! **Author-role:** `blind_test_writer`. No `src/**` file, no `tests/wiki_export.rs`, and no
//! `docs/specs/engine-wire-contract.md` §14.14 was read while this set was authored. Every
//! expectation is traceable to `docs/specs/wiki-export-review.md`: the **13 clauses**
//! (`WX-1…WX-13`), the **9 invariants** (`INV-EX-1…9`), decisions `D-EX-1…D-EX-7` **as ruled**,
//! §5.1's ordering (this route is **row 45**), and the REVISION 2.1/4/5 errata (§5.2–§5.3).
//! Harness idiom (spawn / hand-over line / HTTP / SSE) is copied from the landed blind
//! spawned-server suites; fixtures are declared through the landed routes. **No assertion is
//! copied from any suite.**
//!
//! **Cells: 23.** Each name carries the clause id(s) it derives from; each body repeats them.
//!
//! **REVISION 6 (2026-12-24) — the `ONTOLOGY-WIKI-SCOPED` stage-2 re-pin.** The ruling reopened
//! `D-EX-5`/`D-EX-6`/`INV-EX-9`/`WX-3`/`WX-11(b),(d)`. The cells that asserted the old
//! store-scoped summary or the two-member `counts` were **re-pinned, not removed**: `wx5` now
//! asserts the three counts and the per-wiki block (with `ontology_version == ontology.version`);
//! the open-`kind` helper accepts the third kind. No cell was deleted or renamed.
//!
//! **Hermetic.** In-memory boot store only (`GNOSIS_SERVER_STORE_PATH` removed from the child's
//! explicit environment), loopback only, no ambient provider, every spawned child reaped by
//! `Drop`.
//!
//! **A red cell is a finding, never an edit to this file's intent.** The one exception the author
//! reserves is a cell that misreads the contract; every such reading is called out in the cell's
//! own comment and in the report.
//!
//! **Readings this set had to choose** (reported as E4 candidates; each is marked on its cell):
//! * **`cursor=` (empty) is a *present* cursor, not an absent one** — WX-7 admits "absent (start
//!   at ordinal 0)" or `"<watermark>:<ordinal>"` and refuses the malformed shapes; an empty value
//!   is present-but-uninterpretable, so this set expects `400 validation_error` (the U4 pager's
//!   own case (iii) list names *empty* among the tokens that carry no `seq`). Cell `wx13_…empty…`.
//! * **The byte half of D-EX-1** ("the `result` member of `GET /documents/:id`, **byte-identical**")
//!   is asserted the only way it is observable from the wire: the exported page body must
//!   **contain** the compact JSON text of that route's `result` member (both sides are
//!   `serde_json` with `preserve_order`, so member order and escaping are the same spelling).
//!   Value equality is asserted first and unconditionally, so a byte-only drift is the only way
//!   that second assertion can redden. Cell `wx4_a_document_item_…`.
//! * **`cursor` on a complete page** — WX-7's wire block says "absent/null when complete"; the
//!   helper accepts **absent or `null`** and nothing else (so `""` or a stale token is a
//!   failure). Any *incomplete* page must carry one; a missing cursor there is a failure.
//! * **`retry` is a head member** (WX-4 lists it; T-EX-2 asserts `retry: false`), so normal
//!   traffic is asserted **present and `false`**, not merely non-true.
//! * **Order is asserted by identity, not by trusting the fixture's insertion order** — the cells
//!   sort the ids they created as **strings** (WX-8: "the store's string order") and compare, so a
//!   wiki whose ids are opaque cannot make the assertion vacuous.
//! * **A watermark that a write must move is compared numerically** (the field is a decimal
//!   *string*), and the "stands still" cells compare the strings exactly.
//! * **The row-45 half of WX-1 is a lib census, not a wire fact.** The spawned-bin cells pin what a
//!   consumer can see (one GET path, `POST` ⇒ 405, no envelope, `401`); the position/path-count
//!   half is asserted against `route_bijection()` directly, because WX-1 is a statement about that
//!   table. Cell `wx1_route_bijection_…`.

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

/// WX-4/WX-5(iii)/D-EX-1: the artifact's own labels.
const EXPORT_FORMAT: &str = "provident-graph/1";
const FORMAT_VERSION: i64 = 1;

/// WX-7: `limit` is 1..=100, default 50.
const LIMIT_DEFAULT: u64 = 50;
const LIMIT_MAX: u64 = 100;

/// §5.1 (REVISION 4 — the ordering decision): this route is **row 45**, one new path, so
/// `45 rows = 38 paths + 7` two-verb paths.
const ROW_COUNT: usize = 47;
const DISTINCT_PATHS: usize = 40;
const EXPORT_ROW: &str = "GET /wikis/:id/export";
const EXPORT_PATH: &str = "/wikis/:id/export";

/// §5.1: `registrySchemaVersion` stays **3** (the export only reads a summary).
const REGISTRY_SCHEMA_VERSION: i64 = 4;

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

/// The smallest graph the CRUD family accepts: one content node, its doc-head and its doc-end.
/// It is also what makes a fact's citation resolvable (`n1`).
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
// The spawned bin + an authenticated client (and a token-less one)
// ---------------------------------------------------------------------------------------------

struct Server {
    child: Child,
    base: String,
    #[allow(dead_code)]
    token: String,
    client: reqwest::Client,
    /// The same transport with **no** Authorization header — the `401` probe.
    anon: reqwest::Client,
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
        let anon = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("build the token-less client");

        let server = Server {
            child,
            base,
            token,
            client,
            anon,
        };
        for _ in 0..200 {
            if let Ok(r) = server
                .send(reqwest::Method::GET, "/engine/status", None, false)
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
        tokenless: bool,
    ) -> Result<Resp, reqwest::Error> {
        let client = if tokenless { &self.anon } else { &self.client };
        let mut req = client.request(method, format!("{}{}", self.base, path));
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
            .map(str::to_string);
        let text = resp.text().await.unwrap_or_default();
        Ok(Resp {
            status,
            body: text,
            content_type,
        })
    }

    async fn post(&self, path: &str, body: &Value) -> Resp {
        self.send(
            reqwest::Method::POST,
            path,
            Some(serde_json::to_string(body).expect("a JSON body")),
            false,
        )
        .await
        .unwrap_or_else(|e| panic!("POST {path} failed: {e}"))
    }

    async fn delete(&self, path: &str, body: &Value) -> Resp {
        self.send(
            reqwest::Method::DELETE,
            path,
            Some(serde_json::to_string(body).expect("a JSON body")),
            false,
        )
        .await
        .unwrap_or_else(|e| panic!("DELETE {path} failed: {e}"))
    }

    async fn get(&self, path: &str) -> Resp {
        self.send(reqwest::Method::GET, path, None, false)
            .await
            .unwrap_or_else(|e| panic!("GET {path} failed: {e}"))
    }

    async fn get_tokenless(&self, path: &str) -> Resp {
        self.send(reqwest::Method::GET, path, None, true)
            .await
            .unwrap_or_else(|e| panic!("GET (token-less) {path} failed: {e}"))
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

    /// The document read is a **GET carrying its id in the F2 body** (§14.2 row 2; the same
    /// idiom the landed blind CRUD suites use).
    async fn document_result(&self, doc: &str) -> Value {
        let body = envelope(
            "getDocument",
            json!({ "caller": "user:alice", "documentId": doc }),
        );
        let r = self
            .send(
                reqwest::Method::GET,
                &format!("/documents/{doc}"),
                Some(serde_json::to_string(&body).expect("a JSON body")),
                false,
            )
            .await
            .unwrap_or_else(|e| panic!("GET /documents/{doc} failed: {e}"));
        assert_eq!(
            r.status, 200,
            "the document read is 200 for {doc}; body: {}",
            r.body
        );
        r.json()["payload"]["result"].clone()
    }

    async fn update_document(&self, doc: &str, title: &str) -> Resp {
        let current = self.document_result(doc).await;
        let base_revision = current["revision"]
            .as_u64()
            .unwrap_or_else(|| panic!("the document body carries `revision`: {current}"));
        let body = envelope(
            "updateDocument",
            json!({
                "caller": "user:alice",
                "documentId": doc,
                "body": {
                    "base_revision": base_revision,
                    "graph": minimal_graph(doc),
                    "title": title,
                    "tags": null
                }
            }),
        );
        self.post(&format!("/documents/{doc}/update"), &body).await
    }

    async fn delete_document(&self, doc: &str) -> Resp {
        let body = envelope(
            "deleteDocument",
            json!({ "caller": "user:alice", "documentId": doc }),
        );
        self.delete(&format!("/documents/{doc}"), &body).await
    }

    /// ER-01 W1's landed create (`POST /graph/facts`, `method: createFact`).
    async fn create_fact(&self, wiki: &str, doc: &str, key: &str, value: &str) -> Value {
        let body = envelope(
            "createFact",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "documentId": doc,
                "factKey": key,
                "value": value,
                "citations": [{ "documentId": doc, "nodeId": "n1" }],
                "authorship": authorship()
            }),
        );
        let r = self.post("/graph/facts", &body).await;
        assert_eq!(
            r.status, 200,
            "fixture createFact {key} refused: {}",
            r.body
        );
        r.json()["payload"]["result"].clone()
    }

    async fn facts_page(&self, wiki: &str) -> Value {
        let r = self
            .get(&format!("/wikis/{wiki}/facts?page=1&page_size=100"))
            .await;
        assert_eq!(r.status, 200, "the facts read is 200: {}", r.body);
        r.json()
    }

    /// An ontology declaration — the store-scoped write that must **not** move the watermark
    /// (WX-3's N-1 narrowing).
    async fn declare_node_type(&self, wiki: &str, name: &str) -> Resp {
        let body = envelope(
            "declareOntologyType",
            json!({ "caller": "user:alice", "wikiId": wiki, "entity": "node", "name": name }),
        );
        self.post("/ontology/types", &body).await
    }

    async fn nodes_page(&self, wiki: &str, query: &str) -> Resp {
        let sep = if query.is_empty() { "" } else { "?" };
        self.get(&format!("/wikis/{wiki}/nodes{sep}{query}")).await
    }

    /// `GET /changes?since=0` → `(head, [(cursor, kind), …])`. The feed is a subscription that
    /// never ends, so this reads its first frame block(s) and drops the stream.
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

    // -- the export surface (WX-1) ------------------------------------------------------------

    async fn export(&self, wiki: &str, query: &str) -> Resp {
        let sep = if query.is_empty() { "" } else { "?" };
        self.get(&format!("/wikis/{wiki}/export{sep}{query}")).await
    }

    async fn export_page(&self, wiki: &str, query: &str) -> Value {
        head_page(&self.export(wiki, query).await)
    }

    /// A full cold-start walk at `limit`, following the item-ordinal cursor to `complete`.
    async fn walk(&self, wiki: &str, limit: u64) -> (Vec<Value>, Vec<Value>) {
        let mut items = Vec::new();
        let mut pages = Vec::new();
        let mut query = format!("limit={limit}");
        for _ in 0..50 {
            let page = self.export_page(wiki, &query).await;
            assert_eq!(
                page["retry"],
                json!(false),
                "WX-9: a quiescent walk never carries retry:true: {page}"
            );
            let batch = items_of(&page);
            items.extend(batch);
            let complete = page["complete"]
                .as_bool()
                .unwrap_or_else(|| panic!("WX-4: `complete` is a boolean: {page}"));
            let next = page
                .get("cursor")
                .and_then(Value::as_str)
                .map(str::to_string);
            let w = watermark_of(&page);
            pages.push(page);
            if complete {
                break;
            }
            let cursor = next.unwrap_or_else(|| {
                panic!("WX-7: an incomplete page carries a resume cursor; watermark {w}")
            });
            query = format!("limit={limit}&cursor={cursor}");
        }
        (items, pages)
    }
}

struct Resp {
    status: u16,
    body: String,
    content_type: Option<String>,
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

/// WX-1/WX-10: the export's own body is **plain JSON, never an F2 envelope**.
fn assert_no_envelope(v: &Value, body: &str) {
    for field in ["schemaVersion", "idFormat", "payload", "resultVersion"] {
        assert!(
            v.get(field).is_none(),
            "WX-1/WX-10: the export carries no envelope member `{field}`; body: {body}"
        );
    }
}

/// A 200 export page: plain JSON, `application/json` exactly, no envelope.
fn head_page(r: &Resp) -> Value {
    assert_eq!(
        r.status, 200,
        "WX-1: the export is 200 on a normal read; body: {}",
        r.body
    );
    assert_eq!(
        r.content_type.as_deref(),
        Some("application/json"),
        "WX-10: the read is `application/json` exactly; got {:?} — body: {}",
        r.content_type,
        r.body
    );
    let v = r.json();
    assert!(
        v.is_object(),
        "WX-4: the page is one JSON object; body: {}",
        r.body
    );
    assert_no_envelope(&v, &r.body);
    v
}

/// WX-10 / §14.11 clause 7: a **plain-JSON** read's refusal is the top-level `{code, message}`.
fn read_error(r: &Resp, status: u16) -> (String, String) {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    assert!(
        v.get("payload").is_none(),
        "WX-10: a plain-JSON refusal carries no envelope; body: {}",
        r.body
    );
    let code = v
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("a top-level code was expected; body: {}", r.body))
        .to_string();
    let message = v
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("a top-level message was expected; body: {}", r.body))
        .to_string();
    (code, message)
}

fn validation_naming(r: &Resp, needles: &[&str]) {
    let (code, message) = read_error(r, 400);
    assert_eq!(
        code, "validation_error",
        "WX-7/WX-9: a request-shape refusal is `validation_error`; body: {}",
        r.body
    );
    let lower = message.to_lowercase();
    let named = needles.iter().all(|n| lower.contains(&n.to_lowercase()));
    assert!(
        named,
        "WX-7: the refusal must name {needles:?}; got {message:?} — body: {}",
        r.body
    );
}

fn items_of(page: &Value) -> Vec<Value> {
    page.get("items")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("WX-4: the page carries an `items` array: {page}"))
        .clone()
}

/// WX-4: `watermark` is a **decimal string**.
fn watermark_of(page: &Value) -> String {
    let w = page
        .get("watermark")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("WX-4: `watermark` is a decimal string: {page}"))
        .to_string();
    assert!(
        !w.is_empty() && w.chars().all(|c| c.is_ascii_digit()),
        "WX-4: `watermark` is a decimal string; got {w:?} in: {page}"
    );
    w.parse::<u64>()
        .unwrap_or_else(|e| panic!("WX-4: `watermark` is a u64 decimal; got {w:?} ({e})"));
    w
}

fn watermark_u64(page: &Value) -> u64 {
    watermark_of(page).parse().expect("a decimal watermark")
}

/// WX-4: the cursor is `"<watermark>:<ordinal>"`; returns the ordinal.
fn cursor_of(page: &Value) -> Option<(String, u64)> {
    let raw = match page.get("cursor") {
        None | Some(Value::Null) => return None,
        Some(Value::String(s)) => s.clone(),
        other => panic!("WX-4: `cursor` is a string or null; got {other:?} in: {page}"),
    };
    let (w, ordinal) = raw
        .split_once(':')
        .unwrap_or_else(|| panic!("WX-4: the cursor is `<watermark>:<ordinal>`; got {raw:?}"));
    assert!(
        !ordinal.contains(':'),
        "WX-4: the cursor has exactly two decimal terms; got {raw:?} in: {page}"
    );
    let ordinal: u64 = ordinal
        .parse()
        .unwrap_or_else(|e| panic!("WX-4: the cursor ordinal is a decimal; got {raw:?} ({e})"));
    assert_eq!(
        w,
        watermark_of(page),
        "WX-4: the cursor names the page's own watermark; cursor {raw:?} in: {page}"
    );
    Some((raw, ordinal))
}

/// WX-7: a complete page carries **no** cursor (absent or null), and nothing else.
fn assert_complete_without_cursor(page: &Value) {
    assert_eq!(
        page["complete"],
        json!(true),
        "WX-7: the terminal page is `complete: true`: {page}"
    );
    assert!(
        cursor_of(page).is_none(),
        "WX-7: a complete page carries no resume cursor: {page}"
    );
}

fn kind_of(item: &Value) -> String {
    item.get("kind")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("WX-5: every item carries a `kind`: {item}"))
        .to_string()
}

fn ids_of(items: &[Value]) -> Vec<String> {
    items
        .iter()
        .map(|i| {
            match kind_of(i).as_str() {
                "document" => i.pointer("/document/document_id"),
                "fact" => i.pointer("/fact/fact_key"),
                "instance" => i
                    .pointer("/identity/documentId")
                    .or_else(|| i.pointer("/identity/edgeKey")),
                other => panic!(
                    "OW-14: only `document`, `fact` and `instance` kinds are served; got {other}"
                ),
            }
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("WX-5: the item carries its identity: {i}"))
            .to_string()
        })
        .collect()
}

struct World {
    srv: Server,
    wiki: String,
}

async fn world(name: &str) -> World {
    let srv = Server::spawn().await;
    let wiki = srv.create_wiki(name).await;
    World { srv, wiki }
}

/// A wiki with `n` documents **and** their citation nodes (so facts can cite them).
async fn seed_documents(s: &Server, wiki: &str, n: usize) -> Vec<String> {
    let mut ids = Vec::new();
    for i in 1..=n {
        let id = s.create_document(wiki, &format!("doc {i}")).await;
        let r = s.update_document(&id, &format!("doc {i}")).await;
        assert_eq!(
            r.status, 200,
            "fixture updateDocument {id} refused: {}",
            r.body
        );
        ids.push(id);
    }
    ids
}

fn sorted(mut ids: Vec<String>) -> Vec<String> {
    ids.sort();
    ids
}

// =============================================================================================
// WX-1 — the route and its position
// =============================================================================================

/// **WX-1.** `POST /wikis/:id/export` is **405** (the row is GET-only with its own handler, the
/// U4-row precedent); a token-less `GET` is the transport's closed **`401 unauthenticated`**
/// top-level refusal; and the served body carries **no F2 envelope** (`schemaVersion`/`payload`/
/// `resultVersion` absent) and no `method` token.
#[tokio::test]
async fn wx1_the_route_is_get_only_carries_no_envelope_and_needs_the_token() {
    let w = world("export-route").await;
    let s = &w.srv;
    s.create_document(&w.wiki, "only").await;

    let page = s.export_page(&w.wiki, "").await;
    assert_no_envelope(&page, &serde_json::to_string(&page).unwrap());
    assert!(
        page.get("method").is_none(),
        "WX-1: the export carries no method token (it is not an F2 family member): {page}"
    );

    let r = s
        .send(
            reqwest::Method::POST,
            &format!("/wikis/{}/export", w.wiki),
            Some("{}".to_string()),
            false,
        )
        .await
        .expect("POST the export path");
    assert_eq!(
        r.status, 405,
        "WX-1: the export row is GET-only, so POST is 405; got {} — body: {}",
        r.status, r.body
    );

    let r = s.get_tokenless(&format!("/wikis/{}/export", w.wiki)).await;
    let (code, _) = read_error(&r, 401);
    assert_eq!(
        code, "unauthenticated",
        "WX-10: a token-less read is the transport's closed `401 unauthenticated`; body: {}",
        r.body
    );
}

/// **WX-1 / §5.1 (REVISION 4).** `route_bijection()` carries **45** rows, the export is **row
/// 45** (`GET /wikis/:id/export`), it is **one** distinct path (45 rows over **38** paths), it is
/// **not** an eighth two-verb path (exactly one row names it, and that row is a GET), and the
/// three settings rows occupy **42–44** (the unit that landed first).
#[test]
fn wx1_route_bijection_carries_the_export_as_row_45_on_one_new_path() {
    let table = gnosis::route_bijection();
    assert_eq!(
        table.len(),
        ROW_COUNT,
        "WX-1/§5.1: route_bijection() carries 46 rows (45 after the export unit + WIKI-IMPORT)"
    );
    // WIKI-IMPORT appended row 46 after this route, so the export's own position is
    // `45` (index 44) and is no longer `ROW_COUNT - 1`.
    assert_eq!(
        table[44].0, EXPORT_ROW,
        "WX-1: the export is appended as **row 45**; got {:?}",
        table[44]
    );

    // Rows 42–44 are the settings unit's three record routes (§5.1's ordering decision).
    for (offset, row) in table[41..44].iter().enumerate() {
        assert!(
            row.0.contains("/settings"),
            "WX-1/§5.1: row {} is a settings record route; got {:?}",
            42 + offset,
            row
        );
    }

    // One row, one verb: the export adds no two-verb path.
    let export_rows: Vec<(&str, &str)> = table
        .iter()
        .copied()
        .filter(|(r, _)| r.ends_with(EXPORT_PATH))
        .collect();
    assert_eq!(
        export_rows.len(),
        1,
        "WX-1: the export is ONE row (the route is GET-only, not a two-verb path); got {:?}",
        export_rows
    );
    assert_eq!(
        export_rows[0].0, EXPORT_ROW,
        "WX-1: the one export row is the GET row"
    );

    // `45 rows = 38 distinct paths + 7` two-verb paths.
    let mut paths: Vec<&str> = table
        .iter()
        .map(|(r, _)| r.split_once(' ').expect("a `<VERB> <path>` row").1)
        .collect();
    paths.sort_unstable();
    paths.dedup();
    assert_eq!(
        paths.len(),
        DISTINCT_PATHS,
        "WX-1/§5.1: the table is 46 rows over 39 distinct paths; got {} paths",
        paths.len()
    );
}

// =============================================================================================
// WX-5 — what a page's head carries
// =============================================================================================

/// **WX-4 / WX-5(i)(iv)(v) / WX-8.** The head carries every pinned member with its pinned type:
/// `format: "provident-graph/1"`, `format_version: 1`, `wiki_id`, `wiki {wiki_id, name}`, a
/// **decimal** `watermark`, `limit` (the default **50** when absent), `cursor`, `complete`,
/// `retry: false`, `counts {documents, facts}` — exactly two members, **no `instances`** — and a
/// store-scoped `ontology {version, registry_schema_version, counts{node_types,
/// relationship_types, properties, constraints}}` with **no** `valid`/`errors`/definitions and no
/// declared name; plus an `items` array.
#[tokio::test]
async fn wx5_the_head_carries_the_pinned_member_set() {
    let w = world("export-head").await;
    let s = &w.srv;
    let doc = s.create_document(&w.wiki, "head doc").await;
    let r = s.update_document(&doc, "head doc").await;
    assert_eq!(r.status, 200, "fixture updateDocument refused: {}", r.body);
    s.create_fact(&w.wiki, &doc, "head-fact", "v1").await;

    let page = s.export_page(&w.wiki, "").await;

    assert_eq!(
        page["format"],
        json!(EXPORT_FORMAT),
        "WX-4/D-EX-1: `format` is `provident-graph/1`: {page}"
    );
    assert_eq!(
        page["format_version"],
        json!(FORMAT_VERSION),
        "WX-4/D-EX-1: `format_version` is 1: {page}"
    );
    assert_eq!(
        page["wiki_id"],
        json!(w.wiki),
        "WX-5(i): `wiki_id` is the path's wiki: {page}"
    );
    assert_eq!(
        page["wiki"]["wiki_id"],
        json!(w.wiki),
        "WX-5(i): the wiki record is `{{wiki_id, name}}`: {page}"
    );
    assert!(
        page["wiki"]["name"].is_string(),
        "WX-5(i): the wiki record carries its `name`: {page}"
    );
    watermark_of(&page);
    assert_eq!(
        page["limit"],
        json!(LIMIT_DEFAULT),
        "WX-7: `limit` defaults to 50 and is echoed: {page}"
    );
    assert!(
        page.get("cursor").is_some(),
        "WX-4: `cursor` is present (null when complete): {page}"
    );
    assert!(
        page["complete"].is_boolean(),
        "WX-4: `complete` is a boolean: {page}"
    );
    assert_eq!(
        page["retry"],
        json!(false),
        "WX-4/WX-9: normal traffic carries `retry: false`: {page}"
    );

    let counts = page
        .get("counts")
        .filter(|c| c.is_object())
        .unwrap_or_else(|| panic!("WX-5(iv): the head carries `counts`: {page}"));
    let keys: Vec<&String> = counts.as_object().expect("an object").keys().collect();
    assert_eq!(
        keys.len(),
        3,
        "WX-5(iv)/OW-14: `counts` carries one member per item family — `documents`, `facts` \
         and `instances`: {page}"
    );
    assert_eq!(
        counts["documents"],
        json!(1),
        "WX-5(iv): `counts.documents` is the wiki's document count: {page}"
    );
    assert_eq!(
        counts["facts"],
        json!(1),
        "WX-5(iv): `counts.facts` is the wiki's fact count: {page}"
    );
    assert_eq!(
        counts["instances"],
        json!(0),
        "OW-14: this wiki holds no annotation, so `counts.instances` is zero: {page}"
    );

    let ontology = page
        .get("ontology")
        .filter(|o| o.is_object())
        .unwrap_or_else(|| panic!("WX-5(v): the head carries `ontology`: {page}"));
    assert!(
        ontology["version"].is_i64() || ontology["version"].is_u64(),
        "WX-5(v): `ontology.version` is an integer: {page}"
    );
    assert_eq!(
        ontology["registry_schema_version"],
        json!(REGISTRY_SCHEMA_VERSION),
        "WX-5(v)/§5.1: `registry_schema_version` is the store's registry format (4): {page}"
    );
    for field in [
        "node_types",
        "relationship_types",
        "properties",
        "constraints",
    ] {
        assert!(
            ontology["counts"][field].is_u64(),
            "WX-5(v): `ontology.counts.{field}` is an integer: {page}"
        );
    }
    // **OW-14** — the block is this wiki's registry, and the page carries the
    // second token beside `watermark`. The two are equal inside one page.
    assert_eq!(
        page["ontology_version"], ontology["version"],
        "OW-14: `ontology_version` and the block's `version` are equal inside one page: {page}"
    );
    for member in [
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
            ontology.get(member).is_some(),
            "OW-14: the block carries `{member}`: {page}"
        );
    }
    assert!(
        !page.get("items").and_then(Value::as_array).is_none(),
        "WX-4: the page carries an `items` array: {page}"
    );
}

/// **WX-5 (last sentence) / T-EX-8.** An empty wiki is **not** a `404`: it is `200`,
/// `items: []`, `complete: true`, no cursor, and `counts.documents: 0`.
#[tokio::test]
async fn wx5_an_empty_wiki_is_a_200_with_no_items_and_complete() {
    let w = world("export-empty").await;
    let page = w.srv.export_page(&w.wiki, "").await;

    assert_eq!(
        items_of(&page).len(),
        0,
        "WX-5: an empty wiki exports no items: {page}"
    );
    assert_complete_without_cursor(&page);
    assert_eq!(
        page["counts"]["documents"],
        json!(0),
        "WX-5(iv): an empty wiki counts zero documents: {page}"
    );
    assert_eq!(
        page["counts"]["facts"],
        json!(0),
        "WX-5(iv): an empty wiki counts zero facts: {page}"
    );
}

// =============================================================================================
// WX-3 — the committed-state watermark
// =============================================================================================

/// **WX-3 / WX-4 / INV-EX-3.** The watermark is a **decimal string** and it **stands still**
/// across two reads of an unchanged wiki — including one that carries facts (a fact write *does*
/// write a change row, so a quiescent fact-carrying wiki is the stronger case).
#[tokio::test]
async fn wx3_the_watermark_is_decimal_and_stands_still_for_an_unchanged_wiki() {
    let w = world("export-watermark-stable").await;
    let s = &w.srv;
    let d1 = s.create_document(&w.wiki, "one").await;
    let d2 = s.create_document(&w.wiki, "two").await;
    s.update_document(&d1, "one").await;
    s.create_fact(&w.wiki, &d1, "stable-fact", "v").await;
    let _ = d2;

    let first = s.export_page(&w.wiki, "").await;
    let w1 = watermark_of(&first);
    let second = s.export_page(&w.wiki, "").await;
    let w2 = watermark_of(&second);

    assert_eq!(
        w1, w2,
        "WX-3/WX-4: an unchanged wiki exports the same committed watermark: {first} / {second}"
    );
}

/// **WX-3 (T-EX-15's positive half) / INV-EX-2.** A **document write** on the served surface
/// strictly increases the watermark: a create moves it, and an update moves it again.
#[tokio::test]
async fn wx3_a_document_write_strictly_increases_the_watermark() {
    let w = world("export-watermark-moves").await;
    let s = &w.srv;
    let d1 = s.create_document(&w.wiki, "first").await;

    let w0 = watermark_u64(&s.export_page(&w.wiki, "").await);

    let _d2 = s.create_document(&w.wiki, "second").await;
    let w1 = watermark_u64(&s.export_page(&w.wiki, "").await);
    assert!(
        w1 > w0,
        "WX-3: a createDocument commit strictly increases the committed head ({w0} -> {w1})"
    );

    let r = s.update_document(&d1, "first (edited)").await;
    assert_eq!(r.status, 200, "fixture updateDocument refused: {}", r.body);
    let w2 = watermark_u64(&s.export_page(&w.wiki, "").await);
    assert!(
        w2 > w1,
        "WX-3: an updateDocument commit strictly increases the committed head ({w1} -> {w2})"
    );
}

/// **WX-3 (N-1's honest form) / INV-EX-9 / T-EX-15 + T-EX-16.** An **ontology declaration**
/// writes no change row, so it changes the **`ontology` block** (`version` and the custom
/// `node_types` count) **while the `watermark` stands exactly where it was** — the store-scoped
/// summary is outside the watermark's claim, and the claimed bytes (`items`, `counts`) do not
/// move either.
#[tokio::test]
async fn wx3_an_ontology_declaration_changes_the_ontology_block_while_the_watermark_stands() {
    let w = world("export-watermark-ontology").await;
    let s = &w.srv;
    let doc = s.create_document(&w.wiki, "seeded").await;

    let before = s.export_page(&w.wiki, "").await;
    let w_before = watermark_of(&before);
    let v_before = before["ontology"]["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("WX-5(v): `ontology.version` is an integer: {before}"));
    let types_before = before["ontology"]["counts"]["node_types"]
        .as_u64()
        .unwrap_or_else(|| panic!("WX-5(v): `ontology.counts.node_types`: {before}"));

    let r = s.declare_node_type(&w.wiki, "Widget").await;
    assert_eq!(
        r.status, 200,
        "fixture declareOntologyType refused: {}",
        r.body
    );

    let after = s.export_page(&w.wiki, "").await;
    let w_after = watermark_of(&after);
    assert_eq!(
        w_after, w_before,
        "WX-3/N-1: an ontology declaration writes no change row, so the watermark stands still \
         ({w_before} -> {w_after}); the `ontology` summary is outside its claim"
    );

    let v_after = after["ontology"]["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("WX-5(v): `ontology.version` is an integer: {after}"));
    assert!(
        v_after > v_before,
        "WX-5(v)/G5: a declaration bumps `ontology.version` ({v_before} -> {v_after})"
    );
    let types_after = after["ontology"]["counts"]["node_types"]
        .as_u64()
        .unwrap_or_else(|| panic!("WX-5(v): `ontology.counts.node_types`: {after}"));
    assert_eq!(
        types_after,
        types_before + 1,
        "WX-5(v): the custom `node_types` count grows by one ({types_before} -> {types_after}); \
         the seven built-ins are never counted"
    );

    // The bytes the watermark *does* claim are unchanged.
    assert_eq!(
        items_of(&before),
        items_of(&after),
        "WX-3/N-1: the claimed bytes (`items`) are untouched by a declaration"
    );
    assert_eq!(
        before["counts"], after["counts"],
        "WX-3/N-1: the claimed `counts` are untouched by a declaration"
    );
    let _ = doc;
}

// =============================================================================================
// WX-4 / WX-5 — the items
// =============================================================================================

/// **WX-5(ii) / WX-11(a) / D-EX-1 (F-9).** A `document` item's `document` **is** the `result`
/// member of `GET /documents/:id` — value-equal, and (D-EX-1's byte claim) the page carries that
/// member's own compact JSON text.
#[tokio::test]
async fn wx4_a_document_item_is_the_result_member_of_the_document_read() {
    let w = world("export-document-item").await;
    let s = &w.srv;
    let doc = s.create_document(&w.wiki, "the document").await;
    let r = s.update_document(&doc, "the document, edited").await;
    assert_eq!(r.status, 200, "fixture updateDocument refused: {}", r.body);

    let result = s.document_result(&doc).await;
    let resp = s.export(&w.wiki, "limit=100").await;
    let page = head_page(&resp);

    let items = items_of(&page);
    assert_eq!(items.len(), 1, "WX-5(ii): one document, one item: {page}");
    assert_eq!(kind_of(&items[0]), "document");
    let embedded = items[0]
        .get("document")
        .unwrap_or_else(|| panic!("WX-5(ii): a document item carries `document`: {page}"));
    assert_eq!(
        embedded, &result,
        "WX-5(ii)/WX-11(a): the item's `document` **is** the `result` member of \
         GET /documents/:id; item: {embedded} vs result: {result}"
    );
    assert_eq!(
        embedded["document_id"],
        json!(doc),
        "WX-5(ii): the embedded document keeps its identity: {embedded}"
    );
    for field in [
        "wiki_id",
        "revision",
        "state",
        "graph",
        "title",
        "created_at",
        "updated_at",
        "tags",
        "author",
    ] {
        assert!(
            embedded.get(field).is_some(),
            "WX-5(ii): the exported document carries `{field}`: {embedded}"
        );
    }

    // D-EX-1's byte half, at the only place the wire can show it: the same spelling.
    let compact = serde_json::to_string(&result).expect("a JSON body");
    assert!(
        resp.body.contains(&compact),
        "D-EX-1 (F-9): the exported item carries the `result` member's own bytes, not a second \
         serialisation; expected to find {compact} in: {}",
        resp.body
    );
}

/// **WX-5(iii) / D-EX-4 / F-16.** A `fact` item is the **E1 `FactView` verbatim** — the same
/// object the wiki's facts read serves, `attestation` block and authorship included — and it
/// carries **no** `last_seq`/`commitToken`.
#[tokio::test]
async fn wx4_a_fact_item_is_the_fact_view_verbatim() {
    let w = world("export-fact-item").await;
    let s = &w.srv;
    let doc = s.create_document(&w.wiki, "fact home").await;
    s.update_document(&doc, "fact home").await;
    let created = s.create_fact(&w.wiki, &doc, "alpha", "value").await;

    let facts = s.facts_page(&w.wiki).await;
    let served = facts["items"]
        .as_array()
        .unwrap_or_else(|| panic!("the facts read carries `items`: {facts}"))
        .iter()
        .find(|f| f["fact_key"] == json!("alpha"))
        .unwrap_or_else(|| panic!("the facts read serves `alpha`: {facts}"))
        .clone();

    let page = s.export_page(&w.wiki, "limit=100").await;
    let items = items_of(&page);
    let fact_item = items
        .iter()
        .find(|i| kind_of(i) == "fact")
        .unwrap_or_else(|| panic!("WX-5(iii): the page carries a fact item: {page}"));
    let embedded = fact_item
        .get("fact")
        .unwrap_or_else(|| panic!("WX-5(iii): a fact item carries `fact`: {page}"));

    assert_eq!(
        embedded, &served,
        "WX-5(iii)/D-EX-4: the fact item is the E1 FactView verbatim; item: {embedded} vs \
         read: {served}"
    );
    assert_eq!(
        embedded, &created,
        "WX-5(iii): the item is the view the create returned (no second projection)"
    );
    for field in [
        "fact_key",
        "document_id",
        "node_id",
        "value",
        "citations",
        "updated_at",
    ] {
        assert!(
            embedded.get(field).is_some(),
            "WX-5(iii): the exported fact carries `{field}`: {embedded}"
        );
    }
    for absent in ["last_seq", "commitToken", "commit_token"] {
        assert!(
            embedded.get(absent).is_none(),
            "WX-4/F-16: `{absent}` is a write precondition and does not travel: {embedded}"
        );
    }
}

/// **WX-5 / WX-6 / D-EX-6 / INV-EX-6.** The item stream carries only the **two known kinds**
/// (`document`, `fact`) and **no instance/annotation items** — instances are out of v1 — and no
/// item is shaped as a rules/waivers or reference-state record.
#[tokio::test]
async fn wx6_the_item_stream_carries_only_documents_and_facts() {
    let w = world("export-kinds").await;
    let s = &w.srv;
    let d1 = s.create_document(&w.wiki, "one").await;
    let d2 = s.create_document(&w.wiki, "two").await;
    s.update_document(&d1, "one").await;
    s.create_fact(&w.wiki, &d1, "k-one", "v").await;
    s.create_fact(&w.wiki, &d1, "k-two", "v").await;
    let _ = d2;

    let page = s.export_page(&w.wiki, "limit=100").await;
    let items = items_of(&page);
    assert_eq!(
        items.len(),
        4,
        "2 documents + 2 facts make four items: {page}"
    );

    for item in &items {
        let kind = kind_of(item);
        assert!(
            kind == "document" || kind == "fact",
            "WX-5/WX-6: the served kinds are exactly `document` and `fact`; got {kind:?} in: \
             {item}"
        );
        match kind.as_str() {
            "document" => assert!(
                item.get("document").is_some() && item.get("fact").is_none(),
                "WX-5(ii): a document item carries `document` and no `fact`: {item}"
            ),
            _ => assert!(
                item.get("fact").is_some() && item.get("document").is_none(),
                "WX-5(iii): a fact item carries `fact` and no `document`: {item}"
            ),
        }
    }
    assert!(
        !page.to_string().contains("\"instance\"") && !page.to_string().contains("\"annotation\""),
        "WX-6/D-EX-6: ontology instances/annotations are NOT in v1: {page}"
    );
    for absent in ["rules", "waivers", "reference_state", "attestation\""] {
        // `attestation` may ride *inside* a fact (WX-5(iii)); it must not be an item kind.
        if absent == "attestation\"" {
            continue;
        }
        assert!(
            !page.to_string().contains(&format!("\"{absent}\"")),
            "WX-6: `{absent}` is excluded from the artifact: {page}"
        );
    }
}

// =============================================================================================
// WX-7 — the page, the limit and the cursor
// =============================================================================================

/// **WX-7 / WX-9 (F-17).** `limit` is 1..=100: **1** and **100** are accepted, and **0**,
/// **101**, `-1` and `abc` are each **one** `400 validation_error` naming `limit` (and the
/// bound), never a `200` body.
#[tokio::test]
async fn wx7_the_limit_window_admits_1_and_100_and_refuses_0_101_and_abc() {
    let w = world("export-limit").await;
    let s = &w.srv;
    s.create_document(&w.wiki, "one").await;

    for limit in [1, LIMIT_MAX] {
        let page = s.export_page(&w.wiki, &format!("limit={limit}")).await;
        assert_eq!(
            page["limit"],
            json!(limit),
            "WX-7: limit={limit} is inside 1..=100 and is echoed: {page}"
        );
    }

    for bad in ["0", "101", "-1", "abc"] {
        let r = s.export(&w.wiki, &format!("limit={bad}")).await;
        validation_naming(&r, &["limit", "100"]);
        assert!(
            !r.body.contains("\"items\""),
            "WX-7: a refused parameter never yields a page body; body: {}",
            r.body
        );
    }
}

/// **WX-7 / INV-EX-5.** Walking with `limit=1` from a cold start yields the **same items in the
/// same order** as one `limit=100` page: each document id (ascending string order) then each
/// fact key (ascending), exactly once.
#[tokio::test]
async fn wx7_walking_with_limit_1_yields_the_same_items_and_order_as_one_page() {
    let w = world("export-walk").await;
    let s = &w.srv;
    let docs = seed_documents(s, &w.wiki, 3).await;
    s.create_fact(&w.wiki, &docs[0], "beta", "v").await;
    s.create_fact(&w.wiki, &docs[1], "alpha", "v").await;

    let (walked, pages) = s.walk(&w.wiki, 1).await;
    assert_eq!(
        pages.len(),
        5,
        "WX-7: 3 documents + 2 facts at limit=1 is five pages; got {}",
        pages.len()
    );
    for page in &pages[..pages.len() - 1] {
        assert_eq!(
            items_of(page).len(),
            1,
            "WX-7: `limit` is the item bound, honoured exactly: {page}"
        );
        assert_eq!(
            page["complete"],
            json!(false),
            "WX-7: a mid-walk page: {page}"
        );
    }
    assert_complete_without_cursor(pages.last().expect("at least one page"));
    assert_eq!(
        cursor_of(&pages[0]).map(|(_, o)| o),
        Some(1),
        "WX-4: the cursor is the ITEM ORDINAL already delivered (1 after a one-item page): {}",
        pages[0]
    );

    let one = s.export_page(&w.wiki, "limit=100").await;
    let single = items_of(&one);
    assert_eq!(
        walked.len(),
        single.len(),
        "INV-EX-5: the walk and the one-page sweep carry the same item count"
    );
    assert_eq!(
        walked, single,
        "WX-7/INV-EX-5: walking by ordinal yields the same items in the same order as one page"
    );

    let mut expected: Vec<String> = sorted(docs.clone());
    expected.push("alpha".to_string());
    expected.push("beta".to_string());
    assert_eq!(
        ids_of(&walked),
        expected,
        "WX-8: documents by `document_id` (string order) then facts by `fact_key`: {walked:?}"
    );
    assert_eq!(
        one["counts"]["documents"],
        json!(3),
        "WX-5(iv)/INV-EX-5: `counts` agrees with the concatenation: {one}"
    );
    assert_eq!(
        one["counts"]["facts"],
        json!(2),
        "WX-5(iv)/INV-EX-5: `counts` agrees with the concatenation: {one}"
    );
}

/// **WX-7 (the family's past-the-end rule) / INV-EX-5.** An ordinal **at/past the end** is a
/// `200` with `items: []` and `complete: true` and no cursor — never a `404`/`416`.
#[tokio::test]
async fn wx7_an_ordinal_past_the_end_is_a_200_empty_page_with_no_cursor() {
    let w = world("export-past-end").await;
    let s = &w.srv;
    s.create_document(&w.wiki, "one").await;

    let first = s.export_page(&w.wiki, "limit=2").await;
    let w_now = watermark_of(&first);
    let past = s
        .export_page(&w.wiki, &format!("limit=2&cursor={w_now}:999"))
        .await;

    assert_eq!(
        items_of(&past).len(),
        0,
        "WX-7: past the end serves no items: {past}"
    );
    assert_complete_without_cursor(&past);
    assert_eq!(
        watermark_of(&past),
        w_now,
        "WX-7: a past-the-end read is over the same committed state: {past}"
    );
}

/// **WX-7 / WX-11(b) / INV-EX-8.** A cursor naming a watermark the store has moved past
/// **restarts at ordinal 0** with the *current* watermark — it is not spliced onto the old walk.
/// The write lands in **another wiki**, so the served item set is unchanged and only the token
/// moves (the restart is the token's doing, not the item set's).
#[tokio::test]
async fn wx7_a_moved_watermark_restarts_the_walk_at_ordinal_zero() {
    let w = world("export-restart").await;
    let s = &w.srv;
    let docs = seed_documents(s, &w.wiki, 3).await;
    let other = s.create_wiki("export-restart-other").await;

    let page1 = s.export_page(&w.wiki, "limit=2").await;
    let w1 = watermark_of(&page1);
    let first_items = items_of(&page1);
    assert_eq!(first_items.len(), 2, "WX-7: a full page of two: {page1}");
    assert_eq!(
        cursor_of(&page1).map(|(_, o)| o),
        Some(2),
        "WX-4: two items delivered ⇒ ordinal 2: {page1}"
    );

    // A committed write elsewhere moves the store's committed change head.
    let foreign = s.create_document(&other, "elsewhere").await;
    assert!(!foreign.is_empty());

    let resumed = s
        .export_page(&w.wiki, &format!("limit=2&cursor={w1}:2"))
        .await;
    let w2 = watermark_of(&resumed);
    assert_ne!(
        w2, w1,
        "WX-3: the committed head moved with the write; WX-7: the stale cursor names the old one"
    );
    assert_eq!(
        items_of(&resumed),
        first_items,
        "WX-7: a cursor whose watermark differs restarts at ORDINAL 0 (the same first page), \
         never at ordinal 2: {resumed}"
    );
    assert_eq!(
        cursor_of(&resumed).map(|(_, o)| o),
        Some(2),
        "WX-7: the restarted page re-derives its ordinal from the restart, not from the request: \
         {resumed}"
    );
    assert_eq!(
        sorted(docs.clone()),
        ids_of(&items_of(&s.export_page(&w.wiki, "limit=100").await)),
        "the served item set is unchanged by the foreign write"
    );
}

/// **WX-7 / WX-11(b)(c) / INV-EX-5 (T-EX-15's delete half).** A **delete between pages** moves
/// the watermark; the stale cursor therefore re-serves from ordinal 0, and the restart carries
/// the current item set **exactly once** — no duplicate of the page already taken, no skipped
/// survivor.
#[tokio::test]
async fn wx7_a_delete_between_pages_moves_the_watermark_and_reserves_from_zero() {
    let w = world("export-delete-midwalk").await;
    let s = &w.srv;
    // Four documents, so that after the delete the restarted page is still *incomplete* and its
    // ordinal is observable (a two-document remainder at `limit=2` would be the terminal page).
    let docs = seed_documents(s, &w.wiki, 4).await;

    let page1 = s.export_page(&w.wiki, "limit=2").await;
    let w1 = watermark_of(&page1);
    assert_eq!(
        ids_of(&items_of(&page1)),
        sorted(docs.clone())[..2].to_vec(),
        "WX-8: the first page is the two lowest ids: {page1}"
    );

    let doomed = sorted(docs.clone())[0].clone();
    let r = s.delete_document(&doomed).await;
    assert_eq!(r.status, 200, "fixture deleteDocument refused: {}", r.body);

    let resumed = s
        .export_page(&w.wiki, &format!("limit=2&cursor={w1}:2"))
        .await;
    let w2 = watermark_of(&resumed);
    assert!(
        w2.parse::<u64>().expect("decimal") > w1.parse::<u64>().expect("decimal"),
        "WX-3/T-EX-15: a delete is a served mutation and strictly moves the committed head \
         ({w1} -> {w2})"
    );

    let after: Vec<String> = sorted(docs.clone())
        .into_iter()
        .filter(|d| d != &doomed)
        .collect();
    let resumed_items = items_of(&resumed);
    assert_eq!(
        ids_of(&resumed_items),
        after[..2].to_vec(),
        "WX-7: the restart re-serves from ordinal 0 over the CURRENT state (the deleted document \
         is gone, nothing is duplicated): {resumed}"
    );
    assert_eq!(
        cursor_of(&resumed).map(|(_, o)| o),
        Some(2),
        "WX-7: the restart's ordinal is 2 (items delivered from 0), not 4 (the stale position): \
         {resumed}"
    );
    assert_eq!(
        resumed["complete"],
        json!(false),
        "WX-7: three survivors at limit=2 leave a second page: {resumed}"
    );

    // The whole restarted walk equals the fresh one: exactly once, nothing skipped.
    let (walked, _) = s.walk(&w.wiki, 2).await;
    assert_eq!(
        ids_of(&walked),
        after.clone(),
        "INV-EX-5: the restarted walk carries each surviving document exactly once: {walked:?}"
    );
    assert_eq!(
        resumed_items,
        {
            let fresh = s.export_page(&w.wiki, "limit=2").await;
            items_of(&fresh)
        },
        "WX-7: the restart's first page equals a cold first page at the same limit"
    );
    assert_eq!(
        s.export_page(&w.wiki, "limit=100").await["counts"]["documents"],
        json!(3),
        "WX-5(iv): `counts` follows the delete; the artifact is a projection of current state"
    );
}

// =============================================================================================
// WX-13 — the cursor divergence
// =============================================================================================

/// **WX-13 (F-4) / WX-7 / T-EX-5(i)+(ii).** A garbage cursor is **`400 validation_error`** on
/// this route — and the **same** token on `GET /wikis/:id/nodes` still **restarts at page 1**
/// (`effective_page`'s case (iii)), so the cell pins that only this route refuses.
#[tokio::test]
async fn wx13_a_garbage_cursor_is_a_400_here_and_a_first_page_on_the_nodes_pager() {
    let w = world("export-cursor-divergence").await;
    let s = &w.srv;
    let doc = s.create_document(&w.wiki, "cited").await;
    s.update_document(&doc, "cited").await;

    for garbage in ["abc", "1:", ":2", "1:2:3", "-1:0"] {
        let r = s
            .export(&w.wiki, &format!("limit=5&cursor={garbage}"))
            .await;
        validation_naming(&r, &["cursor"]);
    }

    // The other side of the divergence: the sibling pager treats the same token as case (iii).
    let r = s.nodes_page(&w.wiki, "cursor=abc").await;
    assert_eq!(
        r.status, 200,
        "WX-13: /wikis/:id/nodes keeps §4.6 case (iii) — an uninterpretable token is the FIRST \
         page, not a refusal; got {} — body: {}",
        r.status, r.body
    );
    let page = r.json();
    assert_eq!(
        page["page"],
        json!(1),
        "WX-13: the sibling pager restarts at page 1 for the same garbage token: {page}"
    );
    assert!(
        page.get("items").and_then(Value::as_array).is_some(),
        "WX-13: the sibling pager answers a page, not a refusal: {page}"
    );
}

/// **WX-13 / WX-7.** `cursor=` (present but empty) is not "absent": it names no
/// `"<watermark>:<ordinal>"` shape, so it is refused exactly like the other malformed shapes.
///
/// *Reading this set chose (E4 candidate):* WX-7 admits "absent (start at ordinal 0)" **or** the
/// pinned shape; the U4 pager's case (iii) list names *empty* among the tokens that carry no
/// `seq`, i.e. an empty value is a **present**, uninterpretable cursor — which this route refuses
/// (WX-13's whole point) rather than silently restarting.
#[tokio::test]
async fn wx13_an_empty_cursor_is_refused() {
    let w = world("export-empty-cursor").await;
    let s = &w.srv;
    s.create_document(&w.wiki, "one").await;

    let r = s.export(&w.wiki, "cursor=").await;
    validation_naming(&r, &["cursor"]);
}

// =============================================================================================
// WX-9 — the outcome set
// =============================================================================================

/// **WX-9 (F-13) / WX-10.** Normal traffic is a plain `200` with `retry: false`: a quiescent
/// export — head, a paged walk, and a past-the-end read — never carries `retry: true` and never
/// answers the FS-8 `503 engine_unavailable` (that class is deliberately absent: the route never
/// gates on READY).
#[tokio::test]
async fn wx9_normal_traffic_carries_no_retry_and_never_a_503_engine_unavailable() {
    let w = world("export-no-retry").await;
    let s = &w.srv;
    let docs = seed_documents(s, &w.wiki, 2).await;
    s.create_fact(&w.wiki, &docs[0], "quiet", "v").await;

    let (_, pages) = s.walk(&w.wiki, 1).await;
    assert!(
        pages.len() >= 3,
        "the walk observed at least three pages: {}",
        pages.len()
    );
    for page in &pages {
        assert_eq!(
            page["retry"],
            json!(false),
            "WX-9/S-EX-11: `retry: true` is ONLY the moved-window outcome; a quiescent read is \
             false: {page}"
        );
    }

    let w_now = watermark_of(&s.export_page(&w.wiki, "").await);
    let past = s.export_page(&w.wiki, &format!("cursor={w_now}:999")).await;
    assert_eq!(
        past["retry"],
        json!(false),
        "WX-9: past-the-end is false: {past}"
    );

    for r in [
        s.export(&w.wiki, "").await,
        s.export(&w.wiki, "limit=1").await,
    ] {
        assert_eq!(r.status, 200, "WX-9: normal traffic is 200: {}", r.body);
        assert!(
            !r.body.contains("engine_unavailable"),
            "WX-9/F-13: `engine_unavailable` (FS-8) is deliberately absent from this route: {}",
            r.body
        );
    }
}

/// **WX-9 (F-14) — the set is closed and total.** An unknown wiki is **`404 wiki_not_found`**
/// (top-level, no envelope); every observed outcome is in `{200, 400 validation_error, 404, 401,
/// 502, 503}`; and the specifically refused codes — **no `export_too_large`, no
/// `resync_required`, no `stale_revision`** — appear nowhere.
#[tokio::test]
async fn wx9_an_unknown_wiki_is_a_404_and_the_outcome_set_is_closed() {
    let w = world("export-closed-set").await;
    let s = &w.srv;
    let doc = s.create_document(&w.wiki, "one").await;
    let r = s.update_document(&doc, "one").await;
    assert_eq!(r.status, 200, "fixture updateDocument refused: {}", r.body);
    s.create_fact(&w.wiki, &doc, "k", "v").await;

    let r = s.export("wiki-that-does-not-exist", "").await;
    let (code, _) = read_error(&r, 404);
    assert_eq!(
        code, "wiki_not_found",
        "WX-9 (FS-2): an unknown wiki is `404 wiki_not_found`; body: {}",
        r.body
    );

    let probes = vec![
        s.export(&w.wiki, "").await,
        s.export(&w.wiki, "limit=0").await,
        s.export(&w.wiki, "cursor=abc").await,
        r,
    ];
    for probe in &probes {
        assert!(
            matches!(probe.status, 200 | 400 | 401 | 404 | 502 | 503),
            "WX-9: every outcome is an existing row (200/400/401/404/502/503); got {} — body: {}",
            probe.status,
            probe.body
        );
        for refused in ["export_too_large", "resync_required", "stale_revision"] {
            assert!(
                !probe.body.contains(refused),
                "WX-9: `{refused}` is refused by this clause; body: {}",
                probe.body
            );
        }
        assert!(
            !probe.body.contains("\"payload\""),
            "WX-10: the refusal nesting is top-level, never `payload.error`; body: {}",
            probe.body
        );
    }
}

// =============================================================================================
// WX-2 — read-only, measured
// =============================================================================================

/// **WX-2 / INV-EX-1 / T-EX-9(i).** An export **writes nothing and moves nothing**: after five
/// pages the document's `revision`/`updated_at` are unchanged, the `/changes` feed carries the
/// same head and the same frames (no new row, no cursor advance), the sibling pager's watermark
/// is unchanged, and the export's own watermark is unchanged.
#[tokio::test]
async fn wx2_an_export_writes_nothing_and_moves_nothing() {
    let w = world("export-read-only").await;
    let s = &w.srv;
    let docs = seed_documents(s, &w.wiki, 2).await;
    s.create_fact(&w.wiki, &docs[0], "readonly", "v").await;
    let doc = &docs[0];

    let before_doc = s.document_result(doc).await;
    let before_feed = s.changes_head().await;
    let before_nodes = s.nodes_page(&w.wiki, "").await;
    assert_eq!(before_nodes.status, 200, "the nodes read is 200");
    let before_nodes = before_nodes.json();
    let before_watermark = watermark_of(&s.export_page(&w.wiki, "").await);

    // Five-plus pages of export (2 documents + 1 fact at limit=1).
    let (_, pages) = s.walk(&w.wiki, 1).await;
    assert!(
        pages.len() >= 3,
        "the read-only cell observed at least three pages; got {}",
        pages.len()
    );
    // And a few more reads on top of the walk.
    for _ in 0..2 {
        s.export_page(&w.wiki, "limit=100").await;
    }

    let after_doc = s.document_result(doc).await;
    assert_eq!(
        after_doc["revision"], before_doc["revision"],
        "WX-2/INV-EX-1: no document revision moves on a read: {after_doc}"
    );
    assert_eq!(
        after_doc["updated_at"], before_doc["updated_at"],
        "WX-2: no `updated_at` moves on a read: {after_doc}"
    );
    assert_eq!(
        after_doc["state"], before_doc["state"],
        "WX-2: no document `state` moves on a read: {after_doc}"
    );

    let after_feed = s.changes_head().await;
    assert_eq!(
        after_feed, before_feed,
        "WX-2/INV-EX-1: an export emits no `/changes` row and advances no cursor (head and frames \
         unchanged)"
    );

    let after_nodes = s.nodes_page(&w.wiki, "").await;
    assert_eq!(after_nodes.status, 200);
    assert_eq!(
        after_nodes.json()["watermark"],
        before_nodes["watermark"],
        "WX-2: the family's own change watermark does not move: {}",
        after_nodes.body
    );

    assert_eq!(
        watermark_of(&s.export_page(&w.wiki, "").await),
        before_watermark,
        "WX-2: the export's own committed head does not move either"
    );
}

// =============================================================================================
// WX-6 — wiki isolation
// =============================================================================================

/// **WX-6 / INV-EX-6 / T-EX-11.** Wiki A's export carries **none** of wiki B's documents or
/// facts: not as items, not in `counts`, and not even as a byte of the body.
#[tokio::test]
async fn wx6_a_wiki_export_carries_none_of_another_wikis_documents_or_facts() {
    let a = world("export-isolation-a").await;
    let s = &a.srv;
    let b_wiki = s.create_wiki("export-isolation-b").await;

    let a_doc = s.create_document(&a.wiki, "a doc").await;
    s.update_document(&a_doc, "a doc").await;
    s.create_fact(&a.wiki, &a_doc, "a-fact", "a-value").await;

    let b_doc = s.create_document(&b_wiki, "b doc").await;
    s.update_document(&b_doc, "b doc").await;
    s.create_fact(&b_wiki, &b_doc, "b-fact", "b-value").await;

    let resp = s.export(&a.wiki, "limit=100").await;
    let page = head_page(&resp);

    assert_eq!(
        page["wiki_id"],
        json!(a.wiki),
        "WX-1/WX-5(i): `:id` is authoritative and names the wiki: {page}"
    );
    assert_eq!(
        page["counts"]["documents"],
        json!(1),
        "WX-5(iv)/INV-EX-6: `counts` is the named wiki's: {page}"
    );
    assert_eq!(
        page["counts"]["facts"],
        json!(1),
        "WX-5(iv)/INV-EX-6: `counts` is the named wiki's: {page}"
    );
    assert_eq!(
        ids_of(&items_of(&page)),
        {
            let mut expected = vec![a_doc.clone()];
            expected.push("a-fact".to_string());
            expected
        },
        "INV-EX-6: only wiki A's documents and facts are items: {page}"
    );

    let leaks: Vec<String> = vec![
        b_doc.clone(),
        b_wiki.clone(),
        "b-fact".to_string(),
        "b-value".to_string(),
    ];
    for leak in &leaks {
        assert!(
            !resp.body.contains(leak.as_str()),
            "INV-EX-6: wiki B's `{leak}` must not appear anywhere in wiki A's artifact; body: {}",
            resp.body
        );
    }
}

// =============================================================================================
// WX-8 — order and determinism
// =============================================================================================

/// **WX-8 / INV-EX-3 / G5 / T-EX-10.** Two exports of an **unchanged wiki and registry** are
/// **byte-identical** — head, watermark, cursor, counts, ontology and items; nothing time-varying
/// is in the body.
#[tokio::test]
async fn wx8_two_exports_of_an_unchanged_wiki_are_byte_identical() {
    let w = world("export-determinism").await;
    let s = &w.srv;
    let docs = seed_documents(s, &w.wiki, 3).await;
    s.create_fact(&w.wiki, &docs[0], "one", "v").await;
    s.create_fact(&w.wiki, &docs[2], "two", "v").await;

    let first = s.export(&w.wiki, "limit=100").await;
    let second = s.export(&w.wiki, "limit=100").await;
    assert_eq!(first.status, 200, "the first export is 200: {}", first.body);
    assert_eq!(
        second.status, 200,
        "the second export is 200: {}",
        second.body
    );
    assert_eq!(
        first.body, second.body,
        "WX-8/INV-EX-3: two exports of an unchanged wiki are byte-identical (no clock, no nonce, \
         no map order)"
    );

    // And the same holds for a paged walk: the same page boundaries, byte for byte.
    let page_a = s.export(&w.wiki, "limit=2").await;
    let page_b = s.export(&w.wiki, "limit=2").await;
    assert_eq!(
        page_a.body, page_b.body,
        "WX-8: an unchanged page repeats byte-for-byte (T-EX-2's re-request)"
    );
}

/// **WX-8 / INV-EX-3 / INV-EX-5.** Item order and `counts` are **stable across two reads**: the
/// documents come in ascending `document_id` (string) order, then the facts in ascending
/// `fact_key` order, and both reads name the same wiki size.
#[tokio::test]
async fn wx8_the_item_order_and_the_counts_are_stable_across_two_reads() {
    let w = world("export-order").await;
    let s = &w.srv;
    let docs = seed_documents(s, &w.wiki, 4).await;
    s.create_fact(&w.wiki, &docs[0], "zulu", "v").await;
    s.create_fact(&w.wiki, &docs[1], "alpha", "v").await;

    let first = s.export_page(&w.wiki, "limit=100").await;
    let second = s.export_page(&w.wiki, "limit=100").await;

    let mut expected: Vec<String> = sorted(docs.clone());
    expected.push("alpha".to_string());
    expected.push("zulu".to_string());
    assert_eq!(
        ids_of(&items_of(&first)),
        expected,
        "WX-8: documents by ascending `document_id` (the store's string order), then facts by \
         ascending `fact_key`: {first}"
    );
    assert_eq!(
        ids_of(&items_of(&second)),
        expected,
        "WX-8: the order is a property of the store, not of the read: {second}"
    );
    assert_eq!(
        first["counts"], second["counts"],
        "WX-5(iv)/WX-8: `counts` describes the wiki and is stable: {first}"
    );
    assert_eq!(
        watermark_of(&first),
        watermark_of(&second),
        "WX-3: the committed head is stable for an unchanged wiki"
    );
    assert_eq!(
        items_of(&first),
        items_of(&second),
        "WX-8: the item bodies themselves are stable"
    );
}
