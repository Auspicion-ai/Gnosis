//! Per-wiki ontology **restore** — **BLIND-GREENS executable set, `ONTOLOGY-WIKI-SCOPED` stage 3**.
//!
//! **Author-role:** `blind_test_writer`. No `src/**` file, no `tests/ontology_import.rs` and no
//! `engine-wire-contract.md` **§14.15** (the appendix written from the implementation) was read
//! while this set was authored. Every expectation below is traceable to:
//!
//! * `docs/specs/ontology-wiki-scoped-review.md` — **OW-14** (the artifact's block, the two
//!   tokens, the `instance` item kind, the pinned order), **OW-15** (what a restore consumes and
//!   every refusal it owes), **OW-6** (an annotation emits no `:Change` row and moves no head),
//!   **OW-7** (the per-wiki read `GET /wikis/:id/ontology`, plain JSON), **OW-9** (the instance
//!   read's required `wikiId`), **OW-2** (one store format number), **INV-OW-9**, **ERRATA E6**;
//! * `docs/specs/wiki-import-review.md` — **REVISION 5** (the stage-3 amendment: `WI-9`,
//!   `INV-WI-7`, `INV-WI-4`'s last clause, `N-WI-5` and **§10.1**'s projection as reopened, the
//!   `dropped` counts shape, the orphan-refuse arm, the version-from-block rule, the recomputed
//!   `valid`/`errors`, the validated log, the nine + three pinned readings), **WI-1** (the route
//!   and frame), **WI-4** (one transaction, nothing written on a refusal), **WI-5** (revision is
//!   history), **WI-13** (the outcome set), **WI-14** (the rows), and the stage-2 contract's
//!   `dropped` object shape.
//!
//! Harness idiom (spawn / hand-over line / HTTP / SSE feed read / reaping) is copied from the
//! landed blind spawned-server suites `tests/blind_wiki_import_greens.rs` and
//! `tests/blind_ontology_export_greens.rs`; **no assertion is copied from any suite**, and every
//! fixture below is declared through the landed routes or assembled from a body the export route
//! itself produced.
//!
//! **Cells: 12.** Each name carries the clause id(s) it derives from; each body repeats them.
//!
//! ## What this set could not reach, and why (stated rather than worked around)
//!
//! * **The `409` "different declaration already in the target wiki" arm** (`OW-15`'s first
//!   refusal arm; REVISION 5's "unreachable `409` arm"): `WI-2` refuses an import into a wiki
//!   that already exists, and the only id-distinct wiki that could hold the same declarations is
//!   a *different* wiki, whose normalised term collides first (the 400). The contract itself says
//!   the branch needs a **test seed**; no cell fakes it.
//! * **The wiki-term collision refusal** (T-OW-37): producing it needs two live wiki ids that
//!   normalise to one term (`wiki.1` / `wiki-1`), which the engine's own allocator never mints and
//!   no served route can create (`createWiki` takes a name, not an id). Not faked here.
//! * **The inert-constraint projection difference** (OW-15/R-OW-3, REVISION 5's fifth allowed
//!   difference): the declaration path either creates the constraint or refuses, so a fresh
//!   restore cannot produce an inert one from the wire. Named in cell 3's comment, never faked.
//! * **`forked:true` / `definitions:"inherited"` / the OW-16 provenance write**: a pre-fork store
//!   comes only from an old build's format ≤ 3 record, and no served route writes the
//!   format/layout. A fresh restore is therefore `definitions:"own"` (asserted in cell 3, not
//!   the unreachable half).
//! * **The edge (`edgeKey`) instance arm**: staying on `entity:"node"` exercises
//!   `{documentId, nodeId}`; the six-term `edgeKey` identity is the same clause and needs a
//!   `Relation`/`Crosslink` edge whose source document is in the wiki, which this set does not
//!   invent. The duplicate-identity and orphan cells are therefore node-arm cells.
//! * **A non-zero `dropped` count**: REVISION 5 states plainly that every unrestorable row is a
//!   refusal, so `0 / 0` is the only value a `200` can carry. Cell 2 asserts the **shape** (a
//!   number, not the retired stage-2 string) and does not manufacture an impossible non-zero.
//!
//! ## Readings this set had to choose (reported as **E8 candidates**, marked on their cells)
//!
//! * **The restore is asserted read-to-read, not block-to-read.** `GET /wikis/:id/ontology`
//!   serves the same registry on both stores, so "the same declarations, the same `version`, the
//!   same `versions` log, `valid:true`" is asserted as **source read == target read**, and the
//!   version rule (`version` from the block, never `versions.len()`) is pinned separately. The
//!   artifact's snake_case block and the read's camelCase body are different spellings of one
//!   registry (OW-7/§6.2) and are not compared to each other.
//! * **The round trip is a projection** (REVISION 5's reopened §10.1), and the **content hash is
//!   excluded from the declaration log's comparison** exactly as the clause excludes it ("the
//!   content hash is excluded: it is recomputed on the target"). Declaration arrays are compared
//!   **as sets** (declaration order is the block's).
//! * **`valid:false` in a hand-assembled block is accepted**, not refused: REVISION 5 says the
//!   verdict is **recomputed, never copied**, and that a block carrying `valid:false` over a
//!   self-consistent instance set lands a wiki that reads `valid:true`/`errors:[]`. Cell 12
//!   asserts exactly that reading (the alternative — a refusal — would be a contract change).
//! * **Refusal messages are asserted only where the contract pins the naming**: the duplicate
//!   instance identity "names all three" (entity, type, identity) and the block-identity refusal
//!   "names both" values. The orphan and the absent-type refusals are asserted as `400` with
//!   nothing written; the orphan's message wording is not pinned by the contract, so this set
//!   does not invent one.
//! * **"One transaction" is read as its observables** (a refusal writes nothing; a success moves
//!   the head exactly `rows` and nothing else), because a wire set cannot observe a transaction
//!   boundary directly. `dropped`/`skipped` and the response's own `rows` are the contract's
//!   instruments for the same claim.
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

/// §7.3's fixed hand-over prefix (the spawned bin's transport token).
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";
const SCHEMA_VERSION: i64 = 1;
const ID_FORMAT: &str = "opaque-string-v1";

/// WX-4 / D-EX-1: the artifact's own labels, which the import consumes verbatim.
const EXPORT_FORMAT: &str = "provident-graph/1";
const FORMAT_VERSION: i64 = 1;

/// OW-2/§5.1: the per-wiki record's format — one number, store-global, not per wiki.
const REGISTRY_SCHEMA_VERSION: i64 = 4;

