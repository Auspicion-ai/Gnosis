//! The Option A spine: prove that the highest-risk parity items are reachable
//! on the vendored engine — schema/external ids, BM25, ANN, exact RRF, and the
//! monotonic commit sequence — and that the lexical leg agrees with Gnosis's
//! landed BM25 on an unambiguous query.

use gnosis::relate::{rrf, RelateEngine, SpikeNode};
use gnosis::{
    CreateDocumentRequest, DocumentId, Edge, EdgeKind, Graph, LegacyStore, Node, NodeId, NodeKind,
    RagStore, UpdateDocumentRequest,
};

fn corpus() -> Vec<SpikeNode> {
    vec![
        SpikeNode {
            node_id: "n1".into(),
            text: "quartz crystal lattice".into(),
            embedding: Some(vec![1.0, 0.0, 0.0]),
        },
        SpikeNode {
            node_id: "n2".into(),
            text: "granite and feldspar".into(),
            embedding: Some(vec![0.9, 0.1, 0.0]),
        },
        SpikeNode {
            node_id: "n3".into(),
            text: "basalt columns".into(),
            embedding: Some(vec![0.0, 1.0, 0.0]),
        },
    ]
}

#[test]
fn schema_bootstraps_and_crud_roundtrips() {
    let engine = RelateEngine::open_memory(3).expect("open");
    let (wiki, bookmark) = engine.create_wiki("geology").expect("wiki");
    assert_eq!(wiki, "wiki-0");
    assert!(bookmark.is_some(), "a write reports its commit bookmark");

    let (doc, _) = engine.create_document(&wiki, "Minerals").expect("doc");
    assert_eq!(doc, "doc-1");

    for node in corpus() {
        engine.add_node(&wiki, &doc, &node).expect("node");
    }

    let hits = engine.bm25(&wiki, "quartz", 5).expect("bm25");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].document_id, doc);
    assert_eq!(hits[0].node_id, "n1");
}

#[test]
fn fulltext_leg_is_bm25_ranked_and_wiki_scoped() {
    let engine = RelateEngine::open_memory(3).expect("open");
    let (w1, _) = engine.create_wiki("one").expect("w1");
    let (w2, _) = engine.create_wiki("two").expect("w2");
    let (d1, _) = engine.create_document(&w1, "A").expect("d1");
    let (d2, _) = engine.create_document(&w2, "B").expect("d2");
    engine
        .add_node(
            &w1,
            &d1,
            &SpikeNode {
                node_id: "n1".into(),
                text: "quartz crystal".into(),
                embedding: None,
            },
        )
        .expect("n1");
    engine
        .add_node(
            &w2,
            &d2,
            &SpikeNode {
                node_id: "n1".into(),
                text: "quartz crystal".into(),
                embedding: None,
            },
        )
        .expect("n2");

    let hits = engine.bm25(&w1, "quartz", 5).expect("bm25");
    assert_eq!(hits.len(), 1, "the wiki filter keeps the other wiki out");
    assert_eq!(hits[0].document_id, d1);
}

#[test]
fn vector_leg_returns_nearest_by_cosine() {
    let engine = RelateEngine::open_memory(3).expect("open");
    let (wiki, _) = engine.create_wiki("vectors").expect("wiki");
    let (doc, _) = engine.create_document(&wiki, "V").expect("doc");
    for node in corpus() {
        engine.add_node(&wiki, &doc, &node).expect("node");
    }

    let hits = engine.vector(&wiki, &[1.0, 0.0, 0.0], 2).expect("vector");
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].node_id, "n1");
    assert_eq!(hits[1].node_id, "n2");
    assert!(hits[0].score >= hits[1].score, "scores descend: {:?}", hits);
}

#[test]
fn rrf_is_bit_identical_to_the_gnosis_rule() {
    // Two lists with an exact tie across keys; the rule must break it by
    // (documentId, nodeId) ascending, not by list order.
    let lists = vec![
        vec![
            ("doc-1".to_string(), "n1".to_string()),
            ("doc-1".to_string(), "n2".to_string()),
        ],
        vec![
            ("doc-1".to_string(), "n2".to_string()),
            ("doc-1".to_string(), "n1".to_string()),
        ],
    ];
    let got = rrf(&lists, 10);
    assert_eq!(
        got,
        vec![
            ("doc-1".to_string(), "n1".to_string()),
            ("doc-1".to_string(), "n2".to_string()),
        ]
    );

    let gnosis_lists: Vec<Vec<(DocumentId, NodeId)>> = lists
        .iter()
        .map(|l| {
            l.iter()
                .map(|(d, n)| (DocumentId(d.clone()), NodeId(n.clone())))
                .collect()
        })
        .collect();
    let expected: Vec<(String, String)> = gnosis::rrf_fuse(&gnosis_lists, 10)
        .into_iter()
        .map(|(d, n)| (d.0, n.0))
        .collect();
    assert_eq!(got, expected);
}

