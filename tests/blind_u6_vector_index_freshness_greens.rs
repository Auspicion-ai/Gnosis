//! **BLIND** greens for **U6** — the vector-index freshness/honesty predicate and the
//! provider request-timeout knob.
//!
//! This file is a **blind set** (gate 5): every expectation below is derived from the
//! **documentation alone**, and **no `src/` file was read** to discover a symbol, a
//! semantic, a shape or a behaviour. The author of this set did not read the unit's own
//! test layer (`tests/props_gnosis_server.rs`'s U6 rows,
//! `tests/u6_vector_freshness_conformance.rs`,
//! `tests/u5_boot_vector_index_conformance.rs`) either, so this is not a
//! self-verification of those.
//!
//! Derived-from cells (each scenario names its own cell in its doc comment):
//!
//! * `docs/specs/p2-gnosis-server.md` **§9.5.6** — the predicate
//!   `vector_index_is_fresh(snapshot, store) ≜ snapshot.vectors.is_some() ∧ snapshot.epoch == store.epoch()`,
//!   its surface table (#1–#6), the per-site consultation clause (the two EXPLICIT sites
//!   refuse with `VectorIndexUnavailable`; the `hybrid`/fusion site consults the SAME
//!   predicate with the refuse **suppressed**), the valid/fail state table (states 1–9),
//!   the knob's five-part contract, the `(R1)`–`(R7)` mechanism (`(R2)` branch table,
//!   the `(R2)` edge-form policy, `(R3)` the seam, `(R4)`'s `RT(1)`–`RT(3)` text forms,
//!   `(R5)`'s ten instances, `(R6)`'s five edge forms), `P-IM-16`…`P-IM-19`/`P-SM-8`/`P-TP-6`,
//!   the `U6 RED-STAGE AMENDMENT` (the re-homed `P-IM-19` observable and its
//!   **NOT DERIVABLE** spawned-stderr half).
//! * §5.8 (the amended `vector` predicate + the shape-not-values freeze), §5.9 (the
//!   explicit-leg-errors / fusion-degrades ruling + the FS-14 reachability instances),
//!   §10 (`POST /rag/query`'s U6 instance; `GET /engine/status`'s always-200), §11
//!   ("U6 adds no row" — the 21-row map, the U6 register lives in §9.5.6), §12 item 5,
//!   §13's U6 bullet, §U1's U6 bullets.
//! * §9.5.3 (execution-plan form: hermeticity — **no case reads or sets the process
//!   environment** for the property-layer halves), §9.5.4 (row notes), and §9.5.5's
//!   *corpus seeding* clause (the only pinned recipe that drives a populated corpus).
//! * `docs/specs/engine-wire-contract.md` **§9.1** (the `vector` flag) and **§12**
//!   (V-8.1/V-8.2 goldens + the provider-absent boot's `Unavailable`/`lastError:null`
//!   sentence).
//! * `docs/specs/p2-gnosis-server-live-pending-battery.md` **§3.6 `R-L4`** — U6's
//!   contract-only live row (the four criteria this set re-derives as blind scenarios;
//!   its PARK status is a pre-landing record and is reported, not asserted).
//! * `docs/decisions.md`'s `GNOSIS-SERVER-TIMEOUT-KNOB` (the knob's four read forms,
//!   default, band and fail-closed rule) and `ENGINE-DURABLE-INDEX-PERSISTENCE` (the
//!   boundary: the runtime freshness predicate stays **epoch-only**; provider/model
//!   identity is D-D1's load-time key and unlanded).
//! * `docs/defects.md`'s `U5-ADV-1` (the defect class U6 closes) and `U5-ADV-2` (the
//!   bound whose absence `P-TP-6` removes).
//!
//! Two driving details were **not** derivable from the docs' cells and are used as
//! *driving* detail only (never as an expectation):
//!
//! 1. the precise `EdgeKind::DocHead`/`DocEnd` endpoint ids of a well-formed graph
//!    (§9.5.5's corpus-seeding clause prints the two edges with `NodeId(…)` elided);
//!    the `ROOT`/`END` sentinels are taken from the repo's own fixture shape;
//! 2. the Ollama-compatible wire shapes of a *test* stub provider's `/api/tags` and
//!    `/api/embed` responses (the contract pins only that a stub answering within the
//!    bound makes the probe `Reachable`; both `embedding` and `embeddings` keys are
//!    returned so neither plausible shape is excluded).
//!
//! Hermeticity: no scenario reads the ambient process environment; every spawn passes
//! an explicit environment (the provider vars removed, or the knob set), so the suite is
//! identical with and without `GNOSIS_SERVER_OLLAMA_URL`.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::io::{BufRead, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::pin::Pin;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gnosis::{
    provider_client, resolve_provider_timeout, server_status, vector_index_is_fresh,
    CreateDocumentRequest, DerivedIndexes, DocumentId, Edge, EdgeKind, EmbeddingProvider,
    EngineState, EngineSubsystems, FieldType, Graph, Node, NodeId, QueryMode, RagQueryOptions,
    RagResult, RagStore, Store, StoreError, UpdateDocumentRequest, VectorIndex, WikiId,
    PROVIDER_REQUEST_TIMEOUT,
};

/// The bin's own file — the witness anchor `(R4)` pins
/// (`include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/gnosis_server.rs"))`).
const BIN_SRC: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/bin/gnosis_server.rs"
));
/// The derivation site's file — `P-SM-8`'s witness anchor (`/src/store/mod.rs`).
const STORE_SRC: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/store/mod.rs"));
/// The live bin (`CARGO_BIN_EXE_gnosis-server`).
const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");

/// V-8.2's fixed DEGRADED `lastError` (engine-wire-contract §12; "the store's fixed
/// message … rewording it is not authorized").
const V8_2_LAST_ERROR: &str = "a non-core subsystem (embedding/reranker) is unavailable";

/// `P-IM-19`'s marker literal (surface #4; `P-IM-19`; the RED-STAGE AMENDMENT keeps the
/// literal, its failure-only firing and its order **before** the composition).
const BUILD_FAIL_MARKER: &str = "gnosis-server: boot vector-index build failed: ";

/// The knob's name (`GNOSIS-SERVER-TIMEOUT-KNOB`, surface #5, `RT(1)`).
const KNOB: &str = "GNOSIS_SERVER_OLLAMA_TIMEOUT_MS";

// ===========================================================================
// Fixtures
// ===========================================================================

/// A deterministic provider that counts its `embed` calls — `P-IM-17`'s
/// "the injected provider's `embed` call count == 0 on that path".
#[derive(Debug)]
struct CountingProvider {
    calls: Arc<AtomicUsize>,
    vector: Vec<f32>,
}

impl CountingProvider {
    fn new(vector: Vec<f32>) -> Self {
        Self {
            calls: Arc::new(AtomicUsize::new(0)),
            vector,
        }
    }
    fn arm(&self) -> Arc<AtomicUsize> {
        Arc::clone(&self.calls)
    }
}

impl EmbeddingProvider for CountingProvider {
    #[allow(clippy::manual_async_fn)]
    fn embed(
        &self,
        _text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let v = self.vector.clone();
        Box::pin(async move { Ok(v) })
    }
    #[allow(clippy::manual_async_fn)]
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

/// The full-corpus provider of the vector leg's query embedding: the same fixed vector
/// the fixtures put in the index, so a served leg yields a hit for the covered node.
const FN_VECTOR: [f32; 3] = [1.0, 0.0, 0.0];

fn provider() -> Arc<CountingProvider> {
    Arc::new(CountingProvider::new(FN_VECTOR.to_vec()))
}

/// A `VectorIndex` holding exactly the given `(document, node)` full-field entries with
/// the fixture vector.
fn index_of(entries: &[(DocumentId, NodeId)]) -> VectorIndex {
    let mut map: HashMap<(DocumentId, NodeId, FieldType), Vec<f32>> = HashMap::new();
    for (d, n) in entries {
        map.insert((d.clone(), n.clone(), FieldType::Full), FN_VECTOR.to_vec());
    }
    VectorIndex { entries: map }
}

/// An index-bearing snapshot labelled with the given epoch (`DerivedIndexes` has the
/// three field terms `lexical`/`vectors`/`epoch`, §9.5.6).
fn snapshot_with(index: VectorIndex, epoch: u64) -> DerivedIndexes {
    DerivedIndexes {
        lexical: None,
        vectors: Some(index),
        epoch,
    }
}

/// §9.5.5's *corpus seeding* clause, steps 1–4: one wiki, one document, then one
/// `update_document` carrying the node corpus and exactly one `DocHead` + one `DocEnd`
/// edge. Returns `(wiki, document, node)`.
async fn seed_corpus(store: &Store, text: &str) -> (WikiId, DocumentId, NodeId) {
    let wiki = store.create_wiki("blind-u6").await.expect("wiki").wiki_id;
    let doc = store
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: "blind-u6".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("document");
    let document_id = doc.document_id.clone();
    let node_id = NodeId("n1".to_string());
    let graph = Graph {
        nodes: vec![Node {
            document_id: document_id.clone(),
            node_id: node_id.clone(),
            kind: gnosis::NodeKind::Content,
            value: Some(text.to_string()),
            fact_key: None,
            target: None,
        }],
        edges: vec![
            Edge {
                source: (document_id.clone(), NodeId("ROOT".to_string())),
                target: (document_id.clone(), node_id.clone()),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (document_id.clone(), node_id.clone()),
                target: (document_id.clone(), NodeId("END".to_string())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    };
    let current = store.get_document(&document_id).await.expect("current");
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
        .expect("seeded graph");
    (wiki, document_id, node_id)
}

fn opts(wiki: &WikiId, mode: QueryMode) -> RagQueryOptions {
    RagQueryOptions {
        wiki_id: Some(wiki.clone()),
        mode: Some(mode),
        top_k: Some(10),
        ..Default::default()
    }
}

/// The `(document, node)` identity set of a result — the shape-blind observable
/// (§9.5.6: `node_snippet` is **not** the observable; the outcome is).
fn hit_set(r: &RagResult) -> HashSet<(String, String)> {
    r.results
        .iter()
        .map(|i| (format!("{:?}", i.document_id), format!("{:?}", i.node_id)))
        .collect()
}

/// The store seam set the U6 rows read: a real `Store`, the provider wired through the
/// existing seam, the READY state applied by the existing setter.
fn ready_store(p: &Arc<CountingProvider>) -> Arc<Store> {
    let s = Arc::new(Store::new());
    s.set_embedding_provider(Arc::clone(p) as Arc<dyn EmbeddingProvider>);
    s.set_engine_state(EngineState::Ready);
    s
}

fn all_flags(v: bool) -> EngineSubsystems {
    EngineSubsystems {
        store: v,
        graph: v,
        lexical: v,
        vector: v,
        embedding: v,
        reranker: v,
    }
}

// ===========================================================================
// Text-witness helpers (`(R4)`'s pinned anchor: `include_str!` + `CARGO_MANIFEST_DIR`)
// ===========================================================================

/// Index of the bracket matching the opener at `open_idx`, skipping line comments and
/// string literals. Panics rather than guesses if the text is unbalanced.
fn matching(src: &str, open_idx: usize) -> usize {
    let bytes = src.as_bytes();
    let open = bytes[open_idx] as char;
    let close = match open {
        '{' => '}',
        '(' => ')',
        '[' => ']',
        other => panic!("not an opener: {other}"),
    };
    let mut depth = 0usize;
    let mut i = open_idx;
    let mut in_str = false;
    let mut escaped = false;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if c == '"' {
            in_str = true;
            i += 1;
            continue;
        }
        if c == '/' && i + 1 < bytes.len() && bytes[i + 1] as char == '/' {
            while i < bytes.len() && bytes[i] as char != '\n' {
                i += 1;
            }
            continue;
        }
        if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return i;
            }
        }
        i += 1;
    }
    panic!("unbalanced '{open}' at byte {open_idx}");
}

/// The body (inside the braces) of the first **definition** of `fn <name>` in `src` — a
/// declaration ending in `;` (the trait's) is skipped, so the impl's body is found.
fn fn_body<'a>(src: &'a str, name: &str) -> &'a str {
    let needle = format!("fn {name}");
    let mut from = 0usize;
    loop {
        let start = src[from..]
            .find(&needle)
            .map(|o| from + o)
            .unwrap_or_else(|| panic!("no `fn {name}` in the witnessed file"));
        let after = start + needle.len();
        let brace = src[after..].find('{').map(|o| after + o);
        let semi = src[after..].find(';').map(|o| after + o);
        match (brace, semi) {
            (Some(b), Some(s)) if s < b => {
                from = after;
                continue;
            }
            (Some(b), _) => {
                let end = matching(src, b);
                return &src[b + 1..end];
            }
            (None, _) => panic!("no body for `fn {name}`"),
        }
    }
}