/// OW-14's last bullet: the block's `counts` keeps the four custom declaration counts.
const BLOCK_COUNT_KEYS: [&str; 4] = [
    "node_types",
    "relationship_types",
    "properties",
    "constraints",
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

/// WI-1: the import's frame is the batch's — two header fields and a **bespoke `payload`**, no
/// `method` token and no `args`.
fn import_frame(payload: Value) -> Value {
    json!({
        "schemaVersion": SCHEMA_VERSION,
        "idFormat": ID_FORMAT,
        "payload": payload
    })
}

/// The smallest graph the CRUD family accepts: one content node, its `doc-head` and its
/// `doc-end`. It is what makes a node annotation's identity (`n1`) real.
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
                    "title": format!("note {doc}"),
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

    // -- the reads a restore is verified against ----------------------------------------------

    async fn wiki_ontology(&self, wiki: &str) -> Resp {
        self.get(&format!("/wikis/{wiki}/ontology")).await
    }

    async fn instances_of(&self, wiki: &str, type_name: &str) -> Resp {
        self.get(&format!(
            "/ontology/instances?wikiId={wiki}&type={type_name}&page=1&pageSize=100"
        ))
        .await
    }

    async fn store_ontology(&self) -> Resp {
        self.get("/ontology").await
    }

    // -- the export surface (the artifact's producer) -----------------------------------------

    async fn export_body(&self, wiki: &str) -> Value {
        let r = self.get(&format!("/wikis/{wiki}/export?limit=100")).await;
        assert_eq!(
            r.status, 200,
            "the export is 200 for {wiki}; body: {}",
            r.body
        );
        let v = plain_json(&r, 200);
        assert_eq!(
            v["complete"],
            json!(true),
            "the fixture export is one complete page: {v}"
        );
        assert_eq!(
            v["format"],
            json!(EXPORT_FORMAT),
            "WX-5: the artifact is labelled {EXPORT_FORMAT}: {v}"
        );
        assert_eq!(
            v["format_version"],
            json!(FORMAT_VERSION),
            "WX-4: `format_version` is 1: {v}"
        );
        v
    }

    // -- the import route (the unit under test) ----------------------------------------------

    /// `POST /wikis/:id/import` with the artifact as `payload` plus the three members the export
    /// does not carry (WI-1).
    async fn import(&self, wiki: &str, payload: &Value) -> Resp {
        let mut p = payload.clone();
        let obj = p
            .as_object_mut()
            .unwrap_or_else(|| panic!("the artifact is a JSON object: {payload}"));
        obj.insert("caller".to_string(), json!("user:alice"));
        obj.insert("authorship".to_string(), authorship());
        self.post(&format!("/wikis/{wiki}/import"), &import_frame(p))
            .await
    }

    /// `GET /changes?since=0` → `(head, [(cursor, kind), …])`. The feed replays the retained
    /// window and then tails, so this reads its first frame block(s) and drops the stream.
    ///
    /// **A store with no change rows emits no frame at all** (there is nothing to replay and the
    /// cursor event follows the window), so silence is read as "no rows yet, head 0" rather than
    /// as a hang. A store that *has* rows replays them immediately, and a missed replay would
    /// show up as a head that did not move, never as a quiet success.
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
        for _ in 0..8 {
            match tokio::time::timeout(Duration::from_secs(3), stream.next()).await {
                Ok(Some(Ok(chunk))) => {
                    text.push_str(&String::from_utf8_lossy(&chunk));
                    if text.matches("\n\n").count() >= 2 {
                        break;
                    }
                }
                // The window is drained and the feed is tailing: stop reading.
                _ => break,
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
            let frame: Value = match serde_json::from_str(data) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let cursor: u64 = match frame["cursor"].as_str().and_then(|c| c.parse().ok()) {
                Some(c) => c,
                None => continue,
            };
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

/// A **plain-JSON read** (OW-7/OW-9): `application/json` exactly, no F2 envelope, no cursor.
fn plain_json(r: &Resp, status: u16) -> Value {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    assert_eq!(
        r.content_type.as_deref(),
        Some("application/json"),
        "OW-7: a plain read is `application/json` exactly; got {:?} — body: {}",
        r.content_type,
        r.body
    );
    let v = r.json();
    for field in ["schemaVersion", "idFormat", "payload", "resultVersion"] {
        assert!(
            v.get(field).is_none(),
            "OW-7: the read carries no envelope member `{field}`; body: {}",
            r.body
        );
    }
    v
}

/// An **applied** declaration/annotation: the mutating payload key set is exactly
/// `{method, resultVersion, result, commitToken}`, `resultVersion: 2`, a decimal token.
fn applied(r: &Resp) -> Value {
    assert_eq!(r.status, 200, "a write is 200; body: {}", r.body);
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

/// WI-13: a §11 refusal nests at **`payload.error`** in the write families' envelope and carries
/// no top-level `code`.
fn nested_error(r: &Resp, status: u16) -> (String, String) {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    assert!(
        v.get("code").is_none(),
        "WI-13: a §11 refusal nests at payload.error and is not top-level; body: {}",
        r.body
    );
    assert_eq!(
        v["schemaVersion"],
        json!(SCHEMA_VERSION),
        "WI-1: a refusal carries the frame's own header; body: {}",
        r.body
    );
    assert_eq!(
        v["idFormat"],
        json!(ID_FORMAT),
        "WI-1: a refusal carries the frame's own header; body: {}",
        r.body
    );
    let code = v
        .pointer("/payload/error/code")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("a payload.error.code was expected; body: {}", r.body))
        .to_string();
    let message = v
        .pointer("/payload/error/message")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("a payload.error.message was expected; body: {}", r.body))
        .to_string();
    assert!(
        !message.is_empty(),
        "a refusal states what it refused; body: {}",
        r.body
    );
    (code, message)
}

/// The 200 envelope (WI-1/WI-13): `{schemaVersion, idFormat, payload}` — a **write** answers in
/// the write families' frame, with no `payload.method`.
fn import_ok(r: &Resp) -> Value {
    assert_eq!(
        r.status, 200,
        "WI-1: a successful import is 200; body: {}",
        r.body
    );
    assert_eq!(
        r.content_type.as_deref(),
        Some("application/json"),
        "WI-1: the write answers `application/json` exactly; got {:?} — body: {}",
        r.content_type,
        r.body
    );
    let v = r.json();
    assert_eq!(
        v["schemaVersion"],
        json!(SCHEMA_VERSION),
        "WI-1: the success carries the F2 header; body: {}",
        r.body
    );
    assert_eq!(
        v["idFormat"],
        json!(ID_FORMAT),
        "WI-1: the success carries the F2 header; body: {}",
        r.body
    );
    let p = v["payload"]
        .as_object()
        .unwrap_or_else(|| panic!("WI-1: the success carries a payload object: {}", r.body))
        .clone();
    assert!(
        p.get("method").is_none(),
        "WI-1: the import is not a method-family member, so `payload.method` is absent; body: {}",
        r.body
    );
    for member in [
        "imported",
        "by",
        "skipped",
        "derived",
        "dropped",
        "source",
        "state_report",
        "rows",
        "cursor",
        "valid",
        "applied",
    ] {
        assert!(
            p.get(member).is_some(),
            "§4.2: the success payload carries `{member}`; body: {}",
            r.body
        );
    }
    Value::Object(p)
}

fn message_contains(message: &str, needles: &[&str]) {
    let lower = message.to_lowercase();
    for n in needles {
        assert!(
            lower.contains(&n.to_lowercase()),
            "the refusal must name {needles:?}; missing {n:?} in {message:?}"
        );
    }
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

fn items_of(body: &Value) -> Vec<Value> {
    body.get("items")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("WX-4: the body carries an `items` array: {body}"))
        .clone()
}

fn kind_of(item: &Value) -> String {
    item.get("kind")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("WX-5: every item carries a `kind`: {item}"))
        .to_string()
}

fn instance_items(body: &Value) -> Vec<Value> {
    items_of(body)
        .into_iter()
        .filter(|i| kind_of(i) == "instance")
        .collect()
}

/// The block a page carries (OW-14: every page carries the wiki's registry as `ontology`).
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

// ---------------------------------------------------------------------------------------------
// Fixtures (every one declared through the landed routes)
// ---------------------------------------------------------------------------------------------

struct Source {
    wiki: String,
    body: Value,
}

async fn seed_documents(s: &Server, wiki: &str, n: usize) -> Vec<String> {
    let mut ids = Vec::new();
    for i in 1..=n {
        let id = s.create_document(wiki, &format!("note {i}")).await;
        s.with_node(&id).await;
        ids.push(id);
    }
    ids
}

/// The source state a stage-3 restore exists to reproduce: **declarations, a declaration log, a
/// fact, documents and annotation rows** — the shape `OW-15` restores.
///
/// Four accepted declarations (two types, a property, a constraint) and **two** applied
/// annotation writes make the block `version == 6` while `versions.len() == 4`, which is the
/// AR2-03/AR2-11 pair the version-from-block rule exists for. The annotations are written
/// **newest-document-first** so the pinned export order cannot be the write order.
async fn annotated_source(s: &Server) -> Source {
    let wiki = s.create_wiki("annotated").await;
    applied(&s.declare_type(&wiki, "node", "Person").await);
    applied(&s.declare_type(&wiki, "node", "Animal").await);
    applied(
        &s.declare_property(&wiki, "node", "Person", "email", "string")
            .await,
    );
    applied(
        &s.declare_constraint(&wiki, "node", "Person", "email", "unique")
            .await,
    );
    let docs = seed_documents(s, &wiki, 2).await;
    assert_eq!(docs.len(), 2, "fixture: two annotated documents");
    s.create_fact(&wiki, &docs[0], "note-fact", "the value")
        .await;
    applied(&s.assign_instance(&docs[1], "n1", "Animal").await);
    applied(&s.assign_instance(&docs[0], "n1", "Person").await);
    let body = s.export_body(&wiki).await;
    Source { wiki, body }
}

/// A source wiki with exactly **one** node-type declaration and nothing else: the smallest
/// artifact whose block can be re-pointed at a reserved name without leaving an orphan property
/// or instance behind (cell 6).
async fn declared_only_source(s: &Server) -> Source {
    let wiki = s.create_wiki("declared-only").await;
    applied(&s.declare_type(&wiki, "node", "Person").await);
    let body = s.export_body(&wiki).await;
    Source { wiki, body }
}

/// Find the first `instance` item and return its index (the cells that tamper one row).
fn first_instance_index(body: &Value) -> usize {
    items_of(body)
        .iter()
        .position(|i| kind_of(i) == "instance")
        .unwrap_or_else(|| {
            panic!("fixture: the annotated artifact carries an instance item: {body}")
        })
}

// ---------------------------------------------------------------------------------------------
// The projection (`export → import → export`, REVISION 5's reopened §10.1)
// ---------------------------------------------------------------------------------------------

/// Drop every member whose name carries `hash`: REVISION 5 excludes the declaration log's
/// **content hash** from the projection explicitly ("it is recomputed on the target").
fn strip_hashes(v: &Value) -> Value {
    match v {
        Value::Object(m) => {
            let mut out = serde_json::Map::new();
            for (k, val) in m {
                if k.to_lowercase().contains("hash") {
                    continue;
                }
                out.insert(k.clone(), strip_hashes(val));
            }
            Value::Object(out)
        }
        Value::Array(a) => Value::Array(a.iter().map(strip_hashes).collect()),
        other => other.clone(),
    }
}

/// The canonical declaration set: **a set**, so the array is sorted by its own canonical string
/// (REVISION 5: "declaration order is the block's, and a set is what the clause claims").
fn declaration_set(block: &Value, key: &str) -> Vec<Value> {
    let mut v = block[key]
        .as_array()
        .unwrap_or_else(|| panic!("`{key}` is an array: {block}"))
        .clone();
    v.sort_by_key(|d| serde_json::to_string(d).unwrap_or_default());
    v
}

/// §10.1 as reopened by REVISION 5: what `export → import → export` must agree on **exactly** —
/// the document/node/edge/fact sets, the `counts`, the canonical declaration set, the block's
/// `version`/`definitions`/`valid`/`errors`/four counts, the declaration log (hash excluded) and
/// the instance rows in the pinned order.
fn projection(body: &Value) -> Value {
    let mut docs = Vec::new();
    let mut facts = Vec::new();
    let mut instances = Vec::new();
    for item in items_of(body) {
        match kind_of(&item).as_str() {
            "document" => {
                let d = &item["document"];
                let mut edges = d["graph"]["edges"].clone();
                for e in edges.as_array_mut().expect("edges") {
                    // §10.1: an edge's `state` is re-derived on the target (WI-11).
                    e["state"] = Value::Null;
                }
                docs.push(json!({
                    "document_id": d["document_id"],
                    "wiki_id": d["wiki_id"],
                    "title": d["title"],
                    "tags": d["tags"],
                    "author": d["author"],
                    "state": d["state"],
                    "created_at": d["created_at"],
                    "updated_at": d["updated_at"],
                    "nodes": d["graph"]["nodes"],
                    "edges": edges,
                }));
            }
            "fact" => {
                let f = &item["fact"];
                facts.push(json!({
                    "fact_key": f["fact_key"],
                    "document_id": f["document_id"],
                    "node_id": f["node_id"],
                    "value": f["value"],
                    "citations": f["citations"],
                    "updated_at": f["updated_at"],
                    "authorship": f["authorship"],
                }));
            }
            "instance" => instances.push(json!({
                "entity": item["entity"],
                "type": item["type"],
                "identity": item["identity"],
                "properties": item["properties"],
                "wikiId": item["wikiId"],
            })),
            other => panic!("OW-14: the served kinds are document/fact/instance; got {other}"),
        }
    }
    docs.sort_by(|a, b| a["document_id"].as_str().cmp(&b["document_id"].as_str()));
    facts.sort_by(|a, b| a["fact_key"].as_str().cmp(&b["fact_key"].as_str()));

    let block = block_of(body);
    json!({
        "wiki": { "wiki_id": body["wiki"]["wiki_id"], "name": body["wiki"]["name"] },
        "counts": body["counts"],
        "documents": docs,
        "facts": facts,
        "instances": instances,
        "ontology": {
            "version": block["version"],
            "registry_schema_version": block["registry_schema_version"],
            "wiki_id": block["wiki_id"],
            "wiki_term": block["wiki_term"],
            "definitions": block["definitions"],
            "valid": block["valid"],
            "errors": block["errors"],
            "node_types": declaration_set(block, "node_types"),
            "relationship_types": declaration_set(block, "relationship_types"),
            "properties": declaration_set(block, "properties"),
            "constraints": declaration_set(block, "constraints"),
            "counts": block["counts"],
            "versions": strip_hashes(&block["versions"]),
        },
    })
}

/// **INV-WI-1**'s wire observables for a refused import into a fresh store: no wiki, no feed row,
/// no ontology copy. (A refusal writes nothing, so this is also "the retry would be clean".)
async fn nothing_written(s: &Server, wiki: &str, head_before: u64) {
    let r = s.get(&format!("/wikis/{wiki}/export?limit=100")).await;
    assert_eq!(
        r.status, 404,
        "INV-WI-1: a refused import creates no wiki, so its export is 404; got {} — body: {}",
        r.status, r.body
    );
    let (head_after, _) = s.changes_snapshot().await;
    assert_eq!(
        head_after, head_before,
        "INV-WI-1/WI-14: a refusal reserves no `seq` and writes no row, so the head stands; \
         before: {head_before}, after: {head_after}"
    );
    let onto = plain_json(&s.store_ontology().await, 200);
    assert_eq!(
        onto["counts"],
        json!({
            "nodeTypes": 0,
            "relationshipTypes": 0,
            "properties": 0,
            "constraints": 0
        }),
        "OW-15/INV-WI-1: a refused restore writes no declaration copy into the store; read: {onto}"
    );
}

// =============================================================================================
// The restore — OW-15 / OW-7 / OW-9 / OW-14
// =============================================================================================

/// **OW-15 / OW-7 / OW-9 / OW-14 — the restore reproduces the registry, its log, its instances
/// and its counts.**
///
/// Exports an **annotated, declared** wiki and imports the body as it is into a fresh store. The
/// target's `GET /wikis/:id/ontology` then serves **the same registry**: the same declarations,
/// the **same `version`** — taken from the block and **never** recomputed from `versions`
/// (AR2-11: four declarations + two applied annotation writes ⇒ `version: 6`, `versions.len(): 4`,
/// which is exactly the pair a `version == versions.len()` restore would collapse) — the same
/// `versions` log and `valid:true`; `GET /ontology/instances?wikiId=…` serves the same rows in the
/// same order; and `counts.instances` agrees with them.
#[tokio::test]
async fn ow15_the_restore_reproduces_the_registry_the_log_the_instances_and_the_counts() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;

    let src = annotated_source(&source).await;
    let w = src.wiki.clone();
    let a = src.body.clone();

    let block = block_of(&a);
    assert_eq!(
        block["version"],
        json!(6),
        "fixture/AR2-03: four declarations and two annotation writes make the block's version 6: \
         {block}"
    );
    assert_eq!(
        block["versions"].as_array().map(Vec::len),
        Some(4),
        "fixture/AR2-03: `versions` is the declaration history only — four entries: {block}"
    );
    assert_eq!(
        a["counts"]["instances"],
        json!(2),
        "fixture: the artifact carries two annotation rows: {a}"
    );
    assert_eq!(
        keys_of(&block["counts"]),
        set_of(&BLOCK_COUNT_KEYS),
        "OW-14: the block's counts keep the four custom declaration names, snake_case — they are \
         not the per-wiki read's camelCase spelling; block: {block}"
    );

    // The source's own reads: what the target must serve afterwards.
    let source_read = plain_json(&source.wiki_ontology(&w).await, 200);
    let source_person = plain_json(&source.instances_of(&w, "Person").await, 200);
    let source_animal = plain_json(&source.instances_of(&w, "Animal").await, 200);

    // Before the import the wiki does not exist anywhere on the target.
    assert_eq!(
        target
            .get(&format!("/wikis/{w}/export?limit=100"))
            .await
            .status,
        404,
        "WI-2: the target does not hold the artifact's wiki before the restore"
    );
    assert_eq!(
        target.wiki_ontology(&w).await.status,
        404,
        "OW-7/E6: an unknown wiki is 404 on the per-wiki route"
    );

    let p = import_ok(&target.import(&w, &a).await);

    // WI-9 as superseded: the block is both provenance (echoed unchanged) and the input.
    assert_eq!(
        p["source"]["ontology"], a["ontology"],
        "WI-9 (stage 3): the artifact's block is echoed unchanged as `source.ontology`; payload: {p}"
    );
    assert_eq!(
        p["valid"],
        json!(true),
        "OW-S3b/M-1: the post-commit sweep's verdict for a self-consistent artifact: {p}"
    );
    assert_eq!(p["applied"], json!(true), "WI-13: the restore applied: {p}");

    // (1) The registry: same declarations, same version, same log, valid.
    let restored = plain_json(&target.wiki_ontology(&w).await, 200);
    assert_eq!(
        restored, source_read,
        "OW-15/OW-7: the restored wiki's registry is the source's registry — the same \
         declarations (keys, names, definitions), the same `version`, the same `versions` log and \
         the same validity; source: {source_read}, restored: {restored}"
    );
    assert_eq!(
        restored["wikiId"],
        json!(w),
        "OW-15: the restored wiki keeps the artifact's id — the term is recomputed from it, not \
         re-based; read: {restored}"
    );
    assert_eq!(
        restored["wikiTerm"], block["wiki_term"],
        "OW-15: the block's `wiki_term` is the term recomputed from the restored id; read: \
         {restored}, block: {block}"
    );
    assert_eq!(
        restored["version"], block["version"],
        "OW-15/AR2-11: the restored version is taken **from the block**, never recomputed from \
         `versions`; read: {restored}, block: {block}"
    );
    assert_ne!(
        restored["version"].as_u64().unwrap_or(0),
        restored["versions"].as_array().map(Vec::len).unwrap_or(0) as u64,
        "OW-15/AR2-11: `version` (6) is not `versions.len()` (4) — a restore that answered \
         `version == versions.len()` would have dropped the two annotation writes; read: {restored}"
    );
    assert_eq!(
        restored["versions"].as_array().map(Vec::len),
        Some(4),
        "OW-15: the restored declaration log is the artifact's, four entries; read: {restored}"
    );
    assert_eq!(
        restored["valid"],
        json!(true),
        "OW-15/OW-S3b/M-1: a self-consistent artifact restores a valid wiki; read: {restored}"
    );
    assert_eq!(
        restored["errors"],
        json!([]),
        "OW-15: and no findings; read: {restored}"
    );
    assert_eq!(
        keys_of(&restored["counts"]),
        set_of(&[
            "nodeTypes",
            "relationshipTypes",
            "properties",
            "constraints"
        ]),
        "OW-7/OW-14: the per-wiki read's counts are the four custom names in the read's camelCase \
         spelling (the block's are snake_case); read: {restored}"
    );
    assert_eq!(
        restored["counts"]["nodeTypes"], block["counts"]["node_types"],
        "OW-14/OW-15: the restored read's `nodeTypes` is the block's `node_types`; read: \
         {restored}, block: {block}"
    );
    assert_eq!(
        restored["registrySchemaVersion"],
        json!(REGISTRY_SCHEMA_VERSION),
        "OW-2: one store format number, 4; read: {restored}"
    );

    // (2) The instance rows: the same rows, in the same order.
    for (type_name, before) in [("Person", &source_person), ("Animal", &source_animal)] {
        let after = plain_json(&target.instances_of(&w, type_name).await, 200);
        assert_eq!(
            after["total"], before["total"],
            "OW-9/OW-15: `total` for {type_name} is the source's; before: {before}, after: {after}"
        );
        assert_eq!(
            after["items"], before["items"],
            "OW-9/OW-15: the restored `{type_name}` rows are the source's rows — same identity, \
             same properties, in the same order; before: {before}, after: {after}"
        );
    }
    let person_rows = plain_json(&target.instances_of(&w, "Person").await, 200);
    let animal_rows = plain_json(&target.instances_of(&w, "Animal").await, 200);
    assert_eq!(
        person_rows["items"].as_array().map(Vec::len).unwrap_or(0)
            + animal_rows["items"].as_array().map(Vec::len).unwrap_or(0),
        2,
        "OW-15: both annotation rows landed — one per entity/type/identity; person: {person_rows}, \
         animal: {animal_rows}"
    );
    for row in person_rows["items"]
        .as_array()
        .expect("items")
        .iter()
        .chain(animal_rows["items"].as_array().expect("items"))
    {
        assert_eq!(
            row["identity"]["nodeId"],
            json!("n1"),
            "OW-14/OW-15: the restored row carries the artifact's identity; row: {row}"
        );
    }

    // (3) `counts.instances` agrees with them, on the re-export as well.
    let re = target.export_body(&w).await;
    assert_eq!(
        re["counts"]["instances"],
        json!(2),
        "WX-5(iv)/OW-15: the re-export counts the two restored rows: {re}"
    );
    assert_eq!(
        re["counts"], a["counts"],
        "§10.1: `documents`, `facts` and `instances` agree with the artifact's: re: {re}, \
         artifact: {a}"
    );
    assert_eq!(
        re["ontology_version"], block["version"],
        "OW-14/WX-3: the re-export's second token is the restored wiki's version — the block's; \
         re: {re}"
    );
}

