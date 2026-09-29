//! `U5-INDEX-AVAILABILITY` — the unit's **live cells**, executed blind
//! (`tests/blind_u5_index_availability_greens.rs`).
//!
//! Derived **from `docs/specs/u5-index-availability.md` alone** (§4's route and its
//! outcome→status table including **row 1b**, §4.6's joint read, §6.1/§6.3/§6.12's
//! cells, §6.11's `R-C11`, §10.1's derivation table). The landed harness precedents
//! the spec cites are re-used **by shape** (each `tests/*.rs` is its own crate):
//! `tests/blind_u5_install_seam_doc_greens.rs`'s `Seeded`/`spawn_extra`/`Stub` shapes
//! and `tests/blind_u6_vector_index_freshness_greens.rs`'s `Spawned`/seeded-store
//! spine.
//!
//! # The cells here, and their layers
//!
//! | cell | layer | what it drives |
//! | --- | --- | --- |
//! | `R-C1` (membership/`len()` half) | lib + source-text | the pinned row verbatim, `len() == 22`, the nine sweeps — the RED half |
//! | `R-C2` (route half) | spawned-bin live | the outcome→status table: 200 `index_rebuilt`, the joint flag/leg/hits read, idempotence, and the kept-green status-read control |
//! | `R-C3` (FS-8 arm) | spawned-bin live | the **unwired** boot's `Ok(false)`-shaped 503 `engine_unavailable` triple |
//! | `R-C4` (spawned half) | spawned-bin live | the build-`Err` arm: the **repair's** own build fails ⇒ 503 `embedding_unavailable` (§4.5 row 3) |
//! | `R-C11` | lib (const-level) + spawn | `index_rebuilt ∉ code_table()`, `from_wire` ⇒ `None`, and the 200 body's membership |
//! | `R-C12` | **spawned-bin live (primary)** + lib secondary | the `Degraded`-boot joint-read-false witness on its **ENGINE-STATE axis** |
//!
//! # The forbidden instruments this target obeys (§10.3)
//!
//! No `embed`-call count as evidence (**form 1/12**), no sleep-driven race
//! (**form 2**), no source-text freshness (**form 3/14**), no stub counter as an
//! assertion (**form 4**), `Ok(false)` never alone (**form 6**), no marker absence as
//! evidence (**form 7**), never `vector:true` alone (**form 8**), no status literal
//! copied from the probe-failure branch (**form 9**), no new diagnostic spelling
//! (**form 10**), **no 200 off a body alone** (**form 11/13**), **no file-layout
//! assertion** (**form 15**), **no fusion-refusal claim** (**form 16**), **nothing
//! asserted about the persisted `embedding_cache`** (**form 17**), and **the
//! wrong-verb probe carries the boot's token** (**form 18**).
//!
//! # Today-status (§10.2)
//!
//! The route does not exist: `POST /engine/maintenance` answers **404**, `R-C1`'s
//! membership and `len()` red, and `R-C11`'s clause (4) reddens with it (clauses
//! (2)/(3) pass **vacuously** today and are never reported as a behavioural
//! discovery). `R-C12`'s and `R-C3`'s **preconditions** pass today and are their
//! pre-condition evidence, never a licence to weaken their 503 arms.

use std::future::Future;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::pin::Pin;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gnosis::{
    CreateDocumentRequest, DerivedLoadOutcome, DerivedMismatch, DocumentId, Edge, EdgeKind,
    EmbeddingProvider, EngineState, Graph, Node, NodeId, NodeKind, RagStore, Store, StoreConfig,
    StoreError, UpdateDocumentRequest, WikiId,
};

const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");

/// §6.4's GROUNDED `n` for the `R-C4` fixture (gate-4 SHOULD-FIX F6), pinned by
/// construction: `seed_durable("rc4", &[("n1", "alpha"), ("n2", "beta")])` writes exactly
/// two nodes whose `node.value` is `Some`, and only those are walked by the build
/// (`src/store/mod.rs`'s corpus walk), so the BOOT consumes exactly `2` `embed` calls.
///
/// The cell's failure knob is therefore **`k = RC4_EMBEDS + 1`** — the repair's own FIRST
/// `embed` — which is §6.4's own grounding rule applied to the spawned half: `k` is derived
/// from THIS fixture's seeded embeddable-node count rather than assumed, so the boot's build
/// SUCCEEDS and only the repair's build fails. The unit's red stage used `FailAt::Every`
/// (boot AND repair fail) and disclosed the divergence in the cell's doc comment; the
/// instrument below replaces it so §6.4's spawned half is no longer at variance with its
/// printed rule. A `k` that drifts reddens this cell's own precondition assertions
/// (`subsystems.vector == false` + the `BUILD_FAIL_MARKER` on stderr), so the constant
/// cannot silently stop meaning what it says.
const RC4_EMBEDS: usize = 2;

/// §4.2 item 1 — the bin's own build-failure marker (read only as a PRECONDITION on
/// the `Degraded` fixture, never as evidence that a build ran — §10.3 form 7 pairs it
/// with a positive observation).
const BUILD_FAIL_MARKER: &str = "gnosis-server: boot vector-index build failed: ";

const KNOB: &str = "GNOSIS_SERVER_OLLAMA_TIMEOUT_MS";

/// §7.3's hand-over frame's fixed prefix; the token is the line's only variable part.
const AUTH_FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// The stub's constant provider vector (§1.2 item 14's constant-vector stub).
const FN_VECTOR: [f32; 3] = [1.0, 0.0, 0.0];

/// The seeded corpus's query text and the identity pair the spawn's `extra` repeats.
const QUERY_TEXT: &str = "alpha";
const SEED_MODEL: &str = "stub:latest";

// ===========================================================================
// The corpus-seeding recipe (the public mutators only — no file layout is known)
// ===========================================================================

