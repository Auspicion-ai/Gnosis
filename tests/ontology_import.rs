//! `ONTOLOGY-WIKI-SCOPED` **stage 3** — *the import restores the wiki's ontology and its
//! instances* — **TestWriter set** (red first).
//!
//! **Author-role:** `test_writer`. Authored from the contract alone: the authority is
//! `docs/specs/ontology-wiki-scoped-review.md` (**OW-14** the artifact's block/instances and the
//! two tokens; **OW-15** *the import restores the wiki's ontology and annotations as a
//! projection, and refuses to guess*; **OW-S2b**'s three amendments — version is a content token,
//! the block's `versions` log is the declaration history, orphan annotations travel; **§5.7**
//! the reopened set; the six `C` items as ruled; `ERRATA E6`/`E7`) **and**
//! `docs/specs/wiki-import-review.md` (the **`WI-*`** clauses, the **`INV-WI-*`** invariants —
//! `INV-WI-1`, `INV-WI-7`, `INV-WI-9` — **§10.1**'s content projection as reopened by §5.7, and
//! **§14.15 clause 9**'s stage-3 obligation). The reopened rows this set exists to resolve are
//! **`WI-9`**, **`INV-WI-7`**, **`N-WI-5`** and **§14.15 clause 9**.
//!
//! **No `src/**` file and no `tests/wiki_import.rs`** was read. Harness idiom (spawn, the
//! hand-over line, the authenticated client, the landed fixture routes, the SSE feed read) is
//! copied from `tests/blind_wiki_import_greens.rs` and `tests/ontology_export.rs` (the two sets
//! named in the brief); **no assertion is copied from either**, and every fixture below is
//! declared through the landed routes or assembled from a body the **export route itself**
//! produced (a hand-assembled artifact is legal input — `WI-12`'s "the caller's item order is not
//! relied on" is the licence).
//!
//! **Hermetic.** In-memory boot store only (`GNOSIS_SERVER_STORE_PATH` removed from the child's
//! environment), loopback only, no ambient provider, every spawned child reaped by `Drop`.
//!
//! **Cells: 14.** Each name carries the clause id(s) it derives from; each body repeats them.
//!
//! ## Readings this set had to choose (each is marked on its cell; the report names the other)
//!
//! * **The artifact is a body the export route actually produced**, fetched from a *source*
//!   `gnosis-server` and posted — with `caller`, `authorship` and nothing else — to a *target*
//!   `gnosis-server`'s empty store. That is §10.2 step 5's assembly and `T-WI-25`'s claim, and it
//!   keeps every member name the producer's. Where a cell needs ids above a target's fixtures it
//!   **rebrands** the artifact's ids (`WI-3`: the artifact's ids are its own) — a caller may
//!   hand-assemble an artifact, so this is still a wire input.
//! * **`dropped.annotations` / `dropped.instances` after a successful restore (cell 3).** The
//!   contract pins the *retirement* ("replace the `"skipped-not-restored"` string with a real
//!   restoration", OW-S2b / §14.15 clause 9) but **not the replacement literal**. This set
//!   asserts (i) the old literal is gone, (ii) a numeric form is the **count of rows that could
//!   not be restored** and is therefore **0**, and (iii) an absent/`null` form is accepted. A
//!   string that is merely a synonym for "restored" cannot be told from a string that is merely
//!   *different*; the cell says so and the report records the gap.
//! * **`skipped.kinds` no longer lists `instance`** — with a genuine stage-2 artifact the whole
//!   `skipped` object is `{items: 0, kinds: []}` (cell 3).
//! * **The round trip's projection includes the ontology block and the instance rows** (§5.7's
//!   reopening of §10.1). Its members are §10.1's plus OW-15's projection: canonical declarations
//!   (keys, names, labels, properties, value types, kinds), `version`, `definitions`, `valid`,
//!   `errors`, the four declaration counts, the declaration log, and the instance rows. The
//!   members allowed to differ are named in cell 4: **`watermark`**, **`revision`**, **`last_seq`**,
//!   **edge `state`**, and the **inert-constraint** case.
//! * **Declarations are compared as a *set*** (OW-15: "the **canonical declaration set** — the
//!   same keys, names, labels, properties, value types, kinds"), so each family is sorted before
//!   comparison; the **instance rows are compared in the pinned order**
//!   `(entity, type, documentId, nodeId|edgeKey)`.
//! * **A declaration's `contentHash` is excluded** from the `versions`-log comparison: OW-15 says
//!   the hashes are **recomputed** on the target ("a hash carried in an artifact is provenance,
//!   not authority"). The entry's identity fields and its `at` are compared.
//! * **`forked` on an own declaration is accepted as `forked:false` or as absent** (C-1 pins only
//!   the copied case). The cells assert `forked != true` and `definitions == "own"` (cells 1, 12).
//! * **The wiki-term collision names the collision (cell 7).** OW-15 says the refusal names
//!   *both* wikis. The fixture's two ids are `wiki.1` (the artifact's) and `wiki-1` (the target's),
//!   which differ only by punctuation but normalise to the one term `wiki_1`. A case-insensitive
//!   "names both ids" test cannot distinguish `wiki.1` from `wiki-1`, so the cell accepts **either**
//!   credible reading: the message carries both ids (case-sensitively) **or** the shared normalised
//!   term.
//! * **`dropped.annotations` tracks `dropped.instances`**: annotations travel as `instance`
//!   items; there is no `annotation` item kind (OW-14's item kind is `instance`), so there is
//!   nothing separate to drop (cell 3).
//! * **`imported` gains no `instances` member in this set's assertions.** §4.2's success table
//!   spells `imported: {wiki, documents, facts}`; a stage-3 addition would be additive and is
//!   not asserted either way.
//!
//! ## What this set cannot reach from the wire (stated, not worked around)
//!
//! * **The 409 "different declaration already in the target wiki" branch (OW-15's first refusal
//!   arm).** WI-2 refuses an import into a wiki that already exists, and the only id-distinct
//!   wiki that could hold the same wiki's declarations is a *different* wiki (whose term
//!   collides — cell 7's 400). The contract itself says the branch is reachable "only through a
//!   **test seed**". Not faked here.
//! * **A source wiki whose `valid` is `false` with an orphan annotation (OW-S2b/AR2-08).** The
//!   §6.4 findings need a hand-edited store; the document paths prune an annotation when its
//!   document is deleted (`::document_rewrite_prunes_only_the_dropped_annotations_and_stays_valid`).
//!   What *is* reachable is the artifact form the import must decide: an `instance` item whose
//!   document is **not in the artifact** — hand-assembled by removing the document item from a
//!   genuine export (cell 11).
//! * **`forked:true` / `definitions:"inherited"` and the OW-16/N-1 provenance write.** A pre-fork
//!   store is written only by an old build's format ≤ 3 record; no served route produces it. The
//!   reachable form — a fresh store, every declaration authored → `definitions:"own"` — is
//!   asserted (cells 1 and 12).
//! * **The inert-constraint projection difference (OW-15/§5.7).** A constraint either creates
//!   cleanly or is refused by the declaration path; "inert" is relate's drop/recreate outcome and
//!   is not producible from the wire. Cell 4 names it as the allowed difference it cannot show.
//! * **The route-level 413 and the frame's decode code** are the import unit's landed contract and
//!   are not re-tested here; this set starts at a valid artifact.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use futures::StreamExt;
use serde_json::{json, Value};

use gnosis::ontology::MAX_VERSION_ENTRIES;

// ---------------------------------------------------------------------------------------------
// Constants pinned by the records
// ---------------------------------------------------------------------------------------------

/// §14.5's fixed hand-over prefix (the spawned bin's transport token).
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";
const SCHEMA_VERSION: i64 = 1;
const ID_FORMAT: &str = "opaque-string-v1";

