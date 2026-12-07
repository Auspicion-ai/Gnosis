//! Performance probe: the same corpus, the same lexical query, both engines.
//!
//!     cargo run --manifest-path crates/gnosis-relate/Cargo.toml --release --example bench -- 5000
//!
//! What it measures (median of 50 runs, microseconds):
//!   * Gnosis `bm25_search` — a scan-and-score over every node, per query.
//!   * relate `FULLTEXT INDEX` — the persisted BM25 index.
//!   * relate `VECTOR INDEX` — ANN over 64-dim embeddings (Gnosis has no ANN;
//!     its vector leg is a brute-force cosine over a boot-time snapshot).
//!
//! It is a smoke-level probe, not a benchmark harness: single-threaded, one
//! process, no warm-up discipline. Its job is to show the *shape* of the gap.

use std::time::{Duration, Instant};

use gnosis::{
    CreateDocumentRequest, Edge, EdgeKind, Graph, Node, NodeId, NodeKind, RagStore, Store,
    UpdateDocumentRequest,
};
use gnosis_relate::{RelateEngine, SpikeNode};

const DIM: usize = 64;

fn corpus(n: usize) -> Vec<SpikeNode> {
    (0..n)
        .map(|i| {
            let mut embedding = Vec::with_capacity(DIM);
            for d in 0..DIM {
                // Deterministic pseudo-random, unit-ish scale.
                let x = ((i * 31 + d * 17) % 97) as f32 / 97.0;
                embedding.push(x);
            }
            SpikeNode {
                node_id: format!("n{i}"),
                // One rare token per node (`term{i}`) + shared filler.
                text: format!(
                    "document {i} covers topic{} with the rare token term{i} and filler words",
                    i % 100
                ),
                embedding: Some(embedding),
            }
        })
        .collect()
}

fn median(mut samples: Vec<Duration>) -> Duration {
    samples.sort();
    samples[samples.len() / 2]
}

fn time<F: FnMut()>(runs: usize, mut f: F) -> Duration {
    let mut samples = Vec::with_capacity(runs);
    for _ in 0..runs {
        let t = Instant::now();
        f();
        samples.push(t.elapsed());
    }
    median(samples)
}

fn main() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let n: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(2_000);
    let runs = 50;
    println!("corpus: {n} nodes, {DIM}-dim embeddings, median of {runs} runs\n");

    // ---- relate -----------------------------------------------------------
    let engine = RelateEngine::open_memory(DIM).expect("relate open");
    let (wiki, _) = engine.create_wiki("bench").expect("wiki");
    let (doc, _) = engine.create_document(&wiki, "Bench").expect("doc");
    let nodes = corpus(n);
    let t = Instant::now();
    engine
        .add_nodes_batch(&wiki, &doc, &nodes)
        .expect("batch ingest");
    let ingest = t.elapsed();

    let bm25 = time(runs, || {
        let hits = engine.bm25(&wiki, "term42", 10).expect("tantivy bm25");
        assert!(!hits.is_empty());
    });
    let bm25_relate = time(runs, || {
        let hits = engine.bm25_relate(&wiki, "term42", 10).expect("relate fts");
        assert!(!hits.is_empty());
    });
    let qvec = &nodes[42].embedding.clone().expect("embedding");
    let vector = time(runs, || {
        let hits = engine.vector(&wiki, qvec, 10).expect("vector");
        assert!(!hits.is_empty());
    });
    let hybrid = time(runs, || {
        let hits = engine.hybrid(&wiki, "term42", qvec, 10).expect("hybrid");
        assert!(!hits.is_empty());
    });

    // ---- gnosis -----------------------------------------------------------
    let store = Store::new();
    let gwiki = rt
        .block_on(store.create_wiki("bench"))
        .expect("gnosis wiki");
    let gdoc = rt
        .block_on(store.create_document(
            &gwiki.wiki_id,
            CreateDocumentRequest {
                title: "Bench".into(),
                tags: None,
                author: None,
            },
        ))
        .expect("gnosis doc");
    let gnodes: Vec<Node> = nodes
        .iter()
        .map(|s| Node {
            document_id: gdoc.document_id.clone(),
            node_id: NodeId(s.node_id.clone()),
            kind: NodeKind::Content,
            value: Some(s.text.clone()),
            fact_key: None,
            target: None,
        })
        .collect();
    // §4.1: exactly one doc-head and one doc-end.
    let first = gnodes[0].node_id.clone();
    let edges = vec![
        Edge {
            source: (gdoc.document_id.clone(), NodeId("ROOT".into())),
            target: (gdoc.document_id.clone(), first.clone()),
            kind: EdgeKind::DocHead,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
        Edge {
            source: (gdoc.document_id.clone(), first),
            target: (gdoc.document_id.clone(), NodeId("END".into())),
            kind: EdgeKind::DocEnd,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
    ];
    let t = Instant::now();
    rt.block_on(store.update_document(
        &gdoc.document_id,
        UpdateDocumentRequest {
            base_revision: 0,
            graph: Graph {
                nodes: gnodes,
                edges,
            },
            title: None,
            tags: None,
        },
    ))
    .expect("gnosis ingest");
    let g_ingest = t.elapsed();

    let g_bm25 = time(runs, || {
        let hits = rt
            .block_on(store.bm25_search(&gwiki.wiki_id, "term42", 10))
            .expect("gnosis bm25");
        assert!(!hits.is_empty());
    });

    println!("{:<28} {:>14}", "operation", "median");
    println!("{:-<44}", "");
    println!("{:<28} {:>11.2} ms", "ingest (graph + lexical)", ms(ingest));
    println!(
        "{:<28} {:>11.2} ms",
        "gnosis ingest (one doc)",
        ms(g_ingest)
    );
    println!("{:<28} {:>11.2} us", "tantivy BM25 (D-6b)", us(bm25));
    println!("{:<28} {:>11.2} us", "relate FTS (scan)", us(bm25_relate));
    println!("{:<28} {:>11.2} us", "gnosis lexical (scan)", us(g_bm25));
    println!("{:<28} {:>11.2} us", "relate vector (ANN)", us(vector));
    println!(
        "{:<28} {:>11.2} us",
        "relate hybrid (BM25+ANN+RRF)",
        us(hybrid)
    );
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

fn us(d: Duration) -> f64 {
    d.as_secs_f64() * 1e6
}