// =============================================================================================
// The `dropped` shape — REVISION 5 / §4.2
// =============================================================================================

/// **REVISION 5 (the `dropped` shape) / §4.2 / OW-15 — a clean restore reports `dropped` as
/// counts, and the `instance` kind is never skipped.**
///
/// `dropped.annotations` / `dropped.instances` are the retired stage-2 strings' replacement: each
/// is a **number**, `0` on a clean restore, the same shape `dropped.attestation_bindings` already
/// had. `annotations` tracks `instances` (an annotation has no item family of its own — OW-14
/// carries it as an `instance`). `skipped.kinds` does not list `instance`: stage 3 knows the kind.
/// `imported` gains **no** `instances` member (§4.2's success table is unchanged).
#[tokio::test]
async fn ow15_a_clean_restore_reports_dropped_as_counts_and_never_skips_the_instance_kind() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;
    let src = annotated_source(&source).await;

    let p = import_ok(&target.import(&src.wiki, &src.body).await);

    let dropped = p["dropped"]
        .as_object()
        .unwrap_or_else(|| panic!("§4.2: `dropped` is one object; payload: {p}"));
    for member in ["attestation_bindings", "annotations", "instances"] {
        let v = dropped
            .get(member)
            .unwrap_or_else(|| panic!("§4.2: `dropped.{member}` is present; payload: {p}"));
        assert!(
            v.is_u64() || v.is_i64(),
            "REVISION 5: `dropped.{member}` is a **count**, not the retired stage-2 string; got \
             {v:?} in: {p}"
        );
        assert_eq!(
            v,
            &json!(0),
            "REVISION 5: every unrestorable row is a refusal, so a `200` carries 0 for \
             `dropped.{member}`; payload: {p}"
        );
    }
    assert_eq!(
        p["dropped"]["annotations"], p["dropped"]["instances"],
        "REVISION 5: `dropped.annotations` tracks `dropped.instances` — an annotation travels as \
         an `instance` item, so the two are the same number; payload: {p}"
    );

    assert_eq!(
        p["skipped"]["items"],
        json!(0),
        "§4.2: nothing in a known-kind artifact is skipped; payload: {p}"
    );
    let kinds = p["skipped"]["kinds"]
        .as_array()
        .unwrap_or_else(|| panic!("§4.2: `skipped.kinds` is an array; payload: {p}"))
        .iter()
        .map(|k| k.as_str().unwrap_or("<non-string>").to_string())
        .collect::<Vec<_>>();
    assert!(
        !kinds.iter().any(|k| k == "instance"),
        "OW-15 (stage 3): `instance` is a known item kind, so it is restored, not skipped; \
         skipped: {kinds:?} in: {p}"
    );
    assert_eq!(
        kinds,
        Vec::<String>::new(),
        "§4.2: a clean restore skips no family at all; payload: {p}"
    );

    // §4.2's success table is unchanged by stage 3: no new `imported` member.
    assert_eq!(
        keys_of(&p["imported"]),
        set_of(&["wiki", "documents", "facts"]),
        "REVISION 5 (reading 7)/§4.2: `imported` stays `{{wiki, documents, facts}}` — the counts a \
         consumer needs are in the artifact and the re-export's `counts.instances`; payload: {p}"
    );
}

