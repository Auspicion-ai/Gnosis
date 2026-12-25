//! Per-wiki graph import (restore) — **BLIND-GREENS executable set**.
//!
//! **Author-role:** `blind_test_writer`. No `src/**`, no `tests/wiki_import.rs` and no
//! `engine-wire-contract.md` §14.15 was read while this set was authored. Every expectation is
//! traceable to the two contracts the import is *derived* from:
//! * `docs/specs/wiki-import-review.md` **revision 4** — the **15 clauses** (`WI-1…WI-15`), the
//!   **9 invariants** (`INV-WI-1…9`), the nine rulings `D-WI-1…D-WI-9` **as ruled**, the
//!   appended `D-WI-RECONSTRUCT` (§8.4), §5's census (`46 / 39 / 40 / 45`), §9's cells
//!   (`T-WI-1…T-WI-30`), §10.1's **content projection** and §10.2's recovery order;
//! * `docs/specs/wiki-export-review.md` — the artifact this route consumes (`WX-*`,
//!   `D-EX-1…7`), the paging members, the watermark and the item shapes.
//!
//! Harness idiom (spawn / hand-over line / HTTP / SSE reading / route-table access) is copied
//! from the landed blind spawned-server suite; **no assertion is copied from any suite**, and
//! every fixture below is declared through the landed routes or assembled from a body the
//! export route itself produced.
//!
//! **Cells: 23.** Each name carries the clause id(s) it derives from; each body repeats them.
//!
//! **Cross-unit widening (OW-S2c, from the delta review).** One cell now asserts **export**
//! behaviour on a genuine stage-2 artifact — `counts.instances`, the `instance` item and
//! `ontology.counts` — a deliberate widening of this import set into the producer's half, so
//! the `dropped.instances` string is exercised against an artifact that really carries rows
//! rather than a hand-built one.
//!
//! **Hermetic.** In-memory boot store only (`GNOSIS_SERVER_STORE_PATH` removed from the child's
//! explicit environment), loopback only, no ambient provider, every spawned child reaped by
//! `Drop`.
//!
//! **A red cell is a finding, never an edit to this file's intent.** The one exception the
//! author reserves is a cell that misreads the contract; every such reading is called out in
//! the cell's own comment and in the report.
//!
//! **Readings this set had to choose** (reported as E5 candidates; each is marked on its cell):
//! * **The artifact is assembled from a body the export route produced**, then rebranded to a
//!   free wiki/document id set (WI-3 makes ids part of the artifact, so a fixture must own
//!   them). A fact's item is rewritten to home at a **real graph node** (`n1`) because WI-7
//!   requires a fact's home **node** to be in the artifact; the landed `createFact` homes a
//!   fact at the virtual node `fact-<key>`, which the export does not carry — that asymmetry is
//!   itself asserted as its own cell (`wi7_a_real_export_that_carries_a_fact_is_importable`),
//!   not hidden inside the fixtures.
//! * **`payload` is compared, not the whole frame**, wherever a body is echoed: `schemaVersion`
//!   and `idFormat` are the frame's (`WI-1`), and the cells assert them once in the envelope
//!   cell.
//! * **`409` is asserted by code and by the id named in the message**, not by a fixed sentence:
//!   WI-2 requires the refusal to *name the id*, not to use one wording.
//! * **`dryRun`'s `applied` is not asserted**: the wire block pins `cursor: null` and
//!   `valid: true` for the preview and says nothing about `applied`; the cell asserts the
//!   members the contract pins and the identity of the body modulo `cursor`.
//! * **The 2 MiB framework bound is probed on `GET /documents`** (a read that takes a body on
//!   this engine) exactly as the brief for this unit states; the *route-scoped* raise is proved
//!   on the import path by a 3 MiB artifact.
//! * **`GET /wikis/:id/incomplete` is the `should have` surface**; the cell reads
//!   `violations[].measuredDocuments`, which is the number the ruling's exclusion moves
//!   (`T-WI-30`). Declaring the rule (`declareRule`, `params.minDistinctDocuments`) and assigning
//!   an instance are **fixture idioms** — the import contract does not pin those routes' bodies
//!   — and each is used only to build a source state.
//! * **"Only the volatile members differ"** is asserted as: the §10.1 content projection is
//!   equal **and** the members the projection excludes are shown to move (`revision` lands at
//!   0 from the artifact's 7; a forged edge `state` is re-derived). A cell cannot assert "and
//!   nothing else" over members it does not know; the projection is the contract's own
//!   definition and is used as-is.

use std::collections::BTreeSet;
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

/// WX-4/WX-5(iii)/D-EX-1: the artifact's own labels, which the import consumes verbatim.
const EXPORT_FORMAT: &str = "provident-graph/1";
const FORMAT_VERSION: i64 = 1;

/// §5.1 (in force after the import unit): **row 46**, one new path, so
/// `46 rows = 39 paths + 7` two-verb paths.
const ROW_COUNT: usize = 47;
const DISTINCT_PATHS: usize = 40;
const EXPORT_ROW: &str = "GET /wikis/:id/export";
const IMPORT_ROW: &str = "POST /wikis/:id/import";

/// D-WI-9 = A: the route's own transport bound (64 MiB), this path only.
const IMPORT_BODY_MAX_BYTES: usize = 67_108_864;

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

/// WI-1: the import's frame is the batch's — two header fields and a **bespoke `payload`**,
/// no `method` token, no `args`.
fn import_frame(payload: Value) -> Value {
    json!({
        "schemaVersion": SCHEMA_VERSION,
        "idFormat": ID_FORMAT,
        "payload": payload
    })
}

/// The smallest graph the CRUD family accepts: one content node, its `doc-head` and its
/// `doc-end`. It is the graph every exported document fixture starts from, and it is what
/// makes a citation to `n1` resolvable.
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

