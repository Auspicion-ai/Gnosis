//! Phase 1 (D-4) parity: the document-shaped adapter, now the only store.
//!
//! U8 (`relate-cutover-spec.md` §20) retired the legacy comparison partner.
//! What remains is every adapter-side claim the two-store diff made, asserted
//! against the adapter directly (fixture-derived goldens where the value is
//! derivable, semantic properties where the exact representation is internal).
//!
//! The assertions are **rank/field parity**, not score parity: tantivy and the
//! landed BM25 have different analyzers, and relate's cosine is reported on its
//! own scale.

use std::collections::BTreeSet;
use std::future::Future;
use std::pin::Pin;

use gnosis::relate::RelateStore;
use gnosis::{
    DeclareCommunityOptions, DocState, DocumentId, Edge, EdgeKind, EmbeddingProvider, Graph,
    ListDocumentsFilter, ListFactsFilter, Node, NodeId, NodeKind, QueryMode, RagQueryOptions,
    ReferenceState, ResolveEntitiesOptions, ResolveOptions, StoreError, WikiId,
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

/// One deterministic embedding per node id.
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

fn id_pairs(v: &[(DocumentId, NodeId)]) -> Vec<(String, String)> {
    v.iter().map(|(d, n)| (d.0.clone(), n.0.clone())).collect()
}

#[tokio::test]
async fn document_and_wiki_fields() {
    let (r, rf) = seed_adapter();

    // The deterministic id sequence (U8: the fixture-derived golden).
    assert_eq!(rf.wiki_a.0, "wiki-0");
    assert_eq!(rf.doc_a1.0, "doc-1");
    assert_eq!(rf.doc_a2.0, "doc-2");
    assert_eq!(rf.wiki_b.0, "wiki-3");
    assert_eq!(rf.doc_b1.0, "doc-4");

    let rd = r.get_document(&rf.doc_a1).expect("r doc").expect("present");
    assert_eq!(rd.document_id, rf.doc_a1);
    assert_eq!(rd.wiki_id, rf.wiki_a);
    assert_eq!(rd.revision, 1);
    assert_eq!(rd.state, DocState::Draft);
    assert_eq!(rd.title, "Minerals");
    assert_eq!(rd.tags, vec!["rocks".to_string()]);
    assert_eq!(rd.author.as_deref(), Some("ada"));
    assert_eq!(
        rd.graph
            .nodes
            .iter()
            .map(|n| n.node_id.0.clone())
            .collect::<Vec<_>>(),
        vec!["a1".to_string(), "a2".to_string(), "a3".to_string()]
    );

    let rl = r
        .list_documents(&rf.wiki_a, &ListDocumentsFilter::default())
        .expect("r list");
    assert_eq!(rl.items.len(), 2);
    assert_eq!(rl.total, 2);
    for (item, (id, title)) in rl
        .items
        .iter()
        .zip([("doc-1", "Minerals"), ("doc-2", "Field notes")])
    {
        assert_eq!(item.document_id.0, id);
        assert_eq!(item.title, title);
        assert_eq!(item.state, DocState::Draft);
        assert_eq!(item.revision, 1);
    }
}

#[tokio::test]
async fn lexical_topk_is_rank_parity_and_wiki_scoped() {
    let (r, rf) = seed_adapter();

    // Top-1 for each query (U8: the two-store rank parity, as an adapter golden).
    for (q, top) in [
        ("quartz", ("doc-1", "a1")),
        ("granite", ("doc-1", "a2")),
        ("crystal", ("doc-1", "a1")),
        ("obsidian", ("doc-2", "a5")),
    ] {
        let rh = r.bm25(&rf.wiki_a, q, 5).expect("r bm25");
        assert_eq!(
            ids(&rh).first().cloned(),
            Some((top.0.to_string(), top.1.to_string())),
            "top-1 for {q}: {:?}",
            ids(&rh)
        );
    }
    // The full top-k set for the ambiguous term.
    let rh = r.bm25(&rf.wiki_a, "quartz", 5).expect("r bm25");
    let rs: BTreeSet<_> = ids(&rh).into_iter().collect();
    assert_eq!(
        rs,
        BTreeSet::from([
            ("doc-1".to_string(), "a1".to_string()),
            ("doc-2".to_string(), "a4".to_string()),
        ])
    );

    // The other wiki's quartz is not visible from wiki A.
    let rh = r.bm25(&rf.wiki_a, "sandstone", 5).expect("r bm25");
    assert!(rh.is_empty(), "cross-wiki leak: {rh:?}");
}

#[tokio::test]
async fn vector_topk_is_nearest_by_cosine() {
    let (r, rf) = seed_adapter();
    let qv = vec![1.0f32, 0.31, 0.0, 0.0];

    let rh = r.vector(&rf.wiki_a, &qv, 5).expect("r vector");
    // Cosine closeness to [1, .31, 0, 0]: a4 (.3) > a3 (.2) > a5 (.4) > a2 (.1) > a1 (0).
    assert_eq!(
        ids(&rh),
        vec![
            ("doc-2".to_string(), "a4".to_string()),
            ("doc-2".to_string(), "a5".to_string()),
            ("doc-1".to_string(), "a3".to_string()),
            ("doc-1".to_string(), "a2".to_string()),
            ("doc-1".to_string(), "a1".to_string()),
        ]
    );
}

#[tokio::test]
async fn hybrid_order_matches_the_fused_query() {
    let (r, rf) = seed_adapter();
    let qv = vec![1.0f32, 0.31, 0.0, 0.0];

    let fused = r.hybrid(&rf.wiki_a, "quartz", &qv, 4).expect("r hybrid");
    // RRF over the (empty) graph leg, the lexical leg (a1, a4) and the dense leg
    // (a4, a3, a5, a2, a1).
    assert_eq!(
        id_pairs(&fused),
        vec![
            ("doc-2".to_string(), "a4".to_string()),
            ("doc-1".to_string(), "a1".to_string()),
            ("doc-2".to_string(), "a5".to_string()),
            ("doc-1".to_string(), "a3".to_string()),
        ]
    );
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
async fn reference_edges_and_states() {
    let (r, rf) = seed_ref_adapter();
    assert_eq!(rf.wiki.0, "wiki-0");
    assert_eq!(rf.target.0, "doc-1");
    assert_eq!(rf.source.0, "doc-2");

    let rd = r
        .get_document(&rf.source)
        .expect("r source")
        .expect("present");
    assert_eq!(
        rd.graph.edges.iter().map(edge_brief).collect::<Vec<_>>(),
        vec![
            (
                "doc-2".into(),
                "ROOT".into(),
                "doc-2".into(),
                "s1".into(),
                "DocHead".into(),
                None,
                false
            ),
            (
                "doc-2".into(),
                "r2".into(),
                "doc-1".into(),
                "t1".into(),
                "Embed".into(),
                Some("Stale".into()),
                false
            ),
            (
                "doc-2".into(),
                "r1".into(),
                "doc-1".into(),
                "t1".into(),
                "Link".into(),
                Some("Resolved".into()),
                false
            ),
            (
                "doc-2".into(),
                "r3".into(),
                "doc-1".into(),
                "missing".into(),
                "Link".into(),
                Some("Broken".into()),
                false
            ),
            (
                "doc-2".into(),
                "s1".into(),
                "doc-2".into(),
                "END".into(),
                "DocEnd".into(),
                None,
                false
            ),
        ]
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

    let rh = r.doc_head_for_document(&rf.source).expect("r head");
    assert_eq!(rh.node_id.0, "s1");
}

#[tokio::test]
async fn publish_gate_refuses_then_recovers() {
    let (r, rf) = seed_ref_adapter();

    let rerr = r.publish_document(&rf.source).expect_err("r must refuse");
    assert!(matches!(
        rerr,
        gnosis::relate::SpikeError::Store(StoreError::UnresolvedReference)
    ));

    // Re-sync r2 and drop r3.
    let fixed = reference_graph(&rf.source, &rf.target, Some("canonical v2"), false);
    r.update_document(&rf.source, &fixed, &[], 1)
        .expect("r fix");

    let rp = r.publish_document(&rf.source).expect("r publish");
    assert_eq!(rp.state, DocState::Published);
    assert_eq!(rp.revision, 3);
}

#[tokio::test]
async fn consistency_report_lists_the_reference_states() {
    let (r, rf) = seed_ref_adapter();

    let rr = r.get_consistency_report(&rf.wiki).expect("r report");
    let states: Vec<(String, String, String, Option<String>)> = rr
        .iter()
        .map(|x| {
            (
                x.document_id.0.clone(),
                x.node_id.0.clone(),
                format!("{:?}", x.kind),
                Some(format!("{:?}", x.state)),
            )
        })
        .collect();
    assert_eq!(rr.len(), 3, "the report covers the three source references");
    assert!(states.contains(&(
        "doc-2".into(),
        "r1".into(),
        "Link".into(),
        Some("Resolved".into())
    )));
    assert!(states.contains(&(
        "doc-2".into(),
        "r2".into(),
        "Embed".into(),
        Some("Stale".into())
    )));
    assert!(states.contains(&(
        "doc-2".into(),
        "r3".into(),
        "Link".into(),
        Some("Broken".into())
    )));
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

fn seed_fact_pair() -> (RelateStore, WikiId, DocumentId) {
    let (r, rf) = seed_adapter();
    (r, rf.wiki_a, rf.doc_a1)
}

#[tokio::test]
async fn fact_lifecycle() {
    let (r, wiki, doc) = seed_fact_pair();
    let citation = (doc.clone(), NodeId("a1".into()));

    let rf = r
        .create_fact(
            &wiki,
            &doc,
            None,
            "capital",
            "quartz",
            std::slice::from_ref(&citation),
            &author_human(),
        )
        .expect("r fact");
    assert_eq!(
        fact_brief(&rf),
        (
            "capital".into(),
            "quartz".into(),
            "doc-1".into(),
            "fact-capital".into(),
            vec![("doc-1".into(), "a1".into())],
            "Human".into(),
            "HumanSenior".into(),
        )
    );

    // Duplicate key → ConflictError.
    assert!(matches!(
        r.create_fact(
            &wiki,
            &doc,
            None,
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
        r.create_fact(&wiki, &doc, None, "other", "x", &[], &author_human())
            .expect_err("r no citation"),
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    // Missing fact.
    assert!(matches!(
        r.get_fact(&wiki, "nope").expect_err("r missing"),
        gnosis::relate::SpikeError::Store(StoreError::DocumentNotFound)
    ));

    // List: page 1, size 1.
    let filter = ListFactsFilter {
        state: None,
        page: Some(1),
        page_size: Some(1),
        ..Default::default()
    };
    let rl = r.list_facts(&wiki, &filter).expect("r list");
    assert_eq!(rl.total, 1);
    assert_eq!(rl.page, 1);
    assert_eq!(rl.page_size, 1);
    assert_eq!(
        rl.items.iter().map(fact_brief).collect::<Vec<_>>(),
        vec![(
            "capital".into(),
            "quartz".into(),
            "doc-1".into(),
            "fact-capital".into(),
            vec![("doc-1".into(), "a1".into())],
            "Human".into(),
            "HumanSenior".into(),
        )]
    );
}

#[tokio::test]
async fn update_fact_propagates_stale_to_embeds() {
    let (r, rf) = seed_adapter();
    let wiki = rf.wiki_a.clone();
    let target = rf.doc_a1.clone();
    let citation = (target.clone(), NodeId("a1".into()));
    r.create_fact(
        &wiki,
        &target,
        None,
        "cap",
        "v1",
        std::slice::from_ref(&citation),
        &author_human(),
    )
    .expect("r fact");

    // A source document with a snapshot embed whose target is the fact location.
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
    r.update_document(&source_r.document_id, &make(&source_r.document_id), &[], 0)
        .expect("r src update");

    // A community that incorporates the fact location.
    let members = vec![fact_loc.clone()];
    let copts = DeclareCommunityOptions {
        summary: "fact cluster".into(),
        wiki_id: wiki.clone(),
    };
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
    let rs = r
        .get_document(&source_r.document_id)
        .expect("r src")
        .expect("present");
    assert_eq!(state_of(&rs), Some(ReferenceState::Fresh));

    r.update_fact(
        &wiki,
        "cap",
        &gnosis::UpdateFactRequest {
            value: "v2".into(),
            citations: vec![citation],
            node_id: None,
        },
        &author_human(),
    )
    .expect("r update fact");

    let rs = r
        .get_document(&source_r.document_id)
        .expect("r src 2")
        .expect("present");
    assert_eq!(state_of(&rs), Some(ReferenceState::Stale));
    assert_eq!(rs.revision, 2);
    assert_eq!(
        r.community_state(&rc.community_id).expect("r fact comm"),
        gnosis::CommunityState::Stale
    );
}

#[tokio::test]
async fn resolve_references_resolves_the_chain() {
    let (r, rf) = seed_adapter();
    let wiki = rf.wiki_a.clone();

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
    r.update_document(&dr.document_id, &make(&dr.document_id), &[], 0)
        .expect("r chain update");

    let options = ResolveOptions {
        wiki_id: wiki.clone(),
        max_hops: 3,
    };
    let rr = r
        .resolve_references(&[(dr.document_id.clone(), NodeId("x1".into()))], &options)
        .expect("r resolve");
    // Every reachable node appears once, all resolving to the leaf value, in
    // monotonic topological order ending at the root.
    assert_eq!(rr.len(), 3);
    assert!(rr.iter().all(|f| f.value == "leaf"));
    assert_eq!(
        rr.iter()
            .map(|f| (f.node.1 .0.clone(), f.resolution_order))
            .collect::<Vec<_>>(),
        vec![
            ("x3".to_string(), 1),
            ("x2".to_string(), 2),
            ("x1".to_string(), 3)
        ]
    );

    // Hop limit.
    let tight = ResolveOptions {
        wiki_id: wiki,
        max_hops: 1,
    };
    assert!(matches!(
        r.resolve_references(&[(dr.document_id.clone(), NodeId("x1".into()))], &tight)
            .expect_err("r hops"),
        gnosis::relate::SpikeError::Store(StoreError::HopLimitExceeded)
    ));
}

// ---------------------------------------------------------------------------
// Slice 4: communities and entity resolution
// ---------------------------------------------------------------------------

fn seed_community_pair() -> (RelateStore, WikiId, DocumentId, DocumentId) {
    let (r, rf) = seed_adapter();
    (r, rf.wiki_a, rf.doc_a1, rf.doc_a2)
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
async fn community_lifecycle_and_staleness() {
    let (r, wiki, doc_a1, doc_a2) = seed_community_pair();
    let members = vec![
        (doc_a1.clone(), NodeId("a1".into())),
        (doc_a1.clone(), NodeId("a2".into())),
    ];
    let options = DeclareCommunityOptions {
        summary: "rocks".into(),
        wiki_id: wiki.clone(),
    };
    let rc = r
        .declare_community(&members, &options, &author_human())
        .expect("r declare");
    assert_eq!(
        community_brief(&rc),
        (
            "comm-5".into(),
            "wiki-0".into(),
            "rocks".into(),
            vec![("doc-1".into(), "a1".into()), ("doc-1".into(), "a2".into())],
            "Human".into(),
            "HumanSenior".into(),
        )
    );

    assert_eq!(
        r.community_state(&rc.community_id).expect("r state"),
        gnosis::CommunityState::Fresh
    );
    let rctx = r.get_community_context(&rc.community_id).expect("r ctx");
    assert_eq!(rctx.community_id, rc.community_id);
    assert_eq!(rctx.summary, "rocks");
    assert_eq!(rctx.members, members);
    assert_eq!(rctx.state, gnosis::CommunityState::Fresh);

    // Summary update: authoritative, does not clear staleness.
    let rsum = r
        .update_community_summary(&rc.community_id, "rocks v2", &author_human())
        .expect("r summary");
    assert_eq!(rsum.summary, "rocks v2");

    // A member document update flips STALE.
    let rewrite = |doc: &DocumentId, text: &str| Graph {
        nodes: vec![
            node(doc, "a1", text),
            node(doc, "a2", "granite feldspar mineral"),
            node(doc, "a3", "basalt column formation"),
        ],
        edges: edges(doc, "a1", "a3"),
    };
    r.update_document(
        &doc_a1,
        &rewrite(&doc_a1, "quartz crystal lattice v2"),
        &[],
        1,
    )
    .expect("r update a1");
    assert_eq!(
        r.community_state(&rc.community_id).expect("r stale"),
        gnosis::CommunityState::Stale
    );

    // Re-derive clears it; the manual summary survives.
    let rd = r.re_derive_community(&rc.community_id).expect("r rederive");
    assert_eq!(rd.summary, "rocks v2");
    assert_eq!(
        r.community_state(&rc.community_id).expect("r fresh"),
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
    r.update_document(&doc_a2, &other(&doc_a2), &[], 1)
        .expect("r update a2");
    assert_eq!(
        r.community_state(&rc.community_id).expect("r fresh 2"),
        gnosis::CommunityState::Fresh
    );

    // Error classes.
    assert!(matches!(
        r.declare_community(
            &[],
            &DeclareCommunityOptions {
                summary: "x".into(),
                wiki_id: wiki
            },
            &author_human()
        )
        .expect_err("r empty"),
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    assert!(matches!(
        r.get_community(&gnosis::CommunityId("comm-nope".into()))
            .expect_err("r missing"),
        gnosis::relate::SpikeError::Store(StoreError::CommunityNotFound)
    ));
}

#[tokio::test]
async fn entity_resolution_outcomes() {
    let (r, rf) = seed_adapter();
    let wiki = rf.wiki_a.clone();
    let a1 = (rf.doc_a1.clone(), NodeId("a1".into()));
    let a2 = (rf.doc_a1.clone(), NodeId("a2".into()));
    let a4 = (rf.doc_a2.clone(), NodeId("a4".into()));

    let mk = || ResolveEntitiesOptions {
        canonical_id: None,
        wiki_id: wiki.clone(),
    };
    let re = r
        .resolve_entities(
            &[a1.clone(), a2.clone(), a4.clone()],
            &mk(),
            &author_human(),
        )
        .expect("r resolve 1");
    assert_eq!(re.canonical_id, a1);
    assert_eq!(re.merged.len(), 2);
    assert_eq!(re.aliases.len(), 2);
    for alias in &re.aliases {
        assert_eq!(alias.canonical, a1);
        assert_ne!(alias.alias, a1);
    }
    for pair in &re.merged {
        assert_eq!(pair.to, a1);
        assert_ne!(pair.from, a1);
    }

    assert_eq!(
        r.entity_alias_canonical(&a2).expect("r alias"),
        Some(a1.clone())
    );
    // Engine-chosen canonical records System/System.
    assert_eq!(
        r.entity_canonical_authorship(&a1).expect("r auth"),
        Some(gnosis::Authorship {
            source: gnosis::AuthorshipSource::System,
            authority: gnosis::Authority::System,
        })
    );

    // Flip the canonical to a4 with an explicit choice: a1/a2 become aliases,
    // a4's authorship is the presented one, a1 loses its entry.
    let flip = ResolveEntitiesOptions {
        canonical_id: Some(a4.clone()),
        wiki_id: wiki,
    };
    let rf2 = r
        .resolve_entities(
            &[a1.clone(), a2.clone(), a4.clone()],
            &flip,
            &author_human(),
        )
        .expect("r flip");
    assert_eq!(rf2.canonical_id, a4);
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
async fn propose_candidate_outcomes() {
    let (r, rf) = seed_adapter();
    let wiki = rf.wiki_a.clone();
    let cite = (rf.doc_a1.clone(), NodeId("a1".into()));

    let candidate = gnosis::CandidateFact {
        fact_key: "cap2".into(),
        value: "x".into(),
        citations: vec![cite.clone()],
    };
    let ro = r
        .propose_candidate_fact(&wiki, &candidate, &author_human())
        .expect("r propose");
    assert!(ro.accepted);
    assert_eq!(
        fact_brief(ro.fact.as_ref().expect("r fact")),
        (
            "cap2".into(),
            "x".into(),
            "doc-1".into(),
            "fact-cap2".into(),
            vec![("doc-1".into(), "a1".into())],
            "Human".into(),
            "HumanSenior".into(),
        )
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
        let rb = r
            .propose_candidate_fact(&wiki, &bad, &author_human())
            .expect("r reject");
        assert!(!rb.accepted);
        assert!(rb.rejection.is_some(), "a rejection reason is carried");
    }

    // Dangling citation and duplicate key are errors.
    let dangling = gnosis::CandidateFact {
        fact_key: "k".into(),
        value: "x".into(),
        citations: vec![(rf.doc_a1.clone(), NodeId("nope".into()))],
    };
    assert!(matches!(
        r.propose_candidate_fact(&wiki, &dangling, &author_human())
            .expect_err("r dangling"),
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    assert!(matches!(
        r.propose_candidate_fact(&wiki, &candidate, &author_human())
            .expect_err("r dup"),
        gnosis::relate::SpikeError::Store(StoreError::ConflictError)
    ));
}

#[tokio::test]
async fn merge_facts_unions_citations() {
    let (r, rf) = seed_adapter();
    let wiki = rf.wiki_a.clone();
    let c1 = (rf.doc_a1.clone(), NodeId("a1".into()));
    let c2 = (rf.doc_a1.clone(), NodeId("a2".into()));

    r.create_fact(
        &wiki,
        &rf.doc_a1,
        None,
        "m1",
        "same",
        std::slice::from_ref(&c1),
        &author_agent(),
    )
    .expect("r m1");
    r.create_fact(
        &wiki,
        &rf.doc_a1,
        None,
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
    let rm = r
        .merge_facts(&keys, &opts, &author_human())
        .expect("r merge");
    assert_eq!(rm.fact_key, "m1");
    assert_eq!(rm.value, "same");
    // Union citations in factKeys order; the higher-authority member's whole
    // Authorship wins.
    assert_eq!(rm.citations.len(), 2);
    assert_eq!(rm.citations[0].1 .0, "a1");
    assert_eq!(rm.citations[1].1 .0, "a2");
    assert_eq!(rm.authorship, author_human());
    assert_eq!(
        r.get_fact(&wiki, "m2").expect("r m2 after").citations,
        vec![c2.clone()]
    );

    // Conflicting values.
    r.create_fact(
        &wiki,
        &rf.doc_a1,
        None,
        "m3",
        "other",
        std::slice::from_ref(&c1),
        &author_human(),
    )
    .expect("r m3");
    let conflict_keys = vec!["m1".to_string(), "m3".to_string()];
    assert!(matches!(
        r.merge_facts(&conflict_keys, &opts, &author_human())
            .expect_err("r conflict"),
        gnosis::relate::SpikeError::Store(StoreError::ConflictError)
    ));

    // Unknown key / empty set.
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
async fn triples_round_trip_and_query() {
    let (r, rf) = seed_adapter();
    let wiki = rf.wiki_a.clone();
    let a1 = (rf.doc_a1.clone(), NodeId("a1".into()));
    let a2 = (rf.doc_a1.clone(), NodeId("a2".into()));
    let a4 = (rf.doc_a2.clone(), NodeId("a4".into()));

    let rt1 = r.add_triple(&a1, "knows", &a2, &wiki).expect("r t1");
    assert_eq!(
        triple_brief(&rt1),
        (
            "doc-1".into(),
            "a1".into(),
            "knows".into(),
            "doc-1".into(),
            "a2".into(),
            "knows".into(),
            String::new(),
        )
    );
    r.add_triple(&a1, "cites", &a4, &wiki).expect("r t2");

    let out_opts = gnosis::GetTriplesFilter {
        direction: gnosis::TripleDirection::Out,
        relation_type: None,
        wiki_id: wiki.clone(),
    };
    let rout = r.get_triples(&a1, &out_opts).expect("r out");
    assert_eq!(
        sorted_triples(&rout),
        vec![
            (
                "doc-1".into(),
                "a1".into(),
                "cites".into(),
                "doc-2".into(),
                "a4".into(),
                "cites".into(),
                String::new(),
            ),
            (
                "doc-1".into(),
                "a1".into(),
                "knows".into(),
                "doc-1".into(),
                "a2".into(),
                "knows".into(),
                String::new(),
            ),
        ]
    );
    assert_eq!(rout.len(), 2);

    let in_opts = gnosis::GetTriplesFilter {
        direction: gnosis::TripleDirection::In,
        relation_type: None,
        wiki_id: wiki.clone(),
    };
    let rin = r.get_triples(&a2, &in_opts).expect("r in");
    assert_eq!(rin.len(), 1);
    assert_eq!(rin[0].relation, "knows");

    let both_opts = gnosis::GetTriplesFilter {
        direction: gnosis::TripleDirection::Both,
        relation_type: Some("knows".into()),
        wiki_id: wiki.clone(),
    };
    let rboth = r.get_triples(&a1, &both_opts).expect("r both");
    assert_eq!(rboth.len(), 1);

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
    let rq = r.query_triples(&pattern, &opts).expect("r q");
    assert_eq!(rq.len(), 2);

    let by_rel = gnosis::TriplePattern {
        subject: None,
        relation: Some("cites".into()),
        object: None,
    };
    let rqr = r.query_triples(&by_rel, &opts).expect("r qr");
    assert_eq!(rqr.len(), 1);

    // Error classes.
    assert!(matches!(
        r.add_triple(&a1, "", &a2, &wiki).expect_err("r empty rel"),
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
    let missing = (rf.doc_a1.clone(), NodeId("nope".into()));
    assert!(matches!(
        r.get_triples(&missing, &out_opts).expect_err("r missing"),
        gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
    ));
}

#[tokio::test]
async fn profile_summary_lists_both_facts() {
    let (r, rf) = seed_adapter();
    let wiki = rf.wiki_a.clone();
    let cite = (rf.doc_a1.clone(), NodeId("a1".into()));
    for (key, value) in [("b", "two"), ("a", "one")] {
        r.create_fact(
            &wiki,
            &rf.doc_a1,
            None,
            key,
            value,
            std::slice::from_ref(&cite),
            &author_human(),
        )
        .expect("r fact");
    }
    let rp = r.get_profile_summary(&wiki).expect("r profile");
    assert_eq!(rp.fact_count, 2);
    let parts: BTreeSet<_> = rp.summary.split("; ").collect();
    assert_eq!(
        parts.len(),
        2,
        "both facts are summarised: {:?}",
        rp.summary
    );
    assert!(parts.iter().any(|p| p.contains("one")));
    assert!(parts.iter().any(|p| p.contains("two")));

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
async fn rag_query_modes() {
    let (r, rf) = seed_adapter();
    let wiki = rf.wiki_a.clone();
    let provider = FixedProvider(vec![1.0, 0.31, 0.0, 0.0]);

    for mode in [QueryMode::Flat, QueryMode::Vector, QueryMode::Hybrid] {
        let options = RagQueryOptions {
            wiki_id: Some(wiki.clone()),
            top_k: Some(3),
            mode: Some(mode),
            ..Default::default()
        };
        let rq = r
            .rag_query("quartz", &options, Some(&provider))
            .await
            .expect("r rag");
        assert_eq!(rq.engine, "gnosis");
        assert_eq!(rq.query, "quartz");
        assert!(!rq.results.is_empty(), "mode {mode:?} returns results");
        match (&mode, &rq.trace) {
            (QueryMode::Flat, gnosis::RagTrace::Flat(t)) => {
                assert_eq!(t.mode, QueryMode::Flat);
                assert_eq!(t.engine, "gnosis");
                assert_eq!(t.top_k, 3);
            }
            (QueryMode::Vector, gnosis::RagTrace::Vector(t)) => {
                assert_eq!(t.mode, QueryMode::Vector);
            }
            (QueryMode::Hybrid, gnosis::RagTrace::Hybrid(_)) => {}
            other => panic!("unexpected trace for {mode:?}: {other:?}"),
        }
    }
    // The flat mode's top-1 is the unambiguous lexical hit.
    let flat = r
        .rag_query(
            "obsidian",
            &RagQueryOptions {
                wiki_id: Some(wiki.clone()),
                top_k: Some(3),
                mode: Some(QueryMode::Flat),
                ..Default::default()
            },
            Some(&provider),
        )
        .await
        .expect("r flat");
    assert_eq!(
        ids(&flat.results).first().cloned(),
        Some(("doc-2".to_string(), "a5".to_string()))
    );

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
            r.rag_query("q", &bad, Some(&provider))
                .await
                .expect_err("r bad"),
            gnosis::relate::SpikeError::Store(StoreError::ValidationError(_))
        ));
    }

    // Audit: the four successful queries are recorded in order, same shape.
    let rl = r.get_query_audit_log().expect("r audit");
    assert_eq!(rl.len(), 4);
    assert_eq!(rl[0].query, "quartz");
    assert_eq!(
        format!("{:?}", rl[0].mode),
        format!("{:?}", QueryMode::Flat)
    );
    assert_eq!(
        format!("{:?}", rl[1].mode),
        format!("{:?}", QueryMode::Vector)
    );
    assert_eq!(
        format!("{:?}", rl[2].mode),
        format!("{:?}", QueryMode::Hybrid)
    );
    assert_eq!(rl[3].query, "obsidian");
}

#[tokio::test]
async fn rag_stream_and_status_match_shape() {
    let (r, rf) = seed_adapter();
    let provider = FixedProvider(vec![1.0, 0.31, 0.0, 0.0]);
    let options = RagQueryOptions {
        wiki_id: Some(rf.wiki_a.clone()),
        top_k: Some(2),
        mode: Some(QueryMode::Hybrid),
        ..Default::default()
    };
    use futures::StreamExt;
    let mut rs = r
        .rag_stream("quartz", &options, Some(&provider))
        .await
        .expect("r stream");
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
    assert_eq!(rids.len(), 2, "top_k=2: {rids:?}");

    let status = r.get_engine_status_with(true);
    assert_eq!(status.state, gnosis::EngineState::Ready);
    assert_eq!(status.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(status.durability, "in-memory");
    assert!(status.subsystems.store && status.subsystems.lexical && status.subsystems.vector);
    assert!(status.subsystems.embedding);
    assert!(!status.subsystems.reranker);
    // Without a wired provider the boot is UNAVAILABLE and the vector leg is not
    // claimed (the honesty rule).
    let bare = r.get_engine_status();
    assert_eq!(bare.state, gnosis::EngineState::Unavailable);
    assert!(!bare.subsystems.vector && !bare.subsystems.embedding);
}

// ---------------------------------------------------------------------------
// Slice 12: graph mode
// ---------------------------------------------------------------------------

#[tokio::test]
async fn graph_mode_traverses_and_blocks() {
    let (r, rf) = seed_adapter();
    let wiki = rf.wiki_a.clone();
    let target = rf.doc_a2.clone();

    // Target doc with a content leaf.
    let t_nodes = vec![node(&target, "t1", "leaf")];
    let t_edges = edges(&target, "t1", "t1");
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
    let src = rf.doc_a1.clone();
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
    r.update_document(&src, &src_graph, &[], 1)
        .expect("r source");

    let options = RagQueryOptions {
        wiki_id: Some(wiki.clone()),
        top_k: Some(5),
        mode: Some(QueryMode::Graph),
        ..Default::default()
    };
    let rq = r.rag_query("q", &options, None).await.expect("r graph");
    assert_eq!(rq.engine, "gnosis");
    assert!(!rq.results.is_empty(), "the chain resolves to a result");
    let scores: Vec<f64> = rq.results.iter().map(|i| i.score).collect();
    assert!(
        scores.windows(2).all(|w| w[0] >= w[1]),
        "hop-decayed scores are non-increasing: {scores:?}"
    );
    assert!(matches!(rq.trace, gnosis::RagTrace::Graph(_)));
    assert!(rq.blocked_by.is_none(), "a resolvable chain is not blocked");

    // A wiki whose only reference has no target/edge is fully blocked.
    let bw2 = r.create_wiki("blocked").expect("r bw");
    let bd2 = r
        .create_document(&bw2.wiki_id, "B", &[], None)
        .expect("r bd");
    let bg = Graph {
        nodes: vec![ref_without_target(&bd2.document_id, "r5")],
        edges: vec![
            Edge {
                source: (bd2.document_id.clone(), NodeId("ROOT".into())),
                target: (bd2.document_id.clone(), NodeId("r5".into())),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (bd2.document_id.clone(), NodeId("r5".into())),
                target: (bd2.document_id.clone(), NodeId("END".into())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    };
    r.update_document(&bd2.document_id, &bg, &[], 0)
        .expect("r bg");
    let bopts = RagQueryOptions {
        wiki_id: Some(bw2.wiki_id.clone()),
        top_k: Some(5),
        mode: Some(QueryMode::Graph),
        ..Default::default()
    };
    let rb = r.rag_query("q", &bopts, None).await.expect("r blocked");
    assert!(rb.results.is_empty());
    assert!(rb.blocked_by.is_some());
}

// ---------------------------------------------------------------------------
// Slice 13: snippets, compression, expand-parent
// ---------------------------------------------------------------------------

#[tokio::test]
async fn compression_and_expand() {
    let (r, rf) = seed_adapter();
    let wiki = rf.wiki_a.clone();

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

    // compression=filter keeps only query-relevant snippets; both quartz hits
    // survive and nothing else does.
    let filtered = RagQueryOptions {
        wiki_id: Some(wiki.clone()),
        top_k: Some(5),
        mode: Some(QueryMode::Flat),
        compression: Some(gnosis::CompressionMode::Filter),
        ..Default::default()
    };
    let rq = r
        .rag_query("quartz", &filtered, None)
        .await
        .expect("r filter");
    assert_eq!(
        ids(&rq.results),
        vec![
            ("doc-1".to_string(), "a1".to_string()),
            ("doc-2".to_string(), "a4".to_string()),
        ]
    );

    // expand=parent fills the parent for the first maxParentContext results.
    let expanded = RagQueryOptions {
        wiki_id: Some(wiki),
        top_k: Some(3),
        mode: Some(QueryMode::Flat),
        expand: Some(gnosis::ExpandMode::Parent),
        max_parent_context: Some(1),
        ..Default::default()
    };
    let rq = r
        .rag_query("quartz", &expanded, None)
        .await
        .expect("r expand");
    assert!(
        rq.results.first().and_then(|i| i.parent.as_ref()).is_some(),
        "the first result carries its parent"
    );
}
