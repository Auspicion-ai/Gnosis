//! `ONTOLOGY-SHOULD-HAVE` — **unit 1**: the rule and waiver records (no
//! evaluation).
//!
//! Authority: `docs/specs/ontology-should-have-review.md` (47 clauses
//! `SH-1`…`SH-47`, decisions D3-1…D3-10), read with the wire-shape references it
//! cites: `engine-wire-contract.md` §4.3/§11 (the canonical `{code,message}`
//! refusal, the 24-row code table) and `ontology-surface-spec.md` §3.4 (the
//! declaration no-op shape) / §9 Q1 (the identifier grammar). Harness idiom
//! (spawn/hand-over/HTTP helpers) is copied from `tests/batched_writes.rs`; the
//! assertions are derived from the should-have spec alone.
//!
//! ## Unit-1 scope (the clauses of record)
//!
//! SH-3, SH-4 (subject arms), SH-5…SH-16 (the hard/soft boundary's record half,
//! kinds, params, declare-time validation), SH-30 (the 32-live cap), SH-33
//! (transport-only auth + the recorded caller/authorship), SH-34/SH-35 (declare
//! idempotency, retired-key terminality, the tombstone, the paged list),
//! SH-36…SH-39 (the manual override's record half, the surface, the fail-states
//! and codes), SH-42/SH-43 (the waiver record and its lifecycle), SH-44
//! (enumerate-or-400), SH-45 (resolvability at declare), and §4.8 (uniqueness per
//! record type).
//!
//! **Out of scope — unit 2, deliberately no cells:** the evaluation, the score,
//! its ordering, the incomplete view, the aggregates and the view's paging
//! (`SH-17`…`SH-29`, `SH-31`, `SH-32`, `SH-46`, `SH-47`). Two clauses straddle
//! the boundary and are tested for their unit-1 half only, marked `UNIT-2 HALF:`
//! at the cell: SH-8/SH-42 (an approval writes no record — the zero-credit half
//! is the view's) and SH-42's inert waiver (accepted as a record — the `waived`
//! aggregate is the view's). `SH-9`/`SH-10` are pure evaluation and have no cell
//! here. The 7th route (`GET /wikis/:id/incomplete`) is unit 2, so SH-37's
//! "all seven routes" is asserted over the six record routes.
//!
//! ## Readings this file pins
//!
//! Errata **E1** (spec §13) closed the readings this file first left open, and
//! the cells below pin them — a cell that only asserted `presence` where E1 pins
//! a value would stay green through a regression, which is exactly what the
//! U1b pass fixed:
//!
//! 1. **`ruleKey` grammar (E1-1)** — `^[a-z][a-z0-9_-]{0,63}$`, deliberately not
//!    the type or property grammar. It is enforced on **all four write paths**
//!    (rule declare/retire, waiver declare/retire): `""`, `"bad key"`, `"Bad"`,
//!    `"1abc"`, `"_x"` and a 65-character key are 400, while a hyphenated key and
//!    a 64-character key declare.
//! 2. **`appliesTo.resolvable` (E1-2)** — **`true`** on a node arm naming a
//!    built-in kind token, **`null`** on the fact arm, `true` on a live custom
//!    type. The `false` case needs an absent/`deprecated` type and no v1 route
//!    produces one (E1-8), so no cell here claims it.
//! 3. **The refusal's placement (E1-6)** — an **engine** refusal on the four
//!    envelope (write) routes is `payload.error = {code, message}` and carries
//!    **no** root `code`; a **transport** refusal, and every refusal on a
//!    plain-JSON read, is the top-level `{code, message}` with **no**
//!    `payload.error`. Every cell states its placement through
//!    `assert_engine_refusal` / `assert_transport_refusal` — no helper searches
//!    all three placements, so a refusal that moved would go red.
//! 4. **`params` defaults (E1-3)** — defaults are **evaluation** defaults: the
//!    stored record and its `RuleView` echo only the keys the caller authored,
//!    and `contentHash` compares that authored form (so `params:{}` and the
//!    all-three `edgeKinds` form are different content under one key ⇒ 409).
//! 5. **`params` is an object (M4)** — §4.1 types it as an object, so an
//!    omitted `params` and an explicit `params: null` both decode to `{}` and
//!    are served as `{}`.

use std::io::BufRead;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde_json::{json, Value};

use gnosis::wire::BATCH_METHODS;

// ===========================================================================
// The transport harness (the `tests/batched_writes.rs` idiom)
// ===========================================================================

/// The compiled server binary (Cargo sets this once the `[[bin]]` exists).
const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");

/// §AUTH §7.3 — the hand-over frame's fixed prefix.
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// Reserve a free loopback port, then release it so the server can bind it.
fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

/// Read the child's frame-matching stdout line (the spawn-channel token).
/// `None` means the child closed stdout before framing it — the bind-failure
/// shape (see [`spawn_server`]), which is retried rather than panicked.
fn read_hand_over_line(child: &mut Child) -> Option<String> {
    let stdout = child.stdout.take()?;
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => return None,
            Ok(_) => {}
        }
        if let Some(token) = line.strip_prefix(FRAME_PREFIX) {
            return Some(token.trim_end_matches('\n').to_string());
        }
    }
}

/// Kill the server child on drop (no zombie, no leftover process).
struct ServerGuard(Child);
impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Spawn the real server on a free port and wait for the exempt status route.
///
/// **`free_port` reserves then releases** (bind-then-close), so a concurrent
/// test process can win the port between the release and the child's bind. The
/// child's hand-over line is the readiness signal **for the bind** (§AUTH §7.3
/// emits it after a successful bind), so a child that exits before framing it is
/// retried on a fresh port instead of failing the run (`docs/defects.md`,
/// `SHOULD-P5`).
async fn spawn_server() -> (ServerGuard, String, reqwest::Client) {
    for _attempt in 0..5 {
        let port = free_port();
        #[allow(clippy::zombie_processes)]
        let mut child = Command::new(SERVER_BIN)
            .arg("--port")
            .arg(port.to_string())
            // Hermeticity: a machine with the durable knob set would otherwise
            // write the test's reads into a real path.
            .env_remove("GNOSIS_SERVER_STORE_PATH")
            .stdout(Stdio::piped())
            .spawn()
            .expect("spawn gnosis-server");
        let Some(token) = read_hand_over_line(&mut child) else {
            // The bind lost the race: reap the dead child and take a new port.
            let _ = child.wait();
            continue;
        };
        let base = format!("http://127.0.0.1:{port}");
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::AUTHORIZATION,
            reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
                .expect("the frame's token is a valid header value"),
        );
        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .expect("build the transport client");
        for _ in 0..100 {
            if let Ok(resp) = client
                .get(format!("{base}/engine/status"))
                .timeout(Duration::from_millis(200))
                .send()
                .await
            {
                if resp.status().is_success() {
                    return (ServerGuard(child), base, client);
                }
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("gnosis-server did not become ready on {base}");
    }
    panic!("gnosis-server could not bind any of the five reserved loopback ports");
}

/// A mutating route's F2 envelope (§5.1: writes are the envelope with
/// `resultVersion: 2` and a present decimal `commitToken` on success).
fn envelope(method: &str, args: Value) -> Value {
    json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"method": method, "args": args},
    })
}

fn authorship() -> Value {
    json!({"source": "Human", "authority": "HumanSenior"})
}

/// SH-33: the engine **records** authorship, never arbitrates it. This is a
/// deliberately low rank (the declaration order's second lowest).
fn low_authorship() -> Value {
    json!({"source": "System", "authority": "System"})
}

/// The response body, parsed when it is JSON. A non-JSON body (the 404 an
/// unrouted path answers during the red stage) is surfaced as a string so the
/// status assertion's message shows what came back.
fn parsed_body(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.to_string()))
}

