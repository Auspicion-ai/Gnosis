//! Per-wiki export — **BLIND-GREENS executable set, `ONTOLOGY-WIKI-SCOPED` stage 2**.
//!
//! **Author-role:** `blind_test_writer`. No `src/**` file, no `tests/ontology_export.rs` and no
//! `tests/wiki_export.rs` was read while this set was authored, and no
//! `engine-wire-contract.md` **§14.14**/**§14.16** (the appendices written from the
//! implementation) was read. Every expectation below is traceable to:
//!
//! * `docs/specs/ontology-wiki-scoped-review.md` — **OW-14** (the block, the two tokens, the
//!   `instance` kind, the order, the `counts` term, the OW-S2b amendments), **OW-15** (what a
//!   restore consumes), **OW-2**/**OW-7**/**OW-9** as the export leans on them (the store's
//!   format, the per-wiki registry, the required `wikiId`), the six `C` decisions as ruled, and
//!   **ERRATA E6**;
//! * `docs/specs/wiki-export-review.md` — the contract (`WX-1…WX-13`), the **REVISION 6**
//!   stage-2 amendment at the head of the record (the block, the `instance` kind, the
//!   `(watermark, ontology_version)` pair, the two spellings), the `OW-S2b` fix pass
//!   (`AR2-01` sandwich, `AR2-06` annotation-is-a-write, `AR2-03/04` version-vs-log), and
//!   `INV-EX-2`/`INV-EX-3`/`INV-EX-5`/`INV-EX-6`/`INV-EX-9`/`WX-11`.
//!
//! Harness idiom (spawn / hand-over line / HTTP / SSE feed read / reaping) is copied from the
//! landed blind spawned-server suites `tests/blind_ontology_wiki_scope_greens.rs` and
//! `tests/blind_wiki_export_greens.rs`; **no assertion is copied from any suite**, and every
//! fixture below is declared through the landed routes.
//!
//! **Cells: 17.** Each name carries the clause id(s) it derives from; each body repeats them.
//!
//! ## What this set could not reach, and why (stated rather than worked around)
//!
//! * **Everything that needs a pre-fork store.** `definitions:"inherited"`, the per-declaration
//!   `forked`/`forkedAt` provenance flag, the OW-16/N-1 **provenance write** (the one
//!   block-visible write outside the version token, `AR2-07`) and the `"inherited"` → `"own"`
//!   flip. A pre-fork store is produced only by opening a store-level record at format ≤ 3 with
//!   no `layout` and no per-wiki record (OW-2/§5.4); no served route writes the format or the
//!   layout, and a store-file writer is forbidden by the brief. So this set asserts the
//!   **reachable** half — a fresh (never forked) store reads `definitions:"own"` (cells 1 and
//!   16) — and does not fake the other.
//! * **The invalid-wiki block.** `valid:false` + a non-empty `errors` needs a §6.4 finding
//!   (undeclared column, missing required property, tombstoned type with new instances, orphan
//!   identity, two records for one wiki) — each is a hand-edited store or a state the
//!   declaration/instance paths refuse to create. The reachable half is asserted: a wiki that
//!   holds annotations reads `valid:true` with `errors:[]` (cells 3 and 9).
//! * **A relationship (`edgeKey`) annotation item.** Producing one needs a `Relation`/`Crosslink`
//!   edge whose source document is in the wiki; this set stays on `entity:"node"` so the
//!   `{documentId,nodeId}` arm of `identity` is exercised and the `{edgeKey}` arm is not. Both
//!   are the same clause; only one is reachable without inventing a graph shape.
//! * **The provenance-write `definitions` flip is not treated as a version change** — it cannot
//!   be produced here, and `AR2-07` says a consumer must not read it as one.
//!
//! ## Readings this set had to choose (reported as **E7 candidates**, marked on their cells)
//!
//! * **The block's key set is exactly the 13 members OW-14 prints** — `version`,
//!   `registry_schema_version`, `wiki_id`, `wiki_term`, `definitions`, `valid`, `errors`,
//!   `node_types`, `relationship_types`, `properties`, `constraints`, `counts`, `versions`
//!   (the `AR2-03/04` line states "13 members, including `versions`"). A block that also served
//!   a store-level key (`distinct`, `wikis`, `builtins`) or the camelCase registry spelling is a
//!   finding here, not a tolerance.
//! * **`version` starts at 0 for a wiki with no record** (OW-1: absence reads an empty registry
//!   "exactly as a fresh store reads `version:0`") and **advances by exactly one per accepted
//!   declaration** and **one per applied annotation write** (`AR2-03/04`: three declarations +
//!   two annotations ⇒ `version == 5`). Cells 3, 5, 6 and 17 therefore compare exact numbers.
//! * **`ontology_version` is a top-level head member**, the pair partner of `watermark`
//!   (WX-3's REVISION 6 extension: "every page carries the landed `watermark` … and a required
//!   `ontology_version`"). It is asserted present **on every page of a walk**, a number, and
//!   equal to the page's own `ontology.version` (OW-14's "the two must be equal inside one
//!   page").
//! * **`counts` on the page has exactly the three item-family members** — `documents`, `facts`,
//!   `instances` (WX-5(iv) as amended: one per item family). The block's own `counts` keeps the
//!   four **custom declaration** counts, snake_case (OW-14's last bullet).
//! * **The instance item is the `GET /ontology/instances` item plus `kind`, `entity` and
//!   `wikiId`** (D-EX-6's ruled replacement). The cell compares the `type`/`identity`/
//!   `properties` subtrees rather than the whole object, so an extra carried member is not a
//!   finding but a missing identity or a re-spelled property set is.
//! * **The read is per type**, so "set and order match the read" is asserted by concatenating
//!   the per-type reads in the order the export's pinned sort uses (`type` ascending), then
//!   comparing the identity sequences.
//! * **A malformed cursor is not re-tested here** (WX-7/WX-13): it is settled and covered; this
//!   set tests the **stale-watermark restart**, which is the arm the second token makes
//!   load-bearing.
//!
//! **Disclosure (process note).** Two `grep`s of `docs/specs/` were run to confirm the landed
//! method names (`declareOntologyConstraint` among them); they surfaced lines of
//! `engine-wire-contract.md` §14.7-clause-1-style prose and `ontology-surface-spec.md` §3.1 rows
//! 24/25/26/28 (both the six landed ontology routes). **No cell rests on any §14.14/§14.16
//! line**; every assertion is traceable to the two records above.
//!
//! **Hermetic.** In-memory boot store only (`GNOSIS_SERVER_STORE_PATH` removed from the child's
//! explicit environment), loopback only, no ambient provider, every spawned child reaped by
//! `Drop`.
//!
//! **A red cell is a finding, never an edit to this file's intent.** The one exception the author
//! reserves is a cell that misreads the contract; every such reading is called out in the cell's
//! own comment and in the report.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use futures::StreamExt;
use serde_json::{json, Value};

// ---------------------------------------------------------------------------------------------
// Constants pinned by the records
// ---------------------------------------------------------------------------------------------

/// §14.5's fixed hand-over prefix (the spawned bin's transport token).
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";
const SCHEMA_VERSION: i64 = 1;
const ID_FORMAT: &str = "opaque-string-v1";

/// WX-4 / D-EX-1: the artifact's own labels.
const EXPORT_FORMAT: &str = "provident-graph/1";
const FORMAT_VERSION: i64 = 1;

/// WX-7: `limit` is 1..=100.
const LIMIT_MAX: u64 = 100;

/// OW-2/§5.1: the per-wiki record's format (one number, store-global, not per wiki).
const REGISTRY_SCHEMA_VERSION: i64 = 4;

/// OW-14 / `AR2-03/04`: the block is **exactly** these 13 members, snake_case all the way down.
const BLOCK_KEYS: [&str; 13] = [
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
    "versions",
];

