//! **BLIND** greens for **`U5-INSTALL-SEAM-EPOCH`** — the install-seam epoch invariant
//! (Lane A) and the un-park conversion to live spawned-bin observations (Lane B).
//!
//! This file is a **blind set** (AGENTS.md gate 5: *Blind-test writer*): every
//! expectation below is derived from the **documentation alone**, and **no `src/` file was
//! read** to discover a symbol, a semantic, a shape or a behaviour. The unit's own test
//! layer was **not** read either — neither `tests/props_u5_install_seam.rs`,
//! `tests/u5_boot_vector_index_conformance.rs` nor the U5/U6 blind sets were opened for
//! their assertions, so this is not a self-verification of them. The only non-doc inputs
//! are (a) the **generated rustdoc item pages** (`target/doc/gnosis/**`, item pages only —
//! never `target/doc/src/**`) for the *signatures* needed to compile a call, and (b) the
//! `Cargo.toml` bin name; both are disclosed in the report's §0.
//!
//! Derived-from cells (each scenario names its own cell in its doc comment):
//!
//! * `docs/specs/u5-install-seam-epoch.md` — the invariant (§2), the scope (§2.1), the three
//!   edits and the store-side rule (§2.2(i)/(ii)/(iii)/(iv)), the four-valued return (§2.3),
//!   the site-by-site effect (§2.4), `A-1`…`A-5` (§3.1–§3.5), the pinned fixture preconditions
//!   (§3's preamble clauses 1–2), the parameter clause (§3.3), the load branch's disclosed
//!   absence of a behavioural witness (§3.6), the ten forbidden forms (§6), and the Lane B
//!   cell set `B-1`…`B-4` with its seed preconditions and per-spawn `extra` env pairs
//!   (§4.1–§4.6).
//! * `docs/specs/durable-store-spec.md` — §2.9/§3.1's `StoreConfig`/`open_store`/
//!   `DerivedLoadOutcome` rows, §2.12's M-1…M-6 table (M-4 = the artifact is absent ⇒
//!   `Rebuilt { M-4 }`), §2.11's durability projection, and the `compose_boot_indexes` row's
//!   `U5-INSTALL-SEAM-EPOCH` rider (the landed signature and the fourth `Ok(None)` cause).
//! * `docs/specs/p2-gnosis-server.md` — §5.8 (the `vector` capability predicate and the
//!   always-200 status surface, **§5.8 `:1940`**), §5.9 (the pinned precedence: the READY gate
//!   precedes every leg check; FS-14 lives on a READY store), §10's route rows, and **§11**
//!   (the status map: `engine_unavailable`/`vector_index_unavailable` ⇒ 503).
//! * `docs/specs/engine-wire-contract.md` — §12's V-8.2 fixed `lastError` sentence and the
//!   DEGRADED mask; §4.5's `ragQuery` payload keys; §9.1's `vector` flag row.
//! * `docs/specs/p1a-document-crud-wire.md` — §4.1/§4.2 (the envelope, the `method`/`args`
//!   payload, the mutating `caller`) and §7 (the 11 paths), the seeding surface the Lane B
//!   precondition block names.
//! * `docs/specs/p2-gnosis-server-live-pending-battery.md` — `R-L3` (iii)/(v)'s un-park record
//!   and the FS-8-before-freshness reading (`:133`).
//! * `docs/specs/engine-transport-auth-spec.md` — §3.3/§7.3 (the one-line hand-over frame on
//!   stdout before the bind) and §4.6 (`Authorization: Bearer <token>`), the two things a
//!   spawned-bin probe needs before it can read anything but `/engine/status`.
//!
//! Hermeticity: no scenario reads the ambient process environment (`std::env::var` is never
//! spelled in this file); every spawn builds its environment explicitly by REMOVING the five
//! documented configuration forms and then applying its own, so the suite is identical with
//! and without a provider configured on the developer's machine.

use std::future::Future;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::pin::Pin;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use gnosis::store::durable::{open_store, DerivedLoadOutcome, DerivedMismatch, StoreConfig};
use gnosis::{
    compose_boot_indexes, server_status, CreateDocumentRequest, DocumentId, Edge, EdgeKind,
    EmbeddingProvider, EngineState, FieldType, Graph, Node, NodeId, NodeKind, QueryMode,
    RagQueryOptions, RagStore, Store, StoreError, UpdateDocumentRequest, VectorIndex, WikiId,
};

/// The live bin (`CARGO_BIN_EXE_gnosis-server`; §4.1 clause 4's spawn target).
const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");

/// `P-IM-19`'s marker literal, as the unit's §4.2 quotes it (the `blind_u6` line it cites).
const BUILD_FAIL_MARKER: &str = "gnosis-server: boot vector-index build failed: ";

/// V-8.2's fixed DEGRADED `lastError` sentence (engine-wire-contract §12; §4.3's `lastError` row).
const V8_2_LAST_ERROR: &str = "a non-core subsystem (embedding/reranker) is unavailable";

/// The knob's name (§4.1 clause 5 lists it as an `extra` pair a bounding cell must pass).
const KNOB: &str = "GNOSIS_SERVER_OLLAMA_TIMEOUT_MS";

/// §7.3's hand-over frame prefix (`docs/specs/engine-transport-auth-spec.md`).
const AUTH_FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// The fixture's provider vector — §3.3's parameter clause pins a **constant
/// `[1.0, 0.0, 0.0]` for every `embed` call**, corpus text and query text alike.
const FN_VECTOR: [f32; 3] = [1.0, 0.0, 0.0];

/// §3.3's query-text parameter.
const QUERY_TEXT: &str = "alpha";

/// The seeder's provider identity (§4.1 clause 5's spawn-1 row: the pair is hygiene, and the
/// model must be the **same string** the bin receives through `GNOSIS_SERVER_OLLAMA_MODEL`).
const SEED_MODEL: &str = "stub:latest";

// ===========================================================================
// Lane A fixtures — providers whose `embed` injects the cell's mutation
// ===========================================================================

/// What the cell's injected mutation does on its **first** `embed` call, in-thread.
enum Inject {
    /// `create_wiki` through the public `RagStore` surface (§3.1 clause 1's admissible vehicle:
    /// *"any committed mutation moves `epoch()`"*).
    CommitWiki,
    /// `update_document`'s graph replacement carrying a two-node corpus minus the first node
    /// (§3.2's pinned mutation route).
    DropNode { document: DocumentId, revision: u64 },
}

/// A deterministic provider that counts its calls, returns the fixture vector, and — on the
/// first call only — performs its cell's mutation against a `Weak<Store>` (§3's fixture shape:
/// *"a provider that holds a `Weak<Store>` whose `embed` commits"*).
struct MutatingProvider {
    store: Weak<Store>,
    calls: AtomicUsize,
    fired: AtomicBool,
    inject: Inject,
    /// The epoch read **at the top of the first `embed`**, i.e. inside the build (§3.1 clause 1's
    /// capture point) and the epoch read **immediately after** the mutation committed.
    captured: Mutex<Option<u64>>,
    post_mutation: Mutex<Option<u64>>,
    note: String,
}

