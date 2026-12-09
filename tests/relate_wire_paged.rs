//! Wire slice: paged wiki reads and the change feed.

use gnosis::relate::{wire_handle, RelateStore};
use gnosis::{Edge, EdgeKind, Graph, Node, NodeId, NodeKind};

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
    assert!(resp.body.contains("\"kind\":\"create_document\""));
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

fn create_document_id(store: &RelateStore, title: &str) -> String {
    let resp = wire_handle(store, "POST", "/documents", &create_document_body(title));
    assert_eq!(resp.status, 200, "createDocument {title}");
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    v["payload"]["result"]["document_id"]
        .as_str()
        .expect("document id")
        .to_string()
}

fn create_document_body(title: &str) -> String {
    serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"method": "createDocument", "args": {
            "caller": "u", "wikiId": "wiki-0",
            "body": {"title": title, "tags": null, "author": null}
        }}
    })
    .to_string()
}

fn create_document(store: &RelateStore, title: &str) {
    let resp = wire_handle(store, "POST", "/documents", &create_document_body(title));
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
    assert!(resp.body.contains("\"kind\":\"create_document\""));
}

fn change_data_lines(body: &str) -> Vec<String> {
    body.lines()
        .filter(|l| l.starts_with("data:") && l.contains("\"type\":\"change\""))
        .map(|l| l["data: ".len()..].to_string())
        .collect()
}

/// The landed 7-key `change` frame: exact key set and order, closed `kind`
/// tokens, nullable `wikiId`, id arrays, ISO timestamp — plus the update's
/// six-term `edgeIds` identity.
#[test]
fn change_frames_carry_the_landed_key_set_and_metadata() {
    let store = seed();

    // createDocument through the wire.
    let id = create_document_id(&store, "C");
    let resp = wire_handle(&store, "GET", "/changes", "");
    assert_eq!(resp.status, 200);
    assert!(resp.body.starts_with("event: cursor\n"));
    let frames = change_data_lines(&resp.body);
    assert_eq!(frames.len(), 1, "one frame per committed entry");
    let data = &frames[0];

    // Exact key order: {type, cursor, wikiId, kind, nodeIds, edgeIds, timestamp}.
    let pos = |k: &str| {
        data.find(&format!("\"{k}\""))
            .unwrap_or_else(|| panic!("missing {k}"))
    };
    let keys = [
        "type",
        "cursor",
        "wikiId",
        "kind",
        "nodeIds",
        "edgeIds",
        "timestamp",
    ];
    for pair in keys.windows(2) {
        assert!(pos(pair[0]) < pos(pair[1]), "key order {:?}", keys);
    }

    let v: serde_json::Value = serde_json::from_str(data).expect("frame json");
    assert_eq!(v["type"], "change");
    assert_eq!(v["kind"], "create_document");
    assert_eq!(v["wikiId"], "wiki-0");
    assert!(v["cursor"]
        .as_str()
        .map(|c| !c.is_empty() && c.chars().all(|ch| ch.is_ascii_digit()))
        .unwrap_or(false));
    assert_eq!(v["nodeIds"].as_array().map(|a| a.len()), Some(0));
    assert_eq!(v["edgeIds"].as_array().map(|a| a.len()), Some(0));
    let ts = v["timestamp"].as_str().expect("timestamp");
    assert!(ts.len() >= 20 && ts.contains('T'), "ISO-8601: {ts:?}");

    // updateDocument through the wire → node/edge ids in the frame.
    let doc: serde_json::Value =
        serde_json::from_str(&wire_handle(&store, "GET", &format!("/documents/{id}"), "").body)
            .expect("doc json");
    let revision = doc["payload"]["result"]["revision"]
        .as_u64()
        .expect("revision");
    let update = serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"method": "updateDocument", "args": {
            "caller": "u", "documentId": id,
            "body": {
                "base_revision": revision,
                "graph": {
                    "nodes": [{
                        "document_id": id, "node_id": "n1", "kind": "Content",
                        "value": "quartz text", "fact_key": null, "target": null
                    }],
                    "edges": [
                        {"source": [id, "ROOT"], "target": [id, "n1"], "kind": "DocHead",
                         "state": null, "cross_wiki": false, "relation_type": null},
                        {"source": [id, "n1"], "target": [id, "END"], "kind": "DocEnd",
                         "state": null, "cross_wiki": false, "relation_type": null}
                    ]
                },
                "title": null, "tags": null
            }
        }}
    })
    .to_string();
    let resp = wire_handle(&store, "POST", &format!("/documents/{id}/update"), &update);
    assert_eq!(resp.status, 200, "update: {}", resp.body);

    let resp = wire_handle(&store, "GET", "/changes", "");
    let frames = change_data_lines(&resp.body);
    let last: serde_json::Value = serde_json::from_str(frames.last().expect("frame")).unwrap();
    assert_eq!(last["kind"], "update_document");
    assert_eq!(
        last["nodeIds"].as_array().map(|a| a.len()),
        Some(1),
        "the update's node ids"
    );
    assert_eq!(last["wikiId"], "wiki-0");
    let edges = last["edgeIds"].as_array().expect("edge ids");
    assert_eq!(edges.len(), 2);
    for edge in edges {
        let terms: Vec<serde_json::Value> =
            serde_json::from_str(edge.as_str().expect("edge id is a string")).expect("6 terms");
        assert_eq!(terms.len(), 6, "six-term canonical identity");
    }
}

