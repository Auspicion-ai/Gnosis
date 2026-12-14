//! U13b — the provider-capability contract (`docs/specs/provider-capability-spec.md`).
//!
//! Three rules at named boundaries, one named outcome:
//!
//! * **R-1 (width law)** — every provider-produced vector that enters the store or
//!   the query planner has `len == W`; a mismatch is
//!   `StoreError::EmbeddingDimensionMismatch { stored, provider }` (D-41, 503
//!   `embedding_dimension_mismatch`, both widths named) and no vector is written
//!   and no ANN scan runs.
//! * **R-2 (usability law)** — every accepted provider vector is finite with a
//!   non-zero norm; `NaN`/`±inf`/all-zero is `EmbeddingUnavailable` (FS-13, 503 —
//!   the distinct unusable class).
//! * **R-3 (capability law)** — a durable boot may not claim a usable vector leg
//!   until the wired provider discriminates on one fixed pair of probe texts.
//!
//! The witnesses below are the register's (`P-IM-53`, `P-IM-54`, `P-SM-16`,
//! `P-TP-14`) at the lib/façade layer; the wire boundary and the live boot have
//! their own targets.

#![allow(clippy::all)]

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use gnosis::relate::{binary_signature, RelateStore, SpikeError};
use gnosis::{
    provider_capability, CreateDocumentRequest, DocumentId, Edge, EdgeKind, EmbeddingProvider,
    EngineState, FirstPassOptions, Graph, Node, NodeId, NodeKind, ProviderCapability, QueryMode,
    RagQueryOptions, Store, StoreError, UpdateDocumentRequest, WikiId,
};

// ---------------------------------------------------------------------------
// Stubs
// ---------------------------------------------------------------------------

/// A provider that always returns the same vector.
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

/// A provider whose vector depends on the text (the P-TP-14 positive control):
/// `alpha` points at axis 0, `beta` at axis 1, anything else at axis 2.
struct TextProvider;

