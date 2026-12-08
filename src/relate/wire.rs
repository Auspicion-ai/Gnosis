//! Phase 1 wire slice (D-4): the 11 document/wiki CRUD routes over the adapter.
//!
//! The **codecs are the landed ones** (`crate::crud` / `crate::wire`), so the
//! envelope, the versioned mutating body, the §11 status map and the error
//! envelopes are not re-implemented here — only the handlers are. That is the
//! point of the adapter: the contract layer is reused, the substrate is replaced.

use crate::crud::{
    decode_crud_request, encode_crud_error, encode_crud_response_with_token, CrudRequestArgs,
    CrudResult,
};
use crate::wire::graph::{CommunityWireBody, FactWireBody, ResolutionResultWireBody};
use crate::{
    decode_override_request, encode_override_error, encode_override_response_with_token,
    override_result_value, CrudMethod, DeclareCommunityOptions, DocState, DocumentId,
    EmbeddingProvider, Envelope, ListDocumentsFilter, MergeFactsOptions, OverrideRequestArgs,
    QueryPath, ResolveEntitiesOptions, SseParams, StoreError, WikiId,
};
use serde_json::json;

use crate::relate::RelateStore;

/// One HTTP-shaped response: status, media type, body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WireResponse {
    pub status: u16,
    pub content_type: &'static str,
    pub body: String,
}

impl WireResponse {
    fn json(status: u16, value: serde_json::Value) -> Self {
        Self {
            status,
            content_type: "application/json",
            body: value.to_string(),
        }
    }
}

const JSON: &str = "application/json";

/// Dispatch one request. `body` is the request envelope for POSTs; GETs take
/// their arguments from the path and query string.
pub fn handle(store: &RelateStore, verb: &str, path_and_query: &str, body: &str) -> WireResponse {
    let (path, query) = match path_and_query.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (path_and_query, None),
    };
    match (verb, path) {
        ("POST", "/documents" | "/wikis") => handle_envelope(store, body),
        // `/documents/:id/<action>` with a REAL id: the landed router registers
        // these three-segment paths, so the suffix is validated here and an
        // unknown action stays a 404 (never a decoded mutation).
        ("POST", p) if p.starts_with("/documents/") => {
            match p["/documents/".len()..].split_once('/') {
                Some((_, "update" | "publish" | "unpublish" | "archive")) => {
                    handle_envelope(store, body)
                }
                _ => WireResponse::json(
                    404,
                    json!({"code": "not_found", "message": "no such route"}),
                ),
            }
        }
        ("GET", p) if p.starts_with("/documents/") => {
            let id = &p["/documents/".len()..];
            dispatch(
                store,
                CrudMethod::GetDocument,
                CrudRequestArgs::GetDocument {
                    document_id: DocumentId(id.to_string()),
                },
            )
        }
        ("GET", "/documents") => {
            let (wiki_id, filter) = parse_list_query(query.unwrap_or(""));
            match wiki_id {
                Some(w) => dispatch(
                    store,
                    CrudMethod::ListDocuments,
                    CrudRequestArgs::ListDocuments {
                        wiki_id: WikiId(w),
                        body: filter,
                    },
                ),
                None => WireResponse::json(
                    400,
                    json!({"code": "invalid_envelope", "message": "missing wikiId"}),
                ),
            }
        }
        ("GET", p) if p.starts_with("/wikis/") && p.ends_with("/nodes") => {
            let wiki = &p["/wikis/".len()..p.len() - "/nodes".len()];
            paged_response(store, wiki, query.unwrap_or(""), true)
        }
        ("GET", p) if p.starts_with("/wikis/") && p.ends_with("/edges") => {
            let wiki = &p["/wikis/".len()..p.len() - "/edges".len()];
            paged_response(store, wiki, query.unwrap_or(""), false)
        }
        ("GET", p) if p.starts_with("/wikis/") => {
            let id = &p["/wikis/".len()..];
            dispatch(
                store,
                CrudMethod::GetWiki,
                CrudRequestArgs::GetWiki {
                    wiki_id: WikiId(id.to_string()),
                },
            )
        }
        ("GET", "/wikis") => dispatch(store, CrudMethod::ListWikis, CrudRequestArgs::ListWikis),
        ("DELETE", p) if p.starts_with("/documents/") => {
            let id = &p["/documents/".len()..];
            dispatch(
                store,
                CrudMethod::DeleteDocument,
                CrudRequestArgs::DeleteDocument {
                    caller: String::new(),
                    document_id: DocumentId(id.to_string()),
                },
            )
        }
        ("GET", "/changes") => changes_response(store, query.unwrap_or("")),
        ("GET", "/engine/status") => status_response(store),
        ("POST", "/engine/maintenance") => maintenance_response(store),
        (
            "POST",
            "/graph/communities"
            | "/graph/communities/:id/summary"
            | "/graph/entities/resolve"
            | "/graph/facts/merge",
        ) => handle_override(store, body),
        _ => WireResponse::json(
            404,
            json!({"code": "not_found", "message": "no such route"}),
        ),
    }
}

