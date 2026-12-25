//! `ONTOLOGY-WIKI-SCOPED` **stage 2** — *the export carries the wiki's ontology and its
//! instances* — **TestWriter set** (red first).
//!
//! **Author-role:** `test_writer`. Authored from the contract alone: the authority is
//! `docs/specs/ontology-wiki-scoped-review.md` (`C-5` — *definitions **and** instances in v1*;
//! **OW-14** the two-token pin and the wiki-scoped `ontology` block; **OW-15** the round trip as a
//! projection; **§6.1**'s item kinds; **§7.1**'s census; the **E6** errata) and
//! `docs/specs/wiki-export-review.md` (the **`WX-*`** clauses, the **`D-EX-*`** decisions **as
//! reopened**, **`INV-EX-*`** — in particular `INV-EX-9` — and **WX-11**'s consumer obligations).
//!
//! **No `src/**` file and no `tests/wiki_export.rs`** was read. Harness idiom (spawn, the
//! hand-over line, the authenticated client, `GET`/`POST`, the SSE read) is copied from the two
//! landed blind sets named in the brief; fixtures are declared through the landed routes. No
//! assertion is copied from either suite.
//!
//! **Hermetic.** In-memory boot store only (`GNOSIS_SERVER_STORE_PATH` removed from the child's
//! environment), loopback only, every spawned child reaped by `Drop`.
//!
//! **Cells: 15.** Each name carries the clause id(s) it derives from; each body repeats them.
//! One cell per clause where the clause is reachable from the wire. The clauses that are *not*
//! reachable from the wire are named in the report, not faked here (a pre-fork store cannot be
//! produced by a served route, so `forked:true` / `definitions:"inherited"` are unreachable on a
//! fresh store and are asserted only in their *fresh* form: every declaration is authored, so
//! `definitions` is `"own"` and no declaration carries `forked:true`).
//!
//! ---
//!
//! ## Readings this set had to choose (each is marked on its cell)
//!
//! * **The block is snake_case** — OW-14's literal block (`registry_schema_version`, `wiki_id`,
//!   `wiki_term`, `node_types`, `relationship_types`, `definitions`) and WX-5(v)/§6.2's stated
//!   divergence from `GET /ontology`'s camelCase body. Cells 1 and 15.
//! * **`ontology_version` is a JSON number equal to the block's `version`**, because OW-14's
//!   invariant sentence is *"the two must be **equal** inside one page"* and the block's
//!   `version` is a number. Cell 1.
//! * **The head's `counts` gains exactly `instances`** (OW-14's bullet: *"`counts` gains
//!   `instances` only because the accessor can now count it"*), beside the landed `documents`
//!   and `facts`. Cell 4/6/14.
//! * **The property declaration inside the block spells `value_type`** (snake_case, the block's
//!   own spelling), not `valueType`. Only the round-trip shape cell depends on the spelling, and
//!   it says so.
//! * **H-2's reading (cell 11).** The contract does **not** say an annotation write moves
//!   `watermark`; it says the opposite twice — OW-6 (*"annotation writes emit no `:Change` row
//!   and move no head"*) and WX-3's N-1 narrowing. The contract's instrument is the **pair**:
//!   an annotation landing between two pages changes `ontology_version` while `watermark`
//!   stands still, and the consumer discards and restarts (OW-14; T-OW-49). This cell asserts
//!   exactly that pair, and nothing about a server-side restart.
//! * **A declaration between two reads is the same instrument** (cell 3): `watermark` stands,
//!   `ontology_version` moves, and the ontology block's `version`/`counts` move — the "honest
//!   form" of export WX-3's N-1 correction.
//! * **Order within one entity+type is `documentId` then `nodeId`.** OW-14 pins
//!   `(entity, type, documentId, nodeId|edgeKey)`; for one entity and one type that reduces to
//!   the pair the landed instance read already orders by. Cell 5 compares the export's instance
//!   subsequence to `GET /ontology/instances` and to the string-sorted tuple list.
//! * **An unknown `kind` is exercised on a *clone* of a real page**, because the producer is
//!   authoritative about what it emits and no route injects an item. The assertion is about
//!   **this set's decoder's tolerance** (the consumer half of WX-5/T-EX-18), plus the real
//!   stream carrying only the three landed kinds. Cell 7.
//! * **`forked` on an own declaration is accepted either as `forked:false` or as absent** (C-1
//!   says a *copied* declaration carries `forked:true`; it does not pin the own case). What is
//!   pinned is `forked != true` and `definitions == "own"`. Cells 1 and 13.
//! * **The `ontology` block's `counts` keeps the four custom counts** (OW-14: *"the ontology
//!   block's own counts stay the four custom counts"*), so `instances` is **not** in it. Cell 1.
//! * **T-OW-50's dirty-flag half is not observable from the wire.** The export must not clear
//!   the dirty flag (H-9); nothing served exposes that flag, and a source census is out of a
//!   TestWriter's brief. Cell 1 asserts the observable half only (the wiki read is unchanged
//!   across an export) and the report names the residual.
//! * **The `versions` log is carried (reading 1, resolved by OW-S2b).** OW-14's literal
//!   block omits it, while OW-15 says *"the restored `versions` log is the artifact's
//!   (bounded at 256)"*. It **is carried**, bounded at 256: a cell asserts three declaration
//!   entries on an annotated wiki, every entry naming the wiki, and the 256-entry window;
//!   omitting it would lose the declaration history a restore takes from the artifact.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use futures::StreamExt;
use serde_json::{json, Value};

use gnosis::ontology::{OntologyEntity, OntologyIdentity, MAX_VERSION_ENTRIES};
use gnosis::relate::{ExportItem, ExportQuery, RelateStore};
use gnosis::{DocumentId, Edge, EdgeKind, Graph, Node, NodeId, NodeKind};

// ---------------------------------------------------------------------------------------------
// Constants pinned by the record
// ---------------------------------------------------------------------------------------------

/// The spawned bin's fixed transport hand-over prefix.
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";
const SCHEMA_VERSION: i64 = 1;
const ID_FORMAT: &str = "opaque-string-v1";

/// §6.1 / §7.1 — **no route moves**: the export keeps row 45 (index 44) and the table stays 47
/// rows after stage 1's appended per-wiki read (row 47).
const ROW_COUNT: usize = 47;
const EXPORT_ROW: &str = "GET /wikis/:id/export";
const EXPORT_ROW_INDEX: usize = 44;

/// OW-5 / OW-16 / §5.1: the store-level format every wiki body and every export block serves.
const REGISTRY_SCHEMA_VERSION: i64 = 4;

/// OW-14: the block's key set (snake_case — WX-5(v)'s stated divergence from `GET /ontology`).
const BLOCK_KEYS: [&str; 12] = [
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
];

/// OW-14: the block's own counts stay the **four custom counts** (instances are not one).
const BLOCK_COUNT_KEYS: [&str; 4] = [
    "node_types",
    "relationship_types",
    "properties",
    "constraints",
];

/// OW-14 / §7.1: the item-kind census goes **2 → 3**.
const ITEM_KINDS: [&str; 3] = ["document", "fact", "instance"];

/// WX-7: `limit` is 1..=100, default 50.
const LIMIT_MAX: u64 = 100;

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

/// The smallest graph the CRUD family accepts: one content node `n1`, its `DocHead` and its
/// `DocEnd`. It is how a node identity (`documentId` + `nodeId`) is made to exist so the
/// instance routes have something to annotate.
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