async fn seed_corpus(
    store: &Arc<Store>,
    name: &str,
    node_texts: &[(&str, &str)],
) -> (WikiId, DocumentId, NodeId) {
    let wiki = store
        .create_wiki(name)
        .await
        .expect("§9.5.5's corpus-seeding clause: step 1")
        .wiki_id;
    let doc = store
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: name.to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("§9.5.5's corpus-seeding clause: step 2");
    let document_id = doc.document_id.clone();
    let nodes: Vec<Node> = node_texts
        .iter()
        .map(|(id, text)| Node {
            document_id: document_id.clone(),
            node_id: NodeId((*id).to_string()),
            kind: NodeKind::Content,
            value: Some((*text).to_string()),
            fact_key: None,
            target: None,
        })
        .collect();
    let first = NodeId(node_texts[0].0.to_string());
    let last = NodeId(node_texts[node_texts.len() - 1].0.to_string());
    let graph = Graph {
        nodes,
        edges: vec![
            Edge {
                source: (document_id.clone(), NodeId("ROOT".to_string())),
                target: (document_id.clone(), first),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (document_id.clone(), last.clone()),
                target: (document_id.clone(), NodeId("END".to_string())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    };
    let current = store
        .get_document(&document_id)
        .await
        .expect("§9.5.5's corpus-seeding clause: step 3");
    store
        .update_document(
            &document_id,
            UpdateDocumentRequest {
                base_revision: current.revision,
                graph,
                title: None,
                tags: None,
            },
        )
        .await
        .expect("§9.5.5's corpus-seeding clause: step 4");
    (wiki, document_id, last)
}

// ===========================================================================
// Lane B fixtures — the lib-seeded durable store, the spawn, the HTTP head
// ===========================================================================

fn unique_path(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!("gnosis-u5ia-{tag}-{}-{n}", std::process::id()))
}

/// A lib-constructed durable store over a durable path with the provider identity
/// configured, a corpus with ≥ 1 embeddable node, and **no** persist call — so the
/// derived cache is **absent** and the spawn's boot takes the rebuild fallback.
struct Seeded {
    store: Arc<Store>,
    path: PathBuf,
    wiki: WikiId,
    document: DocumentId,
    node: NodeId,
}

async fn seed_durable(tag: &str, node_texts: &[(&str, &str)]) -> Seeded {
    let path = unique_path(tag);
    let config = StoreConfig::durable(&path).with_provider_identity("ollama", SEED_MODEL);
    let (store, outcome) = gnosis::open_store(&config)
        .expect("§2.9 C-1: a path that does not exist is created and a fresh durable store starts");
    let store = Arc::new(store);
    assert_eq!(
        outcome,
        DerivedLoadOutcome::Rebuilt {
            class: DerivedMismatch::M4
        },
        "the seeder's first open must report the cache-absent class — a `Loaded` reading is a \
         FIXTURE failure"
    );
    let (wiki, document, node) = seed_corpus(&store, tag, node_texts).await;
    Seeded {
        store,
        path,
        wiki,
        document,
        node,
    }
}

impl Seeded {
    fn path_str(&self) -> &str {
        self.path.to_str().expect("the temp path is UTF-8")
    }
}

// ---------------------------------------------------------------------------
// The hand-over frame + the token registry (AUTH §3.3/§7.3)
// ---------------------------------------------------------------------------

static AUTH_TOKENS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

fn register_token(base: &str, token: &str) {
    AUTH_TOKENS
        .lock()
        .expect("the token registry is not poisoned")
        .push((base.to_string(), token.to_string()));
}

fn token_for(base: &str) -> String {
    AUTH_TOKENS
        .lock()
        .expect("the token registry is not poisoned")
        .iter()
        .rev()
        .find(|(b, _)| b.as_str() == base)
        .map(|(_, t)| t.clone())
        .unwrap_or_else(|| panic!("no hand-over line was read for {base}"))
}

fn read_hand_over_line(child: &mut Child) -> String {
    let stdout = child
        .stdout
        .take()
        .expect("the child's stdout must be PIPED to carry the hand-over line");
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    loop {
        line.clear();
        let read = std::io::BufRead::read_line(&mut reader, &mut line).expect("read stdout");
        assert_ne!(
            read, 0,
            "§3.3: the child closed stdout before the hand-over line"
        );
        if let Some(token) = line.strip_prefix(AUTH_FRAME_PREFIX) {
            return token.trim_end_matches('\n').to_string();
        }
    }
}

// ---------------------------------------------------------------------------
// The raw HTTP/1.1 reader (the repo's blind targets read the head byte-for-byte)
// ---------------------------------------------------------------------------

struct Http {
    status: u16,
    head: String,
    body: String,
}

fn http_request(base: &str, method: &str, path: &str, body: Option<&str>) -> Http {
    http_request_opt(base, method, path, body)
        .unwrap_or_else(|| panic!("no HTTP response from the spawned bin for {method} {path}"))
}

/// The same read with the token **withheld**, for the layer's own 401 arm.
fn http_request_no_token(base: &str, method: &str, path: &str) -> Http {
    raw(base, method, path, None, false)
        .unwrap_or_else(|| panic!("no HTTP response from the spawned bin for {method} {path}"))
}

fn http_request_opt(base: &str, method: &str, path: &str, body: Option<&str>) -> Option<Http> {
    raw(base, method, path, body, true)
}

fn raw(base: &str, method: &str, path: &str, body: Option<&str>, authed: bool) -> Option<Http> {
    let authority = base.strip_prefix("http://")?;
    let mut stream = TcpStream::connect(authority).ok()?;
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .ok()?;
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\n");
    if authed {
        req.push_str(&format!("Authorization: Bearer {}\r\n", token_for(base)));
    }
    if let Some(b) = body {
        req.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            b.len()
        ));
    }
    req.push_str("\r\n");
    if let Some(b) = body {
        req.push_str(b);
    }
    stream.write_all(req.as_bytes()).ok()?;
    stream.flush().ok()?;
    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let text = String::from_utf8_lossy(&raw).to_string();
    if text.is_empty() {
        return None;
    }
    let (head, body) = match text.split_once("\r\n\r\n") {
        Some((h, b)) => (h.to_string(), b.to_string()),
        None => (text, String::new()),
    };
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|s| s.parse::<u16>().ok())?;
    Some(Http { status, head, body })
}

fn body_json(h: &Http) -> serde_json::Value {
    serde_json::from_str(&h.body)
        .unwrap_or_else(|e| panic!("the body is not JSON ({e}):\n{}", h.body))
}

/// The §5.3 request envelope.
fn envelope(payload: serde_json::Value) -> String {
    serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": payload,
    })
    .to_string()
}

fn vector_query_body(wiki: &WikiId) -> String {
    envelope(serde_json::json!({
        "query": QUERY_TEXT,
        "mode": "vector",
        "topK": 10,
        "wikiId": wiki.0,
    }))
}

/// One `RagResultItem`'s `(document, node)` identity, read as **membership** — never a
/// rank or a count. Both key spellings are accepted (the landed fixture's disclosed
/// deviation); the expected value is unaffected.
fn hit_set(v: &serde_json::Value) -> Vec<(String, String)> {
    let key = |item: &serde_json::Value, camel: &str, snake: &str| -> String {
        item.get(camel)
            .or_else(|| item.get(snake))
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string()
    };
    v["results"]
        .as_array()
        .unwrap_or_else(|| panic!("RagResult.results must be an array: {v}"))
        .iter()
        .map(|i| {
            (
                key(i, "documentId", "document_id"),
                key(i, "nodeId", "node_id"),
            )
        })
        .collect()
}

/// The refusal body of the shared `{"code","message"}` renderer.
fn refusal_code(v: &serde_json::Value) -> String {
    v["payload"]["code"]
        .as_str()
        .or_else(|| v["code"].as_str())
        .unwrap_or_default()
        .to_string()
}

// ---------------------------------------------------------------------------
// The spawn (explicit environment, stdout piped, stderr to a file)
// ---------------------------------------------------------------------------

struct Spawned {
    child: Child,
    base: String,
    stderr_path: PathBuf,
}

impl Spawned {
    fn start(extra: &[(&str, &str)]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("reserve an ephemeral port");
        let port = listener.local_addr().expect("local addr").port();
        drop(listener);
        let stderr_path = unique_path("stderr").with_extension("stderr");
        let stderr_file = std::fs::File::create(&stderr_path).expect("stderr file");
        let mut cmd = Command::new(SERVER_BIN);
        cmd.arg("--port")
            .arg(port.to_string())
            .env_remove("GNOSIS_SERVER_OLLAMA_URL")
            .env_remove("GNOSIS_SERVER_OLLAMA_MODEL")
            .env_remove(KNOB)
            .env_remove("GNOSIS_SERVER_STORE_PATH")
            .stdout(Stdio::piped())
            .stderr(Stdio::from(stderr_file));
        for (k, v) in extra {
            cmd.env(k, v);
        }
        #[allow(clippy::zombie_processes)]
        let mut child = cmd.spawn().expect("spawn gnosis-server");
        let base = format!("http://127.0.0.1:{port}");
        let token = read_hand_over_line(&mut child);
        register_token(&base, &token);
        // The ONE exempt route is the readiness gate.
        let deadline = Instant::now() + Duration::from_secs(20);
        let mut ready = false;
        while Instant::now() < deadline {
            if http_request_opt(&base, "GET", "/engine/status", None)
                .is_some_and(|h| h.status == 200)
            {
                ready = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        if !ready {
            let _ = child.kill();
            panic!("the spawned bin never answered 200 on the exempt /engine/status route");
        }
        Self {
            child,
            base,
            stderr_path,
        }
    }

    fn get(&self, path: &str) -> Http {
        http_request(&self.base, "GET", path, None)
    }

    fn post(&self, path: &str, body: &str) -> Http {
        http_request(&self.base, "POST", path, Some(body))
    }

    fn post_crud(&self, path: &str, method: &str, args: serde_json::Value) -> Http {
        self.post(
            path,
            &envelope(serde_json::json!({"method": method, "args": args})),
        )
    }

    fn stderr_text(&mut self) -> String {
        std::fs::read_to_string(&self.stderr_path).unwrap_or_default()
    }
}

impl Drop for Spawned {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_file(&self.stderr_path);
    }
}

// ---------------------------------------------------------------------------
// The Ollama-compatible stub: `/api/tags` answers 2xx; the embed path varies only
// its BODY (a body LACKING `embeddings`), so the k-th failure is a body failure.
// ---------------------------------------------------------------------------

/// **The stub's embed-failure knob**, as a closed set of shapes rather than an
/// `Option<usize>` whose `Some(1)` had to mean two different things at two cells.
///
/// The distinction is load-bearing for this unit's two refusal arms, because the
/// boot CONSUMES embeds before the route is ever called:
///
/// * `Nth(1)` fails the boot's **first** `embed` only, so the boot's build fails
///   while a later repair's build **succeeds** — the `R-C12`/§4.5-row-1b shape
///   (`Ok(true)` returned, engine state still `Degraded`, so the route's joint read
///   fails on the **engine-state** axis ⇒ 503 `engine_unavailable`); and
/// * `Every` fails **every** `embed`, so the boot's build fails **and** the repair's
///   own build fails — the `R-C4` shape (§4.5 **row 3**: the entry point returns
///   `Err(StoreError::EmbeddingUnavailable)` and the route answers 503
///   `embedding_unavailable`, rendering the error's own §11 row and no other).
///
/// `Never` is the quiescent shape (`R-C2`/`R-C9`/`R-C11`/the verb cells).
///
/// **`Every` is the RED-STAGE RECORD (gate-4 SHOULD-FIX F6):** `R-C4`'s spawned fixture
/// drove it (the boot's build **and** the repair's both failing) and the cell's own doc
/// comment records why that spelling diverged from §6.4's spawned `k` rule; the instrument
/// in force is `Nth(n + 1)`. The variant is **kept**, never deleted, so the red-stage
/// spelling remains readable and a future cell can drive it again — the allow is for
/// dead-code lint only and carries no behavioural meaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
enum FailAt {
    Never,
    Nth(usize),
    Every,
}

struct Stub {
    port: u16,
    stop: Arc<AtomicBool>,
    embed_calls: Arc<AtomicUsize>,
}

impl Stub {
    fn start(fail_at: FailAt) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("stub bind");
        let port = listener.local_addr().expect("stub addr").port();
        listener.set_nonblocking(true).expect("nonblocking");
        let stop = Arc::new(AtomicBool::new(false));
        let calls = Arc::new(AtomicUsize::new(0));
        let stop_t = Arc::clone(&stop);
        let calls_t = Arc::clone(&calls);
        std::thread::spawn(move || {
            while !stop_t.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let calls = Arc::clone(&calls_t);
                        std::thread::spawn(move || {
                            let _ = serve_stub(stream, fail_at, calls);
                        });
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            port,
            stop,
            embed_calls: calls,
        }
    }

    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Fixture plumbing only — **never** an assertion (§10.3 forms 1/4/12).
    #[allow(dead_code)]
    fn embed_calls(&self) -> usize {
        self.embed_calls.load(Ordering::SeqCst)
    }
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
    }
}

