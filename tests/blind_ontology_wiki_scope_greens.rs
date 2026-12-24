//! Per-wiki ontology registries — **BLIND-GREENS executable set, stage 1**.
//!
//! **Author-role:** `blind_test_writer`. No `src/**` file, no `tests/ontology_wiki_scope.rs` and
//! no `engine-wire-contract.md` **§14.16** (the appendix written from the implementation) was
//! read while this set was authored. Every expectation below is traceable to:
//! * `docs/specs/ontology-wiki-scoped-review.md` — the **17 clauses** (`OW-1…OW-17`), the 9
//!   invariants (`INV-OW-1…9`), §4.1's two records and creation state, §5.1's format, §5.2's
//!   fork rule, **§5.4's nine-row state table**, §6's wire surface, §7's census and the cell
//!   ledger `T-OW-1…T-OW-54`;
//! * `docs/specs/ontology-surface-spec.md` — the reservation (§1), the six landed routes
//!   (§3.1), idempotency (§3.4), the validation matrix (§3.5), the value types (§4.1), the
//!   declaration and instance shapes (§3.7), the boot validation (§6.4) and the status key
//!   (§6.5);
//! * `docs/specs/engine-wire-contract.md` — §14.7 (the seven clauses of the landed ontology
//!   surface), §14.8's B2 marker and §14.9 (the wiki-home rule the ontology row reuses), and
//!   §14.11 / §14.11.1 (the `should`-have refusal nesting and `typeResolvable`).
//!
//! Harness idiom (spawn / hand-over line / HTTP / reaping) is copied from the landed blind
//! spawned-server suite `tests/blind_wiki_import_greens.rs`; **no assertion is copied from any
//! suite**, and every fixture below is declared through the landed routes.
//!
//! **Cells: 17.** Each name carries the clause id(s) it derives from; each body repeats them.
//!
//! **Stage 1 only.** The per-wiki registry, the fork/format contract as the *served* surface
//! shows it, the two reads, the required `wikiId`, per-wiki validity, the provenance/no-op
//! pair and the `should` resolution. **Not** the export's ontology block / `instance` item
//! kind (stage 2) and **not** the import restore (stage 3). The export and import rows are
//! touched here **only** by the census cell, which asserts they keep their positions.
//!
//! ## What this set could not reach, and why (stated rather than worked around)
//!
//! * **Every fork cell is skipped** — `T-OW-29`, `T-OW-30`, `T-OW-40`, `T-OW-42`, `T-OW-47`,
//!   `T-OW-51`, `T-OW-52` and `T-OW-54`. A fork is produced by **opening a pre-fork store**
//!   (§5.2: `registry_schema_version ≤ 3`, **no** `layout`, **no** per-wiki record). No served
//!   route writes the store-level record's `registry_schema_version` or `layout`; §6.1/§5.4
//!   make the format **not writable through the wire**, and the only other producer is a
//!   store-file writer. Inventing one (a `:Meta` seed through a store path, a hand-built
//!   durable file) is exactly the second source of truth `§1.4`/`WX-6` refuse, and the brief
//!   for this cell set forbids it. So the *forked* state, the `forked:true` provenance flag
//!   and its N-1 provenance write are **unreachable from here** and are not faked. What *is*
//!   reachable is asserted instead: the **fresh** row of §5.4 is valid and **not** a fork
//!   candidate (cells 1–2), and no per-wiki record is written by a wiki's creation or by a
//!   read (cell 2), which is the observable half of `OW-1`'s lazy creation.
//! * **The invalid-wiki state is not route-reachable either**, so `T-OW-15`'s "A invalid, B
//!   healthy" arm cannot be produced. §6.4's findings need an undeclared column, a missing
//!   required property, a tombstoned type with new instances, an orphan identity or two
//!   records for one wiki — every one of them is either a hand-edited store or a state the
//!   declaration/instance paths refuse to create (`§4.3`'s validate-first gate, `§6.4`'s
//!   cascade). The reachable half is asserted: **a wiki holding an annotation row reads
//!   `valid:true`** — the `B-2` shape `T-OW-48` exists for — and the store-level conjunction
//!   and the status projection agree with the two per-wiki reads (cell 17).
//! * **The wiki-term collision refusal** (`OW-5` step 3) is not reachable through the wire:
//!   `createWiki` mints the wiki id itself (`wiki-0`, `wiki-1`, …), so two live wikis cannot be
//!   made to normalise onto one term from this surface. The *served* half is asserted —
//!   `wikiTerm` on the per-wiki body is the normalisation of the id (cells 2 and 5).
//! * **The changed-redeclare `409`** is asserted on a **property**, not on a type: a type's
//!   content hash is a function of its key alone (`(wiki, entity, name)`), so re-declaring a
//!   type with the same name can only be the no-op; the property declaration carries
//!   `valueType`/`required`/`default` in its preimage, which is the one changed form reachable
//!   from the wire (`ontology-surface-spec.md` §3.4's L7 correction, unchanged by this unit).
//!
//! ## Readings this set had to choose (reported as E6 candidates, marked on their cells)
//!
//! * **`layout` is not a wire key.** `OW-2` puts `layout:'per-wiki'` on the **store-level
//!   record**; `OW-7` pins `GET /ontology` to "every landed key … and two new keys"
//!   (`distinct`, `wikis`). This set therefore asserts the **key sets** the clauses print and
//!   reads the per-wiki layout through `registrySchemaVersion: 4` + `wikis[]`, rather than
//!   demanding a `layout` member the body listing does not carry.
//! * **The per-wiki body's key set is the 13 keys `OW-7` prints**; a body that also served
//!   `layout` would be a finding here, not a tolerance.
//! * **`wikiTerm` is re-derived locally** from the served `wikiId` by `OW-5`'s three-step rule
//!   and compared with the served value — the rule is contract, so the expectation is a
//!   function of the id the store minted, never a literal.
//! * **A `409` and a `400` are asserted by code and by the id named**, not by a sentence: the
//!   clauses pin the refusal class and, for `wikiId`, that the message **names it**; no other
//!   wording is pinned (`engine-wire-contract.md` §14.11 clause 7 leaves the message open).
//! * **The `should`-have refusal is asserted as `400 validation_error`** at declare, because
//!   `§14.11` clause 3 is "enumerate-or-400"; the message bodies are the rule family's, not
//!   this record's.
//!
//! **Hermetic.** In-memory boot store only (`GNOSIS_SERVER_STORE_PATH` removed from the child's
//! explicit environment), loopback only, no ambient provider, every spawned child reaped by
//! `Drop`.
//!
//! **A red cell is a finding, never an edit to this file's intent.** The one exception the
//! author reserves is a cell that misreads the contract; every such reading is called out in
//! the cell's own comment and in the report.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde_json::{json, Value};

// ---------------------------------------------------------------------------------------------
// Constants pinned by the records
// ---------------------------------------------------------------------------------------------

/// §14.5's fixed hand-over prefix (the spawned bin's transport token).
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";
const SCHEMA_VERSION: i64 = 1;
const ID_FORMAT: &str = "opaque-string-v1";

