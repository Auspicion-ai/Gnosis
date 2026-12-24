//! `ONTOLOGY-SHOULD-HAVE` **unit 1 — the six record routes** — **BLIND-GREENS executable set**.
//!
//! **Author-role:** `blind_test_writer`. No `src/**` file, no `tests/should_have_rules.rs`, and no
//! `docs/specs/engine-wire-contract.md` §14.11 (the post-landing appendix written from the
//! implementation) was read while this set was authored. Every expectation below is traceable to a
//! clause of `docs/specs/ontology-should-have-review.md` (cited per cell): the 47 `SH-n` clauses,
//! decisions `D3-1…D3-10`, errata `E1-1…E1-11`, and §13.1's unit boundary. Harness idiom
//! (spawn / hand-over line / HTTP) is copied from the landed spawned-server suites; **no assertion**
//! is copied from any suite.
//!
//! **Layer.** Unit 1 only (§13.1): `POST`/`GET /wikis/:id/rules`, `POST /wikis/:id/rules/:rule_key/
//! retire`, `POST`/`GET /wikis/:id/waivers`, `POST /wikis/:id/waivers/retire` — storage,
//! validation, idempotency, tombstones, enumerability, resolvability, and the boundary invariants
//! that need only a **declarable** rule. The view, the evaluation, the score and the aggregates are
//! unit 2 and are asserted nowhere here; where a unit-1 cell can only observe the record half of a
//! unit-2 property (a waiver's *inertness*, a retired rule's *evaluation* effect) the cell says so.
//!
//! **Cells: 28.** Each name carries the clause id(s) it derives from; each body repeats them.
//!
//! **Hermetic.** In-memory boot store only (`GNOSIS_SERVER_STORE_PATH` removed from the child's
//! explicit environment), loopback only, no ambient provider, every spawned child reaped by `Drop`.
//!
//! **A red cell is a finding, never an edit to this file's intent.** The one exception the author
//! reserves is a cell that misreads the record; every such reading is called out in the cell's own
//! comment and in the report.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use futures::StreamExt;
use serde_json::{json, Value};

// ---------------------------------------------------------------------------------------------
// Constants pinned by the record
// ---------------------------------------------------------------------------------------------

/// §7.3's fixed hand-over prefix (the spawned bin's transport token).
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";
const SCHEMA_VERSION: i64 = 1;
const ID_FORMAT: &str = "opaque-string-v1";

/// SH-30 / E1-9 — the pinned cap refusal sentence, verbatim.
const CAP_MESSAGE: &str =
    "a wiki may hold at most 32 live rules; this wiki has 32 — retire one before declaring another";

/// SH-30 / D3-7 — the per-wiki cap.
const RULE_CAP: i64 = 32;

/// §4.7's closed `kind` set (21 tokens, in force after ER-02's `delete_fact`). This literal is the
/// contract's own list; the observable half of "the set is still 21" is cell
/// `sh26_...` — this unit appends **no** frame at all, and the control write's kind is a member.
const CHANGE_KINDS: [&str; 21] = [
    "create_document",
    "update_document",
    "delete_document",
    "publish_document",
    "unpublish_document",
    "archive_document",
    "create_wiki",
    "add_triple",
    "declare_community",
    "update_community_summary",
    "set_reference_state",
    "resolve_entities",
    "merge_facts",
    "create_fact",
    "update_fact",
    "propose_candidate_fact",
    "re_sync_embed",
    "re_derive_community",
    "propagate_fact_staleness",
    "propagate_archived_target",
    "delete_fact",
];

// ---------------------------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------------------------

fn authorship() -> Value {
    json!({ "source": "Human", "authority": "HumanSenior" })
}

fn fact_arm() -> Value {
    json!({ "subjectKind": "fact" })
}

fn node_arm(type_name: &str) -> Value {
    json!({ "subjectKind": "node", "type": type_name })
}

fn envelope(method: &str, args: Value) -> Value {
    json!({
        "schemaVersion": SCHEMA_VERSION,
        "idFormat": ID_FORMAT,
        "payload": { "method": method, "args": args }
    })
}

fn rule_args(
    wiki: &str,
    caller: &str,
    key: &str,
    applies_to: Value,
    kind: &str,
    params: Value,
) -> Value {
    json!({
        "caller": caller,
        "wikiId": wiki,
        "ruleKey": key,
        "appliesTo": applies_to,
        "kind": kind,
        "params": params,
        "severity": "should",
        "authorship": authorship(),
    })
}

fn waiver_args(wiki: &str, caller: &str, key: &str, subject: Value, reason: &str) -> Value {
    json!({
        "caller": caller,
        "wikiId": wiki,
        "ruleKey": key,
        "subject": subject,
        "reason": reason,
        "authorship": authorship(),
    })
}

fn fact_subject(wiki: &str, fact_key: &str) -> Value {
    json!({ "subjectKind": "fact", "wikiId": wiki, "factKey": fact_key })
}

fn node_subject(document_id: &str, node_id: &str) -> Value {
    json!({ "subjectKind": "node", "documentId": document_id, "nodeId": node_id })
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

    /// Fixture: `POST /wikis` (`createWiki`). The CRUD result bodies are the store's snake_case.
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

    /// Fixture: `POST /ontology/types` (`declareOntologyType`), node entity.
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

    /// Fixture: `POST /ontology/properties` (`declareOntologyProperty`), node entity.
    async fn declare_node_property(
        &self,
        wiki: &str,
        type_name: &str,
        name: &str,
        value_type: &str,
    ) {
        let body = envelope(
            "declareOntologyProperty",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "entity": "node",
                "type": type_name,
                "name": name,
                "valueType": value_type,
                "required": false,
                "default": null,
            }),
        );
        let r = self.post("/ontology/properties", &body).await;
        assert_eq!(
            r.status, 200,
            "fixture declareOntologyProperty {type_name}.{name} refused: {}",
            r.body
        );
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

/// A wiki with a `Claim` custom node type and two declared properties (`summary: string`,
/// `count: int`) — the minimum fixture for the node-arm custom-type cells.
struct Fix {
    srv: Server,
    wiki: String,
}

async fn fixture() -> Fix {
    let srv = Server::spawn().await;
    let wiki = srv.create_wiki("should-have").await;
    srv.declare_node_type(&wiki, "Claim").await;
    srv.declare_node_property(&wiki, "Claim", "summary", "string")
        .await;
    srv.declare_node_property(&wiki, "Claim", "count", "int")
        .await;
    Fix { srv, wiki }
}

// ---------------------------------------------------------------------------------------------
// Assertion helpers
// ---------------------------------------------------------------------------------------------

/// SH-40 / E1-6: an **engine** refusal is `payload.error = {code, message}` inside the F2 envelope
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
        "E1-6: an engine refusal must NOT carry a root `code`; body: {}",
        r.body
    );
    let e = v
        .pointer("/payload/error")
        .unwrap_or_else(|| panic!("E1-6: expected payload.error; body: {}", r.body));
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

/// SH-40 / E1-6: a **transport** refusal is the top-level `{code, message}` and there is no
/// `payload.error`.
fn transport_error(r: &Resp, status: u16) -> (String, String) {
    assert_eq!(
        r.status, status,
        "expected {status}; got {} — body: {}",
        r.status, r.body
    );
    let v = r.json();
    assert!(
        v.pointer("/payload/error").is_none(),
        "E1-6: a transport refusal must NOT be nested at payload.error; body: {}",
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

/// SH-39: a malformed record is `400 validation_error` whose message **names the field**.
fn validation_naming(r: &Resp, needles: &[&str]) {
    let (code, message) = engine_error(r, 400);
    assert_eq!(
        code, "validation_error",
        "SH-39: a malformed record is `validation_error`; body: {}",
        r.body
    );
    let lower = message.to_lowercase();
    assert!(
        needles.iter().any(|n| lower.contains(&n.to_lowercase())),
        "SH-39: the refusal must name the field ({needles:?}); got {message:?}"
    );
}

/// SH-39 / E1-6: a **read** route's query-param refusal has no envelope to nest in (the lists are
/// plain JSON), so it is the top-level `{code, message}` with `validation_error` — the same place
/// §5.5 shows for the view's filter refusals.
fn read_validation_naming(r: &Resp, needles: &[&str]) {
    let (code, message) = transport_error(r, 400);
    assert_eq!(
        code, "validation_error",
        "SH-39: a bad query parameter is `validation_error`; body: {}",
        r.body
    );
    let lower = message.to_lowercase();
    assert!(
        needles.iter().any(|n| lower.contains(&n.to_lowercase())),
        "SH-39: the refusal must name the parameter ({needles:?}); got {message:?}"
    );
}

/// §5.2: an applied declare/retire is the F2 envelope with `resultVersion:2`, a present decimal
/// `commitToken`, the `result`, and **no** `applied` key.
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
        "§5.2: the applied shape carries resultVersion:2; body: {}",
        r.body
    );
    assert!(
        p.get("applied").is_none(),
        "§5.2: `applied` is the no-op marker only; body: {}",
        r.body
    );
    match p.get("commitToken") {
        Some(Value::String(s)) if !s.is_empty() => {}
        other => panic!(
            "§5.2: a present decimal commitToken was expected; got {other:?} in {}",
            r.body
        ),
    }
    assert!(
        p.get("result").is_some_and(Value::is_object),
        "§5.2: `result` must be the view object; body: {}",
        r.body
    );
    p["result"].clone()
}