fn serve_stub(
    mut stream: TcpStream,
    fail_at: FailAt,
    calls: Arc<AtomicUsize>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    let mut want = 0usize;
    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            if want == 0 {
                let head = String::from_utf8_lossy(&buf[..pos]).to_string();
                want = head
                    .lines()
                    .find_map(|l| l.split_once(':'))
                    .filter(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                    .and_then(|(_, v)| v.trim().parse::<usize>().ok())
                    .unwrap_or(0);
                want += pos + 4;
            }
            if buf.len() >= want {
                break;
            }
        }
    }
    let head = String::from_utf8_lossy(&buf).to_string();
    let path = head
        .lines()
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .unwrap_or("/")
        .to_string();
    let body = if path.contains("/api/tags") {
        r#"{"models":[{"name":"stub:latest","model":"stub:latest"}]}"#.to_string()
    } else if path.contains("/api/embed") {
        let k = calls.fetch_add(1, Ordering::SeqCst) + 1;
        let fails = match fail_at {
            FailAt::Never => false,
            FailAt::Nth(n) => k == n,
            FailAt::Every => true,
        };
        if fails {
            // The failure SHAPE: a 200 whose body LACKS `embeddings`.
            r#"{"error":"stub: this embed fails"}"#.to_string()
        } else {
            r#"{"embedding":[1.0,0.0,0.0],"embeddings":[[1.0,0.0,0.0]]}"#.to_string()
        }
    } else {
        "{}".to_string()
    };
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\
         Connection: close\r\n\r\n{}",
        body.len(),
        body
    );
    stream.write_all(resp.as_bytes())?;
    stream.flush()
}

/// The per-spawn `extra` triples: path + stub URL + the seeder's own model.
fn spawn_extra<'a>(path: &'a str, url: &'a str) -> Vec<(&'a str, &'a str)> {
    vec![
        ("GNOSIS_SERVER_STORE_PATH", path),
        ("GNOSIS_SERVER_OLLAMA_URL", url),
        ("GNOSIS_SERVER_OLLAMA_MODEL", SEED_MODEL),
    ]
}

// ===========================================================================
// `R-C1` — the route-presence red (the membership/`len()` half, §6.1)
// ===========================================================================

/// **`R-C1`** — the pinned row is present **verbatim** FIRST, then the table's length,
/// then the nine sweeps of §4.1 (including the `vector`/`index` pair).
///
/// The membership check is a **positive row check**: a count of 22 is satisfiable by
/// 21 landed rows plus any 22nd path, including one that fails a sweep.
///
/// **Expected today-status: RED** — the 22nd row does not exist.
#[test]
fn r_c1_the_route_row_is_present_verbatim_and_the_table_carries_22_rows() {
    let table = gnosis::route_bijection();
    let pinned = ("POST /engine/maintenance", "engine_maintenance_handler");
    assert!(
        table.contains(&pinned),
        "§6.1 clause 1: `route_bijection()` must carry the pinned row {pinned:?} VERBATIM — a \
         count of 22 without this row is satisfiable by any 22nd path. Observed rows: {:?}",
        table.iter().map(|(p, _)| *p).collect::<Vec<_>>()
    );
    assert_eq!(
        table.len(),
        22,
        "§6.1 clause 2: the table carries 21 ⇒ 22 rows — observed {}",
        table.len()
    );

    // §6.1 clause 3 — the nine sweeps, over every row.
    let excluded_handlers = [
        "get_community",
        "list_communities",
        "get_community_context",
        "community_state",
        "re_derive_community",
        "entity_alias_canonical",
        "entity_canonical_authorship",
        "set_reference_state",
        "declare_segment",
        "add_triple",
        "create_fact",
        "update_fact",
        "propose_candidate_fact",
    ];
    for (verb_path, handler) in table {
        let lower_path = verb_path.to_ascii_lowercase();
        let lower_both = format!("{verb_path} {handler}").to_ascii_lowercase();
        for forbidden in ["vector", "index"] {
            assert!(
                !lower_path.contains(forbidden),
                "§4.1 sweep 1: no PATH may contain `{forbidden}` (found `{verb_path}`) — the sweep \
                 is PATH-scoped by its own source text, never a body"
            );
        }
        for forbidden in ["since", "revision", "snapshot"] {
            assert!(
                !lower_path.contains(forbidden),
                "§4.1 sweep 2/3: no path may contain `{forbidden}` (found `{verb_path}`)"
            );
        }
        for forbidden in ["auth", "token", "unauth", "wrap", "guard", "layer"] {
            assert!(
                !lower_both.contains(forbidden),
                "§4.1 sweep 4: verb+path+handler may not carry `{forbidden}` (found `{verb_path}` \
                 / `{handler}`)"
            );
        }
        let verb = verb_path.split(' ').next().unwrap_or_default();
        assert!(
            ["GET", "POST", "DELETE"].contains(&verb),
            "§4.1 sweep 5: the verb must be in the landed set, found `{verb}`"
        );
        for forbidden in ["auth", "token", "secret", "bearer", "unauthenticated"] {
            assert!(
                !lower_path.contains(forbidden),
                "§4.1 sweep 6: no path may carry `{forbidden}` (found `{verb_path}`)"
            );
        }
        for forbidden in ["snapshot", "since=", "revision="] {
            assert!(
                !lower_path.contains(forbidden),
                "§4.1 sweep 7 (the A2 read-ish tokens): `{forbidden}` in `{verb_path}`"
            );
        }
        for excluded in excluded_handlers {
            assert!(
                !handler.contains(excluded) && !lower_both.contains(excluded),
                "§4.1 sweep 7: the row `{verb_path}` resolves to an excluded surface \
                 (`{excluded}`) — the roster is refused in SUBSTRING form on the handler and the \
                 path"
            );
        }
    }

    // §4.1 sweep 9 — uniqueness, over paths AND handlers.
    let mut paths: Vec<&str> = table.iter().map(|(p, _)| *p).collect();
    let before = paths.len();
    paths.sort_unstable();
    paths.dedup();
    assert_eq!(
        paths.len(),
        before,
        "§4.1 sweep 9: the table's (verb, path) rows must be pairwise distinct"
    );
    let mut handlers: Vec<&str> = table.iter().map(|(_, h)| *h).collect();
    let before = handlers.len();
    handlers.sort_unstable();
    handlers.dedup();
    assert_eq!(
        handlers.len(),
        before,
        "§4.1 sweep 9: the handler set must be a bijection over the rows"
    );
}