/// WX-4/WX-5(iii)/D-EX-1: the artifact's own labels, consumed verbatim by the import.
const EXPORT_FORMAT: &str = "provident-graph/1";
const FORMAT_VERSION: i64 = 1;

/// WX-7: the export's own maximum page size.
const LIMIT_MAX: u64 = 100;

/// OW-2/§5.1: the per-wiki record format (one number, store-global).
const REGISTRY_SCHEMA_VERSION: i64 = 4;

/// OW-7: `GET /wikis/:id/ontology` is the landed body plus `wikiId` and `wikiTerm` — 13 keys.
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

/// OW-14/OW-S2b (`AR2-03/04`): the artifact's block — 13 members, snake_case, `versions` included.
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

/// §7.1/OW-14: the item-kind census is **3** after stage 2.
const ITEM_KINDS: [&str; 3] = ["document", "fact", "instance"];

// ---------------------------------------------------------------------------------------------
// Small JSON fixtures
// ---------------------------------------------------------------------------------------------

fn authorship() -> Value {
    json!({ "source": "Human", "authority": "HumanSenior" })
}

/// A landed F2 envelope (the declaration, CRUD and fact families).
fn envelope(method: &str, args: Value) -> Value {
    json!({
        "schemaVersion": SCHEMA_VERSION,
        "idFormat": ID_FORMAT,
        "payload": { "method": method, "args": args }
    })
}

/// WI-1: the import's frame is the batch's — the two header fields and a **bespoke `payload`**.
fn import_frame(payload: Value) -> Value {
    json!({
        "schemaVersion": SCHEMA_VERSION,
        "idFormat": ID_FORMAT,
        "payload": payload
    })
}

/// The smallest graph the CRUD family accepts: one content node `n1`, its `DocHead` and its
/// `DocEnd`. It makes a node identity the instance routes can annotate and a citation resolvable.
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

    /// The status of `GET /documents/:id` as the family requires it (with the F2 body).
    async fn document_status(&self, doc: &str) -> u16 {
        let body = envelope(
            "getDocument",
            json!({ "caller": "user:alice", "documentId": doc }),
        );
        self.send(
            reqwest::Method::GET,
            &format!("/documents/{doc}"),
            Some(serde_json::to_string(&body).expect("a JSON body")),
        )
        .await
        .unwrap_or_else(|e| panic!("GET /documents/{doc} failed: {e}"))
        .status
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

    /// ER-01 W1's landed create (`POST /graph/facts`, `method: createFact`). With no explicit
    /// home it mints the virtual `fact-<key>` coordinate — I1c's legal absent home.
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

    // -- the ontology declaration surface ----------------------------------------------------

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

    // -- the settings record (the "nothing else moves" witness) ------------------------------

    async fn declare_setting(&self, wiki: &str, key: &str, settings: Value) -> Resp {
        let body = envelope(
            "declareWikiSetting",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "settingKey": key,
                "schemaId": "emerald-code-graph",
                "schemaVersion": 1,
                "settings": settings,
                "authorship": authorship()
            }),
        );
        self.post(&format!("/wikis/{wiki}/settings"), &body).await
    }

    async fn settings_page(&self, wiki: &str) -> Resp {
        self.get(&format!("/wikis/{wiki}/settings")).await
    }

    async fn facts_page(&self, wiki: &str) -> Resp {
        self.get(&format!("/wikis/{wiki}/facts?page=1&page_size=100"))
            .await
    }

    // -- the reads under test ----------------------------------------------------------------

    async fn wiki_ontology(&self, wiki: &str) -> Resp {
        self.get(&format!("/wikis/{wiki}/ontology")).await
    }

    async fn instances(&self, wiki: &str, type_name: &str) -> Resp {
        self.get(&format!(
            "/ontology/instances?wikiId={wiki}&type={type_name}&page=1&pageSize={LIMIT_MAX}"
        ))
        .await
    }

    async fn export_page(&self, wiki: &str, query: &str) -> Value {
        let sep = if query.is_empty() { "" } else { "?" };
        let r = self.get(&format!("/wikis/{wiki}/export{sep}{query}")).await;
        page_of(&r)
    }

    // -- the import route --------------------------------------------------------------------

    /// `POST /wikis/:id/import` with the artifact as `payload` plus the two members the export
    /// does not carry (`dryRun` is absent — `null` is the absent flag, WI-1).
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
    /// window from the floor and then tails, so this reads its first frame block(s) and drops
    /// the stream.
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
            let Ok(frame) = serde_json::from_str::<Value>(data) else {
                continue; // an incomplete tail block
            };
            let cursor = frame["cursor"]
                .as_str()
                .unwrap_or_else(|| panic!("the feed frame carries a decimal cursor: {frame}"))
                .parse::<u64>()
                .unwrap_or_else(|e| panic!("a decimal cursor ({e}) in {frame}"));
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

/// WX-1/WX-10: the export and the two per-wiki reads are **plain JSON** — `application/json`
/// exactly, no F2 envelope.
fn page_of(r: &Resp) -> Value {
    assert_eq!(
        r.status, 200,
        "the export is 200 on a normal read; body: {}",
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
            "WX-1/WX-10: the artifact carries no envelope member `{field}`; body: {}",
            r.body
        );
    }
    v
}

/// OW-7/§14.16: the per-wiki ontology read is plain JSON with its 13 keys.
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
        v.get("payload").is_none() && v.get("schemaVersion").is_none(),
        "a plain read carries no envelope; body: {}",
        r.body
    );
    v
}

/// WI-13/L-2: a §11 refusal nests at **`payload.error`**, in the write families' envelope,
/// and carries no top-level `code`.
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

/// The 200 envelope (M-1): `{schemaVersion, idFormat, payload}` with six difference-reporting
/// members plus the token pair (§4.2).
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
    assert_eq!(v["schemaVersion"], json!(SCHEMA_VERSION));
    assert_eq!(v["idFormat"], json!(ID_FORMAT));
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

/// An applied declaration: the mutating F2 payload with a decimal `commitToken`.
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

