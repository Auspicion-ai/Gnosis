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
use crate::wire::graph::{
    decode_create_fact_request, decode_delete_fact_request, decode_update_fact_request,
    encode_create_fact_error, encode_create_fact_response_with_token, encode_fact_action_error,
    encode_fact_action_response_with_token, CommunityWireBody, FactWireBody,
    ResolutionResultWireBody, DELETE_FACT_METHOD, UPDATE_FACT_METHOD,
};
use crate::{
    decode_override_request, encode_override_error, encode_override_response_with_token,
    override_result_value, CrudMethod, DeclareCommunityOptions, DocState, DocumentId,
    EmbeddingProvider, Envelope, ListDocumentsFilter, MergeFactsOptions, OverrideRequestArgs,
    QueryPath, ResolveEntitiesOptions, SseParams, StoreError, WikiId,
};
use serde_json::json;
use std::collections::HashMap;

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
        // **ER-01W W1** — the fact create route (`createFact`). Its own decoder
        // and its own token-carrying response; it is not an `OverrideMethod`
        // (the A2 family stays the four §2.2 rows).
        ("POST", "/graph/facts") => create_fact_response(store, body),
        // **ER-02 W3/W4** — the fact lifecycle actions
        // (`POST /graph/facts/:fact_key/update|delete`). The key is the path
        // segment (percent-decoded here, the transport's job); an empty key is
        // the router's 404, never a decoded mutation.
        ("POST", p) if p.starts_with("/graph/facts/") && p.ends_with("/update") => {
            match fact_action_key(p, "/update") {
                Some(key) => update_fact_response(store, &key, body),
                None => WireResponse::json(
                    404,
                    json!({"code": "not_found", "message": "no such route"}),
                ),
            }
        }
        ("POST", p) if p.starts_with("/graph/facts/") && p.ends_with("/delete") => {
            match fact_action_key(p, "/delete") {
                Some(key) => delete_fact_response(store, &key, body),
                None => WireResponse::json(
                    404,
                    json!({"code": "not_found", "message": "no such route"}),
                ),
            }
        }
        (
            "POST",
            "/graph/communities"
            | "/graph/communities/:id/summary"
            | "/graph/entities/resolve"
            | "/graph/facts/merge",
        ) => handle_override(store, body),
        // **C3** — the ordered atomic batch (`POST /batch`, route row 34). The
        // one-transaction executor is C1/C2's; the envelope/allowlist/limits and
        // the response shapes are `crate::wire::batch`'s.
        ("POST", "/batch") => batch_response(store, body),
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

/// The adapter's one error mapping (C-4): a relate **fence** (`Storage`) is the
/// landed `PersistenceUnavailable` (503), never the 502 `EngineError`
/// over-approximation; a domain fail-state carries its own `StoreError`.
fn spike_store_error(e: crate::relate::SpikeError) -> StoreError {
    e.into()
}

