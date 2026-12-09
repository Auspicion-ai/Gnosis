//! U10 / `P-9` — FS-9 (**malformed result**): the engine boundary rejects a
//! non-finite `RagResultItem.score` (FS-9/§11 `EngineError`, 502 /
//! `engine_error`) instead of letting `encode_result`'s `expect` panic on the
//! request path.
//!
//! ## How a non-finite score is produced here
//!
//! The typed setter (`set_node_embedding` → relate's `vector(..., FLOAT32)`)
//! **rejects** `NaN`/`±inf` coordinates at the relate boundary (relate 2e1b4ad,
//! `VectorCoordKind::coerce` → `CoordError::NonFinite`); the first test pins
//! that fact. But the similarity kernel's zero-norm guard is the *exact*
//! `all(|v| v == 0.0)` test, so a **finite** coordinate whose square underflows
//! (or overflows) yields a non-finite cosine:
//!
//! - stored `[1e-320, 0.0]`, query `[1.0, 0.0]` → `1e-320 / (1.0 * 0.0)` = `+inf`;
//! - stored `[-1e-320, 0.0]`, query `[1.0, 0.0]` → `-inf`;
//! - stored `[1e308, 1e308]`, query `[1.0, 1.0]` → `inf / inf` = `NaN`.
//!
//! These are exactly the "a unit that can supply a vector component" reachability
//! P-9 names; they are seeded through a raw relate write (the same direct-seed
//! shape `gnosis_eval` had), since the typed setter cannot carry them. The guard
//! under test is the engine's own pre-emission check, so it is exercised through
//! the public `rag_query` / `rag_stream` / wire surfaces.

#![allow(clippy::all)]

use std::future::Future;
use std::pin::Pin;

use futures::StreamExt;
use gnosis::relate::{wire_handle_async, RelateStore, SpikeError};
use gnosis::{
    DocumentId, Edge, EdgeKind, EmbeddingProvider, Envelope, Graph, Node, NodeId, NodeKind,
    QueryMode, RagChunk, RagQueryOptions, StoreError, WikiId,
};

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