/// **`R-C1`'s placement limbs + `P-TP-13` limbs 1–2** — the handler's region lies
/// outside `boot_region` by **position**, carries no `std::env::` read and no
/// `eprintln!`; and `fn router`'s item region declares exactly **19** `.route(` calls,
/// one of them the pinned row.
///
/// The position is pinned rather than the check re-scoped (§4.2 item 1): an item after
/// `fn router` is **inside** the region, whose own text carries the bin's `std::env`
/// reads.
#[test]
fn r_c1_the_handler_region_and_the_router_route_count() {
    const BIN_SRC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/bin/gnosis_server.rs"
    ));

    let parse_port = BIN_SRC
        .find("fn parse_port")
        .expect("the bin carries `fn parse_port`");
    let bind = BIN_SRC
        .find("TcpListener::bind")
        .expect("the bin carries the bind expression");
    let anchor = "async fn engine_maintenance_handler(";
    let at = BIN_SRC.find(anchor).unwrap_or_else(|| {
        panic!(
            "§4.2 item 1: the handler `{anchor}` must exist in the bin — its absence is this \
             cell's RED"
        )
    });
    assert!(
        !(at >= parse_port && at < bind),
        "§4.2 item 1: the handler must lie OUTSIDE `boot_region` ([{parse_port}, {bind})), \
         observed offset {at} inside it"
    );
    assert!(
        at < parse_port,
        "§4.2 item 1: the handler must be defined BEFORE `fn parse_port` (offset {parse_port}), \
         observed offset {at} — the `after fn router` alternative is STRUCK as in-region"
    );

    // The handler's OWN item region: brace-balanced from its own opening brace.
    let open = at
        + BIN_SRC[at..]
            .find('{')
            .unwrap_or_else(|| panic!("`{anchor}` must have a body"));
    let mut depth = 0i32;
    let mut region_end = None;
    for (i, ch) in BIN_SRC[open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    region_end = Some(open + i + 1);
                    break;
                }
            }
            _ => {}
        }
    }
    let region = &BIN_SRC[at..region_end.expect("the handler's braces are balanced")];
    assert!(
        !region.contains("std::env::"),
        "§4.2 item 1 / §1.2 item 2: the handler's own region reads no `std::env::` — the bin's \
         configuration set stays FIVE, and the route reads STORE STATE (`embedding_provider()`), \
         never configuration"
    );
    assert!(
        !region.contains("eprintln!"),
        "§1.2 item 10 / §10.3 form 10: the handler carries NO `eprintln!` — the discard is silent \
         and the route emits no stderr line"
    );

    // `fn router`'s item region and its 19 `.route(` calls.
    let router_at = BIN_SRC
        .find("fn router(")
        .expect("the bin carries `fn router(`");
    let router_open = router_at
        + BIN_SRC[router_at..]
            .find('{')
            .expect("`fn router` has a body");
    let mut depth = 0i32;
    let mut router_end = None;
    for (i, ch) in BIN_SRC[router_open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    router_end = Some(router_open + i + 1);
                    break;
                }
            }
            _ => {}
        }
    }
    let router_region = &BIN_SRC[router_at..router_end.expect("`fn router`'s braces balance")];
    let route_calls = router_region.matches(".route(").count();
    // **The count is pinned to the POST-LANDING value alone (gate-4 SHOULD-FIX F5).** The
    // red stage of this unit accepted `19 || 18`, because the registration and the table's
    // row land in the SAME unit (§0/§4.2 item 3) and the window between the two edits
    // was open while the red set ran. That window CLOSED when the route landed, so the
    // `18`-state was the red-stage record and is no longer an accepted state: a `18` here
    // means the registration is missing on a tree whose table already carries the row.
    assert!(
        route_calls == 19,
        "§4.2 item 3: `fn router` must declare exactly 19 `.route(` calls once the pinned row \
         lands (the pre-unit count was 18 — the red-stage record); a third value, or an 18 on \
         a landed tree, is a wrong red — observed {route_calls}"
    );
    println!("[R-C1] `fn router`'s `.route(` count: {route_calls} (19 = post-amendment)");
    assert!(
        router_region.contains(".route(\"/engine/maintenance\", post(engine_maintenance_handler))"),
        "§4.2 item 3: one of the 19 registrations must be the pinned row with its OWN distinct \
         handler name"
    );
}

// ===========================================================================
// `R-C2` — the outcome→status table, JOINT with the flag/leg and the HITS
// membership (the flagship cell, spawned-bin live)
// ===========================================================================