/// OW-14's last bullet: the block's counts are the four **custom declaration** counts.
const BLOCK_COUNT_KEYS: [&str; 4] = [
    "node_types",
    "relationship_types",
    "properties",
    "constraints",
];

/// WX-5(iv) as amended by REVISION 6: one page count per **item family**.
const PAGE_COUNT_KEYS: [&str; 3] = ["documents", "facts", "instances"];

/// INV-EX-9: the store-level read's members that must **not** appear in the wiki block.
const STORE_LEVEL_KEYS: [&str; 7] = [
    "distinct",
    "wikis",
    "builtins",
    "registrySchemaVersion",
    "nodeTypes",
    "relationshipTypes",
    "wikiId",
];

// ---------------------------------------------------------------------------------------------
// Small JSON helpers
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
/// It is also what makes a fact's citation resolvable (`n1`) and an annotation's identity real.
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

/// `OW-5`'s three-step normalisation, re-derived (the rule is contract; the minted id is not).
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

    /// Give a document a node `n1` so an annotation has a node identity to name.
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

    async fn assign_instance(&self, doc: &str, node: &str, type_name: &str) -> Resp {
        let body = envelope(
            "assignOntologyInstance",
            json!({
                "caller": "user:alice",
                "documentId": doc,
                "nodeId": node,
                "entity": "node",
                "type": type_name,
                "properties": {}
            }),
        );
        self.post("/ontology/instances", &body).await
    }

    // -- the two reads under test -------------------------------------------------------------

    async fn wiki_ontology(&self, wiki: &str) -> Resp {
        self.get(&format!("/wikis/{wiki}/ontology")).await
    }

    async fn instances(&self, query: &str) -> Resp {
        self.get(&format!("/ontology/instances?{query}")).await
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
            items.extend(items_of(&page));
            let complete = page["complete"]
                .as_bool()
                .unwrap_or_else(|| panic!("WX-4: `complete` is a boolean: {page}"));
            let next = page
                .get("cursor")
                .and_then(Value::as_str)
                .map(str::to_string);
            if complete {
                pages.push(page);
                break;
            }
            let cursor = match next {
                Some(c) => c,
                None => panic!(
                    "WX-7: an incomplete page carries a resume cursor; watermark {}",
                    page["watermark"]
                ),
            };
            pages.push(page);
            query = format!("limit={limit}&cursor={cursor}");
        }
        (items, pages)
    }

    /// `GET /changes?since=0` → `(head, [(cursor, kind), …])`. The feed is a subscription that
    /// never ends, so this reads its first frame block(s) and drops the stream.
    async fn changes_snapshot(&self) -> (u64, Vec<(u64, String)>) {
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

/// A **plain-JSON read** (WX-1/WX-10): `application/json` exactly, no F2 envelope.
fn plain_json(r: &Resp, status: u16) -> Value {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    assert_eq!(
        r.content_type.as_deref(),
        Some("application/json"),
        "a plain read is `application/json` exactly; got {:?} — body: {}",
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

fn head_page(r: &Resp) -> Value {
    let v = plain_json(r, 200);
    assert!(
        v.is_object(),
        "WX-4: the page is one JSON object; body: {}",
        r.body
    );
    assert_eq!(
        v["format"],
        json!(EXPORT_FORMAT),
        "WX-4: `format` is the suite's push format; body: {}",
        r.body
    );
    assert_eq!(
        v["format_version"],
        json!(FORMAT_VERSION),
        "WX-4: `format_version` is 1; body: {}",
        r.body
    );
    v
}

/// An **applied** declaration: the mutating payload key set is exactly
/// `{method, resultVersion, result, commitToken}`, `resultVersion:2`, a decimal token.
fn applied(r: &Resp) -> Value {
    assert_eq!(r.status, 200, "a declaration is 200; body: {}", r.body);
    let v = r.json();
    let p = v["payload"]
        .as_object()
        .unwrap_or_else(|| panic!("the write carries a payload object; body: {}", r.body));
    let keys: BTreeSet<&str> = p.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        BTreeSet::from(["method", "resultVersion", "result", "commitToken"]),
        "the mutating payload key set is exactly {{method, resultVersion, result, commitToken}}; \
         body: {}",
        r.body
    );
    assert_eq!(
        v["payload"]["resultVersion"],
        json!(2),
        "a mutating ontology result is resultVersion 2; body: {}",
        r.body
    );
    let token = v["payload"]["commitToken"]
        .as_str()
        .unwrap_or_else(|| panic!("commitToken is a decimal string; body: {}", r.body));
    assert!(
        !token.is_empty() && token.chars().all(|c| c.is_ascii_digit()),
        "commitToken is a decimal u64 string; got {token:?} — body: {}",
        r.body
    );
    v["payload"]["result"].clone()
}

fn items_of(page: &Value) -> Vec<Value> {
    page.get("items")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("WX-4: the page carries an `items` array: {page}"))
        .clone()
}

fn kind_of(item: &Value) -> String {
    item.get("kind")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("WX-5: every item carries a `kind`: {item}"))
        .to_string()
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

/// WX-4: the cursor is `"<watermark>:<ordinal>"`; returns the raw token and the ordinal.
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

fn block_of(page: &Value) -> &Value {
    let b = page
        .get("ontology")
        .unwrap_or_else(|| panic!("OW-14: every page carries an `ontology` block: {page}"));
    assert!(
        b.is_object(),
        "OW-14: the block is one object; page: {page}"
    );
    b
}

/// WX-3 (REVISION 6): the second token is **required on every page** and **equals the block's
/// `version`** inside that page (OW-14: "the two must be equal inside one page").
fn ontology_version_of(page: &Value) -> u64 {
    let v = page
        .get("ontology_version")
        .unwrap_or_else(|| {
            panic!("WX-3/OW-14: every page carries a required `ontology_version`: {page}")
        })
        .as_u64()
        .unwrap_or_else(|| {
            panic!("WX-3: `ontology_version` is the wiki's registry version, a number: {page}")
        });
    let block = block_of(page);
    assert_eq!(
        block["version"],
        json!(v),
        "OW-14: `ontology_version` and the block's `version` are equal inside one page: {page}"
    );
    v
}

fn keys_of(v: &Value) -> BTreeSet<String> {
    v.as_object()
        .unwrap_or_else(|| panic!("an object was expected: {v}"))
        .keys()
        .cloned()
        .collect()
}

fn set_of(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|n| n.to_string()).collect()
}

fn declaration_names(block: &Value, key: &str) -> Vec<String> {
    block[key]
        .as_array()
        .unwrap_or_else(|| panic!("`{key}` is an array: {block}"))
        .iter()
        .map(|d| {
            d["name"]
                .as_str()
                .unwrap_or_else(|| panic!("a declaration carries `name`: {d}"))
                .to_string()
        })
        .collect()
}

fn sorted(mut ids: Vec<String>) -> Vec<String> {
    ids.sort();
    ids
}

/// The `(entity, type, documentId)` triple of an `instance` item — the pinned sort's key.
fn instance_triple(item: &Value) -> (String, String, String) {
    let entity = item["entity"]
        .as_str()
        .unwrap_or_else(|| panic!("OW-14: an instance item names its `entity`: {item}"))
        .to_string();
    let type_name = item["type"]
        .as_str()
        .unwrap_or_else(|| panic!("OW-14: an instance item names its `type`: {item}"))
        .to_string();
    let doc = item
        .pointer("/identity/documentId")
        .and_then(Value::as_str)
        .unwrap_or_else(|| {
            panic!("OW-14: a node instance item carries `identity.documentId`: {item}")
        })
        .to_string();
    (entity, type_name, doc)
}