fn ontology_block(page: &Value) -> &Value {
    page.get("ontology").unwrap_or_else(|| {
        panic!("WX-5(v)/OW-14: every export page carries an `ontology` block; page: {page}")
    })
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

/// The instance read's ordered identities, `documentId/nodeId` (the pinned order's tail).
fn read_identities(page: &Value) -> Vec<String> {
    page["items"]
        .as_array()
        .unwrap_or_else(|| panic!("§3.7: the instance page carries `items`: {page}"))
        .iter()
        .map(|i| {
            format!(
                "{}/{}",
                i["identity"]["documentId"]
                    .as_str()
                    .expect("an identity documentId"),
                i["identity"]["nodeId"]
                    .as_str()
                    .expect("an identity nodeId")
            )
        })
        .collect()
}

/// OW-15's canonical declaration **set**: sorted by value, so declaration order is not asserted
/// (the clause says "set"), while every name/label/type/kind is.
fn canonical_declarations(v: &Value, family: &str, block_spelling: bool) -> Vec<Value> {
    let (key, value_type_key) = match (family, block_spelling) {
        ("nodeTypes", _) => ("nodeTypes", "valueType"),
        ("node_types", _) => ("node_types", "value_type"),
        ("relationshipTypes", _) => ("relationshipTypes", "valueType"),
        ("relationship_types", _) => ("relationship_types", "value_type"),
        ("properties", false) => ("properties", "valueType"),
        ("properties", true) => ("properties", "value_type"),
        ("constraints", _) => ("constraints", "valueType"),
        (unknown, _) => panic!("unknown family {unknown}"),
    };
    let mut out: Vec<Value> = v[key]
        .as_array()
        .unwrap_or_else(|| panic!("`{key}` is an array: {v}"))
        .iter()
        .map(|d| {
            let entry = match family {
                "nodeTypes" | "node_types" | "relationshipTypes" | "relationship_types" => {
                    json!({ "name": d["name"] })
                }
                "properties" => json!({
                    "type": d["type"],
                    "name": d["name"],
                    "valueType": d[value_type_key],
                    "required": d["required"],
                    "default": d["default"],
                }),
                "constraints" => json!({
                    "type": d["type"],
                    "property": d["property"],
                    "kind": d["kind"],
                    "name": d["name"],
                }),
                _ => unreachable!(),
            };
            if entry["name"].as_str().is_none() {
                panic!("a declaration carries `name`: {d}");
            }
            entry
        })
        .collect();
    out.sort_by_key(|x| x.to_string());
    out
}

/// The declaration log, in order, reduced to the members both spellings share and that are log
/// *content*: `version`, `op`, the declaration's identity fields and `at`. Two classes are
/// excluded: the **content hash** (OW-15: recomputed on the target — "a hash carried in an
/// artifact is provenance, not authority"; its spelling also differs, `content_hash` in the
/// block and `contentHash` on the read) and the **wiki column** (a per-wiki record's own id,
/// spelled `wiki_id` in the block and absent/`wikiId` on the landed read).
fn declaration_log(v: &Value, key: &str) -> Vec<Value> {
    v[key]
        .as_array()
        .unwrap_or_else(|| panic!("`{key}` is the declaration log array: {v}"))
        .iter()
        .map(|e| {
            json!({
                "version": e["version"],
                "op": e["op"],
                "entity": e["entity"],
                "name": e["name"],
                "type": e["type"],
                "property": e["property"],
                "kind": e["kind"],
                "at": e["at"],
            })
        })
        .collect()
}

/// OW-15/OW-S2b: the `dropped` retirement. The old literal must be gone; a numeric form is the
/// **count of rows that could not be restored** and must be `0`; an absent/`null` form is the
/// "zero" the contract allows. (The exact replacement literal is not pinned by the record — see
/// the header's reading.)
fn assert_dropped_retired(p: &Value) {
    let dropped = p["dropped"]
        .as_object()
        .unwrap_or_else(|| panic!("§4.2: the success carries a `dropped` object: {p}"));
    assert_eq!(
        dropped.get("attestation_bindings"),
        Some(&json!(0)),
        "WI-10: this artifact binds nothing, so no attestation binding was dropped: {p}"
    );
    for member in ["annotations", "instances"] {
        match dropped.get(member) {
            None | Some(Value::Null) => {}
            Some(Value::Number(n)) => assert_eq!(
                n.as_u64(),
                Some(0),
                "OW-S2b/§14.15 clause 9: `dropped.{member}` is the count of rows the import \
                 could not restore — a clean restore is 0; payload: {p}"
            ),
            Some(Value::String(s)) => assert_ne!(
                s, "skipped-not-restored",
                "OW-S2b/§14.15 clause 9: the stage-2 literal `dropped.{member} = \
                 \"skipped-not-restored\"` is retired by stage 3; payload: {p}"
            ),
            Some(other) => panic!(
                "OW-S2b: `dropped.{member}` is a count, the old string, or absent — never \
                 {other}; payload: {p}"
            ),
        }
    }
}

/// INV-WI-1: a refusal leaves no wiki, no document and no `:Change` row.
async fn assert_nothing_written(t: &Server, wiki: &str, doc_ids: &[String], head_before: u64) {
    let onto = t.wiki_ontology(wiki).await;
    assert_eq!(
        onto.status, 404,
        "INV-WI-1: a refused import creates no per-wiki registry record — `GET \
         /wikis/{wiki}/ontology` is 404; body: {}",
        onto.body
    );
    let export = t.get(&format!("/wikis/{wiki}/export")).await;
    assert_eq!(
        export.status, 404,
        "INV-WI-1: a refused import creates no wiki — `GET /wikis/{wiki}/export` is 404; body: {}",
        export.body
    );
    for d in doc_ids {
        assert_eq!(
            t.document_status(d).await,
            404,
            "INV-WI-1: no document from the refused import exists ({d})"
        );
    }
    let (head_after, _) = t.changes().await;
    assert_eq!(
        head_after, head_before,
        "INV-WI-1/WI-14: a refusal writes no `:Change` row, so the head does not move"
    );
}

// ---------------------------------------------------------------------------------------------
// The source world: a wiki with declarations, documents, a fact and two annotations
// ---------------------------------------------------------------------------------------------

struct Source {
    srv: Server,
    wiki: String,
    docs: Vec<String>,
    page: Value,
}

/// `OW-15`'s fixture: one node type, one relationship type, one property, one constraint (four
/// accepted declarations → `version` 4), two documents carrying `n1`, one fact, and two applied
/// annotation writes (→ `version` 6, log still 4). The two annotations are written **out of
/// document order** so the pinned `(entity, type, documentId, nodeId)` order is falsifiable.
async fn full_source() -> Source {
    let srv = Server::spawn().await;
    let wiki = srv.create_wiki("field notes").await;

    applied(&srv.declare_type(&wiki, "node", "Person").await);
    applied(
        &srv.declare_property(&wiki, "node", "Person", "email", "string")
            .await,
    );
    applied(
        &srv.declare_constraint(&wiki, "node", "Person", "email", "unique")
            .await,
    );
    applied(&srv.declare_type(&wiki, "relationship", "Mentions").await);

    let first = srv.create_document(&wiki, "first").await;
    srv.with_node(&first).await;
    let second = srv.create_document(&wiki, "second").await;
    srv.with_node(&second).await;

    applied(
        &srv.assign_instance(&second, "n1", "Person", json!({ "email": "b@example" }))
            .await,
    );
    applied(
        &srv.assign_instance(&first, "n1", "Person", json!({ "email": "a@example" }))
            .await,
    );

    srv.create_fact(&wiki, &first, "license", "CC-BY-4.0").await;

    let page = srv.export_page(&wiki, &format!("limit={LIMIT_MAX}")).await;
    assert_eq!(
        page["format"],
        json!(EXPORT_FORMAT),
        "WX-5: the artifact is labelled {EXPORT_FORMAT}: {page}"
    );
    assert_eq!(
        page["format_version"],
        json!(FORMAT_VERSION),
        "WX-5: the artifact is the pinned format version; page: {page}"
    );
    assert_eq!(
        keys_of(ontology_block(&page)),
        strings(&BLOCK_KEYS),
        "OW-14/OW-S2b: the block's 13 members (including `versions`); page: {page}"
    );
    assert_eq!(
        page["complete"],
        json!(true),
        "the fixture artifact is one complete page: {page}"
    );
    assert_eq!(
        page["counts"],
        json!({ "documents": 2, "facts": 1, "instances": 2 }),
        "the fixture artifact's counts are the wiki's numbers; page: {page}"
    );
    Source {
        srv,
        wiki,
        docs: vec![first, second],
        page,
    }
}

// ---------------------------------------------------------------------------------------------
// Rebranding: the artifact's ids are its own (WI-3), so a caller may hand-assemble a copy
// with ids above a target's fixtures.
// ---------------------------------------------------------------------------------------------

fn rebrand(art: &Value, new_wiki: &str, new_name: &str) -> Value {
    let mut out = art.clone();

    let mut map = std::collections::BTreeMap::new();
    let docs: Vec<String> = items_of(art)
        .iter()
        .filter(|i| kind_of(i) == "document")
        .map(|i| {
            i["document"]["document_id"]
                .as_str()
                .expect("a document id")
                .to_string()
        })
        .collect();
    for (idx, old) in docs.iter().enumerate() {
        map.insert(old.clone(), format!("doc-{}", 600 + idx));
    }

    let map_doc = |v: &Value| -> Value {
        match v.as_str() {
            Some(s) => match map.get(s) {
                Some(new) => json!(new),
                None => json!(s),
            },
            None => v.clone(),
        }
    };

    out["wiki_id"] = json!(new_wiki);
    out["wiki"]["wiki_id"] = json!(new_wiki);
    out["wiki"]["name"] = json!(new_name);

    let mut items = Vec::new();
    for item in items_of(art) {
        let mut item = item;
        match kind_of(&item).as_str() {
            "document" => {
                let d = &mut item["document"];
                d["document_id"] = map_doc(&d["document_id"]);
                d["wiki_id"] = json!(new_wiki);
                if let Some(nodes) = d["graph"]["nodes"].as_array_mut() {
                    for n in nodes {
                        n["document_id"] = map_doc(&n["document_id"]);
                        n["target"] = map_doc(&n["target"]);
                    }
                }
                if let Some(edges) = d["graph"]["edges"].as_array_mut() {
                    for e in edges {
                        e["source"][0] = map_doc(&e["source"][0]);
                        e["target"][0] = map_doc(&e["target"][0]);
                    }
                }
            }
            "fact" => {
                let f = &mut item["fact"];
                f["document_id"] = map_doc(&f["document_id"]);
                if let Some(cites) = f["citations"].as_array_mut() {
                    for c in cites {
                        c["document_id"] = map_doc(&c["document_id"]);
                        c["wiki_id"] = json!(new_wiki);
                    }
                }
            }
            "instance" => {
                item["wikiId"] = json!(new_wiki);
                item["identity"]["documentId"] = map_doc(&item["identity"]["documentId"]);
            }
            other => panic!("the export's stream carries only {ITEM_KINDS:?}; got {other}"),
        }
        items.push(item);
    }
    out["items"] = Value::Array(items);
    out["ontology"]["wiki_id"] = json!(new_wiki);
    out["ontology"]["wiki_term"] = json!(normalise_term(new_wiki));
    out
}

// ---------------------------------------------------------------------------------------------
// §10.1's content projection as reopened by §5.7 (the canonical declarations and the rows)
// ---------------------------------------------------------------------------------------------

/// What `export → import → export` must agree on. §10.1's members plus OW-15/§5.7's:
///
/// * the document set, the node set and the edge set **in their order** (`doc-head`/`doc-end`/
///   `NextSection` endpoints included) — **edge `state` excluded** (re-derived, WI-11);
/// * each document's `title`, `tags`, `author`, `state`, `created_at`, `updated_at`;
/// * the fact set — key, value, citations in order, home, `updated_at`, `authorship`;
/// * `counts` (`documents`, `facts`, `instances`);
/// * **the ontology block** — `version`, the format, the wiki, `definitions`, `valid`/`errors`,
///   the canonical declaration sets and the four counts, and the declaration log;
/// * **the instance rows**, `entity`/`type`/identity/`properties`/`wikiId`, in the pinned order.
///
/// **Excluded because the contract says they are volatile:** `watermark`, `revision` (restored
/// at 0), `last_seq` (the target's own row seq), edge `state` (re-derived), and the enforced
/// schema where a constraint was `inert` (not producible from the wire).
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
                "forked": item.get("forked").and_then(Value::as_bool).unwrap_or(false),
            })),
            other => {
                panic!("§7.1/OW-14: the stream carries only {ITEM_KINDS:?}; got {other} in {item}")
            }
        }
    }
    docs.sort_by(|a, b| a["document_id"].as_str().cmp(&b["document_id"].as_str()));
    facts.sort_by(|a, b| a["fact_key"].as_str().cmp(&b["fact_key"].as_str()));
    instances.sort_by_key(|i| {
        (
            i["entity"].as_str().unwrap_or("").to_string(),
            i["type"].as_str().unwrap_or("").to_string(),
            i["identity"]["documentId"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            i["identity"]["nodeId"].as_str().unwrap_or("").to_string(),
        )
    });

    let block = ontology_block(body);
    json!({
        "wiki": { "wiki_id": body["wiki"]["wiki_id"], "name": body["wiki"]["name"] },
        "counts": {
            "documents": body["counts"]["documents"],
            "facts": body["counts"]["facts"],
            "instances": body["counts"]["instances"],
        },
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
            "node_types": canonical_declarations(block, "node_types", true),
            "relationship_types": canonical_declarations(block, "relationship_types", true),
            "properties": canonical_declarations(block, "properties", true),
            "constraints": canonical_declarations(block, "constraints", true),
            "counts": block["counts"],
            "versions": declaration_log(block, "versions"),
        },
    })
}