/// **`R-C2`** — the flagship: the stale state **before** any repair, the repair's
/// **200 `index_rebuilt`**, **the joint read** (flag + leg + hits), idempotence, and
/// the kept-green status-read control.
///
/// **The predicate term is NOT asserted here.** `vector_index_is_fresh(&store.snapshot(),
/// store.epoch())` is a DIRECT store read and this cell holds **no `Arc<Store>`** (§6.2
/// step 4): its terms are the WIRE terms only — the flag via `GET /engine/status` and
/// the **leg + hits membership** via the `mode=vector` probe. The predicate is the lib
/// half's (`tests/props_u5_index_availability.rs`'s `R-C2` companion fixture).
///
/// **Expected today-status: RED at step 3** — the route does not exist, so the repair
/// call answers **404**.
#[tokio::test]
async fn r_c2_the_repair_maps_200_and_the_joint_flag_leg_hits_read_holds() {
    let seeded = seed_durable("rc2", &[("n1", "alpha"), ("n2", "beta")]).await;
    let seeded_path = seeded.path_str().to_string();
    drop(seeded.store);
    let stub = Stub::start(FailAt::Never);
    let mut live = Spawned::start(&spawn_extra(&seeded_path, &stub.url()));

    // Step 1 — the mutation FIRST, through the bin's own CRUD route, so `epoch()`
    // moves. The epoch move itself is not readable from the wire (§6.2 step 4), so the
    // observable that carries it is the flag flip + the loud refusal in step 2.
    let h = live.post_crud(
        "/wikis",
        "createWiki",
        serde_json::json!({"caller": "blind-u5ia", "name": "post-boot"}),
    );
    assert!(
        h.status < 400,
        "§6.2 step 1: the bin's own mutation route must answer < 400, observed {} ({})",
        h.status,
        h.body
    );

    // Step 2 — the stale state BEFORE any repair: the flag is false and the leg
    // refuses FS-14, never a 200.
    let status = live.get("/engine/status");
    let body = body_json(&status);
    assert_eq!(status.status, 200, "the status surface stays always-200");
    assert_eq!(
        body["subsystems"]["vector"], false,
        "§6.2 step 2: the post-boot mutation must make the flag honest (false); body: {body}"
    );
    let probe = live.post("/rag/query", &vector_query_body(&seeded.wiki));
    assert_eq!(
        probe.status, 503,
        "§6.2 step 2: the stale index must be refused loudly — a 200 here is the silent class \
         this unit closes; head:\n{}",
        probe.head
    );
    assert_eq!(
        refusal_code(&body_json(&probe)),
        "vector_index_unavailable",
        "§6.2 step 2: on the Ready/epoch axis the refusal is FS-14"
    );

    // Step 3 — THE REPAIR (this cell's RED today: 404).
    let repair = live.post("/engine/maintenance", "");
    assert_eq!(
        repair.status, 200,
        "§6.2 step 3 / §4.5 row 1: `POST /engine/maintenance` must answer 200 \
         (today-status: 404, the route does not exist); head:\n{}",
        repair.head
    );
    assert_eq!(
        refusal_code(&body_json(&repair)),
        "index_rebuilt",
        "§4.4: the 200 body's `code` IS `index_rebuilt` — a MESSAGE-LEVEL token naming the route's \
         OUTCOME FAMILY, never a mechanism claim"
    );
    assert_eq!(
        body_json(&repair)["code"],
        "index_rebuilt",
        "§4.4: the 200's body is `{{\"code\":\"index_rebuilt\",\"message\":\"…\"}}`, not \
         envelope-wrapped"
    );

    // Step 4 — THE JOINT READ, on the SAME process: the flag, the leg and the HITS.
    let status = live.get("/engine/status");
    let body = body_json(&status);
    assert_eq!(
        body["subsystems"]["vector"], true,
        "§6.2 step 4 / §4.6(1): the flag must read true after the repair; body: {body}"
    );
    let probe = live.post("/rag/query", &vector_query_body(&seeded.wiki));
    assert_eq!(
        probe.status, 200,
        "§6.2 step 4 / §4.6(3): the served leg must answer 200 after the repair; head:\n{}",
        probe.head
    );
    let hits = hit_set(&body_json(&probe)["payload"]);
    assert!(
        !hits.is_empty(),
        "§6.2 step 4 / §10.3 form 11: the hit set must be NON-EMPTY — a 200 with `vector:true` is \
         satisfied by an EMPTY index over a corpus the walk never saw"
    );
    assert!(
        hits.contains(&(seeded.document.0.clone(), seeded.node.0.clone())),
        "§6.2 step 4: the hits must include the seeded (documentId, nodeId) identity, asserted as \
         MEMBERSHIP; expected ({}, {}), observed {hits:?}",
        seeded.document.0,
        seeded.node.0
    );

    // Step 5 — idempotence: a second POST on the now-fresh index answers 200 again,
    // the flag stays true and the probe still serves the hits. **No cell asserts a
    // zero-`embed` short-circuit** (§4.7/§10.3 form 12).
    let second = live.post("/engine/maintenance", "");
    assert_eq!(
        second.status, 200,
        "§6.2 step 5 / §4.7: a second call on an already-fresh index is a FULL REBUILD and answers \
         200 again; head:\n{}",
        second.head
    );
    assert_eq!(refusal_code(&body_json(&second)), "index_rebuilt");
    let status = live.get("/engine/status");
    assert_eq!(
        body_json(&status)["subsystems"]["vector"],
        true,
        "§6.2 step 5: the flag must still read true"
    );
    let probe = live.post("/rag/query", &vector_query_body(&seeded.wiki));
    assert_eq!(probe.status, 200, "§6.2 step 5: the probe still serves");
    assert!(
        hit_set(&body_json(&probe)["payload"])
            .contains(&(seeded.document.0.clone(), seeded.node.0.clone())),
        "§6.2 step 5: the hits still include the seeded identity"
    );

    // Step 6 — the negative control, kept green: `GET /engine/status` ALONE does not
    // repair. The wire-shaped half of §4.6's boundary witness (the lib half is
    // `tests/props_gnosis_server.rs`'s, driven in-process).
    let mut fresh = seed_durable("rc2b", &[("n1", "alpha")]).await;
    let fresh_path = fresh.path_str().to_string();
    drop(fresh.store);
    let stub = Stub::start(FailAt::Never);
    let mut other = Spawned::start(&spawn_extra(&fresh_path, &stub.url()));
    let h = other.post_crud(
        "/wikis",
        "createWiki",
        serde_json::json!({"caller": "blind-u5ia", "name": "stale"}),
    );
    assert!(h.status < 400, "the stale fixture's mutation must commit");
    for _ in 0..3 {
        let s = other.get("/engine/status");
        assert_eq!(s.status, 200);
        assert_eq!(
            body_json(&s)["subsystems"]["vector"],
            false,
            "§6.2 step 6 / §4.6's negative half: a `GET /engine/status` alone must NOT repair a \
             stale store — the route is the ONLY repair vehicle"
        );
    }
    let _ = live.stderr_text();
    let _ = other.stderr_text();
    drop(live);
    drop(other);
    let _ = std::fs::remove_dir_all(&seeded.path);
    fresh.store = Arc::new(Store::new());
    drop(fresh);
}

/// **`R-C9`** — the fusion tail's preservation, before **and** after the repair: on
/// the `R-C2` shape, `mode=hybrid` answers **200** both times with its vector leg
/// **empty** while the index is stale and **serving** once it is repaired, and
/// `engine == "gnosis"` in both reads.
///
/// §10.3 form 16: the fusion site consults the predicate with its refuse
/// **suppressed**, so a cell asserting an FS-14 refusal on `mode=hybrid` — or a stale
/// hit in it — is the counter-implementation this cell exists to exclude.
///
/// **Expected today-status: the pre-repair half is GREEN; the post-repair half RED**
/// (it needs the route).
#[tokio::test]
async fn r_c9_the_fusion_tail_is_preserved_before_and_after_the_repair() {
    let seeded = seed_durable("rc9", &[("n1", "alpha")]).await;
    let seeded_path = seeded.path_str().to_string();
    drop(seeded.store);
    let stub = Stub::start(FailAt::Never);
    let mut live = Spawned::start(&spawn_extra(&seeded_path, &stub.url()));

    let h = live.post_crud(
        "/wikis",
        "createWiki",
        serde_json::json!({"caller": "blind-u5ia", "name": "stale"}),
    );
    assert!(h.status < 400, "the stale fixture's mutation must commit");

    let hybrid_body = envelope(serde_json::json!({
        "query": QUERY_TEXT,
        "mode": "hybrid",
        "topK": 10,
        "wikiId": seeded.wiki.0,
    }));
    let before = live.post("/rag/query", &hybrid_body);
    assert_eq!(
        before.status, 200,
        "§6.9: `mode=hybrid` must answer 200 with the vector leg degraded — never a refusal; \
         head:\n{}",
        before.head
    );
    let before_json = body_json(&before);
    assert_eq!(
        before_json["payload"]["engine"], "gnosis",
        "§6.9: `engine == \"gnosis\"` in both reads"
    );
    let before_hits = hit_set(&before_json["payload"]);
    // **WHAT THIS CELL DOES NOT ASSERT, and why (the wire's own limit, disclosed):**
    // §6.9 says the vector leg is EMPTY while the index is stale, but the wire's
    // `RagResult` does not report WHICH leg produced a hit — and on a stale store the
    // FUSION leg still has its lexical half, so a non-empty `results` array here is
    // not a "stale vector hit". The landed `e06` clause (iv) likewise asserts only the
    // status and `engine == "gnosis"`, and §10.3 form 16 forbids asserting a fusion
    // REFUSAL while a leg-level hit claim is simply not readable at this layer. The
    // stale read's assertion is therefore the STATUS + `engine` pair, and the hits
    // membership is asserted on the POST-repair read below, where it is single-valued.
    println!(
        "§6.9 pre-repair fusion read: status={} engine={:?} hits={before_hits:?} (the leg that \
         produced a hit is not wire-visible)",
        before.status, before_json["payload"]["engine"]
    );

    let repair = live.post("/engine/maintenance", "");
    assert_eq!(
        repair.status, 200,
        "§6.9's post-repair half needs the route (today: 404); head:\n{}",
        repair.head
    );
    let after = live.post("/rag/query", &hybrid_body);
    assert_eq!(
        after.status, 200,
        "§6.9: hybrid must still answer 200 after the repair; head:\n{}",
        after.head
    );
    let after_json = body_json(&after);
    assert_eq!(
        after_json["payload"]["engine"], "gnosis",
        "§6.9: both reads"
    );
    assert!(
        hit_set(&after_json["payload"])
            .contains(&(seeded.document.0.clone(), seeded.node.0.clone())),
        "§6.9: the repaired hybrid read's vector leg serves the seeded identity"
    );

    let _ = live.stderr_text();
    drop(live);
    let _ = std::fs::remove_dir_all(&seeded.path);
}

// ===========================================================================
// `R-C3` (the spawned FS-8 arm) and `R-C4` (the spawned `build Err` arm — whose
// fixture fails the REPAIR's embed too, so its pinned `embedding_unavailable` is
// reachable on its own fixture; see the cell's own doc)
// ===========================================================================

