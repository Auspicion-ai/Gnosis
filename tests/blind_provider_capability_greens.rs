//! U13b — the LIVE provider-capability cells (`docs/specs/provider-capability-spec.md`
//! §5's live target).
//!
//! Three cells over a spawned `gnosis-server` with a stub HTTP provider:
//!
//! * **l_cap01** — a wired **constant-vector** provider on a durable boot is
//!   `Degraded`, `vector:false`, `embedding:true`, with the fixed unusable
//!   sentence (the negative control), and the boot's provider-call budget is
//!   **3** (dimension probe 1 + capability probe 2, C-4);
//! * **l_cap02** — that boot refuses the vector and hybrid legs (FS-8, 503),
//!   never a `200` with hits;
//! * **l_cap03** — a **text-derived** provider on a seeded durable store is
//!   `Ready` + `vector:true`, and two query texts return different hit sets
//!   (the false-positive control, `P-TP-14`).
//!
//! `GET /engine/status` is the transport layer's one exempt route, so the
//! status cells need no token; the query cells present the boot's hand-over
//! token.

use std::io::{BufRead, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gnosis::{
    CreateDocumentRequest, DocumentId, Edge, EdgeKind, Graph, Node, NodeId, NodeKind, Store,
    UpdateDocumentRequest, WikiId,
};

const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");
const AUTH_FRAME_PREFIX: &str = "gnosis-server: transport token: ";

// ---------------------------------------------------------------------------
// The stub HTTP provider
// ---------------------------------------------------------------------------

struct Stub {
    port: u16,
    stop: Arc<AtomicBool>,
    embeds: Arc<AtomicUsize>,
}

impl Stub {
    fn start(constant: Option<[f64; 4]>) -> Self {
        Self::start_with(constant.map(|c| c.to_vec()), 4)
    }

    /// D-41 — a text-derived provider at an arbitrary width (the persisted-width
    /// mismatch witness: a 768-wide provider against a 16-wide store).
    fn start_wide(width: usize) -> Self {
        Self::start_with(None, width)
    }

    fn start_with(constant: Option<Vec<f64>>, width: usize) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("stub bind");
        let port = listener.local_addr().expect("addr").port();
        listener.set_nonblocking(true).expect("nonblocking");
        let stop = Arc::new(AtomicBool::new(false));
        let embeds = Arc::new(AtomicUsize::new(0));
        let stop_t = Arc::clone(&stop);
        let embeds_t = Arc::clone(&embeds);
        std::thread::spawn(move || {
            while !stop_t.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let embeds = Arc::clone(&embeds_t);
                        let constant = constant.clone();
                        std::thread::spawn(move || {
                            let _ = serve(stream, constant, width, embeds);
                        });
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self { port, stop, embeds }
    }

    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn embeds(&self) -> usize {
        self.embeds.load(Ordering::SeqCst)
    }
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
    }
}

fn serve(
    mut stream: TcpStream,
    constant: Option<Vec<f64>>,
    width: usize,
    embeds: Arc<AtomicUsize>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            return Ok(());
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
    }
    let head_end = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|p| p + 4)
        .unwrap_or(buf.len());
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let path = head
        .lines()
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .unwrap_or("/")
        .to_string();
    let body = if path.contains("/api/tags") {
        r#"{"models":[{"name":"stub:latest","model":"stub:latest"}]}"#.to_string()
    } else if path.contains("/api/embed") {
        embeds.fetch_add(1, Ordering::SeqCst);
        let v = match constant {
            Some(c) => c,
            None => {
                let len = head
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|n| n.trim().parse::<usize>().ok())
                    })
                    .unwrap_or(0);
                let mut req = buf[head_end..].to_vec();
                while req.len() < len {
                    let n = stream.read(&mut chunk)?;
                    if n == 0 {
                        break;
                    }
                    req.extend_from_slice(&chunk[..n]);
                }
                let text = serde_json::from_slice::<serde_json::Value>(&req)
                    .ok()
                    .and_then(|b| b.get("input").and_then(|i| i.as_str()).map(str::to_string))
                    .unwrap_or_default();
                let axis = if text.contains("beta") || text.contains("quantum") {
                    1
                } else {
                    0
                };
                let mut v = vec![0.0f64; width];
                v[axis] = 1.0;
                v
            }
        };
        let coords = v
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(",");
        format!(r#"{{"embedding":[{coords}],"embeddings":[[{coords}]]}}"#)
    } else {
        "{}".to_string()
    };
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    stream.write_all(resp.as_bytes())?;
    stream.flush()
}

