//! O2 — the live `POST /ontology/types` transport round-trip.
//!
//! Derived from `docs/specs/ontology-surface-spec.md` §3.1 row 24, §3.2/§3.3
//! (the F2 envelope over the authenticated transport), §3.4 (the applied vs
//! no-op envelope shapes) and §3.5 (the validation matrix). This target spawns
//! the real `gnosis-server` and asserts the **route's** envelopes, so a handler
//! that used the wrong shape cannot pass on the codec tests alone. The broader
//! O6 `live_ontology_roundtrip` (annotate + status) remains O6's.

use std::io::BufRead;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde_json::Value;

const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

fn read_hand_over_line(child: &mut Child) -> String {
    let stdout = child
        .stdout
        .take()
        .expect("the child's stdout must be piped");
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    loop {
        line.clear();
        let read = reader
            .read_line(&mut line)
            .expect("read the child's stdout");
        assert_ne!(read, 0, "the child closed stdout before its hand-over line");
        if let Some(token) = line.strip_prefix(FRAME_PREFIX) {
            return token.trim_end_matches('\n').to_string();
        }
    }
}

struct ServerGuard(Child);
impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

async fn spawn_server() -> (ServerGuard, String, String) {
    let port = free_port();
    #[allow(clippy::zombie_processes)]
    let mut child = Command::new(SERVER_BIN)
        .arg("--port")
        .arg(port.to_string())
        .env_remove("GNOSIS_SERVER_STORE_PATH")
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn gnosis-server");
    let base = format!("http://127.0.0.1:{port}");
    let token = read_hand_over_line(&mut child);
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
            .expect("a valid bearer header"),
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
                return (ServerGuard(child), base, token);
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("gnosis-server did not become ready on {base}");
}

fn envelope(method: &str, args: Value) -> Value {
    serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": { "method": method, "args": args }
    })
}

async fn post(client: &reqwest::Client, base: &str, body: &Value) -> (u16, Value) {
    let resp = client
        .post(format!("{base}/ontology/types"))
        .json(body)
        .send()
        .await
        .expect("POST /ontology/types");
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    let json: Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("the response must be JSON ({e}): {text}"));
    (status, json)
}

/// A valid declaration applies (token-carrying shape, version 1); an identical
/// redeclaration is the read-only no-op shape (no token, `applied:false`, no
/// version bump); a reserved name is `400 validation_error`; an absent `caller`
/// is `400 invalid_envelope`; an unknown method is the closed `422`. `GET
/// /ontology` serves the declared type.
#[tokio::test]
async fn live_ontology_declaration_round_trip() {
    let (guard, base, _token) = spawn_server().await;
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(&format!("Bearer {_token}"))
            .expect("a valid bearer header"),
    );
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .expect("build the transport client");

    let wiki = seed_wiki(&client, &base, "W").await;

    // A fresh registry, read over the authenticated GET (plain JSON, no envelope).
    let resp = client
        .get(format!("{base}/ontology"))
        .send()
        .await
        .expect("GET /ontology");
    assert_eq!(resp.status().as_u16(), 200);
    let before: Value = resp.json().await.expect("the registry body");
    assert_eq!(before["version"], 0, "§6.1: a fresh registry is version 0");

    // A valid new node type: the mutating envelope with resultVersion 2 and a
    // decimal commitToken.
    let (status, applied) = post(
        &client,
        &base,
        &envelope(
            "declareOntologyType",
            serde_json::json!({ "caller": "shell:user:alice", "wikiId": wiki, "entity": "node", "name": "Person" }),
        ),
    )
    .await;
    assert_eq!(status, 200, "a valid declaration is 200: {applied}");
    let payload = applied["payload"].as_object().expect("payload object");
    assert_eq!(
        payload.get("method").and_then(|v| v.as_str()),
        Some("declareOntologyType")
    );
    assert_eq!(
        payload.get("resultVersion").and_then(|v| v.as_u64()),
        Some(2),
        "§3.4: the applied shape carries resultVersion 2"
    );
    let token = payload
        .get("commitToken")
        .and_then(|v| v.as_str())
        .expect("§3.4: the applied shape carries a commitToken");
    assert!(
        !token.is_empty() && token.chars().all(|c| c.is_ascii_digit()),
        "§3.2: the token is a decimal string, got {token:?}"
    );
    assert_eq!(payload["result"]["name"], "Person");
    assert_eq!(payload["result"]["entity"], "node");

    let resp = client
        .get(format!("{base}/ontology"))
        .send()
        .await
        .expect("GET /ontology");
    let after: Value = resp.json().await.expect("the registry body");
    assert_eq!(
        after["version"], 1,
        "§6.1: one accepted declaration bumps the version"
    );
    assert_eq!(after["counts"]["nodeTypes"], 1);
    assert_eq!(after["nodeTypes"][0]["name"], "Person");
    assert_eq!(after["versions"].as_array().map(|a| a.len()), Some(1));
    assert_eq!(after["versions"][0]["op"], "add");

    // The identical redeclaration: the read-only shape, no token, applied:false.
    let (status, noop) = post(
        &client,
        &base,
        &envelope(
            "declareOntologyType",
            serde_json::json!({ "caller": "shell:user:alice", "wikiId": wiki, "entity": "node", "name": "Person" }),
        ),
    )
    .await;
    assert_eq!(status, 200, "an identical redeclaration is 200: {noop}");
    let payload = noop["payload"].as_object().expect("payload object");
    assert!(
        !payload.contains_key("resultVersion"),
        "§3.4: a no-op carries no resultVersion"
    );
    assert!(
        !payload.contains_key("commitToken"),
        "§3.4: a no-op carries no commitToken"
    );
    assert_eq!(
        payload.get("applied").and_then(|v| v.as_bool()),
        Some(false)
    );
    let resp = client
        .get(format!("{base}/ontology"))
        .send()
        .await
        .expect("GET /ontology");
    let after_noop: Value = resp.json().await.expect("the registry body");
    assert_eq!(
        after_noop["version"], 1,
        "§3.4: the no-op does not bump the version"
    );

    // A reserved name is 400 validation_error.
    let (status, reserved) = post(
        &client,
        &base,
        &envelope(
            "declareOntologyType",
            serde_json::json!({ "caller": "shell:user:alice", "wikiId": wiki, "entity": "node", "name": "Content" }),
        ),
    )
    .await;
    assert_eq!(status, 400, "§3.5: a reserved name is 400: {reserved}");
    assert_eq!(reserved["payload"]["error"]["code"], "validation_error");

    // A bad entity is 400 validation_error (not invalid_envelope).
    let (status, bad_entity) = post(
        &client,
        &base,
        &envelope(
            "declareOntologyType",
            serde_json::json!({ "caller": "shell:user:alice", "wikiId": wiki, "entity": "widget", "name": "Person" }),
        ),
    )
    .await;
    assert_eq!(status, 400, "§3.5: a bad entity is 400: {bad_entity}");
    assert_eq!(bad_entity["payload"]["error"]["code"], "validation_error");

    // An absent caller is 400 invalid_envelope.
    let (status, no_caller) = post(
        &client,
        &base,
        &envelope(
            "declareOntologyType",
            serde_json::json!({ "entity": "node", "name": "Person" }),
        ),
    )
    .await;
    assert_eq!(status, 400, "§3.2: an absent caller is 400: {no_caller}");
    assert_eq!(no_caller["code"], "invalid_envelope");

    // An unknown method is the closed 422.
    let (status, unknown) = post(
        &client,
        &base,
        &envelope("declareSomething", serde_json::json!({ "caller": "c" })),
    )
    .await;
    assert_eq!(
        status, 422,
        "§3.2: an unknown method is the closed decode outcome: {unknown}"
    );
    assert_eq!(unknown["code"], "unknown_method");

    drop(guard);
}