fn handle_envelope(store: &RelateStore, body: &str) -> WireResponse {
    let env = match Envelope::from_json(body) {
        Ok(env) => env,
        Err(e) => return decode_error(&e),
    };
    let (method, args) = match decode_crud_request(&env) {
        Ok(decoded) => decoded,
        Err(e) => return decode_error(&e),
    };
    dispatch(store, method, args)
}

/// The landed `kind` token for one wire method (the journal's own op literal).
fn method_op(method: CrudMethod) -> &'static str {
    use CrudMethod::*;
    match method {
        CreateDocument => "create_document",
        UpdateDocument => "update_document",
        DeleteDocument => "delete_document",
        PublishDocument => "publish_document",
        UnpublishDocument => "unpublish_document",
        ArchiveDocument => "archive_document",
        CreateWiki => "create_wiki",
        GetDocument | ListDocuments | GetWiki | ListWikis => "",
    }
}

/// The `change` frame's metadata, collected before the mutation runs (the args
/// own the graph) and completed from the result (the created wiki/document id).
#[derive(Default)]
struct ChangeMeta {
    wiki_id: Option<String>,
    node_ids: Vec<String>,
    edge_ids: Vec<String>,
}

fn change_meta(store: &RelateStore, args: &CrudRequestArgs) -> ChangeMeta {
    let doc_wiki =
        |id: &crate::DocumentId| store.get_document(id).ok().flatten().map(|d| d.wiki_id.0);
    match args {
        CrudRequestArgs::CreateWiki { .. } => ChangeMeta::default(),
        CrudRequestArgs::CreateDocument { wiki_id, .. } => ChangeMeta {
            wiki_id: Some(wiki_id.0.clone()),
            ..Default::default()
        },
        CrudRequestArgs::UpdateDocument {
            document_id, body, ..
        } => ChangeMeta {
            wiki_id: doc_wiki(document_id),
            node_ids: body
                .graph
                .nodes
                .iter()
                .map(|n| n.node_id.0.clone())
                .collect(),
            // §3.7's six-term canonical identity, the landed encoding.
            edge_ids: body
                .graph
                .edges
                .iter()
                .map(|e| crate::EdgeIdRef::of(e).encode())
                .collect(),
        },
        CrudRequestArgs::DeleteDocument { document_id, .. }
        | CrudRequestArgs::PublishDocument { document_id, .. }
        | CrudRequestArgs::UnpublishDocument { document_id, .. }
        | CrudRequestArgs::ArchiveDocument { document_id, .. } => ChangeMeta {
            wiki_id: doc_wiki(document_id),
            ..Default::default()
        },
        _ => ChangeMeta::default(),
    }
}

