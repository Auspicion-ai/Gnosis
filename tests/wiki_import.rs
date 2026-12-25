//! Per-wiki graph import/restore — **RED-stage executable set** (`POST /wikis/:id/import`).
//!
//! **Author-role:** `test_writer`. No `src/**` file was read to decide what these cells assert.
//! Every expectation is traceable to `docs/specs/wiki-import-review.md` (**REVISION 4**): the
//! fifteen clauses `WI-1…WI-15` (§3), the nine invariants `INV-WI-1…INV-WI-9` (§6), all nine
//! decisions as ruled (§8.1 — ids preserved; state as an initial condition; one transaction on
//! the batch's plumbing; **D-WI-4 with its correction: the approval is RECONSTRUCTED**;
//! `ONTOLOGY-WIKI-SCOPED`; a store-level path; one POST with the export's own body; cross-wiki
//! citations must resolve in the wiki they name; **D-WI-9 = A: a route-scoped
//! `IMPORT_BODY_MAX_BYTES = 67_108_864` with a classified `413 payload_too_large`**), the two
//! decisions recorded beyond the nine (`D-WI-RECONSTRUCT` §8.4, `ONTOLOGY-WIKI-SCOPED` §8.4 —
//! **no code follows from the latter, so no annotation is restored in v1**), §5's census, and
//! §10.1's **content projection**.
//!
//! Harness idiom (spawn / hand-over line / F2 envelope / SSE frame read) is copied from
//! `tests/wiki_export.rs` and `tests/blind_wiki_export_greens.rs`; **no assertion is copied from
//! any suite**. Fixtures are declared through the landed routes only.
//!
//! **Cells: 41** — the **29** the unit landed, the **10** the independent review's I1b pass
//! added (0 CRITICAL / 3 HIGH / 10 MEDIUM / 9 LOW returned as PASS-WITH-CONDITIONS), and the
//! **2** the I1c pass added for the blind set's finding (the virtual `fact-<key>` home is
//! accepted; an arbitrary absent home is still refused). The I1b ten: C1's
//! document-less counter cell, C2's named-vs-found citation cell, C3's in-transaction rollback
//! cell, M-1's `|D| > 1` and unnamed-binding cells, M-10's later-listed-citation, exact-boundary,
//! refused-`dryRun` and feed-`since` cells, and M-6's frame-code cell. Every cell is named for the
//! clause it derives from; WI-1 carries three, WI-2 two, WI-3 four, WI-4 two, WI-5 two, WI-6 two,
//! WI-7 three, WI-8 three, WI-9 one, WI-10 five, WI-11 one, WI-12 four, WI-13 five, WI-14 two,
//! WI-15 one.
//!
//! **Cells this set does NOT write, and both readings of each** (so the absence is not read as
//! coverage):
//! * **WI-11 (ii), the empty vector leg.** The contract says "a restored node has no vector", but
//!   the wire cannot isolate the dense leg: `POST /rag/query` answers one fused result list, so a
//!   restored document's absence from it may be the lexical leg's answer, not the vector leg's.
//!   Reading A: a hybrid query for the restored node's exact text, asserting the result carries no
//!   freshness/score that only a vector hit can produce (needs the query contract's score
//!   semantics, which the import record does not state). Reading B: an in-process store probe
//!   (`RelateStore`'s vector accessor), which is a store-level fixture, not a wire cell.
//! * **WI-11 (iii), the post-commit lexical failure (`applied: true`, `failed: "lexical"`).** It
//!   requires the Implementer's fault seam (the export unit's E1b `force_*` precedent). Reading A:
//!   a seam that fails the sidecar write after the commit, asserting `applied: true` + `failed`;
//!   reading B: no wire path exists to break the sidecar, so the cell cannot be written before
//!   the seam is named by the Implementer.
//! * **WI-13's `503 persistence_unavailable`.** Not reachable from a healthy handler without a
//!   fenced-handle seam; the cell asserts the documented §11 mapping (`server_status`) and the
//!   observed set's exclusion instead. Reading A: a seam that fences the handle mid-import;
//!   reading B: the mapping assertion above (taken here).
//!
//! **Readings this set had to choose** (each is marked on its cell and reported):
//! * **The import row-46 handler name is not pinned by the contract.** `WI-1`/`T-WI-1` say row 46
//!   is `("POST /wikis/:id/import", <its own handler>)`; the *name* is the Implementer's. The
//!   cell pins the **path**, the **position**, and the **handler bijection** (non-empty, unique),
//!   never a name — exactly as the export's `wx1` cell had to.
//! * **"the success body is the F2 envelope with eleven members"** — the eleven members are
//!   required; `failed` (WI-11/§4.2's post-commit effect failure) is tolerated; any **other**
//!   extra member is refused, because a difference-reporting envelope that silently grows a
//!   member stops being the contract's report.
//! * **`state_report`'s per-fact row is not shape-pinned by the contract** beyond carrying the
//!   fact and `attestation: "not-bound"` (WI-6/WI-10/T-WI-10). The cells locate the row by
//!   `attestation` and require the fact key to appear in the row, never a fixed member name.
//! * **`GET /wikis/:id/edges` is a paged read whose bare/`result`-wrapped projection the record
//!   does not restate** (M-4 names the route, not a body). `edge_rows` accepts the bare paged
//!   shape or the same shape under `payload.result`; the **state value** is asserted strictly.
//! * **"the report is ephemeral"** is asserted as *no route serves it*: the exact response body's
//!   `state_report` is not reachable from `GET /wikis/:id/incomplete` or from
//!   `GET /wikis/:id/edges` (the two candidate later readers), and the durable trace is the
//!   edges route (T-WI-28).
//! * **`applied` on a `dryRun`** is not stated in the wire block (§3 says `cursor: null,
//!   valid: true`); the cell does not assert it. **I1b/L-5** records the choice in §14.15
//!   (`applied: false` on a preview) without pinning it here.
//! * **The 64 MiB fixtures are built** in two cells (the over-2-MiB probe and the exact-boundary
//!   pair), each only after the route has proved it accepts a 3 MiB body — so the red set never
//!   uploads 64 MiB to a path that does not exist.
//!
//! **I1b (2026-12-23) — the review's conditions are cells, not prose.** C1 (a document-less
//! artifact still moves the wiki half of the counter), C2 (a citation's **named** wiki is the
//! resolved document's **actual** wiki), C3 (a refusal **inside** the transaction, after the wiki
//! row and one document, rolls the whole observable set back), M-1 (`|D| > 1` and an unnamed
//! binding are counted and reported), M-2 (a 20-digit body is not clamped into the counter), M-6
//! (a wrong frame header is this route's own `invalid_envelope`), M-10 (the later-listed citation,
//! the exact body bound, the refused `dryRun`, and the feed's two `since` limbs) and L-6 (a
//! duplicate `node_id` is a `400` naming the field, never a constraint `502`).
//!
//! **I1c (2026-12-24) — the blind set's finding.** `wi7_a_real_export_that_carries_a_fact_is_
//! importable` posts a **real export body** for a wiki with one fact and asserts the fact lands
//! and the §10.1 projection round-trips; its companion
//! `wi7_an_absent_non_virtual_home_is_still_a_400` pins that the allowance is exactly the
//! engine's virtual `fact-<key>` home and nothing wider.
//!
//! **Hermetic.** In-memory boot store only (`GNOSIS_SERVER_STORE_PATH` removed from every child's
//! environment), loopback only, no ambient provider, every spawned child reaped by `Drop`.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use futures::StreamExt;
use serde_json::{json, Value};

use gnosis::wire::crud::ENGINE_ENDPOINTS;
use gnosis::{route_bijection, server_status, StoreError};

// ---------------------------------------------------------------------------------------------
// Constants pinned by the contract
// ---------------------------------------------------------------------------------------------

/// §7.3's fixed hand-over prefix (the spawned bin's transport token).
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";
const SCHEMA_VERSION: i64 = 1;
const ID_FORMAT: &str = "opaque-string-v1";

/// WI-12: the pinned artifact format pair.
const FORMAT: &str = "provident-graph/1";
const FORMAT_VERSION: u64 = 1;

/// WI-1/§5.1: the route, its verb, its position (**row 46**), and the census it owes.
const IMPORT_ROW: &str = "POST /wikis/:id/import";
const IMPORT_ROW_INDEX: usize = 45;
const IN_FORCE_ROWS: usize = 47;
const DISTINCT_PATHS: usize = 40;
const LIVE_REGISTRATIONS: usize = 41;

/// WI-1/§5.1: `46 rows = 39 paths + 7`; the import is POST-only and is **not** an eighth.
const TWO_VERB_PATHS: [&str; 7] = [
    "/documents",
    "/documents/:id",
    "/ontology/instances",
    "/wikis",
    "/wikis/:id/rules",
    "/wikis/:id/settings",
    "/wikis/:id/waivers",
];

/// WI-3/H-1, corrected by I1b/M-2: `ID_SUFFIX_MAX = 2^63 − 3` — the written value is
/// `N+1 ≤ i64::MAX − 1`, and the allocator's **own next** `m.next + 1` must still fit an `Int`.
const ID_SUFFIX_MAX: u64 = (i64::MAX as u64) - 2;

/// D-WI-9 = A: the route's own bound, on this path only.
const IMPORT_BODY_MAX_BYTES: usize = 67_108_864;

/// §5.1's pre-unit table: rows 1–45 at the export unit's base. Row 45 is the export, whose
/// **handler name is not pinned by the contract**, so it is asserted by path + bijection only.
const PRE_UNIT_ROW_COUNT: usize = 45;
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
    ("GET /wikis/:id/export", "<the export unit's own handler>"),
];

/// §4.2/M-1: the eleven members the success `payload` owes (plus `failed`, allowed by WI-11).
const IMPORT_PAYLOAD_MEMBERS: [&str; 11] = [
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

fn batch_body(operations: Vec<Value>) -> Value {
    json!({
        "schemaVersion": SCHEMA_VERSION,
        "idFormat": ID_FORMAT,
        "payload": { "operations": operations, "atomic": true }
    })
}

fn op(method: &str, args: Value) -> Value {
    json!({ "method": method, "args": args })
}

fn node(document_id: &str, node_id: &str, value: &str) -> Value {
    json!({
        "document_id": document_id,
        "node_id": node_id,
        "kind": "Content",
        "value": value,
        "fact_key": null,
        "target": null,
    })
}

fn edge(source: (&str, &str), target: (&str, &str), kind: &str) -> Value {
    json!({
        "source": [source.0, source.1],
        "target": [target.0, target.1],
        "kind": kind,
        "state": null,
        "cross_wiki": false,
        "relation_type": null,
    })
}

/// The smallest graph the update route accepts: the `doc-head`/`doc-end` pair plus the named
/// content nodes, chained by `NextSection`. `&[]` yields the **legal empty graph** (§1.3 item 1).
fn graph(doc: &str, node_ids: &[&str]) -> Value {
    if node_ids.is_empty() {
        return json!({ "nodes": [], "edges": [] });
    }
    let nodes: Vec<Value> = node_ids
        .iter()
        .map(|n| node(doc, n, &format!("body {n}")))
        .collect();
    let mut edges = vec![edge((doc, "ROOT"), (doc, node_ids[0]), "DocHead")];
    for pair in node_ids.windows(2) {
        edges.push(edge((doc, pair[0]), (doc, pair[1]), "NextSection"));
    }
    edges.push(edge(
        (doc, node_ids[node_ids.len() - 1]),
        (doc, "END"),
        "DocEnd",
    ));
    json!({ "nodes": nodes, "edges": edges })
}

/// A `link` edge from one document's node to another document's node (same wiki).
fn link_edge(source_doc: &str, source_node: &str, target_doc: &str, target_node: &str) -> Value {
    edge((source_doc, source_node), (target_doc, target_node), "Link")
}

/// The numeric suffix of a scheme id (`doc-7` → 7). A fixture helper, never a contract claim.
fn suffix(id: &str) -> u64 {
    id.rsplit('-')
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("the fixture expected a scheme id; got {id}"))
}

fn free_port() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    l.local_addr().expect("local_addr").port()
}

// ---------------------------------------------------------------------------------------------
// The spawned bin + authenticated clients
// ---------------------------------------------------------------------------------------------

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

    fn json_or_null(&self) -> Value {
        if self.body.trim().is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&self.body).unwrap_or(Value::Null)
        }
    }
}

struct Server {
    child: Child,
    base: String,
    client: reqwest::Client,
    /// The same origin with **no** `Authorization` header — the transport `401` probe.
    anon: reqwest::Client,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    /// Spawn `gnosis-server` on an ephemeral loopback port with an explicit hermetic
    /// environment, read the hand-over line first, then poll the exempt status route.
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
            .expect("build the anonymous client");

        let server = Server {
            child,
            base,
            client,
            anon,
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
        self.post_raw(path, serde_json::to_string(body).expect("a JSON body"))
            .await
    }