// =============================================================================================
// The round trip — WI-5 / §10.1 (reopened by REVISION 5)
// =============================================================================================

/// **WI-5 / §10.1 (as reopened by REVISION 5) / INV-WI-3 — `export → import → export` reproduces
/// the projection, ontology and instance rows included, and the volatile members move.**
///
/// The projection is the contract's own comparator: documents (nodes/edges in order, titles, tags,
/// author, state, timestamps), facts (citations, home, `updated_at`, authorship), the `counts`, the
/// canonical declaration set, the block's `version`/`definitions`/`valid`/`errors`/four counts, the
/// declaration log (content hash excluded — recomputed on the target) and the instance rows in the
/// pinned order. What §10.1 says cannot round-trip is asserted on its own: every restored document
/// lands at **revision 0** (the artifact's were 1) and the re-export's `watermark` is a decimal of
/// the **target's** own sequence — the artifact's value travels only as `source.watermark`.
#[tokio::test]
async fn wi5_10_1_the_round_trip_projection_includes_the_ontology_and_the_instance_rows() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;
    let src = annotated_source(&source).await;

    let artifact_revisions: Vec<u64> = items_of(&src.body)
        .iter()
        .filter(|i| kind_of(i) == "document")
        .map(|i| {
            i["document"]["revision"]
                .as_u64()
                .unwrap_or_else(|| panic!("the artifact's document carries `revision`: {i}"))
        })
        .collect();
    assert!(
        artifact_revisions.iter().all(|r| *r > 0),
        "fixture: the source's documents carry a non-zero revision (the update write); got \
         {artifact_revisions:?}"
    );

    let p = import_ok(&target.import(&src.wiki, &src.body).await);
    let re = target.export_body(&src.wiki).await;

    assert_eq!(
        projection(&re),
        projection(&src.body),
        "§10.1 (REVISION 5): the re-export's projection equals the artifact's — documents, facts, \
         counts, the canonical declaration set, the block's version/definitions/validity, the \
         declaration log (hash excluded) and the instance rows; re: {re}, artifact: {}",
        src.body
    );

    // The volatile members, named and asserted on their own.
    let mut revisions = Vec::new();
    for item in items_of(&re) {
        if kind_of(&item) == "document" {
            revisions.push(
                item["document"]["revision"]
                    .as_u64()
                    .unwrap_or_else(|| panic!("the re-export carries `revision`: {item}")),
            );
        }
    }
    assert!(
        revisions.iter().all(|r| *r == 0),
        "WI-5/§10.1: `revision` is history and does not round-trip — every restored document sits \
         at 0 while the artifact's were {artifact_revisions:?}; re: {re}"
    );
    assert_eq!(
        p["source"]["watermark"], src.body["watermark"],
        "§10.1: `watermark` is the source store's sequence and travels only as provenance; \
         payload: {p}"
    );
    let re_watermark = re["watermark"]
        .as_str()
        .unwrap_or_else(|| panic!("WX-3: the re-export carries a decimal `watermark`: {re}"));
    assert!(
        !re_watermark.is_empty() && re_watermark.chars().all(|c| c.is_ascii_digit()),
        "WX-3/§10.1: the re-export's `watermark` is a decimal of the **target's** own sequence, \
         not the artifact's; got {re_watermark:?} in: {re}"
    );
    assert_eq!(
        re["ontology"]["definitions"],
        json!("own"),
        "OW-14/REVISION 5: a fresh restore is `definitions:\"own\"` — `forked:true` is unreachable \
         from a never-forked store, so no restored declaration is inherited; re: {re}"
    );

    // Every kind the artifact carried is present again, and the instance rows are the two.
    let kinds: BTreeSet<String> = items_of(&re).iter().map(kind_of).collect();
    assert_eq!(
        kinds,
        set_of(&["document", "fact", "instance"]),
        "OW-14/§10.1: the restored wiki carries all three item families it was given; re: {re}"
    );
    assert_eq!(
        instance_items(&re).len(),
        2,
        "OW-15: the two annotation rows round-trip; re: {re}"
    );
}