/// OW-5's three-step normalisation, re-derived from the contract (the rule is contract; the id
/// is not). `wiki_term` is the derived wire spelling of a wiki id.
fn is_simple_term(s: &str) -> bool {
    !s.is_empty()
        && s.split('_').all(|seg| {
            !seg.is_empty()
                && seg
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

fn normalise_term(wiki_id: &str) -> String {
    let lower = wiki_id.to_lowercase();
    if is_simple_term(&lower) {
        return lower;
    }
    let mut out = String::with_capacity(lower.len());
    for c in lower.chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    while out.contains("__") {
        out = out.replace("__", "_");
    }
    out.trim_matches('_').to_string()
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
            .timeout(Duration::from_secs(60))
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

    /// The document read is a **GET carrying its id in the F2 body** (§14.2 row 2).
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

    /// Give a document a node `n1` so an instance route has a node identity to annotate.
    async fn with_node(&self, doc: &str) {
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
                    "title": format!("notes {doc}"),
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

    // -- the ontology surface (OW-8/OW-9's args) ----------------------------------------------

    async fn declare_type(&self, wiki: &str, entity: &str, name: &str) -> Resp {
        let body = envelope(
            "declareOntologyType",
            json!({ "caller": "user:alice", "wikiId": wiki, "entity": entity, "name": name }),
        );
        self.post("/ontology/types", &body).await
    }

    async fn declare_property(
        &self,
        wiki: &str,
        entity: &str,
        type_name: &str,
        name: &str,
        value_type: &str,
    ) -> Resp {
        let body = envelope(
            "declareOntologyProperty",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "entity": entity,
                "type": type_name,
                "name": name,
                "valueType": value_type,
                "required": false,
                "default": null
            }),
        );
        self.post("/ontology/properties", &body).await
    }

    async fn declare_constraint(
        &self,
        wiki: &str,
        entity: &str,
        type_name: &str,
        property: &str,
        kind: &str,
    ) -> Resp {
        let body = envelope(
            "declareOntologyConstraint",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "entity": entity,
                "type": type_name,
                "property": property,
                "kind": kind
            }),
        );
        self.post("/ontology/constraints", &body).await
    }

    async fn assign_instance(
        &self,
        doc: &str,
        node: &str,
        type_name: &str,
        properties: Value,
    ) -> Resp {
        let body = envelope(
            "assignOntologyInstance",
            json!({
                "caller": "user:alice",
                "documentId": doc,
                "nodeId": node,
                "entity": "node",
                "type": type_name,
                "properties": properties
            }),
        );
        self.post("/ontology/instances", &body).await
    }

    // -- the reads under test ----------------------------------------------------------------

    async fn wiki_ontology(&self, wiki: &str) -> Resp {
        self.get(&format!("/wikis/{wiki}/ontology")).await
    }

    async fn store_ontology(&self) -> Resp {
        self.get("/ontology").await
    }

    async fn instances(&self, wiki: &str, type_name: &str) -> Resp {
        self.get(&format!(
            "/ontology/instances?wikiId={wiki}&type={type_name}&page=1&pageSize={LIMIT_MAX}"
        ))
        .await
    }

    async fn export(&self, wiki: &str, query: &str) -> Resp {
        let sep = if query.is_empty() { "" } else { "?" };
        self.get(&format!("/wikis/{wiki}/export{sep}{query}")).await
    }

    async fn export_page(&self, wiki: &str, query: &str) -> Value {
        page_of(&self.export(wiki, query).await)
    }

    /// A cold-start walk at `limit`, following the item-ordinal cursor to `complete`.
    async fn walk(&self, wiki: &str, limit: u64) -> (Vec<Value>, Vec<Value>) {
        let mut items = Vec::new();
        let mut pages = Vec::new();
        let mut query = format!("limit={limit}");
        for _ in 0..200 {
            let page = self.export_page(wiki, &query).await;
            items.extend(items_of(&page));
            let complete = page["complete"]
                .as_bool()
                .unwrap_or_else(|| panic!("WX-4: `complete` is a boolean: {page}"));
            let next = page
                .get("cursor")
                .and_then(Value::as_str)
                .map(str::to_string);
            pages.push(page);
            if complete {
                break;
            }
            let cursor = next.unwrap_or_else(|| {
                panic!("WX-7: an incomplete page carries a resume cursor: {query}")
            });
            query = format!("limit={limit}&cursor={cursor}");
        }
        (items, pages)
    }

    /// `GET /changes?since=0` → `(head, [(cursor, kind), …])`. The feed never ends, so this reads
    /// its first frame block(s) and drops the stream.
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
        for _ in 0..4 {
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

/// WX-1/WX-10: the export is a **plain-JSON read** — `application/json` exactly, no F2 envelope.
fn page_of(r: &Resp) -> Value {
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
    for field in ["schemaVersion", "idFormat", "payload", "resultVersion"] {
        assert!(
            v.get(field).is_none(),
            "WX-1/WX-10: the export carries no envelope member `{field}`; body: {}",
            r.body
        );
    }
    v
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
    w
}

/// WX-4: the cursor is `"<watermark>:<ordinal>"`; returns `(raw, ordinal)`.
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

/// OW-14: `ontology_version` is **required** on every page, a number, and **equal** to the block's
/// `version` (the producer's own invariant).
fn ontology_version_of(page: &Value) -> u64 {
    let block = ontology_block(page);
    let v = page
        .get("ontology_version")
        .unwrap_or_else(|| {
            panic!(
                "OW-14: every export page carries a required `ontology_version` beside \
                 `watermark`; page: {page}"
            )
        })
        .as_u64()
        .unwrap_or_else(|| {
            panic!(
                "OW-14: `ontology_version` is the per-wiki `ontology.version` number; page: {page}"
            )
        });
    assert_eq!(
        json!(v),
        block["version"],
        "OW-14: `ontology_version` and the block's `version` must be equal inside one page; \
         page: {page}"
    );
    v
}

fn ontology_block(page: &Value) -> &Value {
    page.get("ontology").unwrap_or_else(|| {
        panic!("WX-5(v)/OW-14: every export page carries an `ontology` block; page: {page}")
    })
}

fn kind_of(item: &Value) -> String {
    item.get("kind")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("WX-5: every item carries a `kind`: {item}"))
        .to_string()
}

fn kinds_of(items: &[Value]) -> Vec<String> {
    items.iter().map(kind_of).collect()
}

/// A **known** item's stable identity, per the family's own key: `document_id`, `fact_key`, and
/// (OW-14) `(entity, type, documentId, nodeId|edgeKey)` for an instance.
fn known_identity(item: &Value) -> Option<String> {
    match kind_of(item).as_str() {
        "document" => Some(format!(
            "document:{}",
            item.pointer("/document/document_id")
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("WX-5: a document item carries its id: {item}"))
        )),
        "fact" => Some(format!(
            "fact:{}",
            item.pointer("/fact/fact_key")
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("WX-5: a fact item carries its key: {item}"))
        )),
        "instance" => {
            let entity = item["entity"]
                .as_str()
                .unwrap_or_else(|| panic!("OW-14: an instance item carries `entity`: {item}"));
            let type_name = item["type"]
                .as_str()
                .unwrap_or_else(|| panic!("OW-14: an instance item carries `type`: {item}"));
            let tail = match item.get("identity") {
                Some(id) => match (id.get("documentId"), id.get("edgeKey")) {
                    (Some(d), _) => format!(
                        "{}/{}",
                        d.as_str()
                            .unwrap_or_else(|| panic!("OW-14: `identity.documentId` is a string: {item}")),
                        id.get("nodeId")
                            .and_then(Value::as_str)
                            .unwrap_or_else(|| panic!(
                                "OW-14: a node instance carries `identity.{{documentId,nodeId}}`: {item}"
                            ))
                    ),
                    (None, Some(e)) => format!(
                        "edge/{}",
                        e.as_str()
                            .unwrap_or_else(|| panic!("OW-14: `identity.edgeKey` is a string: {item}"))
                    ),
                    _ => panic!("OW-14: an instance identity is `{{documentId,nodeId}}` or `{{edgeKey}}`: {item}"),
                },
                None => panic!("OW-14: an instance item carries `identity`: {item}"),
            };
            Some(format!("instance:{entity}:{type_name}:{tail}"))
        }
        _ => None,
    }
}

/// Every **known** identity, in stream order. An **unknown** kind is skipped, never a failure —
/// this is the consumer obligation of WX-5/WX-11(e), exercised by cell 7.
fn decoded_identities(items: &[Value]) -> Vec<String> {
    items.iter().filter_map(known_identity).collect()
}

/// The strict form: the real stream must carry only the three landed kinds.
fn identities_of(items: &[Value]) -> Vec<String> {
    items.iter()
        .map(|i| {
            known_identity(i).unwrap_or_else(|| {
                panic!(
                    "OW-14/§7.1: the produced stream carries only {ITEM_KINDS:?}; got kind {:?} in {i}",
                    kind_of(i)
                )
            })
        })
        .collect()
}

fn keys_of(v: &Value) -> BTreeSet<String> {
    v.as_object()
        .unwrap_or_else(|| panic!("an object was expected: {v}"))
        .keys()
        .cloned()
        .collect()
}