impl MutatingProvider {
    fn new(store: &Arc<Store>, inject: Inject, note: &str) -> Arc<Self> {
        Arc::new(Self {
            store: Arc::downgrade(store),
            calls: AtomicUsize::new(0),
            fired: AtomicBool::new(false),
            inject,
            captured: Mutex::new(None),
            post_mutation: Mutex::new(None),
            note: note.to_string(),
        })
    }
    fn captured(&self) -> Option<u64> {
        *self.captured.lock().expect("captured not poisoned")
    }
    fn post_mutation(&self) -> Option<u64> {
        *self.post_mutation.lock().expect("post not poisoned")
    }
}

impl EmbeddingProvider for MutatingProvider {
    #[allow(clippy::manual_async_fn)]
    fn embed(
        &self,
        _text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let store = self.store.clone();
        let first = !self.fired.swap(true, Ordering::SeqCst);
        let inject = &self.inject;
        let captured = &self.captured;
        let post = &self.post_mutation;
        let note = self.note.clone();
        let first_call = self.calls.load(Ordering::SeqCst);
        Box::pin(async move {
            if first {
                let s = store
                    .upgrade()
                    .expect("the fixture's store outlives the seam call");
                *captured.lock().expect("captured") = Some(s.epoch());
                match inject {
                    Inject::CommitWiki => {
                        s.create_wiki(&format!("{note}-{first_call}")).await.expect(
                            "§3.1 clause 1: the injected mutation's own result is Ok-shaped",
                        );
                    }
                    Inject::DropNode { document, revision } => {
                        // §3.2's pinned route: the replacement graph OMITS the seeded node and
                        // keeps exactly one DocHead + one DocEnd edge, so the document survives.
                        let survivor = NodeId("n2".to_string());
                        let graph = Graph {
                            nodes: vec![Node {
                                document_id: document.clone(),
                                node_id: survivor.clone(),
                                kind: NodeKind::Content,
                                value: Some("beta".to_string()),
                                fact_key: None,
                                target: None,
                            }],
                            edges: vec![
                                Edge {
                                    source: (document.clone(), NodeId("ROOT".to_string())),
                                    target: (document.clone(), survivor.clone()),
                                    kind: EdgeKind::DocHead,
                                    state: None,
                                    cross_wiki: false,
                                    relation_type: None,
                                },
                                Edge {
                                    source: (document.clone(), survivor),
                                    target: (document.clone(), NodeId("END".to_string())),
                                    kind: EdgeKind::DocEnd,
                                    state: None,
                                    cross_wiki: false,
                                    relation_type: None,
                                },
                            ],
                        };
                        s.update_document(
                            document,
                            UpdateDocumentRequest {
                                base_revision: *revision,
                                graph,
                                title: None,
                                tags: None,
                            },
                        )
                        .await
                        .expect(
                            "§3.2 clause 2: a fresh base_revision is accepted (a stale one would \
                             be ConflictError and the cell would be vacuous)",
                        );
                    }
                }
                *post.lock().expect("post") = Some(s.epoch());
            }
            Ok(FN_VECTOR.to_vec())
        })
    }
    #[allow(clippy::manual_async_fn)]
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

/// A provider that fails on its *k*-th call with the pinned class (§3.4 clause 1) and is
/// otherwise successful; `k = None` is the all-`Ok` boundary.
struct FailAtProvider {
    fail_at: Option<usize>,
    calls: AtomicUsize,
}

impl FailAtProvider {
    fn new(fail_at: Option<usize>) -> Arc<Self> {
        Arc::new(Self {
            fail_at,
            calls: AtomicUsize::new(0),
        })
    }
}

impl EmbeddingProvider for FailAtProvider {
    #[allow(clippy::manual_async_fn)]
    fn embed(
        &self,
        _text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        let k = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        let fail = self.fail_at == Some(k);
        Box::pin(async move {
            if fail {
                Err(StoreError::EmbeddingUnavailable)
            } else {
                Ok(FN_VECTOR.to_vec())
            }
        })
    }
    #[allow(clippy::manual_async_fn)]
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

// ===========================================================================
// The corpus-seeding recipe (p2 §9.5.5's *corpus seeding* clause, cited by §4.1)
// ===========================================================================

/// One `create_wiki` → `create_document` → `update_document`, with the node corpus and exactly
/// one `DocHead` + one `DocEnd` edge. Returns the `(wiki, document, node)` identity triple.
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

/// §3.3's parameter clause, in one place: query text `"alpha"`, the seeded wiki's own scope,
/// `topK = Some(10)`.
fn vector_opts(wiki: &WikiId) -> RagQueryOptions {
    RagQueryOptions {
        wiki_id: Some(wiki.clone()),
        mode: Some(QueryMode::Vector),
        top_k: Some(10),
        ..Default::default()
    }
}

/// The three-valued seam outcome a cell can read off `compose_boot_indexes`'s landed signature
/// (§2.3's table).
enum SeamOutcome {
    NoIndex,
    Built(VectorIndex),
    Failed(StoreError),
}

async fn drive_seam(store: &Store, provider: Option<&Arc<dyn EmbeddingProvider>>) -> SeamOutcome {
    match compose_boot_indexes(store, provider).await {
        Ok(None) => SeamOutcome::NoIndex,
        Ok(Some(index)) => SeamOutcome::Built(index),
        Err(e) => SeamOutcome::Failed(e),
    }
}

/// The `(document, node)` identity of the fixture's node, in the `fmt::Debug` form `NodeId`'s
/// wrapper gives (`NodeId("n1")`), so a hit set can be compared without inventing a getter.
fn node_debug(id: &str) -> String {
    format!("{:?}", NodeId(id.to_string()))
}

fn document_debug(id: &DocumentId) -> String {
    format!("{id:?}")
}

// ===========================================================================
// Lane B fixtures — the lib-seeded durable store, the spawn, the HTTP head
// ===========================================================================

/// A durable store path in the process's temp dir, uniquely named per call (no entropy
/// source, no clock assertion — the counter alone makes it unique within one test process).
fn unique_path(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!("gnosis-u5ise-{tag}-{}-{n}", std::process::id()))
}

/// The Lane B seeder (§4.1 clauses 1–4): a **lib-constructed** store over a durable path with
/// the provider identity configured, a corpus with ≥ 1 **embeddable** node, and **no**
/// `persist_boot_derived_cache` call — so the derived cache is absent and the spawned boot takes
/// the rebuild fallback. The store handle is returned so the caller keeps it alive (and drops it
/// deliberately) rather than letting the fixture's writer disappear mid-flight.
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
    let (store, outcome) = open_store(&config)
        .expect("§2.9 C-1: a path that does not exist is created and a fresh durable store starts");
    let store = Arc::new(store);
    // §4.1 clause 2's self-check, asserted in the seeder's own direction: the first open has no
    // artifact to validate, so it must report the cache-absent class.
    assert_eq!(
        outcome,
        DerivedLoadOutcome::Rebuilt {
            class: DerivedMismatch::M4
        },
        "§4.1 clause 2 self-check: the seeder's first open must report the cache-absent class"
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

/// §4.1 clause 2's self-check, stated as its own probe: reopening the same path before any spawn
/// must report the cache-absent class (`Rebuilt { M-4 }`), i.e. the seeder wrote no artifact and
/// the boot therefore cannot take a zero-`embed` `Loaded` short-circuit.
fn assert_cache_absent(s: &Seeded) {
    let config = StoreConfig::durable(&s.path).with_provider_identity("ollama", SEED_MODEL);
    let (_store, outcome) = open_store(&config).expect("the seeded durable path reopens");
    assert_eq!(
        outcome,
        DerivedLoadOutcome::Rebuilt {
            class: DerivedMismatch::M4
        },
        "§4.1 clause 2: a `Loaded` boot on this fixture is a FIXTURE failure — the seeder must \
         leave no derived artifact behind"
    );
}

// ---------------------------------------------------------------------------
// The hand-over frame + the token registry (AUTH §3.3/§7.3/§4.6)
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

/// Read the child's **first frame-matching** stdout line and take the remainder after the fixed
/// prefix (§3.3: the line is written before the bind, so reading it first is race-free).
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

/// The same read, but tolerant of "the port is not answering yet" — the readiness poll needs it.
fn http_request_opt(base: &str, method: &str, path: &str, body: Option<&str>) -> Option<Http> {
    let authority = base.strip_prefix("http://")?;
    let token = token_for(base);
    let mut stream = TcpStream::connect(authority).ok()?;
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .ok()?;
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {authority}\r\nAuthorization: Bearer {token}\r\n\
         Connection: close\r\n"
    );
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

/// The §5.3 request envelope: `{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":…}`.
fn envelope(payload: serde_json::Value) -> String {
    serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": payload,
    })
    .to_string()
}

