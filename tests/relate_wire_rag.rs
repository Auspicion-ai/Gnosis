//! Wire slice: ragQuery, SSE, status, maintenance and an override route.

use std::future::Future;
use std::pin::Pin;

use gnosis::crud::{encode_crud_request, CrudRequestArgs};
use gnosis::relate::{wire_handle, wire_handle_async, RelateStore};
use gnosis::{
    CrudMethod, Edge, EdgeKind, EmbeddingProvider, Graph, LegacyStore, Node, NodeId, NodeKind,
    StoreError, UpdateDocumentRequest,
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

fn node(doc: &gnosis::DocumentId, id: &str, text: &str) -> Node {
    Node {
        document_id: doc.clone(),
        node_id: NodeId(id.into()),
        kind: NodeKind::Content,
        value: Some(text.into()),
        fact_key: None,
        target: None,
    }
}

fn seed() -> RelateStore {
    let store = RelateStore::open_memory(4).expect("adapter");
    let wiki = store.create_wiki("w").expect("wiki");
    let doc = store
        .create_document(&wiki.wiki_id, "D", &[], None)
        .expect("doc");
    let graph = Graph {
        nodes: vec![
            node(&doc.document_id, "a1", "quartz crystal lattice"),
            node(&doc.document_id, "a2", "granite feldspar"),
        ],
        edges: vec![
            Edge {
                source: (doc.document_id.clone(), NodeId("ROOT".into())),
                target: (doc.document_id.clone(), NodeId("a1".into())),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (doc.document_id.clone(), NodeId("a2".into())),
                target: (doc.document_id.clone(), NodeId("END".into())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    };
    store
        .update_document(
            &doc.document_id,
            &graph,
            &[(NodeId("a1".into()), vec![1.0, 0.0, 0.0, 0.0])],
            0,
        )
        .expect("seed");
    store
}

#[tokio::test]
async fn rag_query_sse_status_maintenance_and_override() {
    let store = seed();
    let body = serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"query": "quartz", "wikiId": "wiki-0", "topK": 3, "mode": "flat"}
    })
    .to_string();
    let resp = wire_handle_async(&store, "POST", "/rag/query", &body, None).await;
    assert_eq!(resp.status, 200);
    let env = gnosis::Envelope::from_json(&resp.body).expect("envelope");
    let result = gnosis::codecs::decode_result(&env).expect("result");
    let want = store
        .bm25(&gnosis::WikiId("wiki-0".into()), "quartz", 3)
        .expect("bm25");
    let got: Vec<(String, String)> = result
        .results
        .iter()
        .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
        .collect();
    let want: Vec<(String, String)> = want
        .iter()
        .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
        .collect();
    assert_eq!(got, want);

    // SSE: one result frame and one done frame.
    let resp = wire_handle_async(
        &store,
        "GET",
        "/rag/stream?query=quartz&topK=2&mode=flat",
        "",
        None,
    )
    .await;
    assert_eq!(resp.status, 200);
    assert_eq!(resp.content_type, "text/event-stream");
    assert!(resp.body.contains("event: result"));
    assert!(resp.body.contains("event: done"));

    // Status report.
    let resp = wire_handle(&store, "GET", "/engine/status", "");
    assert_eq!(resp.status, 200);
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["schemaVersion"], 1);
    assert_eq!(v["durability"], "in-memory");

    // Maintenance rebuild.
    let resp = wire_handle(&store, "POST", "/engine/maintenance", "");
    assert_eq!(resp.status, 200);

    // Override: declareCommunity.
    let body = serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {
            "method": "declareCommunity",
            "args": {
                "caller": "u",
                "authorship": {"source": "Human", "authority": "HumanSenior"},
                "nodeIds": [["doc-1", "a1"], ["doc-1", "a2"]],
                "summary": "cluster",
                "wikiId": "wiki-0"
            }
        }
    })
    .to_string();
    let resp = wire_handle(&store, "POST", "/graph/communities", &body);
    assert_eq!(resp.status, 200);
    let env = gnosis::Envelope::from_json(&resp.body).expect("envelope");
    let v = &env.payload;
    assert_eq!(v["resultVersion"], 2);
    let token = v["commitToken"].as_str().expect("override commit token");
    assert!(token.parse::<u64>().is_ok());
    assert!(v["result"]["communityId"]
        .as_str()
        .unwrap_or_default()
        .starts_with("comm-"));

    // The community is readable through the store.
    let id = gnosis::CommunityId(v["result"]["communityId"].as_str().unwrap().to_string());
    assert_eq!(
        store.community_state(&id).expect("state"),
        gnosis::CommunityState::Fresh
    );

    // Status honesty: a wired provider reads READY + embedding; none reads
    // UNAVAILABLE with the vector leg unclaimed.
    let provider = FixedProvider(vec![1.0, 0.31, 0.0, 0.0]);
    let resp = wire_handle_async(&store, "GET", "/engine/status", "", Some(&provider)).await;
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["state"], "Ready");
    assert_eq!(v["subsystems"]["embedding"], true);
    let resp = wire_handle(&store, "GET", "/engine/status", "");
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["state"], "Unavailable");
    assert_eq!(v["subsystems"]["vector"], false);

    // A wire update with a provider embeds its nodes (the slice-9 gap).
    let doc = gnosis::DocumentId("doc-1".into());
    let graph = Graph {
        nodes: vec![
            node(&doc, "a1", "quartz crystal lattice"),
            node(&doc, "a2", "granite feldspar"),
            node(&doc, "a3", "obsidian glass"),
        ],
        edges: vec![
            Edge {
                source: (doc.clone(), NodeId("ROOT".into())),
                target: (doc.clone(), NodeId("a1".into())),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (doc.clone(), NodeId("a3".into())),
                target: (doc.clone(), NodeId("END".into())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    };
    let body = encode_crud_request(
        CrudMethod::UpdateDocument,
        CrudRequestArgs::UpdateDocument {
            caller: "u".into(),
            document_id: doc.clone(),
            body: UpdateDocumentRequest {
                base_revision: 1,
                graph,
                title: None,
                tags: None,
            },
        },
    )
    .to_json()
    .expect("encode");
    let resp = wire_handle_async(
        &store,
        "POST",
        "/documents/:id/update",
        &body,
        Some(&provider),
    )
    .await;
    assert_eq!(resp.status, 200);
    let hits = store
        .engine()
        .vector("wiki-0", &[1.0, 0.31, 0.0, 0.0], 10)
        .expect("vector");
    assert!(
        hits.iter().any(|h| h.node_id == "a3"),
        "the wire-written node is in the ANN leg"
    );
}

// Keep the landed store import used so the file also type-checks the trait path.
#[allow(dead_code)]
fn _landed() -> LegacyStore {
    LegacyStore::new()
}