fn strings(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// An **applied** declaration: the mutating F2 payload with `resultVersion:2` and a decimal token.
fn applied(r: &Resp) -> Value {
    assert_eq!(r.status, 200, "a declaration is 200; body: {}", r.body);
    let v = r.json();
    assert_eq!(
        v["payload"]["resultVersion"],
        json!(2),
        "§3.2: a mutating ontology result is resultVersion 2; body: {}",
        r.body
    );
    assert!(
        v["payload"]["commitToken"].is_string(),
        "§3.2: an applied declaration carries a commitToken; body: {}",
        r.body
    );
    v["payload"]["result"].clone()
}

fn type_names(body: &Value, key: &str) -> Vec<String> {
    body[key]
        .as_array()
        .unwrap_or_else(|| panic!("`{key}` is an array: {body}"))
        .iter()
        .map(|d| {
            d["name"]
                .as_str()
                .unwrap_or_else(|| panic!("a declaration carries `name`: {d}"))
                .to_string()
        })
        .collect()
}

// -- fixtures that build a wiki with all three item families --------------------------------

/// A wiki: `n` documents each carrying node `n1` (so instances can be assigned).
async fn seed_documents(s: &Server, wiki: &str, n: usize) -> Vec<String> {
    let mut ids = Vec::new();
    for i in 1..=n {
        let id = s.create_document(wiki, &format!("doc {i}")).await;
        s.with_node(&id).await;
        ids.push(id);
    }
    ids
}

// =============================================================================================
// OW-14 — the block is **this wiki's** registry, not the store's summary
// =============================================================================================

/// **OW-14 / INV-OW-9 / WX-5(v).**
///
/// The `ontology` member of `GET /wikis/:id/export` is the **wiki's own registry**, in the
/// export's own **snake_case** head: `version`, `registry_schema_version: 4`, `wiki_id`,
/// `wiki_term`, the derived `definitions` marker, `valid`/`errors`, the four declaration arrays
/// and the four **custom** counts. It is **not** the store's summary: two wikis each declare one
/// type, so the store read counts **two copies** while each block counts **one** — the block
/// that says two would be the store's.
///
/// `valid`/`errors` are the wiki's, taken through the non-mutating read (H-9). T-OW-50's dirty-flag
/// half is **not** observable from the wire (see the header); the observable half is asserted:
/// two exports leave the wiki read's `valid`, `errors`, `version` and `counts` untouched.
#[tokio::test]
async fn ow14_the_export_block_is_this_wikis_registry_not_the_stores_summary() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;
    let b = s.create_wiki("beta").await;

    applied(&s.declare_type(&a, "node", "Claim").await);
    applied(&s.declare_type(&b, "node", "Finding").await);

    let wiki_read_before = s.wiki_ontology(&a).await.json();
    let page = s.export_page(&a, "").await;
    let block = ontology_block(&page).clone();

    // The block's key set is the contract's, in the export's snake_case spelling.
    let keys = keys_of(&block);
    for key in BLOCK_KEYS {
        assert!(
            keys.contains(key),
            "OW-14: the block carries `{key}`; got {keys:?} in: {block}"
        );
    }
    assert!(
        !keys.contains("registrySchemaVersion") && !keys.contains("nodeTypes"),
        "WX-5(v)/§6.2: the block is the export's own snake_case head — never `GET /ontology`'s \
         camelCase body; got {keys:?} in: {block}"
    );

    assert_eq!(
        block["wiki_id"],
        json!(a),
        "OW-14: the block names the wiki it describes; block: {block}"
    );
    assert_eq!(
        block["wiki_term"],
        json!(normalise_term(&a)),
        "OW-5/OW-14: the block carries the wiki's normalised term; block: {block}"
    );
    assert_eq!(
        block["registry_schema_version"],
        json!(REGISTRY_SCHEMA_VERSION),
        "OW-14/§5.1: the block serves the store-level format — 4; block: {block}"
    );

    // Version and counts are the **wiki's**, read back through the per-wiki read.
    assert_eq!(
        block["version"], wiki_read_before["version"],
        "OW-14: the block's `version` is this wiki's ontology version; block: {block}, \
         wiki read: {wiki_read_before}"
    );
    assert_eq!(
        block["version"],
        json!(1),
        "OW-1/OW-3: one applied declaration puts this wiki at version 1; block: {block}"
    );
    assert_eq!(
        keys_of(&block["counts"]),
        strings(&BLOCK_COUNT_KEYS),
        "OW-14: the block's `counts` stays the four custom counts (instances are not one of \
         them); block: {block}"
    );
    assert_eq!(
        block["counts"]["node_types"],
        json!(1),
        "OW-14: this wiki holds exactly its own type; block: {block}"
    );

    // ... and the store's summary is the copy sum: `counts` ≠ the block, which is the whole point.
    let store = s.store_ontology().await.json();
    assert_eq!(
        store["counts"]["nodeTypes"],
        json!(2),
        "OW-7/C-6: the store counts **copies** — two wikis, two copies; store: {store}"
    );
    assert_ne!(
        block["counts"]["node_types"], store["counts"]["nodeTypes"],
        "OW-14: the block must not be the store's summary — the store says {} copies, the block \
         says {}; block: {block}",
        store["counts"]["nodeTypes"], block["counts"]["node_types"]
    );

    // `valid`/`errors` are the wiki's (H-9's non-mutating snapshot), and the export leaves the
    // observable registry state untouched.
    assert_eq!(
        block["valid"], wiki_read_before["valid"],
        "OW-14/H-9: the block carries the wiki's validity snapshot; block: {block}"
    );
    assert_eq!(
        block["errors"], wiki_read_before["errors"],
        "OW-14/H-9: the block carries the wiki's error list; block: {block}"
    );

    // Fresh store, every declaration authored here (no fork) ⇒ `definitions:"own"`, and no
    // declaration is flagged `forked:true` (C-1).
    assert_eq!(
        block["definitions"],
        json!("own"),
        "C-1/OW-14: `definitions` is `\"own\"` iff no declaration carries `forked:true`; \
         block: {block}"
    );
    for d in block["node_types"]
        .as_array()
        .unwrap_or_else(|| panic!("`node_types` is an array: {block}"))
    {
        assert_ne!(
            d.get("forked"),
            Some(&json!(true)),
            "C-1: a declaration authored in this wiki is never flagged `forked:true`; {d}"
        );
    }

    // Two exports, and the wiki read they are measured against, agree: an export neither
    // revalidates nor rewrites anything the read serves.
    let _second = s.export_page(&a, "").await;
    let wiki_read_after = s.wiki_ontology(&a).await.json();
    for key in ["version", "valid", "errors", "counts"] {
        assert_eq!(
            wiki_read_before[key], wiki_read_after[key],
            "WX-2/OW-14/H-9: an export leaves the wiki's `{key}` untouched; before: {}, after: {}",
            wiki_read_before[key], wiki_read_after[key]
        );
    }
}

// =============================================================================================
// OW-14 — two wikis with different vocabularies export different blocks
// =============================================================================================

/// **OW-14 / INV-OW-9.** Each wiki's block describes *that* wiki: A declares `Alpha` (node) with
/// no property; B declares `Beta` (relationship) with a property. The two blocks differ in
/// `wiki_id`, `wiki_term`, `version`, the declaration arrays and the counts — and neither
/// contains the other's declaration name. A block that carried the store's summary would be
/// identical for both, which is the red this cell catches.
#[tokio::test]
async fn ow14_two_wikis_with_different_vocabularies_export_different_blocks() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;
    let b = s.create_wiki("beta").await;

    applied(&s.declare_type(&a, "node", "Alpha").await);
    applied(&s.declare_type(&b, "relationship", "Beta").await);
    applied(
        &s.declare_property(&b, "relationship", "Beta", "weight", "int")
            .await,
    );

    let block_a = ontology_block(&s.export_page(&a, "").await).clone();
    let block_b = ontology_block(&s.export_page(&b, "").await).clone();

    assert_ne!(
        block_a, block_b,
        "OW-14: two wikis with different vocabularies cannot export one block; A: {block_a}, \
         B: {block_b}"
    );
    assert_eq!(
        type_names(&block_a, "node_types"),
        vec!["Alpha".to_string()],
        "OW-14: A's block carries A's node type; block: {block_a}"
    );
    assert!(
        type_names(&block_a, "relationship_types").is_empty(),
        "OW-14: A declared no relationship type; block: {block_a}"
    );
    assert_eq!(
        type_names(&block_b, "relationship_types"),
        vec!["Beta".to_string()],
        "OW-14: B's block carries B's relationship type; block: {block_b}"
    );
    assert!(
        type_names(&block_b, "node_types").is_empty(),
        "OW-14: B declared no node type; block: {block_b}"
    );
    assert_eq!(
        block_a["counts"]["node_types"],
        json!(1),
        "OW-14: A's copy count is one; block: {block_a}"
    );
    assert_eq!(
        block_a["counts"]["relationship_types"],
        json!(0),
        "OW-14: A holds no relationship copy; block: {block_a}"
    );
    assert_eq!(
        block_b["counts"]["relationship_types"],
        json!(1),
        "OW-14: B holds one relationship copy; block: {block_b}"
    );
    assert_eq!(
        block_b["counts"]["properties"],
        json!(1),
        "OW-14: B holds one property copy; block: {block_b}"
    );
    assert_ne!(
        block_a["wiki_id"], block_b["wiki_id"],
        "OW-14: each block names its own wiki"
    );
    assert_ne!(
        block_a["wiki_term"], block_b["wiki_term"],
        "OW-5: two wikis export two different terms"
    );
}

// =============================================================================================
// OW-14 — a declaration lands in the *next* export, never in the old artifact
// =============================================================================================

/// **OW-14 / WX-8 (G5) / WX-3's N-1 correction.**
///
/// An export is a **value**: a declaration made after it changes the **next** export's block
/// (`version` +1, the new name appears, the counts move) and leaves the already-taken artifact's
/// block exactly as it was. The declaration writes **no** `:Change` row, so `watermark` stands
/// still while `ontology_version` — and therefore the two-token pair — moves; that is the honest
/// form of the export review's N-1 correction, and a consumer that only checked `watermark`
/// would splice two different vocabularies into one artifact.
#[tokio::test]
async fn ow14_a_declaration_after_an_export_changes_the_next_block_and_not_the_old_artifact() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;

    applied(&s.declare_type(&a, "node", "First").await);

    let first = s.export_page(&a, "").await;
    let first_block = ontology_block(&first).clone();
    let first_watermark = watermark_of(&first);
    let first_ontology_version = ontology_version_of(&first);
    assert_eq!(
        type_names(&first_block, "node_types"),
        vec!["First".to_string()],
        "OW-14: the first artifact carries what existed at its read; block: {first_block}"
    );

    applied(&s.declare_type(&a, "node", "Second").await);

    let second = s.export_page(&a, "").await;
    let second_block = ontology_block(&second).clone();
    assert_eq!(
        type_names(&second_block, "node_types"),
        vec!["First".to_string(), "Second".to_string()],
        "OW-14/WX-8: a declaration is a change to the store's vocabulary and must change the \
         next block; block: {second_block}"
    );
    assert_eq!(
        second_block["version"],
        json!(first_block["version"].as_u64().expect("a version") + 1),
        "OW-14: the next block's version moves by one; first: {first_block}, second: {second_block}"
    );
    assert_eq!(
        second_block["counts"]["node_types"],
        json!(2),
        "OW-14: the next block's copy count moves; block: {second_block}"
    );
    assert_eq!(
        watermark_of(&second),
        first_watermark,
        "WX-3 (N-1)/OW-6: a declaration writes no change row, so `watermark` stands still; \
         first: {first_watermark}, second: {}",
        watermark_of(&second)
    );
    assert_ne!(
        ontology_version_of(&second),
        first_ontology_version,
        "OW-14/H-2: a declaration moves the second token, which is what a consumer's pair \
         comparison detects"
    );

    // The old artifact is a value taken before the write: it does not acquire the new name.
    assert!(
        type_names(&first_block, "node_types") == vec!["First".to_string()],
        "OW-14: the already-taken artifact is not retroactively changed; block: {first_block}"
    );
    assert_eq!(
        first_block["version"], first["ontology"]["version"],
        "OW-14: the artifact keeps its own block; artifact: {first}"
    );
}