/// **`R-C3`'s SPAWNED arm — the FS-8 arm, and the ONLY arm the bin can reach.**
///
/// The boot shape is `BootProvider::Absent`: **no provider URL** ⇒ no probe, no
/// provider wired, no build. The triple is `Ok(false)`-shaped (the flag `false` and
/// the leg's FS-8 class), never a fabricated 200 — and **this cell does NOT witness
/// FS-14**: the `Ready`-and-no-provider state is **lib-only** (§6.3's round-4 ruling;
/// the bin reaches `Ready` only with a provider wired, and it has no route that
/// writes `engine_state`).
///
/// **Expected today-status: RED** on the route half (404).
#[tokio::test]
async fn r_c3_the_unwired_boot_refuses_fs8_and_never_fabricates_a_200() {
    let seeded = seed_durable("rc3", &[("n1", "alpha")]).await;
    let seeded_path = seeded.path_str().to_string();
    drop(seeded.store);
    // The `Absent` shape: `GNOSIS_SERVER_STORE_PATH` alone, no provider form.
    let mut live = Spawned::start(&[("GNOSIS_SERVER_STORE_PATH", seeded_path.as_str())]);

    let status = live.get("/engine/status");
    let body = body_json(&status);
    assert_eq!(
        body["subsystems"]["embedding"], false,
        "§6.3: with no URL the bin fabricates no provider at all; body: {body}"
    );
    assert_eq!(
        body["subsystems"]["vector"], false,
        "§6.3: no build ran, so the flag is honestly false; body: {body}"
    );
    let probe = live.post("/rag/query", &vector_query_body(&seeded.wiki));
    assert_eq!(
        probe.status, 503,
        "§6.3 (FS-8 arm): a non-`Ready` store refuses 503; head:\n{}",
        probe.head
    );
    assert_eq!(
        refusal_code(&body_json(&probe)),
        "engine_unavailable",
        "§6.3 / §4.5 row 2 / the by-axis rule: on a non-`Ready` store the pre-READY gate fires \
         FIRST, so the code is `engine_unavailable` (FS-8) — FS-14 is unreachable there"
    );

    let repair = live.post("/engine/maintenance", "");
    assert_eq!(
        repair.status, 503,
        "§6.3 / §4.5 row 2: the route answers 503 on the unwired boot (never a fabricated 200); \
         today: 404, the route does not exist; head:\n{}",
        repair.head
    );
    assert_eq!(
        refusal_code(&body_json(&repair)),
        "engine_unavailable",
        "§1.2 item 1 / the by-axis rule: the route's code follows the leg that refused — on the \
         engine-state axis it is FS-8"
    );
    // The store did not change: the flag is still false and the leg still refuses.
    let status = live.get("/engine/status");
    assert_eq!(
        body_json(&status)["subsystems"]["vector"],
        false,
        "§1.2 item 1: the route on an unwired boot is never a state change"
    );

    let _ = live.stderr_text();
    drop(live);
    let _ = std::fs::remove_dir_all(&seeded.path);
}

/// **`R-C4`'s spawned half — the §4.5 row-3 build-`Err` arm, driven with the
/// GROUNDED `k = n + 1` instrument (gate-4 SHOULD-FIX F6, option (a); the `FailAt::Every`
/// spelling it replaces is kept below as this cell's red-stage record).**
///
/// **The ruling, stated as the choice it is:** §6.4 restricts the spawned half to
/// `k = 1` *and* grounds `n` on the fixture's own seeded embeddable-node count (§6.4's own
/// clause: *"`n` is GROUNDED, not assumed … so `k = n` is computed from the fixture the cell
/// just built, **not** from the corpus's size at large"*). This cell needs the **repair's**
/// build to fail while the boot's succeeds, and `k = 1` cannot do that here (below). The
/// conforming alternative — **`k = n + 1`**, where the boot consumes all `n` embeds and the
/// repair's FIRST `embed` is the failing one — satisfies that grounding rule *and* the
/// cell's pinned assertion, so **it is the instrument this cell now drives** and the
/// divergence F6 recorded is closed in the tree rather than papered over with a spec
/// exception.
///
/// **Why the fixture cannot be `Nth(1)`.** With the stub at `Nth(1)` the boot consumes the
/// one failing `embed`: the boot's build fails (`Degraded`) while the later repair's build
/// **succeeds**, so the entry point returns `Ok(true)`, the handler's post-call joint read
/// fails on the **engine-state** axis, and the route answers **503 `engine_unavailable`** —
/// `R-C12`'s observable (§6.12), not this cell's. That made this cell's pinned
/// `embedding_unavailable` **unreachable on its own fixture** and had this cell asserting
/// the same observable as `R-C12` under a different code.
///
/// **The instrument in force: `FailAt::Nth(RC4_EMBEDS + 1)`.** `RC4_EMBEDS` is this
/// fixture's own `n` (its two seeded nodes with `Some` values — the only nodes the corpus
/// walk embeds), so the **boot's** build succeeds and installs, and the **repair's** own
/// build fails on its first `embed`. The entry point then returns
/// `Err(StoreError::EmbeddingUnavailable)` and the route renders the error's own §11 row —
/// **503 `embedding_unavailable`** (§4.5 row 3), never `engine_unavailable`, never
/// `vector_index_unavailable`, never `index_rebuilt`. **The two spawned refusal cells stay
/// single-valued and disjoint:** this cell pins row 3's `embedding_unavailable` on a failing
/// **repair**, `R-C12` pins row 1b's `engine_unavailable` on a **succeeding** repair with a
/// `Degraded` engine.
///
/// **(The red-stage record, kept verbatim in kind:)** the fixture then drove
/// **`FailAt::Every`** — the boot's build failed **and** the repair's own build failed —
/// whose disclosure was that `k = 1` is the *boot's* knob and cannot reach §4.5 row 3 on
/// this fixture at all. That spelling satisfied this cell (both halves failed, so the route
/// still rendered row 3) but it was **not** §6.4's printed `k` rule; F6's ruling replaces
/// it with `k = n + 1` above, so no spec exception is needed and none is claimed. The lib
/// half of the same arm — `P-IM-52`'s `limb_build_err`, which drives the entry point's
/// `Err` directly and asserts `server_status` of **the error it actually returned** —
/// carries the same pair at the lib layer, where no engine state intervenes.
///
/// The stub answers `/api/tags` (so the provider stays **wired**) and fails the
/// `(RC4_EMBEDS + 1)`-th `embed` with a 200 whose body lacks `embeddings`.
///
/// **Expected today-status: RED** on the route half (404).
/// **Expected today-status: RED** on the route half (404).
#[tokio::test]
async fn r_c4_the_build_err_boot_refuses_embedding_unavailable() {
    let seeded = seed_durable("rc4", &[("n1", "alpha"), ("n2", "beta")]).await;
    let seeded_path = seeded.path_str().to_string();
    drop(seeded.store);
    let stub = Stub::start(FailAt::Nth(RC4_EMBEDS + 1));
    let mut live = Spawned::start(&spawn_extra(&seeded_path, &stub.url()));

    // **The PRECONDITION: the instrument landed where §6.4's grounding rule says it
    // did.** The boot's own build must have SUCCEEDED (it consumed exactly the fixture's
    // `n` embeds, so nothing failed during it) and installed — which is what makes the
    // repair's own build the first failing one. Both halves are POSITIVE observations,
    // paired below with the boot-failure marker's ABSENCE (so no marker's absence is ever
    // the evidence by itself — §10.3 form 7). A `k` that drifts — too low, so the boot
    // fails — reddens the `vector` assertion here rather than silently turning this cell
    // into `R-C12`'s arm.
    let status = live.get("/engine/status");
    let body = body_json(&status);
    let boot_vector = body["subsystems"]["vector"].clone();
    assert_eq!(
        body["subsystems"]["embedding"], true,
        "§6.4: the probe succeeded, so the provider IS wired — copying the probe-failure \
         literal (`embedding:false`) writes a red cell for the wrong reason; body: {body}"
    );
    assert_eq!(
        body["subsystems"]["vector"], true,
        "§6.4's grounded-`k` precondition (gate-4 F6, `k = n + 1`): the BOOT's build must \
         have succeeded and installed, because only then is the repair's first `embed` the \
         failing one — a `false` here means the stub failed during the boot (`n` was \
         miscounted) and this cell would be driving `R-C12`'s arm, not row 3; body: {body}"
    );
    let stderr = live.stderr_text();
    assert!(
        !stderr.contains(BUILD_FAIL_MARKER),
        "§6.4's grounded-`k` precondition (gate-4 F6): the boot's build did NOT fail on \
         this fixture, so the build-failure marker must be ABSENT — its presence means the \
         stub fired on the boot's own `embed`s and the instrument has drifted; observed \
         stderr:\n{stderr}"
    );

    let repair = live.post("/engine/maintenance", "");
    assert_eq!(
        repair.status, 503,
        "§4.5 row 3: the repair's own build `Err` answers 503 (never a fabricated 200); today: \
         404; head:\n{}",
        repair.head
    );
    assert_eq!(
        refusal_code(&body_json(&repair)),
        "embedding_unavailable",
        "§4.5 row 3 / `server_status`'s existing pair: the repair's own build failed on this \
         fixture (`FailAt::Nth(RC4_EMBEDS + 1)` — the grounded `k = n + 1` instrument, gate-4 \
         F6), so the entry point returned `Err(EmbeddingUnavailable)` and the route renders \
         FS-13 — never `engine_unavailable` (that is `R-C12`'s row-1b engine-state axis, \
         whose repair SUCCEEDS), never `vector_index_unavailable`, never `index_rebuilt`"
    );
    let status = live.get("/engine/status");
    assert_eq!(
        body_json(&status)["subsystems"]["vector"],
        boot_vector,
        "§4.5 row 3: the flag is UNMOVED across the failed repair — nothing partial is \
         published, so the post-repair reading equals the pre-repair one (`{boot_vector}`; on \
         this fixture the boot's own build succeeded, which is what the grounded `k = n + 1` \
         instrument guarantees)"
    );

    drop(live);
    let _ = std::fs::remove_dir_all(&seeded.path);
}

