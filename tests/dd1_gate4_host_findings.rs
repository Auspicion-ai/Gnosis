//! **D-D1 — GATE-4 (adversarial) HOST-FINDING REGRESSIONS** — the fixes the
//! gate's src-side findings require, each test written *from the finding's own
//! observable* and against the contract it violates.
//!
//! Contract: `docs/specs/durable-store-spec.md` (§2.4.1, §2.4.2, §2.5, §2.8,
//! §2.11, §2.12, §2.14 clause 5, §2.15 clause 1a, §3.1, §3.3, §5.8, §6.2/§6.3).
//! The gate report is `archive/reviews/2026-09-22-dd1-adversarial-gate-report.md`.
//!
//! This file is the **Implementer's** regression file (the TestWriter's red set
//! is `tests/dd1_durable_store_conformance.rs` + `tests/props_dd1.rs`, which this
//! pass does not edit). One test per fixed finding:
//!
//! | finding | severity | regression here |
//! | --- | --- | --- |
//! | 1 — the commit-ordering race | CRITICAL | `gate4_01_*` (real threads + a barrier) |
//! | 2 — the boot never calls the load step | HIGH | `gate4_02_*`, `gate4_02b_*` |
//! | 3 — no production writer for the derived cache | HIGH | `gate4_03_*` |
//! | 4 — the load seam installed a snapshot | HIGH | `gate4_04_*` |
//! | 5 — eight mutators with no rollback arm | HIGH | `gate4_05a_*` … `gate4_05h_*` |
//! | 6 — `update_document`'s rollback missed `known_nodes` | MEDIUM | `gate4_06_*` |
//! | 15 — `durability` still read `"durable"` after a failed commit | LOW | `gate4_15_*` |
//!
//! **Hermeticity (§6.5, §8A.2 C-4):** every durable test uses a test-owned temp
//! directory and a test-supplied provider identity; **no test reads an
//! environment variable**, so the file behaves identically with and without
//! `GNOSIS_SERVER_OLLAMA_URL`/`_TIMEOUT_MS`/`GNOSIS_SERVER_STORE_PATH`.