    /// A POST whose body is not necessarily JSON — the transport-limit probes need this.
    async fn post_raw(&self, path: &str, body: String) -> Resp {
        self.send(reqwest::Method::POST, path, Some(body))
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

    /// A body-less request with **no** `Authorization` header (the transport `401` probe).
    async fn anon_post(&self, path: &str, body: &Value) -> Resp {
        let resp = self
            .anon
            .post(format!("{}{}", self.base, path))
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(serde_json::to_string(body).expect("a JSON body"))
            .send()
            .await
            .unwrap_or_else(|e| panic!("anonymous POST {path} failed: {e}"));
        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap_or_default();
        Resp {
            status,
            content_type: String::new(),
            body: text,
        }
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

    async fn wiki_result(&self, wiki: &str) -> Value {
        let body = envelope("getWiki", json!({ "wikiId": wiki }));
        let r = self.get_with_body(&format!("/wikis/{wiki}"), &body).await;
        assert_eq!(r.status, 200, "fixture GET /wikis/{wiki}: {}", r.body);
        r.json()
            .pointer("/payload/result")
            .cloned()
            .unwrap_or_else(|| panic!("getWiki payload.result: {}", r.body))
    }

    async fn wiki_status(&self, wiki: &str) -> u16 {
        let body = envelope("getWiki", json!({ "wikiId": wiki }));
        self.get_with_body(&format!("/wikis/{wiki}"), &body)
            .await
            .status
    }

    async fn create_document(&self, wiki: &str, title: &str) -> String {
        self.create_document_full(wiki, title, Value::Null, Value::Null)
            .await
    }

    async fn create_document_full(
        &self,
        wiki: &str,
        title: &str,
        tags: Value,
        author: Value,
    ) -> String {
        let body = envelope(
            "createDocument",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "body": { "title": title, "tags": tags, "author": author }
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

    /// `updateDocument` — gives the document its graph. Returns the landed revision.
    async fn set_graph(&self, doc: &str, graph: Value, base_revision: u64) -> u64 {
        let body = envelope(
            "updateDocument",
            json!({
                "caller": "user:alice",
                "documentId": doc,
                "body": {
                    "base_revision": base_revision,
                    "graph": graph,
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
        r.json()
            .pointer("/payload/result/revision")
            .and_then(Value::as_u64)
            .unwrap_or_else(|| panic!("updateDocument result.revision: {}", r.body))
    }

    /// `GET /documents/:id` — the `result` member of the F2 response (the export's document
    /// item body).
    async fn document_result(&self, doc: &str) -> Value {
        let r = self.document_probe(doc).await;
        assert_eq!(r.status, 200, "fixture GET /documents/{doc}: {}", r.body);
        r.json()
            .pointer("/payload/result")
            .cloned()
            .unwrap_or_else(|| panic!("GET /documents/{doc} payload.result: {}", r.body))
    }

    async fn document_probe(&self, doc: &str) -> Resp {
        let body = envelope(
            "getDocument",
            json!({ "caller": "user:alice", "documentId": doc }),
        );
        self.get_with_body(&format!("/documents/{doc}"), &body)
            .await
    }

    async fn document_status(&self, doc: &str) -> u16 {
        self.document_probe(doc).await.status
    }

    /// `POST /graph/facts` (`createFact`) — the `FactView` is the response's `result`.
    #[allow(clippy::too_many_arguments)]
    async fn create_fact(
        &self,
        wiki: &str,
        doc: &str,
        node_id: &str,
        key: &str,
        value: &str,
        citations: &[(&str, &str)],
        fact_authorship: Value,
    ) -> Value {
        let body = envelope(
            "createFact",
            json!({
                "caller": "user:alice",
                "authorship": fact_authorship,
                "wikiId": wiki,
                "documentId": doc,
                "nodeId": node_id,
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
            .cloned()
            .unwrap_or_else(|| panic!("createFact payload.result: {}", r.body))
    }

    async fn fact_probe(&self, wiki: &str, key: &str) -> Resp {
        self.get(&format!("/wikis/{wiki}/facts/{key}")).await
    }

    async fn fact_view(&self, wiki: &str, key: &str) -> Value {
        let r = self.fact_probe(wiki, key).await;
        assert_eq!(
            r.status, 200,
            "fixture GET /wikis/{wiki}/facts/{key}: {}",
            r.body
        );
        r.json()
    }

    async fn publish(&self, doc: &str) -> Resp {
        let body = envelope(
            "publishDocument",
            json!({ "caller": "user:alice", "documentId": doc }),
        );
        self.post(&format!("/documents/{doc}/publish"), &body).await
    }

    async fn unpublish(&self, doc: &str) -> Resp {
        let body = envelope(
            "unpublishDocument",
            json!({ "caller": "user:alice", "documentId": doc }),
        );
        self.post(&format!("/documents/{doc}/unpublish"), &body)
            .await
    }

    async fn archive(&self, doc: &str) -> Resp {
        let body = envelope(
            "archiveDocument",
            json!({ "caller": "user:alice", "documentId": doc }),
        );
        self.post(&format!("/documents/{doc}/archive"), &body).await
    }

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

    async fn batch(&self, operations: Vec<Value>) -> Resp {
        self.post("/batch", &batch_body(operations)).await
    }

    async fn declare_rule(&self, wiki: &str, key: &str, min_distinct_documents: u64) {
        let body = envelope(
            "declareRule",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "ruleKey": key,
                "appliesTo": { "subjectKind": "fact" },
                "kind": "grounded_by",
                "params": { "minDistinctDocuments": min_distinct_documents },
                "severity": "should",
                "authorship": authorship(),
            }),
        );
        let r = self.post(&format!("/wikis/{wiki}/rules"), &body).await;
        assert_eq!(r.status, 200, "fixture declareRule {key}: {}", r.body);
    }

    async fn incomplete(&self, wiki: &str) -> Value {
        let r = self
            .get(&format!("/wikis/{wiki}/incomplete?limit=100"))
            .await;
        assert_eq!(
            r.status, 200,
            "fixture GET /wikis/{wiki}/incomplete: {}",
            r.body
        );
        r.json_or_null()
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

    async fn declare_node_constraint(&self, wiki: &str, type_name: &str, property: &str) {
        let body = envelope(
            "declareOntologyConstraint",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "entity": "node",
                "type": type_name,
                "property": property,
                "kind": "unique"
            }),
        );
        let r = self.post("/ontology/constraints", &body).await;
        assert_eq!(
            r.status, 200,
            "fixture declareOntologyConstraint {type_name}.{property}: {}",
            r.body
        );
    }

    async fn assign_instance(&self, type_name: &str, doc: &str, node_id: &str) {
        let body = envelope(
            "assignOntologyInstance",
            json!({
                "caller": "user:alice",
                "entity": "node",
                "type": type_name,
                "documentId": doc,
                "nodeId": node_id,
                "properties": {}
            }),
        );
        let r = self.post("/ontology/instances", &body).await;
        assert_eq!(
            r.status, 200,
            "fixture assignOntologyInstance {type_name} on {node_id}: {}",
            r.body
        );
    }

    async fn instance_page(&self, wiki: &str, type_name: &str) -> Value {
        let r = self
            .get(&format!(
                "/ontology/instances?wikiId={wiki}&type={type_name}&page=1&pageSize=50"
            ))
            .await;
        assert_eq!(
            r.status, 200,
            "fixture GET /ontology/instances?type={type_name}: {}",
            r.body
        );
        r.json_or_null()
    }

    async fn ontology(&self) -> Value {
        let r = self.get("/ontology").await;
        assert_eq!(r.status, 200, "fixture GET /ontology: {}", r.body);
        r.json_or_null()
    }

    /// `GET /wikis/:id/edges` — the durable trace (M-4). The paged body is read tolerantly
    /// (bare `items`, or the same shape under `payload.result`); the row values are not.
    async fn edge_rows(&self, wiki: &str) -> Vec<Value> {
        let r = self.get(&format!("/wikis/{wiki}/edges?pageSize=200")).await;
        assert_eq!(r.status, 200, "fixture GET /wikis/{wiki}/edges: {}", r.body);
        let v = r.json_or_null();
        let items = v
            .get("items")
            .and_then(Value::as_array)
            .or_else(|| v.pointer("/payload/result/items").and_then(Value::as_array))
            .or_else(|| v.pointer("/payload/items").and_then(Value::as_array))
            .unwrap_or_else(|| panic!("GET /wikis/{wiki}/edges carries an `items` array: {v}"));
        items.clone()
    }

    /// `GET /wikis/:id/export` at the item maximum — a **single-page** body (WI-1's "the export
    /// body is the import's `payload`"), asserted `complete`.
    async fn export(&self, wiki: &str) -> Value {
        let r = self.get(&format!("/wikis/{wiki}/export?limit=100")).await;
        assert_eq!(
            r.status, 200,
            "fixture GET /wikis/{wiki}/export: {}",
            r.body
        );
        let v = r.json();
        assert_eq!(
            v["format"],
            json!(FORMAT),
            "the fixture artifact is the export's own body: {v}"
        );
        assert_eq!(
            v["complete"],
            json!(true),
            "the fixture wiki must fit one export page: {v}"
        );
        v
    }

    /// `POST /wikis/:id/import` — the request's `payload` **is** the export body plus the three
    /// members the export does not carry (H-2/S-WI-11).
    async fn import(&self, wiki: &str, artifact: &Value, caller: &str) -> Resp {
        self.import_full(wiki, artifact, caller, authorship(), None)
            .await
    }

    async fn import_dry(&self, wiki: &str, artifact: &Value, caller: &str) -> Resp {
        self.import_full(wiki, artifact, caller, authorship(), Some(true))
            .await
    }

    async fn import_full(
        &self,
        wiki: &str,
        artifact: &Value,
        caller: &str,
        import_authorship: Value,
        dry_run: Option<bool>,
    ) -> Resp {
        let body = import_request(artifact, caller, import_authorship, dry_run);
        self.post(&format!("/wikis/{wiki}/import"), &body).await
    }

    /// `GET /changes?since=0` → `(head, framed rows)`. The feed is a subscription that never
    /// ends, so the retained tail is read until its `cursor` frame arrives.
    async fn feed(&self) -> (u64, Vec<(u64, String)>) {
        self.feed_since(0).await
    }

    /// [`Self::feed`] at an explicit `since` — the resync-guard probes (I1b/M-10).
    async fn feed_since(&self, since: u64) -> (u64, Vec<(u64, String)>) {
        let resp = self
            .client
            .get(format!("{}/changes?since={since}", self.base))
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
impl Server {
    /// The pre-stream refusal probe: `GET /changes?since=<below the floor>` answers a
    /// one-shot JSON `400 resync_required` (never an SSE stream), so its body is safe to read.
    async fn feed_refusal(&self, since: u64) -> (u16, String) {
        let resp = self
            .client
            .get(format!("{}/changes?since={since}", self.base))
            .send()
            .await
            .expect("GET /changes");
        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap_or_default();
        let code = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|value| value["code"].as_str().map(str::to_string))
            .unwrap_or_default();
        (status, code)
    }
}

fn parse_feed(text: &str) -> Option<(u64, Vec<(u64, String)>)> {
    // A stream chunk may end inside a frame, so the accumulated text is parsed only at a
    // **complete** frame boundary (a trailing blank line). Partial text is `None` and the
    // caller keeps reading — otherwise a 256-frame replay split across TCP chunks would
    // parse a truncated `data:` line.
    if !text.ends_with("\n\n") {
        return None;
    }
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
        let Ok(frame) = serde_json::from_str::<Value>(data) else {
            return None;
        };
        let cursor: u64 = frame["cursor"]
            .as_str()
            .expect("the cursor is a decimal string")
            .parse()
            .expect("a decimal cursor");
        match event {
            "cursor" => head = Some(cursor),
            "change" => rows.push((
                cursor,
                frame["kind"].as_str().unwrap_or("<no kind>").to_string(),
            )),
            other => rows.push((cursor, other.to_string())),
        }
    }
    head.map(|h| (h, rows))
}

// ---------------------------------------------------------------------------------------------
// The import's own envelope (H-2) and the artifact mutators
// ---------------------------------------------------------------------------------------------

/// §4.2's one-sentence transform: **send the export body, add three members, delete nothing.**
fn import_request(
    artifact: &Value,
    caller: &str,
    import_authorship: Value,
    dry_run: Option<bool>,
) -> Value {
    let mut payload = artifact
        .as_object()
        .unwrap_or_else(|| panic!("WI-1: the artifact is a JSON object; got {artifact}"))
        .clone();
    payload.insert("caller".to_string(), json!(caller));
    payload.insert("authorship".to_string(), import_authorship);
    if let Some(dry) = dry_run {
        payload.insert("dryRun".to_string(), json!(dry));
    }
    json!({
        "schemaVersion": SCHEMA_VERSION,
        "idFormat": ID_FORMAT,
        "payload": payload
    })
}

fn payload_mut(v: &mut Value) -> &mut serde_json::Map<String, Value> {
    v.get_mut("payload")
        .and_then(Value::as_object_mut)
        .expect("the request carries a payload object")
}

fn items(v: &Value) -> &Vec<Value> {
    v.as_object()
        .and_then(|o| o.get("items"))
        .and_then(Value::as_array)
        .or_else(|| {
            v.get("payload")
                .and_then(|p| p.get("items"))
                .and_then(Value::as_array)
        })
        .unwrap_or_else(|| panic!("WI-1: the artifact carries an `items` array; got {v}"))
}

fn items_mut(v: &mut Value) -> &mut Vec<Value> {
    if v.get("items").is_some() {
        return v
            .get_mut("items")
            .and_then(Value::as_array_mut)
            .expect("items array");
    }
    v.get_mut("payload")
        .and_then(|p| p.get_mut("items"))
        .and_then(Value::as_array_mut)
        .expect("payload.items array")
}

fn count_kind(artifact: &Value, kind: &str) -> u64 {
    items(artifact)
        .iter()
        .filter(|i| i["kind"].as_str() == Some(kind))
        .count() as u64
}

/// WI-12's `counts` cross-check operand: `counts` is rebuilt from the item list.
fn set_counts(artifact: &mut Value) {
    let documents = count_kind(artifact, "document");
    let facts = count_kind(artifact, "fact");
    let top_level = artifact.get("counts").is_some();
    let counts = if top_level {
        artifact.get_mut("counts")
    } else {
        artifact
            .get_mut("payload")
            .and_then(|p| p.get_mut("counts"))
    }
    .and_then(Value::as_object_mut)
    .expect("counts object");
    counts.insert("documents".to_string(), json!(documents));
    counts.insert("facts".to_string(), json!(facts));
}

fn document_item_mut<'a>(artifact: &'a mut Value, document_id: &str) -> &'a mut Value {
    items_mut(artifact)
        .iter_mut()
        .find(|i| {
            i["kind"] == json!("document") && i["document"]["document_id"] == json!(document_id)
        })
        .unwrap_or_else(|| panic!("artifact carries a document item for {document_id}"))
}

fn document_item<'a>(artifact: &'a Value, document_id: &str) -> &'a Value {
    items(artifact)
        .iter()
        .find(|i| {
            i["kind"] == json!("document") && i["document"]["document_id"] == json!(document_id)
        })
        .unwrap_or_else(|| panic!("artifact carries a document item for {document_id}"))
}

fn fact_item_mut<'a>(artifact: &'a mut Value, fact_key: &str) -> &'a mut Value {
    items_mut(artifact)
        .iter_mut()
        .find(|i| i["kind"] == json!("fact") && i["fact"]["fact_key"] == json!(fact_key))
        .unwrap_or_else(|| panic!("artifact carries a fact item for {fact_key}"))
}

fn document_ids(artifact: &Value) -> Vec<String> {
    items(artifact)
        .iter()
        .filter(|i| i["kind"] == json!("document"))
        .map(|i| {
            i["document"]["document_id"]
                .as_str()
                .expect("a document_id")
                .to_string()
        })
        .collect()
}

/// Rewrite one scheme id everywhere it appears in the artifact — the head, the wiki record, a
/// document, a node owner, an edge endpoint, a fact's home, a citation, or an `attests_*`
/// coordinate. `rename_wiki` does the same for the wiki id.
fn rewrite_id(artifact: &mut Value, old: &str, new: &str, keys: &[&str]) {
    fn walk(value: &mut Value, old: &str, new: &str, keys: &[&str]) {
        match value {
            Value::Object(map) => {
                for (key, child) in map.iter_mut() {
                    if keys.contains(&key.as_str()) && child.as_str() == Some(old) {
                        *child = json!(new);
                    }
                    walk(child, old, new, keys);
                }
            }
            Value::Array(array) => {
                // An edge endpoint is `[document_id, node_id]`; nothing else is a two-string
                // array in this format.
                if array.len() == 2 && array[0].as_str() == Some(old) && array[1].is_string() {
                    array[0] = json!(new);
                }
                for child in array.iter_mut() {
                    walk(child, old, new, keys);
                }
            }
            _ => {}
        }
    }
    walk(artifact, old, new, keys);
}

fn rewrite_document_id(artifact: &mut Value, old: &str, new: &str) {
    rewrite_id(
        artifact,
        old,
        new,
        &["document_id", "attests_replaced_document"],
    );
}

fn rewrite_wiki_id(artifact: &mut Value, new: &str) {
    let old = artifact["wiki_id"]
        .as_str()
        .expect("the artifact carries its head wiki_id")
        .to_string();
    rewrite_id(artifact, &old, new, &["wiki_id", "attests_wiki"]);
    // **OW-S3b/H-2** — rebranding the artifact rebrands its registry too. The block is
    // **this wiki's** registry, and the import requires its `wiki_id`/`wiki_term` to be
    // the path wiki's and the term **recomputed** from it; a block still naming the old
    // wiki is a block from another wiki and is refused `400` naming both. The `wiki_id`
    // members above are rewritten by the walk (the key is `wiki_id`); the term is not an
    // id, so it is re-derived here.
    if artifact
        .get("ontology")
        .map(|block| !block.is_null())
        .unwrap_or(false)
    {
        artifact["ontology"]["wiki_id"] = json!(new);
        artifact["ontology"]["wiki_term"] = json!(term_of(new));
    }
}

/// **OW-S3b/H-2** — the ontology term a wiki id normalises to, as the export's block
/// spells it (a test copy of `src/ontology.rs::wiki_term`: no cell may call engine
/// internals for a value the wire publishes, and the target wiki does not exist yet at
/// fixture-assembly time).
fn term_of(wiki_id: &str) -> String {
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

// ---------------------------------------------------------------------------------------------
// Assertion helpers — the contract's own vocabulary
// ---------------------------------------------------------------------------------------------

/// WI-1/M-1: the success body is the F2 envelope (`schemaVersion`, `idFormat`, `payload`).
fn expect_import_200(r: &Resp, what: &str) -> Value {
    assert_eq!(
        r.status, 200,
        "WI-1: {what} must be served by `POST /wikis/:id/import` (row 46); got {} — an \
         unregistered path answers an empty 404, which is this route's red state; body {:?}",
        r.status, r.body
    );
    let v = r.json();
    assert_eq!(
        v["schemaVersion"],
        json!(SCHEMA_VERSION),
        "WI-1/M-1: a write answers in the F2 header (`schemaVersion`); body: {v}"
    );
    assert_eq!(
        v["idFormat"],
        json!(ID_FORMAT),
        "WI-1/M-1: a write answers in the F2 header (`idFormat`); body: {v}"
    );
    let payload = v
        .get("payload")
        .unwrap_or_else(|| panic!("WI-1/M-1: the response nests its body at `payload`: {v}"));
    assert!(
        payload.get("error").is_none(),
        "WI-13: a `200` carries no `payload.error`; body: {v}"
    );
    for member in IMPORT_PAYLOAD_MEMBERS {
        assert!(
            payload.get(member).is_some(),
            "§4.2/M-1: the success `payload` carries `{member}`; body: {v}"
        );
    }
    let allowed: BTreeSet<&str> = IMPORT_PAYLOAD_MEMBERS
        .iter()
        .copied()
        .chain(std::iter::once("failed"))
        .collect();
    for key in payload.as_object().expect("payload object").keys() {
        assert!(
            allowed.contains(key.as_str()),
            "§4.2/M-1: the success `payload`'s members are the eleven report members (plus \
             `failed`, WI-11); `{key}` is not one of them; body: {v}"
        );
    }
    payload.clone()
}

/// WI-1/M-1/WI-13: an **artifact** refusal nests at `payload.error` inside the envelope.
fn nested_refusal(r: &Resp, status: u16) -> (String, String) {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    assert_eq!(
        v["schemaVersion"],
        json!(SCHEMA_VERSION),
        "M-1: a §11 refusal is the write families' envelope; body: {v}"
    );
    let error = v
        .pointer("/payload/error")
        .unwrap_or_else(|| panic!("M-1: a §11 refusal nests at `payload.error`; body: {v}"));
    let code = error
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("payload.error.code; body: {v}"))
        .to_string();
    let message = error
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("payload.error.message; body: {v}"))
        .to_string();
    (code, message)
}

/// WI-1/L-2: the frame's own decode failure and the transport codes are **bare**
/// (`{code, message}`, no envelope, no `payload`).
fn transport_refusal(r: &Resp, status: u16) -> (String, String) {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    assert!(
        v.get("payload").is_none(),
        "WI-1/L-2: `{}` is a transport-level code, never nested at `payload.error`; body: {}",
        status,
        r.body
    );
    let code = v
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("a top-level `code`; body: {}", r.body))
        .to_string();
    let message = v
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("a top-level `message`; body: {}", r.body))
        .to_string();
    (code, message)
}

fn assert_mentions(haystack: &str, needle: &str, what: &str) {
    assert!(
        haystack.to_lowercase().contains(&needle.to_lowercase()),
        "{what}: the message must name {needle:?}; got {haystack:?}"
    );
}

fn state_report_entries(payload: &Value) -> &Vec<Value> {
    payload["state_report"]
        .as_array()
        .unwrap_or_else(|| panic!("§4.2: `state_report` is an array; got {payload}"))
}

fn report_row_for_document<'a>(payload: &'a Value, document_id: &str) -> Option<&'a Value> {
    state_report_entries(payload)
        .iter()
        .find(|row| row["document_id"] == json!(document_id))
}

fn report_rows_not_bound(payload: &Value) -> Vec<&Value> {
    state_report_entries(payload)
        .iter()
        .filter(|row| row["attestation"] == json!("not-bound"))
        .collect()
}

fn edge_state(value: &Value) -> Option<String> {
    value["state"].as_str().map(|s| s.to_string())
}

fn is_state(value: Option<String>, expected: &str) -> bool {
    value
        .map(|s| s.eq_ignore_ascii_case(expected))
        .unwrap_or(false)
}

/// §10.1's **content projection** — the comparator the round-trip/verification story names.
fn content_projection(body: &Value) -> Value {
    let documents: Vec<Value> = items(body)
        .iter()
        .filter(|i| i["kind"] == json!("document"))
        .map(|i| {
            let d = &i["document"];
            let edges: Vec<Value> = d["graph"]["edges"]
                .as_array()
                .expect("a document graph carries edges")
                .iter()
                .map(|e| {
                    json!({
                        "source": e["source"],
                        "target": e["target"],
                        "kind": e["kind"],
                        "cross_wiki": e["cross_wiki"],
                        "relation_type": e["relation_type"],
                    })
                })
                .collect();
            json!({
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
            })
        })
        .collect();
    let facts: Vec<Value> = items(body)
        .iter()
        .filter(|i| i["kind"] == json!("fact"))
        .map(|i| {
            let f = &i["fact"];
            let citations: Vec<Value> = f["citations"]
                .as_array()
                .expect("a fact carries citations")
                .iter()
                .map(|c| {
                    json!({
                        "document_id": c["document_id"],
                        "node_id": c["node_id"],
                        "wiki_id": c["wiki_id"],
                        "cross_wiki": c["cross_wiki"],
                    })
                })
                .collect();
            json!({
                "wiki_id": f["wiki_id"],
                "fact_key": f["fact_key"],
                "value": f["value"],
                "document_id": f["document_id"],
                "node_id": f["node_id"],
                "updated_at": f["updated_at"],
                "authorship": f["authorship"],
                "citations": citations,
            })
        })
        .collect();
    json!({
        "wiki_id": body["wiki_id"],
        "wiki": body["wiki"],
        "counts": {
            "documents": count_kind(body, "document"),
            "facts": count_kind(body, "fact"),
        },
        "documents": documents,
        "facts": facts,
    })
}

/// The same walk, but carrying the **leaf key** of each difference so a caller can assert the
/// volatile set by name.
fn differing_member_names(a: &Value, b: &Value, key: &str, out: &mut BTreeSet<String>) {
    match (a, b) {
        (Value::Object(left), Value::Object(right)) => {
            let keys: BTreeSet<&String> = left.keys().chain(right.keys()).collect();
            for k in keys {
                match (left.get(k), right.get(k)) {
                    (Some(l), Some(r)) => differing_member_names(l, r, k, out),
                    _ => {
                        out.insert(k.clone());
                    }
                }
            }
        }
        (Value::Array(left), Value::Array(right)) => {
            if left.len() != right.len() {
                out.insert(format!("{key}[len]"));
            }
            for (l, r) in left.iter().zip(right.iter()) {
                differing_member_names(l, r, key, out);
            }
        }
        (l, r) if l == r => {}
        _ => {
            out.insert(key.to_string());
        }
    }
}

/// One document's `fact` item in the incomplete view, by its fact key (SH-4's fact arm).
fn incomplete_fact<'a>(view: &'a Value, key: &str) -> Option<&'a Value> {
    view["items"].as_array()?.iter().find(|item| {
        item["subject"]["subjectKind"] == json!("fact") && item["subject"]["factKey"] == json!(key)
    })
}

// ---------------------------------------------------------------------------------------------
// WI-1 — THE ROUTE, ITS POSITION AND ITS FRAME
// ---------------------------------------------------------------------------------------------

/// **WI-1 / T-WI-1.** `POST /wikis/:id/import` is **one** row, appended **after** row 45 as row
/// **46**, over one new distinct path, with one live registration; it is POST-only (not an
/// eighth two-verb path), and a wrong verb answers **405**.
#[tokio::test]
async fn wi1_route_row_46_is_appended_after_the_export_and_is_post_only() {
    let table = route_bijection();
    assert_eq!(
        table.len(),
        IN_FORCE_ROWS,
        "WI-1/§5.1: the table carries 46 rows (`45 + 1`); the export unit's base is 45"
    );

    // Rows 1–44 keep their positions and bytes; row 45 keeps its path (its handler name is the
    // Implementer's, so only the bijection is asserted on it).
    for (i, expected) in PRE_UNIT_ROWS
        .iter()
        .take(PRE_UNIT_ROW_COUNT - 1)
        .enumerate()
    {
        assert_eq!(
            &table[i],
            expected,
            "WI-1: rows 1–44 keep their positions and bytes — row {} moved",
            i + 1
        );
    }
    assert_eq!(
        table[44].0, PRE_UNIT_ROWS[44].0,
        "WI-1/§5.1: row 45 is still the export's path"
    );
    assert!(
        !table[44].1.is_empty(),
        "WI-1: row 45 keeps its own handler"
    );

    let (verb_path, handler) = table[IMPORT_ROW_INDEX];
    assert_eq!(
        verb_path, IMPORT_ROW,
        "WI-1/§5.1: row 46 is `{IMPORT_ROW}` — appended after the export's row 45"
    );
    assert!(
        !handler.is_empty(),
        "WI-1: row 46 carries its own handler name (the name is the Implementer's; its \
         existence and uniqueness are this cell's)"
    );

    // Bijection across all 46 rows: no duplicated path, no duplicated handler.
    let mut paths: Vec<&str> = table.iter().map(|(p, _)| *p).collect();
    let before = paths.len();
    paths.sort_unstable();
    paths.dedup();
    assert_eq!(
        paths.len(),
        before,
        "WI-1: the route table's `(verb, path)` keys are pairwise distinct"
    );
    let mut handlers: Vec<&str> = table.iter().map(|(_, h)| *h).collect();
    let before = handlers.len();
    handlers.sort_unstable();
    handlers.dedup();
    assert_eq!(
        handlers.len(),
        before,
        "WI-1: every row maps to its own handler — no row 46 aliases an existing handler"
    );

    // §5.1's identity: `46 rows = 39 paths + 7`; the import is POST-only and is NOT an eighth.
    assert_eq!(
        table.len() - DISTINCT_PATHS,
        TWO_VERB_PATHS.len(),
        "WI-1/§5.1: `46 rows = 39 distinct paths + 7` two-verb paths"
    );
    assert!(
        !TWO_VERB_PATHS.contains(&"/wikis/:id/import"),
        "WI-1/§5.1: the import is POST-only and must NOT be added to `TWO_VERB_PATHS`"
    );
    // §5.1's two derived figures: one new path, one new non-exempt AUTH row.
    assert_eq!(
        DISTINCT_PATHS,
        IN_FORCE_ROWS - TWO_VERB_PATHS.len(),
        "§5.1: `39 distinct paths = 46 rows − 7` two-verb paths"
    );
    assert_eq!(
        LIVE_REGISTRATIONS,
        DISTINCT_PATHS + 1,
        "§5.1: `40 registrations = 39 paths + 1` (the one legacy path registered twice); the \
         live `.route(` count is the Implementer's registration, not a table member"
    );
    assert_eq!(
        IN_FORCE_ROWS - 1,
        46,
        "§5.1: non-exempt AUTH rows are `rows − 1` (only `GET /engine/status` is exempt)"
    );

    // ENGINE_ENDPOINTS stays 11: no CRUD method is added for the import (WI-1's frame argument).
    assert_eq!(
        ENGINE_ENDPOINTS.len(),
        11,
        "WI-1/§5.4: `ENGINE_ENDPOINTS` stays 11 — the import is not a CRUD method"
    );
    assert!(
        !ENGINE_ENDPOINTS.iter().any(|(p, _)| *p == IMPORT_ROW),
        "WI-1/§5.4: the import carries no `ENGINE_ENDPOINTS` row"
    );

    // The wire half: the route exists and a wrong verb is 405.
    let api = Server::spawn().await;
    let r = api.get("/wikis/wiki-0/import").await;
    assert_eq!(
        r.status, 405,
        "WI-1/T-WI-1: `GET /wikis/:id/import` is the POST-only wrong-verb class (405); got {} \
         — body {:?}",
        r.status, r.body
    );
}