/// The field term `name:` inside the struct literal whose opening brace is at
/// `open_idx`, up to the next top-level comma — `None` when the literal has no such term.
fn field_term_opt<'a>(src: &'a str, open_idx: usize, name: &str) -> Option<&'a str> {
    let end = matching(src, open_idx);
    let body = &src[open_idx..end];
    let needle = format!("{name}:");
    let at = body.find(&needle)?;
    let vstart = at + needle.len();
    let bytes = body.as_bytes();
    let mut i = vstart;
    let mut depth = 0i32;
    while i < bytes.len() {
        let c = bytes[i] as char;
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => break,
            _ => {}
        }
        i += 1;
    }
    Some(body[vstart..i].trim())
}

fn field_term<'a>(src: &'a str, open_idx: usize, name: &str) -> &'a str {
    field_term_opt(src, open_idx, name)
        .unwrap_or_else(|| panic!("no `{name}:` field term in the literal at byte {open_idx}"))
}

/// The opening-brace index of a `head {` literal at or after `from`.
fn literal_brace(src: &str, head: &str, from: usize) -> Option<usize> {
    let at = src[from..].find(head)? + from;
    let brace = src[at..].find('{')? + at;
    Some(brace)
}

fn squish(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ===========================================================================
// Live-bin harness
// ===========================================================================

fn free_port() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    l.local_addr().expect("local addr").port()
}

// ---------------------------------------------------------------------------
// §AUTH (`docs/specs/engine-transport-auth-spec.md` §3.3/§4.6, §6.2 row 12) —
// the spawn-channel hand-over: the boot writes ONE labelled line on the child's
// **stdout** before the port answers, and every non-exempt request must present
// it as `Authorization: Bearer <token>`. `GET /engine/status` is the ONE exempt
// route, so the readiness poll below needs no token.
// ---------------------------------------------------------------------------

/// §7.3 — the hand-over frame's fixed prefix; the token is the line's only
/// variable part, read as OPAQUE data (never trimmed, decoded or re-encoded).
const AUTH_FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// The tokens this process has read, keyed by the spawn's base URL — so a test
/// that spawns two servers keeps two distinct secrets.
static AUTH_TOKENS: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());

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

/// §3.3/§9.2 note 3 — read the child's FIRST frame-matching stdout line and take
/// the remainder after the fixed prefix. The line is written before the bind, so
/// reading it first and polling the exempt status route second is race-free.
fn read_hand_over_line(child: &mut Child) -> String {
    let stdout = child
        .stdout
        .take()
        .expect("§6.2 row 12: the child's stdout must be PIPED, not inherited or nulled");
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    loop {
        line.clear();
        let read = reader
            .read_line(&mut line)
            .expect("read the child's stdout");
        assert_ne!(
            read, 0,
            "§3.3: the child closed stdout before writing its hand-over line"
        );
        if let Some(token) = line.strip_prefix(AUTH_FRAME_PREFIX) {
            return token.trim_end_matches('\n').to_string();
        }
    }
}

/// A client that presents the boot's token on EVERY request. A request-level
/// header still wins over this default, so a probe that must send none (or a
/// wrong one) uses a plain client instead.
#[allow(dead_code)]
fn authed_client(base: &str) -> reqwest::Client {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(&format!("Bearer {}", token_for(base)))
            .expect("the frame's token is a valid header value"),
    );
    reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .expect("build the transport client")
}

/// A spawn of the real `gnosis-server` on an ephemeral loopback port with an explicit
/// environment: the three provider vars are **removed** from the inherited environment
/// first (hermetic), then `extra` is applied. The child's stderr goes to a temp file
/// (never a pipe read to EOF while the child is alive), so the diagnostic line can be
/// inspected without deadlocking.
struct Spawned {
    child: Child,
    base: String,
    stderr_path: std::path::PathBuf,
}