// =============================================================================================
// OW-15 / §6.1 — a wiki with annotations exports `kind:"instance"` items
// =============================================================================================

/// **OW-15 / OW-14 (C-5) / §7.1.** A wiki with one annotation exports one `kind:"instance"`
/// item carrying the **entity**, the **type**, the **identity** (`{documentId,nodeId}`), the
/// **properties** map and the **wiki id** — the landed instance item shape plus the wiki, as
/// OW-14 spells it. The head's `counts` gains `instances`, and it is this wiki's number.
#[tokio::test]
async fn ow15_a_wiki_with_annotations_exports_instance_items() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    applied(
        &s.declare_property(&a, "node", "Person", "email", "string")
            .await,
    );

    let doc = s.create_document(&a, "notes").await;
    s.with_node(&doc).await;
    applied(
        &s.assign_instance(&doc, "n1", "Person", json!({ "email": "a@b" }))
            .await,
    );

    let page = s.export_page(&a, "").await;
    let items = items_of(&page);
    let instances: Vec<&Value> = items.iter().filter(|i| kind_of(i) == "instance").collect();
    assert_eq!(
        instances.len(),
        1,
        "OW-14: one annotation is one `instance` item; page: {page}"
    );
    let item = instances[0];

    assert_eq!(
        item["entity"],
        json!("node"),
        "OW-14: the instance item carries its entity; item: {item}"
    );
    assert_eq!(
        item["type"],
        json!("Person"),
        "OW-14: the instance item carries its type; item: {item}"
    );
    assert_eq!(
        item["identity"]["documentId"],
        json!(doc),
        "OW-14: the instance item carries the document; item: {item}"
    );
    assert_eq!(
        item["identity"]["nodeId"],
        json!("n1"),
        "OW-14: the instance item carries the node; item: {item}"
    );
    assert_eq!(
        item["properties"],
        json!({ "email": "a@b" }),
        "OW-14: the instance item carries the annotation's properties; item: {item}"
    );
    assert_eq!(
        item["wikiId"],
        json!(a),
        "OW-14: the instance item carries the wiki (the read's own argument, now on the item); \
         item: {item}"
    );
    assert_ne!(
        item.get("forked"),
        Some(&json!(true)),
        "OW-14: `forked` is optional on an instance item; an authored annotation is not inherited; \
         item: {item}"
    );

    // The head's `counts` gains `instances` (OW-14) beside the landed two, and it is this wiki's.
    assert_eq!(
        keys_of(&page["counts"]),
        strings(&["documents", "facts", "instances"]),
        "OW-14: `counts` gains `instances` beside the landed `documents`/`facts`; page: {page}"
    );
    assert_eq!(
        page["counts"]["instances"],
        json!(1),
        "OW-14: this wiki's instance count; page: {page}"
    );
    assert_eq!(
        page["counts"]["documents"],
        json!(1),
        "WX-11(d): `counts` describes the wiki, not the page; page: {page}"
    );
}

// =============================================================================================
// OW-15 / OW-9 — the instance items agree with `GET /ontology/instances` in set and order
// =============================================================================================

/// **OW-15 / OW-9 / OW-14's pinned order.**
///
/// The export's instance items for a type are the **same set** and the **same order** as
/// `GET /ontology/instances?wikiId=…&type=…`: the export reads through the per-wiki accessor, so
/// it cannot disagree with the read. OW-14 pins `(entity, type, documentId, nodeId|edgeKey)`;
/// within one entity and one type that reduces to `(documentId, nodeId)` ascending in the store's
/// string order, which the cell also asserts against the ids it created (sorted as strings).
#[tokio::test]
async fn ow15_the_instance_items_agree_with_the_instance_read_in_set_and_order() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    let docs = seed_documents(&s, &a, 3).await;
    for doc in &docs {
        applied(&s.assign_instance(doc, "n1", "Person", json!({})).await);
    }

    let page = s.instances(&a, "Person").await;
    assert_eq!(
        page.status, 200,
        "OW-9: the instance read is 200: {}",
        page.body
    );
    let read = page.json();
    let read_identities: Vec<String> = read["items"]
        .as_array()
        .unwrap_or_else(|| panic!("§3.7: the page carries `items`; body: {}", page.body))
        .iter()
        .map(|i| {
            format!(
                "{}/{}",
                i["identity"]["documentId"].as_str().expect("a documentId"),
                i["identity"]["nodeId"].as_str().expect("a nodeId")
            )
        })
        .collect();
    assert_eq!(
        read_identities.len(),
        3,
        "OW-9: three annotations in this wiki; read: {read}"
    );

    let items = items_of(&s.export_page(&a, "").await);
    let exported: Vec<String> = items
        .iter()
        .filter(|i| kind_of(i) == "instance")
        .map(|i| {
            assert_eq!(
                i["entity"],
                json!("node"),
                "OW-14: one entity in this cell; item: {i}"
            );
            assert_eq!(
                i["type"],
                json!("Person"),
                "OW-14: one type in this cell; item: {i}"
            );
            format!(
                "{}/{}",
                i.pointer("/identity/documentId")
                    .and_then(Value::as_str)
                    .expect("an identity documentId"),
                i.pointer("/identity/nodeId")
                    .and_then(Value::as_str)
                    .expect("an identity nodeId")
            )
        })
        .collect();

    assert_eq!(
        exported, read_identities,
        "OW-14/OW-9: the export's instance items are the per-wiki read's items — same set, same \
         order; export: {exported:?}, read: {read_identities:?}"
    );

    let mut sorted_docs: Vec<String> = docs.iter().map(|d| format!("{d}/n1")).collect();
    sorted_docs.sort();
    assert_eq!(
        exported, sorted_docs,
        "OW-14: instances are ordered `(entity, type, documentId, nodeId)` — string order within \
         the pair; export: {exported:?}, expected: {sorted_docs:?}"
    );
}

// =============================================================================================
// OW-15 — a wiki with no annotations carries no instance items
// =============================================================================================

/// **OW-15 / §6.1 / WX-5.** A wiki with documents and a fact but no annotation carries **no**
/// `instance` item at all (the kind is additive: absent, not empty), and its `counts.instances`
/// is zero. An empty wiki is still a `200` with `items: []` and `complete: true` (WX-5).
#[tokio::test]
async fn ow15_a_wiki_with_no_annotations_carries_no_instance_items() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;

    let docs = seed_documents(&s, &a, 2).await;
    s.create_fact(&a, &docs[0], "f1", "value").await;

    let (items, pages) = s.walk(&a, LIMIT_MAX).await;
    let kinds = kinds_of(&items);
    assert!(
        !kinds.iter().any(|k| k == "instance"),
        "OW-15: a wiki with no annotation carries no instance item; kinds: {kinds:?}"
    );
    assert_eq!(
        kinds.iter().filter(|k| *k == "document").count(),
        2,
        "WX-5: the documents still travel; kinds: {kinds:?}"
    );
    assert_eq!(
        kinds.iter().filter(|k| *k == "fact").count(),
        1,
        "WX-5: the facts still travel; kinds: {kinds:?}"
    );
    assert_eq!(
        pages[0]["counts"]["instances"],
        json!(0),
        "OW-14: `counts.instances` is zero for a wiki with no annotation; page: {}",
        pages[0]
    );

    // An empty wiki: `200`, `items: []`, `complete: true`, no instance kind invented.
    let b = s.create_wiki("beta").await;
    let page = s.export_page(&b, "").await;
    assert_eq!(
        items_of(&page),
        Vec::<Value>::new(),
        "WX-5: an empty wiki is a 200 with no items; page: {page}"
    );
    assert_eq!(
        page["complete"],
        json!(true),
        "WX-5: an empty wiki is complete on its first page; page: {page}"
    );
    assert_eq!(
        page["counts"]["instances"],
        json!(0),
        "OW-14: no annotations, zero instances; page: {page}"
    );
}

// =============================================================================================
// WX-5 / WX-11(e) / T-EX-18 — an unknown kind is skippable by a consumer
// =============================================================================================