/// **WI-1 (path authority) / T-WI-1/T-WI-3.** `:id` is authoritative: `payload.wiki_id` **and**
/// `payload.wiki.wiki_id` must both equal it, and a disagreement is `400 validation_error`
/// naming the three values.
#[tokio::test]
async fn wi1_the_path_is_authoritative_and_both_wiki_ids_must_agree() {
    let src = Server::spawn().await;
    let _burn = src.create_wiki("burn").await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "One").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    let artifact = src.export(&wiki).await;

    let dst = Server::spawn().await;

    // (a) `payload.wiki_id` disagrees with the path.
    let mut head_mismatch = artifact.clone();
    head_mismatch["wiki_id"] = json!("wiki-other");
    let r = dst.import("wiki-0", &head_mismatch, "user:alice").await;
    let (code, message) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "WI-1: a wiki-id disagreement is `400 validation_error`"
    );
    for needle in ["wiki-other", "wiki-0"] {
        assert_mentions(
            &message,
            needle,
            "WI-1/T-WI-3: the refusal names the three values (the path's and the body's)",
        );
    }

    // (b) `payload.wiki.wiki_id` disagrees with the path.
    let mut record_mismatch = artifact.clone();
    record_mismatch["wiki"]["wiki_id"] = json!("wiki-other");
    let r = dst.import("wiki-0", &record_mismatch, "user:alice").await;
    let (code, message) = nested_refusal(&r, 400);
    assert_eq!(code, "validation_error");
    assert_mentions(
        &message,
        "wiki-other",
        "WI-1/T-WI-3: the wiki record's own id",
    );

    // (c) a document whose `wiki_id` disagrees with the path is the same 400 (WI-12).
    let mut foreign_document = artifact.clone();
    document_item_mut(&mut foreign_document, &doc)["document"]["wiki_id"] = json!("wiki-other");
    let r = dst.import("wiki-0", &foreign_document, "user:alice").await;
    let (code, _) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "WI-12: a foreign document is the same 400 as a wiki-id disagreement"
    );

    // Nothing was written by any of the three refusals.
    assert_eq!(
        dst.wiki_status("wiki-0").await,
        404,
        "WI-4: a refused import creates no wiki"
    );
}

/// **WI-1 / M-1 / §4.2.** The success body is the F2 envelope with the report `payload`: the
/// eleven members, each with the shape the record names.
#[tokio::test]
async fn wi1_the_success_body_is_the_f2_envelope_with_the_report_members() {
    let src = Server::spawn().await;
    let _burn = src.create_wiki("burn").await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "Doc one").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    src.create_fact(
        &wiki,
        &doc,
        "n1",
        "license",
        "MIT",
        &[(&doc, "n1")],
        authorship(),
    )
    .await;
    let artifact = src.export(&wiki).await;
    let artifact_watermark = artifact["watermark"].clone();

    let dst = Server::spawn().await;
    let payload = expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "a well-formed artifact restores",
    );

    assert_eq!(
        payload["imported"]["wiki"]["wiki_id"],
        json!(wiki),
        "§4.2: `imported.wiki` is the artifact's `{{wiki_id, name}}`"
    );
    assert_eq!(
        payload["imported"]["wiki"]["name"],
        json!("Field notes"),
        "§4.2: `imported.wiki` carries the artifact's name"
    );
    assert_eq!(
        payload["imported"]["documents"],
        json!(count_kind(&artifact, "document")),
        "§4.2: `imported.documents` equals the verified `counts.documents`"
    );
    assert_eq!(
        payload["imported"]["facts"],
        json!(count_kind(&artifact, "fact")),
        "§4.2: `imported.facts` equals the verified `counts.facts`"
    );

    assert_eq!(
        payload["by"]["caller"],
        json!("user:alice"),
        "WI-15: the import's own caller is echoed in `payload.by`"
    );
    assert_eq!(
        payload["by"]["authorship"],
        authorship(),
        "WI-15/INV-WI-8: the import's own authorship is echoed"
    );

    assert_eq!(
        payload["skipped"]["items"],
        json!(0),
        "§4.2: nothing is skipped when every item kind is known"
    );
    assert_eq!(
        payload["skipped"]["kinds"],
        json!([]),
        "§4.2: `skipped.kinds` names only unknown kinds"
    );

    assert_eq!(
        payload["derived"]["revision"],
        json!(0),
        "WI-5: `derived.revision` is the revision every document landed at (0)"
    );
    assert!(
        payload["derived"]["edge_states"].as_u64().is_some(),
        "§4.2: `derived.edge_states` is the re-derived edge-state count; got {}",
        payload["derived"]
    );

    assert_eq!(
        payload["dropped"]["annotations"],
        json!(0),
        "§4.2/OW-15 (stage 3): `dropped.annotations` is the count of annotation rows the import \
         could not restore — 0 here, because the two `instance` items landed"
    );
    assert_eq!(
        payload["dropped"]["instances"],
        json!(0),
        "§4.2/OW-15 (stage 3): `dropped.instances` is the count of rows the import could not \
         restore — the retired `\"skipped-not-restored\"` string is gone and a clean restore is 0"
    );
    assert_eq!(
        payload["dropped"]["attestation_bindings"],
        json!(0),
        "WI-10: no binding was dropped when the artifact carries no attestation"
    );

    assert_eq!(
        payload["source"]["watermark"], artifact_watermark,
        "WI-5/§4.2: `source.watermark` echoes the artifact's watermark (provenance only)"
    );
    assert_eq!(
        payload["source"]["revision_max"],
        json!(1),
        "WI-5: `source.revision_max` is the largest `revision` in the artifact"
    );
    assert_eq!(
        payload["source"]["ontology"], artifact["ontology"],
        "WI-9/§4.2: the artifact's ontology summary is echoed, never applied"
    );

    assert!(
        payload["state_report"].is_array(),
        "§4.2: `state_report` is an array — empty when the publish gate would accept every row"
    );

    assert_eq!(
        payload["rows"],
        json!(1 + count_kind(&artifact, "document") + count_kind(&artifact, "fact")),
        "WI-14: `rows = 1 + documents + facts`"
    );
    let cursor = payload["cursor"].as_str().unwrap_or_else(|| {
        panic!("WI-14: `cursor` is the last row's seq, as a decimal string: {payload}")
    });
    assert!(
        cursor.chars().all(|c| c.is_ascii_digit()) && !cursor.is_empty(),
        "WI-14: the cursor is a decimal string; got {cursor:?}"
    );
    assert_eq!(
        payload["valid"],
        json!(true),
        "WI-13: the post-state pass's verdict is `valid: true`"
    );
    assert_eq!(
        payload["applied"],
        json!(true),
        "WI-13: `applied` is true when the graph landed"
    );
}

// ---------------------------------------------------------------------------------------------
// WI-2 — WHAT AN IMPORT IS
// ---------------------------------------------------------------------------------------------

/// **WI-2 / T-WI-25 / S-WI-11.** A **real single-page export body**, plus exactly `caller`,
/// `authorship` and `dryRun`, is postable as `payload` — and the paging members
/// (`limit`/`cursor`/`complete`/`retry`) are accepted and ignored.
#[tokio::test]
async fn wi2_the_export_body_is_postable_verbatim_and_paging_members_are_ignored() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "Doc one").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    src.create_fact(
        &wiki,
        &doc,
        "n1",
        "license",
        "MIT",
        &[(&doc, "n1")],
        authorship(),
    )
    .await;
    let artifact = src.export(&wiki).await;

    // The artifact is the export's own body: the head members the record pins, verbatim.
    for member in [
        "format",
        "format_version",
        "wiki_id",
        "wiki",
        "watermark",
        "counts",
        "items",
    ] {
        assert!(
            artifact.get(member).is_some(),
            "WI-2/S-WI-11: the request's payload is the export body — `{member}` is missing: {artifact}"
        );
    }
    assert_eq!(artifact["format"], json!(FORMAT));
    assert_eq!(artifact["format_version"], json!(FORMAT_VERSION));

    let dst = Server::spawn().await;
    let payload = expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "T-WI-25: the export route's own body, plus three members, is the import request",
    );
    assert_eq!(
        payload["imported"]["documents"],
        json!(count_kind(&artifact, "document")),
        "T-WI-25: the real export body restores whole"
    );

    // The paging members are accepted and IGNORED: a page claiming `complete: false` with a
    // stray cursor still imports the whole artifact when `counts` agrees.
    let mut paged = src.export(&wiki).await;
    assert!(
        paged.get("limit").is_some()
            && paged.get("complete").is_some()
            && paged.get("retry").is_some(),
        "the export body carries the paging members this cell must prove are ignored: {paged}"
    );
    paged["limit"] = json!(1);
    paged["cursor"] = json!("999999999:1");
    paged["complete"] = json!(false);
    paged["retry"] = json!(true);

    // A fresh store, because the first import already holds these ids.
    let dst2 = Server::spawn().await;
    let payload = expect_import_200(
        &dst2.import(&wiki, &paged, "user:alice").await,
        "WI-12/S-WI-6: a body carrying paging members is accepted and they are ignored",
    );
    assert_eq!(
        payload["imported"]["documents"],
        json!(count_kind(&paged, "document")),
        "WI-12/S-WI-6: `complete: false` does not truncate the artifact — `counts` governs"
    );
    assert_eq!(
        payload["imported"]["facts"],
        json!(count_kind(&paged, "fact")),
        "WI-12/S-WI-6: the fact items are imported whole regardless of the paging members"
    );
}

/// **WI-2 / T-WI-21.** An empty artifact is a legal wiki: `items: []` with zero counts restores
/// a wiki with no documents, `rows: 1`.
#[tokio::test]
async fn wi2_an_empty_artifact_restores_a_legal_empty_wiki() {
    let src = Server::spawn().await;
    let empty = src.create_wiki("Empty").await;
    let artifact = src.export(&empty).await;
    assert_eq!(
        artifact["items"],
        json!([]),
        "the fixture artifact is empty: {artifact}"
    );

    let dst = Server::spawn().await;
    let payload = expect_import_200(
        &dst.import(&empty, &artifact, "user:alice").await,
        "T-WI-21: an empty artifact restores an empty wiki",
    );
    assert_eq!(
        payload["imported"]["documents"],
        json!(0),
        "T-WI-21: an empty artifact imports zero documents"
    );
    assert_eq!(
        payload["imported"]["facts"],
        json!(0),
        "T-WI-21: an empty artifact imports zero facts"
    );
    assert_eq!(
        payload["rows"],
        json!(1),
        "WI-14: the wiki's own `create_wiki` row alone (`rows = 1 + 0 + 0`)"
    );
    assert_eq!(
        dst.wiki_status(&empty).await,
        200,
        "T-WI-21/the export's empty-wiki rule: the restored wiki exists with no documents"
    );
    assert_eq!(
        dst.wiki_result(&empty).await["name"],
        json!("Empty"),
        "WI-2: the wiki record is created by the import, from `payload.wiki`"
    );
}

// ---------------------------------------------------------------------------------------------
// WI-3 — IDENTITY, THE COUNTER, THE SUFFIX BOUND
// ---------------------------------------------------------------------------------------------

/// **WI-3 / INV-WI-2 / M-3 / T-WI-4.** The artifact's ids land unchanged; the target wiki must
/// be absent and no id in the artifact may exist; a collision is `409 conflict` naming the id;
/// an imported `doc-0` is legal (the allocator's first id).
#[tokio::test]
async fn wi3_identity_is_preserved_and_a_collision_is_409_naming_the_id() {
    // Two documents and one fact. The store's scheme counter is shared with `createWiki`, so the
    // fixture records the ids it was given rather than assuming a starting value.
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Source wiki").await;
    let first = src.create_document(&wiki, "First").await;
    src.set_graph(&first, graph(&first, &["n1"]), 0).await;
    let second = src.create_document(&wiki, "Second").await;
    src.create_fact(
        &wiki,
        &first,
        "n1",
        "license",
        "MIT",
        &[(&first, "n1")],
        authorship(),
    )
    .await;
    let artifact = src.export(&wiki).await;
    assert_eq!(
        document_ids(&artifact),
        vec![first.clone(), second.clone()],
        "invariant of the fixture: the artifact carries the ids the source allocated"
    );

    // (a) into a fresh store: ids unchanged.
    let dst = Server::spawn().await;
    expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "WI-3: identity is preserved",
    );
    let restored = dst.document_result(&first).await;
    assert_eq!(
        restored["document_id"],
        json!(first),
        "WI-3: the artifact's `document_id` is the restored document's, unchanged"
    );
    assert_eq!(
        restored["wiki_id"],
        json!(wiki),
        "WI-3: `wiki_id` is the artifact's"
    );
    assert_eq!(
        restored["graph"]["nodes"][0]["node_id"],
        json!("n1"),
        "WI-3: node ids are the artifact's — no reference is rewritten"
    );
    assert_eq!(
        dst.fact_view(&wiki, "license").await["fact_key"],
        json!("license"),
        "WI-3/WI-7: `(wiki_id, fact_key)` is the artifact's own pair"
    );

    // (b) the same artifact twice: the wiki already exists ⇒ 409 naming the collision.
    let r = dst.import(&wiki, &artifact, "user:alice").await;
    let (code, message) = nested_refusal(&r, 409);
    assert_eq!(
        code, "conflict",
        "WI-2/INV-WI-9: a second import of the same artifact is `409 conflict`"
    );
    let mut named = false;
    for id in
        std::iter::once(wiki.as_str()).chain(document_ids(&artifact).iter().map(String::as_str))
    {
        if message.to_lowercase().contains(&id.to_lowercase()) {
            named = true;
        }
    }
    assert!(
        named,
        "WI-2(ii)/M-3: the 409 names the colliding id; got {message:?}"
    );
    assert_eq!(
        dst.fact_view(&wiki, "license").await["value"],
        json!("MIT"),
        "INV-WI-1: the refused second import wrote nothing (the first restore is intact)"
    );

    // (c) `Doc.doc_id` is globally unique: a document minted by a *sibling* wiki collides.
    let warm = Server::spawn().await;
    let sibling = warm.create_wiki("Sibling").await;
    let occupied = warm.create_document(&sibling, "Occupies a doc id").await;
    let mut renamed = artifact.clone();
    rewrite_wiki_id(&mut renamed, "wiki-77");
    assert!(
        document_ids(&renamed).contains(&occupied),
        "invariant of the fixture: the sibling's `{occupied}` is one of the artifact's ids"
    );
    let r = warm.import("wiki-77", &renamed, "user:alice").await;
    let (code, message) = nested_refusal(&r, 409);
    assert_eq!(
        code, "conflict",
        "WI-2(ii)/M-3: an id that exists in another wiki is a 409, not only a wiki collision"
    );
    assert_mentions(
        &message,
        &occupied,
        "M-3: the 409 names the document id that already exists",
    );
    assert_eq!(
        warm.wiki_status("wiki-77").await,
        404,
        "INV-WI-1: the collision wrote nothing — no wiki, and therefore no document"
    );

    // (d) `doc-0` is inside the bound (`0 ≤ N ≤ ID_SUFFIX_MAX`) and must land: the bound's lower
    //     end, which a `1 ≤ N` rule would wrongly refuse.
    let mut zero = src.export(&wiki).await;
    rewrite_document_id(&mut zero, &first, "doc-0");
    let dst_zero = Server::spawn().await;
    expect_import_200(
        &dst_zero.import(&wiki, &zero, "user:alice").await,
        "WI-3/H-1: an imported `doc-0` is legal",
    );
    assert_eq!(
        dst_zero.document_result("doc-0").await["document_id"],
        json!("doc-0"),
        "WI-3/H-1: `0` is inside the suffix bound (the allocator's first id when no wiki took 0)"
    );
}

/// **WI-3 / INV-WI-2 / B-2 / T-WI-23.** The counter write is a **monotone maximum**: a store
/// whose counter is already higher keeps it, and no later allocation can re-issue an imported
/// or a burned id.
#[tokio::test]
async fn wi3_the_counter_is_a_monotone_max_and_is_never_lowered() {
    // The target store issues and deletes three documents: their ids are burned and free, and
    // the counter stands above all three.
    let dst = Server::spawn().await;
    let bootstrap = dst.create_wiki("Bootstrap").await;
    let mut burned: Vec<String> = Vec::new();
    for i in 0..3 {
        let d = dst.create_document(&bootstrap, &format!("Burn {i}")).await;
        assert_eq!(dst.delete_document(&d).await.status, 200, "delete {d}");
        burned.push(d);
    }
    let burned_max = burned.iter().map(|d| suffix(d)).max().expect("burned ids");

    // An artifact carrying two ids that are free again after the deletes.
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Restored").await;
    let d0 = src.create_document(&wiki, "Zero").await;
    src.set_graph(&d0, graph(&d0, &["n1"]), 0).await;
    src.create_document(&wiki, "One").await;
    let mut artifact = src.export(&wiki).await;
    rewrite_wiki_id(&mut artifact, "wiki-77");
    let imported = document_ids(&artifact);
    assert_eq!(imported.len(), 2, "invariant of the fixture: two documents");

    expect_import_200(
        &dst.import("wiki-77", &artifact, "user:alice").await,
        "T-WI-23: the import lands over a store whose counter is already above 0",
    );
    for id in &imported {
        assert_eq!(
            dst.document_result(id).await["document_id"],
            json!(id),
            "T-WI-23: the imported ids land"
        );
    }

    // The next allocation is above every burned id and every imported id — never a re-issued
    // burned id. A counter assignment (`m.next = maxSuffix+1`, the B-2 bug) would land *inside*
    // the burned range here.
    let next = dst.create_document("wiki-77", "After").await;
    assert!(
        suffix(&next) > burned_max,
        "B-2/INV-WI-2: the counter write is `max(m.next, maxSuffix+1)` — it is never lowered, so \
         the next allocation ({next}) is above every burned id {burned:?}"
    );
    for id in burned.iter().chain(imported.iter()) {
        assert_ne!(
            &next, id,
            "B-2/INV-WI-2: no later allocation may re-issue an imported or a burned id ({id})"
        );
    }

    // And an import into a store whose counter is *below* the artifact's max raises it above
    // every imported id: the same fixture, with the artifact's documents renamed to doc-9/10.
    // **I1b/C1:** the artifact's wiki is `wiki-88`, and the allocator is ONE counter for both
    // halves of the scheme, so the maximum folds the wiki suffix too — the next document is
    // `doc-89` (not `doc-11`) and the next wiki is `wiki-90` (never a re-minted `wiki-88`).
    let dst2 = Server::spawn().await;
    let bootstrap2 = dst2.create_wiki("Bootstrap").await;
    for i in 0..3 {
        let d = dst2
            .create_document(&bootstrap2, &format!("Burn {i}"))
            .await;
        assert_eq!(dst2.delete_document(&d).await.status, 200);
    }
    let mut high = src.export(&wiki).await;
    rewrite_wiki_id(&mut high, "wiki-88");
    rewrite_document_id(&mut high, &imported[0], "doc-9");
    rewrite_document_id(&mut high, &imported[1], "doc-10");
    expect_import_200(
        &dst2.import("wiki-88", &high, "user:alice").await,
        "WI-3: the counter is raised to the artifact's maximum",
    );
    assert_eq!(
        dst2.document_result("doc-9").await["document_id"],
        json!("doc-9"),
        "WI-3: the artifact's ids are the restored ids"
    );
    assert_eq!(
        dst2.create_document("wiki-88", "After").await,
        "doc-89",
        "INV-WI-2/I1b-C1: the next allocation is above every imported suffix — the wiki's \
         88 is folded in, so max(3, 10, 88) + 1 = 89"
    );
    let next_wiki = dst2.create_wiki("After the import").await;
    assert_eq!(
        next_wiki, "wiki-90",
        "I1b/C1: the imported `wiki-88` cannot be re-minted — the counter moved past it"
    );
    assert_ne!(
        next_wiki, "wiki-88",
        "I1b/C1: a later `createWiki` must never mint the imported wiki id (a `Wiki.wiki_id` \
         unique violation would surface as a spurious 502)"
    );
}

/// **WI-3 / H-1.** A scheme suffix outside `0 ≤ N ≤ ID_SUFFIX_MAX` is `400 validation_error`
/// **naming the id** — not "treated as a non-scheme id".
#[tokio::test]
async fn wi3_an_id_suffix_outside_the_bound_is_400_naming_the_id() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "One").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    let mut artifact = src.export(&wiki).await;

    const TOO_LARGE: &str = "doc-9223372036854775807";
    assert!(
        (i64::MAX as u64) > ID_SUFFIX_MAX + 1,
        "the contract's bound is `2^63 − 3`: the written value is N+1 and the allocator's own \
         next increment must still fit the relate Int"
    );
    rewrite_document_id(&mut artifact, &doc, TOO_LARGE);

    let dst = Server::spawn().await;
    let r = dst.import(&wiki, &artifact, "user:alice").await;
    let (code, message) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "WI-3/H-1: a suffix outside the bound is a validation refusal, not a decode failure"
    );
    assert_mentions(
        &message,
        TOO_LARGE,
        "WI-3/H-1: the refusal names the offending id",
    );
    assert_eq!(
        dst.wiki_status(&wiki).await,
        404,
        "INV-WI-1: the refusal wrote nothing"
    );
    assert_eq!(
        dst.document_status(TOO_LARGE).await,
        404,
        "INV-WI-1: no document with the refused id exists"
    );

    // **I1b/M-2** — a 20-digit body is *not* a scheme id (the validator says so), and the
    // counter's own reader must agree: it must never be parsed and clamped into `m.next`
    // (which would overflow on the allocator's next increment). The id lands as an opaque
    // string and the counter is untouched, so the next allocation is the store's first.
    const TWENTY_DIGITS: &str = "doc-18446744073709551615";
    let mut opaque = src.export(&wiki).await;
    rewrite_document_id(&mut opaque, &doc, TWENTY_DIGITS);
    let dst_opaque = Server::spawn().await;
    expect_import_200(
        &dst_opaque.import(&wiki, &opaque, "user:alice").await,
        "I1b/M-2: a 20-digit body is not a scheme id and lands as an opaque id",
    );
    assert_eq!(
        dst_opaque.document_status(TWENTY_DIGITS).await,
        200,
        "I1b/M-2: the 20-digit id is stored verbatim"
    );
    let next = dst_opaque.create_document(&wiki, "After").await;
    assert!(
        suffix(&next) < 1_000,
        "I1b/M-2: the counter was never clamped from the 20-digit body; got {next}"
    );
    assert_ne!(
        next, TWENTY_DIGITS,
        "I1b/M-2: the opaque id is not re-issued"
    );
}