// =============================================================================================
// The refusals — OW-15 / INV-WI-1, each with nothing written
// =============================================================================================

/// **OW-15 / OW-S3b (H-1) / INV-WI-1 — a repeated `(entity, type, identity)` among the `instance`
/// items is a 400 naming all three, with nothing written.**
///
/// The restore `MERGE`s an annotation row by identity, so without this guard a repeat would write
/// **one** row where the artifact carried two — the second item's property values replacing the
/// first's — and `dropped.instances` would still answer `0`. The artifact is otherwise
/// self-consistent (`counts.instances` counts the **distinct** identities, so it stays 1).
#[tokio::test]
async fn ow15_a_duplicate_instance_identity_is_refused_naming_entity_type_and_identity() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;
    let src = annotated_source(&source).await;

    let mut bad = src.body.clone();
    let idx = first_instance_index(&bad);
    // The exact same `(entity, type, identity)` again, carrying a different property map: the
    // collapse H-1 refuses (`MERGE` would keep one row and let the second item's values win).
    let mut duplicate = items_of(&bad)[idx].clone();
    duplicate["properties"] = json!({});
    let entity = duplicate["entity"]
        .as_str()
        .unwrap_or_else(|| panic!("OW-14: the item names its entity: {duplicate}"))
        .to_string();
    let type_name = duplicate["type"]
        .as_str()
        .unwrap_or_else(|| panic!("OW-14: the item names its type: {duplicate}"))
        .to_string();
    let doc = duplicate["identity"]["documentId"]
        .as_str()
        .unwrap_or_else(|| panic!("OW-14: the item names its document: {duplicate}"))
        .to_string();
    bad["items"].as_array_mut().expect("items").push(duplicate);
    assert_eq!(
        bad["counts"]["instances"],
        json!(2),
        "fixture: `counts.instances` counts the distinct identities, so the duplicate does not \
         move it: {bad}"
    );

    let head_before = target.changes_snapshot().await.0;
    let (code, message) = nested_error(&target.import(&src.wiki, &bad).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-15/H-1: an in-artifact duplicate is a malformed artifact (400), never the store's 409"
    );
    message_contains(&message, &[&entity, &type_name, &doc]);

    nothing_written(&target, &src.wiki, head_before).await;
}

