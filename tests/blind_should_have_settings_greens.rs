//! Wiki compilation settings — **BLIND-GREENS executable set**.
//!
//! **Author-role:** `blind_test_writer`. No `src/**` file, no `tests/should_have_settings.rs`, and
//! no `docs/specs/engine-wire-contract.md` §14.13 was read while this set was authored. Every
//! expectation is traceable to `docs/specs/wiki-compilation-settings-review.md`: the 33 clauses
//! (`R-1…R-6`, `WCS-1…WCS-9`, `W-1…W-8`, `INV-1…INV-10`), decisions `D-1…D-5`, errata `E2-1…E2-5`
//! (with the `E2-3` 2026-12-23 amendment), and the §11 cell plan. Harness idiom (spawn / hand-over
//! line / HTTP / SSE) is copied from the landed blind spawned-server suites; fixtures are declared
//! through the landed routes. **No assertion is copied from any suite.**
//!
//! **Cells: 26.** Each name carries the clause id(s) it derives from; each body repeats them.
//!
//! **Hermetic.** In-memory boot store only (`GNOSIS_SERVER_STORE_PATH` removed from the child's
//! explicit environment), loopback only, no ambient provider, every spawned child reaped by `Drop`.
//!
//! **A red cell is a finding, never an edit to this file's intent.** The one exception the author
//! reserves is a cell that misreads the record; every such reading is called out in the cell's own
//! comment and in the report.
//!
//! **Readings this set had to choose** (reported as E3 candidates; each is marked on its cell):
//! * **The prompt/contract wording on dots.** The unit brief's shorthand ("`settingKey` and
//!   `schemaId` grammars — dots legal, slash refused") is read as the record reads it: **WCS-2 is
//!   explicit and SETTLED** — `settingKey` = `^[a-z][a-z0-9_-]{0,63}$` (**no dot**; T-3 refuses a
//!   dotted key) and `schemaId` = `^[a-z][a-z0-9._-]{0,63}$` (**dots legal, slash refused**; T-4).
//!   The cells therefore refuse `emerald.compile.target` as a key and accept
//!   `ai.emerald.codegraph` as a schema id.
//! * **`applied` on an applied write.** W-4 pins the no-op shape (`applied: false`); it does not
//!   say whether an applied write carries `applied: true` or omits it (the sibling record family
//!   omits it). The applied helper accepts **absent or `true`** and requires `resultVersion: 2`,
//!   a present non-empty decimal `commitToken`, and the view; the no-op helper requires exactly
//!   `applied: false` and **no** token.
//! * **`counts.total`** is asserted only as *present and numeric* (W-5 names the four members but
//!   does not spell the `total = live + retired` identity for this family, unlike E1-4's); the
//!   page-independence assertions use `live`/`retired`, which W-5 does pin ("`counts` describes
//!   the wiki, not the page").
//! * **Ordering is asserted by identity, not by timestamp parsing.** E2-3's within-key order is
//!   "live first, then tombstones newest-first (`createdAt` desc)"; the cells assert the
//!   **content-hash sequence** of a known declare order (so newest-first is proven without
//!   assuming a timestamp precision or a lexicographic ISO-8601 order), and assert no tie is
//!   manufactured (E2-3's amendment: the third term is a total-order guarantee, not a branch).
//! * **"The token is not the feed cursor"** is asserted in its falsifiable form: the feed head is
//!   **unchanged** across settings writes (so the write occupies no feed position) and the write's
//!   token is **not** the next feed position `head + 1`. The two value spaces are compared only
//!   where a shared counter would differ.
//! * **The `settings` member is refused as absent** with an engine `validation_error` at
//!   `payload.error` (WCS-3 row 4), which is deliberately *not* the `schemaVersion` layer split
//!   (row 3 / E2-2): the two absences have different shapes and the cells pin both.
//! * **A trailing hyphen is LEGAL in a `settingKey`.** `^[a-z][a-z0-9_-]{0,63}$` puts `-` in the
//!   *tail* class, so `trailing-` is a well-formed key. This set's first draft refused it and the
//!   wire corrected the cell; it is now asserted **accepted**, and the refusal list carries a note
//!   so the next reader does not re-derive the same misreading. (Reported as an E3 candidate: the
//!   clause's prose says "hyphen and underscore legal" without naming the trailing position.)
//! * **An escaped spelling of a repeated member name is a duplicate.** WCS-3 row 9's check is on
//!   the **decoded** member name, so `{"dup":1,"\u0064up":2}` is refused exactly like
//!   `{"dup":1,"dup":2}`. The clause says "a repeated name in the JSON text"; that it survives
//!   escaping is the reading this cell pins (the wire agrees).
//! * **The INV-10 cell's observation set is bounded below** (`>= 3` pages while 20 replaces
//!   commit), so the "no observed page is settingless" claim cannot pass vacuously on an empty
//!   read set.

use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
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

/// WCS-6 / D-2: the live cap and the canonical byte cap.
const LIVE_CAP: u64 = 16;
const BYTE_CAP: usize = 8192;

/// WCS-9 item 4: the two golden vectors.
const GOLDEN_SCHEMA_ID: &str = "emerald-code-graph";
const GOLDEN_HASH: &str = "b0fcf23a292b85d9";
const GOLDEN_EMPTY_HASH: &str = "d4fd71564a2ea637";

/// The placeholder the raw-body builder splices a hand-written `settings` text into.
const SETTINGS_PLACEHOLDER: &str = "@@SETTINGS@@";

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

/// W-2's declaring `args` — the **closed** seven-member set.
fn declare_args(wiki: &str, key: &str, schema_id: &str, version: Value, settings: Value) -> Value {
    json!({
        "caller": "user:alice",
        "wikiId": wiki,
        "settingKey": key,
        "schemaId": schema_id,
        "schemaVersion": version,
        "settings": settings,
        "authorship": authorship(),
    })
}

/// The golden schema's declaring args, at version 1.
fn golden_args(wiki: &str, key: &str, settings: Value) -> Value {
    declare_args(wiki, key, GOLDEN_SCHEMA_ID, json!(1), settings)
}

/// W-8's retiring `args` — the closed three-member set.
fn retire_args(wiki: &str) -> Value {
    json!({
        "caller": "user:alice",
        "wikiId": wiki,
        "authorship": authorship(),
    })
}

/// A declaring body whose `settings` member is **hand-written JSON text**, so a duplicate member
/// name (and its escaped spelling) survives to the wire — `serde_json::Value` cannot carry one.
fn declare_body_with_raw_settings(args: &Value, settings_text: &str) -> String {
    let mut args = args.clone();
    args["settings"] = json!(SETTINGS_PLACEHOLDER);
    let body = serde_json::to_string(&envelope("declareWikiSetting", args)).expect("a JSON body");
    let spliced = body.replace(&format!("\"{SETTINGS_PLACEHOLDER}\""), settings_text);
    assert_ne!(spliced, body, "the placeholder must have been present");
    spliced
}

/// The smallest graph the CRUD family accepts: one content node, its doc-head and its doc-end
/// (the store's own "exactly one doc-head and one doc-end" shape).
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
        let text = resp.text().await.unwrap_or_default();
        Ok(Resp { status, body: text })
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

    async fn post_raw(&self, path: &str, raw: &str) -> Resp {
        self.send(reqwest::Method::POST, path, Some(raw.to_string()))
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

    /// Fixture: a document at a non-zero revision (`base_revision` 0 ⇒ the store's revision 1).
    async fn touch_document(&self, doc: &str, base_revision: u64) -> Resp {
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
        self.post(&format!("/documents/{doc}/update"), &body).await
    }

    /// R-3 / §3.3: the document read is a **GET carrying its id in the F2 body**.
    async fn document_snapshot(&self, doc: &str) -> Value {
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
            "R-3: the document read is 200; body: {}",
            r.body
        );
        r.json()["payload"]["result"].clone()
    }

    // -- the settings surface (W-1) -----------------------------------------------------------

    async fn declare(&self, wiki: &str, key: &str, settings: Value) -> Resp {
        let body = envelope("declareWikiSetting", golden_args(wiki, key, settings));
        self.post(&format!("/wikis/{wiki}/settings"), &body).await
    }

    async fn declare_as(
        &self,
        wiki: &str,
        key: &str,
        schema_id: &str,
        version: Value,
        settings: Value,
    ) -> Resp {
        let body = envelope(
            "declareWikiSetting",
            declare_args(wiki, key, schema_id, version, settings),
        );
        self.post(&format!("/wikis/{wiki}/settings"), &body).await
    }

    async fn declare_with_args(&self, wiki: &str, args: Value) -> Resp {
        self.post(
            &format!("/wikis/{wiki}/settings"),
            &envelope("declareWikiSetting", args),
        )
        .await
    }

    async fn retire(&self, wiki: &str, key: &str) -> Resp {
        self.post(
            &format!("/wikis/{wiki}/settings/{key}/retire"),
            &envelope("retireWikiSetting", retire_args(wiki)),
        )
        .await
    }

    async fn retire_with_args(&self, wiki: &str, key: &str, args: Value) -> Resp {
        self.post(
            &format!("/wikis/{wiki}/settings/{key}/retire"),
            &envelope("retireWikiSetting", args),
        )
        .await
    }

    async fn list(&self, wiki: &str, query: &str) -> Resp {
        let sep = if query.is_empty() { "" } else { "?" };
        self.get(&format!("/wikis/{wiki}/settings{sep}{query}"))
            .await
    }

    async fn page(&self, wiki: &str, query: &str) -> Value {
        list_page(&self.list(wiki, query).await)
    }

    /// `GET /changes?since=0` → `(head, [(cursor, kind), …])`. The feed is a subscription that
    /// never ends, so this reads its first chunk (the retained tail is framed eagerly).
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
}