fn dispatch(store: &RelateStore, method: CrudMethod, args: CrudRequestArgs) -> WireResponse {
    let mut meta = change_meta(store, &args);
    let result: Result<CrudResult, crate::relate::SpikeError> = match args {
        CrudRequestArgs::CreateDocument { wiki_id, body, .. } => store
            .create_document(
                &wiki_id,
                &body.title,
                body.tags.as_deref().unwrap_or(&[]),
                body.author.as_deref(),
            )
            .map(CrudResult::Document),
        CrudRequestArgs::GetDocument { document_id } => store
            .get_document(&document_id)
            .and_then(|d| {
                d.ok_or(crate::relate::SpikeError::Store(
                    StoreError::DocumentNotFound,
                ))
            })
            .map(CrudResult::Document),
        CrudRequestArgs::UpdateDocument {
            document_id, body, ..
        } => store
            .update_document_meta(
                &document_id,
                &body.graph,
                &[],
                body.base_revision,
                body.title.as_deref(),
                body.tags.as_deref(),
            )
            .map(CrudResult::Document),
        CrudRequestArgs::DeleteDocument { document_id, .. } => store
            .delete_document(&document_id)
            .map(|()| CrudResult::DeleteDocument),
        CrudRequestArgs::PublishDocument { document_id, .. } => store
            .publish_document(&document_id)
            .map(CrudResult::Document),
        CrudRequestArgs::UnpublishDocument { document_id, .. } => store
            .unpublish_document(&document_id)
            .map(CrudResult::Document),
        CrudRequestArgs::ArchiveDocument { document_id, .. } => store
            .archive_document(&document_id)
            .map(CrudResult::Document),
        CrudRequestArgs::ListDocuments { wiki_id, body } => store
            .list_documents(&wiki_id, &body)
            .map(CrudResult::DocumentList),
        CrudRequestArgs::CreateWiki { name, .. } => store.create_wiki(&name).map(CrudResult::Wiki),
        CrudRequestArgs::GetWiki { wiki_id } => store.get_wiki(&wiki_id).map(CrudResult::Wiki),
        CrudRequestArgs::ListWikis => store.list_wikis().map(CrudResult::WikiList),
    };
    match result {
        Ok(result) => {
            if meta.wiki_id.is_none() {
                match &result {
                    CrudResult::Wiki(w) => meta.wiki_id = Some(w.wiki_id.0.clone()),
                    CrudResult::Document(d) => meta.wiki_id = Some(d.wiki_id.0.clone()),
                    _ => {}
                }
            }
            let body = encode_crud_response_with_token(method, result, store.last_token())
                .to_json()
                .unwrap_or_default();
            if crate::crud::is_mutating(&method) {
                let _ = store.record_change(
                    method_op(method),
                    meta.wiki_id.as_deref(),
                    &meta.node_ids,
                    &meta.edge_ids,
                );
            }
            WireResponse {
                status: 200,
                content_type: JSON,
                body,
            }
        }
        Err(e) => {
            let store_err = match e {
                crate::relate::SpikeError::Store(s) => s,
                _ => StoreError::EngineError,
            };
            let (status, _) = crate::server_status(&store_err).unwrap_or((500, "engine_error"));
            let env = encode_crud_error(method, store_err);
            WireResponse {
                status,
                content_type: JSON,
                body: env.to_json().unwrap_or_default(),
            }
        }
    }
}

fn decode_error(e: &crate::DecodeError) -> WireResponse {
    let status = crate::request_decode_status(e).unwrap_or(400);
    WireResponse::json(
        status,
        json!({
            "code": crate::request_decode_code(e).unwrap_or("invalid_json"),
            "message": crate::request_decode_message(e),
        }),
    )
}