async fn post_json(client: &reqwest::Client, base: &str, path: &str, body: &Value) -> (u16, Value) {
    let resp = client
        .post(format!("{base}{path}"))
        .json(body)
        .send()
        .await
        .unwrap_or_else(|e| panic!("POST {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    (status, parsed_body(&text))
}

/// A raw-body POST (the malformed-JSON / non-object-body cells).
async fn post_raw(client: &reqwest::Client, base: &str, path: &str, body: &str) -> (u16, Value) {
    let resp = client
        .post(format!("{base}{path}"))
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body.to_string())
        .send()
        .await
        .unwrap_or_else(|e| panic!("POST {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    (status, parsed_body(&text))
}

async fn get_json(client: &reqwest::Client, base: &str, path: &str) -> (u16, Value) {
    let resp = client
        .get(format!("{base}{path}"))
        .send()
        .await
        .unwrap_or_else(|e| panic!("GET {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    (status, parsed_body(&text))
}

/// Where a refusal's `{code,message}` sits on this surface — the placement is
/// part of the contract (SH-40/E1-6), so it is part of every assertion.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Placement {
    /// An **engine** refusal on the four envelope (write) routes:
    /// `payload.error = {code, message}` inside the F2 envelope, and **no** root
    /// `code`.
    Engine,
    /// A **transport** refusal (malformed JSON/envelope, unknown method, the two
    /// schema/id codes) and every refusal on a plain-JSON **read** route: the
    /// top-level `{code, message}`, and **no** `payload.error`.
    Transport,
}

impl Placement {
    fn code(self, body: &Value) -> Option<&str> {
        match self {
            Self::Engine => body.pointer("/payload/error/code").and_then(Value::as_str),
            Self::Transport => body.get("code").and_then(Value::as_str),
        }
    }

    fn message(self, body: &Value) -> &str {
        match self {
            Self::Engine => body
                .pointer("/payload/error/message")
                .and_then(Value::as_str)
                .unwrap_or(""),
            Self::Transport => body.get("message").and_then(Value::as_str).unwrap_or(""),
        }
    }

    /// E1-6 — the **other** placements must be absent. This is what stops a cell
    /// from passing because the code was found somewhere (anywhere) on the body.
    fn assert_exclusive(self, body: &Value, cell: &str) {
        match self {
            Self::Engine => {
                assert_eq!(
                    keys(&body["payload"]["error"]),
                    vec!["code".to_string(), "message".to_string()],
                    "{cell}: E1-6 — an engine refusal is `payload.error = {{code, message}}` ({body})"
                );
                assert!(
                    body.get("code").is_none(),
                    "{cell}: E1-6 — an engine refusal carries no root `code` ({body})"
                );
                assert!(
                    body.get("error").is_none(),
                    "{cell}: E1-6 — the batch's root `error` is not this family's placement ({body})"
                );
            }
            Self::Transport => {
                assert_eq!(
                    keys(body),
                    vec!["code".to_string(), "message".to_string()],
                    "{cell}: E1-6 — a transport refusal is the top-level {{code, message}} ({body})"
                );
                assert!(
                    body.pointer("/payload/error").is_none(),
                    "{cell}: E1-6 — a transport refusal has no `payload.error` ({body})"
                );
                assert!(
                    body.get("error").is_none(),
                    "{cell}: E1-6 — the batch's root `error` is not this family's placement ({body})"
                );
            }
        }
    }
}

fn error_message_at(body: &Value, placement: Placement) -> &str {
    placement.message(body)
}

/// The message of an **engine** refusal (`payload.error.message`).
fn engine_message(body: &Value) -> &str {
    error_message_at(body, Placement::Engine)
}

/// The message of a **transport**/read refusal (`message`).
fn transport_message(body: &Value) -> &str {
    error_message_at(body, Placement::Transport)
}

/// Assert an **engine** refusal: the status, the code at `payload.error`, and
/// that no other placement carries one (SH-39/SH-40, E1-6).
fn assert_engine_refusal(
    status: u16,
    body: &Value,
    expected_status: u16,
    expected_code: &str,
    cell: &str,
) {
    assert_refusal_at(
        status,
        body,
        expected_status,
        expected_code,
        cell,
        Placement::Engine,
    );
}

/// Assert a **transport** (or plain-JSON read) refusal: the status, the code at
/// the top level, and that no `payload.error` is present (SH-40, E1-6).
fn assert_transport_refusal(
    status: u16,
    body: &Value,
    expected_status: u16,
    expected_code: &str,
    cell: &str,
) {
    assert_refusal_at(
        status,
        body,
        expected_status,
        expected_code,
        cell,
        Placement::Transport,
    );
}

fn assert_refusal_at(
    status: u16,
    body: &Value,
    expected_status: u16,
    expected_code: &str,
    cell: &str,
    placement: Placement,
) {
    assert_eq!(
        status, expected_status,
        "{cell}: expected {expected_status} {expected_code}, got {status} {body}"
    );
    assert_eq!(
        placement.code(body),
        Some(expected_code),
        "{cell}: the refusal must carry the canonical code at its family's placement ({body})"
    );
    placement.assert_exclusive(body, cell);
}

/// SH-39/SH-40: a refusal writes nothing and returns no commit token.
fn assert_no_token(body: &Value, cell: &str) {
    assert!(
        body.pointer("/payload/commitToken").is_none() && body.pointer("/commitToken").is_none(),
        "{cell}: a refusal returns no commit token ({body})"
    );
}

/// The sorted object keys, for the exact field-set cells (SH-40: no field is
/// omitted; `null` is present-and-null where the record says "none").
fn keys(value: &Value) -> Vec<String> {
    let mut keys: Vec<String> = value
        .as_object()
        .unwrap_or_else(|| panic!("expected an object, got {value}"))
        .keys()
        .cloned()
        .collect();
    keys.sort();
    keys
}

fn assert_keys(value: &Value, expected: &[&str], context: &str) {
    let mut want: Vec<String> = expected.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(keys(value), want, "{context}: the exact key set");
}

/// SH-41/D3-4 — a non-empty ISO-8601 UTC shape (`iso_now()`: `…Z`).
fn assert_iso8601_utc(value: &Value, context: &str) {
    let text = value
        .as_str()
        .unwrap_or_else(|| panic!("{context}: expected a timestamp string, got {value}"));
    assert!(
        text.len() >= 20 && text.ends_with('Z') && text.contains('T'),
        "{context}: the ISO-8601 UTC shape, got {text:?}"
    );
}

// ---------------------------------------------------------------------------
// Domain fixtures over the wire
// ---------------------------------------------------------------------------

async fn create_wiki(client: &reqwest::Client, base: &str) -> String {
    let body = envelope(
        "createWiki",
        json!({"caller": "user:alice", "name": "Should Wiki"}),
    );
    let (status, response) = post_json(client, base, "/wikis", &body).await;
    assert_eq!(status, 200, "createWiki: {response}");
    response
        .pointer("/payload/result/wiki_id")
        .and_then(Value::as_str)
        .expect("the wiki id")
        .to_string()
}

async fn create_document(client: &reqwest::Client, base: &str, wiki: &str) -> String {
    let body = envelope(
        "createDocument",
        json!({
            "caller": "user:alice",
            "wikiId": wiki,
            "body": {"title": "home", "tags": null, "author": null},
        }),
    );
    let (status, response) = post_json(client, base, "/documents", &body).await;
    assert_eq!(status, 200, "createDocument: {response}");
    response
        .pointer("/payload/result/document_id")
        .and_then(Value::as_str)
        .expect("the document id")
        .to_string()
}

/// The `:N` graph over the wire (the snake_case keys the landed adapter reads:
/// `tests/ontology_live.rs`'s manual graph body).
fn wire_graph(doc: &str, names: &[&str]) -> Value {
    let nodes: Vec<Value> = names
        .iter()
        .map(|name| {
            json!({
                "document_id": doc,
                "node_id": name,
                "kind": "Content",
                "value": format!("content of {name}"),
                "fact_key": null,
                "target": null,
            })
        })
        .collect();
    json!({
        "nodes": nodes,
        "edges": [
            {
                "source": [doc, "ROOT"], "target": [doc, names[0]],
                "kind": "DocHead", "state": null, "cross_wiki": false,
                "relation_type": null
            },
            {
                "source": [doc, names[0]], "target": [doc, "END"],
                "kind": "DocEnd", "state": null, "cross_wiki": false,
                "relation_type": null
            },
        ],
    })
}

async fn set_graph(
    client: &reqwest::Client,
    base: &str,
    doc: &str,
    names: &[&str],
    base_revision: u64,
) -> (u16, Value) {
    let body = envelope(
        "updateDocument",
        json!({
            "caller": "user:alice",
            "documentId": doc,
            "body": {
                "base_revision": base_revision,
                "graph": wire_graph(doc, names),
                "title": null,
                "tags": null,
            },
        }),
    );
    post_json(client, base, &format!("/documents/{doc}/update"), &body).await
}

/// A fact with an authored home node (`home: None` uses the derived
/// `fact-<factKey>` coordinate, the W4 default).
async fn create_fact(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    doc: &str,
    home: Option<&str>,
    key: &str,
    citations: &[&str],
) -> (u16, Value) {
    let mut args = json!({
        "caller": "user:alice",
        "authorship": authorship(),
        "wikiId": wiki,
        "documentId": doc,
        "factKey": key,
        "value": "MIT",
        "citations": citations
            .iter()
            .map(|node| json!({"documentId": doc, "nodeId": node}))
            .collect::<Vec<_>>(),
    });
    if let Some(home) = home {
        args["nodeId"] = json!(home);
    }
    post_json(client, base, "/graph/facts", &envelope("createFact", args)).await
}

async fn declare_type(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    name: &str,
) -> (u16, Value) {
    let body = envelope(
        "declareOntologyType",
        json!({"caller": "user:alice", "wikiId": wiki, "entity": "node", "name": name}),
    );
    post_json(client, base, "/ontology/types", &body).await
}

async fn declare_property(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    ty: &str,
    name: &str,
    value_type: &str,
    required: bool,
) -> (u16, Value) {
    let body = envelope(
        "declareOntologyProperty",
        json!({
            "caller": "user:alice",
            "wikiId": wiki,
            "entity": "node",
            "type": ty,
            "name": name,
            "valueType": value_type,
            "required": required,
            "default": null,
        }),
    );
    post_json(client, base, "/ontology/properties", &body).await
}

/// A `Claim` type with `status` (string) and `count` (int) declared, both
/// optional — the custom-type arm every `required_property` cell needs.
async fn seed_claim_type(client: &reqwest::Client, base: &str, wiki: &str) {
    let (status, body) = declare_type(client, base, wiki, "Claim").await;
    assert_eq!(status, 200, "declareOntologyType Claim: {body}");
    let (status, body) =
        declare_property(client, base, wiki, "Claim", "status", "string", false).await;
    assert_eq!(status, 200, "declareOntologyProperty status: {body}");
    let (status, body) = declare_property(client, base, wiki, "Claim", "count", "int", false).await;
    assert_eq!(status, 200, "declareOntologyProperty count: {body}");
}

// ---------------------------------------------------------------------------
// The seven routes' record calls (§5.1 rows 35–41; row 38 is unit 2)
// ---------------------------------------------------------------------------

fn node_arm(ty: &str) -> Value {
    json!({"subjectKind": "node", "type": ty})
}

fn fact_arm() -> Value {
    json!({"subjectKind": "fact"})
}

fn rule_args(wiki: &str, key: &str, applies_to: Value, kind: &str, params: Value) -> Value {
    json!({
        "caller": "user:alice",
        "wikiId": wiki,
        "ruleKey": key,
        "appliesTo": applies_to,
        "kind": kind,
        "params": params,
        "severity": "should",
        "authorship": authorship(),
    })
}

async fn declare_rule(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    args: Value,
) -> (u16, Value) {
    post_json(
        client,
        base,
        &format!("/wikis/{wiki}/rules"),
        &envelope("declareRule", args),
    )
    .await
}

/// Declare a `grounded_by` on the fact arm (the cheapest valid rule).
async fn declare_fact_grounded_rule(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    key: &str,
    min: u32,
) -> (u16, Value) {
    declare_rule(
        client,
        base,
        wiki,
        rule_args(
            wiki,
            key,
            fact_arm(),
            "grounded_by",
            json!({"minDistinctDocuments": min}),
        ),
    )
    .await
}

async fn list_rules(client: &reqwest::Client, base: &str, wiki: &str, query: &str) -> (u16, Value) {
    let suffix = if query.is_empty() {
        String::new()
    } else {
        format!("?{query}")
    };
    get_json(client, base, &format!("/wikis/{wiki}/rules{suffix}")).await
}

async fn retire_rule(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    key: &str,
    caller: &str,
    authorship: Value,
) -> (u16, Value) {
    let args = json!({"caller": caller, "wikiId": wiki, "authorship": authorship});
    post_json(
        client,
        base,
        &format!("/wikis/{wiki}/rules/{key}/retire"),
        &envelope("retireRule", args),
    )
    .await
}

fn fact_subject(wiki: &str, key: &str) -> Value {
    json!({"subjectKind": "fact", "wikiId": wiki, "factKey": key})
}

fn node_subject(doc: &str, node: &str) -> Value {
    json!({"subjectKind": "node", "documentId": doc, "nodeId": node})
}

fn waiver_args(wiki: &str, rule_key: &str, subject: Value, reason: &str) -> Value {
    json!({
        "caller": "user:alice",
        "wikiId": wiki,
        "ruleKey": rule_key,
        "subject": subject,
        "reason": reason,
        "authorship": authorship(),
    })
}

async fn declare_waiver(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    args: Value,
) -> (u16, Value) {
    post_json(
        client,
        base,
        &format!("/wikis/{wiki}/waivers"),
        &envelope("declareWaiver", args),
    )
    .await
}

async fn list_waivers(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    query: &str,
) -> (u16, Value) {
    let suffix = if query.is_empty() {
        String::new()
    } else {
        format!("?{query}")
    };
    get_json(client, base, &format!("/wikis/{wiki}/waivers{suffix}")).await
}

async fn retire_waiver(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    rule_key: &str,
    subject: Value,
    caller: &str,
    authors: Value,
) -> (u16, Value) {
    let args = json!({
        "caller": caller,
        "wikiId": wiki,
        "ruleKey": rule_key,
        "subject": subject,
        "authorship": authors,
    });
    post_json(
        client,
        base,
        &format!("/wikis/{wiki}/waivers/retire"),
        &envelope("retireWaiver", args),
    )
    .await
}

/// A live rule's view from a successful declare (`payload.result`).
fn result_of(body: &Value, cell: &str) -> Value {
    body.pointer("/payload/result")
        .cloned()
        .unwrap_or_else(|| panic!("{cell}: the applied envelope carries `payload.result` ({body})"))
}

/// The token from an applied write (§5.1: a present decimal `commitToken`).
fn commit_token(body: &Value, cell: &str) -> String {
    let token = body
        .pointer("/payload/commitToken")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("{cell}: an applied write carries a commitToken ({body})"));
    assert!(
        !token.is_empty() && token.chars().all(|c| c.is_ascii_digit()),
        "{cell}: the token is a decimal string, got {token:?}"
    );
    token.to_string()
}

/// SH-34's no-op branch: `applied:false`, no `resultVersion`, no `commitToken`
/// (the landed ontology declaration no-op shape, §5.2).
fn assert_applied_false(body: &Value, cell: &str) {
    assert_eq!(
        body.pointer("/payload/applied"),
        Some(&Value::Bool(false)),
        "{cell}: the no-op branch carries applied:false ({body})"
    );
    assert!(
        body.pointer("/payload/resultVersion").is_none(),
        "{cell}: a no-op carries no resultVersion ({body})"
    );
    assert!(
        body.pointer("/payload/commitToken").is_none(),
        "{cell}: a no-op carries no commitToken ({body})"
    );
}

// ===========================================================================
// §3.1 Scope and subject identity — SH-3, SH-4
// ===========================================================================

/// SH-3: `appliesTo` is exactly one of the two arms; the node arm names a
/// **declared custom node type** (or a built-in kind token, the next cell).
#[tokio::test]
async fn sh03_node_arm_custom_type_declares() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "claim-grounded-by-1",
            node_arm("Claim"),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    )
    .await;
    assert_eq!(
        status, 200,
        "SH-3: the custom-type node arm declares: {body}"
    );
    let view = result_of(&body, "sh03_node_arm_custom_type_declares");
    assert_eq!(view["appliesTo"]["subjectKind"], json!("node"));
    assert_eq!(view["appliesTo"]["type"], json!("Claim"));
    assert_eq!(view["kind"], json!("grounded_by"));
    assert_eq!(view["severity"], json!("should"));
    commit_token(&body, "sh03_node_arm_custom_type_declares");
}

/// SH-3 + D3-8: `Content`/`Fact`/`Reference` are addressable built-in tokens for
/// `grounded_by` and `reference_state` (and never for `required_property`, the
/// later cell).
#[tokio::test]
async fn sh03_builtin_tokens_are_addressable_for_grounded_by_and_reference_state() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    for (index, token) in ["Content", "Fact", "Reference"].iter().enumerate() {
        let (status, body) = declare_rule(
            &client,
            &base,
            &wiki,
            rule_args(
                &wiki,
                &format!("builtin-grounded-{index}"),
                node_arm(token),
                "grounded_by",
                json!({"minDistinctDocuments": 1}),
            ),
        )
        .await;
        assert_eq!(
            status, 200,
            "SH-3/D3-8: `{token}` is enumerable for grounded_by: {body}"
        );
        commit_token(&body, "sh03_builtin_tokens");
    }

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "fact-reference-state",
            node_arm("Fact"),
            "reference_state",
            json!({"edgeKinds": ["link"]}),
        ),
    )
    .await;
    assert_eq!(
        status, 200,
        "SH-3/D3-8: `Fact` is enumerable for reference_state: {body}"
    );
}

/// SH-3 (§4.2 of the spec's N-2 fix): `Community` is **not** addressable — a
/// declared community is a `:Community` row with no `(documentId,nodeId)`
/// identity and no `list_wiki_nodes` enumeration — so the declare is 400, never
/// a silently inert rule.
#[tokio::test]
async fn sh03_community_is_refused_at_declare() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "community-grounded",
            node_arm("Community"),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh03_community_is_refused_at_declare",
    );
    let message = engine_message(&body).to_lowercase();
    assert!(
        message.contains("community") && message.contains("enumerab"),
        "SH-3: the refusal names `Community` and its unenumerable subject set ({body})"
    );
    assert_no_token(&body, "sh03_community_is_refused_at_declare");

    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        listed["rules"].as_array().map(Vec::len),
        Some(0),
        "SH-3: the refused rule is not written"
    );
}

/// SH-3: "The fact arm has no `type`" — a fact arm carrying one is not one of
/// the two admitted shapes, so the declare is 400.
#[tokio::test]
async fn sh03_fact_arm_carries_no_type() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "fact-with-type",
            json!({"subjectKind": "fact", "type": "Claim"}),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh03_fact_arm_carries_no_type",
    );
    assert_no_token(&body, "sh03_fact_arm_carries_no_type");
}

/// SH-4: a **node** subject is `{subjectKind, documentId, nodeId}` and it
/// round-trips through the waiver record exactly.
#[tokio::test]
async fn sh04_node_subject_round_trips() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["n1"], 0).await;
    assert_eq!(status, 200, "updateDocument: {body}");

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "claim-grounded-by-1",
            node_arm("Claim"),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");

    let subject = node_subject(&doc, "n1");
    let (status, body) = declare_waiver(
        &client,
        &base,
        &wiki,
        waiver_args(
            &wiki,
            "claim-grounded-by-1",
            subject.clone(),
            "accepted gap",
        ),
    )
    .await;
    assert_eq!(
        status, 200,
        "SH-4: a live node is a valid node subject: {body}"
    );
    let view = result_of(&body, "sh04_node_subject_round_trips");
    assert_eq!(
        view["subject"], subject,
        "SH-4: the node arm round-trips field for field"
    );
    assert_eq!(
        keys(&view["subject"]),
        vec![
            "documentId".to_string(),
            "nodeId".to_string(),
            "subjectKind".to_string()
        ],
        "SH-4: a node subject carries exactly the node arm's fields"
    );
    commit_token(&body, "sh04_node_subject_round_trips");
}

/// SH-4: a **fact** subject is `{subjectKind, wikiId, factKey}` — the canonical
/// identity — and it round-trips through the waiver record exactly.
#[tokio::test]
async fn sh04_fact_subject_round_trips() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["n1"], 0).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) =
        create_fact(&client, &base, &wiki, &doc, Some("n1"), "license", &["n1"]).await;
    assert_eq!(status, 200, "createFact: {body}");
    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-3", 3).await;
    assert_eq!(status, 200, "{body}");

    let subject = fact_subject(&wiki, "license");
    let (status, body) = declare_waiver(
        &client,
        &base,
        &wiki,
        waiver_args(&wiki, "fact-grounded-by-3", subject.clone(), "accepted gap"),
    )
    .await;
    assert_eq!(
        status, 200,
        "SH-4: a fact needs no live graph node to be a subject: {body}"
    );
    let view = result_of(&body, "sh04_fact_subject_round_trips");
    assert_eq!(
        view["subject"], subject,
        "SH-4: the fact arm round-trips field for field"
    );
    assert_eq!(
        keys(&view["subject"]),
        vec![
            "factKey".to_string(),
            "subjectKind".to_string(),
            "wikiId".to_string()
        ],
        "SH-4: a fact subject carries exactly the fact arm's fields"
    );
}

/// SH-4: the fact arm addresses a fact by its canonical identity, **never** by
/// the derived `fact-<factKey>` node handle. A retire naming the node coordinate
/// therefore addresses no waiver row (404), and the fact-arm row stays live.
#[tokio::test]
async fn sh04_fact_subject_is_not_the_fact_node_coordinate() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    // The derived handle is a live node here, so the node coordinate is real —
    // the assertion is about identity, not about the node's existence.
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["fact-license", "n1"], 0).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = create_fact(
        &client,
        &base,
        &wiki,
        &doc,
        Some("fact-license"),
        "license",
        &["n1"],
    )
    .await;
    assert_eq!(status, 200, "createFact: {body}");
    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-3", 3).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = declare_waiver(
        &client,
        &base,
        &wiki,
        waiver_args(
            &wiki,
            "fact-grounded-by-3",
            fact_subject(&wiki, "license"),
            "accepted gap",
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = retire_waiver(
        &client,
        &base,
        &wiki,
        "fact-grounded-by-3",
        node_subject(&doc, "fact-license"),
        "user:alice",
        authorship(),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        404,
        "not_found",
        "sh04_fact_subject_is_not_the_fact_node_coordinate",
    );

    let (status, listed) = list_waivers(
        &client,
        &base,
        &wiki,
        "ruleKey=fact-grounded-by-3&includeRetired=true",
    )
    .await;
    assert_eq!(status, 200, "{listed}");
    let rows = listed["waivers"].as_array().expect("the waiver rows");
    assert_eq!(rows.len(), 1, "SH-4: the fact-arm row is the only row");
    assert_eq!(
        rows[0]["retiredAt"],
        Value::Null,
        "SH-4: the node-key retire addressed no row, so the fact row stays live"
    );
}

// ===========================================================================
// §3.2 The hard/soft separation's record half — SH-5, SH-6, SH-7, SH-8
// ===========================================================================

/// SH-5: a declared `should` is never consulted on a write. A fact that
/// violates `grounded_by` is created and then updated — both 200 with a token.
#[tokio::test]
async fn sh05_a_should_violation_never_refuses_a_single_write() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-5", 5).await;
    assert_eq!(status, 200, "{body}");
    // M2 — the rule must EXIST for the cell to say anything: a declare that was
    // silently a no-op would leave every assertion below green.
    let (status, listed) = list_rules(&client, &base, &wiki, "").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        listed["counts"]["live"],
        json!(1),
        "M2: the rule the write is measured against is live ({listed})"
    );

    // Cited by its home only: measuredDocuments 1 < 5 ⇒ the rule is violated.
    let (status, body) =
        create_fact(&client, &base, &wiki, &doc, Some("n1"), "license", &["n1"]).await;
    assert_eq!(
        status, 200,
        "SH-5: a should violation never refuses a single write: {body}"
    );
    commit_token(
        &body,
        "sh05_a_should_violation_never_refuses_a_single_write",
    );

    // The update is still violated and still commits.
    let update = envelope(
        "updateFact",
        json!({
            "caller": "user:alice",
            "authorship": authorship(),
            "wikiId": wiki,
            "value": "MIT-2",
            "citations": [{"documentId": doc, "nodeId": "n2"}],
        }),
    );
    let (status, body) = post_json(&client, &base, "/graph/facts/license/update", &update).await;
    assert_eq!(
        status, 200,
        "SH-5: the soft rule does not delay or downgrade the update: {body}"
    );
    commit_token(
        &body,
        "sh05_a_should_violation_never_refuses_a_single_write",
    );
}

