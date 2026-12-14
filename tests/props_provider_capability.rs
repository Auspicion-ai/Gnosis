//! U13b — the provider-capability layer's property register (`P-IM-53`,
//! `P-IM-54`, `P-SM-16`, `P-TP-14`) and its **fourth budget witness**.
//!
//! The register's rows are the gate-1 record's (`docs/specs/provider-capability-spec.md`
//! §4). Each row is deterministic (a pinned seed), black-box observable through
//! the public surface, and **TRUE of the green implementation**. Caps are
//! `[40, 40, 36, 30]` (Σ **146 ≤ 400**); the executed counts are this layer's
//! own readings and are pinned as literals below.
//!
//! The rows deliberately do **not** inspect query-time ties for degeneracy: a
//! legitimately tied result set is a valid answer (`P-TP-14`), not a capability
//! failure.

#![allow(clippy::all)]

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use gnosis::relate::{binary_signature, RelateStore, SpikeError};
use gnosis::{
    provider_capability, CreateDocumentRequest, DocumentId, Edge, EdgeKind, EmbeddingProvider,
    EngineState, FirstPassOptions, Graph, Node, NodeId, NodeKind, ProviderCapability, QueryMode,
    RagQueryOptions, Store, StoreError, UpdateDocumentRequest, WikiId,
};

// ---------------------------------------------------------------------------
// §The pinned seed and the four row ids/tags/strata
// ---------------------------------------------------------------------------

/// The layer's pinned seed (printed by the budget witness, never re-derived).
const U13B_SEED: u64 = 0x5531_3342_5043_4150; // "U13BPCAP"

const U13PIM53: u64 = 0x5531_3350_494D_3533; // "U13PIM53"
const U13PIM54: u64 = 0x5531_3350_494D_3534; // "U13PIM54"
const U13PSM16: u64 = 0x5531_3350_534D_3136; // "U13PSM16"
const U13PTP14: u64 = 0x5531_3350_5450_3134; // "U13PTP14"

const U13B_STRAT_IDS: [&str; 4] = [
    "strat:width-law",
    "strat:usability-law",
    "strat:capability-status",
    "strat:capability-positive",
];

// Caps (the gate-1 record §4's literals).
const B_IM53: u32 = 40;
const B_IM54: u32 = 40;
const B_SM16: u32 = 36;
const B_TP14: u32 = 30;
const U13B_CAP_TOTAL: u32 = 146;

// Executed counts — this layer's own readings, re-confirmed at greens.
const U13B_EXECUTED_IM53: u32 = 24;
const U13B_EXECUTED_IM54: u32 = 16;
const U13B_EXECUTED_SM16: u32 = 12;
const U13B_EXECUTED_TP14: u32 = 5;
const U13B_EXECUTED_TOTAL: u32 = 57;

// ---------------------------------------------------------------------------
// Stubs / fixtures
// ---------------------------------------------------------------------------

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