fn node(doc: &DocumentId, id: &str, text: &str) -> Node {
    Node {
        document_id: doc.clone(),
        node_id: NodeId(id.into()),
        kind: NodeKind::Content,
        value: Some(text.into()),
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

/// A two-node document (`a1`, `a2`) in one wiki, dimension 2. Neither node has
/// an embedding until the caller seeds one.
fn seed_store() -> (RelateStore, WikiId, DocumentId) {
    let store = RelateStore::open_memory(2).expect("adapter");
    let wiki = store.create_wiki("w").expect("wiki").wiki_id;
    let doc = store.create_document(&wiki, "D", &[], None).expect("doc");
    let graph = Graph {
        nodes: vec![
            node(&doc.document_id, "a1", "quartz crystal lattice"),
            node(&doc.document_id, "a2", "granite feldspar"),
        ],
        edges: vec![
            edge(
                EdgeKind::DocHead,
                (doc.document_id.clone(), NodeId("ROOT".into())),
                (doc.document_id.clone(), NodeId("a1".into())),
            ),
            edge(
                EdgeKind::DocEnd,
                (doc.document_id.clone(), NodeId("a2".into())),
                (doc.document_id.clone(), NodeId("END".into())),
            ),
        ],
    };
    store
        .update_document(&doc.document_id, &graph, &[], 0)
        .expect("graph");
    (store, wiki, doc.document_id)
}

/// Seed a node's embedding as a raw relate property list — the direct-seed shape
/// that can carry a coordinate the typed setter rejects (see the module docs).
fn seed_raw_embedding(store: &RelateStore, doc: &DocumentId, id: &str, floats: &str) {
    let mut c = store.engine().connection().expect("relate connection");
    c.query(&format!(
        "MATCH (n:N {{doc_id: '{doc_id}', node_id: '{node}'}}) SET n.embedding = [{floats}]",
        doc_id = doc.0,
        node = id,
    ))
    .expect("raw embedding seed");
}

fn vector_options(wiki: &WikiId) -> RagQueryOptions {
    RagQueryOptions {
        wiki_id: Some(wiki.clone()),
        top_k: Some(5),
        mode: Some(QueryMode::Vector),
        ..Default::default()
    }
}

fn engine_error(err: SpikeError) -> StoreError {
    match err {
        SpikeError::Store(e) => e,
        other => panic!("expected a mapped StoreError, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// The relate boundary rejects non-finite *typed* embeddings
// ---------------------------------------------------------------------------

/// `set_node_embedding` cannot seed `NaN`/`±inf`: relate's FLOAT32 coercion
/// rejects a non-finite coordinate, so the typed path never reaches the score
/// producers with one. (This is why the guard below is driven by the finite
/// underflow/overflow producer instead.)
#[test]
fn set_node_embedding_rejects_non_finite_vectors() {
    let (store, _w, doc) = seed_store();
    for bad in [
        vec![f32::NAN, 0.0],
        vec![f32::INFINITY, 0.0],
        vec![f32::NEG_INFINITY, 0.0],
    ] {
        assert!(
            store
                .set_node_embedding(&doc, &NodeId("a2".into()), &bad)
                .is_err(),
            "relate must reject a non-finite typed embedding: {bad:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// The engine guard — FS-9 across the result surfaces
// ---------------------------------------------------------------------------

/// `+inf` cosine (zero-norm underflow) → `rag_query` returns the mapped
/// malformed-result class, never a panic.
#[tokio::test]
async fn rag_query_rejects_infinite_score() {
    let (store, wiki, doc) = seed_store();
    seed_raw_embedding(&store, &doc, "a2", "1e-320, 0.0");

    let err = store
        .rag_query(
            "quartz",
            &vector_options(&wiki),
            Some(&FixedProvider(vec![1.0, 0.0])),
        )
        .await
        .expect_err("a non-finite score must be rejected");
    assert_eq!(engine_error(err), StoreError::EngineError);
}

/// `-inf` cosine → the same mapped class.
#[tokio::test]
async fn rag_query_rejects_negative_infinite_score() {
    let (store, wiki, doc) = seed_store();
    seed_raw_embedding(&store, &doc, "a2", "-1e-320, 0.0");

    let err = store
        .rag_query(
            "quartz",
            &vector_options(&wiki),
            Some(&FixedProvider(vec![1.0, 0.0])),
        )
        .await
        .expect_err("a non-finite score must be rejected");
    assert_eq!(engine_error(err), StoreError::EngineError);
}

/// `NaN` cosine (dot and norm both overflow to `inf`) → the same mapped class.
#[tokio::test]
async fn rag_query_rejects_nan_score() {
    let (store, wiki, doc) = seed_store();
    seed_raw_embedding(&store, &doc, "a2", "1e308, 1e308");

    let err = store
        .rag_query(
            "quartz",
            &vector_options(&wiki),
            Some(&FixedProvider(vec![1.0, 1.0])),
        )
        .await
        .expect_err("a NaN score must be rejected");
    assert_eq!(engine_error(err), StoreError::EngineError);
}

/// The stream emits an `Error` chunk with the mapped class (then `Done`) — never
/// a partially-emitted `Result` and never a panic.
#[tokio::test]
async fn rag_stream_emits_error_chunk_for_non_finite_score() {
    let (store, wiki, doc) = seed_store();
    seed_raw_embedding(&store, &doc, "a2", "1e-320, 0.0");

    let mut stream = store
        .rag_stream(
            "quartz",
            &vector_options(&wiki),
            Some(&FixedProvider(vec![1.0, 0.0])),
        )
        .await
        .expect("the stream itself opens; the failure is a chunk");
    let first = stream.next().await.expect("an error chunk");
    assert_eq!(first, RagChunk::Error(StoreError::EngineError));
    let second = stream.next().await.expect("the done chunk");
    assert_eq!(second, RagChunk::Done);
    assert!(stream.next().await.is_none());
}

/// The wire path returns the §11 mapping (502 / `engine_error`), not a 500 and
/// not a panic.
#[tokio::test]
async fn wire_rag_query_returns_mapped_status_for_non_finite_score() {
    let (store, wiki, doc) = seed_store();
    seed_raw_embedding(&store, &doc, "a2", "1e-320, 0.0");

    let body = serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"query": "quartz", "wikiId": wiki.0, "topK": 5, "mode": "vector"}
    })
    .to_string();
    let resp = wire_handle_async(
        &store,
        "POST",
        "/rag/query",
        &body,
        Some(&FixedProvider(vec![1.0, 0.0])),
    )
    .await;
    assert_eq!(resp.status, 502, "FS-9 maps to 502: {}", resp.body);
    let env = Envelope::from_json(&resp.body).expect("error envelope");
    assert_eq!(env.payload["code"], "engine_error");
}

/// A provider that hands the vector leg a `NaN`/`±inf` query vector is rejected
/// — never a panic and never a 500. **U13b / R-2 (2026-12-09):** the rejection
/// now happens at the provider→ANN boundary, so the named outcome is
/// `EmbeddingUnavailable` (FS-13, **503** / `embedding_unavailable`), not the
/// `EngineError` 502 relate's query-operand check used to produce. The retained
/// claim is the one this test always made: a non-finite provider vector is
/// refused loudly, never silently and never as a 500.
#[tokio::test]
async fn wire_rag_query_maps_non_finite_provider_vector() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let (store, wiki, _doc) = seed_store();
        let body = serde_json::json!({
            "schemaVersion": 1,
            "idFormat": "opaque-string-v1",
            "payload": {"query": "quartz", "wikiId": wiki.0, "topK": 5, "mode": "vector"}
        })
        .to_string();
        let resp = wire_handle_async(
            &store,
            "POST",
            "/rag/query",
            &body,
            Some(&FixedProvider(vec![bad, 0.0])),
        )
        .await;
        assert_eq!(
            resp.status, 503,
            "provider vector {bad} is the named FS-13 outcome: {}",
            resp.body
        );
        let env = Envelope::from_json(&resp.body).expect("error envelope");
        assert_eq!(env.payload["code"], "embedding_unavailable");
    }
}

// ---------------------------------------------------------------------------
// Control: finite scores still return results
// ---------------------------------------------------------------------------

/// A finite embedding keeps the vector leg working: `rag_query` returns the
/// hit with a finite score and a `Result` chunk on the stream.
#[tokio::test]
async fn finite_scores_still_return_results() {
    let (store, wiki, doc) = seed_store();
    store
        .set_node_embedding(&doc, &NodeId("a1".into()), &[1.0, 0.0])
        .expect("finite typed embedding");

    let result = store
        .rag_query(
            "quartz",
            &vector_options(&wiki),
            Some(&FixedProvider(vec![1.0, 0.0])),
        )
        .await
        .expect("finite scores are a valid result");
    assert!(
        !result.results.is_empty(),
        "the vector leg must return the hit"
    );
    assert!(result.results.iter().all(|r| r.score.is_finite()));

    let mut stream = store
        .rag_stream(
            "quartz",
            &vector_options(&wiki),
            Some(&FixedProvider(vec![1.0, 0.0])),
        )
        .await
        .expect("stream");
    let first = stream.next().await.expect("a result chunk");
    assert!(matches!(first, RagChunk::Result(_)), "{first:?}");
    assert_eq!(stream.next().await, Some(RagChunk::Done));
}