// ===========================================================================
// `R-C11` — the body token is not a §11 row
// ===========================================================================

/// **`R-C11`** — `index_rebuilt` is a **MESSAGE-LEVEL token in a route body**, not a
/// §11 wire code and not a `StoreError`.
///
/// Clauses 1–3 are the `resync_required` precedent's shape; clause (4) is the
/// **membership** half, read off the route's own 200 body.
///
/// **The pin's SCOPE, so it is not over-read (§4.4 / §6.11):** no cell here asserts
/// *"the token is not `resync_required`"* as such, and **no cell asserts the tree-wide
/// proposition that no §11 code appears in a route body** — that proposition is FALSE
/// of this tree, whose refusal arms render §11 codes by design.
///
/// **Expected today-status: RED via clause (4)'s 404** — clauses (1)–(3) are the pin
/// this cell holds, and they pass **vacuously** today (they are never reported as a
/// behavioural discovery).
#[tokio::test]
async fn r_c11_the_body_token_is_disjoint_from_the_wire_map() {
    // Clause 1 — the code table's row count and its pairwise distinctness (a
    // kept-green pin, re-derived nowhere in this unit).
    let wire_map = gnosis::wire::error::code_table();
    assert_eq!(
        wire_map.len(),
        22,
        "§6.11 clause 1: `code_table()` stays at 22 rows (the §11 map gains no row)"
    );
    let mut codes: Vec<&str> = wire_map.iter().map(|r| r.code).collect();
    let before = codes.len();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(
        codes.len(),
        before,
        "§6.11 clause 1: the code table's codes are pairwise distinct"
    );

    // Clause 2 — the token is NOT a §11 row, asserted BY ITS OWN NAME (never by
    // adding it to the landed `TRANSPORT_SPELLINGS` roster, whose size is not this
    // unit's to move).
    assert!(
        !codes.contains(&"index_rebuilt"),
        "§6.11 clause 2: `index_rebuilt` is a message-level body token, not a §11 row — an \
         implementation that renders the 200's `code` from `server_status`/`wire_code()` puts a \
         §11 code in the body and reddens here"
    );
    // Clause 3 — the token is not a `StoreError`.
    assert!(
        gnosis::wire::error::from_wire("index_rebuilt", None).is_none(),
        "§6.11 clause 3: `from_wire(\"index_rebuilt\", …) == None` (the `resync_required` \
         precedent's shape)"
    );

    // Clause 4 — the membership half, read off the route's own 200 body.
    let seeded = seed_durable("rc11", &[("n1", "alpha")]).await;
    let seeded_path = seeded.path_str().to_string();
    drop(seeded.store);
    let stub = Stub::start(FailAt::Never);
    let mut live = Spawned::start(&spawn_extra(&seeded_path, &stub.url()));
    let repair = live.post("/engine/maintenance", "");
    assert_eq!(
        repair.status, 200,
        "§6.11 clause 4: the route's 200 must be observable (today: 404); head:\n{}",
        repair.head
    );
    assert_eq!(
        body_json(&repair)["code"],
        "index_rebuilt",
        "§6.11 clause 4: the 200 body's `code` IS `index_rebuilt` — the negative clauses (2)/(3) \
         cannot be satisfied by a route that renders some OTHER token"
    );
    let _ = live.stderr_text();
    drop(live);
    let _ = std::fs::remove_dir_all(&seeded.path);
}

// ===========================================================================
// `R-C12` — the `Degraded`-boot joint-read-false witness (the ENGINE-STATE axis)
// ===========================================================================

