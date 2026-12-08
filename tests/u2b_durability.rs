//! U2b — the relate adapter's durable surface: C-3 (one commit per mutation),
//! C-4 (the fence maps to 503 `persistence_unavailable`), the three-valued
//! `durability` axis, restart-stable token/cursor, and Q-5's fail-closed
//! dimension policy.

use gnosis::relate::{wire_handle, PortStore, RelateStore};
use gnosis::{DocState, Envelope, StoreError};

fn envelope(method: &str, args: serde_json::Value) -> String {
    serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"method": method, "args": args}
    })
    .to_string()
}

fn create_wiki(store: &RelateStore, name: &str) -> u64 {
    let body = envelope(
        "createWiki",
        serde_json::json!({"caller": "u", "name": name}),
    );
    let resp = wire_handle(store, "POST", "/wikis", &body);
    assert_eq!(resp.status, 200, "createWiki: {}", resp.body);
    token_of(&resp).expect("createWiki token")
}

fn create_document(store: &RelateStore, wiki: &str, title: &str) -> (String, u64) {
    let body = envelope(
        "createDocument",
        serde_json::json!({
            "caller": "u", "wikiId": wiki,
            "body": {"title": title, "tags": null, "author": null}
        }),
    );
    let resp = wire_handle(store, "POST", "/documents", &body);
    assert_eq!(resp.status, 200, "createDocument: {}", resp.body);
    let env = Envelope::from_json(&resp.body).expect("envelope");
    let id = env.payload["result"]["document_id"]
        .as_str()
        .expect("document id")
        .to_string();
    (id, token_of(&resp).expect("createDocument token"))
}

fn token_of(resp: &gnosis::relate::WireResponse) -> Option<u64> {
    let env = Envelope::from_json(&resp.body).ok()?;
    env.payload
        .get("commitToken")
        .and_then(|t| t.as_str())
        .and_then(|s| s.parse().ok())
}

fn latest_change_cursor(store: &RelateStore) -> Option<u64> {
    let rows = store.changes_since(0).expect("changes");
    rows.last().map(|r| r.seq)
}

/// `(seq, wikiId, kind, nodeIds)` of every retained row, in order. The concrete
/// `ChangeRow` type is crate-internal; the public feed surface is what a
/// consumer reads, so the test does the same.
fn change_rows(store: &RelateStore) -> Vec<(u64, Option<String>, String, Vec<String>)> {
    store
        .changes_since(0)
        .expect("changes")
        .into_iter()
        .map(|r| (r.seq, r.wiki_id, r.kind, r.node_ids))
        .collect()
}

fn status_durability(store: &RelateStore) -> String {
    store.get_engine_status_with(false).durability
}

fn graph_for(doc: &str) -> serde_json::Value {
    serde_json::json!({
        "nodes": [{
            "document_id": doc, "node_id": "n1", "kind": "Content",
            "value": "quartz text", "fact_key": null, "target": null
        }],
        "edges": [
            {"source": [doc, "ROOT"], "target": [doc, "n1"], "kind": "DocHead",
             "state": null, "cross_wiki": false, "relation_type": null},
            {"source": [doc, "n1"], "target": [doc, "END"], "kind": "DocEnd",
             "state": null, "cross_wiki": false, "relation_type": null}
        ]
    })
}

fn update_document(store: &RelateStore, doc: &str, base_revision: u64) -> u64 {
    let body = envelope(
        "updateDocument",
        serde_json::json!({
            "caller": "u", "documentId": doc,
            "body": {"base_revision": base_revision, "graph": graph_for(doc),
                     "title": null, "tags": null}
        }),
    );
    let resp = wire_handle(store, "POST", &format!("/documents/{doc}/update"), &body);
    assert_eq!(resp.status, 200, "updateDocument: {}", resp.body);
    token_of(&resp).expect("updateDocument token")
}

fn document_action(store: &RelateStore, doc: &str, action: &str) -> u64 {
    let method = match action {
        "publish" => "publishDocument",
        "unpublish" => "unpublishDocument",
        "archive" => "archiveDocument",
        _ => unreachable!(),
    };
    let body = envelope(
        method,
        serde_json::json!({"caller": "u", "documentId": doc}),
    );
    let resp = wire_handle(store, "POST", &format!("/documents/{doc}/{action}"), &body);
    assert_eq!(resp.status, 200, "{action}: {}", resp.body);
    token_of(&resp).expect("action token")
}