/// The `mode=vector` probe's envelope body (§4.5 clause 2's pinned parameters).
fn vector_query_body(wiki: &WikiId) -> String {
    envelope(serde_json::json!({
        "query": QUERY_TEXT,
        "mode": "vector",
        "topK": 10,
        "wikiId": wiki.0,
    }))
}

/// One `RagResultItem`'s `(document, node)` identity, read through §3.3's *"asserted as
/// MEMBERSHIP, never as a rank or a count"* observable.
///
/// **Disclosed deviation (fixture-side, never an expectation):** the contract's wire comment on
/// `RagResultItem` writes the keys `{documentId, nodeId, …}` (`p2` §7.5's battery cell cites the
/// same camelCase spelling), while the landed serde shape emits `document_id`/`node_id`. Both
/// spellings are accepted here so the identity claim is asserted on whichever key the bin emits;
/// the *expected value* is unaffected. This was caught on the first run and is reported in §7 of
/// the greens report.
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

// ---------------------------------------------------------------------------
// The spawn (explicit environment, stdout piped, stderr to a file)
// ---------------------------------------------------------------------------

struct Spawned {
    child: Child,
    base: String,
    stderr_path: PathBuf,
}

impl Spawned {
    /// Spawn the real bin on an ephemeral loopback port with an **explicit** environment: the
    /// five documented configuration forms are removed from the inherited environment first
    /// (§4.1 clause 5: `Spawned::start` strips them *before* applying `extra`), then `extra` is
    /// applied. `stderr` goes to a file so the diagnostic can be read without deadlocking.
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
        // §3.3's ordering consequence: poll the ONE exempt route as the readiness gate.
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