// ---------------------------------------------------------------------------
// O3 — properties + instance write/read over the live transport
// ---------------------------------------------------------------------------

async fn post_json(client: &reqwest::Client, base: &str, path: &str, body: &Value) -> (u16, Value) {
    let resp = client
        .post(format!("{base}{path}"))
        .json(body)
        .send()
        .await
        .unwrap_or_else(|e| panic!("POST {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    let json: Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("{path} must return JSON ({e}): {text}"));
    (status, json)
}

async fn crud(
    client: &reqwest::Client,
    base: &str,
    path: &str,
    method: &str,
    args: Value,
) -> (u16, Value) {
    post_json(client, base, path, &envelope(method, args)).await
}

/// O3 — declare a type + property, annotate a real node, read the instance
/// page, then genuinely rewrite the document and confirm the annotation
/// survives; undeclared/refused writes return no token.
#[tokio::test]
async fn live_ontology_property_and_instance_round_trip() {
    let (guard, base, token) = spawn_server().await;
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
            .expect("a valid bearer header"),
    );
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .expect("build the transport client");

    // createWiki → createDocument → updateDocument with one node.
    let (status, wiki) = crud(
        &client,
        &base,
        "/wikis",
        "createWiki",
        serde_json::json!({ "caller": "shell:user:alice", "name": "W" }),
    )
    .await;
    assert_eq!(status, 200, "createWiki: {wiki}");
    let wiki_id = wiki["payload"]["result"]["wiki_id"]
        .as_str()
        .unwrap()
        .to_string();
    let (status, doc) = crud(
        &client,
        &base,
        "/documents",
        "createDocument",
        serde_json::json!({
            "caller": "shell:user:alice",
            "wikiId": wiki_id,
            "body": { "title": "T", "tags": [], "author": "alice" }
        }),
    )
    .await;
    assert_eq!(status, 200, "createDocument: {doc}");
    let doc_id = doc["payload"]["result"]["document_id"]
        .as_str()
        .unwrap()
        .to_string();
    let graph = serde_json::json!({
        "nodes": [{
            "document_id": doc_id,
            "node_id": "n1",
            "kind": "Content",
            "value": "v",
            "fact_key": null,
            "target": null
        }],
        "edges": [
            { "source": [doc_id, "ROOT"], "target": [doc_id, "n1"], "kind": "DocHead", "state": null, "cross_wiki": false, "relation_type": null },
            { "source": [doc_id, "n1"], "target": [doc_id, "END"], "kind": "DocEnd", "state": null, "cross_wiki": false, "relation_type": null }
        ]
    });
    let (status, updated) = crud(
        &client,
        &base,
        &format!("/documents/{doc_id}/update"),
        "updateDocument",
        serde_json::json!({
            "caller": "shell:user:alice",
            "documentId": doc_id,
            "body": { "base_revision": 0, "graph": graph, "title": null, "tags": null }
        }),
    )
    .await;
    assert_eq!(status, 200, "updateDocument: {updated}");

    // Type + property declarations, each the token-carrying shape.
    let (status, type_env) = crud(
        &client,
        &base,
        "/ontology/types",
        "declareOntologyType",
        serde_json::json!({ "caller": "c", "wikiId": wiki_id, "entity": "node", "name": "Person" }),
    )
    .await;
    assert_eq!(status, 200, "declareOntologyType: {type_env}");
    let (status, property_env) = crud(
        &client,
        &base,
        "/ontology/properties",
        "declareOntologyProperty",
        serde_json::json!({
            "caller": "c", "wikiId": wiki_id, "entity": "node", "type": "Person",
            "name": "email", "valueType": "string", "required": true, "default": null
        }),
    )
    .await;
    assert_eq!(status, 200, "declareOntologyProperty: {property_env}");
    let property_token = property_env["payload"]["commitToken"]
        .as_str()
        .expect("the property declaration carries a token");
    assert!(property_token.chars().all(|c| c.is_ascii_digit()));

    let (status, instance_env) = crud(
        &client,
        &base,
        "/ontology/instances",
        "assignOntologyInstance",
        serde_json::json!({
            "caller": "c", "entity": "node", "type": "Person",
            "documentId": doc_id, "nodeId": "n1",
            "properties": { "email": "a@b" }
        }),
    )
    .await;
    assert_eq!(status, 200, "assignOntologyInstance: {instance_env}");
    assert_eq!(instance_env["payload"]["resultVersion"], 2);
    let token = instance_env["payload"]["commitToken"]
        .as_str()
        .expect("the instance write carries a token");
    assert!(token.chars().all(|c| c.is_ascii_digit()));
    assert_eq!(instance_env["payload"]["result"]["type"], "Person");
    assert_eq!(
        instance_env["payload"]["result"]["properties"]["email"],
        "a@b"
    );

    // A refused write: undeclared property → 400 validation_error, no token.
    let (status, refused) = crud(
        &client,
        &base,
        "/ontology/instances",
        "assignOntologyInstance",
        serde_json::json!({
            "caller": "c", "entity": "node", "type": "Person",
            "documentId": doc_id, "nodeId": "n1",
            "properties": { "undeclared": "x" }
        }),
    )
    .await;
    assert_eq!(status, 400, "undeclared property: {refused}");
    assert_eq!(refused["payload"]["error"]["code"], "validation_error");
    assert!(
        refused["payload"].get("commitToken").is_none(),
        "a refusal carries no token"
    );

    // GET /ontology/instances page shape and projection.
    let resp = client
        .get(format!("{base}/ontology/instances"))
        .query(&[
            ("wikiId", wiki_id.as_str()),
            ("type", "Person"),
            ("page", "1"),
            ("pageSize", "20"),
        ])
        .send()
        .await
        .expect("GET /ontology/instances");
    assert_eq!(resp.status().as_u16(), 200);
    let page: Value = resp.json().await.expect("the instance page");
    assert_eq!(page["total"], 1);
    assert_eq!(page["page"], 1);
    assert_eq!(page["pageSize"], 20);
    assert_eq!(page["items"][0]["identity"]["documentId"], doc_id);
    assert_eq!(page["items"][0]["identity"]["nodeId"], "n1");
    assert_eq!(page["items"][0]["properties"]["email"], "a@b");

    // Genuinely rewrite the document (new node value + a second node), then
    // confirm the annotation survived the :N delete/recreate.
    let graph2 = serde_json::json!({
        "nodes": [
            { "document_id": doc_id, "node_id": "n1", "kind": "Content", "value": "rewritten", "fact_key": null, "target": null },
            { "document_id": doc_id, "node_id": "n2", "kind": "Content", "value": "new", "fact_key": null, "target": null }
        ],
        "edges": [
            { "source": [doc_id, "ROOT"], "target": [doc_id, "n1"], "kind": "DocHead", "state": null, "cross_wiki": false, "relation_type": null },
            { "source": [doc_id, "n1"], "target": [doc_id, "END"], "kind": "DocEnd", "state": null, "cross_wiki": false, "relation_type": null }
        ]
    });
    let (status, rewritten) = crud(
        &client,
        &base,
        &format!("/documents/{doc_id}/update"),
        "updateDocument",
        serde_json::json!({
            "caller": "shell:user:alice",
            "documentId": doc_id,
            "body": { "base_revision": 1, "graph": graph2, "title": null, "tags": null }
        }),
    )
    .await;
    assert_eq!(status, 200, "rewrite: {rewritten}");
    assert_eq!(rewritten["payload"]["result"]["revision"], 2);

    let resp = client
        .get(format!("{base}/ontology/instances"))
        .query(&[("wikiId", wiki_id.as_str()), ("type", "Person")])
        .send()
        .await
        .expect("GET /ontology/instances after rewrite");
    let page: Value = resp.json().await.expect("the instance page");
    assert_eq!(page["total"], 1, "the annotation survives the rewrite");
    assert_eq!(page["items"][0]["properties"]["email"], "a@b");

    // GET /ontology projects the property declaration and its count.
    let registry: Value = client
        .get(format!("{base}/ontology"))
        .send()
        .await
        .expect("GET /ontology")
        .json()
        .await
        .expect("the registry body");
    assert_eq!(registry["counts"]["properties"], 1);
    assert_eq!(registry["properties"][0]["type"], "Person");
    assert_eq!(registry["properties"][0]["valueType"], "string");

    drop(guard);
}

/// **L2 (B3, 2026-12-18) — the live route at `page=u64::MAX`.** The overflowed
/// page is a **200 with the empty page and the real total**, never a 502 from a
/// wrapped `SKIP`. The store-level boundary is pinned in
/// `tests/ontology_surface_conformance.rs`; this leg pins the route + status.
#[tokio::test]
async fn live_instance_page_at_u64_max_is_200_and_empty() {
    let (guard, base, token) = spawn_server().await;
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
            .expect("a valid bearer header"),
    );
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .expect("build the transport client");

    let (wiki_id, doc_id) = seed_document(&client, &base, &["n1"]).await;
    let (status, type_env) = crud(
        &client,
        &base,
        "/ontology/types",
        "declareOntologyType",
        serde_json::json!({ "caller": "c", "wikiId": wiki_id, "entity": "node", "name": "Person" }),
    )
    .await;
    assert_eq!(status, 200, "declareOntologyType: {type_env}");
    let (status, instance_env) = crud(
        &client,
        &base,
        "/ontology/instances",
        "assignOntologyInstance",
        serde_json::json!({
            "caller": "c", "entity": "node", "type": "Person",
            "documentId": doc_id, "nodeId": "n1", "properties": {}
        }),
    )
    .await;
    assert_eq!(status, 200, "assignOntologyInstance: {instance_env}");

    let resp = client
        .get(format!("{base}/ontology/instances"))
        .query(&[
            ("wikiId", wiki_id.as_str()),
            ("type", "Person"),
            ("page", "18446744073709551615"),
            ("pageSize", "20"),
        ])
        .send()
        .await
        .expect("GET /ontology/instances?page=u64::MAX");
    assert_eq!(
        resp.status().as_u16(),
        200,
        "L2: an overflowed page is the empty page, not a 502"
    );
    let page: Value = resp.json().await.expect("the instance page");
    assert_eq!(page["total"], 1, "the total is the whole set");
    assert_eq!(page["page"], u64::MAX);
    assert_eq!(page["pageSize"], 20);
    assert_eq!(page["items"].as_array().expect("items").len(), 0);

    drop(guard);
}