/// §6.1 / §7.1: the route is **row 47** at the post-import base —
/// `47 rows = 40 distinct paths + 7 two-verb paths`.
const ROW_COUNT: usize = 47;
const DISTINCT_PATHS: usize = 40;
const TWO_VERB_PATHS: usize = 47 - 40;

const ONTOLOGY_ROW: &str = "GET /wikis/:id/ontology";
const IMPORT_ROW: &str = "POST /wikis/:id/import";
const EXPORT_ROW: &str = "GET /wikis/:id/export";

/// `ontology-surface-spec.md` §1.1/§1.2/§1.4 — frozen, store-global, served by both reads.
const NODE_KINDS: [&str; 4] = ["Content", "Fact", "Reference", "Community"];
const EDGE_KINDS: [&str; 9] = [
    "Link",
    "Embed",
    "Crosslink",
    "DocHead",
    "NextSection",
    "DocEnd",
    "DocChild",
    "Relation",
    "Member",
];
const BUILTIN_CONSTRAINTS: [&str; 7] = [
    "wiki_id",
    "doc_id",
    "node_key",
    "community_id",
    "alias_key",
    "canonical_key",
    "fact_uid",
];

/// `OW-7`: the store-level body **keeps every landed key** (`§3.7`'s eleven) and gains
/// exactly `distinct` and `wikis`. `OW-2`'s `layout` is a **store-record** field, not a key of
/// this body (see the header's E6 note).
const STORE_LEVEL_KEYS: [&str; 13] = [
    "version",
    "registrySchemaVersion",
    "valid",
    "errors",
    "builtins",
    "nodeTypes",
    "relationshipTypes",
    "properties",
    "constraints",
    "counts",
    "versions",
    "distinct",
    "wikis",
];

/// `OW-7`: the wiki body is the landed body plus the wiki term and its id.
const WIKI_LEVEL_KEYS: [&str; 13] = [
    "wikiId",
    "wikiTerm",
    "version",
    "registrySchemaVersion",
    "valid",
    "errors",
    "builtins",
    "nodeTypes",
    "relationshipTypes",
    "properties",
    "constraints",
    "counts",
    "versions",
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

/// The smallest graph the CRUD family accepts: one content node, its `doc-head` and its
/// `doc-end`. It is how a node identity (`documentId` + `nodeId`) is made to exist so the
/// instance route has something to annotate.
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

/// `OW-5`'s three-step normalisation, re-derived (the rule is contract; the id is not).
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

    async fn get(&self, path: &str) -> Resp {
        self.send(reqwest::Method::GET, path, None, false)
            .await
            .unwrap_or_else(|e| panic!("GET {path} failed: {e}"))
    }

    async fn get_tokenless(&self, path: &str) -> Resp {
        self.send(reqwest::Method::GET, path, None, true)
            .await
            .unwrap_or_else(|e| panic!("token-less GET {path} failed: {e}"))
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

    // -- the ontology surface (routes 23–28, this unit's args) --------------------------------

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

    async fn declare_rule(&self, wiki: &str, key: &str, type_name: Option<&str>) -> Resp {
        let applies_to = match type_name {
            Some(t) => json!({ "subjectKind": "node", "type": t }),
            None => json!({ "subjectKind": "fact" }),
        };
        let body = envelope(
            "declareRule",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "ruleKey": key,
                "authorship": authorship(),
                "kind": "grounded_by",
                "severity": "should",
                "appliesTo": applies_to,
                "params": { "minDistinctDocuments": 1 }
            }),
        );
        self.post(&format!("/wikis/{wiki}/rules"), &body).await
    }

    // -- the two reads under test -------------------------------------------------------------

    async fn store_ontology(&self) -> Resp {
        self.get("/ontology").await
    }

    async fn wiki_ontology(&self, wiki: &str) -> Resp {
        self.get(&format!("/wikis/{wiki}/ontology")).await
    }

    async fn instances(&self, query: &str) -> Resp {
        self.get(&format!("/ontology/instances?{query}")).await
    }

    async fn status(&self) -> Value {
        let r = self.get("/engine/status").await;
        assert_eq!(r.status, 200, "GET /engine/status is 200: {}", r.body);
        r.json()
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

/// A **plain-JSON read** (`OW-7`, §3.2): `application/json` exactly, no envelope.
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
    assert!(
        v.get("payload").is_none(),
        "a plain read carries no envelope; body: {}",
        r.body
    );
    assert!(
        v.get("schemaVersion").is_none(),
        "a plain read carries no F2 header; body: {}",
        r.body
    );
    v
}