async fn seed_doc(store: &Store, wiki: &WikiId, nodes: &[(&str, &str)]) -> DocumentId {
    let doc = store
        .create_document(
            wiki,
            CreateDocumentRequest {
                title: "t".to_string(),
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

fn spike_unavailable<T: std::fmt::Debug>(r: Result<T, SpikeError>) -> bool {
    matches!(r, Err(SpikeError::Store(StoreError::EmbeddingUnavailable)))
}

fn unavailable<T: std::fmt::Debug>(r: Result<T, StoreError>) -> bool {
    matches!(r, Err(StoreError::EmbeddingUnavailable))
}

/// D-41: R-1's width mismatch is the distinct `EmbeddingDimensionMismatch`
/// (`embedding_dimension_mismatch`, 503); R-2's unusable class stays
/// `EmbeddingUnavailable`.
fn spike_dimension_mismatch<T: std::fmt::Debug>(r: Result<T, SpikeError>) -> bool {
    matches!(
        r,
        Err(SpikeError::Store(
            StoreError::EmbeddingDimensionMismatch { .. }
        ))
    )
}

fn dimension_mismatch<T: std::fmt::Debug>(r: Result<T, StoreError>) -> bool {
    matches!(r, Err(StoreError::EmbeddingDimensionMismatch { .. }))
}

fn vector_opts(wiki: &WikiId) -> RagQueryOptions {
    RagQueryOptions {
        wiki_id: Some(wiki.clone()),
        mode: Some(QueryMode::Vector),
        top_k: Some(5),
        ..Default::default()
    }
}

fn hybrid_opts(wiki: &WikiId) -> RagQueryOptions {
    RagQueryOptions {
        mode: Some(QueryMode::Hybrid),
        ..vector_opts(wiki)
    }
}

fn binary_opts(wiki: &WikiId) -> RagQueryOptions {
    RagQueryOptions {
        binary_first_pass: Some(true),
        binary_candidate_pool: Some(10),
        ..vector_opts(wiki)
    }
}

/// One in-memory adapter at `width` with one seeded, embedded node.
fn raw_fixture(width: usize) -> (RelateStore, DocumentId) {
    let store = RelateStore::open_memory(width).expect("store");
    let wiki = store.create_wiki("w").expect("wiki").wiki_id;
    let doc = store
        .create_document(&wiki, "t", &[], None)
        .expect("doc")
        .document_id;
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
    let mut good = vec![0.0f32; width];
    good[0] = 1.0;
    store
        .set_node_embedding(&doc, &nid("n1"), &good)
        .expect("seed");
    (store, doc)
}

// ---------------------------------------------------------------------------
// P-IM-53 — the width law (2 widths × 3 bad shapes × 4 arms = 24)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn p_im_53_width_law() {
    let mut cases = 0u32;
    for width in [4usize, 8] {
        for shape in 0..3 {
            let bad = match shape {
                0 => vec![1.0f32; width - 1],
                1 => vec![1.0f32; width + 1],
                _ => Vec::new(),
            };

            // Arm 1 — the typed write.
            let (raw, doc) = raw_fixture(width);
            let sig_before = raw
                .binary_signature_of(&doc, &nid("n1"))
                .expect("sig")
                .expect("present");
            assert!(
                spike_dimension_mismatch(raw.set_node_embedding(&doc, &nid("n1"), &bad)),
                "P-IM-53 write arm: width {width}, shape {shape} is the named mismatch"
            );
            assert_eq!(
                raw.binary_signature_of(&doc, &nid("n1"))
                    .expect("sig")
                    .expect("present"),
                sig_before,
                "P-IM-53: a rejected write leaves the embedding unchanged"
            );
            cases += 1;

            // Arms 2–4 — the query planner's three paths.
            let store = Store::open_memory(width).expect("store");
            let wiki = store.create_wiki("w").await.expect("wiki").wiki_id;
            let doc = seed_doc(&store, &wiki, &[("n1", "quartz")]).await;
            let mut good = vec![0.0f32; width];
            good[0] = 1.0;
            store
                .set_node_embedding(&doc, &nid("n1"), &good)
                .expect("seed");
            store.set_engine_state(EngineState::Ready);
            store.set_embedding_provider(Arc::new(FixedProvider(bad.clone())));

            assert!(
                dimension_mismatch(store.rag_query("quartz", &vector_opts(&wiki)).await),
                "P-IM-53 mode=vector: width {width}, shape {shape}"
            );
            cases += 1;
            assert!(
                dimension_mismatch(store.rag_query("quartz", &hybrid_opts(&wiki)).await),
                "P-IM-53 mode=hybrid: width {width}, shape {shape}"
            );
            cases += 1;
            assert!(
                dimension_mismatch(store.rag_query("quartz", &binary_opts(&wiki)).await),
                "P-IM-53 binaryFirstPass (never an empty Ok): width {width}, shape {shape}"
            );
            cases += 1;

            // Arm 5 (counted in the same shape's 4 arms? No — the façade's
            // embed site is a distinct entry point; count it once per width.)
            if shape == 0 {
                let err = store
                    .vector_search(
                        &wiki,
                        "quartz",
                        5,
                        &FixedProvider(bad.clone()),
                        &FirstPassOptions {
                            binary_first_pass: true,
                            binary_candidate_pool: 10,
                        },
                    )
                    .await
                    .expect_err("wrong width is an error");
                assert!(matches!(
                    err,
                    StoreError::EmbeddingDimensionMismatch { stored, provider }
                        if stored == width && provider == width - 1
                ));
            }
        }
    }
    assert_eq!(
        cases, U13B_EXECUTED_IM53,
        "P-IM-53 executed {cases} cases, pinned {U13B_EXECUTED_IM53}"
    );
}

// ---------------------------------------------------------------------------
// P-IM-54 — the usability law (4 bad vectors × 4 arms = 16)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn p_im_54_usability_law() {
    let width = 4;
    let mut cases = 0u32;
    let bad_vectors = [
        vec![0.0f32, 0.0, 0.0, 0.0],
        vec![f32::NAN, 1.0, 0.0, 0.0],
        vec![f32::INFINITY, 1.0, 0.0, 0.0],
        vec![f32::NEG_INFINITY, 1.0, 0.0, 0.0],
    ];
    for bad in &bad_vectors {
        // Write arm.
        let (raw, doc) = raw_fixture(width);
        assert!(
            spike_unavailable(raw.set_node_embedding(&doc, &nid("n1"), bad)),
            "P-IM-54 write arm: {bad:?}"
        );
        cases += 1;

        // Query arms: vector, hybrid, binaryFirstPass.
        let store = Store::open_memory(width).expect("store");
        let wiki = store.create_wiki("w").await.expect("wiki").wiki_id;
        let doc = seed_doc(&store, &wiki, &[("n1", "quartz")]).await;
        store
            .set_node_embedding(&doc, &nid("n1"), &[1.0, 0.0, 0.0, 0.0])
            .expect("seed");
        store.set_engine_state(EngineState::Ready);
        store.set_embedding_provider(Arc::new(FixedProvider(bad.clone())));
        assert!(unavailable(
            store.rag_query("quartz", &vector_opts(&wiki)).await
        ));
        cases += 1;
        assert!(unavailable(
            store.rag_query("quartz", &hybrid_opts(&wiki)).await
        ));
        cases += 1;
        assert!(unavailable(
            store.rag_query("quartz", &binary_opts(&wiki)).await
        ));
        cases += 1;
    }

    // The acceptance half: a finite, non-zero, width-correct vector is stored
    // verbatim (its derived signature is the pure function of the coordinates).
    let (raw, doc) = raw_fixture(width);
    let good = [0.25f32, -0.5, 0.75, 0.125];
    raw.set_node_embedding(&doc, &nid("n1"), &good)
        .expect("accept");
    assert_eq!(
        raw.binary_signature_of(&doc, &nid("n1")).expect("sig"),
        Some(binary_signature(&good)),
        "P-IM-54: the accepted coordinates are the provider's"
    );

    assert_eq!(
        cases, U13B_EXECUTED_IM54,
        "P-IM-54 executed {cases} cases, pinned {U13B_EXECUTED_IM54}"
    );
}

// ---------------------------------------------------------------------------
// P-SM-16 — no green over an unusable provider (8 status fields + 4 refusals)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn p_sm_16_no_green_over_an_unusable_provider() {
    let store = Store::open_memory(4).expect("store");
    let wiki = store.create_wiki("w").await.expect("wiki").wiki_id;
    store.set_embedding_provider(Arc::new(TextProvider));
    store.set_status_unusable(true);
    let status = store.get_engine_status().await;

    let mut cases = 0u32;
    // (1) the eight shape terms.
    assert_eq!(status.state, EngineState::Degraded);
    cases += 1;
    assert!(!status.subsystems.vector, "never vector:true");
    cases += 1;
    assert!(status.subsystems.embedding, "the provider IS wired");
    cases += 1;
    assert!(status.subsystems.store && status.subsystems.graph && status.subsystems.lexical);
    cases += 1;
    assert!(!status.subsystems.reranker);
    cases += 1;
    assert_eq!(
        status.last_error.as_deref(),
        Some("the configured embedding provider cannot produce usable embeddings")
    );
    cases += 1;
    assert_eq!(status.durability, "in-memory");
    cases += 1;
    assert_ne!(status.state, EngineState::Ready);
    cases += 1;

    // (4) the served refusals: flat/vector/hybrid refuse; graph stays available.
    for mode in [QueryMode::Flat, QueryMode::Vector, QueryMode::Hybrid] {
        let err = store
            .rag_query(
                "q",
                &RagQueryOptions {
                    wiki_id: Some(wiki.clone()),
                    mode: Some(mode),
                    ..Default::default()
                },
            )
            .await
            .expect_err("a Degraded engine refuses every non-graph mode");
        assert!(matches!(err, StoreError::EngineUnavailable));
        cases += 1;
    }
    assert!(store
        .rag_query(
            "q",
            &RagQueryOptions {
                wiki_id: Some(wiki),
                mode: Some(QueryMode::Graph),
                ..Default::default()
            },
        )
        .await
        .is_ok());
    cases += 1;

    // The Unreachable cause keeps its own sentence (unchanged).
    let other = Store::open_memory(4).expect("store");
    other.set_embedding_provider(Arc::new(TextProvider));
    other.set_status_degraded(true);
    assert_eq!(
        other.get_engine_status().await.last_error.as_deref(),
        Some("the configured embedding provider is unreachable")
    );

    assert_eq!(
        cases, U13B_EXECUTED_SM16,
        "P-SM-16 executed {cases} cases, pinned {U13B_EXECUTED_SM16}"
    );
}