// =============================================================================================
// OW-15 — the declarations, the version and the log are restored from the block
// =============================================================================================

/// **OW-15 / OW-14 / T-OW-35 (declaration half) / OW-S2b (`AR2-03/04`).**
///
/// A wiki with four accepted declarations (node type, property, constraint, relationship type)
/// and two applied annotation writes exports `version: 6` and a **four-entry** `versions` log.
/// After the import the per-wiki read serves the **same canonical declaration set**, `valid:true`,
/// the store's format, and — the discriminating half — **`version` 6 taken from the block, never
/// recomputed from the log** (a recomputation would answer 4). The log is the artifact's,
/// bounded by `MAX_VERSION_ENTRIES`.
#[tokio::test]
async fn ow15_declarations_version_and_versions_log_are_restored_from_the_block() {
    let source = full_source().await;
    let art = source.page.clone();
    let block = ontology_block(&art).clone();
    let src_read = plain_json(&source.srv.wiki_ontology(&source.wiki).await, 200);

    // The fixture's own numbers, stated so the version/log distinction is falsifiable.
    assert_eq!(
        block["version"],
        json!(6),
        "OW-S2b/AR2-03: four declarations and two annotation writes; block: {block}"
    );
    assert_eq!(
        block["versions"].as_array().map(Vec::len),
        Some(4),
        "OW-S2b/AR2-03: the log is the declaration history only; block: {block}"
    );

    let target = Server::spawn().await;
    let p = import_ok(&target.import(&source.wiki, &art).await);
    assert_eq!(
        p["applied"],
        json!(true),
        "§4.2: a successful restore applied the graph: {p}"
    );

    let read = plain_json(&target.wiki_ontology(&source.wiki).await, 200);

    // OW-7: the restored body is the landed per-wiki body — the same 13 keys.
    assert_eq!(
        keys_of(&read),
        strings(&WIKI_LEVEL_KEYS),
        "OW-7/§14.16: the per-wiki read's key set is unchanged; body: {read}"
    );
    assert_eq!(
        read["wikiId"],
        json!(source.wiki),
        "WI-3: the artifact's wiki id is the restored wiki's; body: {read}"
    );
    assert_eq!(
        read["wikiTerm"], block["wiki_term"],
        "OW-5/OW-15: the term is recomputed from the restored id and agrees with the block; \
         read: {read}, block: {block}"
    );
    assert_eq!(
        read["registrySchemaVersion"],
        json!(REGISTRY_SCHEMA_VERSION),
        "§5.1: the restored record is the store's format (4); body: {read}"
    );
    assert_eq!(
        block["registry_schema_version"],
        json!(REGISTRY_SCHEMA_VERSION),
        "OW-14: the block carries the same format; block: {block}"
    );

    // OW-15: the canonical declaration set reproduces — block and both reads agree.
    for (read_key, block_key) in [
        ("nodeTypes", "node_types"),
        ("relationshipTypes", "relationship_types"),
        ("properties", "properties"),
        ("constraints", "constraints"),
    ] {
        assert_eq!(
            canonical_declarations(&read, read_key, false),
            canonical_declarations(&block, block_key, true),
            "OW-15: the restored `{read_key}` are the artifact block's canonical declarations; \
             read: {read}, block: {block}"
        );
        assert_eq!(
            canonical_declarations(&src_read, read_key, false),
            canonical_declarations(&read, read_key, false),
            "OW-15: the restored `{read_key}` are the source wiki's declarations; source: \
             {src_read}, restored: {read}"
        );
        assert!(
            !canonical_declarations(&read, read_key, false).is_empty(),
            "OW-15: the fixture's `{read_key}` are non-empty, so this is a real restore; read: \
             {read}"
        );
    }
    assert_eq!(
        read["counts"]["nodeTypes"], block["counts"]["node_types"],
        "OW-14/OW-15: the node-type count reproduces (one spelling per body); read: {read}, \
         block: {block}"
    );
    assert_eq!(
        read["counts"]["relationshipTypes"], block["counts"]["relationship_types"],
        "OW-14/OW-15: the relationship-type count reproduces; read: {read}, block: {block}"
    );
    assert_eq!(
        read["counts"]["properties"], block["counts"]["properties"],
        "OW-14/OW-15: the property count reproduces; read: {read}, block: {block}"
    );
    assert_eq!(
        read["counts"]["constraints"], block["counts"]["constraints"],
        "OW-14/OW-15: the constraint count reproduces; read: {read}, block: {block}"
    );

    // OW-15/OW-S2b: the version is the block's, NOT recomputed from the four-entry log.
    assert_eq!(
        read["version"], block["version"],
        "OW-15: the restored `version` is the artifact's; read: {read}, block: {block}"
    );
    assert_eq!(
        read["version"],
        json!(6),
        "OW-15/OW-S2b: six is the block's content token — four declarations and two applied \
         annotation writes; body: {read}"
    );
    assert_ne!(
        read["version"].as_u64(),
        read["versions"].as_array().map(|v| v.len() as u64),
        "OW-15/OW-S2b: a restore that recomputed `version` from `versions` would answer 4, not \
         6; the difference is exactly the annotation writes; body: {read}"
    );
    assert_eq!(
        declaration_log(&read, "versions"),
        declaration_log(&block, "versions"),
        "OW-15: the restored `versions` log is the artifact's (content hashes are recomputed, so \
         they are excluded from the comparison); read: {read}, block: {block}"
    );
    let log_len = read["versions"]
        .as_array()
        .map(Vec::len)
        .unwrap_or_else(|| panic!("OW-15: `versions` is an array: {read}"));
    assert!(
        log_len <= MAX_VERSION_ENTRIES,
        "OW-15/§5.2: the log is bounded by MAX_VERSION_ENTRIES ({MAX_VERSION_ENTRIES}); got \
         {log_len}"
    );

    // OW-15: the import creates the custom constraint (it is not assumed) and the wiki is valid.
    assert_eq!(
        read["valid"],
        json!(true),
        "OW-15: a restored, self-consistent wiki is valid; body: {read}"
    );
    assert_eq!(
        read["errors"],
        json!([]),
        "OW-15: the §6.4 snapshot finds nothing on the restored wiki; body: {read}"
    );
}