// ---------------------------------------------------------------------------------------------
// WI-4 — ONE TRANSACTION, WHOLE WIKI
// ---------------------------------------------------------------------------------------------

/// **WI-4 / INV-WI-1 / T-WI-14 / T-WI-19.** A **validation** refusal at the **last** record
/// leaves nothing: no wiki, no document, no fact, no `/changes` row, no counter move.
#[tokio::test]
async fn wi4_a_refused_import_writes_nothing_at_all() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let a = src.create_document(&wiki, "A").await;
    src.set_graph(&a, graph(&a, &["n1"]), 0).await;
    let b = src.create_document(&wiki, "B").await;
    src.set_graph(&b, graph(&b, &["n1"]), 0).await;
    src.create_fact(&wiki, &a, "n1", "one", "1", &[(&a, "n1")], authorship())
        .await;
    src.create_fact(&wiki, &b, "n1", "two", "2", &[(&b, "n1")], authorship())
        .await;
    let mut artifact = src.export(&wiki).await;

    // The refusal is a *validation* failure on the artifact's **last** record: the last fact's
    // citation set is empty (WI-7's minimum-citation invariant). It is not a commit seam.
    let last_key = items(&artifact)
        .iter()
        .rev()
        .find(|i| i["kind"] == json!("fact"))
        .and_then(|i| i["fact"]["fact_key"].as_str())
        .expect("the last fact item")
        .to_string();
    fact_item_mut(&mut artifact, &last_key)["fact"]["citations"] = json!([]);
    rewrite_wiki_id(&mut artifact, "wiki-77");

    let dst = Server::spawn().await;
    // A pre-existing write so the feed has a floor to compare against, and a burned id so the
    // counter's position is observable.
    let bootstrap = dst.create_wiki("Bootstrap").await;
    let burned = dst.create_document(&bootstrap, "Burn").await;
    assert_eq!(dst.delete_document(&burned).await.status, 200);
    let burned_suffix = suffix(&burned);
    let (head_before, rows_before) = dst.feed().await;

    let r = dst.import("wiki-77", &artifact, "user:alice").await;
    let (code, _) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "WI-7/WI-12: an empty citation set is a validation refusal"
    );

    assert_eq!(
        dst.wiki_status("wiki-77").await,
        404,
        "INV-WI-1: no wiki was created"
    );
    for doc in document_ids(&artifact) {
        assert_eq!(
            dst.document_status(&doc).await,
            404,
            "INV-WI-1: no document of the refused artifact exists (`{doc}`)"
        );
    }
    for key in items(&artifact)
        .iter()
        .filter(|i| i["kind"] == json!("fact"))
        .map(|i| {
            i["fact"]["fact_key"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        })
        .collect::<Vec<_>>()
    {
        assert_eq!(
            dst.fact_probe("wiki-77", &key).await.status,
            404,
            "INV-WI-1: no fact of the refused artifact exists (`{key}`)"
        );
    }

    let (head_after, rows_after) = dst.feed().await;
    assert_eq!(
        head_after, head_before,
        "INV-WI-1: a refused import moves no cursor and writes no `/changes` row"
    );
    assert_eq!(
        rows_after.len(),
        rows_before.len(),
        "INV-WI-1: the `/changes` length is unchanged by a refusal"
    );

    // The counter did not move: a raised counter would make this allocation jump to the
    // artifact's maximum suffix + 1.
    let after_refusal = dst.create_document(&bootstrap, "After").await;
    assert_eq!(
        suffix(&after_refusal),
        burned_suffix + 1,
        "INV-WI-1: a refused import performs no counter move (burned {burned} → {after_refusal})"
    );
    // Free the id again so the corrected retry can land the artifact whole.
    assert_eq!(dst.delete_document(&after_refusal).await.status, 200);

    // A retry with the record corrected is a clean first attempt (WI-4's retry rule).
    fact_item_mut(&mut artifact, &last_key)["fact"]["citations"] = json!([{
        "document_id": b,
        "node_id": "n1",
        "wiki_id": "wiki-77",
        "cross_wiki": false,
    }]);
    expect_import_200(
        &dst.import("wiki-77", &artifact, "user:alice").await,
        "WI-4: a retry after a failed import is a clean first attempt",
    );
    assert_eq!(
        dst.wiki_status("wiki-77").await,
        200,
        "WI-4: the corrected retry landed the wiki the refusal did not"
    );
}

// ---------------------------------------------------------------------------------------------
// WI-5 — REVISION IS HISTORY, NOT STATE
// ---------------------------------------------------------------------------------------------

/// **WI-5 / INV-WI-3 / T-WI-5.** A restored document sits at **revision 0**; the artifact's
/// revision is echoed once as `source.revision_max`; no `update_document` row is written for it.
#[tokio::test]
async fn wi5_revision_is_zero_and_the_source_revision_max_is_echoed() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "Edited").await;
    let rev1 = src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    let rev2 = src.set_graph(&doc, graph(&doc, &["n1", "n2"]), rev1).await;
    assert_eq!(
        rev2, 2,
        "invariant of the fixture: the source document's revision"
    );

    let artifact = src.export(&wiki).await;
    assert_eq!(
        artifact["items"][0]["document"]["revision"],
        json!(2),
        "invariant of the fixture: the artifact carries the source's revision"
    );

    let dst = Server::spawn().await;
    let payload = expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "WI-5: a document at revision 2 restores",
    );
    assert_eq!(
        payload["source"]["revision_max"],
        json!(2),
        "WI-5: `source.revision_max` is the artifact's largest `revision`"
    );
    assert_eq!(
        payload["derived"]["revision"],
        json!(0),
        "WI-5: `derived.revision` is 0 — the revision every document landed at"
    );

    let restored = dst.document_result(&doc).await;
    assert_eq!(
        restored["revision"],
        json!(0),
        "WI-5/INV-WI-3: a restored document is born at revision 0 with its graph"
    );
    assert_eq!(
        restored["graph"]["nodes"].as_array().map(Vec::len),
        Some(2),
        "WI-5/§1.3 item 2: the revision-0 document carries its full graph"
    );

    // The feed carries the import's rows only: one `create_document` for the document.
    let (_, rows) = dst.feed().await;
    let kinds: Vec<&str> = rows.iter().map(|(_, kind)| kind.as_str()).collect();
    assert!(
        !kinds.contains(&"update_document"),
        "WI-5: no `update_document` row is written for a restored document; feed: {rows:?}"
    );
    assert_eq!(
        kinds.iter().filter(|k| **k == "create_document").count(),
        1,
        "WI-5: exactly one `create_document` row for the one document; feed: {rows:?}"
    );
}

/// **WI-5 / §10.1 / P-WI-2.** `export → import (fresh store) → export` agrees on the **content
/// projection**, and differs **only** on the declared volatile members.
#[tokio::test]
async fn wi5_the_round_trip_content_projection_is_equal_and_only_volatile_members_differ() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let a = src
        .create_document_full(&wiki, "A", json!(["x", "y"]), json!("source-alice"))
        .await;
    let rev = src.set_graph(&a, graph(&a, &["n1", "n2"]), 0).await;
    assert_eq!(src.set_graph(&a, graph(&a, &["n1"]), rev).await, rev + 1);
    let b = src.create_document(&wiki, "B").await;
    src.set_graph(&b, graph(&b, &["n1"]), 0).await;
    src.create_fact(
        &wiki,
        &a,
        "n1",
        "license",
        "MIT",
        &[(&a, "n1"), (&b, "n1")],
        authorship(),
    )
    .await;
    let artifact = src.export(&wiki).await;

    let dst = Server::spawn().await;
    expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "WI-5: the round-trip fixture restores",
    );
    let reexport = dst.export(&wiki).await;

    let before = content_projection(&artifact);
    let after = content_projection(&reexport);
    assert_eq!(
        after, before,
        "§10.1/P-WI-2: the round-trip's content projection is equal — documents (with their \
         graphs in order), facts (with home, citations and `updated_at`), and `counts`"
    );

    // §10.1's excluded set, asserted by leaf key: `watermark`, `revision`, edge `state` and the
    // `ontology` body. `last_seq` cannot appear at all (`FactView` has no such field).
    let mut differing = BTreeSet::new();
    differing_member_names(&artifact, &reexport, "<root>", &mut differing);
    let allowed: BTreeSet<String> = [
        "watermark",
        "revision",
        "state",
        "ontology",
        "last_seq",
        "attestation",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect();
    for key in &differing {
        assert!(
            allowed.contains(key),
            "§10.1: the round-trip differs only on the volatile set; `{key}` differs; \
             differences: {differing:?}"
        );
    }
    assert!(
        differing.contains("revision"),
        "§10.1: the artifact's revision is not restored, so `revision` is one of the expected \
         differences; differences: {differing:?}"
    );

    for body in [&artifact, &reexport] {
        for item in items(body).iter().filter(|i| i["kind"] == json!("fact")) {
            assert!(
                item["fact"].get("last_seq").is_none(),
                "WI-5/WX-4: `FactView` carries no `last_seq`, so no token can travel: {item}"
            );
        }
        for item in items(body)
            .iter()
            .filter(|i| i["kind"] == json!("document"))
        {
            for node in item["document"]["graph"]["nodes"]
                .as_array()
                .expect("nodes")
            {
                let text = node.to_string();
                assert!(
                    !text.contains("Ont_"),
                    "WI-9: no annotation row travels in the artifact: {node}"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// WI-6 — STATE IS AN INITIAL CONDITION; THE REPORT IS EPHEMERAL
// ---------------------------------------------------------------------------------------------

/// **WI-6 / D-WI-2 / T-WI-6 / T-WI-28.** `Draft`/`Published`/`Archived` land **as recorded** at
/// `revision: 0` with no transition; a `Published` document whose restored reference the publish
/// gate would refuse is **named in the ephemeral `state_report`**, and the durable trace is
/// `GET /wikis/:id/edges`.
#[tokio::test]
async fn wi6_state_lands_as_an_initial_condition_and_the_report_names_the_gate() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;

    let draft = src.create_document(&wiki, "Draft").await;

    let live = src.create_document(&wiki, "Published live").await;
    src.set_graph(&live, graph(&live, &["n1"]), 0).await;
    assert_eq!(src.publish(&live).await.status, 200);

    // A published document whose `link` has since broken: published while its target was live,
    // then re-pointed at a coordinate that does not exist. The source holds `Published` with a
    // stored `Broken` edge — exactly the state a restore must reproduce (§4.4.3).
    let target = src.create_document(&wiki, "Link target").await;
    src.set_graph(&target, graph(&target, &["n1"]), 0).await;
    let broken = src.create_document(&wiki, "Published broken").await;
    let published_graph = {
        let mut g = graph(&broken, &["n1"]);
        g["edges"]
            .as_array_mut()
            .expect("edges")
            .push(link_edge(&broken, "n1", &target, "n1"));
        g
    };
    src.set_graph(&broken, published_graph, 0).await;
    let published = src.publish(&broken).await;
    assert_eq!(
        published.status, 200,
        "fixture: a link to a live target's node is publishable; got {} — {}",
        published.status, published.body
    );
    let broken_graph = {
        let mut g = graph(&broken, &["n1"]);
        g["edges"]
            .as_array_mut()
            .expect("edges")
            .push(link_edge(&broken, "n1", "doc-404", "n1"));
        g
    };
    let published_revision = src.document_result(&broken).await["revision"]
        .as_u64()
        .expect("the published document's revision");
    let repointed = src
        .set_graph(&broken, broken_graph, published_revision)
        .await;
    assert_eq!(
        repointed,
        published_revision + 1,
        "fixture: the published document's link is re-pointed at an absent target"
    );
    assert_eq!(
        src.document_result(&broken).await["state"],
        json!("Published"),
        "invariant of the fixture: the document is still `Published` at the source"
    );

    let archived = src.create_document(&wiki, "Archived").await;
    assert_eq!(src.archive(&archived).await.status, 200);

    let artifact = src.export(&wiki).await;

    let dst = Server::spawn().await;
    let payload = expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "WI-6: the three states restore without a transition",
    );

    // 1. Read-after-import: each state is the artifact's, at revision 0.
    for (id, state) in [
        (&draft, "Draft"),
        (&live, "Published"),
        (&broken, "Published"),
        (&archived, "Archived"),
    ] {
        let restored = dst.document_result(id).await;
        assert_eq!(
            restored["state"],
            json!(state),
            "WI-6/D-WI-2: `{id}` lands `{state}` as an initial condition"
        );
        assert_eq!(
            restored["revision"],
            json!(0),
            "WI-6: no transition ran, so `revision` did not move"
        );
    }

    // 2. The ephemeral report: it names the published document whose stored reference the gate
    //    would refuse, and not the one whose references are live.
    let broken_row = report_row_for_document(&payload, &broken).unwrap_or_else(|| {
        panic!(
            "WI-6: `state_report` names the restored `Published` document {broken} whose \
             reference is not live; report: {}",
            payload["state_report"]
        )
    });
    assert_eq!(
        broken_row["state"],
        json!("Published"),
        "WI-6: the row reports the state the artifact recorded: {broken_row}"
    );
    assert!(
        broken_row["unresolved"].as_u64().unwrap_or(0) >= 1,
        "WI-6: the row carries the unresolved count (at least the broken `link`): {broken_row}"
    );
    assert!(
        report_row_for_document(&payload, &live).is_none(),
        "WI-6: a `Published` document with live references does not appear in `state_report`; \
         report: {}",
        payload["state_report"]
    );

    // 3. The durable trace: the edges route carries the stored `Broken` state (M-4).
    let rows = dst.edge_rows(&wiki).await;
    let broken_edge = rows
        .iter()
        .find(|row| row["source"][0] == json!(broken) && row["target"][0] == json!("doc-404"))
        .unwrap_or_else(|| {
            panic!("M-4/WI-11: the restored wiki's edges route carries the `link` edge; rows: {rows:?}")
        });
    assert!(
        is_state(edge_state(broken_edge), "Broken"),
        "WI-11/M-4: the absent target makes the store's own derivation `Broken`; got {broken_edge}"
    );

    // 4. The report is ephemeral (M-4): it is a member of that one response, not a stored
    //    record, and there is no `/consistency` route. The two candidate later readers are the
    //    incomplete view and the edges route; neither serves the import's report.
    let incomplete = dst.incomplete(&wiki).await;
    assert!(
        !incomplete.to_string().contains("state_report"),
        "M-4: `state_report` is not readable from any later route (there is no `/consistency` \
         route); the incomplete view is not the import's report: {incomplete}"
    );
    assert!(
        !Value::Array(rows.clone())
            .to_string()
            .contains("state_report"),
        "M-4: `GET /wikis/:id/edges` is the durable trace (its rows carry the stored `state`), \
         not the import's ephemeral report"
    );
}

/// **WI-6 / D-WI-2 / T-WI-7.** `ARCHIVED` is terminal after import (`publish` ⇒ `409
/// invalid_state`); a restored `Published` document accepts `unpublish` and then refuses
/// `publish` while its restored reference is broken (`422 unresolved_reference`).
#[tokio::test]
async fn wi6_archived_is_terminal_and_a_broken_published_reference_refuses_publish() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let archived = src.create_document(&wiki, "Archived").await;
    assert_eq!(src.archive(&archived).await.status, 200);

    let target = src.create_document(&wiki, "Link target").await;
    src.set_graph(&target, graph(&target, &["n1"]), 0).await;
    let broken = src.create_document(&wiki, "Published broken").await;
    let mut g = graph(&broken, &["n1"]);
    g["edges"]
        .as_array_mut()
        .expect("edges")
        .push(link_edge(&broken, "n1", &target, "n1"));
    src.set_graph(&broken, g, 0).await;
    let published = src.publish(&broken).await;
    assert_eq!(
        published.status, 200,
        "fixture: a link to a live target's node is publishable; got {} — {}",
        published.status, published.body
    );
    let mut broken_graph = graph(&broken, &["n1"]);
    broken_graph["edges"]
        .as_array_mut()
        .expect("edges")
        .push(link_edge(&broken, "n1", "doc-404", "n1"));
    let published_revision = src.document_result(&broken).await["revision"]
        .as_u64()
        .expect("the published document's revision");
    assert_eq!(
        src.set_graph(&broken, broken_graph, published_revision)
            .await,
        published_revision + 1,
        "fixture: the published document's link is re-pointed at an absent target"
    );
    let artifact = src.export(&wiki).await;

    let dst = Server::spawn().await;
    expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "WI-6: the fixture restores",
    );

    let r = dst.publish(&archived).await;
    let (code, _) = nested_refusal(&r, 409);
    assert_eq!(
        code, "invalid_state",
        "WI-6/T-WI-7: `ARCHIVED` is terminal after import — a later publish is 409 invalid_state"
    );

    assert_eq!(
        dst.unpublish(&broken).await.status,
        200,
        "WI-6: a restored `Published` document accepts `unpublish`"
    );
    let r = dst.publish(&broken).await;
    let (code, _) = nested_refusal(&r, 422);
    assert_eq!(
        code, "unresolved_reference",
        "WI-6: the restored reference is still broken, so a re-publish is 422 \
         unresolved_reference — the state is reported, not repaired"
    );
}

// ---------------------------------------------------------------------------------------------
// WI-7 — FACTS
// ---------------------------------------------------------------------------------------------

/// **WI-7 / INV-WI-4 / P-WI-4 / T-WI-8.** A fact lands under the artifact's own key with its
/// value, citation order, home and `updated_at`; a duplicate key, an empty citation set and a
/// home that is not in the artifact are each a `400 validation_error`.
#[tokio::test]
async fn wi7_facts_land_with_their_home_grounding_value_and_updated_at() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let home = src.create_document(&wiki, "Home").await;
    src.set_graph(&home, graph(&home, &["n1"]), 0).await;
    let cited = src.create_document(&wiki, "Cited").await;
    src.set_graph(&cited, graph(&cited, &["n1", "n2"]), 0).await;
    let fact_authorship = json!({ "source": "Agent", "authority": "Agent" });
    src.create_fact(
        &wiki,
        &home,
        "n1",
        "license",
        "MIT",
        &[(&cited, "n2"), (&cited, "n1"), (&home, "n1")],
        fact_authorship.clone(),
    )
    .await;
    let artifact = src.export(&wiki).await;

    let dst = Server::spawn().await;
    expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "WI-7: the fact restores",
    );
    let read = dst.fact_view(&wiki, "license").await;
    assert_eq!(
        read["value"],
        json!("MIT"),
        "WI-7: the value lands verbatim"
    );
    assert_eq!(
        read["document_id"],
        json!(home),
        "WI-7: the fact's home document is the artifact's"
    );
    assert_eq!(
        read["node_id"],
        json!("n1"),
        "WI-7: the fact's home node is the artifact's"
    );
    assert_eq!(
        read["authorship"], fact_authorship,
        "WI-7/INV-WI-8: the fact's `authorship` is the artifact's own value"
    );
    let artifact_updated_at = items(&artifact)
        .iter()
        .find(|i| i["kind"] == json!("fact"))
        .expect("the fact item")["fact"]["updated_at"]
        .clone();
    assert_eq!(
        read["updated_at"], artifact_updated_at,
        "WI-7: `updated_at` is the artifact's stored value, not `now()`"
    );

    let order: Vec<(String, String)> = read["citations"]
        .as_array()
        .expect("citations")
        .iter()
        .map(|c| {
            (
                c["document_id"].as_str().unwrap_or_default().to_string(),
                c["node_id"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect();
    assert_eq!(
        order,
        vec![
            (cited.clone(), "n2".to_string()),
            (cited.clone(), "n1".to_string()),
            (home.clone(), "n1".to_string()),
        ],
        "WI-7/P-WI-4: the citation list's order and membership are the artifact's"
    );

    // (a) a duplicate `(wiki, fact_key)` INSIDE the artifact is a 400 naming the key.
    let mut duplicate = src.export(&wiki).await;
    let first_fact = items(&duplicate)
        .iter()
        .find(|i| i["kind"] == json!("fact"))
        .cloned()
        .expect("a fact item");
    items_mut(&mut duplicate).push(first_fact);
    set_counts(&mut duplicate);
    let fresh = Server::spawn().await;
    let r = fresh.import(&wiki, &duplicate, "user:alice").await;
    let (code, message) = nested_refusal(&r, 400);
    assert_eq!(code, "validation_error");
    assert_mentions(
        &message,
        "license",
        "WI-7: a duplicate `(wiki_id, fact_key)` is a 400 naming the key",
    );

    // (b) an empty citation set is a 400 (the minimum-citation invariant).
    let mut empty = src.export(&wiki).await;
    fact_item_mut(&mut empty, "license")["fact"]["citations"] = json!([]);
    let fresh = Server::spawn().await;
    let r = fresh.import(&wiki, &empty, "user:alice").await;
    let (code, _) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "WI-7/gnosis §4.3.2: `citations` must be non-empty"
    );

    // (c) a home that is not in the artifact is the same 400.
    let mut homeless = src.export(&wiki).await;
    fact_item_mut(&mut homeless, "license")["fact"]["document_id"] = json!("doc-404");
    let fresh = Server::spawn().await;
    let r = fresh.import(&wiki, &homeless, "user:alice").await;
    let (code, _) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "WI-7: a fact whose home document is not in the artifact is a 400"
    );
}

// ---------------------------------------------------------------------------------------------
// WI-8 — CROSS-WIKI CITATIONS
// ---------------------------------------------------------------------------------------------

/// **WI-8 / D-WI-8 / M-5 / T-WI-9.** A citation that resolves **in the wiki it names** imports
/// and is never remapped; one that would only resolve into a wiki that is absent is `400`
/// naming the citation and the missing wiki; nothing is written.
#[tokio::test]
async fn wi8_a_cross_wiki_citation_requires_the_wiki_it_names() {
    // One source store, two wikis: the allocator makes A's document `doc-0`, B's `doc-1`.
    let src = Server::spawn().await;
    let wiki_a = src.create_wiki("A").await;
    let doc_a = src.create_document(&wiki_a, "A doc").await;
    src.set_graph(&doc_a, graph(&doc_a, &["n1"]), 0).await;
    let artifact_a = src.export(&wiki_a).await;

    let wiki_b = src.create_wiki("B").await;
    let home_b = src.create_document(&wiki_b, "B home").await;
    src.set_graph(&home_b, graph(&home_b, &["n1"]), 0).await;
    let cited_b = src.create_document(&wiki_b, "B cited").await;
    src.set_graph(&cited_b, graph(&cited_b, &["n1"]), 0).await;
    src.create_fact(
        &wiki_b,
        &home_b,
        "n1",
        "bridges",
        "yes",
        &[(&home_b, "n1"), (&cited_b, "n1")],
        authorship(),
    )
    .await;
    assert_ne!(
        doc_a, home_b,
        "the fixture's two wikis hold distinct doc ids"
    );

    // Hand-assembled (legal: §4.3 item 4): the fact also cites A's document, marked cross-wiki.
    let mut artifact_b = src.export(&wiki_b).await;
    let citations = fact_item_mut(&mut artifact_b, "bridges")["fact"]["citations"]
        .as_array_mut()
        .expect("citations");
    citations.push(json!({
        "document_id": doc_a,
        "node_id": "n1",
        "wiki_id": wiki_a,
        "cross_wiki": true,
    }));

    // (a) with the cited wiki already restored, the citation lands and is not rewritten.
    let dst = Server::spawn().await;
    expect_import_200(
        &dst.import(&wiki_a, &artifact_a, "user:alice").await,
        "WI-8: the cited wiki restores first",
    );
    expect_import_200(
        &dst.import(&wiki_b, &artifact_b, "user:alice").await,
        "WI-8: a `cross_wiki: true` citation restores when the wiki it names is present",
    );
    let read = dst.fact_view(&wiki_b, "bridges").await;
    let cross = read["citations"]
        .as_array()
        .expect("citations")
        .iter()
        .find(|c| c["document_id"] == json!(doc_a))
        .unwrap_or_else(|| panic!("WI-8: the cross-wiki citation survives the restore: {read}"));
    assert_eq!(
        cross["wiki_id"],
        json!(wiki_a),
        "WI-8: the citation names the wiki it was written with"
    );
    assert_eq!(
        cross["cross_wiki"],
        json!(true),
        "WI-8: the citation is never rewritten to the target's own wiki"
    );

    // (b) with the cited wiki absent, the import refuses and writes nothing.
    let dst2 = Server::spawn().await;
    let r = dst2.import(&wiki_b, &artifact_b, "user:alice").await;
    let (code, message) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "WI-8/D-WI-8: a citation that does not resolve in the wiki it names is a 400"
    );
    assert_mentions(&message, &doc_a, "WI-8: the refusal names the citation");
    assert_mentions(
        &message,
        &wiki_a,
        "WI-8: the refusal names the missing wiki, so the operator restores it first",
    );
    assert_eq!(
        dst2.wiki_status(&wiki_b).await,
        404,
        "INV-WI-1: nothing was written"
    );
}