/// SH-6: a `should` never enters the post-state validator — a batch whose final
/// state violates one is `valid:true` in `dryRun` and commits for real.
#[tokio::test]
async fn sh06_a_should_violation_never_enters_the_post_state_validator() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-5", 5).await;
    assert_eq!(status, 200, "{body}");
    // M2 — the batch is validated against a rule that is actually there.
    let (status, listed) = list_rules(&client, &base, &wiki, "").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        listed["counts"]["live"],
        json!(1),
        "M2: the rule the batch is measured against is live ({listed})"
    );

    let fact_op = json!({
        "method": "createFact",
        "args": {
            "caller": "user:alice",
            "authorship": authorship(),
            "wikiId": wiki,
            "documentId": doc,
            "nodeId": "n2",
            "factKey": "license",
            "value": "MIT",
            "citations": [{"documentId": doc, "nodeId": "n1"}],
        },
    });
    let batch = |dry_run: Option<bool>| {
        let mut payload = json!({"operations": [fact_op.clone()], "atomic": true});
        if let Some(flag) = dry_run {
            payload["dryRun"] = json!(flag);
        }
        json!({
            "schemaVersion": 1,
            "idFormat": "opaque-string-v1",
            "payload": payload,
        })
    };

    let (status, body) = post_json(&client, &base, "/batch", &batch(Some(true))).await;
    assert_eq!(status, 200, "SH-6: the dry run validates: {body}");
    assert_eq!(
        body["payload"]["valid"],
        json!(true),
        "SH-6: dryRun never reports a should as a blocker: {body}"
    );

    let (status, body) = post_json(&client, &base, "/batch", &batch(None)).await;
    assert_eq!(
        status, 200,
        "SH-6: the batch commits despite the should violation: {body}"
    );
    assert_eq!(body["payload"]["valid"], json!(true));
    assert!(
        body["payload"]["cursor"].as_str().is_some(),
        "SH-6: the committing batch carries its cursor: {body}"
    );
}

/// SH-7: a hard `required:true` and a soft `required_property` may name the
/// **same** property; the hard declaration governs writes, the soft one governs
/// the (unit-2) view, and the outcomes are reported independently. A soft-only
/// property refuses nothing.
#[tokio::test]
async fn sh07_hard_and_soft_on_one_property_report_independently() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["n1"], 0).await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = declare_type(&client, &base, &wiki, "Claim").await;
    assert_eq!(status, 200, "{body}");
    // `status` is hard-required; `summary` is optional.
    let (status, body) =
        declare_property(&client, &base, &wiki, "Claim", "status", "string", true).await;
    assert_eq!(status, 200, "the hard declaration lands: {body}");
    let (status, body) =
        declare_property(&client, &base, &wiki, "Claim", "summary", "string", false).await;
    assert_eq!(status, 200, "{body}");

    // The same property also carries a soft rule — and a soft-only one.
    for (key, property) in [("soft-status", "status"), ("soft-summary", "summary")] {
        let (status, body) = declare_rule(
            &client,
            &base,
            &wiki,
            rule_args(
                &wiki,
                key,
                node_arm("Claim"),
                "required_property",
                json!({"property": property, "nonEmpty": true}),
            ),
        )
        .await;
        assert_eq!(
            status, 200,
            "SH-7: a soft rule may coexist with the hard declaration: {body}"
        );
    }

    // Missing the hard property: the hard gate refuses (400), unrelated to any
    // should.
    let instance = |properties: Value| {
        envelope(
            "assignOntologyInstance",
            json!({
                "caller": "user:alice",
                "entity": "node",
                "type": "Claim",
                "documentId": doc,
                "nodeId": "n1",
                "properties": properties,
            }),
        )
    };
    let (status, body) = post_json(
        &client,
        &base,
        "/ontology/instances",
        &instance(json!({"summary": "s"})),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh07_hard_and_soft_on_one_property_report_independently (hard required)",
    );

    // With the hard property present and the soft-only one absent, the write
    // commits: the soft rule refuses nothing (SH-5/SH-7).
    let (status, body) = post_json(
        &client,
        &base,
        "/ontology/instances",
        &instance(json!({"status": "open"})),
    )
    .await;
    assert_eq!(
        status, 200,
        "SH-7: a soft violation does not refuse the instance write: {body}"
    );
}

/// SH-8/SH-42 — **UNIT-2 HALF:** the zero-grounding-credit half of SH-8 is the
/// evaluation's; this cell asserts the record half — a fiat approval writes no
/// waiver and no rule.
#[tokio::test]
async fn sh08_an_approval_produces_neither_a_waiver_nor_a_rule() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) =
        create_fact(&client, &base, &wiki, &doc, Some("n2"), "license", &["n1"]).await;
    assert_eq!(status, 200, "{body}");

    // The C4 approval shape: the cited node is removed and the citation is
    // replaced by an attestation document in one batch.
    let body = json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {
            "operations": [
                {
                    "method": "updateDocument",
                    "args": {
                        "caller": "user:alice",
                        "documentId": doc,
                        "body": {
                            "base_revision": 1,
                            "graph": wire_graph(&doc, &["n2"]),
                            "title": null,
                            "tags": null,
                        },
                    },
                },
                {
                    "method": "approveFact",
                    "args": {
                        "caller": "user:alice",
                        "authorship": authorship(),
                        "wikiId": wiki,
                        "factKey": "license",
                        "reason": "the operator accepts MIT by fiat",
                        "replaces": {"citation": {"documentId": doc, "nodeId": "n1"}},
                    },
                },
            ],
            "atomic": true,
        },
    });
    let (status, approved) = post_json(&client, &base, "/batch", &body).await;
    assert_eq!(status, 200, "the fiat approval commits: {approved}");
    assert_eq!(approved["payload"]["valid"], json!(true));

    let (status, rules) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{rules}");
    assert_eq!(
        rules["rules"].as_array().map(Vec::len),
        Some(0),
        "SH-42: an approval produces no rule"
    );
    let (status, waivers) = list_waivers(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{waivers}");
    assert_eq!(
        waivers["waivers"].as_array().map(Vec::len),
        Some(0),
        "SH-42: an approval produces no waiver — there is no path from an \
         attestation (or its stored reason) to one"
    );
}

// ===========================================================================
// §3.3 The three v1 rule kinds — SH-11 … SH-16
// ===========================================================================

/// SH-11: `kind` is closed at three values; anything else is 400 naming the
/// closed set.
#[tokio::test]
async fn sh11_kind_is_closed_at_three() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "unknown-kind",
            fact_arm(),
            "exists",
            json!({"minDistinctDocuments": 1}),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh11_kind_is_closed_at_three",
    );
    let message = engine_message(&body);
    for closed in ["required_property", "grounded_by", "reference_state"] {
        assert!(
            message.contains(closed),
            "SH-11: the refusal names the closed set (missing `{closed}`): {body}"
        );
    }
}

/// SH-12/E1-3: `required_property` on a declared custom type round-trips
/// `{property, nonEmpty}` — exactly the authored keys, in the authored form.
#[tokio::test]
async fn sh12_required_property_round_trips_on_a_custom_type() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "claim-status-non-empty",
            node_arm("Claim"),
            "required_property",
            json!({"property": "status", "nonEmpty": true}),
        ),
    )
    .await;
    assert_eq!(status, 200, "SH-12: {body}");
    let view = result_of(&body, "sh12_required_property_round_trips_on_a_custom_type");
    assert_eq!(view["kind"], json!("required_property"));
    assert_eq!(view["params"]["property"], json!("status"));
    assert_eq!(view["params"]["nonEmpty"], json!(true));
    assert_keys(
        &view["params"],
        &["property", "nonEmpty"],
        "SH-12/E1-3: the stored params is exactly the authored pair",
    );
    assert_eq!(view["appliesTo"]["type"], json!("Claim"));

    // The stored row — read back through the list — carries the same form.
    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    let stored = listed["rules"]
        .as_array()
        .expect("the rule rows")
        .iter()
        .find(|row| row["ruleKey"] == json!("claim-status-non-empty"))
        .expect("the declared rule is in the list");
    assert_eq!(
        stored["params"], view["params"],
        "§5.3: the view is the record"
    );
}

/// SH-12: `required_property.property` is validated at declare time against the
/// type's declared properties — an undeclared name is 400 naming the field.
#[tokio::test]
async fn sh12_required_property_on_an_undeclared_property_is_400() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "claim-typo-property",
            node_arm("Claim"),
            "required_property",
            json!({"property": "sourse"}),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh12_required_property_on_an_undeclared_property_is_400",
    );
    assert!(
        engine_message(&body).contains("sourse"),
        "SH-12: the refusal names the undeclared property ({body})"
    );
    assert_no_token(
        &body,
        "sh12_required_property_on_an_undeclared_property_is_400",
    );
}

/// SH-12: `nonEmpty:true` on a declaration whose value type is neither `string`
/// nor a list type is 400.
#[tokio::test]
async fn sh12_required_property_non_empty_on_a_non_string_or_list_is_400() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "claim-count-non-empty",
            node_arm("Claim"),
            "required_property",
            json!({"property": "count", "nonEmpty": true}),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh12_required_property_non_empty_on_a_non_string_or_list_is_400",
    );
    assert!(
        engine_message(&body).to_lowercase().contains("nonempty"),
        "SH-39: the refusal names the offending field ({body})"
    );
}

/// SH-12 + D-R2-5: `required_property`'s domain is the node arm with a declared
/// custom type only — the fact arm is 400.
#[tokio::test]
async fn sh12_required_property_on_the_fact_arm_is_400() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "fact-required-property",
            fact_arm(),
            "required_property",
            json!({"property": "value"}),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh12_required_property_on_the_fact_arm_is_400",
    );
    assert_no_token(&body, "sh12_required_property_on_the_fact_arm_is_400");
}

/// SH-12 + D3-8: a built-in kind token is never a `required_property` domain (it
/// has fixed fields and no declared properties).
#[tokio::test]
async fn sh12_required_property_on_a_builtin_token_is_400() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    for token in ["Content", "Fact", "Reference"] {
        let (status, body) = declare_rule(
            &client,
            &base,
            &wiki,
            rule_args(
                &wiki,
                &format!("builtin-required-{token}"),
                node_arm(token),
                "required_property",
                json!({"property": "value"}),
            ),
        )
        .await;
        assert_engine_refusal(
            status,
            &body,
            400,
            "validation_error",
            "sh12_required_property_on_a_builtin_token_is_400",
        );
    }
}

/// SH-13: `grounded_by` is valid on **both** arms and its params round-trip,
/// including the `documentTag` filter.
#[tokio::test]
async fn sh13_grounded_by_round_trips_on_both_arms() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;

    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-3", 3).await;
    assert_eq!(status, 200, "SH-13: {body}");
    let view = result_of(&body, "sh13_grounded_by_round_trips_on_both_arms");
    assert_eq!(view["params"]["minDistinctDocuments"], json!(3));

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "fact-grounded-by-decisions",
            fact_arm(),
            "grounded_by",
            json!({
                "minDistinctDocuments": 2,
                "citingFilter": {"documentTag": "decision"},
            }),
        ),
    )
    .await;
    assert_eq!(status, 200, "SH-13/SH-15: {body}");
    let view = result_of(&body, "sh13_grounded_by_round_trips_on_both_arms");
    assert_eq!(view["params"]["minDistinctDocuments"], json!(2));
    assert_eq!(
        view["params"]["citingFilter"]["documentTag"],
        json!("decision"),
        "SH-15: the authored documentTag round-trips"
    );

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "claim-grounded-by-1",
            node_arm("Claim"),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    )
    .await;
    assert_eq!(
        status, 200,
        "SH-13: the node arm is also a valid domain: {body}"
    );
}

/// SH-13/§4.2: `minDistinctDocuments` is an integer in `1..=1000`, an empty
/// `params` for `grounded_by` is 400, and the bounds are enforced at declare.
#[tokio::test]
async fn sh13_grounded_by_min_distinct_documents_bounds() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    for (index, params) in [
        json!({}),
        json!({"minDistinctDocuments": 0}),
        json!({"minDistinctDocuments": 1001}),
    ]
    .into_iter()
    .enumerate()
    {
        let (status, body) = declare_rule(
            &client,
            &base,
            &wiki,
            rule_args(
                &wiki,
                &format!("grounded-bounds-bad-{index}"),
                fact_arm(),
                "grounded_by",
                params,
            ),
        )
        .await;
        assert_engine_refusal(
            status,
            &body,
            400,
            "validation_error",
            "sh13_grounded_by_min_distinct_documents_bounds",
        );
        assert_no_token(&body, "sh13_grounded_by_min_distinct_documents_bounds");
    }
    // A non-integer value is a params-schema failure too.
    for (index, value) in [json!(3.5), json!("3")].into_iter().enumerate() {
        let (status, body) = declare_rule(
            &client,
            &base,
            &wiki,
            rule_args(
                &wiki,
                &format!("grounded-bounds-type-{index}"),
                fact_arm(),
                "grounded_by",
                json!({"minDistinctDocuments": value}),
            ),
        )
        .await;
        assert_engine_refusal(
            status,
            &body,
            400,
            "validation_error",
            "sh13_grounded_by_min_distinct_documents_bounds (non-integer)",
        );
    }
    // The closed bounds themselves are accepted.
    for (index, min) in [1u32, 1000].into_iter().enumerate() {
        let (status, body) = declare_rule(
            &client,
            &base,
            &wiki,
            rule_args(
                &wiki,
                &format!("grounded-bounds-ok-{index}"),
                fact_arm(),
                "grounded_by",
                json!({"minDistinctDocuments": min}),
            ),
        )
        .await;
        assert_eq!(
            status, 200,
            "SH-13: minDistinctDocuments {min} is in range: {body}"
        );
    }
}

/// SH-15: `citingFilter` is `documentTag` only — an unknown key inside it is 400
/// (unknown params keys are never tolerated).
#[tokio::test]
async fn sh15_citing_filter_is_document_tag_only() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "filter-unknown-key",
            fact_arm(),
            "grounded_by",
            json!({
                "minDistinctDocuments": 1,
                "citingFilter": {"documentType": "decision"},
            }),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh15_citing_filter_is_document_tag_only",
    );
    assert!(
        engine_message(&body).contains("documentType"),
        "SH-39: the refusal names the unknown params key ({body})"
    );
}

/// SH-15/D3-9: `citingFilter.citingNodeType` is **deferred** — a declare
/// carrying it is 400 with a distinct message that reads as planned, not a typo.
#[tokio::test]
async fn sh15_citing_node_type_is_400_naming_the_deferral() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "filter-citing-node-type",
            fact_arm(),
            "grounded_by",
            json!({
                "minDistinctDocuments": 1,
                "citingFilter": {"citingNodeType": "Decision"},
            }),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh15_citing_node_type_is_400_naming_the_deferral",
    );
    let message = engine_message(&body);
    assert!(
        message.contains("citingNodeType"),
        "D3-9: the refusal names `citingNodeType` ({body})"
    );
    assert!(
        message.to_lowercase().contains("defer"),
        "D3-9: the message reads as deferred, not as a typo ({body})"
    );
    assert_no_token(&body, "sh15_citing_node_type_is_400_naming_the_deferral");
}