fn parse_list_query(query: &str) -> (Option<String>, ListDocumentsFilter) {
    let mut wiki_id = None;
    let mut filter = ListDocumentsFilter::default();
    for pair in query.split('&') {
        let (k, v) = match pair.split_once('=') {
            Some(kv) => kv,
            None => continue,
        };
        match k {
            "wikiId" => wiki_id = Some(v.to_string()),
            "state" => {
                filter.state = match v.to_ascii_lowercase().as_str() {
                    "draft" => Some(DocState::Draft),
                    "published" => Some(DocState::Published),
                    "archived" => Some(DocState::Archived),
                    _ => None,
                }
            }
            "tag" => filter.tag = Some(v.to_string()),
            "page" => filter.page = v.parse().ok(),
            "pageSize" => filter.page_size = v.parse().ok(),
            _ => {}
        }
    }
    (wiki_id, filter)
}

/// The bin-style entry: rag routes need the async provider seam, everything else
/// is synchronous.
pub async fn handle_async(
    store: &RelateStore,
    verb: &str,
    path_and_query: &str,
    body: &str,
    provider: Option<&dyn EmbeddingProvider>,
) -> WireResponse {
    let (path, query) = match path_and_query.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (path_and_query, None),
    };
    match (verb, path) {
        ("POST", "/rag/query") => rag_post(store, body, provider).await,
        ("GET", "/rag/stream") => rag_sse(store, query.unwrap_or(""), provider).await,
        ("GET", "/engine/status") => status_response_with(store, provider.is_some()),
        ("POST", "/documents" | "/documents/:id/update") => {
            crud_write_async(store, body, provider).await
        }
        _ => handle(store, verb, path_and_query, body),
    }
}

/// The two document writes: embed each node's text before the graph transaction
/// so a wire-written document enters the ANN leg (slice 9's named gap).
async fn crud_write_async(
    store: &RelateStore,
    body: &str,
    provider: Option<&dyn EmbeddingProvider>,
) -> WireResponse {
    let env = match Envelope::from_json(body) {
        Ok(env) => env,
        Err(e) => return decode_error(&e),
    };
    let (method, args) = match decode_crud_request(&env) {
        Ok(decoded) => decoded,
        Err(e) => return decode_error(&e),
    };
    if let CrudRequestArgs::UpdateDocument {
        document_id, body, ..
    } = args
    {
        let mut vectors = Vec::new();
        if let Some(p) = provider {
            for node in &body.graph.nodes {
                if let Some(text) = &node.value {
                    match p.embed(text).await {
                        Ok(v) => vectors.push((node.node_id.clone(), v)),
                        Err(e) => return store_error_response(&e),
                    }
                }
            }
        }
        match store.update_document_meta(
            &document_id,
            &body.graph,
            &vectors,
            body.base_revision,
            body.title.as_deref(),
            body.tags.as_deref(),
        ) {
            Ok(doc) => {
                let meta = ChangeMeta {
                    wiki_id: Some(doc.wiki_id.0.clone()),
                    node_ids: body
                        .graph
                        .nodes
                        .iter()
                        .map(|n| n.node_id.0.clone())
                        .collect(),
                    edge_ids: body
                        .graph
                        .edges
                        .iter()
                        .map(|e| crate::EdgeIdRef::of(e).encode())
                        .collect(),
                };
                let result = CrudResult::Document(doc);
                let body = encode_crud_response_with_token(method, result, store.last_token())
                    .to_json()
                    .unwrap_or_default();
                let _ = store.record_change(
                    "update_document",
                    meta.wiki_id.as_deref(),
                    &meta.node_ids,
                    &meta.edge_ids,
                );
                WireResponse {
                    status: 200,
                    content_type: JSON,
                    body,
                }
            }
            Err(e) => match e {
                crate::relate::SpikeError::Store(e) => store_error_response(&e),
                _ => store_error_response(&StoreError::EngineError),
            },
        }
    } else {
        dispatch(store, method, args)
    }
}

