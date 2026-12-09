// Ported landed target (phase-4): copied from tests/retrieval_stack_integration.rs
// with only the Store import swapped.
#![allow(clippy::all)]
#![allow(dead_code)]

//! §4.5.3 Retrieval-stack integration tests — written **RED-first** at the TDD
//! gate for the §4.5 unit.
//!
//! Every state and fail-state below is derived from the canonical behavior
//! contract alone (`docs/specs/gnosis.md` §4.5.3, §4.5.3a, §4.6.1, and §6) plus
//! the concurrency contract. **U3/D-3 update:** the adapter's vectors are written
//! to the graph and indexed transactionally by relate's ANN (there is no
//! `DerivedIndexes` snapshot to install or swap); the seeding helper below uses
//! the engine's real `set_node_embedding` write.
//!
//! ## RED set (this suite)
//!
//! `bm25_search`, `vector_search` and `rag_query` are COMPILING STUBS
//! (`unimplemented!()` → panic), so every behavior test here is RED. The vector
//! seeding is the test setup (real graph embeddings, post-U3).
//!
//! ## TestWriter contract decisions (for the Implementer to match exactly)
//!
//! - **Embedding provider** is a test-injectable abstraction. The suite
//!   implements two `EmbeddingProvider`s: a deterministic in-memory mock (for
//!   exact/cosine assertions) and a **wiremock-mocked HTTP provider** (no live
//!   Ollama call — `MockServer` answers `POST /embed`). The `EmbeddingProvider`
//!   trait methods return boxed futures for dyn-compatibility.
//! - **Coarse-to-fine (§4.5.3a.3)** — U12: the `binary` field is **real**. Every
//!   embedding write (`set_node_embedding`, the update path's vector rows) also
//!   stores a sign-quantized `dim:hex` signature (`n.binary_sig`). With
//!   `binaryFirstPass` on, Hamming over that signature narrows the candidate
//!   pool (default 10× topK), then the full cosine re-ranks **only** the pool;
//!   the result is the full-cosine top-k restricted to the pool. A node without
//!   a signature is excluded from the coarse pass (never an error, never a
//!   panic), and the off path is byte-identical to the full ANN search. An
//!   invalid (`0`) `binaryCandidatePool` → `ValidationError`.
//! - **Compression on failure degrades gracefully to uncompressed** — the
//!   compressor's own failure is NOT a query failure (only a total failure that
//!   cannot degrade → `CompressionFailed`). The suite asserts the graceful
//!   no-failure of a compression-requested query.
//! - **Reranking** is implicit in the stack (the spec's `ragQuery` options have
//!   no rerank toggle); `RerankerUnavailable` (FS-16) surfaces when the reranker
//!   model is unavailable during the automatic two-stage rerank. Flagged as a
//!   boundary fail-state (no injectable seam on `RagStore` yet).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use gnosis::relate::PortStore as Store;
use gnosis::{
    CompressionMode, CreateDocumentRequest, Document, DocumentId, Edge, EdgeKind,
    EmbeddingProvider, FirstPassOptions, Graph, MultiQueryOptions, Node, NodeId, NodeKind,
    QueryAuditFilters, QueryMode, RagQueryOptions, RagResult, StoreError, UpdateDocumentRequest,
    WikiId,
};

// ---------------------------------------------------------------------------
// Helpers (mirroring the other suites)
// ---------------------------------------------------------------------------

fn nid(s: &str) -> NodeId {
    NodeId(s.to_string())
}

fn content_node(doc: &DocumentId, node: &str, value: &str) -> Node {
    Node {
        document_id: doc.clone(),
        node_id: nid(node),
        kind: NodeKind::Content,
        value: Some(value.to_string()),
        fact_key: Some(node.to_string()),
        target: None,
    }
}

fn edge(kind: EdgeKind, from: (DocumentId, NodeId), to: (DocumentId, NodeId)) -> Edge {
    Edge {
        source: from,
        target: to,
        kind,
        state: None,
        cross_wiki: false,
        relation_type: None,
    }
}

async fn new_wiki(store: &Store, name: &str) -> WikiId {
    store.create_wiki(name).await.unwrap().wiki_id
}