/// The numeric suffix of a scheme id (`doc-10` → 10). `WI-3` pins the scheme and the bound.
fn id_suffix(id: &str) -> u64 {
    id.rsplit_once('-')
        .unwrap_or_else(|| panic!("WI-3: a scheme id carries a hyphen: {id}"))
        .1
        .parse()
        .unwrap_or_else(|e| panic!("WI-3: the suffix is a canonical decimal: {id} ({e})"))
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
            .timeout(Duration::from_secs(60))
            .build()
            .expect("build the client");
        let anon = reqwest::Client::builder()
            .timeout(Duration::from_secs(60))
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

    /// The status of `GET /documents/:id` **as the family requires it** — with the F2 body.
    /// A body-less GET is a frame refusal (`400`), not evidence about the document, so a cell
    /// that asks "does this document exist?" must use this probe.
    async fn document_status(&self, doc: &str) -> u16 {
        let body = envelope(
            "getDocument",
            json!({ "caller": "user:alice", "documentId": doc }),
        );
        self.send(
            reqwest::Method::GET,
            &format!("/documents/{doc}"),
            Some(serde_json::to_string(&body).expect("a JSON body")),
            false,
        )
        .await
        .unwrap_or_else(|e| panic!("GET /documents/{doc} failed: {e}"))
        .status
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

    async fn declare_node_type(&self, wiki: &str, name: &str) -> Resp {
        let body = envelope(
            "declareOntologyType",
            json!({ "caller": "user:alice", "wikiId": wiki, "entity": "node", "name": name }),
        );
        self.post("/ontology/types", &body).await
    }

    async fn assign_instance(&self, doc: &str, node: &str, type_name: &str) -> Resp {
        let body = envelope(
            "assignOntologyInstance",
            json!({
                "caller": "user:alice",
                "documentId": doc,
                "nodeId": node,
                "entity": "node",
                "type": type_name
            }),
        );
        self.post("/ontology/instances", &body).await
    }

    /// **Fixture idiom** (not a clause): a `grounded_by` rule with `minDistinctDocuments`.
    /// `T-WI-30` needs the source's own `should have 3` rule to read the fact's place in the
    /// incomplete view; rules are not in the artifact (`N-WI-6`), so each wiki is given one
    /// after its restore.
    async fn declare_grounded_by_rule(&self, wiki: &str, key: &str, min: u32) -> Resp {
        let body = envelope(
            "declareRule",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "ruleKey": key,
                "authorship": authorship(),
                "kind": "grounded_by",
                "severity": "should",
                "appliesTo": { "subjectKind": "fact" },
                "params": { "minDistinctDocuments": min }
            }),
        );
        self.post(&format!("/wikis/{wiki}/rules"), &body).await
    }

    async fn incomplete(&self, wiki: &str) -> Value {
        let r = self.get(&format!("/wikis/{wiki}/incomplete")).await;
        assert_eq!(
            r.status, 200,
            "the incomplete view is 200 for {wiki}: {}",
            r.body
        );
        r.json()
    }

    async fn ontology(&self) -> Value {
        let r = self.get("/ontology").await;
        assert_eq!(r.status, 200, "GET /ontology is 200: {}", r.body);
        r.json()
    }

    async fn wiki_ontology(&self, wiki: &str) -> Value {
        let r = self.get(&format!("/wikis/{wiki}/ontology")).await;
        assert_eq!(
            r.status, 200,
            "GET /wikis/{wiki}/ontology is 200: {}",
            r.body
        );
        r.json()
    }

    async fn instances_of(&self, wiki: &str, type_name: &str) -> Value {
        let r = self
            .get(&format!(
                "/ontology/instances?wikiId={wiki}&type={type_name}"
            ))
            .await;
        assert_eq!(r.status, 200, "GET /ontology/instances is 200: {}", r.body);
        r.json()
    }

    // -- the export surface (the artifact's producer) ----------------------------------------

    /// WX-4: one complete page (`limit=100` is the export's own maximum).
    async fn export_body(&self, wiki: &str) -> Value {
        let r = self.get(&format!("/wikis/{wiki}/export?limit=100")).await;
        assert_eq!(
            r.status, 200,
            "the export is 200 for {wiki}; body: {}",
            r.body
        );
        let v = r.json();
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
        v
    }

    // -- the import route (the unit under test) ----------------------------------------------

    /// `POST /wikis/:id/import` with the artifact as `payload` plus the three members the
    /// export does not carry (WI-1, §4.2 / S-WI-11).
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

    /// `GET /changes` → `(head, [(cursor, kind), …])`. The feed replays from the retention
    /// floor and then tails, so this reads its first frame block(s) and drops the stream.
    async fn changes(&self) -> (u64, Vec<(u64, String)>) {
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
            let chunk = tokio::time::timeout(Duration::from_secs(10), stream.next())
                .await
                .expect("the feed's chunk")
                .expect("the feed yields a chunk")
                .expect("the chunk is bytes");
            text.push_str(&String::from_utf8_lossy(&chunk));
            if text.matches("\n\n").count() >= 2 {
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

/// WI-13/L-2: a §11 refusal nests at **`payload.error`**, in the write families' envelope —
/// and carries no top-level `code` (the two transport codes are the top-level ones).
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
    (code, message)
}

/// WI-13/L-2: the two transport refusals are **top-level** `{code, message}` with no envelope.
fn bare_error(r: &Resp, status: u16) -> (String, String) {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    assert!(
        v.get("payload").is_none(),
        "WI-13: a transport refusal is bare (no envelope); body: {}",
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

/// The 200 envelope (M-1): `{schemaVersion, idFormat, payload}` — a **write** answers in the
/// write families' frame, unlike the export, which has none.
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
        "M-1: the success carries the F2 header; body: {}",
        r.body
    );
    assert_eq!(
        v["idFormat"],
        json!(ID_FORMAT),
        "M-1: the success carries the F2 header; body: {}",
        r.body
    );
    assert!(
        v["payload"].is_object(),
        "M-1: the success carries a payload object; body: {}",
        r.body
    );
    assert!(
        v["payload"].get("method").is_none(),
        "WI-1: the import is not a method-family member, so `payload.method` is absent; body: {}",
        r.body
    );
    let p = v["payload"].clone();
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
    p
}

/// An absent wiki answers `404` on every per-wiki read — the cheapest witness that a refused
/// import created the wiki's record.
fn wiki_absent_404(r: &Resp) {
    assert_eq!(
        r.status, 404,
        "WX-9/WI-2: an absent wiki is 404; got {} — body: {}",
        r.status, r.body
    );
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

// ---------------------------------------------------------------------------------------------
// Artifact fixtures (assembled from a body the export route produced)
// ---------------------------------------------------------------------------------------------

struct Tpl {
    doc: Value,
    fact: Value,
}

/// One document (with `n1` + `doc-head`/`doc-end`) and one fact, taken **from a real export**, so
/// every member name and shape is the producer's, not this file's guess.
async fn template(s: &Server) -> Tpl {
    let w = s.create_wiki("template").await;
    let d = s.create_document(&w, "template document").await;
    let r = s.update_document(&d, "template document").await;
    assert_eq!(r.status, 200, "fixture updateDocument refused: {}", r.body);
    s.create_fact(&w, &d, "tpl-fact", "template value").await;
    let body = s.export_body(&w).await;
    let items = body["items"]
        .as_array()
        .unwrap_or_else(|| panic!("the export carries `items`: {body}"));
    let doc = items
        .iter()
        .find(|i| i["kind"] == json!("document"))
        .unwrap_or_else(|| panic!("the export carries a document item: {body}"))["document"]
        .clone();
    let fact = items
        .iter()
        .find(|i| i["kind"] == json!("fact"))
        .unwrap_or_else(|| panic!("the export carries a fact item: {body}"))["fact"]
        .clone();
    Tpl { doc, fact }
}

/// The artifact's head: the export's own members, plus `counts` recomputed over the items
/// (WI-12's required cross-check), minus nothing. Paging members are kept on purpose — WI-12
/// says they are accepted and ignored.
fn artifact(wiki: &str, name: &str, watermark: &str, docs: Vec<Value>, facts: Vec<Value>) -> Value {
    let counts = json!({ "documents": docs.len(), "facts": facts.len(), "instances": 0 });
    let mut items: Vec<Value> = docs
        .into_iter()
        .map(|d| json!({ "kind": "document", "document": d }))
        .collect();
    items.extend(
        facts
            .into_iter()
            .map(|f| json!({ "kind": "fact", "fact": f })),
    );
    json!({
        "format": EXPORT_FORMAT,
        "format_version": FORMAT_VERSION,
        "wiki_id": wiki,
        "wiki": { "wiki_id": wiki, "name": name },
        "watermark": watermark,
        "limit": 100,
        "cursor": null,
        "complete": true,
        "retry": false,
        "counts": counts,
        "items": items
    })
}

/// A document item rebranded to `wiki`/`id`, with the artifact's recorded `state` and
/// `revision` (history the import must not restore — WI-5).
fn doc_from(tpl: &Value, wiki: &str, id: &str, title: &str, state: &str, revision: u64) -> Value {
    let mut d = tpl.clone();
    d["document_id"] = json!(id);
    d["wiki_id"] = json!(wiki);
    d["title"] = json!(title);
    d["state"] = json!(state);
    d["revision"] = json!(revision);
    d["graph"]["nodes"][0]["document_id"] = json!(id);
    d["graph"]["edges"][0]["source"] = json!([id, "ROOT"]);
    d["graph"]["edges"][0]["target"] = json!([id, "n1"]);
    d["graph"]["edges"][1]["source"] = json!([id, "n1"]);
    d["graph"]["edges"][1]["target"] = json!([id, "END"]);
    d
}

/// Add a `Link` reference edge to an **absent** document, optionally forging its `state`
/// (WI-11: the store's derivation wins, never the artifact's byte).
fn with_link(doc: &mut Value, to_doc: &str, forged_state: Option<&str>) {
    let id = doc["document_id"].clone();
    doc["graph"]["edges"]
        .as_array_mut()
        .expect("a graph edges array")
        .push(json!({
            "source": [id, "n1"],
            "target": [to_doc, "n1"],
            "kind": "Link",
            "state": forged_state,
            "cross_wiki": false,
            "relation_type": null
        }));
}

/// A fact item rebranded to `wiki`/`key`, homed at `home`'s **real** node `n1` (WI-7's home
/// rule) and citing `cites` in order.
fn fact_from(tpl: &Value, wiki: &str, key: &str, home: &str, value: &str, cites: &[&str]) -> Value {
    let mut f = tpl.clone();
    f["fact_key"] = json!(key);
    f["document_id"] = json!(home);
    f["node_id"] = json!("n1");
    f["value"] = json!(value);
    f["citations"] = Value::Array(
        cites
            .iter()
            .map(|d| json!({ "document_id": d, "node_id": "n1", "wiki_id": wiki, "cross_wiki": false }))
            .collect(),
    );
    f
}

/// WI-10 / `D-WI-RECONSTRUCT`: give a document the approval's binding fields, verbatim, as the
/// source's export would have carried them.
fn bind(doc: &mut Value, wiki: &str, fact_key: &str, replaced_doc: &str) {
    doc["attests_wiki"] = json!(wiki);
    doc["attests_fact"] = json!(fact_key);
    doc["attests_replaced_document"] = json!(replaced_doc);
    doc["attests_replaced_node"] = json!("n1");
}

/// The `attestation` block a read serves for a reconstructed approval (the shape the source's
/// read served, restated on the artifact's fact item so the round trip is comparable).
fn attestation_block(doc: &Value, replaced_doc: &str) -> Value {
    json!({
        "document_id": doc["document_id"],
        "node_id": "n1",
        // The read serves the approval node's own content as the block's reason; the fixture
        // therefore takes it from the document it builds, not from a literal.
        "reason": doc["graph"]["nodes"][0]["value"],
        "authorship": { "source": "Human", "authority": "System" },
        "caller": "",
        "at": doc["created_at"],
        "replaced": { "document_id": replaced_doc, "node_id": "n1" }
    })
}

// ---------------------------------------------------------------------------------------------
// The §10.1 content projection
// ---------------------------------------------------------------------------------------------

/// §10.1: what `export → import → export` must agree on **exactly**. Every member named by the
/// projection is compared; the volatile members (`watermark`, `revision`, edge `state`,
/// `last_seq`, the `ontology` summary) are excluded **because the contract excludes them**, and
/// the cells that can observe them assert them separately.
fn projection(body: &Value) -> Value {
    let mut docs = Vec::new();
    let mut facts = Vec::new();
    for item in body["items"].as_array().expect("items") {
        match item["kind"].as_str().unwrap_or("") {
            "document" => {
                let d = &item["document"];
                let mut edges = d["graph"]["edges"].clone();
                for e in edges.as_array_mut().expect("edges") {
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
            other => panic!("WX-5: only document and fact items exist; got {other}"),
        }
    }
    docs.sort_by(|a, b| a["document_id"].as_str().cmp(&b["document_id"].as_str()));
    facts.sort_by(|a, b| a["fact_key"].as_str().cmp(&b["fact_key"].as_str()));
    json!({
        "wiki": { "wiki_id": body["wiki"]["wiki_id"], "name": body["wiki"]["name"] },
        "counts": body["counts"],
        "documents": docs,
        "facts": facts,
    })
}

// =============================================================================================
// WI-1 — the route, its position and its frame
// =============================================================================================

/// **WI-1 / §5.1.** `route_bijection()` carries **46** rows over **39** distinct paths; the
/// import is **row 46** and is exactly `POST /wikis/:id/import`; the export stays **row 45**;
/// the import is **not** an eighth two-verb path, so `46 − 39 = 7` holds and exactly **one**
/// row names the path.
#[test]
fn wi1_route_bijection_carries_the_import_as_row_46_on_one_new_path() {
    let table = gnosis::route_bijection();
    assert_eq!(
        table.len(),
        ROW_COUNT,
        "WI-1/§5.1: route_bijection() carries 46 rows (45 at the import unit's base, + this route)"
    );
    assert_eq!(
        table[45].0, IMPORT_ROW,
        "WI-1: the import is appended as **row 46**; got {:?}",
        table[45]
    );
    assert_eq!(
        table[44].0, EXPORT_ROW,
        "WI-1: rows 1–45 keep their positions, so row 45 is still the export; got {:?}",
        table[44]
    );

    let paths: BTreeSet<&str> = table
        .iter()
        .map(|(r, _)| {
            r.split_once(' ')
                .unwrap_or_else(|| panic!("a row is `<METHOD> <path>`: {r}"))
                .1
        })
        .collect();
    assert_eq!(
        paths.len(),
        DISTINCT_PATHS,
        "WI-1/§5.1: 46 rows over 39 distinct paths; got {paths:?}"
    );
    assert_eq!(
        table.len() - paths.len(),
        7,
        "WI-1: `46 rows = 39 paths + 7` two-verb paths — the import adds a POST-only path, so \
         the difference does not move; rows: {table:?}"
    );

    let import_rows: Vec<&str> = table
        .iter()
        .map(|(r, _)| *r)
        .filter(|r| r.ends_with("/wikis/:id/import"))
        .collect();
    assert_eq!(
        import_rows,
        vec![IMPORT_ROW],
        "WI-1: one row, one verb — the path is POST-only and is not in TWO_VERB_PATHS"
    );
}

/// **WI-1.** The route is **POST-only**: a `GET` on the import path is `405` (the router's own
/// method refusal), and the served success frame is the **write families' envelope**, not the
/// export's plain body.
#[tokio::test]
async fn wi1_the_import_path_is_post_only_and_a_get_is_405() {
    let s = Server::spawn().await;
    let w = s.create_wiki("import-get").await;

    let r = s
        .send(
            reqwest::Method::GET,
            &format!("/wikis/{w}/import"),
            None,
            false,
        )
        .await
        .expect("GET the import path");
    assert_eq!(
        r.status, 405,
        "WI-1: the import row is POST-only, so GET is 405; got {} — body: {}",
        r.status, r.body
    );
}

/// **WI-1 / M-1 / §4.2.** A success is the **F2 envelope** (`{schemaVersion, idFormat, payload}`)
/// with the six difference-reporting members plus the token pair — and **no** `payload.method`:
/// the frame is the batch's, not a method family's.
#[tokio::test]
async fn wi1_a_success_is_the_write_envelope_with_the_difference_report() {
    let s = Server::spawn().await;
    let t = template(&s).await;
    let docs = vec![doc_from(
        &t.doc, "wiki-10", "doc-100", "carried", "Draft", 7,
    )];
    let facts = vec![fact_from(
        &t.fact,
        "wiki-10",
        "k-1",
        "doc-100",
        "v",
        &["doc-100"],
    )];
    let a = artifact("wiki-10", "carried wiki", "4242", docs, facts);

    let p = import_ok(&s.import("wiki-10", &a).await);

    assert_eq!(
        p["imported"]["wiki"],
        json!({ "wiki_id": "wiki-10", "name": "carried wiki" }),
        "§4.2: `imported.wiki` is the wiki that landed: {p}"
    );
    assert_eq!(
        p["imported"]["documents"],
        json!(1),
        "§4.2: `imported.documents` is the verified count: {p}"
    );
    assert_eq!(
        p["imported"]["facts"],
        json!(1),
        "§4.2: `imported.facts` is the verified count: {p}"
    );
    assert_eq!(
        p["by"]["caller"],
        json!("user:alice"),
        "WI-15: the importer's caller is echoed back for the shell's audit: {p}"
    );
    assert_eq!(
        p["by"]["authorship"],
        authorship(),
        "WI-15: the importer's authorship is echoed, not stored: {p}"
    );
    assert_eq!(
        p["source"]["watermark"],
        json!("4242"),
        "§4.2: the artifact's watermark is echoed as provenance: {p}"
    );
    assert_eq!(
        p["source"]["revision_max"],
        json!(7),
        "WI-5: the artifact's largest revision travels only as `source.revision_max`: {p}"
    );
    assert_eq!(
        p["derived"]["revision"],
        json!(0),
        "WI-5: every restored document lands at revision 0: {p}"
    );
    assert_eq!(
        p["dropped"]["annotations"],
        json!(0),
        "§14.15 clause 9 (stage 3): `dropped.annotations` is the count of annotation rows the \
         import could not restore — 0, and the retired string is gone: {p}"
    );
    assert_eq!(
        p["dropped"]["instances"],
        json!(0),
        "§14.15 clause 9 (stage 3): `dropped.instances` is the count of rows the import could \
         not restore — 0 here: {p}"
    );
    assert_eq!(
        p["skipped"]["items"],
        json!(0),
        "WI-12: nothing was skipped in a known-kind artifact: {p}"
    );
    assert_eq!(
        p["rows"],
        json!(3),
        "WI-14: `rows = 1 + documents + facts` — one create_wiki, one create_document, one \
         create_fact: {p}"
    );
    assert_eq!(
        p["valid"],
        json!(true),
        "§4.2: the post-state pass's verdict: {p}"
    );
    assert_eq!(
        p["applied"],
        json!(true),
        "WI-13: the graph landed, so `applied` is true: {p}"
    );
    let cursor = p["cursor"]
        .as_str()
        .unwrap_or_else(|| panic!("WI-14: the response's cursor is the last row's seq: {p}"));
    assert!(
        cursor.parse::<u64>().is_ok(),
        "WI-14: the cursor is a decimal string: {cursor}"
    );
}

// =============================================================================================
// WI-1 / WI-12 / S-WI-11 — the payload is the export body plus three members
// =============================================================================================

/// **§4.2 / S-WI-11 / T-WI-25.** The assembly transform is literally *"send the export body,
/// add three members, delete nothing"*: a **single-page body produced by the export route** is
/// posted as `payload`, unchanged, into a fresh store — and the paging members
/// (`limit`/`cursor`/`complete`/`retry`) are **accepted and ignored**, even when they describe a
/// page that is not complete.
#[tokio::test]
async fn wi12_a_real_single_page_export_body_is_postable_as_it_is() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;

    let w = source.create_wiki("real artifact").await;
    for title in ["first", "second"] {
        let d = source.create_document(&w, title).await;
        let r = source.update_document(&d, title).await;
        assert_eq!(r.status, 200, "fixture updateDocument refused: {}", r.body);
    }
    let body = source.export_body(&w).await;
    let documents = body["counts"]["documents"]
        .as_u64()
        .expect("counts.documents");
    assert_eq!(
        documents, 2,
        "the fixture artifact carries two documents: {body}"
    );

    // The artifact's head, with the paging members left exactly as the export wrote them — and
    // deliberately re-written to describe a *first, incomplete* page: WI-12 says they are
    // ignored, so the whole artifact must still land.
    let mut posted = body.clone();
    posted["limit"] = json!(1);
    posted["cursor"] = json!(format!(
        "{}:0",
        body["watermark"].as_str().expect("watermark")
    ));
    posted["complete"] = json!(false);
    posted["retry"] = json!(false);

    let p = import_ok(&target.import(&w, &posted).await);
    assert_eq!(
        p["imported"]["documents"],
        json!(2),
        "T-WI-25: the body is postable as it is; the paging members describe the page, not the \
         wiki: {p}"
    );
    assert_eq!(
        p["skipped"]["items"],
        json!(0),
        "the artifact's own kinds are all known: {p}"
    );

    // And the content that landed is the artifact's.
    let re = target.export_body(&w).await;
    assert_eq!(
        projection(&re),
        projection(&body),
        "§10.1: posting an export body restores the content projection exactly"
    );
}

// =============================================================================================
// WI-2 — the preconditions
// =============================================================================================

/// **WI-1 / WI-2.** `:id` is authoritative: `payload.wiki_id` **and** `payload.wiki.wiki_id`
/// must both equal it, and a disagreement is a nested **400 `validation_error` naming the three
/// values**.
#[tokio::test]
async fn wi2_the_path_and_both_payload_wiki_ids_must_agree() {
    let s = Server::spawn().await;
    let t = template(&s).await;
    let docs = vec![doc_from(&t.doc, "wiki-20", "doc-200", "d", "Draft", 0)];
    let a = artifact("wiki-20", "agreement", "1", docs, vec![]);

    // (a) the path disagrees with both payload spellings.
    let (code, message) = nested_error(&s.import("wiki-21", &a).await, 400);
    assert_eq!(
        code, "validation_error",
        "WI-1: the wiki-id disagreement is a validation error"
    );
    message_contains(&message, &["wiki-21", "wiki-20"]);

    // (b) the record disagrees with the head: `payload.wiki.wiki_id`.
    let mut a2 = a.clone();
    a2["wiki"]["wiki_id"] = json!("wiki-22");
    let (code, message) = nested_error(&s.import("wiki-20", &a2).await, 400);
    assert_eq!(code, "validation_error", "WI-1: the same refusal");
    message_contains(&message, &["wiki-20", "wiki-22"]);
}

/// **WI-2 / M-3 / INV-WI-9.** Both preconditions are refusals naming the id and writing
/// nothing: an existing **wiki** id, and a **document** id the store already holds (the store's
/// `doc_id` is globally unique, so a sibling wiki's `doc-1` collides too).
#[tokio::test]
async fn wi2_an_existing_wiki_or_document_id_is_a_conflict_naming_it() {
    let s = Server::spawn().await;
    let t = template(&s).await;

    // (a) the wiki already exists — a document-less artifact, so only the wiki can collide.
    let existing = s.create_wiki("already here").await;
    let empty = artifact(&existing, "already here", "1", vec![], vec![]);
    let (code, message) = nested_error(&s.import(&existing, &empty).await, 409);
    assert_eq!(
        code, "conflict",
        "WI-2: an existing wiki is a conflict, not a validation error"
    );
    message_contains(&message, &[&existing]);

    // (b) a document id the store already holds, minted by a *different* wiki.
    let other = s.create_wiki("sibling").await;
    let held = s.create_document(&other, "held").await;
    let docs = vec![doc_from(&t.doc, "wiki-30", &held, "collides", "Draft", 0)];
    let a = artifact("wiki-30", "warm store", "1", docs, vec![]);
    let (code, message) = nested_error(&s.import("wiki-30", &a).await, 409);
    assert_eq!(
        code, "conflict",
        "WI-2(ii): a held document id is a conflict"
    );
    message_contains(&message, &[&held]);

    // Nothing was written for either refusal.
    wiki_absent_404(&s.get("/wikis/wiki-30/export").await);
    let untouched = s.get(&format!("/wikis/{existing}/export?limit=100")).await;
    assert_eq!(
        untouched.status, 200,
        "the pre-existing wiki is still readable: {}",
        untouched.body
    );
    assert_eq!(
        untouched.json()["counts"],
        json!({ "documents": 0, "facts": 0, "instances": 0 }),
        "WI-2: the refused import wrote nothing into the pre-existing wiki: {}",
        untouched.body
    );
}

// =============================================================================================
// WI-3 — identity preserved, the counter raised, never lowered
// =============================================================================================

/// **WI-3 / INV-WI-2 / T-WI-4.** The artifact's ids are the restored wiki's, and the store's
/// single allocator is raised above **every** imported document id: the next `createDocument`
/// allocates above `doc-10`.
#[tokio::test]
async fn wi3_ids_are_preserved_and_the_next_document_allocates_above_them() {
    let s = Server::spawn().await;
    let t = template(&s).await;
    let docs = vec![
        doc_from(&t.doc, "wiki-7", "doc-9", "nine", "Draft", 0),
        doc_from(&t.doc, "wiki-7", "doc-10", "ten", "Draft", 0),
    ];
    let a = artifact("wiki-7", "identity", "1", docs, vec![]);

    import_ok(&s.import("wiki-7", &a).await);

    let landed = s.export_body("wiki-7").await;
    let ids: BTreeSet<String> = landed["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter(|i| i["kind"] == json!("document"))
        .map(|i| {
            i["document"]["document_id"]
                .as_str()
                .expect("id")
                .to_string()
        })
        .collect();
    assert_eq!(
        ids,
        ["doc-9".to_string(), "doc-10".to_string()]
            .into_iter()
            .collect(),
        "WI-3: the artifact's document ids are the restored wiki's — no remap: {landed}"
    );

    let next = s.create_document("wiki-7", "after the import").await;
    assert!(
        id_suffix(&next) > 10,
        "WI-3/INV-WI-2: the counter is raised above every imported document id, so the next \
         allocation is above doc-10; got {next}"
    );
}

/// **WI-3 / I1b-C1 / T-WI-23.** The allocator is **one counter for both halves** of the scheme,
/// so a **document-less** artifact still raises it: after importing `wiki-500` the next
/// `createWiki` is above it — never `wiki-500` again.
#[tokio::test]
async fn wi3_a_document_less_artifact_raises_the_counter_so_the_next_wiki_is_above_it() {
    let s = Server::spawn().await;
    let empty = artifact("wiki-500", "no documents", "1", vec![], vec![]);
    import_ok(&s.import("wiki-500", &empty).await);

    let next = s.create_wiki("after the import").await;
    assert_ne!(
        next, "wiki-500",
        "WI-3 (I1b/C1): a document-less artifact still moves the shared counter, so a later \
         createWiki cannot re-mint the imported wiki id"
    );
    assert!(
        id_suffix(&next) > 500,
        "WI-3: the counter is `max(m.next, 501)`, so the next wiki is above wiki-500; got {next}"
    );
}

/// **WI-3 / B-2 / T-WI-23.** The counter write is a **monotone maximum**, never an assignment:
/// a store that has already issued `doc-1…doc-3` (then deleted them, so they are *burned*) must
/// keep `m.next ≥ 4` after an import of the free ids `doc-0`/`doc-1`, and the next allocation must
/// be `doc-4` — **never** a re-issued `doc-2`.
#[tokio::test]
async fn wi3_the_counter_is_never_lowered_and_a_burned_id_is_not_reissued() {
    let s = Server::spawn().await;
    let t = template(&s).await;
    let w = s.create_wiki("burned ids").await;

    let mut burned = Vec::new();
    for title in ["one", "two", "three"] {
        let id = s.create_document(&w, title).await;
        let r = s.delete_document(&id).await;
        assert_eq!(r.status, 200, "fixture deleteDocument {id}: {}", r.body);
        burned.push(id);
    }

    // The free ids *below* the store's counter: `doc-0` (never issued) and `doc-2` (a gap left
    // by the fixture's own minting order). The counter is at 6 here, and the artifact's own wiki
    // id must not raise it either — `wiki-1` is the one free low id — or the cell would be
    // measuring the wiki half of the same counter instead of the "never lowered" rule.
    let docs = vec![
        doc_from(&t.doc, "wiki-1", "doc-0", "zero", "Draft", 0),
        doc_from(&t.doc, "wiki-1", "doc-2", "two", "Draft", 0),
    ];
    let a = artifact("wiki-1", "counter", "1", docs, vec![]);
    import_ok(&s.import("wiki-1", &a).await);

    let next = s.create_document("wiki-1", "after").await;
    assert_eq!(
        next, "doc-6",
        "WI-3/B-2: `m.next` was 6 before the import and may not be lowered to 3 by the free \
         ids doc-0/doc-2, so the next allocation is doc-6 — never a re-issued burned id \
         (burned: {burned:?})"
    );
}

// =============================================================================================
// WI-6 — state is an initial condition, and the report is ephemeral
// =============================================================================================

/// **WI-6 / D-WI-2 / T-WI-6 / T-WI-28.** A `PUBLISHED` document lands published (read back from
/// the document route) at `revision: 0`; a published document whose **stored reference** the
/// publish gate would refuse is named in the response's **ephemeral** `state_report` with its
/// unresolved count, while a published document with live references is not; and the artifact's
/// forged edge `state` is not what is stored (WI-11).
#[tokio::test]
async fn wi6_state_lands_as_recorded_and_the_report_names_the_unresolved_publication() {
    let s = Server::spawn().await;
    let t = template(&s).await;
    let drafts = doc_from(&t.doc, "wiki-40", "doc-400", "draft", "Draft", 3);
    let live = doc_from(
        &t.doc,
        "wiki-40",
        "doc-401",
        "published live",
        "Published",
        3,
    );
    let mut broken = doc_from(
        &t.doc,
        "wiki-40",
        "doc-402",
        "published broken",
        "Published",
        3,
    );
    with_link(&mut broken, "doc-999", Some("Resolved"));
    let archived = doc_from(&t.doc, "wiki-40", "doc-403", "archived", "Archived", 3);
    let a = artifact(
        "wiki-40",
        "states",
        "1",
        vec![drafts, live, broken, archived],
        vec![],
    );

    let p = import_ok(&s.import("wiki-40", &a).await);

    for (doc, state) in [
        ("doc-400", "Draft"),
        ("doc-401", "Published"),
        ("doc-402", "Published"),
        ("doc-403", "Archived"),
    ] {
        let read = s.document_result(doc).await;
        assert_eq!(
            read["state"],
            json!(state),
            "WI-6: `{doc}` lands as the artifact records it, with no transition replayed: {read}"
        );
        assert_eq!(
            read["revision"],
            json!(0),
            "WI-5/WI-6: a restored document sits at revision 0: {read}"
        );
    }

    let report = p["state_report"]
        .as_array()
        .unwrap_or_else(|| panic!("WI-6: state_report is an array: {p}"));
    assert_eq!(
        report.len(),
        1,
        "WI-6: exactly the published document whose stored reference is unresolved is named \
         (the draft/live/archived documents are not): {p}"
    );
    assert_eq!(
        report[0]["document_id"],
        json!("doc-402"),
        "WI-6: the report names the restored document the publish gate would refuse: {p}"
    );
    assert_eq!(
        report[0]["state"],
        json!("Published"),
        "WI-6: the report repeats the state as recorded: {p}"
    );
    assert_eq!(
        report[0]["unresolved"],
        json!(1),
        "WI-6: the unresolved count is per document: {p}"
    );

    // WI-11: the artifact's forged `Resolved` is dropped; the store derives from the completed
    // wiki, and the target does not exist here.
    let stored = s.document_result("doc-402").await;
    let link = stored["graph"]["edges"]
        .as_array()
        .expect("edges")
        .iter()
        .find(|e| e["kind"] == json!("Link"))
        .unwrap_or_else(|| panic!("the restored document carries its Link edge: {stored}"));
    assert_eq!(
        link["state"],
        json!("Broken"),
        "WI-11: an imported edge state is re-derived, never copied — the artifact said \
         `Resolved` over an absent target: {stored}"
    );
}

// =============================================================================================
// WI-5 / §10.1 — the round trip
// =============================================================================================

/// **WI-5 / §10.1 / INV-WI-3.** `export → import (empty store) → export` agrees **exactly** on the
/// content projection — document set, node/edge sets in order, titles/tags/author/state/
/// timestamps, fact set with citations/home/`updated_at`/`authorship`, and `counts` — while the
/// members the projection excludes move: every `revision` lands at **0** and the edge `state` is
/// the target's derivation.
#[tokio::test]
async fn wi5_10_1_the_round_trip_differs_only_on_the_volatile_members() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;
    let t = template(&source).await;

    let w = "wiki-50";
    let docs = vec![
        doc_from(&t.doc, w, "doc-500", "first", "Published", 7),
        doc_from(&t.doc, w, "doc-501", "second", "Draft", 7),
    ];
    let facts = vec![fact_from(
        &t.fact,
        w,
        "fact-500",
        "doc-500",
        "the value",
        &["doc-500", "doc-501"],
    )];
    let a = artifact(w, "round trip", "999", docs, facts);

    import_ok(&target.import(w, &a).await);
    let re = target.export_body(w).await;

    assert_eq!(
        projection(&re),
        projection(&a),
        "§10.1: the content projection of the re-export equals the artifact's"
    );
    for item in re["items"].as_array().expect("items") {
        if item["kind"] == json!("document") {
            assert_eq!(
                item["document"]["revision"],
                json!(0),
                "WI-5: the artifact's revision (7) is history and is not restored: {item}"
            );
        }
    }
    assert_eq!(
        re["counts"], a["counts"],
        "§10.1: the counts (`documents`, `facts`, `instances`) round-trip: {re}"
    );
}

/// **WI-7 / T-WI-25's fact half.** A real export body that carries a **fact** must be importable
/// as it is — that is the whole compatibility claim ("the export's consumer is the import's
/// producer"). WI-7 requires the fact's home **node** to be in the artifact; this cell asserts the
/// producer and the consumer agree on where a fact lives.
#[tokio::test]
async fn wi7_a_real_export_that_carries_a_fact_is_importable() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;

    let w = source.create_wiki("with a fact").await;
    let d = source.create_document(&w, "home").await;
    let r = source.update_document(&d, "home").await;
    assert_eq!(r.status, 200, "fixture updateDocument refused: {}", r.body);
    source.create_fact(&w, &d, "grounded", "value").await;

    let body = source.export_body(&w).await;
    assert_eq!(
        body["counts"]["facts"],
        json!(1),
        "the fixture artifact carries one fact: {body}"
    );

    let r = target.import(&w, &body).await;
    assert_eq!(
        r.status, 200,
        "WI-7/T-WI-25: the export's own body (one fact) must be postable as the import's \
         payload; got {} — body: {}",
        r.status, r.body
    );
    let p = import_ok(&r);
    assert_eq!(p["imported"]["facts"], json!(1), "the fact landed: {p}");
}

// =============================================================================================
// D-WI-RECONSTRUCT / WI-10 / INV-WI-6 — the approval
// =============================================================================================

/// **D-WI-RECONSTRUCT / WI-10 / INV-WI-6 / T-WI-10(i).** When the artifact is self-consistent —
/// exactly one **cited** document carries `attests_wiki` = this wiki and `attests_fact` = this
/// key — the binding is restored **verbatim**, `dropped.attestation_bindings` is 0, and the
/// restored fact's read serves the **same `attestation` block** the source served. Asserted
/// twice, in two stores, so the block is the artifact's and not one store's accident.
#[tokio::test]
async fn d_wi_reconstruct_the_binding_is_restored_and_the_block_round_trips() {
    let a_store = Server::spawn().await;
    let b_store = Server::spawn().await;
    let t = template(&a_store).await;

    let w = "wiki-60";
    let home = doc_from(&t.doc, w, "doc-600", "fact home", "Draft", 0);
    let mut approval = doc_from(&t.doc, w, "doc-601", "the approval", "Draft", 0);
    approval["graph"]["nodes"][0]["value"] = json!("fiat approval recorded");
    bind(&mut approval, w, "fact-600", "doc-600");
    let block = attestation_block(&approval, "doc-600");
    let mut fact = fact_from(
        &t.fact,
        w,
        "fact-600",
        "doc-600",
        "v",
        &["doc-600", "doc-601"],
    );
    fact["attestation"] = block.clone();

    let a = artifact(w, "approved", "1", vec![home, approval], vec![fact]);

    for store in [&a_store, &b_store] {
        let p = import_ok(&store.import(w, &a).await);
        assert_eq!(
            p["dropped"]["attestation_bindings"],
            json!(0),
            "D-WI-RECONSTRUCT: the artifact is self-consistent, so no binding was dropped: {p}"
        );

        let read = store.document_result("doc-601").await;
        assert_eq!(
            read["attests_wiki"],
            json!(w),
            "WI-10: the binding's wiki is written verbatim on the document it is creating: {read}"
        );
        assert_eq!(
            read["attests_fact"],
            json!("fact-600"),
            "WI-10: the binding's fact key is written verbatim: {read}"
        );

        let served = store.facts_page(w).await;
        let f = served["items"]
            .as_array()
            .expect("items")
            .iter()
            .find(|f| f["fact_key"] == json!("fact-600"))
            .unwrap_or_else(|| panic!("the restored fact is served: {served}"))
            .clone();
        assert_eq!(
            f["attestation"], block,
            "WI-10 / INV-WI-6: the restored fact's read carries the **same** `attestation` block \
             the source served: {f}"
        );
    }
}

/// **D-WI-RECONSTRUCT / WI-10 / T-WI-10(ii)(a).** A binding that names **another wiki** is not
/// self-consistent: no binding is written for the fact, the per-fact `state_report` says
/// `not-bound`, `dropped.attestation_bindings` counts it, the read serves **no** block, and the
/// stored document carries no `attests_` field at all.
#[tokio::test]
async fn d_wi_reconstruct_a_binding_naming_another_wiki_is_not_bound_and_has_no_block() {
    let s = Server::spawn().await;
    let t = template(&s).await;

    let w = "wiki-61";
    let home = doc_from(&t.doc, w, "doc-610", "fact home", "Draft", 0);
    let mut approval = doc_from(&t.doc, w, "doc-611", "the approval", "Draft", 0);
    bind(&mut approval, "wiki-elsewhere", "fact-610", "doc-610");
    let fact = fact_from(
        &t.fact,
        w,
        "fact-610",
        "doc-610",
        "v",
        &["doc-610", "doc-611"],
    );
    let a = artifact(w, "misbound", "1", vec![home, approval], vec![fact]);

    let p = import_ok(&s.import(w, &a).await);

    assert_eq!(
        p["dropped"]["attestation_bindings"],
        json!(1),
        "WI-10: the binding that could not be reconstructed is counted: {p}"
    );
    let report = p["state_report"].as_array().expect("state_report");
    let row = report
        .iter()
        .find(|r| r["fact_key"] == json!("fact-610"))
        .unwrap_or_else(|| {
            panic!("WI-6: the report names the fact whose binding was not bound: {p}")
        });
    assert_eq!(
        row["attestation"],
        json!("not-bound"),
        "WI-10: the per-fact attestation term is `not-bound`: {p}"
    );

    let served = s.facts_page(w).await;
    let f = served["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|f| f["fact_key"] == json!("fact-610"))
        .unwrap_or_else(|| panic!("the fact is served: {served}"))
        .clone();
    assert!(
        f.get("attestation").is_none(),
        "WI-10: without a binding the read serves no `attestation` block: {f}"
    );

    let raw = s
        .send(
            reqwest::Method::GET,
            "/documents/doc-611",
            Some(
                serde_json::to_string(&envelope(
                    "getDocument",
                    json!({ "caller": "user:alice", "documentId": "doc-611" }),
                ))
                .expect("a body"),
            ),
            false,
        )
        .await
        .expect("the document read");
    assert!(
        !raw.body.contains("attests_"),
        "WI-10: the document lands as an ordinary document — no `attests_*` field is stored: {}",
        raw.body
    );
}

/// **D-WI-RECONSTRUCT / WI-10 / T-WI-10(ii)(c).** Two documents that bind the same fact make
/// `|D| = 2`, which is **not** exactly one: the import writes **no** binding (on either
/// document), reports the fact, and the read serves no block.
#[tokio::test]
async fn d_wi_reconstruct_two_documents_binding_one_fact_are_not_bound() {
    let s = Server::spawn().await;
    let t = template(&s).await;

    let w = "wiki-62";
    let home = doc_from(&t.doc, w, "doc-620", "fact home", "Draft", 0);
    let mut first = doc_from(&t.doc, w, "doc-621", "approval one", "Draft", 0);
    let mut second = doc_from(&t.doc, w, "doc-622", "approval two", "Draft", 0);
    bind(&mut first, w, "fact-620", "doc-620");
    bind(&mut second, w, "fact-620", "doc-620");
    let fact = fact_from(
        &t.fact,
        w,
        "fact-620",
        "doc-620",
        "v",
        &["doc-620", "doc-621", "doc-622"],
    );
    let a = artifact(
        w,
        "two candidates",
        "1",
        vec![home, first, second],
        vec![fact],
    );

    let p = import_ok(&s.import(w, &a).await);

    assert_eq!(
        p["dropped"]["attestation_bindings"],
        json!(2),
        "D-WI-RECONSTRUCT: `|D| > 1` is the no-binding case — and the dropped count is the count \
         of *bindings* the artifact carried (two documents bound this fact), not of facts: {p}"
    );
    let report = p["state_report"].as_array().expect("state_report");
    assert!(
        report
            .iter()
            .any(|r| r["fact_key"] == json!("fact-620") && r["attestation"] == json!("not-bound")),
        "WI-10: the fact is reported `not-bound`: {p}"
    );

    let served = s.facts_page(w).await;
    let f = served["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|f| f["fact_key"] == json!("fact-620"))
        .unwrap_or_else(|| panic!("the fact is served: {served}"))
        .clone();
    assert!(
        f.get("attestation").is_none(),
        "WI-10: no block is served when the predicate fails: {f}"
    );

    for doc in ["doc-621", "doc-622"] {
        let raw = s
            .send(
                reqwest::Method::GET,
                &format!("/documents/{doc}"),
                Some(
                    serde_json::to_string(&envelope(
                        "getDocument",
                        json!({ "caller": "user:alice", "documentId": doc }),
                    ))
                    .expect("a body"),
                ),
                false,
            )
            .await
            .expect("the document read");
        assert!(
            !raw.body.contains("attests_"),
            "D-WI-RECONSTRUCT: neither candidate keeps the binding — {doc}: {}",
            raw.body
        );
    }
}

/// **T-WI-30 / D-WI-4 / WI-10.** The `should have` **fiat exclusion survives a restore**: a fact
/// with three citing documents, one of which is the reconstructed attestation document, measures
/// **2** against `should have 3` and stays pending. The counter-example in the same test is the
/// no-binding artifact: there the attestation document counts as ordinary grounding, the fact
/// measures **3**, and the incomplete view reports it complete — the flip `H-5` names.
#[tokio::test]
async fn t_wi_30_the_fiat_exclusion_still_subtracts_the_attestation_document() {
    let s = Server::spawn().await;
    let t = template(&s).await;

    // (a) the self-consistent artifact: three citations, one of them the approval.
    let w = "wiki-63";
    let home = doc_from(&t.doc, w, "doc-630", "home", "Draft", 0);
    let second = doc_from(&t.doc, w, "doc-631", "second", "Draft", 0);
    let mut approval = doc_from(&t.doc, w, "doc-632", "approval", "Draft", 0);
    bind(&mut approval, w, "fact-630", "doc-630");
    let fact = fact_from(
        &t.fact,
        w,
        "fact-630",
        "doc-630",
        "v",
        &["doc-630", "doc-631", "doc-632"],
    );
    let a = artifact(
        w,
        "exclusion",
        "1",
        vec![home, second, approval],
        vec![fact],
    );
    let p = import_ok(&s.import(w, &a).await);
    assert_eq!(
        p["dropped"]["attestation_bindings"],
        json!(0),
        "the bound case reconstructed the binding: {p}"
    );
    assert_eq!(
        s.declare_grounded_by_rule(w, "should-3", 3).await.status,
        200,
        "fixture: the source's own `should have 3` rule is re-applied after the restore \
         (rules are not in the artifact)"
    );
    let view = s.incomplete(w).await;
    let measured = measured_for(&view, "fact-630");
    assert_eq!(
        measured, 2,
        "T-WI-30: the reconstructed binding keeps the fiat exclusion working — three cited \
         documents minus the attestation document measures **2** against `should have 3`, exactly \
         as the source did: {view}"
    );
    assert_eq!(
        view["total"],
        json!(1),
        "T-WI-30: the fact is still pending, not silently complete: {view}"
    );

    // (b) the counter-example: the same shape with a binding that names another wiki.
    let w2 = "wiki-64";
    let home = doc_from(&t.doc, w2, "doc-640", "home", "Draft", 0);
    let second = doc_from(&t.doc, w2, "doc-641", "second", "Draft", 0);
    let mut orphan = doc_from(&t.doc, w2, "doc-642", "not an approval", "Draft", 0);
    bind(&mut orphan, "wiki-elsewhere", "fact-640", "doc-640");
    let fact = fact_from(
        &t.fact,
        w2,
        "fact-640",
        "doc-640",
        "v",
        &["doc-640", "doc-641", "doc-642"],
    );
    let a2 = artifact(w2, "flip", "1", vec![home, second, orphan], vec![fact]);
    let p2 = import_ok(&s.import(w2, &a2).await);
    assert_eq!(
        p2["dropped"]["attestation_bindings"],
        json!(1),
        "the no-binding case: {p2}"
    );
    assert_eq!(
        s.declare_grounded_by_rule(w2, "should-3", 3).await.status,
        200,
        "fixture: the same rule on the counter-example wiki"
    );
    let view2 = s.incomplete(w2).await;
    // The view lists *violations*. With the binding gone the attestation document counts as
    // independent grounding, so the fact measures 3 against `should have 3` and produces **no**
    // row and **no** total: the flip the ruling prices is exactly the absence of the row the
    // bound case has.
    assert_eq!(
        view2["total"],
        json!(0),
        "T-WI-30/H-5: without the binding the same fact reads complete: {view2}"
    );
    assert!(
        view2["items"]
            .as_array()
            .expect("items")
            .iter()
            .all(|i| i["subject"]["factKey"] != json!("fact-640")),
        "T-WI-30: the counter-example has no incomplete row: {view2}"
    );
}

/// `GET /wikis/:id/incomplete`: the violated rule's measured document count for a fact.
fn measured_for(view: &Value, key: &str) -> u64 {
    let item = view["items"]
        .as_array()
        .unwrap_or_else(|| panic!("the incomplete view carries items: {view}"))
        .iter()
        .find(|i| i["subject"]["factKey"] == json!(key))
        .unwrap_or_else(|| panic!("the incomplete view names {key}: {view}"));
    item["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("the item carries its violations: {item}"))
        .iter()
        .find(|v| v["kind"] == json!("grounded_by"))
        .unwrap_or_else(|| panic!("a `grounded_by` violation is reported: {item}"))
        ["measuredDocuments"]
        .as_u64()
        .unwrap_or_else(|| panic!("measuredDocuments is an integer: {item}"))
}

// =============================================================================================
// WI-8 — cross-wiki citations
// =============================================================================================

/// **WI-8 / M-5 / T-WI-26.** A citation must resolve **into the wiki it names**: one that names
/// this wiki and resolves here imports; one that names **another** wiki while the cited document
/// is stored here is a **400 naming the citation and both wikis**; and the mirror case — the
/// citation names this wiki while the document is stored in **another** wiki of the target store
/// — is the same refusal.
#[tokio::test]
async fn wi8_a_citation_that_names_another_wiki_is_refused_naming_the_citation_and_both() {
    let s = Server::spawn().await;
    let t = template(&s).await;

    // (a) the control: the citation names this wiki and its document is in the artifact.
    let w = "wiki-70";
    let home = doc_from(&t.doc, w, "doc-700", "home", "Draft", 0);
    let other = doc_from(&t.doc, w, "doc-701", "cited", "Draft", 0);
    let fact = fact_from(
        &t.fact,
        w,
        "fact-700",
        "doc-700",
        "v",
        &["doc-700", "doc-701"],
    );
    let a = artifact(w, "intra wiki", "1", vec![home, other], vec![fact]);
    import_ok(&s.import(w, &a).await);

    // (b) `cross_wiki: true` naming another wiki, while the cited document is stored in *this*
    //     wiki (the artifact's own document).
    let w2 = "wiki-71";
    let home = doc_from(&t.doc, w2, "doc-710", "home", "Draft", 0);
    let cited = doc_from(&t.doc, w2, "doc-711", "cited here", "Draft", 0);
    let mut fact = fact_from(&t.fact, w2, "fact-710", "doc-710", "v", &["doc-710"]);
    fact["citations"]
        .as_array_mut()
        .expect("citations")
        .push(json!({
            "document_id": "doc-711",
            "node_id": "n1",
            "wiki_id": "wiki-elsewhere",
            "cross_wiki": true
        }));
    let a = artifact(w2, "wrong wiki", "1", vec![home, cited], vec![fact]);
    let (code, message) = nested_error(&s.import(w2, &a).await, 400);
    assert_eq!(
        code, "validation_error",
        "WI-8: a wrong-wiki citation is a 400"
    );
    message_contains(&message, &["doc-711", "n1", "wiki-elsewhere", w2]);

    // (c) the mirror: the citation names this wiki, but the document is stored in another wiki
    //     of this target store.
    let sibling = s.create_wiki("cited elsewhere").await;
    let elsewhere = s.create_document(&sibling, "elsewhere").await;
    let w3 = "wiki-72";
    let home = doc_from(&t.doc, w3, "doc-720", "home", "Draft", 0);
    let mut fact = fact_from(&t.fact, w3, "fact-720", "doc-720", "v", &["doc-720"]);
    fact["citations"]
        .as_array_mut()
        .expect("citations")
        .push(json!({
            "document_id": elsewhere,
            "node_id": "n1",
            "wiki_id": w3,
            "cross_wiki": false
        }));
    let a = artifact(w3, "names this wiki", "1", vec![home], vec![fact]);
    let (code, message) = nested_error(&s.import(w3, &a).await, 400);
    assert_eq!(
        code, "validation_error",
        "WI-8/M-5: the mirror case is the same refusal"
    );
    message_contains(&message, &[&elsewhere, "n1", w3, &sibling]);

    // Nothing landed for either refusal.
    wiki_absent_404(&s.get("/wikis/wiki-71/export").await);
    wiki_absent_404(&s.get("/wikis/wiki-72/export").await);
}

// =============================================================================================
// WI-4 / INV-WI-1 — a refusal writes nothing, even after records were written
// =============================================================================================

/// **WI-4 / INV-WI-1 / T-WI-14 / T-WI-19.** A validation refusal at the **last** record of a
/// many-record import (not a commit seam) leaves the whole observable set untouched: no wiki, no
/// document, no fact, no `/changes` head move, and **no counter move** — and a retry with that
/// record corrected then succeeds, which is only true if nothing persisted.
#[tokio::test]
async fn wi4_a_refusal_after_records_were_written_leaves_nothing_behind() {
    let s = Server::spawn().await;
    let t = template(&s).await;

    // A fixture wiki whose allocator gives us a before/after reading.
    let fixture = s.create_wiki("fixture").await;
    let before_doc = s.create_document(&fixture, "before").await;
    let before_head = s.changes().await.0;

    let w = "wiki-80";
    let docs = vec![
        doc_from(&t.doc, w, "doc-800", "one", "Draft", 0),
        doc_from(&t.doc, w, "doc-801", "two", "Draft", 0),
    ];
    let mut bad = fact_from(&t.fact, w, "fact-800", "doc-800", "v", &["doc-800"]);
    bad["citations"] = json!([]);
    let a = artifact(w, "rollback", "1", docs, vec![bad]);

    let (code, message) = nested_error(&s.import(w, &a).await, 400);
    assert_eq!(
        code, "validation_error",
        "WI-7: an empty citation set is a validation refusal"
    );
    message_contains(&message, &["fact-800"]);

    wiki_absent_404(&s.get(&format!("/wikis/{w}/export")).await);
    wiki_absent_404(
        &s.get(&format!("/wikis/{w}/facts?page=1&page_size=10"))
            .await,
    );
    assert_eq!(
        s.document_status("doc-800").await,
        404,
        "INV-WI-1: no document from the refused import exists"
    );

    let after_head = s.changes().await.0;
    assert_eq!(
        after_head, before_head,
        "INV-WI-1/WI-14: a refusal writes no `:Change` row, so the head does not move"
    );

    let after_doc = s.create_document(&fixture, "after").await;
    assert_eq!(
        id_suffix(&after_doc),
        id_suffix(&before_doc) + 1,
        "INV-WI-1: the id counter did not move (`{before_doc}` then `{after_doc}`)"
    );

    // The retry, with the last record corrected, is a clean first attempt.
    let good = fact_from(&t.fact, w, "fact-800", "doc-800", "v", &["doc-800"]);
    let docs = vec![
        doc_from(&t.doc, w, "doc-800", "one", "Draft", 0),
        doc_from(&t.doc, w, "doc-801", "two", "Draft", 0),
    ];
    let a2 = artifact(w, "rollback", "1", docs, vec![good]);
    import_ok(&s.import(w, &a2).await);
}

// =============================================================================================
// WI-13 — dryRun
// =============================================================================================

/// **WI-13 / S-WI-7 / T-WI-15.** `dryRun: true` runs the executor and the post-state pass and
/// then rolls back: it reports what the real run reports (same ids, same counts, same report)
/// with `cursor: null`, and nothing persists — then the real run returns the same body with a
/// non-null cursor.
#[tokio::test]
async fn wi13_dry_run_writes_nothing_and_reports_what_the_real_run_reports() {
    let s = Server::spawn().await;
    let t = template(&s).await;

    let w = "wiki-90";
    let mut docs = vec![
        doc_from(&t.doc, w, "doc-900", "one", "Draft", 0),
        doc_from(&t.doc, w, "doc-901", "two", "Published", 0),
    ];
    with_link(&mut docs[1], "doc-999", None);
    let facts = vec![fact_from(
        &t.fact,
        w,
        "fact-900",
        "doc-900",
        "v",
        &["doc-900"],
    )];
    let a = artifact(w, "preview", "1", docs, facts);

    let mut preview = a.clone();
    preview["dryRun"] = json!(true);
    let p = import_ok(&s.import(w, &preview).await);
    assert_eq!(
        p["cursor"],
        Value::Null,
        "WI-13: a preview writes no row, so `cursor` is null: {p}"
    );
    assert_eq!(
        p["valid"],
        json!(true),
        "WI-13: the preview's post-state verdict: {p}"
    );

    wiki_absent_404(&s.get(&format!("/wikis/{w}/export")).await);
    assert_eq!(
        s.document_status("doc-900").await,
        404,
        "WI-13: the preview's ids are the artifact's, and none of them persisted"
    );

    let real = import_ok(&s.import(w, &a).await);
    // WI-13 pins `cursor: null` and `valid: true` for the preview and says nothing about
    // `applied`; the preview reports `applied: false` because nothing landed, which is not a
    // difference in what the two calls *would* do. `cursor` and `applied` are therefore the two
    // members this comparison excludes, and both are asserted on their own.
    let mut cmp_preview = p.clone();
    let mut cmp_real = real.clone();
    for body in [&mut cmp_preview, &mut cmp_real] {
        body["cursor"] = Value::Null;
        body["applied"] = Value::Null;
    }
    assert_eq!(
        cmp_preview, cmp_real,
        "WI-13: the preview and the real run report the same body modulo `cursor` (and the \
         preview-only `applied: false`)"
    );
    assert_eq!(
        real["applied"],
        json!(true),
        "WI-13: the real run's graph landed: {real}"
    );
    assert!(
        real["cursor"]
            .as_str()
            .map(|c| c.parse::<u64>().is_ok())
            .unwrap_or(false),
        "WI-14: the real run's cursor is the last row's seq: {real}"
    );
    assert_eq!(
        real["rows"],
        json!(4),
        "WI-14: `rows = 1 + 2 documents + 1 fact`: {real}"
    );
}

// =============================================================================================
// D-WI-9 — the route's own byte bound
// =============================================================================================

/// **D-WI-9 = A / WI-13 / T-WI-29.** The import route carries **its own** 64 MiB transport
/// bound: a 3 MiB artifact (over the framework's 2 MiB default) is **accepted**; a body over
/// `IMPORT_BODY_MAX_BYTES` is the route's own **bare `413 {code:"payload_too_large"}`**, raised
/// before any parsing (the body is not even JSON); and no other route's limit moved — a body just
/// over 2 MiB on `GET /documents` is still the framework's **plain-text** 413.
#[tokio::test]
async fn d_wi_9_the_route_carries_its_own_byte_bound_and_no_other_route_moved() {
    let s = Server::spawn().await;
    let t = template(&s).await;

    // (a) a 3 MiB artifact — over the framework's 2 MiB default — is accepted here.
    let w = "wiki-95";
    let mut doc = doc_from(&t.doc, w, "doc-950", "big", "Draft", 0);
    doc["graph"]["nodes"][0]["value"] = json!("a".repeat(3 * 1024 * 1024));
    let a = artifact(w, "big", "1", vec![doc], vec![]);
    let len = serde_json::to_string(&import_frame({
        let mut p = a.clone();
        p["caller"] = json!("user:alice");
        p["authorship"] = authorship();
        p
    }))
    .expect("a body")
    .len();
    assert!(
        len > 2 * 1024 * 1024,
        "the fixture body must be over the framework's 2 MiB default: {len} bytes"
    );
    import_ok(&s.import(w, &a).await);

    // (b) a body past the route's own 64 MiB bound is the classified, bare 413 — before parsing.
    let huge = "x".repeat(IMPORT_BODY_MAX_BYTES + 1024 * 1024);
    let r = s
        .send(
            reqwest::Method::POST,
            &format!("/wikis/{w}/import"),
            Some(huge),
            false,
        )
        .await
        .expect("POST the over-limit body");
    let (code, _) = bare_error(&r, 413);
    assert_eq!(
        code, "payload_too_large",
        "D-WI-9: the route's own transport refusal is `payload_too_large`, JSON and top-level — \
         not the framework's plain text; body: {}",
        r.body
    );
    assert_eq!(
        r.content_type.as_deref(),
        Some("application/json"),
        "D-WI-9: the over-limit refusal is classified JSON; got {:?}",
        r.content_type
    );

    // (c) the limit is route-scoped: a body just over the 2 MiB default elsewhere is still the
    //     framework's plain text (and is deliberately not the classified JSON refusal).
    let mut pad = String::from(
        "{\"schemaVersion\":1,\"idFormat\":\"opaque-string-v1\",\"payload\":{\"method\":\
         \"listDocuments\",\"args\":{\"caller\":\"user:alice\"}},\"pad\":\"",
    );
    pad.push_str(&"a".repeat(2 * 1024 * 1024 + 64 * 1024));
    pad.push_str("\"}");
    // The client and the framework race here: the framework refuses the body as soon as the
    // limit is crossed, which can close the connection while the writer is still writing. The
    // *server's* behaviour is what this cell is about, so a lost race is retried rather than
    // read as a different answer; every attempt that returns a response must be the plain-text
    // 413 (a JSON 413 would be the route's own classified refusal, which this path must not
    // raise).
    let mut got = None;
    let mut last_err = String::new();
    for _ in 0..4 {
        match s
            .send(reqwest::Method::GET, "/documents", Some(pad.clone()), false)
            .await
        {
            Ok(r) => {
                got = Some(r);
                break;
            }
            Err(e) => last_err = format!("{e}"),
        }
    }
    let r = got.unwrap_or_else(|| {
        panic!("GET /documents with an over-limit body never answered (last error: {last_err})")
    });
    assert_eq!(
        r.status, 413,
        "D-WI-9: no other route's limit moved — an over-2-MiB body on GET /documents is still \
         refused; body: {}",
        r.body
    );
    assert!(
        r.content_type
            .as_deref()
            .map(|c| !c.contains("json"))
            .unwrap_or(true),
        "D-WI-9: the framework's 413 is plain text, outside the contract's outcome set; got {:?}",
        r.content_type
    );
    assert!(
        serde_json::from_str::<Value>(&r.body).is_err(),
        "D-WI-9: the framework's refusal is not the classified JSON one: {}",
        r.body
    );
}

// =============================================================================================
// WI-13 / WI-14 — the outcome set and the rows
// =============================================================================================

/// **WI-13 / WI-14 / L-2.** The outcome set is **four §11 rows + one decode code + two transport
/// codes**, and nothing else: a decoded frame failure is the top-level `invalid_envelope`, a
/// token-less request is the top-level `unauthenticated`, a bad artifact is a nested
/// `validation_error`, an existing id is a nested `conflict` — and the rows a successful import
/// writes use only the landed `create_wiki`/`create_document`/`create_fact` kinds, with
/// `rows = 1 + documents + facts` moving the head exactly that far.
#[tokio::test]
async fn wi13_the_outcome_set_is_the_documented_six_and_the_rows_use_only_landed_kinds() {
    let s = Server::spawn().await;
    let t = template(&s).await;

    // (1) the frame's own decode code, top-level.
    let r = s
        .send(
            reqwest::Method::POST,
            "/wikis/wiki-x/import",
            Some("{}".to_string()),
            false,
        )
        .await
        .expect("POST an empty frame");
    let (code, _) = bare_error(&r, 400);
    assert_eq!(
        code, "invalid_envelope",
        "WI-13: a malformed F2 frame is the decode code at top level; body: {}",
        r.body
    );

    // (2) the transport's 401, top-level.
    let w = "wiki-96";
    let a = artifact(w, "auth", "1", vec![], vec![]);
    let mut p = a.clone();
    p["caller"] = json!("user:alice");
    p["authorship"] = authorship();
    let r = s
        .send(
            reqwest::Method::POST,
            &format!("/wikis/{w}/import"),
            Some(serde_json::to_string(&import_frame(p)).expect("a body")),
            true,
        )
        .await
        .expect("token-less import");
    let (code, _) = bare_error(&r, 401);
    assert_eq!(
        code, "unauthenticated",
        "WI-15: a token-less import is the transport's closed 401; body: {}",
        r.body
    );

    // (3) a bad artifact: nested validation_error.
    let mut bad = a.clone();
    bad["format"] = json!("other/1");
    let (code, message) = nested_error(&s.import(w, &bad).await, 400);
    assert_eq!(
        code, "validation_error",
        "WI-12: the format pair is validated"
    );
    message_contains(&message, &["other/1"]);

    // (4) the rows: one create_wiki + one per record, and no new kind.
    let head_before = s.changes().await.0;
    let docs = vec![
        doc_from(&t.doc, w, "doc-960", "one", "Draft", 0),
        doc_from(&t.doc, w, "doc-961", "two", "Draft", 0),
    ];
    let facts = vec![fact_from(
        &t.fact,
        w,
        "fact-960",
        "doc-960",
        "v",
        &["doc-960"],
    )];
    let a = artifact(w, "rows", "1", docs, facts);
    let p = import_ok(&s.import(w, &a).await);
    assert_eq!(
        p["rows"],
        json!(4),
        "WI-14: `rows = 1 + documents(2) + facts(1)`: {p}"
    );

    let (head_after, rows) = s.changes().await;
    assert_eq!(
        head_after,
        head_before + 4,
        "WI-14: the import reserved four contiguous seqs, one per row"
    );
    let landed = [
        "create_wiki".to_string(),
        "create_document".to_string(),
        "create_fact".to_string(),
    ];
    for (cursor, kind) in rows.iter().filter(|(c, _)| *c > head_before) {
        assert!(
            landed.contains(kind),
            "WI-14: the import reuses the landed kinds — no new `/changes` kind; row {cursor} is \
             {kind:?}"
        );
    }
}

// =============================================================================================
// WI-9 / INV-WI-7 — the annotations and the declarations DO travel (amended by stage 3)
// =============================================================================================

/// **WI-9 (as superseded by OW-15, stage 3) / INV-WI-7 (as superseded) / T-WI-18.** The
/// restored wiki **carries the annotation row** — the source's `instance` item is restored at
/// the artifact's own identity — and the target's **own** wiki's registry is `byte`-identical
/// across the import: the registry is **per wiki**, so the restore writes the artifact's wiki's
/// record and nothing of any other wiki's. The restored wiki's own body is the artifact block's
/// (`counts.nodeTypes: 1`, its version), and the store-level read's **copy** counts gain exactly
/// the one restored declaration.
///
/// *(The pre-stage-3 cell asserted the gap — no instance rows, a byte-identical `GET /ontology`,
/// an empty restored registry. This cell is that dated record's replacement; the blind set keeps
/// its cell count. **OW-S3b/M-6:** renamed from
/// `wi9_a_restored_wiki_carries_no_instance_rows_and_the_registry_is_untouched`.)*
#[tokio::test]
async fn wi9_a_restored_wiki_carries_its_instance_rows_and_no_other_wikis_registry_moves() {
    let source = Server::spawn().await;
    let target = Server::spawn().await;

    // Burn the source's first id so the artifact's wiki does not collide with the
    // target's own pre-declared wiki (both allocators start at `wiki-0`).
    let _burn = source.create_wiki("burn").await;
    // The source has a declared type and a node-type annotation on a document's node.
    let w = source.create_wiki("annotated").await;
    assert_eq!(
        source.declare_node_type(&w, "Topic").await.status,
        200,
        "fixture: declare a node type in the source wiki"
    );
    let d = source.create_document(&w, "annotated document").await;
    let r = source.update_document(&d, "annotated document").await;
    assert_eq!(r.status, 200, "fixture updateDocument: {}", r.body);
    assert_eq!(
        source.assign_instance(&d, "n1", "Topic").await.status,
        200,
        "fixture: give the source node an instance annotation"
    );
    let source_instances = source.instances_of(&w, "Topic").await;
    assert_eq!(
        source_instances["total"],
        json!(1),
        "fixture: the source holds one instance row: {source_instances}"
    );
    let body = source.export_body(&w).await;

    // The target declares the same type in its own wiki (so the read has something to answer
    // with); the artifact's own wiki is not pre-created (WI-2).
    let target_wiki = target.create_wiki("target").await;
    assert_eq!(
        target.declare_node_type(&target_wiki, "Topic").await.status,
        200,
        "fixture: declare the same type in the target wiki"
    );
    let before = target.ontology().await;
    let target_body_before = target.wiki_ontology(&target_wiki).await;

    import_ok(&target.import(&w, &body).await);

    // The target's own wiki is untouched: the per-wiki record is a different wiki's.
    assert_eq!(
        target.wiki_ontology(&target_wiki).await,
        target_body_before,
        "INV-WI-7 (as superseded, stage 3): the import writes no other wiki's registry — no \
         declaration, no version bump, no dirty-flag move"
    );
    // The store-level read counts **copies**, so it gains the restored wiki's one type.
    let after = target.ontology().await;
    assert_eq!(
        after["counts"]["nodeTypes"].as_u64().unwrap_or(0),
        before["counts"]["nodeTypes"].as_u64().unwrap_or(0) + 1,
        "OW-13/C-6: `GET /ontology` counts declaration copies; the restore adds its own wiki's \
         one: before {before}, after {after}"
    );
    // The artifact's own wiki carries the annotation row and its definition.
    let instances = target.instances_of(&w, "Topic").await;
    assert_eq!(
        instances["total"],
        json!(1),
        "OW-15 (stage 3): the restored wiki carries the source's annotation row: {instances}"
    );
    let restored = target.wiki_ontology(&w).await;
    assert_eq!(
        restored["counts"]["nodeTypes"],
        json!(1),
        "WI-9/OW-7/OW-15: the restored wiki carries the block's definition: {restored}"
    );
    assert_eq!(
        restored["version"], body["ontology"]["version"],
        "OW-15: the restored version is the block's: {restored}"
    );
    assert_eq!(
        restored["valid"],
        json!(true),
        "OW-15: the restored, self-consistent wiki is valid: {restored}"
    );
}

/// **WI-9 (as superseded by OW-15, stage 3) / OW-S2b (AR2-02).** A real export of a wiki that
/// holds one annotation carries `counts.instances: 1`, an `instance` item and the wiki's
/// definitions. The stage-3 import **knows the kind**: the item is restored, `skipped.kinds` is
/// empty, and `dropped.instances`/`dropped.annotations` are the **count of rows the import could
/// not restore** — `0`, the retired-from-strings shape (§14.15 clause 9). The re-export carries
/// the row and `counts.instances: 1` again.
///
/// *(The pre-stage-3 cell asserted `skipped.kinds: ["instance"]` and the literal
/// `"skipped-not-restored"`. The string is retired by stage 3; the cell is amended, not
/// removed. **OW-S3b/M-6:** renamed from
/// `wi9_a_genuine_stage2_artifact_carries_instances_and_the_import_states_the_skip`.)*
#[tokio::test]
async fn wi9_a_genuine_stage2_artifact_carries_instances_and_the_import_restores_them() {
    let source = Server::spawn().await;
    let _burn = source.create_wiki("burn").await;
    let w = source.create_wiki("annotated").await;
    assert_eq!(
        source.declare_node_type(&w, "Topic").await.status,
        200,
        "fixture: declare a node type in the source wiki"
    );
    let d = source.create_document(&w, "annotated document").await;
    assert_eq!(
        source
            .update_document(&d, "annotated document")
            .await
            .status,
        200,
        "fixture updateDocument"
    );
    assert_eq!(
        source.assign_instance(&d, "n1", "Topic").await.status,
        200,
        "fixture: annotate the source node"
    );
    let body = source.export_body(&w).await;
    assert_eq!(
        body["counts"]["instances"],
        json!(1),
        "AR2-02: the genuine stage-2 artifact carries the instance: {body}"
    );
    assert!(
        body["items"]
            .as_array()
            .expect("items")
            .iter()
            .any(|item| item["kind"] == json!("instance")),
        "AR2-02: the artifact carries an `instance` item: {body}"
    );
    assert_eq!(
        body["ontology"]["counts"]["node_types"],
        json!(1),
        "OW-14: the artifact carries the wiki's definitions: {body}"
    );

    let target = Server::spawn().await;
    let p = import_ok(&target.import(&w, &body).await);
    assert_eq!(
        p["skipped"]["kinds"],
        json!([]),
        "AR2-02/OW-15 (stage 3): `instance` is a known kind, so nothing is skipped: {p}"
    );
    assert_eq!(
        p["dropped"]["instances"],
        json!(0),
        "§14.15 clause 9 (stage 3): `dropped.instances` is the count of rows the import could \
         not restore — the row landed, so it is 0 and the retired string is gone: {p}"
    );
    assert_eq!(
        p["dropped"]["annotations"],
        json!(0),
        "§14.15 clause 9 (stage 3): `dropped.annotations` tracks `dropped.instances`: {p}"
    );

    let restored = target.export_body(&w).await;
    assert_eq!(
        restored["counts"]["instances"],
        json!(1),
        "OW-15 (stage 3): the restored wiki carries the instance row: {restored}"
    );
    assert!(
        restored["items"]
            .as_array()
            .expect("items")
            .iter()
            .any(|item| item["kind"] == json!("instance")),
        "OW-15 (stage 3): the re-export proves the row was restored: {restored}"
    );
}