/// **WX-5 / WX-11(e) / T-EX-18.** The item stream is **open by `kind`**: a consumer must ignore
/// an item whose kind it does not recognise, never refuse the page or fail the artifact.
///
/// The producer is authoritative about what it emits, so the unknown kind is injected into a
/// **clone** of a real page (no route can make the engine emit one) and this set's own decoder is
/// asserted to skip it without losing a known item. The real stream is separately asserted to
/// carry only the three landed kinds — so the tolerance is not a licence to ship a fourth.
#[tokio::test]
async fn wx5_an_unknown_kind_is_skippable_by_a_consumer() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    let docs = seed_documents(&s, &a, 2).await;
    s.create_fact(&a, &docs[0], "f1", "v").await;
    applied(&s.assign_instance(&docs[0], "n1", "Person", json!({})).await);

    let real = s.export_page(&a, "").await;
    let real_kinds = kinds_of(&items_of(&real));
    assert_eq!(
        strings(
            real_kinds
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .as_slice()
        ),
        strings(&ITEM_KINDS),
        "§7.1/OW-14: the produced stream carries exactly the three landed kinds; kinds: \
         {real_kinds:?}"
    );

    let known_before = decoded_identities(&items_of(&real));
    assert_eq!(
        known_before.len(),
        items_of(&real).len(),
        "the real page decodes whole; page: {real}"
    );

    // A consumer's view of the same page with a future kind spliced in.
    let mut with_future = real.clone();
    with_future["items"]
        .as_array_mut()
        .expect("an items array")
        .insert(
            0,
            json!({ "kind": "__future_kind__", "payload": { "anything": true } }),
        );

    let known_after = decoded_identities(&items_of(&with_future));
    assert_eq!(
        known_after, known_before,
        "WX-5/WX-11(e)/T-EX-18: an unknown kind is ignored — the known items survive in order \
         and nothing is refused; page: {with_future}"
    );

    // A page whose items are *only* unknown kinds still decodes, to nothing.
    let only_unknown = json!({
        "items": [
            { "kind": "__future_kind__", "payload": {} },
            { "kind": "__another__", "payload": {} }
        ]
    });
    assert!(
        decoded_identities(&items_of(&only_unknown)).is_empty(),
        "WX-11(e): an all-unknown page is not an error — it contributes no known item"
    );
}

// =============================================================================================
// WX-7 / WX-8 — paging with a third kind: limit=1 is the same set and order as one max page
// =============================================================================================

/// **WX-7 / WX-8 / INV-EX-5 (OW-14's third kind).**
///
/// The cursor is an **item ordinal** over one stream, so the three families share it: a walk at
/// `limit=1` yields exactly the items, in exactly the order, of a single `limit=100` page — now
/// with `instance` items in the stream. The family order is OW-14's: documents, then facts, then
/// instances.
#[tokio::test]
async fn wx7_paging_with_three_kinds_yields_one_set_and_one_order() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    let docs = seed_documents(&s, &a, 2).await;
    s.create_fact(&a, &docs[0], "f1", "v").await;
    applied(&s.assign_instance(&docs[0], "n1", "Person", json!({})).await);
    applied(&s.assign_instance(&docs[1], "n1", "Person", json!({})).await);

    let (one_by_one, pages) = s.walk(&a, 1).await;
    let (all_at_once, whole) = s.walk(&a, LIMIT_MAX).await;

    assert_eq!(
        one_by_one, all_at_once,
        "INV-EX-5: the ordinal walk at limit=1 must reproduce the one-page items exactly; \
         pages: {pages:?}, whole: {whole:?}"
    );
    assert_eq!(
        identities_of(&one_by_one),
        identities_of(&all_at_once),
        "WX-7: the same set, in the same order, across the two walks"
    );
    assert_eq!(
        one_by_one.len(),
        5,
        "two documents + one fact + two instances; items: {one_by_one:?}"
    );
    for page in &pages {
        assert!(
            items_of(page).len() <= 1,
            "WX-7: no page carries more than `limit` items; page: {page}"
        );
    }
    assert_eq!(
        whole.len(),
        1,
        "WX-7: five items fit in one max page; pages: {whole:?}"
    );

    // The family order: documents, then facts, then instances (OW-14's pin).
    assert_eq!(
        kinds_of(&one_by_one),
        vec![
            "document".to_string(),
            "document".to_string(),
            "fact".to_string(),
            "instance".to_string(),
            "instance".to_string()
        ],
        "OW-14: instances follow the document and fact families; kinds: {:?}",
        kinds_of(&one_by_one)
    );

    // The last page is complete and carries no cursor; every earlier page carries one.
    for page in &pages[..pages.len() - 1] {
        assert_eq!(
            page["complete"],
            json!(false),
            "WX-7: an intermediate page is not complete; page: {page}"
        );
        assert!(
            cursor_of(page).is_some(),
            "WX-7: an incomplete page carries a resume cursor; page: {page}"
        );
    }
    assert_eq!(
        pages.last().map(|p| p["complete"].clone()),
        Some(json!(true)),
        "WX-7: the terminal page is complete"
    );
    assert!(
        cursor_of(pages.last().expect("a page")).is_none(),
        "WX-7: a complete page carries no resume cursor"
    );
}

// =============================================================================================
// WX-7 / WX-13 — a changed watermark restarts at ordinal 0
// =============================================================================================

/// **WX-7 / WX-13 / WX-11(b).** A cursor whose watermark differs from the freshly-read one
/// **restarts at ordinal 0** with the current watermark — the consumer's "discard and restart"
/// (the divergence WX-13 records: only a *stale watermark* restarts; a malformed cursor is 400).
///
/// The restart is asserted the only way the wire exposes it: the page the stale cursor gets is
/// the **fresh first page** of the new watermark (items *and* the returned ordinal), not the
/// continuation the ordinal named.
#[tokio::test]
async fn wx7_a_changed_watermark_restarts_at_ordinal_zero() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    let docs = seed_documents(&s, &a, 3).await;
    // The third kind is in the stream, so the ordinal space the restart rewinds is the real one.
    applied(&s.assign_instance(&docs[0], "n1", "Person", json!({})).await);

    let first = s.export_page(&a, "limit=2").await;
    let w0 = watermark_of(&first);
    let (stale_cursor, ordinal) = cursor_of(&first).expect("an incomplete first page has a cursor");
    assert_eq!(
        ordinal, 2,
        "WX-4: two items delivered, ordinal 2; page: {first}"
    );

    // A change-rowing write: a fourth document moves the committed head.
    s.create_document(&a, "doc 4").await;

    let fresh = s.export_page(&a, "limit=2").await;
    let w1 = watermark_of(&fresh);
    assert_ne!(
        w1, w0,
        "WX-3: a document write moves the committed watermark; first: {w0}, fresh: {w1}"
    );

    let restarted = s
        .export_page(&a, &format!("limit=2&cursor={stale_cursor}"))
        .await;
    assert_eq!(
        watermark_of(&restarted),
        w1,
        "WX-7: a stale-watermark cursor is answered at the **current** watermark, not the \
         cursor's; page: {restarted}"
    );
    assert_eq!(
        items_of(&restarted),
        items_of(&fresh),
        "WX-7/WX-13: the stale cursor **restarts at ordinal 0** — the page is the fresh first \
         page, not the continuation; restarted: {restarted}, fresh: {fresh}"
    );
    assert_eq!(
        cursor_of(&restarted).map(|(_, o)| o),
        cursor_of(&fresh).map(|(_, o)| o),
        "WX-7: the returned ordinal is the fresh page's own (`limit`), not the stale cursor's; \
         restarted: {restarted}"
    );
}

// =============================================================================================
// WX-8 / INV-EX-3 — the item order is stable across two reads
// =============================================================================================

/// **WX-8 / INV-EX-3.** Nothing time-varying is in the body, so two exports of an unchanged wiki
/// are identical — head, watermark, cursor, counts, `ontology` and items — now with instances and
/// the two-token head. Two cold-start walks at `limit=1` are asserted page-for-page and
/// item-for-item.
#[tokio::test]
async fn wx8_the_item_order_is_stable_across_two_reads() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    applied(
        &s.declare_property(&a, "node", "Person", "email", "string")
            .await,
    );
    let docs = seed_documents(&s, &a, 2).await;
    s.create_fact(&a, &docs[0], "f1", "v").await;
    applied(
        &s.assign_instance(&docs[0], "n1", "Person", json!({ "email": "x" }))
            .await,
    );

    let (items_a, pages_a) = s.walk(&a, 1).await;
    let (items_b, pages_b) = s.walk(&a, 1).await;

    assert_eq!(
        items_a, items_b,
        "WX-8/INV-EX-3: two exports of an unchanged wiki are byte-identical — including the \
         ontology block and the instance items"
    );
    assert_eq!(
        pages_a, pages_b,
        "WX-8: the page heads (watermark, cursor, complete, counts, ontology, \
         ontology_version) are identical too"
    );
    assert_eq!(
        identities_of(&items_a),
        identities_of(&items_b),
        "WX-8: the item order is stable across reads"
    );
    assert!(
        kinds_of(&items_a).iter().any(|k| k == "instance"),
        "OW-14: the stability claim is non-vacuous — the stream carries an instance; kinds: {:?}",
        kinds_of(&items_a)
    );
}

// =============================================================================================
// OW-14 / H-2 — an annotation between two pages moves `ontology_version`, not `watermark`
// =============================================================================================