// ---------------------------------------------------------------------------
// The spawn + auth harness
// ---------------------------------------------------------------------------

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .expect("bind")
        .local_addr()
        .expect("addr")
        .port()
}

static TOKENS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

fn token_for(base: &str) -> String {
    TOKENS
        .lock()
        .expect("registry")
        .iter()
        .rev()
        .find(|(b, _)| b == base)
        .map(|(_, t)| t.clone())
        .expect("a hand-over token was read")
}

fn read_hand_over(child: &mut Child) -> String {
    let stdout = child.stdout.take().expect("stdout piped");
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line).expect("read");
        assert_ne!(n, 0, "the child closed stdout before the hand-over line");
        if let Some(token) = line.strip_prefix(AUTH_FRAME_PREFIX) {
            return token.trim_end_matches('\n').to_string();
        }
    }
}

struct Live {
    child: Child,
    base: String,
}

impl Drop for Live {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

async fn spawn(store_path: &str, stub: &Stub) -> Live {
    let port = free_port();
    let mut child = Command::new(SERVER_BIN)
        .arg("--port")
        .arg(port.to_string())
        .env("GNOSIS_SERVER_STORE_PATH", store_path)
        .env("GNOSIS_SERVER_OLLAMA_URL", stub.url())
        .env("GNOSIS_SERVER_OLLAMA_MODEL", "stub:latest")
        .env("GNOSIS_SERVER_OLLAMA_TIMEOUT_MS", "30000")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn gnosis-server");
    let token = read_hand_over(&mut child);
    let base = format!("http://127.0.0.1:{port}");
    TOKENS.lock().expect("registry").push((base.clone(), token));
    for _ in 0..200 {
        if let Ok(resp) = reqwest::get(format!("{base}/engine/status")).await {
            if resp.status().is_success() {
                return Live { child, base };
            }
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("gnosis-server never became ready on {base}");
}

fn temp_store(tag: &str) -> String {
    let dir = std::env::temp_dir().join(format!(
        "u13b-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("temp store dir");
    dir.to_string_lossy().to_string()
}

async fn status(base: &str) -> serde_json::Value {
    reqwest::get(format!("{base}/engine/status"))
        .await
        .expect("GET /engine/status")
        .json()
        .await
        .expect("status JSON")
}

async fn post(base: &str, path: &str, body: serde_json::Value) -> (u16, String) {
    let resp = reqwest::Client::new()
        .post(format!("{base}{path}"))
        .header("Authorization", format!("Bearer {}", token_for(base)))
        .json(&body)
        .send()
        .await
        .expect("POST");
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("body");
    (status, text)
}

fn query_body(wiki: &str, mode: &str) -> serde_json::Value {
    serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"query": "alpha", "wikiId": wiki, "topK": 5, "mode": mode}
    })
}

// ---------------------------------------------------------------------------
// l_cap01 — the negative control
// ---------------------------------------------------------------------------

#[tokio::test]
async fn l_cap01_degenerate_provider_boot_is_degraded_not_ready() {
    let stub = Stub::start(Some([1.0, 0.0, 0.0, 0.0]));
    let path = temp_store("cap01");
    let live = spawn(&path, &stub).await;

    let s = status(&live.base).await;
    assert_eq!(
        s["state"], "Degraded",
        "never Ready over a constant provider"
    );
    assert_eq!(s["subsystems"]["vector"], false);
    assert_eq!(s["subsystems"]["embedding"], true, "the provider IS wired");
    assert_eq!(s["subsystems"]["store"], true);
    assert_eq!(s["subsystems"]["graph"], true);
    assert_eq!(s["subsystems"]["lexical"], true);
    assert_eq!(s["subsystems"]["reranker"], false);
    assert_eq!(
        s["lastError"], "the configured embedding provider cannot produce usable embeddings",
        "V-8.3's fixed literal"
    );
    assert_eq!(s["durability"], "durable");
    assert_eq!(
        stub.embeds(),
        3,
        "C-4: the durable boot spends exactly 3 provider embeds (dimension 1 + probe 2)"
    );
}

// ---------------------------------------------------------------------------
// l_cap02 — the refused legs
// ---------------------------------------------------------------------------

#[tokio::test]
async fn l_cap02_the_degenerate_boot_refuses_the_vector_leg() {
    let stub = Stub::start(Some([1.0, 0.0, 0.0, 0.0]));
    let path = temp_store("cap02");
    let live = spawn(&path, &stub).await;

    // Seed the wiki through the exempt status boot only — the vector leg must
    // refuse before any corpus question matters.
    let wiki = "wiki-0";
    for mode in ["vector", "hybrid"] {
        let (code, body) = post(&live.base, "/rag/query", query_body(wiki, mode)).await;
        assert_eq!(code, 503, "{mode} must refuse: {body}");
        assert!(
            body.contains("engine_unavailable"),
            "{mode}: readiness precedes the leg (FS-8): {body}"
        );
        assert!(
            !body.contains("\"results\""),
            "never a 200 with hits: {body}"
        );
    }
    // graph stays available (an empty corpus is an honest empty answer).
    let (code, body) = post(&live.base, "/rag/query", query_body(wiki, "graph")).await;
    assert_eq!(code, 200, "graph is not READY-gated: {body}");
}

// ---------------------------------------------------------------------------
// l_cap03 — the positive control
// ---------------------------------------------------------------------------

/// Seed a durable store in-process (the battery's standing shape), close it,
/// then let the server reopen it at the same provider-measured width.
async fn seed_store(path: &str, width: usize) -> String {
    let store = Store::open_path(path, width).expect("open the durable store");
    let wiki = store.create_wiki("cap").await.expect("wiki").wiki_id;
    let doc = store
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: "t".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("document")
        .document_id;
    let node = |id: &str, text: &str| Node {
        document_id: doc.clone(),
        node_id: NodeId(id.to_string()),
        kind: NodeKind::Content,
        value: Some(text.to_string()),
        fact_key: None,
        target: None,
    };
    let edge = |kind: EdgeKind, from: NodeId, to: NodeId| Edge {
        source: (doc.clone(), from),
        target: (doc.clone(), to),
        kind,
        state: None,
        cross_wiki: false,
        relation_type: None,
    };
    let graph = Graph {
        nodes: vec![node("a", "alpha"), node("b", "beta")],
        edges: vec![
            edge(EdgeKind::DocHead, NodeId("ROOT".into()), NodeId("a".into())),
            edge(EdgeKind::DocEnd, NodeId("b".into()), NodeId("END".into())),
        ],
    };
    let current = store.get_document(&doc).await.expect("doc");
    store
        .update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: current.revision,
                graph,
                title: None,
                tags: None,
            },
        )
        .await
        .expect("update");
    let mut a = vec![0.0f32; width];
    a[0] = 1.0;
    let mut b = vec![0.0f32; width];
    b[1] = 1.0;
    store
        .set_node_embedding(&doc, &NodeId("a".into()), &a)
        .expect("a");
    store
        .set_node_embedding(&doc, &NodeId("b".into()), &b)
        .expect("b");
    wiki.0
}