async fn new_doc(store: &Store, w: &WikiId, title: &str) -> Document {
    store
        .create_document(
            w,
            CreateDocumentRequest {
                title: title.to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .unwrap()
}

async fn update_graph(store: &Store, doc: &Document, nodes: Vec<Node>, edges: Vec<Edge>) {
    let cur = store.get_document(&doc.document_id).await.unwrap();
    let first = nodes[0].node_id.clone();
    let d = doc.document_id.clone();
    let mut all_edges = vec![
        edge(
            EdgeKind::DocHead,
            (d.clone(), nid("ROOT")),
            (d.clone(), first.clone()),
        ),
        edge(
            EdgeKind::DocEnd,
            (d.clone(), first),
            (d.clone(), nid("END")),
        ),
    ];
    all_edges.extend(edges);
    store
        .update_document(
            &doc.document_id,
            UpdateDocumentRequest {
                base_revision: cur.revision,
                graph: Graph {
                    nodes,
                    edges: all_edges,
                },
                title: None,
                tags: None,
            },
        )
        .await
        .unwrap();
}

/// Seed each node's **real** full-field embedding on the adapter's graph (the
/// transactional ANN indexes it immediately — U3 removed the phase-4
/// `swap_snapshot` shim; D-3 has no derived snapshot to install).
fn seed_vectors(store: &Store, entries: Vec<((DocumentId, NodeId), Vec<f32>)>) {
    for ((d, n), v) in entries {
        store
            .set_node_embedding(&d, &n, &v)
            .expect("seed the node's embedding");
    }
}

/// Create a real document in `w` with a single content node and return its
/// real `(documentId, nodeId)`. Vector tests MUST seed the vector index under
/// real documents that belong to the queried wiki — synthetic ids that map to no
/// document would break once `vector_search` is wiki-scoped (MEDIUM-5).
async fn new_content_doc(
    store: &Store,
    w: &WikiId,
    title: &str,
    node: &str,
    value: &str,
) -> (DocumentId, NodeId) {
    let doc = new_doc(store, w, title).await;
    update_graph(
        store,
        &doc,
        vec![content_node(&doc.document_id, node, value)],
        vec![],
    )
    .await;
    (doc.document_id, nid(node))
}

// ---------------------------------------------------------------------------
// Embedding-provider mocks
// ---------------------------------------------------------------------------

/// A deterministic in-memory provider: `embed` returns a fixed vector; the
/// availability is fixed. Tests override the response through these two
/// constructors.
struct MockProvider {
    available: bool,
    emit_error: bool,
}

impl MockProvider {
    fn ok() -> Self {
        MockProvider {
            available: true,
            emit_error: false,
        }
    }
    fn unreachable() -> Self {
        MockProvider {
            available: false,
            emit_error: true,
        }
    }
}

impl EmbeddingProvider for MockProvider {
    fn embed(
        &self,
        _text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        let emit = self.emit_error;
        Box::pin(async move {
            if emit {
                Err(StoreError::EmbeddingUnavailable)
            } else {
                Ok(vec![1.0, 0.0])
            }
        })
    }
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        let a = self.available;
        Box::pin(async move { a })
    }
}

/// A **text-sensitive** deterministic provider that proves HyDE actually routes
/// the HyDE-*hypothetical* text through `embed` (de-vacuation of the weak
/// constant-vector mock, §4.5.3 re-audit LOW-F). It returns **distinct known
/// vectors** for the HyDE hypothetical (`"{query} relevant passage"`, the
/// engine's §4.5.3 deterministic stand-in) vs the plain query text. Same input →
/// same vector (deterministic). This makes `hyde:true` vs `hyde:false`
/// distinguishable: only `hyde:true` embeds the hypothetical text and therefore
/// surfaces the node whose vector equals the hypothetical's vector.
struct HydeSensitiveProvider;

impl EmbeddingProvider for HydeSensitiveProvider {
    fn embed(
        &self,
        text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        // The §4.5.3 HyDE stand-in the engine embeds under `hyde: true`.
        const HYPOTHETICAL: &str = "hypothetical relevant passage";
        let v: Vec<f32> = if text == HYPOTHETICAL {
            vec![1.0, 0.0]
        } else {
            vec![0.0, 1.0]
        };
        Box::pin(async move { Ok(v) })
    }
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

/// A **wiremock-mocked HTTP embedding provider** (no live Ollama call): `embed`
/// POSTs `/embed` to the wiremock `MockServer`. A 2xx carries the vector; a
/// non-2xx / transport error → `EmbeddingUnavailable`.
struct WiremockEmbeddingProvider {
    base: String,
    http: reqwest::Client,
}

impl EmbeddingProvider for WiremockEmbeddingProvider {
    fn embed(
        &self,
        text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        let url = format!("{}/embed", self.base);
        let http = self.http.clone();
        let body = serde_json::json!({ "text": text });
        Box::pin(async move {
            let resp = http
                .post(&url)
                .json(&body)
                .send()
                .await
                .map_err(|_| StoreError::EmbeddingUnavailable)?;
            if !resp.status().is_success() {
                return Err(StoreError::EmbeddingUnavailable);
            }
            resp.json::<Vec<f32>>()
                .await
                .map_err(|_| StoreError::EmbeddingUnavailable)
        })
    }
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

// ---------------------------------------------------------------------------
// §4.5.3 Lexical BM25 leg
// ---------------------------------------------------------------------------

/// State: `bm25_search` returns exact-match hits over `factKey`/`title`/`tags`/
/// node text. A query for a stored factKey finds it.
#[tokio::test]
async fn bm25_search_returns_exact_matches_over_fact_key_and_text() {
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    let doc = new_doc(&store, &w, "The Quantum Engine").await;
    update_graph(
        &store,
        &doc,
        vec![content_node(
            &doc.document_id,
            "factkey-n1",
            "quantum coherence term",
        )],
        vec![],
    )
    .await;

    let hits = store.bm25_search(&w, "quantum", 5).await.unwrap();
    assert!(!hits.is_empty(), "a lexical hit for the exact term");
    assert!(hits.iter().any(|r| r.node_id == nid("factkey-n1")));
}

/// Fail-state FS-15: `bm25_search` when the BM25 lexical index is not built →
/// `LexicalIndexUnavailable`.
#[tokio::test]
async fn bm25_search_lexical_index_not_built_is_unavailable() {
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    // Fresh store → no lexical snapshot built.
    let err = store.bm25_search(&w, "any", 5).await.unwrap_err();
    assert_eq!(err, StoreError::LexicalIndexUnavailable);
}

// ---------------------------------------------------------------------------
// §4.5.3 Vector leg + §4.5.3a multi-field coarse-to-fine
// ---------------------------------------------------------------------------

/// State: `vector_search` embeds the query via the provider and returns top-k
/// candidates from the vector snapshot ordered by cosine similarity. The vectors
/// are seeded under REAL docs that belong to the queried wiki (MEDIUM-5).
#[tokio::test]
async fn vector_search_returns_top_k_by_cosine_similarity() {
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    let (d1, n1) = new_content_doc(&store, &w, "d1", "a1", "alpha").await;
    let (d2, n2) = new_content_doc(&store, &w, "d2", "b1", "beta").await;
    seed_vectors(
        &store,
        vec![
            ((d1.clone(), n1.clone()), vec![1.0, 0.0]),
            ((d2, n2), vec![0.5, 0.5]),
        ],
    );
    let fp = FirstPassOptions {
        binary_first_pass: false,
        binary_candidate_pool: 0,
    };
    let hits = store
        .vector_search(&w, "query", 5, &MockProvider::ok(), &fp)
        .await
        .unwrap();
    assert_eq!(hits.len(), 2);
    // Most similar first.
    assert_eq!(hits[0].document_id, d1);
    assert_eq!(hits[0].node_id, n1);
}

/// Fail-state FS-13: a vector leg whose embedding provider is unreachable →
/// `EmbeddingUnavailable`. (Vector seeded under a real doc in the queried wiki.)
#[tokio::test]
async fn vector_search_embedding_provider_unreachable_is_unavailable() {
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    let (d1, n1) = new_content_doc(&store, &w, "d1", "n1", "alpha").await;
    seed_vectors(&store, vec![((d1, n1), vec![1.0, 0.0])]);
    let fp = FirstPassOptions {
        binary_first_pass: false,
        binary_candidate_pool: 0,
    };
    let err = store
        .vector_search(&w, "q", 5, &MockProvider::unreachable(), &fp)
        .await
        .unwrap_err();
    assert_eq!(err, StoreError::EmbeddingUnavailable);
}

/// **FS-14 is reserved/unreachable on a ready store (C-6, D-3).** A vector leg
/// over a wiki whose docs carry **no embeddings** answers an empty `Ok` — the
/// relate ANN always exists (transactional), so there is no "index not built"
/// cause left to refuse. The §11 row and the `StoreError` variant stay for the
/// wire contract; nothing in the adapter produces them.
#[tokio::test]
async fn fs14_is_unreachable_on_a_ready_store() {
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    // A real doc so the wiki "has documents", but NO node carries an embedding.
    let _ = new_content_doc(&store, &w, "d0", "n0", "alpha").await;
    let fp = FirstPassOptions {
        binary_first_pass: false,
        binary_candidate_pool: 0,
    };
    let hits = store
        .vector_search(&w, "q", 5, &MockProvider::ok(), &fp)
        .await
        .expect("a ready store's vector leg is an empty Ok, never FS-14");
    assert!(
        hits.is_empty(),
        "no embeddings ⇒ no ANN hits, and no VectorIndexUnavailable"
    );
    // And the wire variant is still the reserved §11 row.
    assert_eq!(
        gnosis::server_status(&StoreError::VectorIndexUnavailable),
        Some((503, "vector_index_unavailable")),
        "the variant and its §11 row stay (reserved, no producer)"
    );
}

/// State (§4.5.3a.3): coarse-to-fine — `binaryFirstPass` selects the candidate
/// pool **by the binary field** (Hamming over the sign-quantized signature)
/// then re-ranks only that pool with the full cosine. The candidate pool is
/// `binaryCandidatePool` (default 10× topK). `b1` is the full-cosine runner-up
/// but one bit away by sign code, so a 2-wide pool must exclude it; `c1` is
/// binary-identical to `a1` but far worse on the full cosine, so the re-rank
/// must order `a1` before it.
#[tokio::test]
async fn vector_search_binary_first_pass_narrows_pool_then_full_cosine() {
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    // MockProvider embeds "q" as [1.0, 0.0], so a1's sign code is 11 and b1's
    // (one negative component) is 10; c1 is also 11.
    let (d1, n1) = new_content_doc(&store, &w, "d1", "a1", "alpha").await;
    let (d2, n2) = new_content_doc(&store, &w, "d2", "b1", "beta").await;
    let (d3, n3) = new_content_doc(&store, &w, "d3", "c1", "gamma").await;
    seed_vectors(
        &store,
        vec![
            ((d1.clone(), n1.clone()), vec![1.0, 0.1]),
            ((d2.clone(), n2.clone()), vec![1.0, -0.2]),
            ((d3, n3.clone()), vec![0.2, 1.0]),
        ],
    );

    // The off path (unchanged full ANN) ranks b1 second on the full cosine.
    let off = FirstPassOptions {
        binary_first_pass: false,
        binary_candidate_pool: 0,
    };
    let full = store
        .vector_search(&w, "q", 3, &MockProvider::ok(), &off)
        .await
        .unwrap();
    assert_eq!(
        full.iter().map(|h| h.node_id.clone()).collect::<Vec<_>>(),
        vec![n1.clone(), n2.clone(), n3.clone()],
        "sanity: the full-cosine order reaches b1"
    );

    // The coarse pass: only the 2 hamming-0 nodes (a1, c1) fit the pool, and the
    // full cosine re-ranks them (a1 ≫ c1). b1 is excluded despite being the
    // full-cosine runner-up — proof the pool is selected by the binary field.
    let fp = FirstPassOptions {
        binary_first_pass: true,
        binary_candidate_pool: 2,
    };
    let hits = store
        .vector_search(&w, "q", 2, &MockProvider::ok(), &fp)
        .await
        .unwrap();
    assert_eq!(
        hits.len(),
        2,
        "the pool bound is honored (≤ pool re-ranked)"
    );
    assert_eq!(hits[0].document_id, d1);
    assert_eq!(hits[0].node_id, n1);
    assert_eq!(hits[1].node_id, n3, "pool re-rank: a1 before c1");
    assert!(
        hits.iter().all(|h| h.node_id != n2),
        "b1 is beyond the binary pool, so the coarse pass never re-ranks it"
    );
    // The re-ranked score is the full cosine over the pool, not a Hamming proxy.
    assert!(
        hits[0].score > hits[1].score,
        "full-cosine re-rank is ordered"
    );

    // A pool narrower than `topK` is a hard cap: one candidate ⇒ at most one hit.
    let tiny = FirstPassOptions {
        binary_first_pass: true,
        binary_candidate_pool: 1,
    };
    let one = store
        .vector_search(&w, "q", 2, &MockProvider::ok(), &tiny)
        .await
        .unwrap();
    assert_eq!(one.len(), 1, "the pool bound caps the returned set");
    assert_eq!(one[0].node_id, n1);
}

/// State (§4.5.3a.3): `rag_query` in both `vector` and `hybrid` mode consumes
/// the same coarse-to-fine vector leg. The hybrid RRF keeps only the dense leg's
/// coarse keys when the graph/lexical legs are empty, so the binary-excluded
/// node stays out.
#[tokio::test]
async fn rag_query_binary_first_pass_is_used_by_the_vector_and_hybrid_legs() {
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    let (d1, n1) = new_content_doc(&store, &w, "d1", "a1", "alpha").await;
    let (d2, n2) = new_content_doc(&store, &w, "d2", "b1", "beta").await;
    let (d3, n3) = new_content_doc(&store, &w, "d3", "c1", "gamma").await;
    seed_vectors(
        &store,
        vec![
            ((d1, n1.clone()), vec![1.0, 0.1]),
            ((d2, n2.clone()), vec![1.0, -0.2]),
            ((d3, n3.clone()), vec![0.2, 1.0]),
        ],
    );
    store.set_embedding_provider(Arc::new(MockProvider::ok()));
    store.set_engine_state(gnosis::EngineState::Ready);

    let opts = |mode: QueryMode, binary: bool, pool: Option<u64>| RagQueryOptions {
        wiki_id: Some(w.clone()),
        top_k: Some(2),
        mode: Some(mode),
        binary_first_pass: Some(binary),
        binary_candidate_pool: pool,
        ..Default::default()
    };
    for mode in [QueryMode::Vector, QueryMode::Hybrid] {
        let off = store
            .rag_query("q", &opts(mode, false, None))
            .await
            .unwrap();
        assert!(
            off.results.iter().any(|r| r.node_id == n2),
            "{mode:?}: sanity — the off path reaches b1"
        );
        let on = store
            .rag_query("q", &opts(mode, true, Some(2)))
            .await
            .unwrap();
        let keys = on
            .results
            .iter()
            .map(|r| r.node_id.clone())
            .collect::<Vec<_>>();
        assert!(
            keys.iter().all(|k| k == &n1 || k == &n3),
            "{mode:?}: the binary pool excludes b1 (got {keys:?})"
        );
        assert_eq!(keys, vec![n1.clone(), n3.clone()], "{mode:?}: pool re-rank");
    }
}

/// State (§4.5.3a.2 / §4.5.3a.3): the `binary` field is derived at write time on
/// **every** embedding path (`updateDocument`'s vector rows and
/// `set_node_embedding`), encoded `dim:hex`, and is rebuildable from the full
/// vector (a pure projection, never a second source of truth).
#[tokio::test]
async fn embedded_writes_store_a_rebuildable_binary_signature() {
    use gnosis::relate::binary_signature;

    let (raw, _w, seeded) = raw_embedding_fixture();
    for (doc, node, vector) in &seeded {
        let sig = raw.binary_signature_of(doc, node).unwrap().unwrap();
        assert_eq!(
            sig,
            binary_signature(vector),
            "the stored property is the derived sign code"
        );
        // Explicit, rebuildable encoding: `<dim>:<ceil(dim/8)*2 hex chars>`.
        let (dim, hex) = sig.split_once(':').unwrap();
        assert_eq!(dim, "2");
        assert_eq!(hex.len(), 2);
    }

    // `set_node_embedding` is the served write path; it re-derives the field.
    let (doc, node, _) = &seeded[0];
    let new_vector = vec![-1.0, 0.5];
    raw.set_node_embedding(doc, node, &new_vector).unwrap();
    assert_eq!(
        raw.binary_signature_of(doc, node).unwrap().unwrap(),
        binary_signature(&new_vector)
    );

    // The field is a derived index: clear + rebuild restores it exactly.
    let (doc, node, _) = &seeded[0];
    raw.clear_binary_signature(doc, node).unwrap();
    assert_eq!(raw.binary_signature_of(doc, node).unwrap(), None);
    assert_eq!(raw.rebuild_binary_signatures().unwrap(), 2);
    assert_eq!(
        raw.binary_signature_of(doc, node).unwrap().unwrap(),
        binary_signature(&new_vector),
        "rebuild projects the node's *current* full vector"
    );
}

/// State (§4.5.3a.4 / §4.5.3a.3): a node without a `binary` signature (a
/// legacy row) is **excluded from the coarse pass** — never a panic — while the
/// full-vector off path still ranks it.
#[tokio::test]
async fn binary_first_pass_excludes_a_node_without_a_signature() {
    let (raw, w, seeded) = raw_embedding_fixture();
    let (signed_doc, signed_node, _) = &seeded[0];
    let (unsigned_doc, unsigned_node, _) = &seeded[1];
    raw.clear_binary_signature(unsigned_doc, unsigned_node)
        .unwrap();

    let hits = raw
        .vector_binary_first_pass(Some(&w), &[1.0, 0.0], 5, 10)
        .unwrap();
    assert_eq!(
        hits.iter().map(|h| h.node_id.clone()).collect::<Vec<_>>(),
        vec![signed_node.clone()],
        "only signed nodes enter the coarse pass (doc {signed_doc})"
    );
    assert!(
        hits.iter().all(|h| h.node_id != *unsigned_node),
        "the signatureless node is excluded, not ranked"
    );
    // And the off path is untouched: it still returns both nodes.
    let full = raw.vector(&w, &[1.0, 0.0], 5).unwrap();
    assert_eq!(full.len(), 2);
    assert!(full.iter().any(|h| h.node_id == *unsigned_node));
}

/// Control (§4.5.3a.3): the off path is **byte-identical to the pre-U12
/// (signatureless) baseline**. Stripping every `binary_sig` must not change one
/// bit of the full-ANN result — order, identity or `score` bits.
#[tokio::test]
async fn binary_first_pass_off_path_is_byte_identical_without_signatures() {
    let (raw, w, seeded) = raw_embedding_fixture();
    let with_sigs = raw.vector(&w, &[1.0, 0.0], 5).unwrap();
    for (doc, node, _) in &seeded {
        raw.clear_binary_signature(doc, node).unwrap();
    }
    let without_sigs = raw.vector(&w, &[1.0, 0.0], 5).unwrap();
    let bits = |hits: &[gnosis::RagResultItem]| {
        hits.iter()
            .map(|h| (h.document_id.clone(), h.node_id.clone(), h.score.to_bits()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        bits(&with_sigs),
        bits(&without_sigs),
        "the full ANN off path is byte-identical with or without the binary field"
    );
}

/// A raw adapter with two embedded nodes, one document each. Both are written
/// through `updateDocument`'s vector rows, so both carry a signature; a caller
/// clears one to model a legacy row.
fn raw_embedding_fixture() -> (
    gnosis::relate::RelateStore,
    WikiId,
    Vec<(DocumentId, NodeId, Vec<f32>)>,
) {
    use gnosis::relate::RelateStore;

    let raw = RelateStore::open_memory(2).unwrap();
    let w = raw.create_wiki("w").unwrap().wiki_id;
    let mut seeded = Vec::new();
    for (title, node, vector) in [("d1", "a1", vec![1.0, 0.1]), ("d2", "b1", vec![1.0, -0.2])] {
        let doc = raw.create_document(&w, title, &[], None).unwrap();
        let d = doc.document_id.clone();
        let graph = Graph {
            nodes: vec![content_node(&d, node, title)],
            edges: vec![
                edge(
                    EdgeKind::DocHead,
                    (d.clone(), nid("ROOT")),
                    (d.clone(), nid(node)),
                ),
                edge(
                    EdgeKind::DocEnd,
                    (d.clone(), nid(node)),
                    (d.clone(), nid("END")),
                ),
            ],
        };
        raw.update_document(&d, &graph, &[(nid(node), vector.clone())], doc.revision)
            .unwrap();
        seeded.push((d, nid(node), vector));
    }
    (raw, w, seeded)
}

/// State (§4.5.3a.3): `binaryFirstPass: true` with `binaryCandidatePool: None`
/// applies the spec's default **10× topK** as the coarse-pass pool cap. With
/// topK = 2 the cap is 20. The 20 fillers are sign-identical to the query
/// (`[1,1]` vs the query `[1,0]`: hamming 0) but only ~0.707 cosine; the true
/// full-cosine best is one bit away (hamming 1) so it ranks **beyond** the
/// 20-wide pool and the default cap excludes it before the full re-rank.
#[tokio::test]
async fn binary_candidate_pool_none_default_caps_pool_at_tenx_topk() {
    use gnosis::RagResult;

    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    let top_k = 2u64;
    // DEFAULT_CAP (20) = 10× topK (topK = 2). Seed DEFAULT_CAP candidates whose
    // sign code matches the query's (`MockProvider` embeds as [1, 0] ⇒ 11) — they
    // exactly fill the 10×topK = 20 pool. The WORSE entries add a 21st
    // hamming-0 candidate (total 21 > 10×topK) and place the true best at
    // hamming 1 — BEYOND the 20-wide pool boundary.
    const DEFAULT_CAP: usize = 20;
    const WORSE: usize = 2;

    let mut entries: Vec<((DocumentId, NodeId), Vec<f32>)> = Vec::new();
    for i in 0..DEFAULT_CAP {
        let (d, n) = new_content_doc(
            &store,
            &w,
            &format!("b-{i}"),
            &format!("nb-{i}"),
            "unrelated",
        )
        .await;
        entries.push(((d, n), vec![1.0, 1.0]));
    }
    // The TRUE full-cosine best hit (its `full` vector is the query vector with
    // one negative-but-negligible component, so its sign code is one bit off).
    let mut best_hit: Option<(DocumentId, NodeId)> = None;
    for i in 0..WORSE {
        let (d, n) = new_content_doc(
            &store,
            &w,
            &format!("w-{i}"),
            &format!("nw-{i}"),
            "unrelated",
        )
        .await;
        if i == 0 {
            entries.push(((d.clone(), n.clone()), vec![1.0, -0.01]));
            best_hit = Some((d, n));
        } else {
            entries.push(((d, n), vec![1.0, 1.0]));
        }
    }
    seed_vectors(&store, entries);
    let (best_doc, best_node) = best_hit.expect("seeded the full-cosine best");
    store.set_embedding_provider(Arc::new(MockProvider::ok()));
    store.set_engine_state(gnosis::EngineState::Ready);

    let contains_best = |res: &RagResult| {
        res.results
            .iter()
            .any(|r| r.document_id == best_doc && r.node_id == best_node)
    };
    let opts = |binary_first_pass: bool, pool: Option<u64>| RagQueryOptions {
        wiki_id: Some(w.clone()),
        top_k: Some(top_k),
        mode: Some(QueryMode::Vector),
        binary_first_pass: Some(binary_first_pass),
        binary_candidate_pool: pool,
        ..Default::default()
    };

    // CONTROL: no coarse pass → the flat full cosine over ALL candidates surfaces
    // the true best hit, so its absence elsewhere is specifically the cap.
    let flat = store
        .rag_query("qq-unmatched", &opts(false, None))
        .await
        .unwrap();
    assert!(
        contains_best(&flat),
        "sanity: without a binary first pass the full-cosine best IS a reachable hit"
    );
    // CONTROL: an explicitly uncapped pool likewise keeps it.
    let uncapped = store
        .rag_query("qq-unmatched", &opts(true, Some(u64::MAX)))
        .await
        .unwrap();
    assert!(
        contains_best(&uncapped),
        "sanity: an explicitly uncapped candidate pool keeps the best hit"
    );

    // THE ASSERTION: `binaryCandidatePool: None` must cap the binary pool at
    // 10×topK, EXCLUDING the beyond-cap best hit.
    let capped = store
        .rag_query("qq-unmatched", &opts(true, None))
        .await
        .unwrap();
    assert!(
        capped.results.len() <= top_k as usize,
        "the re-ranked set is still bounded by topK"
    );
    assert!(
        !contains_best(&capped),
        "binaryCandidatePool: None must apply the spec default 10×topK cap and bound the \
         candidate pool — the best full hit lies beyond the cap and must be excluded"
    );
}

/// Fail-state (§4.5.3a.4 / FS-3): an invalid `binaryCandidatePool` (`0`) →
/// `ValidationError`.
#[tokio::test]
async fn vector_search_binary_candidate_pool_zero_is_validation_error() {
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    let (d1, n1) = new_content_doc(&store, &w, "d1", "a1", "alpha").await;
    seed_vectors(&store, vec![((d1, n1), vec![1.0, 0.0])]);
    let fp = FirstPassOptions {
        binary_first_pass: true,
        binary_candidate_pool: 0,
    };
    let err = store
        .vector_search(&w, "q", 5, &MockProvider::ok(), &fp)
        .await
        .unwrap_err();
    assert!(matches!(err, StoreError::ValidationError(_)));
}

/// A wiremock-mocked HTTP embedding provider answers `POST /embed`: the vector
/// leg honors the seam (no live Ollama call) — 2xx → candidates.
#[tokio::test]
async fn wiremock_http_embedding_provider_serves_the_vector_seam() {
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    server
        .register(
            Mock::given(method("POST"))
                .and(path("/embed"))
                .respond_with(ResponseTemplate::new(200).set_body_json(vec![1.0f32, 0.0])),
        )
        .await;
    let provider = WiremockEmbeddingProvider {
        base: server.uri(),
        http: reqwest::Client::new(),
    };

    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    let (d1, n1) = new_content_doc(&store, &w, "d1", "a1", "alpha").await;
    seed_vectors(&store, vec![((d1, n1), vec![1.0, 0.0])]);
    let fp = FirstPassOptions {
        binary_first_pass: false,
        binary_candidate_pool: 0,
    };
    // A 2xx embed → the provider returns a vector; a query over the mock HTTP
    // leg yields the candidates.
    let hits = store
        .vector_search(&w, "q", 5, &provider, &fp)
        .await
        .unwrap();
    assert!(!hits.is_empty());
}

/// Fail-state FS-13 via the wiremock seam: a non-2xx embed → `EmbeddingUnavailable`
/// (the wiremock server has no stub → 404). No live Ollama call is made.
#[tokio::test]
async fn wiremock_http_embedding_provider_404_is_embedding_unavailable() {
    let server = wiremock::MockServer::start().await; // no stub → 404 for POST /embed
    let provider = WiremockEmbeddingProvider {
        base: server.uri(),
        http: reqwest::Client::new(),
    };
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    let (d1, n1) = new_content_doc(&store, &w, "d1", "a1", "alpha").await;
    seed_vectors(&store, vec![((d1, n1), vec![1.0, 0.0])]);
    let fp = FirstPassOptions {
        binary_first_pass: false,
        binary_candidate_pool: 0,
    };
    let err = store
        .vector_search(&w, "q", 5, &provider, &fp)
        .await
        .unwrap_err();
    assert_eq!(err, StoreError::EmbeddingUnavailable);
}

// ---------------------------------------------------------------------------
// §4.5.3 Multi-query / compression / HyDE / rerank (via ragQuery — RED stub)
// ---------------------------------------------------------------------------

/// State (MEDIUM-5, §4.5.3): `vector_search` is **wiki-scoped** — vectors
/// hosted under documents that belong to wiki A are NOT returned when querying
/// wiki B (no cross-wiki leakage).
/// RED today: `vector_search` ignores `_wiki_id`, so a wiki-B query returns the
/// wiki-A vectors.
#[tokio::test]
async fn vector_search_does_not_leak_vectors_across_wikis() {
    let store = Arc::new(Store::new());
    let wa = new_wiki(&store, "A").await;
    let wb = new_wiki(&store, "B").await;
    // A real doc in wiki A with a seeded vector; wiki B owns no vectors at all.
    let (da, na) = new_content_doc(&store, &wa, "d-a", "n1", "alpha").await;
    let _ = new_content_doc(&store, &wb, "d-b", "n1", "alpha").await;
    seed_vectors(&store, vec![((da, na), vec![1.0, 0.0])]);

    let fp = FirstPassOptions {
        binary_first_pass: false,
        binary_candidate_pool: 0,
    };
    let hits = store
        .vector_search(&wb, "q", 5, &MockProvider::ok(), &fp)
        .await
        .unwrap();
    assert!(
        hits.is_empty(),
        "wiki B has no own vectors — a wiki-scoped vector_search must not leak wiki A's vectors"
    );
}

/// State (HIGH-4, §4.5.3): `multiQuery: {enabled, n}` must actually fan the
/// query out and merge by stable `(documentId, nodeId)` identity — it must NOT be
/// silently ignored. Over a corpus where single-shot recall misses docs that
/// query-variant fan-out reaches, the enabled result's distinct-identity set is
/// a STRICT SUPERSET of the disabled single-shot result.
/// RED today: `rag_query` parses `multi_query` only for validation and never
/// fans out, so the enabled and disabled results are identical (not a strict
/// superset).
/// **U9 (2026-12-09): GREEN** — the adapter now expands and merges; the "RED
/// today" sentence is kept as the authoring record.
#[tokio::test]
async fn multi_query_fan_out_is_not_ignored() {
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    // Three related docs: single-shot recall for "quantum" only reaches d1; a
    // 3-variant fan-out (e.g. quantum / entanglement / coherence) reaches all.
    for (t, v) in [
        ("d1", "quantum entanglement"),
        ("d2", "entanglement coherence"),
        ("d3", "coherence physics"),
    ] {
        let _ = new_content_doc(&store, &w, t, &format!("n-{t}"), v).await;
    }
    store.set_engine_state(gnosis::EngineState::Ready);
    let ids = |res: &RagResult| -> std::collections::HashSet<(DocumentId, NodeId)> {
        res.results
            .iter()
            .map(|r| (r.document_id.clone(), r.node_id.clone()))
            .collect()
    };

    let base = store
        .rag_query(
            "quantum",
            &RagQueryOptions {
                wiki_id: Some(w.clone()),
                top_k: Some(10),
                mode: Some(QueryMode::Hybrid),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let fan = store
        .rag_query(
            "quantum",
            &RagQueryOptions {
                wiki_id: Some(w),
                top_k: Some(10),
                mode: Some(QueryMode::Hybrid),
                multi_query: Some(MultiQueryOptions {
                    enabled: true,
                    n: 3,
                }),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let base_ids = ids(&base);
    let fan_ids = ids(&fan);
    assert!(
        base_ids.is_subset(&fan_ids) && base_ids.len() < fan_ids.len(),
        "multi-query fan-out must merge N variant results into a strictly larger \
         distinct-identity set than the single-shot query (it is currently ignored)"
    );
}

/// State (HIGH-4, §4.5.3): compression `filter` mode is a **post-retrieval
/// binary keep/drop** — it must change the returned snippet set vs the
/// uncompressed result. It is currently silently ignored.
/// RED today: `rag_query` parses `compression` but never applies it, so the
/// Filter result is byte-for-byte identical to the None result.
#[tokio::test]
async fn compression_filter_changes_the_snippet_set() {
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    // d1: a tight, on-topic snippet. d2: a low-relevance context whose query
    // token is diluted by filler — a query-aware binary filter keeps d1 and
    // drops/compresses d2, so the snippet set differs from uncompressed.
    let _ = new_content_doc(&store, &w, "d1", "n1", "term").await;
    let _ = new_content_doc(
        &store,
        &w,
        "d2",
        "n2",
        "term diluted by a very long run of irrelevant filler words that a query-aware filter should drop",
    )
    .await;
    store.set_engine_state(gnosis::EngineState::Ready);
    let snips = |res: &RagResult| -> Vec<String> {
        res.results.iter().map(|r| r.snippet.clone()).collect()
    };

    let none = store
        .rag_query(
            "term",
            &RagQueryOptions {
                wiki_id: Some(w.clone()),
                top_k: Some(5),
                compression: None,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let filtered = store
        .rag_query(
            "term",
            &RagQueryOptions {
                wiki_id: Some(w),
                top_k: Some(5),
                compression: Some(CompressionMode::Filter),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_ne!(
        snips(&none),
        snips(&filtered),
        "filter compression must change the returned snippet set (it is currently ignored)"
    );
}

/// State: compression `extract` mode (fact-value extraction) is Phase 2.
#[tokio::test]
async fn compression_extract_mode_runs() {
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    store.set_engine_state(gnosis::EngineState::Ready);
    let _ = store
        .rag_query(
            "q",
            &RagQueryOptions {
                wiki_id: Some(w),
                top_k: Some(5),
                compression: Some(CompressionMode::Extract),
                ..Default::default()
            },
        )
        .await;
}

/// State: compression `graph` mode (sub-structure compression) is Phase 3.
#[tokio::test]
async fn compression_graph_mode_runs() {
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    store.set_engine_state(gnosis::EngineState::Ready);
    let _ = store
        .rag_query(
            "q",
            &RagQueryOptions {
                wiki_id: Some(w),
                top_k: Some(5),
                compression: Some(CompressionMode::Graph),
                ..Default::default()
            },
        )
        .await;
}

/// State (HIGH-4, §4.5.3, de-vacuated LOW-F): HyDE is opt-in (`hyde: true`); a
/// `vector` query with HyDE embeds the **hypothetical** text and routes it
/// through the vector leg. Using a *text-sensitive* provider, this only passes
/// when the hypothetical text actually reached `embed` (an `embed` of the raw
/// query, or any constant-vector mock, would NOT surface the seeded hit).
///
/// GREEN today: the engine routes the hypothetical through `embed` under
/// `hyde: true` (§4.5.3 vector leg). A `hyde: false` comparison shows plain
/// vector mode does NOT return the hypothetical-seeded hit.
#[tokio::test]
async fn hyde_opt_in_routes_hypothetical_through_vector_leg() {
    use gnosis::RagResultItem;

    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    // The doc whose `full` vector equals the *hypothetical* vector — reachable
    // ONLY if the hypothetical text is embedded. (Its content does not contain
    // the query term, so plain lexical recall cannot reach it.)
    let (hypo_doc, hypo_node) = new_content_doc(&store, &w, "d-hypo", "n1", "unrelated-one").await;
    // Three docs whose `full` vector matches the *plain query* vector: under
    // `hyde:false` they fill top_k with cosine ~1, pushing the hypothetical doc
    // (cosine 0 vs the query vector) off the top-k.
    let (o1, a1) = new_content_doc(&store, &w, "d-o1", "a1", "unrelated-1").await;
    let (o2, b1) = new_content_doc(&store, &w, "d-o2", "b1", "unrelated-2").await;
    let (o3, c1) = new_content_doc(&store, &w, "d-o3", "c1", "unrelated-3").await;

    seed_vectors(
        &store,
        vec![
            ((hypo_doc.clone(), hypo_node.clone()), vec![1.0, 0.0]),
            ((o1, a1), vec![0.0, 1.0]),
            ((o2, b1), vec![0.0, 1.0]),
            ((o3, c1), vec![0.0, 1.0]),
        ],
    );

    // Prove the provider is text-sensitive (different text → different vector);
    // otherwise the `hyde:false` exclusion below would be vacuous.
    let probe = HydeSensitiveProvider;
    assert_eq!(
        probe.embed("hypothetical").await.unwrap(),
        vec![0.0, 1.0],
        "the probe must map the plain query text to its distinct vector"
    );
    assert_eq!(
        probe.embed("hypothetical relevant passage").await.unwrap(),
        vec![1.0, 0.0],
        "the probe must map the HyDE hypothetical text to its distinct vector"
    );

    store.set_embedding_provider(Arc::new(HydeSensitiveProvider));
    store.set_engine_state(gnosis::EngineState::Ready);

    let on_hypo = |r: &RagResultItem| r.document_id == hypo_doc && r.node_id == hypo_node;

    // `hyde: true` → the hypothetical text ("hypothetical relevant passage")
    // reaches `embed`, producing the hypothetical vector → the seeded hit.
    let hyde = store
        .rag_query(
            "hypothetical",
            &RagQueryOptions {
                wiki_id: Some(w.clone()),
                top_k: Some(3),
                mode: Some(QueryMode::Vector),
                hyde: Some(true),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(
        hyde.results.iter().any(on_hypo),
        "HyDE must embed the hypothetical text and route it through the vector leg \
         (the hypothetical-seeded hit is absent — hyde/vector is not routing the hypothetical)"
    );

    // `hyde: false` (plain vector mode) → embeds the raw query text → the
    // hypothetical-seeded hit (cosine 0 vs the query vector) is NOT returned.
    let plain = store
        .rag_query(
            "hypothetical",
            &RagQueryOptions {
                wiki_id: Some(w),
                top_k: Some(3),
                mode: Some(QueryMode::Vector),
                hyde: Some(false),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(
        !plain.results.iter().any(on_hypo),
        "plain vector mode (hyde:false) must NOT return the hypothetical-seeded hit — \
         a constant-vector mock (or an ignored hyde flag) would make hyde:true and \
         hyde:false indistinguishable"
    );
}

/// State (§4.5.2 filters): a filter restricts which nodes/edges retrieval
/// considers (here, only `content` nodes via `nodeKind`).
#[tokio::test]
async fn rag_query_filters_restrict_retrieved_nodes_by_node_kind() {
    let store = Arc::new(Store::new());
    let w = new_wiki(&store, "w").await;
    let doc = new_doc(&store, &w, "doc").await;
    update_graph(
        &store,
        &doc,
        vec![content_node(&doc.document_id, "cnt", "term")],
        vec![],
    )
    .await;
    store.set_engine_state(gnosis::EngineState::Ready);

    let res = store
        .rag_query(
            "term",
            &RagQueryOptions {
                wiki_id: Some(w),
                top_k: Some(5),
                filters: Some(QueryAuditFilters {
                    node_kind: Some(NodeKind::Content),
                    edge_type: None,
                    target: None,
                    state: None,
                }),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(!res.results.is_empty());
}

/// §4.5.3 / P-IM-2 regression (PBT gate). `rrf_fuse` must be OUTER-ORDER
/// INDEPENDENT. FP addition is commutative but NOT associative — accumulating a
/// key's RRF score in outer-list order can leave two mathematically-identical
/// scores (exact ties) 1 ULP apart, so the `(documentId, nodeId)`-ascending
/// tie-break never fires and the order flips with the ORDER of the input lists.
/// In this shrunk counterexample `(d0,n0)` and `(d1,n1)` both receive the same
/// contribution multiset `{1/61, 1/61, 1/63}` (an exact tie) but via different
/// outer-list accumulations. Both must land id-ascending, and the merged
/// ordering must be identical under every outer permutation.
#[test]
fn rrf_fuse_is_outer_order_independent_and_breaks_exact_ties_by_id() {
    use gnosis::rrf_fuse;
    let did = |s: &str| DocumentId(s.to_string());

    let a = vec![
        (did("d0"), nid("n0")),
        (did("d1"), nid("n0")),
        (did("d1"), nid("n1")),
    ];
    let b = vec![(did("d1"), nid("n1"))];
    let c = vec![
        (did("d0"), nid("n0")),
        (did("d1"), nid("n2")),
        (did("d0"), nid("n0")),
    ];
    let d = vec![(did("d1"), nid("n1"))];
    let lists = vec![a.clone(), b.clone(), c.clone(), d.clone()];

    // Descending RRF; exact ties by (documentId, nodeId) ascending.
    // (d0,n0): 2/61 + 1/63 ; (d1,n1): 1/63 + 1/61 + 1/61 — EXACT tie, doc-asc.
    // (d1,n0): 1/62      ; (d1,n2): 1/62                    — EXACT tie, node-asc.
    let expected = vec![
        (did("d0"), nid("n0")),
        (did("d1"), nid("n1")),
        (did("d1"), nid("n0")),
        (did("d1"), nid("n2")),
    ];

    let base = rrf_fuse(&lists, 10);
    assert_eq!(
        base, expected,
        "the exact-tie (d0,n0)/(d1,n1) keys must land id-ascending regardless of outer-list order"
    );

    // Several outer permutations must yield the IDENTICAL merged ordering.
    for perm in [
        vec![b.clone(), d.clone(), a.clone(), c.clone()],
        vec![c.clone(), d.clone(), b.clone(), a.clone()],
        vec![d.clone(), c.clone(), a.clone(), b.clone()],
        vec![d.clone(), b.clone(), c.clone(), a.clone()],
    ] {
        assert_eq!(
            rrf_fuse(&perm, 10),
            expected,
            "rrf_fuse must be OUTER-ORDER INDEPENDENT (P-IM-2)"
        );
    }
}