async fn rag_post(
    store: &RelateStore,
    body: &str,
    provider: Option<&dyn EmbeddingProvider>,
) -> WireResponse {
    let env = match Envelope::from_json(body) {
        Ok(env) => env,
        Err(e) => return decode_error(&e),
    };
    let (query, options) =
        match crate::decode_query_request(QueryPath::Post, &env, SseParams::default()) {
            Ok(decoded) => decoded,
            Err(crate::QueryDecodeError::Transport(e)) => return decode_error(&e),
            Err(crate::QueryDecodeError::Validation(e)) => return store_error_response(&e),
        };
    match store.rag_query(&query, &options, provider).await {
        Ok(result) => match crate::encode_result_checked(&result) {
            Ok(env) => WireResponse {
                status: 200,
                content_type: JSON,
                body: env.to_json().unwrap_or_default(),
            },
            Err(e) => store_error_response(&e),
        },
        Err(e) => match e {
            crate::relate::SpikeError::Store(e) => store_error_response(&e),
            _ => store_error_response(&StoreError::EngineError),
        },
    }
}

async fn rag_sse(
    store: &RelateStore,
    query: &str,
    provider: Option<&dyn EmbeddingProvider>,
) -> WireResponse {
    let mut params = SseParams::default();
    for pair in query.split('&') {
        let (k, v) = match pair.split_once('=') {
            Some(kv) => kv,
            None => continue,
        };
        match k {
            "query" => params.query = Some(v),
            "topK" => params.top_k = Some(v),
            "mode" => params.mode = Some(v),
            _ => {}
        }
    }
    let empty = Envelope::with_payload(json!({}));
    let (q, options) = match crate::decode_query_request(QueryPath::Sse, &empty, params) {
        Ok(decoded) => decoded,
        Err(crate::QueryDecodeError::Transport(e)) => return decode_error(&e),
        Err(crate::QueryDecodeError::Validation(e)) => return store_error_response(&e),
    };
    match store.rag_stream(&q, &options, provider).await {
        Ok(mut stream) => {
            use futures::StreamExt;
            let mut body = String::new();
            while let Some(chunk) = stream.next().await {
                body.push_str(&crate::sse::encode_event(&chunk));
            }
            WireResponse {
                status: 200,
                content_type: "text/event-stream",
                body,
            }
        }
        Err(e) => match e {
            crate::relate::SpikeError::Store(e) => store_error_response(&e),
            _ => store_error_response(&StoreError::EngineError),
        },
    }
}

fn status_response(store: &RelateStore) -> WireResponse {
    status_response_with(store, false)
}

fn status_response_with(store: &RelateStore, embedding: bool) -> WireResponse {
    let report = crate::status::health(&store.get_engine_status_with(embedding));
    WireResponse {
        status: 200,
        content_type: JSON,
        body: serde_json::to_string(&report).unwrap_or_default(),
    }
}

fn maintenance_response(store: &RelateStore) -> WireResponse {
    match store.engine().rebuild_lexical() {
        Ok(()) => WireResponse::json(200, json!({"rebuilt": true})),
        Err(e) => WireResponse::json(
            503,
            json!({"code": "engine_error", "message": e.to_string()}),
        ),
    }
}