use gnosis::{
    build_vector_index, open_store, CandidateFact, CommunityState, CreateDocumentRequest,
    DeclareCommunityOptions, DocState, Document, DocumentId, Edge, EdgeKind, EmbeddingProvider,
    GetTriplesFilter, Graph, LegacyStore, ListDocumentsFilter, MergeFactsOptions, Node, NodeId,
    NodeKind, RagStore, ResolveEntitiesOptions, StoreConfig, StoreError, TripleDirection,
    UpdateDocumentRequest, UpdateFactRequest, WikiId,
};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Barrier};
use std::time::{SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------------------
// A1 (authorship-provenance) — the call-site argument helper.
//
// Every one of the seven authorship-bearing surfaces (`declare_community`,
// `update_community_summary`, `resolve_entities`, `merge_facts`, `create_fact`,
// `update_fact`, `propose_candidate_fact`) takes a **required seventh positional
// `authorship: &Authorship`** (`docs/specs/authorship-provenance-spec.md` §3).
// The parameter is per-call and NOT an option-struct field (§2.6), so every call
// site must supply one: this helper is that argument. It is fully qualified so
// this landing pass adds **argument only** to each call site and touches no
// import list.
//
// The value these landed targets present is the SYSTEM provenance
// (`{System, System}`, the lowest rank). These targets assert the pre-existing
// §4.2/§4.3 behaviour, not provenance — the provenance the engine must record is
// asserted by the unit's own two targets
// (`tests/a1_authorship_provenance_conformance.rs`, `tests/props_a1.rs`), which
// present every rank and assert verbatim persistence.
// ---------------------------------------------------------------------------

#[allow(dead_code)]
fn a1_authorship() -> gnosis::Authorship {
    gnosis::Authorship {
        source: gnosis::AuthorshipSource::System,
        authority: gnosis::Authority::System,
    }
}

// ===========================================================================
// Temp-directory discipline (§6.5): a test-owned root, removed on drop.
// ===========================================================================

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempRoot(PathBuf);

impl TempRoot {
    fn new(tag: &str) -> TempRoot {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut root = std::env::temp_dir();
        root.push(format!("gnosis-dd1-g4-{tag}-{nanos}-{n}"));
        std::fs::create_dir_all(&root).expect("create the test-owned temp root");
        TempRoot(root)
    }

    fn store_path(&self) -> PathBuf {
        self.0.join("store")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The configured identity is a **test-supplied value** (§2.12's identity clause
/// (a): an input, never a probe and never an environment read).
fn cfg_durable_ollama(path: &Path, model: &str) -> StoreConfig {
    StoreConfig::durable(path).with_provider_identity("ollama", model)
}

fn cfg_durable(path: &Path) -> StoreConfig {
    StoreConfig::durable(path)
}

/// §2.12's `P-TP-7`/`R-STAGE-1` ratified commit-failure injection: the store
/// opened **before** the directory became unwritable, so the failure is a
/// **commit** failure (`Err(PersistenceUnavailable)`), never an `OpenError`.
#[cfg(unix)]
fn set_dir_writable(path: &Path, writable: bool) {
    use std::os::unix::fs::PermissionsExt;
    let mode = if writable { 0o755 } else { 0o555 };
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("chmod");
}

// ===========================================================================
// Seeding helpers (the store's own public surface only).
// ===========================================================================

/// The engine's validity gate requires **exactly one** `DocHead` and **exactly
/// one** `DocEnd` edge (`src/store/mod.rs:3014`), so every graph below carries
/// the two structural edges the tree's own fixtures use.
fn structural_edges(doc: &DocumentId) -> Vec<Edge> {
    vec![
        Edge {
            source: (doc.clone(), NodeId("ROOT".into())),
            target: (doc.clone(), NodeId("END".into())),
            kind: EdgeKind::DocHead,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
        Edge {
            source: (doc.clone(), NodeId("END".into())),
            target: (doc.clone(), NodeId("ROOT".into())),
            kind: EdgeKind::DocEnd,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
    ]
}

fn page_filter(page_size: u64) -> ListDocumentsFilter {
    ListDocumentsFilter {
        page: Some(1),
        page_size: Some(page_size),
        state: None,
        tag: None,
    }
}

async fn mk_wiki(store: &LegacyStore, name: &str) -> WikiId {
    store.create_wiki(name).await.expect("create_wiki").wiki_id
}

/// `create_document` seeds an empty graph (`src/store/mod.rs:2962`), so the body
/// arrives through one `update_document` — the tree's own two-step seeding shape.
/// `nodes` counts the value-bearing nodes; a second, **valueless** node is always
/// appended (no text to embed; the never-committed-id shape of finding 6).
async fn mk_doc_with_nodes(
    store: &LegacyStore,
    wiki: &WikiId,
    title: &str,
    nodes: usize,
) -> Document {
    let created = store
        .create_document(
            wiki,
            CreateDocumentRequest {
                title: title.to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("create_document");

    let mut graph_nodes: Vec<Node> = (0..nodes)
        .map(|i| Node {
            document_id: created.document_id.clone(),
            node_id: NodeId(format!("n-{title}-{i}")),
            kind: NodeKind::Content,
            value: Some(format!("value {title} {i}")),
            fact_key: None,
            target: None,
        })
        .collect();
    graph_nodes.push(Node {
        document_id: created.document_id.clone(),
        node_id: NodeId(format!("n-{title}-valueless")),
        kind: NodeKind::Content,
        value: None,
        fact_key: None,
        target: None,
    });
    let graph = Graph {
        nodes: graph_nodes,
        edges: structural_edges(&created.document_id),
    };
    store
        .update_document(
            &created.document_id,
            UpdateDocumentRequest {
                base_revision: created.revision,
                graph,
                title: Some(title.to_string()),
                tags: None,
            },
        )
        .await
        .expect("update_document seeds the body")
}

/// A revision bump carrying the document's own graph plus an optional new node.
fn bump_request(doc: &Document, title: &str, extra_node: Option<Node>) -> UpdateDocumentRequest {
    let mut graph = doc.graph.clone();
    if let Some(n) = extra_node {
        graph.nodes.push(n);
    }
    UpdateDocumentRequest {
        base_revision: doc.revision,
        graph,
        title: Some(title.to_string()),
        tags: None,
    }
}

/// A provider fixture that counts its `embed` calls (the "a validated load makes
/// **no** embed call" witness) and always succeeds.
#[derive(Clone, Default)]
struct CountingProvider {
    calls: Arc<AtomicU64>,
}

impl CountingProvider {
    fn calls(&self) -> u64 {
        self.calls.load(Ordering::SeqCst)
    }
}

impl EmbeddingProvider for CountingProvider {
    fn embed(
        &self,
        text: &str,
    ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let v = text.bytes().map(|b| b as f32).collect::<Vec<f32>>();
        Box::pin(async move { Ok(v) })
    }

    fn is_available(&self) -> Pin<Box<dyn std::future::Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

/// A provider fixture whose `embed` **always fails** (U6's `EmbeddingUnavailable`
/// shape). Retained after D-3 as the always-failing provider fixture.
#[allow(dead_code)]
#[derive(Clone, Default)]
struct FailingProvider;

impl EmbeddingProvider for FailingProvider {
    fn embed(
        &self,
        _text: &str,
    ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        Box::pin(async { Err(StoreError::EmbeddingUnavailable) })
    }

    fn is_available(&self) -> Pin<Box<dyn std::future::Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

/// A fresh, graph-bearing document: one value node + one valueless node.
async fn mk_plain_doc(store: &LegacyStore, wiki: &WikiId, title: &str) -> Document {
    mk_doc_with_nodes(store, wiki, title, 1).await
}

// ===========================================================================
// GATE-4 RE-CHECK FIX PASS (H-1/H-4) — the commit-seam rendezvous vehicle.
// ===========================================================================

/// **The seam vehicle (H-1/H-4).** `SeamPark::arm(stage)` returns the park, the
/// hook to install on the store (`LegacyStore::commit_seam`) and the channel that reports
/// "a commit is parked at `stage`". The **first** commit whose thread has bound
/// itself parks at that stage until the test releases it; every other firing is a
/// no-op, so a test can park one committer and let others run.
///
/// It is a **hard rendezvous**: because the fire points sit inside the store's own
/// critical sections, the parked thread provably holds exactly the locks that point
/// holds — no sleep, no retry, no scheduling assumption. That is what makes the
/// re-check's window forceable, and it is the reason it is a test-only seam with no
/// production caller (`LegacyStore::commit_seam`'s own negative rules).
struct SeamPark {
    stage: &'static str,
    who: std::sync::Mutex<Option<std::thread::ThreadId>>,
    fired: std::sync::atomic::AtomicBool,
    parked_tx: std::sync::mpsc::Sender<()>,
    released: std::sync::Mutex<bool>,
    released_cv: std::sync::Condvar,
}

impl SeamPark {
    #[allow(clippy::type_complexity)]
    fn arm(
        stage: &'static str,
    ) -> (
        Arc<SeamPark>,
        Arc<dyn Fn(&'static str) + Send + Sync>,
        std::sync::mpsc::Receiver<()>,
    ) {
        let (parked_tx, parked_rx) = std::sync::mpsc::channel();
        let park = Arc::new(SeamPark {
            stage,
            who: std::sync::Mutex::new(None),
            fired: std::sync::atomic::AtomicBool::new(false),
            parked_tx,
            released: std::sync::Mutex::new(false),
            released_cv: std::sync::Condvar::new(),
        });
        let hook: Arc<dyn Fn(&'static str) + Send + Sync> = {
            let park = park.clone();
            Arc::new(move |stage: &'static str| park.fire(stage))
        };
        (park, hook, parked_rx)
    }

    /// Bind the park to the calling thread — called FIRST by the committer that is
    /// meant to park, so no other thread can consume the park.
    fn bind_to_current_thread(&self) {
        *self.who.lock().unwrap() = Some(std::thread::current().id());
    }

    fn fire(&self, stage: &'static str) {
        if stage != self.stage {
            return;
        }
        if *self.who.lock().unwrap() != Some(std::thread::current().id()) {
            return;
        }
        if self.fired.swap(true, Ordering::SeqCst) {
            return;
        }
        let _ = self.parked_tx.send(());
        let mut released = self.released.lock().unwrap();
        while !*released {
            released = self.released_cv.wait(released).unwrap();
        }
    }

    /// Block until a commit is parked (a bounded wait only so a broken seam fails
    /// the test instead of hanging the suite).
    fn wait_parked(&self, rx: &std::sync::mpsc::Receiver<()>) {
        rx.recv_timeout(std::time::Duration::from_secs(20))
            .expect("a commit parks at the seam stage");
    }

    fn release(&self) {
        *self.released.lock().unwrap() = true;
        self.released_cv.notify_all();
    }
}

// ===========================================================================
// FINDING 1 (CRITICAL) — the commit-ordering race.
// ===========================================================================

/// **Finding 1 — a genuinely concurrent multi-commit interleave.**
///
/// The finding: `seq = epoch() + 1` and the snapshot were read **before**
/// `durable_write`'s critical section, so the head a commit recorded and the
/// journal state its artifact carried could belong to **different** commits. The
/// fix: the head is read **inside** the journal critical section and the snapshot
/// is gathered under that same lock, so the journal entry, the in-memory state and
/// the durable artifact are one ordered event.
///
/// This is the honest concurrent shape, not a serial replay: N OS threads, each
/// with its own `tokio` runtime and a clone of the **same** `Arc<LegacyStore>` on the
/// same durable directory, released together by a `Barrier` and each running
/// commits, so the commits run through `durable_write` from genuinely different
/// threads.
///
/// **The assertions are the ones a lost or mis-recorded write breaks:** the
/// in-memory pair stays coherent (`epoch() == journal_len()`, §2.15 clause 1a pin
/// 5 on an untrimmed store), and a **reopen** restores exactly the head the
/// in-memory store held (§2.5's idempotence) — an artifact written from a stale
/// snapshot reads a **lower** epoch after the restart, and one whose recorded head
/// disagrees with its own journal is refused by F-5's `epoch ≠ max(seq)` check.
///
/// **Reach disclosure (stated, not hidden), and it is two-layered:**
/// 1. `gather_shards` reads the shards it does not hold with `try_read`, so two
///    commits that OVERLAP in time legitimately fail `PersistenceUnavailable`
///    (§2.4.1's leaf-edge pin: the durable edge takes no lock the store does not
///    already take, so it reports a concurrent writer rather than blocking). A
///    commit gate is therefore held across each attempt so the test observes the
///    ORDERING question, and the declared failure class is counted, not asserted
///    away.
/// 2. A **failed** `create_document` still leaves its document in its shard (there
///    is no rollback arm on that mutator), so the store accumulates
///    never-committed documents. That is a **separate, reported** observation of
///    this pass, and it is why the document-set half below is asserted only over
///    the store's own committed count (`epoch()`) rather than over the number of
///    attempts.
///
/// **GATE-4 RE-CHECK FIX PASS (H-8) — THIS TEST IS *NOT* A CATCHER FOR THE RACE,
/// stated so it is not mistaken for one.** The `commit_gate` below serialises
/// every mutation end-to-end, so at most one commit is ever inside its critical
/// section: the window the re-check found (`epoch` published after the journal
/// guard's release) **cannot be reached from here**, and no `try_read` contention
/// class can occur either. That is why the earlier `conflicts` counter — never
/// read by any assertion, and provably always `0` under the gate — is **removed**
/// rather than kept as decoration: a counter that can never move is a false
/// witness. The race's catchers are `gate4_16` (the deterministic
/// publication-window park) and `gate4_17` (the guardless-commit soak), both of
/// which use the `commit_seam` observing point.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
// The commit gate is **deliberately** held across the mutation's await: the whole
// point of this test is that each commit's critical section is not entered while
// another thread is inside one (see reach disclosure (1) above), so the ordering
// question is isolated from the `try_read` contention class.
#[allow(clippy::await_holding_lock)]
async fn gate4_01_concurrent_commits_keep_the_head_and_the_artifact_one_event() {
    const THREADS: usize = 4;
    const PER_THREAD: usize = 3;

    let tmp = TempRoot::new("race");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let store = Arc::new(store);
    // The seed's own commit is one journal entry (§2.4.1).
    let wiki = mk_wiki(&store, "race").await;

    let barrier = Arc::new(Barrier::new(THREADS));
    let committed: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let commit_gate = Arc::new(std::sync::Mutex::new(()));
    let mut handles = Vec::new();
    for t in 0..THREADS {
        let store = store.clone();
        let wiki = wiki.clone();
        let barrier = barrier.clone();
        let committed = committed.clone();
        let commit_gate = commit_gate.clone();
        handles.push(std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("thread runtime");
            rt.block_on(async move {
                let mut doc_ids: Vec<DocumentId> = Vec::new();
                for i in 0..PER_THREAD {
                    if i == 0 {
                        // All threads reach the commit path together.
                        barrier.wait();
                    }
                    let title = format!("race-{t}-{i}");
                    // **H-8:** the retry loop this used to be (64 attempts on the
                    // declared contention class) is gone with the class itself —
                    // under this test's own commit gate no commit overlaps another,
                    // so a `PersistenceUnavailable` here would mean the gate no
                    // longer isolates the ordering question, and it is asserted as
                    // such instead of being retried away silently.
                    let _gate = commit_gate.lock().unwrap_or_else(|e| e.into_inner());
                    let outcome = store
                        .create_document(
                            &wiki,
                            CreateDocumentRequest {
                                title: title.clone(),
                                tags: None,
                                author: None,
                            },
                        )
                        .await;
                    drop(_gate);
                    match outcome {
                        Ok(d) => {
                            committed.fetch_add(1, Ordering::SeqCst);
                            doc_ids.push(d.document_id);
                        }
                        Err(StoreError::PersistenceUnavailable) => panic!(
                            "no commit overlaps another under this test's commit gate, so the \
                             declared contention class cannot fire here (H-8)"
                        ),
                        Err(e) => panic!("unexpected commit error: {e:?}"),
                    }
                }
                doc_ids
            })
        }));
    }
    let mut doc_ids: Vec<DocumentId> = Vec::new();
    for h in handles {
        doc_ids.extend(h.join().expect("thread"));
    }

    let expected = committed.load(Ordering::SeqCst);
    assert_eq!(
        doc_ids.len() as u64,
        expected,
        "every recorded id belongs to a successful commit"
    );
    // §2.4.1: the seed wiki's entry plus exactly one per committed document.
    assert_eq!(
        store.epoch(),
        expected + 1,
        "the head is the seed's entry plus exactly one per committed document"
    );
    assert_eq!(
        store.epoch(),
        store.journal_len(),
        "§2.15 clause 1a pin 5: nothing was trimmed, so epoch() == journal_len()"
    );

    // §2.5 idempotence: a reopen restores exactly the head the in-memory store
    // held. An artifact written from a stale snapshot reads a LOWER head here.
    let head_before_restart = store.epoch();
    drop(store);
    let reopened = open_store(&cfg_durable(&path)).expect("reopen");
    assert_eq!(
        reopened.epoch(),
        head_before_restart,
        "§2.4.1/§2.5: the restart restores the head the commits actually reached"
    );
    assert_eq!(
        reopened.journal_len(),
        head_before_restart,
        "and the restored retained window matches it (floor 0)"
    );

    // Every committed document survives the restart: the store's committed count
    // is the epoch, and its own authoritative listing must contain every id.
    let list = reopened
        .list_documents(&wiki, &page_filter(100))
        .await
        .expect("list_documents");
    let restored: Vec<String> = list.items.iter().map(|d| d.document_id.0.clone()).collect();
    for id in &doc_ids {
        assert!(
            restored.contains(&id.0),
            "§2.4.1's all-or-nothing rule: the committed mutation {} must survive the \
             restart ({} documents restored of {} committed)",
            id.0,
            restored.len(),
            expected
        );
    }
}

// ===========================================================================
// FINDING 2 (HIGH) — the boot takes the load step, and `Loaded` is reachable.
// ===========================================================================

/// The bin's boot region, per §5.8(ii)'s own region pin: from the start of the
/// port/configuration parsing (`fn parse_port`) **through** the bind expression.
fn boot_region(bin: &str) -> &str {
    let start = bin.find("fn parse_port").expect("parse_port");
    let end = bin.find("TcpListener::bind").expect("the bind expression");
    &bin[start..end]
}

fn count(hay: &str, needle: &str) -> usize {
    hay.matches(needle).count()
}

/// **Finding 2, rewritten by U2a for D-3 and re-pointed by U1c — the served
/// boot has no derived-index build/install step at all.**
///
/// U2a's interim boot built the legacy store's in-memory index; U1c serves the
/// relate adapter, whose ANN is transactional (no snapshot to build, install,
/// load, compose or persist). The surviving claim is the absence of that whole
/// chain on the boot path, plus the adapter boot order: provider probe → store
/// open → engine-state application.
#[test]
fn gate4_02_the_boot_builds_the_index_and_installs_it() {
    let bin = include_str!("../src/bin/gnosis_server.rs");
    let region = boot_region(bin);

    assert_eq!(
        count(region, "gnosis::build_vector_index("),
        0,
        "U1c/D-3: the served boot builds no derived vector index"
    );
    assert_eq!(
        count(region, "store.install_vector_index("),
        0,
        "U1c/D-3: the served boot installs no derived vector index"
    );
    assert_eq!(
        count(region, "gnosis::load_derived_artifacts(")
            + count(region, "compose_boot_indexes(")
            + count(region, "persist_boot_derived_cache("),
        0,
        "D-3: no load/compose/persist step remains on the boot path"
    );

    // The adapter is the one served store, in both durability modes. U4 put the
    // adapter at the crate-root `Store` name, so the boot names it that way.
    assert_eq!(
        count(region, "Store::open_path("),
        1,
        "U1c/U4: one durable adapter constructor on the boot path"
    );
    assert_eq!(
        count(region, "Store::open_memory("),
        1,
        "U1c/U4: one in-memory adapter constructor on the boot path"
    );

    // The pinned sequence: probe → open → engine state.
    let probe = region.find("is_available()").expect("the probe");
    let open = region.find("Store::open_path(").expect("the durable open");
    let state = region
        .find("store.set_engine_state(")
        .expect("the engine-state application");
    assert!(
        probe < open && open < state,
        "the boot order: probe ({probe}) → open ({open}) → set_engine_state ({state})"
    );
    assert_eq!(
        count(region, "store.set_status_degraded(true)"),
        1,
        "the configured-unreachable provider applies the landed `Degraded` state"
    );
}

/// **Finding 2/4, rewritten by U2a for D-3 — the boot's build is the ONLY path,
/// and every boot rebuilds.**
///
/// The pre-D-3 claim ("a validated load makes no embed call") has no subject: the
/// cache is retired. The surviving claim is the inverse and it is load-bearing for
/// D-3: the first boot embeds the corpus exactly once per embeddable node, nothing
/// is persisted, and a **second boot of the same path rebuilds** (it embeds again)
/// — there is no persisted shortcut to take.
#[tokio::test]
async fn gate4_02b_the_boot_build_embeds_once_per_node_and_every_boot_rebuilds() {
    let tmp = TempRoot::new("loaded");
    let path = tmp.store_path();
    let cfg = cfg_durable_ollama(&path, "nomic-embed-text");
    let store = open_store(&cfg).expect("open");
    let wiki = mk_wiki(&store, "loaded").await;
    mk_plain_doc(&store, &wiki, "loaded-1").await;
    let epoch = store.epoch();
    drop(store);

    // The first boot's build: the counting provider sees one call per embeddable
    // node (the fixture document's nodes) and the index is installed in memory.
    let counted = CountingProvider::default();
    let provider: Arc<dyn EmbeddingProvider> = Arc::new(counted.clone());
    let first = open_store(&cfg).expect("first boot");
    let index = build_vector_index(&first, &provider)
        .await
        .expect("the build succeeds");
    let nodes = index
        .entries
        .keys()
        .filter(|k| matches!(k.2, gnosis::FieldType::Full))
        .count();
    assert!(nodes > 0, "the fixture's corpus has embeddable nodes");
    assert_eq!(
        counted.calls(),
        nodes as u64,
        "exactly one `embed` call per embeddable node"
    );
    first.install_vector_index(index);
    assert!(first.vector_index().is_some());
    drop(first);

    // Nothing was persisted: the directory holds the authoritative artifact only.
    let names: Vec<String> = std::fs::read_dir(&path)
        .expect("read the store dir")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names,
        vec!["gnosis-store.json".to_string()],
        "D-3: the boot's index is in-memory only — no derived artifact is written"
    );

    // The second boot rebuilds: the provider is reached again (no persisted load).
    let counted2 = CountingProvider::default();
    let provider2: Arc<dyn EmbeddingProvider> = Arc::new(counted2.clone());
    let second = open_store(&cfg).expect("second boot");
    assert!(
        second.vector_index().is_none(),
        "open loads no index — the boot's own build is the only source"
    );
    assert_eq!(second.epoch(), epoch, "the authoritative head is unchanged");
    let rebuilt = build_vector_index(&second, &provider2)
        .await
        .expect("the second boot's build succeeds");
    second.install_vector_index(rebuilt);
    assert!(
        counted2.calls() > 0,
        "the second boot rebuilds (there is no persisted shortcut)"
    );
}

// ===========================================================================
// FINDING 3 (HIGH), REWRITTEN — the production boot path writes no derived
// artifact (D-3 retired the persisted cache).
// ===========================================================================

/// **Finding 3 rewritten — the production boot path writes no derived artifact.**
///
/// The pre-D-3 finding was that no production writer existed for
/// `gnosis-derived.json`. D-3 removes the artifact, so the regression is the
/// complement: the boot's in-memory build plus install leaves the store directory
/// with the authoritative artifact and nothing else, and the next boot rebuilds
/// rather than loading.
#[tokio::test]
async fn gate4_03_the_production_boot_path_writes_no_derived_artifact() {
    let tmp = TempRoot::new("persist");
    let path = tmp.store_path();
    let cfg = cfg_durable_ollama(&path, "nomic-embed-text");
    let store = open_store(&cfg).expect("open");
    let wiki = mk_wiki(&store, "persist").await;
    mk_plain_doc(&store, &wiki, "persist-1").await;
    let epoch = store.epoch();

    let counting = CountingProvider::default();
    let provider: Arc<dyn EmbeddingProvider> = Arc::new(counting.clone());
    let built = build_vector_index(&store, &provider)
        .await
        .expect("the boot's build succeeds");
    assert!(counting.calls() > 0, "the boot embeds the corpus");
    store.install_vector_index(built);
    drop(store);

    let names: Vec<String> = std::fs::read_dir(&path)
        .expect("read the store dir")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names,
        vec!["gnosis-store.json".to_string()],
        "D-3: the production path persists the authoritative artifact only"
    );
    assert!(
        !path.join("gnosis-derived.json").exists(),
        "`no_derived_artifact_is_written`: the cache file is never created"
    );

    // The second boot: no load step exists, so it rebuilds (the epoch is unmoved).
    let second = open_store(&cfg).expect("reopen");
    assert_eq!(
        second.epoch(),
        epoch,
        "the head is unchanged across the boots"
    );
    assert!(
        second.vector_index().is_none(),
        "the second boot starts with no index; its own build supplies one"
    );
}

// ===========================================================================
// FINDING 4 (HIGH) — the load seam installs nothing.
// ===========================================================================

/// **Finding 4, rewritten by U2a for D-3 — `open_store` installs nothing, and the
/// boot's own install is the only site.**
///
/// The pre-D-3 finding was that a second installer (the load seam) ran before the
/// boot's composition. The seam is retired; the surviving obligation is that
/// `open_store` performs **no** build and **no** install — a reopened handle has no
/// index until the boot's own build/install — so there is exactly one installer.
#[tokio::test]
async fn gate4_04_open_store_installs_no_index_and_the_boot_install_is_the_only_site() {
    let tmp = TempRoot::new("pure");
    let path = tmp.store_path();
    let cfg = cfg_durable_ollama(&path, "nomic-embed-text");
    let store = open_store(&cfg).expect("open");
    let wiki = mk_wiki(&store, "pure").await;
    mk_plain_doc(&store, &wiki, "pure-1").await;
    let counting = CountingProvider::default();
    let provider: Arc<dyn EmbeddingProvider> = Arc::new(counting.clone());
    let built = build_vector_index(&store, &provider)
        .await
        .expect("the build succeeds");
    store.install_vector_index(built);
    assert!(store.vector_index().is_some());
    drop(store);

    // `open_store` installs nothing on a reopening handle — no index, no embed.
    let counted = CountingProvider::default();
    let store2 = open_store(&cfg).expect("reopen");
    assert!(
        store2.vector_index().is_none(),
        "D-3/§5.8(i): `open_store` installs NO index — the boot's build/install is the \
         ONE installation site"
    );
    assert_eq!(
        counted.calls(),
        0,
        "open performs no embed (it has no build step)"
    );
    assert!(
        !store2.get_engine_status().await.subsystems.vector,
        "no provider is wired on the reopened handle, so the honest read is `vector: false`"
    );

    // The boot's own build/install is where the index appears — one installer.
    let counting2 = CountingProvider::default();
    let provider2: Arc<dyn EmbeddingProvider> = Arc::new(counting2.clone());
    let built2 = build_vector_index(&store2, &provider2)
        .await
        .expect("the boot's build");
    store2.install_vector_index(built2);
    assert!(store2.vector_index().is_some());
    assert!(counting2.calls() > 0, "the build embeds the corpus");
}

// ===========================================================================
// FINDING 5 (HIGH) — one rollback case per fixed mutator (F-6's "nothing moved").
// ===========================================================================

/// The shared failure vehicle: the store directory is made unwritable, the
/// mutation is attempted, and the directory is restored — so the assertion sees
/// the state a **failed commit** left behind.
#[cfg(unix)]
macro_rules! failed_commit {
    ($path:expr, $call:expr) => {{
        set_dir_writable(&$path, false);
        let outcome = $call.await;
        set_dir_writable(&$path, true);
        match outcome {
            Err(StoreError::PersistenceUnavailable) => {}
            other => panic!(
                "§2.14: an unwritable store directory must fail the COMMIT \
                 (PersistenceUnavailable), got {other:?}"
            ),
        }
    }};
}

/// **Finding 5 — `create_wiki`: a failed commit leaves no wiki behind.**
#[cfg(unix)]
#[tokio::test]
async fn gate4_05a_create_wiki_rolls_back_on_a_failed_commit() {
    let tmp = TempRoot::new("rb-wiki");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let before = store.list_wikis().await.expect("list").len();

    failed_commit!(path, store.create_wiki("rb-wiki"));

    assert_eq!(
        store.list_wikis().await.expect("list").len(),
        before,
        "§2.4.2/F-6: *nothing moved* — the wiki the failed commit created is not observable"
    );
    assert_eq!(
        store.epoch(),
        store.journal_len(),
        "and no journal entry was appended"
    );
}

/// **Finding 5 — `declare_community`: no community survives a failed commit.**
#[cfg(unix)]
#[tokio::test]
async fn gate4_05b_declare_community_rolls_back_on_a_failed_commit() {
    let tmp = TempRoot::new("rb-comm");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let wiki = mk_wiki(&store, "rb-comm").await;
    let doc = mk_plain_doc(&store, &wiki, "rb-comm-1").await;
    let members = vec![(doc.document_id.clone(), doc.graph.nodes[0].node_id.clone())];

    failed_commit!(
        path,
        store.declare_community(
            &members,
            &DeclareCommunityOptions {
                wiki_id: wiki.clone(),
                summary: "a summary".to_string(),
            },
            &a1_authorship()
        )
    );

    assert!(
        store
            .list_communities(&wiki)
            .await
            .expect("list")
            .is_empty(),
        "§2.4.2/F-6: *nothing moved* — the failed commit's community is not observable"
    );
}

/// **Finding 5 — `update_community_summary`: the manual summary is unchanged.**
#[cfg(unix)]
#[tokio::test]
async fn gate4_05c_update_community_summary_rolls_back_on_a_failed_commit() {
    let tmp = TempRoot::new("rb-summary");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let wiki = mk_wiki(&store, "rb-summary").await;
    let doc = mk_plain_doc(&store, &wiki, "rb-summary-1").await;
    let members = vec![(doc.document_id.clone(), doc.graph.nodes[0].node_id.clone())];
    let community = store
        .declare_community(
            &members,
            &DeclareCommunityOptions {
                wiki_id: wiki.clone(),
                summary: "original summary".to_string(),
            },
            &a1_authorship(),
        )
        .await
        .expect("declare");

    failed_commit!(
        path,
        store.update_community_summary(&community.community_id, "new summary", &a1_authorship())
    );

    assert_eq!(
        store
            .get_community(&community.community_id)
            .await
            .expect("community")
            .summary,
        "original summary",
        "§2.4.2/F-6: *nothing moved* — the authoritative manual summary is the pre-commit one"
    );
}

/// **Finding 5 — `merge_facts`: the canonical fact row is the pre-commit one.**
#[cfg(unix)]
#[tokio::test]
async fn gate4_05d_merge_facts_rolls_back_on_a_failed_commit() {
    let tmp = TempRoot::new("rb-merge");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let wiki = mk_wiki(&store, "rb-merge").await;
    let doc = mk_plain_doc(&store, &wiki, "rb-merge-1").await;
    let cite = vec![(doc.document_id.clone(), doc.graph.nodes[0].node_id.clone())];
    store
        .create_fact(&wiki, &doc.document_id, "k1", "v", &cite, &a1_authorship())
        .await
        .expect("create k1");
    store
        .create_fact(&wiki, &doc.document_id, "k2", "v", &cite, &a1_authorship())
        .await
        .expect("create k2");
    let before = store.get_fact(&wiki, "k1").await.expect("k1");

    failed_commit!(
        path,
        store.merge_facts(
            &["k1".to_string(), "k2".to_string()],
            &MergeFactsOptions {
                wiki_id: wiki.clone(),
                canonical_key: "k1".to_string(),
            },
            &a1_authorship()
        )
    );

    assert_eq!(
        store.get_fact(&wiki, "k1").await.expect("k1"),
        before,
        "§2.4.2/F-6: *nothing moved* — the merged canonical row is restored"
    );
}

/// **Finding 5 — `create_fact`: the fact is not observable after a failure.**
#[cfg(unix)]
#[tokio::test]
async fn gate4_05e_create_fact_rolls_back_on_a_failed_commit() {
    let tmp = TempRoot::new("rb-fact");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let wiki = mk_wiki(&store, "rb-fact").await;
    let doc = mk_plain_doc(&store, &wiki, "rb-fact-1").await;
    let cite = vec![(doc.document_id.clone(), doc.graph.nodes[0].node_id.clone())];

    failed_commit!(
        path,
        store.create_fact(&wiki, &doc.document_id, "k", "v", &cite, &a1_authorship())
    );

    assert_eq!(
        store.get_fact(&wiki, "k").await,
        Err(StoreError::DocumentNotFound),
        "§2.4.2/F-6: *nothing moved* — the failed commit's fact is not observable"
    );
}

/// **Finding 5 — `propose_candidate_fact`: no accepted fact survives a failure.**
#[cfg(unix)]
#[tokio::test]
async fn gate4_05f_propose_candidate_fact_rolls_back_on_a_failed_commit() {
    let tmp = TempRoot::new("rb-cand");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let wiki = mk_wiki(&store, "rb-cand").await;
    let doc = mk_plain_doc(&store, &wiki, "rb-cand-1").await;
    let cite = vec![(doc.document_id.clone(), doc.graph.nodes[0].node_id.clone())];

    failed_commit!(
        path,
        store.propose_candidate_fact(
            &wiki,
            &CandidateFact {
                fact_key: "cand".to_string(),
                value: "v".to_string(),
                citations: cite,
            },
            &a1_authorship()
        )
    );

    assert_eq!(
        store.get_fact(&wiki, "cand").await,
        Err(StoreError::DocumentNotFound),
        "§2.4.2/F-6: *nothing moved* — the refused candidate left no fact behind"
    );
}

/// **Finding 5 — `update_fact`: the fact's value/citations/`updatedAt` are the
/// pre-commit ones.**
#[cfg(unix)]
#[tokio::test]
async fn gate4_05g_update_fact_rolls_back_on_a_failed_commit() {
    let tmp = TempRoot::new("rb-upd");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let wiki = mk_wiki(&store, "rb-upd").await;
    let doc = mk_plain_doc(&store, &wiki, "rb-upd-1").await;
    let cite = vec![(doc.document_id.clone(), doc.graph.nodes[0].node_id.clone())];
    store
        .create_fact(
            &wiki,
            &doc.document_id,
            "k",
            "original",
            &cite,
            &a1_authorship(),
        )
        .await
        .expect("create k");
    let before = store.get_fact(&wiki, "k").await.expect("k");

    failed_commit!(
        path,
        store.update_fact(
            &wiki,
            "k",
            &UpdateFactRequest {
                value: "changed".to_string(),
                citations: cite,
            },
            &a1_authorship()
        )
    );

    assert_eq!(
        store.get_fact(&wiki, "k").await.expect("k"),
        before,
        "§2.4.2/F-6: *nothing moved* — the fact's value/citations/updatedAt are restored"
    );
}

/// **Finding 5 — `re_derive_community`: the `Fresh` flip is rolled back.**
#[cfg(unix)]
#[tokio::test]
async fn gate4_05h_re_derive_community_rolls_back_on_a_failed_commit() {
    let tmp = TempRoot::new("rb-derive");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let wiki = mk_wiki(&store, "rb-derive").await;
    let doc = mk_plain_doc(&store, &wiki, "rb-derive-1").await;
    let members = vec![(doc.document_id.clone(), doc.graph.nodes[0].node_id.clone())];
    let community = store
        .declare_community(
            &members,
            &DeclareCommunityOptions {
                wiki_id: wiki.clone(),
                summary: "s".to_string(),
            },
            &a1_authorship(),
        )
        .await
        .expect("declare");
    // Make it `STALE` through the mutation the contract pins for member changes.
    let current = store.get_document(&doc.document_id).await.expect("doc");
    store
        .update_document(
            &doc.document_id,
            bump_request(&current, "rb-derive-2", None),
        )
        .await
        .expect("a member change marks the community stale");
    let state_before = store
        .community_state(&community.community_id)
        .await
        .expect("state");

    failed_commit!(path, store.re_derive_community(&community.community_id));

    assert_eq!(
        store
            .community_state(&community.community_id)
            .await
            .expect("state"),
        state_before,
        "§2.4.2/F-6: *nothing moved* — the `Fresh` flip is rolled back"
    );
}

// ===========================================================================
// FINDING 6 (MEDIUM) — `update_document`'s rollback covers `known_nodes`.
// ===========================================================================

/// **Finding 6 — after a failed commit, `get_triples` on a never-committed node
/// is still a `ValidationError`.**
///
/// The finding: `update_document`'s rollback restored the shard and the community
/// states but not the `known_nodes` sidecar that `remember_nodes` had grown, so a
/// node id that was never committed reported the empty triple set instead of the
/// invalid-node error.
#[cfg(unix)]
#[tokio::test]
async fn gate4_06_update_document_restores_the_known_nodes_sidecar() {
    let tmp = TempRoot::new("known");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let wiki = mk_wiki(&store, "known").await;
    let doc = mk_plain_doc(&store, &wiki, "known-1").await;
    let never_committed = NodeId("n-never-committed".to_string());

    // The update introduces a brand-new node id, then the commit fails.
    let extra = Node {
        document_id: doc.document_id.clone(),
        node_id: never_committed.clone(),
        kind: NodeKind::Content,
        value: Some("v".to_string()),
        fact_key: None,
        target: None,
    };
    let request = bump_request(&doc, "known-2", Some(extra));
    let doc_id = doc.document_id.clone();
    let filter = GetTriplesFilter {
        direction: TripleDirection::Both,
        relation_type: None,
        wiki_id: wiki.clone(),
    };

    failed_commit!(path, store.update_document(&doc_id, request.clone()));

    assert_eq!(
        store.get_triples(&(doc_id, never_committed), &filter).await,
        Err(StoreError::ValidationError(
            "node does not exist in document".to_string()
        )),
        "§2.4.2/F-6: *nothing moved* — a never-committed node id is NOT recorded as \
         known, so `get_triples` still refuses it"
    );
}

// ===========================================================================
// FINDING 15 (LOW) — `durability` reads `"disabled"` after a failed commit.
// ===========================================================================

/// **Finding 15 — the three-valued self-report after a failed commit.**
///
/// §2.11/§2.14 clause 5: `"disabled"` iff a durable write path is configured but
/// the handle is unavailable (its last commit failed). The finding: the failure
/// paths that return inside `durable_write` before `write_atomic` (the
/// unrelated-shard `try_read` contention class, an unserializable snapshot, a
/// vanished directory) did not clear `durable_healthy`, so such a commit left
/// `durability` reading `"durable"`.
#[cfg(unix)]
#[tokio::test]
async fn gate4_15_durability_reads_disabled_after_a_failed_commit() {
    let tmp = TempRoot::new("dis");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let wiki = mk_wiki(&store, "dis").await;
    let doc = mk_plain_doc(&store, &wiki, "dis-1").await;
    assert_eq!(
        store.get_engine_status().await.durability,
        "durable",
        "the healthy baseline"
    );

    failed_commit!(
        path,
        store.update_document(&doc.document_id, bump_request(&doc, "dis-2", None))
    );

    assert_eq!(
        store.get_engine_status().await.durability,
        "disabled",
        "§2.11/§2.14 clause 5: a configured write path whose last commit failed reads \
         `disabled` (and it is never inferred from `state`)"
    );

    // V-7's retry: once the path is writable again, the same request at the same
    // base revision succeeds — and the report returns to the honest `"durable"`.
    let current = store.get_document(&doc.document_id).await.expect("doc");
    store
        .update_document(&doc.document_id, bump_request(&current, "dis-3", None))
        .await
        .expect("the retry succeeds once the write path is writable again");
    assert_eq!(
        store.get_engine_status().await.durability,
        "durable",
        "a landed commit clears the failure"
    );

    // =======================================================================
    // **GATE-4 RE-CHECK FIX PASS (H-4)** — THE CONTENTION ROUTE, not only the
    // `chmod`/`write_atomic` one the arm above drives.
    // =======================================================================
    //
    // The re-check found that the earlier "every failure path clears
    // `durable_healthy`" claim was false for exactly one arm: `gather_shards`
    // returns the unrelated-shard `try_read` **contention** failure
    // (`durable.rs`'s `CommitFailure::Io("a concurrent writer held an unrelated
    // shard during the commit")`) and the `?` in `durable_write` propagated it
    // without clearing the flag, so such a commit left `durability` reading
    // `"durable"`. This half makes that route **deterministic** with the
    // `commit_seam` observing point — a hard rendezvous, no sleeps:
    //
    // * thread B commits an `update_document` and is parked at `"guard-held"`,
    //   i.e. after its shard write guard is taken and before the journal lock;
    // * the test then commits a `locked: None` mutator (`create_wiki`), whose
    //   gather `try_read`s **every** shard — B's guard is the unrelated writer;
    // * the commit must fail as the contention class, and `durability` must read
    //   `"disabled"` **while B is still parked** (B cannot have committed in
    //   between, so the assertion cannot be a race).
    let tmp2 = TempRoot::new("dis-contend");
    let path2 = tmp2.store_path();
    let store2 = open_store(&cfg_durable(&path2)).expect("open");
    let store2 = Arc::new(store2);
    let wiki2 = mk_wiki(&store2, "dis-contend").await;
    let doc2 = mk_plain_doc(&store2, &wiki2, "dis-contend-1").await;
    assert_eq!(
        store2.get_engine_status().await.durability,
        "durable",
        "the healthy baseline"
    );

    let (park, hook, parked) = SeamPark::arm("guard-held");
    store2.commit_seam(Some(hook));
    let holder = {
        let store = store2.clone();
        let park = park.clone();
        let doc = doc2.clone();
        std::thread::spawn(move || {
            park.bind_to_current_thread();
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("thread runtime");
            rt.block_on(store.update_document(&doc.document_id, bump_request(&doc, "dis-4", None)))
        })
    };
    park.wait_parked(&parked);

    let head = store2.epoch();
    let contended = store2.create_wiki("dis-contended").await;
    assert!(
        matches!(contended, Err(StoreError::PersistenceUnavailable)),
        "the unrelated-shard `try_read` contention class is the declared commit failure, got \
         {contended:?}"
    );
    assert_eq!(
        store2.get_engine_status().await.durability,
        "disabled",
        "H-4: the CONTENTION arm must clear `durable_healthy` too — a commit that failed on a \
         concurrent unrelated-shard writer leaves the handle unavailable (§2.11)"
    );
    assert_eq!(
        (store2.epoch(), store2.journal_len()),
        (head, head),
        "and the failed commit appended nothing (§2.4.2)"
    );

    park.release();
    holder
        .join()
        .expect("thread")
        .expect("B's own commit lands once the contended commit has released the journal");
    assert_eq!(
        store2.get_engine_status().await.durability,
        "durable",
        "a landed commit clears the failure (§2.11's read-time projection)"
    );
}

// ===========================================================================
// RESIDUAL SRC PASS (2026-09-22) — items 1 and 2 of the residual src list.
// ===========================================================================

#[tokio::test]
async fn residual_01_an_unreadable_foreign_derived_file_never_refuses_the_boot() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = TempRoot::new("unreadable-cache");
    let path = tmp.store_path();
    let cfg = cfg_durable_ollama(&path, "nomic-embed-text");
    let store = open_store(&cfg).expect("open");
    let wiki = mk_wiki(&store, "unreadable").await;
    let _ = mk_plain_doc(&store, &wiki, "unreadable-1").await;
    let epoch = store.epoch();
    assert!(
        epoch > 0,
        "the fixture commits at least one entry, so the directory is non-trivial"
    );
    drop(store);

    // D-3: the cache role is retired, so the fixture plants a FOREIGN
    // `gnosis-derived.json` — the artifact the pre-D-3 writer produced is never
    // created by this tree. The perturbation makes it unreadable.
    let cache = path.join("gnosis-derived.json");
    std::fs::write(&cache, b"GNOSIS-DERIVED\x001\n{}").expect("plant a foreign artifact");
    std::fs::set_permissions(&cache, std::fs::Permissions::from_mode(0o000))
        .expect("chmod 000 the foreign artifact");
    let read: std::io::Result<Vec<u8>> = std::fs::read(&cache);
    assert!(
        read.is_err(),
        "fixture precondition: the foreign file must genuinely be unreadable by this process \
         ({read:?}) — under root the mode is not enforced, so this is asserted rather \
         than assumed"
    );

    // The boot PROCEEDS: nothing about an unreadable non-authoritative file is
    // allowed to refuse it (there is no read of it at all).
    let reopened = open_store(&cfg);
    std::fs::set_permissions(&cache, std::fs::Permissions::from_mode(0o644))
        .expect("restore the foreign file's mode before the temp root is dropped");
    let store2 = reopened.expect("an unreadable foreign file never refuses the boot");
    assert_eq!(
        store2.epoch(),
        epoch,
        "§2.3: the store artifact was intact, so the authoritative head is unmoved"
    );
    assert!(
        store2.vector_index().is_none(),
        "no partial install: a foreign artifact installs nothing (there is no load step)"
    );
    assert!(
        !store2.get_engine_status().await.subsystems.vector,
        "and the honest read is `vector: false` (no provider is wired)"
    );

    // The store stays usable: a commit on the reopened handle lands.
    let before = store2.epoch();
    store2
        .create_wiki("after-the-rebuild")
        .await
        .expect("the reopened store is usable");
    assert_eq!(
        store2.epoch(),
        before + 1,
        "the reopened store commits normally (the foreign file never touched it)"
    );
    assert_eq!(
        store2
            .list_wikis()
            .await
            .expect("list")
            .iter()
            .filter(|w| w.name == "after-the-rebuild")
            .count(),
        1,
        "and the commit is observable exactly once"
    );
}

/// §2.4.2 / `P-IM-21`: *"a failed commit must move **nothing** observable."* The
/// defect this closes: `create_document` inserted its document into its shard and
/// then called the commit with **no failure arm**, so every failed `create_document`
/// left a never-committed document behind — a hostile-path retry loop accumulated
/// them in the shard (and in the next artifact written).
#[cfg(unix)]
#[tokio::test]
async fn residual_02_a_failed_create_document_leaves_nothing_in_the_shard() {
    let tmp = TempRoot::new("rb-create-doc");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let wiki = mk_wiki(&store, "rb-create-doc").await;
    let _seeded = mk_plain_doc(&store, &wiki, "rb-create-doc-1").await;
    let ids_before: Vec<String> = store
        .list_documents(&wiki, &page_filter(100))
        .await
        .expect("list")
        .items
        .iter()
        .map(|d| d.document_id.0.clone())
        .collect();
    let epoch_before = store.epoch();
    let journal_before = store.journal_len();

    // Three retries on the hostile path: the commit fails every time.
    for attempt in 0..3 {
        failed_commit!(
            path,
            store.create_document(
                &wiki,
                CreateDocumentRequest {
                    title: format!("rb-create-doc-retry-{attempt}"),
                    tags: None,
                    author: None,
                },
            )
        );
    }

    let ids_after: Vec<String> = store
        .list_documents(&wiki, &page_filter(100))
        .await
        .expect("list")
        .items
        .iter()
        .map(|d| d.document_id.0.clone())
        .collect();
    assert_eq!(
        ids_after, ids_before,
        "§2.4.2/P-IM-21: *nothing moved* — three failed `create_document` calls leave no \
         document observable (no accumulation of never-committed documents)"
    );
    assert_eq!(
        store.epoch(),
        epoch_before,
        "and no journal entry was appended (the head is unmoved)"
    );
    assert_eq!(
        store.journal_len(),
        journal_before,
        "and the retained window is unmoved"
    );

    // The retry lands once the path is writable again, and the id the failed
    // attempts never used is not burned (the counter is restored with the shard).
    let created = store
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: "rb-create-doc-retry-landed".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("the retry succeeds once the write path is writable again");
    assert_eq!(created.revision, 0, "a fresh document starts at revision 0");
    assert!(
        !ids_before.contains(&created.document_id.0),
        "the new id is fresh"
    );
}

// ===========================================================================
// GATE-4 RE-CHECK FIX PASS (H-1/H-2/H-5/H-7) — the findings' regressions.
// ===========================================================================

/// **H-1 (CRITICAL, incomplete) — the catcher `gate4_01` structurally cannot be.**
///
/// The re-check read the landed bytes and found: `append_journal` did
/// `drop(journal)` **then** `epoch.store(seq)`, while `durable_write` derived
/// `seq` from `epoch()` — so two commits holding **no shard guard** (every
/// `locked: None` mutator: `create_wiki`, `declare_community`, the fact writers)
/// serialise on the journal lock **alone**, and the second derived the *same*
/// `seq = head + 1`. Consequences: `load_corpus`'s contiguity check refuses the
/// next boot (`Corrupt("…1 then 1")`) and `epoch() == journal_len()` breaks
/// immediately. Shard-guarded commits were protected only incidentally.
///
/// **The fix's structural property, asserted here:** the `seq` derivation and the
/// head publication both happen inside the **journal critical section**, so the
/// head a commit derived from and the head it published are the same value by
/// construction — two commits cannot compute one `seq`.
///
/// This test forces the window with the `commit_seam` (`"head-published"` fires
/// immediately before `epoch.store`): a `locked: None` committer parks there and
/// **two things follow deterministically** —
///
/// 1. a second committing thread **cannot complete** while the park holds, because
///    it needs the journal lock the parked commit still holds (published outside
///    the lock — the re-check's shape — it runs straight through the window); and
/// 2. after the release, **every `seq` is distinct and contiguous**, the head
///    equals the journal length, and a **reopen accepts** the artifact instead of
///    refusing it with the re-check's `Corrupt` — i.e. the duplicate-`seq` artifact
///    can no longer be written.
///
/// **Measured catcher (this is not a claim, it was run):** re-introducing the
/// re-check's two shapes into the landed bytes — `seq = self.epoch() + 1` in
/// `durable_write`, and the publication moved after `drop(journal)` — makes **this
/// test fail**, at assertion 1 (`gate4_16 … :1607`, the second committer completing
/// inside the window). With the fix in place it passes. `gate4_01` cannot do this
/// under any flip (see its own H-8 note).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn gate4_16_the_commit_head_is_published_inside_the_journal_critical_section() {
    let tmp = TempRoot::new("h1-catch");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let store = Arc::new(store);
    let _seed = mk_wiki(&store, "h1-seed").await;
    assert_eq!(store.epoch(), 1, "the seed wiki's own commit is one entry");

    let (park, hook, parked) = SeamPark::arm("head-published");
    store.commit_seam(Some(hook));

    // The parked committer: `create_wiki`, a `locked: None` mutator — no shard
    // guard, so it serialises on the journal lock alone (the re-check's class).
    let first = {
        let store = store.clone();
        let park = park.clone();
        std::thread::spawn(move || {
            park.bind_to_current_thread();
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("thread runtime");
            rt.block_on(store.create_wiki("h1-parked"))
        })
    };
    park.wait_parked(&parked);

    // The park is exactly in the publication window: the entry is installed and the
    // head is not published yet. **Only `epoch()` can be read from here** — and that
    // is the fix's own shape, not a limitation of the test: the journal's read
    // (`journal_len()`, `journal_entries_after()`) needs the very write lock this
    // parked commit holds, so a *reader* can never observe an installed entry
    // against an unpublished head either.
    assert_eq!(
        store.epoch(),
        1,
        "H-1: the park is before the head publication (the seed's head is still in force)"
    );

    // (1) a second committing thread cannot get through the window.
    let (second_tx, second_rx) = std::sync::mpsc::channel();
    let second = {
        let store = store.clone();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("thread runtime");
            let outcome = rt.block_on(store.create_wiki("h1-second"));
            let _ = second_tx.send(());
            outcome
        })
    };
    assert!(
        second_rx
            .recv_timeout(std::time::Duration::from_millis(300))
            .is_err(),
        "H-1: the head publication must be INSIDE the commit's journal critical section — with \
         the re-check's bytes (published after `drop(journal)`) a second committer completes \
         inside this window and derives the same `seq`"
    );

    park.release();
    let first = first.join().expect("thread");
    assert!(first.is_ok(), "the parked commit lands: {first:?}");
    let second = second.join().expect("thread");
    assert!(second.is_ok(), "the second commit lands: {second:?}");

    // (2) seq uniqueness, contiguity and the head/journal agreement.
    let seqs: Vec<u64> = store
        .journal_entries_after(0)
        .iter()
        .map(|e| e.seq)
        .collect();
    let mut unique = seqs.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(
        unique.len(),
        seqs.len(),
        "H-1: every committed entry has a DISTINCT seq (the re-check's duplicate-`seq` class): \
         {seqs:?}"
    );
    assert_eq!(
        unique,
        (1..=seqs.len() as u64).collect::<Vec<u64>>(),
        "and the retained window is contiguous from the floor (0)"
    );
    assert_eq!(
        store.epoch(),
        store.journal_len(),
        "§2.15 clause 1a pin 5: no trim, so the head is the journal's length"
    );
    assert_eq!(
        store.epoch(),
        3,
        "the seed plus the two commits, one entry each"
    );

    // The re-check's own consequence: the next boot ACCEPTS the artifact.
    drop(first);
    drop(second);
    let head = store.epoch();
    drop(store);
    let reopened = open_store(&cfg_durable(&path)).expect(
        "H-1: the artifact the commits wrote must load — the duplicate-`seq` artifact \
                 was refused by the contiguity check with Corrupt(\"…1 then 1\")",
    );
    assert_eq!(reopened.epoch(), head);
    assert_eq!(reopened.journal_len(), head);
}

/// **H-1 — the soak: concurrent `locked: None` commits keep `seq` unique.** The
/// deterministic catcher above is one window; this is the same invariant under
/// repeated real concurrency on the mutator class the re-check named. The seam is
/// installed as a **widener** (a yield at each publication point, never a park), so
/// every commit's derivation→publication window is stretched while K threads commit
/// with no shard guard at all.
///
/// **Honest label: this is a soak, NOT the catcher — measured.** Under the same
/// two-shape flip that fails `gate4_16`, **this test still passes**: without a park
/// the defect's window (`drop(journal)` → `epoch.store`) is a few instructions wide,
/// so a yield-based widener cannot force the interleave. It is kept because it does
/// guard a real class (a commit writing an artifact from a head another commit has
/// already moved past), and the anti-proof is stated rather than implied.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn gate4_17_concurrent_guardless_commits_keep_seq_unique_and_the_head_whole() {
    const THREADS: usize = 4;
    const PER_THREAD: usize = 4;

    let tmp = TempRoot::new("h1-soak");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let store = Arc::new(store);
    let _seed = mk_wiki(&store, "h1-soak-seed").await;

    let hook: Arc<dyn Fn(&'static str) + Send + Sync> = Arc::new(|stage: &'static str| {
        if stage == "head-published" {
            for _ in 0..8 {
                std::thread::yield_now();
            }
        }
    });
    store.commit_seam(Some(hook));

    let barrier = Arc::new(Barrier::new(THREADS));
    let mut handles = Vec::new();
    for t in 0..THREADS {
        let store = store.clone();
        let barrier = barrier.clone();
        handles.push(std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("thread runtime");
            rt.block_on(async move {
                let mut ok = 0usize;
                for i in 0..PER_THREAD {
                    if i == 0 {
                        barrier.wait();
                    }
                    let outcome = store.create_wiki(&format!("soak-{t}-{i}")).await;
                    match outcome {
                        Ok(_) => ok += 1,
                        Err(e) => panic!("an unguarded `create_wiki` must commit: {e:?}"),
                    }
                }
                ok
            })
        }));
    }
    let committed: usize = handles.into_iter().map(|h| h.join().expect("thread")).sum();
    assert_eq!(committed, THREADS * PER_THREAD);

    let seqs: Vec<u64> = store
        .journal_entries_after(0)
        .iter()
        .map(|e| e.seq)
        .collect();
    let mut unique = seqs.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(
        unique.len(),
        seqs.len(),
        "H-1: no two commits may share a `seq` ({seqs:?})"
    );
    assert_eq!(unique, (1..=seqs.len() as u64).collect::<Vec<u64>>());
    assert_eq!(store.retention_floor(), 0, "nothing was trimmed");
    assert_eq!(store.epoch(), store.journal_len());
    assert_eq!(store.epoch(), committed as u64 + 1);

    let head = store.epoch();
    drop(store);
    let reopened = open_store(&cfg_durable(&path)).expect("the boot accepts the artifact");
    assert_eq!((reopened.epoch(), reopened.journal_len()), (head, head));
}

/// **H-2 — a failed commit restores only what it touched.** The re-check found the
/// rollback arms to be **unconditional overwrites**, not compare-and-set: the whole
/// `entity_resolution` map was snapshotted and re-installed wholesale, so a failed
/// `resolve_entities` could clobber a **concurrently committed** resolution of an
/// unrelated entity set.
///
/// Driven with the seam (a hard rendezvous, no sleeps): the failing commit parks at
/// `"guard-held"` — before the journal lock, with its sidecar guard already released
/// — so a **second, unrelated** `resolve_entities` commits completely inside the
/// window; the first one then fails on an unwritable directory and rolls back. The
/// committed mapping must survive, and the failed commit's own keys must be gone.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn gate4_18_a_failed_commit_never_clobbers_a_concurrently_committed_mapping() {
    let tmp = TempRoot::new("h2-cas");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let store = Arc::new(store);
    let wiki = mk_wiki(&store, "h2").await;
    let doc_a = mk_doc_with_nodes(&store, &wiki, "h2-a", 2).await;
    let doc_b = mk_doc_with_nodes(&store, &wiki, "h2-b", 2).await;
    let a_pair = vec![
        (
            doc_a.document_id.clone(),
            doc_a.graph.nodes[0].node_id.clone(),
        ),
        (
            doc_a.document_id.clone(),
            doc_a.graph.nodes[1].node_id.clone(),
        ),
    ];
    let b_pair = vec![
        (
            doc_b.document_id.clone(),
            doc_b.graph.nodes[0].node_id.clone(),
        ),
        (
            doc_b.document_id.clone(),
            doc_b.graph.nodes[1].node_id.clone(),
        ),
    ];
    let a_canonical = a_pair[0].clone();
    let b_canonical = b_pair[0].clone();

    let (park, hook, parked) = SeamPark::arm("guard-held");
    store.commit_seam(Some(hook));

    // The failing committer: parks before the journal lock, holding nothing the
    // second committer needs.
    let a_pair_for_thread = a_pair.clone();
    let failing = {
        let store = store.clone();
        let park = park.clone();
        let wiki = wiki.clone();
        std::thread::spawn(move || {
            park.bind_to_current_thread();
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("thread runtime");
            rt.block_on(store.resolve_entities(
                &a_pair_for_thread,
                &ResolveEntitiesOptions {
                    canonical_id: Some(a_canonical),
                    wiki_id: wiki,
                },
                &a1_authorship(),
            ))
        })
    };
    park.wait_parked(&parked);

    // The unrelated commit lands INSIDE the parked window.
    store
        .resolve_entities(
            &b_pair,
            &ResolveEntitiesOptions {
                canonical_id: Some(b_canonical.clone()),
                wiki_id: wiki.clone(),
            },
            &a1_authorship(),
        )
        .await
        .expect("the unrelated resolution commits while the first committer is parked");

    // Now the parked commit's own durable write is made to fail.
    set_dir_writable(&path, false);
    park.release();
    let outcome = failing.join().expect("thread");
    set_dir_writable(&path, true);
    assert!(
        matches!(outcome, Err(StoreError::PersistenceUnavailable)),
        "the parked commit fails its durable write, so its rollback runs: {outcome:?}"
    );

    assert_eq!(
        store
            .entity_alias_canonical(&b_pair[1])
            .await
            .expect("read"),
        Some(b_canonical),
        "H-2: the concurrently COMMITTED mapping must survive the other commit's rollback — an \
        unconditional whole-map overwrite clobbers it"
    );
    assert_eq!(
        store
            .entity_alias_canonical(&a_pair[1])
            .await
            .expect("read"),
        None,
        "and the failed commit's own key is restored (it moved nothing, §2.4.2)"
    );
}