/// SH-16: `reference_state.edgeKinds` is a closed set of the three edge kinds.
#[tokio::test]
async fn sh16_reference_state_edge_kinds_are_closed() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "claim-reference-all",
            node_arm("Claim"),
            "reference_state",
            json!({"edgeKinds": ["link", "crosslink", "embed"]}),
        ),
    )
    .await;
    assert_eq!(
        status, 200,
        "SH-16: the three kinds are the closed set: {body}"
    );
    let view = result_of(&body, "sh16_reference_state_edge_kinds_are_closed");
    assert_eq!(
        view["params"]["edgeKinds"],
        json!(["link", "crosslink", "embed"])
    );

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "claim-reference-link",
            node_arm("Claim"),
            "reference_state",
            json!({"edgeKinds": ["link"]}),
        ),
    )
    .await;
    assert_eq!(status, 200, "SH-16: a subset is valid: {body}");

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "claim-reference-unknown",
            node_arm("Claim"),
            "reference_state",
            json!({"edgeKinds": ["cites"]}),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh16_reference_state_edge_kinds_are_closed",
    );

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "claim-reference-scalar",
            node_arm("Claim"),
            "reference_state",
            json!({"edgeKinds": "link"}),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh16_reference_state_edge_kinds_are_closed (scalar not array)",
    );
}

/// SH-16: `edgeKinds` defaults to all three when absent, and the fact arm is a
/// valid domain (the unit-2 half is the edge set the predicate reads).
#[tokio::test]
async fn sh16_reference_state_defaults_to_all_three_and_accepts_the_fact_arm() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "fact-reference-default",
            fact_arm(),
            "reference_state",
            json!({}),
        ),
    )
    .await;
    assert_eq!(
        status, 200,
        "SH-16: an absent edgeKinds defaults to all three; the fact arm is valid: {body}"
    );

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "fact-reference-link",
            fact_arm(),
            "reference_state",
            json!({"edgeKinds": ["link"]}),
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");
}

// ===========================================================================
// §3.5/§3.6 The cap and the auth boundary — SH-30, SH-33
// ===========================================================================

/// SH-30/D3-7: 32 live rules are accepted, the 33rd is 400 naming the cap and
/// the live count, and retiring one frees a slot.
#[tokio::test]
async fn sh30_the_cap_is_32_live_rules_and_retirement_frees_a_slot() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    for index in 0..32 {
        let (status, body) =
            declare_fact_grounded_rule(&client, &base, &wiki, &format!("cap-rule-{index:02}"), 1)
                .await;
        assert_eq!(status, 200, "SH-30: rule {index} is within the cap: {body}");
    }
    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true&limit=100").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["counts"]["live"], json!(32));
    assert_eq!(
        listed["counts"]["cap"],
        json!(32),
        "§5.3: the cap is served"
    );
    assert_eq!(listed["counts"]["total"], json!(32));

    let (status, body) = declare_fact_grounded_rule(&client, &base, &wiki, "cap-rule-32", 1).await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh30_the_cap_is_32_live_rules_and_retirement_frees_a_slot",
    );
    let message = engine_message(&body);
    assert_eq!(
        message,
        "a wiki may hold at most 32 live rules; this wiki has 32 — retire one before declaring another",
        "SH-30/E1-9: the pinned message, both figures 32 at the refusal boundary ({body})"
    );
    assert_no_token(
        &body,
        "sh30_the_cap_is_32_live_rules_and_retirement_frees_a_slot",
    );

    // A refused 33rd declare writes nothing.
    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true&limit=100").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["counts"]["total"], json!(32));

    // Retiring one frees the slot: the next declare is accepted, then the cap
    // binds again.
    let (status, body) = retire_rule(
        &client,
        &base,
        &wiki,
        "cap-rule-00",
        "user:alice",
        authorship(),
    )
    .await;
    assert_eq!(status, 200, "SH-30: retire frees a slot: {body}");
    let (status, body) = declare_fact_grounded_rule(&client, &base, &wiki, "cap-rule-33", 1).await;
    assert_eq!(status, 200, "SH-30: the freed slot admits one rule: {body}");
    let (status, body) = declare_fact_grounded_rule(&client, &base, &wiki, "cap-rule-34", 1).await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh30_the_cap_is_32_live_rules_and_retirement_frees_a_slot (cap binds again)",
    );
}

/// SH-33: authorization is transport-only — the six record routes require the
/// Bearer token, and a token-less call is 401 `unauthenticated` with nothing
/// written. (`GET /wikis/:id/incomplete` is the 7th route; unit 2.)
#[tokio::test]
async fn sh33_token_less_is_401_on_every_record_route() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let anonymous = reqwest::Client::new();

    let posts = [
        (
            format!("/wikis/{wiki}/rules"),
            envelope(
                "declareRule",
                rule_args(
                    &wiki,
                    "anon-rule",
                    fact_arm(),
                    "grounded_by",
                    json!({"minDistinctDocuments": 1}),
                ),
            ),
        ),
        (
            format!("/wikis/{wiki}/rules/anon-rule/retire"),
            envelope(
                "retireRule",
                json!({"caller": "user:alice", "wikiId": wiki, "authorship": authorship()}),
            ),
        ),
        (
            format!("/wikis/{wiki}/waivers"),
            envelope(
                "declareWaiver",
                waiver_args(&wiki, "anon-rule", fact_subject(&wiki, "license"), "x"),
            ),
        ),
        (
            format!("/wikis/{wiki}/waivers/retire"),
            envelope(
                "retireWaiver",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki,
                    "ruleKey": "anon-rule",
                    "subject": fact_subject(&wiki, "license"),
                    "authorship": authorship(),
                }),
            ),
        ),
    ];
    for (path, body) in posts {
        let (status, response) = post_json(&anonymous, &base, &path, &body).await;
        assert_transport_refusal(
            status,
            &response,
            401,
            "unauthenticated",
            "sh33_token_less_is_401_on_every_record_route (POST)",
        );
    }
    for path in [
        format!("/wikis/{wiki}/rules"),
        format!("/wikis/{wiki}/waivers"),
    ] {
        let (status, response) = get_json(&anonymous, &base, &path).await;
        assert_transport_refusal(
            status,
            &response,
            401,
            "unauthenticated",
            "sh33_token_less_is_401_on_every_record_route (GET)",
        );
    }

    // Nothing was written by any of the refused calls.
    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["rules"].as_array().map(Vec::len), Some(0));
    let (status, listed) = list_waivers(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["waivers"].as_array().map(Vec::len), Some(0));
}

/// SH-33: `caller` and `authorship` are **recorded**, never arbitrated — a
/// low-rank authorship declares normally and is stored verbatim.
#[tokio::test]
async fn sh33_caller_and_authorship_are_recorded_never_arbitrated() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let mut args = rule_args(
        &wiki,
        "recorded-provenance",
        fact_arm(),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    );
    args["caller"] = json!("bob-the-low-rank");
    args["authorship"] = low_authorship();
    let (status, body) = declare_rule(&client, &base, &wiki, args).await;
    assert_eq!(
        status, 200,
        "SH-33: no rule declares who may declare a rule: {body}"
    );
    let view = result_of(
        &body,
        "sh33_caller_and_authorship_are_recorded_never_arbitrated",
    );
    assert_eq!(view["caller"], json!("bob-the-low-rank"));
    assert_eq!(
        view["authorship"],
        low_authorship(),
        "SH-33: the engine records the presented authorship verbatim"
    );
    assert_eq!(
        keys(&view["authorship"]),
        vec!["authority".to_string(), "source".to_string()]
    );
}

// ===========================================================================
// §3.6 Lifecycle — SH-34, SH-35
// ===========================================================================

/// SH-34: an identical live re-declare is 200 `applied:false`, no commit, no
/// token, and the **same** view.
#[tokio::test]
async fn sh34_identical_live_redeclare_is_applied_false() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, applied) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-3", 3).await;
    assert_eq!(status, 200, "{applied}");
    let first = result_of(&applied, "sh34_identical_live_redeclare_is_applied_false");

    let (status, noop) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-3", 3).await;
    assert_eq!(status, 200, "{noop}");
    assert_applied_false(&noop, "sh34_identical_live_redeclare_is_applied_false");
    assert_eq!(
        result_of(&noop, "sh34_identical_live_redeclare_is_applied_false"),
        first,
        "SH-34: the no-op returns the same view — no new createdAt, no new hash"
    );

    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["counts"]["total"], json!(1), "no second row");
}

/// SH-34: the same live key with **different content** is 409 `conflict`, and
/// the stored declaration is unmoved.
#[tokio::test]
async fn sh34_changed_content_under_a_live_key_is_409() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, applied) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-3", 3).await;
    assert_eq!(status, 200, "{applied}");
    let first_hash =
        result_of(&applied, "sh34_changed_content_under_a_live_key_is_409")["contentHash"].clone();

    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-3", 4).await;
    assert_engine_refusal(
        status,
        &body,
        409,
        "conflict",
        "sh34_changed_content_under_a_live_key_is_409",
    );
    assert_no_token(&body, "sh34_changed_content_under_a_live_key_is_409");

    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    let rows = listed["rules"].as_array().expect("the rule rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0]["params"]["minDistinctDocuments"],
        json!(3),
        "SH-34: the live declaration is unmoved"
    );
    assert_eq!(rows[0]["contentHash"], first_hash);
}

/// SH-34: a **new** key is a new rule; a changed requirement is expressed by a
/// new key, not by an update (there is no update op).
#[tokio::test]
async fn sh34_a_changed_declaration_under_a_new_key_is_a_new_rule() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-3", 3).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-4", 4).await;
    assert_eq!(status, 200, "SH-34: a new key is a new rule: {body}");
    commit_token(
        &body,
        "sh34_a_changed_declaration_under_a_new_key_is_a_new_rule",
    );

    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    let rows = listed["rules"].as_array().expect("the rule rows");
    assert_eq!(rows.len(), 2);
    let keys: Vec<&str> = rows
        .iter()
        .filter_map(|row| row["ruleKey"].as_str())
        .collect();
    assert_eq!(
        keys,
        vec!["fact-grounded-by-3", "fact-grounded-by-4"],
        "§5.3: `rules` is ordered ruleKey ascending"
    );
}

/// SH-34: a **retired** rule key is **terminal** — re-declaring it is 409, and
/// no `RuleView` for a rule that evaluates nothing is produced.
#[tokio::test]
async fn sh34_a_retired_rule_key_is_terminal() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = declare_fact_grounded_rule(&client, &base, &wiki, "terminal-key", 3).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = retire_rule(
        &client,
        &base,
        &wiki,
        "terminal-key",
        "user:alice",
        authorship(),
    )
    .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = declare_fact_grounded_rule(&client, &base, &wiki, "terminal-key", 3).await;
    assert_engine_refusal(
        status,
        &body,
        409,
        "conflict",
        "sh34_a_retired_rule_key_is_terminal",
    );
    let message = engine_message(&body);
    assert!(
        message.contains("terminal"),
        "§5.2: the refusal says the key is terminal ({body})"
    );
    assert_no_token(&body, "sh34_a_retired_rule_key_is_terminal");

    // Still exactly one (retired) row; the re-declare added nothing.
    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["counts"]["total"], json!(1));
    assert!(listed["rules"][0]["retiredAt"].as_str().is_some());
}

/// §4.1: `contentHash` hashes `(appliesTo, kind, params, severity)` — never the
/// key — so two keys with identical content carry the same hash, and a changed
/// param changes it.
#[tokio::test]
async fn sh34_the_content_hash_hashes_content_not_the_key() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, first) = declare_fact_grounded_rule(&client, &base, &wiki, "hash-a", 3).await;
    assert_eq!(status, 200, "{first}");
    let (status, second) = declare_fact_grounded_rule(&client, &base, &wiki, "hash-b", 3).await;
    assert_eq!(status, 200, "{second}");
    let (status, third) = declare_fact_grounded_rule(&client, &base, &wiki, "hash-c", 4).await;
    assert_eq!(status, 200, "{third}");

    let cell = "sh34_the_content_hash_hashes_content_not_the_key";
    let a = result_of(&first, cell)["contentHash"].clone();
    let b = result_of(&second, cell)["contentHash"].clone();
    let c = result_of(&third, cell)["contentHash"].clone();
    assert!(
        a.as_str().is_some_and(|s| !s.is_empty()),
        "the hash is a non-empty string"
    );
    assert_eq!(a, b, "§4.1: the hash covers content, not ruleKey");
    assert_ne!(a, c, "§4.1: a changed param changes the hash");
}

/// SH-35: retire is a tombstone, never a delete — `createdAt`/authorship/caller
/// stay, and `retiredAt`/`retiredBy` are added.
#[tokio::test]
async fn sh35_retire_is_a_tombstone() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, applied) =
        declare_fact_grounded_rule(&client, &base, &wiki, "tombstoned", 3).await;
    assert_eq!(status, 200, "{applied}");
    let declared = result_of(&applied, "sh35_retire_is_a_tombstone");

    let retire_authorship = json!({"source": "Agent", "authority": "HumanJunior"});
    let (status, body) = retire_rule(
        &client,
        &base,
        &wiki,
        "tombstoned",
        "carol-the-retirer",
        retire_authorship.clone(),
    )
    .await;
    assert_eq!(status, 200, "SH-35: {body}");
    commit_token(&body, "sh35_retire_is_a_tombstone");
    let retired = result_of(&body, "sh35_retire_is_a_tombstone");

    assert_iso8601_utc(&retired["retiredAt"], "SH-35 retiredAt");
    assert_eq!(retired["retiredBy"]["caller"], json!("carol-the-retirer"));
    assert_eq!(
        retired["retiredBy"]["authorship"], retire_authorship,
        "§4.1: retiredBy carries the retire's attribution"
    );
    for kept in ["createdAt", "caller", "authorship", "ruleKey", "params"] {
        assert_eq!(
            retired[kept], declared[kept],
            "SH-35: the tombstone keeps `{kept}`"
        );
    }

    // The retired row is readable through the paged list.
    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["counts"]["retired"], json!(1));
    assert_eq!(listed["counts"]["live"], json!(0));
    assert_eq!(listed["rules"][0]["retiredAt"], retired["retiredAt"]);
}

/// SH-35: retiring an already-retired rule is 200 `applied:false`.
#[tokio::test]
async fn sh35_retire_twice_is_applied_false() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = declare_fact_grounded_rule(&client, &base, &wiki, "twice", 3).await;
    assert_eq!(status, 200, "{body}");
    let (status, first) =
        retire_rule(&client, &base, &wiki, "twice", "user:alice", authorship()).await;
    assert_eq!(status, 200, "{first}");
    let first_at = result_of(&first, "sh35_retire_twice_is_applied_false")["retiredAt"].clone();

    let (status, second) = retire_rule(
        &client,
        &base,
        &wiki,
        "twice",
        "someone-else",
        low_authorship(),
    )
    .await;
    assert_eq!(status, 200, "SH-35: {second}");
    assert_applied_false(&second, "sh35_retire_twice_is_applied_false");
    assert_eq!(
        result_of(&second, "sh35_retire_twice_is_applied_false")["retiredAt"],
        first_at,
        "SH-35: no un-retire, no update — the tombstone is unmoved"
    );

    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["counts"]["total"], json!(1), "no second row");
}

// ===========================================================================
// §3.7 Fail-states — SH-37, SH-38, SH-39, SH-40
// ===========================================================================