// ---------------------------------------------------------------------------
// O4 — constraint declaration + enforcement over the live transport
// ---------------------------------------------------------------------------

/// O4 — declare a type/property/constraint over the live transport; the applied
/// branch carries `resultVersion:2` + a decimal token, the redeclaration is the
/// token-less no-op, the registry projects the constraint, and the compiled
/// constraint genuinely refuses a duplicate instance write with 400.
#[tokio::test]
async fn live_ontology_constraint_round_trip() {
    let (guard, base, transport_token) = spawn_server().await;
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(&format!("Bearer {transport_token}"))
            .expect("a valid bearer header"),
    );
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .expect("build the transport client");

    let (_, wiki) = crud(
        &client,
        &base,
        "/wikis",
        "createWiki",
        serde_json::json!({ "caller": "c", "name": "W" }),
    )
    .await;
    let wiki_id = wiki["payload"]["result"]["wiki_id"]
        .as_str()
        .unwrap()
        .to_string();
    let (_, doc) = crud(
        &client,
        &base,
        "/documents",
        "createDocument",
        serde_json::json!({
            "caller": "c", "wikiId": wiki_id,
            "body": { "title": "T", "tags": [], "author": "alice" }
        }),
    )
    .await;
    let doc_id = doc["payload"]["result"]["document_id"]
        .as_str()
        .unwrap()
        .to_string();
    let graph = serde_json::json!({
        "nodes": [
            { "document_id": doc_id, "node_id": "n1", "kind": "Content", "value": "a", "fact_key": null, "target": null },
            { "document_id": doc_id, "node_id": "n2", "kind": "Content", "value": "b", "fact_key": null, "target": null }
        ],
        "edges": [
            { "source": [doc_id, "ROOT"], "target": [doc_id, "n1"], "kind": "DocHead", "state": null, "cross_wiki": false, "relation_type": null },
            { "source": [doc_id, "n2"], "target": [doc_id, "END"], "kind": "DocEnd", "state": null, "cross_wiki": false, "relation_type": null }
        ]
    });
    let (status, updated) = crud(
        &client,
        &base,
        &format!("/documents/{doc_id}/update"),
        "updateDocument",
        serde_json::json!({
            "caller": "c",
            "documentId": doc_id,
            "body": { "base_revision": 0, "graph": graph, "title": null, "tags": null }
        }),
    )
    .await;
    assert_eq!(status, 200, "updateDocument: {updated}");

    for (path, method, args) in [
        (
            "/ontology/types",
            "declareOntologyType",
            serde_json::json!({ "caller": "c", "wikiId": wiki_id, "entity": "node", "name": "Person" }),
        ),
        (
            "/ontology/properties",
            "declareOntologyProperty",
            serde_json::json!({
                "caller": "c", "wikiId": wiki_id, "entity": "node", "type": "Person",
                "name": "email", "valueType": "string", "required": false, "default": null
            }),
        ),
    ] {
        let (status, env) = crud(&client, &base, path, method, args).await;
        assert_eq!(status, 200, "{method}: {env}");
    }

    let constraint_args = serde_json::json!({
        "caller": "c", "wikiId": wiki_id, "entity": "node", "type": "Person",
        "property": "email", "kind": "unique"
    });
    let (status, applied) = crud(
        &client,
        &base,
        "/ontology/constraints",
        "declareOntologyConstraint",
        constraint_args.clone(),
    )
    .await;
    assert_eq!(status, 200, "declareOntologyConstraint: {applied}");
    assert_eq!(applied["payload"]["method"], "declareOntologyConstraint");
    assert_eq!(applied["payload"]["resultVersion"], 2);
    let token = applied["payload"]["commitToken"]
        .as_str()
        .expect("the applied constraint carries a token");
    assert!(token.chars().all(|c| c.is_ascii_digit()));
    assert_eq!(applied["payload"]["result"]["kind"], "unique");
    assert_eq!(
        applied["payload"]["result"]["name"],
        format!(
            "ont_node_{}_Person_email_unique",
            gnosis::ontology::wiki_term(&wiki_id).expect("a wiki term")
        )
    );

    // An identical redeclaration is the read-only no-op shape.
    let (status, noop) = crud(
        &client,
        &base,
        "/ontology/constraints",
        "declareOntologyConstraint",
        constraint_args,
    )
    .await;
    assert_eq!(status, 200, "redeclaration: {noop}");
    assert_eq!(noop["payload"]["applied"], false);
    assert!(noop["payload"].get("commitToken").is_none());
    assert!(noop["payload"].get("resultVersion").is_none());

    // The registry projects the constraint.
    let registry: Value = client
        .get(format!("{base}/ontology"))
        .send()
        .await
        .expect("GET /ontology")
        .json()
        .await
        .expect("the registry body");
    assert_eq!(registry["counts"]["constraints"], 1);
    assert_eq!(registry["constraints"][0]["kind"], "unique");
    assert_eq!(registry["constraints"][0]["property"], "email");

    // The compiled constraint genuinely rejects a duplicate value.
    let write = |node: &str, email: &str| {
        serde_json::json!({
            "caller": "c", "entity": "node", "type": "Person",
            "documentId": doc_id, "nodeId": node,
            "properties": { "email": email }
        })
    };
    let (status, first) = crud(
        &client,
        &base,
        "/ontology/instances",
        "assignOntologyInstance",
        write("n1", "a@b"),
    )
    .await;
    assert_eq!(status, 200, "first instance: {first}");
    let (status, refused) = crud(
        &client,
        &base,
        "/ontology/instances",
        "assignOntologyInstance",
        write("n2", "a@b"),
    )
    .await;
    assert_eq!(status, 400, "duplicate must be refused: {refused}");
    assert_eq!(refused["payload"]["error"]["code"], "validation_error");
    assert!(refused["payload"].get("commitToken").is_none());

    drop(guard);
}