/// **WI-8 / M-5 / T-WI-26.** A citation must resolve into the wiki it names: an intra-wiki
/// citation into a document of **another** wiki is `400` naming **both** wikis, and a
/// `cross_wiki: true` citation into **this** wiki is the same refusal.
#[tokio::test]
async fn wi8_a_wrong_wiki_citation_is_refused_naming_both_wikis() {
    let src = Server::spawn().await;
    let wiki_a = src.create_wiki("A").await;
    let doc_a = src.create_document(&wiki_a, "A doc").await;
    src.set_graph(&doc_a, graph(&doc_a, &["n1"]), 0).await;
    let artifact_a = src.export(&wiki_a).await;

    let wiki_b = src.create_wiki("B").await;
    let home_b = src.create_document(&wiki_b, "B home").await;
    src.set_graph(&home_b, graph(&home_b, &["n1"]), 0).await;
    src.create_fact(
        &wiki_b,
        &home_b,
        "n1",
        "claim",
        "v",
        &[(&home_b, "n1")],
        authorship(),
    )
    .await;
    let artifact_b = src.export(&wiki_b).await;

    // (a) intra-wiki: the citation names B while the cited document is stored in A.
    let mut wrong = artifact_b.clone();
    fact_item_mut(&mut wrong, "claim")["fact"]["citations"] = json!([{
        "document_id": doc_a,
        "node_id": "n1",
        "wiki_id": wiki_b,
        "cross_wiki": false,
    }]);
    let dst = Server::spawn().await;
    expect_import_200(
        &dst.import(&wiki_a, &artifact_a, "user:alice").await,
        "WI-8: the fixture's other wiki restores",
    );
    let r = dst.import(&wiki_b, &wrong, "user:alice").await;
    let (code, message) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "M-5/T-WI-26: an intra-wiki citation whose document lives in another wiki is a 400"
    );
    assert_mentions(
        &message,
        &wiki_a,
        "T-WI-26: the refusal names the wiki found",
    );
    assert_mentions(
        &message,
        &wiki_b,
        "T-WI-26: the refusal names the wiki named",
    );
    assert_mentions(&message, &doc_a, "T-WI-26: the refusal names the citation");
    assert_eq!(
        dst.wiki_status(&wiki_b).await,
        404,
        "INV-WI-1: the wrong-wiki citation wrote nothing"
    );

    // (b) the mirror: `cross_wiki: true` naming a document stored in THIS wiki.
    let mut mirror = artifact_b.clone();
    fact_item_mut(&mut mirror, "claim")["fact"]["citations"] = json!([{
        "document_id": home_b,
        "node_id": "n1",
        "wiki_id": wiki_b,
        "cross_wiki": true,
    }]);
    let dst2 = Server::spawn().await;
    let r = dst2.import(&wiki_b, &mirror, "user:alice").await;
    let (code, message) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "M-5: a `cross_wiki: true` citation into this wiki is the same refusal"
    );
    assert_mentions(
        &message,
        &wiki_b,
        "M-5: the refusal names both wikis (here, both equal)",
    );

    // (c) control: the same fact with both cells agreeing restores normally.
    let dst3 = Server::spawn().await;
    expect_import_200(
        &dst3.import(&wiki_b, &artifact_b, "user:alice").await,
        "M-5: the same fact with agreeing wiki cells restores",
    );
}

// ---------------------------------------------------------------------------------------------
// WI-9 — THE DECLARATIONS AND THE INSTANCE ITEMS ARE RESTORED (stage 3, 2026-12-24)
// ---------------------------------------------------------------------------------------------

/// **WI-9 (as superseded by OW-15, stage 3) / INV-WI-7 (as superseded) / T-WI-18 /
/// `ONTOLOGY-WIKI-SCOPED`.** Stage 2's export carries the wiki's ontology definitions **and**
/// its `instance` items (OW-14), so the artifact names `Claim`. The stage-3 import **restores
/// both**: the restored wiki's per-wiki body carries the block's declaration set and version,
/// the annotation row is in the per-wiki instance read, and `dropped.annotations`/
/// `dropped.instances` are the retired-from-strings **count of rows that could not be restored**
/// (`0`). The target's *own* wiki is untouched (the registry is per wiki, not store-global): its
/// per-wiki body is identical across the import, and only the store-level read's **copy**
/// counts gain the restored wiki's declaration. The custom constraint is **created** by the
/// restore — no longer vacuous, and satisfied because the source row was.
///
/// *(The pre-stage-3 cell asserted the gap — no instance rows, a byte-identical store-level
/// registry, a vacuously satisfied constraint. That assertion set is the dated record this
/// cell replaces; it is the one cell the stage-3 amendment had to change. **OW-S3b/M-6:** the
/// cell was renamed from `wi9_no_annotation_instance_rows_travel_and_a_custom_constraint_is_vacuous`,
/// which named the negation of what it now asserts.)*
#[tokio::test]
async fn wi9_the_annotations_and_the_declarations_travel_and_the_constraint_is_created() {
    // The source wiki is typed: a node type, a property, a constraint, and one instance.
    let src = Server::spawn().await;
    let _burn = src.create_wiki("burn").await;
    let wiki = src.create_wiki("Field notes").await;
    src.declare_node_type(&wiki, "Claim").await;
    src.declare_node_property(&wiki, "Claim", "email").await;
    src.declare_node_constraint(&wiki, "Claim", "email").await;
    let doc = src.create_document(&wiki, "Typed").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    src.assign_instance("Claim", &doc, "n1").await;
    assert_eq!(
        src.instance_page(&wiki, "Claim").await["total"],
        json!(1),
        "invariant of the fixture: the source wiki carries one annotation instance"
    );
    let artifact = src.export(&wiki).await;
    assert!(
        artifact.to_string().contains("Claim"),
        "OW-14/OW-15 (stage 2): the export carries this wiki's definitions and its instance \
         item; the block names `Claim` and `counts.instances` is one: {artifact}"
    );
    assert_eq!(
        artifact["counts"]["instances"],
        json!(1),
        "OW-14: the head's `counts.instances` counts the exported annotation: {artifact}"
    );
    assert!(
        artifact["items"]
            .as_array()
            .expect("items")
            .iter()
            .any(|item| item["kind"] == json!("instance")),
        "OW-15: the annotation travels as an `instance` item: {artifact}"
    );

    // The target store declares the SAME type (the shell's re-apply obligation, §10.2 step 8),
    // so the query this cell runs is meaningful rather than a 404 or an empty registry.
    let dst = Server::spawn().await;
    let dst_wiki = dst.create_wiki("target").await;
    dst.declare_node_type(&dst_wiki, "Claim").await;
    dst.declare_node_property(&dst_wiki, "Claim", "email").await;
    dst.declare_node_constraint(&dst_wiki, "Claim", "email")
        .await;
    let before = dst.ontology().await;
    assert_eq!(
        before["counts"]["nodeTypes"],
        json!(1),
        "invariant of the fixture: the target registry has the type"
    );
    let target_wiki_before = dst
        .get(&format!("/wikis/{dst_wiki}/ontology"))
        .await
        .json_or_null();

    let payload = expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "WI-9: the wiki restores over a registry that already declares its type",
    );

    // 0. Stage 3 knows the `instance` kind: nothing is skipped and `dropped.*` is the
    //    **count of rows that could not be restored** — zero, because the row landed.
    assert_eq!(
        payload["skipped"]["kinds"],
        json!([]),
        "WI-12/OW-15 (stage 3): `instance` is a known kind, so nothing is skipped: {payload}"
    );
    assert_eq!(
        payload["skipped"]["items"],
        json!(0),
        "WI-12/OW-15 (stage 3): no item of a genuine stage-2 artifact is skipped: {payload}"
    );
    assert_eq!(
        payload["dropped"]["instances"],
        json!(0),
        "WI-9/OW-15: `dropped.instances` counts the rows the import could not restore; the \
         retired `\"skipped-not-restored\"` string is gone: {payload}"
    );
    assert_eq!(
        payload["dropped"]["annotations"],
        json!(0),
        "WI-9/OW-15: `dropped.annotations` tracks `dropped.instances` (annotations travel as \
         `instance` items): {payload}"
    );

    // 1. The restored wiki carries the annotation row, at the artifact's own identity.
    let page = dst.instance_page(&wiki, "Claim").await;
    assert_eq!(
        page["total"],
        json!(1),
        "WI-9/OW-15 (stage 3): the restore wrote the `:Ont_*` annotation row, so the restored \
         wiki's per-type instance page holds it: {page}"
    );
    assert_eq!(
        page["items"][0]["identity"],
        json!({ "documentId": doc, "nodeId": "n1" }),
        "OW-14/OW-15: the row annotates the artifact's own identity: {page}"
    );

    // 2. The target's OWN wiki is untouched (the registry is per wiki) and only the
    //    store-level read's **copy** counts gain the restored wiki's declarations.
    assert_eq!(
        dst.get(&format!("/wikis/{dst_wiki}/ontology"))
            .await
            .json_or_null(),
        target_wiki_before,
        "INV-WI-7 (as superseded, stage 3): the import touches no other wiki's registry"
    );
    let after = dst.ontology().await;
    for (member, restored) in [
        ("nodeTypes", 1),
        ("relationshipTypes", 0),
        ("properties", 1),
        ("constraints", 1),
    ] {
        assert_eq!(
            after["counts"][member].as_u64().unwrap_or(0),
            before["counts"][member].as_u64().unwrap_or(0) + restored,
            "OW-13/C-6: the store-level `counts.{member}` counts declaration **copies**, so the \
             restore adds exactly the artifact wiki's own declarations; before {before}, after \
             {after}"
        );
    }

    // 3. The restored wiki's own body is the block's: the version, the three declarations and
    //    the created custom constraint. It is valid because the source row was.
    let restored_wiki = dst
        .get(&format!("/wikis/{wiki}/ontology"))
        .await
        .json_or_null();
    assert_eq!(
        restored_wiki["version"], artifact["ontology"]["version"],
        "OW-15: the restored wiki's version is the block's: {restored_wiki}"
    );
    assert_eq!(
        restored_wiki["counts"],
        json!({ "nodeTypes": 1, "relationshipTypes": 0, "properties": 1, "constraints": 1 }),
        "OW-15: the block's four custom counts reproduce — including the constraint the restore \
         actually created: {restored_wiki}"
    );
    assert_eq!(
        restored_wiki["valid"],
        json!(true),
        "WI-9/ontology-surface §5.1: the created constraint is satisfied by the restored row, so \
         the wiki is valid: {restored_wiki}"
    );
    assert_eq!(
        restored_wiki["errors"],
        json!([]),
        "OW-15: a self-consistent restore reports no §6.4 finding: {restored_wiki}"
    );
}

// ---------------------------------------------------------------------------------------------
// WI-10 / D-WI-RECONSTRUCT — THE APPROVAL IS RECONSTRUCTED
// ---------------------------------------------------------------------------------------------

/// **WI-10 / `D-WI-RECONSTRUCT` / INV-WI-6 / T-WI-10 (i)/(iii).** With **exactly one** cited
/// document binding this wiki and this fact key, the ten `attests_*` fields are restored
/// **verbatim**, and the fact's read carries the **same** `attestation` block; the predicate is
/// the artifact's alone.
#[tokio::test]
async fn wi10_the_approval_is_reconstructed_verbatim_when_the_artifact_is_self_consistent() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let home = src.create_document(&wiki, "Home").await;
    src.set_graph(&home, graph(&home, &["n1", "n2"]), 0).await;
    let cited = src.create_document(&wiki, "Cited").await;
    src.set_graph(&cited, graph(&cited, &["n1"]), 0).await;
    src.create_fact(
        &wiki,
        &home,
        "n2",
        "license",
        "MIT",
        &[(&cited, "n1")],
        authorship(),
    )
    .await;

    // The fiat approval through the landed batch: the **cited** node is removed first, so the
    // replaced coordinate is invalid at that op's point (the approval's own precondition).
    let trimmed = graph(&cited, &["other"]);
    let r = src
        .batch(vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": cited,
                    "body": { "base_revision": 1, "graph": trimmed, "title": null, "tags": null }
                }),
            ),
            op(
                "approveFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "factKey": "license",
                    "reason": "accepted by fiat",
                    "replaces": { "citation": { "documentId": cited, "nodeId": "n1" } }
                }),
            ),
        ])
        .await;
    assert_eq!(r.status, 200, "fixture approveFact: {}", r.body);
    let approved = &r.json()["payload"]["results"][1];
    let attestation_doc = approved["attestation"]["document_id"]
        .as_str()
        .expect("the attestation document's id")
        .to_string();

    let source_fact = src.fact_view(&wiki, "license").await;
    let source_block = source_fact["attestation"].clone();
    assert!(
        source_block.is_object(),
        "invariant of the fixture: the source's fact read carries an attestation block: {source_fact}"
    );
    let artifact = src.export(&wiki).await;

    // The artifact carries the binding on a real document (WX-5(ii)): the ten fields.
    let artifact_document = document_item(&artifact, &attestation_doc)["document"].clone();
    let artifact_binding: serde_json::Map<String, Value> = artifact_document
        .as_object()
        .expect("the attestation document object")
        .iter()
        .filter(|(k, v)| k.starts_with("attests_") && !v.is_null())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    assert!(
        artifact_binding.contains_key("attests_wiki")
            && artifact_binding.contains_key("attests_fact"),
        "WI-10: the artifact's attestation document carries `attests_wiki`/`attests_fact`: \
         {artifact_binding:?}"
    );

    let dst = Server::spawn().await;
    let payload = expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "WI-10: the self-consistent artifact restores its approval",
    );
    assert_eq!(
        payload["dropped"]["attestation_bindings"],
        json!(0),
        "WI-10: with |D| == 1 the binding is restored, so nothing is reported dropped"
    );

    // The stored document carries the binding verbatim.
    let stored = dst.document_result(&attestation_doc).await;
    for (field, expected) in &artifact_binding {
        assert_eq!(
            stored.get(field.as_str()),
            Some(expected),
            "WI-10: the `{field}` binding field is restored verbatim; stored: {stored}"
        );
    }

    // The fact's read serves the SAME attestation block.
    let restored_fact = dst.fact_view(&wiki, "license").await;
    assert_eq!(
        restored_fact["attestation"], source_block,
        "WI-10/INV-WI-6: the fact's read carries the same `attestation` block the source did"
    );

    // (iii) the predicate is the artifact's alone: a store that has never seen an `approveFact`
    //       restores identically — no live state, no event, no clock is consulted.
    let dst2 = Server::spawn().await;
    expect_import_200(
        &dst2.import(&wiki, &artifact, "user:alice").await,
        "WI-10(iii): the reconstruction consults the artifact only",
    );
    assert_eq!(
        dst2.fact_view(&wiki, "license").await["attestation"],
        source_block,
        "WI-10(iii): the same artifact restores the same block in a store with no approval history"
    );
}

/// **WI-10 / `D-WI-RECONSTRUCT` / T-WI-10 (ii).** With `|D| == 0` — the binding names another
/// wiki — **no binding is written**: the document lands ordinary, the fact's read has no block,
/// and the per-fact `state_report` says `attestation: "not-bound"`.
#[tokio::test]
async fn wi10_a_binding_with_no_resolving_citation_is_reported_not_bound() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let home = src.create_document(&wiki, "Home").await;
    src.set_graph(&home, graph(&home, &["n1", "n2"]), 0).await;
    let cited = src.create_document(&wiki, "Cited").await;
    src.set_graph(&cited, graph(&cited, &["n1"]), 0).await;
    src.create_fact(
        &wiki,
        &home,
        "n2",
        "license",
        "MIT",
        &[(&cited, "n1")],
        authorship(),
    )
    .await;
    let trimmed = graph(&cited, &["other"]);
    let r = src
        .batch(vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": cited,
                    "body": { "base_revision": 1, "graph": trimmed, "title": null, "tags": null }
                }),
            ),
            op(
                "approveFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "factKey": "license",
                    "reason": "accepted by fiat",
                    "replaces": { "citation": { "documentId": cited, "nodeId": "n1" } }
                }),
            ),
        ])
        .await;
    assert_eq!(r.status, 200, "fixture approveFact: {}", r.body);
    let attestation_doc = r.json()["payload"]["results"][1]["attestation"]["document_id"]
        .as_str()
        .expect("the attestation document")
        .to_string();

    // |D| == 0: the binding names a wiki that is not this one.
    let mut artifact = src.export(&wiki).await;
    document_item_mut(&mut artifact, &attestation_doc)["document"]["attests_wiki"] =
        json!("wiki-other");

    let dst = Server::spawn().await;
    let payload = expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "WI-10: the artifact still restores — the no-binding case is reported, not refused",
    );
    assert_eq!(
        payload["dropped"]["attestation_bindings"],
        json!(1),
        "WI-10: one fact's binding could not be reconstructed: {}",
        payload["dropped"]
    );
    let not_bound = report_rows_not_bound(&payload);
    assert_eq!(
        not_bound.len(),
        1,
        "WI-10/T-WI-10: the per-fact `state_report` names the fact with \
         `attestation: \"not-bound\"`; report: {}",
        payload["state_report"]
    );
    assert!(
        not_bound[0].to_string().contains("license"),
        "WI-10: the `not-bound` row names the fact key; row: {}",
        not_bound[0]
    );

    // The document landed as an ordinary document: no non-null `attests_*` binding.
    let stored = dst.document_result(&attestation_doc).await;
    for (key, value) in stored.as_object().expect("the stored document") {
        if key.starts_with("attests_") {
            assert!(
                value.is_null(),
                "WI-10: with no binding written, `{key}` is not set; stored: {stored}"
            );
        }
    }

    // The fact's read has no attestation block.
    let read = dst.fact_view(&wiki, "license").await;
    assert!(
        read.get("attestation").map(Value::is_null).unwrap_or(true),
        "WI-10: a no-binding restore reads without an `attestation` block: {read}"
    );
}