/// **OW-14 (the H-2 fix) / OW-6 / T-OW-49 / R-OW-12 — the reading taken.**
///
/// *The contract does not move the watermark for an annotation.* OW-6 says an annotation write
/// emits **no `:Change` row and moves no head**; WX-3's N-1 narrowing agrees. The contract's
/// instrument is therefore the **pair**: every page carries `watermark` **and** a required
/// `ontology_version`, two pages may be concatenated only if **both** match, and an annotation
/// landing between them must move `ontology_version` while `watermark` stands still — which is
/// what makes the ordinal splice detectable (`R-OW-12`: a consumer that compares only
/// `watermark` is non-conformant).
///
/// This cell asserts exactly that: watermark unchanged, `ontology_version` changed, and the
/// annotation visible in the stream. It asserts **nothing** about a server-side restart, because
/// the contract puts the check on the consumer.
#[tokio::test]
async fn ow14_an_annotation_between_two_pages_moves_ontology_version_not_watermark() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    let docs = seed_documents(&s, &a, 3).await;
    applied(&s.assign_instance(&docs[0], "n1", "Person", json!({})).await);

    let first = s.export_page(&a, "limit=2").await;
    let w0 = watermark_of(&first);
    let o0 = ontology_version_of(&first);
    let cursor = cursor_of(&first)
        .expect("an incomplete first page has a cursor")
        .0;

    // The write between two pages: an annotation on a document that is *not* on the first page.
    applied(&s.assign_instance(&docs[2], "n1", "Person", json!({})).await);

    let second = s.export_page(&a, &format!("limit=2&cursor={cursor}")).await;

    assert_eq!(
        watermark_of(&second),
        w0,
        "OW-6/WX-3 (N-1): an annotation writes no `:Change` row and moves no head, so \
         `watermark` stands still; first: {w0}, second: {}",
        watermark_of(&second)
    );
    assert_ne!(
        ontology_version_of(&second),
        o0,
        "OW-14/T-OW-49: the annotation must move the **second** token — `ontology_version` — so \
         the pair check (`watermark` **and** `ontology_version`) detects the splice; first: {o0}, \
         second: {}",
        ontology_version_of(&second)
    );

    // Both halves of the obligation: the pair differs, and the annotation is really there.
    let pair_matches = watermark_of(&first) == watermark_of(&second)
        && ontology_version_of(&first) == ontology_version_of(&second);
    assert!(
        !pair_matches,
        "WX-11(b) extended/OW-14: two pages may be concatenated only if **both** tokens match; \
         a consumer comparing the pair must discard and restart here. first: {first}, second: \
         {second}"
    );

    let (items, _) = s.walk(&a, LIMIT_MAX).await;
    assert_eq!(
        items.iter().filter(|i| kind_of(i) == "instance").count(),
        2,
        "OW-15: both annotations are in the artifact after the restart; items: {items:?}"
    );
}

// =============================================================================================
// WX-2 / INV-EX-1 — purity, with instances in the stream
// =============================================================================================

/// **WX-2 / INV-EX-1 (OW-14's instances).**
///
/// A full export walk writes nothing and moves nothing: no document's `revision`/`updated_at`;
/// no `:Change` row; no cursor advance; no registry revalidation visible on any read. The cell is
/// **non-vacuous**: the walk is asserted to carry an `instance` item, so the instance read path
/// (the new one) is on the exercised surface.
#[tokio::test]
async fn wx2_an_export_with_instances_writes_no_change_row_moves_no_cursor_and_no_revision() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    let docs = seed_documents(&s, &a, 2).await;
    s.create_fact(&a, &docs[0], "f1", "v").await;
    applied(&s.assign_instance(&docs[0], "n1", "Person", json!({})).await);

    let revisions_before: Vec<Value> = {
        let mut v = Vec::new();
        for doc in &docs {
            v.push(s.document_result(doc).await["revision"].clone());
        }
        v
    };
    let (head_before, rows_before) = s.changes_head().await;
    let wiki_before = s.wiki_ontology(&a).await.json();
    let store_before = s.store_ontology().await.json();

    let (items, _pages) = s.walk(&a, 1).await;
    assert!(
        kinds_of(&items).iter().any(|k| k == "instance"),
        "OW-15: the purity claim is exercised with instance items in the stream; kinds: {:?}",
        kinds_of(&items)
    );

    let revisions_after: Vec<Value> = {
        let mut v = Vec::new();
        for doc in &docs {
            v.push(s.document_result(doc).await["revision"].clone());
        }
        v
    };
    assert_eq!(
        revisions_before, revisions_after,
        "WX-2: an export changes no document's `revision`"
    );

    let (head_after, rows_after) = s.changes_head().await;
    assert_eq!(
        head_before, head_after,
        "WX-2: an export advances no cursor — the committed head stands still"
    );
    assert_eq!(
        rows_before.len(),
        rows_after.len(),
        "WX-2/N-EX-4: an export emits no `:Change` row (the closed kind set stays untouched); \
         before: {rows_before:?}, after: {rows_after:?}"
    );
    assert_eq!(
        rows_before, rows_after,
        "WX-2: the feed's rows are unchanged by the export"
    );

    let wiki_after = s.wiki_ontology(&a).await.json();
    assert_eq!(
        wiki_before, wiki_after,
        "WX-2/INV-EX-1: an export does not revalidate the registry — the wiki read is unchanged"
    );
    let store_after = s.store_ontology().await.json();
    assert_eq!(
        store_before, store_after,
        "WX-2/OW-14: the store-level read is unchanged by the export"
    );
}

// =============================================================================================
// OW-14 / OW-15 — the artifact carries what a restore needs (presence and shape only)
// =============================================================================================

/// **OW-14 / OW-15 / §5.7 / T-OW-33, T-OW-34.**
///
/// Stage 3 will restore from this artifact, so the artifact must **carry** the wiki's
/// declarations and its annotations. This cell asserts **presence and shape**, never the restore:
/// the block's declaration arrays carry each declaration's name and definition (a property's
/// `type`, `name`, `value_type`; a constraint's `type`/`property`/`kind`), the block carries the
/// wiki's `wiki_term` and version, and every instance item carries the identity and the
/// properties an import would replay. `forked` is accepted present-or-absent on an own
/// declaration (C-1 pins the *copied* case only).
#[tokio::test]
async fn ow15_the_artifact_carries_what_a_restore_needs() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    applied(
        &s.declare_property(&a, "node", "Person", "email", "string")
            .await,
    );
    applied(
        &s.declare_constraint(&a, "node", "Person", "email", "unique")
            .await,
    );
    let docs = seed_documents(&s, &a, 2).await;
    applied(
        &s.assign_instance(&docs[0], "n1", "Person", json!({ "email": "a@b" }))
            .await,
    );
    applied(&s.assign_instance(&docs[1], "n1", "Person", json!({})).await);

    let page = s.export_page(&a, "").await;
    let block = ontology_block(&page).clone();

    // -- the declarations ----------------------------------------------------------------
    assert_eq!(
        type_names(&block, "node_types"),
        vec!["Person".to_string()],
        "OW-14: the block carries the wiki's node type by name; block: {block}"
    );

    let properties = block["properties"]
        .as_array()
        .unwrap_or_else(|| panic!("OW-14: the block carries a `properties` array: {block}"));
    assert_eq!(
        properties.len(),
        1,
        "OW-14: one property declaration travels; block: {block}"
    );
    let property = &properties[0];
    assert_eq!(
        property["type"],
        json!("Person"),
        "OW-14/OW-15: a property declaration carries its type; property: {property}"
    );
    assert_eq!(
        property["name"],
        json!("email"),
        "OW-14/OW-15: a property declaration carries its name; property: {property}"
    );
    assert_eq!(
        property["value_type"],
        json!("string"),
        "OW-14/OW-15/§5.7: the **definition** travels — the value type is what distinguishes \
         `Person.email` in one wiki from `Person.email` in another; property: {property}"
    );
    assert!(
        property.get("required").is_some(),
        "OW-14/OW-15: the declaration's `required` travels with it; property: {property}"
    );

    let constraints = block["constraints"]
        .as_array()
        .unwrap_or_else(|| panic!("OW-14: the block carries a `constraints` array: {block}"));
    assert_eq!(
        constraints.len(),
        1,
        "OW-14: one constraint declaration travels; block: {block}"
    );
    let constraint = &constraints[0];
    assert_eq!(
        constraint["property"],
        json!("email"),
        "OW-14/OW-15: a constraint declaration carries its property; constraint: {constraint}"
    );
    assert_eq!(
        constraint["kind"],
        json!("unique"),
        "OW-14/OW-15: a constraint declaration carries its kind; constraint: {constraint}"
    );
    assert!(
        constraint.get("name").is_some(),
        "OW-14: a constraint declaration carries its served name; constraint: {constraint}"
    );

    // -- the wiki's own tokens (the restore recomputes `wiki_term`, OW-15) ----------------
    assert_eq!(
        block["wiki_id"],
        json!(a),
        "OW-14/OW-15: the artifact names the wiki it restores into; block: {block}"
    );
    assert_eq!(
        block["wiki_term"],
        json!(normalise_term(&a)),
        "OW-14/OW-15: the artifact carries the wiki term the import recomputes; block: {block}"
    );
    assert_eq!(
        block["version"],
        json!(5),
        "OW-14/OW-15: the wiki's registry version is the page's second token, so it counts \
         the three declarations **and** the two annotation writes (the `versions` log stays \
         the declaration log). A declaration-only version could not move for the H-2 cell \
         (T-OW-49), and `ontology_version_of` requires this value to equal \
         `ontology_version`; block: {block}"
    );
    // **OW-S2b (AR2-04)** — the `versions` log is carried, not magic:
    // three declaration entries, all this wiki's, and the same number the per-wiki read serves.
    let versions = block["versions"]
        .as_array()
        .unwrap_or_else(|| panic!("OW-14/OW-15: the block carries its `versions` log: {block}"));
    assert_eq!(
        versions.len(),
        3,
        "OW-15: the `versions` log is the declaration history — three entries, not five; \
         block: {block}"
    );
    for entry in versions {
        assert_eq!(
            entry["wiki_id"],
            json!(a),
            "OW-14: every carried version entry names the wiki; entry: {entry}"
        );
    }
    let wiki_read = s.wiki_ontology(&a).await.json();
    assert_eq!(
        block["version"], wiki_read["version"],
        "OW-14: the block's version is the per-wiki read's version; block: {block}, read: \
         {wiki_read}"
    );
    assert_eq!(
        versions.len(),
        wiki_read["versions"].as_array().map(Vec::len).unwrap_or(0),
        "OW-14: the block carries the same declaration log the per-wiki read serves; block: \
         {block}, read: {wiki_read}"
    );

    // -- the annotations ------------------------------------------------------------------
    let instances: Vec<Value> = items_of(&page)
        .into_iter()
        .filter(|i| kind_of(i) == "instance")
        .collect();
    assert_eq!(
        instances.len(),
        2,
        "OW-14/OW-15: both annotation rows travel; page: {page}"
    );
    for item in &instances {
        assert_eq!(
            item["entity"],
            json!("node"),
            "OW-14: an instance item carries its entity; item: {item}"
        );
        assert_eq!(
            item["type"],
            json!("Person"),
            "OW-14: an instance item carries a type declared in this block — the import's \
             precondition (OW-15); item: {item}"
        );
        assert_eq!(
            item["wikiId"],
            json!(a),
            "OW-15: an instance item's `wikiId` must agree with the imported wiki; item: {item}"
        );
        assert!(
            item.pointer("/identity/documentId").is_some()
                && item.pointer("/identity/nodeId").is_some(),
            "OW-14/OW-15: the annotation's identity travels; item: {item}"
        );
        assert!(
            item.get("properties")
                .map(Value::is_object)
                .unwrap_or(false),
            "OW-14/OW-15: the annotation's properties travel as a map; item: {item}"
        );
    }

    // The one annotated property value is preserved, so a restore can replay it.
    let values: Vec<Value> = items_of(&page)
        .iter()
        .filter(|i| kind_of(i) == "instance")
        .map(|i| i["properties"]["email"].clone())
        .collect();
    assert!(
        values.contains(&json!("a@b")),
        "OW-14/OW-15: an annotation's declared property value travels; values: {values:?}"
    );
}