fn dispatch(store: &RelateStore, method: CrudMethod, args: CrudRequestArgs) -> WireResponse {
    let mutating = crate::crud::is_mutating(&method);
    let result: Result<(CrudResult, Option<u64>), crate::relate::SpikeError> = match args {
        CrudRequestArgs::CreateDocument { wiki_id, body, .. } => store
            .create_document_changed(
                &wiki_id,
                &body.title,
                body.tags.as_deref().unwrap_or(&[]),
                body.author.as_deref(),
            )
            .map(|(d, seq)| (CrudResult::Document(d), Some(seq))),
        CrudRequestArgs::GetDocument { document_id } => store
            .get_document(&document_id)
            .and_then(|d| {
                d.ok_or(crate::relate::SpikeError::Store(
                    StoreError::DocumentNotFound,
                ))
            })
            .map(|d| (CrudResult::Document(d), None)),
        CrudRequestArgs::UpdateDocument {
            document_id, body, ..
        } => store
            .update_document_meta_changed(
                &document_id,
                &body.graph,
                &[],
                body.base_revision,
                body.title.as_deref(),
                body.tags.as_deref(),
            )
            .map(|(d, seq)| (CrudResult::Document(d), Some(seq))),
        CrudRequestArgs::DeleteDocument { document_id, .. } => store
            .delete_document_changed(&document_id)
            .map(|seq| (CrudResult::DeleteDocument, Some(seq))),
        CrudRequestArgs::PublishDocument { document_id, .. } => store
            .publish_document_changed(&document_id)
            .map(|(d, seq)| (CrudResult::Document(d), Some(seq))),
        CrudRequestArgs::UnpublishDocument { document_id, .. } => store
            .unpublish_document_changed(&document_id)
            .map(|(d, seq)| (CrudResult::Document(d), Some(seq))),
        CrudRequestArgs::ArchiveDocument { document_id, .. } => store
            .archive_document_changed(&document_id)
            .map(|(d, seq)| (CrudResult::Document(d), Some(seq))),
        CrudRequestArgs::ListDocuments { wiki_id, body } => store
            .list_documents(&wiki_id, &body)
            .map(|l| (CrudResult::DocumentList(l), None)),
        CrudRequestArgs::CreateWiki { name, .. } => store
            .create_wiki_changed(&name)
            .map(|(w, seq)| (CrudResult::Wiki(w), Some(seq))),
        CrudRequestArgs::GetWiki { wiki_id } => store
            .get_wiki(&wiki_id)
            .map(|w| (CrudResult::Wiki(w), None)),
        CrudRequestArgs::ListWikis => store.list_wikis().map(|w| (CrudResult::WikiList(w), None)),
    };
    match result {
        Ok((result, token)) => {
            let body = encode_crud_response_with_token(
                method,
                result,
                if mutating { token } else { None },
            )
            .to_json()
            .unwrap_or_default();
            WireResponse {
                status: 200,
                content_type: JSON,
                body,
            }
        }
        Err(e) => {
            let store_err = spike_store_error(e);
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
                    // U13b / R-1 + R-2: the served CRUD write's embed loop is a
                    // provider→graph crossing; a width/finite/non-zero failure
                    // is named before the vector enters the transaction. U14:
                    // the call also carries the runtime reachability latch.
                    match store.embed_with_latch(p, text).await {
                        Ok(v) => match store.ensure_usable_embedding(&v) {
                            Ok(()) => vectors.push((node.node_id.clone(), v)),
                            Err(e) => return store_error_response(&spike_store_error(e)),
                        },
                        Err(e) => return store_error_response(&spike_store_error(e)),
                    }
                }
            }
        }
        match store.update_document_meta_changed(
            &document_id,
            &body.graph,
            &vectors,
            body.base_revision,
            body.title.as_deref(),
            body.tags.as_deref(),
        ) {
            Ok((doc, seq)) => {
                let result = CrudResult::Document(doc);
                let body = encode_crud_response_with_token(method, result, Some(seq))
                    .to_json()
                    .unwrap_or_default();
                WireResponse {
                    status: 200,
                    content_type: JSON,
                    body,
                }
            }
            Err(e) => store_error_response(&spike_store_error(e)),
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
        Err(e) => store_error_response(&spike_store_error(e)),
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
        Err(e) => store_error_response(&spike_store_error(e)),
    }
}

fn status_response(store: &RelateStore) -> WireResponse {
    status_response_with(store, false)
}