impl EmbeddingProvider for TextProvider {
    fn embed(
        &self,
        text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        let v = if text.contains("beta") || text.contains("quantum") {
            vec![0.0, 1.0, 0.0, 0.0]
        } else {
            vec![1.0, 0.0, 0.0, 0.0]
        };
        Box::pin(async move { Ok(v) })
    }
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

/// Counts the provider calls the capability probe makes (C-4: exactly two).
struct CountingProvider {
    calls: Arc<AtomicUsize>,
    vector: Vec<f32>,
}

/// U14 — the runtime reachability witness: the **first** embed fails with the
/// named FS-13 outcome, every later one succeeds with a usable vector. One
/// shared instance drives the failed request and the recovery, so the latch's
/// set/clear rule is exercised through real request traffic.
struct FlakyProvider {
    calls: AtomicUsize,
}

impl FlakyProvider {
    fn new() -> Self {
        Self {
            calls: AtomicUsize::new(0),
        }
    }
}

impl EmbeddingProvider for FlakyProvider {
    fn embed(
        &self,
        _text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        let n = self.calls.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move {
            if n == 0 {
                Err(StoreError::EmbeddingUnavailable)
            } else {
                Ok(vec![1.0, 0.0, 0.0, 0.0])
            }
        })
    }
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

impl EmbeddingProvider for CountingProvider {
    fn embed(
        &self,
        _text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let v = self.vector.clone();
        Box::pin(async move { Ok(v) })
    }
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

// ---------------------------------------------------------------------------
// Fixtures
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
        fact_key: None,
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

async fn seed_doc(store: &Store, wiki: &WikiId, title: &str, nodes: &[(&str, &str)]) -> DocumentId {
    let doc = store
        .create_document(
            wiki,
            CreateDocumentRequest {
                title: title.to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("create document");
    let id = doc.document_id.clone();
    let graph_nodes: Vec<Node> = nodes
        .iter()
        .map(|(n, text)| content_node(&id, n, text))
        .collect();
    let first = graph_nodes[0].node_id.clone();
    let edges = vec![
        edge(
            EdgeKind::DocHead,
            (id.clone(), nid("ROOT")),
            (id.clone(), first.clone()),
        ),
        edge(
            EdgeKind::DocEnd,
            (id.clone(), first),
            (id.clone(), nid("END")),
        ),
    ];
    let current = store.get_document(&id).await.expect("document");
    store
        .update_document(
            &id,
            UpdateDocumentRequest {
                base_revision: current.revision,
                graph: Graph {
                    nodes: graph_nodes,
                    edges,
                },
                title: None,
                tags: None,
            },
        )
        .await
        .expect("update document");
    id
}

fn vector_options(wiki: &WikiId) -> RagQueryOptions {
    RagQueryOptions {
        wiki_id: Some(wiki.clone()),
        mode: Some(QueryMode::Vector),
        top_k: Some(5),
        ..Default::default()
    }
}

fn binary_options(wiki: &WikiId) -> RagQueryOptions {
    RagQueryOptions {
        binary_first_pass: Some(true),
        binary_candidate_pool: Some(10),
        ..vector_options(wiki)
    }
}

fn hybrid_options(wiki: &WikiId) -> RagQueryOptions {
    RagQueryOptions {
        mode: Some(QueryMode::Hybrid),
        ..vector_options(wiki)
    }
}

fn spike_unavailable<T: std::fmt::Debug>(r: Result<T, SpikeError>) -> bool {
    matches!(r, Err(SpikeError::Store(StoreError::EmbeddingUnavailable)))
}

/// D-41: the width law's distinct outcome, carrying both widths.
fn is_dimension_mismatch<T: std::fmt::Debug>(r: Result<T, StoreError>) -> bool {
    matches!(r, Err(StoreError::EmbeddingDimensionMismatch { .. }))
}

// ---------------------------------------------------------------------------
// R-3 — the capability predicate (P-SM-16's positive control, P-TP-14)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn capability_probe_accepts_a_discriminating_provider() {
    assert_eq!(
        provider_capability(&TextProvider, 4).await,
        ProviderCapability::Usable,
        "a text-derived provider that separates the two fixed probes is usable"
    );
}

#[tokio::test]
async fn capability_probe_rejects_a_constant_provider() {
    assert_eq!(
        provider_capability(&FixedProvider(vec![1.0, 0.0, 0.0, 0.0]), 4).await,
        ProviderCapability::NonDiscriminating,
        "the WIRED-BUT-UNUSABLE provider: distinct texts collapse to one direction"
    );
}

#[tokio::test]
async fn capability_probe_rejects_a_zero_norm_provider() {
    assert_eq!(
        provider_capability(&FixedProvider(vec![0.0, 0.0, 0.0, 0.0]), 4).await,
        ProviderCapability::ZeroNorm
    );
}

#[tokio::test]
async fn capability_probe_rejects_a_truncated_provider() {
    assert_eq!(
        provider_capability(&FixedProvider(vec![1.0, 0.0, 0.0]), 4).await,
        ProviderCapability::WrongWidth {
            expected: 4,
            got: 3
        }
    );
}

#[tokio::test]
async fn capability_probe_rejects_an_empty_provider() {
    assert_eq!(
        provider_capability(&FixedProvider(Vec::new()), 4).await,
        ProviderCapability::WrongWidth {
            expected: 4,
            got: 0
        }
    );
}

/// C-4: the probe costs **exactly two** embeds (the durable boot's provider-call
/// budget goes 1 → 3), and it writes nothing — it is a pure function of the two
/// provider answers.
#[tokio::test]
async fn capability_probe_costs_exactly_two_embeds() {
    let calls = Arc::new(AtomicUsize::new(0));
    let provider = CountingProvider {
        calls: calls.clone(),
        vector: vec![1.0, 0.0, 0.0, 0.0],
    };
    let _ = provider_capability(&provider, 4).await;
    assert_eq!(
        calls.load(Ordering::SeqCst),
        2,
        "R-3/C-4: one fixed pair of probe texts, two embeds, no more"
    );
}

// ---------------------------------------------------------------------------
// R-1 / R-2 — the write boundary (`set_node_embedding`)
// ---------------------------------------------------------------------------

fn raw_store() -> (RelateStore, DocumentId) {
    let store = RelateStore::open_memory(4).expect("store");
    let wiki = store.create_wiki("w").expect("wiki").wiki_id;
    let doc = store
        .create_document(&wiki, "t", &[], None)
        .expect("doc")
        .document_id;
    // One content node to carry the embedding.
    let graph = Graph {
        nodes: vec![content_node(&doc, "n1", "quartz")],
        edges: vec![
            edge(
                EdgeKind::DocHead,
                (doc.clone(), nid("ROOT")),
                (doc.clone(), nid("n1")),
            ),
            edge(
                EdgeKind::DocEnd,
                (doc.clone(), nid("n1")),
                (doc.clone(), nid("END")),
            ),
        ],
    };
    let current = store.get_document(&doc).expect("get").expect("present");
    store
        .update_document_meta(&doc, &graph, &[], current.revision, None, None)
        .expect("graph");
    (store, doc)
}

#[test]
fn r1_write_with_wrong_width_is_a_named_dimension_mismatch() {
    let (store, doc) = raw_store();
    let good = [1.0, 0.0, 0.0, 0.0];
    store
        .set_node_embedding(&doc, &nid("n1"), &good)
        .expect("the width-correct seed lands");
    let sig_before = store
        .binary_signature_of(&doc, &nid("n1"))
        .expect("sig read")
        .expect("sig present");

    for bad in [
        vec![1.0, 0.0, 0.0],           // W − 1
        vec![1.0, 0.0, 0.0, 0.0, 0.0], // W + 1
        Vec::new(),                    // zero-length (R-1 with len == 0)
    ] {
        let err = store
            .set_node_embedding(&doc, &nid("n1"), &bad)
            .expect_err("a width mismatch is refused");
        match err {
            SpikeError::Store(StoreError::EmbeddingDimensionMismatch { stored, provider }) => {
                assert_eq!(stored, 4, "the store's width is named");
                assert_eq!(provider, bad.len(), "the provider's width is named");
            }
            other => panic!("width mismatch {bad:?} must be the named mismatch, got {other:?}"),
        }
        assert_eq!(
            store.binary_signature_of(&doc, &nid("n1")).expect("sig"),
            Some(sig_before.clone()),
            "a rejected write must not move the stored embedding"
        );
    }
}

#[test]
fn r2_all_zero_vector_is_embedding_unavailable() {
    let (store, doc) = raw_store();
    assert!(
        spike_unavailable(store.set_node_embedding(&doc, &nid("n1"), &[0.0, 0.0, 0.0, 0.0])),
        "an all-zero vector is the named outcome, not a silently skipped candidate"
    );
}

#[test]
fn r2_non_finite_vector_is_embedding_unavailable() {
    let (store, doc) = raw_store();
    for bad in [
        vec![f32::NAN, 0.0, 0.0, 0.0],
        vec![f32::INFINITY, 0.0, 0.0, 0.0],
        vec![f32::NEG_INFINITY, 0.0, 0.0, 0.0],
    ] {
        assert!(
            spike_unavailable(store.set_node_embedding(&doc, &nid("n1"), &bad)),
            "non-finite {bad:?} is the named outcome (R-2), not relate's anonymous 502"
        );
    }
}

#[test]
fn r2_a_finite_non_zero_width_correct_vector_is_stored_verbatim() {
    let (store, doc) = raw_store();
    let vector = [0.25, -0.5, 0.75, 0.125];
    store
        .set_node_embedding(&doc, &nid("n1"), &vector)
        .expect("a usable vector is accepted");
    assert_eq!(
        store.binary_signature_of(&doc, &nid("n1")).expect("sig"),
        Some(binary_signature(&vector)),
        "P-IM-54: the stored coordinates are the provider's (the signature is a \
         pure function of the full vector)"
    );
}

// ---------------------------------------------------------------------------
// R-1 — the query planner's boundary
// ---------------------------------------------------------------------------

#[tokio::test]
async fn r1_query_with_wrong_width_is_a_named_dimension_mismatch() {
    let store = Store::open_memory(4).expect("store");
    let wiki = store.create_wiki("w").await.expect("wiki").wiki_id;
    let doc = seed_doc(&store, &wiki, "q", &[("n1", "quartz")]).await;
    store
        .set_node_embedding(&doc, &nid("n1"), &[1.0, 0.0, 0.0, 0.0])
        .expect("seed");
    store.set_engine_state(EngineState::Ready);
    store.set_embedding_provider(Arc::new(FixedProvider(vec![1.0, 0.0, 0.0])));

    assert!(
        is_dimension_mismatch(store.rag_query("quartz", &vector_options(&wiki)).await),
        "mode=vector: the width law precedes the ANN scan"
    );
    assert!(
        is_dimension_mismatch(store.rag_query("quartz", &hybrid_options(&wiki)).await),
        "mode=hybrid: the dense leg's ingest is the same boundary"
    );
    let binary = store.rag_query("quartz", &binary_options(&wiki)).await;
    assert!(
        is_dimension_mismatch(binary),
        "binaryFirstPass: the R-1 guard precedes the coarse pass, so the silent \
         empty Ok is unreachable for a provider mismatch"
    );
}

#[tokio::test]
async fn r1_vector_search_binary_first_pass_width_mismatch_is_named() {
    let store = Store::open_memory(4).expect("store");
    let wiki = store.create_wiki("w").await.expect("wiki").wiki_id;
    let bad = FixedProvider(vec![1.0, 0.0, 0.0]);
    let err = store
        .vector_search(
            &wiki,
            "q",
            5,
            &bad,
            &FirstPassOptions {
                binary_first_pass: true,
                binary_candidate_pool: 10,
            },
        )
        .await
        .expect_err("a wrong-width provider vector is an error");
    assert!(
        matches!(
            err,
            StoreError::EmbeddingDimensionMismatch {
                stored: 4,
                provider: 3
            }
        ),
        "the façade's own embed site names the width mismatch (both widths): {err:?}"
    );
}

// ---------------------------------------------------------------------------
// R-3 outcome — the status shape (P-SM-16) and the served refusal
// ---------------------------------------------------------------------------

/// The eight-field status shape of §2's table, on the `PortStore` façade. This
/// is the `Degraded` + `embedding:true` instance C-2 exists for: without the
/// façade's `vector` subtraction it would report `vector:true`.
#[tokio::test]
async fn capability_degraded_status_is_degraded_with_the_unusable_sentence() {
    let store = Store::open_memory(4).expect("store");
    store.set_embedding_provider(Arc::new(TextProvider));
    store.set_status_unusable(true);
    let status = store.get_engine_status().await;
    assert_eq!(status.state, EngineState::Degraded);
    assert!(status.subsystems.store);
    assert!(status.subsystems.graph);
    assert!(status.subsystems.lexical);
    assert!(
        !status.subsystems.vector,
        "C-2: Degraded never reports vector:true"
    );
    assert!(
        status.subsystems.embedding,
        "the provider IS wired — U11's capability reading is unchanged"
    );
    assert!(!status.subsystems.reranker);
    assert_eq!(
        status.last_error.as_deref(),
        Some("the configured embedding provider cannot produce usable embeddings"),
        "V-8.3's fixed literal"
    );
    assert_eq!(status.durability, "in-memory");
}

/// The `Unreachable` cause keeps its byte-identical sentence beside the new one.
#[test]
fn the_two_degraded_causes_keep_distinct_sentences() {
    let store = RelateStore::open_memory(4).expect("store");
    store.set_status_degraded(true);
    assert_eq!(
        store.get_engine_status_with(true).last_error.as_deref(),
        Some("the configured embedding provider is unreachable")
    );
    let store = RelateStore::open_memory(4).expect("store");
    store.set_status_unusable(true);
    assert_eq!(
        store.get_engine_status_with(true).last_error.as_deref(),
        Some("the configured embedding provider cannot produce usable embeddings")
    );
}

#[tokio::test]
async fn capability_degraded_refuses_the_vector_and_hybrid_legs_only() {
    let store = Store::open_memory(4).expect("store");
    let wiki = store.create_wiki("w").await.expect("wiki").wiki_id;
    store.set_embedding_provider(Arc::new(TextProvider));
    store.set_status_unusable(true);

    for mode in [QueryMode::Vector, QueryMode::Hybrid, QueryMode::Flat] {
        let opts = RagQueryOptions {
            wiki_id: Some(wiki.clone()),
            mode: Some(mode),
            ..Default::default()
        };
        let err = store
            .rag_query("q", &opts)
            .await
            .expect_err("a Degraded engine refuses every non-graph mode");
        assert!(
            matches!(err, StoreError::EngineUnavailable),
            "{mode:?}: FS-8 (readiness precedes the leg): {err:?}"
        );
    }
    let graph = store
        .rag_query(
            "q",
            &RagQueryOptions {
                wiki_id: Some(wiki),
                mode: Some(QueryMode::Graph),
                ..Default::default()
            },
        )
        .await;
    assert!(graph.is_ok(), "graph stays available on a Degraded engine");
}

// ---------------------------------------------------------------------------
// P-TP-14 — the positive controls (no false rejection)
// ---------------------------------------------------------------------------

/// Two identically-valued nodes are a **legitimate tie**, never a capability
/// failure: both rows come back.
#[tokio::test]
async fn p_tp14_legitimate_ties_still_return_results() {
    let store = Store::open_memory(4).expect("store");
    let wiki = store.create_wiki("w").await.expect("wiki").wiki_id;
    let doc = seed_doc(&store, &wiki, "ties", &[("a", "quartz"), ("b", "granite")]).await;
    for n in ["a", "b"] {
        store
            .set_node_embedding(&doc, &nid(n), &[1.0, 0.0, 0.0, 0.0])
            .expect("identical embeddings are legitimate");
    }
    store.set_engine_state(EngineState::Ready);
    store.set_embedding_provider(Arc::new(FixedProvider(vec![1.0, 0.0, 0.0, 0.0])));
    let result = store
        .rag_query("quartz", &vector_options(&wiki))
        .await
        .expect("a tied corpus is not an error");
    let ids: Vec<String> = result.results.iter().map(|r| r.node_id.0.clone()).collect();
    assert_eq!(ids, vec!["a".to_string(), "b".to_string()]);
    assert!(result.results.iter().all(|r| r.score == 1.0));
}

/// A discriminating provider: two query texts produce two embeddings and two
/// different hit memberships.
#[tokio::test]
async fn p_tp14_query_text_changes_the_hit_set() {
    let store = Store::open_memory(4).expect("store");
    let wiki = store.create_wiki("w").await.expect("wiki").wiki_id;
    let doc = seed_doc(&store, &wiki, "queries", &[("a", "alpha"), ("b", "beta")]).await;
    store
        .set_node_embedding(&doc, &nid("a"), &[1.0, 0.0, 0.0, 0.0])
        .expect("a");
    store
        .set_node_embedding(&doc, &nid("b"), &[0.0, 1.0, 0.0, 0.0])
        .expect("b");

    store.set_engine_state(EngineState::Ready);
    store.set_embedding_provider(Arc::new(TextProvider));
    let alpha = store
        .rag_query("alpha", &vector_options(&wiki))
        .await
        .expect("alpha query");
    let beta = store
        .rag_query("beta", &vector_options(&wiki))
        .await
        .expect("beta query");
    let first = |r: &gnosis::RagResult| r.results.first().map(|x| x.node_id.0.clone());
    assert_eq!(first(&alpha).as_deref(), Some("a"));
    assert_eq!(first(&beta).as_deref(), Some("b"));
    assert_ne!(
        alpha.results, beta.results,
        "the hit set follows the query text when the provider discriminates"
    );
}

// ---------------------------------------------------------------------------
// U14 — the runtime reachability latch (`U6-RESID-1`, §25 residual 3 closed)
// ---------------------------------------------------------------------------

/// A mid-session `EmbeddingUnavailable` sets the **Unreachable** cause, so the
/// status stops reading green; the failed request still returns the named
/// FS-13 error (no swallowed failure), and a later successful embed clears the
/// latch so the status reads `Ready` again (with `embedding:true` throughout).
#[tokio::test]
async fn mid_session_embed_failure_degrades_then_success_recovers() {
    let store = Store::open_memory(4).expect("store");
    let wiki = store.create_wiki("w").await.expect("wiki").wiki_id;
    store.set_engine_state(EngineState::Ready);
    store.set_embedding_provider(Arc::new(FlakyProvider::new()));

    let ready = store.get_engine_status().await;
    assert_eq!(ready.state, EngineState::Ready, "the boot is green");
    assert!(ready.subsystems.vector && ready.subsystems.embedding);

    // The first request's embed fails: the request is still refused loudly…
    let err = store
        .rag_query("alpha", &vector_options(&wiki))
        .await
        .expect_err("a failed embed is never swallowed");
    assert_eq!(
        err,
        StoreError::EmbeddingUnavailable,
        "the failing request keeps its named FS-13 outcome"
    );

    // …and the status is now honest: Degraded / unreachable / vector:false,
    // while `embedding` stays the wired capability.
    let degraded = store.get_engine_status().await;
    assert_eq!(degraded.state, EngineState::Degraded);
    assert!(
        !degraded.subsystems.vector,
        "U14: a mid-session failure subtracts the vector leg"
    );
    assert!(
        degraded.subsystems.embedding,
        "the provider is still wired — the flag is the capability, not the last request"
    );
    assert_eq!(
        degraded.last_error.as_deref(),
        Some("the configured embedding provider is unreachable"),
        "the existing Unreachable literal (U11), byte-identical"
    );

    // The next embed succeeds and clears the reachability latch.
    store
        .rag_query("alpha", &vector_options(&wiki))
        .await
        .expect("the recovered provider serves the query");
    let recovered = store.get_engine_status().await;
    assert_eq!(
        recovered.state,
        EngineState::Ready,
        "a successful embed clears the Unreachable latch"
    );
    assert!(recovered.subsystems.vector && recovered.subsystems.embedding);
    assert!(
        recovered.last_error.is_none(),
        "no cause remains once the reachability latch is clear"
    );
}

/// The clear rule is **scoped**: a successful embed clears only the runtime
/// reachability latch. The `Unusable` (R-3 capability) latch is a verdict about
/// the provider's vectors and stays sticky across a later success.
#[tokio::test]
async fn a_later_success_does_not_clear_the_unusable_latch() {
    let store = RelateStore::open_memory(4).expect("store");
    store.set_status_unusable(true);
    let provider = FixedProvider(vec![1.0, 0.0, 0.0, 0.0]);
    let options = RagQueryOptions {
        mode: Some(QueryMode::Vector),
        top_k: Some(5),
        ..Default::default()
    };

    // The provider embeds successfully (fixed, width-correct, non-zero)…
    store
        .rag_query("q", &options, Some(&provider))
        .await
        .expect("the provider answers");
    // …which clears the reachability latch but must leave R-3's verdict standing.
    let status = store.get_engine_status_with(true);
    assert_eq!(status.state, EngineState::Degraded);
    assert!(!status.subsystems.vector);
    assert!(status.subsystems.embedding);
    assert_eq!(
        status.last_error.as_deref(),
        Some("the configured embedding provider cannot produce usable embeddings"),
        "the Unusable cause outranks the (now clear) Unreachable one"
    );
}

// ---------------------------------------------------------------------------
// D-41 — the persisted-width cause (the distinct outcome + status)
// ---------------------------------------------------------------------------

/// The exact sentence, code and status D-41 pins (one authority for the text).
#[test]
fn d41_the_dimension_mismatch_names_both_widths() {
    let e = StoreError::EmbeddingDimensionMismatch {
        stored: 16,
        provider: 768,
    };
    assert_eq!(e.wire_code(), "embedding_dimension_mismatch");
    assert_eq!(
        gnosis::server::server_status(&e),
        Some((503, "embedding_dimension_mismatch"))
    );
    assert_eq!(
        e.to_string(),
        "embedding dimension mismatch: stored vector width 16, provider width 768"
    );
    // The canonical sentence round-trips through the wire inverse; no message is
    // no width pair (never a fabricated one).
    assert_eq!(
        gnosis::wire::error::from_wire("embedding_dimension_mismatch", Some(&e.to_string())),
        Some(e.clone())
    );
    assert_eq!(
        gnosis::wire::error::from_wire("embedding_dimension_mismatch", None),
        None
    );
    // A genuine unreachable provider is the other outcome, with its own code.
    assert_eq!(
        StoreError::EmbeddingUnavailable.wire_code(),
        "embedding_unavailable"
    );
    assert_ne!(StoreError::EmbeddingUnavailable.to_string(), e.to_string());
}

/// The status distinguishes the two causes; the mismatch outranks the
/// request-dependent causes (the documented precedence).
#[test]
fn d41_the_status_distinguishes_incompatible_from_unreachable() {
    let store = RelateStore::open_memory(16).expect("store");
    store.set_status_incompatible(true);
    let status = store.get_engine_status_with(true);
    assert_eq!(status.state, EngineState::Degraded);
    assert_eq!(
        status.last_error.as_deref(),
        Some("the store's vector width does not match the provider's")
    );
    assert!(!status.subsystems.vector);
    assert!(status.subsystems.embedding);

    // Precedence: incompatible > unusable > unreachable.
    store.set_status_unusable(true);
    store.set_status_degraded(true);
    assert_eq!(
        store.get_engine_status_with(true).last_error.as_deref(),
        Some("the store's vector width does not match the provider's"),
        "the structural mismatch outranks the request-dependent causes"
    );

    let unreachable = RelateStore::open_memory(4).expect("store");
    unreachable.set_status_degraded(true);
    assert_eq!(
        unreachable
            .get_engine_status_with(true)
            .last_error
            .as_deref(),
        Some("the configured embedding provider is unreachable")
    );
}

/// The embed boundary separates a width mismatch from an unreachable provider —
/// both on the typed outcome and on the status sentence.
#[tokio::test]
async fn d41_the_embed_boundary_separates_a_mismatch_from_an_unreachable_provider() {
    struct DownProvider;
    impl EmbeddingProvider for DownProvider {
        fn embed(
            &self,
            _text: &str,
        ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
            Box::pin(async { Err(StoreError::EmbeddingUnavailable) })
        }
        fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
            Box::pin(async { true })
        }
    }

    // (1) Mismatch: the store is 16 wide, the provider answers 768.
    let store = Store::open_memory(16).expect("store");
    let wiki = store.create_wiki("w").await.expect("wiki").wiki_id;
    let doc = seed_doc(&store, &wiki, "q", &[("n1", "quartz")]).await;
    store
        .set_node_embedding(&doc, &nid("n1"), &{
            let mut v = vec![0.0f32; 16];
            v[0] = 1.0;
            v
        })
        .expect("seed");
    store.set_engine_state(EngineState::Ready);
    store.set_embedding_provider(Arc::new(FixedProvider(vec![1.0; 768])));
    let err = store
        .rag_query("quartz", &vector_options(&wiki))
        .await
        .expect_err("a width mismatch is refused");
    assert!(
        matches!(
            err,
            StoreError::EmbeddingDimensionMismatch {
                stored: 16,
                provider: 768
            }
        ),
        "{err:?}"
    );
    let status = store.get_engine_status().await;
    assert_eq!(status.state, EngineState::Degraded);
    assert_eq!(
        status.last_error.as_deref(),
        Some("the store's vector width does not match the provider's")
    );
    assert!(status.subsystems.embedding);
    assert!(!status.subsystems.vector);

    // (2) Unreachable: the provider itself fails; nothing about the width moved.
    let down = Store::open_memory(16).expect("store");
    let down_wiki = down.create_wiki("w").await.expect("wiki").wiki_id;
    down.set_engine_state(EngineState::Ready);
    down.set_embedding_provider(Arc::new(DownProvider));
    let err = down
        .rag_query("quartz", &vector_options(&down_wiki))
        .await
        .expect_err("an unreachable provider is refused");
    assert!(
        matches!(err, StoreError::EmbeddingUnavailable),
        "the unreachable provider keeps its own outcome: {err:?}"
    );
    let status = down.get_engine_status().await;
    assert_eq!(status.state, EngineState::Degraded);
    assert_eq!(
        status.last_error.as_deref(),
        Some("the configured embedding provider is unreachable"),
        "never the mismatch sentence"
    );
}

/// The persisted index width is the store's width across a durable reopen; a
/// matching width still works (the boot's detection source).
#[tokio::test]
async fn d41_a_durable_reopen_keeps_the_persisted_width() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_string_lossy().to_string();
    {
        let store = RelateStore::open_path(&path, 16).expect("open at 16");
        assert_eq!(store.vector_dim(), 16);
    }

    // Reopen requesting the provider's 768: the persisted 16 wins.
    let store = RelateStore::open_path(&path, 768).expect("reopen");
    assert_eq!(
        store.vector_dim(),
        16,
        "the index's own width survives the reopen"
    );
    let err = store
        .ensure_usable_embedding(&vec![1.0f32; 768])
        .expect_err("a 768-wide vector is the named mismatch");
    assert!(
        matches!(
            err,
            SpikeError::Store(StoreError::EmbeddingDimensionMismatch {
                stored: 16,
                provider: 768
            })
        ),
        "{err:?}"
    );

    // Matching widths still work on a fresh durable store.
    let tmp2 = tempfile::tempdir().expect("tempdir");
    let path2 = tmp2.path().join("store");
    let path2 = path2.to_string_lossy().to_string();
    let store = RelateStore::open_path(&path2, 768).expect("open at 768");
    assert_eq!(store.vector_dim(), 768);
    store
        .ensure_usable_embedding(&vec![0.5f32; 768])
        .expect("a width-correct vector is accepted");
}