// ---------------------------------------------------------------------------
// O6 — the close-out: the router bijection, the transport boundary, and the
// end-to-end lifecycle (spec §3.1 rows 23–28, §3.3, §6.5, §7 O6)
// ---------------------------------------------------------------------------

/// Create a wiki with one document whose graph carries `nodes` (each a
/// `Content` node) and a well-formed head/tail edge pair. Returns the document
/// id. Shared by the O6 live legs.
async fn seed_wiki(client: &reqwest::Client, base: &str, name: &str) -> String {
    let (status, wiki) = crud(
        client,
        base,
        "/wikis",
        "createWiki",
        serde_json::json!({ "caller": "c", "name": name }),
    )
    .await;
    assert_eq!(status, 200, "createWiki: {wiki}");
    wiki["payload"]["result"]["wiki_id"]
        .as_str()
        .expect("a wiki id")
        .to_string()
}

async fn seed_document(client: &reqwest::Client, base: &str, nodes: &[&str]) -> (String, String) {
    let wiki_id = seed_wiki(client, base, "W").await;
    let (status, doc) = crud(
        client,
        base,
        "/documents",
        "createDocument",
        serde_json::json!({
            "caller": "c", "wikiId": wiki_id,
            "body": { "title": "T", "tags": [], "author": "alice" }
        }),
    )
    .await;
    assert_eq!(status, 200, "createDocument: {doc}");
    let doc_id = doc["payload"]["result"]["document_id"]
        .as_str()
        .expect("a document id")
        .to_string();
    let graph_nodes: Vec<Value> = nodes
        .iter()
        .map(|node| {
            serde_json::json!({
                "document_id": doc_id, "node_id": node, "kind": "Content",
                "value": "v", "fact_key": null, "target": null
            })
        })
        .collect();
    let graph = serde_json::json!({
        "nodes": graph_nodes,
        "edges": [
            { "source": [doc_id, "ROOT"], "target": [doc_id, nodes[0]], "kind": "DocHead", "state": null, "cross_wiki": false, "relation_type": null },
            { "source": [doc_id, nodes[nodes.len() - 1]], "target": [doc_id, "END"], "kind": "DocEnd", "state": null, "cross_wiki": false, "relation_type": null }
        ]
    });
    let (status, updated) = crud(
        client,
        base,
        &format!("/documents/{doc_id}/update"),
        "updateDocument",
        serde_json::json!({
            "caller": "c",
            "documentId": doc_id,
            "body": { "base_revision": 0, "graph": graph, "title": null, "tags": null }
        }),
    )
    .await;
    assert_eq!(status, 200, "updateDocument: {updated}");
    (wiki_id, doc_id)
}