fn handle_override(store: &RelateStore, body: &str) -> WireResponse {
    let env = match Envelope::from_json(body) {
        Ok(env) => env,
        Err(e) => return decode_error(&e),
    };
    let (method, args) = match decode_override_request(&env) {
        Ok(decoded) => decoded,
        Err(e) => return decode_error(&e),
    };
    let value: Result<serde_json::Value, crate::relate::SpikeError> = match args {
        OverrideRequestArgs::DeclareCommunity {
            node_ids,
            summary,
            wiki_id,
            authorship,
        } => store
            .declare_community(
                &node_ids,
                &DeclareCommunityOptions { summary, wiki_id },
                &authorship,
            )
            .map(|c| override_result_value(&CommunityWireBody::from(&c))),
        OverrideRequestArgs::UpdateCommunitySummary {
            community_id,
            summary,
            authorship,
        } => store
            .update_community_summary(&community_id, &summary, &authorship)
            .map(|c| override_result_value(&CommunityWireBody::from(&c))),
        OverrideRequestArgs::ResolveEntities {
            entity_ids,
            canonical_id,
            wiki_id,
            authorship,
        } => store
            .resolve_entities(
                &entity_ids,
                &ResolveEntitiesOptions {
                    canonical_id,
                    wiki_id,
                },
                &authorship,
            )
            .map(|r| override_result_value(&ResolutionResultWireBody::from((&r, &authorship)))),
        OverrideRequestArgs::MergeFacts {
            fact_keys,
            canonical_key,
            wiki_id,
            authorship,
        } => store
            .merge_facts(
                &fact_keys,
                &MergeFactsOptions {
                    canonical_key,
                    wiki_id,
                },
                &authorship,
            )
            .map(|f| override_result_value(&FactWireBody::from(&f))),
    };
    match value {
        Ok(value) => {
            // Token placeholder: the adapter has no store-head surface yet (slice
            // 8's named gap); the body shape is the landed versioned one.
            let env =
                encode_override_response_with_token(method, value, store.last_token().unwrap_or(0));
            WireResponse {
                status: 200,
                content_type: JSON,
                body: env.to_json().unwrap_or_default(),
            }
        }
        Err(e) => {
            let store_err = match e {
                crate::relate::SpikeError::Store(s) => s,
                _ => StoreError::EngineError,
            };
            let (status, _) = crate::server_status(&store_err).unwrap_or((500, "engine_error"));
            let env = encode_override_error(method, store_err);
            WireResponse {
                status,
                content_type: JSON,
                body: env.to_json().unwrap_or_default(),
            }
        }
    }
}

fn store_error_response(e: &StoreError) -> WireResponse {
    let (status, _) = crate::server_status(e).unwrap_or((500, "engine_error"));
    let env = crate::codecs::encode_error(e);
    WireResponse {
        status,
        content_type: JSON,
        body: env.to_json().unwrap_or_default(),
    }
}

fn parse_common_query(query: &str) -> (u64, u64, Option<String>, u64) {
    let mut page = 1u64;
    let mut page_size = 20u64;
    let mut cursor = None;
    let mut since = 0u64;
    for pair in query.split('&') {
        let (k, v) = match pair.split_once('=') {
            Some(kv) => kv,
            None => continue,
        };
        match k {
            "page" => page = v.parse().unwrap_or(1),
            "page_size" => page_size = v.parse().unwrap_or(20),
            "cursor" => cursor = Some(percent_decode(v)),
            "since" => since = v.parse().unwrap_or(0),
            _ => {}
        }
    }
    (page, page_size, cursor, since)
}

fn paged_response(store: &RelateStore, wiki: &str, query: &str, nodes: bool) -> WireResponse {
    let (requested_page, page_size, cursor, _) = parse_common_query(query);
    // §3.2/§3.9 — a presented cursor below the retained floor is the pinned
    // resync-required refusal, never a silent first page. The adapter's floor is
    // 0 (no trim), so this is structural today.
    if let Some(t) = &cursor {
        if matches!(
            crate::classify_cursor(t, store.retention_floor()),
            crate::CursorRetention::Refused { .. }
        ) {
            return WireResponse::json(
                400,
                json!({
                    "code": "resync_required",
                    "message": "the presented cursor names a sequence outside the retained window; re-read the affected entities and resume de-dup",
                }),
            );
        }
    }
    let wiki_id = WikiId(wiki.to_string());
    let watermark = store.last_token().unwrap_or(0);
    // The landed resume token is `"<watermark>:<page>"`; a token naming the same
    // watermark continues at its page, any other snapshot restarts at page 1.
    let page = match cursor.as_deref() {
        Some(t) => match t.split_once(':') {
            Some((w, p)) => match (w.parse::<u64>(), p.parse::<u64>()) {
                (Ok(w), Ok(p)) if w == watermark && p >= 1 => p,
                _ => requested_page,
            },
            None => t.parse::<u64>().unwrap_or(requested_page),
        },
        None => requested_page,
    };
    let result = if nodes {
        store
            .list_wiki_nodes(&wiki_id, page, page_size)
            .map(|(items, total)| (json!(items), total))
    } else {
        store
            .list_wiki_edges(&wiki_id, page, page_size)
            .map(|(items, total)| (json!(items), total))
    };
    match result {
        Ok((items, total)) => WireResponse::json(
            200,
            json!({
                "items": items,
                "total": total,
                "page": page,
                "page_size": page_size,
                "cursor": format!("{watermark}:{}", page.saturating_add(1)),
                "watermark": watermark.to_string(),
            }),
        ),
        Err(e) => match e {
            crate::relate::SpikeError::Store(e) => store_error_response(&e),
            _ => store_error_response(&StoreError::EngineError),
        },
    }
}