impl Spawned {
    async fn start(extra: &[(&str, &str)]) -> Self {
        let port = free_port();
        let stderr_path =
            std::env::temp_dir().join(format!("gnosis-u6-blind-{}-{port}.err", std::process::id()));
        let stderr_file = std::fs::File::create(&stderr_path).expect("stderr file");
        let mut cmd = Command::new(SERVER_BIN);
        cmd.arg("--port")
            .arg(port.to_string())
            .env_remove("GNOSIS_SERVER_OLLAMA_URL")
            .env_remove("GNOSIS_SERVER_OLLAMA_MODEL")
            .env_remove(KNOB)
            // §5.1 item 6 / §6.5 (hermeticity): D-D1's fifth configuration read is
            // stripped for every spawned server, exactly as the provider forms are —
            // a developer machine with `GNOSIS_SERVER_STORE_PATH` set must not make a
            // spawned test server boot durable against a real path.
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
        let client = authed_client(&base);
        for _ in 0..200 {
            if let Ok(resp) = client
                .get(format!("{base}/engine/status"))
                .timeout(Duration::from_millis(300))
                .send()
                .await
            {
                if resp.status().is_success() {
                    break;
                }
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        Self {
            child,
            base,
            stderr_path,
        }
    }

    async fn status_raw(&self) -> (u16, String) {
        let resp = authed_client(&self.base)
            .get(format!("{}/engine/status", self.base))
            .send()
            .await
            .expect("GET /engine/status");
        let code = resp.status().as_u16();
        let text = resp.text().await.expect("status body");
        (code, text)
    }

    async fn status_json(&self) -> (u16, serde_json::Value) {
        let (code, text) = self.status_raw().await;
        (code, serde_json::from_str(&text).expect("status is JSON"))
    }

    /// `POST /rag/query` with the F2 envelope (§5.3: `{"schemaVersion":1,
    /// "idFormat":"opaque-string-v1","payload":{…}}`; the response payload is the bare
    /// `RagResult`, and an error is the envelope's `{code,message}` payload).
    async fn post_query(&self, payload: serde_json::Value) -> (u16, serde_json::Value) {
        let body = serde_json::json!({
            "schemaVersion": 1,
            "idFormat": "opaque-string-v1",
            "payload": payload,
        });
        let resp = authed_client(&self.base)
            .post(format!("{}/rag/query", self.base))
            .json(&body)
            .send()
            .await
            .expect("POST /rag/query");
        let code = resp.status().as_u16();
        let text = resp.text().await.expect("query body");
        (
            code,
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("body not JSON: {e}: {text}")),
        )
    }

    /// `POST <path>` with a CRUD envelope (p1a §4.2: the same F2 envelope whose `payload`
    /// carries `method` + `args`; every mutating method carries the `caller`).
    async fn post_crud(&self, path: &str, method: &str, args: serde_json::Value) -> u16 {
        let body = serde_json::json!({
            "schemaVersion": 1,
            "idFormat": "opaque-string-v1",
            "payload": {"method": method, "args": args},
        });
        let resp = authed_client(&self.base)
            .post(format!("{}{path}", self.base))
            .json(&body)
            .send()
            .await
            .expect("POST crud");
        let code = resp.status().as_u16();
        let text = resp.text().await.expect("crud body");
        assert!(
            code < 500,
            "the mutation surface must work for the scenario to mean anything: {code} {text}"
        );
        code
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

/// A minimal Ollama-compatible loopback stub: `/api/tags` and `/api/embed`, each with a
/// configurable delay, so both the probe and the embed leg can be driven past a bound.
struct Stub {
    port: u16,
    stop: Arc<AtomicBool>,
    embed_calls: Arc<AtomicUsize>,
}

impl Stub {
    fn start(tags_delay: Duration, embed_delay: Duration) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("stub bind");
        let port = listener.local_addr().expect("stub addr").port();
        listener.set_nonblocking(true).expect("nonblocking");
        let stop = Arc::new(AtomicBool::new(false));
        let embed_calls = Arc::new(AtomicUsize::new(0));
        let stop_t = Arc::clone(&stop);
        let calls_t = Arc::clone(&embed_calls);
        std::thread::spawn(move || {
            while !stop_t.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let calls = Arc::clone(&calls_t);
                        std::thread::spawn(move || {
                            let _ = serve_stub(stream, tags_delay, embed_delay, calls);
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
            embed_calls,
        }
    }

    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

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
    tags_delay: Duration,
    embed_delay: Duration,
    embed_calls: Arc<AtomicUsize>,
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
    let head = String::from_utf8_lossy(&buf).to_string();
    let path = head
        .lines()
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .unwrap_or("/")
        .to_string();
    let body = if path.contains("/api/tags") {
        std::thread::sleep(tags_delay);
        r#"{"models":[{"name":"stub:latest","model":"stub:latest"}]}"#.to_string()
    } else if path.contains("/api/embed") {
        embed_calls.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(embed_delay);
        r#"{"embedding":[1.0,0.0,0.0],"embeddings":[[1.0,0.0,0.0]]}"#.to_string()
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

// ===========================================================================
// A. The freshness predicate (`P-IM-16`, surface #1/#2/#3)
// ===========================================================================

/// **`P-IM-16` / surface #1** — the predicate is the conjunction
/// `vectors.is_some() ∧ snapshot.epoch == store_epoch`, and a `vectors: None` snapshot is
/// **never** fresh (the `is_some()` term short-circuits).
#[tokio::test]
async fn blind_u6_a01_the_predicate_is_the_pinned_conjunction_and_none_is_never_fresh() {
    let store = Store::new();
    let idx = index_of(&[(DocumentId("doc-1".into()), NodeId("n1".into()))]);

    // (vectors, snapshot.epoch, store_epoch, expected).
    let cases: [(Option<VectorIndex>, u64, u64, bool); 7] = [
        (None, 0, 0, false),
        (None, 0, 5, false),
        (None, 9, 9, false),
        (Some(idx.clone()), 4, 4, true),
        (Some(idx.clone()), 3, 4, false),
        (Some(idx.clone()), 5, 4, false),
        (Some(idx), 0, 0, true),
    ];
    for (vectors, snap_epoch, store_epoch, want) in cases {
        let snap = DerivedIndexes {
            lexical: None,
            vectors,
            epoch: snap_epoch,
        };
        assert_eq!(
            vector_index_is_fresh(&snap, store_epoch),
            want,
            "predicate over (vectors.is_some()={}, snap.epoch={snap_epoch}, store_epoch={store_epoch})",
            snap.vectors.is_some()
        );
        // The pinned decomposition, element-wise, on the same inputs.
        assert_eq!(
            vector_index_is_fresh(&snap, store_epoch),
            snap.vectors.is_some() && snap.epoch == store_epoch
        );
    }
    // Totality/purity: repeated calls agree, and nothing moved.
    let snap = DerivedIndexes {
        lexical: None,
        vectors: Some(index_of(&[])),
        epoch: store.epoch(),
    };
    let first = vector_index_is_fresh(&snap, store.epoch());
    let second = vector_index_is_fresh(&snap, store.epoch());
    assert_eq!(first, second);
    assert_eq!(store.epoch(), 0);
}

/// **`P-IM-16`** — "the freshness term is an **equality**, so a snapshot whose epoch is
/// *ahead* of the store's is likewise not fresh (no 'later than' reading)".
#[tokio::test]
async fn blind_u6_a02_the_epoch_term_is_an_equality_not_a_later_than_reading() {
    let store = Arc::new(Store::new());
    store.create_wiki("w").await.expect("wiki");
    let now = store.epoch();
    assert!(now > 0, "the seed must move the store's epoch");

    let idx = index_of(&[(DocumentId("doc-1".into()), NodeId("n1".into()))]);
    let behind = snapshot_with(idx.clone(), now - 1);
    let aligned = snapshot_with(idx.clone(), now);
    let ahead = snapshot_with(idx, now + 7);
    assert!(!vector_index_is_fresh(&behind, now));
    assert!(vector_index_is_fresh(&aligned, now));
    assert!(!vector_index_is_fresh(&ahead, now));

    // And the derived flag agrees, state by state, on ONE bound clone per state.
    for snap in [behind, aligned, ahead] {
        store.swap_snapshot(snap.clone());
        let bound = store.snapshot();
        let flag = store.get_engine_status().await.subsystems.vector;
        assert_eq!(
            flag,
            bound.vectors.is_some() && bound.epoch == store.epoch(),
            "flag must be the predicate on the same bound clone"
        );
        assert_eq!(
            vector_index_is_fresh(&bound, store.epoch()),
            bound.vectors.is_some() && bound.epoch == store.epoch()
        );
    }
}

/// **`P-IM-16` / state 9** — the status surface reports the honest value in every state
/// and `get_engine_status` is **always 200-shaped** (no fail-state on the status route;
/// here: it is total and never panics across the three snapshot shapes).
#[tokio::test]
async fn blind_u6_a03_the_flag_covers_the_three_snapshot_shapes_honestly() {
    let p = provider();
    let store = ready_store(&p);
    store.create_wiki("w").await.expect("wiki");
    let now = store.epoch();

    // unbuilt (no index at all).
    store.swap_snapshot(DerivedIndexes::default());
    assert!(!store.get_engine_status().await.subsystems.vector);

    // stale (index-bearing, epoch behind).
    let idx = index_of(&[(DocumentId("doc-1".into()), NodeId("n1".into()))]);
    store.swap_snapshot(snapshot_with(idx.clone(), now - 1));
    assert!(!store.get_engine_status().await.subsystems.vector);

    // fresh (index-bearing, epoch equal).
    store.swap_snapshot(snapshot_with(idx, store.epoch()));
    assert!(store.get_engine_status().await.subsystems.vector);
}

/// **`P-IM-16`** — "the value is a **projection**: `set_subsystems` … changes nothing,
/// and no mutator writes a mask".
#[tokio::test]
async fn blind_u6_a04_the_flag_is_a_projection_never_a_stored_mask() {
    let p = provider();
    let store = ready_store(&p);
    store.create_wiki("w").await.expect("wiki");
    let idx = index_of(&[(DocumentId("doc-1".into()), NodeId("n1".into()))]);
    store.swap_snapshot(snapshot_with(idx.clone(), store.epoch()));

    store.set_subsystems(all_flags(false));
    assert!(
        store.get_engine_status().await.subsystems.vector,
        "an inert set_subsystems write must not change the derived flag"
    );
    store.swap_snapshot(snapshot_with(idx, store.epoch() - 1));
    store.set_subsystems(all_flags(true));
    assert!(
        !store.get_engine_status().await.subsystems.vector,
        "a stored true mask must not survive the stale snapshot"
    );
}

// ===========================================================================
// B. The stale refusal and the fusion degradation (`P-IM-17`, §5.9, states 3/4/5/6/8)
// ===========================================================================

/// **`P-IM-17` / state 3** — a READY store whose snapshot carries a **stale** index:
/// flag `false`, and a `mode=vector` `rag_query` is `Err(VectorIndexUnavailable)` ⇒
/// §11's **503 `vector_index_unavailable`** — never a 200 with missing hits.
#[tokio::test]
async fn blind_u6_b01_a_stale_index_on_a_ready_store_is_fs14_not_a_silent_200() {
    let p = provider();
    let store = ready_store(&p);
    let (wiki, doc, node) = seed_corpus(&store, "alpha beta gamma").await;
    let idx = index_of(&[(doc.clone(), node.clone())]);
    store.swap_snapshot(snapshot_with(idx.clone(), store.epoch() - 1));

    assert!(!store.get_engine_status().await.subsystems.vector);
    let err = store
        .rag_query("alpha", &opts(&wiki, QueryMode::Vector))
        .await
        .expect_err("a stale index must not be served");
    assert_eq!(err, StoreError::VectorIndexUnavailable);
    assert_eq!(server_status(&err), Some((503, "vector_index_unavailable")));

    // The aligned control on the SAME fixture serves.
    store.swap_snapshot(snapshot_with(idx.clone(), store.epoch()));
    assert!(store.get_engine_status().await.subsystems.vector);
    let ok = store
        .rag_query("alpha", &opts(&wiki, QueryMode::Vector))
        .await
        .expect("a fresh index serves");
    assert!(hit_set(&ok).contains(&(format!("{:?}", doc), format!("{:?}", node))));

    // "behind AND ahead": the epoch term is an equality, so an index labelled AHEAD of
    // the store is stale too, and the leg refuses it just as loudly.
    store.swap_snapshot(snapshot_with(
        index_of(&[(doc.clone(), node.clone())]),
        store.epoch() + 3,
    ));
    assert!(!store.get_engine_status().await.subsystems.vector);
    let err = store
        .rag_query("alpha", &opts(&wiki, QueryMode::Vector))
        .await
        .expect_err("an ahead-labelled index is stale and must not be served");
    assert_eq!(err, StoreError::VectorIndexUnavailable);
    assert_eq!(server_status(&err), Some((503, "vector_index_unavailable")));
}

/// **state 4** — READY with `vectors: None`: the same existing FS-14 outcome (the epoch
/// term is unreachable because `is_some()` short-circuits).
#[tokio::test]
async fn blind_u6_b02_a_ready_store_with_no_index_is_the_same_fs14_class() {
    let p = provider();
    let store = ready_store(&p);
    let (wiki, _, _) = seed_corpus(&store, "alpha beta").await;
    store.swap_snapshot(DerivedIndexes::default());
    assert!(!store.get_engine_status().await.subsystems.vector);
    let err = store
        .rag_query("alpha", &opts(&wiki, QueryMode::Vector))
        .await
        .expect_err("no index ⇒ refusal");
    assert_eq!(err, StoreError::VectorIndexUnavailable);
    assert_eq!(server_status(&err), Some((503, "vector_index_unavailable")));
}

/// **state 5** — a stale index **and** no provider is still FS-14: the freshness check
/// precedes the provider check (the order pin), so the answer is not FS-13.
#[tokio::test]
async fn blind_u6_b03_stale_index_without_a_provider_is_still_fs14_not_fs13() {
    let store = Arc::new(Store::new());
    store.set_engine_state(EngineState::Ready);
    let (wiki, doc, node) = seed_corpus(&store, "alpha beta").await;
    let idx = index_of(&[(doc, node)]);
    store.swap_snapshot(snapshot_with(idx, store.epoch() - 1));

    assert!(!store.get_engine_status().await.subsystems.vector);
    let err = store
        .rag_query("alpha", &opts(&wiki, QueryMode::Vector))
        .await
        .expect_err("stale without a provider still refuses as FS-14");
    assert_eq!(err, StoreError::VectorIndexUnavailable);
    assert_eq!(server_status(&err), Some((503, "vector_index_unavailable")));
}

/// **`P-IM-17`** — "the injected provider's `embed` **call count == 0** on that path"
/// (the index check precedes the provider check), at both explicit sites
/// (`vector_query` and the direct `vector_search`).
#[tokio::test]
async fn blind_u6_b04_the_stale_refusal_precedes_the_provider_at_both_explicit_sites() {
    let p = provider();
    let count = p.arm();
    let store = ready_store(&p);
    let (wiki, doc, node) = seed_corpus(&store, "alpha beta").await;
    let idx = index_of(&[(doc.clone(), node.clone())]);
    store.swap_snapshot(snapshot_with(idx.clone(), store.epoch() - 1));

    count.store(0, Ordering::SeqCst);
    let err = store
        .rag_query("alpha", &opts(&wiki, QueryMode::Vector))
        .await
        .expect_err("explicit vector leg refuses");
    assert_eq!(err, StoreError::VectorIndexUnavailable);
    assert_eq!(
        count.load(Ordering::SeqCst),
        0,
        "no embed call may happen on the stale path"
    );

    // The direct store API refuses identically, and still without embedding.
    let direct = store
        .vector_search(
            &wiki,
            "alpha",
            5,
            p.as_ref() as &dyn EmbeddingProvider,
            &gnosis::FirstPassOptions {
                binary_first_pass: false,
                binary_candidate_pool: 50,
            },
        )
        .await;
    match direct {
        Err(e) => assert_eq!(e, StoreError::VectorIndexUnavailable),
        Ok(hits) => panic!("the stale index must not be served; got {hits:?}"),
    }
    assert_eq!(count.load(Ordering::SeqCst), 0);

    // The aligned control at the direct site serves the covered node.
    store.swap_snapshot(snapshot_with(idx, store.epoch()));
    let hits = store
        .vector_search(
            &wiki,
            "alpha",
            5,
            p.as_ref() as &dyn EmbeddingProvider,
            &gnosis::FirstPassOptions {
                binary_first_pass: false,
                binary_candidate_pool: 50,
            },
        )
        .await
        .expect("a fresh index serves the direct leg");
    assert!(!hits.is_empty(), "the covered node must be served");
    assert!(count.load(Ordering::SeqCst) > 0, "the fresh leg must embed");
}

/// **state 6 / surface #2's per-site consultation clause** — the `hybrid` site consults
/// the **same** predicate with the refuse **suppressed**: a stale index yields an
/// **empty vector leg and `Ok`**, and a stale index may **not** contribute a hit.
///
/// The observable is shape-blind and self-calibrating: the fusion result with a **stale**
/// index-bearing snapshot must equal the fusion result with a **`vectors: None`**
/// snapshot (the pinned "leg absent" behaviour), and adding a **fresh** leg must never
/// shrink the result set. The query token is chosen to be absent from the node's text so
/// the node is reachable **only** through the vector leg — which the scenario asserts as
/// its own discrimination witness (the `vectors: None` run must NOT contain it).
#[tokio::test]
async fn blind_u6_b05_the_fusion_leg_degrades_to_empty_and_never_serves_a_stale_hit() {
    let p = provider();
    let store = ready_store(&p);
    let (wiki, doc, node) = seed_corpus(&store, "alpha beta gamma").await;
    let idx = index_of(&[(doc.clone(), node.clone())]);
    let key = (format!("{:?}", doc), format!("{:?}", node));
    let q = "zzqqxx";

    store.swap_snapshot(DerivedIndexes::default());
    assert!(!store.get_engine_status().await.subsystems.vector);
    let absent = store
        .rag_query(q, &opts(&wiki, QueryMode::Hybrid))
        .await
        .expect("fusion degrades rather than failing");
    let absent_hits = hit_set(&absent);
    assert!(
        !absent_hits.contains(&key),
        "discrimination witness: the seeded node must be reachable only through the vector leg; absent-leg hits = {absent_hits:?}"
    );

    store.swap_snapshot(snapshot_with(idx.clone(), store.epoch() - 1));
    assert!(!store.get_engine_status().await.subsystems.vector);
    let stale = store
        .rag_query(q, &opts(&wiki, QueryMode::Hybrid))
        .await
        .expect("a stale index must not fail the fusion query");
    let stale_hits = hit_set(&stale);
    assert_eq!(
        stale_hits, absent_hits,
        "a stale index must contribute exactly what an absent leg contributes: nothing"
    );
    assert!(
        !stale_hits.contains(&key),
        "a stale index may not contribute a hit through fusion either"
    );

    store.swap_snapshot(snapshot_with(idx, store.epoch()));
    assert!(store.get_engine_status().await.subsystems.vector);
    let fresh = store
        .rag_query(q, &opts(&wiki, QueryMode::Hybrid))
        .await
        .expect("a fresh index serves");
    let fresh_hits = hit_set(&fresh);
    assert!(
        stale_hits.is_subset(&fresh_hits),
        "adding a leg never shrinks the result set"
    );
    assert!(
        fresh_hits.contains(&key),
        "the fresh leg must contribute the node it covers; fresh hits = {fresh_hits:?}"
    );
}

/// **state 8** — a **fresh** index with no provider wired: the flag is `true` (the wired
/// capability) and the read is FS-13 `EmbeddingUnavailable` ⇒ 503 `embedding_unavailable`.
#[tokio::test]
async fn blind_u6_b06_a_fresh_index_without_a_provider_is_fs13_not_fs14() {
    let store = Arc::new(Store::new());
    store.set_engine_state(EngineState::Ready);
    let (wiki, doc, node) = seed_corpus(&store, "alpha beta").await;
    store.swap_snapshot(snapshot_with(index_of(&[(doc, node)]), store.epoch()));
    assert!(store.get_engine_status().await.subsystems.vector);
    let err = store
        .rag_query("alpha", &opts(&wiki, QueryMode::Vector))
        .await
        .expect_err("a fresh index with no provider is FS-13");
    assert_eq!(err, StoreError::EmbeddingUnavailable);
    assert_eq!(server_status(&err), Some((503, "embedding_unavailable")));
}

/// **state 7** — a **non-READY** store: the pre-READY gate fires **before** any freshness
/// or leg check, whatever the snapshot holds, so FS-8 (`EngineUnavailable` ⇒ 503
/// `engine_unavailable`) is the answer and FS-14 is unreachable there.
#[tokio::test]
async fn blind_u6_b07_fs8_precedes_freshness_on_a_non_ready_store() {
    let p = provider();
    let store = ready_store(&p);
    let (wiki, doc, node) = seed_corpus(&store, "alpha beta").await;
    let idx = index_of(&[(doc, node)]);

    for (label, snap, want_flag) in [
        (
            "stale",
            snapshot_with(idx.clone(), store.epoch() - 1),
            false,
        ),
        ("fresh", snapshot_with(idx, store.epoch()), true),
        ("unbuilt", DerivedIndexes::default(), false),
    ] {
        for state in [EngineState::Degraded, EngineState::Unavailable] {
            store.set_engine_state(state);
            store.swap_snapshot(snap.clone());
            let err = store
                .rag_query("alpha", &opts(&wiki, QueryMode::Vector))
                .await
                .expect_err("a non-READY store must refuse before any leg check");
            assert_eq!(
                err,
                StoreError::EngineUnavailable,
                "{label}/{state:?}: the pre-READY gate precedes freshness"
            );
            assert_eq!(server_status(&err), Some((503, "engine_unavailable")));
            assert_eq!(
                store.get_engine_status().await.subsystems.vector,
                want_flag,
                "{label}/{state:?}: the flag still reports the honest snapshot value"
            );
        }
    }
}

/// **`P-SM-8`** — the status read is a deterministic, side-effect-free projection: repeat
/// reads are element-wise identical, the epoch/journal/snapshot identity do not move, and
/// the freshness term cannot oscillate.
#[tokio::test]
async fn blind_u6_b08_the_status_read_is_pure_and_stable() {
    let p = provider();
    let store = ready_store(&p);
    let (_, doc, node) = seed_corpus(&store, "alpha beta").await;
    store.swap_snapshot(snapshot_with(index_of(&[(doc, node)]), store.epoch()));

    let epoch_before = store.epoch();
    let journal_before = store.journal_len();
    let snap_before = store.snapshot();
    let first = store.get_engine_status().await;
    let second = store.get_engine_status().await;
    assert_eq!(
        first, second,
        "repeated status reads must be element-wise identical"
    );
    assert_eq!(store.epoch(), epoch_before, "a status read moves no epoch");
    assert_eq!(
        store.journal_len(),
        journal_before,
        "a status read appends nothing"
    );
    assert!(
        Arc::ptr_eq(&snap_before, &store.snapshot()),
        "a status read must not swap the snapshot"
    );
    assert_eq!(
        first.subsystems.vector,
        snap_before.vectors.is_some() && snap_before.epoch == store.epoch()
    );
}

/// **the model-drift boundary (Q1 = ACCEPT (a), folded as contract)** — the freshness
/// term carries **no provider term**: wiring a different provider via
/// `set_embedding_provider` does not move `epoch()` and therefore does not make the
/// snapshot stale, so an index built with provider A keeps `vector:true` while queries
/// embed with provider B. The predicate stays **epoch-only**; provider/model identity is
/// the durability unit's load-time key and is unlanded.
#[tokio::test]
async fn blind_u6_b09_the_freshness_term_carries_no_provider_term() {
    let a = provider();
    let store = ready_store(&a);
    let (wiki, doc, node) = seed_corpus(&store, "alpha beta").await;
    store.swap_snapshot(snapshot_with(index_of(&[(doc, node)]), store.epoch()));
    assert!(store.get_engine_status().await.subsystems.vector);

    let epoch_before = store.epoch();
    let b = Arc::new(CountingProvider::new(vec![0.0, 1.0, 0.0]));
    store.set_embedding_provider(Arc::clone(&b) as Arc<dyn EmbeddingProvider>);
    assert_eq!(
        store.epoch(),
        epoch_before,
        "wiring a provider must not move the store's epoch"
    );
    assert!(
        store.get_engine_status().await.subsystems.vector,
        "the epoch-only term keeps the index fresh across a provider swap (the accepted residual)"
    );
    // The read still succeeds: the index is served while the NEW provider embeds the query.
    store
        .rag_query("alpha", &opts(&wiki, QueryMode::Vector))
        .await
        .expect("a fresh index with a wired provider serves");
    assert!(
        b.arm().load(Ordering::SeqCst) > 0,
        "the query embeddings come from the newly wired provider"
    );
}

// ===========================================================================
// C. The knob's value axis (`P-TP-6`, `(R1)`–`(R6)`)
// ===========================================================================

/// **`(R2)`'s two pinned equalities** — the constant is `Duration::from_secs(30)` and the
/// resolver's `None` branch **is** the constant (a resolver hard-coding its own `30_000`
/// fails the second equality).
#[test]
fn blind_u6_c01_the_default_constant_and_the_none_branch() {
    assert_eq!(
        PROVIDER_REQUEST_TIMEOUT,
        Duration::from_secs(30),
        "(R2): PROVIDER_REQUEST_TIMEOUT == Duration::from_secs(30)"
    );
    assert_eq!(
        resolve_provider_timeout(None),
        PROVIDER_REQUEST_TIMEOUT,
        "(R2)(a): None ⇒ the named constant"
    );
}

/// **`(R5)`'s ten instances** — the nine named instances plus the `empty` sibling, each
/// with its pinned resolver value.
#[test]
fn blind_u6_c02_the_resolvers_ten_instance_corpus() {
    let d = PROVIDER_REQUEST_TIMEOUT;
    let cases: [(&str, Duration); 11] = [
        ("1", Duration::from_millis(1)), // instance 2: the lower bound honoured
        ("30000", Duration::from_secs(30)), // instance 3: the default's own value
        ("600000", Duration::from_millis(600_000)), // instance 4: the upper bound honoured
        ("0", d),                        // instance 5: out of band ⇒ fail closed
        ("-5", d),                       // instance 6: negative ⇒ fail closed
        ("abc", d),                      // instance 7: unparseable
        ("18446744073709551615", d),     // instance 8: parseable, absurd
        ("30s", d),                      // instance 9 (a): unit suffix
        ("1.5", d),                      // instance 9 (b): non-integer
        ("", d),                         // instance 10: the empty sibling
        ("30000", resolve_provider_timeout(None)), // instance 3's equality with instance 1
    ];
    for (raw, want) in cases {
        assert_eq!(
            resolve_provider_timeout(Some(raw)),
            want,
            "resolve_provider_timeout(Some({raw:?}))"
        );
    }
}

/// **`(R6)`'s five edge forms** — `600_001`, `+5`, the whitespace-decorated pair and
/// `0x1E` all fail closed to the default, while the digits-only control `"007"` is
/// honoured as `7` ms (leading zeros are digits).
#[test]
fn blind_u6_c03_the_resolvers_five_edge_forms() {
    let d = PROVIDER_REQUEST_TIMEOUT;
    for raw in ["600001", "+5", " 1", "1 ", "0x1E"] {
        assert_eq!(
            resolve_provider_timeout(Some(raw)),
            d,
            "edge form {raw:?} must fail closed to the default"
        );
    }
    assert_eq!(
        resolve_provider_timeout(Some("007")),
        Duration::from_millis(7),
        "the digits-only control is honoured by value, not by spelling"
    );
}

/// **`(R1)` totality/purity** — the resolver returns on every `Option<&str>` and never
/// panics, and its output is always one of the two branches of `(R2)`: the named default
/// or `Duration::from_millis(n)` with `1 ≤ n ≤ 600_000`.
#[test]
fn blind_u6_c04_the_resolver_is_total_and_only_ever_returns_an_in_band_or_default_value() {
    let d = PROVIDER_REQUEST_TIMEOUT;
    let adversarial = [
        "",
        " ",
        "\t",
        "+",
        "-",
        "++5",
        "--5",
        "0",
        "00",
        "0000000000000000000000000000001",
        "1_0",
        "1 0",
        "\n7",
        "7\n",
        "1e3",
        "0b1",
        "0o7",
        "٣",
        "３",
        "600000",
        "600001",
        "599999",
        "999999999999999999999999999999999999999999",
        "0x",
        "NaN",
        "inf",
        "null",
        "true",
        "１",
    ];
    for raw in adversarial {
        let got = resolve_provider_timeout(Some(raw));
        assert!(
            got == d || (got >= Duration::from_millis(1) && got <= Duration::from_millis(600_000)),
            "resolver returned an out-of-contract value for {raw:?}: {got:?}"
        );
        assert_eq!(
            resolve_provider_timeout(Some(raw)),
            got,
            "the resolver is pure: repeat calls agree for {raw:?}"
        );
    }
}

/// **surface #6's wiring** — `provider_client(resolve_provider_timeout(Some("50")))` is a
/// client whose timeout is 50 ms: against a loopback listener that accepts and never
/// answers, the 50 ms client must fail, while the default (`30 s`) client must still be
/// waiting in the same window.
#[tokio::test]
async fn blind_u6_c05_provider_client_carries_the_callers_bound() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
    let port = listener.local_addr().expect("addr").port();
    let url = format!("http://127.0.0.1:{port}/api/tags");

    let short = provider_client(resolve_provider_timeout(Some("50")));
    let started = Instant::now();
    let short_res = tokio::time::timeout(Duration::from_secs(5), short.get(&url).send()).await;
    let elapsed = started.elapsed();
    let short_err = short_res
        .expect("the 50 ms bound must fire well inside 5 s")
        .expect_err("a hung listener must not answer");
    let _ = short_err;
    assert!(
        elapsed < Duration::from_secs(4),
        "the 50 ms bound fired after {elapsed:?}"
    );

    let long = provider_client(PROVIDER_REQUEST_TIMEOUT);
    let still_waiting =
        tokio::time::timeout(Duration::from_millis(1500), long.get(&url).send()).await;
    assert!(
        still_waiting.is_err(),
        "the 30 s default must not fire inside 1.5 s"
    );
}

// ===========================================================================
// D. The source-text witnesses (`(R4)` `RT(1)`–`RT(3)`, `P-IM-18`, `P-IM-19`, `P-SM-8`)
// ===========================================================================

/// **`(R4)` `RT(1)`** — the bin's closed read set, as an exact count: **one**
/// `std::env::args()` read and **exactly four** `std::env::var(` call sites whose
/// argument literals are exactly the URL, the model, the knob and the store path —
/// no more and no fewer; a **sixth, re-spelled or aliased read fails the witness**.
///
/// **D-D1 §2.9 (`:694`) + §5.2 item 1 (`:1472`)**: the closed set moves **four ⇒
/// five** in D-D1's own unit — `--port` + `GNOSIS_SERVER_OLLAMA_URL` +
/// `GNOSIS_SERVER_OLLAMA_MODEL` + `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS` +
/// **`GNOSIS_SERVER_STORE_PATH`** (`"exactly one `std::env::var` read in the bin's
/// configuration resolution, before the store is constructed"`), and the closure
/// rule is restated for the five (`"a sixth or differently-spelled read is a witness
/// failure"`). U6's own four-form reading is the **sequenced** one (§2.9's dated
/// remand note) and is not weakened: the four forms it counts are all still present,
/// each exactly once.
#[test]
fn blind_u6_d01_rt1_the_closed_five_form_read_set() {
    assert_eq!(
        BIN_SRC.matches("std::env::args()").count(),
        1,
        "RT(1): `parse_port`'s single args read"
    );
    let mut names: Vec<String> = Vec::new();
    for (i, _) in BIN_SRC.match_indices("std::env::var(") {
        let rest = &BIN_SRC[i + "std::env::var(".len()..];
        let lit = rest
            .trim_start()
            .strip_prefix('"')
            .and_then(|r| r.split('"').next())
            .unwrap_or("<not-a-literal>");
        names.push(lit.to_string());
    }
    names.sort();
    assert_eq!(
        names,
        vec![
            "GNOSIS_SERVER_OLLAMA_MODEL".to_string(),
            KNOB.to_string(),
            "GNOSIS_SERVER_OLLAMA_URL".to_string(),
            "GNOSIS_SERVER_STORE_PATH".to_string(),
        ],
        "RT(1): exactly the four var reads of the five-form closed set"
    );
    for name in [
        "GNOSIS_SERVER_OLLAMA_URL",
        "GNOSIS_SERVER_OLLAMA_MODEL",
        KNOB,
        "GNOSIS_SERVER_STORE_PATH",
    ] {
        let spelled = format!("std::env::var(\"{name}\")");
        assert_eq!(
            BIN_SRC.matches(&spelled).count(),
            1,
            "RT(1): `{name}` must be read exactly once"
        );
    }
}

/// **`(R4)` `RT(2)`** — the closure sweep: none of `var_os`, `args_os`, `env!`,
/// `option_env!`, `std::env::vars(` or `std::env::vars_os(` occurs in the bin.
#[test]
fn blind_u6_d02_rt2_the_closure_sweep() {
    for form in [
        "var_os",
        "args_os",
        "env!",
        "option_env!",
        "std::env::vars(",
        "std::env::vars_os(",
    ] {
        assert_eq!(
            BIN_SRC.matches(form).count(),
            0,
            "RT(2): the read form {form:?} must be absent"
        );
    }
}

/// **`(R4)` `RT(3)`** — the seam call site: exactly one `provider_client(` occurrence,
/// applied to an expression that reaches `resolve_provider_timeout(` (directly or through
/// the `provider_request_timeout()` wrapper); **no** `Duration::from_millis(` /
/// `Duration::from_secs(` inside the provider-construction region (the `from_env` body
/// that resolves the knob plus the statement carrying the call); and no second `Duration`
/// constant **for the provider client** anywhere in the bin. A `Duration` literal outside
/// that region is explicitly **not** a witness failure.
#[test]
fn blind_u6_d03_rt3_the_seam_call_site() {
    let count = BIN_SRC.matches("provider_client(").count();
    assert_eq!(
        count, 1,
        "RT(3): exactly one provider_client( occurrence (the single construction site)"
    );
    let at = BIN_SRC.find("provider_client(").expect("the call site");
    let call_end = matching(BIN_SRC, at + "provider_client".len());
    let arg = &BIN_SRC[at + "provider_client(".len()..call_end];

    let reaches_resolver = if arg.contains("resolve_provider_timeout(") {
        true
    } else if arg.contains("provider_request_timeout(") {
        fn_body(BIN_SRC, "provider_request_timeout").contains("resolve_provider_timeout(")
    } else {
        false
    };
    assert!(
        reaches_resolver,
        "RT(3): the duration must reach resolve_provider_timeout (directly or via the wrapper); call arg = {arg:?}"
    );

    let region = fn_body(BIN_SRC, "from_env");
    for form in ["Duration::from_millis(", "Duration::from_secs("] {
        assert_eq!(
            region.matches(form).count(),
            0,
            "RT(3): {form} must not occur in the provider-construction region (from_env)"
        );
    }

    // The second half, which stands as written: no *constant* that feeds the provider
    // client, anywhere in the file (a `Duration` literal on an unrelated path is fine —
    // the RED-STAGE AMENDMENT names U4's changes-feed poll as exactly such a literal).
    let call_stmt_start = BIN_SRC[..at].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let call_stmt = &BIN_SRC[call_stmt_start..call_end];
    let declarations = BIN_SRC.matches(": Duration").count();
    assert!(
        declarations >= 1,
        "the second half must not be vacuous: the bin carries at least one `Duration` constant"
    );
    for (i, _) in BIN_SRC.match_indices(": Duration") {
        let decl_start = BIN_SRC[..i].rfind(['\n', ';']).map(|j| j + 1).unwrap_or(0);
        let decl = &BIN_SRC[decl_start..i];
        let name = decl.split_whitespace().last().unwrap_or("");
        if name.is_empty() {
            continue;
        }
        assert!(
            !region.contains(name) && !call_stmt.contains(name),
            "RT(3): the Duration constant `{name}` feeds the provider client"
        );
    }
}

/// **`P-IM-18`'s bin-composition witness** — the boot's composed snapshot carries the
/// third field term `epoch: store.epoch()`; an omission or a literal `epoch: 0` fails the
/// witness.
#[test]
fn blind_u6_d04_pim18_the_composed_snapshot_carries_the_stores_epoch() {
    let mut composed: Vec<(usize, &str)> = Vec::new();
    let mut from = 0usize;
    while let Some(brace) = literal_brace(BIN_SRC, "DerivedIndexes {", from) {
        if let Some(term) = field_term_opt(BIN_SRC, brace, "vectors") {
            composed.push((brace, term));
        }
        from = brace + 1;
    }
    assert_eq!(
        composed.len(),
        1,
        "P-IM-18: exactly one composed snapshot (a `DerivedIndexes` literal carrying `vectors`) in the bin"
    );
    let (open, _) = composed[0];
    let epoch_term = field_term(BIN_SRC, open, "epoch");
    assert_eq!(
        squish(epoch_term),
        "store.epoch()",
        "P-IM-18: the composed snapshot's epoch term must be the store's epoch, not a literal"
    );
}

/// **`P-IM-19`'s marker/order source-text witness** (the half the RED-STAGE AMENDMENT
/// keeps): the marker literal occurs **exactly once** in the bin and its write precedes
/// the composition that consumes the build's result.
#[test]
fn blind_u6_d05_pim19_the_build_failure_marker_is_once_and_precedes_the_composition() {
    assert_eq!(
        BIN_SRC.matches(BUILD_FAIL_MARKER).count(),
        1,
        "P-IM-19: the marker literal must occur exactly once"
    );
    let marker_at = BIN_SRC.find(BUILD_FAIL_MARKER).expect("marker");
    let composed_at = BIN_SRC
        .find("DerivedIndexes {")
        .expect("the composed snapshot");
    assert!(
        marker_at < composed_at,
        "P-IM-19: the diagnostic must be written before the composition"
    );
    let line_start = BIN_SRC[..marker_at].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line_end = BIN_SRC[marker_at..]
        .find('\n')
        .map(|i| marker_at + i)
        .unwrap_or(BIN_SRC.len());
    let line = &BIN_SRC[line_start..line_end];
    assert!(
        line.contains("eprintln!"),
        "P-IM-19: the marker must be written to stderr by the bin's own eprintln! precedent; line = {line:?}"
    );
}

/// **`P-SM-8`'s derivation-site witness** — the read-time `vector:` derivation reads the
/// snapshot **at most once**: a single inline read satisfies it; two or more reads, or an
/// epoch read off a second clone (`self.snapshot().epoch`), fail it, and a derivation
/// expression with **no** read must be fed by a named bound clone.
#[test]
fn blind_u6_d06_psm8_the_derivation_reads_the_snapshot_at_most_once() {
    let body = fn_body(STORE_SRC, "get_engine_status");
    let block_at = literal_brace(body, "EngineSubsystems {", 0)
        .expect("P-SM-8: the flags projection in get_engine_status");
    let vector_term = squish(field_term(body, block_at, "vector"));
    assert!(
        !vector_term.is_empty(),
        "P-SM-8: the derivation must project a `vector:` term"
    );
    assert!(
        vector_term.contains("epoch"),
        "P-SM-8: the derivation carries the freshness term; term = {vector_term}"
    );
    assert!(
        !vector_term.contains("self.snapshot().epoch"),
        "P-SM-8: an epoch read off a second clone fails the witness; term = {vector_term}"
    );
    let reads = vector_term.matches(".snapshot()").count();
    assert!(
        reads <= 1,
        "P-SM-8: the derivation expression reads the snapshot {reads} times; term = {vector_term}"
    );
    if reads == 0 {
        let before = &body[..block_at];
        assert!(
            before.contains(".snapshot()"),
            "P-SM-8: a derivation with no read must be fed by a named bound clone; term = {vector_term}"
        );
    }
}

/// **`P-IM-19`'s re-homed observable, half (1)** — the **lib-level build seam** on a
/// **non-empty** corpus: a provider whose `embed` fails makes
/// `build_boot_vector_index` return `Err(EmbeddingUnavailable)` ⇒ FS-13 ⇒
/// `(503, "embedding_unavailable")`, and the two no-fire boundaries answer `Ok(None)`
/// (no provider supplied) and `Ok(Some(_))` (an all-`Ok` provider) — the outcomes on
/// which the re-homed diagnostic's failure-only firing rests.
#[tokio::test]
async fn blind_u6_d07_pim19_the_lib_level_build_seam_on_a_non_empty_corpus() {
    /// A provider whose `embed` always fails (the always-`Err` shape; the fail-on-*k*-th
    /// axis is the same closed set and needs no extra expectation here).
    #[derive(Debug)]
    struct Failing;
    impl EmbeddingProvider for Failing {
        #[allow(clippy::manual_async_fn)]
        fn embed(
            &self,
            _text: &str,
        ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
            Box::pin(async { Err(StoreError::EmbeddingUnavailable) })
        }
        #[allow(clippy::manual_async_fn)]
        fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
            Box::pin(async { true })
        }
    }

    let store = Arc::new(Store::new());
    let _ = seed_corpus(&store, "alpha beta gamma").await;
    let failing: Arc<dyn EmbeddingProvider> = Arc::new(Failing);
    let good: Arc<dyn EmbeddingProvider> = provider();

    let err = gnosis::build_boot_vector_index(&store, Some(&failing))
        .await
        .expect_err("a failing provider over a non-empty corpus must Err");
    assert_eq!(err, StoreError::EmbeddingUnavailable);
    assert_eq!(server_status(&err), Some((503, "embedding_unavailable")));

    // The two boundaries the diagnostic must NOT fire on: `Ok(None)` and `Ok(Some(_))`.
    let none = gnosis::build_boot_vector_index(&store, None)
        .await
        .expect("no provider ⇒ Ok(None)");
    assert!(none.is_none());
    let some = gnosis::build_boot_vector_index(&store, Some(&good))
        .await
        .expect("an all-Ok provider ⇒ Ok(Some(_))");
    assert!(some.is_some(), "a non-empty corpus must yield an index");
    // The build is epoch-agnostic: it writes nothing to the store, so the boot's
    // composition is the one stamp (§9.5.6's freshness rule 1/2).
    assert_eq!(store.snapshot().epoch, 0);
    let before = store.epoch();
    let _ = gnosis::build_boot_vector_index(&store, Some(&good)).await;
    assert_eq!(store.epoch(), before, "the build moves no epoch");
}

// ===========================================================================
// E. The live bin
// ===========================================================================

/// **U6's live clause (battery §3.6 `R-L4`) / `R-L2`-class boot honesty** — a boot with
/// **no** configured provider derives the pinned V-8.2 flag vector with
/// `state:"Unavailable"` and `lastError:null`, and **every** non-`graph` mode is refused
/// with **503 `engine_unavailable`** (FS-8) — never a 200 with silently missing hits —
/// while `mode=graph` (not READY-gated, no index dependency) still succeeds.
#[tokio::test]
async fn blind_u6_e01_a_provider_absent_boot_is_honest_and_refuses_fs8_never_a_silent_200() {
    let live = Spawned::start(&[]).await;
    let (code, raw) = live.status_raw().await;
    assert_eq!(code, 200, "§5.8: the status surface is always 200");
    let expected = format!(
        "{{\"schemaVersion\":1,\"idFormat\":\"opaque-string-v1\",\"state\":\"Unavailable\",\"version\":\"{}\",\"subsystems\":{{\"store\":true,\"graph\":true,\"lexical\":true,\"vector\":false,\"embedding\":false,\"reranker\":false}},\"lastError\":null,\"durability\":\"in-memory\"}}",
        env!("CARGO_PKG_VERSION")
    );
    assert_eq!(
        raw, expected,
        "the provider-absent boot derives the pinned V-8.2 vector with Unavailable and lastError null"
    );

    for mode in ["vector", "hybrid", "flat"] {
        let (code, body) = live
            .post_query(serde_json::json!({"query": "alpha", "mode": mode}))
            .await;
        assert_eq!(code, 503, "mode={mode} on a non-READY store");
        assert_eq!(
            body["payload"]["code"], "engine_unavailable",
            "mode={mode} must render FS-8"
        );
    }
    let (code, body) = live
        .post_query(serde_json::json!({"query": "alpha", "mode": "graph"}))
        .await;
    assert_eq!(code, 200, "mode=graph is not READY-gated: {body}");
    assert_eq!(body["payload"]["engine"], "gnosis");
}

/// **the knob's fifth part / `GNOSIS-SERVER-TIMEOUT-KNOB`** — fail-closed for `unset`,
/// `0` and `abc` alike, with **no boot error and no state/flag/`last_error` change**: the
/// three spawns' status surfaces are identical, the process still binds and serves, and no
/// `P-IM-19` diagnostic line appears on stderr (the diagnostic fires only on a build
/// `Err`).
#[tokio::test]
async fn blind_u6_e02_the_knob_fails_closed_without_changing_the_status_surface() {
    let mut baseline: Option<serde_json::Value> = None;
    for (label, extra) in [
        ("unset", Vec::new()),
        ("=0", vec![(KNOB, "0")]),
        ("=abc", vec![(KNOB, "abc")]),
    ] {
        let mut live = Spawned::start(&extra).await;
        let (code, body) = live.status_json().await;
        assert_eq!(code, 200, "{label}: the status surface must answer");
        assert_eq!(body["subsystems"]["vector"], false, "{label}");
        assert_eq!(body["state"], "Unavailable", "{label}: no boot error");
        assert_eq!(body["lastError"], serde_json::Value::Null, "{label}");
        match &baseline {
            None => baseline = Some(body),
            Some(base) => assert_eq!(
                &body, base,
                "{label}: fail-closed must not change any state/flag/lastError value"
            ),
        }
        let stderr = live.stderr_text();
        assert!(
            !stderr.contains(BUILD_FAIL_MARKER),
            "{label}: the build-failure diagnostic fires only on a build Err; stderr = {stderr:?}"
        );
    }
}

/// **`R-L4` (iv)-adjacent / surface #5's rendering rule** — the knob's bound reaches the
/// **one shared client**: with a stub whose `/api/tags` answers immediately and whose
/// `/api/embed` is slower than the configured bound, the boot is `Ready`/`vector:true`
/// (the empty-store build makes no embed call) and a `mode=vector` query fails through
/// the **existing** mapping — `EmbeddingUnavailable` ⇒ **503 `embedding_unavailable`**
/// (FS-13) — with no new variant, code or row.
#[tokio::test]
async fn blind_u6_e03_the_bound_reaches_the_shared_client_and_renders_through_fs13() {
    let stub = Stub::start(Duration::from_millis(0), Duration::from_millis(600));
    let live = Spawned::start(&[
        ("GNOSIS_SERVER_OLLAMA_URL", &stub.url()),
        ("GNOSIS_SERVER_OLLAMA_MODEL", "stub:latest"),
        (KNOB, "150"),
    ])
    .await;

    let (code, body) = live.status_json().await;
    assert_eq!(code, 200);
    assert_eq!(
        body["state"], "Ready",
        "a stub answering /api/tags is Reachable: {body}"
    );
    assert_eq!(body["subsystems"]["embedding"], true);
    assert_eq!(body["subsystems"]["vector"], true);

    let (code, body) = live
        .post_query(serde_json::json!({"query": "alpha", "mode": "vector"}))
        .await;
    assert_eq!(
        code, 503,
        "a timed-out embed must render through the existing FS-13 mapping: {body}"
    );
    assert_eq!(body["payload"]["code"], "embedding_unavailable");
    assert!(
        stub.embed_calls() >= 1,
        "the shared client's bound must have been applied to the embed leg"
    );
}

/// **`R-L4` (iv) + its three contrast spawns, and `(R5)` instance 2's corrected
/// outcome** — with the knob at `1` against a stub that **delays** `/api/tags` well past
/// the bound, the shared client times the **probe** out: the boot is `Unreachable` ⇒
/// `Degraded` + `embedding:false` + `vector:false` with the pinned `lastError`, and a
/// `mode=vector` query is **503 `engine_unavailable`** (FS-8) — never
/// `vector_index_unavailable`, never 200. The three fail-closed contrasts (`unset`,
/// `=abc`, `=0`, all `30 000` ms) answer inside the stub's delay and are `Ready` +
/// `vector:true` + a 200 `mode=vector` probe.
#[tokio::test]
async fn blind_u6_e04_the_knob_at_one_times_the_probe_out_and_the_contrasts_stay_ready() {
    let stub = Stub::start(Duration::from_millis(300), Duration::from_millis(0));
    let url = stub.url();

    let degraded = Spawned::start(&[
        ("GNOSIS_SERVER_OLLAMA_URL", &url),
        ("GNOSIS_SERVER_OLLAMA_MODEL", "stub:latest"),
        (KNOB, "1"),
    ])
    .await;
    let (code, raw) = degraded.status_raw().await;
    assert_eq!(code, 200);
    let expected = format!(
        "{{\"schemaVersion\":1,\"idFormat\":\"opaque-string-v1\",\"state\":\"Degraded\",\"version\":\"{}\",\"subsystems\":{{\"store\":true,\"graph\":true,\"lexical\":true,\"vector\":false,\"embedding\":false,\"reranker\":false}},\"lastError\":\"{V8_2_LAST_ERROR}\",\"durability\":\"in-memory\"}}",
        env!("CARGO_PKG_VERSION")
    );
    assert_eq!(
        raw, expected,
        "a 1 ms bound against a ~300 ms probe ⇒ Unreachable ⇒ the pinned V-8.2 literal"
    );
    let (code, body) = degraded
        .post_query(serde_json::json!({"query": "alpha", "mode": "vector"}))
        .await;
    assert_eq!(code, 503, "{body}");
    assert_eq!(
        body["payload"]["code"], "engine_unavailable",
        "a non-READY store answers FS-8, never vector_index_unavailable"
    );

    for (label, extra) in [
        ("unset", Vec::new()),
        ("=abc", vec![(KNOB, "abc")]),
        ("=0", vec![(KNOB, "0")]),
    ] {
        let mut spawn = vec![
            ("GNOSIS_SERVER_OLLAMA_URL", url.as_str()),
            ("GNOSIS_SERVER_OLLAMA_MODEL", "stub:latest"),
        ];
        spawn.extend(extra);
        let live = Spawned::start(&spawn).await;
        let (code, body) = live.status_json().await;
        assert_eq!(code, 200, "{label}");
        assert_eq!(body["state"], "Ready", "{label}: {body}");
        assert_eq!(body["subsystems"]["vector"], true, "{label}: {body}");
        assert_eq!(body["subsystems"]["embedding"], true, "{label}: {body}");
        let (code, body) = live
            .post_query(serde_json::json!({"query": "alpha", "mode": "vector"}))
            .await;
        assert_eq!(code, 200, "{label}: a fresh (empty) index serves: {body}");
        assert_eq!(body["payload"]["engine"], "gnosis", "{label}");
    }
}

/// **U6's live clause `R-L4` (i)+(iii) / the `U5-ADV-1` instance, end to end on ONE
/// spawn, in-process, no restart** — a `Reachable` boot builds its index (fresh: `vector`
/// `true` and a 200 `mode=vector` probe), then a **post-boot mutation** through the bin's
/// own CRUD routes advances `store.epoch()` (the cost clause names `create_wiki` among the
/// mutators that mark the index stale), after which the same process's status flips to
/// `vector:false` and the `mode=vector` probe is **503 `vector_index_unavailable`**
/// (FS-14) — never a 200 with silently missing hits — while `mode=hybrid` still answers
/// 200 with its vector leg degraded to empty.
#[tokio::test]
async fn blind_u6_e06_a_post_boot_mutation_flips_the_flag_and_refuses_fs14_without_a_restart() {
    let stub = Stub::start(Duration::from_millis(0), Duration::from_millis(0));
    // ***`U5-INDEX-AVAILABILITY` ROUND-2 `e06` SPAWN RULING (2026-09-27) — THE `extra`
    // TRIPLES ARE REPLACED BY THE THREE-ENV SEEDED SPINE, AND (i)–(iv) BELOW ARE KEPT
    // BYTE-FOR-BYTE.*** The superseded spawn is kept here as the dated record:
    // `Spawned::start(&[("GNOSIS_SERVER_OLLAMA_URL", …), ("GNOSIS_SERVER_OLLAMA_MODEL",
    // …)])` — provider-only, **no store path**, so its store was in-memory and
    // `persist_derived_cache_payload` returned immediately (`durable_dir()` is `None`),
    // which is why the appended repair clause could not witness the persist half.
    // **What changes: the spawn's env set (three entries instead of two) and the
    // store's LOCUS (a temp durable directory instead of in-memory). Nothing else** —
    // the fn, its doc comment, its name, its `#[tokio::test]` attribute and all four
    // assertions are unmoved, and **NO SECOND SPAWN IS AUTHORIZED**: this is ONE spawn
    // whose work is ONE cell with an APPENDED block.
    let seeded = u5ise_seed_durable_store("e06", "stub:latest").await;
    let url = stub.url();
    let live = Spawned::start(&[
        ("GNOSIS_SERVER_STORE_PATH", seeded.path_str()),
        ("GNOSIS_SERVER_OLLAMA_URL", &url),
        ("GNOSIS_SERVER_OLLAMA_MODEL", "stub:latest"),
    ])
    .await;

    // (iii) the FRESH control: the boot's own index is epoch-aligned and serves.
    let (code, body) = live.status_json().await;
    assert_eq!(code, 200);
    assert_eq!(body["state"], "Ready", "{body}");
    assert_eq!(body["subsystems"]["vector"], true, "{body}");
    let (code, body) = live
        .post_query(serde_json::json!({"query": "alpha", "mode": "vector"}))
        .await;
    assert_eq!(code, 200, "the fresh boot index must serve: {body}");

    // (i) the mutation: the bin's own CRUD route, after the boot.
    let code = live
        .post_crud(
            "/wikis",
            "createWiki",
            serde_json::json!({"caller": "blind-u6", "name": "post-boot"}),
        )
        .await;
    assert!(code < 400, "createWiki must succeed (got {code})");

    // (i) the same process, no restart: the flag is honest and the leg is loud.
    let (code, body) = live.status_json().await;
    assert_eq!(code, 200, "the status surface stays always-200");
    assert_eq!(
        body["subsystems"]["vector"], false,
        "a post-boot mutation makes the flag honest: {body}"
    );
    let (code, body) = live
        .post_query(serde_json::json!({"query": "alpha", "mode": "vector"}))
        .await;
    assert_eq!(code, 503, "the stale index must be refused loudly: {body}");
    assert_eq!(body["payload"]["code"], "vector_index_unavailable");

    // The fusion path still answers, with its vector leg degraded to empty.
    let (code, body) = live
        .post_query(serde_json::json!({"query": "alpha", "mode": "hybrid"}))
        .await;
    assert_eq!(code, 200, "hybrid must degrade rather than fail: {body}");
    assert_eq!(body["payload"]["engine"], "gnosis");

    // ***`U5-INDEX-AVAILABILITY`'s APPENDED REPAIR CLAUSE (round-2 `e06` ruling) —
    // `R-C2`'s (3)/(4) PAIR, on THIS spawn.*** The four assertions above are
    // byte-for-byte the closed unit's and are UNMOVED; this block is ADDED after (iv),
    // and nothing above it is weakened. The clause exists because the repair's own
    // 200 must be observable on the SAME process after the SAME mutation, and because
    // the persist half of §6.6 is only readable through a durable locus — which the
    // three-env seeded spine above supplies. **No second spawn is added.**
    let token = token_for(&live.base).clone();
    let repair = raw_post(&live.base, "/engine/maintenance", None, Some(&token));
    assert_eq!(
        repair, 200,
        "§6.7's appended clause / §4.5 row 1: `POST /engine/maintenance` must answer 200 on this \
         mutated store (the route does not exist today, so this reads 404)"
    );
    let repair_body: serde_json::Value =
        serde_json::from_str(&raw_body(&live.base, "/engine/maintenance", &token))
            .expect("the repair body is JSON");
    assert_eq!(
        repair_body["code"], "index_rebuilt",
        "§4.4: the 200 body's `code` IS `index_rebuilt`; observed {repair_body}"
    );
    // The JOINT READ (the WIRE terms only: the flag and the leg + hits membership).
    let (code, body) = live.status_json().await;
    assert_eq!(code, 200);
    assert_eq!(
        body["subsystems"]["vector"], true,
        "§6.7's appended clause / §4.6(1): the flag must read true after the repair: {body}"
    );
    let (code, body) = live
        .post_query(serde_json::json!({"query": "alpha", "mode": "vector"}))
        .await;
    assert_eq!(
        code, 200,
        "§6.7's appended clause / §4.6(3): the served leg must answer 200: {body}"
    );
    let hits = payload_hit_set(&body["payload"]);
    assert!(
        !hits.is_empty(),
        "§6.7's appended clause / §10.3 form 11: the hit set must be NON-EMPTY: {body}"
    );
    assert!(
        hits.contains(&(seeded.doc.0.clone(), seeded.node.0.clone())),
        "§6.7's appended clause / §10.3 form 11: the hits must include the seeded identity ({}, \
         {}); observed {hits:?}",
        seeded.doc.0,
        seeded.node.0
    );
}

// ---------------------------------------------------------------------------
// The appended clause's three helpers (`U5-INDEX-AVAILABILITY` — this unit's own,
// so the closed unit's cells above are untouched)
// ---------------------------------------------------------------------------

/// `POST <path>` with the boot's token, returning only the status.
fn raw_post(base: &str, path: &str, body: Option<&str>, token: Option<&str>) -> u16 {
    let authority = base
        .strip_prefix("http://")
        .expect("the base is an http URL");
    let mut stream = TcpStream::connect(authority).expect("connect the spawned bin");
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .expect("read timeout");
    let mut req = format!("POST {path} HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\n");
    if let Some(t) = token {
        req.push_str(&format!("Authorization: Bearer {t}\r\n"));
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
    stream.write_all(req.as_bytes()).expect("write");
    stream.flush().expect("flush");
    let mut buf = Vec::new();
    let _ = stream.read_to_end(&mut buf);
    let text = String::from_utf8_lossy(&buf).to_string();
    text.lines()
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or_else(|| panic!("no status in the response head: {text}"))
}

/// The same read again, returning the body (the 200 arm's `{{"code","message"}}`).
fn raw_body(base: &str, path: &str, token: &str) -> String {
    let authority = base
        .strip_prefix("http://")
        .expect("the base is an http URL");
    let mut stream = TcpStream::connect(authority).expect("connect the spawned bin");
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .expect("read timeout");
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\nAuthorization: \
         Bearer {token}\r\n\r\n"
    );
    stream.write_all(req.as_bytes()).expect("write");
    stream.flush().expect("flush");
    let mut buf = Vec::new();
    let _ = stream.read_to_end(&mut buf);
    let text = String::from_utf8_lossy(&buf).to_string();
    text.split_once("\r\n\r\n")
        .map(|(_, b)| b.to_string())
        .unwrap_or_default()
}

/// The `(document, node)` membership of an `RagResult` payload, read from JSON
/// (both key spellings accepted — the landed fixture's disclosed deviation).
fn payload_hit_set(v: &serde_json::Value) -> Vec<(String, String)> {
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

/// **`B-1` / `B-2` / `B-3` — the UN-PARKED `P-IM-19` spawned-stderr half, the
/// build-failure status and the FS-8 probe, over ONE lib-seeded durable boot.**
///
/// **This cell REPLACES the pre-revision `blind_u6_e05_not_verified_the_spawned_stderr_marker_half`
/// (body, doc comment and reason), and the `#[ignore]` attribute is DELETED — never
/// un-ignored as-is, never left ignored while claiming the un-park** (`U5-INSTALL-SEAM-EPOCH`
/// §1.1 B, §4.2–§4.4, §7.3 item 1; §6 form 5). The pre-revision cell's premise — *"the
/// landed bin boots an **empty in-memory store**, so a spawn makes **zero** `embed`
/// calls"* — is **false in fact since D-D1**, and its body spawned with **no store
/// path**: un-ignoring it would have run an empty-store spawn and failed. The premise is
/// kept here only as this dated record.
///
/// The spawn is therefore over a **lib-seeded durable store** (`u5ise_seed_durable_store`,
/// §4.1's five preconditions: lib-constructed; derived cache ABSENT so the boot takes the
/// rebuild fallback; ≥ 1 embeddable node; a durable-and-restorable path; and the exact
/// `extra` env triples), with the stub in its **fail-on-1st-`embed`** mode (`k = 1` only
/// on the spawned side, §4.6) so the boot's build `Err`s and the `P-IM-19` marker fires.
///
/// * **`B-1`** — the marker literal `gnosis-server: boot vector-index build failed: `
///   **is present on spawned stderr**, and the boot **serves `200`** on `/engine/status`
///   (so it did not die, which is also what makes `B-2`/`B-3` on the same boot
///   meaningful). **No runtime order is asserted**: the pre-revision order claim is
///   WITHDRAWN (§4.2) — the marker (stderr) and the status evidence (HTTP, a third
///   channel) arrive on different streams, and the order pin stays source-text only,
///   where `blind_u6_d05` already holds it.
/// * **`B-2`** — the build-failure status, **element-wise on the SEVEN pinned fields**
///   copied from `tests/props_gnosis_server.rs`'s in-memory fixture (`u5_failed_build_status`):
///   `Degraded` + core `store/graph/lexical: true` + **`vector: false`** +
///   **`embedding: true`** (the probe succeeded, so the provider **is** wired even
///   though the build failed) + `reranker: false` + the generic V-8.2 `lastError`.
///   **`durability` is OUTSIDE that pin and is NOT copied**: on this boot it is
///   **`"durable"`**, *derived* from §4.1 clause 4's configured-and-healthy path. The
///   probe-failure literals at `tests/wire_conformance.rs:1177` and `e04` carry
///   `embedding:false` and are **not** this branch (§6 form 9).
/// * **`B-3`** — on that same `Degraded` boot a `mode=vector` query answers
///   **`503 engine_unavailable`** (**FS-8, never FS-14**: the pre-READY gate precedes
///   the freshness leg). `B-3` is a different observable from Lane A's FS-14 chain,
///   which runs on a lib store whose state is `Ready`.
#[tokio::test]
async fn blind_u6_e05_the_marker_the_failed_build_status_and_the_fs8_probe_on_a_seeded_boot() {
    let model = "stub:latest";
    let seeded = u5ise_seed_durable_store("e05", model).await;
    let stub =
        Stub::start_with_embed_failure(Duration::from_millis(0), Duration::from_millis(0), 1);
    let url = stub.url();
    let mut live = Spawned::start(&[
        ("GNOSIS_SERVER_STORE_PATH", seeded.path_str()),
        ("GNOSIS_SERVER_OLLAMA_URL", &url),
        ("GNOSIS_SERVER_OLLAMA_MODEL", model),
    ])
    .await;

    // --- B-1: the boot did not die, and the marker is on the spawned stderr. ---
    let (code, raw) = live.status_raw().await;
    assert_eq!(
        code, 200,
        "B-1: the spawn must reach 200 on /engine/status (a boot that dies is not the boot \
         this cell observes): {raw}"
    );
    let stderr = live.stderr_text();
    assert!(
        stderr.contains(BUILD_FAIL_MARKER),
        "B-1: the spawned stderr must carry the P-IM-19 literal {BUILD_FAIL_MARKER:?} — a \
         fail-on-1st-embed boot over a seeded store reaches the build's Err branch; observed \
         stderr {stderr:?}"
    );

    // --- B-2: the element-wise SEVEN-field pin, plus the DERIVED durability. ---
    let (code, body) = live.status_json().await;
    assert_eq!(code, 200, "B-2: the status surface stays always-200");
    assert_eq!(body["state"], "Degraded", "B-2: {body}");
    assert_eq!(body["subsystems"]["store"], true, "B-2: {body}");
    assert_eq!(body["subsystems"]["graph"], true, "B-2: {body}");
    assert_eq!(body["subsystems"]["lexical"], true, "B-2: {body}");
    assert_eq!(
        body["subsystems"]["vector"], false,
        "B-2: a failed build leaves the vector flag honestly false: {body}"
    );
    assert_eq!(
        body["subsystems"]["embedding"], true,
        "B-2: the probe succeeded, so the provider IS wired even though the build failed — the \
         probe-failure literals (embedding:false) are a different branch: {body}"
    );
    assert_eq!(body["subsystems"]["reranker"], false, "B-2: {body}");
    assert_eq!(
        body["lastError"], V8_2_LAST_ERROR,
        "B-2: the generic fixed V-8.2 sentence, no golden moved: {body}"
    );
    assert_eq!(
        body["durability"], "durable",
        "B-2: durability is OUTSIDE the seven-field pin and is DERIVED, not copied — the seeded \
         durable path is configured and its handle healthy: {body}"
    );

    // --- B-3: the FS-8 probe on the same (non-Ready) boot. ---
    let (code, body) = live
        .post_query(serde_json::json!({"query": "alpha", "mode": "vector"}))
        .await;
    assert_eq!(
        code, 503,
        "B-3: a Degraded boot answers FS-8, never FS-14: {body}"
    );
    assert_eq!(
        body["payload"]["code"], "engine_unavailable",
        "B-3: the pre-READY gate precedes the freshness leg: {body}"
    );
}

// ===========================================================================
// `U5-INSTALL-SEAM-EPOCH` — Lane B's appended harness (§10 item 6, §4.1, §4.6).
//
// **THE INSERTION RULE, PINNED:** the new lib seeder helper and the new `Stub`
// constructor are **APPENDED AFTER THE FILE'S LAST LINE — NEVER MID-FILE**. Every
// coordinate the §10 item 6 protected list names (`:480-664`, `:487-533`,
// `:496-503`, `:512`, `:610-657`, `:654`, the `d04`–`d07` block `:1481-1600`, the
// `Stub`'s call sites, the `d05` marker pins `:1510-1522`, and the amended `e05`)
// lies ABOVE this point, so this append shifts none of them. The `use` item below
// is an ITEM-POSITION declaration for the same reason: it must not be added to the
// head import block, which sits inside a pinned range.
// ===========================================================================

use std::path::PathBuf;

/// The Lane B temp sequence — no clock, no entropy: the path is derived from the
/// pid and a process-local counter.
static U5ISE_BLIND_SEQ: AtomicUsize = AtomicUsize::new(0);

/// §4.1 clause 1/4 — the temp root guard: the durable path the spawn opens and
/// restores, removed on drop. **No file layout is asserted anywhere** (G-4).
struct U5iseRoot {
    root: PathBuf,
}

impl U5iseRoot {
    fn new(tag: &str) -> Self {
        let n = U5ISE_BLIND_SEQ.fetch_add(1, Ordering::SeqCst);
        let root =
            std::env::temp_dir().join(format!("gnosis-u5ise-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::create_dir_all(&root);
        U5iseRoot { root }
    }
    fn store_path(&self) -> PathBuf {
        self.root.join("store")
    }
}

impl Drop for U5iseRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// The lib-seeded store the Lane B spawns boot against: the path, the seeded
/// identity triple, and the guard that owns the temp dir.
struct U5iseSeed {
    _root: U5iseRoot,
    path: PathBuf,
    wiki: WikiId,
    doc: DocumentId,
    node: NodeId,
}

impl U5iseSeed {
    fn path_str(&self) -> &str {
        self.path.to_str().expect("the temp path is UTF-8")
    }
}

/// **§4.1's five preconditions, as the seeder that satisfies them** (Lane B's
/// `B-1`…`B-4` all spawn over this function's result):
///
/// 1. **lib-constructed** — `gnosis::open_store(&config)` plus the **public**
///    mutators (`create_wiki` → `create_document` → one `update_document` with the
///    node corpus and exactly one `DocHead` + one `DocEnd` edge), with **no** file
///    layout knowledge (G-4);
/// 2. **derived cache ABSENT** so the boot takes the **rebuild** fallback rather than
///    a zero-`embed` `Loaded` — this function calls **neither**
///    `persist_boot_derived_cache` nor the floor-advance seam, and it asserts the
///    absence through the lib seam (`load_derived_artifacts` ⇒ `Rebuilt { M-4 }`).
///    **A `Loaded` reading here is a FIXTURE failure, never a code finding**, and
///    `B-4` clause 2's positive hits assertion is the same self-check in its
///    positive form;
/// 3. **≥ 1 embeddable node** (a node with `value: Some(_)`), else the build
///    succeeds with zero `embed` calls and no marker can fire;
/// 4. **durable-and-restorable** — `StoreConfig::durable(path)` with the identity
///    configured, so the spawned boot reads `durability: "durable"` (and a later
///    cell can exercise the M-3/M-2 terms without re-seeding — hygiene, §4.1
///    clause 5);
/// 5. the **identity pair** the spawn's `extra` triples repeat
///    (`("ollama", model)`), kept as hygiene.
async fn u5ise_seed_durable_store(tag: &str, model: &str) -> U5iseSeed {
    let root = U5iseRoot::new(tag);
    let path = root.store_path();
    let cfg = gnosis::StoreConfig::durable(&path).with_provider_identity("ollama", model);
    let (store, first) =
        gnosis::open_store(&cfg).expect("§4.1 clause 4: the durable path opens and is healthy");
    assert_eq!(
        first,
        gnosis::DerivedLoadOutcome::Rebuilt {
            class: gnosis::DerivedMismatch::M4
        },
        "§4.1 clause 2: a freshly seeded durable store has NO derived cache — the first open must \
         report Rebuilt {{ M-4 }}; a Loaded reading is a fixture failure"
    );

    let wiki = store
        .create_wiki("u5ise-blind")
        .await
        .expect("create_wiki")
        .wiki_id;
    let doc = store
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: "u5ise-blind".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("create_document")
        .document_id;
    let node = NodeId("n1".to_string());
    let graph = Graph {
        nodes: vec![Node {
            document_id: doc.clone(),
            node_id: node.clone(),
            kind: gnosis::NodeKind::Content,
            value: Some("u5ise seeded corpus text".to_string()),
            fact_key: None,
            target: None,
        }],
        edges: vec![
            Edge {
                source: (doc.clone(), NodeId("ROOT".to_string())),
                target: (doc.clone(), node.clone()),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (doc.clone(), node.clone()),
                target: (doc.clone(), NodeId("END".to_string())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    };
    let current = store.get_document(&doc).await.expect("get_document");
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
        .expect("update_document (one value node + exactly one DocHead and one DocEnd)");

    // §4.1 clause 2's OBSERVABLE self-check: the cache is absent, so the boot must
    // rebuild. Read through the lib seam — never by a file name or a layout.
    assert_eq!(
        gnosis::load_derived_artifacts(&store, &cfg).expect("the load seam reports"),
        gnosis::DerivedLoadOutcome::Rebuilt {
            class: gnosis::DerivedMismatch::M4
        },
        "§4.1 clause 2: the seeded path's derived cache must still be ABSENT after seeding (the \
         seeder calls neither persist seam) — a Loaded reading means the cell would be silently \
         vacuous"
    );
    drop(store);

    U5iseSeed {
        _root: root,
        path,
        wiki,
        doc,
        node,
    }
}

impl Stub {
    /// **§4.6 — the NEW constructor, a CONSTRUCTOR and not a signature change.**
    /// `Stub::start(tags_delay, embed_delay)` keeps its signature and its four landed
    /// call sites byte-unchanged; this separate constructor adds the
    /// fail-on-*k*-th-`embed` mode.
    ///
    /// **The required mode is `k = 1` ONLY on the spawned side**: the first `embed`
    /// fails, so the boot's build takes its `Err` branch with zero successes. The
    /// `k = n` axis lives on the **lib** provider (`tests/props_u5_install_seam.rs`,
    /// where `n` is that fixture's own embeddable-node count); a spawned boot's corpus
    /// is the seeder's, whose embeddable count this file does not fix, so an
    /// un-driven `k = n` harness mode would be dead code a later reader could mistake
    /// for coverage.
    ///
    /// **The failure shape is the BODY, never the status**: the bin's `embed` ignores
    /// the HTTP status and requires `body["embeddings"][0]` to be an array, so the
    /// *k*-th answer carries a body **lacking `embeddings`** while the status stays
    /// `200` — the shape the landed stub already keeps.
    fn start_with_embed_failure(
        tags_delay: Duration,
        embed_delay: Duration,
        fail_at: usize,
    ) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("stub bind");
        let port = listener.local_addr().expect("stub addr").port();
        listener.set_nonblocking(true).expect("nonblocking");
        let stop = Arc::new(AtomicBool::new(false));
        let embed_calls = Arc::new(AtomicUsize::new(0));
        let stop_t = Arc::clone(&stop);
        let calls_t = Arc::clone(&embed_calls);
        std::thread::spawn(move || {
            while !stop_t.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let calls = Arc::clone(&calls_t);
                        std::thread::spawn(move || {
                            let _ = serve_stub_with_embed_failure(
                                stream,
                                tags_delay,
                                embed_delay,
                                calls,
                                fail_at,
                            );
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
            embed_calls,
        }
    }
}

/// The fail-on-*k*-th-`embed` stub body. `/api/tags` keeps the landed `200` + JSON
/// answer (the probe maps to `r.status().is_success()` and never parses the body, so
/// only a 2xx matters — and a non-2xx would make the boot `Unreachable`, so
/// `B-1`/`B-2`/`B-4` would false-red for a reason this file names). The *k*-th embed
/// answers **`200` with a body lacking `embeddings`**.
fn serve_stub_with_embed_failure(
    mut stream: TcpStream,
    tags_delay: Duration,
    embed_delay: Duration,
    embed_calls: Arc<AtomicUsize>,
    fail_at: usize,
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
    let head = String::from_utf8_lossy(&buf).to_string();
    let path = head
        .lines()
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .unwrap_or("/")
        .to_string();
    let body = if path.contains("/api/tags") {
        std::thread::sleep(tags_delay);
        r#"{"models":[{"name":"stub:latest","model":"stub:latest"}]}"#.to_string()
    } else if path.contains("/api/embed") {
        let nth = embed_calls.fetch_add(1, Ordering::SeqCst) + 1;
        std::thread::sleep(embed_delay);
        if nth == fail_at {
            // No `embeddings` key: the shape the bin treats as a failure, with the
            // status left at 200 (§4.6).
            r#"{"error":"the stub fails the k-th embed: a body lacking `embeddings`"}"#.to_string()
        } else {
            r#"{"embedding":[1.0,0.0,0.0],"embeddings":[[1.0,0.0,0.0]]}"#.to_string()
        }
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

/// **`B-4` — `R-L3` (iii)'s hits assertion on a SUCCESSFUL build over a seeded store,
/// and the marker's absence paired with it.**
///
/// A second spawn (§4.1 clause 5's spawn-2 `extra` triple: path + stub URL + the same
/// model) over a store satisfying §4.1's five preconditions, with an **all-`Ok`**
/// stub, so the build succeeds and the boot is `Ready`/`vector:true`.
///
/// 1. `/engine/status` reads `state: "Ready"` and `subsystems.vector == true`;
/// 2. `mode=vector` ⇒ **`200` whose hits INCLUDE the seeded node** — asserted as
///    **HITS, never as the flag alone** (§6 form 8: an empty corpus also yields
///    `Ok(Some(empty))` and reads `vector:true` **with zero `embed` calls** — the
///    battery's `R-L3` (v) park reason), with §3.3's parameter clause: query text
///    `"alpha"`, the stub's constant `[1.0, 0.0, 0.0]` for corpus and query text
///    alike, the seeded document's own wiki scope, `topK = 10`, membership (never a
///    rank) of the seeded `(documentId, nodeId)`, and a **non-empty** hit set;
/// 3. **and the marker is ABSENT from that spawn's stderr** — the half that kills an
///    "always print" implementation. Absence alone is no evidence that no build ran
///    (§6 form 7), so it is admissible **only paired with clause 2's positive hits**.
///
/// **`R-L3` (iii)/(v) are thereby un-parked IN FACT; the criteria themselves are NOT
/// re-scored** (§9.4).
#[tokio::test]
async fn blind_u6_e05b_the_all_ok_boot_serves_the_seeded_corpus_and_prints_no_marker() {
    let model = "stub:latest";
    let seeded = u5ise_seed_durable_store("e05b", model).await;
    let stub = Stub::start(Duration::from_millis(0), Duration::from_millis(0));
    let url = stub.url();
    let mut live = Spawned::start(&[
        ("GNOSIS_SERVER_STORE_PATH", seeded.path_str()),
        ("GNOSIS_SERVER_OLLAMA_URL", &url),
        ("GNOSIS_SERVER_OLLAMA_MODEL", model),
    ])
    .await;

    // Clause 1: the all-`Ok` boot built an index over the seeded corpus.
    let (code, body) = live.status_json().await;
    assert_eq!(code, 200, "B-4 clause 1: {body}");
    assert_eq!(
        body["state"], "Ready",
        "B-4 clause 1: an all-Ok stub over a seeded durable store boots Ready: {body}"
    );
    assert_eq!(
        body["subsystems"]["vector"], true,
        "B-4 clause 1: a successful build reads vector:true: {body}"
    );

    // Clause 2: the HITS (§3.3's pinned parameters; membership, never a rank).
    let (code, body) = live
        .post_query(serde_json::json!({
            "query": "alpha",
            "mode": "vector",
            "wikiId": seeded.wiki.0.clone(),
            "topK": 10,
        }))
        .await;
    assert_eq!(
        code, 200,
        "B-4 clause 2: a fresh, seeded index serves: {body}"
    );
    let hits: Vec<(String, String)> = body["payload"]["results"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .map(|r| {
                    (
                        r["document_id"].as_str().unwrap_or_default().to_string(),
                        r["node_id"].as_str().unwrap_or_default().to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    assert!(
        !hits.is_empty(),
        "B-4 clause 2: the hit set must be non-empty, so 'the hits include the seeded node' is \
         never satisfied by an empty leg: {body}"
    );
    assert!(
        hits.contains(&(seeded.doc.0.clone(), seeded.node.0.clone())),
        "B-4 clause 2: the seeded (documentId, nodeId) identity ({}, {}) must be among the hits — \
         this is also §4.1 clause 2's fixture self-check in its positive form (a Loaded boot would \
         show it too); observed {hits:?}",
        seeded.doc.0,
        seeded.node.0
    );

    // Clause 3: the marker's absence, paired with clause 2's positive hits.
    let stderr = live.stderr_text();
    assert!(
        !stderr.contains(BUILD_FAIL_MARKER),
        "B-4 clause 3: the marker must be ABSENT on an all-Ok boot (paired with clause 2's \
         positive hits — absence alone is no evidence that no build ran, §6 form 7); observed \
         stderr {stderr:?}"
    );
}
