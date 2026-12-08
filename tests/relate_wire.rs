//! Wire slice: the 11 CRUD routes over the adapter, decoded with the **landed**
//! codecs and compared to the landed store's direct results.

use gnosis::crud::{
    decode_crud_response_versioned, encode_crud_request, CrudRequestArgs, CrudResult,
};
use gnosis::relate::{wire_handle, RelateStore, WireResponse};
use gnosis::{
    CreateDocumentRequest, DocState, Document, DocumentId, Edge, EdgeKind, Envelope, Graph,
    LegacyStore, Node, NodeId, NodeKind, RagStore, UpdateDocumentRequest,
};

fn req(method: gnosis::CrudMethod, args: CrudRequestArgs) -> String {
    encode_crud_request(method, args).to_json().expect("encode")
}

fn call(store: &RelateStore, verb: &str, path: &str, body: &str) -> WireResponse {
    wire_handle(store, verb, path, body)
}

fn decoded(resp: &WireResponse) -> CrudResult {
    assert_eq!(resp.content_type, "application/json");
    let env = Envelope::from_json(&resp.body).expect("envelope");
    assert_eq!(env.schema_version, 1);
    assert_eq!(env.id_format, "opaque-string-v1");
    decode_crud_response_versioned(&env).expect("decode")
}

fn doc_brief(
    d: &Document,
) -> (
    String,
    String,
    u64,
    String,
    String,
    Vec<String>,
    Vec<String>,
) {
    (
        d.document_id.0.clone(),
        d.wiki_id.0.clone(),
        d.revision,
        format!("{:?}", d.state),
        d.title.clone(),
        d.tags.clone(),
        d.graph.nodes.iter().map(|n| n.node_id.0.clone()).collect(),
    )
}

fn token_of(resp: &WireResponse) -> Option<u64> {
    let env = Envelope::from_json(&resp.body).ok()?;
    env.payload
        .get("commitToken")
        .and_then(|t| t.as_str())
        .and_then(|s| s.parse().ok())
}