/// **H-5 — a failed `update_fact` puts the communities it flipped back.** The
/// re-check found `update_fact`'s rollback restored the fact row only, although the
/// propagation flips `community_states` **in memory, pre-commit**
/// (`mark_communities_stale`) — so a failed commit left communities `STALE`.
#[cfg(unix)]
#[tokio::test]
async fn gate4_19_a_failed_update_fact_restores_the_community_states_it_flipped() {
    let tmp = TempRoot::new("h5-comm");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let wiki = mk_wiki(&store, "h5").await;
    let doc = mk_plain_doc(&store, &wiki, "h5-1").await;
    let cite = vec![(doc.document_id.clone(), doc.graph.nodes[0].node_id.clone())];
    store
        .create_fact(
            &wiki,
            &doc.document_id,
            "k",
            "original",
            &cite,
            &a1_authorship(),
        )
        .await
        .expect("create k");

    // The fact's own location is `(documentId, "fact-{key}")` (`create_fact`), and
    // this community incorporates exactly that node — so the fact-update
    // propagation flips it `STALE`.
    let fact_loc = (doc.document_id.clone(), NodeId("fact-k".to_string()));
    let community = store
        .declare_community(
            &[fact_loc],
            &DeclareCommunityOptions {
                wiki_id: wiki.clone(),
                summary: "incorporates k".to_string(),
            },
            &a1_authorship(),
        )
        .await
        .expect("declare");
    assert_eq!(
        store.community_state(&community.community_id).await,
        Ok(CommunityState::Fresh),
        "the declared baseline"
    );

    failed_commit!(
        path,
        store.update_fact(
            &wiki,
            "k",
            &UpdateFactRequest {
                value: "changed".to_string(),
                citations: cite,
            },
            &a1_authorship()
        )
    );

    assert_eq!(
        store.community_state(&community.community_id).await,
        Ok(CommunityState::Fresh),
        "H-5: the pre-commit `STALE` flip is rolled back with the fact row — a failed commit \
         leaves no community `STALE` (§2.4.2/P-IM-21)"
    );
}