#[test]
fn commit_token_equals_the_change_rows_cursor() {
    let store = RelateStore::open_memory(4).expect("open");
    let wiki_token = create_wiki(&store, "w");
    let (_, doc_token) = create_document(&store, "wiki-0", "Doc");

    // Token == the row's seq == the feed's cursor.
    let cursor = latest_change_cursor(&store).expect("a change row");
    assert_eq!(doc_token, cursor, "commitToken == change cursor");
    assert_eq!(store.change_cursor().unwrap(), doc_token);
    assert_eq!(
        store.last_token(),
        Some(doc_token),
        "the public token is the same commit"
    );

    // Exactly one row per mutation, no separate `record_change` commit.
    let rows = change_rows(&store);
    assert_eq!(rows.len(), 2, "one row per wire mutation: {rows:?}");
    assert_eq!(rows[0].0, wiki_token);
    assert_eq!(rows[0].2, "create_wiki");
    assert_eq!(rows[1].0, doc_token);
    assert_eq!(rows[1].2, "create_document");
    assert_eq!(rows[1].1.as_deref(), Some("wiki-0"));

    // `changes_since(token - 1)` names exactly this mutation's row.
    let tail = store.changes_since(doc_token - 1).unwrap();
    assert_eq!(tail.len(), 1);
    assert_eq!(tail[0].kind, "create_document");
}

#[test]
fn c3_covers_the_full_crud_mutation_surface() {
    let store = RelateStore::open_memory(4).expect("open");
    create_wiki(&store, "w");
    let (doc, _) = create_document(&store, "wiki-0", "Doc");

    let update = update_document(&store, &doc, 0);
    assert_eq!(update, latest_change_cursor(&store).unwrap());
    assert_eq!(change_rows(&store).last().unwrap().2, "update_document");
    assert_eq!(
        change_rows(&store).last().unwrap().3,
        vec!["n1".to_string()]
    );

    let published = document_action(&store, &doc, "publish");
    assert_eq!(published, latest_change_cursor(&store).unwrap());
    assert_eq!(change_rows(&store).last().unwrap().2, "publish_document");

    // Published -> Draft is the legal unpublish transition.
    let unpublished = document_action(&store, &doc, "unpublish");
    assert_eq!(unpublished, latest_change_cursor(&store).unwrap());
    assert_eq!(change_rows(&store).last().unwrap().2, "unpublish_document");

    let archived = document_action(&store, &doc, "archive");
    assert_eq!(archived, latest_change_cursor(&store).unwrap());
    assert_eq!(change_rows(&store).last().unwrap().2, "archive_document");

    let body = envelope(
        "deleteDocument",
        serde_json::json!({"caller": "u", "documentId": doc}),
    );
    let resp = wire_handle(&store, "DELETE", &format!("/documents/{doc}"), &body);
    assert_eq!(resp.status, 200, "delete: {}", resp.body);
    let deleted = token_of(&resp).expect("delete token");
    assert_eq!(deleted, latest_change_cursor(&store).unwrap());
    assert_eq!(change_rows(&store).last().unwrap().2, "delete_document");
}

#[test]
fn a_fenced_commit_maps_to_persistence_unavailable_with_503_and_moves_nothing() {
    let store = RelateStore::open_memory(4).expect("open");
    create_wiki(&store, "w");
    let (_, token) = create_document(&store, "wiki-0", "A");
    let floor = store.retention_floor();
    let rows_before = change_rows(&store).len();
    assert_eq!(status_durability(&store), "in-memory");

    store.fail_next_commit_for_test();
    let body = envelope(
        "createDocument",
        serde_json::json!({
            "caller": "u", "wikiId": "wiki-0",
            "body": {"title": "B", "tags": null, "author": null}
        }),
    );
    let resp = wire_handle(&store, "POST", "/documents", &body);
    assert_eq!(resp.status, 503, "fenced commit is 503: {}", resp.body);
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["payload"]["error"]["code"], "persistence_unavailable");

    // Nothing moved: token, head, floor and the retained rows are unchanged.
    assert_eq!(store.last_token(), Some(token), "token unmoved");
    assert_eq!(store.change_cursor().unwrap(), token, "cursor unmoved");
    assert_eq!(store.change_epoch(), token, "head unmoved");
    assert_eq!(store.retention_floor(), floor, "floor unmoved");
    assert_eq!(change_rows(&store).len(), rows_before, "no row landed");
    assert_eq!(
        status_durability(&store),
        "disabled",
        "the handle is fenced"
    );

    // A retry is safe and lands a strictly greater token, repairing the axis.
    let (_, retried) = create_document(&store, "wiki-0", "B");
    assert!(retried > token, "retry token {retried} > {token}");
    assert_eq!(retried, latest_change_cursor(&store).unwrap());
    assert_eq!(status_durability(&store), "in-memory");
}