fn graph(doc: &DocumentId) -> Graph {
    let node = |id: &str, text: &str| Node {
        document_id: doc.clone(),
        node_id: NodeId(id.into()),
        kind: NodeKind::Content,
        value: Some(text.into()),
        fact_key: None,
        target: None,
    };
    Graph {
        nodes: vec![node("a1", "quartz crystal"), node("a2", "granite")],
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
                source: (doc.clone(), NodeId("a2".into())),
                target: (doc.clone(), NodeId("END".into())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    }
}

#[tokio::test]
async fn crud_routes_match_the_landed_store() {
    let r = RelateStore::open_memory(4).expect("adapter");
    let g = LegacyStore::new();

    // createWiki
    let gw = g.create_wiki("w").await.expect("g wiki");
    let resp = call(
        &r,
        "POST",
        "/wikis",
        &req(
            gnosis::CrudMethod::CreateWiki,
            CrudRequestArgs::CreateWiki {
                caller: "u".into(),
                name: "w".into(),
            },
        ),
    );
    assert_eq!(resp.status, 200);
    match decoded(&resp) {
        CrudResult::Wiki(w) => {
            assert_eq!(w.wiki_id, gw.wiki_id);
            assert_eq!(w.name, gw.name);
        }
        other => panic!("expected wiki, got {other:?}"),
    }
    let wiki = gw.wiki_id.clone();

    // createDocument
    let gd = g
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: "Doc".into(),
                tags: Some(vec!["t".into()]),
                author: Some("a".into()),
            },
        )
        .await
        .expect("g doc");
    let resp = call(
        &r,
        "POST",
        "/documents",
        &req(
            gnosis::CrudMethod::CreateDocument,
            CrudRequestArgs::CreateDocument {
                caller: "u".into(),
                wiki_id: wiki.clone(),
                body: CreateDocumentRequest {
                    title: "Doc".into(),
                    tags: Some(vec!["t".into()]),
                    author: Some("a".into()),
                },
            },
        ),
    );
    assert_eq!(resp.status, 200);
    let doc_token = token_of(&resp).expect("createDocument carries a commit token");
    match decoded(&resp) {
        CrudResult::Document(d) => assert_eq!(doc_brief(&d), doc_brief(&gd)),
        other => panic!("expected document, got {other:?}"),
    }

    // updateDocument
    let gu = g
        .update_document(
            &gd.document_id,
            UpdateDocumentRequest {
                base_revision: 0,
                graph: graph(&gd.document_id),
                title: Some("Doc v2".into()),
                tags: None,
            },
        )
        .await
        .expect("g update");
    let resp = call(
        &r,
        "POST",
        "/documents/:id/update",
        &req(
            gnosis::CrudMethod::UpdateDocument,
            CrudRequestArgs::UpdateDocument {
                caller: "u".into(),
                document_id: gd.document_id.clone(),
                body: UpdateDocumentRequest {
                    base_revision: 0,
                    graph: graph(&gd.document_id),
                    title: Some("Doc v2".into()),
                    tags: None,
                },
            },
        ),
    );
    assert_eq!(resp.status, 200);
    let update_token = token_of(&resp).expect("updateDocument carries a commit token");
    assert!(
        update_token > doc_token,
        "commit token advances: {doc_token} then {update_token}"
    );
    match decoded(&resp) {
        CrudResult::Document(d) => assert_eq!(doc_brief(&d), doc_brief(&gu)),
        other => panic!("expected document, got {other:?}"),
    }

    // getDocument (GET path)
    let resp = call(&r, "GET", &format!("/documents/{}", gd.document_id.0), "");
    assert_eq!(resp.status, 200);
    match decoded(&resp) {
        CrudResult::Document(d) => assert_eq!(doc_brief(&d), doc_brief(&gu)),
        other => panic!("expected document, got {other:?}"),
    }

    // listDocuments (GET query)
    let gl = g
        .list_documents(&wiki, &gnosis::ListDocumentsFilter::default())
        .await
        .expect("g list");
    let resp = call(
        &r,
        "GET",
        &format!("/documents?wikiId={}&page=1&pageSize=10", wiki.0),
        "",
    );
    assert_eq!(resp.status, 200);
    match decoded(&resp) {
        CrudResult::DocumentList(l) => {
            assert_eq!(l.total, gl.total);
            assert_eq!(l.items.len(), gl.items.len());
            assert_eq!(l.items[0].document_id, gl.items[0].document_id);
        }
        other => panic!("expected list, got {other:?}"),
    }

    // publish / unpublish / archive
    for (method, path, gd_state) in [
        (
            gnosis::CrudMethod::PublishDocument,
            "/documents/:id/publish",
            DocState::Published,
        ),
        (
            gnosis::CrudMethod::UnpublishDocument,
            "/documents/:id/unpublish",
            DocState::Draft,
        ),
        (
            gnosis::CrudMethod::ArchiveDocument,
            "/documents/:id/archive",
            DocState::Archived,
        ),
    ] {
        let gdoc = match method {
            gnosis::CrudMethod::PublishDocument => g.publish_document(&gd.document_id).await,
            gnosis::CrudMethod::UnpublishDocument => g.unpublish_document(&gd.document_id).await,
            _ => g.archive_document(&gd.document_id).await,
        }
        .expect("g transition");
        let args = match method {
            gnosis::CrudMethod::PublishDocument => CrudRequestArgs::PublishDocument {
                caller: "u".into(),
                document_id: gd.document_id.clone(),
            },
            gnosis::CrudMethod::UnpublishDocument => CrudRequestArgs::UnpublishDocument {
                caller: "u".into(),
                document_id: gd.document_id.clone(),
            },
            _ => CrudRequestArgs::ArchiveDocument {
                caller: "u".into(),
                document_id: gd.document_id.clone(),
            },
        };
        let resp = call(&r, "POST", path, &req(method, args));
        assert_eq!(resp.status, 200);
        match decoded(&resp) {
            CrudResult::Document(d) => {
                assert_eq!(d.state, gd_state);
                assert_eq!(doc_brief(&d), doc_brief(&gdoc));
            }
            other => panic!("expected document, got {other:?}"),
        }
    }

    // getWiki / listWikis
    let resp = call(&r, "GET", &format!("/wikis/{}", wiki.0), "");
    assert_eq!(resp.status, 200);
    match decoded(&resp) {
        CrudResult::Wiki(w) => assert_eq!(w.wiki_id, wiki),
        other => panic!("expected wiki, got {other:?}"),
    }
    let gw2 = g.list_wikis().await.expect("g wikis");
    let resp = call(&r, "GET", "/wikis", "");
    match decoded(&resp) {
        CrudResult::WikiList(ws) => assert_eq!(ws.len(), gw2.len()),
        other => panic!("expected wiki list, got {other:?}"),
    }

    // deleteDocument (a second, unreferenced doc)
    let gd2 = g
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: "Temp".into(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("g doc2");
    // Create the same document through the wire, then delete both.
    let resp = call(
        &r,
        "POST",
        "/documents",
        &req(
            gnosis::CrudMethod::CreateDocument,
            CrudRequestArgs::CreateDocument {
                caller: "u".into(),
                wiki_id: wiki.clone(),
                body: CreateDocumentRequest {
                    title: "Temp".into(),
                    tags: None,
                    author: None,
                },
            },
        ),
    );
    assert_eq!(resp.status, 200);
    let rid = match decoded(&resp) {
        CrudResult::Document(d) => d.document_id,
        other => panic!("expected document, got {other:?}"),
    };
    assert_eq!(rid, gd2.document_id);
    g.delete_document(&gd2.document_id).await.expect("g delete");
    let resp = call(&r, "DELETE", &format!("/documents/{}", rid.0), "");
    assert_eq!(resp.status, 200, "delete body: {}", resp.body);
    assert!(matches!(decoded(&resp), CrudResult::DeleteDocument));

    // Error mapping: unknown document -> 404 document_not_found.
    let resp = call(&r, "GET", "/documents/nope", "");
    assert_eq!(resp.status, 404);
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["payload"]["error"]["code"], "not_found");

    // Malformed body -> 400 invalid_json (the shared decode-error shape).
    let resp = call(&r, "POST", "/documents", "{");
    assert_eq!(resp.status, 400);
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["code"], "invalid_json");

    // Unknown method -> 422 unknown_method.
    let body = Envelope::with_payload(serde_json::json!({
        "method": "nope",
        "args": {}
    }))
    .to_json()
    .expect("env");
    let resp = call(&r, "POST", "/documents", &body);
    assert_eq!(resp.status, 422);
    let v: serde_json::Value = serde_json::from_str(&resp.body).expect("json");
    assert_eq!(v["code"], "unknown_method");
}

/// The landed status projection's three states: a wired-but-unreachable
/// provider is `Degraded` (embedding wired, vector unusable, lastError set),
/// nothing configured is `Unavailable`, a reachable provider is `Ready`.
#[test]
fn status_projection_distinguishes_degraded_from_unavailable() {
    let store = RelateStore::open_memory(4).expect("store");
    store.set_status_degraded(true);
    let degraded = store.get_engine_status_with(true);
    assert_eq!(degraded.state, gnosis::EngineState::Degraded);
    assert!(degraded.subsystems.embedding, "wired capability stays true");
    assert!(!degraded.subsystems.vector, "no usable vector leg");
    assert!(
        degraded.last_error.is_some(),
        "the landed Degraded lastError"
    );

    let none = RelateStore::open_memory(4).expect("store");
    let unavailable = none.get_engine_status_with(false);
    assert_eq!(unavailable.state, gnosis::EngineState::Unavailable);
    assert!(!unavailable.subsystems.embedding);
    assert!(unavailable.last_error.is_none());

    let wired = RelateStore::open_memory(4).expect("store");
    assert_eq!(
        wired.get_engine_status_with(true).state,
        gnosis::EngineState::Ready
    );
}