/// §5.2 / §5.6: the identical live re-declare is `200 {result, applied:false}`, with **no** token.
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
        "§5.2: an identical live re-declare is `applied:false`; body: {}",
        r.body
    );
    assert!(
        p.get("commitToken").is_none(),
        "SH-34: a no-op returns no token; body: {}",
        r.body
    );
    assert!(
        p.get("result").is_some_and(Value::is_object),
        "§5.2: the no-op carries the view; body: {}",
        r.body
    );
    p["result"].clone()
}

fn keys_of(v: &Value) -> Vec<String> {
    let mut keys: Vec<String> = v
        .as_object()
        .unwrap_or_else(|| panic!("an object was expected: {v}"))
        .keys()
        .cloned()
        .collect();
    keys.sort();
    keys
}

fn assert_keys(v: &Value, expected: &[&str], ctx: &str) {
    let mut want: Vec<String> = expected.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(keys_of(v), want, "{ctx}: the field set moved; body: {v}");
}

/// SH-4 / §4.1: the fact arm carries no `type`. The record's arm literal is `{subjectKind:"fact"}`
/// and SH-40 permits an explicit `null` where a record says "none", so a present `type` must be
/// `null`. (Reported as an erratum candidate: absent vs present-null is not spelled out for the
/// rule view's `appliesTo`.)
fn assert_absent_or_null(v: &Value, key: &str) {
    if let Some(x) = v.get(key) {
        assert!(
            x.is_null(),
            "the fact arm's `{key}` must be absent or null; got {x}"
        );
    }
}

fn rule_path(wiki: &str) -> String {
    format!("/wikis/{wiki}/rules")
}

fn rule_retire_path(wiki: &str, key: &str) -> String {
    format!("/wikis/{wiki}/rules/{key}/retire")
}

fn waiver_path(wiki: &str) -> String {
    format!("/wikis/{wiki}/waivers")
}

fn waiver_retire_path(wiki: &str) -> String {
    format!("/wikis/{wiki}/waivers/retire")
}

async fn list_rules(srv: &Server, wiki: &str, query: &str) -> Resp {
    srv.get(&format!("{}?{}", rule_path(wiki), query)).await
}

async fn list_waivers(srv: &Server, wiki: &str, query: &str) -> Resp {
    srv.get(&format!("{}?{}", waiver_path(wiki), query)).await
}

/// Declare one fact-arm `grounded_by` rule (the fixture rule the waiver cells hang off).
async fn declare_fact_rule(srv: &Server, wiki: &str, key: &str) -> Value {
    let args = rule_args(
        wiki,
        "alice",
        key,
        fact_arm(),
        "grounded_by",
        json!({ "minDistinctDocuments": 3 }),
    );
    let r = srv
        .post(&rule_path(wiki), &envelope("declareRule", args))
        .await;
    applied(&r)
}

// =============================================================================================
// A. The three kinds, the view shape, resolvability
// =============================================================================================