/// **OW-15 / OW-S3b (H-2) / INV-WI-1 — the block is *this wiki's* registry, not provenance to
/// re-base: a block whose `wiki_id` or `wiki_term` disagrees with the path wiki is a 400 naming
/// both values, with nothing written.**
///
/// Both arms ride one target: a refusal leaves no residue, so the second attempt is a clean first
/// attempt (WI-4's retry rule), which is itself the "nothing written" proof.
#[tokio::test]
async fn ow15_a_block_naming_another_wiki_is_refused_naming_both_values() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;
    let src = annotated_source(&source).await;
    let w = src.wiki.clone();
    let block = block_of(&src.body).clone();
    let term = block["wiki_term"]
        .as_str()
        .unwrap_or_else(|| panic!("OW-14: the block names its term: {block}"))
        .to_string();
    let head_before = target.changes_snapshot().await.0;

    // (a) the block's `wiki_id` names another wiki.
    let mut bad = src.body.clone();
    bad["ontology"]["wiki_id"] = json!("wiki-elsewhere");
    let (code, message) = nested_error(&target.import(&w, &bad).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-15/H-2: a block lifted from another wiki is a validation refusal, never a silent \
         re-base"
    );
    message_contains(&message, &[&w, "wiki-elsewhere"]);
    nothing_written(&target, &w, head_before).await;

    // (b) the block's `wiki_term` is not the term recomputed from the id.
    let mut bad = src.body.clone();
    bad["ontology"]["wiki_term"] = json!("wiki_elsewhere");
    let (code, message) = nested_error(&target.import(&w, &bad).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-15/H-2: the same refusal for the term"
    );
    message_contains(&message, &["wiki_elsewhere", &term]);
    nothing_written(&target, &w, head_before).await;

    // And the untouched artifact still lands — nothing from either refusal persisted.
    let landed = import_ok(&target.import(&w, &src.body).await);
    let (head_after, _) = target.changes_snapshot().await;
    assert_eq!(
        Some(head_after),
        landed["rows"].as_u64(),
        "WI-4/WI-14: on a store whose head was 0, the head after the good import is exactly that \
         import's `rows` — neither refusal reserved a `seq`; payload: {landed}"
    );
    let restored = plain_json(&target.wiki_ontology(&w).await, 200);
    assert_eq!(
        restored["wikiTerm"],
        json!(term),
        "OW-15: the term is recomputed on the target and equals the block's when the two agree; \
         read: {restored}"
    );
}

/// **OW-15 / §3.5 (reserved names) / INV-WI-1 — a block declaring a **reserved** name is a 400
/// before any write.**
///
/// A wiki does not get to shadow a reserved token, in any wiki: the reservation is store-global
/// (OW-1/OW-5). The artifact here is a one-type wiki whose type is re-pointed at the storage label
/// `Doc` (ERRATA E6's reachable reserved-name probe); the log entry is re-pointed with it, so the
/// only defect the artifact carries is the reserved name.
#[tokio::test]
async fn ow15_a_reserved_declaration_name_in_the_block_is_refused_before_any_write() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;
    let src = declared_only_source(&source).await;
    let head_before = target.changes_snapshot().await.0;

    let mut bad = src.body.clone();
    assert_eq!(
        bad["ontology"]["node_types"].as_array().map(Vec::len),
        Some(1),
        "fixture: the source declares exactly one node type: {bad}"
    );
    bad["ontology"]["node_types"][0]["name"] = json!("Doc");
    assert_eq!(
        bad["ontology"]["versions"].as_array().map(Vec::len),
        Some(1),
        "fixture: and the log has its one entry: {bad}"
    );
    bad["ontology"]["versions"][0]["name"] = json!("Doc");

    let (code, message) = nested_error(&target.import(&src.wiki, &bad).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-15/§3.5: a reserved declaration name is the declaration surface's own 400"
    );
    message_contains(&message, &["Doc"]);

    nothing_written(&target, &src.wiki, head_before).await;
}