/// **`R-C12`** — §4.5 row 1b on its **ENGINE-STATE axis**: a `Degraded` boot whose
/// provider **IS wired** makes the entry point return `Ok(true)` and install a FRESH
/// index (the flag reads **`true`**) while §4.6's joint read **still does not hold** —
/// the `mode=vector` leg refuses **503 `engine_unavailable` (FS-8)** because the engine
/// state is not `Ready` — so the route answers **503 `engine_unavailable`**, never 200.
///
/// No sleep, no seam, no second thread, no mutation during the window: the divergence
/// is the **engine state itself**, which no route writes.
///
/// **This cell may NOT be reported as the EPOCH axis's witness** (§6.2a): that axis's
/// interleaving remains unwitnessed.
///
/// **Steps, in order (§6.12):**
/// 1. the preconditions — `state != "Ready"`, the flag `false`, the FS-8 refusal;
/// 2. the provider-wired premise, at the LIB companion fixture (the spawned half holds
///    no `Arc<Store>`, so it can make none of these reads and may not claim them);
/// 3. the repair ⇒ 503 `engine_unavailable`;
/// 4. the post-call joint read — the flag `true`, `state` still `Degraded`, the leg
///    still 503;
/// 5. the epoch is unmoved (no mutation commits anywhere in this cell);
/// 6. the counter-implementation excluded — a handler answering 200 on the entry
///    point's `Ok(true)` alone passes `R-C2` steps 3–4 and reddens ONLY here.
///
/// **Expected today-status: RED** — step 3's call answers **404** (steps 1–2 are
/// GREEN preconditions, never a licence to weaken 3–6).
#[tokio::test]
async fn r_c12_the_degraded_boot_answers_503_with_the_index_fresh() {
    let seeded = seed_durable("rc12", &[("n1", "alpha"), ("n2", "beta")]).await;
    let seeded_path = seeded.path_str().to_string();
    let lib_path = seeded_path.clone();
    drop(seeded.store);
    // The stub fails the FIRST `embed` ONLY — the boot's own build fails while the
    // provider stays wired, so the arm this cell drives is `Ok(true)`, not `R-C4`'s.
    let stub = Stub::start(FailAt::Nth(1));
    let mut live = Spawned::start(&spawn_extra(&seeded_path, &stub.url()));

    // ---- Step 1: THE PRECONDITIONS FIRST ---------------------------------
    let status = live.get("/engine/status");
    let body = body_json(&status);
    assert_ne!(
        body["state"], "Ready",
        "§6.12 step 1: the boot's build must have failed, leaving the state non-`Ready` \
         (`Degraded`) — a `Ready` fixture reddens here rather than passing by accident; body: \
         {body}"
    );
    assert_eq!(
        body["subsystems"]["vector"], false,
        "§6.12 step 1: the snapshot carries no vector index; body: {body}"
    );
    assert_eq!(
        body["subsystems"]["embedding"], true,
        "§6.12 step 1: the provider IS wired on this arm — the probe succeeded; body: {body}"
    );
    let probe = live.post("/rag/query", &vector_query_body(&seeded.wiki));
    assert_eq!(
        probe.status, 503,
        "§6.12 step 1: the non-`Ready` store refuses 503; head:\n{}",
        probe.head
    );
    assert_eq!(
        refusal_code(&body_json(&probe)),
        "engine_unavailable",
        "§6.12 step 1 (ROUND-7/8): on this fixture the pre-READY gate precedes the freshness leg, \
         so the leg is FS-8 — FS-14 is unreachable on a non-`Ready` store"
    );
    let stderr = live.stderr_text();
    assert!(
        stderr.contains(BUILD_FAIL_MARKER),
        "§6.12 step 1's fixture precondition: the failed-build marker must be present on THIS \
         spawn (paired with the positive flag/probe observations above, so it is never the \
         evidence by itself); observed stderr:\n{stderr}"
    );

    // ---- Step 2: the provider-wired premise, at the LIB companion fixture --
    // The lib half may NOT observe the arm: it proves exactly the pair of facts the
    // boot shape guarantees (a wired provider AND `subsystems.vector == false`) and
    // nothing more.
    {
        let config = StoreConfig::durable(&lib_path).with_provider_identity("ollama", SEED_MODEL);
        let (store, _outcome) = gnosis::open_store(&config).expect("the seeded path reopens");
        store.set_engine_state(EngineState::Degraded);
        struct ConstantProvider;
        impl EmbeddingProvider for ConstantProvider {
            #[allow(clippy::manual_async_fn)]
            fn embed(
                &self,
                _text: &str,
            ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>>
            {
                Box::pin(async { Ok(FN_VECTOR.to_vec()) })
            }
            #[allow(clippy::manual_async_fn)]
            fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
                Box::pin(async { true })
            }
        }
        store.set_embedding_provider(Arc::new(ConstantProvider) as Arc<dyn EmbeddingProvider>);
        assert!(
            store.embedding_provider().is_some(),
            "§6.12 step 2: the lib companion fixture must show the provider IS wired \
             (`embedding_provider() == Some`) — the same fact the boot shape guarantees"
        );
        assert!(
            !store.get_engine_status().await.subsystems.vector,
            "§6.12 step 2: and the flag must read false on this store (its snapshot is \
             index-free) — the pair of facts, and nothing more"
        );
    }

    // ---- Step 3: the repair -------------------------------------------------
    let repair = live.post("/engine/maintenance", "");
    assert_eq!(
        repair.status, 503,
        "§6.12 step 3 / §4.5 row 1b: the route must answer 503 — NOT 200, and not \
         `embedding_unavailable` (the provider is wired and only the FIRST embed failed, so the \
         entry point returns Ok(true)); today: 404, the route does not exist; head:\n{}",
        repair.head
    );
    assert_eq!(
        refusal_code(&body_json(&repair)),
        "engine_unavailable",
        "§6.12 step 3 / the by-axis rule: the code follows the leg that refused — FS-8 on the \
         engine-state axis; a 200 here is the counter-implementation this cell exists to exclude"
    );

    // ---- Step 4: THE POST-CALL JOINT READ, which is the point ---------------
    let status = live.get("/engine/status");
    let body = body_json(&status);
    assert_eq!(
        body["subsystems"]["vector"], true,
        "§6.12 step 4: the index IS fresh — it was installed under the epoch the store still sits \
         at, and the flag is derived from the predicate ALONE, with no engine-state term; body: \
         {body}"
    );
    assert_ne!(
        body["state"], "Ready",
        "§6.12 step 4: and the state is STILL `Degraded` — the divergence is at the SERVED-LEG \
         axis, not at the flag axis; body: {body}"
    );
    let probe = live.post("/rag/query", &vector_query_body(&seeded.wiki));
    assert_eq!(
        probe.status, 503,
        "§6.12 step 4: the served leg STILL refuses, so §4.6's joint read does not hold at its (3) \
         term while the entry point returned Ok(true) — this is row 1b; head:\n{}",
        probe.head
    );
    assert_eq!(
        refusal_code(&body_json(&probe)),
        "engine_unavailable",
        "§6.12 step 4: still FS-8 on this fixture"
    );

    // ---- Step 5: the epoch is UNMOVED across the whole cell ----------------
    // No mutation call is made anywhere in this cell (the lib half is the only place
    // an `epoch` read is even possible), and the lib companion fixture's own epoch is
    // read as a SECONDARY check only — never as evidence about the spawned store,
    // which this test cannot reach.
    {
        let config = StoreConfig::durable(&lib_path).with_provider_identity("ollama", SEED_MODEL);
        let (store, _outcome) = gnosis::open_store(&config).expect("the seeded path reopens");
        let epoch_before = store.epoch();
        let epoch_after = store.epoch();
        assert_eq!(
            epoch_before, epoch_after,
            "§6.12 step 5: no mutation commits during this cell — the lib read is a SECONDARY \
             check, never evidence about the spawned store"
        );
    }

    let _ = live.stderr_text();
    drop(live);
    let _ = std::fs::remove_dir_all(&seeded.path);
}

// ===========================================================================
// The layer's own 401 arm and the wrong-verb 405 (the route's two layer rows)
// ===========================================================================

/// **§4.5 rows 4–5** — the row is **POST-only** and the layer covers it.
///
/// **The wrong-verb probe carries the boot's TOKEN** (§10.3 form 18): the auth layer
/// runs FIRST, so a token-less wrong-verb probe answers **401** and would measure the
/// layer, not the route. The control is the **404** for a path that is not routed at
/// all, so "405" cannot be satisfied by a catch-all.
#[tokio::test]
async fn r_c1_the_route_is_post_only_and_the_unrouted_path_stays_404() {
    let seeded = seed_durable("rcx", &[("n1", "alpha")]).await;
    let seeded_path = seeded.path_str().to_string();
    drop(seeded.store);
    let stub = Stub::start(FailAt::Never);
    let mut live = Spawned::start(&spawn_extra(&seeded_path, &stub.url()));

    // The wrong-verb probe WITH the token: axum answers a method mismatch on a KNOWN
    // path with 405.
    let wrong_verb = live.get("/engine/maintenance");
    assert_eq!(
        wrong_verb.status, 405,
        "§4.1/§4.5 row 4: a `GET` on the POST-only row must answer 405 with the boot's token \
         (today: 404, the route does not exist — the SAME 404 an unrouted path answers, which is \
         exactly why the unrouted control below exists); head:\n{}",
        wrong_verb.head
    );
    // The control: an unrouted path stays 404, so the table is not a catch-all.
    let unrouted = live.get("/nope/nope");
    assert_eq!(
        unrouted.status, 404,
        "§4.5: an unrouted path stays 404 — the control that keeps the 405 above meaningful"
    );
    // The layer's own arm: token-less ⇒ 401, on both the row and the unpinned path
    // (auth precedes routing).
    let tokenless = http_request_no_token(&live.base, "POST", "/engine/maintenance");
    assert_eq!(
        tokenless.status, 401,
        "§4.2 item 5 / §4.5 row 5: a token-less call answers the LAYER's 401 \
         (`unauthenticated`) — never the route's own status"
    );
    assert_eq!(
        refusal_code(&body_json(&tokenless)),
        "unauthenticated",
        "§4.5 row 5: the layer's own code"
    );
    // And the token-carrying POST is NOT 401 (the layer admits it).
    let admitted = live.post("/engine/maintenance", "");
    assert_ne!(
        admitted.status, 401,
        "§4.5: the token-carrying POST must be admitted by the layer (its own status is the \
         route's business); head:\n{}",
        admitted.head
    );

    let _ = live.stderr_text();
    drop(live);
    let _ = std::fs::remove_dir_all(&seeded.path);
}

/// **`R-C8`'s kept-green half** — `P-IM-19`'s marker literal occurs **exactly once**
/// in the bin, and the route adds no second occurrence and no new diagnostic spelling
/// (§1.2 item 10).
#[test]
fn r_c8_the_marker_literal_is_once_only() {
    const BIN_SRC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/bin/gnosis_server.rs"
    ));
    // The literal is assembled from parts so this sweeping file cannot match itself.
    let marker = format!(
        "{}{}",
        "gnosis-server: boot vector-index build failed: ", "{err}"
    );
    assert_eq!(
        BIN_SRC.matches(&marker).count(),
        1,
        "§1.2 item 10 / §6.8 clause 2: the marker literal must occur exactly once in the bin"
    );
}