#[test]
fn hybrid_fuses_the_two_real_legs() {
    let engine = RelateEngine::open_memory(3).expect("open");
    let (wiki, _) = engine.create_wiki("hybrid").expect("wiki");
    let (doc, _) = engine.create_document(&wiki, "H").expect("doc");
    for node in corpus() {
        engine.add_node(&wiki, &doc, &node).expect("node");
    }

    // "quartz" is lexical-only (n1); the query vector is nearest n2 → the
    // fusion must contain both, n1 first (it is rank 1 in its only list and
    // ties are broken by id).
    let fused = engine
        .hybrid(&wiki, "quartz", &[0.9, 0.1, 0.0], 3)
        .expect("hybrid");
    assert_eq!(fused[0], (doc.clone(), "n1".to_string()));
    assert!(fused.iter().any(|(_, n)| n == "n2"));
}

#[test]
fn tantivy_and_relate_fts_agree_on_the_top_hit() {
    let engine = RelateEngine::open_memory(3).expect("open");
    let (wiki, _) = engine.create_wiki("agree").expect("wiki");
    let (doc, _) = engine.create_document(&wiki, "A").expect("doc");
    for node in corpus() {
        engine.add_node(&wiki, &doc, &node).expect("node");
    }
    let tan = engine.bm25(&wiki, "quartz", 5).expect("tantivy");
    let rel = engine.bm25_relate(&wiki, "quartz", 5).expect("relate fts");
    assert_eq!(tan[0].node_id, rel[0].node_id);
    assert_eq!(tan[0].document_id, rel[0].document_id);
}

#[test]
fn lexical_sidecar_is_rebuilt_from_the_graph_on_reopen() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let store = tmp.path().join("store");
    let path = store.to_str().expect("utf8 path");

    {
        let engine = RelateEngine::open_path(path, 3).expect("open");
        let (wiki, _) = engine.create_wiki("durable").expect("wiki");
        let (doc, _) = engine.create_document(&wiki, "D").expect("doc");
        engine
            .add_nodes_batch(&wiki, &doc, &corpus())
            .expect("batch");
        assert_eq!(
            engine.bm25(&wiki, "quartz", 5).expect("bm25")[0].node_id,
            "n1"
        );
        assert_eq!(engine.lexical_num_docs(), 3);
    }

    // The sidecar is derived: a fresh process rebuilds it from the graph.
    let engine = RelateEngine::open_path(path, 3).expect("reopen");
    assert_eq!(engine.lexical_num_docs(), 3);
    let hits = engine.bm25("wiki-0", "quartz", 5).expect("rebuilt bm25");
    assert_eq!(hits[0].document_id, "doc-1");
    assert_eq!(hits[0].node_id, "n1");
}

#[test]
fn commit_sequence_is_monotonic_across_writes() {
    let engine = RelateEngine::open_memory(3).expect("open");
    let (_, b1) = engine.create_wiki("one").expect("w1");
    let (_, b2) = engine.create_wiki("two").expect("w2");
    let s1 = RelateEngine::commit_seq_of(b1.as_deref().expect("bookmark 1")).expect("parse 1");
    let s2 = RelateEngine::commit_seq_of(b2.as_deref().expect("bookmark 2")).expect("parse 2");
    assert!(s2 > s1, "commit sequence advances: {s1} then {s2}");
}

/// The parity check that matters for the read path: the same corpus in the
/// landed engine and in relate, one unambiguous query, the same top hit.
#[tokio::test]
async fn lexical_top_hit_agrees_with_the_landed_engine() {
    let store = LegacyStore::new();
    let wiki = store.create_wiki("parity").await.expect("wiki");
    let doc = store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: "Minerals".into(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc");

    let nodes: Vec<Node> = corpus()
        .into_iter()
        .map(|n| Node {
            document_id: doc.document_id.clone(),
            node_id: NodeId(n.node_id),
            kind: NodeKind::Content,
            value: Some(n.text),
            fact_key: None,
            target: None,
        })
        .collect();
    // §4.1: a valid Provident graph carries exactly one doc-head and one
    // doc-end; `update_document` refuses a bare node set.
    let first = nodes[0].node_id.clone();
    let edges = vec![
        Edge {
            source: (doc.document_id.clone(), NodeId("ROOT".into())),
            target: (doc.document_id.clone(), first.clone()),
            kind: EdgeKind::DocHead,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
        Edge {
            source: (doc.document_id.clone(), first),
            target: (doc.document_id.clone(), NodeId("END".into())),
            kind: EdgeKind::DocEnd,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
    ];
    store
        .update_document(
            &doc.document_id,
            UpdateDocumentRequest {
                base_revision: 0,
                graph: Graph { nodes, edges },
                title: None,
                tags: None,
            },
        )
        .await
        .expect("update");

    let landed = store
        .bm25_search(&wiki.wiki_id, "quartz", 5)
        .await
        .expect("landed bm25");
    assert_eq!(landed[0].node_id.0, "n1");

    let engine = RelateEngine::open_memory(3).expect("open");
    let (w, _) = engine.create_wiki("parity").expect("wiki");
    let (d, _) = engine.create_document(&w, "Minerals").expect("doc");
    for node in corpus() {
        engine.add_node(&w, &d, &node).expect("node");
    }
    let ported = engine.bm25(&w, "quartz", 5).expect("ported bm25");
    assert_eq!(ported[0].node_id, "n1");
    assert_eq!(ported[0].document_id, d);
}
