//! Wire slice: paged wiki reads and the change feed.

use gnosis::{Edge, EdgeKind, Graph, Node, NodeId, NodeKind};
use gnosis_relate::{wire_handle, RelateStore};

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
    for (title, ids) in [("A", ("a1", "a2")), ("B", ("b1", "b2"))] {
        let doc = store
            .create_document(&wiki.wiki_id, title, &[], None)
            .expect("doc");
        let graph = Graph {
            nodes: vec![
                node(&doc.document_id, ids.0, "quartz one"),
                node(&doc.document_id, ids.1, "granite two"),
            ],
            edges: vec![
                Edge {
                    source: (doc.document_id.clone(), NodeId("ROOT".into())),
                    target: (doc.document_id.clone(), NodeId(ids.0.into())),
                    kind: EdgeKind::DocHead,
                    state: None,
                    cross_wiki: false,
                    relation_type: None,
                },
                Edge {
                    source: (doc.document_id.clone(), NodeId(ids.0.into())),
                    target: (doc.document_id.clone(), NodeId(ids.1.into())),
                    kind: EdgeKind::NextSection,
                    state: None,
                    cross_wiki: false,
                    relation_type: None,
                },
                Edge {
                    source: (doc.document_id.clone(), NodeId(ids.1.into())),
                    target: (doc.document_id.clone(), NodeId("END".into())),
                    kind: EdgeKind::DocEnd,
                    state: None,
                    cross_wiki: false,
                    relation_type: None,
                },
            ],
        };
        store
            .update_document(&doc.document_id, &graph, &[], 0)
            .expect("graph");
    }
    store
}

#[test]
fn paged_reads_and_change_feed() {
    let store = seed();

    // Nodes: two pages of two.
    let resp = wire_handle(&store, "GET", "/wikis/wiki-0/nodes?page_size=2", "");
    assert_eq!(resp.status, 200);
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["total"], 4);
    assert_eq!(v["items"].as_array().map(|a| a.len()), Some(2));
    let cursor = v["cursor"].as_str().expect("next cursor").to_string();
    assert!(cursor.contains(':'));
    let path = format!("/wikis/wiki-0/nodes?page_size=2&cursor={cursor}");
    let resp = wire_handle(&store, "GET", &path, "");
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["items"].as_array().map(|a| a.len()), Some(2));
    assert!(v["cursor"].as_str().is_some());

    // Edges: first page of two, then the rest.
    let resp = wire_handle(&store, "GET", "/wikis/wiki-0/edges?page_size=2", "");
    assert_eq!(resp.status, 200);
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["total"], 6);
    assert_eq!(v["items"].as_array().map(|a| a.len()), Some(2));
    let cursor = v["cursor"].as_str().expect("next cursor").to_string();
    let path = format!("/wikis/wiki-0/edges?page_size=2&cursor={cursor}");
    let resp = wire_handle(&store, "GET", &path, "");
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["items"].as_array().map(|a| a.len()), Some(2));

    // No changes yet.
    let resp = wire_handle(&store, "GET", "/changes", "");
    assert_eq!(resp.status, 200);
    assert_eq!(resp.content_type, "text/event-stream");
    assert!(resp.body.contains("event: cursor"));
    assert!(!resp.body.contains("event: change"));

    // A wire mutation records a change event.
    let body = serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"method": "createDocument", "args": {
            "caller": "u", "wikiId": "wiki-0",
            "body": {"title": "C", "tags": null, "author": null}
        }}
    })
    .to_string();
    let resp = wire_handle(&store, "POST", "/documents", &body);
    assert_eq!(resp.status, 200);

    let resp = wire_handle(&store, "GET", "/changes?since=0", "");
    assert!(resp.body.contains("event: change"));
    assert!(resp.body.contains("\"kind\":\"createDocument\""));
    let cursor = resp
        .body
        .lines()
        .find(|l| l.starts_with("data:") && l.contains("\"type\":\"cursor\""))
        .and_then(|l| l.split("\"cursor\":\"").nth(1))
        .and_then(|s| s.split('"').next())
        .expect("cursor value")
        .to_string();

    // Consumed cursor: no change frames.
    let resp = wire_handle(&store, "GET", &format!("/changes?since={cursor}"), "");
    assert!(!resp.body.contains("event: change"));
}

fn create_document(store: &RelateStore, title: &str) {
    let body = serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"method": "createDocument", "args": {
            "caller": "u", "wikiId": "wiki-0",
            "body": {"title": title, "tags": null, "author": null}
        }}
    })
    .to_string();
    let resp = wire_handle(store, "POST", "/documents", &body);
    assert_eq!(resp.status, 200, "createDocument {title}");
}

#[test]
fn change_retention_trims_and_refuses_stale_cursors() {
    let store = seed();
    store.set_change_retention(2);

    // Three mutating wire requests: the third trims the oldest row.
    create_document(&store, "C");
    create_document(&store, "D");
    create_document(&store, "E");

    let floor = store.retention_floor();
    assert!(floor > 0, "the trim advanced the floor");

    // A cursor before the retained window is refused with `resync_required`.
    let resp = wire_handle(&store, "GET", "/changes?since=0", "");
    assert_eq!(resp.status, 400);
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["code"], "resync_required");

    // At the floor the two retained events are served; the tail cursor is the
    // latest recorded sequence.
    let resp = wire_handle(&store, "GET", &format!("/changes?since={floor}"), "");
    assert_eq!(resp.status, 200);
    assert_eq!(resp.body.matches("event: change").count(), 2);
    assert!(resp.body.contains("\"kind\":\"createDocument\""));
}