/// A client without the boot token (for the 401 halves).
fn unauthenticated_client() -> reqwest::Client {
    reqwest::Client::builder()
        .build()
        .expect("build the unauthenticated client")
}

/// A client carrying one bearer value (right or deliberately wrong).
fn bearer_client(token: &str) -> reqwest::Client {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
            .expect("a valid bearer header"),
    );
    reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .expect("build the transport client")
}

/// Read the body of a 401 and assert it is the closed transport outcome.
async fn assert_unauthenticated(resp: reqwest::Response, what: &str) {
    assert_eq!(
        resp.status().as_u16(),
        401,
        "§3.3: {what} must require the boot's Bearer token"
    );
    assert_eq!(
        resp.headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("application/json"),
        "§3.3: the transport 401 is plain JSON"
    );
    let body: Value = resp.json().await.expect("the 401 body is JSON");
    assert_eq!(body["code"], "unauthenticated", "the closed transport code");
}

/// §7 O6 `router_registrations_match_the_bijection` — the live `router()` has the
/// 27 registrations, every one of the 30 `(verb, path)` rows is routed, and the
/// A2 discipline's controls hold: a token-less wrong-verb probe is 401 first, a
/// token-carrying one is the route's own 405 (never 404), and an unpinned path is
/// 404 with the token.
#[tokio::test]
async fn router_registrations_match_the_bijection() {
    let (guard, base, token) = spawn_server().await;
    let authed = bearer_client(&token);
    let anon = unauthenticated_client();

    // --- the bin's own `fn router` region (source text, brace-matched) --------
    let bin = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/bin/gnosis_server.rs"),
    )
    .expect("the bin source is readable");
    let start = bin.find("fn router(").expect("the bin has `fn router`");
    let mut depth = 0i32;
    let mut seen_open = false;
    let mut end = start;
    for (offset, ch) in bin[start..].char_indices() {
        if ch == '{' {
            depth += 1;
            seen_open = true;
        } else if ch == '}' {
            depth -= 1;
            if seen_open && depth == 0 {
                end = start + offset + 1;
                break;
            }
        }
    }
    let region = &bin[start..end];
    assert_eq!(
        region.matches(".route(").count(),
        41,
        "§3.1: the live router declares 41 registrations for the 47 rows"
    );

    // --- every row: wrong verb with the token is 405 (never 404), and its own
    // verb is in the `Allow` set; without the token the same probe is 401. ------
    let mut checked = 0;
    for (verb_path, _) in gnosis::route_bijection() {
        let (verb, path) = verb_path.split_once(' ').expect("VERB /path");
        let concrete = path.replace(":id", "x");
        assert!(
            region.contains(&format!("\"{path}\"")),
            "§3.1: the live router must register {path}"
        );

        // PATCH is not a verb on any row, so it is the uniform wrong verb.
        // `GET /engine/status` is the ONE exempt path (by path component), so
        // its token-less probe is routing's own 405, not 401.
        let exempt = path == "/engine/status";
        let resp = anon
            .request(
                reqwest::Method::from_bytes(b"PATCH").expect("a valid method"),
                format!("{base}{concrete}"),
            )
            .send()
            .await
            .unwrap_or_else(|e| panic!("PATCH {concrete}: {e}"));
        assert_eq!(
            resp.status().as_u16(),
            if exempt { 405 } else { 401 },
            "§3.3: {} PATCH {concrete} without a token",
            if exempt {
                "the exempt status path reaches routing"
            } else {
                "auth precedes routing"
            }
        );

        let resp = authed
            .request(
                reqwest::Method::from_bytes(b"PATCH").expect("a valid method"),
                format!("{base}{concrete}"),
            )
            .send()
            .await
            .unwrap_or_else(|e| panic!("PATCH {concrete}: {e}"));
        assert_eq!(
            resp.status().as_u16(),
            405,
            "§3.1/A2 P-IM-38: PATCH {concrete} is a known path with an unmatched method \
             (405, never 404)"
        );
        let allow = resp
            .headers()
            .get(reqwest::header::ALLOW)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_else(|| panic!("a 405 for {concrete} carries `Allow`"))
            .to_ascii_uppercase();
        assert!(
            allow.contains(verb),
            "§3.1: {path} must allow its routed verb {verb}; Allow={allow:?}"
        );
        checked += 1;
    }
    assert_eq!(checked, 47, "§3.1: all 47 rows are routed");

    // --- the closed surface: an unpinned path is 404 with the token ----------
    for path in ["/ontology/nope", "/graph/nope"] {
        let resp = anon
            .post(format!("{base}{path}"))
            .json(&serde_json::json!({}))
            .send()
            .await
            .expect("a token-less probe");
        assert_eq!(resp.status().as_u16(), 401, "§3.3: 401 before 404");
        let resp = authed
            .post(format!("{base}{path}"))
            .json(&serde_json::json!({}))
            .send()
            .await
            .expect("a token-carrying probe");
        assert_eq!(
            resp.status().as_u16(),
            404,
            "§3.1: {path} is unpinned — the surface is closed at the 31 rows"
        );
    }

    drop(guard);
}