struct Resp {
    status: u16,
    body: String,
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

/// W-3 / L-1: an **engine** refusal is `payload.error = {code, message}` inside the F2 envelope
/// and there is **no** root `code`.
fn engine_error(r: &Resp, status: u16) -> (String, String) {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    assert!(
        v.get("code").is_none(),
        "W-3: an engine refusal must NOT carry a root `code`; body: {}",
        r.body
    );
    let e = v
        .pointer("/payload/error")
        .unwrap_or_else(|| panic!("W-3: expected payload.error; body: {}", r.body));
    let code = e
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("payload.error.code; body: {}", r.body))
        .to_string();
    let message = e
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("payload.error.message; body: {}", r.body))
        .to_string();
    (code, message)
}

/// W-3 / L-1: a **transport** refusal is the bare top-level `{code, message}` — with **no
/// envelope at all** — and there is no `payload.error`.
fn transport_error(r: &Resp, status: u16) -> (String, String) {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    assert!(
        v.pointer("/payload/error").is_none(),
        "L-1: a transport refusal must NOT be nested at payload.error; body: {}",
        r.body
    );
    assert!(
        v.get("payload").is_none(),
        "L-1: a transport refusal carries no envelope at all; body: {}",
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

/// W-5: a **plain-JSON list** has no envelope to nest in, so its refusal is the top-level
/// `{code, message}` (the landed paged-read convention W-3 cites) — and never `payload.error`.
fn read_error(r: &Resp, status: u16) -> (String, String) {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    assert!(
        v.pointer("/payload/error").is_none(),
        "W-3: a list-read refusal is top-level, not nested at payload.error; body: {}",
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

/// WCS-3: a structural refusal is `validation_error` and its message **names** the field/path.
fn validation_naming(r: &Resp, needles: &[&str]) {
    let (code, message) = engine_error(r, 400);
    assert_eq!(
        code, "validation_error",
        "WCS-3: a structural refusal is `validation_error`; body: {}",
        r.body
    );
    names(&message, needles, &r.body);
}

fn names(message: &str, needles: &[&str], body: &str) {
    let lower = message.to_lowercase();
    assert!(
        needles.iter().any(|n| lower.contains(&n.to_lowercase())),
        "the refusal must name {needles:?}; got {message:?} — body: {body}"
    );
}

/// W-2 / W-4: an applied write is the F2 envelope with `resultVersion: 2`, a present non-empty
/// decimal `commitToken`, the view as `result`, and no `failedOp`.
fn applied(r: &Resp) -> Value {
    assert_eq!(
        r.status, 200,
        "expected an applied 200; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    let p = &v["payload"];
    assert_eq!(
        p["resultVersion"], 2,
        "W-2: the applied shape carries resultVersion:2; body: {}",
        r.body
    );
    assert!(
        p.get("failedOp").is_none(),
        "W-3: `failedOp` is batch-only; body: {}",
        r.body
    );
    match p.get("applied") {
        None | Some(Value::Bool(true)) => {}
        other => panic!(
            "W-4: an applied write is not `applied:false`; got {other:?}: {}",
            r.body
        ),
    }
    commit_token(r);
    assert!(
        p.get("result").is_some_and(Value::is_object),
        "W-2: `result` must be the WikiSetting view; body: {}",
        r.body
    );
    p["result"].clone()
}

/// W-4: the identical live re-declare is `200 { …, applied:false }` with **no** token.
fn noop(r: &Resp) -> Value {
    assert_eq!(
        r.status, 200,
        "expected a 200 no-op; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    let p = &v["payload"];
    assert_eq!(
        p["applied"], false,
        "W-4: an identical live re-declare is `applied:false`; body: {}",
        r.body
    );
    assert!(
        p.get("commitToken").is_none(),
        "W-4: a no-op returns no token; body: {}",
        r.body
    );
    assert!(
        p.get("result").is_some_and(Value::is_object),
        "W-4: the no-op carries the view; body: {}",
        r.body
    );
    p["result"].clone()
}

fn commit_token(r: &Resp) -> String {
    let v = r.json();
    match v.pointer("/payload/commitToken") {
        Some(Value::String(s)) if !s.is_empty() => s.clone(),
        other => panic!(
            "W-2/W-4: a present decimal commitToken was expected; got {other:?}: {}",
            r.body
        ),
    }
}

/// WCS-9 item 3: `contentHash` is **16 lower-case hex** (FNV-1a 64).
fn assert_hash16(h: &str) {
    assert_eq!(h.len(), 16, "WCS-9: the hash is 16 hex digits; got {h:?}");
    assert!(
        h.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "WCS-9: the hash is lower-case hex; got {h:?}"
    );
}

fn hash_of(row: &Value) -> String {
    let h = row["contentHash"]
        .as_str()
        .unwrap_or_else(|| panic!("WCS-9: a row carries contentHash: {row}"))
        .to_string();
    assert_hash16(&h);
    h
}

/// §4.1's field set, plus the identity and the type of each member.
fn assert_setting_view(row: &Value, wiki: &str, key: &str) {
    for field in [
        "wikiId",
        "settingKey",
        "schemaId",
        "schemaVersion",
        "settings",
        "authorship",
        "caller",
        "createdAt",
        "retiredAt",
        "retiredBy",
        "contentHash",
    ] {
        assert!(
            row.get(field).is_some(),
            "§4.1: the WikiSetting view carries `{field}`; row: {row}"
        );
    }
    assert_eq!(row["wikiId"], json!(wiki), "§4.1: wikiId; row: {row}");
    assert_eq!(
        row["settingKey"],
        json!(key),
        "§4.1: settingKey; row: {row}"
    );
    assert!(
        row["schemaVersion"].as_u64().is_some() || row["schemaVersion"].as_i64().is_some(),
        "§4.1: schemaVersion is an integer; row: {row}"
    );
    assert!(
        row["settings"].is_object(),
        "WCS-3 row 4: settings is an object; row: {row}"
    );
    assert!(
        row["authorship"]["source"].is_string() && row["authorship"]["authority"].is_string(),
        "WCS-8: authorship is the A1 `{{source, authority}}` record; row: {row}"
    );
    assert_eq!(
        row["caller"],
        json!("user:alice"),
        "WCS-8: the caller is recorded; row: {row}"
    );
    assert!(
        row["createdAt"].is_string(),
        "WCS-8: createdAt is a timestamp; row: {row}"
    );
    assert!(
        row["retiredAt"].is_null() || row["retiredAt"].is_string(),
        "§4.1: retiredAt is present-and-null or a timestamp; row: {row}"
    );
    assert!(
        row["retiredBy"].is_null() || row["retiredBy"].is_object(),
        "§4.1: retiredBy is present-and-null or an A1 record; row: {row}"
    );
    assert_hash16(
        row["contentHash"]
            .as_str()
            .unwrap_or_else(|| panic!("§4.1: contentHash is a string; row: {row}")),
    );
}

/// W-5: the list is a plain JSON page carrying `settings`, `counts` and `integrity.duplicateKeys`.
fn list_page(r: &Resp) -> Value {
    assert_eq!(r.status, 200, "the list is 200; body: {}", r.body);
    let v = r.json();
    assert!(
        v.get("settings").is_some_and(Value::is_array),
        "W-5: the page carries a `settings` array; body: {}",
        r.body
    );
    let counts = v
        .get("counts")
        .unwrap_or_else(|| panic!("W-5: the page carries `counts`; body: {}", r.body));
    for field in ["live", "retired", "cap", "total"] {
        assert!(
            counts.get(field).is_some_and(Value::is_u64),
            "W-5: `counts.{field}` is an integer; body: {}",
            r.body
        );
    }
    assert_eq!(
        counts["cap"],
        json!(LIVE_CAP),
        "WCS-6/D-2: `counts.cap` is the 16-live cap; body: {}",
        r.body
    );
    assert!(
        v.pointer("/integrity/duplicateKeys").is_some(),
        "W-5: the page carries `integrity.duplicateKeys`; body: {}",
        r.body
    );
    v
}

fn rows(page: &Value) -> Vec<Value> {
    page["settings"]
        .as_array()
        .unwrap_or_else(|| panic!("W-5: `settings` must be an array: {page}"))
        .clone()
}

fn live_count(page: &Value) -> u64 {
    page["counts"]["live"].as_u64().expect("counts.live")
}

fn retired_count(page: &Value) -> u64 {
    page["counts"]["retired"].as_u64().expect("counts.retired")
}

fn is_live(row: &Value) -> bool {
    row["retiredAt"].is_null() && row["retiredBy"].is_null()
}

fn find_live<'a>(listed: &'a [Value], key: &str) -> &'a Value {
    listed
        .iter()
        .find(|r| r["settingKey"] == json!(key) && is_live(r))
        .unwrap_or_else(|| panic!("no live row for {key:?} in: {listed:#?}"))
}

/// R-3 / §3.3: the Document body's `revision`.
fn revision_of(doc_body: &Value) -> u64 {
    doc_body
        .get("revision")
        .and_then(Value::as_u64)
        .or_else(|| {
            doc_body
                .pointer("/document/revision")
                .and_then(Value::as_u64)
        })
        .unwrap_or_else(|| panic!("§3.3: the Document body carries `revision`: {doc_body}"))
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

// =============================================================================================
// WCS-1 / WCS-7 / WCS-8 / §4.1 — the round trip and the served field set
// =============================================================================================

/// **WCS-1, WCS-7 item 1, WCS-8, §4.1.** A declare is served back through the list with **every**
/// §4.1 member: the identity `(wikiId, settingKey)`, the consumer's `schemaId`/`schemaVersion`, the
/// `settings` object **value-equal** to the authored one (nested objects, an array, a non-BMP
/// string, an escaped quote, an unknown-by-anyone key and an empty object), the `authorship` A1
/// record and the `caller` recorded verbatim, `createdAt` set, `retiredAt`/`retiredBy`
/// present-and-null, and a 16-hex `contentHash`. Nothing is pruned and nothing is added.
#[tokio::test]
async fn wcs1_wcs7_wcs8_a_declared_setting_round_trips_and_the_view_carries_the_field_set() {
    let w = world("settings-redeclare").await;
    let s = &w.srv;

    let authored = json!({
        "template": "# {{title}}",
        "fences": { "open": "```", "close": "```", "lang": null },
        "numbering": { "scheme": "decimal", "start": 1, "levels": [1, 2, 3] },
        "front_matter": {},
        "sigil": "🚀",
        "quoted": "say \"hi\"\n",
        "unknown_by_anyone": { "deep": [ { "x": 1.5 }, null, true ] }
    });

    let declared = applied(&s.declare(&w.wiki, "target", authored.clone()).await);
    assert_setting_view(&declared, &w.wiki, "target");
    assert_eq!(
        declared["schemaId"],
        json!(GOLDEN_SCHEMA_ID),
        "§4.1: the consumer's schemaId is served: {declared}"
    );
    assert_eq!(
        declared["schemaVersion"],
        json!(1),
        "§4.1: the consumer's schemaVersion is served as an integer: {declared}"
    );
    assert_eq!(
        declared["settings"], authored,
        "WCS-7 item 1: the settings value is returned equal to the authored one: {declared}"
    );
    assert_eq!(
        declared["authorship"],
        authorship(),
        "WCS-8: the A1 record is stored verbatim: {declared}"
    );

    let page = s.page(&w.wiki, "").await;
    assert_eq!(live_count(&page), 1, "WCS-1: one live row: {page}");
    let listed = rows(&page);
    assert_eq!(
        listed.len(),
        1,
        "WCS-5: the default page is live-only: {page}"
    );
    let row = &listed[0];
    assert_setting_view(row, &w.wiki, "target");
    assert_eq!(
        row["settings"], authored,
        "WCS-7 item 1: the list serves the same value: {row}"
    );
    assert_eq!(
        row["authorship"],
        authored_authorship(&declared),
        "WCS-8: the declare view and the list row record the same authorship: {row}"
    );
    assert_eq!(
        hash_of(row),
        hash_of(&declared),
        "WCS-9: the row's hash is the declare's hash: {row}"
    );
    assert!(
        row["retiredAt"].is_null() && row["retiredBy"].is_null(),
        "WCS-5/§4.1: a live row is present-and-null on both retirement members: {row}"
    );
    assert_eq!(
        page.pointer("/integrity/duplicateKeys"),
        Some(&json!(0)),
        "W-5: one live row per key is conforming: {page}"
    );
}

fn authored_authorship(v: &Value) -> Value {
    v["authorship"].clone()
}

// =============================================================================================
// WCS-9 — the canonical form
// =============================================================================================

/// **WCS-9 item 2 / WCS-7 item 2 / §4.7.** The canonical form is what is hashed and what is
/// served, so a **member-order permutation** of the same object (and a whitespace-only variant)
/// re-declared over the live key is `200 applied:false`: same `contentHash`, no token, no
/// tombstone. This is the order-insensitive idempotency WCS-7 item 2 exists to give.
#[tokio::test]
async fn wcs9_a_key_order_permutation_of_the_same_object_is_applied_false() {
    let w = world("settings-permutation").await;
    let s = &w.srv;
    let path = format!("/wikis/{}/settings", w.wiki);

    let first = applied(
        &s.post_raw(
            &path,
            &declare_body_with_raw_settings(
                &golden_args(&w.wiki, "target", json!(null)),
                r##"{"b":2,"a":1,"template":"# {{title}}"}"##,
            ),
        )
        .await,
    );
    let hash = hash_of(&first);

    // A different member order: same value, same canonical form ⇒ applied:false.
    let reordered = noop(
        &s.post_raw(
            &path,
            &declare_body_with_raw_settings(
                &golden_args(&w.wiki, "target", json!(null)),
                r##"{"template":"# {{title}}","a":1,"b":2}"##,
            ),
        )
        .await,
    );
    assert_eq!(
        hash_of(&reordered),
        hash,
        "WCS-9: the canonical form is what is hashed — order cannot move it: {reordered}"
    );

    // Whitespace only: the same canonical form again.
    let spaced = noop(
        &s.post_raw(
            &path,
            &declare_body_with_raw_settings(
                &golden_args(&w.wiki, "target", json!(null)),
                "{ \"a\" : 1 , \"b\" : 2 , \"template\" : \"# {{title}}\" }",
            ),
        )
        .await,
    );
    assert_eq!(
        hash_of(&spaced),
        hash,
        "WCS-9: insignificant whitespace cannot move the hash: {spaced}"
    );

    let page = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(
        rows(&page).len(),
        1,
        "WCS-5: two no-ops add no tombstone: {page}"
    );
    assert_eq!(retired_count(&page), 0, "{page}");
    assert_eq!(live_count(&page), 1, "{page}");
}

/// **WCS-9 items 2-4 (T-19).** The pinned golden vectors reproduce **from the wire**: the authored
/// (unsorted) golden object hashes to `b0fcf23a292b85d9` and the empty object to
/// `d4fd71564a2ea637`; the served bytes carry the solidus unescaped and the emoji as raw UTF-8;
/// and re-declaring the **served** value is `applied:false` (canonicalisation is a fixed point).
#[tokio::test]
async fn wcs9_the_golden_vectors_hash_from_the_wire() {
    let w = world("settings-golden").await;
    let s = &w.srv;

    let golden = json!({
        "template": "# {{title}}",
        "path": "a/b",
        "heading_start": 2,
        "ratio": 0.5,
        "sigil": "🚀",
    });
    let declared = applied(&s.declare(&w.wiki, "target", golden.clone()).await);
    assert_eq!(
        hash_of(&declared),
        GOLDEN_HASH,
        "WCS-9 item 4: the golden object's contentHash is pinned: {declared}"
    );
    assert_eq!(
        declared["settings"]["sigil"],
        json!("🚀"),
        "WCS-9 item 2: the non-BMP string is value-faithful: {declared}"
    );
    assert_eq!(
        declared["settings"]["ratio"],
        json!(0.5),
        "WCS-9 item 2: 0.5 stays a fractional number: {declared}"
    );
    assert_eq!(
        declared["settings"]["heading_start"],
        json!(2),
        "WCS-9 item 2: 2 stays an integer: {declared}"
    );

    // The wire bytes: raw UTF-8 emoji, no escaped solidus, no `\u`-escaped emoji.
    let page = s.list(&w.wiki, "").await;
    assert!(
        page.body.contains('🚀'),
        "WCS-9 item 2: the served bytes carry the emoji raw: {}",
        page.body
    );
    assert!(
        !page.body.contains("\\/"),
        "WCS-9 item 2: the solidus is NOT escaped: {}",
        page.body
    );
    assert!(
        !page.body.contains("\\ud83d") && !page.body.contains("\\uD83D"),
        "WCS-9 item 2: a non-BMP char is never a surrogate pair: {}",
        page.body
    );

    // The degenerate vector: the empty object.
    let empty = applied(&s.declare(&w.wiki, "empty", json!({})).await);
    assert_eq!(
        hash_of(&empty),
        GOLDEN_EMPTY_HASH,
        "WCS-9 item 4: the empty object's contentHash is pinned: {empty}"
    );
    assert_eq!(
        empty["settings"],
        json!({}),
        "WCS-3 row 4 / INV-6: an authored `{{}}` is stored as `{{}}`: {empty}"
    );

    // The fixed point: re-declaring the SERVED value is a no-op.
    let served = declared["settings"].clone();
    let again = noop(&s.declare(&w.wiki, "target", served).await);
    assert_eq!(
        hash_of(&again),
        GOLDEN_HASH,
        "WCS-9/PW-6: canonicalisation is a fixed point: {again}"
    );
}

// =============================================================================================
// WCS-2 — the grammars
// =============================================================================================

/// **WCS-2 (SETTLED), WCS-3 row 1, T-3.** `settingKey` is `^[a-z][a-z0-9_-]{0,63}$`: upper-case,
/// a leading digit, 65 bytes, empty, a **dot** (the namespace belongs in `schemaId`), a space and a
/// non-ASCII key are each `400 validation_error` naming the field, and none of them is written.
#[tokio::test]
async fn wcs2_the_setting_key_grammar_dots_and_uppercase_are_refused() {
    let w = world("settings-key-grammar").await;
    let s = &w.srv;

    let long = "a".repeat(65);
    for bad in [
        "Target",
        "1target",
        long.as_str(),
        "",
        "emerald.compile.target",
        "with space",
        "ключ",
        // NB: a trailing hyphen is NOT refused — the grammar's tail class is [a-z0-9_-].
    ] {
        let r = s.declare(&w.wiki, bad, json!({ "v": 1 })).await;
        validation_naming(&r, &["settingKey", "setting_key", "key"]);
    }

    let page = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(
        rows(&page).len(),
        0,
        "WCS-3: no refused key may leave a row (T-16): {page}"
    );

    // The grammar's own edges: one byte, hyphens (leading inside the tail and trailing), an
    // underscore, digits and exactly 64 bytes are all legal.
    let ok = applied(&s.declare(&w.wiki, "a-1_b", json!({ "v": 1 })).await);
    assert_eq!(ok["settingKey"], json!("a-1_b"), "{ok}");
    let ok64 = applied(&s.declare(&w.wiki, &"b".repeat(64), json!({ "v": 2 })).await);
    assert_eq!(ok64["settingKey"], json!("b".repeat(64)), "{ok64}");
    let trailing = applied(&s.declare(&w.wiki, "trailing-", json!({ "v": 3 })).await);
    assert_eq!(
        trailing["settingKey"],
        json!("trailing-"),
        "WCS-2: the tail class [a-z0-9_-] admits a trailing hyphen: {trailing}"
    );
    assert_eq!(
        live_count(&s.page(&w.wiki, "").await),
        3,
        "three keys are live"
    );
}

/// **WCS-2 (D-1), WCS-3 row 2, T-4.** `schemaId` is `^[a-z][a-z0-9._-]{0,63}$`: a **dotted**
/// reverse-domain id is legal, a **slash** (the versioned spelling the decomposition exists to
/// refuse) is not; upper-case, a leading digit and 65 bytes are refused naming the field.
#[tokio::test]
async fn wcs2_the_schema_id_grammar_dots_legal_slash_refused() {
    let w = world("settings-schema-grammar").await;
    let s = &w.srv;

    let dotted = applied(
        &s.declare_as(
            &w.wiki,
            "dotted",
            "ai.emerald.codegraph",
            json!(3),
            json!({ "v": 1 }),
        )
        .await,
    );
    assert_eq!(
        dotted["schemaId"],
        json!("ai.emerald.codegraph"),
        "WCS-2/D-1: dots are legal in schemaId: {dotted}"
    );
    assert_eq!(
        dotted["schemaVersion"],
        json!(3),
        "WCS-2: the version is the decomposed integer: {dotted}"
    );

    let long = "a".repeat(65);
    for bad in [
        "emerald-code-graph/1",
        "Emerald",
        "9emerald",
        long.as_str(),
        "",
        "emerald-code-graph/",
    ] {
        let r = s
            .declare_as(&w.wiki, "bad-schema", bad, json!(1), json!({ "v": 1 }))
            .await;
        validation_naming(&r, &["schemaId", "schema_id"]);
    }

    let page = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(
        rows(&page).len(),
        1,
        "WCS-3: only the dotted id landed (T-16): {page}"
    );
    assert_eq!(
        find_live(&rows(&page), "dotted")["schemaId"],
        json!("ai.emerald.codegraph"),
        "{page}"
    );
}

// =============================================================================================
// WCS-3 — the structural checks
// =============================================================================================

/// **WCS-3 row 4, INV-6, T-5.** `settings` must be present and a JSON object: an array, a string,
/// a number, a boolean, `null` and an **absent** member are each `400 validation_error` at
/// `payload.error`, and **`{}` is never substituted** — the wiki still holds no row.
#[tokio::test]
async fn wcs3_row4_settings_must_be_a_json_object() {
    let w = world("settings-not-object").await;
    let s = &w.srv;

    for bad in [
        json!([1, 2, 3]),
        json!("a string"),
        json!(7),
        json!(true),
        json!(null),
        json!(0.5),
    ] {
        let r = s.declare(&w.wiki, "target", bad.clone()).await;
        validation_naming(&r, &["settings"]);
    }

    // The absent member: still an ENGINE refusal (row 4), unlike an absent `schemaVersion`.
    let mut absent = golden_args(&w.wiki, "target", json!({ "v": 1 }));
    absent.as_object_mut().unwrap().remove("settings");
    let r = s.declare_with_args(&w.wiki, absent).await;
    validation_naming(&r, &["settings"]);

    let page = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(
        rows(&page).len(),
        0,
        "INV-6: a refused settings value writes nothing — no `{{}}` default: {page}"
    );
    assert_eq!(live_count(&page), 0, "{page}");
}

/// **WCS-3 row 5 / WCS-6 / D-2, T-6.** The cap is measured on the **canonical** form: a settings
/// object whose canonical serialisation is exactly **8192** bytes is accepted, and one of **8193**
/// is `400 validation_error` whose message names **both** numbers — with no write.
#[tokio::test]
async fn wcs3_row5_the_eight_kib_boundary_is_8192_in_8193_out() {
    let w = world("settings-byte-cap").await;
    let s = &w.srv;

    // `{"k":"aaa…"}`: 5 (the `{"k":` prefix) + 8186 (the quoted value) + 1 (`}`) = 8192.
    let at_cap = json!({ "k": "a".repeat(BYTE_CAP - 8) });
    let landed = applied(&s.declare(&w.wiki, "target", at_cap.clone()).await);
    assert_eq!(
        landed["settings"]["k"].as_str().map(str::len),
        Some(BYTE_CAP - 8),
        "WCS-3 row 5: the 8192-byte object is stored: {landed}"
    );

    let over_cap = json!({ "k": "a".repeat(BYTE_CAP - 7) });
    let r = s.declare(&w.wiki, "target", over_cap).await;
    let (code, message) = engine_error(&r, 400);
    assert_eq!(code, "validation_error", "WCS-3 row 5: over-cap is a 400");
    assert!(
        message.contains("8193"),
        "WCS-3 row 5: the message names the measured size; got {message:?}"
    );
    assert!(
        message.contains("8192"),
        "WCS-3 row 5: the message names the cap; got {message:?}"
    );

    let page = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(
        rows(&page).len(),
        1,
        "WCS-3 row 5: a refused value writes nothing (T-16): {page}"
    );
    assert_eq!(
        find_live(&rows(&page), "target")["settings"]["k"]
            .as_str()
            .map(str::len),
        Some(BYTE_CAP - 8),
        "the stored value is still the accepted one: {page}"
    );
}

/// **WCS-3 row 3, E2-2, W-3, L-1, T-15.** The two `schemaVersion` failure shapes are split by
/// layer: an **ABSENT** member is the transport's **bare top-level `400 invalid_envelope`** (no
/// envelope at all), while a **PRESENT** value outside `[1, 2^31−1]` (or not an integer) is the
/// engine's `validation_error` at `payload.error`. Both bounds are inclusive.
#[tokio::test]
async fn wcs3_row3_e2_2_an_absent_schema_version_is_a_bare_invalid_envelope() {
    let w = world("settings-schema-version").await;
    let s = &w.srv;

    let mut absent = golden_args(&w.wiki, "target", json!({ "v": 1 }));
    absent.as_object_mut().unwrap().remove("schemaVersion");
    let r = s.declare_with_args(&w.wiki, absent).await;
    let (code, _) = transport_error(&r, 400);
    assert_eq!(
        code, "invalid_envelope",
        "E2-2: an absent schemaVersion is the transport's refusal; body: {}",
        r.body
    );

    for bad in [
        json!(0),
        json!(-1),
        json!(2147483648i64),
        json!(1.5),
        json!("1"),
    ] {
        let r = s
            .declare_as(
                &w.wiki,
                "target",
                GOLDEN_SCHEMA_ID,
                bad.clone(),
                json!({ "v": 1 }),
            )
            .await;
        validation_naming(&r, &["schemaVersion", "schema_version"]);
    }

    let page = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(
        rows(&page).len(),
        0,
        "WCS-3 row 3: no refusal may leave a row (T-16): {page}"
    );

    // The bounds are inclusive: 1 and 2^31−1 both land.
    applied(
        &s.declare_as(
            &w.wiki,
            "low",
            GOLDEN_SCHEMA_ID,
            json!(1),
            json!({ "v": 1 }),
        )
        .await,
    );
    let high = applied(
        &s.declare_as(
            &w.wiki,
            "high",
            GOLDEN_SCHEMA_ID,
            json!(2147483647i64),
            json!({ "v": 1 }),
        )
        .await,
    );
    assert_eq!(
        high["schemaVersion"],
        json!(2147483647i64),
        "WCS-2: 2^31−1 is representable and accepted: {high}"
    );
}

/// **WCS-3 row 9 (M-1), WCS-7 item 1, T-17.** A duplicate member name is a well-formedness refusal
/// at any level — including an **escaped spelling of the same name** (which decodes to it) — while
/// **two sibling objects each carrying the same member** are legal, because neither object repeats
/// a name. The refused declares write nothing; the accepted one round-trips both members.
#[tokio::test]
async fn wcs3_row9_a_duplicate_member_name_is_refused_including_its_escaped_spelling() {
    let w = world("settings-duplicate-members").await;
    let s = &w.srv;
    let path = format!("/wikis/{}/settings", w.wiki);

    for (key, text) in [
        ("top", r#"{"dup":1,"dup":2}"#),
        // The same name spelled with a JSON escape: it decodes to `dup`, so it is a duplicate.
        ("escaped", r#"{"dup":1,"\u0064up":2}"#),
        ("nested", r#"{"outer":{"dup":1,"dup":2}}"#),
    ] {
        let r = s
            .post_raw(
                &path,
                &declare_body_with_raw_settings(&golden_args(&w.wiki, key, json!(null)), text),
            )
            .await;
        let (code, message) = engine_error(&r, 400);
        assert_eq!(
            code, "validation_error",
            "WCS-3 row 9: a duplicate member name ({key}) is a 400; body: {}",
            r.body
        );
        names(&message, &["dup"], &r.body);
    }

    let refused = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(
        rows(&refused).len(),
        0,
        "WCS-3 row 9: the refusals left no row (T-17): {refused}"
    );

    // Two SIBLING objects with the same member name: legal, and both survive.
    let siblings = r#"{"left":{"dup":1},"right":{"dup":2}}"#;
    let accepted = applied(
        &s.post_raw(
            &path,
            &declare_body_with_raw_settings(
                &golden_args(&w.wiki, "siblings", json!(null)),
                siblings,
            ),
        )
        .await,
    );
    assert_eq!(
        accepted["settings"],
        json!({ "left": { "dup": 1 }, "right": { "dup": 2 } }),
        "WCS-7 item 1: a sibling member name is preserved on both sides: {accepted}"
    );
    let page = s.page(&w.wiki, "").await;
    assert_eq!(live_count(&page), 1, "{page}");
    assert_eq!(
        find_live(&rows(&page), "siblings")["settings"],
        json!({ "left": { "dup": 1 }, "right": { "dup": 2 } }),
        "{page}"
    );
}

/// **WCS-3 row 6 / WCS-6 / D-2, T-7.** 16 live keys are accepted; the **17th** is `400
/// validation_error` naming the cap (16); retiring one frees the slot, so the same declare then
/// applies (the cap counts **live** rows, not rows).
#[tokio::test]
async fn wcs3_row6_the_seventeenth_live_key_is_refused() {
    let w = world("settings-live-cap").await;
    let s = &w.srv;

    for i in 0..LIVE_CAP {
        applied(
            &s.declare(&w.wiki, &format!("k{i:02}"), json!({ "i": i }))
                .await,
        );
    }
    let full = s.page(&w.wiki, "").await;
    assert_eq!(live_count(&full), LIVE_CAP, "WCS-6: 16 live keys: {full}");
    assert_eq!(
        full["counts"]["cap"],
        json!(LIVE_CAP),
        "WCS-6: the cap it reports is the one it enforces: {full}"
    );

    let r = s.declare(&w.wiki, "k16", json!({ "i": 16 })).await;
    let (code, message) = engine_error(&r, 400);
    assert_eq!(code, "validation_error", "WCS-3 row 6: the 17th is a 400");
    assert!(
        message.contains("16"),
        "WCS-3 row 6: the message names the cap and the count; got {message:?}"
    );
    assert!(
        message.to_lowercase().contains("live"),
        "WCS-3 row 6: the message names live settings; got {message:?}"
    );
    assert_eq!(
        live_count(&s.page(&w.wiki, "").await),
        LIVE_CAP,
        "WCS-3 row 6: the refused 17th wrote nothing"
    );

    // A retire frees a slot.
    applied(&s.retire(&w.wiki, "k00").await);
    let after = applied(&s.declare(&w.wiki, "k16", json!({ "i": 16 })).await);
    assert_eq!(after["settingKey"], json!("k16"), "{after}");
    let page = s.page(&w.wiki, "").await;
    assert_eq!(live_count(&page), LIVE_CAP, "WCS-6: still 16 live: {page}");
    assert_eq!(
        retired_count(&page),
        1,
        "WCS-5: the retired row is a tombstone: {page}"
    );
}

// =============================================================================================
// WCS-5 / W-4 — the lifecycle
// =============================================================================================

/// **WCS-5, W-4, §4.7, T-8.** An identical live re-declare is `200 applied:false`: no token, no
/// write, the same view (same `contentHash`, same `createdAt`) and no tombstone.
#[tokio::test]
async fn wcs5_w4_an_identical_live_redeclare_is_applied_false_with_no_token() {
    let w = world("settings-idempotent").await;
    let s = &w.srv;

    let settings = json!({ "template": "# {{title}}", "heading_start": 2 });
    let first = applied(&s.declare(&w.wiki, "target", settings.clone()).await);
    let second = noop(&s.declare(&w.wiki, "target", settings.clone()).await);

    assert_eq!(
        hash_of(&second),
        hash_of(&first),
        "W-4: the no-op carries the same view: {second}"
    );
    assert_eq!(
        second["createdAt"], first["createdAt"],
        "WCS-8: createdAt is never rewritten by a no-op: {second}"
    );
    assert_eq!(
        second["settings"], first["settings"],
        "WCS-7: the same value comes back: {second}"
    );

    let page = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(rows(&page).len(), 1, "W-4: a no-op adds no row: {page}");
    assert_eq!(retired_count(&page), 0, "{page}");
    assert_eq!(
        page.pointer("/integrity/duplicateKeys"),
        Some(&json!(0)),
        "{page}"
    );
}

/// **WCS-5 (E2-1), W-4, INV-10, D-4(C), T-18.** A declare with the **same `schemaId`** and changed
/// content is the **atomic replace**: one committed write carrying one token, the wiki ends with
/// exactly **one live row (the new content)** and **one tombstone (the old content, retired, its
/// authorship and `createdAt` kept)**, and history grows by exactly one.
#[tokio::test]
async fn wcs5_d4c_a_changed_declare_is_one_atomic_replace() {
    let w = world("settings-replace").await;
    let s = &w.srv;

    let v1 = json!({ "template": "# {{title}}", "rev": 1 });
    let v2 = json!({ "template": "## {{title}}", "rev": 2 });
    let first = applied(&s.declare(&w.wiki, "target", v1.clone()).await);
    let replaced = applied(&s.declare(&w.wiki, "target", v2.clone()).await);

    assert_eq!(
        replaced["settings"], v2,
        "WCS-5/D-4(C): the response is the NEW view: {replaced}"
    );
    assert_ne!(
        hash_of(&replaced),
        hash_of(&first),
        "§4.7: the changed content is a different declaration: {replaced}"
    );
    assert_eq!(
        replaced["schemaId"], first["schemaId"],
        "E2-1: a replace stays within one owner: {replaced}"
    );

    let page = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(live_count(&page), 1, "INV-10: exactly one live row: {page}");
    assert_eq!(
        retired_count(&page),
        1,
        "W-4: exactly one tombstone: {page}"
    );
    let listed = rows(&page);
    assert_eq!(listed.len(), 2, "{page}");
    assert!(
        is_live(&listed[0]),
        "W-5/E2-3: the live row comes first within its key: {page}"
    );
    assert_eq!(listed[0]["settings"], v2, "{page}");
    assert_eq!(hash_of(&listed[0]), hash_of(&replaced), "{page}");
    assert!(
        !is_live(&listed[1]),
        "WCS-5: the second row is the tombstone: {page}"
    );
    assert_eq!(
        listed[1]["settings"], v1,
        "INV-8: the tombstone keeps the old content: {page}"
    );
    assert_eq!(
        hash_of(&listed[1]),
        hash_of(&first),
        "the tombstone's hash is the old one: {page}"
    );
    assert_eq!(
        listed[1]["createdAt"], first["createdAt"],
        "WCS-5: a tombstone keeps its createdAt: {page}"
    );
    assert_eq!(
        listed[1]["authorship"], first["authorship"],
        "WCS-5: a tombstone keeps its authorship: {page}"
    );
    assert!(
        listed[1]["retiredAt"].is_string(),
        "WCS-5: a tombstone gains retiredAt: {page}"
    );
    assert_eq!(
        listed[1]["retiredBy"],
        authorship(),
        "WCS-5/WCS-8: a tombstone gains the retiring authorship: {page}"
    );
    assert_eq!(
        page.pointer("/integrity/duplicateKeys"),
        Some(&json!(0)),
        "W-5: a replace history is conforming, not a duplicate key: {page}"
    );
}

/// **WCS-5 (E2-1), P6, D-5, T-18.** `schemaId` is **ownership, not content**: a declare carrying a
/// **different** `schemaId` under a live key is `409 conflict`, nothing is written, the holder is
/// byte-identical and **no tombstone** is added. This is the 409 a caller reaches from the wire.
#[tokio::test]
async fn wcs5_e2_1_a_different_schema_id_under_a_live_key_is_a_409() {
    let w = world("settings-409").await;
    let s = &w.srv;

    let held = json!({ "template": "# {{title}}" });
    let first = applied(&s.declare(&w.wiki, "target", held.clone()).await);

    let r = s
        .declare_as(
            &w.wiki,
            "target",
            "astrographer.doc",
            json!(1),
            json!({ "template": "> {{title}}" }),
        )
        .await;
    let (code, _) = engine_error(&r, 409);
    assert_eq!(
        code, "conflict",
        "E2-1: a different schemaId under a live key is a conflict; body: {}",
        r.body
    );
    let v = r.json();
    assert!(
        v.pointer("/payload/commitToken").is_none(),
        "W-3: a refused declare carries no token; body: {}",
        r.body
    );

    let page = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(live_count(&page), 1, "E2-1: the holder is unmoved: {page}");
    assert_eq!(
        retired_count(&page),
        0,
        "E2-1/T-18: a 409 adds NO tombstone: {page}"
    );
    let held_rows = rows(&page);
    let row = find_live(&held_rows, "target");
    assert_eq!(
        row["schemaId"],
        json!(GOLDEN_SCHEMA_ID),
        "D-5: the holder still owns the key: {page}"
    );
    assert_eq!(hash_of(row), hash_of(&first), "{page}");
    assert_eq!(row["settings"], held, "{page}");
}

/// **WCS-5 (E2-1), D-5, P6, T-10.** Ownership does **not** transfer by declaring, it transfers by
/// **retire then declare**: after the retire, the same key re-declared under a **different**
/// `schemaId` applies, the new live row carries the new owner, and the tombstone records the old
/// owner plus who retired it. The retire is a tombstone — never a delete.
#[tokio::test]
async fn wcs5_d5_retire_then_declare_transfers_ownership() {
    let w = world("settings-transfer").await;
    let s = &w.srv;

    let first = applied(
        &s.declare(&w.wiki, "target", json!({ "template": "# {{title}}" }))
            .await,
    );
    let retired = applied(&s.retire(&w.wiki, "target").await);
    assert_eq!(
        retired["settingKey"],
        json!("target"),
        "W-8: the retired view is served: {retired}"
    );
    assert!(
        retired["retiredAt"].is_string(),
        "WCS-5: the retire sets retiredAt: {retired}"
    );
    assert_eq!(
        retired["retiredBy"],
        authorship(),
        "WCS-5/WCS-8: the retire records retiredBy: {retired}"
    );
    assert_eq!(
        retired["createdAt"], first["createdAt"],
        "WCS-5: a retire keeps createdAt: {retired}"
    );
    assert_eq!(
        retired["authorship"], first["authorship"],
        "WCS-5: a retire keeps authorship: {retired}"
    );

    let transferred = applied(
        &s.declare_as(
            &w.wiki,
            "target",
            "astrographer.doc",
            json!(2),
            json!({ "template": "> {{title}}" }),
        )
        .await,
    );
    assert_eq!(
        transferred["schemaId"],
        json!("astrographer.doc"),
        "D-5: a retired key has no holder, so the re-declare may carry any schema: {transferred}"
    );

    let page = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(live_count(&page), 1, "{page}");
    assert_eq!(retired_count(&page), 1, "{page}");
    let listed = rows(&page);
    assert!(is_live(&listed[0]), "E2-3: live first: {page}");
    assert_eq!(listed[0]["schemaId"], json!("astrographer.doc"), "{page}");
    assert!(!is_live(&listed[1]), "the tombstone follows: {page}");
    assert_eq!(
        listed[1]["schemaId"],
        json!(GOLDEN_SCHEMA_ID),
        "P7: the tombstone records who held the key: {page}"
    );
    assert_eq!(
        listed[1]["retiredBy"],
        authorship(),
        "P7: and who withdrew it: {page}"
    );
    assert_eq!(
        page.pointer("/integrity/duplicateKeys"),
        Some(&json!(0)),
        "{page}"
    );
}

/// **WCS-5, W-4, T-10.** A retired key is **re-declarable** (a new live row; the tombstone stays),
/// and **retiring twice** is `200 applied:false` with no token — the second retire finds nothing to
/// retire on a key that still has history.
#[tokio::test]
async fn wcs5_a_retired_key_is_redeclarable_and_a_double_retire_is_a_no_op() {
    let w = world("settings-redeclare-after-retire").await;
    let s = &w.srv;

    applied(&s.declare(&w.wiki, "target", json!({ "rev": 1 })).await);
    applied(&s.retire(&w.wiki, "target").await);
    let again = applied(&s.declare(&w.wiki, "target", json!({ "rev": 2 })).await);
    assert_eq!(
        again["settings"],
        json!({ "rev": 2 }),
        "WCS-5: a retired key is re-declarable: {again}"
    );
    assert!(
        again["retiredAt"].is_null(),
        "WCS-5: the new live row is not retired: {again}"
    );

    applied(&s.retire(&w.wiki, "target").await);
    let second = noop(&s.retire(&w.wiki, "target").await);
    assert_eq!(
        second["settingKey"],
        json!("target"),
        "W-4: the no-op carries the view: {second}"
    );

    let page = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(live_count(&page), 0, "W-4: nothing is live: {page}");
    assert_eq!(
        retired_count(&page),
        2,
        "W-4: every edit adds exactly one tombstone: {page}"
    );
    let listed = rows(&page);
    assert_eq!(listed.len(), 2, "{page}");
    assert!(
        listed.iter().all(|r| !is_live(r)),
        "W-4: both rows are tombstones: {page}"
    );
}

/// **W-8 (N-4), W-3, W-4, T-20.** The retire route's `args` are a **closed** set of
/// `{caller, wikiId, authorship}`: `args.settingKey` and a second non-identity member are each
/// `400 validation_error` naming the offending member, and nothing is retired; and a retire of a key
/// with **no row at all** is `404 not_found` at `payload.error`.
#[tokio::test]
async fn w8_the_retire_args_are_closed_and_an_absent_key_is_404_not_found() {
    let w = world("settings-retire-shape").await;
    let s = &w.srv;

    let live = applied(&s.declare(&w.wiki, "target", json!({ "v": 1 })).await);

    let mut with_key = retire_args(&w.wiki);
    with_key["settingKey"] = json!("another-key");
    let r = s.retire_with_args(&w.wiki, "target", with_key).await;
    validation_naming(&r, &["settingKey", "setting_key"]);

    let mut with_version = retire_args(&w.wiki);
    with_version["schemaVersion"] = json!(2);
    let r = s.retire_with_args(&w.wiki, "target", with_version).await;
    validation_naming(&r, &["schemaVersion", "schema_version"]);

    let page = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(
        live_count(&page),
        1,
        "W-8: a refused retire leaves the row live (T-16): {page}"
    );
    assert_eq!(retired_count(&page), 0, "{page}");
    assert_eq!(
        hash_of(find_live(&rows(&page), "target")),
        hash_of(&live),
        "{page}"
    );

    // No row at all for the key ⇒ 404 not_found (not a 400, not a no-op).
    let r = s.retire(&w.wiki, "never-declared").await;
    let (code, _) = engine_error(&r, 404);
    assert_eq!(
        code, "not_found",
        "W-4: a retire of an absent key is `not_found`; body: {}",
        r.body
    );
    assert_eq!(
        s.page(&w.wiki, "includeRetired=true").await["counts"]["retired"],
        json!(0),
        "the 404 wrote nothing"
    );
}

// =============================================================================================
// W-5 / W-1 — ordering, paging and the counts
// =============================================================================================

/// The ordering fixture: `target` edited twice (two tombstones, distinct hashes) plus a live
/// `alpha` and a live `zulu`, so the within-key and across-key orders are both exercised.
async fn ordering_world() -> (World, [String; 4]) {
    let w = world("settings-ordering").await;
    let s = &w.srv;
    let h1 = hash_of(&applied(
        &s.declare(&w.wiki, "target", json!({ "rev": 1 })).await,
    ));
    let h2 = hash_of(&applied(
        &s.declare(&w.wiki, "target", json!({ "rev": 2 })).await,
    ));
    let h3 = hash_of(&applied(
        &s.declare(&w.wiki, "target", json!({ "rev": 3 })).await,
    ));
    let hz = hash_of(&applied(
        &s.declare(&w.wiki, "zulu", json!({ "rev": 9 })).await,
    ));
    (w, [h1, h2, h3, hz])
}

/// **W-5, E2-3 (with its 2026-12-23 amendment), T-14.** Rows are ordered **`settingKey`
/// ascending**, and **within one key the LIVE row comes FIRST, then its retired rows
/// newest-first**. Driven by three declares of known content, so "newest-first" is proven by the
/// hash sequence (no timestamp precision is assumed and no tie is manufactured).
#[tokio::test]
async fn w5_within_a_key_the_live_row_is_first_then_tombstones_newest_first() {
    let (w, hashes) = ordering_world().await;
    let s = &w.srv;
    let [h1, h2, h3, hz] = hashes;

    let page = s.page(&w.wiki, "includeRetired=true&limit=100").await;
    let listed = rows(&page);
    assert_eq!(
        listed.len(),
        4,
        "one live `target`, two tombstones, `zulu`: {page}"
    );

    // Across keys: ascending (`target` < `zulu`).
    let keys: Vec<&str> = listed
        .iter()
        .map(|r| r["settingKey"].as_str().expect("a settingKey"))
        .collect();
    assert_eq!(
        keys,
        vec!["target", "target", "target", "zulu"],
        "W-5: settingKey ascending, a key's rows contiguous: {page}"
    );

    // Within `target`: the live row (rev 3) first, then rev 2's tombstone, then rev 1's.
    assert!(is_live(&listed[0]), "E2-3: the live row is first: {page}");
    assert_eq!(
        hash_of(&listed[0]),
        h3,
        "the live row is the newest: {page}"
    );
    assert_eq!(listed[0]["settings"], json!({ "rev": 3 }), "{page}");
    assert!(!is_live(&listed[1]), "then the tombstones: {page}");
    assert_eq!(
        hash_of(&listed[1]),
        h2,
        "E2-3: tombstones newest-first (rev 2 before rev 1): {page}"
    );
    assert_eq!(listed[1]["settings"], json!({ "rev": 2 }), "{page}");
    assert!(!is_live(&listed[2]), "{page}");
    assert_eq!(hash_of(&listed[2]), h1, "{page}");
    assert_eq!(listed[2]["settings"], json!({ "rev": 1 }), "{page}");

    // `zulu`'s own live row.
    assert!(is_live(&listed[3]), "{page}");
    assert_eq!(hash_of(&listed[3]), hz, "{page}");

    // The retired rows carry their retirement stamps; the live one does not.
    for tombstone in &listed[1..3] {
        assert!(
            tombstone["retiredAt"].is_string(),
            "WCS-5: a tombstone carries retiredAt: {tombstone}"
        );
    }
}

/// **W-5, T-14.** `limit`/`offset` window the ordered page; `offset + limit` past the end is a
/// **200 with an empty array** and both objects present — never a 404/416/400 — and `counts`
/// describes the wiki, not the page.
#[tokio::test]
async fn w5_limit_offset_and_the_past_the_end_empty_page() {
    let (w, _) = ordering_world().await;
    let s = &w.srv;

    let all = s
        .page(&w.wiki, "includeRetired=true&limit=100&offset=0")
        .await;
    assert_eq!(rows(&all).len(), 4, "{all}");
    assert_eq!(live_count(&all), 2, "wiki-wide live: {all}");
    assert_eq!(retired_count(&all), 2, "wiki-wide retired: {all}");

    let first = s
        .page(&w.wiki, "includeRetired=true&limit=2&offset=0")
        .await;
    assert_eq!(rows(&first).len(), 2, "{first}");
    assert_eq!(
        rows(&first)[0]["contentHash"],
        all["settings"][0]["contentHash"],
        "W-5: the window is the ordered page's prefix: {first}"
    );
    assert_eq!(
        live_count(&first),
        2,
        "W-5: `counts` describes the wiki, not the page: {first}"
    );
    assert_eq!(retired_count(&first), 2, "{first}");

    let second = s
        .page(&w.wiki, "includeRetired=true&limit=2&offset=2")
        .await;
    assert_eq!(rows(&second).len(), 2, "{second}");
    assert_eq!(
        rows(&second)[0]["contentHash"],
        all["settings"][2]["contentHash"],
        "W-5: offset skips into the ordered page: {second}"
    );

    let past = s
        .page(&w.wiki, "includeRetired=true&limit=2&offset=4")
        .await;
    assert!(
        rows(&past).is_empty(),
        "W-5: past the end is an empty array: {past}"
    );
    assert_eq!(
        live_count(&past),
        2,
        "W-5: and both objects are still present: {past}"
    );
    assert_eq!(retired_count(&past), 2, "{past}");
    assert_eq!(
        past.pointer("/integrity/duplicateKeys"),
        Some(&json!(0)),
        "{past}"
    );

    // The default page is the live-only page, ordered by key.
    let default_page = s.page(&w.wiki, "").await;
    let default_rows = rows(&default_page);
    let keys: Vec<&str> = default_rows
        .iter()
        .map(|r| r["settingKey"].as_str().expect("a key"))
        .collect();
    assert_eq!(
        keys,
        vec!["target", "zulu"],
        "W-5: the default page is live-only, key-ascending: {default_page}"
    );
}

/// **W-5 (E1-4 carried), T-14.** `includeRetired` filters **only the returned array**: the
/// `counts` are identical with the parameter off, on and explicitly false; a value that is not a
/// boolean and an unparseable `limit` are each a `400 validation_error` naming the parameter (with
/// no envelope — the lists are plain JSON).
#[tokio::test]
async fn w5_include_retired_filters_the_array_not_the_counts() {
    let (w, _) = ordering_world().await;
    let s = &w.srv;

    let off = s.page(&w.wiki, "").await;
    let on = s.page(&w.wiki, "includeRetired=true").await;
    let explicit_off = s.page(&w.wiki, "includeRetired=false").await;
    let mixed_case = s.page(&w.wiki, "includeRetired=TRUE").await;

    assert_eq!(rows(&off).len(), 2, "W-5: live-only by default: {off}");
    assert_eq!(
        rows(&on).len(),
        4,
        "W-5: the history is served on request: {on}"
    );
    assert_eq!(rows(&explicit_off).len(), 2, "{explicit_off}");
    assert_eq!(
        rows(&mixed_case).len(),
        4,
        "W-5: `includeRetired` is case-insensitive: {mixed_case}"
    );

    for page in [&off, &on, &explicit_off, &mixed_case] {
        assert_eq!(
            live_count(page),
            2,
            "W-5: counts ignore includeRetired: {page}"
        );
        assert_eq!(retired_count(page), 2, "{page}");
    }

    let (code, message) = read_error(&s.list(&w.wiki, "includeRetired=maybe").await, 400);
    assert_eq!(code, "validation_error", "W-5: a bad boolean is a 400");
    names(&message, &["includeRetired", "includeretired"], &message);

    let (code, message) = read_error(&s.list(&w.wiki, "limit=abc").await, 400);
    assert_eq!(
        code, "validation_error",
        "W-5: an unparseable limit is a 400"
    );
    names(&message, &["limit"], &message);
}

/// **W-1 (E2-4), W-5, W-7, T-14.** The list defines exactly three query parameters; **any other is
/// IGNORED, never refused** — `?schemaId=…` is the **unfiltered** page with a `200` (there is no
/// `schemaId` filter in v1), and a stray `?cursor=` is ignored alike.
#[tokio::test]
async fn w1_e2_4_an_unknown_query_parameter_is_ignored() {
    let w = world("settings-unknown-param").await;
    let s = &w.srv;
    applied(&s.declare(&w.wiki, "alpha", json!({ "v": 1 })).await);
    applied(
        &s.declare_as(
            &w.wiki,
            "beta",
            "astrographer.doc",
            json!(1),
            json!({ "v": 2 }),
        )
        .await,
    );

    let plain = s.page(&w.wiki, "").await;
    assert_eq!(rows(&plain).len(), 2, "{plain}");

    let filtered = s.page(&w.wiki, "schemaId=emerald-code-graph").await;
    assert_eq!(
        rows(&filtered).len(),
        2,
        "E2-4: `?schemaId=` is the UNFILTERED page, never a filter: {filtered}"
    );
    assert_eq!(
        rows(&filtered)
            .iter()
            .map(|r| r["contentHash"].clone())
            .collect::<Vec<_>>(),
        rows(&plain)
            .iter()
            .map(|r| r["contentHash"].clone())
            .collect::<Vec<_>>(),
        "E2-4: the same page, byte for byte: {filtered}"
    );
    assert_eq!(
        rows(&filtered)
            .iter()
            .filter(|r| r["schemaId"] == json!("astrographer.doc"))
            .count(),
        1,
        "E2-4/W-7: the other schema's row is still served: {filtered}"
    );

    let cursor = s.page(&w.wiki, "cursor=abc").await;
    assert_eq!(
        rows(&cursor).len(),
        2,
        "E2-4: a stray `cursor` is ignored, not a 400: {cursor}"
    );

    // The three DEFINED parameters still work beside a stray one.
    let combined = s
        .page(&w.wiki, "schemaId=emerald-code-graph&limit=1&offset=0")
        .await;
    assert_eq!(rows(&combined).len(), 1, "{combined}");
    assert_eq!(live_count(&combined), 2, "{combined}");
}

// =============================================================================================
// W-6 — purity, and the token caveat
// =============================================================================================

/// **W-6, D-3, INV-4, T-13.** A settings write emits **no `/changes` frame** and advances **no
/// cursor** — declare, replace and retire alike — while a document write does (the control), and
/// the write's `commitToken` is **not** the feed cursor: the settings write occupies no feed
/// position at all.
#[tokio::test]
async fn w6_a_settings_write_emits_no_changes_frame_and_the_token_is_not_a_cursor() {
    let w = world("settings-purity").await;
    let s = &w.srv;

    // A control write so the counter is non-zero before the settings writes.
    let doc = s.create_document(&w.wiki, "control").await;
    let touched = s.touch_document(&doc, 0).await;
    assert_eq!(
        touched.status, 200,
        "control updateDocument: {}",
        touched.body
    );

    let (head_before, rows_before) = s.changes_head().await;
    assert!(
        head_before >= 1,
        "the control write moved the feed (instrument check): head {head_before}"
    );
    assert!(
        !rows_before.is_empty(),
        "the control write produced at least one frame: {rows_before:?}"
    );

    let declared = s.declare(&w.wiki, "target", json!({ "rev": 1 })).await;
    let token = commit_token(&declared);
    applied(&s.declare(&w.wiki, "target", json!({ "rev": 2 })).await);
    applied(&s.retire(&w.wiki, "target").await);

    let (head_after, rows_after) = s.changes_head().await;
    assert_eq!(
        head_after, head_before,
        "W-6: a settings write advances no cursor"
    );
    assert_eq!(
        rows_after.len(),
        rows_before.len(),
        "W-6: a settings write emits no /changes frame: {rows_after:?}"
    );
    assert_eq!(
        rows_after, rows_before,
        "W-6: the retained tail is unchanged by settings writes"
    );
    assert!(
        rows_after
            .iter()
            .all(|(_, kind)| !kind.to_lowercase().contains("setting")),
        "W-6/D-3: the closed kind set stays 21 — no settings kind: {rows_after:?}"
    );

    // The caveat, in its falsifiable form: the settings write does not occupy the next feed
    // position, so its token is not the feed's cursor.
    assert_ne!(
        token,
        (head_before + 1).to_string(),
        "W-6: the commitToken is a relate bookmark, not the change cursor"
    );
}

// =============================================================================================
// W-2 / W-3 — the closed args and the method set
// =============================================================================================

/// **W-2 (E2-5), W-3, L-3, T-15.** The declare's `args` are a **closed** set of seven: an authored
/// `contentHash` (the hash is **derived, never authored**) and any arbitrary member are each `400
/// validation_error` **naming the offending member**, with no write; a well-formed body naming no
/// known method is the transport's `422 unknown_method`; and a missing `authorship` is the bare
/// `400 invalid_envelope`.
#[tokio::test]
async fn w2_e2_5_w3_the_declare_args_are_closed_and_an_unknown_method_is_422() {
    let w = world("settings-closed-args").await;
    let s = &w.srv;

    let mut authored_hash = golden_args(&w.wiki, "target", json!({ "v": 1 }));
    authored_hash["contentHash"] = json!("deadbeefdeadbeef");
    let r = s.declare_with_args(&w.wiki, authored_hash).await;
    validation_naming(&r, &["contentHash", "content_hash"]);

    let mut stray = golden_args(&w.wiki, "target", json!({ "v": 1 }));
    stray["bogusMember"] = json!(1);
    let r = s.declare_with_args(&w.wiki, stray).await;
    validation_naming(&r, &["bogusMember", "bogusmember", "bogus_member"]);

    let page = s.page(&w.wiki, "includeRetired=true").await;
    assert_eq!(
        rows(&page).len(),
        0,
        "E2-5: a refused declare writes nothing (T-16): {page}"
    );

    // An unknown method: 422 `unknown_method`, bare top-level.
    let r = s
        .post(
            &format!("/wikis/{}/settings", w.wiki),
            &envelope(
                "declareWikiSettingX",
                golden_args(&w.wiki, "target", json!({ "v": 1 })),
            ),
        )
        .await;
    let (code, _) = transport_error(&r, 422);
    assert_eq!(
        code, "unknown_method",
        "W-3: an unknown method is `unknown_method`; body: {}",
        r.body
    );

    // A missing `authorship`: the transport refuses before an envelope exists.
    let mut no_authorship = golden_args(&w.wiki, "target", json!({ "v": 1 }));
    no_authorship.as_object_mut().unwrap().remove("authorship");
    let r = s.declare_with_args(&w.wiki, no_authorship).await;
    let (code, _) = transport_error(&r, 400);
    assert_eq!(
        code, "invalid_envelope",
        "WCS-3 row 7/L-1: authorship is required, bare; body: {}",
        r.body
    );

    // And a malformed body is the transport's `invalid_json`.
    let r = s
        .post_raw(
            &format!("/wikis/{}/settings", w.wiki),
            "{\"schemaVersion\":1,",
        )
        .await;
    let (code, _) = transport_error(&r, 400);
    assert_eq!(code, "invalid_json", "W-3: a malformed body: {}", r.body);
}

// =============================================================================================
// INV-5 / WCS-1 — isolation
// =============================================================================================

/// **INV-5, WCS-1, T-11.** A setting is scoped to exactly one wiki: wiki B's list never shows wiki
/// A's row, B's retire of A's key is `404 not_found`, B may declare the same key with its own
/// content, and A's row is unmoved by any of it. There is no global registry and no fallback.
#[tokio::test]
async fn inv5_a_wikis_settings_are_invisible_to_another_wiki() {
    let srv = Server::spawn().await;
    let a = srv.create_wiki("wiki-a").await;
    let b = srv.create_wiki("wiki-b").await;
    let s = &srv;

    let a_view = applied(&s.declare(&a, "target", json!({ "template": "A" })).await);

    let b_page = s.page(&b, "includeRetired=true").await;
    assert!(
        rows(&b_page).is_empty(),
        "INV-5: B holds no setting for A's key: {b_page}"
    );
    assert_eq!(live_count(&b_page), 0, "{b_page}");
    assert_eq!(retired_count(&b_page), 0, "{b_page}");

    let r = s.retire(&b, "target").await;
    let (code, _) = engine_error(&r, 404);
    assert_eq!(
        code, "not_found",
        "INV-5: B cannot retire A's key; body: {}",
        r.body
    );

    let mut b_args = golden_args(&b, "target", json!({ "template": "B" }));
    b_args["wikiId"] = json!(b);
    let b_view = applied(&s.declare_with_args(&b, b_args).await);
    assert_eq!(
        b_view["wikiId"],
        json!(b),
        "W-2: the declared row lands in the wiki the args name: {b_view}"
    );

    let b_after = s.page(&b, "includeRetired=true").await;
    assert_eq!(rows(&b_after).len(), 1, "{b_after}");
    assert_eq!(
        find_live(&rows(&b_after), "target")["settings"],
        json!({ "template": "B" }),
        "INV-5: B serves its own content: {b_after}"
    );
    assert!(
        rows(&b_after).iter().all(|r| r["wikiId"] == json!(b)),
        "INV-5: no row of B's page belongs to A: {b_after}"
    );

    let a_after = s.page(&a, "includeRetired=true").await;
    assert_eq!(rows(&a_after).len(), 1, "INV-5: A is unmoved: {a_after}");
    let a_rows = rows(&a_after);
    let a_row = find_live(&a_rows, "target");
    assert_eq!(a_row["settings"], json!({ "template": "A" }), "{a_after}");
    assert_eq!(hash_of(a_row), hash_of(&a_view), "{a_after}");
    assert_eq!(retired_count(&a_after), 0, "{a_after}");
}

// =============================================================================================
// WCS-7 / INV-6 — opacity and the absence of defaults
// =============================================================================================

/// **WCS-7 items 1/3, WCS-4, INV-2, INV-6, T-1/T-2/T-12(i).** An arbitrary nested settings object
/// round-trips **untouched** — every key, every nesting level, every array element, the integer and
/// fractional number kinds kept apart, unicode/RTL/non-BMP/solidus/escaped-quote strings intact —
/// the engine **adds no member** (no default for an absent one) and prunes none; and a wiki with
/// **no row** serves an empty page, never a synthesised value. Two reads of one unchanged row are
/// byte-identical.
#[tokio::test]
async fn wcs7_inv6_an_arbitrary_object_round_trips_and_no_default_is_supplied() {
    let w = world("settings-opacity").await;
    let s = &w.srv;

    let authored = json!({
        "nested": { "deep": { "list": [1, 2, 3], "s": "ok", "nothing": null } },
        "int": 1,
        "fraction": 1.5,
        "zero": 0,
        "negative": -3,
        "flag": true,
        "empty_object": {},
        "empty_array": [],
        "unicode": "héllo 🚀",
        "rtl": "مرحبا",
        "solidus": "a/b",
        "quoted": "say \"hi\"\n",
        "template": "# {{title}}",
        "looks_like_another_record": { "ruleKey": "target", "severity": "should", "state": "live" }
    });

    let declared = applied(&s.declare(&w.wiki, "target", authored.clone()).await);
    assert_eq!(
        declared["settings"], authored,
        "WCS-7 item 1: the value round-trips untouched: {declared}"
    );

    let page = s.page(&w.wiki, "").await;
    let page_rows = rows(&page);
    let row = find_live(&page_rows, "target");
    assert_eq!(
        row["settings"], authored,
        "WCS-7 item 1: and through the list: {row}"
    );
    let authored_keys: Vec<&String> = authored.as_object().expect("an object").keys().collect();
    let served_keys: Vec<&String> = row["settings"]
        .as_object()
        .expect("an object")
        .keys()
        .collect();
    let mut want = authored_keys.clone();
    want.sort();
    let mut got = served_keys.clone();
    got.sort();
    assert_eq!(
        got, want,
        "INV-6: the engine adds NO member (no default) and prunes none: {row}"
    );

    // 1 stays an integer, 1.5 stays fractional (no coercion in either direction).
    assert!(
        row["settings"]["int"].as_u64() == Some(1) || row["settings"]["int"].as_i64() == Some(1),
        "WCS-7 item 1: an integer stays integral: {row}"
    );
    assert_eq!(
        row["settings"]["fraction"].as_f64(),
        Some(1.5),
        "WCS-7 item 1: a fractional number stays fractional: {row}"
    );

    // Read-stability: two reads of one unchanged row are byte-identical.
    let again = s.list(&w.wiki, "").await;
    let first = s.list(&w.wiki, "").await;
    assert_eq!(
        again.body, first.body,
        "WCS-7 item 3: two reads of an unchanged row are byte-identical"
    );

    // A wiki with no row of its own: an empty page, no synthesised value.
    let (empty_server, empty_wiki) = srv_fresh_wiki().await;
    let page = empty_server.page(&empty_wiki, "includeRetired=true").await;
    assert!(
        rows(&page).is_empty(),
        "INV-6/T-12(i): no row ⇒ no setting, never a default: {page}"
    );
    assert_eq!(live_count(&page), 0, "{page}");
}

/// A fresh server plus a fresh wiki, kept alive by the returned handle.
async fn srv_fresh_wiki() -> (Server, String) {
    let srv = Server::spawn().await;
    let wiki = srv.create_wiki("settings-empty").await;
    (srv, wiki)
}

// =============================================================================================
// INV-4 — a settings write moves no document
// =============================================================================================

/// **INV-4, R-5, T-13.** A settings write changes **no** document: a document's `revision` is
/// unchanged across a declare, a replace and a retire, and an update anchored on the pre-settings
/// revision still applies afterwards (the sharpest form of "the revision did not move").
#[tokio::test]
async fn inv4_a_settings_write_moves_no_document() {
    let w = world("settings-no-document").await;
    let s = &w.srv;

    let doc = s.create_document(&w.wiki, "policy-subject").await;
    let touched = s.touch_document(&doc, 0).await;
    assert_eq!(
        touched.status, 200,
        "fixture updateDocument: {}",
        touched.body
    );

    let before = s.document_snapshot(&doc).await;
    let revision_before = revision_of(&before);
    assert!(
        revision_before >= 1,
        "the fixture's document has a revision: {before}"
    );

    applied(&s.declare(&w.wiki, "target", json!({ "rev": 1 })).await);
    applied(&s.declare(&w.wiki, "target", json!({ "rev": 2 })).await);
    applied(&s.retire(&w.wiki, "target").await);

    let after = s.document_snapshot(&doc).await;
    assert_eq!(
        revision_of(&after),
        revision_before,
        "INV-4: no settings write moves a document's revision: {after}"
    );

    // The instrument, sharpened: an update anchored on the pre-settings revision still applies.
    let anchored = s.touch_document(&doc, revision_before).await;
    assert_eq!(
        anchored.status, 200,
        "INV-4: the pre-settings revision is still current; body: {}",
        anchored.body
    );
    assert_eq!(
        revision_of(&s.document_snapshot(&doc).await),
        revision_before + 1,
        "the anchor test itself moves the revision by exactly one"
    );
}

// =============================================================================================
// INV-10 — no settingless window
// =============================================================================================

/// **INV-10, D-4(C), W-4, T-18's window half, PW-5.** A second reader polling the list **during**
/// a sequence of replaces never observes a page with **zero live rows** for the key: the tombstone
/// and the new live row are one commit, so the wiki is never settingless. Every observation shows
/// exactly one live row for the key and `counts.live == 1`.
#[tokio::test]
async fn inv10_a_replace_is_never_observed_without_a_live_row() {
    let w = world("settings-window").await;
    let s = &w.srv;
    applied(&s.declare(&w.wiki, "target", json!({ "rev": 0 })).await);

    let base = s.base.clone();
    let client = s.client.clone();
    let wiki = w.wiki.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);

    let poller = tokio::spawn(async move {
        let mut seen: Vec<(u64, usize)> = Vec::new();
        while !flag.load(Ordering::Relaxed) {
            let url = format!("{base}/wikis/{wiki}/settings?includeRetired=true&limit=100");
            let resp = client.get(url).send().await.expect("the poller's GET");
            let status = resp.status().as_u16();
            let text = resp.text().await.unwrap_or_default();
            assert_eq!(status, 200, "the poller's page is 200; body: {text}");
            let page: Value = serde_json::from_str(&text).expect("a JSON page");
            let listed = page["settings"].as_array().cloned().unwrap_or_default();
            let live_rows = listed
                .iter()
                .filter(|r| r["settingKey"] == json!("target"))
                .filter(|r| r["retiredAt"].is_null() && r["retiredBy"].is_null())
                .count();
            let counts_live = page["counts"]["live"].as_u64().unwrap_or(0);
            seen.push((counts_live, live_rows));
        }
        seen
    });

    for rev in 1..=20 {
        let replaced = applied(&s.declare(&w.wiki, "target", json!({ "rev": rev })).await);
        assert_eq!(replaced["settings"], json!({ "rev": rev }), "{replaced}");
        tokio::time::sleep(Duration::from_millis(2)).await;
    }

    stop.store(true, Ordering::Relaxed);
    let seen = poller.await.expect("the poller finished");

    assert!(
        seen.len() >= 3,
        "INV-10: the second reader observed the wiki DURING the replaces (control: {} pages); \
         an empty or near-empty observation set would make the no-window claim vacuous",
        seen.len()
    );
    for (counts_live, live_rows) in &seen {
        assert_eq!(
            live_rows, &1,
            "INV-10: a reader must never observe zero live rows for the key; observed \
             counts.live={counts_live}, live_rows={live_rows}"
        );
        assert_eq!(
            counts_live, &1,
            "INV-10: the wiki is never settingless; observed counts.live={counts_live}"
        );
    }

    // The sequence really did replace 20 times: 20 tombstones and one live row.
    let final_page = s.page(&w.wiki, "includeRetired=true&limit=100").await;
    assert_eq!(live_count(&final_page), 1, "{final_page}");
    assert_eq!(
        retired_count(&final_page),
        20,
        "W-4: every edit adds exactly one tombstone: {final_page}"
    );
    assert_eq!(
        final_page.pointer("/integrity/duplicateKeys"),
        Some(&json!(0)),
        "{final_page}"
    );
}