// ---------------------------------------------------------------------------
// P-TP-14 — the positive control / no false rejection (5 cases)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn p_tp_14_positive_control() {
    let mut cases = 0u32;

    // (1) the probe accepts a discriminating provider.
    assert_eq!(
        provider_capability(&TextProvider, 4).await,
        ProviderCapability::Usable
    );
    cases += 1;

    // (2) a width-correct, non-zero, discriminating provider is Ready+vector.
    let store = Store::open_memory(4).expect("store");
    let wiki = store.create_wiki("w").await.expect("wiki").wiki_id;
    let doc = seed_doc(&store, &wiki, &[("a", "alpha"), ("b", "beta")]).await;
    store
        .set_node_embedding(&doc, &nid("a"), &[1.0, 0.0, 0.0, 0.0])
        .expect("a");
    store
        .set_node_embedding(&doc, &nid("b"), &[0.0, 1.0, 0.0, 0.0])
        .expect("b");
    store.set_embedding_provider(Arc::new(TextProvider));
    store.set_engine_state(EngineState::Ready);
    let status = store.get_engine_status().await;
    assert_eq!(status.state, EngineState::Ready);
    assert!(status.subsystems.vector);
    cases += 1;

    // (3) the hit set follows the query text (two texts, two different sets).
    let alpha = store
        .rag_query("alpha", &vector_opts(&wiki))
        .await
        .expect("alpha");
    let beta = store
        .rag_query("beta", &vector_opts(&wiki))
        .await
        .expect("beta");
    assert_eq!(
        alpha.results.first().map(|r| r.node_id.0.as_str()),
        Some("a")
    );
    assert_eq!(
        beta.results.first().map(|r| r.node_id.0.as_str()),
        Some("b")
    );
    assert_ne!(alpha.results, beta.results);
    cases += 1;

    // (4) legitimate ties are never rejected: two identical embeddings return
    // both rows.
    store
        .set_node_embedding(&doc, &nid("b"), &[1.0, 0.0, 0.0, 0.0])
        .expect("tie");
    let tied = store
        .rag_query("alpha", &vector_opts(&wiki))
        .await
        .expect("legitimate ties are a valid answer");
    assert_eq!(
        tied.results
            .iter()
            .map(|r| r.node_id.0.as_str())
            .collect::<Vec<_>>(),
        vec!["a", "b"]
    );
    cases += 1;

    // (5) the probe still costs exactly two embeds on the positive path is
    // witnessed in `tests/provider_capability.rs`; here the verbatim acceptance
    // of a usable vector closes the no-false-rejection row.
    let (raw, doc) = raw_fixture(4);
    let v = [0.5f32, 0.5, 0.5, 0.5];
    raw.set_node_embedding(&doc, &nid("n1"), &v)
        .expect("accept");
    assert_eq!(
        raw.binary_signature_of(&doc, &nid("n1")).expect("sig"),
        Some(binary_signature(&v))
    );
    cases += 1;

    assert_eq!(
        cases, U13B_EXECUTED_TP14,
        "P-TP-14 executed {cases} cases, pinned {U13B_EXECUTED_TP14}"
    );
}