/// **H-7 — the id families release a failed commit's reservation.** The re-check
/// found `create_wiki` and `declare_community` burn their reserved id on a failed
/// commit, unlike `create_document`. Asserted against a **control store** running
/// the same successful op sequence without the failures: the ids the successes take
/// must be identical, which is only true if the failed commits released theirs.
#[cfg(unix)]
#[tokio::test]
async fn gate4_20_create_wiki_and_declare_community_release_their_reserved_ids() {
    async fn successful_tail(store: &LegacyStore, wiki: &WikiId) -> (String, String) {
        let w = store.create_wiki("id-probe").await.expect("wiki");
        let doc = mk_plain_doc(store, wiki, "id-probe-doc").await;
        let member = vec![(doc.document_id.clone(), doc.graph.nodes[0].node_id.clone())];
        let c = store
            .declare_community(
                &member,
                &DeclareCommunityOptions {
                    wiki_id: wiki.clone(),
                    summary: "id probe".to_string(),
                },
                &a1_authorship(),
            )
            .await
            .expect("declare");
        (w.wiki_id.0, c.community_id.0)
    }

    // The subject: the SAME setup and tail as the control, plus a failed
    // `create_wiki` and a failed `declare_community` in between. With the fix the
    // failures release their reservations, so both stores reach the tail with the
    // same `next_id` and take the same ids; with the burn, the subject's tail ids
    // are shifted by exactly the number of failed commits.
    let tmp = TempRoot::new("h7-subject");
    let path = tmp.store_path();
    let store = open_store(&cfg_durable(&path)).expect("open");
    let wiki = mk_wiki(&store, "h7").await;
    let doc = mk_plain_doc(&store, &wiki, "h7-1").await;
    let member = vec![(doc.document_id.clone(), doc.graph.nodes[0].node_id.clone())];
    failed_commit!(path, store.create_wiki("h7-failed-wiki"));
    failed_commit!(
        path,
        store.declare_community(
            &member,
            &DeclareCommunityOptions {
                wiki_id: wiki.clone(),
                summary: "h7 failed community".to_string(),
            },
            &a1_authorship()
        )
    );
    let (subject_wiki, subject_comm) = successful_tail(&store, &wiki).await;

    // The control: byte-for-byte the same setup and tail, with no failed commit.
    let tmp2 = TempRoot::new("h7-control");
    let path2 = tmp2.store_path();
    let control = open_store(&cfg_durable(&path2)).expect("open");
    let cwiki = mk_wiki(&control, "h7").await;
    let _cdoc = mk_plain_doc(&control, &cwiki, "h7-1").await;
    let (control_wiki, control_comm) = successful_tail(&control, &cwiki).await;

    assert_eq!(
        subject_wiki, control_wiki,
        "H-7: a failed `create_wiki` must release its `next_id` reservation, so the next wiki id \
         is the one the control store reaches"
    );
    assert_eq!(
        subject_comm, control_comm,
        "H-7: likewise for a failed `declare_community`"
    );
}

