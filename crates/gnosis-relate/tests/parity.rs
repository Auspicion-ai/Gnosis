//! Phase 1 (D-4) parity: the document-shaped adapter against the landed store.
//!
//! Two stores, one fixture, the same questions. The assertions are
//! **rank/field parity**, not score parity: tantivy and the landed BM25 have
//! different analyzers, and relate's cosine is reported on its own scale.

use std::collections::BTreeSet;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use gnosis::{
    CreateDocumentRequest, DerivedIndexes, DocState, DocumentId, Edge, EdgeKind, EmbeddingProvider,
    EngineState, FieldType, FirstPassOptions, Graph, LexicalIndex, ListDocumentsFilter, Node,
    NodeId, NodeKind, QueryMode, RagQueryOptions, RagStore, Store, StoreError,
    UpdateDocumentRequest, VectorIndex, WikiId,
};
use gnosis_relate::RelateStore;

const DIM: usize = 4;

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

/// One deterministic embedding per node id, shared by both stores.
fn vec_for(id: &str) -> Vec<f32> {
    let second = match id {
        "a1" | "b1" => 0.0,
        "a2" | "b2" => 0.1,
        "a3" => 0.2,
        "a4" => 0.3,
        "a5" => 0.4,
        _ => 0.0,
    };
    vec![1.0, second, 0.0, 0.0]
}