// =============================================================================================
// §7.1 / §6.1 — the census: kinds 2 → 3, route table still 47
// =============================================================================================

/// **§7.1 / §6.1 / OW-14.**
///
/// The export's item kinds go **2 → 3** (`document`, `fact`, `instance`) and **no route moves**:
/// `route_bijection()` still carries **47** rows and `GET /wikis/:id/export` is still **row 45**
/// (index 44). The head's `counts` gains exactly one member (`instances`) and agrees with the
/// stream.
#[tokio::test]
async fn ow14_the_item_kinds_are_three_and_the_route_table_still_has_47_rows() {
    let s = Server::spawn().await;

    // -- the census (a lib fact; no wire call can observe it) ----------------------------
    let table = gnosis::route_bijection();
    assert_eq!(
        table.len(),
        ROW_COUNT,
        "§6.1/§7.1: the route table keeps 47 rows — the export gains no row for the instance \
         kind"
    );
    assert_eq!(
        table[EXPORT_ROW_INDEX].0, EXPORT_ROW,
        "WX-1/§6.1: the export keeps its position as row 45 (index 44); got {:?}",
        table[EXPORT_ROW_INDEX]
    );

    // -- the kinds -----------------------------------------------------------------------
    let a = s.create_wiki("alpha").await;
    applied(&s.declare_type(&a, "node", "Person").await);
    let docs = seed_documents(&s, &a, 1).await;
    s.create_fact(&a, &docs[0], "f1", "v").await;
    applied(&s.assign_instance(&docs[0], "n1", "Person", json!({})).await);

    let page = s.export_page(&a, "").await;
    let items = items_of(&page);
    let kinds = kinds_of(&items);
    assert_eq!(
        strings(
            kinds
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .as_slice()
        ),
        strings(&ITEM_KINDS),
        "§7.1/OW-14: the export's item kinds are three — document, fact, instance; kinds: \
         {kinds:?}"
    );
    assert_eq!(
        keys_of(&page["counts"]),
        strings(&["documents", "facts", "instances"]),
        "OW-14: the head's `counts` gains exactly `instances` and keeps its two landed members; \
         page: {page}"
    );

    let documents = kinds.iter().filter(|k| *k == "document").count() as u64;
    let facts = kinds.iter().filter(|k| *k == "fact").count() as u64;
    let instances = kinds.iter().filter(|k| *k == "instance").count() as u64;
    assert_eq!(
        page["counts"]["documents"],
        json!(documents),
        "WX-11(d)/INV-EX-5: `counts.documents` agrees with the stream; page: {page}"
    );
    assert_eq!(
        page["counts"]["facts"],
        json!(facts),
        "WX-11(d)/INV-EX-5: `counts.facts` agrees with the stream; page: {page}"
    );
    assert_eq!(
        page["counts"]["instances"],
        json!(instances),
        "OW-14: `counts.instances` agrees with the stream; page: {page}"
    );
    assert_eq!(
        items.len() as u64,
        documents + facts + instances,
        "INV-EX-5: every item is exactly one of the three kinds"
    );
}

// =============================================================================================
// WX-5(v) / §6.2 — the artifact's spellings: a snake_case block, camelCase instance items
// =============================================================================================

/// **WX-5(v) / §6.2 / OW-14 / OW-7.**
///
/// The export's head and its `ontology` block are **snake_case** (`registry_schema_version`,
/// `wiki_id`, `wiki_term`, `node_types`, `relationship_types`) — it does **not** embed
/// `GET /ontology`'s camelCase body, whose keys (`registrySchemaVersion`, `nodeTypes`,
/// `relationshipTypes`, `wikiTerm`, `distinct`, `wikis`) must be absent from the block. The one
/// camelCase island is the **instance item**, whose inner keys keep the landed instance read's
/// spelling (`identity.documentId`, `identity.nodeId`, `wikiId`) — OW-14's literal item shape.
///
/// Reading taken: the block is a projection of its own, so a consumer that points a `GET
/// /ontology` decoder at it is wrong by contract, not by accident.
#[tokio::test]
async fn wx5_the_block_is_snake_case_and_carries_no_store_body_key() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    applied(
        &s.declare_property(&a, "node", "Person", "email", "string")
            .await,
    );
    let docs = seed_documents(&s, &a, 1).await;
    applied(
        &s.assign_instance(&docs[0], "n1", "Person", json!({ "email": "a@b" }))
            .await,
    );

    let page = s.export_page(&a, "").await;
    let block = ontology_block(&page).clone();

    for absent in [
        "registrySchemaVersion",
        "nodeTypes",
        "relationshipTypes",
        "wikiId",
        "wikiTerm",
        "distinct",
        "wikis",
    ] {
        assert!(
            block.get(absent).is_none(),
            "WX-5(v)/OW-7: the block is the export's own snake_case projection and does not \
             embed `GET /ontology`'s body — `{absent}` must be absent; block: {block}"
        );
    }
    for present in [
        "registry_schema_version",
        "node_types",
        "relationship_types",
        "wiki_id",
        "wiki_term",
    ] {
        assert!(
            block.get(present).is_some(),
            "OW-14: the block's snake_case member `{present}` is present; block: {block}"
        );
    }

    // The instance item is the landed read's item shape plus the wiki (OW-14).
    let item = items_of(&page)
        .into_iter()
        .find(|i| kind_of(i) == "instance")
        .expect("the annotation is in the stream");
    for key in ["entity", "type", "identity", "properties", "wikiId"] {
        assert!(
            item.get(key).is_some(),
            "OW-14: the instance item carries `{key}` (the read's item shape plus the wiki); \
             item: {item}"
        );
    }
    assert!(
        item.pointer("/identity/documentId").is_some(),
        "OW-14/§3.7: the instance item's identity is camelCase `{{documentId,nodeId}}`; \
         item: {item}"
    );
}

// =============================================================================================
// OW-S2b — the second-token sandwich (AR2-01)
// =============================================================================================

