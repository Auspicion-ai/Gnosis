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
