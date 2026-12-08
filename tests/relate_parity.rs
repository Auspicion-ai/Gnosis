//! Phase 1 (D-4) parity: the document-shaped adapter against the landed store.
//!
//! Two stores, one fixture, the same questions. The assertions are
//! **rank/field parity**, not score parity: tantivy and the landed BM25 have
//! different analyzers, and relate's cosine is reported on its own scale.

use std::collections::BTreeSet;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use gnosis::relate::RelateStore;
use gnosis::{
    CreateDocumentRequest, DeclareCommunityOptions, DerivedIndexes, DocState, DocumentId, Edge,
    EdgeKind, EmbeddingProvider, EngineState, FieldType, FirstPassOptions, Graph, LexicalIndex,
    ListDocumentsFilter, ListFactsFilter, Node, NodeId, NodeKind, QueryMode, RagQueryOptions,
    RagStore, ReferenceState, ResolveEntitiesOptions, ResolveOptions, Store, StoreError,
    UpdateDocumentRequest, VectorIndex, WikiId,
};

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
    let nodes_a = [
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
    let nodes_a = [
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
            .map(|n| (n.node_id.clone(), vec_for(&n.node_id.0)))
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
    let rl = r
        .list_documents(&rf.wiki_a, &ListDocumentsFilter::default())
        .expect("r list");
    assert_eq!(gl.items.len(), rl.items.len());
    for (a, b) in gl.items.iter().zip(rl.items.iter()) {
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

    let options = RagQueryOptions {
        wiki_id: Some(gf.wiki_a.clone()),
        top_k: Some(4),
        mode: Some(QueryMode::Hybrid),
        ..Default::default()
    };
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

// ---------------------------------------------------------------------------
// Slice 2: edges, reference states, the publish gate and the report
// ---------------------------------------------------------------------------

struct RefFixture {
    wiki: WikiId,
    source: DocumentId,
    target: DocumentId,
}

fn reference_node(
    doc: &DocumentId,
    id: &str,
    value: Option<&str>,
    target: Option<(DocumentId, NodeId)>,
) -> Node {
    Node {
        document_id: doc.clone(),
        node_id: NodeId(id.into()),
        kind: if target.is_some() {
            NodeKind::Reference
        } else {
            NodeKind::Content
        },
        value: value.map(|v| v.to_string()),
        fact_key: None,
        target,
    }
}

fn ref_without_target(doc: &DocumentId, id: &str) -> Node {
    Node {
        document_id: doc.clone(),
        node_id: NodeId(id.into()),
        kind: NodeKind::Reference,
        value: None,
        fact_key: None,
        target: None,
    }
}

fn reference_graph(
    source: &DocumentId,
    target: &DocumentId,
    snapshot: Option<&str>,
    include_broken: bool,
) -> Graph {
    let mut nodes = vec![
        reference_node(source, "s1", Some("source one"), None),
        reference_node(
            source,
            "r1",
            None,
            Some((target.clone(), NodeId("t1".into()))),
        ),
        reference_node(
            source,
            "r2",
            snapshot,
            Some((target.clone(), NodeId("t1".into()))),
        ),
    ];
    let mut edges = vec![
        Edge {
            source: (source.clone(), NodeId("ROOT".into())),
            target: (source.clone(), NodeId("s1".into())),
            kind: EdgeKind::DocHead,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
        Edge {
            source: (source.clone(), NodeId("r2".into())),
            target: (target.clone(), NodeId("t1".into())),
            kind: EdgeKind::Embed,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
        Edge {
            source: (source.clone(), NodeId("r1".into())),
            target: (target.clone(), NodeId("t1".into())),
            kind: EdgeKind::Link,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
    ];
    if include_broken {
        nodes.push(reference_node(
            source,
            "r3",
            None,
            Some((target.clone(), NodeId("missing".into()))),
        ));
        edges.push(Edge {
            source: (source.clone(), NodeId("r3".into())),
            target: (target.clone(), NodeId("missing".into())),
            kind: EdgeKind::Link,
            state: None,
            cross_wiki: false,
            relation_type: None,
        });
    }
    edges.push(Edge {
        source: (source.clone(), NodeId("s1".into())),
        target: (source.clone(), NodeId("END".into())),
        kind: EdgeKind::DocEnd,
        state: None,
        cross_wiki: false,
        relation_type: None,
    });
    Graph { nodes, edges }
}

async fn seed_ref_gnosis() -> (Store, RefFixture) {
    let store = Store::new();
    let wiki = store.create_wiki("refs").await.expect("wiki");
    let target = store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: "Target".into(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("target doc");
    store
        .update_document(
            &target.document_id,
            UpdateDocumentRequest {
                base_revision: 0,
                graph: Graph {
                    nodes: vec![
                        reference_node(&target.document_id, "t1", Some("canonical v2"), None),
                        reference_node(&target.document_id, "t2", Some("other"), None),
                    ],
                    edges: edges(&target.document_id, "t1", "t2"),
                },
                title: None,
                tags: None,
            },
        )
        .await
        .expect("target update");
    let source = store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: "Source".into(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("source doc");
    store
        .update_document(
            &source.document_id,
            UpdateDocumentRequest {
                base_revision: 0,
                graph: reference_graph(
                    &source.document_id,
                    &target.document_id,
                    Some("canonical v1"),
                    true,
                ),
                title: None,
                tags: None,
            },
        )
        .await
        .expect("source update");
    (
        store,
        RefFixture {
            wiki: wiki.wiki_id,
            source: source.document_id,
            target: target.document_id,
        },
    )
}

fn seed_ref_adapter() -> (RelateStore, RefFixture) {
    let store = RelateStore::open_memory(DIM).expect("adapter");
    let wiki = store.create_wiki("refs").expect("wiki");
    let target = store
        .create_document(&wiki.wiki_id, "Target", &[], None)
        .expect("target doc");
    store
        .update_document(
            &target.document_id,
            &Graph {
                nodes: vec![
                    reference_node(&target.document_id, "t1", Some("canonical v2"), None),
                    reference_node(&target.document_id, "t2", Some("other"), None),
                ],
                edges: edges(&target.document_id, "t1", "t2"),
            },
            &[],
            0,
        )
        .expect("target update");
    let source = store
        .create_document(&wiki.wiki_id, "Source", &[], None)
        .expect("source doc");
    store
        .update_document(
            &source.document_id,
            &reference_graph(
                &source.document_id,
                &target.document_id,
                Some("canonical v1"),
                true,
            ),
            &[],
            0,
        )
        .expect("source update");
    (
        store,
        RefFixture {
            wiki: wiki.wiki_id,
            source: source.document_id,
            target: target.document_id,
        },
    )
}

fn edge_brief(e: &Edge) -> (String, String, String, String, String, Option<String>, bool) {
    (
        e.source.0 .0.clone(),
        e.source.1 .0.clone(),
        e.target.0 .0.clone(),
        e.target.1 .0.clone(),
        format!("{:?}", e.kind),
        e.state.map(|s| format!("{s:?}")),
        e.cross_wiki,
    )
}

#[tokio::test]
async fn reference_edges_and_states_match() {
    let (g, gf) = seed_ref_gnosis().await;
    let (r, rf) = seed_ref_adapter();
    assert_eq!(gf.wiki, rf.wiki);
    assert_eq!(gf.source, rf.source);
    assert_eq!(gf.target, rf.target);

    let gd = g.get_document(&gf.source).await.expect("g source");
    let rd = r
        .get_document(&rf.source)
        .expect("r source")
        .expect("present");
    assert_eq!(
        gd.graph.edges.iter().map(edge_brief).collect::<Vec<_>>(),
        rd.graph.edges.iter().map(edge_brief).collect::<Vec<_>>()
    );
    // The derivation: r1 Resolved, r2 Stale (snapshot != canonical), r3 Broken.
    let states: Vec<(String, Option<String>)> = rd
        .graph
        .edges
        .iter()
        .map(|e| (e.source.1 .0.clone(), e.state.map(|s| format!("{s:?}"))))
        .collect();
    assert!(states.contains(&("r1".into(), Some("Resolved".into()))));
    assert!(states.contains(&("r2".into(), Some("Stale".into()))));
    assert!(states.contains(&("r3".into(), Some("Broken".into()))));

    let gh = g.doc_head_for_document(&gf.source).await.expect("g head");
    let rh = r.doc_head_for_document(&rf.source).expect("r head");
    assert_eq!(gh.node_id, rh.node_id);
}

#[tokio::test]
async fn publish_gate_matches_and_recovers() {
    let (g, gf) = seed_ref_gnosis().await;
    let (r, rf) = seed_ref_adapter();

    let gerr = g
        .publish_document(&gf.source)
        .await
        .expect_err("g must refuse");
    let rerr = r.publish_document(&rf.source).expect_err("r must refuse");
    assert!(matches!(gerr, StoreError::UnresolvedReference));
    assert!(matches!(
        rerr,
        gnosis::relate::SpikeError::Store(StoreError::UnresolvedReference)
    ));

    // Re-sync r2 and drop r3: the same second update on both stores.
    let fixed = reference_graph(&gf.source, &gf.target, Some("canonical v2"), false);
    g.update_document(
        &gf.source,
        UpdateDocumentRequest {
            base_revision: 1,
            graph: fixed.clone(),
            title: None,
            tags: None,
        },
    )
    .await
    .expect("g fix");
    r.update_document(&rf.source, &fixed, &[], 1)
        .expect("r fix");

    let gp = g.publish_document(&gf.source).await.expect("g publish");
    let rp = r.publish_document(&rf.source).expect("r publish");
    assert_eq!(gp.state, DocState::Published);
    assert_eq!(gp.state, rp.state);
    assert_eq!(gp.revision, rp.revision);
}

#[tokio::test]
async fn consistency_report_matches() {
    let (g, gf) = seed_ref_gnosis().await;
    let (r, rf) = seed_ref_adapter();

    let gr = g.get_consistency_report(&gf.wiki).await.expect("g report");
    let rr = r.get_consistency_report(&rf.wiki).expect("r report");
    let brief = |x: &gnosis::ConsistencyReferenceReport| {
        (
            x.document_id.0.clone(),
            x.node_id.0.clone(),
            format!("{:?}", x.kind),
            format!("{:?}", x.state),
            x.target.0 .0.clone(),
            x.target.1 .0.clone(),
            x.cross_wiki,
        )
    };
    let mut gb: Vec<_> = gr.iter().map(brief).collect();
    let mut rb: Vec<_> = rr.iter().map(brief).collect();
    gb.sort();
    rb.sort();
    assert_eq!(gb, rb);
}

// ---------------------------------------------------------------------------
// Slice 3: facts/citations and reference resolution
// ---------------------------------------------------------------------------

fn author_human() -> gnosis::Authorship {
    gnosis::Authorship {
        source: gnosis::AuthorshipSource::Human,
        authority: gnosis::Authority::HumanSenior,
    }
}

type FactBrief = (
    String,
    String,
    String,
    String,
    Vec<(String, String)>,
    String,
    String,
);

fn fact_brief(f: &gnosis::Fact) -> FactBrief {
    (
        f.fact_key.clone(),
        f.value.clone(),
        f.document_id.0.clone(),
        f.node_id.0.clone(),
        f.citations
            .iter()
            .map(|(d, n)| (d.0.clone(), n.0.clone()))
            .collect(),
        format!("{:?}", f.authorship.source),
        format!("{:?}", f.authorship.authority),
    )
}

async fn seed_fact_pair() -> (Store, RelateStore, WikiId, DocumentId) {
    let (g, gf) = seed_gnosis().await;
    let (r, _rf) = seed_adapter();
    (g, r, gf.wiki_a, gf.doc_a1)
}

#[tokio::test]
async fn fact_lifecycle_matches() {
    let (g, r, wiki, doc) = seed_fact_pair().await;
    let citation = (doc.clone(), NodeId("a1".into()));

    let gf = g
        .create_fact(
            &wiki,
            &doc,
            "capital",
            "quartz",
            std::slice::from_ref(&citation),
            &author_human(),
        )
        .await
        .expect("g fact");
    let rf = r
        .create_fact(
            &wiki,
            &doc,
            "capital",
            "quartz",
            std::slice::from_ref(&citation),
            &author_human(),
        )
        .expect("r fact");
    assert_eq!(fact_brief(&gf), fact_brief(&rf));

    // Duplicate key → ConflictError.
    assert!(matches!(
        g.create_fact(
            &wiki,
            &doc,
            "capital",
            "x",
            std::slice::from_ref(&citation),
            &author_human()
        )
        .await
        .expect_err("g duplicate"),
        StoreError::ConflictError
    ));
    assert!(matches!(
        r.create_fact(
            &wiki,
            &doc,
            "capital",
            "x",
            std::slice::from_ref(&citation),
            &author_human()
        )
        .expect_err("r duplicate"),
        gnosis::relate::SpikeError::Store(StoreError::ConflictError)
    ));

    // Minimum-citation invariant.
    assert!(matches!(
        g.create_fact(&wiki, &doc, "other", "x", &[], &author_human())
            .await
            .expect_err("g no citation"),
        StoreError::ValidationError(_)
    ));
    assert!(matches!(
        r.create_fact(&wiki, &doc, "other", "x", &[], &author_human())
            .expect_err("r no citation"),
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));

    // Missing fact.
    assert!(matches!(
        g.get_fact(&wiki, "nope").await.expect_err("g missing"),
        StoreError::DocumentNotFound
    ));
    assert!(matches!(
        r.get_fact(&wiki, "nope").expect_err("r missing"),
        gnosis::relate::SpikeError::Store(StoreError::DocumentNotFound)
    ));

    // List: page 1, size 1.
    let filter = ListFactsFilter {
        state: None,
        page: Some(1),
        page_size: Some(1),
    };
    let gl = g.list_facts(&wiki, &filter).await.expect("g list");
    let rl = r.list_facts(&wiki, &filter).expect("r list");
    assert_eq!(gl.total, rl.total);
    assert_eq!(gl.page, rl.page);
    assert_eq!(gl.page_size, rl.page_size);
    assert_eq!(
        gl.items.iter().map(fact_brief).collect::<Vec<_>>(),
        rl.items.iter().map(fact_brief).collect::<Vec<_>>()
    );
}

#[tokio::test]
async fn update_fact_propagates_stale_to_embeds() {
    let (g, gf) = seed_gnosis().await;
    let (r, _rf) = seed_adapter();
    let wiki = gf.wiki_a.clone();
    let target = gf.doc_a1.clone();
    let citation = (target.clone(), NodeId("a1".into()));
    g.create_fact(
        &wiki,
        &target,
        "cap",
        "v1",
        std::slice::from_ref(&citation),
        &author_human(),
    )
    .await
    .expect("g fact");
    r.create_fact(
        &wiki,
        &target,
        "cap",
        "v1",
        std::slice::from_ref(&citation),
        &author_human(),
    )
    .expect("r fact");

    // A source document with a snapshot embed whose target is the fact location.
    let source_g = g
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: "Embedder".into(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("g src");
    let source_r = r
        .create_document(&wiki, "Embedder", &[], None)
        .expect("r src");
    let fact_loc = (target.clone(), NodeId("fact-cap".into()));
    let make = |doc: &DocumentId| Graph {
        nodes: vec![reference_node(
            doc,
            "e1",
            Some("v1"),
            Some(fact_loc.clone()),
        )],
        edges: vec![
            Edge {
                source: (doc.clone(), NodeId("ROOT".into())),
                target: (doc.clone(), NodeId("e1".into())),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (doc.clone(), NodeId("e1".into())),
                target: fact_loc.clone(),
                kind: EdgeKind::Embed,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (doc.clone(), NodeId("e1".into())),
                target: (doc.clone(), NodeId("END".into())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    };
    g.update_document(
        &source_g.document_id,
        UpdateDocumentRequest {
            base_revision: 0,
            graph: make(&source_g.document_id),
            title: None,
            tags: None,
        },
    )
    .await
    .expect("g src update");
    r.update_document(&source_r.document_id, &make(&source_r.document_id), &[], 0)
        .expect("r src update");

    // A community that incorporates the fact location.
    let members = vec![fact_loc.clone()];
    let copts = DeclareCommunityOptions {
        summary: "fact cluster".into(),
        wiki_id: wiki.clone(),
    };
    let gc = g
        .declare_community(&members, &copts, &author_human())
        .await
        .expect("g comm");
    let rc = r
        .declare_community(&members, &copts, &author_human())
        .expect("r comm");

    let state_of = |d: &gnosis::Document| {
        d.graph
            .edges
            .iter()
            .find(|e| e.kind == EdgeKind::Embed)
            .and_then(|e| e.state)
    };
    let gs = g.get_document(&source_g.document_id).await.expect("g src");
    let rs = r
        .get_document(&source_r.document_id)
        .expect("r src")
        .expect("present");
    assert_eq!(state_of(&gs), Some(ReferenceState::Fresh));
    assert_eq!(state_of(&gs), state_of(&rs));

    g.update_fact(
        &wiki,
        "cap",
        &gnosis::UpdateFactRequest {
            value: "v2".into(),
            citations: vec![citation.clone()],
        },
        &author_human(),
    )
    .await
    .expect("g update fact");
    r.update_fact(
        &wiki,
        "cap",
        &gnosis::UpdateFactRequest {
            value: "v2".into(),
            citations: vec![citation],
        },
        &author_human(),
    )
    .expect("r update fact");

    let gs = g
        .get_document(&source_g.document_id)
        .await
        .expect("g src 2");
    let rs = r
        .get_document(&source_r.document_id)
        .expect("r src 2")
        .expect("present");
    assert_eq!(state_of(&gs), Some(ReferenceState::Stale));
    assert_eq!(state_of(&gs), state_of(&rs));
    assert_eq!(gs.revision, rs.revision);
    assert_eq!(
        g.community_state(&gc.community_id)
            .await
            .expect("g fact comm"),
        gnosis::CommunityState::Stale
    );
    assert_eq!(
        r.community_state(&rc.community_id).expect("r fact comm"),
        gnosis::CommunityState::Stale
    );
}

#[tokio::test]
async fn resolve_references_matches() {
    let (g, gf) = seed_gnosis().await;
    let (r, _rf) = seed_adapter();
    let wiki = gf.wiki_a.clone();

    let dg = g
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: "Chain".into(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("g chain");
    let dr = r
        .create_document(&wiki, "Chain", &[], None)
        .expect("r chain");
    let make = |doc: &DocumentId| Graph {
        nodes: vec![
            reference_node(doc, "x1", None, Some((doc.clone(), NodeId("x2".into())))),
            reference_node(doc, "x2", None, Some((doc.clone(), NodeId("x3".into())))),
            reference_node(doc, "x3", Some("leaf"), None),
        ],
        edges: vec![
            Edge {
                source: (doc.clone(), NodeId("ROOT".into())),
                target: (doc.clone(), NodeId("x1".into())),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (doc.clone(), NodeId("x3".into())),
                target: (doc.clone(), NodeId("END".into())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    };
    g.update_document(
        &dg.document_id,
        UpdateDocumentRequest {
            base_revision: 0,
            graph: make(&dg.document_id),
            title: None,
            tags: None,
        },
    )
    .await
    .expect("g chain update");
    r.update_document(&dr.document_id, &make(&dr.document_id), &[], 0)
        .expect("r chain update");

    let options = ResolveOptions {
        wiki_id: wiki.clone(),
        max_hops: 3,
    };
    let root = (dg.document_id.clone(), NodeId("x1".into()));
    let gr = g
        .resolve_references(std::slice::from_ref(&root), &options)
        .await
        .expect("g resolve");
    let rr = r
        .resolve_references(&[(dr.document_id.clone(), NodeId("x1".into()))], &options)
        .expect("r resolve");
    let brief = |x: &gnosis::ResolvedFact| {
        (
            x.node.0 .0.clone(),
            x.node.1 .0.clone(),
            x.value.clone(),
            x.resolution_order,
        )
    };
    assert_eq!(
        gr.iter().map(brief).collect::<Vec<_>>(),
        rr.iter().map(brief).collect::<Vec<_>>()
    );

    // Hop limit.
    let tight = ResolveOptions {
        wiki_id: wiki.clone(),
        max_hops: 1,
    };
    assert!(matches!(
        g.resolve_references(std::slice::from_ref(&root), &tight)
            .await
            .expect_err("g hops"),
        StoreError::HopLimitExceeded
    ));
    assert!(matches!(
        r.resolve_references(&[(dr.document_id.clone(), NodeId("x1".into()))], &tight)
            .expect_err("r hops"),
        gnosis::relate::SpikeError::Store(StoreError::HopLimitExceeded)
    ));
}

// ---------------------------------------------------------------------------
// Slice 4: communities and entity resolution
// ---------------------------------------------------------------------------

async fn seed_community_pair() -> (Store, RelateStore, WikiId, DocumentId, DocumentId) {
    let (g, gf) = seed_gnosis().await;
    let (r, _rf) = seed_adapter();
    (g, r, gf.wiki_a, gf.doc_a1, gf.doc_a2)
}

fn community_brief(
    c: &gnosis::Community,
) -> (
    String,
    String,
    String,
    Vec<(String, String)>,
    String,
    String,
) {
    (
        c.community_id.0.clone(),
        c.wiki_id.0.clone(),
        c.summary.clone(),
        c.members
            .iter()
            .map(|(d, n)| (d.0.clone(), n.0.clone()))
            .collect(),
        format!("{:?}", c.authorship.source),
        format!("{:?}", c.authorship.authority),
    )
}

#[tokio::test]
async fn community_lifecycle_and_staleness_match() {
    let (g, r, wiki, doc_a1, doc_a2) = seed_community_pair().await;
    let members = vec![
        (doc_a1.clone(), NodeId("a1".into())),
        (doc_a1.clone(), NodeId("a2".into())),
    ];
    let options = DeclareCommunityOptions {
        summary: "rocks".into(),
        wiki_id: wiki.clone(),
    };
    let gc = g
        .declare_community(&members, &options, &author_human())
        .await
        .expect("g declare");
    let rc = r
        .declare_community(&members, &options, &author_human())
        .expect("r declare");
    assert_eq!(community_brief(&gc), community_brief(&rc));

    assert_eq!(
        g.community_state(&gc.community_id).await.expect("g state"),
        r.community_state(&rc.community_id).expect("r state")
    );
    let gctx = g
        .get_community_context(&gc.community_id)
        .await
        .expect("g ctx");
    let rctx = r.get_community_context(&rc.community_id).expect("r ctx");
    assert_eq!(gctx.community_id, rctx.community_id);
    assert_eq!(gctx.summary, rctx.summary);
    assert_eq!(gctx.members, rctx.members);
    assert_eq!(gctx.state, rctx.state);

    // Summary update: authoritative, does not clear staleness.
    let gsum = g
        .update_community_summary(&gc.community_id, "rocks v2", &author_human())
        .await
        .expect("g summary");
    let rsum = r
        .update_community_summary(&rc.community_id, "rocks v2", &author_human())
        .expect("r summary");
    assert_eq!(community_brief(&gsum), community_brief(&rsum));

    // A member document update flips STALE in both stores.
    let rewrite = |doc: &DocumentId, text: &str| Graph {
        nodes: vec![
            node(doc, "a1", text),
            node(doc, "a2", "granite feldspar mineral"),
            node(doc, "a3", "basalt column formation"),
        ],
        edges: edges(doc, "a1", "a3"),
    };
    g.update_document(
        &doc_a1,
        UpdateDocumentRequest {
            base_revision: 1,
            graph: rewrite(&doc_a1, "quartz crystal lattice v2"),
            title: None,
            tags: None,
        },
    )
    .await
    .expect("g update a1");
    r.update_document(
        &doc_a1,
        &rewrite(&doc_a1, "quartz crystal lattice v2"),
        &[],
        1,
    )
    .expect("r update a1");
    let gs = g.community_state(&gc.community_id).await.expect("g stale");
    let rs = r.community_state(&rc.community_id).expect("r stale");
    assert_eq!(gs, rs);
    assert_eq!(gs, gnosis::CommunityState::Stale);

    // Re-derive clears it.
    let gd = g
        .re_derive_community(&gc.community_id)
        .await
        .expect("g rederive");
    let rd = r.re_derive_community(&rc.community_id).expect("r rederive");
    assert_eq!(gd.summary, "rocks v2");
    assert_eq!(community_brief(&gd), community_brief(&rd));
    assert_eq!(
        g.community_state(&gc.community_id).await.expect("g fresh"),
        gnosis::CommunityState::Fresh
    );

    // A non-member (other document) update leaves it FRESH.
    let other = |doc: &DocumentId| Graph {
        nodes: vec![
            node(doc, "a4", "quartz vein geology"),
            node(doc, "a5", "obsidian glass texture"),
        ],
        edges: edges(doc, "a4", "a5"),
    };
    g.update_document(
        &doc_a2,
        UpdateDocumentRequest {
            base_revision: 1,
            graph: other(&doc_a2),
            title: None,
            tags: None,
        },
    )
    .await
    .expect("g update a2");
    r.update_document(&doc_a2, &other(&doc_a2), &[], 1)
        .expect("r update a2");
    assert_eq!(
        g.community_state(&gc.community_id)
            .await
            .expect("g fresh 2"),
        r.community_state(&rc.community_id).expect("r fresh 2")
    );
    assert_eq!(
        r.community_state(&rc.community_id).expect("r fresh 3"),
        gnosis::CommunityState::Fresh
    );

    // Error classes.
    assert!(matches!(
        g.declare_community(
            &[],
            &DeclareCommunityOptions {
                summary: "x".into(),
                wiki_id: wiki.clone()
            },
            &author_human()
        )
        .await
        .expect_err("g empty"),
        StoreError::ValidationError(_)
    ));
    assert!(matches!(
        r.declare_community(
            &[],
            &DeclareCommunityOptions {
                summary: "x".into(),
                wiki_id: wiki.clone()
            },
            &author_human()
        )
        .expect_err("r empty"),
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    assert!(matches!(
        g.get_community(&gnosis::CommunityId("comm-nope".into()))
            .await
            .expect_err("g missing"),
        StoreError::CommunityNotFound
    ));
    assert!(matches!(
        r.get_community(&gnosis::CommunityId("comm-nope".into()))
            .expect_err("r missing"),
        gnosis::relate::SpikeError::Store(StoreError::CommunityNotFound)
    ));
}

#[tokio::test]
async fn entity_resolution_matches() {
    let (g, gf) = seed_gnosis().await;
    let (r, _rf) = seed_adapter();
    let wiki = gf.wiki_a.clone();
    let a1 = (gf.doc_a1.clone(), NodeId("a1".into()));
    let a2 = (gf.doc_a1.clone(), NodeId("a2".into()));
    let a4 = (gf.doc_a2.clone(), NodeId("a4".into()));

    let mk = || ResolveEntitiesOptions {
        canonical_id: None,
        wiki_id: wiki.clone(),
    };
    let ge = g
        .resolve_entities(
            &[a1.clone(), a2.clone(), a4.clone()],
            &mk(),
            &author_human(),
        )
        .await
        .expect("g resolve 1");
    let re = r
        .resolve_entities(
            &[a1.clone(), a2.clone(), a4.clone()],
            &mk(),
            &author_human(),
        )
        .expect("r resolve 1");
    assert_eq!(ge, re);

    let ga = g.entity_alias_canonical(&a2).await.expect("g alias");
    let ra = r.entity_alias_canonical(&a2).expect("r alias");
    assert_eq!(ga, ra);
    assert_eq!(ga, Some(a1.clone()));
    assert_eq!(
        g.entity_alias_canonical(&a1).await.expect("g self"),
        r.entity_alias_canonical(&a1).expect("r self")
    );
    // Engine-chosen canonical records System/System.
    assert_eq!(
        g.entity_canonical_authorship(&a1).await.expect("g auth"),
        r.entity_canonical_authorship(&a1).expect("r auth")
    );
    assert_eq!(
        r.entity_canonical_authorship(&a1).expect("r auth 2"),
        Some(gnosis::Authorship {
            source: gnosis::AuthorshipSource::System,
            authority: gnosis::Authority::System,
        })
    );

    // Flip the canonical to a4 with an explicit choice: a1/a2 become aliases,
    // a4's authorship is the presented one, a1 loses its entry.
    let flip = ResolveEntitiesOptions {
        canonical_id: Some(a4.clone()),
        wiki_id: wiki.clone(),
    };
    let gf2 = g
        .resolve_entities(
            &[a1.clone(), a2.clone(), a4.clone()],
            &flip,
            &author_human(),
        )
        .await
        .expect("g flip");
    let rf2 = r
        .resolve_entities(
            &[a1.clone(), a2.clone(), a4.clone()],
            &flip,
            &author_human(),
        )
        .expect("r flip");
    assert_eq!(gf2, rf2);
    assert_eq!(
        r.entity_alias_canonical(&a1).expect("r a1"),
        Some(a4.clone())
    );
    assert_eq!(
        r.entity_alias_canonical(&a2).expect("r a2"),
        Some(a4.clone())
    );
    assert_eq!(
        r.entity_canonical_authorship(&a4).expect("r a4 auth"),
        Some(author_human())
    );
    assert_eq!(r.entity_canonical_authorship(&a1).expect("r a1 auth"), None);
    assert_eq!(
        g.entity_canonical_authorship(&a1).await.expect("g a1 auth"),
        r.entity_canonical_authorship(&a1).expect("r a1 auth 2")
    );
}

// ---------------------------------------------------------------------------
// Slice 5: proposeCandidateFact and mergeFacts
// ---------------------------------------------------------------------------

fn author_agent() -> gnosis::Authorship {
    gnosis::Authorship {
        source: gnosis::AuthorshipSource::Agent,
        authority: gnosis::Authority::HumanJunior,
    }
}

#[tokio::test]
async fn propose_candidate_matches() {
    let (g, gf) = seed_gnosis().await;
    let (r, _rf) = seed_adapter();
    let wiki = gf.wiki_a.clone();
    let cite = (gf.doc_a1.clone(), NodeId("a1".into()));

    let candidate = gnosis::CandidateFact {
        fact_key: "cap2".into(),
        value: "x".into(),
        citations: vec![cite.clone()],
    };
    let go = g
        .propose_candidate_fact(&wiki, &candidate, &author_human())
        .await
        .expect("g propose");
    let ro = r
        .propose_candidate_fact(&wiki, &candidate, &author_human())
        .expect("r propose");
    assert!(go.accepted && ro.accepted);
    assert_eq!(
        fact_brief(go.fact.as_ref().expect("g fact")),
        fact_brief(ro.fact.as_ref().expect("r fact"))
    );

    // Schema rejections are outcomes, not errors.
    for bad in [
        gnosis::CandidateFact {
            fact_key: " ".into(),
            value: "x".into(),
            citations: vec![cite.clone()],
        },
        gnosis::CandidateFact {
            fact_key: "k".into(),
            value: " ".into(),
            citations: vec![cite.clone()],
        },
        gnosis::CandidateFact {
            fact_key: "k".into(),
            value: "x".into(),
            citations: vec![],
        },
    ] {
        let gb = g
            .propose_candidate_fact(&wiki, &bad, &author_human())
            .await
            .expect("g reject");
        let rb = r
            .propose_candidate_fact(&wiki, &bad, &author_human())
            .expect("r reject");
        assert!(!gb.accepted && !rb.accepted);
        assert_eq!(gb.rejection, rb.rejection);
    }

    // Dangling citation and duplicate key are errors.
    let dangling = gnosis::CandidateFact {
        fact_key: "k".into(),
        value: "x".into(),
        citations: vec![(gf.doc_a1.clone(), NodeId("nope".into()))],
    };
    assert!(matches!(
        g.propose_candidate_fact(&wiki, &dangling, &author_human())
            .await
            .expect_err("g dangling"),
        StoreError::ValidationError(_)
    ));
    assert!(matches!(
        r.propose_candidate_fact(&wiki, &dangling, &author_human())
            .expect_err("r dangling"),
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    assert!(matches!(
        g.propose_candidate_fact(&wiki, &candidate, &author_human())
            .await
            .expect_err("g dup"),
        StoreError::ConflictError
    ));
    assert!(matches!(
        r.propose_candidate_fact(&wiki, &candidate, &author_human())
            .expect_err("r dup"),
        gnosis::relate::SpikeError::Store(StoreError::ConflictError)
    ));
}

#[tokio::test]
async fn merge_facts_matches() {
    let (g, gf) = seed_gnosis().await;
    let (r, _rf) = seed_adapter();
    let wiki = gf.wiki_a.clone();
    let c1 = (gf.doc_a1.clone(), NodeId("a1".into()));
    let c2 = (gf.doc_a1.clone(), NodeId("a2".into()));

    g.create_fact(
        &wiki,
        &gf.doc_a1,
        "m1",
        "same",
        std::slice::from_ref(&c1),
        &author_agent(),
    )
    .await
    .expect("g m1");
    g.create_fact(
        &wiki,
        &gf.doc_a1,
        "m2",
        "same",
        std::slice::from_ref(&c2),
        &author_human(),
    )
    .await
    .expect("g m2");
    r.create_fact(
        &wiki,
        &gf.doc_a1,
        "m1",
        "same",
        std::slice::from_ref(&c1),
        &author_agent(),
    )
    .expect("r m1");
    r.create_fact(
        &wiki,
        &gf.doc_a1,
        "m2",
        "same",
        std::slice::from_ref(&c2),
        &author_human(),
    )
    .expect("r m2");

    let opts = gnosis::MergeFactsOptions {
        canonical_key: "m1".into(),
        wiki_id: wiki.clone(),
    };
    let keys = vec!["m1".to_string(), "m2".to_string()];
    let gm = g
        .merge_facts(&keys, &opts, &author_human())
        .await
        .expect("g merge");
    let rm = r
        .merge_facts(&keys, &opts, &author_human())
        .expect("r merge");
    assert_eq!(fact_brief(&gm), fact_brief(&rm));
    // Union citations in factKeys order; the higher-authority member's whole
    // Authorship wins.
    assert_eq!(gm.citations.len(), 2);
    assert_eq!(gm.authorship, author_human());
    assert_eq!(
        g.get_fact(&wiki, "m2").await.expect("g m2 after").citations,
        r.get_fact(&wiki, "m2").expect("r m2 after").citations
    );

    // Conflicting values.
    g.create_fact(
        &wiki,
        &gf.doc_a1,
        "m3",
        "other",
        std::slice::from_ref(&c1),
        &author_human(),
    )
    .await
    .expect("g m3");
    r.create_fact(
        &wiki,
        &gf.doc_a1,
        "m3",
        "other",
        std::slice::from_ref(&c1),
        &author_human(),
    )
    .expect("r m3");
    let conflict_keys = vec!["m1".to_string(), "m3".to_string()];
    assert!(matches!(
        g.merge_facts(&conflict_keys, &opts, &author_human())
            .await
            .expect_err("g conflict"),
        StoreError::ConflictError
    ));
    assert!(matches!(
        r.merge_facts(&conflict_keys, &opts, &author_human())
            .expect_err("r conflict"),
        gnosis::relate::SpikeError::Store(StoreError::ConflictError)
    ));

    // Unknown key / empty set / canonical outside the set.
    assert!(matches!(
        g.merge_facts(
            &["m1".to_string(), "nope".to_string()],
            &opts,
            &author_human()
        )
        .await
        .expect_err("g unknown"),
        StoreError::DocumentNotFound
    ));
    assert!(matches!(
        r.merge_facts(
            &["m1".to_string(), "nope".to_string()],
            &opts,
            &author_human()
        )
        .expect_err("r unknown"),
        gnosis::relate::SpikeError::Store(StoreError::DocumentNotFound)
    ));
    assert!(matches!(
        g.merge_facts(&[], &opts, &author_human())
            .await
            .expect_err("g empty"),
        StoreError::ValidationError(_)
    ));
    assert!(matches!(
        r.merge_facts(&[], &opts, &author_human())
            .expect_err("r empty"),
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
}

// ---------------------------------------------------------------------------
// Slice 6: triples and the profile summary
// ---------------------------------------------------------------------------

fn triple_brief(t: &gnosis::Triple) -> (String, String, String, String, String, String, String) {
    (
        t.subject.0 .0.clone(),
        t.subject.1 .0.clone(),
        t.relation.clone(),
        t.object.0 .0.clone(),
        t.object.1 .0.clone(),
        t.relation_type.clone(),
        // created_at is wall-clock; excluded from equality by blanking it.
        String::new(),
    )
}

fn sorted_triples(
    v: &[gnosis::Triple],
) -> Vec<(String, String, String, String, String, String, String)> {
    let mut out: Vec<_> = v.iter().map(triple_brief).collect();
    out.sort();
    out
}

#[tokio::test]
async fn triples_match() {
    let (g, gf) = seed_gnosis().await;
    let (r, _rf) = seed_adapter();
    let wiki = gf.wiki_a.clone();
    let a1 = (gf.doc_a1.clone(), NodeId("a1".into()));
    let a2 = (gf.doc_a1.clone(), NodeId("a2".into()));
    let a4 = (gf.doc_a2.clone(), NodeId("a4".into()));

    let gt1 = g.add_triple(&a1, "knows", &a2, &wiki).await.expect("g t1");
    let rt1 = r.add_triple(&a1, "knows", &a2, &wiki).expect("r t1");
    assert_eq!(triple_brief(&gt1), triple_brief(&rt1));
    g.add_triple(&a1, "cites", &a4, &wiki).await.expect("g t2");
    r.add_triple(&a1, "cites", &a4, &wiki).expect("r t2");

    let out_opts = gnosis::GetTriplesFilter {
        direction: gnosis::TripleDirection::Out,
        relation_type: None,
        wiki_id: wiki.clone(),
    };
    let gout = g.get_triples(&a1, &out_opts).await.expect("g out");
    let rout = r.get_triples(&a1, &out_opts).expect("r out");
    assert_eq!(sorted_triples(&gout), sorted_triples(&rout));
    assert_eq!(gout.len(), 2);

    let in_opts = gnosis::GetTriplesFilter {
        direction: gnosis::TripleDirection::In,
        relation_type: None,
        wiki_id: wiki.clone(),
    };
    let gin = g.get_triples(&a2, &in_opts).await.expect("g in");
    let rin = r.get_triples(&a2, &in_opts).expect("r in");
    assert_eq!(sorted_triples(&gin), sorted_triples(&rin));
    assert_eq!(gin.len(), 1);

    let both_opts = gnosis::GetTriplesFilter {
        direction: gnosis::TripleDirection::Both,
        relation_type: Some("knows".into()),
        wiki_id: wiki.clone(),
    };
    let gboth = g.get_triples(&a1, &both_opts).await.expect("g both");
    let rboth = r.get_triples(&a1, &both_opts).expect("r both");
    assert_eq!(sorted_triples(&gboth), sorted_triples(&rboth));
    assert_eq!(gboth.len(), 1);

    // queryTriples patterns.
    let pattern = gnosis::TriplePattern {
        subject: Some(a1.clone()),
        relation: None,
        object: None,
    };
    let opts = gnosis::QueryTriplesOptions {
        wiki_id: wiki.clone(),
        limit: None,
    };
    let gq = g.query_triples(&pattern, &opts).await.expect("g q");
    let rq = r.query_triples(&pattern, &opts).expect("r q");
    assert_eq!(sorted_triples(&gq), sorted_triples(&rq));

    let by_rel = gnosis::TriplePattern {
        subject: None,
        relation: Some("cites".into()),
        object: None,
    };
    let gqr = g.query_triples(&by_rel, &opts).await.expect("g qr");
    let rqr = r.query_triples(&by_rel, &opts).expect("r qr");
    assert_eq!(sorted_triples(&gqr), sorted_triples(&rqr));
    assert_eq!(gqr.len(), 1);

    // Error classes.
    assert!(matches!(
        g.add_triple(&a1, "", &a2, &wiki)
            .await
            .expect_err("g empty rel"),
        StoreError::ValidationError(_)
    ));
    assert!(matches!(
        r.add_triple(&a1, "", &a2, &wiki).expect_err("r empty rel"),
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    let missing = (gf.doc_a1.clone(), NodeId("nope".into()));
    assert!(matches!(
        g.get_triples(&missing, &out_opts)
            .await
            .expect_err("g missing"),
        StoreError::ValidationError(_)
    ));
    assert!(matches!(
        r.get_triples(&missing, &out_opts).expect_err("r missing"),
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
}

#[tokio::test]
async fn profile_summary_matches() {
    let (g, gf) = seed_gnosis().await;
    let (r, _rf) = seed_adapter();
    let wiki = gf.wiki_a.clone();
    let cite = (gf.doc_a1.clone(), NodeId("a1".into()));
    for (key, value) in [("b", "two"), ("a", "one")] {
        g.create_fact(
            &wiki,
            &gf.doc_a1,
            key,
            value,
            std::slice::from_ref(&cite),
            &author_human(),
        )
        .await
        .expect("g fact");
        r.create_fact(
            &wiki,
            &gf.doc_a1,
            key,
            value,
            std::slice::from_ref(&cite),
            &author_human(),
        )
        .expect("r fact");
    }
    let gp = g.get_profile_summary(&wiki).await.expect("g profile");
    let rp = r.get_profile_summary(&wiki).expect("r profile");
    assert_eq!(gp.fact_count, rp.fact_count);
    let gparts: BTreeSet<_> = gp.summary.split("; ").collect();
    let rparts: BTreeSet<_> = rp.summary.split("; ").collect();
    assert_eq!(gparts, rparts);

    assert!(matches!(
        g.get_profile_summary(&gnosis::WikiId("wiki-nope".into()))
            .await
            .expect_err("g wiki"),
        StoreError::WikiNotFound
    ));
    assert!(matches!(
        r.get_profile_summary(&gnosis::WikiId("wiki-nope".into()))
            .expect_err("r wiki"),
        gnosis::relate::SpikeError::Store(StoreError::WikiNotFound)
    ));
}

// ---------------------------------------------------------------------------
// Slice 7: ragQuery / ragStream / audit / status
// ---------------------------------------------------------------------------

#[tokio::test]
async fn rag_query_modes_match() {
    let (g, gf) = seed_gnosis().await;
    let (r, _rf) = seed_adapter();
    let wiki = gf.wiki_a.clone();
    let provider = FixedProvider(vec![1.0, 0.31, 0.0, 0.0]);

    for mode in [QueryMode::Flat, QueryMode::Vector, QueryMode::Hybrid] {
        let options = RagQueryOptions {
            wiki_id: Some(wiki.clone()),
            top_k: Some(3),
            mode: Some(mode),
            ..Default::default()
        };
        let gq = g.rag_query("quartz", &options).await.expect("g rag");
        let rq = r
            .rag_query("quartz", &options, Some(&provider))
            .await
            .expect("r rag");
        let gids: Vec<(String, String)> = gq
            .results
            .iter()
            .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
            .collect();
        let rids: Vec<(String, String)> = rq
            .results
            .iter()
            .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
            .collect();
        assert_eq!(gids, rids, "mode {mode:?}");
        assert_eq!(
            format!("{:?}", gq.trace),
            format!("{:?}", rq.trace),
            "trace {mode:?}"
        );
        assert_eq!(gq.engine, rq.engine);
    }

    // Validation.
    for bad in [
        RagQueryOptions {
            wiki_id: Some(wiki.clone()),
            top_k: Some(0),
            ..Default::default()
        },
        RagQueryOptions {
            wiki_id: Some(wiki.clone()),
            top_k: Some(51),
            ..Default::default()
        },
        RagQueryOptions {
            wiki_id: Some(wiki.clone()),
            max_hops: Some(6),
            ..Default::default()
        },
        RagQueryOptions {
            wiki_id: Some(wiki.clone()),
            binary_first_pass: Some(true),
            binary_candidate_pool: Some(0),
            ..Default::default()
        },
    ] {
        assert!(matches!(
            g.rag_query("q", &bad).await.expect_err("g bad"),
            StoreError::ValidationError(_)
        ));
        assert!(matches!(
            r.rag_query("q", &bad, Some(&provider))
                .await
                .expect_err("r bad"),
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ));
    }
    assert!(matches!(
        g.rag_query("", &RagQueryOptions::default())
            .await
            .expect_err("g empty"),
        StoreError::ValidationError(_)
    ));

    // Audit: the three queries are recorded in order, same shape.
    let gl = g.get_query_audit_log().await.expect("g audit");
    let rl = r.get_query_audit_log().expect("r audit");
    assert_eq!(gl.len(), 3);
    assert_eq!(gl.len(), rl.len());
    for (a, b) in gl.iter().zip(rl.iter()) {
        assert_eq!(a.query, b.query);
        assert_eq!(format!("{:?}", a.mode), format!("{:?}", b.mode));
        assert_eq!(a.result_count, b.result_count);
        assert_eq!(a.requester, b.requester);
        assert_eq!(a.filters, b.filters);
    }
}

#[tokio::test]
async fn rag_stream_and_status_match_shape() {
    let (g, gf) = seed_gnosis().await;
    let (r, _rf) = seed_adapter();
    let provider = FixedProvider(vec![1.0, 0.31, 0.0, 0.0]);
    let options = RagQueryOptions {
        wiki_id: Some(gf.wiki_a.clone()),
        top_k: Some(2),
        mode: Some(QueryMode::Hybrid),
        ..Default::default()
    };
    use futures::StreamExt;
    let mut gs = g.rag_stream("quartz", &options).await.expect("g stream");
    let mut rs = r
        .rag_stream("quartz", &options, Some(&provider))
        .await
        .expect("r stream");
    let mut gids = Vec::new();
    while let Some(chunk) = gs.next().await {
        match chunk {
            gnosis::RagChunk::Result(res) => {
                gids = res
                    .results
                    .iter()
                    .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
                    .collect();
            }
            gnosis::RagChunk::Done => break,
            gnosis::RagChunk::Error(e) => panic!("g stream error: {e}"),
        }
    }
    let mut rids = Vec::new();
    while let Some(chunk) = rs.next().await {
        match chunk {
            gnosis::RagChunk::Result(res) => {
                rids = res
                    .results
                    .iter()
                    .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
                    .collect();
            }
            gnosis::RagChunk::Done => break,
            gnosis::RagChunk::Error(e) => panic!("r stream error: {e}"),
        }
    }
    assert_eq!(gids, rids);

    let status = r.get_engine_status_with(true);
    assert_eq!(status.state, gnosis::EngineState::Ready);
    assert_eq!(status.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(status.durability, "in-memory");
    assert!(status.subsystems.store && status.subsystems.lexical && status.subsystems.vector);
    assert!(status.subsystems.embedding);
    assert!(!status.subsystems.reranker);
    // Without a wired provider the landed boot is UNAVAILABLE and the vector
    // leg is not claimed (the honesty rule).
    let bare = r.get_engine_status();
    assert_eq!(bare.state, gnosis::EngineState::Unavailable);
    assert!(!bare.subsystems.vector && !bare.subsystems.embedding);
}

// ---------------------------------------------------------------------------
// Slice 12: graph mode
// ---------------------------------------------------------------------------

#[tokio::test]
async fn graph_mode_matches() {
    let (g, gf) = seed_gnosis().await;
    let (r, _rf) = seed_adapter();
    let wiki = gf.wiki_a.clone();
    let target = gf.doc_a2.clone();

    // Target doc with a content leaf.
    let t_nodes = vec![node(&target, "t1", "leaf")];
    let t_edges = edges(&target, "t1", "t1");
    g.update_document(
        &target,
        UpdateDocumentRequest {
            base_revision: 1,
            graph: Graph {
                nodes: t_nodes.clone(),
                edges: t_edges.clone(),
            },
            title: None,
            tags: None,
        },
    )
    .await
    .expect("g target");
    r.update_document(
        &target,
        &Graph {
            nodes: t_nodes,
            edges: t_edges,
        },
        &[],
        1,
    )
    .expect("r target");

    // Source doc: r1 -> t1, r2 -> r1, r3 (no target, no edge) blocked.
    let src = gf.doc_a1.clone();
    let mut src_nodes = vec![
        reference_node(
            &src,
            "r1",
            None,
            Some((target.clone(), NodeId("t1".into()))),
        ),
        reference_node(&src, "r2", None, Some((src.clone(), NodeId("r1".into())))),
        ref_without_target(&src, "r3"),
    ];
    src_nodes.push(node(&src, "a1", "quartz crystal lattice"));
    let src_edges = vec![
        Edge {
            source: (src.clone(), NodeId("ROOT".into())),
            target: (src.clone(), NodeId("r1".into())),
            kind: EdgeKind::DocHead,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
        Edge {
            source: (src.clone(), NodeId("r1".into())),
            target: (target.clone(), NodeId("t1".into())),
            kind: EdgeKind::Link,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
        Edge {
            source: (src.clone(), NodeId("r2".into())),
            target: (src.clone(), NodeId("r1".into())),
            kind: EdgeKind::Link,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
        Edge {
            source: (src.clone(), NodeId("r3".into())),
            target: (src.clone(), NodeId("END".into())),
            kind: EdgeKind::DocEnd,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
    ];
    let src_graph = Graph {
        nodes: src_nodes,
        edges: src_edges,
    };
    g.update_document(
        &src,
        UpdateDocumentRequest {
            base_revision: 1,
            graph: src_graph.clone(),
            title: None,
            tags: None,
        },
    )
    .await
    .expect("g source");
    r.update_document(&src, &src_graph, &[], 1)
        .expect("r source");

    let options = RagQueryOptions {
        wiki_id: Some(wiki.clone()),
        top_k: Some(5),
        mode: Some(QueryMode::Graph),
        ..Default::default()
    };
    let gq = g.rag_query("q", &options).await.expect("g graph");
    let rq = r.rag_query("q", &options, None).await.expect("r graph");
    let gids: Vec<(String, String)> = gq
        .results
        .iter()
        .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
        .collect();
    let rids: Vec<(String, String)> = rq
        .results
        .iter()
        .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
        .collect();
    assert_eq!(gids, rids);
    assert_eq!(
        gq.results.iter().map(|i| i.score).collect::<Vec<_>>(),
        rq.results.iter().map(|i| i.score).collect::<Vec<_>>()
    );
    assert_eq!(gq.trace, rq.trace);
    assert_eq!(gq.citations, rq.citations);
    assert_eq!(gq.blocked_by, rq.blocked_by);

    // A wiki whose only reference has no target/edge is fully blocked.
    let bw = g.create_wiki("blocked").await.expect("g bw");
    let bd = g
        .create_document(
            &bw.wiki_id,
            CreateDocumentRequest {
                title: "B".into(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("g bd");
    let bw2 = r.create_wiki("blocked").expect("r bw");
    let bd2 = r
        .create_document(&bw2.wiki_id, "B", &[], None)
        .expect("r bd");
    let bg = Graph {
        nodes: vec![ref_without_target(&bd.document_id, "r5")],
        edges: vec![
            Edge {
                source: (bd.document_id.clone(), NodeId("ROOT".into())),
                target: (bd.document_id.clone(), NodeId("r5".into())),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (bd.document_id.clone(), NodeId("r5".into())),
                target: (bd.document_id.clone(), NodeId("END".into())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    };
    g.update_document(
        &bd.document_id,
        UpdateDocumentRequest {
            base_revision: 0,
            graph: bg.clone(),
            title: None,
            tags: None,
        },
    )
    .await
    .expect("g bg");
    r.update_document(&bd2.document_id, &bg, &[], 0)
        .expect("r bg");
    let bopts = RagQueryOptions {
        wiki_id: Some(bw.wiki_id.clone()),
        top_k: Some(5),
        mode: Some(QueryMode::Graph),
        ..Default::default()
    };
    let gb = g.rag_query("q", &bopts).await.expect("g blocked");
    let rb = r.rag_query("q", &bopts, None).await.expect("r blocked");
    assert!(gb.results.is_empty() && rb.results.is_empty());
    assert_eq!(gb.blocked_by, rb.blocked_by);
    assert!(gb.blocked_by.is_some());
}

// ---------------------------------------------------------------------------
// Slice 13: snippets, compression, expand-parent, multiQuery refusal
// ---------------------------------------------------------------------------

#[tokio::test]
async fn compression_and_expand_match() {
    let (g, gf) = seed_gnosis().await;
    let (r, _rf) = seed_adapter();
    let wiki = gf.wiki_a.clone();

    // Snippets are populated.
    let rh = r
        .rag_query(
            "quartz",
            &RagQueryOptions {
                wiki_id: Some(wiki.clone()),
                top_k: Some(5),
                mode: Some(QueryMode::Flat),
                ..Default::default()
            },
            None,
        )
        .await
        .expect("r flat");
    assert!(rh.results.iter().all(|i| !i.snippet.is_empty()));

    // compression=filter keeps only query-relevant snippets.
    let filtered = RagQueryOptions {
        wiki_id: Some(wiki.clone()),
        top_k: Some(5),
        mode: Some(QueryMode::Flat),
        compression: Some(gnosis::CompressionMode::Filter),
        ..Default::default()
    };
    let gq = g.rag_query("quartz", &filtered).await.expect("g filter");
    let rq = r
        .rag_query("quartz", &filtered, None)
        .await
        .expect("r filter");
    let ids = |v: &[gnosis::RagResultItem]| -> Vec<(String, String)> {
        v.iter()
            .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
            .collect()
    };
    assert_eq!(ids(&gq.results), ids(&rq.results));

    // expand=parent fills the parent for the first maxParentContext results.
    let expanded = RagQueryOptions {
        wiki_id: Some(wiki.clone()),
        top_k: Some(3),
        mode: Some(QueryMode::Flat),
        expand: Some(gnosis::ExpandMode::Parent),
        max_parent_context: Some(1),
        ..Default::default()
    };
    let gq = g.rag_query("quartz", &expanded).await.expect("g expand");
    let rq = r
        .rag_query("quartz", &expanded, None)
        .await
        .expect("r expand");
    let parent = |v: &[gnosis::RagResultItem]| {
        v.first()
            .and_then(|i| i.parent.as_ref())
            .map(|p| (p.document_id.0.clone(), p.title.clone(), p.stale))
    };
    assert_eq!(parent(&gq.results), parent(&rq.results));
    assert!(rq.results.iter().skip(1).all(|i| i.parent.is_none()));

    // multiQuery is explicitly refused (the close-out's implement-or-refuse).
    let mq = RagQueryOptions {
        wiki_id: Some(wiki),
        multi_query: Some(gnosis::MultiQueryOptions {
            enabled: true,
            n: 2,
        }),
        ..Default::default()
    };
    assert!(matches!(
        r.rag_query("quartz", &mq, None).await.expect_err("r mq"),
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
}