#[tokio::test]
async fn l_cap03_discriminating_provider_boot_is_ready_and_hits_follow_the_query() {
    let path = temp_store("cap03");
    let wiki = seed_store(&path, 4).await;
    let stub = Stub::start(None);
    let live = spawn(&path, &stub).await;

    let s = status(&live.base).await;
    assert_eq!(s["state"], "Ready");
    assert_eq!(s["subsystems"]["vector"], true);
    assert_eq!(s["subsystems"]["embedding"], true);

    async fn post_text(base: &str, wiki: &str, text: &str) -> (u16, String) {
        let body = serde_json::json!({
            "schemaVersion": 1,
            "idFormat": "opaque-string-v1",
            "payload": {"query": text, "wikiId": wiki, "topK": 5, "mode": "vector"}
        });
        post(base, "/rag/query", body).await
    }
    let (code_a, body_a) = post_text(&live.base, &wiki, "alpha").await;
    let (code_b, body_b) = post_text(&live.base, &wiki, "beta").await;
    assert_eq!(code_a, 200, "alpha: {body_a}");
    assert_eq!(code_b, 200, "beta: {body_b}");
    let a: serde_json::Value = serde_json::from_str(&body_a).expect("alpha json");
    let b: serde_json::Value = serde_json::from_str(&body_b).expect("beta json");
    let ares = a["payload"]["results"]
        .as_array()
        .unwrap_or_else(|| panic!("alpha returns results, got {body_a}"));
    assert!(!ares.is_empty(), "alpha returns hits: {body_a}");
    assert_ne!(
        a["payload"]["results"], b["payload"]["results"],
        "the hit set follows the query text when the provider discriminates"
    );
}