// ---------------------------------------------------------------------------
// The fourth budget witness (§C-7)
// ---------------------------------------------------------------------------

#[test]
fn provider_capability_layer_budget_discipline() {
    println!("[U13B-LAYER] pinned seed {U13B_SEED:#x}");

    let rows: [(&str, u64, u32, u32, &str); 4] = [
        (
            "P-IM-53",
            U13PIM53,
            B_IM53,
            U13B_EXECUTED_IM53,
            U13B_STRAT_IDS[0],
        ),
        (
            "P-IM-54",
            U13PIM54,
            B_IM54,
            U13B_EXECUTED_IM54,
            U13B_STRAT_IDS[1],
        ),
        (
            "P-SM-16",
            U13PSM16,
            B_SM16,
            U13B_EXECUTED_SM16,
            U13B_STRAT_IDS[2],
        ),
        (
            "P-TP-14",
            U13PTP14,
            B_TP14,
            U13B_EXECUTED_TP14,
            U13B_STRAT_IDS[3],
        ),
    ];

    assert!(rows.len() <= 8, "a layer carries at most 8 rows");
    assert_eq!(rows.len(), 4);

    let mut cap_total = 0u32;
    let mut executed_total = 0u32;
    for (id, tag, cap, executed, strat) in rows {
        println!("[U13B-LAYER] {id} tag {tag:#x} cap {cap} executed {executed} {strat}");
        assert!(cap <= 100, "{id}: a row cap is at most 100");
        assert!(executed > 0, "{id}: the row must execute cases");
        assert!(
            executed <= cap,
            "{id}: executed {executed} exceeds cap {cap}"
        );
        assert_ne!(executed, cap, "{id}: cases must differ from the cap");
        cap_total += cap;
        executed_total += executed;
    }
    assert_eq!(
        cap_total, U13B_CAP_TOTAL,
        "Σ caps must equal the pinned 146"
    );
    assert!(cap_total <= 400, "the per-unit cap is 400");
    assert_eq!(cap_total, B_IM53 + B_IM54 + B_SM16 + B_TP14);
    assert_eq!(
        executed_total, U13B_EXECUTED_TOTAL,
        "the executed Σ must equal the pinned literal (the red run's reading, \
         re-confirmed at greens)"
    );

    // The four strat ids are pairwise distinct.
    for i in 0..U13B_STRAT_IDS.len() {
        for j in (i + 1)..U13B_STRAT_IDS.len() {
            assert_ne!(U13B_STRAT_IDS[i], U13B_STRAT_IDS[j]);
        }
    }
}