/// **OW-15 / INV-WI-1 — an `instance` item whose `type` the artifact's block does not declare is a
/// 400 with nothing written.**
///
/// The import's declaration set is **exactly the block's**, so a type the block does not carry
/// cannot be declared for the row to land under. `counts.instances` is moved with the added item
/// so the distinct-identity count stays self-consistent and the type check is the only defect.
#[tokio::test]
async fn ow15_an_instance_type_absent_from_the_block_is_refused() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;
    let src = annotated_source(&source).await;
    let head_before = target.changes_snapshot().await.0;

    let mut bad = src.body.clone();
    let idx = first_instance_index(&bad);
    let mut ghost = items_of(&bad)[idx].clone();
    ghost["type"] = json!("Ghost");
    ghost["properties"] = json!({});
    bad["items"].as_array_mut().expect("items").push(ghost);
    bad["counts"]["instances"] = json!(3);

    let (code, message) = nested_error(&target.import(&src.wiki, &bad).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-15: an instance whose type is absent from the block is a validation refusal"
    );
    message_contains(&message, &["Ghost"]);

    nothing_written(&target, &src.wiki, head_before).await;
}

/// **OW-15 / OW-6 / INV-WI-1 — an `instance` item whose `wikiId` disagrees with the imported wiki is
/// a 400 with nothing written.**
///
/// It is a foreign annotation, and OW-6 says one cannot be expressed: the wiki is **derived** from
/// the document, never an argument, so a carried `wikiId` that disagrees has no landing place.
#[tokio::test]
async fn ow15_an_instance_whose_wiki_id_disagrees_is_refused() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;
    let src = annotated_source(&source).await;
    let w = src.wiki.clone();
    let head_before = target.changes_snapshot().await.0;

    let mut bad = src.body.clone();
    let idx = first_instance_index(&bad);
    let item = bad["items"]
        .as_array_mut()
        .expect("items")
        .get_mut(idx)
        .unwrap_or_else(|| panic!("fixture: the instance item exists at {idx}"));
    item["wikiId"] = json!("wiki-elsewhere");
    assert_eq!(
        bad["items"][idx]["wikiId"],
        json!("wiki-elsewhere"),
        "fixture: the item's wiki disagrees with the path wiki"
    );

    let (code, message) = nested_error(&target.import(&w, &bad).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-15/OW-6: a foreign annotation is a validation refusal"
    );
    message_contains(&message, &[&w, "wiki-elsewhere"]);

    nothing_written(&target, &w, head_before).await;
}

/// **OW-15 (the orphan arm: REFUSE) / INV-WI-1 — an `instance` identity that does not resolve on the
/// target is a 400 with nothing written.**
///
/// The wire-reachable form is an artifact whose `instance` item names a document the artifact does
/// not carry (REVISION 5: "a genuine export with that document item removed"). A **re-point has no
/// contract target**, and travel-and-flag would need a new field, so the arm chosen is refuse. The
/// refusal's wording is **not** pinned by the contract, so this cell asserts the code and the
/// nothing-written rule, not a message.
#[tokio::test]
async fn ow15_an_instance_identity_that_does_not_resolve_is_refused() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;
    let src = annotated_source(&source).await;
    let head_before = target.changes_snapshot().await.0;

    let mut bad = src.body.clone();
    let idx = first_instance_index(&bad);
    let carried: BTreeSet<String> = items_of(&bad)
        .iter()
        .filter(|i| kind_of(i) == "document")
        .map(|i| {
            i["document"]["document_id"]
                .as_str()
                .expect("a document id")
                .to_string()
        })
        .collect();
    let orphan = "doc-999999";
    assert!(
        !carried.contains(orphan),
        "fixture: the orphan's document is not in the artifact; carried: {carried:?}"
    );
    let item = bad["items"]
        .as_array_mut()
        .expect("items")
        .get_mut(idx)
        .unwrap_or_else(|| panic!("fixture: the instance item exists at {idx}"));
    item["identity"]["documentId"] = json!(orphan);

    let (code, _message) = nested_error(&target.import(&src.wiki, &bad).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-15 (orphan arm = REFUSE): an identity the target cannot resolve is a 400, never a \
         silent skip and never a re-point"
    );

    nothing_written(&target, &src.wiki, head_before).await;
}

/// **REVISION 5 (M-3) / INV-WI-1 — the declaration log is validated at decode, not carried: an
/// entry whose `op` is a third token, or whose `version` post-dates the block, is a 400 naming the
/// entry, with nothing written.**
///
/// `op` is §6.1's closed `add`/`tombstone` pair, and the log is the wiki's **declaration history**,
/// so it cannot post-date the wiki's own content token. Both arms ride one target, and the
/// untouched artifact then lands — the retry rule proving neither attempt persisted.
#[tokio::test]
async fn ow15_a_declaration_log_entry_with_a_third_op_or_a_later_version_is_refused() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;
    let src = annotated_source(&source).await;
    let w = src.wiki.clone();
    let block_version = block_of(&src.body)["version"]
        .as_u64()
        .unwrap_or_else(|| panic!("OW-14: the block carries a numeric version: {}", src.body));
    let head_before = target.changes_snapshot().await.0;

    // (a) an `op` outside the closed pair.
    let mut bad = src.body.clone();
    bad["ontology"]["versions"][0]["op"] = json!("remove");
    let entry_version = bad["ontology"]["versions"][0]["version"]
        .as_u64()
        .expect("the entry carries its version");
    let (code, message) = nested_error(&target.import(&w, &bad).await, 400);
    assert_eq!(
        code, "validation_error",
        "REVISION 5/M-3: a log entry with a third op is a validation refusal"
    );
    message_contains(&message, &["remove", &entry_version.to_string()]);
    nothing_written(&target, &w, head_before).await;

    // (b) an entry above the block's own version.
    let mut bad = src.body.clone();
    let ahead = block_version + 1;
    bad["ontology"]["versions"][0]["version"] = json!(ahead);
    let op = bad["ontology"]["versions"][0]["op"]
        .as_str()
        .expect("the entry carries its op")
        .to_string();
    let (code, message) = nested_error(&target.import(&w, &bad).await, 400);
    assert_eq!(
        code, "validation_error",
        "REVISION 5/M-3: an entry above the block's version is a validation refusal"
    );
    assert!(
        message.contains(&ahead.to_string()) && message.to_lowercase().contains(&op.to_lowercase()),
        "REVISION 5/M-3: **both** refusals name the entry's version **and op** — the post-dating \
         arm must name `{op}` and {ahead}, as the third-op arm names `remove`; message: {message:?}"
    );
    nothing_written(&target, &w, head_before).await;

    // The untouched artifact is a clean first attempt.
    let landed = import_ok(&target.import(&w, &src.body).await);
    let (head_after, _) = target.changes_snapshot().await;
    assert_eq!(
        Some(head_after),
        landed["rows"].as_u64(),
        "WI-4/WI-14: the head after the good import is exactly that import's `rows` — neither \
         refused log attempt reserved a `seq`; payload: {landed}"
    );
    let restored = plain_json(&target.wiki_ontology(&w).await, 200);
    assert_eq!(
        restored["versions"].as_array().map(Vec::len),
        Some(4),
        "OW-15: the accepted restore carries the artifact's four-entry log; read: {restored}"
    );
}