#[test]
fn durable_reopen_restores_the_floor_the_token_and_the_default_retention() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");

    let (token, floor) = {
        let store = RelateStore::open_path(path, 4).expect("open");
        assert_eq!(store.change_retention(), 256, "the landed default bound");
        store.set_change_retention(1);
        create_wiki(&store, "w");
        create_document(&store, "wiki-0", "C");
        create_document(&store, "wiki-0", "D");
        let token = store.last_token().expect("token");
        assert_eq!(token, store.change_cursor().unwrap());
        let floor = store.retention_floor();
        assert!(floor > 0, "the one-row window trimmed");
        (token, floor)
    };

    let store = RelateStore::open_path(path, 4).expect("reopen");
    assert_eq!(store.last_token(), Some(token), "token restored");
    assert_eq!(store.change_cursor().unwrap(), token, "cursor restored");
    assert_eq!(store.retention_floor(), floor, "floor restored");
    assert_eq!(
        store.change_retention(),
        256,
        "the bound is the format default, not persisted"
    );
    assert_eq!(status_durability(&store), "durable");

    // The old token is comparable, never silently re-rendered: it is at the
    // head and is answered (not refused); the next mutation's token is still
    // the row's cursor.
    let resp = wire_handle(&store, "GET", &format!("/changes?since={token}"), "");
    assert_eq!(resp.status, 200, "a head token is answered: {}", resp.body);
    let (_, next) = create_document(&store, "wiki-0", "E");
    assert!(
        next > token,
        "the sequence survives the reopen: {next} > {token}"
    );
    assert_eq!(next, store.change_cursor().unwrap());
    assert_eq!(next, latest_change_cursor(&store).unwrap());
}

#[test]
fn durability_reads_the_three_values_from_the_handle() {
    let memory = RelateStore::open_memory(4).expect("open");
    assert_eq!(status_durability(&memory), "in-memory");

    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    let durable = RelateStore::open_path(path, 4).expect("open");
    assert_eq!(status_durability(&durable), "durable");

    create_wiki(&durable, "w");
    durable.fail_next_commit_for_test();
    let body = envelope(
        "createDocument",
        serde_json::json!({
            "caller": "u", "wikiId": "wiki-0",
            "body": {"title": "X", "tags": null, "author": null}
        }),
    );
    let resp = wire_handle(&durable, "POST", "/documents", &body);
    assert_eq!(resp.status, 503);
    assert_eq!(status_durability(&durable), "disabled");
    assert_eq!(durable.durability_axis(), "disabled");
}

#[tokio::test]
async fn dimension_fails_closed_without_a_provider() {
    // Q-5: a fresh store has no width without a provider; never default one.
    match PortStore::open_memory_from_provider(None) {
        Err(StoreError::EmbeddingUnavailable) => {}
        Err(other) => panic!("expected EmbeddingUnavailable, got {other:?}"),
        Ok(_) => panic!("a fresh store with no provider must fail closed"),
    }
    let store = PortStore::open_memory_from_provider(Some(4)).expect("a provider width");
    assert_eq!(store.get_engine_status().await.durability, "in-memory");

    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    let durable = PortStore::open_path(path, 4).expect("durable port store");
    assert_eq!(durable.get_engine_status().await.durability, "durable");
}

#[test]
fn the_change_row_and_the_mutation_are_one_commit() {
    let store = RelateStore::open_memory(4).expect("open");
    create_wiki(&store, "w");
    let (_, token) = create_document(&store, "wiki-0", "One");
    // The mutation's commit is the row's commit: no second `record_change`
    // commit exists, so the head is the token and the tail past it is empty.
    assert_eq!(store.last_token(), Some(token));
    assert_eq!(store.change_epoch(), token);
    assert!(store.changes_since(token).unwrap().is_empty());
    assert_eq!(change_rows(&store).len(), 2);
}

#[test]
fn token_and_cursor_are_comparable_across_a_restart() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");

    let token = {
        let store = RelateStore::open_path(path, 4).expect("open");
        create_wiki(&store, "w");
        let (_, token) = create_document(&store, "wiki-0", "A");
        token
    };

    let store = RelateStore::open_path(path, 4).expect("reopen");
    assert_eq!(store.last_token(), Some(token), "the token is restored");
    assert_eq!(
        store.change_cursor().unwrap(),
        token,
        "the cursor is restored"
    );

    // The next commit continues the sequence and stays the row's cursor.
    let (_, next) = create_document(&store, "wiki-0", "B");
    assert!(next > token, "relate's sequence survives the reopen");
    assert_eq!(next, store.change_cursor().unwrap());
}

#[test]
fn changed_methods_keep_the_direct_seed_semantics() {
    // The ported suite seeds with the plain methods; those must not record a
    // change row (only the wire/server mutations do), so the two surfaces do
    // not double-record.
    let store = RelateStore::open_memory(4).expect("open");
    let wiki = store.create_wiki("w").expect("wiki");
    store
        .create_document(&wiki.wiki_id, "seed", &[], None)
        .expect("doc");
    assert!(
        change_rows(&store).is_empty(),
        "direct methods record no changes"
    );

    let (doc, token) = create_document(&store, "wiki-0", "Doc");
    let published = document_action(&store, &doc, "publish");
    assert_eq!(published, token + 1);
    let state = store
        .get_document(&gnosis::DocumentId(doc))
        .unwrap()
        .unwrap()
        .state;
    assert_eq!(state, DocState::Published);
}