/// SH-37: an unknown `wikiId` is 404 `wiki_not_found` on each record route.
/// (The spec's 7th route, `GET /wikis/:id/incomplete`, is unit 2.)
#[tokio::test]
async fn sh37_unknown_wiki_is_404_on_every_record_route() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let missing = "wiki-does-not-exist";
    let cell = "sh37_unknown_wiki_is_404_on_every_record_route";

    let posts = [
        (
            format!("/wikis/{missing}/rules"),
            envelope(
                "declareRule",
                rule_args(
                    missing,
                    "k",
                    fact_arm(),
                    "grounded_by",
                    json!({"minDistinctDocuments": 1}),
                ),
            ),
        ),
        (
            format!("/wikis/{missing}/rules/k/retire"),
            envelope(
                "retireRule",
                json!({"caller": "user:alice", "wikiId": missing, "authorship": authorship()}),
            ),
        ),
        (
            format!("/wikis/{missing}/waivers"),
            envelope(
                "declareWaiver",
                waiver_args(missing, "k", fact_subject(missing, "license"), "x"),
            ),
        ),
        (
            format!("/wikis/{missing}/waivers/retire"),
            envelope(
                "retireWaiver",
                json!({
                    "caller": "user:alice",
                    "wikiId": missing,
                    "ruleKey": "k",
                    "subject": fact_subject(missing, "license"),
                    "authorship": authorship(),
                }),
            ),
        ),
    ];
    for (path, body) in posts {
        let (status, response) = post_json(&client, &base, &path, &body).await;
        assert_engine_refusal(status, &response, 404, "wiki_not_found", cell);
    }
    for path in [
        format!("/wikis/{missing}/rules"),
        format!("/wikis/{missing}/waivers"),
    ] {
        let (status, response) = get_json(&client, &base, &path).await;
        assert_transport_refusal(status, &response, 404, "wiki_not_found", cell);
    }
}

/// SH-37: a missing `caller` is 400 `invalid_envelope` on every record write.
#[tokio::test]
async fn sh37_missing_caller_is_invalid_envelope() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let cell = "sh37_missing_caller_is_invalid_envelope";

    let mut rule = rule_args(
        &wiki,
        "no-caller",
        fact_arm(),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    );
    rule.as_object_mut().expect("args object").remove("caller");
    let cases = [
        (
            format!("/wikis/{wiki}/rules"),
            envelope("declareRule", rule),
        ),
        (
            format!("/wikis/{wiki}/rules/no-caller/retire"),
            envelope(
                "retireRule",
                json!({"wikiId": wiki, "authorship": authorship()}),
            ),
        ),
        (
            format!("/wikis/{wiki}/waivers"),
            envelope(
                "declareWaiver",
                json!({
                    "wikiId": wiki,
                    "ruleKey": "no-caller",
                    "subject": fact_subject(&wiki, "license"),
                    "reason": "x",
                    "authorship": authorship(),
                }),
            ),
        ),
        (
            format!("/wikis/{wiki}/waivers/retire"),
            envelope(
                "retireWaiver",
                json!({
                    "wikiId": wiki,
                    "ruleKey": "no-caller",
                    "subject": fact_subject(&wiki, "license"),
                    "authorship": authorship(),
                }),
            ),
        ),
    ];
    for (path, body) in cases {
        let (status, response) = post_json(&client, &base, &path, &body).await;
        assert_transport_refusal(status, &response, 400, "invalid_envelope", cell);
        assert_no_token(&response, cell);
    }
}

/// SH-37: a missing or wrongly-typed `authorship` is 400 `invalid_envelope`
/// (the A1 record is a required argument, never absent, never defaulted).
#[tokio::test]
async fn sh37_missing_authorship_is_invalid_envelope() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let cell = "sh37_missing_authorship_is_invalid_envelope";

    let mut rule = rule_args(
        &wiki,
        "no-authorship",
        fact_arm(),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    );
    rule.as_object_mut()
        .expect("args object")
        .remove("authorship");
    let cases = [
        (
            format!("/wikis/{wiki}/rules"),
            envelope("declareRule", rule),
        ),
        (
            format!("/wikis/{wiki}/rules/no-authorship/retire"),
            envelope(
                "retireRule",
                json!({"caller": "user:alice", "wikiId": wiki}),
            ),
        ),
        (
            format!("/wikis/{wiki}/waivers"),
            envelope(
                "declareWaiver",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki,
                    "ruleKey": "no-authorship",
                    "subject": fact_subject(&wiki, "license"),
                    "reason": "x",
                }),
            ),
        ),
        (
            format!("/wikis/{wiki}/waivers/retire"),
            envelope(
                "retireWaiver",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki,
                    "ruleKey": "no-authorship",
                    "subject": fact_subject(&wiki, "license"),
                }),
            ),
        ),
    ];
    for (path, body) in cases {
        let (status, response) = post_json(&client, &base, &path, &body).await;
        assert_transport_refusal(status, &response, 400, "invalid_envelope", cell);
    }

    // A wrongly-typed authorship is a decode refusal too, never a validation
    // error on the record.
    let (status, response) = post_json(
        &client,
        &base,
        &format!("/wikis/{wiki}/rules"),
        &envelope(
            "declareRule",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "ruleKey": "typed-authorship",
                "appliesTo": fact_arm(),
                "kind": "grounded_by",
                "params": {"minDistinctDocuments": 1},
                "severity": "should",
                "authorship": "Human",
            }),
        ),
    )
    .await;
    assert_transport_refusal(status, &response, 400, "invalid_envelope", cell);
}

/// SH-37/§5.7: an unknown method is the closed transport **422**
/// `unknown_method`; the two schema/id codes are 400.
#[tokio::test]
async fn sh37_unknown_method_is_422_and_schema_and_id_format_are_400() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = post_json(
        &client,
        &base,
        &format!("/wikis/{wiki}/rules"),
        &envelope(
            "declareSomething",
            json!({"caller": "user:alice", "wikiId": wiki}),
        ),
    )
    .await;
    assert_transport_refusal(
        status,
        &body,
        422,
        "unknown_method",
        "sh37_unknown_method_is_422_and_schema_and_id_format_are_400",
    );

    let mut unsupported = envelope(
        "declareRule",
        rule_args(
            &wiki,
            "schema",
            fact_arm(),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    );
    unsupported["schemaVersion"] = json!(2);
    let (status, body) = post_json(
        &client,
        &base,
        &format!("/wikis/{wiki}/rules"),
        &unsupported,
    )
    .await;
    assert_transport_refusal(
        status,
        &body,
        400,
        "unsupported_schema_version",
        "sh37_unknown_method_is_422_and_schema_and_id_format_are_400",
    );

    let mut id_format = envelope(
        "declareRule",
        rule_args(
            &wiki,
            "id-format",
            fact_arm(),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    );
    id_format["idFormat"] = json!("opaque-string-v2");
    let (status, body) =
        post_json(&client, &base, &format!("/wikis/{wiki}/rules"), &id_format).await;
    assert_transport_refusal(
        status,
        &body,
        400,
        "unknown_id_format",
        "sh37_unknown_method_is_422_and_schema_and_id_format_are_400",
    );
}

/// SH-37: malformed JSON is 400 `invalid_json`; a valid-JSON **non-object**
/// body is a malformed envelope ⇒ 400 `invalid_envelope`.
#[tokio::test]
async fn sh37_malformed_and_non_object_bodies() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let path = format!("/wikis/{wiki}/rules");

    let (status, body) = post_raw(&client, &base, &path, "{").await;
    assert_transport_refusal(
        status,
        &body,
        400,
        "invalid_json",
        "sh37_malformed_and_non_object_bodies",
    );

    for raw in ["[]", "\"just a string\"", "42"] {
        let (status, body) = post_raw(&client, &base, &path, raw).await;
        assert_transport_refusal(
            status,
            &body,
            400,
            "invalid_envelope",
            "sh37_malformed_and_non_object_bodies (non-object)",
        );
    }
}

/// SH-28/SH-35/D3-5: both lists share the view's `limit`/`offset` family —
/// `limit` is 1..=100 (default 50), `offset` is a non-negative integer, and an
/// out-of-range value is 400 naming the parameter.
#[tokio::test]
async fn sh37_list_limit_and_offset_bounds() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let cell = "sh37_list_limit_and_offset_bounds";

    // The defaults are served on the body (§5.3: limit 50, offset 0).
    for list in ["rules", "waivers"] {
        let (status, body) = get_json(&client, &base, &format!("/wikis/{wiki}/{list}")).await;
        assert_eq!(status, 200, "{list}: {body}");
        assert_eq!(
            body["limit"],
            json!(50),
            "§5.3/§5.6: the default limit: {body}"
        );
        assert_eq!(body["offset"], json!(0), "{body}");
    }

    for (list, query) in [
        ("rules", "limit=0"),
        ("rules", "limit=101"),
        ("rules", "offset=-1"),
        ("rules", "offset=abc"),
        ("waivers", "limit=0"),
        ("waivers", "offset=-1"),
    ] {
        let (status, body) =
            get_json(&client, &base, &format!("/wikis/{wiki}/{list}?{query}")).await;
        assert_transport_refusal(status, &body, 400, "validation_error", cell);
        let parameter = query.split('=').next().expect("the parameter name");
        assert!(
            transport_message(&body)
                .to_lowercase()
                .contains(&parameter.to_lowercase()),
            "§5.5/§5.7: the refusal names `{parameter}` ({body})"
        );
    }
}

/// SH-28/N-26: an `offset` past the end is a valid **empty page** — 200 with an
/// empty array and the `counts`/`integrity` objects present, never 404/416.
#[tokio::test]
async fn sh37_a_past_the_end_page_is_empty_with_counts_and_integrity() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let (status, body) = declare_fact_grounded_rule(&client, &base, &wiki, "page-rule", 1).await;
    assert_eq!(status, 200, "{body}");

    let (status, page) =
        get_json(&client, &base, &format!("/wikis/{wiki}/rules?offset=9999")).await;
    assert_eq!(status, 200, "SH-28: a past-the-end page is 200: {page}");
    assert_eq!(page["rules"].as_array().map(Vec::len), Some(0));
    assert_eq!(page["limit"], json!(50));
    assert_eq!(page["offset"], json!(9999));
    assert!(page.get("counts").is_some(), "§5.3: counts are present");
    assert!(
        page.pointer("/integrity/duplicateKeys").is_some(),
        "§5.3: integrity is present"
    );

    let (status, page) = get_json(
        &client,
        &base,
        &format!("/wikis/{wiki}/waivers?offset=9999"),
    )
    .await;
    assert_eq!(
        status, 200,
        "SH-28: the same rule on the waiver list: {page}"
    );
    assert_eq!(page["waivers"].as_array().map(Vec::len), Some(0));
    assert!(page.get("counts").is_some());
    assert!(page.pointer("/integrity/duplicateKeys").is_some());
}

/// §5.3/§5.6 (L-5): `includeRetired` is exactly `true`/`false`
/// (case-insensitive); any other value is 400 naming the parameter. (Named for
/// L-5, its clause — it is not an SH-35 cell: SH-35 is the retire tombstone.)
#[tokio::test]
async fn l5_include_retired_grammar_is_closed() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let cell = "l5_include_retired_grammar_is_closed";

    for list in ["rules", "waivers"] {
        let (status, body) = get_json(
            &client,
            &base,
            &format!("/wikis/{wiki}/{list}?includeRetired=maybe"),
        )
        .await;
        assert_transport_refusal(status, &body, 400, "validation_error", cell);
        assert!(
            transport_message(&body)
                .to_lowercase()
                .contains("includeretired"),
            "L-5: the refusal names the parameter ({body})"
        );

        for accepted in ["true", "false", "TRUE", "False"] {
            let (status, body) = get_json(
                &client,
                &base,
                &format!("/wikis/{wiki}/{list}?includeRetired={accepted}"),
            )
            .await;
            assert_eq!(
                status, 200,
                "L-5: `{accepted}` is the closed grammar (case-insensitive): {body}"
            );
        }
    }
}

/// SH-38: an unknown `ruleKey` on retire is 404 `not_found`.
#[tokio::test]
async fn sh38_unknown_rule_key_on_retire_is_404() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = retire_rule(
        &client,
        &base,
        &wiki,
        "never-declared",
        "user:alice",
        authorship(),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        404,
        "not_found",
        "sh38_unknown_rule_key_on_retire_is_404",
    );
    assert!(
        engine_message(&body).contains("never-declared"),
        "§5.4: the refusal names the key ({body})"
    );
}

/// SH-38: a waiver retire for an identity with **no row at all** is 404
/// `not_found` (the history-only case is `applied:false`, its own cell).
#[tokio::test]
async fn sh38_waiver_retire_without_a_row_is_404() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = retire_waiver(
        &client,
        &base,
        &wiki,
        "no-such-rule",
        fact_subject(&wiki, "license"),
        "user:alice",
        authorship(),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        404,
        "not_found",
        "sh38_waiver_retire_without_a_row_is_404",
    );
    assert_no_token(&body, "sh38_waiver_retire_without_a_row_is_404");
}

/// SH-39/E1-1: the rule-key grammar `^[a-z][a-z0-9_-]{0,63}$` is **closed and
/// enforced on all four write paths** — rule declare, rule retire, waiver
/// declare and waiver retire — with the negative space pinned, not just the
/// empty key.
#[tokio::test]
async fn sh39_bad_rule_key_grammar_is_400() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let cell = "sh39_bad_rule_key_grammar_is_400";
    let long = "a".repeat(65);

    // (a) declare: uppercase, a leading digit, a leading underscore, whitespace,
    // empty, and a 65th character all fail the grammar.
    for key in ["", "bad key", "Bad", "1abc", "_x", long.as_str()] {
        let (status, body) = declare_rule(
            &client,
            &base,
            &wiki,
            rule_args(
                &wiki,
                key,
                fact_arm(),
                "grounded_by",
                json!({"minDistinctDocuments": 1}),
            ),
        )
        .await;
        assert_engine_refusal(status, &body, 400, "validation_error", cell);
        assert!(
            engine_message(&body).contains("ruleKey"),
            "E1-1: the refusal names the field ({key:?}): {body}"
        );
        assert_no_token(&body, cell);
    }

    // (b) the retire path carries the key as a segment — same grammar.
    let (status, body) =
        retire_rule(&client, &base, &wiki, "Bad", "user:alice", authorship()).await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);
    assert!(
        engine_message(&body).contains("ruleKey"),
        "E1-1: the retire path enforces the grammar too ({body})"
    );

    // (c) the waiver declare and (d) the waiver retire address a rule by key.
    let (status, body) = declare_waiver(
        &client,
        &base,
        &wiki,
        waiver_args(&wiki, "Bad", fact_subject(&wiki, "license"), "accepted"),
    )
    .await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);
    let (status, body) = retire_waiver(
        &client,
        &base,
        &wiki,
        "Bad",
        fact_subject(&wiki, "license"),
        "user:alice",
        authorship(),
    )
    .await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);

    // The closed bounds themselves are legal: a hyphenated key and a
    // 64-character key both declare (the grammar's upper bound is 64).
    let at_64 = format!("a{}", "b".repeat(63));
    assert_eq!(at_64.len(), 64);
    for key in ["hyphen-is-legal", at_64.as_str()] {
        let (status, body) = declare_rule(
            &client,
            &base,
            &wiki,
            rule_args(
                &wiki,
                key,
                fact_arm(),
                "grounded_by",
                json!({"minDistinctDocuments": 1}),
            ),
        )
        .await;
        assert_eq!(
            status, 200,
            "E1-1: `{key}` is inside the grammar (a lowercase letter, then \
             letters/digits/`_`/`-`, at most 64 characters): {body}"
        );
    }
}

/// SH-39: `severity` has exactly one admissible value; `"must"` is 400 and
/// writes nothing (never coerced, defaulted or ignored).
#[tokio::test]
async fn sh39_non_should_severity_is_400() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let mut args = rule_args(
        &wiki,
        "severity-must",
        fact_arm(),
        "grounded_by",
        json!({"minDistinctDocuments": 1}),
    );
    args["severity"] = json!("must");
    let (status, body) = declare_rule(&client, &base, &wiki, args).await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh39_non_should_severity_is_400",
    );
    assert_no_token(&body, "sh39_non_should_severity_is_400");

    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["rules"].as_array().map(Vec::len), Some(0));
}

/// SH-39: an unknown `appliesTo.type` — a typo'd custom type — is 400 naming it
/// (a silent empty result is the failure the spec refuses).
#[tokio::test]
async fn sh39_unknown_applies_to_type_is_400() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "typo-type",
            node_arm("Cniam"),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh39_unknown_applies_to_type_is_400",
    );
    assert!(
        engine_message(&body).contains("Cniam"),
        "SH-39: the refusal names the unknown type ({body})"
    );
}