/// **WI-10 / D-WI-4 / T-WI-30.** The `should have` **fiat exclusion keeps working** after a
/// restore: a fact that measured **2** against `should have 3` on the source still measures 2,
/// because the restored binding subtracts the attestation document. The counter-example (no
/// binding) flips the measurement to 3 — H-5's no-binding consequence, in the same cell.
#[tokio::test]
async fn wi10_the_should_have_fiat_exclusion_survives_the_restore() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    src.declare_rule(&wiki, "grounded", 3).await;

    let home = src.create_document(&wiki, "Home").await;
    src.set_graph(&home, graph(&home, &["h", "n2"]), 0).await;
    let a = src.create_document(&wiki, "A").await;
    src.set_graph(&a, graph(&a, &["n1"]), 0).await;
    let b = src.create_document(&wiki, "B").await;
    src.set_graph(&b, graph(&b, &["n1"]), 0).await;
    let c = src.create_document(&wiki, "C").await;
    src.set_graph(&c, graph(&c, &["n1"]), 0).await;
    src.create_fact(
        &wiki,
        &home,
        "n2",
        "claim",
        "v",
        &[(&a, "n1"), (&b, "n1"), (&c, "n1")],
        authorship(),
    )
    .await;

    // Approve by fiat, replacing A's citation: A's node is removed first so that coordinate is
    // invalid at the approval's op; the citations become [attestation, B].
    let trimmed = graph(&a, &["other"]);
    let r = src
        .batch(vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": a,
                    "body": { "base_revision": 1, "graph": trimmed, "title": null, "tags": null }
                }),
            ),
            op(
                "approveFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "factKey": "claim",
                    "reason": "accepted by fiat",
                    "replaces": { "citation": { "documentId": a, "nodeId": "n1" } }
                }),
            ),
        ])
        .await;
    assert_eq!(r.status, 200, "fixture approveFact: {}", r.body);
    let attestation_doc = r.json()["payload"]["results"][1]["attestation"]["document_id"]
        .as_str()
        .expect("the attestation document")
        .to_string();

    // The source measures 2: two genuine citing documents after the fiat exclusion.
    let source_view = src.incomplete(&wiki).await;
    let source_item = incomplete_fact(&source_view, "claim").unwrap_or_else(|| {
        panic!("SH-20: the fact is a candidate of the fact-arm rule: {source_view}")
    });
    let measured = |item: &Value| -> u64 {
        item["violations"]
            .as_array()
            .expect("violations")
            .iter()
            .find(|v| v["ruleKey"] == json!("grounded"))
            .and_then(|v| v["measuredDocuments"].as_u64())
            .unwrap_or_else(|| panic!("the `grounded` violation is pending: {item}"))
    };
    assert_eq!(
        measured(source_item),
        2,
        "invariant of the fixture: the approved fact measures 2 against `should have 3` — its \
         third citation is the attestation document the fiat exclusion subtracts"
    );

    let artifact = src.export(&wiki).await;

    // (a) with the binding reconstructed, the restore keeps the exclusion.
    let dst = Server::spawn().await;
    expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "T-WI-30: the correctly-incomplete wiki restores",
    );
    // The rule is not in the artifact (N-WI-6): the shell re-applies it (recovery step 8).
    dst.declare_rule(&wiki, "grounded", 3).await;
    let view = dst.incomplete(&wiki).await;
    let item = incomplete_fact(&view, "claim")
        .unwrap_or_else(|| panic!("T-WI-30: the restored fact is a candidate: {view}"));
    assert_eq!(
        measured(item),
        2,
        "T-WI-30: with the binding restored, the `should have` fiat exclusion still subtracts \
         the attestation document — measured 2, exactly as the source did"
    );
    assert_eq!(
        dst.fact_view(&wiki, "claim").await["attestation"]["document_id"],
        json!(attestation_doc),
        "T-WI-30: the exclusion is computed from the restored binding, and the read carries it"
    );

    // (b) the counter-example: a no-binding restore flips the measurement to 3 (H-5).
    let mut unbound = artifact.clone();
    document_item_mut(&mut unbound, &attestation_doc)["document"]["attests_wiki"] =
        json!("wiki-other");
    let dst2 = Server::spawn().await;
    let payload = expect_import_200(
        &dst2.import(&wiki, &unbound, "user:alice").await,
        "T-WI-30/H-5: the no-binding artifact still restores",
    );
    assert_eq!(
        payload["dropped"]["attestation_bindings"],
        json!(1),
        "H-5: the no-binding case is reported"
    );
    dst2.declare_rule(&wiki, "grounded", 3).await;
    let view = dst2.incomplete(&wiki).await;
    match incomplete_fact(&view, "claim") {
        None => {
            // Satisfied: the fact is either absent from the pending set or carries no violation.
        }
        Some(item) => assert!(
            item["violations"]
                .as_array()
                .map(|v| v.is_empty())
                .unwrap_or(true),
            "H-5: without the binding the attestation document counts as independent grounding, \
             so the fact measures 3 and reads complete; item: {item}"
        ),
    }
}

// ---------------------------------------------------------------------------------------------
// WI-11 — DERIVED FIELDS ARE RE-DERIVED
// ---------------------------------------------------------------------------------------------

/// **WI-11 / H-3 / T-WI-24.** Edge states are derived **once, after the whole wiki is written**:
/// a forward reference (`doc-2` → `doc-10`, exported with `doc-10` first in string order) lands
/// `Resolved`; a forged `Resolved` over an absent target lands the store's own `Broken`.
#[tokio::test]
async fn wi11_edge_states_are_derived_once_over_the_completed_wiki() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let mut docs = Vec::new();
    for i in 0..11 {
        docs.push(src.create_document(&wiki, &format!("Doc {i}")).await);
    }
    // The early document links forward into the late one; *string* order puts the late one
    // first (the digits diverge on their second character). The fixture records the allocated
    // ids rather than assuming a starting value.
    let early = docs[2].clone();
    let late = docs[10].clone();
    assert!(
        late.as_str() < early.as_str(),
        "T-WI-24 invariant: `{late}` sorts before `{early}` as a string"
    );

    src.set_graph(&late, graph(&late, &["n1"]), 0).await;
    let mut forward = graph(&early, &["n1"]);
    forward["edges"]
        .as_array_mut()
        .expect("edges")
        .push(link_edge(&early, "n1", &late, "n1"));
    src.set_graph(&early, forward, 0).await;

    let artifact = src.export(&wiki).await;
    let order = document_ids(&artifact);
    let pos_late = order.iter().position(|d| d == &late).expect("the late id");
    let pos_early = order
        .iter()
        .position(|d| d == &early)
        .expect("the early id");
    assert!(
        pos_late < pos_early,
        "T-WI-24: the export's `document_id` string order puts `{late}` before `{early}`; \
         order: {order:?}"
    );

    let dst = Server::spawn().await;
    expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "T-WI-24: the forward-reference wiki restores",
    );
    let rows = dst.edge_rows(&wiki).await;
    let resolved = rows
        .iter()
        .find(|row| row["source"][0] == json!(early) && row["target"][0] == json!(late))
        .unwrap_or_else(|| {
            panic!("WI-11: the forward edge is in the restored wiki; rows: {rows:?}")
        });
    assert!(
        is_state(edge_state(resolved), "Resolved"),
        "T-WI-24/H-3: phase 2 derives the forward reference against the COMPLETED wiki, so it is \
         `Resolved` — a per-document pass would store `Broken`; got {resolved}"
    );

    // The other half: the artifact's own `state` is dropped. A forged `Resolved` over a target
    // that is not live must land the store's own derivation. The link names a coordinate that
    // never existed, so the artifact's edge is `Broken` before it is forged.
    let src2 = Server::spawn().await;
    let wiki2 = src2.create_wiki("Second").await;
    let owner = src2.create_document(&wiki2, "Owner").await;
    let mut g = graph(&owner, &["n1"]);
    g["edges"]
        .as_array_mut()
        .expect("edges")
        .push(link_edge(&owner, "n1", "doc-404", "n1"));
    src2.set_graph(&owner, g, 0).await;
    let mut forged = src2.export(&wiki2).await;
    let owner_edge = document_item_mut(&mut forged, &owner)["document"]["graph"]["edges"]
        .as_array_mut()
        .expect("edges")
        .iter_mut()
        .find(|e| e["target"][0] == json!("doc-404"))
        .expect("the link edge");
    owner_edge["state"] = json!("Resolved");

    let dst2 = Server::spawn().await;
    expect_import_200(
        &dst2.import(&wiki2, &forged, "user:alice").await,
        "WI-11: the forged-state artifact restores",
    );
    let rows = dst2.edge_rows(&wiki2).await;
    let edge = rows
        .iter()
        .find(|row| row["source"][0] == json!(owner) && row["target"][0] == json!("doc-404"))
        .unwrap_or_else(|| panic!("WI-11: the restored edge exists; rows: {rows:?}"));
    assert!(
        is_state(edge_state(edge), "Broken"),
        "WI-11/A-WI-7: the artifact's `state` is DROPPED and re-derived — a forged `Resolved` \
         over an absent target is stored `Broken`; got {edge}"
    );
}

// ---------------------------------------------------------------------------------------------
// WI-12 — THE ARTIFACT IS VALIDATED, NOT TRUSTED
// ---------------------------------------------------------------------------------------------

/// **WI-12 / G5 / T-WI-12.** The format pair, the `counts` cross-check (the truncated artifact),
/// the wiki name, duplicate document ids, the graph shape and the declaration log (M-3: an entry
/// above the block's `version`, refused naming its version and `op`) are checked before anything
/// is written; an **empty** graph is the legal create state, and the paging members are ignored.
#[tokio::test]
async fn wi12_the_artifact_is_validated_before_anything_is_written() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "One").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    let artifact = src.export(&wiki).await;

    let dst = Server::spawn().await;

    // (a) the format pair is pinned; no `unsupported_format_version` code is invented.
    for (format, version) in [("other/1", 1u64), (FORMAT, 2u64)] {
        let mut bad = artifact.clone();
        bad["format"] = json!(format);
        bad["format_version"] = json!(version);
        let r = dst.import(&wiki, &bad, "user:alice").await;
        let (code, message) = nested_refusal(&r, 400);
        assert_eq!(
            code, "validation_error",
            "WI-12: a format/version mismatch is `400 validation_error`, not a new code"
        );
        assert_mentions(&message, format, "WI-12: the refusal names the format pair");
    }

    // (b) a truncated artifact: `counts.documents` says 3, two items were assembled.
    let mut truncated = artifact.clone();
    truncated["counts"]["documents"] = json!(3);
    let r = dst.import(&wiki, &truncated, "user:alice").await;
    let (code, message) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "WI-12/S-WI-4: a `counts` mismatch is the truncated-artifact refusal"
    );
    assert_mentions(&message, "3", "WI-12: the refusal names the declared count");
    assert_mentions(
        &message,
        "1",
        "WI-12: the refusal names the assembled item count",
    );

    // (c) the wiki name is `createWiki`'s own rule: non-empty, at most 100 characters.
    let long_name = "n".repeat(101);
    for bad_name in ["", long_name.as_str()] {
        let mut named = artifact.clone();
        named["wiki"]["name"] = json!(bad_name);
        let r = dst.import(&wiki, &named, "user:alice").await;
        let (code, message) = nested_refusal(&r, 400);
        assert_eq!(
            code, "validation_error",
            "WI-2/L-4: an import may not create a wiki `POST /wikis` would refuse"
        );
        assert_mentions(&message, "name", "WI-2/L-4: the refusal names the field");
    }

    // (d) duplicate `document_id`s inside the artifact.
    let mut duplicated = artifact.clone();
    let item = items(&duplicated)[0].clone();
    items_mut(&mut duplicated).push(item);
    set_counts(&mut duplicated);
    let r = dst.import(&wiki, &duplicated, "user:alice").await;
    let (code, message) = nested_refusal(&r, 400);
    assert_eq!(code, "validation_error");
    assert_mentions(
        &message,
        &doc,
        "WI-12: a duplicate `document_id` is a 400 naming the id",
    );

    // (e) a non-empty graph must carry exactly one `doc-head` and one `doc-end`.
    let mut malformed = artifact.clone();
    let graph = &mut document_item_mut(&mut malformed, &doc)["document"]["graph"];
    graph["edges"].as_array_mut().expect("edges").push(edge(
        (&doc, "ROOT"),
        (&doc, "n1"),
        "DocHead",
    ));
    let r = dst.import(&wiki, &malformed, "user:alice").await;
    let (code, _) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "WI-12: two `doc-head` edges violate the store's shape rule"
    );

    // (f) the declaration log is validated at decode: an entry whose `version` sits above the
    //     block's own content token is a 400 naming the entry's version **and its `op`**
    //     (REVISION 5/M-3 — both log refusals name the pair, so a reader can find the row).
    let mut post_dated = artifact.clone();
    let block_version = post_dated["ontology"]["version"]
        .as_u64()
        .unwrap_or_else(|| {
            panic!(
                "OW-14: the export's block carries a numeric `version`: {}",
                post_dated["ontology"]
            )
        });
    let ahead = block_version + 1;
    post_dated["ontology"]["versions"]
        .as_array_mut()
        .expect("OW-14: the block carries a `versions` array")
        .push(json!({
            "version": ahead,
            "op": "add",
            "entity": "node",
            "name": "PostDated",
            "type": "PostDated",
            "at": "2026-01-01T00:00:00Z",
            "content_hash": "0123456789abcdef",
        }));
    let r = dst.import(&wiki, &post_dated, "user:alice").await;
    let (code, message) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "REVISION 5/M-3: the log is the wiki's declaration history, so an entry above the \
         block's `version` is a validation refusal"
    );
    assert_mentions(
        &message,
        &ahead.to_string(),
        "M-3: the refusal names the entry's version",
    );
    assert_mentions(
        &message,
        "add",
        "M-3: and the entry's `op`, as the third-op arm names `remove`",
    );

    // Nothing above wrote anything.
    assert_eq!(
        dst.wiki_status(&wiki).await,
        404,
        "INV-WI-1: none of the six refusals wrote a wiki"
    );
    assert_eq!(
        dst.document_status(&doc).await,
        404,
        "INV-WI-1: none of the six refusals wrote a document"
    );

    // (g) an empty graph is the legal create state, and the import lands it empty.
    let mut empty_graph = artifact.clone();
    document_item_mut(&mut empty_graph, &doc)["document"]["graph"] =
        json!({ "nodes": [], "edges": [] });
    expect_import_200(
        &dst.import(&wiki, &empty_graph, "user:alice").await,
        "WI-12: a document with an empty graph is the legal create state",
    );
    let restored = dst.document_result(&doc).await;
    assert_eq!(
        restored["graph"]["nodes"],
        json!([]),
        "WI-12: an empty graph lands empty"
    );
}

/// **WI-12 / S-WI-5 / T-WI-13.** The item stream is **open by `kind`** on the way in: an unknown
/// item is skipped and named in `skipped.kinds`, never a refusal.
#[tokio::test]
async fn wi12_an_unknown_item_kind_is_skipped_and_named() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "One").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    src.create_fact(
        &wiki,
        &doc,
        "n1",
        "license",
        "MIT",
        &[(&doc, "n1")],
        authorship(),
    )
    .await;
    let mut artifact = src.export(&wiki).await;
    // **Stage 3 (2026-12-24)** — `instance` is a *known* kind now, so this cell's unknown
    // family is a kind no stage of the contract has landed: a `setting` item (the additive
    // family OW-17 keeps out of the artifact). The rule under test is unchanged: an item the
    // import does not recognise is skipped and named, never a refusal.
    items_mut(&mut artifact).push(json!({
        "kind": "setting",
        "setting": { "key": "target", "settings": {} }
    }));
    // `counts` describes documents and facts only; an unknown kind is not one of them.
    set_counts(&mut artifact);

    let dst = Server::spawn().await;
    let payload = expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "WI-12/T-WI-13: an unknown item kind is skipped, never refused",
    );
    assert_eq!(
        payload["skipped"]["items"],
        json!(1),
        "WI-12: one unknown item is skipped: {}",
        payload["skipped"]
    );
    assert_eq!(
        payload["skipped"]["kinds"],
        json!(["setting"]),
        "WI-12: `skipped.kinds` names the unknown kind"
    );
    assert_eq!(
        payload["imported"]["documents"],
        json!(1),
        "WI-12: the known items still restore whole"
    );
    assert_eq!(
        payload["imported"]["facts"],
        json!(1),
        "WI-12: the known items still restore whole"
    );
    assert_eq!(
        dst.fact_view(&wiki, "license").await["value"],
        json!("MIT"),
        "WI-12: the import never refuses the page for an unknown kind"
    );
}

/// **WI-12 / M-9 / T-WI-27.** The caller's item order is not relied on: a fact listed **ahead**
/// of its home document, and a link ahead of its target document, restore identically to the
/// export's own order.
#[tokio::test]
async fn wi12_the_caller_item_order_is_not_relied_on() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let home = src.create_document(&wiki, "Home").await;
    src.set_graph(&home, graph(&home, &["n1"]), 0).await;
    let target = src.create_document(&wiki, "Target").await;
    src.set_graph(&target, graph(&target, &["t1"]), 0).await;
    let linker = src.create_document(&wiki, "Linker").await;
    let mut g = graph(&linker, &["l1"]);
    g["edges"]
        .as_array_mut()
        .expect("edges")
        .push(link_edge(&linker, "l1", &target, "t1"));
    src.set_graph(&linker, g, 0).await;
    src.create_fact(
        &wiki,
        &home,
        "n1",
        "license",
        "MIT",
        &[(&home, "n1")],
        authorship(),
    )
    .await;
    let artifact = src.export(&wiki).await;

    // Reorder: fact first, then the linker (before its target), then the target, then the home.
    let mut shuffled = artifact.clone();
    let pick = |artifact: &Value, kind: &str, id: &str| -> Value {
        items(artifact)
            .iter()
            .find(|i| {
                i["kind"] == json!(kind)
                    && if kind == "document" {
                        i["document"]["document_id"] == json!(id)
                    } else {
                        i["fact"]["fact_key"] == json!(id)
                    }
            })
            .cloned()
            .unwrap_or_else(|| panic!("artifact item {kind} {id}"))
    };
    let fact_item = pick(&artifact, "fact", "license");
    let linker_item = pick(&artifact, "document", &linker);
    let target_item = pick(&artifact, "document", &target);
    let home_item = pick(&artifact, "document", &home);
    *items_mut(&mut shuffled) = vec![fact_item, linker_item, target_item, home_item];

    let dst = Server::spawn().await;
    expect_import_200(
        &dst.import(&wiki, &shuffled, "user:alice").await,
        "WI-12/M-9: documents are written before facts whatever order the array is in",
    );
    assert_eq!(
        dst.fact_view(&wiki, "license").await["document_id"],
        json!(home),
        "T-WI-27: the fact listed ahead of its home document still lands with its home"
    );
    let reexport = dst.export(&wiki).await;
    assert_eq!(
        content_projection(&reexport),
        content_projection(&artifact),
        "T-WI-27: the reordered artifact restores the same wiki on the content projection"
    );
    let rows = dst.edge_rows(&wiki).await;
    let link = rows
        .iter()
        .find(|row| row["source"][0] == json!(linker) && row["target"][0] == json!(target))
        .unwrap_or_else(|| panic!("T-WI-27: the link edge exists; rows: {rows:?}"));
    assert!(
        is_state(edge_state(link), "Resolved"),
        "T-WI-27/WI-11: a link listed before its target still derives `Resolved`; got {link}"
    );
}

// ---------------------------------------------------------------------------------------------
// WI-13 — THE OUTCOME SET AND `dryRun`
// ---------------------------------------------------------------------------------------------

/// **WI-13 / M-1 / L-2 / WI-1's transport codes.** The outcome set is **four §11 rows + one
/// decode code + two transport codes**, the §11 rows nest at `payload.error`, the transport
/// codes are bare, and no new §11 code appears.
#[tokio::test]
async fn wi13_the_outcome_set_is_the_documented_four_plus_decode_plus_two_transport() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "One").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    let artifact = src.export(&wiki).await;
    let dst = Server::spawn().await;

    // The observed `(status, code)` set, gathered below and compared with the documented set.
    let mut observed: BTreeSet<(&str, &str)> = BTreeSet::new();
    observed.insert(("200", "<none>"));

    // 200 — the success outcome.
    expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "WI-13: the success outcome",
    );

    // 400 validation_error — a §11 row, nested at `payload.error`.
    let mut bad = src.export(&wiki).await;
    bad["counts"]["facts"] = json!(9);
    let (code, _) = nested_refusal(&dst.import(&wiki, &bad, "user:alice").await, 400);
    assert_eq!(code, "validation_error", "WI-13: one §11 row");
    observed.insert(("400", "validation_error"));

    // 409 conflict — a §11 row (the wiki already exists after the 200 above).
    let (code, _) = nested_refusal(&dst.import(&wiki, &artifact, "user:alice").await, 409);
    assert_eq!(code, "conflict", "WI-13: one §11 row");
    observed.insert(("409", "conflict"));

    // 400 invalid_envelope — the frame's own decode code, top-level and bare. A missing frame
    // header and a missing `caller` (WI-15) are both this refusal.
    let mut no_header = import_request(&artifact, "user:alice", authorship(), None);
    no_header
        .as_object_mut()
        .expect("object")
        .remove("schemaVersion");
    let (code, _) = transport_refusal(&dst.post("/wikis/wiki-1/import", &no_header).await, 400);
    assert_eq!(
        code, "invalid_envelope",
        "WI-1/L-2: the frame's own decode failure is a top-level `invalid_envelope`"
    );
    observed.insert(("400", "invalid_envelope"));
    let mut no_caller = import_request(&artifact, "user:alice", authorship(), None);
    payload_mut(&mut no_caller).remove("caller");
    let (code, _) = transport_refusal(&dst.post("/wikis/wiki-1/import", &no_caller).await, 400);
    assert_eq!(
        code, "invalid_envelope",
        "WI-15: a missing `caller` is the family's `invalid_envelope` posture"
    );

    // 401 unauthenticated — transport, top-level and bare.
    let (code, _) = transport_refusal(
        &dst.anon_post("/wikis/wiki-1/import", &no_header).await,
        401,
    );
    assert_eq!(
        code, "unauthenticated",
        "WI-15: the route requires the boot token; a token-less request is the closed 401"
    );
    observed.insert(("401", "unauthenticated"));

    // 502 engine_error — a §11 row, for an item that cannot be decoded into a `Document`. A
    // fresh store, so the wiki/id preconditions cannot fire first.
    let mut undecodable = artifact.clone();
    items_mut(&mut undecodable).push(json!({
        "kind": "document",
        "document": { "document_id": 7 }
    }));
    set_counts(&mut undecodable);
    let dst_502 = Server::spawn().await;
    let (code, _) = nested_refusal(
        &dst_502.import(&wiki, &undecodable, "user:alice").await,
        502,
    );
    assert_eq!(
        code, "engine_error",
        "WI-13: an undecodable item is the §11 `engine_error`, never a new code"
    );
    observed.insert(("502", "engine_error"));

    // The documented set is exactly these six, plus the two the wire cannot reach from a
    // healthy handler: 413 (`payload_too_large`, asserted by the size cell) and 503
    // (`persistence_unavailable`, the §11 mapping asserted below).
    let documented: BTreeSet<(&str, &str)> = [
        ("200", "<none>"),
        ("400", "validation_error"),
        ("400", "invalid_envelope"),
        ("401", "unauthenticated"),
        ("409", "conflict"),
        ("502", "engine_error"),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        observed, documented,
        "WI-13/L-2: the outcome set is four §11 rows + one decode code + two transport codes;          the import produced nothing outside it"
    );

    // 503 persistence_unavailable and the three §11 rows the set names are existing rows, and
    // the import adds no variant of its own.
    assert_eq!(
        server_status(&StoreError::PersistenceUnavailable),
        Some((503, "persistence_unavailable")),
        "WI-13: the import's fenced-handle outcome is the existing §11 row"
    );
    assert_eq!(
        server_status(&StoreError::EngineError),
        Some((502, "engine_error")),
        "WI-13: the import's undecodable-item outcome is the existing §11 row"
    );
    assert_eq!(
        server_status(&StoreError::ValidationError("artifact".into())),
        Some((400, "validation_error")),
        "WI-13: the artifact's shape failure is the existing §11 row"
    );
    assert_eq!(
        server_status(&StoreError::ConflictError),
        Some((409, "conflict")),
        "WI-13: the collision is the existing §11 row"
    );
    // WI-6's two deliberately absent codes: no transition runs and the route never gates on
    // READY, so neither is produceable by an import — the observed set above must not hold them.
    for absent in [
        "invalid_state",
        "unresolved_reference",
        "engine_unavailable",
    ] {
        assert!(
            !observed.iter().any(|(_, code)| *code == absent),
            "WI-6/FS-8: `{absent}` is deliberately absent from the import's outcome set"
        );
    }

    // 404 where applicable: a read for what a refusal did not write — and never the import
    // route, which creates the wiki it has never seen.
    assert_eq!(
        dst.wiki_status("wiki-absent").await,
        404,
        "WI-13: a `404` exists on the read surfaces (nothing was written)"
    );
    let mut fresh = src.export(&wiki).await;
    rewrite_wiki_id(&mut fresh, "wiki-9");
    rewrite_document_id(&mut fresh, &doc, "doc-90");
    expect_import_200(
        &dst.import("wiki-9", &fresh, "user:alice").await,
        "WI-2: the import route creates a wiki it has never seen — it never answers 404 for it",
    );
}