// =============================================================================================
// OW-15 / OW-9 — the instance rows come back, in the pinned order, and the count agrees
// =============================================================================================

/// **OW-15 / OW-9 / OW-14's pinned order / `counts.instances`.**
///
/// The imported wiki's `GET /ontology/instances?wikiId=…&type=…` returns the **same rows in the
/// same order** as the source's read — `(entity, type, documentId, nodeId)` string order, which
/// is `doc-1/n1` then `doc-2/n1` even though the writes went the other way — and its re-export's
/// `counts.instances` is the same number. A stage-2 import (which skips the kind) returns an
/// empty page and `instances: 0`; that is the red this cell catches.
#[tokio::test]
async fn ow15_instance_rows_are_restored_in_the_pinned_order_and_the_instance_count() {
    let source = full_source().await;
    let art = source.page.clone();
    let src_page = source.srv.instances(&source.wiki, "Person").await;
    let src_rows = plain_json(&src_page, 200);
    assert_eq!(
        src_rows["total"],
        json!(2),
        "the fixture holds two Person annotations: {src_rows}"
    );
    assert_eq!(
        read_identities(&src_rows),
        vec![
            format!("{}/n1", source.docs[0]),
            format!("{}/n1", source.docs[1])
        ],
        "OW-9/OW-14: the source read is in the pinned order (doc ids ascending), not write order; \
         page: {src_rows}"
    );

    let target = Server::spawn().await;
    import_ok(&target.import(&source.wiki, &art).await);

    let restored = plain_json(&target.instances(&source.wiki, "Person").await, 200);
    assert_eq!(
        restored["items"], src_rows["items"],
        "OW-15: the restored rows are the source read's rows, member for member and in order; \
         restored: {restored}, source: {src_rows}"
    );
    assert_eq!(
        restored["total"], src_rows["total"],
        "OW-15: the same number of rows; restored: {restored}"
    );
    assert_eq!(
        read_identities(&restored),
        read_identities(&src_rows),
        "OW-14's pinned order reproduces across the restore; restored: {restored}, source: \
         {src_rows}"
    );

    // The re-export agrees with the read and the artifact's own `counts.instances`.
    let re = target
        .export_page(&source.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    assert_eq!(
        re["counts"]["instances"], art["counts"]["instances"],
        "OW-14: `counts.instances` round-trips; re-export: {re}, artifact: {art}"
    );
    assert_eq!(
        re["counts"]["instances"],
        json!(2),
        "OW-14: the restored wiki holds the two annotations; re-export: {re}"
    );
    let export_rows: Vec<String> = items_of(&re)
        .iter()
        .filter(|i| kind_of(i) == "instance")
        .map(|i| {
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
        export_rows,
        read_identities(&restored),
        "OW-14/OW-9: the export's instance items are the per-wiki read's rows, same set and order; \
         re-export: {re}"
    );
}

// =============================================================================================
// OW-S2b / §14.15 clause 9 — the `dropped` retirement and the skipped kinds
// =============================================================================================

/// **OW-S2b / `AR2-02` / `§14.15 clause 9` / `WI-9`'s stage-3 obligation.**
///
/// A genuine stage-2 artifact carries its annotations as `instance` items. After the stage-3
/// restore, the import did not drop them: `dropped.annotations`/`dropped.instances` are no longer
/// the retired `"skipped-not-restored"` literal (the reading this set asserts is a **count of
/// rows that could not be restored — 0**; absent/`null` is accepted; see the header), and
/// `skipped.kinds` no longer names `instance` (with this artifact nothing is skipped at all).
#[tokio::test]
async fn ow14_ow15_the_dropped_retirement_and_the_skipped_kinds() {
    let source = full_source().await;
    let art = source.page.clone();
    assert!(
        art["counts"]["instances"].as_u64().unwrap_or(0) >= 1
            && items_of(&art).iter().any(|i| kind_of(i) == "instance"),
        "the fixture is a stage-2 artifact: it carries `counts.instances` and `instance` items; \
         artifact: {art}"
    );

    let target = Server::spawn().await;
    let p = import_ok(&target.import(&source.wiki, &art).await);

    assert_dropped_retired(&p);

    assert_eq!(
        p["skipped"]["kinds"],
        json!([]),
        "§14.15 clause 9/OW-S2b: `instance` is a known kind after stage 3 — nothing is skipped \
         on a stage-2 artifact; payload: {p}"
    );
    assert_eq!(
        p["skipped"]["items"],
        json!(0),
        "WI-12: every item in this artifact has a known kind; payload: {p}"
    );

    // The retirement is real, not cosmetic: the rows are there.
    let restored = plain_json(&target.instances(&source.wiki, "Person").await, 200);
    assert_eq!(
        restored["total"],
        json!(2),
        "OW-15: the two annotations landed, which is what makes `dropped.instances` 0 true; \
         read: {restored}"
    );
}

// =============================================================================================
// OW-15 / §5.7 / §10.1 — the round trip is a projection, now including the ontology
// =============================================================================================

/// **OW-15 / M-7 / T-OW-35 / §10.1 as reopened by §5.7.**
///
/// `export → import (fresh store) → export` reproduces the **content projection** — the
/// documents, the facts, the **ontology block's canonical declarations/version/log** and the
/// **instance rows**. The members allowed to differ are named and asserted where observable:
/// **`watermark`** (the target's sequence space; echoed only as `source.watermark`),
/// **`revision`** (restored at 0 — the artifact said 1), **`last_seq`** (the target's own row seq;
/// `FactView` carries none), and **edge `state`** (re-derived; the projection nulls it). The
/// **inert-constraint** difference (a constraint `inert` on the source may create cleanly on the
/// target) is the fifth allowed difference and **cannot be produced from the wire** — the
/// declaration path either creates or refuses — so this cell names it and does not fake it.
#[tokio::test]
async fn ow15_the_round_trip_is_a_projection_including_the_ontology_and_instances() {
    let source = full_source().await;
    let art = source.page.clone();

    let target = Server::spawn().await;
    let p = import_ok(&target.import(&source.wiki, &art).await);
    let re = target
        .export_page(&source.wiki, &format!("limit={LIMIT_MAX}"))
        .await;

    let projected = projection(&art);
    assert!(
        projected["instances"]
            .as_array()
            .map(|i| !i.is_empty())
            .unwrap_or(false),
        "§5.7: the reopened projection includes the instance rows; projection: {projected}"
    );
    assert_eq!(
        projection(&re),
        projected,
        "OW-15/M-7: export → import → export reproduces the content projection (documents, \
         facts, the ontology block's canonical declarations/version/log, and the instance rows); \
         artifact: {art}, re-export: {re}"
    );

    // `watermark` may differ, and the artifact's is carried as provenance only.
    assert_eq!(
        p["source"]["watermark"], art["watermark"],
        "§4.2/WI-5: the artifact's watermark is echoed as `source.watermark`: {p}"
    );

    // `revision` is restored at 0 — the artifact's is history, echoed once.
    let art_revision_max = items_of(&art)
        .iter()
        .filter(|i| kind_of(i) == "document")
        .map(|i| i["document"]["revision"].as_u64().unwrap_or(0))
        .max()
        .unwrap_or(0);
    assert_eq!(
        art_revision_max, 1,
        "the fixture's documents were updated once, so the artifact's revisions are 1: {art}"
    );
    assert_eq!(
        p["source"]["revision_max"],
        json!(art_revision_max),
        "WI-5: the artifact's largest revision travels as `source.revision_max`: {p}"
    );
    for item in items_of(&re) {
        if kind_of(&item) == "document" {
            assert_eq!(
                item["document"]["revision"],
                json!(0),
                "WI-5/§10.1: a restored document is born at revision 0; re-export: {re}"
            );
        }
    }
}

// =============================================================================================
// OW-15 — a duplicate declaration inside the artifact is 400, nothing written
// =============================================================================================

/// **OW-15 / T-OW-39 / WI-12.**
///
/// Two declarations of one key **inside the artifact** are a malformed artifact — `400
/// validation_error`, not a store conflict — and the import writes nothing (no wiki, no per-wiki
/// registry record, no document, no `:Change` row, no counter move): with the store still fresh,
/// the next wiki the allocator mints is `wiki-0`.
#[tokio::test]
async fn ow15_a_duplicate_declaration_inside_the_artifact_is_refused() {
    let source = full_source().await;
    let mut art = source.page.clone();
    let dup = art["ontology"]["node_types"]
        .as_array()
        .and_then(|a| a.first())
        .cloned()
        .expect("the artifact declares a node type");
    art["ontology"]["node_types"]
        .as_array_mut()
        .expect("node_types")
        .push(dup);

    let target = Server::spawn().await;
    let (head_before, _) = target.changes().await;

    let (code, _) = nested_error(&target.import(&source.wiki, &art).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-15: a duplicate declaration inside the artifact is the artifact being malformed \
         (400), never a 409 against the store"
    );

    assert_nothing_written(&target, &source.wiki, &source.docs, head_before).await;
    assert_eq!(
        target.create_wiki("after the refusal").await,
        "wiki-0",
        "INV-WI-1/I1b: the refused import wrote no counter state — the next wiki is the first id"
    );
}

// =============================================================================================
// OW-15 — a reserved name in the artifact is 400, nothing written
// =============================================================================================

/// **OW-15 / T-OW-36 / INV-OW-4.**
///
/// The reservation is store-global (`§3.5`), so an artifact that mints a reserved name — here the
/// storage label `N` — is refused `400 validation_error`, and the refusal is the declaration
/// surface's, not a new one. Nothing lands.
#[tokio::test]
async fn ow15_a_reserved_name_in_the_artifact_is_refused_with_nothing_written() {
    let source = full_source().await;
    let mut art = source.page.clone();
    art["ontology"]["node_types"][0]["name"] = json!("N");

    let target = Server::spawn().await;
    let (head_before, _) = target.changes().await;

    let (code, message) = nested_error(&target.import(&source.wiki, &art).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-15/§3.5: a reserved declaration name is a validation refusal; message: {message}"
    );

    assert_nothing_written(&target, &source.wiki, &source.docs, head_before).await;
    assert_eq!(
        target.wiki_ontology(&source.wiki).await.status,
        404,
        "OW-15: a refused import created no per-wiki registry record for the artifact's wiki"
    );
}

// =============================================================================================
// OW-15 — a wiki-term collision is 400 before any write
// =============================================================================================

/// **OW-15 / T-OW-37 / OW-5.**
///
/// `wiki_term` is recomputed on the target from the restored id; if a **live** wiki already holds
/// that term the import refuses **before** writing. The fixture's artifact id `wiki.1` and the
/// target's `wiki-1` are distinct ids (so WI-2's id precondition passes) whose normalisation is
/// the one term `wiki_1` — the collision this cell exercises. The message must name the
/// collision; this set asserts the **term** (see the header's reading). Nothing is written and
/// the live wiki is untouched.
#[tokio::test]
async fn ow15_a_wiki_term_collision_is_refused_before_any_write() {
    let source = Server::spawn().await;
    let empty = source.create_wiki("empty").await;
    let art = rebrand(
        &source
            .export_page(&empty, &format!("limit={LIMIT_MAX}"))
            .await,
        "wiki.1",
        "collides by term",
    );
    assert!(
        items_of(&art).is_empty(),
        "the fixture artifact is an empty wiki (the collision, not an item, is under test): {art}"
    );

    let target = Server::spawn().await;
    let first = target.create_wiki("first").await;
    let second = target.create_wiki("second").await;
    assert_eq!((first.as_str(), second.as_str()), ("wiki-0", "wiki-1"));
    let live_before = plain_json(&target.wiki_ontology(&second).await, 200);
    assert_eq!(
        live_before["version"],
        json!(0),
        "the target's live wiki reads an empty registry: {live_before}"
    );

    let (head_before, _) = target.changes().await;
    let (code, message) = nested_error(&target.import("wiki.1", &art).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-15: a wiki-term collision is a 400 naming the collision; message: {message}"
    );
    assert!(
        message.contains("wiki_1") || (message.contains("wiki.1") && message.contains("wiki-1")),
        "OW-15/OW-5: the refusal names the collision — both wikis (`wiki.1` and `wiki-1`, which \
         normalise to the one term `wiki_1`) or the shared term itself; message: {message:?}"
    );

    // Nothing was written: the artifact's wiki is absent, and the live wiki is untouched.
    assert_eq!(
        target.wiki_ontology("wiki.1").await.status,
        404,
        "INV-WI-1: the refused import created no wiki `wiki.1`"
    );
    assert_eq!(
        target.get("/wikis/wiki.1/export").await.status,
        404,
        "INV-WI-1: the refused import created no wiki `wiki.1`"
    );
    let live_after = plain_json(&target.wiki_ontology(&second).await, 200);
    assert_eq!(
        live_after, live_before,
        "OW-15: the pre-existing wiki whose term collided is unchanged"
    );
    let (head_after, _) = target.changes().await;
    assert_eq!(
        head_after, head_before,
        "INV-WI-1: the refusal wrote no `:Change` row"
    );
}

// =============================================================================================
// OW-15 — an instance whose type is absent from the block is refused
// =============================================================================================

/// **OW-15 / T-OW-38.**
///
/// An `instance` item whose `type` is not in the artifact's `ontology` block is `400
/// validation_error` with nothing written — the type a restore may write against must be one the
/// artifact carries, because the import's declarations are exactly the block's.
#[tokio::test]
async fn ow15_an_instance_type_absent_from_the_block_is_refused() {
    let source = full_source().await;
    let mut art = source.page.clone();
    let first_instance = art["items"]
        .as_array_mut()
        .expect("items")
        .iter_mut()
        .find(|i| kind_of(i) == "instance")
        .expect("the artifact carries an instance item");
    first_instance["type"] = json!("Ghost");

    let target = Server::spawn().await;
    let (head_before, _) = target.changes().await;
    let (code, _) = nested_error(&target.import(&source.wiki, &art).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-15/T-OW-38: an instance over an undeclared type is a validation refusal"
    );
    assert_nothing_written(&target, &source.wiki, &source.docs, head_before).await;
}

// =============================================================================================
// OW-15 — an instance whose wikiId disagrees with the imported wiki is refused
// =============================================================================================

/// **OW-15 / OW-6.**
///
/// An annotation is the document's wiki's; an `instance` item whose `wikiId` disagrees with the
/// imported wiki is a **foreign annotation**, which OW-6 says cannot be expressed — `400
/// validation_error`, nothing written.
#[tokio::test]
async fn ow15_an_instance_wiki_id_that_disagrees_with_the_imported_wiki_is_refused() {
    let source = full_source().await;
    let mut art = source.page.clone();
    let first_instance = art["items"]
        .as_array_mut()
        .expect("items")
        .iter_mut()
        .find(|i| kind_of(i) == "instance")
        .expect("the artifact carries an instance item");
    first_instance["wikiId"] = json!("wiki-elsewhere");

    let target = Server::spawn().await;
    let (head_before, _) = target.changes().await;
    let (code, _) = nested_error(&target.import(&source.wiki, &art).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-15/OW-6: a foreign annotation is a validation refusal"
    );
    assert_nothing_written(&target, &source.wiki, &source.docs, head_before).await;
}

// =============================================================================================
// OW-15 — an instance identity that does not resolve is refused
// =============================================================================================

/// **OW-15 / INV-WI-1.**
///
/// An `instance` item whose identity does not resolve on the target — its document is not in the
/// artifact, so the import cannot have created it — is `400` with nothing written. The clause's
/// rule is that the identity "resolves on the target (the document is in the artifact and was
/// imported)"; an identity outside that set is a refusal, never a silent skip (which would drop
/// rows the artifact carried) and never a re-point (which would change what the row annotates).
#[tokio::test]
async fn ow15_an_instance_identity_that_does_not_resolve_is_refused() {
    let source = full_source().await;
    let mut art = source.page.clone();
    let first_instance = art["items"]
        .as_array_mut()
        .expect("items")
        .iter_mut()
        .find(|i| kind_of(i) == "instance")
        .expect("the artifact carries an instance item");
    first_instance["identity"]["documentId"] = json!("doc-999999");

    let target = Server::spawn().await;
    let (head_before, _) = target.changes().await;
    let (code, _) = nested_error(&target.import(&source.wiki, &art).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-15: an unresolvable instance identity is a validation refusal"
    );
    assert_nothing_written(&target, &source.wiki, &source.docs, head_before).await;
}

// =============================================================================================
// OW-S2b / AR2-08 — the orphan decision
// =============================================================================================

/// **OW-S2b (`AR2-08`) / OW-15 — the orphan decision, asserted.**
///
/// An annotation whose identity no longer exists still travels (OW-S2b: an orphan is exported as
/// an `instance` item and the block's snapshot reports the wiki `valid:false`), and stage 3 must
/// "**refuse or re-point** it against the target". **Re-point has no contract target** (nothing
/// names where an orphan would be re-pointed), so the only implementable arm is **refuse**:
/// `400 validation_error`, nothing written. This cell builds exactly the wire-reachable form —
/// a genuine export with the document item the instance names **removed**, `counts.documents`
/// adjusted so the truncated-artifact check passes and the instance check is the one that fires.
/// If a future amendment chooses travel-and-flag or re-point, this cell is the one to change and
/// the record must say which.
#[tokio::test]
async fn ow14_ar2_08_an_orphan_instance_is_refused_not_guessed() {
    let source = full_source().await;
    let mut art = source.page.clone();
    let orphan_doc = source.docs[1].clone();

    // Remove the document item the second annotation names; keep the annotation.
    art["items"].as_array_mut().expect("items").retain(|i| {
        !(kind_of(i) == "document" && i["document"]["document_id"] == json!(orphan_doc))
    });
    art["counts"]["documents"] = json!(1);
    assert!(
        items_of(&art).iter().any(|i| {
            kind_of(i) == "instance" && i["identity"]["documentId"] == json!(orphan_doc)
        }),
        "the fixture is an artifact carrying an instance whose document is not in the artifact: \
         {art}"
    );

    let target = Server::spawn().await;
    let (head_before, _) = target.changes().await;
    let (code, _) = nested_error(&target.import(&source.wiki, &art).await, 400);
    assert_eq!(
        code, "validation_error",
        "OW-S2b/AR2-08 + OW-15: an orphan identity is refused (the only arm of \"refuse or \
         re-point\" the record gives a target for), with nothing written"
    );
    assert_nothing_written(
        &target,
        &source.wiki,
        &[source.docs[0].clone()],
        head_before,
    )
    .await;
}

// =============================================================================================
// OW-15 — the version and the provenance are the block's; a fresh restore is `own`
// =============================================================================================

/// **OW-15 / OW-14 / C-1 / WI-9's provenance echo.**
///
/// The restored `version` is the artifact's `version` (again), the artifact's block is echoed as
/// `source.ontology` (provenance, never applied), and a **fresh** restore keeps the provenance it
/// had: every declaration was authored, so no declaration reads `forked:true`, the block's
/// `definitions` is `"own"`, and the re-export recomputes the same marker. `forked:true` is the
/// pre-fork case no served route can produce (the header states it).
#[tokio::test]
async fn ow15_the_restored_version_and_provenance_are_the_blocks_and_own() {
    let source = full_source().await;
    let art = source.page.clone();
    let block = ontology_block(&art).clone();
    assert_eq!(
        block["definitions"],
        json!("own"),
        "C-1/OW-14: a wiki whose declarations were all authored exports `definitions:\"own\"`; \
         block: {block}"
    );

    let target = Server::spawn().await;
    let p = import_ok(&target.import(&source.wiki, &art).await);
    assert_eq!(
        p["source"]["ontology"], block,
        "WI-9/OW-15: the artifact's block is echoed as `source.ontology` — provenance, never \
         applied; payload: {p}"
    );

    let read = plain_json(&target.wiki_ontology(&source.wiki).await, 200);
    assert_eq!(
        read["version"], block["version"],
        "OW-15: the restored version is the block's; read: {read}, block: {block}"
    );
    for family in [
        "nodeTypes",
        "relationshipTypes",
        "properties",
        "constraints",
    ] {
        for d in read[family]
            .as_array()
            .unwrap_or_else(|| panic!("`{family}` is an array: {read}"))
        {
            assert_ne!(
                d.get("forked"),
                Some(&json!(true)),
                "C-1: an authored declaration is never flagged `forked:true`; {family}: {d}"
            );
        }
    }

    let re = target
        .export_page(&source.wiki, &format!("limit={LIMIT_MAX}"))
        .await;
    let reblock = ontology_block(&re);
    assert_eq!(
        reblock["definitions"],
        json!("own"),
        "OW-15: `definitions` is recomputed (not trusted) and stays `own`; re-export: {re}"
    );
}

// =============================================================================================
// WI-4 / WI-14 / WI-15 — nothing else moves; the feed order is the import's
// =============================================================================================

/// **WI-4 / WI-14 / WI-15 / INV-WI-1.**
///
/// A restore into a store that already holds another wiki moves **nothing** of it: its settings
/// record, its document read and its fact page are byte-identical, and its feed rows keep their
/// order. The import's own rows are exactly `1 + documents + facts` in the contract's write order
/// (**`create_wiki`, then one `create_document` per document, then one `create_fact` per fact** —
/// the two annotation writes emit none), each with its own contiguous seq, and the response's
/// `cursor` is the last row's seq (the feed's new head). The artifact is **rebranded** above the
/// target's ids (WI-3), so the id precondition is a fixture matter, not a collision.
#[tokio::test]
async fn wi4_wi14_wi15_the_import_moves_nothing_else_and_the_feed_order_is_the_imports() {
    let source = full_source().await;
    let art = rebrand(&source.page, "wiki-500", "a carried wiki");

    let target = Server::spawn().await;
    let prior = target.create_wiki("prior wiki").await;
    let prior_doc = target.create_document(&prior, "prior notes").await;
    target.with_node(&prior_doc).await;
    target
        .create_fact(&prior, &prior_doc, "prior-fact", "value")
        .await;
    let setting = target
        .declare_setting(
            &prior,
            "target",
            json!({ "template": "# {{title}}", "fences": { "open": "```", "close": "```" } }),
        )
        .await;
    assert_eq!(
        setting.status, 200,
        "fixture declareWikiSetting: {}",
        setting.body
    );

    let settings_before = plain_json(&target.settings_page(&prior).await, 200);
    let doc_before = target.document_result(&prior_doc).await;
    let facts_before = plain_json(&target.facts_page(&prior).await, 200);
    let (head_before, rows_before) = target.changes().await;

    let p = import_ok(&target.import("wiki-500", &art).await);

    // Nothing else moved.
    assert_eq!(
        plain_json(&target.settings_page(&prior).await, 200),
        settings_before,
        "WI-9/OW-17: the import writes no settings record and touches no other wiki's"
    );
    assert_eq!(
        target.document_result(&prior_doc).await,
        doc_before,
        "INV-WI-1: the prior wiki's document is unchanged"
    );
    assert_eq!(
        plain_json(&target.facts_page(&prior).await, 200)["items"],
        facts_before["items"],
        "INV-WI-1: the prior wiki's fact rows are unchanged (the page's `watermark`/`cursor` are \
         the store's sequence space and move with any commit, so they are not content)"
    );
    assert_eq!(
        plain_json(&target.facts_page(&prior).await, 200)["total"],
        facts_before["total"],
        "INV-WI-1: the prior wiki's fact count is unchanged"
    );

    // The feed: one row per record, in the import's order; the cursor is the last row's seq.
    let expected_rows = 1 + items_of(&art)
        .iter()
        .filter(|i| matches!(kind_of(i).as_str(), "document" | "fact"))
        .count() as u64;
    assert_eq!(
        p["rows"],
        json!(expected_rows),
        "WI-14: `rows = 1 + documents + facts` — the two annotation writes emit no row; payload: {p}"
    );
    assert_eq!(
        expected_rows, 4,
        "the fixture carries one wiki, two documents and one fact"
    );

    let (head_after, rows_after) = target.changes().await;
    let cursor = p["cursor"]
        .as_str()
        .expect("WI-14: the response's cursor is the last row's decimal seq")
        .parse::<u64>()
        .expect("a decimal cursor");
    assert_eq!(
        head_after, cursor,
        "WI-14: the response's cursor is the feed's new head; cursor: {cursor}, head: {head_after}"
    );
    assert_eq!(
        cursor,
        head_before + expected_rows,
        "WI-14: the import reserved {expected_rows} contiguous seqs above the prior head \
         ({head_before}); cursor: {cursor}"
    );

    let new_rows: Vec<(u64, String)> = rows_after
        .into_iter()
        .filter(|(c, _)| *c > head_before)
        .collect();
    let kinds: Vec<&str> = new_rows.iter().map(|(_, k)| k.as_str()).collect();
    assert_eq!(
        kinds,
        vec![
            "create_wiki",
            "create_document",
            "create_document",
            "create_fact"
        ],
        "WI-14: the import writes one `create_wiki`, one `create_document` per document and one \
         `create_fact` per fact, in that order — no new kind and no annotation row; rows: \
         {new_rows:?}, prior rows: {rows_before:?}"
    );
    assert_eq!(
        new_rows.iter().map(|(c, _)| *c).collect::<Vec<_>>(),
        (head_before + 1..=head_before + expected_rows).collect::<Vec<_>>(),
        "WI-14: the rows carry contiguous seqs above the prior head: {new_rows:?}"
    );

    // The carried wiki's own ontology and documents landed under the artifact's ids.
    let landed = plain_json(&target.wiki_ontology("wiki-500").await, 200);
    assert_eq!(
        landed["version"],
        ontology_block(&art)["version"],
        "OW-15: the carried wiki's version is the block's; read: {landed}"
    );
    for doc in items_of(&art)
        .iter()
        .filter(|i| kind_of(i) == "document")
        .map(|i| {
            i["document"]["document_id"]
                .as_str()
                .expect("a document id")
        })
    {
        let body = target.document_result(doc).await;
        assert_eq!(
            body["revision"],
            json!(0),
            "WI-5: a restored document is born at revision 0 ({doc}): {body}"
        );
    }
}

// =============================================================================================
// WI-4 / INV-WI-1 / INV-WI-9 — a refusal writes nothing; the retry is a clean first attempt
// =============================================================================================

/// **WI-4 / INV-WI-1 / INV-WI-9.**
///
/// The import is one transaction: a refusal leaves **no** wiki, document, feed row, registry
/// record or counter move, and the *same untampered artifact* then imports as a **clean first
/// attempt** (there is no partial wiki for the id precondition to trip over).
#[tokio::test]
async fn wi4_a_refused_import_writes_nothing_and_the_retry_is_a_clean_attempt() {
    let source = full_source().await;
    let good = source.page.clone();
    let mut bad = good.clone();
    let dup = bad["ontology"]["properties"]
        .as_array()
        .and_then(|a| a.first())
        .cloned()
        .expect("the artifact declares a property");
    bad["ontology"]["properties"]
        .as_array_mut()
        .expect("properties")
        .push(dup);

    let target = Server::spawn().await;
    let (head_before, _) = target.changes().await;

    let (code, _) = nested_error(&target.import(&source.wiki, &bad).await, 400);
    assert_eq!(code, "validation_error");
    assert_nothing_written(&target, &source.wiki, &source.docs, head_before).await;

    // The retry is a clean first attempt: the 400 left nothing for WI-2 to collide with.
    let p = import_ok(&target.import(&source.wiki, &good).await);
    assert_eq!(
        p["rows"],
        json!(4),
        "WI-14: the retry lands the whole wiki (one wiki, two documents, one fact): {p}"
    );
    let read = plain_json(&target.wiki_ontology(&source.wiki).await, 200);
    assert_eq!(
        read["version"],
        json!(6),
        "OW-15: the clean retry restores the block's version; body: {read}"
    );
    assert_eq!(
        plain_json(&target.instances(&source.wiki, "Person").await, 200)["total"],
        json!(2),
        "OW-15: and its two annotations"
    );
}