/// SH-3/SH-39: `subjectKind` is the one discriminator and it is closed at
/// `node`/`fact`; an unknown value (or an absent `appliesTo`) is 400.
#[tokio::test]
async fn sh39_unknown_subject_kind_is_400() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "bad-subject-kind",
            json!({"subjectKind": "thing"}),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh39_unknown_subject_kind_is_400",
    );
}

/// SH-39/§4.2: an unknown key **inside `params`** is 400 (unlike an unknown
/// envelope key, which is tolerated) and the refusal names it.
#[tokio::test]
async fn sh39_unknown_param_key_is_400() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "extra-param",
            fact_arm(),
            "grounded_by",
            json!({"minDistinctDocuments": 1, "minDocuments": 3}),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh39_unknown_param_key_is_400",
    );
    assert!(
        engine_message(&body).contains("minDocuments"),
        "SH-39: the refusal names the unknown params key ({body})"
    );
}

/// SH-39: a blank waiver `reason` is 400 — the waiver is justified, not
/// silently accepted.
#[tokio::test]
async fn sh39_blank_waiver_reason_is_400() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let (status, body) = declare_fact_grounded_rule(&client, &base, &wiki, "needs-reason", 1).await;
    assert_eq!(status, 200, "{body}");

    for reason in ["", "   "] {
        let (status, body) = declare_waiver(
            &client,
            &base,
            &wiki,
            waiver_args(
                &wiki,
                "needs-reason",
                fact_subject(&wiki, "license"),
                reason,
            ),
        )
        .await;
        assert_engine_refusal(
            status,
            &body,
            400,
            "validation_error",
            "sh39_blank_waiver_reason_is_400",
        );
        assert!(
            engine_message(&body).to_lowercase().contains("reason"),
            "SH-39: the refusal names the reason ({body})"
        );
        assert_no_token(&body, "sh39_blank_waiver_reason_is_400");
    }

    let (status, listed) = list_waivers(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["waivers"].as_array().map(Vec::len), Some(0));
}

/// SH-39/SH-40: a refused declare writes nothing — no rule and no waiver row
/// appears, and no token is returned.
#[tokio::test]
async fn sh39_a_refused_declare_writes_nothing() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;

    let refusals = [
        rule_args(
            &wiki,
            "refused-1",
            node_arm("Claim"),
            "required_property",
            json!({"property": "missing"}),
        ),
        rule_args(
            &wiki,
            "refused-2",
            fact_arm(),
            "grounded_by",
            json!({"minDistinctDocuments": 0}),
        ),
        rule_args(&wiki, "refused-3", fact_arm(), "nonsense", json!({})),
    ];
    for args in refusals {
        let (status, body) = declare_rule(&client, &base, &wiki, args).await;
        assert_engine_refusal(
            status,
            &body,
            400,
            "validation_error",
            "sh39_a_refused_declare_writes_nothing",
        );
        assert_no_token(&body, "sh39_a_refused_declare_writes_nothing");
    }

    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        listed["rules"].as_array().map(Vec::len),
        Some(0),
        "SH-39: nothing is written"
    );
    let (status, listed) = list_waivers(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["waivers"].as_array().map(Vec::len), Some(0));
}

/// SH-40/§4.1: the `RuleView`'s exact field set, with `null` present-and-null
/// before retirement and no field omitted.
#[tokio::test]
async fn sh40_the_rule_view_field_set() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "field-set",
            node_arm("Claim"),
            "required_property",
            json!({"property": "status"}),
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let view = result_of(&body, "sh40_the_rule_view_field_set");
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
        "§4.1 RuleView",
    );
    assert_keys(
        &view["appliesTo"],
        &["subjectKind", "type", "resolvable"],
        "§4.1 appliesTo",
    );
    assert_keys(
        &view["authorship"],
        &["source", "authority"],
        "§4.1 authorship",
    );
    assert_eq!(view["wikiId"], json!(wiki));
    assert_eq!(view["ruleKey"], json!("field-set"));
    assert_eq!(view["severity"], json!("should"));
    assert_eq!(view["caller"], json!("user:alice"));
    assert_eq!(view["authorship"], authorship());
    assert_iso8601_utc(&view["createdAt"], "§4.1 createdAt");
    assert_eq!(
        view["retiredAt"],
        Value::Null,
        "SH-40: `null` is present-and-null before retirement"
    );
    assert_eq!(view["retiredBy"], Value::Null);
    assert!(
        view["contentHash"].as_str().is_some_and(|s| !s.is_empty()),
        "§4.1: contentHash is a non-empty string"
    );
}

/// SH-40: a refusal is the canonical `{code,message}`, and `applied`/`failedOp`
/// are **batch-only** — they never appear on a single-write refusal.
#[tokio::test]
async fn sh40_refusals_are_code_and_message_without_batch_keys() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(&wiki, "no-kind", fact_arm(), "nonsense", json!({})),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh40_refusals_are_code_and_message_without_batch_keys",
    );
    // E1-6: the refusal's placement is asserted, not searched for — the engine
    // family puts `{code,message}` at `payload.error` and nowhere else.
    assert!(
        !engine_message(&body).is_empty(),
        "SH-40: the message is worded ({body})"
    );
    assert!(
        body.get("applied").is_none(),
        "SH-40: applied is batch-only ({body})"
    );
    assert!(
        body.get("failedOp").is_none(),
        "SH-40: failedOp is batch-only ({body})"
    );
    assert!(
        body.pointer("/payload/applied").is_none() && body.pointer("/payload/failedOp").is_none(),
        "SH-40: applied/failedOp are batch-only ({body})"
    );
}

// ===========================================================================
// §3.5 The waiver record and its lifecycle — SH-42, SH-43
// ===========================================================================

/// SH-42/§4.6: the waiver record's exact field set and stored values.
#[tokio::test]
async fn sh42_the_waiver_record_round_trips() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-3", 3).await;
    assert_eq!(status, 200, "{body}");

    let subject = fact_subject(&wiki, "license");
    let reason = "accepted: the clause is quoted in a scanned annex";
    let (status, body) = declare_waiver(
        &client,
        &base,
        &wiki,
        waiver_args(&wiki, "fact-grounded-by-3", subject.clone(), reason),
    )
    .await;
    assert_eq!(status, 200, "SH-42: {body}");
    commit_token(&body, "sh42_the_waiver_record_round_trips");
    let view = result_of(&body, "sh42_the_waiver_record_round_trips");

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
        "§4.6 WaiverView",
    );
    assert_keys(
        &view["subject"],
        &["subjectKind", "wikiId", "factKey"],
        "§4.6 subject",
    );
    assert_eq!(view["wikiId"], json!(wiki));
    assert_eq!(view["ruleKey"], json!("fact-grounded-by-3"));
    assert_eq!(view["subject"], subject);
    assert_eq!(view["reason"], json!(reason), "SH-42: the reason is stored");
    assert_eq!(view["caller"], json!("user:alice"));
    assert_eq!(view["authorship"], authorship());
    assert_iso8601_utc(&view["createdAt"], "§4.6 createdAt");
    assert_eq!(view["retiredAt"], Value::Null);
    assert_eq!(view["retiredBy"], Value::Null);
    assert!(view["contentHash"].as_str().is_some_and(|s| !s.is_empty()));
}

/// SH-42/N-17 — **UNIT-2 HALF:** the `waived`-aggregate half of "inert" is the
/// view's. This cell asserts the record half: a waiver on a currently
/// **satisfied** subject is accepted as a standing declaration.
#[tokio::test]
async fn sh42_a_waiver_on_a_satisfied_subject_is_accepted() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["n1"], 0).await;
    assert_eq!(status, 200, "{body}");
    // Cited by its home: `grounded_by 1` is satisfied.
    let (status, body) =
        create_fact(&client, &base, &wiki, &doc, Some("n1"), "license", &["n1"]).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-1", 1).await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = declare_waiver(
        &client,
        &base,
        &wiki,
        waiver_args(
            &wiki,
            "fact-grounded-by-1",
            fact_subject(&wiki, "license"),
            "a standing acceptance",
        ),
    )
    .await;
    assert_eq!(
        status, 200,
        "SH-42: a waiver on a satisfied subject is accepted (inert), not refused: {body}"
    );
    commit_token(&body, "sh42_a_waiver_on_a_satisfied_subject_is_accepted");
    assert_eq!(
        result_of(&body, "sh42_a_waiver_on_a_satisfied_subject_is_accepted")["retiredAt"],
        Value::Null,
        "the standing acceptance is a live row"
    );
}

/// SH-42/§2 non-goal 7: a waiver cannot be produced by the batch surface — the
/// allowlist is unchanged at 8, and a batch carrying a waiver op is refused.
#[tokio::test]
async fn sh42_no_batch_path_produces_a_waiver() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    assert_eq!(
        BATCH_METHODS.len(),
        8,
        "§2 non-goal 7: `BATCH_METHODS` stays 8"
    );
    for forbidden in ["declareRule", "retireRule", "declareWaiver", "retireWaiver"] {
        assert!(
            !BATCH_METHODS.contains(&forbidden),
            "SH-42: `{forbidden}` is not a batch operation"
        );
    }

    let body = json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {
            "operations": [{
                "method": "declareWaiver",
                "args": waiver_args(&wiki, "k", fact_subject(&wiki, "license"), "x"),
            }],
            "atomic": true,
        },
    });
    let (status, response) = post_json(&client, &base, "/batch", &body).await;
    assert_eq!(
        status, 400,
        "SH-42: the op is off the allowlist: {response}"
    );
    // The batch is the one family whose refusal is a root `{failedOp, error,
    // applied}` (SH-40's stated exception), so its code is read there by name —
    // never through a helper that also accepts this surface's two placements.
    assert_eq!(
        response.pointer("/error/code").and_then(Value::as_str),
        Some("invalid_envelope"),
        "SH-42: an off-allowlist op is a decode refusal: {response}"
    );
    assert_eq!(
        response.get("failedOp"),
        Some(&json!(0)),
        "SH-42: the refusal names the op index: {response}"
    );
    assert_eq!(
        response.get("applied"),
        Some(&json!(false)),
        "SH-42: nothing was applied: {response}"
    );

    let (status, listed) = list_waivers(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["waivers"].as_array().map(Vec::len), Some(0));
}

/// SH-43: an identity has **at most one live row** — an identical re-declare is
/// 200 `applied:false`, different content is 409, and a second row never
/// appears.
#[tokio::test]
async fn sh43_a_live_waiver_identity_is_single_and_idempotent() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-3", 3).await;
    assert_eq!(status, 200, "{body}");
    let subject = fact_subject(&wiki, "license");
    let args = waiver_args(&wiki, "fact-grounded-by-3", subject.clone(), "accepted gap");

    let (status, applied) = declare_waiver(&client, &base, &wiki, args.clone()).await;
    assert_eq!(status, 200, "{applied}");
    let first = result_of(
        &applied,
        "sh43_a_live_waiver_identity_is_single_and_idempotent",
    );

    let (status, noop) = declare_waiver(&client, &base, &wiki, args).await;
    assert_eq!(status, 200, "SH-43: {noop}");
    assert_applied_false(
        &noop,
        "sh43_a_live_waiver_identity_is_single_and_idempotent",
    );
    assert_eq!(
        result_of(
            &noop,
            "sh43_a_live_waiver_identity_is_single_and_idempotent"
        ),
        first,
        "SH-43: the same live row, the same view"
    );

    let (status, body) = declare_waiver(
        &client,
        &base,
        &wiki,
        waiver_args(
            &wiki,
            "fact-grounded-by-3",
            subject,
            "a different acceptance",
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        409,
        "conflict",
        "sh43_a_live_waiver_identity_is_single_and_idempotent",
    );
    assert_no_token(
        &body,
        "sh43_a_live_waiver_identity_is_single_and_idempotent",
    );

    let (status, listed) = list_waivers(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        listed["counts"]["total"],
        json!(1),
        "SH-43: at most one live row"
    );
    assert_eq!(listed["counts"]["live"], json!(1));
    assert_eq!(listed["counts"]["retired"], json!(0));
}

/// SH-43/N-1: a declare when **only retired rows** exist creates a **new live
/// row**; the tombstone(s) remain readable and keep their `createdAt`.
#[tokio::test]
async fn sh43_retire_then_redeclare_creates_a_new_live_row() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-3", 3).await;
    assert_eq!(status, 200, "{body}");
    let subject = fact_subject(&wiki, "license");
    let args = waiver_args(&wiki, "fact-grounded-by-3", subject.clone(), "accepted gap");

    let (status, applied) = declare_waiver(&client, &base, &wiki, args.clone()).await;
    assert_eq!(status, 200, "{applied}");
    let first = result_of(
        &applied,
        "sh43_retire_then_redeclare_creates_a_new_live_row",
    );

    let (status, body) = retire_waiver(
        &client,
        &base,
        &wiki,
        "fact-grounded-by-3",
        subject,
        "user:alice",
        authorship(),
    )
    .await;
    assert_eq!(status, 200, "SH-43: {body}");
    let retired = result_of(&body, "sh43_retire_then_redeclare_creates_a_new_live_row");
    assert_iso8601_utc(&retired["retiredAt"], "SH-43 retiredAt");
    assert_eq!(retired["retiredBy"]["caller"], json!("user:alice"));

    // Re-declaring the same content after retirement is a **new live row**, not
    // a no-op and not a 409.
    let (status, body) = declare_waiver(&client, &base, &wiki, args).await;
    assert_eq!(
        status, 200,
        "SH-43: a retired-only identity re-declares into a new live row: {body}"
    );
    let second = result_of(&body, "sh43_retire_then_redeclare_creates_a_new_live_row");
    commit_token(&body, "sh43_retire_then_redeclare_creates_a_new_live_row");
    assert_eq!(second["retiredAt"], Value::Null);
    assert_ne!(
        second["createdAt"], first["createdAt"],
        "SH-43: the new row has a new createdAt"
    );

    let (status, listed) = list_waivers(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["counts"]["live"], json!(1));
    assert_eq!(listed["counts"]["retired"], json!(1));
    assert_eq!(listed["counts"]["total"], json!(2));
    let rows = listed["waivers"].as_array().expect("the waiver rows");
    assert_eq!(
        rows[0]["createdAt"], second["createdAt"],
        "§5.6: newest first by createdAt"
    );
    assert_eq!(rows[0]["retiredAt"], Value::Null);
    assert_eq!(
        rows[1]["createdAt"], first["createdAt"],
        "SH-43: the tombstone keeps its createdAt"
    );
    assert!(rows[1]["retiredAt"].as_str().is_some());

    // No `generation` counter: the identity + the single-live-row invariant +
    // createdAt ordering is the whole model.
    assert!(
        listed["waivers"][0].get("generation").is_none(),
        "SH-43: there is no generation counter"
    );
}