/// **WI-13 / D-WI-9 = A / T-WI-29.** The route carries its **own** bound: a body over 2 MiB is
/// accepted, a body over `IMPORT_BODY_MAX_BYTES` is the route's own `413 payload_too_large`
/// (JSON, bare, before parsing), and no other route's limit moved.
#[tokio::test]
async fn wi13_the_route_bound_is_above_two_mib_and_the_over_bound_body_is_413() {
    // (1) A **3 MiB** artifact — over the framework's 2 MiB default — is accepted (200). This is
    //     the cell that proves the route-scoped limit is really raised; it runs first so the red
    //     set never uploads 64 MiB to a path that does not exist.
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "Big").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    let mut artifact = src.export(&wiki).await;

    // The cheap probe first: a small body proves the route is registered, so a red run reports
    // the absent route instead of a connection error from a 3 MiB upload to a 404.
    let probe = Server::spawn().await;
    expect_import_200(
        &probe.import(&wiki, &artifact, "user:alice").await,
        "D-WI-9 = A: the route is registered before the size probes",
    );

    let big = "x".repeat(3 * 1024 * 1024);
    document_item_mut(&mut artifact, &doc)["document"]["graph"]["nodes"][0]["value"] = json!(big);
    let request =
        serde_json::to_string(&import_request(&artifact, "user:alice", authorship(), None))
            .expect("the request serialises");
    assert!(
        request.len() > 2 * 1024 * 1024,
        "invariant of the fixture: the request is over the framework's 2 MiB default ({} bytes)",
        request.len()
    );
    let dst = Server::spawn().await;
    let r = dst
        .post_raw(&format!("/wikis/{wiki}/import"), request)
        .await;
    expect_import_200(
        &r,
        "D-WI-9 = A: a body over 2 MiB is accepted on this route",
    );

    // (2) A body over the route's own bound is the classified transport refusal, before any
    //     parsing: the body is not JSON at all, so a `validation_error` here would be wrong.
    let dst2 = Server::spawn().await;
    let mut oversized = String::with_capacity(IMPORT_BODY_MAX_BYTES + 4096);
    oversized.push_str("{\"pad\":\"");
    let chunk = "a".repeat(1024);
    for _ in 0..(IMPORT_BODY_MAX_BYTES / 1024 + 1) {
        oversized.push_str(&chunk);
    }
    oversized.push_str("\"}");
    assert!(
        oversized.len() > IMPORT_BODY_MAX_BYTES,
        "invariant of the fixture: {} > {IMPORT_BODY_MAX_BYTES}",
        oversized.len()
    );
    let r = dst2
        .post_raw(&format!("/wikis/{wiki}/import"), oversized)
        .await;
    let (code, _) = transport_refusal(&r, 413);
    assert_eq!(
        code, "payload_too_large",
        "D-WI-9 = A: the route's own transport code, JSON and bare (not the framework's plain text)"
    );

    // (3) No other route's limit moved: a 3 MiB body on `POST /documents` is still the
    //     framework's **plain-text** 413, outside this contract's classified set.
    let mut plain = String::with_capacity(3 * 1024 * 1024 + 64);
    plain.push_str("{\"pad\":\"");
    for _ in 0..(3 * 1024 * 1024 / 1024) {
        plain.push_str(&chunk);
    }
    plain.push_str("\"}");
    let r = dst2.post_raw("/documents", plain).await;
    assert_eq!(
        r.status, 413,
        "T-WI-29: `POST /documents` keeps the framework's 2 MiB limit; got {} — body {:?}",
        r.status, r.body
    );
    assert!(
        serde_json::from_str::<Value>(&r.body)
            .ok()
            .and_then(|v| v.get("code").and_then(Value::as_str).map(str::to_string))
            .as_deref()
            != Some("payload_too_large"),
        "T-WI-29: the framework's 413 is plain text and carries no classified code; body {:?}",
        r.body
    );
    assert!(
        !r.content_type.contains("application/json"),
        "T-WI-29: the framework's 413 is not a JSON refusal; content-type was {:?}",
        r.content_type
    );
}

/// **WI-13 / S-WI-7 / T-WI-15.** `dryRun: true` runs the whole executor and rolls back: the same
/// report modulo `cursor: null`, nothing persists, and the real call that follows returns the
/// same body with a cursor.
#[tokio::test]
async fn wi13_dry_run_validates_writes_nothing_and_previews_the_real_body() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "One").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    src.create_fact(
        &wiki,
        &doc,
        "n1",
        "license",
        "MIT",
        &[(&doc, "n1")],
        authorship(),
    )
    .await;
    let artifact = src.export(&wiki).await;

    let dst = Server::spawn().await;
    let preview = expect_import_200(
        &dst.import_dry(&wiki, &artifact, "user:alice").await,
        "WI-13: a dry run is served",
    );
    assert!(
        preview["cursor"].is_null(),
        "WI-13: a preview carries `cursor: null` (there is no row); got {}",
        preview["cursor"]
    );
    assert_eq!(
        preview["valid"],
        json!(true),
        "WI-13: the preview runs the whole executor and the post-state pass"
    );
    assert_eq!(
        dst.wiki_status(&wiki).await,
        404,
        "WI-13: a dry run persists nothing — the wiki is 404 after it"
    );
    assert_eq!(
        dst.document_status(&doc).await,
        404,
        "WI-13: a dry run writes no document"
    );
    assert_eq!(
        dst.fact_probe(&wiki, "license").await.status,
        404,
        "WI-13: a dry run writes no fact"
    );

    let real = expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "WI-13: the real call after a preview",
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
    ] {
        assert_eq!(
            preview[member], real[member],
            "WI-13: a preview's `{member}` is the one the real call produces"
        );
    }
    assert!(
        real["cursor"].as_str().is_some(),
        "WI-13: the real call's cursor is the last row's seq; got {}",
        real["cursor"]
    );
}

// ---------------------------------------------------------------------------------------------
// WI-14 — THE ROWS AND THE CURSOR
// ---------------------------------------------------------------------------------------------

/// **WI-14 / M-2 / H-6.** One row per record, reusing the landed kinds: `rows = 1 + documents +
/// facts`, the response's `cursor` is the last row's `seq`, and the feed replays from the floor
/// (so the caller files the cursor and de-duplicates the replay).
#[tokio::test]
async fn wi14_the_rows_and_cursor_are_one_row_per_record() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let a = src.create_document(&wiki, "A").await;
    src.set_graph(&a, graph(&a, &["n1"]), 0).await;
    let b = src.create_document(&wiki, "B").await;
    src.set_graph(&b, graph(&b, &["n1"]), 0).await;
    src.create_fact(&wiki, &a, "n1", "one", "1", &[(&a, "n1")], authorship())
        .await;
    src.create_fact(&wiki, &b, "n1", "two", "2", &[(&b, "n1")], authorship())
        .await;
    let mut artifact = src.export(&wiki).await;
    rewrite_wiki_id(&mut artifact, "wiki-77");

    let dst = Server::spawn().await;
    // A pre-existing retained row, so the replay has a window before the import.
    dst.create_wiki("Bootstrap").await;
    let (head_before, rows_before) = dst.feed().await;
    assert_eq!(rows_before.len(), 1, "the bootstrap wrote exactly one row");

    let payload = expect_import_200(
        &dst.import("wiki-77", &artifact, "user:alice").await,
        "WI-14: the fixture restores",
    );
    let documents = count_kind(&artifact, "document");
    let facts = count_kind(&artifact, "fact");
    assert_eq!(
        payload["rows"],
        json!(1 + documents + facts),
        "WI-14/M-2: `rows = 1 + documents + facts` (the `create_wiki` row is written)"
    );

    let cursor: u64 = payload["cursor"]
        .as_str()
        .expect("the cursor is a decimal string")
        .parse()
        .expect("a decimal cursor");
    let (head, rows) = dst.feed().await;
    assert_eq!(
        head, cursor,
        "WI-14: the response's `cursor` is the last row's `seq` (the feed's head)"
    );
    assert!(head > head_before, "WI-14: the import wrote rows");

    // The import's rows are the ones after the pre-existing row, in write order: one
    // `create_wiki`, one `create_document` per document, one `create_fact` per fact.
    let imported_rows: Vec<&(u64, String)> =
        rows.iter().filter(|(seq, _)| *seq > head_before).collect();
    let expected_kinds: Vec<String> = std::iter::once("create_wiki".to_string())
        .chain(vec!["create_document".to_string(); documents as usize])
        .chain(vec!["create_fact".to_string(); facts as usize])
        .collect();
    let got_kinds: Vec<String> = imported_rows.iter().map(|(_, kind)| kind.clone()).collect();
    assert_eq!(
        got_kinds, expected_kinds,
        "WI-14: three landed kinds, no new `kind`, in the import's own write order (documents, \
         then facts)"
    );
    assert_eq!(
        imported_rows.last().map(|(seq, _)| *seq),
        Some(cursor),
        "WI-14: the cursor is the last import row's seq"
    );

    // The feed replays from the floor: the pre-existing row is in the window too.
    assert_eq!(
        rows.first().map(|(seq, _)| *seq),
        Some(rows_before[0].0),
        "WI-14/H-6: the feed replays the retained window from the floor — there is no delta \
         selector, so the cursor is filed and the replay de-duplicated"
    );
}

// ---------------------------------------------------------------------------------------------
// WI-15 — AUTHORIZATION, ATTRIBUTION
// ---------------------------------------------------------------------------------------------

/// **WI-15 / INV-WI-8 / T-WI-20.** `caller`/`authorship` are required, shape-checked and echoed
/// in `payload.by`; the artifact's own `author`/`authorship` are restored; **no stored row**
/// carries the importing caller.
#[tokio::test]
async fn wi15_the_caller_is_required_echoed_and_stored_in_no_row() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src
        .create_document_full(&wiki, "One", json!(["x"]), json!("source-alice"))
        .await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    let fact_authorship = json!({ "source": "Agent", "authority": "Agent" });
    src.create_fact(
        &wiki,
        &doc,
        "n1",
        "license",
        "MIT",
        &[(&doc, "n1")],
        fact_authorship.clone(),
    )
    .await;
    let artifact = src.export(&wiki).await;
    assert_eq!(
        items(&artifact)[0]["document"]["author"],
        json!("source-alice"),
        "invariant of the fixture: the artifact carries the source's author"
    );

    let dst = Server::spawn().await;
    let importer_authorship = json!({ "source": "Human", "authority": "HumanSenior" });
    let payload = expect_import_200(
        &dst.import_full(
            &wiki,
            &artifact,
            "user:bob",
            importer_authorship.clone(),
            None,
        )
        .await,
        "WI-15: the import takes the family's provenance shape",
    );
    assert_eq!(
        payload["by"]["caller"],
        json!("user:bob"),
        "WI-15/INV-WI-8: `caller` is echoed back for the shell's audit"
    );
    assert_eq!(
        payload["by"]["authorship"], importer_authorship,
        "WI-15: `authorship` is echoed"
    );

    // The artifact's attribution is what landed.
    assert_eq!(
        dst.document_result(&doc).await["author"],
        json!("source-alice"),
        "INV-WI-8: a document's `author` is the artifact's own value, not the importer's"
    );
    assert_eq!(
        dst.fact_view(&wiki, "license").await["authorship"],
        fact_authorship,
        "INV-WI-8: a fact's `authorship` is the artifact's own value"
    );

    // No stored row carries the importing caller: document, fact, wiki and `/changes` rows.
    for body in [
        dst.document_result(&doc).await,
        dst.fact_view(&wiki, "license").await,
        dst.wiki_result(&wiki).await,
    ] {
        assert!(
            !body.to_string().contains("user:bob"),
            "WI-15/INV-WI-8: the importer's identity is stored in no row; found `user:bob` in \
             {body}"
        );
    }
    let (_, rows) = dst.feed().await;
    assert!(
        !rows.iter().any(|(_, kind)| kind.contains("user:bob")),
        "WI-15: the `:Change` rows carry no caller field; rows: {rows:?}"
    );
    // The feed's frames are the place a caller would leak if the engine stored one.
    let resp = dst
        .client
        .get(format!("{}/changes?since=0", dst.base))
        .send()
        .await
        .expect("GET /changes");
    let text = resp.text().await.unwrap_or_default();
    assert!(
        !text.contains("user:bob"),
        "WI-15/SP-WI-3: the import's caller is written to no row, so the feed cannot name it; \
         feed: {text}"
    );

    // Missing/malformed provenance is the family's `400 invalid_envelope`.
    let mut no_caller = import_request(&artifact, "user:bob", importer_authorship.clone(), None);
    payload_mut(&mut no_caller).remove("caller");
    let (code, _) = transport_refusal(&dst.post("/wikis/wiki-1/import", &no_caller).await, 400);
    assert_eq!(
        code, "invalid_envelope",
        "WI-15: an import is not the one write that can be issued anonymously"
    );

    let mut bad_authorship =
        import_request(&artifact, "user:bob", json!({ "source": "Human" }), None);
    payload_mut(&mut bad_authorship).insert("authorship".to_string(), json!({ "source": "Human" }));
    let (code, _) = transport_refusal(
        &dst.post("/wikis/wiki-1/import", &bad_authorship).await,
        400,
    );
    assert_eq!(
        code, "invalid_envelope",
        "WI-15: a malformed `authorship` (no `authority`) is the same 400 invalid_envelope"
    );

    // Token-less is the closed transport 401, not a policy decision.
    let (code, _) = transport_refusal(
        &dst.anon_post("/wikis/wiki-1/import", &no_caller).await,
        401,
    );
    assert_eq!(
        code, "unauthenticated",
        "WI-15: the boot Bearer token is required; the engine decides no policy"
    );
}

// =============================================================================================
// I1b — the independent review's conditions (C1–C3, M-1/M-2/M-6/M-10, L-6/L-8)
//
// Every cell below is a **new** clause-derived case; no earlier cell is weakened. The fixtures
// are built through the landed routes only, exactly like the rest of this set.
// =============================================================================================

/// Give one artifact document a fiat binding for `(wiki, fact_key)` — the ten fields
/// `approveFact` writes on the attestation document, so the reconstruction predicate can see
/// them. (I1b/L-1: the record has **ten** `attests_*` fields, not eleven.)
fn bind_attestation(artifact: &mut Value, document_id: &str, wiki: &str, fact_key: &str) {
    let document = &mut document_item_mut(artifact, document_id)["document"];
    document["attests_wiki"] = json!(wiki);
    document["attests_fact"] = json!(fact_key);
    document["attests_caller"] = json!("user:alice");
    document["attests_authorship_source"] = json!("Human");
    document["attests_authorship_authority"] = json!("HumanSenior");
    document["attests_replaced_document"] = json!("doc-404");
    document["attests_replaced_node"] = json!("n1");
    document["attests_prior_source"] = json!("Agent");
    document["attests_prior_authority"] = json!("Agent");
    document["attests_reason"] = json!("accepted by fiat");
}

/// No stored `attests_*` field is set on this document (the "binding not written" half).
fn assert_no_binding(stored: &Value, what: &str) {
    for (key, value) in stored.as_object().expect("a stored document object") {
        if key.starts_with("attests_") {
            assert!(
                value.is_null(),
                "{what}: with no binding written `{key}` is not set; stored: {stored}"
            );
        }
    }
}

/// **WI-3 / INV-WI-2 / I1b-C1.** A **document-less** artifact still raises the counter: the
/// allocator is **one** counter for both halves of the scheme, so importing `wiki-0` (the
/// allocator's own first id, legal per T-WI-21) must make the next `createWiki` `wiki-1` — never
/// a re-minted `wiki-0`, which would be a `Wiki.wiki_id` unique violation (a spurious 502).
#[tokio::test]
async fn wi3_a_documentless_artifact_still_raises_the_wiki_half_of_the_counter() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Empty").await;
    assert_eq!(
        wiki, "wiki-0",
        "invariant of the fixture: the source store's first allocation is wiki-0"
    );
    let artifact = src.export(&wiki).await;
    assert_eq!(
        artifact["items"],
        json!([]),
        "invariant of the fixture: the artifact is document-less: {artifact}"
    );

    let dst = Server::spawn().await;
    expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "I1b/C1: a document-less artifact restores",
    );
    assert_eq!(
        dst.wiki_status(&wiki).await,
        200,
        "I1b/C1: the wiki record was created"
    );
    let after = dst.create_wiki("After the import").await;
    assert_eq!(
        after, "wiki-1",
        "I1b/C1: the document-less import moved the counter past `wiki-0`; got {after}"
    );
    assert_ne!(
        after, wiki,
        "I1b/C1: the next `createWiki` must never mint the imported wiki id"
    );
}

/// **WI-8 / M-5 / I1b-C2.** A citation's **named** wiki is compared with the **resolved
/// document's actual** wiki in both branches. A `wiki-C`-named citation onto a document stored in
/// `wiki-A` must be `400` naming the citation, the named wiki and the found one — never accepted
/// and silently re-labelled by the next export (`:Fact.citations` stores only the pair).
#[tokio::test]
async fn wi8_a_citation_named_wiki_must_be_the_resolved_documents_wiki() {
    let src = Server::spawn().await;
    let wiki_a = src.create_wiki("A").await;
    let doc_a = src.create_document(&wiki_a, "A doc").await;
    src.set_graph(&doc_a, graph(&doc_a, &["n1"]), 0).await;
    let artifact_a = src.export(&wiki_a).await;

    let wiki_b = src.create_wiki("B").await;
    let home_b = src.create_document(&wiki_b, "B home").await;
    src.set_graph(&home_b, graph(&home_b, &["n1"]), 0).await;
    src.create_fact(
        &wiki_b,
        &home_b,
        "n1",
        "claim",
        "v",
        &[(&home_b, "n1")],
        authorship(),
    )
    .await;
    let mut artifact_b = src.export(&wiki_b).await;
    // The named cell is a *third* wiki: the document resolves, but into `wiki_a`.
    fact_item_mut(&mut artifact_b, "claim")["fact"]["citations"] = json!([{
        "document_id": doc_a,
        "node_id": "n1",
        "wiki_id": "wiki-C",
        "cross_wiki": true,
    }]);

    let dst = Server::spawn().await;
    expect_import_200(
        &dst.import(&wiki_a, &artifact_a, "user:alice").await,
        "I1b/C2: the cited wiki restores first",
    );
    let r = dst.import(&wiki_b, &artifact_b, "user:alice").await;
    let (code, message) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "I1b/C2: the named wiki and the found wiki disagree, so the citation is refused"
    );
    assert_mentions(&message, &doc_a, "I1b/C2: the refusal names the citation");
    assert_mentions(
        &message,
        "wiki-C",
        "I1b/C2: the refusal names the wiki the citation **named**",
    );
    assert_mentions(
        &message,
        &wiki_a,
        "I1b/C2: the refusal names the wiki the document is **found** in",
    );
    assert_eq!(
        dst.wiki_status(&wiki_b).await,
        404,
        "INV-WI-1: the wrong-wiki citation wrote nothing"
    );
}