/// The identity sequence of a page's items — `(kind, id)`:
/// documents by `document_id`, facts by `fact_key`, instances by `documentId/nodeId`.
fn sequence_of(items: &[Value]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|i| {
            let kind = kind_of(i);
            let id = match kind.as_str() {
                "document" => i.pointer("/document/document_id"),
                "fact" => i.pointer("/fact/fact_key"),
                "instance" => i.pointer("/identity/documentId"),
                other => panic!("OW-14: the served kinds are document/fact/instance; got {other}"),
            }
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("WX-5: the item carries its identity: {i}"))
            .to_string();
            (kind, id)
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

/// `n` documents, each carrying the `n1` citation node (so annotations and facts can name it).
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
// OW-14 — the per-wiki block
// =============================================================================================

/// **OW-14 / OW-1 / OW-2 — a fresh wiki exports an empty-but-valid block.**
///
/// A wiki with no registry record reads an empty registry **at the store's format**
/// (`OW-1`: "exactly as a fresh store reads `version:0`"), so the block is present, at
/// `version: 0`, `registry_schema_version: 4`, `valid: true`, with four empty arrays, four zero
/// counts and an empty declaration log — and `definitions` is `"own"` because nothing was ever
/// forked into it (cell 16's marker, asserted here too: `INV-EX-9`).
#[tokio::test]
async fn ow14_a_fresh_wikis_block_is_empty_valid_and_at_the_stores_format() {
    let w = world("empty").await;
    let page = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;

    assert_eq!(
        items_of(&page),
        Vec::<Value>::new(),
        "WX-5: an empty wiki is a 200 with `items: []`; page: {page}"
    );
    assert_eq!(
        page["complete"],
        json!(true),
        "WX-7: an empty wiki is `complete: true`; page: {page}"
    );
    assert_eq!(
        page["wiki_id"],
        json!(w.wiki),
        "WX-4: the head names the wiki; page: {page}"
    );

    // WX-5(iv) as amended: one count per item family, all zero on an empty wiki.
    let page_counts = keys_of(&page["counts"]);
    assert_eq!(
        page_counts,
        set_of(&PAGE_COUNT_KEYS),
        "WX-5(iv)/REVISION 6: the page counts are exactly the three item families; page: {page}"
    );
    for k in PAGE_COUNT_KEYS {
        assert_eq!(
            page["counts"][k],
            json!(0),
            "WX-5(iv): an empty wiki's `counts.{k}` is zero; page: {page}"
        );
    }

    let block = block_of(&page);
    assert_eq!(
        keys_of(block),
        set_of(&BLOCK_KEYS),
        "OW-14/AR2-03: the block is exactly the 13 members, snake_case; page: {page}"
    );
    assert_eq!(
        block["version"],
        json!(0),
        "OW-1: a wiki with no record reads `version:0`; block: {block}"
    );
    assert_eq!(
        block["registry_schema_version"],
        json!(REGISTRY_SCHEMA_VERSION),
        "OW-2: the format is one number, store-global — 4; block: {block}"
    );
    assert_eq!(
        block["wiki_id"],
        json!(w.wiki),
        "OW-14: the block is the named wiki's; block: {block}"
    );
    assert_eq!(
        block["wiki_term"],
        json!(normalise_term(&w.wiki)),
        "OW-5/OW-14: `wiki_term` is the normalised term of the served wiki id; block: {block}"
    );
    assert_eq!(
        block["definitions"],
        json!("own"),
        "OW-14: a never-forked store's declarations are `own`; block: {block}"
    );
    assert_eq!(
        block["valid"],
        json!(true),
        "OW-14: an empty registry is valid; block: {block}"
    );
    assert_eq!(
        block["errors"],
        json!([]),
        "OW-14: an empty registry has no findings; block: {block}"
    );
    for k in [
        "node_types",
        "relationship_types",
        "properties",
        "constraints",
        "versions",
    ] {
        assert_eq!(
            block[k],
            json!([]),
            "OW-14: a fresh wiki's `{k}` is empty; block: {block}"
        );
    }
    assert_eq!(
        keys_of(&block["counts"]),
        set_of(&BLOCK_COUNT_KEYS),
        "OW-14: the block's counts are the four custom declaration counts; block: {block}"
    );
    for k in BLOCK_COUNT_KEYS {
        assert_eq!(
            block["counts"][k],
            json!(0),
            "OW-14: a fresh wiki's `counts.{k}` is zero; block: {block}"
        );
    }

    // WX-3: the pair is present and equal on the very first page a consumer ever sees.
    assert_eq!(
        ontology_version_of(&page),
        0,
        "WX-3/OW-14: the second token equals the block's version; page: {page}"
    );
    // The watermark's *value* is the committed change head, and creating the wiki is a
    // change-rowing write (WX-3), so no number is pinned here beyond WX-4's decimal string;
    // what must hold on an empty wiki is that it stands still between two reads.
    let watermark = watermark_of(&page);
    let again = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    assert_eq!(
        watermark_of(&again),
        watermark,
        "WX-3/WX-8: an untouched wiki's committed head does not move between reads; first: \
         {watermark}, second: {}",
        watermark_of(&again)
    );
}

/// **OW-14 / INV-EX-9 — the block is *this wiki's* registry, so two vocabularies export two
/// different blocks.**
///
/// Wiki A declares `Person`, wiki B declares `Article`; neither sees the other's name, each
/// block names only its own wiki, each version counts only its own declaration, and the two
/// blocks are not equal. That is the whole point of the ruling and the opposite of the
/// store-global summary this block replaced.
#[tokio::test]
async fn ow14_the_block_is_this_wikis_registry_and_two_vocabularies_export_different_blocks() {
    let s = Server::spawn().await;
    let a = s.create_wiki("a").await;
    let b = s.create_wiki("b").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    applied(&s.declare_type(&b, "node", "Article").await);

    let page_a = s.export_page(&a, &format!("limit={LIMIT_MAX}")).await;
    let page_b = s.export_page(&b, &format!("limit={LIMIT_MAX}")).await;
    let (block_a, block_b) = (block_of(&page_a), block_of(&page_b));

    assert_eq!(
        block_a["wiki_id"],
        json!(a),
        "OW-14: A's block names A; block: {block_a}"
    );
    assert_eq!(
        block_b["wiki_id"],
        json!(b),
        "OW-14: B's block names B; block: {block_b}"
    );
    assert_eq!(
        declaration_names(block_a, "node_types"),
        vec!["Person".to_string()],
        "OW-14/INV-EX-9: A's block is A's registry — its one type and not B's; block: {block_a}"
    );
    assert_eq!(
        declaration_names(block_b, "node_types"),
        vec!["Article".to_string()],
        "OW-14/INV-EX-9: B's block is B's registry — its one type and not A's; block: {block_b}"
    );
    assert_eq!(
        block_a["counts"]["node_types"],
        json!(1),
        "OW-14: A's counts are A's copies, not the store's; block: {block_a}"
    );
    assert_eq!(
        block_b["counts"]["node_types"],
        json!(1),
        "OW-14: B's counts are B's copies, not the store's; block: {block_b}"
    );
    assert_eq!(
        block_a["version"],
        json!(1),
        "OW-14: A's version counts A's declaration only; block: {block_a}"
    );
    assert_eq!(
        block_b["version"],
        json!(1),
        "OW-14: B's version counts B's declaration only; block: {block_b}"
    );

    assert_ne!(
        block_a, block_b,
        "OW-14/INV-EX-9: two wikis with different vocabularies must not export one block; \
         A: {block_a} B: {block_b}"
    );

    // WX-8/INV-EX-3: the block is part of the artifact's identity, so the pages differ too.
    assert_ne!(
        page_a, page_b,
        "WX-8: two different wikis' artifacts are not byte-equal; A: {page_a} B: {page_b}"
    );
}

/// **OW-14 — the block carries the wiki's declarations with their definitions, its `valid`/
/// `errors` snapshot and its four counts.**
///
/// Declares a type, a property and a constraint: the block's `node_types`, `properties` and
/// `constraints` hold them (a property spells **`value_type`**, not `valueType`), the four
/// counts agree, the version counts three accepted declarations, and the validity snapshot of a
/// healthy wiki is `valid:true` with no findings.
#[tokio::test]
async fn ow14_the_block_carries_the_wikis_declarations_validity_and_counts() {
    let w = world("decls").await;

    applied(&w.srv.declare_type(&w.wiki, "node", "Person").await);
    applied(
        &w.srv
            .declare_property(&w.wiki, "node", "Person", "email", "string")
            .await,
    );
    applied(
        &w.srv
            .declare_constraint(&w.wiki, "node", "Person", "email", "unique")
            .await,
    );

    let page = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    let block = block_of(&page);

    assert_eq!(
        declaration_names(block, "node_types"),
        vec!["Person".to_string()],
        "OW-14: the block carries the type's name and definition; block: {block}"
    );
    assert_eq!(
        declaration_names(block, "relationship_types"),
        Vec::<String>::new(),
        "OW-14: nothing was declared for the relationship entity; block: {block}"
    );

    let props = block["properties"]
        .as_array()
        .unwrap_or_else(|| panic!("OW-14: `properties` is an array: {block}"));
    assert_eq!(
        props.len(),
        1,
        "OW-14: the block carries the wiki's one property; block: {block}"
    );
    assert_eq!(
        props[0]["name"],
        json!("email"),
        "OW-14: the property entry names the property; block: {block}"
    );
    assert_eq!(
        props[0]["type"],
        json!("Person"),
        "OW-14: the property entry names its type; block: {block}"
    );
    assert_eq!(
        props[0]["value_type"],
        json!("string"),
        "OW-14/REVISION 6: the block is snake_case all the way down — `value_type`, not \
         `valueType`; block: {block}"
    );

    let constraints = block["constraints"]
        .as_array()
        .unwrap_or_else(|| panic!("OW-14: `constraints` is an array: {block}"));
    assert_eq!(
        constraints.len(),
        1,
        "OW-14: the block carries the wiki's one constraint; block: {block}"
    );
    assert!(
        constraints[0].is_object(),
        "OW-14: a declaration is a definition object, not a bare name; block: {block}"
    );

    assert_eq!(
        block["counts"],
        json!({
            "node_types": 1,
            "relationship_types": 0,
            "properties": 1,
            "constraints": 1
        }),
        "OW-14: the four custom counts agree with the arrays; block: {block}"
    );
    assert_eq!(
        block["version"],
        json!(3),
        "OW-14/AR2-03: three accepted declarations bump the version three times; block: {block}"
    );
    assert_eq!(
        block["versions"].as_array().map(Vec::len),
        Some(3),
        "OW-14/AR2-03: `versions` is the declaration history — one entry per declaration; \
         block: {block}"
    );
    assert_eq!(
        block["valid"],
        json!(true),
        "OW-14: a healthy wiki's non-mutating snapshot is `valid:true`; block: {block}"
    );
    assert_eq!(
        block["errors"],
        json!([]),
        "OW-14: a healthy wiki's snapshot carries no findings; block: {block}"
    );
    assert_eq!(
        ontology_version_of(&page),
        3,
        "WX-3/OW-14: the page's second token is the block's version; page: {page}"
    );

    // The block is the wiki's registry, so it agrees with the per-wiki read of that registry.
    let read = plain_json(&w.srv.wiki_ontology(&w.wiki).await, 200);
    assert_eq!(
        block["version"], read["version"],
        "OW-14/OW-7: the artifact's block and `GET /wikis/:id/ontology` serve one registry — \
         one version; block: {block}, read: {read}"
    );
    assert_eq!(
        block["wiki_id"], read["wikiId"],
        "OW-14/OW-7: one wiki, one id, in both spellings; block: {block}, read: {read}"
    );
    assert_eq!(
        block["registry_schema_version"], read["registrySchemaVersion"],
        "OW-14/OW-2: one store format number; block: {block}, read: {read}"
    );
    assert_eq!(
        declaration_names(block, "node_types"),
        declaration_names(&read, "nodeTypes"),
        "OW-14: the block carries the same declarations the per-wiki read serves; block: \
         {block}, read: {read}"
    );
    assert_eq!(
        block["versions"].as_array().map(Vec::len),
        read["versions"].as_array().map(Vec::len),
        "OW-14: the artifact's declaration log is the per-wiki read's log; block: {block}, read: \
         {read}"
    );
    assert_eq!(
        block["valid"], read["valid"],
        "OW-14: one validity snapshot, both reads; block: {block}, read: {read}"
    );
}

// =============================================================================================
// WX-3 / OW-14 — the second token
// =============================================================================================

/// **WX-3 (REVISION 6) / OW-14 — `ontology_version` is on *every* page and equals the block's
/// `version`.**
///
/// Walks a three-item wiki at `limit=1` and asserts the token on each page, its type, and its
/// equality with that page's own block — the invariant the producer must hold inside one page,
/// on every page, not only the first.
#[tokio::test]
async fn wx3_every_page_carries_ontology_version_equal_to_the_blocks_version() {
    let w = world("token").await;
    let docs = seed_documents(&w.srv, &w.wiki, 2).await;
    w.srv.create_fact(&w.wiki, &docs[0], "alpha", "one").await;

    let (items, pages) = w.srv.walk(&w.wiki, 1).await;
    assert_eq!(
        items.len(),
        3,
        "fixture: two documents and one fact are three items; got {items:?}"
    );
    assert_eq!(
        pages.len(),
        3,
        "WX-7: three items at limit=1 are three pages; got {}",
        pages.len()
    );

    for (i, page) in pages.iter().enumerate() {
        let v = ontology_version_of(page);
        assert_eq!(
            v, 0,
            "WX-3: no declaration was made, so every page's token is 0; page {i}: {page}"
        );
        assert!(
            page["ontology_version"].is_u64(),
            "WX-3: `ontology_version` is a number, not a string; page {i}: {page}"
        );
        assert!(
            page.get("watermark").is_some(),
            "WX-3: the pair's other half is present on every page; page {i}: {page}"
        );
    }
}

/// **WX-3 (REVISION 6) / OW-14 — a declaration between two pages moves `ontology_version` and
/// leaves the `watermark` standing; the consumer must discard and restart.**
///
/// This is the `H-2` hazard: an ontology declaration writes no change row, so a watermark-only
/// pin cannot see it. The engine does **not** rewind the cursor on the version alone (the check
/// is the consumer's), so the cell asserts the two observable halves: (a) page 2 carries a
/// different version with an identical watermark, and (b) the cold restart a consumer is
/// obligated to take is available and re-serves the same first item under the new token.
#[tokio::test]
async fn wx3_a_declaration_between_two_pages_moves_ontology_version_while_the_watermark_stands() {
    let w = world("decl-between").await;
    seed_documents(&w.srv, &w.wiki, 2).await;

    let first = w.srv.export_page(&w.wiki, "limit=1").await;
    let w1 = watermark_of(&first);
    let v1 = ontology_version_of(&first);
    assert_eq!(v1, 0, "fixture: no declaration yet; page: {first}");
    let cursor = cursor_of(&first)
        .unwrap_or_else(|| panic!("WX-7: an incomplete page carries a cursor; page: {first}"))
        .0;

    applied(&w.srv.declare_type(&w.wiki, "node", "Person").await);

    let second = w
        .srv
        .export_page(&w.wiki, &format!("limit=1&cursor={cursor}"))
        .await;
    let w2 = watermark_of(&second);
    let v2 = ontology_version_of(&second);

    assert_eq!(
        w2, w1,
        "WX-3/OW-14: a declaration writes no change row, so the committed watermark stands; \
         first: {w1}, second: {w2}"
    );
    assert_eq!(
        v2,
        v1 + 1,
        "WX-3/OW-14: an accepted declaration moves the wiki's version by one; first: {v1}, \
         second: {v2}"
    );
    assert_eq!(
        block_of(&second)["version"],
        json!(v2),
        "OW-14: the moved token and the block's version are one number; page: {second}"
    );

    // The consumer's obligation (WX-11(b) extended to the pair): discard and restart at ordinal 0.
    let restart = w.srv.export_page(&w.wiki, "limit=1").await;
    assert_eq!(
        ontology_version_of(&restart),
        v2,
        "WX-3: the restarted walk carries the current token; page: {restart}"
    );
    assert_eq!(
        items_of(&restart),
        items_of(&first),
        "WX-3/WX-11(b): a restart at ordinal 0 re-serves the same first item — a declaration \
         adds no item; first: {first}, restart: {restart}"
    );
}

/// **OW-14 / AR2-06 / AR2-03 — an annotation write *is* a write: it moves `version`, appends no
/// `versions` entry, and moves no watermark.**
///
/// The version is a **content token over declarations *and* annotations**; `versions` is the
/// **declaration history**. This is the one place stage 2 extends landed behaviour, and the two
/// facts a reader must not conflate are asserted together: `version` +1, `versions.len()`
/// unchanged, `watermark` unchanged, and the new instance visible in `counts.instances`.
#[tokio::test]
async fn ow14_an_annotation_write_moves_the_version_and_not_the_declaration_log() {
    let w = world("anno-version").await;
    let docs = seed_documents(&w.srv, &w.wiki, 2).await;
    applied(&w.srv.declare_type(&w.wiki, "node", "Person").await);

    let before = w.srv.export_page(&w.wiki, "limit=1").await;
    let v_before = ontology_version_of(&before);
    let w_before = watermark_of(&before);
    let log_before = block_of(&before)["versions"]
        .as_array()
        .map(Vec::len)
        .unwrap_or_else(|| panic!("OW-14: `versions` is an array: {before}"));

    applied(&w.srv.assign_instance(&docs[0], "n1", "Person").await);

    let after = w.srv.export_page(&w.wiki, "limit=1").await;
    let v_after = ontology_version_of(&after);
    let block = block_of(&after);

    assert_eq!(
        v_after,
        v_before + 1,
        "OW-14/AR2-06: an applied annotation advances the wiki's content version by one; \
         before: {v_before}, after: {v_after}"
    );
    assert_eq!(
        block["versions"].as_array().map(Vec::len),
        Some(log_before),
        "OW-14/AR2-03: an annotation appends no `versions` entry — that log is the declaration \
         history; block: {block}"
    );
    assert_eq!(
        watermark_of(&after),
        w_before,
        "OW-14/OW-6: an annotation emits no `:Change` row and moves no committed head; \
         before: {w_before}, after: {}",
        watermark_of(&after)
    );
    assert_eq!(
        after["counts"]["instances"],
        json!(1),
        "WX-5(iv)/OW-14: `counts.instances` counts the new row; page: {after}"
    );
    assert_eq!(
        block["definitions"],
        json!("own"),
        "OW-14: an authored declaration stays `own`; block: {block}"
    );
}

/// **WX-7 / WX-11(b) / OW-14 — a stale cursor restarts at ordinal 0 on a moved watermark.**
///
/// A document write moves the committed head, so the cursor's watermark no longer matches the
/// freshly read one and the landed `effective_page` rule restarts at ordinal 0 (the *malformed*
/// cursor is the `400` case, WX-13, and is not re-tested here). The restart must serve the
/// current first item under the **current** watermark — never an item the consumer already has
/// appended under the old one.
#[tokio::test]
async fn wx7_a_stale_cursor_restarts_at_ordinal_zero_on_a_moved_watermark() {
    let w = world("stale").await;
    seed_documents(&w.srv, &w.wiki, 3).await;

    let first = w.srv.export_page(&w.wiki, "limit=1").await;
    let old_watermark = watermark_of(&first);
    let (old_cursor, old_ordinal) =
        cursor_of(&first).unwrap_or_else(|| panic!("WX-7: a resume cursor: {first}"));
    assert_eq!(old_ordinal, 1, "WX-7: one item delivered; page: {first}");

    // A document write is a change-rowing served mutation, so the head must move.
    let extra = w.srv.create_document(&w.wiki, "fourth").await;
    w.srv.with_node(&extra).await;

    let restarted = w
        .srv
        .export_page(&w.wiki, &format!("limit=1&cursor={old_cursor}"))
        .await;
    let new_watermark = watermark_of(&restarted);
    assert_ne!(
        new_watermark, old_watermark,
        "WX-3/WX-7: the document write moved the head; old: {old_watermark}, new: \
         {new_watermark}"
    );
    assert_eq!(
        cursor_of(&restarted).map(|(_, o)| o),
        Some(1),
        "WX-7/WX-11(b): a stale watermark restarts at ordinal 0 — one item delivered again; \
         page: {restarted}"
    );

    let cold = w.srv.export_page(&w.wiki, "limit=1").await;
    assert_eq!(
        watermark_of(&cold),
        new_watermark,
        "WX-7: a cold start reads the same current head; page: {cold}"
    );
    assert_eq!(
        items_of(&restarted),
        items_of(&cold),
        "WX-7/WX-11(b): the restart serves the current first item, not a duplicate of the old \
         page; restarted: {restarted}, cold: {cold}"
    );
    assert_eq!(
        sequence_of(&items_of(&restarted)),
        sequence_of(&items_of(&cold)),
        "WX-7: the restarted ordinal 0 is the cold-start ordinal 0"
    );
}

// =============================================================================================
// OW-14 / D-EX-6 — the `instance` item kind
// =============================================================================================

/// **OW-14 / D-EX-6 (ruled) — a wiki with annotations exports `instance` items whose set and
/// order match the per-wiki instance read.**
///
/// Each item is the `GET /ontology/instances?wikiId=…&type=…` item shape plus `kind`, `entity`
/// and `wikiId`; the export's pinned order is `(entity, type, documentId, nodeId)`, so the
/// per-type reads concatenated in `type` order give the export's sequence. Annotations are
/// written in an order that is **not** the expected one, so insertion order cannot make the
/// assertion vacuous.
#[tokio::test]
async fn ow14_a_wikis_instance_items_match_the_per_wiki_instance_read_in_set_and_order() {
    let w = world("instances").await;
    applied(&w.srv.declare_type(&w.wiki, "node", "Person").await);
    let docs = seed_documents(&w.srv, &w.wiki, 2).await;
    let ordered = sorted(docs.clone());
    assert_eq!(ordered.len(), 2, "fixture: two documents");

    // Written newest-doc-first: the export must not echo the write order.
    applied(&w.srv.assign_instance(&ordered[1], "n1", "Person").await);
    applied(&w.srv.assign_instance(&ordered[0], "n1", "Person").await);

    let page = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    let items = items_of(&page);
    let instances: Vec<Value> = items
        .iter()
        .filter(|i| kind_of(i) == "instance")
        .cloned()
        .collect();
    assert_eq!(
        instances.len(),
        2,
        "OW-14: both annotations travel as `instance` items; page: {page}"
    );

    // The read, per type, in the export's own type order.
    let read = plain_json(
        &w.srv
            .instances(&format!(
                "wikiId={}&type=Person&page=1&pageSize=100",
                w.wiki
            ))
            .await,
        200,
    );
    let read_items = read["items"]
        .as_array()
        .unwrap_or_else(|| panic!("OW-9: the instance read carries `items`: {read}"));
    assert_eq!(
        read["total"],
        json!(2),
        "OW-9: the per-wiki read counts both rows; page: {read}"
    );

    let export_seq: Vec<(String, String)> = instances
        .iter()
        .map(|i| {
            (
                i["type"]
                    .as_str()
                    .unwrap_or_else(|| panic!("OW-14: an instance item names its `type`: {i}"))
                    .to_string(),
                i.pointer("/identity/documentId")
                    .and_then(Value::as_str)
                    .unwrap_or_else(|| panic!("OW-14: identity: {i}"))
                    .to_string(),
            )
        })
        .collect();
    let read_seq: Vec<(String, String)> = read_items
        .iter()
        .map(|i| {
            (
                i["type"]
                    .as_str()
                    .unwrap_or_else(|| panic!("OW-9: the read item names its `type`: {i}"))
                    .to_string(),
                i.pointer("/identity/documentId")
                    .and_then(Value::as_str)
                    .unwrap_or_else(|| panic!("OW-9: the read item identity: {i}"))
                    .to_string(),
            )
        })
        .collect();
    assert_eq!(
        export_seq, read_seq,
        "OW-14: the instance items are the per-wiki read's items, in the read's order; \
         export: {instances:?}, read: {read_items:?}"
    );

    let expected: Vec<(String, String)> = ordered
        .iter()
        .map(|d| ("Person".to_string(), d.clone()))
        .collect();
    assert_eq!(
        export_seq, expected,
        "OW-14: the pinned order is by `documentId` inside one type; page: {page}"
    );

    // The read's projected `type`/`identity`/`properties` subtrees are what the item carries.
    for (exported, read_item) in instances.iter().zip(read_items.iter()) {
        assert_eq!(
            exported["entity"],
            json!("node"),
            "OW-14: the item carries the row's `entity` (the read's shape does not); item: \
             {exported}"
        );
        assert_eq!(
            exported["wikiId"],
            json!(w.wiki),
            "OW-14/OW-15: the item carries its wiki; item: {exported}"
        );
        assert_eq!(
            exported["identity"], read_item["identity"],
            "OW-14: the identity is the read's `{{documentId, nodeId}}`; item: {exported}"
        );
        assert_eq!(
            exported["properties"], read_item["properties"],
            "OW-14: the properties are the read's projection; item: {exported}"
        );
        assert_eq!(
            exported["type"], read_item["type"],
            "OW-14: the type is the read's; item: {exported}"
        );
    }
}

/// **OW-14 — a wiki without annotations has no `instance` items.**
///
/// The item family is the wiki's rows, so an annotation-free wiki (documents and a fact, no
/// annotations) carries none, and its `counts.instances` is zero — the additive family never
/// fabricates an item.
#[tokio::test]
async fn ow14_a_wiki_without_annotations_has_no_instance_items() {
    let w = world("no-instances").await;
    let docs = seed_documents(&w.srv, &w.wiki, 2).await;
    w.srv.create_fact(&w.wiki, &docs[0], "alpha", "one").await;

    let page = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    let instances: Vec<Value> = items_of(&page)
        .into_iter()
        .filter(|i| kind_of(i) == "instance")
        .collect();

    assert_eq!(
        instances,
        Vec::<Value>::new(),
        "OW-14: no annotation, no `instance` item; page: {page}"
    );
    assert_eq!(
        page["counts"]["instances"],
        json!(0),
        "WX-5(iv): the instance count is zero on an annotation-free wiki; page: {page}"
    );
    assert_eq!(
        block_of(&page)["counts"]["node_types"],
        json!(0),
        "OW-14: no declaration, no declared type; and no invented instance either; page: {page}"
    );
}

/// **WX-5(iv) (REVISION 6) — `counts` carries `instances` alongside `documents` and `facts`,
/// and agrees with the items on the page.**
///
/// The count is the **wiki's**, not the page's (`WX-11(d)`/INV-EX-5), so it must agree with the
/// concatenation of all pages, and it must move when a row is added.
#[tokio::test]
async fn ow14_counts_carries_instances_alongside_documents_and_facts() {
    let w = world("counts").await;
    applied(&w.srv.declare_type(&w.wiki, "node", "Person").await);
    let docs = seed_documents(&w.srv, &w.wiki, 2).await;
    w.srv.create_fact(&w.wiki, &docs[0], "alpha", "one").await;
    applied(&w.srv.assign_instance(&docs[0], "n1", "Person").await);

    let page = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    assert_eq!(
        keys_of(&page["counts"]),
        set_of(&PAGE_COUNT_KEYS),
        "WX-5(iv): the page counts are exactly `documents`, `facts`, `instances`; page: {page}"
    );
    assert_eq!(
        page["counts"],
        json!({ "documents": 2, "facts": 1, "instances": 1 }),
        "WX-5(iv): one count per family, the wiki's own; page: {page}"
    );

    let items = items_of(&page);
    for kind in ["document", "fact", "instance"] {
        let n = items.iter().filter(|i| kind_of(i) == kind).count();
        let key = format!("{kind}s");
        assert_eq!(
            page["counts"][&key],
            json!(n),
            "WX-5(iv)/INV-EX-5: `counts.{key}` agrees with the items on a complete page; \
             page: {page}"
        );
    }

    // The count is the wiki's, not the page's: a limit=1 page still reports the wiki's size.
    let small = w.srv.export_page(&w.wiki, "limit=1").await;
    assert_eq!(
        items_of(&small).len(),
        1,
        "WX-7: one item on a limit=1 page; page: {small}"
    );
    assert_eq!(
        small["counts"], page["counts"],
        "WX-11(d)/INV-EX-5: `counts` describes the wiki, not the page; small: {small}"
    );

    applied(&w.srv.assign_instance(&docs[1], "n1", "Person").await);
    let grown = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    assert_eq!(
        grown["counts"]["instances"],
        json!(2),
        "WX-5(iv): a second annotation moves `counts.instances`; page: {grown}"
    );
}

/// **WX-11(e) / T-EX-18 / WX-5 — the item stream is open by `kind`, so a consumer that does
/// not know `instance` loses no document and no fact.**
///
/// The `instance` family is additive **by construction**: it is appended after the document and
/// fact families in the same ordinal space. The cell takes a consumer that knows only
/// `document` and `fact`, walks before and after two annotations, and asserts the sequence it
/// sees is unchanged — same items, same order, nothing lost — and that no instance item is
/// interleaved before a document or a fact.
#[tokio::test]
async fn wx11_a_consumer_that_ignores_the_instance_kind_loses_no_document_or_fact() {
    let w = world("open-kind").await;
    applied(&w.srv.declare_type(&w.wiki, "node", "Person").await);
    let docs = seed_documents(&w.srv, &w.wiki, 2).await;
    w.srv.create_fact(&w.wiki, &docs[0], "alpha", "one").await;

    let (before, _) = w.srv.walk(&w.wiki, LIMIT_MAX).await;
    let base = sequence_of(&before);
    assert!(
        base.iter().all(|(k, _)| k == "document" || k == "fact"),
        "fixture: the pre-annotation wiki carries only documents and facts; got {base:?}"
    );

    applied(&w.srv.assign_instance(&docs[0], "n1", "Person").await);
    applied(&w.srv.assign_instance(&docs[1], "n1", "Person").await);

    let (after, _) = w.srv.walk(&w.wiki, LIMIT_MAX).await;
    let known: Vec<Value> = after
        .iter()
        .filter(|i| {
            let k = kind_of(i);
            k == "document" || k == "fact"
        })
        .cloned()
        .collect();

    assert_eq!(
        sequence_of(&known),
        base,
        "WX-11(e): a consumer that ignores `instance` sees exactly the same documents and facts, \
         in the same order — the new kind is additive; after: {after:?}"
    );

    let last_known = after
        .iter()
        .rposition(|i| kind_of(i) != "instance")
        .unwrap_or_else(|| panic!("fixture: the wiki has documents"));
    let first_instance = after
        .iter()
        .position(|i| kind_of(i) == "instance")
        .unwrap_or_else(|| panic!("OW-14: the annotations travel; after: {after:?}"));
    assert!(
        first_instance > last_known,
        "OW-14/WX-8: the instance family is ordered after the document and fact families in the \
         same ordinal space; after: {after:?}"
    );
}

/// **OW-14 / WX-8 — the `instance` items are ordered by `(entity, type, documentId, nodeId)`.**
///
/// Two types, three documents, annotated in a scrambled order. The expected sequence is computed
/// from the sorted document ids and the types' string order, never from the write order.
#[tokio::test]
async fn ow14_instance_items_are_ordered_by_entity_type_and_identity() {
    let w = world("order").await;
    applied(&w.srv.declare_type(&w.wiki, "node", "Person").await);
    applied(&w.srv.declare_type(&w.wiki, "node", "Animal").await);
    let docs = sorted(seed_documents(&w.srv, &w.wiki, 3).await);

    // Scrambled: Person on the last and first docs, Animal on the middle and first.
    applied(&w.srv.assign_instance(&docs[2], "n1", "Person").await);
    applied(&w.srv.assign_instance(&docs[0], "n1", "Person").await);
    applied(&w.srv.assign_instance(&docs[1], "n1", "Animal").await);
    applied(&w.srv.assign_instance(&docs[0], "n1", "Animal").await);

    let page = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    let observed: Vec<(String, String, String)> = items_of(&page)
        .iter()
        .filter(|i| kind_of(i) == "instance")
        .map(instance_triple)
        .collect();

    let expected = vec![
        ("node".to_string(), "Animal".to_string(), docs[0].clone()),
        ("node".to_string(), "Animal".to_string(), docs[1].clone()),
        ("node".to_string(), "Person".to_string(), docs[0].clone()),
        ("node".to_string(), "Person".to_string(), docs[2].clone()),
    ];
    assert_eq!(
        observed, expected,
        "OW-14: the pinned order is (entity, type, documentId, nodeId) — `Animal` before \
         `Person`, then document id ascending; page: {page}"
    );
}

// =============================================================================================
// WX-7 / WX-8 / WX-2 — paging and purity with three kinds
// =============================================================================================

/// **WX-7 / INV-EX-5 — walking with `limit=1` equals one max page, across all three kinds.**
///
/// Two documents, one fact and two annotations are five items in **one** ordinal space; a
/// `limit=1` walk yields the same items in the same order as a single `limit=100` page, the
/// max page is `complete` with no cursor, and every small page carries exactly one item.
#[tokio::test]
async fn wx7_walking_with_limit_one_equals_one_max_page_across_three_kinds() {
    let w = world("paging").await;
    applied(&w.srv.declare_type(&w.wiki, "node", "Person").await);
    let docs = seed_documents(&w.srv, &w.wiki, 2).await;
    w.srv.create_fact(&w.wiki, &docs[0], "alpha", "one").await;
    applied(&w.srv.assign_instance(&docs[0], "n1", "Person").await);
    applied(&w.srv.assign_instance(&docs[1], "n1", "Person").await);

    let (walked, pages) = w.srv.walk(&w.wiki, 1).await;
    assert_eq!(
        walked.len(),
        5,
        "fixture: 2 documents + 1 fact + 2 instances are five items; got {walked:?}"
    );
    assert_eq!(
        pages.len(),
        5,
        "WX-7: five items at limit=1 are five pages; got {}",
        pages.len()
    );
    for (i, page) in pages.iter().enumerate() {
        assert_eq!(
            items_of(page).len(),
            1,
            "WX-7: a limit=1 page carries exactly one item; page {i}: {page}"
        );
    }

    let one = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    assert_eq!(
        one["complete"],
        json!(true),
        "WX-7: one max page holds the whole wiki; page: {one}"
    );
    assert!(
        one.get("cursor").is_none() || one["cursor"].is_null(),
        "WX-7: a complete page carries no resume cursor; page: {one}"
    );
    assert_eq!(
        items_of(&one),
        walked,
        "WX-7/INV-EX-5: the limit=1 walk and the one max page carry the same items in the same \
         order, across all three kinds; one: {one}, walked: {walked:?}"
    );
    assert_eq!(
        one["counts"],
        json!({ "documents": 2, "facts": 1, "instances": 2 }),
        "WX-5(iv): the single page's counts are the wiki's; page: {one}"
    );
}

/// **WX-8 / INV-EX-3 — two reads of an unchanged wiki are identical, block and instances
/// included.**
///
/// Nothing time-varying may enter the body, so the whole page — head, `watermark`,
/// `ontology_version`, `counts`, `ontology` and `items` — is byte-equal between two reads, at a
/// full page and at a small one. The registry is unchanged too, which `INV-EX-3` names as part of
/// the premise.
#[tokio::test]
async fn wx8_two_reads_of_an_unchanged_wiki_are_identical() {
    let w = world("determinism").await;
    applied(&w.srv.declare_type(&w.wiki, "node", "Person").await);
    let docs = seed_documents(&w.srv, &w.wiki, 2).await;
    w.srv.create_fact(&w.wiki, &docs[0], "alpha", "one").await;
    applied(&w.srv.assign_instance(&docs[0], "n1", "Person").await);

    let a = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    let b = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    assert_eq!(
        a, b,
        "WX-8/INV-EX-3: two reads of an unchanged wiki and registry are identical; a: {a}, b: {b}"
    );

    let small_a = w.srv.export_page(&w.wiki, "limit=2").await;
    let small_b = w.srv.export_page(&w.wiki, "limit=2").await;
    assert_eq!(
        small_a, small_b,
        "WX-8/INV-EX-3: the determinism holds on a paged read too; a: {small_a}, b: {small_b}"
    );
    assert_eq!(
        small_a["ontology"], a["ontology"],
        "WX-8: the block is the same block at every page size; small: {small_a}, full: {a}"
    );
    assert_eq!(
        watermark_of(&small_a),
        watermark_of(&a),
        "WX-8: one wiki at one committed head has one watermark; small: {small_a}, full: {a}"
    );
}

/// **WX-2 / INV-EX-1 / INV-EX-9 — an export writes nothing: no `/changes` row, no revision, no
/// version, no validity rewrite.**
///
/// The observables are snapshotted before and after three exports and one paged walk: every
/// document's `result` (so `revision`/`updated_at`/`state`), the feed's head and rows, the
/// ontology block's `version`, `valid`, `errors`, `versions` and `counts`, and the page's
/// `ontology_version`. The ontology half is the one that could be vacuous (a revalidating read
/// would clear the dirty flag), so the block is compared member by member.
#[tokio::test]
async fn wx2_an_export_writes_no_change_row_and_moves_no_revision_or_version() {
    let w = world("purity").await;
    applied(&w.srv.declare_type(&w.wiki, "node", "Person").await);
    let docs = seed_documents(&w.srv, &w.wiki, 2).await;
    w.srv.create_fact(&w.wiki, &docs[0], "alpha", "one").await;
    applied(&w.srv.assign_instance(&docs[0], "n1", "Person").await);

    let docs_before: Vec<Value> = {
        let mut v = Vec::new();
        for d in &docs {
            v.push(w.srv.document_result(d).await);
        }
        v
    };
    let (head_before, rows_before) = w.srv.changes_snapshot().await;
    let page_before = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;

    // Any number of exports, at several page sizes, plus a full walk.
    for _ in 0..3 {
        let _ = w
            .srv
            .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
            .await;
    }
    let _ = w.srv.walk(&w.wiki, 1).await;

    let docs_after: Vec<Value> = {
        let mut v = Vec::new();
        for d in &docs {
            v.push(w.srv.document_result(d).await);
        }
        v
    };
    assert_eq!(
        docs_before, docs_after,
        "WX-2/INV-EX-1: no document's result — revision, state or updated_at — moves on an export"
    );

    let (head_after, rows_after) = w.srv.changes_snapshot().await;
    assert_eq!(
        head_after, head_before,
        "WX-2: an export advances no committed head; before: {head_before}, after: {head_after}"
    );
    assert_eq!(
        rows_after, rows_before,
        "WX-2/WX-4: an export writes no `:Change` row; before: {rows_before:?}, after: \
         {rows_after:?}"
    );

    let page_after = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    assert_eq!(
        page_after, page_before,
        "WX-2/INV-EX-3: exporting changes nothing, so the second page is identical; before: \
         {page_before}, after: {page_after}"
    );

    let block_before = block_of(&page_before);
    let block_after = block_of(&page_after);
    for k in [
        "version",
        "valid",
        "errors",
        "versions",
        "counts",
        "definitions",
    ] {
        assert_eq!(
            block_after[k], block_before[k],
            "WX-2/INV-EX-9: an export must not rewrite the registry's `{k}` (a revalidating read \
             would); before: {block_before}, after: {block_after}"
        );
    }
    assert_eq!(
        ontology_version_of(&page_after),
        ontology_version_of(&page_before),
        "WX-2: the second token stands still across exports; before: {page_before}, after: \
         {page_after}"
    );
}

// =============================================================================================
// OW-14 / OW-15 — the block's shape, and what a restore consumes
// =============================================================================================

/// **OW-14 / INV-EX-9 — the block is snake_case, carries no store-level key, and reads
/// `definitions:"own"` on a never-forked store.**
///
/// The export does **not** embed `GET /ontology`'s camelCase body and does **not** serve the
/// store-level read's `distinct`/`wikis`/`builtins`: the block is the wiki's, so a store-level
/// member here would be the F-5 disclosure returning through a side door.
#[tokio::test]
async fn ow14_the_block_is_snake_case_and_carries_no_store_level_keys() {
    let w = world("shape").await;
    applied(&w.srv.declare_type(&w.wiki, "node", "Person").await);
    applied(
        &w.srv
            .declare_property(&w.wiki, "node", "Person", "email", "string")
            .await,
    );

    let page = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    let block = block_of(&page);

    assert_eq!(
        keys_of(block),
        set_of(&BLOCK_KEYS),
        "OW-14/AR2-03: the block's key set is exactly the 13 snake_case members; page: {page}"
    );
    for store_key in STORE_LEVEL_KEYS {
        assert!(
            block.get(store_key).is_none(),
            "INV-EX-9: a store-level key `{store_key}` must not appear in the wiki's block; \
             page: {page}"
        );
    }
    assert!(
        page.get("builtins").is_none(),
        "INV-EX-9: built-ins are store-global and not carried beside the block either; page: \
         {page}"
    );

    let text = serde_json::to_string(block).expect("the block serialises");
    for camel in [
        "valueType",
        "registrySchemaVersion",
        "nodeTypes",
        "relationshipTypes",
    ] {
        assert!(
            !text.contains(camel),
            "OW-14/REVISION 6: the block is snake_case all the way down — found `{camel}` in \
             {text}"
        );
    }
    assert!(
        text.contains("value_type"),
        "OW-14/REVISION 6: a property's value type spells `value_type`; block: {text}"
    );

    assert_eq!(
        block["definitions"],
        json!("own"),
        "OW-14: a fresh, never-forked store derives `definitions:\"own\"`; block: {block}"
    );
    assert_eq!(
        keys_of(&block["counts"]),
        set_of(&BLOCK_COUNT_KEYS),
        "OW-14: the block's counts keep the four custom declaration names, snake_case; block: \
         {block}"
    );
}

/// **OW-15 / OW-14 — the artifact carries what a restore consumes: the declarations, the
/// declaration log, and the annotations, self-consistently.**
///
/// Stage 3 is **not** exercised (the restore is out of this unit). What is asserted is the
/// artifact's side of the contract, in the shape a restore must be able to read: the block's
/// declarations with their definitions and its `versions` log; every `instance` item naming its
/// wiki (a foreign `wikiId` is a 400 on import, OW-15) and a `type` the block declares (an
/// instance type absent from the block is a 400 on import, OW-15); and each carried property key
/// declared for that type.
#[tokio::test]
async fn ow15_the_artifact_carries_what_a_restore_consumes() {
    let w = world("restore-shape").await;
    applied(&w.srv.declare_type(&w.wiki, "node", "Person").await);
    applied(
        &w.srv
            .declare_property(&w.wiki, "node", "Person", "email", "string")
            .await,
    );
    applied(
        &w.srv
            .declare_constraint(&w.wiki, "node", "Person", "email", "unique")
            .await,
    );
    let docs = seed_documents(&w.srv, &w.wiki, 2).await;
    applied(&w.srv.assign_instance(&docs[0], "n1", "Person").await);
    applied(&w.srv.assign_instance(&docs[1], "n1", "Person").await);

    let page = w
        .srv
        .export_page(&w.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    let block = block_of(&page);
    let items = items_of(&page);

    // 1. The declarations travel with their definitions, not as a count.
    let declared_types = declaration_names(block, "node_types");
    assert_eq!(
        declared_types,
        vec!["Person".to_string()],
        "OW-15: a restore can only redeclare what the artifact names; block: {block}"
    );
    let props = block["properties"]
        .as_array()
        .unwrap_or_else(|| panic!("OW-14: `properties` is an array: {block}"));
    assert!(
        props.iter().any(|p| p["name"] == json!("email")
            && p["type"] == json!("Person")
            && p["value_type"].is_string()),
        "OW-15: a property declaration carries its name, its type and its `value_type`; block: \
         {block}"
    );
    assert_eq!(
        block["constraints"].as_array().map(Vec::len),
        Some(1),
        "OW-15: the constraint declaration travels too; block: {block}"
    );

    // 2. The declaration log travels, bounded, one entry per declaration (AR2-03/04). Its
    //    length is asserted below, beside the version it must *not* equal once annotations land.
    let versions = block["versions"]
        .as_array()
        .unwrap_or_else(|| panic!("OW-14: `versions` is an array: {block}"));
    assert!(
        versions.iter().all(Value::is_object),
        "OW-15: every log entry is a definition object, not a bare number; block: {block}"
    );

    // 3. The annotations travel, and are self-consistent with the block they ship beside.
    let instances: Vec<&Value> = items.iter().filter(|i| kind_of(i) == "instance").collect();
    assert_eq!(
        instances.len(),
        2,
        "OW-15: every annotation travels as an item; page: {page}"
    );
    let declared_properties: BTreeSet<String> = props
        .iter()
        .filter(|p| p["type"] == json!("Person"))
        .filter_map(|p| p["name"].as_str().map(str::to_string))
        .collect();
    for item in &instances {
        assert_eq!(
            item["wikiId"], block["wiki_id"],
            "OW-15: an `instance` item whose `wikiId` disagrees with the imported wiki is a 400; \
             item: {item}"
        );
        let ty = item["type"]
            .as_str()
            .unwrap_or_else(|| panic!("OW-15: the item names its type; item: {item}"));
        assert!(
            declared_types.iter().any(|n| n == ty),
            "OW-15: the item's type is declared in the artifact's block ({ty}); block: {block}"
        );
        assert!(
            item.pointer("/identity/documentId").is_some(),
            "OW-15: a node annotation carries its `{{documentId, nodeId}}` identity; item: {item}"
        );
        let carried = item["properties"]
            .as_object()
            .unwrap_or_else(|| panic!("OW-15: the item carries a `properties` object: {item}"));
        for key in carried.keys() {
            assert!(
                declared_properties.contains(key),
                "OW-15: the item carries a property the block declares (`{key}`); item: {item}"
            );
        }
    }

    // 4. The two halves are one artifact: one page carries documents *and* the annotations.
    let kinds: BTreeSet<String> = items.iter().map(kind_of).collect();
    assert!(
        kinds.contains("document") && kinds.contains("instance"),
        "OW-14/OW-15: the artifact carries the wiki's documents and its annotations together, \
         not one without the other; page: {page}"
    );
    assert_eq!(
        block["version"],
        json!(5),
        "OW-15/OW-14: `version` is the content token a restore takes — three accepted \
         declarations and two applied annotation writes, never recomputed from the log; \
         block: {block}"
    );
    assert_eq!(
        versions.len(),
        3,
        "OW-15/AR2-03: `versions` is the declaration history only — the two annotation writes \
         append nothing, so the log is shorter than the version; block: {block}"
    );
    assert_eq!(
        ontology_version_of(&page),
        5,
        "OW-15/WX-3: the page's second token travels with the block; page: {page}"
    );
}