/// The **engine** refusal of the write families: `payload.error = {code, message}` inside the
/// F2 envelope, and no top-level `code` (§14.11 clause 7, the ontology family's own nesting).
fn nested_error(r: &Resp, status: u16) -> (String, String) {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    assert!(
        v.get("code").is_none(),
        "a §11 refusal nests at payload.error and is not top-level; body: {}",
        r.body
    );
    assert_eq!(
        v["schemaVersion"],
        json!(SCHEMA_VERSION),
        "a refusal carries the frame's own header; body: {}",
        r.body
    );
    assert_eq!(
        v["idFormat"],
        json!(ID_FORMAT),
        "a refusal carries the frame's own header; body: {}",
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

/// A **plain-JSON read's** refusal is the paged-read convention: top-level `{code, message}`.
fn top_level_error(r: &Resp, status: u16) -> (String, String) {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    assert!(
        v.get("payload").is_none(),
        "a plain read's refusal is top-level (no envelope); body: {}",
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

/// An **applied** declaration: the mutating payload key set is exactly
/// `{method, resultVersion, result, commitToken}` (§3.7), `resultVersion:2`, a decimal token.
/// Returns the declaration view.
fn applied(r: &Resp) -> Value {
    assert_eq!(r.status, 200, "a declaration is 200; body: {}", r.body);
    assert_eq!(
        r.content_type.as_deref(),
        Some("application/json"),
        "a write answers `application/json` exactly; got {:?} — body: {}",
        r.content_type,
        r.body
    );
    let v = r.json();
    let p = v["payload"]
        .as_object()
        .unwrap_or_else(|| panic!("the write carries a payload object; body: {}", r.body));
    let keys: BTreeSet<&str> = p.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        BTreeSet::from(["method", "resultVersion", "result", "commitToken"]),
        "§3.7: the mutating payload key set is exactly {{method, resultVersion, result, \
         commitToken}}; body: {}",
        r.body
    );
    assert_eq!(
        v["payload"]["resultVersion"],
        json!(2),
        "§3.2: a mutating ontology result is resultVersion 2; body: {}",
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

/// The **pure** no-op (`OW-8` / the 2026-12-24 erratum / `INV-OW-6`): `200`, `applied:false`,
/// **no** `commitToken` and **no** `resultVersion` — the read shape.
fn no_op(r: &Resp) -> Value {
    assert_eq!(r.status, 200, "a no-op is 200; body: {}", r.body);
    let v = r.json();
    assert_eq!(
        v["payload"]["applied"],
        json!(false),
        "OW-8: the pure no-op carries applied:false; body: {}",
        r.body
    );
    assert!(
        v["payload"].get("commitToken").is_none(),
        "OW-8: nothing was written, so there is no commitToken; body: {}",
        r.body
    );
    assert!(
        v["payload"].get("resultVersion").is_none(),
        "OW-8: a no-op is the read shape — no resultVersion; body: {}",
        r.body
    );
    v["payload"]["result"].clone()
}

fn keys_of(v: &Value) -> BTreeSet<String> {
    v.as_object()
        .unwrap_or_else(|| panic!("an object was expected: {v}"))
        .keys()
        .cloned()
        .collect()
}

/// The declaration arrays of a wiki body, as `(name, valueType)` for properties and plain
/// names for types — the comparison the isolation cells make.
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

fn property_value_type(body: &Value, type_name: &str, prop: &str) -> Option<String> {
    body["properties"]
        .as_array()?
        .iter()
        .find(|p| p["type"] == json!(type_name) && p["name"] == json!(prop))
        .and_then(|p| p["valueType"].as_str())
        .map(str::to_string)
}

// =============================================================================================
// OW-2 / §4.1 — the fresh store: valid, empty, format 4, and not a fork candidate
// =============================================================================================

/// **OW-2 (§4.1, the B-1 fix) — `T-OW-4`'s fresh arm.** A store this build creates is born in
/// §5.4's *fresh* row: the open **succeeds**, the store-level read is `200`, the format is
/// **4**, there are **no** declarations anywhere, `wikis[]` is empty (no per-wiki record was
/// written by creation) and `distinct` is zero on every key.
///
/// `OW-2`'s `layout:'per-wiki'` is a **store-record** field; `OW-7` keeps this body's key set
/// to the landed keys plus `distinct` and `wikis`, so the per-wiki layout is asserted where the
/// contract exposes it — the format number and the empty wiki scan (see the header's E6 note).
#[tokio::test]
async fn ow2_a_fresh_store_is_valid_empty_and_at_format_four() {
    let s = Server::spawn().await;
    let body = plain_json(&s.store_ontology().await, 200);

    assert_eq!(
        keys_of(&body),
        STORE_LEVEL_KEYS
            .iter()
            .map(|k| k.to_string())
            .collect::<BTreeSet<_>>(),
        "OW-7: the store-level body keeps every landed key and gains exactly `distinct` and \
         `wikis`; body: {body}"
    );

    assert_eq!(
        body["registrySchemaVersion"],
        json!(4),
        "OW-2/§5.1: a fresh store's record is born at the current format — 4; body: {body}"
    );
    assert_eq!(
        body["version"],
        json!(0),
        "OW-7: `version` is the highest per-wiki version, and there is no per-wiki record yet; \
         body: {body}"
    );
    assert_eq!(
        body["valid"],
        json!(true),
        "§5.4: fresh is valid; body: {body}"
    );
    assert_eq!(
        body["errors"],
        json!([]),
        "§6.4: no finding on a fresh store"
    );

    for key in [
        "nodeTypes",
        "relationshipTypes",
        "properties",
        "constraints",
        "versions",
    ] {
        assert_eq!(
            body[key],
            json!([]),
            "OW-2: a fresh store holds no declaration (`{key}`); body: {body}"
        );
    }
    for key in [
        "nodeTypes",
        "relationshipTypes",
        "properties",
        "constraints",
    ] {
        assert_eq!(
            body["counts"][key],
            json!(0),
            "OW-7/M-4: the copy count is zero on a fresh store (`{key}`); body: {body}"
        );
        assert_eq!(
            body["distinct"][key],
            json!(0),
            "OW-7/C-6: the by-key count is zero on a fresh store (`{key}`); body: {body}"
        );
    }
    assert_eq!(
        body["wikis"],
        json!([]),
        "OW-1/§5.4: a fresh store holds no `ontology_registry_wiki` record, so the derived \
         scan is empty — creation is not a fork; body: {body}"
    );

    // INV-OW-4: the reservation is store-global and identical for every wiki.
    assert_eq!(
        body["builtins"]["nodeKinds"],
        json!(NODE_KINDS),
        "§1.1/§6.5: the four node kinds are served verbatim"
    );
    assert_eq!(
        body["builtins"]["edgeKinds"],
        json!(EDGE_KINDS),
        "§1.2/§6.5: the nine edge kinds are served verbatim"
    );
    assert_eq!(
        body["builtins"]["constraints"],
        json!(BUILTIN_CONSTRAINTS),
        "§1.4/§5.5: the seven init-time constraint names are served verbatim and are never \
         counted as custom"
    );
}

// =============================================================================================
// OW-1 / OW-2 — an existing wiki with no declarations reads empty, and writes no record
// =============================================================================================

/// **OW-1 (the lazy record) — `T-OW-4`'s wiki arm.** A wiki with **no** per-wiki record reads an
/// **empty registry at the store's format**: absence is not an error and is not a `404`. The
/// read writes nothing, so the store-level `wikis[]` scan is still empty afterwards — the
/// observable proof that the record is created by the first **declaration**, not by a wiki's
/// creation and not by a read.
///
/// An **unknown** wiki is the landed `404 wiki_not_found` on the same route, top-level (a plain
/// JSON read's refusal, `§14.11` clause 7's convention).
#[tokio::test]
async fn ow1_a_wiki_with_no_declarations_reads_empty_and_an_unknown_wiki_is_404() {
    let s = Server::spawn().await;
    let a = s.create_wiki("alpha").await;

    let body = plain_json(&s.wiki_ontology(&a).await, 200);
    assert_eq!(
        keys_of(&body),
        WIKI_LEVEL_KEYS
            .iter()
            .map(|k| k.to_string())
            .collect::<BTreeSet<_>>(),
        "OW-7: the wiki body is the landed body plus `wikiId` and `wikiTerm`; body: {body}"
    );
    assert_eq!(
        body["wikiId"],
        json!(a),
        "OW-7: the path's wiki is served back"
    );
    assert_eq!(
        body["wikiTerm"],
        json!(normalise_term(&a)),
        "OW-5: the served `wikiTerm` is the normalisation of the id (`{a}`)"
    );
    assert_eq!(
        body["version"],
        json!(0),
        "OW-1: an absent record reads version 0"
    );
    assert_eq!(
        body["registrySchemaVersion"],
        json!(4),
        "OW-7/INV-OW-5: a wiki body does not invent a per-wiki format — it serves the store's"
    );
    assert_eq!(
        body["valid"],
        json!(true),
        "OW-6: an empty registry is valid"
    );
    assert_eq!(body["errors"], json!([]));
    for key in [
        "nodeTypes",
        "relationshipTypes",
        "properties",
        "constraints",
        "versions",
    ] {
        assert_eq!(
            body[key],
            json!([]),
            "OW-1: absence of a record is an empty registry, not an error (`{key}`)"
        );
    }
    for key in [
        "nodeTypes",
        "relationshipTypes",
        "properties",
        "constraints",
    ] {
        assert_eq!(body["counts"][key], json!(0), "OW-1: zero copies (`{key}`)");
    }
    assert_eq!(
        body["builtins"]["nodeKinds"],
        json!(NODE_KINDS),
        "OW-7: `builtins` is served unchanged on the wiki read"
    );

    // No record was created by the wiki or by the read: the store-level scan is still empty.
    let store = plain_json(&s.store_ontology().await, 200);
    assert_eq!(
        store["wikis"],
        json!([]),
        "OW-1: the per-wiki record is created by the first declaration (or the fork) — a \
         created wiki with no declaration contributes no `wikis[]` entry; body: {store}"
    );

    // An unknown wiki is the landed 404, not an empty body.
    let (code, message) = top_level_error(&s.wiki_ontology("wiki-999999").await, 404);
    assert_eq!(
        code, "wiki_not_found",
        "OW-7/§6.3: an unknown wiki is the landed 404 `wiki_not_found`; message: {message}"
    );
}

// =============================================================================================
// OW-7 / §6.1 — the per-wiki route: row 47, GET-only, plain JSON, and non-exempt
// =============================================================================================

/// **OW-7 / §6.1 — `T-OW-16`.** The per-wiki read is the **appended** row **47**, one verb, one
/// distinct handler, `GET`-only (`POST` is the router's `405`), served as `application/json`
/// exactly with no envelope and no cursor, and its transport is **non-exempt** — a token-less
/// request is the closed `401 unauthenticated`, never a policy decision (§14.7 clause 4).
#[tokio::test]
async fn ow7_the_wiki_ontology_route_is_row_47_get_only_and_plain_json() {
    let table = gnosis::route_bijection();
    assert_eq!(
        table[46].0, ONTOLOGY_ROW,
        "OW-7/§6.1: the per-wiki read is appended as **row 47**; got {:?}",
        table[46]
    );
    assert_eq!(
        table[46].1, "wiki_ontology_read_handler",
        "OW-7: the row carries one distinct handler, `wiki_ontology_read_handler`; got {:?}",
        table[46]
    );

    let s = Server::spawn().await;
    let a = s.create_wiki("route").await;

    let r = s.wiki_ontology(&a).await;
    let body = plain_json(&r, 200);
    assert_eq!(
        body["wikiId"],
        json!(a),
        "OW-7: the path segment is authoritative"
    );

    // The path is GET-only: the router's own method refusal, not a §11 outcome.
    let post = s.post(&format!("/wikis/{a}/ontology"), &json!({})).await;
    assert_eq!(
        post.status, 405,
        "§6.1: row 47 is GET-only, so POST on the path is 405; got {} — body: {}",
        post.status, post.body
    );

    // §14.7 clause 4: only `GET /engine/status` is exempt; a token-less read is 401.
    let anon = s.get_tokenless(&format!("/wikis/{a}/ontology")).await;
    let (code, message) = top_level_error(&anon, 401);
    assert_eq!(
        code, "unauthenticated",
        "§14.7 clause 4/§6.1: the new read is non-exempt, so a token-less request is the \
         closed 401 `unauthenticated`; message: {message}"
    );
}

// =============================================================================================
// OW-1 / INV-OW-1 — a declaration in A is invisible in B
// =============================================================================================

/// **OW-1 / INV-OW-1 — `T-OW-1`.** A type declared into wiki A serves in A's body and **not**
/// in B's; B's body is byte-unchanged by it (same empty body it served before), while the
/// store-level read counts exactly one copy and one distinct key. No path copies a declaration
/// between wikis.
#[tokio::test]
async fn ow1_a_type_declared_in_wiki_a_is_not_visible_in_wiki_b() {
    let s = Server::spawn().await;
    let a = s.create_wiki("a").await;
    let b = s.create_wiki("b").await;

    let b_before = plain_json(&s.wiki_ontology(&b).await, 200);

    let view = applied(&s.declare_type(&a, "node", "Claim").await);
    assert_eq!(
        view["name"],
        json!("Claim"),
        "the declaration view echoes the name"
    );

    let a_body = plain_json(&s.wiki_ontology(&a).await, 200);
    assert_eq!(
        type_names(&a_body, "nodeTypes"),
        vec!["Claim".to_string()],
        "OW-1: A serves its own type; body: {a_body}"
    );
    assert_eq!(
        a_body["counts"]["nodeTypes"],
        json!(1),
        "OW-7: A's copy count is 1"
    );

    let b_body = plain_json(&s.wiki_ontology(&b).await, 200);
    assert_eq!(
        type_names(&b_body, "nodeTypes"),
        Vec::<String>::new(),
        "INV-OW-1: a declaration in A is invisible to every read in B; body: {b_body}"
    );
    assert_eq!(
        b_body["version"], b_before["version"],
        "INV-OW-1: A's declaration does not move B's version"
    );
    assert_eq!(
        b_body["counts"], b_before["counts"],
        "INV-OW-1: A's declaration does not move B's counts"
    );

    // A second, different type in B: A still holds only its own.
    applied(&s.declare_type(&b, "node", "Other").await);
    let a_after = plain_json(&s.wiki_ontology(&a).await, 200);
    let b_after = plain_json(&s.wiki_ontology(&b).await, 200);
    assert_eq!(
        type_names(&a_after, "nodeTypes"),
        vec!["Claim".to_string()],
        "INV-OW-1: B's declaration is invisible to A; body: {a_after}"
    );
    assert_eq!(
        type_names(&b_after, "nodeTypes"),
        vec!["Other".to_string()],
        "INV-OW-1: B holds its own declaration only; body: {b_after}"
    );

    // ... and the store-level read counts both copies and both distinct keys.
    let store = plain_json(&s.store_ontology().await, 200);
    assert_eq!(
        store["counts"]["nodeTypes"],
        json!(2),
        "OW-7/C-6: two declaration copies; body: {store}"
    );
    assert_eq!(
        store["distinct"]["nodeTypes"],
        json!(2),
        "OW-7/C-6: two distinct names; body: {store}"
    );
}

// =============================================================================================
// OW-3 / OW-4 — the same name in two wikis is two declarations
// =============================================================================================

/// **OW-3 / OW-4 — `T-OW-2`, `T-OW-6`.** The same `(entity, name)` declared in A and in B is
/// **two declarations**, neither is a `409`, and they may carry **different property sets**:
/// `Person.email : string` in A beside `Person.email : int` in B. The store-level `counts` is
/// the sum of copies while `distinct` is the by-key count — the C-6 shape, where the same key
/// in two wikis is **one** distinct key and **two** copies.
#[tokio::test]
async fn ow3_ow4_the_same_type_and_property_name_in_two_wikis_is_two_declarations() {
    let s = Server::spawn().await;
    let a = s.create_wiki("a").await;
    let b = s.create_wiki("b").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    applied(&s.declare_type(&b, "node", "Person").await);

    applied(
        &s.declare_property(&a, "node", "Person", "email", "string")
            .await,
    );
    applied(
        &s.declare_property(&b, "node", "Person", "email", "int")
            .await,
    );

    let a_body = plain_json(&s.wiki_ontology(&a).await, 200);
    let b_body = plain_json(&s.wiki_ontology(&b).await, 200);

    assert_eq!(
        property_value_type(&a_body, "Person", "email").as_deref(),
        Some("string"),
        "OW-4: A's `Person.email` is a string declaration; body: {a_body}"
    );
    assert_eq!(
        property_value_type(&b_body, "Person", "email").as_deref(),
        Some("int"),
        "OW-4: B's `Person.email` is an int declaration — the case the store-global model \
         could not express; body: {b_body}"
    );
    assert_eq!(
        a_body["counts"]["properties"],
        json!(1),
        "A holds exactly its own property"
    );
    assert_eq!(
        b_body["counts"]["properties"],
        json!(1),
        "B holds exactly its own"
    );

    let store = plain_json(&s.store_ontology().await, 200);
    assert_eq!(
        store["counts"]["nodeTypes"],
        json!(2),
        "OW-7/C-6: `counts` counts declaration copies — Person exists in two wikis; body: {store}"
    );
    assert_eq!(
        store["distinct"]["nodeTypes"],
        json!(1),
        "OW-7/C-6: `distinct` deduplicates by key, so the same name in two wikis is one; body: \
         {store}"
    );
    assert_eq!(
        store["counts"]["properties"],
        json!(2),
        "OW-7/C-6: two property copies; body: {store}"
    );
    assert_eq!(
        store["distinct"]["properties"],
        json!(1),
        "OW-7/C-6: `(entity, type, name)` deduplicates across wikis — one distinct property; \
         body: {store}"
    );
}

// =============================================================================================
// OW-1 / INV-OW-4 — reserved names are refused in every wiki
// =============================================================================================

/// **OW-1 / INV-OW-4 — `T-OW-18`.** The reservation is **store-global**: a declaration may not
/// shadow a reserved token in **any** wiki. The four node kinds, three representative edge
/// kinds, and two physical **labels** are refused `400 validation_error` in A *and* in B, and
/// nothing lands. (The reserved census is data in `src/ontology.rs` per §5.5; this cell asserts
/// the classes the contract names, not the table.)
#[tokio::test]
async fn ow1_reserved_names_are_refused_in_every_wiki() {
    let s = Server::spawn().await;
    let a = s.create_wiki("a").await;
    let b = s.create_wiki("b").await;

    // §1.1's four node kinds, §1.2's edge kinds, and §1.3's physical labels.
    let reserved = [
        "Content",
        "Fact",
        "Reference",
        "Community", // node kinds
        "Link",
        "Crosslink",
        "Member", // edge kinds
        "Doc",
        "N", // storage labels
    ];

    for wiki in [&a, &b] {
        for name in reserved {
            let r = s.declare_type(wiki, "node", name).await;
            let (code, message) = nested_error(&r, 400);
            assert_eq!(
                code, "validation_error",
                "§3.5/§1.6: the reserved name `{name}` is refused in every wiki (wiki {wiki}); \
                 message: {message}"
            );
        }
        let body = plain_json(&s.wiki_ontology(wiki).await, 200);
        assert_eq!(
            type_names(&body, "nodeTypes"),
            Vec::<String>::new(),
            "INV-OW-4: no reserved name lands as a declaration in wiki {wiki}; body: {body}"
        );
    }
}

// =============================================================================================
// OW-7 / §6.4 — the store-level read: copies, `distinct`, `wikis[]`, and no `?wikiId=`
// =============================================================================================

/// **OW-7 / C-6 / §6.4 item 1 — `T-OW-17`.** `GET /ontology` sums the per-wiki **copies**,
/// serves the **by-key** `distinct` figure beside them, and carries a `wikis[]` scan ordered
/// `wikiId` ascending that agrees with each per-wiki read (term, version, valid, counts). Its
/// `version` is the **highest** per-wiki version, its `valid` the conjunction. A stray
/// `?wikiId=` is ignored like any unknown param and **does not filter** — the store-level read
/// is not a wiki read.
#[tokio::test]
async fn ow7_the_store_read_sums_copies_serves_distinct_and_does_not_filter() {
    let s = Server::spawn().await;
    let a = s.create_wiki("a").await;
    let b = s.create_wiki("b").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    applied(&s.declare_type(&b, "node", "Person").await);
    applied(&s.declare_type(&a, "node", "Organisation").await);

    let a_body = plain_json(&s.wiki_ontology(&a).await, 200);
    let b_body = plain_json(&s.wiki_ontology(&b).await, 200);

    let store = plain_json(&s.store_ontology().await, 200);
    assert_eq!(
        store["counts"]["nodeTypes"],
        json!(3),
        "OW-7: three copies (Person×2 + Organisation); body: {store}"
    );
    assert_eq!(
        store["distinct"]["nodeTypes"],
        json!(2),
        "OW-7/C-6: two distinct names; body: {store}"
    );

    let wikis = store["wikis"]
        .as_array()
        .unwrap_or_else(|| panic!("`wikis` is an array; body: {store}"));
    assert_eq!(
        wikis.len(),
        2,
        "OW-1/OW-7: one entry per wiki with a record; body: {store}"
    );

    let ids: Vec<&str> = wikis
        .iter()
        .map(|w| w["wikiId"].as_str().expect("a wikiId"))
        .collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(
        ids, sorted,
        "OW-7/P-OW-3: `wikis[]` is ordered `wikiId` ascending; body: {store}"
    );

    for (entry, body) in [(wikis[0].clone(), &a_body), (wikis[1].clone(), &b_body)] {
        assert_eq!(
            entry["wikiId"], body["wikiId"],
            "OW-7: the scan agrees with the per-wiki read; entry: {entry}, body: {body}"
        );
        assert_eq!(entry["version"], body["version"], "OW-7: same version");
        assert_eq!(entry["valid"], body["valid"], "OW-7: same validity");
        assert_eq!(
            entry["term"], body["wikiTerm"],
            "OW-7/§6.2: the entry spells the term `term`, the wiki body `wikiTerm`"
        );
        assert_eq!(entry["counts"], body["counts"], "OW-7: same four counts");
    }
    assert_eq!(
        store["version"],
        json!(wikis
            .iter()
            .map(|w| w["version"].as_u64().expect("a version"))
            .max()
            .expect("a wiki entry")),
        "OW-7: the store-level version is the highest per-wiki version; body: {store}"
    );
    assert_eq!(
        store["valid"],
        json!(true),
        "OW-7/OW-13: the conjunction is true"
    );

    // §6.2/§OW-7's "no `?wikiId=`": a stray param is ignored, never a filter.
    let filtered = plain_json(&s.get(&format!("/ontology?wikiId={b}")).await, 200);
    assert_eq!(
        filtered["counts"], store["counts"],
        "OW-7: a stray `wikiId` on the store-level read does not filter; body: {filtered}"
    );
    assert_eq!(
        filtered["wikis"].as_array().map(Vec::len),
        Some(2),
        "OW-7: the scan is unchanged by a stray `wikiId`; body: {filtered}"
    );
}

// =============================================================================================
// OW-8 — `wikiId` is a required argument; an unknown wiki is the landed 404
// =============================================================================================

/// **OW-8 — `T-OW-20`.** The declaration's `wikiId` is a **required argument**: absent, empty or
/// non-string is `400 validation_error` **naming `wikiId`**, nested at `payload.error` — the
/// **arg** is refused, not the frame, so it is never a transport `invalid_envelope`. An unknown
/// wiki is the landed `404 wiki_not_found`.
#[tokio::test]
async fn ow8_a_declaration_without_a_wiki_id_is_refused_by_the_argument_not_the_frame() {
    let s = Server::spawn().await;

    let cases = [
        json!({ "caller": "user:alice", "entity": "node", "name": "Thing" }),
        json!({ "caller": "user:alice", "wikiId": "", "entity": "node", "name": "Thing" }),
        json!({ "caller": "user:alice", "wikiId": 7, "entity": "node", "name": "Thing" }),
    ];
    for args in cases {
        let r = s
            .post(
                "/ontology/types",
                &envelope("declareOntologyType", args.clone()),
            )
            .await;
        let (code, message) = nested_error(&r, 400);
        assert_eq!(
            code, "validation_error",
            "OW-8: an absent/empty/non-string `wikiId` is 400 `validation_error`, not a \
             transport decode failure; args: {args} — message: {message}"
        );
        assert!(
            message.to_lowercase().contains("wikiid"),
            "OW-8: the refusal **names** `wikiId`; args: {args} — message: {message}"
        );
    }

    let r = s.declare_type("wiki-999999", "node", "Thing").await;
    let (code, message) = nested_error(&r, 404);
    assert_eq!(
        code, "wiki_not_found",
        "OW-8/§6.3: an unknown wiki is the landed 404, not a new code; message: {message}"
    );
}

// =============================================================================================
// OW-8 / §3.7 — an applied declaration echoes its wiki and commits
// =============================================================================================

/// **OW-8 / §3.7 — the mutating envelope.** An applied declaration answers the write families'
/// envelope with `resultVersion:2` and a decimal `commitToken`, and the declaration view now
/// **echoes `wikiId`** (`OW-8`'s "the declaration view — which now also echoes `wikiId`").
#[tokio::test]
async fn ow8_an_applied_declaration_echoes_its_wiki_and_commits() {
    let s = Server::spawn().await;
    let a = s.create_wiki("a").await;

    let view = applied(&s.declare_type(&a, "node", "Claim").await);
    assert_eq!(
        view["wikiId"],
        json!(a),
        "OW-8: the declaration view echoes the wiki it was declared into; view: {view}"
    );
    assert_eq!(view["entity"], json!("node"), "the view echoes the entity");
    assert_eq!(
        view["name"],
        json!("Claim"),
        "the view echoes the type name"
    );
    assert_eq!(
        view["version"],
        json!(1),
        "§6.1: the first declaration into a wiki lands version 1; view: {view}"
    );
    assert!(
        view["contentHash"].as_str().is_some_and(|h| !h.is_empty()),
        "OW-3: the declaration carries its content hash; view: {view}"
    );

    // The commit is observable on the wiki read (a declaration bumps its own wiki only).
    let body = plain_json(&s.wiki_ontology(&a).await, 200);
    assert_eq!(
        body["version"],
        json!(1),
        "§6.1: the wiki's version moved; body: {body}"
    );
}

// =============================================================================================
// OW-16 / N-1 / OW-8 — the provenance pair, first arm: the pure no-op
// =============================================================================================

/// **OW-8 (the pure no-op arm) / INV-OW-6 / `T-OW-3(a)`.** An identical redeclaration of a
/// **live, authored** declaration in the **same** wiki is the token-less read shape —
/// `applied:false`, **no** `commitToken`, **no** `resultVersion` — and it moves **no** version.
/// (`T-OW-3(b)`, the `forked:true` provenance write, is unreachable from this surface: it
/// needs a pre-fork store and hence a fork — see the header.)
#[tokio::test]
async fn ow16_a_second_identical_declare_in_one_wiki_is_the_token_less_no_op() {
    let s = Server::spawn().await;
    let a = s.create_wiki("a").await;

    applied(&s.declare_type(&a, "node", "Claim").await);
    let before = plain_json(&s.wiki_ontology(&a).await, 200);

    let view = no_op(&s.declare_type(&a, "node", "Claim").await);
    assert_eq!(
        view["name"],
        json!("Claim"),
        "the no-op serves the existing declaration"
    );
    assert_eq!(
        view["wikiId"],
        json!(a),
        "the no-op view is the wiki's declaration; view: {view}"
    );

    let after = plain_json(&s.wiki_ontology(&a).await, 200);
    assert_eq!(
        after["version"], before["version"],
        "OW-8: the pure no-op is version-free; before: {before}, after: {after}"
    );
    assert_eq!(
        after["versions"].as_array().map(Vec::len),
        before["versions"].as_array().map(Vec::len),
        "OW-8: the pure no-op appends no `versions` entry; before: {before}, after: {after}"
    );
    assert_eq!(
        after["counts"], before["counts"],
        "OW-8: the pure no-op changes no count"
    );
}

// =============================================================================================
// OW-3 / §3.4 — a changed redeclare is a 409 and writes nothing
// =============================================================================================

/// **OW-3 / §3.4 — the conflict arm.** Same key + **different** content in the same wiki is
/// `409 conflict`, and nothing is written: the declaration still serves its original
/// `valueType` and the count does not move. (Reachable on a **property**, whose preimage carries
/// `valueType`; a type's preimage is its key alone, so a re-typed name is a new name, not a
/// changed declaration — the L7 correction, unchanged.)
#[tokio::test]
async fn ow3_a_changed_redeclare_in_the_same_wiki_is_a_conflict() {
    let s = Server::spawn().await;
    let a = s.create_wiki("a").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    applied(
        &s.declare_property(&a, "node", "Person", "email", "string")
            .await,
    );
    let before = plain_json(&s.wiki_ontology(&a).await, 200);

    let r = s
        .declare_property(&a, "node", "Person", "email", "int")
        .await;
    let (code, message) = nested_error(&r, 409);
    assert_eq!(
        code, "conflict",
        "§3.4/§3.5: a changed definition of the same key is 409 `conflict`; message: {message}"
    );

    let after = plain_json(&s.wiki_ontology(&a).await, 200);
    assert_eq!(
        after["counts"], before["counts"],
        "§3.4: a refused declaration writes nothing; before: {before}, after: {after}"
    );
    assert_eq!(
        property_value_type(&after, "Person", "email").as_deref(),
        Some("string"),
        "§3.4: the original declaration still serves; body: {after}"
    );
}

// =============================================================================================
// OW-9 / OW-6 — the instance read requires `wikiId` and serves one wiki
// =============================================================================================

/// **OW-9 / OW-6 — `T-OW-22`, `T-OW-53`, the H-4 cell.** `GET /ontology/instances` takes a
/// **required** `wikiId`; absent ⇒ `400 validation_error` naming it, **top-level** (a plain
/// JSON read). With it, the page serves **only that wiki's rows** for a type declared in both —
/// the question "all `Person` instances in this wiki" that the wiki-blind read could not answer.
#[tokio::test]
async fn ow9_the_instance_read_requires_a_wiki_id_and_serves_only_that_wikis_rows() {
    let s = Server::spawn().await;
    let a = s.create_wiki("a").await;
    let b = s.create_wiki("b").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    applied(&s.declare_type(&b, "node", "Person").await);

    let doc_a = s.create_document(&a, "a-notes").await;
    s.with_node(&doc_a).await;
    let doc_b = s.create_document(&b, "b-notes").await;
    s.with_node(&doc_b).await;

    applied(&s.assign_instance(&doc_a, "n1", "Person").await);
    applied(&s.assign_instance(&doc_b, "n1", "Person").await);

    // Without `wikiId`: the required argument's refusal, top-level, naming it.
    let r = s.instances("type=Person&page=1&pageSize=10").await;
    let (code, message) = top_level_error(&r, 400);
    assert_eq!(
        code, "validation_error",
        "OW-9/C-2: an absent `wikiId` on the instance read is 400 `validation_error`; \
         message: {message}"
    );
    assert!(
        message.to_lowercase().contains("wikiid"),
        "OW-9/C-2: the refusal **names** `wikiId`; message: {message}"
    );

    // With it: only that wiki's rows, though the type name exists in both.
    let page_a = plain_json(
        &s.instances(&format!("wikiId={a}&type=Person&page=1&pageSize=10"))
            .await,
        200,
    );
    let page_b = plain_json(
        &s.instances(&format!("wikiId={b}&type=Person&page=1&pageSize=10"))
            .await,
        200,
    );

    for (page, expect_doc) in [(&page_a, &doc_a), (&page_b, &doc_b)] {
        assert_eq!(
            page["total"],
            json!(1),
            "OW-9: one instance in this wiki; page: {page}"
        );
        assert_eq!(
            page["items"].as_array().map(Vec::len),
            Some(1),
            "OW-9: one item; page: {page}"
        );
        assert_eq!(page["page"], json!(1), "§3.7: the page echoes `page`");
        assert_eq!(
            page["pageSize"],
            json!(10),
            "§3.7: the page echoes `pageSize`"
        );
        let item = &page["items"][0];
        assert_eq!(
            item["type"],
            json!("Person"),
            "§3.7: the item carries its type"
        );
        assert_eq!(
            item["identity"]["documentId"],
            json!(expect_doc),
            "OW-9: the read serves this wiki's row, not the sibling's; page: {page}"
        );
        assert_eq!(
            item["identity"]["nodeId"],
            json!("n1"),
            "§3.7: the node identity is `{{documentId, nodeId}}`"
        );
        assert_eq!(
            item["properties"],
            json!({}),
            "§3.7: every declared property is present — there are none"
        );
    }
}

// =============================================================================================
// OW-9 — an instance write into a wiki that does not hold the type is refused
// =============================================================================================

/// **OW-9 / OW-6 — the derived wiki.** The instance **write** takes no `wikiId`: the wiki is the
/// document's. A type declared **only in A** cannot be instantiated from a document in **B** —
/// `400 validation_error`, no token, nothing written (`INV-OW-3`: a physical rule never reaches
/// across the boundary; here the registry does not either).
#[tokio::test]
async fn ow9_an_instance_write_into_a_wiki_that_does_not_hold_the_type_is_refused() {
    let s = Server::spawn().await;
    let a = s.create_wiki("a").await;
    let b = s.create_wiki("b").await;

    applied(&s.declare_type(&a, "node", "Claim").await);

    let doc_b = s.create_document(&b, "b-notes").await;
    s.with_node(&doc_b).await;

    let r = s.assign_instance(&doc_b, "n1", "Claim").await;
    let (code, message) = nested_error(&r, 400);
    assert_eq!(
        code, "validation_error",
        "OW-9/OW-6: B does not hold `Claim`, so the write into B is refused; message: {message}"
    );

    // Nothing landed in either wiki.
    let page_a = plain_json(
        &s.instances(&format!("wikiId={a}&type=Claim&page=1&pageSize=10"))
            .await,
        200,
    );
    assert_eq!(
        page_a["total"],
        json!(0),
        "OW-9: the refused write wrote nothing; page: {page_a}"
    );
    let b_body = plain_json(&s.wiki_ontology(&b).await, 200);
    assert_eq!(
        type_names(&b_body, "nodeTypes"),
        Vec::<String>::new(),
        "OW-9: a refused instance write does not declare the type into B; body: {b_body}"
    );
}

// =============================================================================================
// OW-10 — a rule resolves against its own wiki
// =============================================================================================

/// **OW-10 — `T-OW-24`'s reachable producer (the M-5 rewrite).** A type declared **only in B** is
/// not visible to a rule declared in A: `appliesTo.type` must be declared **in the rule's own
/// wiki**, so the declare is `400 validation_error` (§14.11 clause 3's enumerate-or-400). After A
/// declares the same name, the identical rule is accepted and `appliesTo.resolvable` is `true`.
#[tokio::test]
async fn ow10_a_rule_naming_a_type_declared_only_in_another_wiki_is_refused() {
    let s = Server::spawn().await;
    let a = s.create_wiki("a").await;
    let b = s.create_wiki("b").await;

    applied(&s.declare_type(&b, "node", "Claim").await);

    let r = s.declare_rule(&a, "claim-grounded", Some("Claim")).await;
    let (code, message) = nested_error(&r, 400);
    assert_eq!(
        code, "validation_error",
        "OW-10/§14.11 clause 3: a rule in A naming a type A does not hold is 400; message: \
         {message}"
    );

    // A declares the type it wants to rule on; then the same declare is accepted and resolves.
    applied(&s.declare_type(&a, "node", "Claim").await);
    let applied_rule = applied(&s.declare_rule(&a, "claim-grounded", Some("Claim")).await);
    assert_eq!(
        applied_rule["appliesTo"]["resolvable"],
        json!(true),
        "OW-10: a custom type declared in the rule's own wiki resolves true; view: \
         {applied_rule}"
    );
}

/// **OW-10 — built-in tokens and the refused `Community`.** The enumeration is the wiki's
/// registry, but the built-in tokens are always admissible in **every** wiki (they are not a
/// declaration), while `Community` stays refused (`§14.11` clause 3). A rule naming A's **own**
/// type resolves `true` — the "own wiki type" arm the clause requires beside the refusal.
#[tokio::test]
async fn ow10_builtins_resolve_in_every_wiki_and_community_stays_refused() {
    let s = Server::spawn().await;
    let a = s.create_wiki("a").await;
    let b = s.create_wiki("b").await;

    applied(&s.declare_type(&a, "node", "Claim").await);
    let own = applied(&s.declare_rule(&a, "own-type", Some("Claim")).await);
    assert_eq!(
        own["appliesTo"]["resolvable"],
        json!(true),
        "OW-10: A's own type resolves in A; view: {own}"
    );

    for builtin in ["Content", "Fact", "Reference"] {
        let view = applied(
            &s.declare_rule(
                &b,
                &format!("builtin-{}", builtin.to_lowercase()),
                Some(builtin),
            )
            .await,
        );
        assert_eq!(
            view["appliesTo"]["resolvable"],
            json!(true),
            "OW-10: the built-in token `{builtin}` is true in every wiki; view: {view}"
        );
    }

    let r = s
        .declare_rule(&b, "community-rule", Some("Community"))
        .await;
    let (code, message) = nested_error(&r, 400);
    assert_eq!(
        code, "validation_error",
        "OW-10/§14.11 clause 3: `Community` is refused even though it is a reserved node kind; \
         message: {message}"
    );
}

// =============================================================================================
// OW-6 / OW-13 / INV-OW-7 — per-wiki validity, the conjunction and the status projection
// =============================================================================================

/// **OW-6 / OW-13 / INV-OW-7 — `T-OW-48` (the B-2 cell), `T-OW-31`'s shape.**
///
/// A wiki **holding annotation rows** reads `valid:true` and `errors:[]`: `wiki_id` is the
/// eleventh identity column, so the §6.4 sweep must not call it an undeclared property (the
/// B-2 blocker this cell exists for). A healthy sibling stays `valid:true` and keeps accepting
/// writes, the store-level read serves the **conjunction**, and `GET /engine/status`'s
/// `ontology` key — one shape, one producer — agrees with `GET /ontology` member for member.
///
/// `T-OW-15`'s "A invalid ⇒ A's writes 503 while B's succeed" arm is **not reachable** from the
/// served surface (see the header): §6.4 findings are hand-edited-store states or states the
/// declaration and instance paths refuse to create.
#[tokio::test]
async fn ow6_ow13_a_wiki_with_rows_is_valid_and_the_status_projection_agrees() {
    let s = Server::spawn().await;
    let a = s.create_wiki("a").await;
    let b = s.create_wiki("b").await;

    applied(&s.declare_type(&a, "node", "Person").await);
    applied(&s.declare_type(&b, "node", "Person").await);
    applied(
        &s.declare_property(&a, "node", "Person", "email", "string")
            .await,
    );

    let doc_a = s.create_document(&a, "a-notes").await;
    s.with_node(&doc_a).await;
    applied(&s.assign_instance(&doc_a, "n1", "Person").await);

    let a_body = plain_json(&s.wiki_ontology(&a).await, 200);
    assert_eq!(
        a_body["valid"],
        json!(true),
        "T-OW-48/OW-6: a wiki with annotation rows is valid — `wiki_id` is an identity column, \
         not an undeclared property; body: {a_body}"
    );
    assert_eq!(
        a_body["errors"],
        json!([]),
        "§6.4: no finding names a column of an annotation row; body: {a_body}"
    );

    // The sibling is healthy and still accepts writes.
    let b_body = plain_json(&s.wiki_ontology(&b).await, 200);
    assert_eq!(b_body["valid"], json!(true), "OW-6/INV-OW-7: B stays valid");
    applied(&s.declare_type(&b, "node", "Other").await);

    // Re-read both after the last write: the store-level reading is the conjunction and the
    // highest per-wiki version, not a snapshot of an earlier page.
    let a_final = plain_json(&s.wiki_ontology(&a).await, 200);
    let b_final = plain_json(&s.wiki_ontology(&b).await, 200);
    let highest = [&a_final["version"], &b_final["version"]]
        .iter()
        .filter_map(|v| v.as_u64())
        .max()
        .expect("a per-wiki version");

    let store = plain_json(&s.store_ontology().await, 200);
    assert_eq!(
        store["valid"],
        json!(true),
        "OW-7/OW-13: the conjunction; body: {store}"
    );
    assert_eq!(
        store["version"],
        json!(highest),
        "OW-7/OW-13: `version` is the highest per-wiki version; body: {store}"
    );

    // The status key: one additive shape, the same derived array, the same values.
    let status = s.status().await;
    let ontology = &status["ontology"];
    assert!(
        ontology.is_object(),
        "§6.5: the status key is required; status: {status}"
    );
    assert_eq!(
        ontology["valid"], store["valid"],
        "OW-13: the status `valid` is the store-level reading; status: {status}"
    );
    assert_eq!(
        ontology["version"], store["version"],
        "OW-13: the status `version` is the store-level reading; status: {status}"
    );
    assert_eq!(
        ontology["counts"], store["counts"],
        "OW-13/§6.4 item 2: the status counts are the copy sum; status: {status}"
    );
    assert_eq!(
        ontology["wikis"], store["wikis"],
        "OW-13/T-OW-31: the status array and the read's array are one producer and cannot \
         disagree; status: {status}"
    );
}

// =============================================================================================
// §6.1 / §7.1 — the census cell
// =============================================================================================

/// **§6.1 / §7.1 — `T-OW-19`'s route census (the one census cell).** `47 rows = 40 distinct
/// paths + 7 two-verb paths`; the new read is **row 47**; rows 1–46 keep their positions, so
/// row **46** is still the import and row **45** the export; the new path carries one verb and
/// one handler, and the handler names remain **pairwise distinct**.
#[test]
fn ow19_the_route_census_moves_by_one_appended_row() {
    let table = gnosis::route_bijection();
    assert_eq!(
        table.len(),
        ROW_COUNT,
        "§7.1: the post-import base is 46 rows and this unit appends one — 47; table: {table:?}"
    );
    assert_eq!(
        table[46].0, ONTOLOGY_ROW,
        "§6.1: the per-wiki ontology read is row 47 — appended after the last landed row; got \
         {:?}",
        table[46]
    );
    assert_eq!(
        table[45].0, IMPORT_ROW,
        "§6.1: rows 1–46 keep their positions — row 46 is still the import; got {:?}",
        table[45]
    );
    assert_eq!(
        table[44].0, EXPORT_ROW,
        "§6.1: row 45 is still the export; got {:?}",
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
        "§7.1: 47 rows over 40 distinct paths; got {paths:?}"
    );
    assert_eq!(
        table.len() - paths.len(),
        TWO_VERB_PATHS,
        "§7.1: `47 = 40 + 7` — the new path is GET-only, so the two-verb count does not move; \
         rows: {table:?}"
    );

    let ontology_rows: Vec<&str> = table
        .iter()
        .map(|(r, _)| *r)
        .filter(|r| r.ends_with("/wikis/:id/ontology"))
        .collect();
    assert_eq!(
        ontology_rows,
        vec![ONTOLOGY_ROW],
        "§6.1: one row, one verb — the path is GET-only and joins no two-verb path"
    );

    let handlers: BTreeSet<&str> = table.iter().map(|(_, h)| *h).collect();
    assert_eq!(
        handlers.len(),
        table.len(),
        "§6.1: `route_bijection_handlers_pairwise_distinct` stays true with the new handler; \
         table: {table:?}"
    );
}