// =============================================================================================
// Purity — WI-4 / WI-14 / OW-6
// =============================================================================================

/// **WI-4 / WI-14 / OW-6 / INV-WI-1 — the restore is one transaction whose annotation rows write
/// **no** `/changes` row, and no pre-existing document moves.**
///
/// The import's row budget is `1 + documents + facts` (WI-14); the two restored annotation rows
/// add **none**, because an annotation write emits no `:Change` row and moves no head (OW-6) — that
/// is the very reason OW-14 pins a second token. A document and a wiki that already exist on the
/// target are read before and after and are byte-identical, and the only kinds the import writes
/// are the three landed ones.
#[tokio::test]
async fn wi4_the_restore_writes_no_change_row_for_the_annotations_and_no_other_document_moves() {
    let target = Server::spawn().await;
    // The target's own pre-existing content. `wiki-0`/`doc-0` are the target allocator's first
    // ids, so the artifact below is built with burned source ids and cannot collide (WI-2's
    // precondition is a *refusal*, not a remap).
    let pre_wiki = target.create_wiki("pre-existing").await;
    let pre_doc = target.create_document(&pre_wiki, "untouched").await;
    target.with_node(&pre_doc).await;
    let pre_body_before = target.document_result(&pre_doc).await;
    let pre_wiki_ontology_before = plain_json(&target.wiki_ontology(&pre_wiki).await, 200);
    let (head_before, _) = target.changes_snapshot().await;

    let source = Server::spawn().await;
    // Burn `doc-0`/`doc-1` on the source (the counter is store-global, E5.7) so the artifact's
    // documents and wiki cannot collide with the target's pre-existing ids.
    let burn_wiki = source.create_wiki("burn").await;
    source.create_document(&burn_wiki, "burn one").await;
    source.create_document(&burn_wiki, "burn two").await;
    let src = annotated_source(&source).await;

    let artifact_docs: Vec<String> = items_of(&src.body)
        .iter()
        .filter(|i| kind_of(i) == "document")
        .map(|i| {
            i["document"]["document_id"]
                .as_str()
                .expect("a document id")
                .to_string()
        })
        .collect();
    assert!(
        !artifact_docs.contains(&pre_doc),
        "fixture: the artifact's documents ({artifact_docs:?}) do not include the target's \
         pre-existing document {pre_doc}"
    );

    let p = import_ok(&target.import(&src.wiki, &src.body).await);

    let rows = p["rows"]
        .as_u64()
        .unwrap_or_else(|| panic!("WI-14: `rows` is a number; payload: {p}"));
    assert_eq!(
        rows,
        json!(4),
        "WI-14: `rows = 1 + documents(2) + facts(1)` — the two restored annotation rows are not \
         rows; payload: {p}"
    );
    let (head_after, feed_rows) = target.changes_snapshot().await;
    assert_eq!(
        head_after,
        head_before + rows,
        "WI-14/OW-6: the import reserves exactly `rows` contiguous seqs — one `create_wiki`, two \
         `create_document`, one `create_fact` — and an annotation adds none; before: {head_before}, \
         after: {head_after}, rows: {rows}"
    );
    for (cursor, kind) in feed_rows.iter().filter(|(c, _)| *c > head_before) {
        assert!(
            ["create_wiki", "create_document", "create_fact"].contains(&kind.as_str()),
            "WI-14: the restore reuses the landed kinds only — no new `/changes` kind, and no row \
             for an ontology write; row {cursor} is {kind:?}"
        );
    }

    // The target's own document is untouched: revision, state and timestamps all stand.
    let pre_body_after = target.document_result(&pre_doc).await;
    assert_eq!(
        pre_body_after, pre_body_before,
        "INV-WI-1/§10.1: a restore into another wiki moves no pre-existing document's result — \
         `revision`, `state` and `updated_at` included"
    );
    assert_eq!(
        plain_json(&target.wiki_ontology(&pre_wiki).await, 200),
        pre_wiki_ontology_before,
        "INV-WI-7 (as superseded): the restore writes the **artifact's** wiki record and no other \
         wiki's — the target's own registry is byte-identical"
    );

    // The restored wiki's own read did move — otherwise the assertions above could be vacuous.
    let restored = plain_json(&target.wiki_ontology(&src.wiki).await, 200);
    assert_eq!(
        restored["version"],
        json!(6),
        "OW-15: the restored wiki carries the artifact's version; read: {restored}"
    );
}

// =============================================================================================
// The block's `valid:false` — REVISION 5's recomputed verdict
// =============================================================================================

/// **REVISION 5 (`valid`/`errors` recomputed, never copied) / OW-S3b (M-1/M-2) — a hand-assembled
/// block carrying `valid:false` with an `errors` entry is **accepted**, and the restored wiki reads
/// `valid:true`/`errors:[]`.**
///
/// The reading the contract gives, stated: the restore does **not** trust the block's verdict. The
/// source finding names a state the artifact's own rows cannot reproduce, and copying it would
/// assert a finding about rows this store does not hold. So the block's `valid:false` is not a
/// refusal — it is discarded — and the response's `payload.valid` is the verdict the post-commit
/// sweep wrote (empty finding set ⇒ `true`).
#[tokio::test]
async fn ow15_a_block_carrying_valid_false_is_accepted_and_the_restore_recomputes_the_verdict() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;
    let src = annotated_source(&source).await;

    let mut bad = src.body.clone();
    bad["ontology"]["valid"] = json!(false);
    bad["ontology"]["errors"] = json!(["a finding the source's rows carried, not these"]);

    let p = import_ok(&target.import(&src.wiki, &bad).await);
    assert_eq!(
        p["valid"],
        json!(true),
        "REVISION 5/OW-S3b M-1: the block's `valid:false` is not copied and not refused — the \
         response's verdict is the post-commit sweep's, `true` over a self-consistent restore; \
         payload: {p}"
    );

    let restored = plain_json(&target.wiki_ontology(&src.wiki).await, 200);
    assert_eq!(
        restored["valid"],
        json!(true),
        "REVISION 5: the restored wiki's own read recomputes `valid` from the finding set it can \
         see; read: {restored}"
    );
    assert_eq!(
        restored["errors"],
        json!([]),
        "REVISION 5: and serves no findings the source's block claimed; read: {restored}"
    );
    assert_eq!(
        restored["version"],
        block_of(&bad)["version"],
        "OW-15: discarding the verdict changes no content token — the version is still the \
         block's; read: {restored}"
    );

    // The rows are the artifact's, so the refusal was never the alternative.
    let instances = plain_json(&target.instances_of(&src.wiki, "Person").await, 200);
    assert_eq!(
        instances["total"],
        json!(1),
        "OW-15: the annotation rows landed as usual; read: {instances}"
    );
}