/// §7 O6 `ontology_routes_require_the_bearer_token` — each of the six ontology
/// routes answers 401 without a token and with a mis-token, and succeeds (200)
/// with the boot token; the `GET /engine/status` exemption does not apply.
#[tokio::test]
async fn ontology_routes_require_the_bearer_token() {
    let (guard, base, token) = spawn_server().await;
    let authed = bearer_client(&token);
    let anon = unauthenticated_client();
    let wrong = bearer_client("00".repeat(32).as_str());

    let (wiki_id, doc_id) = seed_document(&authed, &base, &["n1"]).await;

    // Land the declarations and the instance with the correct token, so each
    // route has a body that succeeds when replayed.
    let type_body = envelope(
        "declareOntologyType",
        serde_json::json!({ "caller": "c", "wikiId": wiki_id, "entity": "node", "name": "Person" }),
    );
    let property_body = envelope(
        "declareOntologyProperty",
        serde_json::json!({
            "caller": "c", "wikiId": wiki_id, "entity": "node", "type": "Person",
            "name": "email", "valueType": "string", "required": false, "default": null
        }),
    );
    let constraint_body = envelope(
        "declareOntologyConstraint",
        serde_json::json!({
            "caller": "c", "wikiId": wiki_id, "entity": "node", "type": "Person",
            "property": "email", "kind": "unique"
        }),
    );
    let instance_body = envelope(
        "assignOntologyInstance",
        serde_json::json!({
            "caller": "c", "entity": "node", "type": "Person",
            "documentId": doc_id, "nodeId": "n1",
            "properties": { "email": "a@b" }
        }),
    );

    let cases = [
        ("GET", "/ontology", None),
        ("POST", "/ontology/types", Some(type_body.clone())),
        ("POST", "/ontology/properties", Some(property_body.clone())),
        (
            "POST",
            "/ontology/constraints",
            Some(constraint_body.clone()),
        ),
        (
            "GET",
            &format!("/ontology/instances?wikiId={wiki_id}&type=Person&page=1&pageSize=20"),
            None,
        ),
        ("POST", "/ontology/instances", Some(instance_body.clone())),
    ];
    for (verb, path, body) in cases {
        // Land it once with the token (the success half is asserted below).
        let status = {
            let req = if verb == "GET" {
                authed.get(format!("{base}{path}"))
            } else {
                authed
                    .post(format!("{base}{path}"))
                    .json(body.as_ref().expect("a mutating route carries an envelope"))
            };
            req.send()
                .await
                .expect("the token-carrying request")
                .status()
                .as_u16()
        };
        assert_eq!(status, 200, "{verb} {path} with the boot token succeeds");

        // No token, wrong token: both are the closed transport 401.
        assert_unauthenticated(
            if verb == "GET" {
                anon.get(format!("{base}{path}"))
                    .send()
                    .await
                    .expect("a probe")
            } else {
                anon.post(format!("{base}{path}"))
                    .json(body.as_ref().expect("an envelope"))
                    .send()
                    .await
                    .expect("a probe")
            },
            &format!("{verb} {path} (no token)"),
        )
        .await;
        assert_unauthenticated(
            if verb == "GET" {
                wrong
                    .get(format!("{base}{path}"))
                    .send()
                    .await
                    .expect("a probe")
            } else {
                wrong
                    .post(format!("{base}{path}"))
                    .json(body.as_ref().expect("an envelope"))
                    .send()
                    .await
                    .expect("a probe")
            },
            &format!("{verb} {path} (mis-token)"),
        )
        .await;
    }

    drop(guard);
}

