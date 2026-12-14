//! Wire slice: the 11 CRUD routes over the adapter, decoded with the **landed**
//! codecs and asserted against the wire's own response (U8: the legacy
//! comparison partner was removed; every adapter claim is retained).

use gnosis::crud::{
    decode_crud_response_versioned, encode_crud_request, CrudRequestArgs, CrudResult,
};
use gnosis::relate::{wire_handle, RelateStore, WireResponse};
use gnosis::{
    CreateDocumentRequest, DocState, DocumentId, Edge, EdgeKind, Envelope, Graph, Node, NodeId,
    NodeKind, UpdateDocumentRequest,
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
async fn crud_wire_routes_round_trip() {
    // U8 (`relate-cutover-spec.md` §20): the legacy comparison partner is gone;
    // every adapter claim below is asserted against the wire's own response (the
    // same claims the two-store diff made).
    let r = RelateStore::open_memory(4).expect("adapter");

    // createWiki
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
    let wiki = match decoded(&resp) {
        CrudResult::Wiki(w) => {
            assert_eq!(w.name, "w");
            assert!(!w.wiki_id.0.is_empty(), "the wire assigns a wiki id");
            w.wiki_id
        }
        other => panic!("expected wiki, got {other:?}"),
    };

    // createDocument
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
    let gd = match decoded(&resp) {
        CrudResult::Document(d) => {
            assert_eq!(d.wiki_id, wiki);
            assert_eq!(d.revision, 0);
            assert_eq!(d.state, DocState::Draft);
            assert_eq!(d.title, "Doc");
            assert_eq!(d.tags, vec!["t".to_string()]);
            d
        }
        other => panic!("expected document, got {other:?}"),
    };

    // updateDocument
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
        CrudResult::Document(d) => {
            assert_eq!(d.revision, 1);
            assert_eq!(d.title, "Doc v2");
            assert_eq!(d.state, DocState::Draft);
            assert_eq!(
                d.graph
                    .nodes
                    .iter()
                    .map(|n| n.node_id.0.clone())
                    .collect::<Vec<_>>(),
                vec!["a1".to_string(), "a2".to_string()]
            );
        }
        other => panic!("expected document, got {other:?}"),
    }

    // getDocument (GET path)
    let resp = call(&r, "GET", &format!("/documents/{}", gd.document_id.0), "");
    assert_eq!(resp.status, 200);
    match decoded(&resp) {
        CrudResult::Document(d) => {
            assert_eq!(d.document_id, gd.document_id);
            assert_eq!(d.revision, 1);
            assert_eq!(d.title, "Doc v2");
        }
        other => panic!("expected document, got {other:?}"),
    }

    // listDocuments (GET query)
    let resp = call(
        &r,
        "GET",
        &format!("/documents?wikiId={}&page=1&pageSize=10", wiki.0),
        "",
    );
    assert_eq!(resp.status, 200);
    match decoded(&resp) {
        CrudResult::DocumentList(l) => {
            assert_eq!(l.total, 1);
            assert_eq!(l.items.len(), 1);
            assert_eq!(l.items[0].document_id, gd.document_id);
        }
        other => panic!("expected list, got {other:?}"),
    }

    // publish / unpublish / archive
    for (method, path, expected_state) in [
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
                assert_eq!(d.state, expected_state);
                assert_eq!(d.title, "Doc v2");
                assert_eq!(
                    d.graph
                        .nodes
                        .iter()
                        .map(|n| n.node_id.0.clone())
                        .collect::<Vec<_>>(),
                    vec!["a1".to_string(), "a2".to_string()]
                );
            }
            other => panic!("expected document, got {other:?}"),
        }
    }

    // getWiki / listWikis
    let resp = call(&r, "GET", &format!("/wikis/{}", wiki.0), "");
    assert_eq!(resp.status, 200);
    match decoded(&resp) {
        CrudResult::Wiki(w) => {
            assert_eq!(w.wiki_id, wiki);
            assert_eq!(w.name, "w");
        }
        other => panic!("expected wiki, got {other:?}"),
    }
    let resp = call(&r, "GET", "/wikis", "");
    match decoded(&resp) {
        CrudResult::WikiList(ws) => {
            assert_eq!(ws.len(), 1);
            assert_eq!(ws[0].wiki_id, wiki);
        }
        other => panic!("expected wiki list, got {other:?}"),
    }

    // deleteDocument (a second, unreferenced doc)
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
    let resp = call(&r, "DELETE", &format!("/documents/{}", rid.0), "");
    assert_eq!(resp.status, 200, "delete body: {}", resp.body);
    assert!(matches!(decoded(&resp), CrudResult::DeleteDocument));
    let resp = call(&r, "GET", &format!("/documents/{}", rid.0), "");
    assert_eq!(resp.status, 404, "the deleted document is gone");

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
    assert_eq!(
        degraded.last_error.as_deref(),
        Some("the configured embedding provider is unreachable"),
        "U11: the Degraded projection carries the distinct provider-unreachable \
         sentence, not the generic sentence that names a wired subsystem"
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

// ---------------------------------------------------------------------------
// U13b / R-1 + R-2 — the served CRUD update's embed loop is a provider→graph
// boundary. A width/finite/non-zero failure is a named outcome (503) and no
// vector is written. D-41: a **width** mismatch is
// `embedding_dimension_mismatch` (both widths named); R-2's unusable class stays
// `embedding_unavailable`.
// ---------------------------------------------------------------------------

struct WireFixedProvider(Vec<f32>);

impl gnosis::EmbeddingProvider for WireFixedProvider {
    fn embed(
        &self,
        _text: &str,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<Vec<f32>, gnosis::StoreError>> + Send + '_>,
    > {
        let v = self.0.clone();
        Box::pin(async move { Ok(v) })
    }
    fn is_available(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

#[tokio::test]
async fn crud_update_with_a_bad_provider_vector_names_its_outcome() {
    use gnosis::relate::wire_handle_async;

    let r = RelateStore::open_memory(4).expect("adapter");
    let resp = wire_handle_async(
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
        None,
    )
    .await;
    let wiki = match decoded(&resp) {
        CrudResult::Wiki(w) => w.wiki_id,
        other => panic!("expected wiki, got {other:?}"),
    };
    let resp = wire_handle_async(
        &r,
        "POST",
        "/documents",
        &req(
            gnosis::CrudMethod::CreateDocument,
            CrudRequestArgs::CreateDocument {
                caller: "u".into(),
                wiki_id: wiki,
                body: CreateDocumentRequest {
                    title: "Doc".into(),
                    tags: None,
                    author: None,
                },
            },
        ),
        None,
    )
    .await;
    let doc = match decoded(&resp) {
        CrudResult::Document(d) => d.document_id,
        other => panic!("expected document, got {other:?}"),
    };
    // Land the graph first (no provider), so the nodes exist and the retried
    // update's base revision is known.
    let resp = wire_handle_async(
        &r,
        "POST",
        "/documents/:id/update",
        &req(
            gnosis::CrudMethod::UpdateDocument,
            CrudRequestArgs::UpdateDocument {
                caller: "u".into(),
                document_id: doc.clone(),
                body: UpdateDocumentRequest {
                    base_revision: 0,
                    graph: graph(&doc),
                    title: None,
                    tags: None,
                },
            },
        ),
        None,
    )
    .await;
    assert_eq!(resp.status, 200, "the graph write lands");

    let body = req(
        gnosis::CrudMethod::UpdateDocument,
        CrudRequestArgs::UpdateDocument {
            caller: "u".into(),
            document_id: doc.clone(),
            body: UpdateDocumentRequest {
                base_revision: 1,
                graph: graph(&doc),
                title: None,
                tags: None,
            },
        },
    );

    // Seed one usable embedding so "unchanged" is observable.
    let n1 = NodeId("a1".into());
    r.set_node_embedding(&doc, &n1, &[1.0, 0.0, 0.0, 0.0])
        .expect("seed");
    let sig_before = r
        .binary_signature_of(&doc, &n1)
        .expect("sig read")
        .expect("sig present");

    // D-41: a width mismatch names the store's and the provider's widths.
    for bad in [
        vec![1.0, 0.0, 0.0],           // W − 1
        vec![1.0, 0.0, 0.0, 0.0, 0.0], // W + 1
        Vec::new(),                    // zero-length (R-1 with len == 0)
    ] {
        let resp = wire_handle_async(
            &r,
            "POST",
            "/documents/:id/update",
            &body,
            Some(&WireFixedProvider(bad.clone())),
        )
        .await;
        assert_eq!(
            resp.status, 503,
            "the served CRUD embed loop names the width mismatch for {bad:?}: {}",
            resp.body
        );
        let env = Envelope::from_json(&resp.body).expect("error envelope");
        assert_eq!(env.payload["code"], "embedding_dimension_mismatch");
        assert_eq!(
            env.payload["message"],
            gnosis::StoreError::dimension_mismatch_message(4, bad.len()),
            "both widths are in the message"
        );
        assert_eq!(
            r.binary_signature_of(&doc, &n1).expect("sig").as_deref(),
            Some(sig_before.as_str()),
            "a rejected provider vector writes nothing"
        );
    }

    // R-2 keeps the existing unusable class (`embedding_unavailable`).
    for bad in [
        vec![0.0, 0.0, 0.0, 0.0],      // all-zero (R-2)
        vec![f32::NAN, 1.0, 0.0, 0.0], // non-finite (R-2)
    ] {
        let resp = wire_handle_async(
            &r,
            "POST",
            "/documents/:id/update",
            &body,
            Some(&WireFixedProvider(bad.clone())),
        )
        .await;
        assert_eq!(
            resp.status, 503,
            "the served CRUD embed loop names FS-13 for {bad:?}: {}",
            resp.body
        );
        let env = Envelope::from_json(&resp.body).expect("error envelope");
        assert_eq!(env.payload["code"], "embedding_unavailable");
        assert_eq!(
            r.binary_signature_of(&doc, &n1).expect("sig").as_deref(),
            Some(sig_before.as_str()),
            "a rejected provider vector writes nothing"
        );
    }
}

// ---------------------------------------------------------------------------
// U14 — the runtime reachability latch on the served surfaces
// ---------------------------------------------------------------------------

/// Fails the first embed, succeeds afterwards (one instance drives the whole
/// request/status cycle).
struct WireFlakyProvider {
    calls: std::sync::atomic::AtomicUsize,
}

impl WireFlakyProvider {
    fn new() -> Self {
        Self {
            calls: std::sync::atomic::AtomicUsize::new(0),
        }
    }
}

impl gnosis::EmbeddingProvider for WireFlakyProvider {
    fn embed(
        &self,
        _text: &str,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<Vec<f32>, gnosis::StoreError>> + Send + '_>,
    > {
        let n = self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Box::pin(async move {
            if n == 0 {
                Err(gnosis::StoreError::EmbeddingUnavailable)
            } else {
                Ok(vec![1.0, 0.0, 0.0, 0.0])
            }
        })
    }
    fn is_available(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

/// The wire-level probe: `GET /engine/status` reads `Ready`, the served
/// `ragQuery mode=vector` then fails (503 `embedding_unavailable`, the named
/// FS-13 body), the status reads `Degraded` with the unreachable sentence and
/// `vector:false`/`embedding:true`, and the next query recovers both the leg and
/// the status.
#[tokio::test]
async fn mid_session_failure_flips_the_wire_status_and_a_success_clears_it() {
    use gnosis::relate::wire_handle_async;

    let r = RelateStore::open_memory(4).expect("adapter");
    let provider = WireFlakyProvider::new();
    let query_body = serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"query": "quartz", "wikiId": "wiki-0", "mode": "vector", "topK": 3}
    })
    .to_string();

    let status = wire_handle_async(&r, "GET", "/engine/status", "", Some(&provider)).await;
    assert_eq!(status.status, 200);
    let v: serde_json::Value = serde_json::from_str(&status.body).expect("status json");
    assert_eq!(v["state"], "Ready");
    assert_eq!(v["subsystems"]["vector"], true);

    let resp = wire_handle_async(&r, "POST", "/rag/query", &query_body, Some(&provider)).await;
    assert_eq!(
        resp.status, 503,
        "the failed embed is the named FS-13 response"
    );
    let env = Envelope::from_json(&resp.body).expect("error envelope");
    assert_eq!(env.payload["code"], "embedding_unavailable");

    let status = wire_handle_async(&r, "GET", "/engine/status", "", Some(&provider)).await;
    let v: serde_json::Value = serde_json::from_str(&status.body).expect("status json");
    assert_eq!(
        v["state"], "Degraded",
        "the mid-session failure flips the latch"
    );
    assert_eq!(v["subsystems"]["vector"], false, "C-2's subtraction");
    assert_eq!(
        v["subsystems"]["embedding"], true,
        "the provider is still wired"
    );
    assert_eq!(
        v["lastError"], "the configured embedding provider is unreachable",
        "the existing Unreachable literal"
    );

    let resp = wire_handle_async(&r, "POST", "/rag/query", &query_body, Some(&provider)).await;
    assert_eq!(resp.status, 200, "the next embed succeeds");
    let status = wire_handle_async(&r, "GET", "/engine/status", "", Some(&provider)).await;
    let v: serde_json::Value = serde_json::from_str(&status.body).expect("status json");
    assert_eq!(v["state"], "Ready", "a successful embed clears the latch");
    assert_eq!(v["subsystems"]["vector"], true);
    assert!(v["lastError"].is_null(), "no cause remains");
}

// ---------------------------------------------------------------------------
// D-41 — the width mismatch at the served boundary: named 503, distinct code,
// and a status cause that is not "provider unreachable".
// ---------------------------------------------------------------------------

struct WireWideProvider(Vec<f32>);

impl gnosis::EmbeddingProvider for WireWideProvider {
    fn embed(
        &self,
        _text: &str,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<Vec<f32>, gnosis::StoreError>> + Send + '_>,
    > {
        let v = self.0.clone();
        Box::pin(async move { Ok(v) })
    }
    fn is_available(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

struct WireDownProvider;

impl gnosis::EmbeddingProvider for WireDownProvider {
    fn embed(
        &self,
        _text: &str,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<Vec<f32>, gnosis::StoreError>> + Send + '_>,
    > {
        Box::pin(async { Err(gnosis::StoreError::EmbeddingUnavailable) })
    }
    fn is_available(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

fn d41_query_body() -> String {
    serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"query": "quartz", "wikiId": "wiki-0", "mode": "vector", "topK": 3}
    })
    .to_string()
}

#[tokio::test]
async fn d41_a_width_mismatch_is_the_named_503_and_not_unreachable() {
    use gnosis::relate::wire_handle_async;

    // A 16-wide store and a provider that answers 768 coordinates.
    let r = RelateStore::open_memory(16).expect("adapter");
    let provider = WireWideProvider(vec![1.0; 768]);
    let resp =
        wire_handle_async(&r, "POST", "/rag/query", &d41_query_body(), Some(&provider)).await;
    assert_eq!(
        resp.status, 503,
        "the named outcome is a 503: {}",
        resp.body
    );
    let env = Envelope::from_json(&resp.body).expect("error envelope");
    assert_eq!(env.payload["code"], "embedding_dimension_mismatch");
    assert_eq!(
        env.payload["message"],
        "embedding dimension mismatch: stored vector width 16, provider width 768",
        "both widths are named"
    );

    let status = wire_handle_async(&r, "GET", "/engine/status", "", Some(&provider)).await;
    assert_eq!(status.status, 200);
    let v: serde_json::Value = serde_json::from_str(&status.body).expect("status json");
    assert_eq!(v["state"], "Degraded");
    assert_eq!(v["subsystems"]["vector"], false);
    assert_eq!(v["subsystems"]["embedding"], true);
    assert_eq!(
        v["lastError"], "the store's vector width does not match the provider's",
        "the fourth fixed literal, never the unreachable one"
    );
    assert_ne!(
        v["lastError"],
        "the configured embedding provider is unreachable"
    );

    // A genuinely unreachable provider keeps FS-13 and its own sentence.
    let down = RelateStore::open_memory(16).expect("adapter");
    let resp = wire_handle_async(
        &down,
        "POST",
        "/rag/query",
        &d41_query_body(),
        Some(&WireDownProvider),
    )
    .await;
    assert_eq!(resp.status, 503);
    let env = Envelope::from_json(&resp.body).expect("error envelope");
    assert_eq!(
        env.payload["code"], "embedding_unavailable",
        "distinct from the mismatch"
    );
    let status =
        wire_handle_async(&down, "GET", "/engine/status", "", Some(&WireDownProvider)).await;
    let v: serde_json::Value = serde_json::from_str(&status.body).expect("status json");
    assert_eq!(
        v["lastError"], "the configured embedding provider is unreachable",
        "the unreachable cause keeps its byte-identical sentence"
    );
    assert_ne!(
        v["lastError"],
        "the store's vector width does not match the provider's"
    );
}
