//! **U1c — the served relate adapter's deferred acceptance witnesses.**
//!
//! Authority: `docs/specs/relate-cutover-spec.md` §5 U1/U3, §13 (the deferred
//! U3 tests that needed the relate-backed store) and §15 (U2b's durable
//! surface). The three witnesses below were owed once `gnosis-server` serves the
//! adapter (`PortStore`) rather than the retired legacy engine:
//!
//! * [`the_lexical_sidecar_is_rebuilt_at_open`] — the tantivy sidecar is derived;
//!   a durable open rebuilds it from the graph (no staleness window);
//! * [`a_stale_sidecar_costs_a_rebuild_not_a_refused_boot`] — a corrupt sidecar is
//!   discarded and rebuilt, never a refused boot (the M-5 *behaviour* that
//!   survives D-3 for the derived lexical artifact only);
//! * [`a_mutation_is_visible_to_the_ann_leg_immediately`] — relate's ANN is
//!   transactional, so a write (and a re-embed) is visible on the next query with
//!   no snapshot/install step (D-3's replacement for U6's freshness predicate).

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};

use gnosis::relate::{PortStore, RelateStore};
use gnosis::{
    CreateDocumentRequest, DocumentId, Edge, EdgeKind, EmbeddingProvider, FirstPassOptions, Graph,
    Node, NodeId, NodeKind, RagResultItem, StoreError, UpdateDocumentRequest, WikiId,
};

// ---------------------------------------------------------------------------
// A hermetic temp directory (the store owns one directory; §2.9)
// ---------------------------------------------------------------------------

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(tag: &str) -> TempRoot {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("gnosis-u1c-{tag}-{}-{n}", std::process::id()));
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

fn lexical_dir(store_path: &Path) -> PathBuf {
    PathBuf::from(format!("{}.lexical", store_path.to_string_lossy()))
}

/// A valid Provident graph carrying two content nodes (so the lexical sidecar
/// has text to index and the ANN leg has nodes to embed).
fn graph_with_two_nodes(document_id: &DocumentId) -> Graph {
    let node = |id: &str, value: &str| Node {
        document_id: document_id.clone(),
        node_id: NodeId(id.to_string()),
        kind: NodeKind::Content,
        value: Some(value.to_string()),
        fact_key: None,
        target: None,
    };
    let edge = |kind: EdgeKind, from: &str, to: &str| Edge {
        source: (document_id.clone(), NodeId(from.to_string())),
        target: (document_id.clone(), NodeId(to.to_string())),
        kind,
        state: None,
        cross_wiki: false,
        relation_type: None,
    };
    Graph {
        nodes: vec![
            node("n0", "alpha quartz crystal"),
            node("n1", "beta granite stone"),
        ],
        edges: vec![
            edge(EdgeKind::DocHead, "ROOT", "n0"),
            edge(EdgeKind::DocEnd, "n1", "END"),
        ],
    }
}

/// Seed a wiki + a document whose graph carries the two content nodes, on a
/// `RelateStore` (the adapter handle at the bottom of `PortStore`).
fn seed(store: &RelateStore) -> (WikiId, DocumentId) {
    let wiki = store.create_wiki("u1c").expect("create_wiki").wiki_id;
    let doc = store
        .create_document(&wiki, "u1c", &[], None)
        .expect("create_document");
    let document_id = doc.document_id.clone();
    store
        .update_document(
            &document_id,
            &graph_with_two_nodes(&document_id),
            &[],
            doc.revision,
        )
        .expect("update_document");
    (wiki, document_id)
}

// ---------------------------------------------------------------------------
// Witness 1 — the lexical sidecar is rebuilt at open
// ---------------------------------------------------------------------------

/// **`the_lexical_sidecar_is_rebuilt_at_open`** (`relate-cutover-spec.md` §5 U3,
/// §13): after a durable open seeds two nodes, deleting the derived sidecar and
/// reopening restores its contents from the graph alone.
#[test]
fn the_lexical_sidecar_is_rebuilt_at_open() {
    let tmp = TempRoot::new("lexical-rebuild");
    let path = tmp.store_path();
    let path_str = path.to_str().expect("utf8 path");
    let (wiki, _doc) = {
        let store = RelateStore::open_path(path_str, 4).expect("first durable open");
        let seeded = seed(&store);
        assert_eq!(
            store.engine().lexical_num_docs(),
            2,
            "the two content nodes are indexed"
        );
        seeded
    };

    // The sidecar is derived: lose it entirely, then reopen.
    let sidecar = lexical_dir(&path);
    assert!(sidecar.exists(), "the durable sidecar directory exists");
    std::fs::remove_dir_all(&sidecar).expect("remove the derived sidecar");

    let reopened = RelateStore::open_path(path_str, 4).expect("reopen rebuilds the sidecar");
    assert_eq!(
        reopened.engine().lexical_num_docs(),
        2,
        "open rebuilt the sidecar from the graph"
    );
    let hits = reopened
        .bm25(&wiki, "quartz", 5)
        .expect("the rebuilt sidecar answers BM25");
    assert_eq!(
        hits.first().map(|h| h.node_id.0.as_str()),
        Some("n0"),
        "the graph's unique term is findable after the rebuild: {hits:?}"
    );
}

// ---------------------------------------------------------------------------
// Witness 2 — a stale sidecar costs a rebuild, not a refused boot
// ---------------------------------------------------------------------------