// ---------------------------------------------------------------------------
// D-41 — the persisted-width mismatch: named, not "unreachable"
// ---------------------------------------------------------------------------

/// **D-41's live cell.** A durable store seeded at width **16** is reopened by a
/// server whose provider measures **768**; the boot must serve `Degraded` with
/// the **fourth** fixed sentence (never the unreachable one), the vector leg must
/// refuse with 503 `embedding_dimension_mismatch` naming both widths, and a
/// **second** boot on the same directory must keep detecting it (the persisted
/// index width is durable).
#[tokio::test]
async fn l_d41_persisted_width_mismatch_is_named_not_unreachable() {
    let path = temp_store("d41");
    let wiki = seed_store(&path, 16).await;
    let stub = Stub::start_wide(768);
    let live = spawn(&path, &stub).await;

    let s = status(&live.base).await;
    assert_eq!(s["state"], "Degraded", "a width mismatch never reads Ready");
    assert_eq!(s["subsystems"]["vector"], false);
    assert_eq!(
        s["subsystems"]["embedding"], true,
        "the provider IS wired — it answered, at the wrong width"
    );
    assert_eq!(
        s["lastError"], "the store's vector width does not match the provider's",
        "D-41's fourth fixed literal"
    );
    assert_ne!(
        s["lastError"], "the configured embedding provider is unreachable",
        "the mismatch must never be reported as an unreachable provider"
    );
    assert_eq!(s["durability"], "durable");

    let (code, body) = post(&live.base, "/rag/query", query_body(&wiki, "vector")).await;
    assert_eq!(code, 503, "the vector leg refuses: {body}");
    let v: serde_json::Value = serde_json::from_str(&body).expect("error body");
    assert_eq!(
        v["payload"]["code"], "embedding_dimension_mismatch",
        "the named outcome, distinct from `embedding_unavailable`: {body}"
    );
    let message = v["payload"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("stored vector width 16"),
        "the store's width is named: {message}"
    );
    assert!(
        message.contains("provider width 768"),
        "the provider's width is named: {message}"
    );

    // The detection survives a durable reopen: the index width is the store's.
    drop(live);
    let live2 = spawn(&path, &stub).await;
    let s2 = status(&live2.base).await;
    assert_eq!(s2["state"], "Degraded");
    assert_eq!(
        s2["lastError"], "the store's vector width does not match the provider's",
        "the persisted 16-wide index is still detected on the next boot"
    );
}

// Keep `DocumentId`/`WikiId` imports honest for the fixture's type usage.
#[allow(dead_code)]
fn _t(_: DocumentId, _: WikiId) {}