/// SH-43/SH-38/L3: a retire with **no live row but existing history** is 200
/// `applied:false`, and it answers with the **newest** tombstone (the latest
/// generation), not the oldest. The tombstones stay readable.
#[tokio::test]
async fn sh43_retire_with_only_history_is_applied_false() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-3", 3).await;
    assert_eq!(status, 200, "{body}");
    let subject = fact_subject(&wiki, "license");
    let cell = "sh43_retire_with_only_history_is_applied_false";

    // Generation 1: declare, then retire — the first tombstone.
    let (status, body) = declare_waiver(
        &client,
        &base,
        &wiki,
        waiver_args(&wiki, "fact-grounded-by-3", subject.clone(), "accepted gap"),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = retire_waiver(
        &client,
        &base,
        &wiki,
        "fact-grounded-by-3",
        subject.clone(),
        "user:alice",
        authorship(),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let first_tombstone = result_of(&body, cell);

    // Generation 2: re-declare (a new live row), then retire it — a second,
    // newer tombstone on the same identity.
    let (status, body) = declare_waiver(
        &client,
        &base,
        &wiki,
        waiver_args(&wiki, "fact-grounded-by-3", subject.clone(), "accepted gap"),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let second = result_of(&body, cell);
    assert_ne!(
        second["createdAt"], first_tombstone["createdAt"],
        "SH-43: a re-declared row carries a new createdAt"
    );
    let (status, body) = retire_waiver(
        &client,
        &base,
        &wiki,
        "fact-grounded-by-3",
        subject.clone(),
        "user:alice",
        authorship(),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let second_tombstone = result_of(&body, cell);

    // History only now: the no-op answers with the NEWEST tombstone, pinned
    // whole (so returning the oldest row cannot pass).
    let (status, body) = retire_waiver(
        &client,
        &base,
        &wiki,
        "fact-grounded-by-3",
        subject,
        "user:alice",
        authorship(),
    )
    .await;
    assert_eq!(
        status, 200,
        "SH-43: a retire with only history is 200, not 404: {body}"
    );
    assert_applied_false(&body, cell);
    assert_eq!(
        result_of(&body, cell),
        second_tombstone,
        "L3: the history-only no-op answers with the NEWEST tombstone"
    );
    assert_ne!(
        result_of(&body, cell),
        first_tombstone,
        "L3: never the oldest tombstone"
    );

    let (status, listed) = list_waivers(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["counts"]["total"], json!(2));
    assert_eq!(listed["counts"]["live"], json!(0));
}

/// SH-43/§5.6: the waiver list is paged, filterable by `ruleKey`, and reports
/// its counts and integrity.
#[tokio::test]
async fn sh43_the_waiver_list_is_paged_filtered_and_counted() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    for (key, min) in [("rule-one", 1u32), ("rule-two", 2u32)] {
        let (status, body) = declare_fact_grounded_rule(&client, &base, &wiki, key, min).await;
        assert_eq!(status, 200, "{body}");
    }
    for (key, fact) in [
        ("rule-one", "alpha"),
        ("rule-one", "beta"),
        ("rule-two", "alpha"),
    ] {
        let (status, body) = declare_waiver(
            &client,
            &base,
            &wiki,
            waiver_args(&wiki, key, fact_subject(&wiki, fact), "accepted"),
        )
        .await;
        assert_eq!(status, 200, "SH-43: {body}");
    }

    let (status, listed) = list_waivers(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["counts"]["live"], json!(3));
    assert_eq!(listed["counts"]["total"], json!(3));
    assert_eq!(listed["limit"], json!(50));
    assert_eq!(listed["offset"], json!(0));
    assert_eq!(listed.pointer("/integrity/duplicateKeys"), Some(&json!(0)));
    let rows = listed["waivers"].as_array().expect("the rows");
    let created: Vec<&str> = rows
        .iter()
        .filter_map(|row| row["createdAt"].as_str())
        .collect();
    let mut sorted = created.clone();
    sorted.sort_unstable();
    sorted.reverse();
    assert_eq!(created, sorted, "§5.6: newest-first by createdAt");

    let (status, filtered) = list_waivers(
        &client,
        &base,
        &wiki,
        "ruleKey=rule-two&includeRetired=true",
    )
    .await;
    assert_eq!(status, 200, "{filtered}");
    let rows = filtered["waivers"].as_array().expect("the filtered rows");
    assert_eq!(rows.len(), 1, "§5.6: the ruleKey filter applies");
    assert_eq!(rows[0]["ruleKey"], json!("rule-two"));

    // Paged window: limit 1 / offset 1 is the second row of the same order.
    let all_created: Vec<String> = listed["waivers"]
        .as_array()
        .expect("the rows")
        .iter()
        .filter_map(|row| row["createdAt"].as_str().map(str::to_string))
        .collect();
    let (status, page) = list_waivers(
        &client,
        &base,
        &wiki,
        "includeRetired=true&limit=1&offset=1",
    )
    .await;
    assert_eq!(status, 200, "{page}");
    assert_eq!(page["waivers"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        page["waivers"][0]["createdAt"],
        json!(all_created[1]),
        "D3-5/SH-28: the offset is the absolute rank cut of the same order"
    );
}

// ===========================================================================
// §4.8 Uniqueness per record type
// ===========================================================================

/// §4.8/N-19: `integrity.duplicateKeys` counts only rows that **violate** their
/// record type's invariant. A rule key's retire is one row; a waiver's
/// retire→re-declare history is conforming — so the counter stays 0 across
/// generations of both record types.
#[tokio::test]
async fn section_4_8_duplicate_keys_stays_zero_across_generations() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;

    // Rules: one row per (wiki,key) — retire never adds a row.
    for key in ["gen-rule-a", "gen-rule-b"] {
        let (status, body) = declare_fact_grounded_rule(&client, &base, &wiki, key, 1).await;
        assert_eq!(status, 200, "{body}");
    }
    let (status, body) = retire_rule(
        &client,
        &base,
        &wiki,
        "gen-rule-a",
        "user:alice",
        authorship(),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        listed.pointer("/integrity/duplicateKeys"),
        Some(&json!(0)),
        "§4.8: a retired rule row is the conforming state"
    );
    assert_eq!(listed["counts"]["total"], json!(2));

    // Waivers: three generations of one identity (declare/retire twice, then a
    // live row) — one live row, two tombstones, and the counter stays 0.
    let subject = fact_subject(&wiki, "license");
    let args = waiver_args(&wiki, "gen-rule-b", subject.clone(), "accepted");
    for generation in 0..2 {
        let (status, body) = declare_waiver(&client, &base, &wiki, args.clone()).await;
        assert_eq!(status, 200, "§4.8: generation {generation}: {body}");
        let (status, body) = retire_waiver(
            &client,
            &base,
            &wiki,
            "gen-rule-b",
            subject.clone(),
            "user:alice",
            authorship(),
        )
        .await;
        assert_eq!(status, 200, "§4.8: generation {generation} retires: {body}");
    }
    let (status, body) = declare_waiver(&client, &base, &wiki, args).await;
    assert_eq!(status, 200, "§4.8: the third generation is live: {body}");

    let (status, listed) = list_waivers(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["counts"]["live"], json!(1));
    assert_eq!(listed["counts"]["retired"], json!(2));
    assert_eq!(listed["counts"]["total"], json!(3));
    assert_eq!(
        listed.pointer("/integrity/duplicateKeys"),
        Some(&json!(0)),
        "§4.8/N-19: the retire→re-declare history is conforming, never counted"
    );
}

// ===========================================================================
// SH-44, SH-45 — enumeration at declare, resolvability
// ===========================================================================

/// SH-44: **every** arm must be enumerable at declare time. A custom type must
/// exist, `Content`/`Fact`/`Reference` have a defined enumeration, `Community`
/// does not, and the fact arm enumerates `:Fact` rows — so no rule is ever
/// silently inert.
#[tokio::test]
async fn sh44_declare_requires_an_enumerable_subject_set() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;

    // Declared custom type: enumerable.
    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "enumerable-claim",
            node_arm("Claim"),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    )
    .await;
    assert_eq!(status, 200, "SH-44: a declared type is enumerable: {body}");

    // Undeclared custom type: no enumeration, refused.
    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "not-enumerable-absent",
            node_arm("AbsentType"),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh44_declare_requires_an_enumerable_subject_set (absent type)",
    );

    // Built-in tokens: enumerable (Content/Fact/Reference), Community not.
    for (index, token) in ["Content", "Fact", "Reference"].iter().enumerate() {
        let (status, body) = declare_rule(
            &client,
            &base,
            &wiki,
            rule_args(
                &wiki,
                &format!("enumerable-builtin-{index}"),
                node_arm(token),
                "grounded_by",
                json!({"minDistinctDocuments": 1}),
            ),
        )
        .await;
        assert_eq!(status, 200, "SH-44: `{token}` enumerates: {body}");
    }
    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "not-enumerable-community",
            node_arm("Community"),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    )
    .await;
    assert_engine_refusal(
        status,
        &body,
        400,
        "validation_error",
        "sh44_declare_requires_an_enumerable_subject_set (Community)",
    );

    // The fact arm enumerates `:Fact` rows.
    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "enumerable-facts", 1).await;
    assert_eq!(status, 200, "SH-44: the fact arm enumerates: {body}");
}

/// SH-45/E1-2: the rule view carries `appliesTo.resolvable` — **`true`** for a
/// live declared custom type, **`true`** for a built-in kind token (enumeration
/// never depends on the registry) and **`null`** on the fact arm (there is no
/// type to resolve). The `false` cases (an absent or `deprecated` type) need a
/// hard-remove/deprecate path that has no v1 route (E1-8, store-level `M1`/`M2`),
/// so no cell here claims them.
#[tokio::test]
async fn sh45_the_rule_view_carries_applies_to_resolvable() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "resolvable-claim",
            node_arm("Claim"),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let view = result_of(&body, "sh45_the_rule_view_carries_applies_to_resolvable");
    assert_eq!(
        view["appliesTo"]["resolvable"],
        json!(true),
        "SH-45: a live declared type is resolvable"
    );

    // A built-in kind token: `true`, not merely present (E1-2).
    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "resolvable-builtin",
            node_arm("Content"),
            "grounded_by",
            json!({"minDistinctDocuments": 1}),
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        result_of(&body, "sh45 (built-in)")["appliesTo"]["resolvable"],
        json!(true),
        "SH-45/E1-2: a built-in token is resolvable — enumeration never depends on the registry"
    );

    // The fact arm: `null` (present-and-null), and no `type` (SH-3).
    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "resolvable-fact", 1).await;
    assert_eq!(status, 200, "{body}");
    let fact_view = result_of(&body, "sh45 (fact)");
    let applies_to = &fact_view["appliesTo"];
    assert_eq!(
        applies_to["resolvable"],
        Value::Null,
        "SH-45/E1-2: the fact arm has no type to resolve, so the boolean is null ({applies_to})"
    );
    assert!(
        applies_to.get("type").is_none(),
        "SH-3: the fact arm has no type ({applies_to})"
    );
}

// ===========================================================================
// Errata E1's remaining pins, the M-items and the two U1b decisions
// ===========================================================================

/// E1-3/H1b — the stored `params` is the **authored form**: an omitted default
/// is never materialised, so `params:{}` and the all-three `edgeKinds` form are
/// *different content* under one key (**409**), and each is stored as written.
#[tokio::test]
async fn e1_3_the_authored_form_is_what_is_stored_and_compared() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    seed_claim_type(&client, &base, &wiki).await;
    let cell = "e1_3_the_authored_form_is_what_is_stored_and_compared";

    // (a) `nonEmpty` omitted: the stored params has exactly ONE key — the
    // evaluation default is not materialised into the record.
    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "claim-status-required",
            node_arm("Claim"),
            "required_property",
            json!({"property": "status"}),
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let view = result_of(&body, cell);
    assert_keys(
        &view["params"],
        &["property"],
        "E1-3: `nonEmpty:false` is an evaluation default, never a stored key",
    );

    // (b) the same rule in the other direction: for `reference_state` the
    // absent `edgeKinds` is NOT expanded to the three-kind default, so `{}` and
    // the explicit all-three form are different authored content.
    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "claim-reference-authored",
            node_arm("Claim"),
            "reference_state",
            json!({}),
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        result_of(&body, cell)["params"],
        json!({}),
        "E1-3: an authored `{{}}` is served as `{{}}`"
    );

    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(
            &wiki,
            "claim-reference-authored",
            node_arm("Claim"),
            "reference_state",
            json!({"edgeKinds": ["link", "crosslink", "embed"]}),
        ),
    )
    .await;
    assert_engine_refusal(status, &body, 409, "conflict", cell);
    assert!(
        engine_message(&body).contains("different content"),
        "E1-3: the authored forms differ, so the re-declare conflicts instead of \
         no-oping on a default-expanded form ({body})"
    );

    // The stored row still echoes `{}`: the refused re-declare wrote nothing.
    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    let stored = listed["rules"]
        .as_array()
        .expect("the rule rows")
        .iter()
        .find(|row| row["ruleKey"] == json!("claim-reference-authored"))
        .expect("the rule is listed");
    assert_eq!(
        stored["params"],
        json!({}),
        "E1-3: the stored authored form is unmoved"
    );
}

/// E1-4/H1c — `counts` describes the **wiki**, never the filter: the same wiki
/// read with `includeRetired=false` and then `=true` serves **identical** counts,
/// and the arrays differ only in length.
#[tokio::test]
async fn e1_4_the_counts_are_the_wikis_not_the_filters() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let cell = "e1_4_the_counts_are_the_wikis_not_the_filters";

    for key in ["counts-rule-a", "counts-rule-b"] {
        let (status, body) = declare_fact_grounded_rule(&client, &base, &wiki, key, 1).await;
        assert_eq!(status, 200, "{body}");
    }
    let (status, body) = retire_rule(
        &client,
        &base,
        &wiki,
        "counts-rule-a",
        "user:alice",
        authorship(),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    for fact in ["alpha", "beta"] {
        let (status, body) = declare_waiver(
            &client,
            &base,
            &wiki,
            waiver_args(
                &wiki,
                "counts-rule-b",
                fact_subject(&wiki, fact),
                "accepted",
            ),
        )
        .await;
        assert_eq!(status, 200, "{body}");
    }
    let (status, body) = retire_waiver(
        &client,
        &base,
        &wiki,
        "counts-rule-b",
        fact_subject(&wiki, "alpha"),
        "user:alice",
        authorship(),
    )
    .await;
    assert_eq!(status, 200, "{body}");

    // Rules: the counts are the wiki's two rows either way; only the array moves.
    let (status, live_page) = list_rules(&client, &base, &wiki, "").await;
    assert_eq!(status, 200, "{live_page}");
    let (status, all_page) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{all_page}");
    for key in ["live", "retired", "total", "cap"] {
        assert_eq!(
            live_page["counts"][key], all_page["counts"][key],
            "E1-4: `counts.{key}` is unmoved by `includeRetired` ({live_page} / {all_page})"
        );
    }
    assert_eq!(
        live_page["counts"],
        json!({"live": 1, "retired": 1, "cap": 32, "total": 2}),
        "E1-4/§5.3: the rule counts ({cell})"
    );
    assert_eq!(
        live_page["rules"].as_array().map(Vec::len),
        Some(1),
        "§5.3: `includeRetired` defaults to false"
    );
    assert_eq!(
        all_page["rules"].as_array().map(Vec::len),
        Some(2),
        "E1-4: the filter moves the ARRAY"
    );

    // Waivers: the same rule on the second list.
    let (status, live_page) = list_waivers(&client, &base, &wiki, "").await;
    assert_eq!(status, 200, "{live_page}");
    let (status, all_page) = list_waivers(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{all_page}");
    for key in ["live", "retired", "total"] {
        assert_eq!(
            live_page["counts"][key], all_page["counts"][key],
            "E1-4: `counts.{key}` is unmoved by `includeRetired` ({live_page} / {all_page})"
        );
    }
    assert_eq!(
        live_page["counts"],
        json!({"live": 1, "retired": 1, "total": 2}),
        "E1-4/§5.6: the waiver counts ({cell})"
    );
    assert_eq!(live_page["waivers"].as_array().map(Vec::len), Some(1));
    assert_eq!(all_page["waivers"].as_array().map(Vec::len), Some(2));
}

/// E1-5/H1d — **no subject-domain validation**: a waiver for a node that is not
/// live, for a **deleted** fact, and for a subject whose arm differs from the
/// rule's all declare `200` and list live. Never a 400/404 — an acceptance must
/// be declarable *ahead of* the thing it accepts.
#[tokio::test]
async fn e1_5_a_waiver_needs_no_subject_domain_validation() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let cell = "e1_5_a_waiver_needs_no_subject_domain_validation";
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200, "{body}");

    // A fact that is created and then deleted, so its subject is genuinely gone.
    let (status, body) =
        create_fact(&client, &base, &wiki, &doc, Some("n2"), "license", &["n1"]).await;
    assert_eq!(status, 200, "{body}");
    let delete = envelope(
        "deleteFact",
        json!({
            "caller": "user:alice",
            "authorship": authorship(),
            "wikiId": wiki,
            "factKey": "license",
        }),
    );
    let (status, body) = post_json(&client, &base, "/graph/facts/license/delete", &delete).await;
    assert_eq!(status, 200, "the fact is deleted: {body}");

    // Drop `n2` from the document, so that node subject is genuinely not live.
    let (status, body) = set_graph(&client, &base, &doc, &["n1"], 1).await;
    assert_eq!(status, 200, "the rewrite drops n2: {body}");

    // The rule is on the FACT arm, so a node subject is arm-mismatched.
    let (status, body) =
        declare_fact_grounded_rule(&client, &base, &wiki, "fact-grounded-by-3", 3).await;
    assert_eq!(status, 200, "{body}");

    // (a) a node subject that is no longer live (the rewrite dropped `n2`).
    // (b) the deleted fact. (c) an arm-mismatched node subject for a fact rule.
    let subjects = [
        node_subject(&doc, "n2"),
        fact_subject(&wiki, "license"),
        node_subject(&doc, "n1"),
    ];
    for subject in &subjects {
        let (status, body) = declare_waiver(
            &client,
            &base,
            &wiki,
            waiver_args(&wiki, "fact-grounded-by-3", subject.clone(), "accepted"),
        )
        .await;
        assert_eq!(
            status, 200,
            "E1-5: a waiver is identity-addressed — no subject-domain check, so \
             `{subject}` is accepted and inert: {body}"
        );
        commit_token(&body, cell);
        assert_eq!(
            result_of(&body, cell)["retiredAt"],
            Value::Null,
            "E1-5: the acceptance is a live row"
        );
    }

    let (status, listed) = list_waivers(&client, &base, &wiki, "").await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        listed["counts"]["live"],
        json!(3),
        "E1-5: all three waivers list live ({listed})"
    );
}