/// **`a_stale_sidecar_costs_a_rebuild_not_a_refused_boot`** (`relate-cutover-spec.md`
/// §5 U3, §13; the M-5 *behaviour* preserved for the derived lexical artifact):
/// a structurally invalid sidecar is discarded and rebuilt at open; the open is
/// `Ok`, not an error.
#[test]
fn a_stale_sidecar_costs_a_rebuild_not_a_refused_boot() {
    let tmp = TempRoot::new("lexical-stale");
    let path = tmp.store_path();
    let path_str = path.to_str().expect("utf8 path");
    let (wiki, _doc) = {
        let store = RelateStore::open_path(path_str, 4).expect("first durable open");
        let seeded = seed(&store);
        assert_eq!(store.engine().lexical_num_docs(), 2);
        seeded
    };

    // Corrupt the derived sidecar's manifest: `open_in_dir` cannot load it.
    let sidecar = lexical_dir(&path);
    std::fs::write(sidecar.join("meta.json"), b"not a tantivy index")
        .expect("corrupt the derived sidecar manifest");

    let reopened = match RelateStore::open_path(path_str, 4) {
        Ok(store) => store,
        Err(e) => panic!("a stale sidecar must cost a rebuild, not a refused boot: {e}"),
    };
    assert_eq!(
        reopened.engine().lexical_num_docs(),
        2,
        "the corrupt sidecar was rebuilt from the graph"
    );
    let hits = reopened
        .bm25(&wiki, "granite", 5)
        .expect("the rebuilt sidecar answers BM25");
    assert_eq!(
        hits.first().map(|h| h.node_id.0.as_str()),
        Some("n1"),
        "the graph's unique term is findable after the rebuild: {hits:?}"
    );
}

// ---------------------------------------------------------------------------
// Witness 3 — a mutation is visible to the ANN leg immediately
// ---------------------------------------------------------------------------

/// A query-side provider that returns a fixed vector (the served adapter's
/// `vector_search` embeds the query through this seam).
struct FixedProvider(Vec<f32>);

impl EmbeddingProvider for FixedProvider {
    fn embed(
        &self,
        _text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        let v = self.0.clone();
        Box::pin(async move { Ok(v) })
    }
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

fn first_pass() -> FirstPassOptions {
    FirstPassOptions {
        binary_first_pass: false,
        binary_candidate_pool: 10,
    }
}

fn rank(results: &[RagResultItem]) -> Vec<(&str, &str)> {
    results
        .iter()
        .map(|r| (r.document_id.0.as_str(), r.node_id.0.as_str()))
        .collect()
}

/// **`a_mutation_is_visible_to_the_ann_leg_immediately`** (`relate-cutover-spec.md`
/// §5 U3, §13): relate's vector index is updated inside the mutation's
/// transaction, so a newly embedded node — and a re-embed of an existing node —
/// is visible to the very next `vector_search`, with no snapshot/install step.
#[tokio::test]
async fn a_mutation_is_visible_to_the_ann_leg_immediately() {
    let store = PortStore::open_memory(4).expect("open");
    let wiki = store.create_wiki("u1c").await.expect("wiki").wiki_id;
    let doc = store
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: "u1c".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("document");
    let document_id = doc.document_id.clone();
    store
        .update_document(
            &document_id,
            UpdateDocumentRequest {
                base_revision: doc.revision,
                graph: graph_with_two_nodes(&document_id),
                title: None,
                tags: None,
            },
        )
        .await
        .expect("update_document");

    // The first node's embedding is visible to the next query, immediately.
    store
        .set_node_embedding(
            &document_id,
            &NodeId("n0".to_string()),
            &[1.0, 0.0, 0.0, 0.0],
        )
        .expect("embed n0");
    let provider = FixedProvider(vec![1.0, 0.0, 0.0, 0.0]);
    let hits = store
        .vector_search(&wiki, "q", 5, &provider, &first_pass())
        .await
        .expect("vector search");
    assert!(
        rank(&hits).contains(&(document_id.0.as_str(), "n0")),
        "the just-embedded node is visible to the ANN leg: {}",
        hits.len()
    );

    // A second mutation (embed n1 toward its own axis) is also visible at once.
    store
        .set_node_embedding(
            &document_id,
            &NodeId("n1".to_string()),
            &[0.0, 1.0, 0.0, 0.0],
        )
        .expect("embed n1");
    let provider = FixedProvider(vec![0.0, 1.0, 0.0, 0.0]);
    let hits = store
        .vector_search(&wiki, "q", 5, &provider, &first_pass())
        .await
        .expect("vector search");
    assert_eq!(
        rank(&hits).first().map(|(_, node)| *node),
        Some("n1"),
        "the newest mutation ranks first with no install/swap step: {:?}",
        rank(&hits)
    );

    // A re-embed of the first node is likewise visible without a rebuild.
    store
        .set_node_embedding(
            &document_id,
            &NodeId("n0".to_string()),
            &[0.0, 0.0, 1.0, 0.0],
        )
        .expect("re-embed n0");
    let provider = FixedProvider(vec![0.0, 0.0, 1.0, 0.0]);
    let hits = store
        .vector_search(&wiki, "q", 5, &provider, &first_pass())
        .await
        .expect("vector search");
    assert_eq!(
        rank(&hits).first().map(|(_, node)| *node),
        Some("n0"),
        "a re-embedded node is visible immediately: {:?}",
        rank(&hits)
    );
}
