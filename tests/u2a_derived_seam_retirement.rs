//! **U2a — the derived-cache seam's retirement (D-3), acceptance tests.**
//!
//! Authority: `docs/specs/relate-cutover-spec.md` §4.2 (the retirement set),
//! §5 U3 (the named acceptance tests) and §13 (U3's deferral to U2a).
//!
//! D-3 replaces the derived-index lifecycle with two statements: **no derived
//! artifact is ever persisted**, and **`POST /engine/maintenance` rebuilds the
//! lexical index and nothing else**. The two tests below witness exactly those
//! statements on the legacy store (which is still the crate-root `LegacyStore` until
//! U1c):
//!
//! * [`no_derived_artifact_is_written`] — a durable open + a graph mutation + a
//!   provider-wired in-memory build/install leaves the store directory holding
//!   `gnosis-store.json` and **nothing else** (in particular no
//!   `gnosis-derived.json`), and a reopen loads no index;
//! * [`maintenance_rebuilds_only_the_lexical_sidecar`] — the maintenance effect
//!   (`LegacyStore::rebuild_lexical_index`, the handler's whole body) moves no epoch,
//!   appends no journal entry, replaces no index, changes no status flag and
//!   writes no artifact; the bin's handler is wired to it and to no vector
//!   rebuild.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use gnosis::{
    build_vector_index, open_store, CreateDocumentRequest, Document, DocumentId, Edge, EdgeKind,
    EmbeddingProvider, EngineState, Graph, LegacyStore, Node, NodeId, NodeKind, RagStore,
    StoreConfig, StoreError, UpdateDocumentRequest, WikiId,
};