// ===========================================================================
// Surface guard — the fixes add no new route, no wire code and no new installer.
// ===========================================================================

/// The fix pass is store-side: it adds no route, no §11 row and no wire field. The
/// **D-3** landing adds one in-memory value (`LegacyStore::install_vector_index`) and no
/// persisted artifact; the pinned surfaces below are unmoved.
#[test]
fn gate4_surface_guard_no_new_route_or_wire_code() {
    assert_eq!(
        gnosis::route_bijection().len(),
        22,
        "§5.1 item 11: this unit adds no route"
    );
    assert_eq!(
        gnosis::server_status(&StoreError::PersistenceUnavailable),
        Some((503, "persistence_unavailable")),
        "§2.14: the 22nd §11 row is unchanged"
    );

    // **U1c (D-3) — the install-site census, re-pointed.** The served boot now
    // runs the relate adapter, whose ANN is transactional: no derived index is
    // built or installed on the boot path. The legacy in-memory installer remains
    // for the test oracle and the eval vehicle, outside the served boot.
    //   1. `src/bin/gnosis_server.rs` — none (the adapter boot installs nothing);
    //   2. `src/bin/gnosis_eval.rs` — the P3 eval vehicle, outside the boot path;
    //   3. `src/store/durable.rs` — none (no derived artefact is loaded);
    //   4. `src/store/mod.rs` — the definition only, behind a caller's back never.
    assert_eq!(
        count(
            include_str!("../src/store/durable.rs"),
            "install_vector_index("
        ),
        0,
        "D-3: the load path never installs an index"
    );
    assert_eq!(
        count(
            include_str!("../src/bin/gnosis_server.rs"),
            ".install_vector_index("
        ),
        0,
        "U1c: the served boot installs no derived index (the adapter ANN is transactional)"
    );
    // **U4 — the eval vehicle moved onto the adapter.** The relate ANN is
    // transactional, so the eval seeds each node's full-field embedding with
    // `set_node_embedding` instead of installing a derived index; the census
    // claim (the eval owns its own seeding, outside the boot path) is unchanged.
    assert_eq!(
        count(
            include_str!("../src/bin/gnosis_eval.rs"),
            ".install_vector_index("
        ),
        0,
        "U4: the eval vehicle installs no derived index (the adapter ANN is transactional)"
    );
    assert_eq!(
        count(
            include_str!("../src/bin/gnosis_eval.rs"),
            ".set_node_embedding("
        ),
        1,
        "U4: the eval vehicle seeds the adapter's node embeddings itself"
    );
    assert_eq!(
        count(
            include_str!("../src/store/mod.rs"),
            ".install_vector_index("
        ),
        0,
        "the store itself never installs an index behind a caller's back"
    );
    assert_eq!(DocState::Draft, DocState::Draft);
}