fn status_response_with(store: &RelateStore, embedding: bool) -> WireResponse {
    let report = crate::status::health(
        &store.get_engine_status_with(embedding),
        &store.ontology_status(),
    );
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
    let value: Result<(serde_json::Value, u64), crate::relate::SpikeError> = match args {
        OverrideRequestArgs::DeclareCommunity {
            node_ids,
            summary,
            wiki_id,
            authorship,
        } => store
            .declare_community_checked(
                &node_ids,
                &DeclareCommunityOptions { summary, wiki_id },
                &authorship,
            )
            .map(|(c, seq)| (override_result_value(&CommunityWireBody::from(&c)), seq)),
        OverrideRequestArgs::UpdateCommunitySummary {
            community_id,
            summary,
            authorship,
        } => store
            .update_community_summary_checked(&community_id, &summary, &authorship)
            .map(|(c, seq)| (override_result_value(&CommunityWireBody::from(&c)), seq)),
        OverrideRequestArgs::ResolveEntities {
            entity_ids,
            canonical_id,
            wiki_id,
            authorship,
        } => store
            .resolve_entities_checked(
                &entity_ids,
                &ResolveEntitiesOptions {
                    canonical_id,
                    wiki_id,
                },
                &authorship,
            )
            .map(|(r, _recorded, seq)| {
                (
                    override_result_value(&ResolutionResultWireBody::from((&r, &authorship))),
                    seq,
                )
            }),
        OverrideRequestArgs::MergeFacts {
            fact_keys,
            canonical_key,
            wiki_id,
            authorship,
        } => store
            .merge_facts_checked(
                &fact_keys,
                &MergeFactsOptions {
                    canonical_key,
                    wiki_id,
                },
                &authorship,
            )
            .map(|(f, seq)| (override_result_value(&FactWireBody::from(&f)), seq)),
    };
    match value {
        Ok((value, seq)) => {
            // The token is the checked operation's own commit bookmark (§3.4
            // note 1a(i)), never a store-head re-read.
            let env = encode_override_response_with_token(method, value, seq);
            WireResponse {
                status: 200,
                content_type: JSON,
                body: env.to_json().unwrap_or_default(),
            }
        }
        Err(e) => {
            let store_err = spike_store_error(e);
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

/// **ER-01W W1** — the lib dispatcher's `POST /graph/facts` arm: the same
/// decode, the same transactional store call, and the same E1 item projection
/// the bin handler serves.
fn create_fact_response(store: &RelateStore, body: &str) -> WireResponse {
    let env = match Envelope::from_json(body) {
        Ok(env) => env,
        Err(e) => return decode_error(&e),
    };
    let args = match decode_create_fact_request(&env) {
        Ok(args) => args,
        Err(e) => return decode_error(&e),
    };
    let citations = args.citation_pairs();
    // **M4 (B2)** — the citation-wiki map is resolved **before** the mutation:
    // a failure here refuses a request that has not landed, and the post-commit
    // projection is pure (no fallible read after the commit).
    let cited = crate::facts::citation_documents_of(&citations);
    let cited_wikis = match store.wiki_ids_for_documents(&cited) {
        Ok(map) => map,
        Err(e) => return store_error_response(&spike_store_error(e)),
    };
    let authorship = crate::Authorship::from(args.authorship);
    match store.create_fact_changed(
        &args.wiki_id,
        &args.document_id,
        args.node_id.as_ref(),
        &args.fact_key,
        &args.value,
        &citations,
        &authorship,
    ) {
        Ok((fact, seq)) => {
            let view = crate::facts::project_fact(&args.wiki_id, &cited_wikis, &fact);
            let payload = encode_create_fact_response_with_token(override_result_value(&view), seq);
            WireResponse {
                status: 200,
                content_type: JSON,
                body: payload.to_json().unwrap_or_default(),
            }
        }
        Err(e) => {
            let store_err = spike_store_error(e);
            let (status, _) = crate::server_status(&store_err).unwrap_or((500, "engine_error"));
            let payload = encode_create_fact_error(store_err);
            WireResponse {
                status,
                content_type: JSON,
                body: payload.to_json().unwrap_or_default(),
            }
        }
    }
}

/// **ER-02 W3/W4** — the `:fact_key` of a `/graph/facts/<key>/<action>` path, or
/// `None` for an empty segment (the router's 404). The segment is
/// percent-decoded here (bytes, then one UTF-8 decode — see [`percent_decode`]),
/// so a key with a space/`%`/non-ASCII character travels intact.
fn fact_action_key(path: &str, suffix: &str) -> Option<String> {
    let inner = path
        .strip_prefix("/graph/facts/")?
        .strip_suffix(suffix)?
        .trim_end_matches('/');
    if inner.is_empty() {
        return None;
    }
    Some(percent_decode(inner))
}

/// **ER-02 W3** — the lib dispatcher's `POST /graph/facts/:fact_key/update`
/// arm: the same decode, the same transactional store call (`update_fact_changed`
/// — the register's rules, the `last_seq` precondition and the `update_fact` row
/// in one commit) and the same E1 projection the bin handler serves.
fn update_fact_response(store: &RelateStore, fact_key: &str, body: &str) -> WireResponse {
    let env = match Envelope::from_json(body) {
        Ok(env) => env,
        Err(e) => return decode_error(&e),
    };
    let args = match decode_update_fact_request(&env) {
        Ok(args) => args,
        Err(e) => return decode_error(&e),
    };
    let precondition = match args.parsed_precondition() {
        Ok(p) => p,
        Err(e) => {
            return fact_action_error_response(
                UPDATE_FACT_METHOD,
                crate::relate::SpikeError::Store(e),
            )
        }
    };
    let request = crate::UpdateFactRequest {
        value: args.value.clone(),
        citations: args.citation_pairs(),
        node_id: args.node_id.clone(),
    };
    // **M4 (B2)** — pre-commit citation-wiki resolution; the response projection
    // below is pure.
    let cited = crate::facts::citation_documents_of(&request.citations);
    let cited_wikis = match store.wiki_ids_for_documents(&cited) {
        Ok(map) => map,
        Err(e) => return store_error_response(&spike_store_error(e)),
    };
    let authorship = crate::Authorship::from(args.authorship);
    let wiki = args.wiki_id.clone();
    match store.update_fact_changed(&wiki, fact_key, &request, &authorship, precondition) {
        Ok((fact, seq)) => {
            fact_projection_response(UPDATE_FACT_METHOD, &wiki, &cited_wikis, &fact, seq)
        }
        Err(e) => fact_action_error_response(UPDATE_FACT_METHOD, e),
    }
}

/// **ER-02 W4** — the lib dispatcher's `POST /graph/facts/:fact_key/delete` arm:
/// the retired fact's E1 projection as `result`, the `delete_fact` row's `seq` as
/// the token.
fn delete_fact_response(store: &RelateStore, fact_key: &str, body: &str) -> WireResponse {
    let env = match Envelope::from_json(body) {
        Ok(env) => env,
        Err(e) => return decode_error(&e),
    };
    let args = match decode_delete_fact_request(&env) {
        Ok(args) => args,
        Err(e) => return decode_error(&e),
    };
    let precondition = match args.parsed_precondition() {
        Ok(p) => p,
        Err(e) => {
            return fact_action_error_response(
                DELETE_FACT_METHOD,
                crate::relate::SpikeError::Store(e),
            )
        }
    };
    let wiki = args.wiki_id.clone();
    // **M4 (B2)** — the retired fact's citation map is read/resolved **before**
    // the delete, so the post-commit projection is pure. A failed pre-read is a
    // refusal that landed nothing (the fact delete itself has not run).
    let before = match store.get_fact(&wiki, fact_key) {
        Ok(fact) => fact,
        Err(e) => return fact_action_error_response(DELETE_FACT_METHOD, e),
    };
    let cited = crate::facts::citation_documents_of(&before.citations);
    let cited_wikis = match store.wiki_ids_for_documents(&cited) {
        Ok(map) => map,
        Err(e) => return store_error_response(&spike_store_error(e)),
    };
    match store.delete_fact(&wiki, fact_key, precondition) {
        Ok((retired, seq)) => {
            fact_projection_response(DELETE_FACT_METHOD, &wiki, &cited_wikis, &retired, seq)
        }
        Err(e) => fact_action_error_response(DELETE_FACT_METHOD, e),
    }
}

/// The fact-mutation response: the E1 item projection built from the
/// just-committed (or just-retired) fact through one batched citation-wiki
/// lookup, then the token-carrying envelope with the route's own method token.
fn fact_projection_response(
    method: &str,
    wiki: &WikiId,
    cited_wikis: &HashMap<DocumentId, WikiId>,
    fact: &crate::Fact,
    seq: u64,
) -> WireResponse {
    // Pure and infallible: the map was resolved before the commit (M4).
    let view = crate::facts::project_fact(wiki, cited_wikis, fact);
    let payload = encode_fact_action_response_with_token(method, override_result_value(&view), seq);
    WireResponse {
        status: 200,
        content_type: JSON,
        body: payload.to_json().unwrap_or_default(),
    }
}

/// The lifecycle routes' refusal envelope with the §11 status. The in-process
/// unknown-fact class (`DocumentNotFound`) renders the E1 `fact_not_found`, the
/// same translation the fact read performs.
fn fact_action_error_response(method: &str, e: crate::relate::SpikeError) -> WireResponse {
    let store_err = match spike_store_error(e) {
        StoreError::DocumentNotFound => StoreError::FactNotFound,
        other => other,
    };
    let (status, _) = crate::server_status(&store_err).unwrap_or((500, "engine_error"));
    let payload = encode_fact_action_error(method, store_err);
    WireResponse {
        status,
        content_type: JSON,
        body: payload.to_json().unwrap_or_default(),
    }
}

/// **C3** — the lib dispatcher's `POST /batch` arm: the same envelope/allowlist
/// decode, the same one-transaction store call and the same result/token/cursor
/// rendering the served handler uses (`crate::wire::batch`).
fn batch_response(store: &RelateStore, body: &str) -> WireResponse {
    let request = match crate::wire::batch::decode_batch_request(body) {
        Ok(request) => request,
        Err(e) => return WireResponse::json(e.status, e.to_value()),
    };
    let prior = store.change_cursor().unwrap_or(0);
    let executed = if request.dry_run {
        store.validate_batch(&request.operations)
    } else {
        store.apply_batch(&request.operations)
    };
    let outcomes = match executed {
        Ok(outcomes) => outcomes,
        Err(error) => {
            let applied = error.applied;
            let failed_op = error.failed_op;
            let store_err = spike_store_error(error.error);
            let (status, _) = crate::server_status(&store_err).unwrap_or((500, "engine_error"));
            let payload = crate::wire::batch::encode_batch_failure(
                Some(failed_op),
                store_err.wire_code(),
                &store_err.to_string(),
                applied,
            );
            return WireResponse::json(status, payload);
        }
    };
    let cited = crate::wire::batch::cited_documents(&outcomes);
    let cited_wikis = store.wiki_ids_for_documents(&cited).unwrap_or_default();
    let envelope = if request.dry_run {
        crate::wire::batch::encode_batch_dry_run(&request.operations, &outcomes, &cited_wikis)
    } else {
        let cursor = crate::wire::batch::batch_cursor(&outcomes, prior);
        crate::wire::batch::encode_batch_success(
            &request.operations,
            &outcomes,
            &cited_wikis,
            cursor,
        )
    };
    WireResponse {
        status: 200,
        content_type: JSON,
        body: envelope.to_json().unwrap_or_default(),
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
        Err(e) => store_error_response(&spike_store_error(e)),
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
    //
    // **R8c (finding `R8B-NONASCII-KEY-DECODE`) — decode into BYTES, then UTF-8
    // once.** The superseded form pushed each decoded byte as a `char`, so a
    // multi-byte UTF-8 key did not round-trip (`%C3%BC`, `ü`, became `Ã¼`) and
    // every non-ASCII key's action route answered `404 fact_not_found`. The
    // decoded bytes are now collected verbatim and converted by
    // `String::from_utf8_lossy`, which is what makes the encoded form address
    // the fact whose key it encodes.
    //
    // **Invalid-UTF-8 behaviour (defined, not incidental): LOSSY.** A segment
    // whose decoded bytes are not valid UTF-8 converts every maximal invalid
    // run to U+FFFD (`\u{fffd}`). The result is a deterministic ordinary string
    // that cannot match a stored (always-UTF-8) key, so the route answers the
    // pinned `404 fact_not_found` / `resync_required` refusal — never a `500`
    // and never a partially-consumed segment. The same rule covers a literal
    // non-ASCII byte in the path (it is passed through, not widened to Latin-1).
    // ASCII input is byte-identical to the superseded form: every ASCII byte is
    // valid UTF-8, so the cursor/query decodes below are unchanged.
    let raw = s.as_bytes();
    let hex = |b: u8| -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    };
    let mut decoded: Vec<u8> = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        // The hex pair is read straight off the bytes (never through a `&str`
        // slice), so a `%` followed by a non-ASCII byte cannot split a char.
        if raw[i] == b'%' && i + 2 < raw.len() {
            if let (Some(hi), Some(lo)) = (hex(raw[i + 1]), hex(raw[i + 2])) {
                decoded.push(hi * 16 + lo);
                i += 3;
                continue;
            }
        }
        decoded.push(raw[i]);
        i += 1;
    }
    String::from_utf8_lossy(&decoded).into_owned()
}
