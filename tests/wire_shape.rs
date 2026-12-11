//! D-36/D-38 pin: the result bodies are snake_case and `trace` is externally
//! tagged. These are the measured shapes the consumer reports asked the engine
//! to state; this target keeps them from drifting silently.
//!
//! Contract: `docs/specs/engine-wire-contract.md` §17.

use gnosis::{
    DocumentId, NodeId, QueryMode, RagResult, RagResultItem, RagTrace, Source, TraceDescriptor,
};

fn keys(value: &serde_json::Value) -> Vec<&str> {
    value
        .as_object()
        .expect("object")
        .keys()
        .map(String::as_str)
        .collect()
}

#[test]
fn result_bodies_are_snake_case() {
    let item = RagResultItem {
        document_id: DocumentId("d1".into()),
        node_id: NodeId("n1".into()),
        score: 1.0,
        snippet: "s".into(),
        source: Source::Local,
        parent: None,
        stale: None,
    };
    let v = serde_json::to_value(&item).expect("item");
    assert_eq!(
        keys(&v),
        [
            "document_id",
            "node_id",
            "score",
            "snippet",
            "source",
            "parent",
            "stale"
        ],
        "result items are snake_case (D-36)"
    );
    assert_eq!(v["source"], "Local");

    let result = RagResult {
        query: "q".into(),
        results: vec![item],
        engine: "gnosis".into(),
        citations: vec![(DocumentId("d1".into()), NodeId("n1".into()))],
        trace: RagTrace::Flat(TraceDescriptor {
            mode: QueryMode::Flat,
            engine: "gnosis".into(),
            top_k: 3,
            source: Source::Local,
        }),
        blocked_by: None,
    };
    let r = serde_json::to_value(&result).expect("result");
    assert_eq!(
        keys(&r),
        [
            "query",
            "results",
            "engine",
            "citations",
            "trace",
            "blocked_by"
        ],
        "the result envelope is snake_case (D-36)"
    );
    assert!(
        r["blocked_by"].is_null(),
        "blocked_by is present and null when nothing blocked"
    );
}

#[test]
fn trace_is_externally_tagged() {
    let flat = RagTrace::Flat(TraceDescriptor {
        mode: QueryMode::Flat,
        engine: "gnosis".into(),
        top_k: 3,
        source: Source::Local,
    });
    let t = serde_json::to_value(&flat).expect("flat");
    assert!(t.get("Flat").is_some(), "the variant is the key: {t}");
    assert!(
        t.get("mode").is_none(),
        "payload.trace.mode is not on the wrapper (D-38)"
    );
    assert_eq!(t["Flat"]["mode"], "Flat");
    assert_eq!(t["Flat"]["top_k"], 3);
    assert_eq!(t["Flat"]["source"], "Local");

    let graph = serde_json::to_value(RagTrace::Graph(Vec::new())).expect("graph");
    assert_eq!(graph, serde_json::json!({ "Graph": [] }));
}