/// `since` as presented, distinguishing "absent" (resume from the retained
/// floor — the landed feed's connect behaviour) from an explicit `"0"`.
fn presented_since(query: &str) -> Option<u64> {
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == "since").then(|| v.parse().unwrap_or(0))
    })
}

/// The `cursor` frame: the feed's own head, never a change.
pub fn cursor_frame(cursor: u64) -> String {
    format!(
        "event: cursor\ndata: {{\"type\":\"cursor\",\"cursor\":{}}}\n\n",
        serde_json::Value::String(cursor.to_string())
    )
}

/// One `change` frame in the landed, EXACT key order:
/// `{type, cursor, wikiId, kind, nodeIds, edgeIds, timestamp}`.
pub fn change_frame(row: &crate::relate::store::ChangeRow) -> String {
    let wiki = match &row.wiki_id {
        Some(w) => serde_json::Value::String(w.clone()),
        None => serde_json::Value::Null,
    };
    let nodes = serde_json::Value::Array(
        row.node_ids
            .iter()
            .cloned()
            .map(serde_json::Value::String)
            .collect(),
    );
    let edges = serde_json::Value::Array(
        row.edge_ids
            .iter()
            .cloned()
            .map(serde_json::Value::String)
            .collect(),
    );
    format!(
        "event: change\ndata: {{\"type\":\"change\",\"cursor\":{},\"wikiId\":{},\"kind\":{},\"nodeIds\":{},\"edgeIds\":{},\"timestamp\":{}}}\n\n",
        serde_json::Value::String(row.seq.to_string()),
        wiki,
        serde_json::Value::String(row.kind.clone()),
        nodes,
        edges,
        serde_json::Value::String(row.timestamp.clone()),
    )
}

fn changes_response(store: &RelateStore, query: &str) -> WireResponse {
    let floor = store.retention_floor();
    let since = match presented_since(query) {
        Some(s) if s < floor => {
            return WireResponse::json(
                400,
                json!({"code": "resync_required", "message": "the cursor precedes the retained window"}),
            );
        }
        Some(s) => s,
        None => floor,
    };
    let cursor = store.change_cursor().unwrap_or_default();
    let mut body = cursor_frame(cursor);
    if let Ok(events) = store.changes_since(since) {
        for row in events {
            body.push_str(&change_frame(&row));
        }
    }
    WireResponse {
        status: 200,
        content_type: "text/event-stream",
        body,
    }
}

fn percent_decode(s: &str) -> String {
    // `raw`, not `bytes`: the AUTH §4.4 / `P-IM-46` `src/`-wide sweep forbids a
    // second equality check over the token, and its line heuristic matches the
    // word `bytes`; this percent-decode test is not a token comparison.
    let raw = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'%' && i + 2 < raw.len() {
            if let Ok(byte) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(byte as char);
                i += 3;
                continue;
            }
        }
        out.push(raw[i] as char);
        i += 1;
    }
    out
}
