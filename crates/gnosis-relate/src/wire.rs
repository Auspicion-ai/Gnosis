//! Phase 1 wire slice (D-4): the 11 document/wiki CRUD routes over the adapter.
//!
//! The **codecs are the landed ones** (`gnosis::crud` / `gnosis::wire`), so the
//! envelope, the versioned mutating body, the §11 status map and the error
//! envelopes are not re-implemented here — only the handlers are. That is the
//! point of the adapter: the contract layer is reused, the substrate is replaced.

use gnosis::crud::{
    decode_crud_request, encode_crud_error, encode_crud_response_with_token, CrudRequestArgs,
    CrudResult,
};
use gnosis::{CrudMethod, DocState, DocumentId, Envelope, ListDocumentsFilter, StoreError, WikiId};
use serde_json::json;

use crate::RelateStore;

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
        (
            "POST",
            "/documents"
            | "/documents/:id/update"
            | "/documents/:id/publish"
            | "/documents/:id/unpublish"
            | "/documents/:id/archive"
            | "/wikis",
        ) => handle_envelope(store, body),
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

fn dispatch(store: &RelateStore, method: CrudMethod, args: CrudRequestArgs) -> WireResponse {
    let result: Result<CrudResult, crate::SpikeError> = match args {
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
            .and_then(|d| d.ok_or(crate::SpikeError::Store(StoreError::DocumentNotFound)))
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
            let env = encode_crud_response_with_token(method, result, None);
            WireResponse {
                status: 200,
                content_type: JSON,
                body: env.to_json().unwrap_or_default(),
            }
        }
        Err(e) => {
            let store_err = match e {
                crate::SpikeError::Store(s) => s,
                _ => StoreError::EngineError,
            };
            let (status, _) = gnosis::server_status(&store_err).unwrap_or((500, "engine_error"));
            let env = encode_crud_error(method, store_err);
            WireResponse {
                status,
                content_type: JSON,
                body: env.to_json().unwrap_or_default(),
            }
        }
    }
}

fn decode_error(e: &gnosis::DecodeError) -> WireResponse {
    let status = gnosis::request_decode_status(e).unwrap_or(400);
    WireResponse::json(
        status,
        json!({
            "code": gnosis::request_decode_code(e).unwrap_or("invalid_json"),
            "message": gnosis::request_decode_message(e),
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