/// **SH-11 / SH-12 / §5.3** — `required_property` on the node arm with a **custom** type declares,
/// `params` echoes **only the authored key** (E1-3: `nonEmpty` is an evaluation default, never
/// materialised), the record lists back, and the list body is the pinned §5.3 shape.
#[tokio::test]
async fn sh11_sh12_required_property_declares_and_lists_its_record() {
    let f = fixture().await;
    let args = rule_args(
        &f.wiki,
        "alice",
        "claim-summary",
        node_arm("Claim"),
        "required_property",
        json!({ "property": "summary" }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", args))
        .await;
    let view = applied(&r);

    assert_eq!(view["wikiId"], f.wiki.as_str());
    assert_eq!(view["ruleKey"], "claim-summary");
    assert_eq!(view["kind"], "required_property");
    assert_eq!(view["severity"], "should");
    assert_eq!(
        view["params"],
        json!({ "property": "summary" }),
        "E1-3: the stored params are exactly the authored form"
    );
    assert_eq!(
        view["appliesTo"],
        json!({ "subjectKind": "node", "type": "Claim", "resolvable": true }),
        "SH-45/E1-2: a declared custom type resolves true"
    );
    assert_eq!(view["caller"], "alice");
    assert_eq!(view["authorship"], authorship());
    assert!(view["retiredAt"].is_null(), "SH-35: no tombstone yet");
    assert!(view["retiredBy"].is_null());
    assert!(
        view["contentHash"].as_str().is_some_and(|h| !h.is_empty()),
        "§4.1: the derived contentHash is present"
    );
    assert!(
        view["createdAt"].as_str().is_some(),
        "§4.1: createdAt is engine-set"
    );

    let r = list_rules(&f.srv, &f.wiki, "offset=0").await;
    assert_eq!(r.status, 200, "§5.3: the list is 200; body: {}", r.body);
    let body = r.json();
    assert_eq!(body["wikiId"], f.wiki.as_str());
    assert_eq!(body["rules"].as_array().unwrap().len(), 1);
    assert_eq!(body["rules"][0], view, "§5.3: the list item is the view");
    assert_eq!(
        body["counts"],
        json!({ "live": 1, "retired": 0, "cap": RULE_CAP, "total": 1 }),
        "§5.3/E1-4: counts describe the wiki and serve the cap"
    );
    assert_eq!(body["integrity"], json!({ "duplicateKeys": 0 }));
    assert_eq!(body["limit"], 50, "§5.3: the list's limit default is 50");
    assert_eq!(body["offset"], 0);
}

/// **SH-11 / SH-15 / §4.2** — `grounded_by` on the **fact** arm: the arm is `{subjectKind:"fact"}`
/// with `resolvable:null` (E1-2: there is no type to resolve), `minDistinctDocuments` echoes, and
/// the record lists back.
#[tokio::test]
async fn sh11_sh15_grounded_by_on_the_fact_arm_declares_and_lists() {
    let f = fixture().await;
    let view = declare_fact_rule(&f.srv, &f.wiki, "fact-grounded-by-3").await;

    assert_eq!(view["ruleKey"], "fact-grounded-by-3");
    assert_eq!(view["kind"], "grounded_by");
    assert_eq!(view["appliesTo"]["subjectKind"], "fact");
    assert!(
        view["appliesTo"]["resolvable"].is_null(),
        "E1-2: the fact arm's resolvable is null; got {}",
        view["appliesTo"]
    );
    assert_absent_or_null(&view["appliesTo"], "type");
    assert_eq!(view["params"], json!({ "minDistinctDocuments": 3 }));

    let r = list_rules(&f.srv, &f.wiki, "includeRetired=false").await;
    assert_eq!(r.status, 200, "§5.3: the list is 200; body: {}", r.body);
    let body = r.json();
    assert_eq!(body["rules"].as_array().unwrap().len(), 1);
    assert_eq!(body["rules"][0]["ruleKey"], "fact-grounded-by-3");
}

/// **SH-11 / §4.2** — `reference_state` on a **built-in kind token** (`Content`) declares, and the
/// omitted `edgeKinds` **is not materialised** (`params` is `{}`, E1-3), while `appliesTo.resolvable`
/// is `true` for a built-in token (E1-2: enumeration never depends on the registry).
#[tokio::test]
async fn sh11_reference_state_on_a_builtin_token_declares_without_materialised_defaults() {
    let f = fixture().await;
    let args = rule_args(
        &f.wiki,
        "alice",
        "content-refs",
        node_arm("Content"),
        "reference_state",
        json!({}),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", args))
        .await;
    let view = applied(&r);

    assert_eq!(view["kind"], "reference_state");
    assert_eq!(
        view["params"],
        json!({}),
        "E1-3: `edgeKinds` = all three is an evaluation default, never stored"
    );
    assert_eq!(
        view["appliesTo"],
        json!({ "subjectKind": "node", "type": "Content", "resolvable": true }),
        "SH-45/E1-2: a built-in kind token resolves true"
    );
}

/// **SH-40 / §4.1** — the `RuleView`'s field set is exactly the pinned twelve, and the node arm's
/// `appliesTo` is exactly `{subjectKind, type, resolvable}`.
#[tokio::test]
async fn sh40_the_rule_view_is_exactly_the_pinned_field_set() {
    let f = fixture().await;
    let view = declare_fact_rule(&f.srv, &f.wiki, "shape-check").await;

    assert_keys(
        &view,
        &[
            "wikiId",
            "ruleKey",
            "appliesTo",
            "kind",
            "params",
            "severity",
            "authorship",
            "caller",
            "createdAt",
            "retiredAt",
            "retiredBy",
            "contentHash",
        ],
        "§4.1: the RuleView field set",
    );
    assert_keys(
        &view["appliesTo"],
        &["subjectKind", "resolvable"],
        "§4.1/SH-45: the fact arm's appliesTo carries the arm and the derived boolean",
    );
    assert_absent_or_null(&view["appliesTo"], "type");
    assert_eq!(keys_of(&view["authorship"]), vec!["authority", "source"]);
    assert_eq!(keys_of(&view["params"]), vec!["minDistinctDocuments"]);

    // The node arm's `appliesTo` carries the type and the derived boolean.
    let args = rule_args(
        &f.wiki,
        "alice",
        "shape-node",
        node_arm("Claim"),
        "required_property",
        json!({ "property": "summary" }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", args))
        .await;
    let node_view = applied(&r);
    assert_keys(
        &node_view["appliesTo"],
        &["subjectKind", "type", "resolvable"],
        "§4.1/SH-45: the node arm's appliesTo",
    );
}

/// **SH-45 / E1-2** — `appliesTo.resolvable` is `true` for a built-in token, `true` for a declared
/// custom type, and `null` for the fact arm, all in one wiki.
#[tokio::test]
async fn sh45_e12_resolvable_is_true_for_builtin_and_custom_types_and_null_for_facts() {
    let f = fixture().await;

    let builtin = applied(
        &f.srv
            .post(
                &rule_path(&f.wiki),
                &envelope(
                    "declareRule",
                    rule_args(
                        &f.wiki,
                        "alice",
                        "res-builtin",
                        node_arm("Reference"),
                        "reference_state",
                        json!({}),
                    ),
                ),
            )
            .await,
    );
    assert_eq!(builtin["appliesTo"]["resolvable"], true);

    let custom = applied(
        &f.srv
            .post(
                &rule_path(&f.wiki),
                &envelope(
                    "declareRule",
                    rule_args(
                        &f.wiki,
                        "alice",
                        "res-custom",
                        node_arm("Claim"),
                        "required_property",
                        json!({ "property": "summary" }),
                    ),
                ),
            )
            .await,
    );
    assert_eq!(
        custom["appliesTo"]["resolvable"], true,
        "SH-45: a declared, non-deprecated custom type resolves true"
    );

    let fact = declare_fact_rule(&f.srv, &f.wiki, "res-fact").await;
    assert!(
        fact["appliesTo"]["resolvable"].is_null(),
        "E1-2: the fact arm resolves null; got {}",
        fact["appliesTo"]
    );
}

/// **SH-42 / §4.6 / §5.6** — the `WaiverView`'s field set is exactly the pinned ten; the subject is
/// SH-4's fact arm; the record lists back with the §5.6 body (`counts` has no `cap`, E1-4).
#[tokio::test]
async fn sh42_waiver_declares_and_lists_the_pinned_view() {
    let f = fixture().await;
    declare_fact_rule(&f.srv, &f.wiki, "waiver-rule").await;
    let subject = fact_subject(&f.wiki, "license");
    let args = waiver_args(
        &f.wiki,
        "alice",
        "waiver-rule",
        subject.clone(),
        "accepted: scanned annex",
    );
    let r = f
        .srv
        .post(&waiver_path(&f.wiki), &envelope("declareWaiver", args))
        .await;
    let view = applied(&r);

    assert_keys(
        &view,
        &[
            "wikiId",
            "ruleKey",
            "subject",
            "reason",
            "authorship",
            "caller",
            "createdAt",
            "retiredAt",
            "retiredBy",
            "contentHash",
        ],
        "§4.6: the WaiverView field set",
    );
    assert_keys(
        &view["subject"],
        &["subjectKind", "wikiId", "factKey"],
        "SH-4: the fact subject arm",
    );
    assert_eq!(view["subject"], subject);
    assert_eq!(view["wikiId"], f.wiki.as_str());
    assert_eq!(view["ruleKey"], "waiver-rule");
    assert_eq!(view["caller"], "alice");
    assert_eq!(view["authorship"], authorship());
    assert_eq!(view["reason"], "accepted: scanned annex");
    assert!(view["retiredAt"].is_null());
    assert!(view["retiredBy"].is_null());
    assert!(view["contentHash"].as_str().is_some_and(|h| !h.is_empty()));

    let r = list_waivers(&f.srv, &f.wiki, "includeRetired=false").await;
    assert_eq!(r.status, 200, "§5.6; body: {}", r.body);
    let body = r.json();
    assert_eq!(body["wikiId"], f.wiki.as_str());
    assert_eq!(body["waivers"].as_array().unwrap().len(), 1);
    assert_eq!(body["waivers"][0], view, "§5.6: the list item is the view");
    assert_eq!(
        body["counts"],
        json!({ "live": 1, "retired": 0, "total": 1 }),
        "E1-4: the waiver counts (no `cap`)"
    );
    assert!(
        body["counts"].get("cap").is_none(),
        "SH-43/E1-4: there is no waiver cap"
    );
    assert_eq!(body["integrity"], json!({ "duplicateKeys": 0 }));
    assert_eq!(body["limit"], 50);
    assert_eq!(body["offset"], 0);
}

// =============================================================================================
// B. `ruleKey` grammar (E1-1) — and on more than one route
// =============================================================================================

/// **SH-39 / E1-1** — the pinned grammar `^[a-z][a-z0-9_-]{0,63}$` **accepts** a hyphenated key (the
/// record's own example) and exactly 64 characters.
#[tokio::test]
async fn sh39_e11_rule_key_grammar_accepts_a_hyphenated_key_and_exactly_64_chars() {
    let f = fixture().await;

    let hyphenated = declare_fact_rule(&f.srv, &f.wiki, "fact-grounded-by-3").await;
    assert_eq!(hyphenated["ruleKey"], "fact-grounded-by-3");

    let sixty_four = "b".repeat(64);
    assert_eq!(sixty_four.len(), 64);
    let long = applied(
        &f.srv
            .post(
                &rule_path(&f.wiki),
                &envelope(
                    "declareRule",
                    rule_args(
                        &f.wiki,
                        "alice",
                        &sixty_four,
                        node_arm("Content"),
                        "reference_state",
                        json!({}),
                    ),
                ),
            )
            .await,
    );
    assert_eq!(long["ruleKey"], sixty_four.as_str());
}

/// **SH-39 / E1-1** — the grammar **refuses** empty, a leading digit, a leading underscore, an
/// uppercase first letter and 65 characters; each is `400 validation_error` naming the field and
/// writes nothing.
#[tokio::test]
async fn sh39_e11_rule_key_grammar_refuses_the_five_bad_shapes() {
    let f = fixture().await;
    let sixty_five = "c".repeat(65);
    let bad = ["", "1digit", "_under", "Uppercase", sixty_five.as_str()];

    for key in bad {
        let args = rule_args(
            &f.wiki,
            "alice",
            key,
            node_arm("Content"),
            "reference_state",
            json!({}),
        );
        let r = f
            .srv
            .post(&rule_path(&f.wiki), &envelope("declareRule", args))
            .await;
        validation_naming(&r, &["ruleKey", "rule key"]);
    }

    let r = list_rules(&f.srv, &f.wiki, "includeRetired=true").await;
    assert_eq!(
        r.json()["counts"]["total"],
        0,
        "SH-39: nothing is written for a bad key"
    );
}

/// **SH-39 / E1-1** — the grammar is checked on **more than one route**: a waiver declare carrying
/// a bad `ruleKey` is the same `400 validation_error` (naming `ruleKey`), not a 404 and not an
/// accepted record.
#[tokio::test]
async fn sh39_e11_rule_key_grammar_is_enforced_on_the_waiver_declare_route() {
    let f = fixture().await;
    declare_fact_rule(&f.srv, &f.wiki, "grammar-rule").await;

    for key in ["", "Bad-Rule", "9lives"] {
        let args = waiver_args(
            &f.wiki,
            "alice",
            key,
            fact_subject(&f.wiki, "license"),
            "reason",
        );
        let r = f
            .srv
            .post(&waiver_path(&f.wiki), &envelope("declareWaiver", args))
            .await;
        validation_naming(&r, &["ruleKey", "rule key"]);
    }

    let r = list_waivers(&f.srv, &f.wiki, "includeRetired=true").await;
    assert_eq!(
        r.json()["counts"]["total"],
        0,
        "SH-39: no waiver row is written for a bad ruleKey"
    );
}

// =============================================================================================
// C. Declare-time refusals (SH-39) — each names the field
// =============================================================================================

/// **SH-11** — `kind` is closed at three values; any other is `400 validation_error` naming the
/// closed set and nothing is written.
#[tokio::test]
async fn sh11_an_unknown_kind_is_refused_naming_the_closed_set() {
    let f = fixture().await;
    let args = rule_args(
        &f.wiki,
        "alice",
        "covers-rule",
        fact_arm(),
        "covers",
        json!({ "minDistinctDocuments": 1 }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", args))
        .await;
    validation_naming(&r, &["covers", "kind"]);
    assert_eq!(
        list_rules(&f.srv, &f.wiki, "includeRetired=true")
            .await
            .json()["counts"]["total"],
        0
    );
}

/// **SH-39 / §4.2** — a `params` key outside the kind's schema is 400 (unknown keys inside `params`
/// are refused, unlike an unknown envelope key), and `minDistinctDocuments:0` is a bad parameter.
#[tokio::test]
async fn sh12_params_outside_the_kind_schema_are_refused() {
    let f = fixture().await;

    let extra = rule_args(
        &f.wiki,
        "alice",
        "extra-param",
        node_arm("Claim"),
        "required_property",
        json!({ "property": "summary", "bogus": true }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", extra))
        .await;
    validation_naming(&r, &["bogus"]);

    let zero = rule_args(
        &f.wiki,
        "alice",
        "zero-min",
        fact_arm(),
        "grounded_by",
        json!({ "minDistinctDocuments": 0 }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", zero))
        .await;
    let (code, _) = engine_error(&r, 400);
    assert_eq!(code, "validation_error", "§4.2: 0 is not a valid minimum");
}

/// **SH-12 / D-R2-5** — `required_property` is node-arm-with-a-custom-type only: on the **fact arm**
/// it is 400.
#[tokio::test]
async fn sh12_required_property_on_the_fact_arm_is_refused() {
    let f = fixture().await;
    let args = rule_args(
        &f.wiki,
        "alice",
        "fact-required",
        fact_arm(),
        "required_property",
        json!({ "property": "summary" }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", args))
        .await;
    validation_naming(&r, &["fact", "required_property", "arm"]);
}

/// **SH-12 / D3-8** — `required_property` on a **built-in kind token** is 400: a built-in has fixed
/// fields and no declared properties.
#[tokio::test]
async fn sh12_required_property_on_a_builtin_token_is_refused() {
    let f = fixture().await;
    let args = rule_args(
        &f.wiki,
        "alice",
        "content-required",
        node_arm("Content"),
        "required_property",
        json!({ "property": "summary" }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", args))
        .await;
    validation_naming(&r, &["Content", "built-in", "builtin", "required_property"]);
}

/// **SH-12** — `nonEmpty:true` on a declaration whose value type is neither `string` nor a list type
/// is 400 at declare time.
#[tokio::test]
async fn sh12_non_empty_on_a_non_string_list_property_is_refused() {
    let f = fixture().await;
    let args = rule_args(
        &f.wiki,
        "alice",
        "count-nonempty",
        node_arm("Claim"),
        "required_property",
        json!({ "property": "count", "nonEmpty": true }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", args))
        .await;
    validation_naming(&r, &["nonEmpty", "count"]);
}

/// **SH-12 / SH-39** — an **undeclared** property is 400 at declare time whose message names the
/// property.
#[tokio::test]
async fn sh12_an_undeclared_property_is_refused_naming_the_field() {
    let f = fixture().await;
    let args = rule_args(
        &f.wiki,
        "alice",
        "typo-property",
        node_arm("Claim"),
        "required_property",
        json!({ "property": "sourse" }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", args))
        .await;
    validation_naming(&r, &["sourse"]);
}

/// **SH-15 / D3-9** — `citingFilter` is `documentTag` only; a declare carrying
/// `citingFilter.citingNodeType` is `400 validation_error` naming it (a deferral, not a typo).
#[tokio::test]
async fn sh15_e1_citing_node_type_is_refused_naming_the_deferral() {
    let f = fixture().await;
    let args = rule_args(
        &f.wiki,
        "alice",
        "citing-node-type",
        fact_arm(),
        "grounded_by",
        json!({
            "minDistinctDocuments": 3,
            "citingFilter": { "citingNodeType": "Decision" }
        }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", args))
        .await;
    validation_naming(&r, &["citingNodeType", "citing_node_type"]);

    // The one supported filter is still accepted.
    let ok = rule_args(
        &f.wiki,
        "alice",
        "document-tag-filter",
        fact_arm(),
        "grounded_by",
        json!({
            "minDistinctDocuments": 3,
            "citingFilter": { "documentTag": "decision" }
        }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", ok))
        .await;
    applied(&r);
}

/// **SH-3** — an unknown `appliesTo.type` and an unknown `subjectKind` are both 400, each naming the
/// field (one arm shape, one discriminator name).
#[tokio::test]
async fn sh3_unknown_applies_to_type_and_unknown_subject_kind_are_refused() {
    let f = fixture().await;

    let unknown_type = rule_args(
        &f.wiki,
        "alice",
        "typo-type",
        node_arm("Cniam"),
        "grounded_by",
        json!({ "minDistinctDocuments": 1 }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", unknown_type))
        .await;
    validation_naming(&r, &["Cniam"]);

    let unknown_arm = rule_args(
        &f.wiki,
        "alice",
        "widget-arm",
        json!({ "subjectKind": "widget" }),
        "grounded_by",
        json!({ "minDistinctDocuments": 1 }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", unknown_arm))
        .await;
    validation_naming(&r, &["subjectKind", "subject kind", "widget"]);
}

/// **SH-3 / N-2 / D3-8** — `Community` is not addressable: a declared community is a `:Community`
/// row, not an `:N` node, so the declare is 400 — never a silently inert rule.
#[tokio::test]
async fn sh3_community_has_no_enumerable_subject_set_and_is_refused() {
    let f = fixture().await;
    let args = rule_args(
        &f.wiki,
        "alice",
        "community-rule",
        node_arm("Community"),
        "grounded_by",
        json!({ "minDistinctDocuments": 1 }),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", args))
        .await;
    validation_naming(&r, &["Community", "enumerable"]);
    assert_eq!(
        list_rules(&f.srv, &f.wiki, "includeRetired=true")
            .await
            .json()["counts"]["total"],
        0,
        "SH-3: no silently inert rule is written"
    );
}

// =============================================================================================
// D. Defaults are not materialised (E1-3)
// =============================================================================================

/// **SH-12 / E1-3** — the same declaration authored with `nonEmpty` absent and with the
/// default-expanded form are **different** declarations: the first stores exactly `{property}`, and
/// re-declaring the expanded form under the same live key is a 409. The same holds for
/// `reference_state`'s `edgeKinds` default of all three.
#[tokio::test]
async fn sh12_e13_evaluation_defaults_are_never_materialised() {
    let f = fixture().await;

    let minimal = rule_args(
        &f.wiki,
        "alice",
        "default-nonempty",
        node_arm("Claim"),
        "required_property",
        json!({ "property": "summary" }),
    );
    let view = applied(
        &f.srv
            .post(&rule_path(&f.wiki), &envelope("declareRule", minimal))
            .await,
    );
    assert_eq!(
        view["params"],
        json!({ "property": "summary" }),
        "E1-3: an omitted `nonEmpty` does not appear in params"
    );

    let expanded = rule_args(
        &f.wiki,
        "alice",
        "default-nonempty",
        node_arm("Claim"),
        "required_property",
        json!({ "property": "summary", "nonEmpty": false }),
    );
    let (code, _) = engine_error(
        &f.srv
            .post(&rule_path(&f.wiki), &envelope("declareRule", expanded))
            .await,
        409,
    );
    assert_eq!(
        code, "conflict",
        "E1-3/SH-34: the authored form is what contentHash compares"
    );

    let minimal_refs = rule_args(
        &f.wiki,
        "alice",
        "default-edge-kinds",
        node_arm("Content"),
        "reference_state",
        json!({}),
    );
    let view = applied(
        &f.srv
            .post(&rule_path(&f.wiki), &envelope("declareRule", minimal_refs))
            .await,
    );
    assert_eq!(view["params"], json!({}), "E1-3: `edgeKinds` is not stored");

    let expanded_refs = rule_args(
        &f.wiki,
        "alice",
        "default-edge-kinds",
        node_arm("Content"),
        "reference_state",
        json!({ "edgeKinds": ["link", "crosslink", "embed"] }),
    );
    let (code, _) = engine_error(
        &f.srv
            .post(&rule_path(&f.wiki), &envelope("declareRule", expanded_refs))
            .await,
        409,
    );
    assert_eq!(
        code, "conflict",
        "E1-3: the expanded default is different content"
    );
}

// =============================================================================================
// E. The cap (SH-30 / E1-9 / D3-7)
// =============================================================================================

/// **SH-30 / E1-9 / D3-7** — 32 live rules are allowed; the **33rd** is `400 validation_error` whose
/// message is E1-9's pinned sentence; retiring one frees a slot.
#[tokio::test]
async fn sh30_e19_the_33rd_live_rule_is_refused_and_retiring_frees_a_slot() {
    let f = fixture().await;
    let mut keys: Vec<String> = Vec::new();
    for i in 0..RULE_CAP {
        let key = format!("cap-{i:02}");
        let args = rule_args(
            &f.wiki,
            "alice",
            &key,
            node_arm("Content"),
            "reference_state",
            json!({}),
        );
        let r = f
            .srv
            .post(&rule_path(&f.wiki), &envelope("declareRule", args))
            .await;
        applied(&r);
        keys.push(key);
    }

    let over = rule_args(
        &f.wiki,
        "alice",
        "cap-32",
        node_arm("Content"),
        "reference_state",
        json!({}),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", over))
        .await;
    let (code, message) = engine_error(&r, 400);
    assert_eq!(code, "validation_error");
    assert_eq!(
        message.trim(),
        CAP_MESSAGE,
        "E1-9: the cap refusal message is pinned"
    );

    let r = f
        .srv
        .post(
            &rule_retire_path(&f.wiki, &keys[0]),
            &envelope(
                "retireRule",
                json!({ "caller": "alice", "wikiId": f.wiki, "authorship": authorship() }),
            ),
        )
        .await;
    applied(&r);

    let retry = rule_args(
        &f.wiki,
        "alice",
        "cap-32",
        node_arm("Content"),
        "reference_state",
        json!({}),
    );
    let r = f
        .srv
        .post(&rule_path(&f.wiki), &envelope("declareRule", retry))
        .await;
    applied(&r);

    let body = list_rules(&f.srv, &f.wiki, "includeRetired=true")
        .await
        .json();
    assert_eq!(body["counts"]["live"], RULE_CAP, "SH-30: 32 live again");
    assert_eq!(body["counts"]["retired"], 1);
    assert_eq!(body["counts"]["total"], RULE_CAP + 1);
    assert_eq!(body["counts"]["cap"], RULE_CAP);
}

// =============================================================================================
// F. Lifecycle (SH-34 / SH-35)
// =============================================================================================

/// **SH-34 / SH-35** — identical live re-declare is `200 applied:false` with no token; changed
/// content under a live key is 409; a **retired** key is terminal (409); retire is a tombstone that
/// keeps `createdAt`/authorship and adds `retiredAt`/`retiredBy`; a double retire is
/// `200 applied:false`; an unknown key is 404 `not_found`.
#[tokio::test]
async fn sh34_sh35_rule_lifecycle_noop_conflict_terminal_and_double_retire() {
    let f = fixture().await;
    let first = declare_fact_rule(&f.srv, &f.wiki, "lifecycle").await;
    let created_at = first["createdAt"].clone();

    // Identical live re-declare: applied:false, no token, the same row.
    let same = rule_args(
        &f.wiki,
        "alice",
        "lifecycle",
        fact_arm(),
        "grounded_by",
        json!({ "minDistinctDocuments": 3 }),
    );
    let again = noop(
        &f.srv
            .post(&rule_path(&f.wiki), &envelope("declareRule", same))
            .await,
    );
    assert_eq!(
        again["createdAt"], created_at,
        "SH-34: no commit, no new row"
    );
    assert_eq!(again["contentHash"], first["contentHash"]);

    // Same live key, different content: 409.
    let changed = rule_args(
        &f.wiki,
        "alice",
        "lifecycle",
        fact_arm(),
        "grounded_by",
        json!({ "minDistinctDocuments": 4 }),
    );
    let (code, _) = engine_error(
        &f.srv
            .post(&rule_path(&f.wiki), &envelope("declareRule", changed))
            .await,
        409,
    );
    assert_eq!(
        code, "conflict",
        "SH-34: different content under a live key"
    );

    // Retire: tombstone, kept provenance.
    let retired = applied(
        &f.srv
            .post(
                &rule_retire_path(&f.wiki, "lifecycle"),
                &envelope(
                    "retireRule",
                    json!({ "caller": "alice", "wikiId": f.wiki, "authorship": authorship() }),
                ),
            )
            .await,
    );
    assert!(retired["retiredAt"].as_str().is_some(), "SH-35: retiredAt");
    assert_eq!(retired["retiredBy"]["caller"], "alice");
    assert_eq!(retired["retiredBy"]["authorship"], authorship());
    assert_eq!(retired["createdAt"], created_at, "SH-35: createdAt is kept");
    assert_eq!(retired["authorship"], authorship());

    // Double retire: applied:false.
    let twice = noop(
        &f.srv
            .post(
                &rule_retire_path(&f.wiki, "lifecycle"),
                &envelope(
                    "retireRule",
                    json!({ "caller": "alice", "wikiId": f.wiki, "authorship": authorship() }),
                ),
            )
            .await,
    );
    assert!(twice["retiredAt"].as_str().is_some());

    // A retired rule key is terminal.
    let (code, _) = engine_error(
        &f.srv
            .post(
                &rule_path(&f.wiki),
                &envelope(
                    "declareRule",
                    rule_args(
                        &f.wiki,
                        "alice",
                        "lifecycle",
                        fact_arm(),
                        "grounded_by",
                        json!({ "minDistinctDocuments": 3 }),
                    ),
                ),
            )
            .await,
        409,
    );
    assert_eq!(
        code, "conflict",
        "SH-34: a rule key is terminal once retired"
    );

    // An unknown key on retire is 404 `not_found`.
    let (code, _) = engine_error(
        &f.srv
            .post(
                &rule_retire_path(&f.wiki, "never-declared"),
                &envelope(
                    "retireRule",
                    json!({ "caller": "alice", "wikiId": f.wiki, "authorship": authorship() }),
                ),
            )
            .await,
        404,
    );
    assert_eq!(code, "not_found", "SH-38");

    // The tombstone is readable through the paged list.
    let body = list_rules(&f.srv, &f.wiki, "includeRetired=true")
        .await
        .json();
    assert_eq!(body["rules"].as_array().unwrap().len(), 1);
    assert!(body["rules"][0]["retiredAt"].as_str().is_some());
    assert_eq!(body["counts"]["live"], 0);
    assert_eq!(body["counts"]["retired"], 1);
}

// =============================================================================================
// G. Waivers (SH-42 / SH-43 / SH-38 / E1-4 / E1-5)
// =============================================================================================

/// **SH-43 / SH-38** — one live row per identity: identical re-declare is `applied:false`, a
/// different reason under the same live identity is 409; a retire marks the live row, a second
/// retire is `applied:false`, and an identity with **no row at all** is 404 `not_found`.
#[tokio::test]
async fn sh43_one_live_waiver_per_identity_and_the_retire_fail_states() {
    let f = fixture().await;
    declare_fact_rule(&f.srv, &f.wiki, "w-rule").await;
    let subject = fact_subject(&f.wiki, "license");

    let args = waiver_args(&f.wiki, "alice", "w-rule", subject.clone(), "first reason");
    let first = applied(
        &f.srv
            .post(&waiver_path(&f.wiki), &envelope("declareWaiver", args))
            .await,
    );

    let same = waiver_args(&f.wiki, "alice", "w-rule", subject.clone(), "first reason");
    let again = noop(
        &f.srv
            .post(&waiver_path(&f.wiki), &envelope("declareWaiver", same))
            .await,
    );
    assert_eq!(
        again["createdAt"], first["createdAt"],
        "SH-43: one live row"
    );

    let different = waiver_args(&f.wiki, "alice", "w-rule", subject.clone(), "second reason");
    let (code, _) = engine_error(
        &f.srv
            .post(&waiver_path(&f.wiki), &envelope("declareWaiver", different))
            .await,
        409,
    );
    assert_eq!(
        code, "conflict",
        "SH-43: a live waiver with different content"
    );

    let retired = applied(
        &f.srv
            .post(
                &waiver_retire_path(&f.wiki),
                &envelope(
                    "retireWaiver",
                    json!({
                        "caller": "alice",
                        "wikiId": f.wiki,
                        "ruleKey": "w-rule",
                        "subject": subject,
                        "authorship": authorship(),
                    }),
                ),
            )
            .await,
    );
    assert!(retired["retiredAt"].as_str().is_some());
    assert_eq!(retired["retiredBy"]["caller"], "alice");

    // No live row, history exists ⇒ applied:false.
    let no_op = noop(
        &f.srv
            .post(
                &waiver_retire_path(&f.wiki),
                &envelope(
                    "retireWaiver",
                    json!({
                        "caller": "alice",
                        "wikiId": f.wiki,
                        "ruleKey": "w-rule",
                        "subject": subject,
                        "authorship": authorship(),
                    }),
                ),
            )
            .await,
    );
    assert!(
        no_op["retiredAt"].as_str().is_some(),
        "SH-43: history is readable"
    );

    // No row at all ⇒ 404 not_found.
    let (code, _) = engine_error(
        &f.srv
            .post(
                &waiver_retire_path(&f.wiki),
                &envelope(
                    "retireWaiver",
                    json!({
                        "caller": "alice",
                        "wikiId": f.wiki,
                        "ruleKey": "w-rule",
                        "subject": fact_subject(&f.wiki, "never-existed"),
                        "authorship": authorship(),
                    }),
                ),
            )
            .await,
        404,
    );
    assert_eq!(code, "not_found", "SH-38: no waiver row at all");
}

/// **SH-43 / N-1 / N-19** — a declare when only **retired** rows exist creates a **new live row**
/// (a token, a new `createdAt`), the tombstone stays readable, the list reads newest-first, and
/// `integrity.duplicateKeys` stays 0 across the generation.
#[tokio::test]
async fn sh43_retire_then_redeclare_creates_a_new_live_row_and_keeps_the_tombstone() {
    let f = fixture().await;
    declare_fact_rule(&f.srv, &f.wiki, "gen-rule").await;
    let subject = fact_subject(&f.wiki, "license");
    let reason = "accepted: scanned annex";

    let first = applied(
        &f.srv
            .post(
                &waiver_path(&f.wiki),
                &envelope(
                    "declareWaiver",
                    waiver_args(&f.wiki, "alice", "gen-rule", subject.clone(), reason),
                ),
            )
            .await,
    );

    applied(
        &f.srv
            .post(
                &waiver_retire_path(&f.wiki),
                &envelope(
                    "retireWaiver",
                    json!({
                        "caller": "alice",
                        "wikiId": f.wiki,
                        "ruleKey": "gen-rule",
                        "subject": subject,
                        "authorship": authorship(),
                    }),
                ),
            )
            .await,
    );

    // Same identity, same content, only retired rows exist ⇒ a NEW live row (not applied:false).
    let second = applied(
        &f.srv
            .post(
                &waiver_path(&f.wiki),
                &envelope(
                    "declareWaiver",
                    waiver_args(&f.wiki, "alice", "gen-rule", subject.clone(), reason),
                ),
            )
            .await,
    );
    assert!(second["retiredAt"].is_null(), "SH-43: the new row is live");

    let body = list_waivers(&f.srv, &f.wiki, "includeRetired=true")
        .await
        .json();
    let rows = body["waivers"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "SH-43: the tombstone is kept as history");
    assert!(
        rows[0]["retiredAt"].is_null(),
        "§5.6: newest-first, so the live row leads"
    );
    assert!(
        rows[1]["retiredAt"].as_str().is_some(),
        "SH-43: the older row is the retired tombstone"
    );
    assert!(
        rows[0]["createdAt"].as_str() >= rows[1]["createdAt"].as_str(),
        "SH-43: newest first by createdAt"
    );
    assert_eq!(rows[0]["contentHash"], first["contentHash"]);
    assert_eq!(
        body["counts"],
        json!({ "live": 1, "retired": 1, "total": 2 }),
        "E1-4: counts span the history"
    );
    assert_eq!(
        body["integrity"]["duplicateKeys"], 0,
        "N-19: a retire→re-declare pair is the conforming state"
    );

    let live_only = list_waivers(&f.srv, &f.wiki, "includeRetired=false")
        .await
        .json();
    assert_eq!(live_only["waivers"].as_array().unwrap().len(), 1);
    assert_eq!(
        live_only["counts"], body["counts"],
        "E1-4: includeRetired filters the array only, never a count"
    );
}

/// **SH-42 / E1-5** — a waiver is identity-addressed: declaring one for a **non-live** node, a
/// **never-existed (deleted) fact**, or a subject whose **arm differs** from the rule's `appliesTo`
/// is **accepted** (`200`, a row), never a 400 — the engine checks neither existence nor the arm,
/// because an acceptance must be declarable ahead of the thing it accepts. (Its record-half
/// *inertness* is unit 2's evaluation; this cell asserts unit 1's acceptance and the rows.)
#[tokio::test]
async fn sh42_e15_waivers_on_nonlive_deleted_and_arm_mismatched_subjects_are_accepted() {
    let f = fixture().await;
    declare_fact_rule(&f.srv, &f.wiki, "inert-rule").await;

    // (a) the rule's own subject — "satisfied or not" is not knowable at unit 1; accepted anyway.
    applied(
        &f.srv
            .post(
                &waiver_path(&f.wiki),
                &envelope(
                    "declareWaiver",
                    waiver_args(
                        &f.wiki,
                        "alice",
                        "inert-rule",
                        fact_subject(&f.wiki, "license"),
                        "standing acceptance",
                    ),
                ),
            )
            .await,
    );

    // (b) a fact key that no live fact carries (a deleted / not-yet-created subject).
    applied(
        &f.srv
            .post(
                &waiver_path(&f.wiki),
                &envelope(
                    "declareWaiver",
                    waiver_args(
                        &f.wiki,
                        "alice",
                        "inert-rule",
                        fact_subject(&f.wiki, "not-yet-authored"),
                        "declared ahead of the fact",
                    ),
                ),
            )
            .await,
    );

    // (c) a node subject on a fact-arm rule — an arm mismatch.
    applied(
        &f.srv
            .post(
                &waiver_path(&f.wiki),
                &envelope(
                    "declareWaiver",
                    waiver_args(
                        &f.wiki,
                        "alice",
                        "inert-rule",
                        node_subject("doc-absent", "node-absent"),
                        "arm mismatch is inert, not a 400",
                    ),
                ),
            )
            .await,
    );

    let body = list_waivers(&f.srv, &f.wiki, "includeRetired=false")
        .await
        .json();
    assert_eq!(
        body["counts"]["live"], 3,
        "E1-5: three identity-addressed rows exist"
    );
}

/// **E1-4 / L-5 / SH-28 (N-26)** — `counts` describe the wiki, not the page or the filter, so
/// `includeRetired` leaves them identical on **both** lists; `includeRetired` accepts only the
/// boolean grammar (`TRUE` is accepted case-insensitively, `maybe` is 400 naming the parameter); and
/// an `offset` past the end is a valid empty page with `counts` **and** `integrity` present.
#[tokio::test]
async fn e14_counts_are_filter_independent_and_include_retired_is_a_closed_grammar() {
    let f = fixture().await;

    // Two rules, one retired.
    for key in ["counts-a", "counts-b"] {
        declare_fact_rule(&f.srv, &f.wiki, key).await;
    }
    applied(
        &f.srv
            .post(
                &rule_retire_path(&f.wiki, "counts-a"),
                &envelope(
                    "retireRule",
                    json!({ "caller": "alice", "wikiId": f.wiki, "authorship": authorship() }),
                ),
            )
            .await,
    );

    // Two waivers, one retired.
    for fact in ["f1", "f2"] {
        applied(
            &f.srv
                .post(
                    &waiver_path(&f.wiki),
                    &envelope(
                        "declareWaiver",
                        waiver_args(
                            &f.wiki,
                            "alice",
                            "counts-b",
                            fact_subject(&f.wiki, fact),
                            "accepted",
                        ),
                    ),
                )
                .await,
        );
    }
    applied(
        &f.srv
            .post(
                &waiver_retire_path(&f.wiki),
                &envelope(
                    "retireWaiver",
                    json!({
                        "caller": "alice",
                        "wikiId": f.wiki,
                        "ruleKey": "counts-b",
                        "subject": fact_subject(&f.wiki, "f1"),
                        "authorship": authorship(),
                    }),
                ),
            )
            .await,
    );

    // Rules: includeRetired filters only the array.
    let without = list_rules(&f.srv, &f.wiki, "includeRetired=false")
        .await
        .json();
    let with = list_rules(&f.srv, &f.wiki, "includeRetired=true")
        .await
        .json();
    let counts = json!({ "live": 1, "retired": 1, "cap": RULE_CAP, "total": 2 });
    assert_eq!(without["counts"], counts, "E1-4: counts ignore the filter");
    assert_eq!(with["counts"], counts, "E1-4: counts ignore the filter");
    assert_eq!(without["rules"].as_array().unwrap().len(), 1);
    assert_eq!(with["rules"].as_array().unwrap().len(), 2);

    // Waivers: same, and no `cap`.
    let without = list_waivers(&f.srv, &f.wiki, "includeRetired=false")
        .await
        .json();
    let with = list_waivers(&f.srv, &f.wiki, "includeRetired=true")
        .await
        .json();
    let counts = json!({ "live": 1, "retired": 1, "total": 2 });
    assert_eq!(without["counts"], counts, "E1-4: the waiver counts");
    assert_eq!(with["counts"], counts);
    assert_eq!(without["waivers"].as_array().unwrap().len(), 1);
    assert_eq!(with["waivers"].as_array().unwrap().len(), 2);
    assert!(with["counts"].get("cap").is_none(), "SH-43: no waiver cap");

    // L-5 (a): a closed boolean grammar on both lists.
    for path in [
        format!("{}?includeRetired=maybe", rule_path(&f.wiki)),
        format!("{}?includeRetired=maybe", waiver_path(&f.wiki)),
    ] {
        let r = f.srv.get(&path).await;
        read_validation_naming(&r, &["includeRetired", "include_retired"]);
    }
    let r = list_rules(&f.srv, &f.wiki, "includeRetired=TRUE").await;
    assert_eq!(r.status, 200, "L-5: the grammar is case-insensitive");

    // N-26 / SH-28: an offset past the end is a valid empty page on both lists.
    let rules = list_rules(&f.srv, &f.wiki, "offset=99&includeRetired=true").await;
    assert_eq!(
        rules.status, 200,
        "N-26: no 416/404/400; body: {}",
        rules.body
    );
    let body = rules.json();
    assert_eq!(body["rules"].as_array().unwrap().len(), 0);
    assert!(body.get("counts").is_some(), "N-26: counts present");
    assert!(body.get("integrity").is_some(), "N-26: integrity present");

    let waivers = list_waivers(&f.srv, &f.wiki, "offset=99&includeRetired=true").await;
    assert_eq!(waivers.status, 200, "N-26; body: {}", waivers.body);
    let body = waivers.json();
    assert_eq!(body["waivers"].as_array().unwrap().len(), 0);
    assert!(body.get("counts").is_some());
    assert!(body.get("integrity").is_some());
}

// =============================================================================================
// H. Refusal placement (E1-6 / SH-40 / SH-37)
// =============================================================================================

/// **SH-40 / E1-6** — an **engine** refusal sits at `payload.error` inside the F2 envelope with no
/// root `code`; a **transport** refusal sits at the top level with no `payload.error`; an unknown
/// method is 422; a missing `caller`/`authorship` is 400 `invalid_envelope`. `applied`/`failedOp`
/// are batch-only and appear nowhere here.
#[tokio::test]
async fn sh40_e16_refusal_nesting_is_engine_payload_error_vs_transport_top_level() {
    let f = fixture().await;
    let path = rule_path(&f.wiki);

    // Engine refusal: unknown kind ⇒ 400 at payload.error, no root code, no batch keys.
    let r = f
        .srv
        .post(
            &path,
            &envelope(
                "declareRule",
                rule_args(
                    &f.wiki,
                    "alice",
                    "nest-engine",
                    fact_arm(),
                    "covers",
                    json!({ "minDistinctDocuments": 1 }),
                ),
            ),
        )
        .await;
    let (code, _) = engine_error(&r, 400);
    assert_eq!(code, "validation_error");
    let v = r.json();
    assert!(
        v.get("payload").is_some(),
        "E1-6: the F2 envelope is present"
    );
    assert!(
        v.get("failedOp").is_none(),
        "SH-40: `failedOp` is batch-only"
    );
    assert!(v.get("applied").is_none(), "SH-40: `applied` is batch-only");

    // Transport: malformed JSON ⇒ 400 `invalid_json` at the top level.
    let r = f.srv.post_raw(&path, "{\"schemaVersion\":1,").await;
    let (code, _) = transport_error(&r, 400);
    assert_eq!(code, "invalid_json", "§5.7: malformed JSON");

    // Transport: unknown method ⇒ 422 `unknown_method` at the top level.
    let r = f
        .srv
        .post(
            &path,
            &envelope(
                "declareRuleX",
                rule_args(
                    &f.wiki,
                    "alice",
                    "unknown-method",
                    fact_arm(),
                    "grounded_by",
                    json!({ "minDistinctDocuments": 1 }),
                ),
            ),
        )
        .await;
    let (code, _) = transport_error(&r, 422);
    assert_eq!(code, "unknown_method", "§5.7: the transport-decode status");

    // Transport: missing `caller` / missing `authorship` ⇒ 400 `invalid_envelope`.
    let no_caller = json!({
        "caller": null,
        "wikiId": f.wiki,
        "ruleKey": "no-caller",
        "appliesTo": fact_arm(),
        "kind": "grounded_by",
        "params": { "minDistinctDocuments": 1 },
        "severity": "should",
        "authorship": authorship(),
    });
    let mut args = no_caller;
    args.as_object_mut().unwrap().remove("caller");
    let r = f.srv.post(&path, &envelope("declareRule", args)).await;
    let (code, _) = transport_error(&r, 400);
    assert_eq!(code, "invalid_envelope", "SH-33/§5.7: a caller is required");

    let mut args = rule_args(
        &f.wiki,
        "alice",
        "no-authorship",
        fact_arm(),
        "grounded_by",
        json!({ "minDistinctDocuments": 1 }),
    );
    args.as_object_mut().unwrap().remove("authorship");
    let r = f.srv.post(&path, &envelope("declareRule", args)).await;
    let (code, _) = transport_error(&r, 400);
    assert_eq!(
        code, "invalid_envelope",
        "SH-33/§5.7: an authorship record is required"
    );
}

/// **SH-37 / E1-7** — an unknown wiki is 404 `wiki_not_found` on the **six record routes** of unit 1
/// (the seventh is unit 2): `payload.error` on the four write routes, the top-level `{code,message}`
/// on the two plain-JSON lists.
#[tokio::test]
async fn sh37_e17_unknown_wiki_is_404_on_the_six_record_routes() {
    let f = fixture().await;
    let ghost = "wiki-does-not-exist";
    let subject = fact_subject(ghost, "license");

    let writes = [
        (
            format!("/wikis/{ghost}/rules"),
            envelope(
                "declareRule",
                rule_args(
                    ghost,
                    "alice",
                    "ghost-rule",
                    fact_arm(),
                    "grounded_by",
                    json!({ "minDistinctDocuments": 1 }),
                ),
            ),
        ),
        (
            format!("/wikis/{ghost}/rules/ghost-rule/retire"),
            envelope(
                "retireRule",
                json!({ "caller": "alice", "wikiId": ghost, "authorship": authorship() }),
            ),
        ),
        (
            format!("/wikis/{ghost}/waivers"),
            envelope(
                "declareWaiver",
                waiver_args(ghost, "alice", "ghost-rule", subject.clone(), "accepted"),
            ),
        ),
        (
            format!("/wikis/{ghost}/waivers/retire"),
            envelope(
                "retireWaiver",
                json!({
                    "caller": "alice",
                    "wikiId": ghost,
                    "ruleKey": "ghost-rule",
                    "subject": subject,
                    "authorship": authorship(),
                }),
            ),
        ),
    ];
    for (path, body) in writes {
        let r = f.srv.post(&path, &body).await;
        let (code, _) = engine_error(&r, 404);
        assert_eq!(code, "wiki_not_found", "SH-37: {path}");
    }

    for path in [
        format!("/wikis/{ghost}/rules"),
        format!("/wikis/{ghost}/waivers"),
    ] {
        let r = f.srv.get(&path).await;
        let (code, _) = transport_error(&r, 404);
        assert_eq!(code, "wiki_not_found", "SH-37 (plain-JSON list): {path}");
    }
}

// =============================================================================================
// I. Boundary — no change row, no new kind
// =============================================================================================

/// **SH-26 / SH-1 / §5.1** — a rule or waiver write emits **no `/changes` row** (the
/// ontology-declaration token model), so the closed 21-token `kind` set is untouched. The control
/// write (`createDocument`) moves the feed, proving the instrument; every observed kind is a member
/// of the contract's 21.
#[tokio::test]
async fn sh26_rule_and_waiver_writes_emit_no_change_row_and_no_new_kind() {
    let f = fixture().await;

    // Open the feed: the cursor-first frame is emitted on every connection (§4.7).
    let resp = f
        .srv
        .client
        .get(format!("{}/changes", f.srv.base))
        .send()
        .await
        .expect("GET /changes");
    assert_eq!(resp.status().as_u16(), 200, "§4.7: the feed is 200");
    let mut stream = resp.bytes_stream();
    let mut feed = String::new();
    pump(&mut stream, &mut feed, Duration::from_secs(10), true, |s| {
        s.contains("\"type\":\"cursor\"")
    })
    .await;
    let c0 = cursor_in(&feed).unwrap_or_else(|| panic!("no cursor-first frame: {feed:?}"));

    // Control: a document write MUST move the feed.
    let create = envelope(
        "createDocument",
        json!({
            "caller": "user:alice",
            "wikiId": f.wiki,
            "body": { "title": "feed control", "tags": [], "author": null }
        }),
    );
    let r = f.srv.post("/documents", &create).await;
    assert_eq!(r.status, 200, "control createDocument: {}", r.body);
    pump(&mut stream, &mut feed, Duration::from_secs(10), true, |s| {
        s.matches("\"type\":\"change\"").count() >= 1
    })
    .await;
    let after_control = feed.matches("\"type\":\"change\"").count();
    assert!(
        after_control >= 1,
        "the control write framed a change: {feed:?}"
    );
    assert!(
        feed.contains("\"kind\":\"create_document\""),
        "§4.7: a document create frames its own kind: {feed:?}"
    );
    let c1 = cursors_in(&feed)
        .pop()
        .unwrap_or_else(|| panic!("no cursor after the control write: {feed:?}"));
    let c0_num: u64 = c0.parse().expect("§4.7: the cursor is a decimal seq");
    let c1_num: u64 = c1.parse().expect("§4.7: the cursor is a decimal seq");
    assert!(
        c1_num > c0_num,
        "the control write must advance the feed cursor ({c0} → {c1})"
    );

    // A rule write and a waiver write emit nothing.
    let rule = applied(
        &f.srv
            .post(
                &rule_path(&f.wiki),
                &envelope(
                    "declareRule",
                    rule_args(
                        &f.wiki,
                        "alice",
                        "boundary-rule",
                        fact_arm(),
                        "grounded_by",
                        json!({ "minDistinctDocuments": 1 }),
                    ),
                ),
            )
            .await,
    );
    assert!(rule["createdAt"].as_str().is_some());

    applied(
        &f.srv
            .post(
                &waiver_path(&f.wiki),
                &envelope(
                    "declareWaiver",
                    waiver_args(
                        &f.wiki,
                        "alice",
                        "boundary-rule",
                        fact_subject(&f.wiki, "license"),
                        "accepted",
                    ),
                ),
            )
            .await,
    );

    // Drain for a bounded window: a row appended at any point in this window would frame.
    pump(
        &mut stream,
        &mut feed,
        Duration::from_millis(1200),
        false,
        |_| false,
    )
    .await;
    assert_eq!(
        feed.matches("\"type\":\"change\"").count(),
        after_control,
        "SH-26/§5.1: a rule or waiver write emits NO /changes row: {feed:?}"
    );
    assert_eq!(
        cursors_in(&feed).pop().as_deref(),
        Some(c1.as_str()),
        "§5.1: the feed cursor does not move for a record write"
    );

    // Every kind the feed framed is in the closed 21-token contract set.
    assert_eq!(CHANGE_KINDS.len(), 21, "§4.7: the closed set is 21 tokens");
    let observed: BTreeSet<String> = kinds_in(&feed).into_iter().collect();
    for kind in &observed {
        assert!(
            CHANGE_KINDS.contains(&kind.as_str()),
            "§4.7: `{kind}` is outside the closed 21-token set"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// SSE helpers
// ---------------------------------------------------------------------------------------------

fn cursor_in(feed: &str) -> Option<String> {
    let needle = "\"type\":\"cursor\"";
    let start = feed.find(needle)?;
    let rest = &feed[start..];
    let key = "\"cursor\":\"";
    let s = rest.find(key)? + key.len();
    let e = rest[s..].find('"')? + s;
    Some(rest[s..e].to_string())
}

fn cursors_in(feed: &str) -> Vec<String> {
    let key = "\"cursor\":\"";
    let mut out = Vec::new();
    let mut rest = feed;
    while let Some(i) = rest.find(key) {
        let tail = &rest[i + key.len()..];
        match tail.find('"') {
            Some(e) => out.push(tail[..e].to_string()),
            None => break,
        }
        rest = tail;
    }
    out
}

fn kinds_in(feed: &str) -> Vec<String> {
    let key = "\"kind\":\"";
    let mut out = Vec::new();
    let mut rest = feed;
    while let Some(i) = rest.find(key) {
        let tail = &rest[i + key.len()..];
        match tail.find('"') {
            Some(e) => out.push(tail[..e].to_string()),
            None => break,
        }
        rest = tail;
    }
    out
}

/// Pump the SSE stream for at most `window`. With `stop_on_done`, returns as soon as `done` holds;
/// otherwise drains the window and returns `done(feed)`.
async fn pump<S, B, E>(
    stream: &mut S,
    feed: &mut String,
    window: Duration,
    stop_on_done: bool,
    done: impl Fn(&str) -> bool,
) where
    S: futures::Stream<Item = Result<B, E>> + Unpin,
    B: AsRef<[u8]>,
    E: std::fmt::Debug,
{
    let start = Instant::now();
    while start.elapsed() < window {
        let remaining = window.saturating_sub(start.elapsed());
        let slice = std::cmp::min(remaining, Duration::from_millis(250));
        match tokio::time::timeout(slice, stream.next()).await {
            Ok(Some(Ok(chunk))) => {
                feed.push_str(&String::from_utf8_lossy(chunk.as_ref()));
                if stop_on_done && done(feed) {
                    return;
                }
            }
            Ok(Some(Err(e))) => panic!("the change feed failed: {e:?}"),
            Ok(None) => return,
            Err(_) => {}
        }
    }
}