/// §7 O6 `live_ontology_roundtrip` — spawn `gnosis-server`, declare a type, a
/// property and a constraint, assign and read an instance, then read
/// `/engine/status` with the additive `ontology` key: the full lifecycle over
/// the real transport.
#[tokio::test]
async fn live_ontology_roundtrip() {
    let (guard, base, token) = spawn_server().await;
    let authed = bearer_client(&token);

    let (wiki_id, doc_id) = seed_document(&authed, &base, &["n1"]).await;

    for (path, method, args) in [
        (
            "/ontology/types",
            "declareOntologyType",
            serde_json::json!({ "caller": "c", "wikiId": wiki_id, "entity": "node", "name": "Person" }),
        ),
        (
            "/ontology/properties",
            "declareOntologyProperty",
            serde_json::json!({
                "caller": "c", "wikiId": wiki_id, "entity": "node", "type": "Person",
                "name": "email", "valueType": "string", "required": false, "default": null
            }),
        ),
        (
            "/ontology/constraints",
            "declareOntologyConstraint",
            serde_json::json!({
                "caller": "c", "wikiId": wiki_id, "entity": "node", "type": "Person",
                "property": "email", "kind": "unique"
            }),
        ),
    ] {
        let (status, env) = crud(&authed, &base, path, method, args).await;
        assert_eq!(status, 200, "{method}: {env}");
        assert_eq!(env["payload"]["resultVersion"], 2, "{method} is a mutation");
        assert!(
            env["payload"]["commitToken"].is_string(),
            "{method} carries a commit token"
        );
    }

    // Assign the instance and read it back out of the paged projection.
    let (status, assigned) = crud(
        &authed,
        &base,
        "/ontology/instances",
        "assignOntologyInstance",
        serde_json::json!({
            "caller": "c", "entity": "node", "type": "Person",
            "documentId": doc_id, "nodeId": "n1",
            "properties": { "email": "a@b" }
        }),
    )
    .await;
    assert_eq!(status, 200, "assignOntologyInstance: {assigned}");
    assert_eq!(assigned["payload"]["result"]["identity"]["nodeId"], "n1");
    assert_eq!(assigned["payload"]["result"]["properties"]["email"], "a@b");

    let page: Value = authed
        .get(format!("{base}/ontology/instances"))
        .query(&[
            ("wikiId", wiki_id.as_str()),
            ("type", "Person"),
            ("page", "1"),
            ("pageSize", "20"),
        ])
        .send()
        .await
        .expect("GET /ontology/instances")
        .json()
        .await
        .expect("the instance page");
    assert_eq!(page["total"], 1, "the declared instance is readable");
    assert_eq!(page["items"][0]["identity"]["documentId"], doc_id);
    assert_eq!(page["items"][0]["identity"]["nodeId"], "n1");
    assert_eq!(page["items"][0]["properties"]["email"], "a@b");

    // The registry read: three declarations **and** the one annotation write bump
    // the wiki's registry version (OW-14/T-OW-49 makes the version the export's
    // second token); the `versions` log stays the declaration log.
    let registry: Value = authed
        .get(format!("{base}/ontology"))
        .send()
        .await
        .expect("GET /ontology")
        .json()
        .await
        .expect("the registry body");
    assert_eq!(
        registry["version"], 4,
        "three accepted declarations plus one annotation write"
    );
    assert_eq!(
        registry["versions"].as_array().map(Vec::len),
        Some(3),
        "the `versions` log stays the declaration log"
    );
    assert_eq!(registry["valid"], true);
    assert_eq!(registry["counts"]["nodeTypes"], 1);
    assert_eq!(registry["counts"]["relationshipTypes"], 0);
    assert_eq!(registry["counts"]["properties"], 1);
    assert_eq!(registry["counts"]["constraints"], 1);

    // §6.5: the additive status key, with the camelCase counts.
    let resp = authed
        .get(format!("{base}/engine/status"))
        .send()
        .await
        .expect("GET /engine/status");
    assert_eq!(resp.status().as_u16(), 200);
    let status: Value = resp.json().await.expect("the HealthReport body");
    assert_eq!(
        status["ontology"],
        serde_json::json!({
            "version": 4,
            "valid": true,
            "counts": {
                "nodeTypes": 1,
                "relationshipTypes": 0,
                "properties": 1,
                "constraints": 1
            },
            "wikis": [{
                "wikiId": wiki_id,
                "version": 4,
                "valid": true,
                "term": gnosis::ontology::wiki_term(&wiki_id).expect("a wiki term"),
                "counts": {
                    "nodeTypes": 1,
                    "relationshipTypes": 0,
                    "properties": 1,
                    "constraints": 1
                }
            }]
        }),
        "§6.5: the status route carries the ontology key"
    );

    // The exempt route is the only token-less one: the ontology read is not.
    assert_unauthenticated(
        unauthenticated_client()
            .get(format!("{base}/ontology"))
            .send()
            .await
            .expect("a token-less ontology read"),
        "GET /ontology",
    )
    .await;
    let token_less_status = unauthenticated_client()
        .get(format!("{base}/engine/status"))
        .send()
        .await
        .expect("a token-less status read");
    assert_eq!(
        token_less_status.status().as_u16(),
        200,
        "§3.3: GET /engine/status is the one exempt route"
    );

    drop(guard);
}