fn nid(name: &str) -> NodeId {
    NodeId(name.to_string())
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

fn relation_edge(
    kind: EdgeKind,
    source: (DocumentId, NodeId),
    target: (DocumentId, NodeId),
) -> Edge {
    Edge {
        source,
        target,
        kind,
        state: None,
        cross_wiki: false,
        relation_type: None,
    }
}

/// One content node `n1` with its `DocHead`/`DocEnd`, the smallest graph an annotation
/// can address.
fn node_graph(doc: &DocumentId) -> Graph {
    Graph {
        nodes: vec![content_node(doc, "n1")],
        edges: vec![
            relation_edge(
                EdgeKind::DocHead,
                (doc.clone(), nid("ROOT")),
                (doc.clone(), nid("n1")),
            ),
            relation_edge(
                EdgeKind::DocEnd,
                (doc.clone(), nid("n1")),
                (doc.clone(), nid("END")),
            ),
        ],
    }
}

/// A store, one wiki, a `Person` type and one annotated node.
fn annotated_store() -> (RelateStore, gnosis::WikiId, DocumentId) {
    let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
    let wiki = store.create_wiki("sandwich").expect("create wiki").wiki_id;
    store
        .declare_ontology_type_in(&wiki.0, OntologyEntity::Node, "Person")
        .expect("declare Person");
    let doc = store
        .create_document(&wiki, "home", &[], None)
        .expect("create document");
    store
        .update_document_meta(
            &doc.document_id,
            &node_graph(&doc.document_id),
            &[],
            0,
            None,
            None,
        )
        .expect("seed node n1");
    store
        .assign_ontology_instance_scoped(
            OntologyEntity::Node,
            "Person",
            &OntologyIdentity::Node {
                document_id: doc.document_id.0.clone(),
                node_id: "n1".to_string(),
            },
            &BTreeMap::new(),
        )
        .expect("annotate n1");
    (store, wiki, doc.document_id)
}

fn whole_page(limit: u64) -> ExportQuery {
    ExportQuery {
        limit,
        cursor: None,
    }
}

/// **OW-14 / OW-S2b (AR2-01).** The `ontology_version` token is **sandwiched**: it is read
/// before the instance content and again at the tail, and either reading moving means the
/// page retries. The seam stands where an annotation (or declaration) committing after the
/// instance read would: the second reading is one higher. The page must **restart**, never
/// serve the stale `items` under the new token — the exact tear the consumer's cross-page
/// pair check cannot see.
#[test]
fn ow14_the_second_token_is_sandwiched_before_and_after_the_instance_content() {
    let (store, wiki, _doc) = annotated_store();
    let settled = store
        .export_wiki_page(&wiki, &whole_page(100))
        .expect("a still store serves the page");
    assert!(!settled.retry, "the control page is served");
    assert!(
        settled
            .items
            .iter()
            .any(|item| matches!(item, ExportItem::Instance { .. })),
        "the fixture's annotation is in the page under test: {settled:?}"
    );
    assert_eq!(
        settled.ontology_version, settled.ontology.version,
        "OW-14: the token and the block's version agree inside one page"
    );
    let token = settled.ontology_version;

    store.force_export_ontology_move_for_test(gnosis::relate::EXPORT_SNAPSHOT_ATTEMPTS);
    let restarted = store
        .export_wiki_page(&wiki, &whole_page(100))
        .expect("the moved-ontology outcome is a 200-shaped retry page");
    assert!(
        restarted.retry,
        "AR2-01: an ontology write inside the build is a moved window, so the page retries"
    );
    assert!(
        restarted.items.is_empty(),
        "AR2-01: a retry page serves NOTHING — it never pairs the old items with the new token"
    );
    assert!(!restarted.complete, "a retry is never progress");
    assert_eq!(
        restarted.ontology_version, token,
        "the retry page's block/token pair is still the first reading's, advisory only"
    );
    assert_eq!(
        store.export_page_attempts_for_test(),
        gnosis::relate::EXPORT_SNAPSHOT_ATTEMPTS,
        "AR2-01: the bounded retry loop is the only exit — {} attempts ran",
        gnosis::relate::EXPORT_SNAPSHOT_ATTEMPTS
    );
}

// =============================================================================================
// OW-S2b — an idempotent annotation re-assign is still a write (AR2-06)
// =============================================================================================

/// **OW-14 / OW-S2b (AR2-06) — the decision, recorded.** An instance write that finds the
/// row unchanged is still a write: it commits, and the wiki's registry version advances by
/// one. The contract's token-less no-op belongs to **declarations** (`T-OW-3`); an annotation
/// re-assign is not declared idempotent anywhere. §14.14 clause 4 states this, so a consumer
/// that re-applies an annotation restarts rather than assuming stillness.
#[tokio::test]
async fn ow14_an_idempotent_annotation_re_assign_still_moves_the_version() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;
    applied(&s.declare_type(&a, "node", "Person").await);
    applied(
        &s.declare_property(&a, "node", "Person", "email", "string")
            .await,
    );
    let doc = s.create_document(&a, "notes").await;
    s.with_node(&doc).await;
    applied(
        &s.assign_instance(&doc, "n1", "Person", json!({ "email": "a@b" }))
            .await,
    );
    let before = s.wiki_ontology(&a).await.json()["version"]
        .as_u64()
        .expect("a version");

    // The identical re-assign — same identity, same properties.
    applied(
        &s.assign_instance(&doc, "n1", "Person", json!({ "email": "a@b" }))
            .await,
    );
    let after = s.wiki_ontology(&a).await.json()["version"]
        .as_u64()
        .expect("a version");
    assert_eq!(
        after,
        before + 1,
        "AR2-06: an instance write is a write even when the row is unchanged; before {before}, \
         after {after}"
    );
}

// =============================================================================================
// OW-S2b — the version counts annotations while `versions` stays the declaration log (AR2-03)
// =============================================================================================

/// **OW-14 / OW-S2b (AR2-03).** Three declarations and two applied annotation writes put the
/// wiki at **version 5**, while its `versions` log carries **three** entries whose tail is
/// declaration version **3**. The two facts a consumer must not conflate: `version` is a
/// content token (declarations **and** annotations); `versions` is the declaration history.
#[tokio::test]
async fn ow14_the_version_counts_annotations_while_versions_stays_the_declaration_log() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;
    applied(&s.declare_type(&a, "node", "Person").await); // 1
    applied(
        &s.declare_property(&a, "node", "Person", "email", "string")
            .await,
    ); // 2
    applied(&s.declare_type(&a, "node", "Other").await); // 3
                                                         // The annotations must come **after** the last declaration for the tail to
                                                         // precede the token. A declaration after an annotation takes the then-current
                                                         // content version, so the tail would tie again; the separation the contract
                                                         // pins is "version = content token, versions = declaration history", and this
                                                         // is its observable form.
    let docs = seed_documents(&s, &a, 2).await;
    applied(&s.assign_instance(&docs[0], "n1", "Person", json!({})).await); // 4
    applied(&s.assign_instance(&docs[1], "n1", "Person", json!({})).await); // 5

    let body = s.wiki_ontology(&a).await.json();
    let version = body["version"].as_u64().expect("a version");
    let versions = body["versions"].as_array().expect("the versions log");
    assert_eq!(
        version, 5,
        "three declarations + two annotation writes; body: {body}"
    );
    assert_eq!(
        versions.len(),
        3,
        "the log stays the declaration log; body: {body}"
    );
    let tail = versions
        .last()
        .and_then(|entry| entry["version"].as_u64())
        .expect("a tail version");
    assert!(
        tail < version,
        "the tail entry names the last declaration version ({tail}), which precedes the two \
         annotation bumps ({version}); body: {body}"
    );
}

// =============================================================================================
// OW-S2b — the block's `versions` log is carried and bounded (AR2-04)
// =============================================================================================

/// **OW-14/OW-15 / OW-S2b (AR2-04).** The block carries the wiki's `versions` log — a restore
/// takes it from the artifact — bounded at `MAX_VERSION_ENTRIES` (256). After 260 accepted
/// declarations the window holds declaration versions **5..=260**, and the served `version`
/// still reads 260 (no annotation bumped it here).
#[tokio::test]
async fn ow14_the_block_versions_log_is_carried_and_bounded_to_256() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;
    for i in 0..260 {
        applied(&s.declare_type(&a, "node", &format!("Bulk{i}")).await);
    }
    let block = ontology_block(&s.export_page(&a, "").await).clone();
    let versions = block["versions"]
        .as_array()
        .unwrap_or_else(|| panic!("OW-14: the block carries `versions`; block: {block}"));
    assert_eq!(
        versions.len(),
        MAX_VERSION_ENTRIES,
        "OW-15: the log is bounded to the most recent {MAX_VERSION_ENTRIES} entries; block: {block}"
    );
    assert_eq!(
        versions.first().and_then(|entry| entry["version"].as_u64()),
        Some(5),
        "the window starts at the 5th-newest declaration; block: {block}"
    );
    assert_eq!(
        versions.last().and_then(|entry| entry["version"].as_u64()),
        Some(260),
        "the tail is the last declaration; block: {block}"
    );
    assert_eq!(
        block["version"],
        json!(260),
        "no annotation write bumped this wiki; block: {block}"
    );
    for entry in versions {
        assert_eq!(
            entry["wiki_id"],
            json!(a),
            "OW-14: every carried log entry names the wiki; entry: {entry}"
        );
    }
}

// =============================================================================================
// OW-S2b — orphan annotations travel and the block says so (AR2-08)
// =============================================================================================

/// **OW-15 / OW-S2b (AR2-08) — the orphan decision, recorded.** An annotation whose identity
/// no longer exists (a hand-edited out-of-band node delete) is still a row under the type's
/// label, so it **travels** in the artifact as an `instance` item; the block's non-mutating
/// §6.4 snapshot reports the wiki **`valid:false`** with the orphan finding. It is never
/// silently dropped: the restore (stage 3) will refuse or re-point it against the target,
/// and until then the artifact states the inconsistency.
#[test]
fn ow15_an_orphan_annotation_travels_and_the_block_is_invalid() {
    let (store, wiki, doc) = annotated_store();
    {
        let mut c = store.engine().connection().expect("a connection");
        c.query(&format!(
            "MATCH (n:N {{doc_id: '{}', node_id: 'n1'}}) DELETE n",
            doc.0
        ))
        .expect("the hand-edit removes the node behind the annotation");
    }
    // A committed declaration dirties the registry, so the export's non-mutating snapshot
    // runs the §6.4 sweep and sees the orphan.
    store
        .declare_ontology_type_in(&wiki.0, OntologyEntity::Node, "Probe")
        .expect("declare Probe");

    let page = store
        .export_wiki_page(&wiki, &whole_page(100))
        .expect("the export serves the page");
    let instances: Vec<&ExportItem> = page
        .items
        .iter()
        .filter(|item| matches!(item, ExportItem::Instance { .. }))
        .collect();
    assert_eq!(
        instances.len(),
        1,
        "AR2-08: the orphan annotation still travels — it is not silently dropped: {page:?}"
    );
    assert_eq!(
        page.counts.instances, 1,
        "AR2-08: the wiki's instance count includes the orphan: {page:?}"
    );
    assert!(
        !page.ontology.valid,
        "AR2-08: the block's snapshot reports the orphaned identity: {page:?}"
    );
    assert!(
        !page.ontology.errors.is_empty(),
        "AR2-08: the block carries the orphan finding: {page:?}"
    );
}