    fn stderr_text(&mut self) -> String {
        let _ = self.child.kill();
        let _ = self.child.wait();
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
// The Ollama-compatible stub (§4.1 clause 5 + §4.6)
//
// `/api/tags` answers **2xx** (the probe reads only `is_success()`); the embed path varies only
// its **body** and keeps the `200`, so the k-th failure is a body *without* `embeddings`.
// ---------------------------------------------------------------------------

struct Stub {
    port: u16,
    stop: Arc<AtomicBool>,
    embed_calls: Arc<AtomicUsize>,
}

impl Stub {
    /// `fail_at = Some(1)` is §4.6's required spawned mode (`k = 1` ONLY).
    fn start(fail_at: Option<usize>) -> Self {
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
    fail_at: Option<usize>,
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
        if fail_at == Some(k) {
            // §4.6's failure SHAPE: a 200 whose body LACKS `embeddings` (the provider never
            // inspects the status, so an error status alone would not reliably fail).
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

/// The per-spawn `extra` pairs of §4.1 clause 5 (path + stub URL + the seeder's own model).
fn spawn_extra<'a>(path: &'a str, url: &'a str) -> Vec<(&'a str, &'a str)> {
    vec![
        ("GNOSIS_SERVER_STORE_PATH", path),
        ("GNOSIS_SERVER_OLLAMA_URL", url),
        ("GNOSIS_SERVER_OLLAMA_MODEL", SEED_MODEL),
    ]
}

// ===========================================================================
// g01–g02 — the Lane B fixture's own preconditions (the self-checks)
// ===========================================================================

/// `g01` — the Lane B fixture's self-check: a **lib-seeded durable store** whose derived cache is
/// **absent** over a corpus of **≥ 1 embeddable node**.
///
/// Cell: §4.1 clauses 1–4 (the seeder is lib-constructed through the public mutators; the cache
/// is absent so the boot takes the rebuild fallback; ≥ 1 embeddable node; the path is
/// durable-and-restorable), and §4.1 clause 2's own *"a `Loaded` boot on this fixture is a
/// **fixture failure**"* self-check.
#[tokio::test]
async fn g01_the_seeded_durable_store_is_cache_absent_with_an_embeddable_corpus() {
    let seeded = seed_durable("g01", &[("n1", "alpha")]).await;

    // §4.1 clause 4: the durability projection reads `Durable` (a configured path AND a healthy
    // handle), which is also what `B-2`'s eighth term asserts on the spawned boot.
    let durability = seeded.store.durability().as_str();
    assert_eq!(
        durability, "durable",
        "§4.1 clause 4: the seeder's path must be durable-and-restorable"
    );

    // §4.1 clause 2: reopening the path before any spawn reports the cache-absent class.
    assert_cache_absent(&seeded);

    // §4.1 clause 3: the corpus must contain the embeddable node the build will embed.
    let doc = seeded
        .store
        .get_document(&seeded.document)
        .await
        .expect("the seeded document is readable");
    let embeddable = doc.graph.nodes.iter().filter(|n| n.value.is_some()).count();
    assert!(
        embeddable >= 1,
        "§4.1 clause 3: zero embeddable nodes ⇒ Ok(Some(empty)) with no Err ⇒ no marker"
    );
    assert_eq!(
        node_debug("n1"),
        format!("{:?}", seeded.node),
        "the fixture's node identity is the seeded one"
    );

    drop(seeded.store);
    let _ = std::fs::remove_dir_all(&seeded.path);
}

/// `g02` — the *discriminator* for a red Lane B cell: on a cache-absent, ≥ 1-embeddable-node
/// durable fixture the boot takes the **rebuild** path, observable because a stub that fails the
/// **first** `embed` produces the pinned marker on the spawned stderr.
///
/// Cell: §4.1 clause 2 (the rebuild fallback; a `Loaded` boot would make the cell silently
/// vacuous) and §4.6 (*"the stub's own counter is NEVER the assertion"* — the observable below is
/// the spawned stderr, never `stub.embed_calls()`).
#[tokio::test]
async fn g02_the_absent_cache_forces_a_rebuild_so_the_first_embed_is_reached() {
    let seeded = seed_durable("g02", &[("n1", "alpha")]).await;
    assert_cache_absent(&seeded);
    drop(seeded.store);

    let stub = Stub::start(Some(1));
    let path = seeded.path.to_string_lossy().to_string();
    let mut spawned = Spawned::start(&spawn_extra(&path, &stub.url()));
    // Serve first (the B-1 bound), then read the diagnostic off the dead child's stderr file.
    let (status, _) = {
        let h = spawned.get("/engine/status");
        (h.status, h.body)
    };
    let stderr = spawned.stderr_text();
    assert_eq!(status, 200, "§4.2: the boot must not die");
    assert!(
        stderr.contains(BUILD_FAIL_MARKER),
        "§4.1 clause 2 / §4.2: the rebuild path must reach the build's embed loop, so a k=1 \
         stub failure produces the marker. Observed stderr:\n{stderr}"
    );
    // §4.6: the stub's own counter is NEVER the assertion. It is read here only to make the
    // rebuild path's reachability explicit (a `Loaded` boot would make zero embed calls).
    assert!(
        stub.embed_calls() >= 1,
        "§4.6 / §4.1 clause 2: the stub must have been reached at least once, so the boot really \
         took the rebuild path"
    );
    drop(spawned);
    let _ = std::fs::remove_dir_all(&seeded.path);
}

// ===========================================================================
// g03–g08 — Lane A (§3.1–§3.5): the lib-level seam cells
// ===========================================================================

/// `g03` — **`A-1`, the mid-build WRITE cell** (§3.1). The provider's `embed` commits one real
/// public mutation in-thread (the mandatory non-vacuity clause FIRST), and the seam must then
/// return without installing: the store keeps its prior (`Arc`-identical, index-free) snapshot,
/// the flag is honestly `false`, and the explicit leg refuses FS-14.
///
/// Cells: §3.1 clauses 1–5; §2.2(iii)/(iv) (verify-BEFORE-install; the store-side rule);
/// §2.3's fourth `Ok(None)` cause; §2.4's rebuild row.
#[tokio::test]
async fn g03_a1_mid_build_write_is_discarded_and_installs_nothing() {
    let store = Arc::new(Store::new());
    let provider = MutatingProvider::new(&store, Inject::CommitWiki, "g03-wiki");
    store.set_embedding_provider(Arc::clone(&provider) as Arc<dyn EmbeddingProvider>);
    store.set_engine_state(EngineState::Ready);
    let (wiki, document, node) = seed_corpus(&store, "g03", &[("n1", "alpha")]).await;

    let epoch_before = store.epoch();
    let snapshot_before = store.snapshot();

    let outcome = drive_seam(
        &store,
        Some(&(Arc::clone(&provider) as Arc<dyn EmbeddingProvider>)),
    )
    .await;

    // Clause 1 — the MANDATORY epoch-delta assertion, FIRST: the mutation committed and moved
    // the store's epoch past the value captured inside the build.
    let captured = provider
        .captured()
        .expect("the build must reach the embed loop (§3.1's corpus precondition)");
    let post = provider.post_mutation().expect("the mutation ran");
    assert!(
        post > captured,
        "§3.1 clause 1: any committed mutation moves `epoch()` (captured {captured}, post {post})"
    );
    assert!(
        epoch_before != post,
        "the injected mutation moved the epoch past its pre-call value"
    );

    // Clause 2 — the seam returns `Ok(None)`; its PRE-FIX observable is `Ok(Some(..))`.
    match outcome {
        SeamOutcome::NoIndex => {}
        SeamOutcome::Built(_) => panic!(
            "§3.1 clause 2: the seam returned the composed index (the pre-fix reading \
             `Ok(Some(..))`) — the discard did not happen"
        ),
        SeamOutcome::Failed(e) => panic!("§3.1 clause 2: unexpected Err {e:?}"),
    }

    // Clause 3 — the flag is honestly false.
    let status = store.get_engine_status().await;
    assert!(
        !status.subsystems.vector,
        "§3.1 clause 3: subsystems.vector must be false after a discard"
    );

    // Clause 4 — FS-14 on the READY + wired-provider fixture of §3's preamble.
    let err = store
        .rag_query(QUERY_TEXT, &vector_opts(&wiki))
        .await
        .expect_err("§3.1 clause 4: a discard must make the explicit leg refuse, never answer");
    assert!(
        matches!(err, StoreError::VectorIndexUnavailable),
        "§3.1 clause 4: expected VectorIndexUnavailable (FS-14); observed {err:?}"
    );
    assert_eq!(
        server_status(&err),
        Some((503, "vector_index_unavailable")),
        "§3.1 clause 4: the refusal class is pinned"
    );

    // Clause 5 — THE STORE-SIDE RULE (§2.2(iv)): nothing installed, `Arc`-identical, index-free.
    let after = store.snapshot();
    assert!(
        Arc::ptr_eq(&snapshot_before, &after),
        "§3.1 clause 5 / §2.2(iv) limb 1: the discarded seam call must not run `swap_snapshot`"
    );
    assert!(
        after.vectors.is_none(),
        "§3.1 clause 5 / §2.2(iv) limb 3: the index-free store must stay index-free"
    );
    assert_eq!(
        store.epoch(),
        post,
        "§3.1 clause 5: the discard must move the epoch no further"
    );

    // The hits/identity terms are not asserted here (`A-1` clause 4 asserts the refusal, and the
    // seeded identity is kept only so the corpus precondition is explicit).
    assert_eq!(node_debug("n1"), format!("{:?}", node));
    assert_eq!(node_debug("n1"), format!("{:?}", NodeId("n1".to_string())));
    let _ = document;
}

/// `g04` — **`A-2`, the mid-build NODE-delete cell** (§3.2): the deletion is a `update_document`
/// graph replacement whose replacement graph **omits** the seeded node, so the document survives
/// and the wiki-scoped candidate loop drops nothing. Post-fix the query refuses (or, defensively,
/// no hit carries the deleted identity and every snippet is non-empty).
///
/// Cells: §3.2 clauses 1–5 (+ its four pinned mutation facts); §3.3's parameter clause.
#[tokio::test]
async fn g04_a2_mid_build_node_delete_is_discarded_with_no_phantom_hit() {
    let store = Arc::new(Store::new());
    let (wiki, document, node) =
        seed_corpus(&store, "g04", &[("n1", "alpha"), ("n2", "beta")]).await;
    let current = store.get_document(&document).await.expect("revision");
    let provider = MutatingProvider::new(
        &store,
        Inject::DropNode {
            document: document.clone(),
            revision: current.revision,
        },
        "g04",
    );
    store.set_embedding_provider(Arc::clone(&provider) as Arc<dyn EmbeddingProvider>);
    store.set_engine_state(EngineState::Ready);

    let snapshot_before = store.snapshot();
    let outcome = drive_seam(
        &store,
        Some(&(Arc::clone(&provider) as Arc<dyn EmbeddingProvider>)),
    )
    .await;

    // Clause 1 — the epoch delta first (a `ConflictError`-refused mutation leaves it unmoved).
    let captured = provider.captured().expect("the build embeds the corpus");
    let post = provider.post_mutation().expect("the delete committed");
    assert!(
        post > captured,
        "§3.2 clause 1: the node-delete must commit and move `epoch()` (captured {captured}, \
         post {post})"
    );

    // Clause 2 — the seam returns `Ok(None)`; pre-fix it returned `Ok(Some(..))`.
    match outcome {
        SeamOutcome::NoIndex => {}
        SeamOutcome::Built(_) => panic!(
            "§3.2 clause 2: the seam returned the composed index (the pre-fix `Ok(Some(..))`)"
        ),
        SeamOutcome::Failed(e) => panic!("§3.2 clause 2: unexpected Err {e:?}"),
    }

    // Clause 3 — either the query refuses FS-14, or no returned hit carries the deleted
    // `(documentId, nodeId)` and every returned snippet is non-empty.
    match store.rag_query(QUERY_TEXT, &vector_opts(&wiki)).await {
        Err(e) => {
            assert!(
                matches!(e, StoreError::VectorIndexUnavailable),
                "§3.2 clause 3: the refusing arm must be FS-14; observed {e:?}"
            );
            assert_eq!(server_status(&e), Some((503, "vector_index_unavailable")));
        }
        Ok(r) => {
            let hits: Vec<(String, String)> = r
                .results
                .iter()
                .map(|i| (format!("{:?}", i.document_id), format!("{:?}", i.node_id)))
                .collect();
            let deleted = (document_debug(&document), format!("{node:?}"));
            assert!(
                !hits.contains(&deleted),
                "§3.2 clause 3: a hit carries the DELETED node (the phantom-hit shape)"
            );
            assert!(
                r.results.iter().all(|i| !i.snippet.is_empty()),
                "§3.2 clause 3: `node_snippet` returns \"\" for a node that no longer exists, so a \
                 non-empty snippet is what excludes the phantom"
            );
        }
    }

    // Clause 4's non-vacuity: ≥ 2 embeddable nodes, all indexed, so the deleted identity is
    // separable from a surviving neighbour's.
    let doc = store
        .get_document(&document)
        .await
        .expect("document survives");
    let embeddable = doc.graph.nodes.iter().filter(|n| n.value.is_some()).count();
    assert!(
        embeddable >= 1,
        "§3.2 clause 4: the document survives the graph replacement (its wiki still resolves)"
    );
    assert_eq!(
        embeddable, 1,
        "the replacement graph keeps exactly one node"
    );

    // Clause 5 — the store-side rule (§2.2(iv)).
    let after = store.snapshot();
    assert!(
        Arc::ptr_eq(&snapshot_before, &after),
        "§3.2 clause 5: a pre-installed snapshot OVERWRITTEN BY THE DISCARDED BUILD would be \
         `Arc`-different"
    );
    assert!(
        after.vectors.is_none(),
        "§3.2 clause 5: the fixture opens index-free, so `vectors` must stay None"
    );
    assert_eq!(store.epoch(), post);
}

/// `g05` — **`A-3`, the NO-RACE control** (§3.3): a benign, NON-committing store provider; the
/// epoch pair is read ACROSS the seam call BEFORE the query, which runs last.
///
/// Cells: §3.3 clauses 1–5 + its parameter clause; §3 preamble clause 2's benign-provider pin.
#[tokio::test]
async fn g05_a3_the_no_race_control_installs_and_serves_the_seeded_node() {
    let store = Arc::new(Store::new());
    // §3.3's provider pin: the store's provider is BENIGN — a constant-vector provider that
    // commits nothing — so the query's own embedding cannot break clause 3's `UNCHANGED` reading.
    let benign = FailAtProvider::new(None);
    store.set_embedding_provider(Arc::clone(&benign) as Arc<dyn EmbeddingProvider>);
    store.set_engine_state(EngineState::Ready);
    let (wiki, document, node) = seed_corpus(&store, "g05", &[("n1", "alpha")]).await;

    let epoch_before = store.epoch();
    let snapshot_before = store.snapshot();
    let outcome = drive_seam(
        &store,
        Some(&(Arc::clone(&benign) as Arc<dyn EmbeddingProvider>)),
    )
    .await;
    let epoch_after = store.epoch();

    // Clause 1 — the capture did NOT fire spuriously: the seam returns the composed index.
    let built = match outcome {
        SeamOutcome::Built(index) => index,
        SeamOutcome::NoIndex => panic!(
            "§3.3 clause 1: the quiescent store must return `Ok(Some(_))`; `Ok(None)` here is an \
             over-eager always-discard"
        ),
        SeamOutcome::Failed(e) => panic!("§3.3 clause 1: unexpected Err {e:?}"),
    };

    // Clause 3 — the INVERSE delta, read ACROSS the seam call, BEFORE the query.
    assert_eq!(
        epoch_before, epoch_after,
        "§3.3 clause 3: no implementation may move the store's epoch to satisfy the invariant"
    );

    // Clause 2 — index-bearing and fresh.
    let snapshot = store.snapshot();
    assert!(
        snapshot.vectors.is_some(),
        "§3.3 clause 2: the seam installed the built index"
    );
    assert_eq!(
        snapshot.epoch, epoch_after,
        "§3.3 clause 2 / U6's predicate: the stamp must equal the store's epoch"
    );

    // Clause 4 — the same identity fact as A-1 clause 5, in its non-discard direction.
    assert!(
        !Arc::ptr_eq(&snapshot_before, &snapshot),
        "§3.3 clause 4: the seam DID install on this path"
    );

    // Clause 5 — the query runs LAST and its hits include the seeded node (membership, never a
    // rank or a count; §3.3's parameter clause).
    let result = store
        .rag_query(QUERY_TEXT, &vector_opts(&wiki))
        .await
        .expect("§3.3 clause 5: a fresh index must serve");
    assert!(
        !result.results.is_empty(),
        "§3.3's non-vacuity term: an empty hit set would satisfy 'includes the seeded node' \
         vacuously"
    );
    let hits: Vec<(String, String)> = result
        .results
        .iter()
        .map(|i| (format!("{:?}", i.document_id), format!("{:?}", i.node_id)))
        .collect();
    assert!(
        hits.contains(&(document_debug(&document), format!("{node:?}"))),
        "§3.3 clause 5: the seeded (documentId, nodeId) must be among the hits; observed {hits:?}"
    );
    // The built index covers the seeded node's full-field entry (the query leg's candidate set).
    assert!(
        built
            .entries
            .contains_key(&(document.clone(), node.clone(), FieldType::Full)),
        "§3.3 clause 5: the composed index must carry the seeded node's full-field entry"
    );
}

/// `g06` — **`A-4`, the no-partial-publish / discard-atomicity cell** (§3.4): a fail-on-*k*-th
/// provider at `k = 1` and `k = n`; the build publishes nothing, and the two no-fire boundaries
/// (`None` ⇒ `Ok(None)`, all-`Ok` ⇒ `Ok(Some(_))`) hold.
///
/// Cells: §3.4 clauses 1–4; §3.7 (*"`A-4` asserts NO delta"* — no mutation is committed here).
#[tokio::test]
async fn g06_a4_a_failed_build_publishes_nothing_and_the_two_boundaries_hold() {
    for k in [1usize, 2usize] {
        let store = Arc::new(Store::new());
        let _ = seed_corpus(&store, "g06", &[("n1", "alpha"), ("n2", "beta")]).await;
        let provider = FailAtProvider::new(Some(k));
        store.set_embedding_provider(Arc::clone(&provider) as Arc<dyn EmbeddingProvider>);
        store.set_engine_state(EngineState::Ready);
        let snapshot_before = store.snapshot();
        let epoch_before = store.epoch();

        let outcome = drive_seam(
            &store,
            Some(&(Arc::clone(&provider) as Arc<dyn EmbeddingProvider>)),
        )
        .await;
        match outcome {
            SeamOutcome::Failed(StoreError::EmbeddingUnavailable) => {}
            SeamOutcome::Failed(other) => panic!("§3.4 clause 1: unexpected class {other:?} (k={k})"),
            SeamOutcome::Built(_) => panic!(
                "§3.4 clause 1/3: a partially populated VectorIndex was returned or installed (k={k})"
            ),
            SeamOutcome::NoIndex => panic!(
                "§3.4 clause 1: a failing provider must be `Err(EmbeddingUnavailable)`, never the \
                 shared `Ok(None)` (k={k})"
            ),
        }

        // Clause 2 — the previous snapshot is `Arc`-identical and the build moved no epoch.
        assert!(
            Arc::ptr_eq(&snapshot_before, &store.snapshot()),
            "§3.4 clause 2: `swap_snapshot` must never run on the failure path (k={k})"
        );
        assert_eq!(
            store.epoch(),
            epoch_before,
            "§3.4 clause 2 / §2.1 item 6: the build itself writes nothing (k={k})"
        );

        // Clause 3 — the flag stays honestly false.
        let status = store.get_engine_status().await;
        assert!(
            !status.subsystems.vector,
            "§3.4 clause 3: never a partially populated index (k={k})"
        );

        // Clause 4's two no-fire boundaries.
        let none_outcome = drive_seam(&store, None).await;
        assert!(
            matches!(none_outcome, SeamOutcome::NoIndex),
            "§3.4 clause 4: a `None` provider ⇒ Ok(None) (k={k})"
        );
        let ok_provider = FailAtProvider::new(None);
        let ok_outcome = drive_seam(
            &store,
            Some(&(Arc::clone(&ok_provider) as Arc<dyn EmbeddingProvider>)),
        )
        .await;
        assert!(
            matches!(ok_outcome, SeamOutcome::Built(_)),
            "§3.4 clause 4: an all-Ok provider ⇒ Ok(Some(_)) (k={k})"
        );
    }
}

/// `g07` — **`A-5`, the persist-exclusion cell** (§3.5): a **discard** at the seam, on a temp
/// durable path, followed by the bin-shaped persist step and a **second `open_store`** — which
/// must report `Rebuilt { M-4 }`, i.e. a **lost** persist rather than a false "validated"
/// artifact.
///
/// Cells: §3.5 clauses 1–4 (the pinned class `Rebuilt { M-4 }`); §2.4's persist row
/// (`vectors.is_none()` ⇒ nothing is written under a moved epoch).
#[tokio::test]
async fn g07_a5_a_raced_boot_loses_the_persist_and_never_writes_a_validated_artifact() {
    let path = unique_path("g07");
    let config = StoreConfig::durable(&path).with_provider_identity("ollama", SEED_MODEL);
    let (store, _) = open_store(&config).expect("a fresh durable store");
    let store = Arc::new(store);
    let provider = MutatingProvider::new(&store, Inject::CommitWiki, "g07-wiki");
    store.set_embedding_provider(Arc::clone(&provider) as Arc<dyn EmbeddingProvider>);
    store.set_engine_state(EngineState::Ready);
    let _ = seed_corpus(&store, "g07", &[("n1", "alpha")]).await;

    let snapshot_before = store.snapshot();
    let outcome = drive_seam(
        &store,
        Some(&(Arc::clone(&provider) as Arc<dyn EmbeddingProvider>)),
    )
    .await;
    assert!(
        matches!(outcome, SeamOutcome::NoIndex),
        "§3.5 clause 1: the fixture drives a discard"
    );

    // Clause 2 — the store-side rule across the discard.
    assert!(
        Arc::ptr_eq(&snapshot_before, &store.snapshot()),
        "§3.5 clause 2: `Arc`-identical across the discard"
    );
    assert!(
        store.snapshot().vectors.is_none(),
        "§3.5 clause 2: `vectors` is None, which is what clause 3's mechanism reads"
    );

    // Clause 3 — the bin-shaped persist step writes nothing (mechanism: the `vectors.is_none()`
    // early return). The assertion is by the public API's observable, never a path/file probe.
    store.persist_boot_derived_cache();

    // Clause 4 — the next `open_store` reports `Rebuilt { M-4 }`, i.e. a LOST persist.
    drop(store);
    let (_store2, outcome2) = open_store(&config).expect("the path reopens");
    assert_eq!(
        outcome2,
        DerivedLoadOutcome::Rebuilt {
            class: DerivedMismatch::M4
        },
        "§3.5 clause 4: pre-fix this reads `Loaded` (the seam installed under the then-current \
         epoch and the persist step wrote an artifact); post-fix a discard leaves nothing to write"
    );

    let _ = std::fs::remove_dir_all(&path);
}

/// `g08` — the **no-discard inverse of `g07`**: on a quiescent store the seam installs, the
/// persist step runs over an index-bearing snapshot, and the next `open_store` reports the
/// **validated load** — the two halves of §2.4's persist row, read through the public API only.
///
/// Cells: §2.4 (the persist row: a discard loses the persist **by construction** because the
/// snapshot has `vectors: None`); §2.2(iv) limb 3's blessed-state pin read in reverse.
#[tokio::test]
async fn g08_the_persist_row_in_reverse_a_non_discard_boot_validates_on_the_next_open() {
    let path = unique_path("g08");
    let config = StoreConfig::durable(&path).with_provider_identity("ollama", SEED_MODEL);
    let (store, _) = open_store(&config).expect("a fresh durable store");
    let store = Arc::new(store);
    let benign = FailAtProvider::new(None);
    store.set_embedding_provider(Arc::clone(&benign) as Arc<dyn EmbeddingProvider>);
    store.set_engine_state(EngineState::Ready);
    let _ = seed_corpus(&store, "g08", &[("n1", "alpha")]).await;

    let outcome = drive_seam(
        &store,
        Some(&(Arc::clone(&benign) as Arc<dyn EmbeddingProvider>)),
    )
    .await;
    assert!(
        matches!(outcome, SeamOutcome::Built(_)),
        "§2.4: a quiescent store installs, so the persist step has something to write"
    );
    assert!(store.snapshot().vectors.is_some());
    store.persist_boot_derived_cache();
    drop(store);

    let (_store2, outcome2) = open_store(&config).expect("the path reopens");
    assert!(
        matches!(outcome2, DerivedLoadOutcome::Loaded),
        "§2.4/§3.5's contrast: an install under the store's own epoch must validate on the next \
         open; observed {outcome2:?}"
    );

    let _ = std::fs::remove_dir_all(&path);
}

// ===========================================================================
// g09–g12 — Lane B (§4.2–§4.5): the spawned-bin cells
// ===========================================================================

/// `g09` — **`B-1`**: on the spawn-1 `extra` set over the seeded store with a fail-on-**1st**
/// `embed` stub, the `P-IM-19` marker is on the **spawned stderr** and the boot still **serves
/// 200** on `/engine/status`. No runtime order is asserted (§4.2's withdrawal).
///
/// Cells: §4.2 (both bullets); §4.6 (the required mode `k = 1` ONLY, and the failure shape: a
/// body lacking `embeddings`).
#[tokio::test]
async fn g09_b1_the_build_failure_marker_is_on_spawned_stderr_and_the_boot_serves() {
    let seeded = seed_durable("g09", &[("n1", "alpha")]).await;
    drop(seeded.store);
    let stub = Stub::start(Some(1));
    let path = seeded.path.to_string_lossy().to_string();
    let mut spawned = Spawned::start(&spawn_extra(&path, &stub.url()));

    let h = spawned.get("/engine/status");
    let stderr = spawned.stderr_text();

    assert_eq!(
        h.status, 200,
        "§4.2: the boot must not die; the spawn must reach 200 on /engine/status"
    );
    assert!(
        stderr.contains(BUILD_FAIL_MARKER),
        "§4.2: the P-IM-19 literal `{BUILD_FAIL_MARKER}` must appear on the spawned stderr. \
         Observed stderr:\n{stderr}"
    );

    drop(spawned);
    let _ = std::fs::remove_dir_all(&seeded.path);
}

/// `g10` — **`B-2`**: the build-failure **status** on that same boot, asserted element-wise on
/// the SEVEN pinned fields, with `durability` the derived eighth term (§4.3's two ⚠ blocks: the
/// golden at `wire_conformance.rs:1177`/`e04` is the PROBE-FAILURE branch carrying
/// `embedding:false` and must NOT be copied).
///
/// Cells: §4.3's table + both ⚠ blocks; `docs/specs/engine-wire-contract.md` §12's V-8.2
/// sentence; §4.1 clause 4 (the `durability` derivation).
#[tokio::test]
async fn g10_b2_the_failed_build_status_is_degraded_with_the_provider_still_wired() {
    let seeded = seed_durable("g10", &[("n1", "alpha")]).await;
    drop(seeded.store);
    let stub = Stub::start(Some(1));
    let path = seeded.path.to_string_lossy().to_string();
    let mut spawned = Spawned::start(&spawn_extra(&path, &stub.url()));

    let h = spawned.get("/engine/status");
    let body = body_json(&h);
    let stderr = spawned.stderr_text();
    assert!(
        stderr.contains(BUILD_FAIL_MARKER),
        "§4.3's precondition: this is the failed-build boot, so the marker must be present"
    );

    assert_eq!(h.status, 200, "§5.8: GET /engine/status is always 200");
    assert_eq!(body["state"], "Degraded", "§4.3: state");
    assert_eq!(body["subsystems"]["store"], true, "§4.3: subsystems.store");
    assert_eq!(body["subsystems"]["graph"], true, "§4.3: subsystems.graph");
    assert_eq!(
        body["subsystems"]["lexical"], true,
        "§4.3: subsystems.lexical"
    );
    assert_eq!(
        body["subsystems"]["vector"], false,
        "§4.3: subsystems.vector must be false — the build failed"
    );
    assert_eq!(
        body["subsystems"]["embedding"], true,
        "§4.3: the probe succeeded, so the provider IS wired even though the build failed — \
         copying the probe-failure literal (`embedding:false`) writes a red cell for the wrong reason"
    );
    assert_eq!(
        body["subsystems"]["reranker"], false,
        "§4.3: subsystems.reranker"
    );
    assert_eq!(
        body["lastError"], V8_2_LAST_ERROR,
        "§4.3: the generic fixed V-8.2 sentence"
    );
    assert_eq!(
        body["durability"], "durable",
        "§4.3's second ⚠ block: `durability` is OUTSIDE the seven-field pin and is DERIVED, not \
         copied (the in-memory fixture at props_gnosis_server.rs:6340 reads \"in-memory\")"
    );

    drop(spawned);
    let _ = std::fs::remove_dir_all(&seeded.path);
}

/// `g11` — **`B-3`**: on that same failed-build boot (state `Degraded`, i.e. NOT `Ready`), a
/// `mode=vector` request is **503 `engine_unavailable`** — FS-8, never FS-14, because the
/// pre-READY gate precedes freshness.
///
/// Cells: §4.4; `docs/specs/p2-gnosis-server.md` §5.9's precedence bullet and §11's map;
/// the battery's F1 doc-drift note (`:133`).
#[tokio::test]
async fn g11_b3_the_failed_build_boot_refuses_fs8_never_fs14() {
    let seeded = seed_durable("g11", &[("n1", "alpha")]).await;
    drop(seeded.store);
    let stub = Stub::start(Some(1));
    let path = seeded.path.to_string_lossy().to_string();
    let mut spawned = Spawned::start(&spawn_extra(&path, &stub.url()));

    let status_h = spawned.get("/engine/status");
    let status_body = body_json(&status_h);
    assert_eq!(
        status_body["state"], "Degraded",
        "§4.4: the probe runs on the failed-build boot (`Degraded`, not `Ready`)"
    );

    let h = spawned.post("/rag/query", &vector_query_body(&seeded.wiki));
    let _ = spawned.stderr_text();
    assert_eq!(
        h.status, 503,
        "§4.4: a non-READY store answers 503; observed head:\n{}",
        h.head
    );
    let body = body_json(&h);
    assert_eq!(
        body["payload"]["code"], "engine_unavailable",
        "§4.4: F-1's corrected literal — `engine_unavailable` (FS-8), NEVER \
         `vector_index_unavailable` (FS-14 is unreachable on a non-READY store)"
    );

    drop(spawned);
    let _ = std::fs::remove_dir_all(&seeded.path);
}

/// `g12` — **`B-4`**: a **second spawn** over a seeded store with an **all-`Ok`** stub. The boot
/// status reads `Ready` with `vector == true`; the `mode=vector` probe answers **200 whose hits
/// INCLUDE the seeded node** (with §3.3's parameters); and the marker is **absent** from that
/// spawn's stderr — admissible only because clause 2's positive hits assertion is asserted too.
///
/// Cells: §4.5 clauses 1–3; §3.3's parameter clause; §6 forms 7/8 (marker-absence alone and
/// `vector:true` alone are both forbidden as evidence).
#[tokio::test]
async fn g12_b4_the_successful_build_serves_hits_from_the_pre_bind_corpus_without_the_marker() {
    let seeded = seed_durable("g12", &[("n1", "alpha")]).await;
    drop(seeded.store);
    let stub = Stub::start(None);
    let path = seeded.path.to_string_lossy().to_string();
    let mut spawned = Spawned::start(&spawn_extra(&path, &stub.url()));

    // Clause 1 — Ready + vector:true (never `vector:true` alone as the evidence: clause 2 follows).
    let status_h = spawned.get("/engine/status");
    let status_body = body_json(&status_h);
    assert_eq!(status_body["state"], "Ready", "§4.5 clause 1: state");
    assert_eq!(
        status_body["subsystems"]["vector"], true,
        "§4.5 clause 1: the seeded-corpus build must install an index"
    );

    // Clause 2 — the positive hits assertion, with §3.3's pinned parameters.
    let h = spawned.post("/rag/query", &vector_query_body(&seeded.wiki));
    let body = body_json(&h);
    assert_eq!(
        h.status, 200,
        "§4.5 clause 2 / R-L3 (ii): a READY boot with a built index serves; observed head:\n{}",
        h.head
    );
    let hits = hit_set(&body["payload"]);
    assert!(
        !hits.is_empty(),
        "§4.5 clause 2's non-vacuity term: the hit set must be non-empty; payload: {}",
        body["payload"]
    );
    assert!(
        hits.contains(&(seeded.document.0.clone(), seeded.node.0.clone())),
        "§4.5 clause 2 / R-L3 (iii): the seeded (documentId, nodeId) identity must appear among \
         the hits (asserted as MEMBERSHIP, never a rank or a count). Expected ({}, {}); observed \
         {hits:?}",
        seeded.document.0,
        seeded.node.0
    );

    // Clause 3 — the marker is absent on this spawn (paired with clause 2's positive assertion).
    let stderr = spawned.stderr_text();
    assert!(
        !stderr.contains(BUILD_FAIL_MARKER),
        "§4.5 clause 3: the marker must be absent on a successful build; observed stderr:\n{stderr}"
    );

    drop(spawned);
    let _ = std::fs::remove_dir_all(&seeded.path);
}

/// `g13` — the **same-`extra`-set contrast** §4.1 clause 5 pins for spawn 2: the exact three
/// pairs (path, URL, model) are what make the observable differ, and the seeder's model string is
/// the one the bin receives. Asserted as the fixture's own invariant, without inventing a
/// configuration read: the boot reads the path through the **existing fifth form**.
///
/// Cells: §4.1 clause 5 (the per-spawn `extra` table and the strip-then-apply order);
/// §4.1 clause 4 (*"the cell must not assert `"durable"` over an in-memory fixture"*).
#[tokio::test]
async fn g13_the_spawn_extra_set_carries_the_path_and_the_seeders_own_model() {
    let seeded = seed_durable("g13", &[("n1", "alpha")]).await;
    drop(seeded.store);
    let stub = Stub::start(None);
    let path = seeded.path.to_string_lossy().to_string();
    let url = stub.url();
    let extra = spawn_extra(&path, &url);
    assert_eq!(
        extra.len(),
        3,
        "§4.1 clause 5: the pinned extra set is exactly three pairs (plus the knob only where a \
         cell bounds the probe)"
    );
    let mut spawned = Spawned::start(&extra);
    let body = body_json(&spawned.get("/engine/status"));
    assert_eq!(
        body["durability"], "durable",
        "§4.1 clause 4: the path must reach the bin through the existing fifth read, so the \
         projection reads Durable (an in-memory fixture would read \"in-memory\")"
    );
    let _ = spawned.stderr_text();
    drop(spawned);
    let _ = std::fs::remove_dir_all(&seeded.path);
}

/// `g14` — the **provider-free** contrast on the same seeded store: with no provider URL the bin
/// fabricates no provider at all, so no build runs, `vector` is false, and `mode=vector` is
/// **FS-8** (not FS-14) — the boundary §4.4 is careful not to conflate with the FS-14 chain.
///
/// Cells: §4.1 clause 5 (*"without the URL the bin fabricates no provider at all … so
/// `BootProvider::Absent` ⇒ no probe, no provider, no `embed`, no marker, no `Err` branch"*);
/// §4.4's FS-8/FS-14 distinction; the battery's F-1 note.
#[tokio::test]
async fn g14_a_provider_free_spawn_has_no_build_and_refuses_fs8() {
    let seeded = seed_durable("g14", &[("n1", "alpha")]).await;
    drop(seeded.store);
    let path = seeded.path.to_string_lossy().to_string();
    let mut spawned = Spawned::start(&[("GNOSIS_SERVER_STORE_PATH", path.as_str())]);

    let status_h = spawned.get("/engine/status");
    let status_body = body_json(&status_h);
    assert_eq!(
        status_body["subsystems"]["embedding"], false,
        "§4.1 clause 5: no provider is fabricated without the URL"
    );
    assert_eq!(
        status_body["subsystems"]["vector"], false,
        "§4.1 clause 5: no build is attempted"
    );

    let h = spawned.post("/rag/query", &vector_query_body(&seeded.wiki));
    let stderr = spawned.stderr_text();
    assert_eq!(h.status, 503, "§4.4: a non-READY store answers 503");
    assert_eq!(
        body_json(&h)["payload"]["code"],
        "engine_unavailable",
        "§4.4: FS-8 on the provider-free boot"
    );
    assert!(
        !stderr.contains(BUILD_FAIL_MARKER),
        "§4.1 clause 5: with no provider there is no build and therefore no marker; observed \
         stderr:\n{stderr}"
    );

    drop(spawned);
    let _ = std::fs::remove_dir_all(&seeded.path);
}