// ---------------------------------------------------------------------------
// Hermetic temp directory (the store owns one directory; §2.9)
// ---------------------------------------------------------------------------

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(tag: &str) -> TempRoot {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("gnosis-u2a-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create the test-owned temp root");
        TempRoot { path }
    }

    fn store_path(&self) -> PathBuf {
        self.path.join("store")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// The store directory's files, sorted (the format chooses its names inside it).
fn dir_files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("read the store directory")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

// ---------------------------------------------------------------------------
// A hermetic embedding provider (one deterministic vector per text)
// ---------------------------------------------------------------------------

struct StubProvider;

impl EmbeddingProvider for StubProvider {
    fn embed(
        &self,
        text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        let h = text
            .bytes()
            .fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
        Box::pin(async move { Ok(vec![h as f32, 1.0, 0.5]) })
    }
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

/// Seed a wiki, a document and one embeddable content node (the graph is the
/// single source of truth the boot's build derives the index from).
async fn seed_graph(store: &LegacyStore) -> (WikiId, DocumentId) {
    let wiki = store.create_wiki("u2a").await.expect("create_wiki").wiki_id;
    let doc: Document = store
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: "u2a".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("create_document");
    let document_id = doc.document_id.clone();
    let node = Node {
        document_id: document_id.clone(),
        node_id: NodeId("n0".to_string()),
        kind: NodeKind::Content,
        value: Some("alpha".to_string()),
        fact_key: None,
        target: None,
    };
    let graph = Graph {
        nodes: vec![node],
        edges: vec![
            Edge {
                source: (document_id.clone(), NodeId("ROOT".to_string())),
                target: (document_id.clone(), NodeId("n0".to_string())),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (document_id.clone(), NodeId("n0".to_string())),
                target: (document_id.clone(), NodeId("END".to_string())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    };
    let cur = store
        .get_document(&document_id)
        .await
        .expect("get_document");
    store
        .update_document(
            &document_id,
            UpdateDocumentRequest {
                base_revision: cur.revision,
                graph,
                title: None,
                tags: None,
            },
        )
        .await
        .expect("update_document");
    (wiki, document_id)
}

// ---------------------------------------------------------------------------
// Acceptance 1 — `no_derived_artifact_is_written`
// ---------------------------------------------------------------------------

/// **`no_derived_artifact_is_written`** (`relate-cutover-spec.md` §5 U3, now
/// possible on the legacy store): a durable open, a committed mutation and a
/// provider-wired in-memory index build/install leave **one** persisted artifact
/// — the authoritative `gnosis-store.json` — and no `gnosis-derived.json`; a
/// reopen installs no index (nothing is loaded).
#[tokio::test]
async fn no_derived_artifact_is_written() {
    let tmp = TempRoot::new("no-derived");
    let path = tmp.store_path();
    let store = open_store(&StoreConfig::durable(&path)).expect("a fresh durable open is Ok");

    // (1) a committed mutation, then the boot-shaped build + install.
    let (_wiki, _doc) = seed_graph(&store).await;
    let provider: Arc<dyn EmbeddingProvider> = Arc::new(StubProvider);
    store.set_embedding_provider(provider.clone());
    let index = build_vector_index(&store, &provider)
        .await
        .expect("the build succeeds over the seeded graph");
    assert!(
        !index.entries.is_empty(),
        "the fixture's graph has an embeddable node"
    );
    store.install_vector_index(index);
    store.set_engine_state(EngineState::Ready);

    // (2) the directory holds EXACTLY the authoritative artifact.
    assert_eq!(
        dir_files(&path),
        vec!["gnosis-store.json".to_string()],
        "D-3: the store directory's only persisted artifact is `gnosis-store.json`"
    );
    assert!(
        !path.join("gnosis-derived.json").exists(),
        "D-3: `no_derived_artifact_is_written` — `gnosis-derived.json` never exists"
    );

    // (3) a later commit writes no cache either (the commit path persists the
    // authoritative snapshot only).
    store.create_wiki("after-the-build").await.expect("commit");
    assert_eq!(
        dir_files(&path),
        vec!["gnosis-store.json".to_string()],
        "D-3: a commit writes the authoritative artifact only"
    );

    // (4) a reopen loads nothing: the index is the boot's own in-memory build.
    drop(store);
    let reopened = open_store(&StoreConfig::durable(&path)).expect("reopen");
    assert!(
        reopened.vector_index().is_none(),
        "D-3: `open_store` loads/installs no index"
    );
    assert!(
        !reopened.get_engine_status().await.subsystems.vector,
        "no provider is wired on the reopened handle ⇒ `vector:false`"
    );
}

// ---------------------------------------------------------------------------
// Acceptance 2 — `maintenance_rebuilds_only_the_lexical_sidecar`
// ---------------------------------------------------------------------------

/// **`maintenance_rebuilds_only_the_lexical_sidecar`** (`relate-cutover-spec.md`
/// §4.2 / §5 U3): the maintenance effect rebuilds the lexical index and touches
/// **nothing else** — no epoch move, no journal entry, no index replacement, no
/// status-flag change, no artifact — and the bin's handler is wired to that
/// effect (and to no vector rebuild).
#[tokio::test]
async fn maintenance_rebuilds_only_the_lexical_sidecar() {
    let tmp = TempRoot::new("maintenance");
    let path = tmp.store_path();
    let store = open_store(&StoreConfig::durable(&path)).expect("open");
    seed_graph(&store).await;
    let provider: Arc<dyn EmbeddingProvider> = Arc::new(StubProvider);
    store.set_embedding_provider(provider.clone());
    let index = build_vector_index(&store, &provider).await.expect("build");
    store.install_vector_index(index);
    store.set_engine_state(EngineState::Ready);

    let epoch_before = store.epoch();
    let journal_before = store.journal_len();
    let index_before = store.vector_index();
    let status_before = store.get_engine_status().await;
    let files_before = dir_files(&path);

    // The route's whole effect.
    store
        .rebuild_lexical_index()
        .expect("the maintenance pass is total on a ready store");

    assert_eq!(store.epoch(), epoch_before, "maintenance moves no epoch");
    assert_eq!(
        store.journal_len(),
        journal_before,
        "maintenance appends no journal entry"
    );
    let index_after = store.vector_index();
    assert!(
        matches!((&index_before, &index_after), (Some(a), Some(b)) if Arc::ptr_eq(a, b)),
        "maintenance replaces no vector index (it is a lexical-only effect)"
    );
    assert_eq!(
        store.get_engine_status().await,
        status_before,
        "maintenance changes no status flag"
    );
    assert_eq!(
        dir_files(&path),
        files_before,
        "maintenance writes no artifact"
    );
    assert!(
        !path.join("gnosis-derived.json").exists(),
        "maintenance never creates `gnosis-derived.json`"
    );

    // The bin's handler: the maintenance route's body is the lexical effect and
    // nothing else (no vector build/install in the handler region).
    let bin = include_str!("../src/bin/gnosis_server.rs");
    let start = bin
        .find("async fn engine_maintenance_handler")
        .expect("the maintenance handler exists");
    let end = bin[start..]
        .find("/// Parse the `--port <port>` CLI arg")
        .map(|i| start + i)
        .expect("the handler region ends before `parse_port`");
    let region = &bin[start..end];
    assert!(
        region.contains("store.rebuild_lexical_index()"),
        "`POST /engine/maintenance` is wired to the lexical rebuild"
    );
    for banned in [
        "build_vector_index",
        "install_vector_index",
        "DerivedIndexes",
        "rebuild_vector_index",
    ] {
        assert!(
            !region.contains(banned),
            "the maintenance handler must not touch the vector/derived side: found `{banned}`"
        );
    }
}