struct Fixture {
    wiki_a: WikiId,
    doc_a1: DocumentId,
    doc_a2: DocumentId,
    wiki_b: WikiId,
    doc_b1: DocumentId,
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

fn edges(doc: &DocumentId, first: &str, last: &str) -> Vec<Edge> {
    vec![
        Edge {
            source: (doc.clone(), NodeId("ROOT".into())),
            target: (doc.clone(), NodeId(first.into())),
            kind: EdgeKind::DocHead,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
        Edge {
            source: (doc.clone(), NodeId(last.into())),
            target: (doc.clone(), NodeId("END".into())),
            kind: EdgeKind::DocEnd,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
    ]
}

async fn seed_gnosis() -> (Store, Fixture) {
    let store = Store::new();
    let w_a = store.create_wiki("geology-a").await.expect("wiki a");
    let d1 = store
        .create_document(
            &w_a.wiki_id,
            CreateDocumentRequest {
                title: "Minerals".into(),
                tags: Some(vec!["rocks".into()]),
                author: Some("ada".into()),
            },
        )
        .await
        .expect("doc a1");
    let d2 = store
        .create_document(
            &w_a.wiki_id,
            CreateDocumentRequest {
                title: "Field notes".into(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc a2");
    let nodes_a = vec![
        node(&d1.document_id, "a1", "quartz crystal lattice"),
        node(&d1.document_id, "a2", "granite feldspar mineral"),
        node(&d1.document_id, "a3", "basalt column formation"),
        node(&d2.document_id, "a4", "quartz vein geology"),
        node(&d2.document_id, "a5", "obsidian glass texture"),
    ];
    for (doc, ids) in [
        (&d1.document_id, ("a1", "a3")),
        (&d2.document_id, ("a4", "a5")),
    ] {
        let subset: Vec<Node> = nodes_a
            .iter()
            .filter(|n| &n.document_id == doc)
            .cloned()
            .collect();
        store
            .update_document(
                doc,
                UpdateDocumentRequest {
                    base_revision: 0,
                    graph: Graph {
                        nodes: subset,
                        edges: edges(doc, ids.0, ids.1),
                    },
                    title: None,
                    tags: None,
                },
            )
            .await
            .expect("update a");
    }

    let w_b = store.create_wiki("geology-b").await.expect("wiki b");
    let b1 = store
        .create_document(
            &w_b.wiki_id,
            CreateDocumentRequest {
                title: "Desert".into(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc b1");
    let nodes_b = vec![
        node(&b1.document_id, "b1", "quartz sandstone desert"),
        node(&b1.document_id, "b2", "limestone cave system"),
    ];
    store
        .update_document(
            &b1.document_id,
            UpdateDocumentRequest {
                base_revision: 0,
                graph: Graph {
                    nodes: nodes_b.clone(),
                    edges: edges(&b1.document_id, "b1", "b2"),
                },
                title: None,
                tags: None,
            },
        )
        .await
        .expect("update b");

    // Seed the derived vector index exactly as the boot would build it.
    let mut idx = VectorIndex::default();
    for n in nodes_a.iter().chain(nodes_b.iter()) {
        idx.entries.insert(
            (n.document_id.clone(), n.node_id.clone(), FieldType::Full),
            vec_for(&n.node_id.0),
        );
    }
    store.swap_snapshot(DerivedIndexes {
        lexical: Some(LexicalIndex { built: true }),
        vectors: Some(idx),
        epoch: store.epoch(),
    });
    store.set_engine_state(EngineState::Ready);
    store.set_embedding_provider(Arc::new(FixedProvider(vec![1.0, 0.31, 0.0, 0.0])));

    (
        store,
        Fixture {
            wiki_a: w_a.wiki_id,
            doc_a1: d1.document_id,
            doc_a2: d2.document_id,
            wiki_b: w_b.wiki_id,
            doc_b1: b1.document_id,
        },
    )
}

fn seed_adapter() -> (RelateStore, Fixture) {
    let store = RelateStore::open_memory(DIM).expect("adapter");
    let w_a = store.create_wiki("geology-a").expect("wiki a");
    let d1 = store
        .create_document(
            &w_a.wiki_id,
            "Minerals",
            &["rocks".to_string()],
            Some("ada"),
        )
        .expect("doc a1");
    let d2 = store
        .create_document(&w_a.wiki_id, "Field notes", &[], None)
        .expect("doc a2");
    let nodes_a = vec![
        node(&d1.document_id, "a1", "quartz crystal lattice"),
        node(&d1.document_id, "a2", "granite feldspar mineral"),
        node(&d1.document_id, "a3", "basalt column formation"),
        node(&d2.document_id, "a4", "quartz vein geology"),
        node(&d2.document_id, "a5", "obsidian glass texture"),
    ];
    let vecs = |doc: &DocumentId| -> Vec<(NodeId, Vec<f32>)> {
        nodes_a
            .iter()
            .filter(|n| &n.document_id == doc)
            .enumerate()
            .map(|(_, n)| (n.node_id.clone(), vec_for(&n.node_id.0)))
            .collect()
    };
    for (doc, ids) in [
        (&d1.document_id, ("a1", "a3")),
        (&d2.document_id, ("a4", "a5")),
    ] {
        let subset: Vec<Node> = nodes_a
            .iter()
            .filter(|n| &n.document_id == doc)
            .cloned()
            .collect();
        store
            .update_document(
                doc,
                &Graph {
                    nodes: subset,
                    edges: edges(doc, ids.0, ids.1),
                },
                &vecs(doc),
                0,
            )
            .expect("update a");
    }

    let w_b = store.create_wiki("geology-b").expect("wiki b");
    let b1 = store
        .create_document(&w_b.wiki_id, "Desert", &[], None)
        .expect("doc b1");
    let nodes_b = vec![
        node(&b1.document_id, "b1", "quartz sandstone desert"),
        node(&b1.document_id, "b2", "limestone cave system"),
    ];
    store
        .update_document(
            &b1.document_id,
            &Graph {
                nodes: nodes_b.clone(),
                edges: edges(&b1.document_id, "b1", "b2"),
            },
            &nodes_b
                .iter()
                .map(|n| (n.node_id.clone(), vec_for(&n.node_id.0)))
                .collect::<Vec<_>>(),
            0,
        )
        .expect("update b");

    (
        store,
        Fixture {
            wiki_a: w_a.wiki_id,
            doc_a1: d1.document_id,
            doc_a2: d2.document_id,
            wiki_b: w_b.wiki_id,
            doc_b1: b1.document_id,
        },
    )
}

fn ids(items: &[gnosis::RagResultItem]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
        .collect()
}

#[tokio::test]
async fn document_and_wiki_fields_match() {
    let (g, gf) = seed_gnosis().await;
    let (r, rf) = seed_adapter();

    assert_eq!(gf.wiki_a, rf.wiki_a);
    assert_eq!(gf.doc_a1, rf.doc_a1);
    assert_eq!(gf.doc_a2, rf.doc_a2);
    assert_eq!(gf.wiki_b, rf.wiki_b);
    assert_eq!(gf.doc_b1, rf.doc_b1);
    assert_eq!(
        g.get_document(&gf.doc_b1).await.expect("g b1").document_id,
        r.get_document(&rf.doc_b1)
            .expect("r b1")
            .expect("present")
            .document_id
    );

    let gd = g.get_document(&gf.doc_a1).await.expect("g doc");
    let rd = r.get_document(&rf.doc_a1).expect("r doc").expect("present");
    assert_eq!(gd.document_id, rd.document_id);
    assert_eq!(gd.wiki_id, rd.wiki_id);
    assert_eq!(gd.revision, rd.revision);
    assert_eq!(gd.state, DocState::Draft);
    assert_eq!(gd.state, rd.state);
    assert_eq!(gd.title, rd.title);
    assert_eq!(gd.tags, rd.tags);
    assert_eq!(gd.author, rd.author);
    assert_eq!(
        gd.graph
            .nodes
            .iter()
            .map(|n| n.node_id.0.clone())
            .collect::<Vec<_>>(),
        rd.graph
            .nodes
            .iter()
            .map(|n| n.node_id.0.clone())
            .collect::<Vec<_>>()
    );

    let gl = g
        .list_documents(&gf.wiki_a, &ListDocumentsFilter::default())
        .await
        .expect("g list");
    let rl = r.list_documents(&rf.wiki_a).expect("r list");
    assert_eq!(gl.items.len(), rl.len());
    for (a, b) in gl.items.iter().zip(rl.iter()) {
        assert_eq!(a.document_id, b.document_id);
        assert_eq!(a.title, b.title);
        assert_eq!(a.state, b.state);
        assert_eq!(a.revision, b.revision);
    }
}

#[tokio::test]
async fn lexical_topk_is_rank_parity_and_wiki_scoped() {
    let (g, gf) = seed_gnosis().await;
    let (r, rf) = seed_adapter();

    for q in ["quartz", "granite", "crystal", "obsidian"] {
        let gh = g.bm25_search(&gf.wiki_a, q, 5).await.expect("g bm25");
        let rh = r.bm25(&rf.wiki_a, q, 5).expect("r bm25");
        assert_eq!(
            ids(&gh).first(),
            ids(&rh).first(),
            "top-1 differs for {q}: g={:?} r={:?}",
            ids(&gh),
            ids(&rh)
        );
        let gs: BTreeSet<_> = ids(&gh).into_iter().collect();
        let rs: BTreeSet<_> = ids(&rh).into_iter().collect();
        assert_eq!(gs, rs, "top-k set differs for {q}");
    }

    // The other wiki's quartz is not visible from wiki A.
    let rh = r.bm25(&rf.wiki_a, "sandstone", 5).expect("r bm25");
    assert!(rh.is_empty(), "cross-wiki leak: {rh:?}");
}

#[tokio::test]
async fn vector_topk_matches_the_landed_engine() {
    let (g, gf) = seed_gnosis().await;
    let (r, rf) = seed_adapter();
    let qv = vec![1.0f32, 0.31, 0.0, 0.0];
    let provider = FixedProvider(qv.clone());

    let gh = g
        .vector_search(
            &gf.wiki_a,
            "ignored",
            5,
            &provider,
            &FirstPassOptions {
                binary_first_pass: false,
                binary_candidate_pool: 50,
            },
        )
        .await
        .expect("g vector");
    let rh = r.vector(&rf.wiki_a, &qv, 5).expect("r vector");
    assert_eq!(ids(&gh), ids(&rh));
}

#[tokio::test]
async fn hybrid_order_matches_the_landed_query() {
    let (g, gf) = seed_gnosis().await;
    let (r, rf) = seed_adapter();
    let qv = vec![1.0f32, 0.31, 0.0, 0.0];

    let mut options = RagQueryOptions::default();
    options.wiki_id = Some(gf.wiki_a.clone());
    options.top_k = Some(4);
    options.mode = Some(QueryMode::Hybrid);
    let gq = g.rag_query("quartz", &options).await.expect("g hybrid");

    let fused = r.hybrid(&rf.wiki_a, "quartz", &qv, 4).expect("r hybrid");
    let gids: Vec<(String, String)> = gq
        .results
        .iter()
        .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
        .collect();
    let rids: Vec<(String, String)> = fused.into_iter().map(|(d, n)| (d.0, n.0)).collect();
    assert_eq!(gids, rids);
}