/// The persisted change floor (and head) survive a durable reopen: a pre-floor
/// cursor is refused after restart, and the retained window resumes at the floor.
#[test]
fn change_floor_and_head_survive_reopen() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path().join("store");
    let path = dir.to_str().expect("utf8 path");

    let floor = {
        let store = RelateStore::open_path(path, 4).expect("open");
        store.set_change_retention(1);
        let wiki = serde_json::json!({
            "schemaVersion": 1,
            "idFormat": "opaque-string-v1",
            "payload": {"method": "createWiki", "args": {"caller": "u", "name": "w"}}
        })
        .to_string();
        assert_eq!(wire_handle(&store, "POST", "/wikis", &wiki).status, 200);
        create_document(&store, "C");
        create_document(&store, "D");
        let floor = store.retention_floor();
        assert!(floor > 0, "the two-row window trimmed the oldest change");
        floor
    };

    let store = RelateStore::open_path(path, 4).expect("reopen");
    assert_eq!(store.retention_floor(), floor, "the floor is restored");
    let resp = wire_handle(&store, "GET", "/changes?since=0", "");
    assert_eq!(resp.status, 400, "a pre-floor cursor is refused");
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["code"], "resync_required");

    let resp = wire_handle(&store, "GET", "/changes", "");
    assert_eq!(resp.status, 200, "the retained window resumes at the floor");
    assert!(resp.body.contains("event: change"));
}

/// A stale-base update is the landed optimistic-concurrency conflict: 409
/// `conflict`, never a 502, and the document is unchanged.
#[test]
fn stale_base_update_is_a_409_conflict() {
    let store = seed();
    let doc = store
        .get_document(&gnosis::DocumentId("doc-1".into()))
        .expect("get")
        .expect("doc");
    let doc_id = doc.document_id.0.clone();
    let graph = serde_json::to_value(&doc.graph).expect("graph json");
    let update = |base: u64| {
        serde_json::json!({
            "schemaVersion": 1,
            "idFormat": "opaque-string-v1",
            "payload": {"method": "updateDocument", "args": {
                "caller": "u", "documentId": doc_id,
                "body": {"base_revision": base, "graph": graph,
                         "title": null, "tags": null}
            }}
        })
        .to_string()
    };
    let resp = wire_handle(
        &store,
        "POST",
        &format!("/documents/{doc_id}/update"),
        &update(doc.revision),
    );
    assert_eq!(resp.status, 200, "first commit: {}", resp.body);
    let resp = wire_handle(
        &store,
        "POST",
        &format!("/documents/{doc_id}/update"),
        &update(doc.revision),
    );
    assert_eq!(resp.status, 409, "stale base: {}", resp.body);
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["payload"]["error"]["code"], "conflict");
}

/// Concurrent mutating wire calls each receive their own journal seq: the
/// returned commit tokens are unique, contiguous and strictly increasing.
#[test]
fn concurrent_mutations_get_unique_contiguous_tokens() {
    let store = seed();
    let before = store.change_cursor().expect("cursor");
    let store_ref = &store;
    let tokens: Vec<u64> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..8)
            .map(|i| {
                s.spawn(move || {
                    let resp = wire_handle(
                        store_ref,
                        "POST",
                        "/documents",
                        &create_document_body(&format!("T{i}")),
                    );
                    assert_eq!(resp.status, 200, "{}", resp.body);
                    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
                    v["payload"]["commitToken"]
                        .as_str()
                        .expect("token")
                        .parse::<u64>()
                        .expect("decimal token")
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("thread"))
            .collect()
    });
    let mut sorted = tokens.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), 8, "every token is distinct: {tokens:?}");
    assert_eq!(
        sorted[0],
        before + 1,
        "the first token follows the prior head"
    );
    assert_eq!(sorted[7], before + 8, "the window is contiguous");
}