/// **WI-4 / INV-WI-1 / I1b-C3.** The refusal happens **inside** the transaction, after the wiki
/// row and at least one document are written: the second document carries two `:N` rows with the
/// same `node_id`. The observable set — no wiki, no document, no fact, no counter move, no feed
/// head/length move — must be bit-identical to the pre-request state. (L-6: it is a `400` naming
/// the field, not the `N.key` constraint's `502`.)
#[tokio::test]
async fn wi4_a_refusal_after_the_wiki_and_a_document_were_written_rolls_everything_back() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let a = src.create_document(&wiki, "A").await;
    src.set_graph(&a, graph(&a, &["n1"]), 0).await;
    let b = src.create_document(&wiki, "B").await;
    src.set_graph(&b, graph(&b, &["n1"]), 0).await;
    src.create_fact(&wiki, &a, "n1", "one", "1", &[(&a, "n1")], authorship())
        .await;
    let mut artifact = src.export(&wiki).await;
    rewrite_wiki_id(&mut artifact, "wiki-77");

    // The **second** document is malformed: a duplicate `node_id` inside one graph.
    let docs = document_ids(&artifact);
    let second = docs
        .get(1)
        .expect("the fixture carries two documents")
        .clone();
    let duplicate = node(&second, "n1", "the second row for the same node id");
    document_item_mut(&mut artifact, &second)["document"]["graph"]["nodes"]
        .as_array_mut()
        .expect("nodes")
        .push(duplicate);

    let dst = Server::spawn().await;
    let bootstrap = dst.create_wiki("Bootstrap").await;
    let burned = dst.create_document(&bootstrap, "Burn").await;
    assert_eq!(dst.delete_document(&burned).await.status, 200);
    let burned_suffix = suffix(&burned);
    let (head_before, rows_before) = dst.feed().await;

    let r = dst.import("wiki-77", &artifact, "user:alice").await;
    let (code, message) = nested_refusal(&r, 400);
    assert_eq!(
        code, "validation_error",
        "I1b/L-6: a duplicate `node_id` is a `400` naming the field, never the N.key 502"
    );
    assert_mentions(
        &message,
        "n1",
        "I1b/L-6: the refusal names the duplicated node id",
    );

    assert_eq!(
        dst.wiki_status("wiki-77").await,
        404,
        "INV-WI-1/I1b-C3: the wiki row written before the failure was rolled back"
    );
    for doc in &docs {
        assert_eq!(
            dst.document_status(doc).await,
            404,
            "INV-WI-1/I1b-C3: no document of the refused artifact exists (`{doc}`), the \
             already-written first one included"
        );
    }
    assert_eq!(
        dst.fact_probe("wiki-77", "one").await.status,
        404,
        "INV-WI-1: no fact of the refused artifact exists"
    );
    let (head_after, rows_after) = dst.feed().await;
    assert_eq!(
        head_after, head_before,
        "INV-WI-1/I1b-C3: the in-transaction refusal wrote no `/changes` row and moved no head"
    );
    assert_eq!(
        rows_after.len(),
        rows_before.len(),
        "INV-WI-1/I1b-C3: the `/changes` length is unchanged"
    );
    let after_refusal = dst.create_document(&bootstrap, "After").await;
    assert_eq!(
        suffix(&after_refusal),
        burned_suffix + 1,
        "INV-WI-1/I1b-C3: a refusal after the wiki row performed no counter move"
    );
}

/// **WI-10 / D-WI-RECONSTRUCT / I1b-M-1.** `|D| > 1`: two named documents both bind this wiki and
/// this fact key, so **no** binding is written, both unwritten bindings are counted, and the fact
/// is reported once.
#[tokio::test]
async fn wi10_two_candidate_bindings_are_not_reconstructed_and_both_are_counted() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let home = src.create_document(&wiki, "Home").await;
    src.set_graph(&home, graph(&home, &["h", "n2"]), 0).await;
    let cited = src.create_document(&wiki, "Cited").await;
    src.set_graph(&cited, graph(&cited, &["n1"]), 0).await;
    src.create_fact(
        &wiki,
        &home,
        "n2",
        "license",
        "MIT",
        &[(&cited, "n1"), (&home, "n2")],
        authorship(),
    )
    .await;
    let mut artifact = src.export(&wiki).await;
    // Both named documents carry the binding for the same (wiki, fact key).
    bind_attestation(&mut artifact, &home, &wiki, "license");
    bind_attestation(&mut artifact, &cited, &wiki, "license");

    let dst = Server::spawn().await;
    let payload = expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "I1b/M-1: |D| > 1 still restores the wiki (the binding is simply not written)",
    );
    assert_eq!(
        payload["dropped"]["attestation_bindings"],
        json!(2),
        "I1b/M-1: both unwritten bindings are counted: {}",
        payload["dropped"]
    );
    let not_bound = report_rows_not_bound(&payload);
    assert_eq!(
        not_bound.len(),
        1,
        "I1b/M-1: the fact is reported **once** with `attestation: \"not-bound\"`; report: {}",
        payload["state_report"]
    );
    assert!(
        not_bound[0].to_string().contains("license"),
        "I1b/M-1: the row names the fact key; row: {}",
        not_bound[0]
    );
    for id in [&home, &cited] {
        assert_no_binding(
            &dst.document_result(id).await,
            "I1b/M-1: |D| > 1 writes no binding",
        );
    }
    assert!(
        dst.fact_view(&wiki, "license")
            .await
            .get("attestation")
            .map(Value::is_null)
            .unwrap_or(true),
        "I1b/M-1: the fact reads without an `attestation` block"
    );
}

/// **WI-10 / I1b-M-1.** A document bound to `(wiki, fact)` that **no** fact names is still an
/// approval the restore did not reproduce: it is counted in `dropped.attestation_bindings` and the
/// fact key it names is reported `not-bound` (the earlier code dropped it silently).
#[tokio::test]
async fn wi10_a_binding_named_by_no_fact_is_reported_and_counted() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let home = src.create_document(&wiki, "Home").await;
    src.set_graph(&home, graph(&home, &["n1"]), 0).await;
    let cited = src.create_document(&wiki, "Cited").await;
    src.set_graph(&cited, graph(&cited, &["c1"]), 0).await;
    let attestor = src.create_document(&wiki, "Unnamed attestation").await;
    src.set_graph(&attestor, graph(&attestor, &["a1"]), 0).await;
    src.create_fact(
        &wiki,
        &home,
        "n1",
        "license",
        "MIT",
        &[(&cited, "c1")],
        authorship(),
    )
    .await;
    let mut artifact = src.export(&wiki).await;
    // The binding document is named by **no** fact (not its home, not a citation).
    bind_attestation(&mut artifact, &attestor, &wiki, "license");

    let dst = Server::spawn().await;
    let payload = expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "I1b/M-1: an unnamed binding still restores the wiki",
    );
    assert_eq!(
        payload["dropped"]["attestation_bindings"],
        json!(1),
        "I1b/M-1: the unnamed binding is counted: {}",
        payload["dropped"]
    );
    let not_bound = report_rows_not_bound(&payload);
    assert_eq!(
        not_bound.len(),
        1,
        "I1b/M-1: the fact the binding names is reported; report: {}",
        payload["state_report"]
    );
    assert!(
        not_bound[0].to_string().contains("license"),
        "I1b/M-1: the row names the bound fact key; row: {}",
        not_bound[0]
    );
    assert_no_binding(
        &dst.document_result(&attestor).await,
        "I1b/M-1: the unnamed binding document lands ordinary",
    );
    assert!(
        dst.fact_view(&wiki, "license")
            .await
            .get("attestation")
            .map(Value::is_null)
            .unwrap_or(true),
        "I1b/M-1: the fact's read carries no block (its binding was not written)"
    );
}

/// **WI-12 / M-9 / I1b-M-10.** A fact that cites a document **listed later in `items`** still
/// resolves: documents are written before facts whatever the array order, and every citation is
/// resolved against the artifact's own document set.
#[tokio::test]
async fn wi12_a_fact_citing_a_document_listed_later_still_resolves() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let home = src.create_document(&wiki, "Home").await;
    src.set_graph(&home, graph(&home, &["n1"]), 0).await;
    let target = src.create_document(&wiki, "Target").await;
    src.set_graph(&target, graph(&target, &["t1"]), 0).await;
    src.create_fact(
        &wiki,
        &home,
        "n1",
        "license",
        "MIT",
        &[(&target, "t1")],
        authorship(),
    )
    .await;
    let artifact = src.export(&wiki).await;

    let pick = |kind: &str, id: &str| -> Value {
        items(&artifact)
            .iter()
            .find(|item| {
                item["kind"] == json!(kind)
                    && if kind == "document" {
                        item["document"]["document_id"] == json!(id)
                    } else {
                        item["fact"]["fact_key"] == json!(id)
                    }
            })
            .cloned()
            .unwrap_or_else(|| panic!("artifact item {kind} {id}"))
    };
    let mut shuffled = artifact.clone();
    *items_mut(&mut shuffled) = vec![
        pick("fact", "license"),
        pick("document", &home),
        pick("document", &target),
    ];

    let dst = Server::spawn().await;
    expect_import_200(
        &dst.import(&wiki, &shuffled, "user:alice").await,
        "I1b/M-10: the citation target listed after the fact still resolves",
    );
    let read = dst.fact_view(&wiki, "license").await;
    let citation = read["citations"]
        .as_array()
        .expect("citations")
        .iter()
        .find(|citation| citation["document_id"] == json!(target))
        .unwrap_or_else(|| panic!("the citation to the later-listed document: {read}"));
    assert_eq!(
        citation["wiki_id"],
        json!(wiki),
        "I1b/M-10: the later-listed target resolves into the artifact's wiki"
    );
    assert_eq!(
        citation["cross_wiki"],
        json!(false),
        "I1b/M-10: an intra-wiki citation stays intra-wiki"
    );
}

/// **WI-13 / D-WI-9 = A / I1b-M-10.** The route's bound is exact: a body **one byte under**
/// `IMPORT_BODY_MAX_BYTES` is admitted (`200`), and the same body **one byte over** is the
/// route's classified `413 payload_too_large` before any parsing.
#[tokio::test]
async fn wi13_one_byte_under_the_route_bound_is_admitted_and_one_byte_over_is_413() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "Big").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    let mut artifact = src.export(&wiki).await;

    // The empty-value serialisation gives the exact per-byte delta: a string value of
    // `n` `x`s adds exactly `n` bytes (no escaping).
    document_item_mut(&mut artifact, &doc)["document"]["graph"]["nodes"][0]["value"] = json!("");
    let base = serde_json::to_string(&import_request(&artifact, "user:alice", authorship(), None))
        .expect("the request serialises");
    let pad = (IMPORT_BODY_MAX_BYTES - 1)
        .checked_sub(base.len())
        .expect("the fixture's request is far below the cap");
    document_item_mut(&mut artifact, &doc)["document"]["graph"]["nodes"][0]["value"] =
        json!("x".repeat(pad));
    let under = serde_json::to_string(&import_request(&artifact, "user:alice", authorship(), None))
        .expect("the request serialises");
    assert_eq!(
        under.len(),
        IMPORT_BODY_MAX_BYTES - 1,
        "invariant of the fixture: the request is one byte under the route's bound"
    );
    let dst = Server::spawn().await;
    expect_import_200(
        &dst.post_raw(&format!("/wikis/{wiki}/import"), under).await,
        "I1b/M-10: a body one byte under `IMPORT_BODY_MAX_BYTES` is admitted",
    );

    let mut over_artifact = artifact.clone();
    document_item_mut(&mut over_artifact, &doc)["document"]["graph"]["nodes"][0]["value"] =
        json!("x".repeat(pad + 2));
    let over = serde_json::to_string(&import_request(
        &over_artifact,
        "user:alice",
        authorship(),
        None,
    ))
    .expect("the request serialises");
    assert_eq!(
        over.len(),
        IMPORT_BODY_MAX_BYTES + 1,
        "invariant of the fixture: the request is one byte over the route's bound"
    );
    let dst2 = Server::spawn().await;
    let (code, _) = transport_refusal(
        &dst2.post_raw(&format!("/wikis/{wiki}/import"), over).await,
        413,
    );
    assert_eq!(
        code, "payload_too_large",
        "I1b/M-10: one byte over the bound is the route's classified transport refusal"
    );
}

/// **WI-13 / S-WI-7 / I1b-M-10 + L-8.** A **refused** `dryRun` rolls back and writes nothing, and
/// `dryRun: null` is the **absent** flag: with a malformed artifact it still earns the artifact's
/// nested `validation_error`, never the frame's `invalid_envelope`.
#[tokio::test]
async fn wi13_a_refused_dry_run_writes_nothing_and_null_is_the_absent_flag() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "One").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    src.create_fact(
        &wiki,
        &doc,
        "n1",
        "license",
        "MIT",
        &[(&doc, "n1")],
        authorship(),
    )
    .await;
    let artifact = src.export(&wiki).await;
    let mut bad = src.export(&wiki).await;
    bad["counts"]["facts"] = json!(9);

    let dst = Server::spawn().await;
    // `dryRun: null` ≡ absent: the artifact is validated, and its refusal is the nested one.
    let mut null_body = import_request(&bad, "user:alice", authorship(), None);
    payload_mut(&mut null_body).insert("dryRun".to_string(), Value::Null);
    let (code, _) = nested_refusal(
        &dst.post(&format!("/wikis/{wiki}/import"), &null_body).await,
        400,
    );
    assert_eq!(
        code, "validation_error",
        "I1b/L-8: `dryRun: null` is the absent flag, so the refusal is the artifact's nested \
         `validation_error`, not `invalid_envelope`"
    );

    // `dryRun: true` on the same malformed artifact refuses the same way and rolls back.
    let (code, _) = nested_refusal(&dst.import_dry(&wiki, &bad, "user:alice").await, 400);
    assert_eq!(code, "validation_error", "I1b/M-10: a refused preview");
    assert_eq!(
        dst.wiki_status(&wiki).await,
        404,
        "I1b/M-10: a refused dry run writes no wiki"
    );
    assert_eq!(
        dst.document_status(&doc).await,
        404,
        "I1b/M-10: a refused dry run writes no document"
    );
    assert_eq!(
        dst.fact_probe(&wiki, "license").await.status,
        404,
        "I1b/M-10: a refused dry run writes no fact"
    );

    // The corrected artifact still lands: the refusal was not sticky.
    expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "I1b/M-10: the corrected real import after a refused preview",
    );
}

/// **WI-14 / H-6 / I1b-M-10.** The two missing feed limbs: a `since` **at or above** the retention
/// floor is ignored (the body still starts at the floor), while a `since` **below** a non-zero
/// floor is the one-shot `400 resync_required` — there is no delta selector.
#[tokio::test]
async fn wi14_the_feed_replays_from_the_floor_and_since_is_only_a_resync_guard() {
    // 257 commits over a retention window of 256: the first row is trimmed past.
    let dst = Server::spawn().await;
    for i in 0..257 {
        dst.create_wiki(&format!("w{i}")).await;
    }
    let head = 257u64;
    let floor = 1u64;
    let (head_at_floor, rows) = dst.feed_since(floor).await;
    assert_eq!(
        head_at_floor, head,
        "the feed's header is the committed head"
    );
    assert_eq!(
        rows.len(),
        256,
        "the retention window keeps exactly 256 rows: {:?}",
        rows.first()
    );
    assert_eq!(
        rows.first().map(|row| row.0),
        Some(floor + 1),
        "the replay starts at the floor (the first retained row is floor+1)"
    );

    // (i) a `since` at/above the floor is IGNORED: the body still starts at the floor.
    for since in [floor, head, head + 5] {
        let (head_at, rows_at) = dst.feed_since(since).await;
        assert_eq!(head_at, head, "`?since={since}` does not move the head");
        assert_eq!(
            rows_at.first().map(|row| row.0),
            Some(floor + 1),
            "§14.4/H-6: `?since={since}` is replaced by the floor — the replay starts there"
        );
        assert_eq!(
            rows_at.len(),
            256,
            "`?since={since}` is not a delta selector: the whole retained window is replayed"
        );
    }

    // (ii) a `since` BELOW the floor is the pre-stream `400 resync_required`.
    let (status, code) = dst.feed_refusal(0).await;
    assert_eq!(
        status, 400,
        "I1b/M-10: `?since=0` below a non-zero floor is a one-shot refusal"
    );
    assert_eq!(
        code, "resync_required",
        "I1b/M-10: the refusal is the transport `resync_required`, not a stream"
    );
}

/// **WI-13 / M-6 / I1b-M-6.** A wrong `schemaVersion`/`idFormat` is **this route's own**
/// `400 invalid_envelope` (the closed outcome set's one decode code), not another family's
/// `unsupported_schema_version`/`unknown_id_format` — the divergence is recorded in §14.15.
#[tokio::test]
async fn wi13_a_wrong_frame_header_is_this_routes_own_invalid_envelope() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "One").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    let artifact = src.export(&wiki).await;
    let dst = Server::spawn().await;

    for (schema, id_format) in [(99u64, ID_FORMAT), (SCHEMA_VERSION as u64, "other")] {
        let mut body = import_request(&artifact, "user:alice", authorship(), None);
        body["schemaVersion"] = json!(schema);
        body["idFormat"] = json!(id_format);
        let (code, _) = transport_refusal(
            &dst.post(&format!("/wikis/{wiki}/import"), &body).await,
            400,
        );
        assert_eq!(
            code, "invalid_envelope",
            "I1b/M-6: schemaVersion={schema}, idFormat={id_format:?} is the one decode code"
        );
    }
    assert_eq!(
        dst.wiki_status(&wiki).await,
        404,
        "INV-WI-1: a frame refusal writes nothing"
    );
}

// =============================================================================================
// I1c — the blind set's finding: import must accept exactly what the engine creates
// =============================================================================================

/// **WI-7 / T-WI-25 / I1c.** A **real export body that carries a fact** is importable. `createFact`
/// with no explicit home mints the virtual coordinate `fact-<fact_key>` on the fact's own
/// document, and that coordinate is **not** a node of the document's graph — so the export
/// produces a fact whose home the artifact's graph cannot contain. The import's home rule must
/// accept exactly that shape (and only that shape); otherwise every fact-bearing wiki fails to
/// restore, which is the primary use case of the whole feature.
#[tokio::test]
async fn wi7_a_real_export_that_carries_a_fact_is_importable() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "Home").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    // No `nodeId`: the engine mints the virtual `fact-grounded` home.
    let body = envelope(
        "createFact",
        json!({
            "caller": "user:alice",
            "authorship": authorship(),
            "wikiId": wiki,
            "documentId": doc,
            "factKey": "grounded",
            "value": "value",
            "citations": [{ "documentId": doc, "nodeId": "n1" }],
        }),
    );
    let r = src.post("/graph/facts", &body).await;
    assert_eq!(r.status, 200, "fixture createFact refused: {}", r.body);
    let created = r.json()["payload"]["result"].clone();
    assert_eq!(
        created["node_id"],
        json!("fact-grounded"),
        "invariant of the fixture: `createFact` with no home mints the virtual `fact-<key>` \
         coordinate: {created}"
    );

    let artifact = src.export(&wiki).await;
    let fact_item = items(&artifact)
        .iter()
        .find(|item| item["kind"] == json!("fact"))
        .cloned()
        .expect("the artifact carries the fact item");
    assert_eq!(
        fact_item["fact"]["node_id"],
        json!("fact-grounded"),
        "the real artifact carries the virtual home: {fact_item}"
    );
    assert!(
        !document_item(&artifact, &doc)["document"]["graph"]["nodes"]
            .as_array()
            .expect("nodes")
            .iter()
            .any(|node| node["node_id"] == json!("fact-grounded")),
        "the artifact's document graph does not (and cannot) carry the virtual home: {artifact}"
    );

    let dst = Server::spawn().await;
    let payload = expect_import_200(
        &dst.import(&wiki, &artifact, "user:alice").await,
        "I1c: the export route's own fact-bearing body is the import's payload",
    );
    assert_eq!(
        payload["imported"]["facts"],
        json!(1),
        "I1c: the fact landed: {payload}"
    );
    let read = dst.fact_view(&wiki, "grounded").await;
    assert_eq!(
        read["value"],
        json!("value"),
        "I1c: the value is the artifact's"
    );
    assert_eq!(
        read["document_id"],
        json!(doc),
        "I1c: the fact's home document is the artifact's"
    );
    assert_eq!(
        read["node_id"],
        json!("fact-grounded"),
        "I1c: the virtual home is restored verbatim"
    );

    // The round-trip projection is equal, so the restore is the artifact's content.
    let reexport = dst.export(&wiki).await;
    assert_eq!(
        content_projection(&reexport),
        content_projection(&artifact),
        "I1c/§10.1: the fact-bearing artifact round-trips on the content projection"
    );
}

/// **WI-7 / I1c — the negative half.** The virtual-home allowance is **not** a general
/// "any absent node" rule: a fact homed at an arbitrary absent coordinate is still a
/// `400 validation_error` naming the fact and the node.
#[tokio::test]
async fn wi7_an_absent_non_virtual_home_is_still_a_400() {
    let src = Server::spawn().await;
    let wiki = src.create_wiki("Field notes").await;
    let doc = src.create_document(&wiki, "Home").await;
    src.set_graph(&doc, graph(&doc, &["n1"]), 0).await;
    src.create_fact(
        &wiki,
        &doc,
        "n1",
        "grounded",
        "value",
        &[(&doc, "n1")],
        authorship(),
    )
    .await;
    let mut artifact = src.export(&wiki).await;
    // A coordinate that is neither a graph node nor this fact's `fact-<key>` home.
    fact_item_mut(&mut artifact, "grounded")["fact"]["node_id"] = json!("fact-some-other-key");

    let dst = Server::spawn().await;
    let (code, message) = nested_refusal(&dst.import(&wiki, &artifact, "user:alice").await, 400);
    assert_eq!(
        code, "validation_error",
        "I1c: an arbitrary absent home is still a validation refusal"
    );
    assert_mentions(&message, "grounded", "I1c: the refusal names the fact");
    assert_mentions(
        &message,
        "fact-some-other-key",
        "I1c: the refusal names the absent coordinate",
    );
    assert_eq!(
        dst.wiki_status(&wiki).await,
        404,
        "INV-WI-1: the refusal wrote nothing"
    );
}
