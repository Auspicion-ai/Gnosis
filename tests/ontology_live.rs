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
            serde_json::json!({ "caller": "shell:user:alice", "entity": "node", "name": "Person" }),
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
            serde_json::json!({ "caller": "shell:user:alice", "entity": "node", "name": "Person" }),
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
            serde_json::json!({ "caller": "shell:user:alice", "entity": "node", "name": "Content" }),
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
            serde_json::json!({ "caller": "shell:user:alice", "entity": "widget", "name": "Person" }),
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
        serde_json::json!({ "caller": "c", "entity": "node", "name": "Person" }),
    )
    .await;
    assert_eq!(status, 200, "declareOntologyType: {type_env}");
    let (status, property_env) = crud(
        &client,
        &base,
        "/ontology/properties",
        "declareOntologyProperty",
        serde_json::json!({
            "caller": "c", "entity": "node", "type": "Person",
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
        .query(&[("type", "Person"), ("page", "1"), ("pageSize", "20")])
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
        .query(&[("type", "Person")])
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
            serde_json::json!({ "caller": "c", "entity": "node", "name": "Person" }),
        ),
        (
            "/ontology/properties",
            "declareOntologyProperty",
            serde_json::json!({
                "caller": "c", "entity": "node", "type": "Person",
                "name": "email", "valueType": "string", "required": false, "default": null
            }),
        ),
    ] {
        let (status, env) = crud(&client, &base, path, method, args).await;
        assert_eq!(status, 200, "{method}: {env}");
    }

    let constraint_args = serde_json::json!({
        "caller": "c", "entity": "node", "type": "Person",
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
        "ont_person_email_unique"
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