/// E1-6/H1f — the refusal's **placement**, asserted in both directions: an
/// engine refusal carries `payload.error.code` and **no** root `code`; a
/// transport refusal (a malformed body) is the top-level `{code, message}` and
/// has **no** `payload.error`.
#[tokio::test]
async fn e1_6_the_refusal_placement_both_directions() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let path = format!("/wikis/{wiki}/rules");

    // Engine: the record's own validation refusal, inside the F2 envelope.
    let (status, body) = declare_rule(
        &client,
        &base,
        &wiki,
        rule_args(&wiki, "no-such-kind", fact_arm(), "exists", json!({})),
    )
    .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(
        body.pointer("/payload/error/code").and_then(Value::as_str),
        Some("validation_error"),
        "E1-6: an engine refusal sits at `payload.error.code` ({body})"
    );
    assert!(
        body.get("code").is_none() && body.get("error").is_none(),
        "E1-6: and NOT at the root ({body})"
    );
    assert_eq!(
        body.pointer("/payload/method").and_then(Value::as_str),
        Some("declareRule"),
        "E1-6: the envelope names the route's method ({body})"
    );

    // Transport: the same route, a body that is not JSON at all.
    let (status, body) = post_raw(&client, &base, &path, "{not json").await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(
        body.get("code").and_then(Value::as_str),
        Some("invalid_json"),
        "E1-6: a transport refusal is the top-level `code` ({body})"
    );
    assert!(
        body.pointer("/payload/error").is_none() && body.get("error").is_none(),
        "E1-6: and carries no envelope error ({body})"
    );
    assert_eq!(
        keys(&body),
        vec!["code".to_string(), "message".to_string()],
        "E1-6: the transport body is exactly {{code, message}} ({body})"
    );
}

/// L2 — a method/route **mismatch** is refused by the route, and the refusal's
/// envelope echoes the **route's** method, never the declared one.
#[tokio::test]
async fn l2_a_method_route_mismatch_names_the_routes_method() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let cell = "l2_a_method_route_mismatch_names_the_routes_method";

    // `retireRule` args on the declare route: well-formed args for another
    // method, so the decode succeeds and the mismatch is what is refused.
    let (status, body) = post_json(
        &client,
        &base,
        &format!("/wikis/{wiki}/rules"),
        &envelope(
            "retireRule",
            json!({"caller": "user:alice", "wikiId": wiki, "authorship": authorship()}),
        ),
    )
    .await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);
    assert_eq!(
        body.pointer("/payload/method").and_then(Value::as_str),
        Some("declareRule"),
        "L2: the refusal echoes the ROUTE's method, not the declared one ({body})"
    );
    assert!(
        engine_message(&body).contains("does not match the route"),
        "L2: the message names the mismatch ({body})"
    );

    // The same on a different route: `declareWaiver` args on the retire route.
    let (status, body) = post_json(
        &client,
        &base,
        &format!("/wikis/{wiki}/waivers/retire"),
        &envelope(
            "declareWaiver",
            waiver_args(&wiki, "k", fact_subject(&wiki, "license"), "accepted"),
        ),
    )
    .await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);
    assert_eq!(
        body.pointer("/payload/method").and_then(Value::as_str),
        Some("retireWaiver"),
        "L2: the route's method, again ({body})"
    );
}

/// M4 — `params` is an **object** (§4.1): an **omitted** `params` decodes to `{}`
/// and is stored/served as `{}`, and an explicit `params:null` is accepted as
/// `{}` too, so the two are one authored form for the idempotency branch.
#[tokio::test]
async fn m4_an_omitted_params_serves_an_empty_object() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let cell = "m4_an_omitted_params_serves_an_empty_object";

    // `reference_state` on the fact arm needs no param, so omitting the key
    // altogether is a legal declare.
    let mut args = rule_args(
        &wiki,
        "omitted-params",
        fact_arm(),
        "reference_state",
        json!({}),
    );
    assert!(
        args.as_object_mut()
            .expect("args object")
            .remove("params")
            .is_some(),
        "the fixture carries a params key to omit"
    );
    let (status, body) = declare_rule(&client, &base, &wiki, args.clone()).await;
    assert_eq!(status, 200, "{body}");
    let view = result_of(&body, cell);
    assert_eq!(
        view["params"],
        json!({}),
        "M4: an omitted params is an OBJECT — `{{}}`, never `null` ({view})"
    );
    assert_eq!(
        keys(&view["params"]),
        Vec::<String>::new(),
        "M4: and it carries no materialised default"
    );

    // The stored row agrees.
    let (status, listed) = list_rules(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(status, 200, "{listed}");
    let stored = listed["rules"]
        .as_array()
        .expect("the rule rows")
        .iter()
        .find(|row| row["ruleKey"] == json!("omitted-params"))
        .expect("the rule is listed");
    assert_eq!(
        stored["params"],
        json!({}),
        "M4: the stored column is `{{}}`"
    );

    // An explicit `null` is the same authored form: the decode normalises it to
    // `{}` before the content hash, so the identical re-declare is a no-op.
    let mut explicit_null = args;
    explicit_null["params"] = Value::Null;
    let (status, body) = declare_rule(&client, &base, &wiki, explicit_null).await;
    assert_eq!(status, 200, "{body}");
    assert_applied_false(&body, cell);
    assert_eq!(
        result_of(&body, cell),
        view,
        "M4: `params:null` and an omitted `params` are ONE authored form"
    );
}

/// M1/§4.8 (cell 30j) — the **corrupt** state: two LIVE rows for one waiver
/// identity. Only a store written outside the engine can hold that (the declare
/// path answers `applied:false` or 409), so it is seeded through the
/// `#[doc(hidden)]` test seam. Pinned: `integrity.duplicateKeys == 1`, the list
/// serves **one** row per identity (so a corrupt pair cannot double-count), and
/// the winner is the **lowest-`createdAt`** live row — the row an identical
/// re-declare answers `applied:false` with.
#[test]
fn m1_a_corrupt_live_waiver_pair_is_counted_and_the_oldest_wins() {
    use gnosis::relate::should::parse_subject;
    use gnosis::relate::{NewWaiver, RelateStore, ShouldWriteOutcome};

    let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
    let wiki = store
        .create_wiki("Corrupt Pair")
        .expect("create wiki")
        .wiki_id;
    // The declared subject (the wire shape the record layer parses) and the
    // parsed identity the seam seeds.
    let subject = json!({"subjectKind": "fact", "wikiId": wiki, "factKey": "license"});
    let identity = parse_subject(&subject).expect("the subject parses");
    let reason = "accepted gap";
    let rule_key = "corrupt-rule";

    // Generation 1 through the engine.
    let first = match store
        .declare_should_waiver(
            &wiki,
            &NewWaiver {
                rule_key: rule_key.to_string(),
                subject: subject.clone(),
                reason: reason.to_string(),
                caller: "user:alice".to_string(),
                authorship: gnosis::Authorship {
                    source: gnosis::AuthorshipSource::Human,
                    authority: gnosis::Authority::HumanSenior,
                },
            },
        )
        .expect("the declare lands")
    {
        ShouldWriteOutcome::Applied { record, .. } => record,
        other => panic!("the first declare applies, got {other:?}"),
    };

    // The hand-edited second live row: an identity-identical row with an OLDER
    // `createdAt`, so the §4.8 winner (lowest createdAt) is unambiguous.
    let oldest = "2000-01-01T00:00:00.000000000Z";
    store
        .seed_should_waiver_row_for_test(&wiki, rule_key, &identity, reason, oldest)
        .expect("the corrupt row is seeded");

    // §4.8: the counter names the identity, the counts count ROWS.
    let page = store
        .list_should_waivers(&wiki, None, false, 50, 0)
        .expect("the list");
    assert_eq!(
        page.integrity.duplicate_keys, 1,
        "§4.8: two live rows for one identity is the one shape that moves duplicateKeys"
    );
    assert_eq!(page.counts.live, 2, "E1-4: `counts` counts rows");
    assert_eq!(page.counts.total, 2);
    assert_eq!(
        page.waivers.len(),
        1,
        "the list serves ONE row per identity — a corrupt pair cannot double-count"
    );
    assert_eq!(
        page.waivers[0].created_at, oldest,
        "§4.8: the winner among live rows is the lowest-`createdAt` one"
    );

    // With `includeRetired` on, the identity still serves its one live winner
    // (there are no tombstones here).
    let page = store
        .list_should_waivers(&wiki, None, true, 50, 0)
        .expect("the list");
    assert_eq!(page.waivers.len(), 1);
    assert_eq!(page.waivers[0].created_at, oldest);

    // The identical re-declare answers `applied:false` with the WINNING row.
    let noop = store
        .declare_should_waiver(
            &wiki,
            &NewWaiver {
                rule_key: rule_key.to_string(),
                subject: subject.clone(),
                reason: reason.to_string(),
                caller: "user:alice".to_string(),
                authorship: gnosis::Authorship {
                    source: gnosis::AuthorshipSource::Human,
                    authority: gnosis::Authority::HumanSenior,
                },
            },
        )
        .expect("the re-declare answers");
    let winner_created_at = match noop {
        ShouldWriteOutcome::Unchanged { record } => record.created_at,
        other => panic!("an identical re-declare is a no-op, got {other:?}"),
    };
    assert_eq!(
        winner_created_at, oldest,
        "§4.8: the no-op answers with the lowest-`createdAt` row, not the newer one"
    );
    assert_ne!(
        winner_created_at, first.created_at,
        "the corrupt older row is the winner even though it was written second"
    );
}

/// M3 — the `/changes` boundary: a rule/waiver declare **and** retire writes no
/// journal row, so the feed's cursor does not move, no `change` frame names a
/// should record, and the closed `kind` set stays **21**.
#[tokio::test]
async fn m3_no_should_record_reaches_the_change_feed() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base).await;
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["n1"], 0).await;
    assert_eq!(status, 200, "{body}");

    let before = read_change_feed(&client, &base).await;
    assert!(
        !before.kinds.is_empty(),
        "M3: the setup's own writes (wiki, document, graph) are framed, so the \
         \"no should frame\" assertion below is not vacuous"
    );

    // A rule declared and retired, a waiver declared and retired — four applied
    // writes on the record routes.
    let (status, body) = declare_fact_grounded_rule(&client, &base, &wiki, "feed-rule", 1).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = declare_waiver(
        &client,
        &base,
        &wiki,
        waiver_args(
            &wiki,
            "feed-rule",
            fact_subject(&wiki, "license"),
            "accepted",
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = retire_rule(
        &client,
        &base,
        &wiki,
        "feed-rule",
        "user:alice",
        authorship(),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = retire_waiver(
        &client,
        &base,
        &wiki,
        "feed-rule",
        fact_subject(&wiki, "license"),
        "user:alice",
        authorship(),
    )
    .await;
    assert_eq!(status, 200, "{body}");

    let after = read_change_feed(&client, &base).await;
    assert_eq!(
        after.cursor, before.cursor,
        "M3/§5.1: the four record writes append NO journal row — the cursor is unmoved"
    );
    assert_eq!(
        after.kinds, before.kinds,
        "M3: the framed tail is unchanged, so no should record was framed"
    );
    assert_eq!(
        closed_change_kinds().len(),
        21,
        "M3/E1-10: the closed `/changes` kind set stays 21 (this unit adds no kind)"
    );
    for kind in &after.kinds {
        assert!(
            closed_change_kinds().contains(&kind.as_str()),
            "M3: `{kind}` is outside the closed 21-token set"
        );
        let lowered = kind.to_ascii_lowercase();
        assert!(
            !["rule", "waiver", "should"]
                .iter()
                .any(|n| lowered.contains(n)),
            "M3: no frame names a should record, got `{kind}`"
        );
    }
}

/// The closed `/changes` `kind` set, for M3's census pin. This is the same
/// 21-token literal `tests/props_er01.rs`'s census carries (the contract's 20 +
/// `delete_fact`); the unit-1 record routes add none.
fn closed_change_kinds() -> Vec<&'static str> {
    vec![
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
    ]
}

/// One read of `GET /changes`: the cursor frame's cursor and every `change`
/// frame's `kind`.
///
/// The feed is a **subscription** that never ends, so the read is bounded on the
/// frame stream itself (the unit-2 idiom): the retained tail is framed eagerly on
/// connect, so the read stops as soon as the bytes received end on a frame
/// boundary (`\n\n`) and the connection is dropped. It deliberately does **not**
/// wait for an idle gap — a 300 ms timeout is a scheduler-bound truncation on a
/// loaded box, the mechanism behind the one unreproduced `69/1` run
/// (`docs/defects.md`, `SHOULD-P5`).
struct FeedRead {
    cursor: String,
    kinds: Vec<String>,
}

async fn read_change_feed(client: &reqwest::Client, base: &str) -> FeedRead {
    use futures::StreamExt;
    let response = client
        .get(format!("{base}/changes"))
        .send()
        .await
        .expect("GET /changes");
    assert_eq!(response.status().as_u16(), 200, "the feed is admitted");
    let mut stream = response.bytes_stream();
    let mut body = String::new();
    while !body.ends_with("\n\n") {
        let chunk = tokio::time::timeout(Duration::from_secs(10), stream.next())
            .await
            .expect("the feed frames its retained tail within the deadline")
            .expect("the feed yields a chunk")
            .expect("the chunk is bytes");
        body.push_str(&String::from_utf8_lossy(&chunk));
    }
    drop(stream);

    let mut cursor = String::new();
    let mut kinds = Vec::new();
    for frame in body.split("\n\n").filter(|frame| !frame.trim().is_empty()) {
        let data = frame
            .lines()
            .find_map(|line| line.strip_prefix("data: "))
            .unwrap_or_else(|| panic!("every frame carries a data line, got {frame:?}"));
        let value: Value =
            serde_json::from_str(data).unwrap_or_else(|e| panic!("frame JSON {data:?}: {e}"));
        match value["type"].as_str() {
            Some("cursor") => {
                cursor = value["cursor"]
                    .as_str()
                    .expect("the cursor frame carries a cursor")
                    .to_string();
            }
            Some("change") => kinds.push(
                value["kind"]
                    .as_str()
                    .expect("a change frame carries its kind")
                    .to_string(),
            ),
            other => panic!("unexpected frame type {other:?}"),
        }
    }
    assert!(
        !cursor.is_empty(),
        "§3.6: the cursor frame precedes every change frame"
    );
    FeedRead { cursor, kinds }
}
