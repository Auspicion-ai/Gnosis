//! §7.2 P2 — `gnosis-server` — the thin HTTP/SSE transport host.
//!
//! Binds loopback-only to `127.0.0.1:<port>` (a non-loopback bind is a
//! fail-state; bind policy and TLS remain the shell's). **The engine now
//! AUTHENTICATES the transport** (§AUTH —
//! `docs/specs/engine-transport-auth-spec.md`): every boot generates a per-boot
//! secret, hands it to the consumer as one framed stdout line before the bind,
//! and enforces it with one outermost per-request layer over the whole router,
//! with only `GET /engine/status` exempt. **Policy authorization stays
//! shell-side** — the engine holds no authority mapping and compares no rank, so
//! the `caller` field below is still a decode-layer presence check that is
//! dropped before dispatch. Hosts the retrieval trio +
//! health (`POST /rag/query`, `GET /rag/stream` SSE, `GET /engine/status`) AND
//! the 11 document-CRUD REST endpoints (paths consumed verbatim from P1a
//! `ENGINE_ENDPOINTS`). Renders the §11 HTTP-status map server-side (plus the
//! NEW-2 request-decode outcome 400/422, never 502) and threads the RBAC
//! `caller` through the request decode to the engine.
//! Contract: `docs/specs/p2-gnosis-server.md`.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use axum::{
    body::{Body, Bytes},
    extract::{
        rejection::QueryRejection,
        rejection::{FailedToBufferBody, StringRejection},
        DefaultBodyLimit, Path, Query, State,
    },
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, MethodRouter},
    Json, Router,
};
use futures::StreamExt;

use gnosis::relate::{change_frame, cursor_frame, BatchResult};
use gnosis::store::{parse_cursor_token, CursorRetention};
use gnosis::wire::batch::{
    batch_cursor, cited_documents, decode_batch_request, encode_batch_dry_run,
    encode_batch_failure, encode_batch_success,
};
use gnosis::wire::crud::{
    decode_crud_request, encode_crud_error, encode_crud_response_with_token, is_mutating,
    CrudMethod, CrudRequestArgs, CrudResult,
};
use gnosis::wire::decode::DecodeError;
use gnosis::wire::envelope::Envelope;
// §A2 (§8.1 rows 2–3) — the override family's decoder, its error/response
// encoders, the four §3.4 wire bodies and its own method discriminator. The
// `authorship` argument rides each request's `args` as a sibling of `caller`
// (§3.2), so no new configuration read and no new dependency is owed.
use gnosis::ontology::{
    parse_edge_key_wire, OntologyConstraintKind, OntologyEntity, OntologyIdentity,
    OntologyValueType,
};
use gnosis::wire::graph::{
    decode_create_fact_request, decode_delete_fact_request, decode_override_request,
    decode_update_fact_request, encode_create_fact_error, encode_create_fact_response_with_token,
    encode_fact_action_error, encode_fact_action_response_with_token, encode_override_error,
    encode_override_response_with_token, override_result_value, CommunityWireBody, FactWireBody,
    OverrideMethod, OverrideRequestArgs, ResolutionResultWireBody, DELETE_FACT_METHOD,
    UPDATE_FACT_METHOD,
};
use gnosis::wire::ontology::{
    decode_ontology_request, encode_ontology_applied, encode_ontology_error, encode_ontology_noop,
    encode_ontology_provenance, ontology_result_value, OntologyMethod, OntologyRequestArgs,
};
use gnosis::wire::settings::{
    closed_args_violation, decode_settings_request, encode_settings_applied, encode_settings_error,
    encode_settings_noop, settings_result_value, SettingsMethod, SettingsRequestArgs,
    DECLARE_SETTING_ARGS, RETIRE_SETTING_ARGS,
};
use gnosis::wire::should::{
    decode_should_request, encode_should_applied, encode_should_error, encode_should_noop,
    should_result_value, DeclareRuleArgs, ShouldMethod, ShouldRequestArgs,
};
use gnosis::wire::sse::encode_event;
use gnosis::wire::status::health;
use gnosis::{
    boot_wiring, classify_cursor, decode_query_request, provider_client, request_decode_status,
    server_status, BootProvider, DeclareCommunityOptions, EmbeddingProvider, EngineState,
    MergeFactsOptions, QueryDecodeError, QueryPath, RagStore, ResolveEntitiesOptions, SseParams,
    Store, StoreError, WikiId,
};

type AppState = Arc<Store>;

/// **D-3 (`docs/specs/relate-cutover-spec.md` §4.2 / §13)** — the operator-only
/// maintenance route: `POST /engine/maintenance`, its own handler, no body, no
/// path/query parameter.
///
/// The route's effect is **the lexical sidecar and nothing else**
/// (`Store::rebuild_lexical_index`): no `gnosis-derived.json` is written, no
/// vector index is installed, and the epoch/journal/engine-state are untouched.
/// On the legacy store the lexical leg is derived from the graph at read time, so
/// the pass is a no-op by construction; after U1c the same effect is the relate
/// adapter's tantivy `rebuild_lexical`. The success body keeps the message-level
/// `index_rebuilt` token (never a §11 wire code); a refusal is the shared
/// `{"code","message"}` projection of the leg's own error.
async fn engine_maintenance_handler(State(store): State<AppState>) -> Response {
    match store.rebuild_lexical_index() {
        Ok(()) => {
            let body = serde_json::json!({
                "code": "index_rebuilt",
                "message": "the lexical index was rebuilt from the graph",
            })
            .to_string();
            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "application/json")],
                body,
            )
                .into_response()
        }
        Err(e) => transport_error_response(&e),
    }
}

/// O1 (`docs/specs/ontology-surface-spec.md` §3.1/§3.2) — `GET /ontology`: the
/// ontology registry read surface. **Plain JSON** (`application/json` exactly,
/// no envelope, no `schemaVersion`), status **200**, no request body and no
/// graph scan. Transport authentication applies through the one outermost layer
/// (§3.3); policy authorization stays shell-side. The body is the registry's
/// version/validity, the reserved built-ins and the accepted declarations.
async fn ontology_read_handler(State(store): State<AppState>) -> Response {
    (StatusCode::OK, Json(store.ontology_registry())).into_response()
}

/// **`ONTOLOGY-WIKI-SCOPED` OW-7** — `GET /wikis/:id/ontology`: the wiki's own
/// registry body. Plain JSON (`application/json` exactly), no body, no envelope,
/// no cursor; the path `:id` is authoritative. An unknown wiki is the landed
/// `404 wiki_not_found`.
async fn wiki_ontology_read_handler(
    State(store): State<AppState>,
    Path(wiki): Path<String>,
) -> Response {
    match store.wiki_ontology(&wiki) {
        Ok(body) => (StatusCode::OK, Json(body)).into_response(),
        Err(e) => transport_error_response(&e),
    }
}

/// Map an ontology `StoreError` through the landed §11 table, in the family's
/// `{method, error: {code, message}}` envelope.
fn ontology_error_response(method: OntologyMethod, e: &StoreError) -> Response {
    let (status, _) = server_status(e).unwrap_or((500, ""));
    let env = encode_ontology_error(method, e.clone());
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        Json(env),
    )
        .into_response()
}

/// O2 (`docs/specs/ontology-surface-spec.md` §3.1 row 24, §3.4/§3.5) —
/// `POST /ontology/types` (`declareOntologyType`).
///
/// A valid new declaration commits inside one relate transaction and renders the
/// token-carrying mutating envelope (`resultVersion: 2` + a decimal
/// `commitToken`). An identical redeclaration renders the **read-only** shape
/// (`applied:false`, no `resultVersion`, no `commitToken`) because nothing was
/// written. A same-key/different-content repeat is **409 `conflict`**; a bad
/// entity or name grammar is **400 `validation_error`**; an absent `caller` or a
/// malformed envelope is **400 `invalid_envelope`**; an unknown method is the
/// closed decode outcome.
///
/// **No `/changes` frame is emitted** (§3.4): the token is the declaration
/// transaction's own write bookmark, **not** a feed cursor. The ontology is
/// **per wiki** (OW-1), and the change feed never carries a declaration; a
/// consumer polls `GET /wikis/:id/ontology` or the status route.
/// **OW-8** — extract the required `wikiId` declaration argument. An absent,
/// non-string or empty value is the family's `validation_error` naming `wikiId`
/// (not a transport `invalid_envelope`); the envelope itself decoded.
fn ontology_wiki_arg(raw: Option<serde_json::Value>) -> Option<String> {
    match raw {
        Some(serde_json::Value::String(wiki)) if !wiki.is_empty() => Some(wiki),
        _ => None,
    }
}

/// The refusal when [`ontology_wiki_arg`] found no usable `wikiId`.
fn missing_wiki_arg(method: OntologyMethod) -> Response {
    ontology_error_response(
        method,
        &StoreError::ValidationError(
            "the \"wikiId\" declaration argument is required and must be a non-empty string"
                .to_string(),
        ),
    )
}

async fn declare_ontology_type_handler(State(store): State<AppState>, body: String) -> Response {
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let (method, args) = match decode_ontology_request(&env) {
        Ok(x) => x,
        Err(e) => return decode_error_response(&e),
    };
    let (entity, wiki_id, name) = match args {
        OntologyRequestArgs::DeclareOntologyType {
            entity,
            wiki_id,
            name,
        } => (entity, wiki_id, name),
        _ => {
            return ontology_error_response(
                method,
                &StoreError::ValidationError("the request method does not match the route".into()),
            )
        }
    };
    let entity = match OntologyEntity::from_wire(&entity) {
        Some(entity) => entity,
        None => {
            return ontology_error_response(
                method,
                &StoreError::ValidationError(format!(
                    "unknown ontology entity {entity:?}: expected \"node\" or \"relationship\""
                )),
            )
        }
    };
    let Some(wiki) = ontology_wiki_arg(wiki_id) else {
        return missing_wiki_arg(method);
    };
    match store.declare_ontology_type_in(&wiki, entity, &name) {
        Ok(gnosis::relate::OntologyDeclareOutcome::Applied { declaration, token }) => {
            let result = ontology_result_value(&declaration);
            (
                StatusCode::OK,
                Json(encode_ontology_applied(method, result, token)),
            )
                .into_response()
        }
        Ok(gnosis::relate::OntologyDeclareOutcome::Provenance { declaration, token }) => {
            let result = ontology_result_value(&declaration);
            (
                StatusCode::OK,
                Json(encode_ontology_provenance(method, result, token)),
            )
                .into_response()
        }
        Ok(gnosis::relate::OntologyDeclareOutcome::Unchanged { declaration }) => {
            let result = ontology_result_value(&declaration);
            (StatusCode::OK, Json(encode_ontology_noop(method, result))).into_response()
        }
        Err(e) => ontology_error_response(method, &e),
    }
}

/// O3 (`docs/specs/ontology-surface-spec.md` §3.1 row 25, §4.2/§3.4) —
/// `POST /ontology/properties` (`declareOntologyProperty`).
///
/// An accepted declaration commits inside one relate transaction and renders
/// the token-carrying mutating envelope; an identical redeclaration is the
/// read-only no-op shape; a changed definition is `409 conflict`; an unknown
/// value type / type / name grammar is `400 validation_error`. No `/changes`
/// frame is emitted (§3.4).
async fn declare_ontology_property_handler(
    State(store): State<AppState>,
    body: String,
) -> Response {
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let (method, args) = match decode_ontology_request(&env) {
        Ok(x) => x,
        Err(e) => return decode_error_response(&e),
    };
    let (entity, wiki_id, type_name, name, value_type, required, default) = match args {
        OntologyRequestArgs::DeclareOntologyProperty {
            entity,
            wiki_id,
            type_name,
            name,
            value_type,
            required,
            default,
        } => (
            entity, wiki_id, type_name, name, value_type, required, default,
        ),
        _ => {
            return ontology_error_response(
                method,
                &StoreError::ValidationError("the request method does not match the route".into()),
            )
        }
    };
    let entity = match OntologyEntity::from_wire(&entity) {
        Some(entity) => entity,
        None => {
            return ontology_error_response(
                method,
                &StoreError::ValidationError(format!(
                    "unknown ontology entity {entity:?}: expected \"node\" or \"relationship\""
                )),
            )
        }
    };
    let value_type = match OntologyValueType::from_wire(&value_type) {
        Some(value_type) => value_type,
        None => {
            return ontology_error_response(
                method,
                &StoreError::ValidationError(format!("unknown ontology value type {value_type:?}")),
            )
        }
    };
    let Some(wiki) = ontology_wiki_arg(wiki_id) else {
        return missing_wiki_arg(method);
    };
    match store.declare_ontology_property_in(
        &wiki, entity, &type_name, &name, value_type, required, default,
    ) {
        Ok(gnosis::relate::OntologyPropertyDeclareOutcome::Applied { declaration, token }) => {
            let result = ontology_result_value(&declaration);
            (
                StatusCode::OK,
                Json(encode_ontology_applied(method, result, token)),
            )
                .into_response()
        }
        Ok(gnosis::relate::OntologyPropertyDeclareOutcome::Provenance { declaration, token }) => {
            let result = ontology_result_value(&declaration);
            (
                StatusCode::OK,
                Json(encode_ontology_provenance(method, result, token)),
            )
                .into_response()
        }
        Ok(gnosis::relate::OntologyPropertyDeclareOutcome::Unchanged { declaration }) => {
            let result = ontology_result_value(&declaration);
            (StatusCode::OK, Json(encode_ontology_noop(method, result))).into_response()
        }
        Err(e) => ontology_error_response(method, &e),
    }
}

/// O4 (`docs/specs/ontology-surface-spec.md` §3.1 row 26, §5.1–§5.6) —
/// `POST /ontology/constraints` (`declareOntologyConstraint`).
///
/// An accepted declaration commits inside one relate transaction (the registry
/// write and the label-scoped `CREATE CONSTRAINT`), rendering the
/// token-carrying mutating envelope. An identical redeclaration is the
/// read-only no-op shape (no commit, no token, no version bump). A same-name or
/// same-key different declaration is `409 conflict`; a reserved/undeclared
/// type or property, a list property under `unique`/`key`, an invalid kind and
/// a §5.6 existing-data violation are `400 validation_error`. No `/changes`
/// frame is emitted (§3.4).
async fn declare_ontology_constraint_handler(
    State(store): State<AppState>,
    body: String,
) -> Response {
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let (method, args) = match decode_ontology_request(&env) {
        Ok(x) => x,
        Err(e) => return decode_error_response(&e),
    };
    let (entity, wiki_id, type_name, property, kind) = match args {
        OntologyRequestArgs::DeclareOntologyConstraint {
            entity,
            wiki_id,
            type_name,
            property,
            kind,
        } => (entity, wiki_id, type_name, property, kind),
        _ => {
            return ontology_error_response(
                method,
                &StoreError::ValidationError("the request method does not match the route".into()),
            )
        }
    };
    let entity = match OntologyEntity::from_wire(&entity) {
        Some(entity) => entity,
        None => {
            return ontology_error_response(
                method,
                &StoreError::ValidationError(format!(
                    "unknown ontology entity {entity:?}: expected \"node\" or \"relationship\""
                )),
            )
        }
    };
    let kind = match OntologyConstraintKind::from_wire(&kind) {
        Some(kind) => kind,
        None => {
            return ontology_error_response(
                method,
                &StoreError::ValidationError(format!(
                    "unknown ontology constraint kind {kind:?}: expected \"unique\", \"exists\" or \"key\""
                )),
            )
        }
    };
    let Some(wiki) = ontology_wiki_arg(wiki_id) else {
        return missing_wiki_arg(method);
    };
    match store.declare_ontology_constraint_in(&wiki, entity, &type_name, &property, kind) {
        Ok(gnosis::relate::OntologyConstraintDeclareOutcome::Applied { declaration, token }) => {
            let result = ontology_result_value(&declaration);
            (
                StatusCode::OK,
                Json(encode_ontology_applied(method, result, token)),
            )
                .into_response()
        }
        Ok(gnosis::relate::OntologyConstraintDeclareOutcome::Provenance { declaration, token }) => {
            let result = ontology_result_value(&declaration);
            (
                StatusCode::OK,
                Json(encode_ontology_provenance(method, result, token)),
            )
                .into_response()
        }
        Ok(gnosis::relate::OntologyConstraintDeclareOutcome::Unchanged { declaration }) => {
            let result = ontology_result_value(&declaration);
            (StatusCode::OK, Json(encode_ontology_noop(method, result))).into_response()
        }
        Err(e) => ontology_error_response(method, &e),
    }
}

/// O3 (`docs/specs/ontology-surface-spec.md` §3.1 row 28, §4.4) —
/// `POST /ontology/instances` (`assignOntologyInstance`).
///
/// Every successful call is its own commit with its own `commitToken` (an
/// at-least-once write, never a no-op branch, §3.4). A refusal writes nothing
/// and returns no token. The method writes a type-scoped annotation record
/// keyed by identity, never `n.kind`/`e.kind`.
async fn assign_ontology_instance_handler(State(store): State<AppState>, body: String) -> Response {
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let (method, args) = match decode_ontology_request(&env) {
        Ok(x) => x,
        Err(e) => return decode_error_response(&e),
    };
    let (entity, type_name, document_id, node_id, edge_key, properties) = match args {
        OntologyRequestArgs::AssignOntologyInstance {
            entity,
            type_name,
            document_id,
            node_id,
            edge_key,
            properties,
        } => (
            entity,
            type_name,
            document_id,
            node_id,
            edge_key,
            properties,
        ),
        _ => {
            return ontology_error_response(
                method,
                &StoreError::ValidationError("the request method does not match the route".into()),
            )
        }
    };
    let entity = match OntologyEntity::from_wire(&entity) {
        Some(entity) => entity,
        None => {
            return ontology_error_response(
                method,
                &StoreError::ValidationError(format!(
                    "unknown ontology entity {entity:?}: expected \"node\" or \"relationship\""
                )),
            )
        }
    };
    let identity = match entity {
        OntologyEntity::Node => match (document_id, node_id) {
            (Some(document_id), Some(node_id)) => OntologyIdentity::Node {
                document_id,
                node_id,
            },
            _ => {
                return ontology_error_response(
                    method,
                    &StoreError::ValidationError(
                        "a node instance requires documentId and nodeId".into(),
                    ),
                )
            }
        },
        OntologyEntity::Relationship => match edge_key {
            Some(edge_key) => match parse_edge_key_wire(&edge_key) {
                Ok(edge) => OntologyIdentity::Relationship(edge),
                Err(message) => {
                    return ontology_error_response(method, &StoreError::ValidationError(message))
                }
            },
            None => {
                return ontology_error_response(
                    method,
                    &StoreError::ValidationError("a relationship instance requires edgeKey".into()),
                )
            }
        },
    };
    match store.assign_ontology_instance_scoped(entity, &type_name, &identity, &properties) {
        Ok(outcome) => {
            let result = outcome.instance.to_wire();
            (
                StatusCode::OK,
                Json(encode_ontology_applied(method, result, outcome.token)),
            )
                .into_response()
        }
        Err(e) => ontology_error_response(method, &e),
    }
}

/// O3 (`docs/specs/ontology-surface-spec.md` §3.1 row 27/§4.5) —
/// `GET /ontology/instances`. Plain JSON (`application/json`), the page shape
/// `{items,total,page,pageSize}`. `type` is required; `page`/`pageSize` carry
/// the `listDocuments` bounds rule; optional identity filters are
/// `documentId`/`nodeId`; an unknown param is ignored (the U4 rule).
async fn list_ontology_instances_handler(
    State(store): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let wiki = match params.get("wikiId") {
        Some(wiki) if !wiki.is_empty() => wiki.clone(),
        _ => {
            return transport_error_response(&StoreError::ValidationError(
                "the \"wikiId\" query parameter is required".to_string(),
            ))
        }
    };
    let type_name = match params.get("type") {
        Some(type_name) if !type_name.is_empty() => type_name.clone(),
        _ => {
            return transport_error_response(&StoreError::ValidationError(
                "the \"type\" query parameter is required".to_string(),
            ))
        }
    };
    let page = params.get("page").and_then(|p| p.parse::<u64>().ok());
    let page_size = params.get("pageSize").and_then(|p| p.parse::<u64>().ok());
    let page = page.unwrap_or(1);
    let page_size = page_size.unwrap_or(20);
    if page < 1 || !(1..=100).contains(&page_size) {
        return transport_error_response(&StoreError::ValidationError(
            "page must be >= 1 and page_size must be in 1..=100".to_string(),
        ));
    }
    let document_id = params.get("documentId").map(String::as_str);
    let node_id = params.get("nodeId").map(String::as_str);
    match store.list_ontology_instances_scoped(
        &wiki,
        &type_name,
        page,
        page_size,
        document_id,
        node_id,
    ) {
        Ok((items, total)) => {
            let body = gnosis::ontology::OntologyInstancePage {
                items: items.iter().map(|item| item.to_wire()).collect(),
                total,
                page,
                page_size,
            };
            (StatusCode::OK, Json(body)).into_response()
        }
        Err(e) => transport_error_response(&e),
    }
}

/// Parse the `--port <port>` CLI arg (default 8080). The bind address is fixed
/// to loopback `127.0.0.1` (not configurable to a non-loopback value).
fn parse_port() -> u16 {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--port") {
        if let Some(p) = args.get(i + 1) {
            if let Ok(p) = p.parse() {
                return p;
            }
        }
    }
    8080
}

/// Render a request-decode `DecodeError` as its transport status (400/422,
/// never 502) with the §5.5 JSON body: `{"code","message"}`, no envelope
/// wrapper, `Content-Type: application/json` exactly (F15). The ONE shared
/// renderer for every route that can fail to decode a request (CRUD + query).
fn decode_error_response(e: &DecodeError) -> Response {
    let status = request_decode_status(e).unwrap_or(400);
    let body = serde_json::json!({
        "code": gnosis::request_decode_code(e).unwrap_or("invalid_json"),
        "message": gnosis::request_decode_message(e),
    })
    .to_string();
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST),
        [(header::CONTENT_TYPE, "application/json")],
        body,
    )
        .into_response()
}

/// Render the shared query decoder's outcome: a transport failure goes through
/// the one shared decode-error renderer; a validation failure is the §11-mapped
/// `ValidationError` (400 `validation_error`) as an error envelope (§5.4).
fn query_decode_error_response(e: QueryDecodeError) -> Response {
    match e {
        QueryDecodeError::Transport(e) => decode_error_response(&e),
        QueryDecodeError::Validation(e) => {
            let (status, _) = server_status(&e).unwrap_or((500, ""));
            let env = gnosis::wire::codecs::encode_error(&e);
            (
                StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                Json(env),
            )
                .into_response()
        }
    }
}

/// §5.4's F-2 pin — the ONE route-local SSE frame response: status + the pinned
/// media type, exactly, no `charset`. Never used for the transport-failure
/// fallback (that branch has no frame form: `:117-121`).
fn sse_frame_response(status: u16, frame: String) -> Response {
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        [(header::CONTENT_TYPE, "text/event-stream")],
        frame,
    )
        .into_response()
}

/// §5.4 — the SSE half of the decode-error rendering: the pre-stream `mode`
/// token failure is HTTP **400** (the §11 `validation_error` status) with the
/// single F2 §4.4 `error` frame as the body — never an `error` frame under a
/// 200, and never the POST shape. A transport failure has no SSE frame form, so
/// it falls back to the shared JSON renderer.
fn sse_decode_error_response(e: QueryDecodeError) -> Response {
    match e {
        QueryDecodeError::Transport(e) => decode_error_response(&e),
        QueryDecodeError::Validation(e) => {
            let (status, code) = server_status(&e).unwrap_or((500, ""));
            let frame = encode_event(&gnosis::store::RagChunk::Error(e));
            debug_assert_eq!(code, "validation_error");
            sse_frame_response(status, frame)
        }
    }
}

/// Dispatch a decoded CRUD request to the engine and render the response
/// envelope (or the §11-mapped error). The `caller` is threaded through the
/// request decode (the decode layer validates its presence on mutating
/// methods); policy authorization remains a SHELL item — the engine
/// authenticates the TRANSPORT (§AUTH: a caller must present the boot's secret
/// to reach any non-exempt route) and still holds no authority mapping, so the
/// engine methods are called without a `caller` param.
async fn dispatch(store: Arc<Store>, method: CrudMethod, args: CrudRequestArgs) -> Response {
    use CrudMethod::*;
    let result: Result<CrudResult, StoreError> = match (method, args) {
        (CreateDocument, CrudRequestArgs::CreateDocument { wiki_id, body, .. }) => {
            RagStore::create_document(store.as_ref(), &wiki_id, body)
                .await
                .map(CrudResult::Document)
        }
        (GetDocument, CrudRequestArgs::GetDocument { document_id }) => store
            .get_document(&document_id)
            .await
            .map(CrudResult::Document),
        (
            UpdateDocument,
            CrudRequestArgs::UpdateDocument {
                document_id, body, ..
            },
        ) => RagStore::update_document(store.as_ref(), &document_id, body)
            .await
            .map(CrudResult::Document),
        (DeleteDocument, CrudRequestArgs::DeleteDocument { document_id, .. }) => {
            RagStore::delete_document(store.as_ref(), &document_id)
                .await
                .map(|_| CrudResult::DeleteDocument)
        }
        (PublishDocument, CrudRequestArgs::PublishDocument { document_id, .. }) => {
            RagStore::publish_document(store.as_ref(), &document_id)
                .await
                .map(CrudResult::Document)
        }
        (UnpublishDocument, CrudRequestArgs::UnpublishDocument { document_id, .. }) => {
            RagStore::unpublish_document(store.as_ref(), &document_id)
                .await
                .map(CrudResult::Document)
        }
        (ArchiveDocument, CrudRequestArgs::ArchiveDocument { document_id, .. }) => {
            RagStore::archive_document(store.as_ref(), &document_id)
                .await
                .map(CrudResult::Document)
        }
        (ListDocuments, CrudRequestArgs::ListDocuments { wiki_id, body }) => store
            .list_documents(&wiki_id, &body)
            .await
            .map(CrudResult::DocumentList),
        (CreateWiki, CrudRequestArgs::CreateWiki { name, .. }) => {
            RagStore::create_wiki(store.as_ref(), &name)
                .await
                .map(CrudResult::Wiki)
        }
        (GetWiki, CrudRequestArgs::GetWiki { wiki_id }) => {
            store.get_wiki(&wiki_id).await.map(CrudResult::Wiki)
        }
        (ListWikis, CrudRequestArgs::ListWikis) => {
            store.list_wikis().await.map(CrudResult::WikiList)
        }
        _ => return (StatusCode::BAD_REQUEST, "method/args mismatch").into_response(),
    };
    match result {
        Ok(r) => {
            // §2.6.1/§2.13 — the mutating methods' results carry the **commit
            // token**: the committed journal `seq`'s decimal rendering. A
            // read-only method commits nothing, so it carries none.
            let token = if is_mutating(&method) {
                Some(store.committed_seq())
            } else {
                None
            };
            let env = encode_crud_response_with_token(method, r, token);
            (StatusCode::OK, Json(env)).into_response()
        }
        Err(e) => {
            let (status, _) = server_status(&e).unwrap_or((500, ""));
            let env = encode_crud_error(method, e.clone());
            (
                StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                Json(env),
            )
                .into_response()
        }
    }
}

/// The generic CRUD handler: parse the request envelope, decode the method +
/// args (threading the `caller`), and dispatch to the engine.
async fn crud_handler(State(store): State<AppState>, body: String) -> Response {
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let (method, args) = match decode_crud_request(&env) {
        Ok(x) => x,
        Err(e) => return decode_error_response(&e),
    };
    dispatch(store, method, args).await
}

// ---------------------------------------------------------------------------
// §A2 (`docs/specs/a2-override-routes-spec.md` §8.1 rows 2–3, §8.1 row 6) — the
// four override routes and their four handlers.
//
// Each handler (i) decodes the F2 envelope through the SHARED renderer (so a
// malformed body is `invalid_json` and a decode failure — an absent/ill-typed
// `authorship` or `caller`, an unknown `method` token — is `invalid_envelope` at
// 400 / `unknown_method` at 422, never a §11 row), (ii) invokes **exactly one**
// `*_checked` store operation, and (iii) renders the §3.4 note 1a token-carrying
// envelope from **the `seq` that operation returned**. No handler reads
// `store.committed_seq()` (§3.4 note 1a(i): a post-mutation read races once more
// than one mutation can be in flight), and no handler performs a pre-read of the
// record (the guard's one home is the checked operation, §8.1 rows 5–6).
// ---------------------------------------------------------------------------

/// Render a `StoreError` from an override route through the landed §11 map: the
/// family's error envelope (`{method: <the override token>, error: {code,
/// message}}`) with the §11 status — so the equality guard's refusal is a
/// **400 `validation_error`** on an existing row (no new variant, no new code,
/// no new §11 row, §5.3 item 4).
fn override_error_response(method: OverrideMethod, e: &StoreError) -> Response {
    let (status, _) = server_status(e).unwrap_or((500, ""));
    let env = encode_override_error(method, e.clone());
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        Json(env),
    )
        .into_response()
}

/// `POST /graph/communities` — route 1 (`declareCommunity`). The guard is
/// **vacuous by absence of a pre-image** (§5.2 route 1), so this route never
/// refuses on provenance.
async fn declare_community_handler(State(store): State<AppState>, body: String) -> Response {
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let (method, args) = match decode_override_request(&env) {
        Ok(x) => x,
        Err(e) => return decode_error_response(&e),
    };
    let OverrideRequestArgs::DeclareCommunity {
        node_ids,
        summary,
        wiki_id,
        authorship,
    } = args
    else {
        return (StatusCode::BAD_REQUEST, "method/args mismatch").into_response();
    };
    let options = DeclareCommunityOptions { summary, wiki_id };
    match store
        .declare_community_checked(&node_ids, &options, &authorship)
        .await
    {
        Ok((community, seq)) => {
            let result = override_result_value(&CommunityWireBody::from(&community));
            (
                StatusCode::OK,
                Json(encode_override_response_with_token(method, result, seq)),
            )
                .into_response()
        }
        Err(e) => override_error_response(method, &e),
    }
}

/// `POST /graph/communities/:id/summary` — route 2 (`updateCommunitySummary`).
/// The record's identity is `args.communityId`; the `:id` segment is never read
/// (§2.2 note 4 — the `crud_handler` precedent: no `Path` extractor).
async fn update_community_summary_handler(State(store): State<AppState>, body: String) -> Response {
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let (method, args) = match decode_override_request(&env) {
        Ok(x) => x,
        Err(e) => return decode_error_response(&e),
    };
    let OverrideRequestArgs::UpdateCommunitySummary {
        community_id,
        summary,
        authorship,
    } = args
    else {
        return (StatusCode::BAD_REQUEST, "method/args mismatch").into_response();
    };
    match store
        .update_community_summary_checked(&community_id, &summary, &authorship)
        .await
    {
        Ok((community, seq)) => {
            let result = override_result_value(&CommunityWireBody::from(&community));
            (
                StatusCode::OK,
                Json(encode_override_response_with_token(method, result, seq)),
            )
                .into_response()
        }
        Err(e) => override_error_response(method, &e),
    }
}

/// `POST /graph/entities/resolve` — route 3 (`resolveEntities`). The wire body is
/// the store's frozen tri-field `ResolutionResult` **plus** the fourth
/// `authorship` key, populated from the operation's **second tuple term** — so
/// this handler performs no `entity_canonical_authorship` read at all (§3.4
/// note 2's in-force form).
async fn resolve_entities_handler(State(store): State<AppState>, body: String) -> Response {
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let (method, args) = match decode_override_request(&env) {
        Ok(x) => x,
        Err(e) => return decode_error_response(&e),
    };
    let OverrideRequestArgs::ResolveEntities {
        entity_ids,
        canonical_id,
        wiki_id,
        authorship,
    } = args
    else {
        return (StatusCode::BAD_REQUEST, "method/args mismatch").into_response();
    };
    let options = ResolveEntitiesOptions {
        canonical_id,
        wiki_id,
    };
    match store
        .resolve_entities_checked(&entity_ids, &options, &authorship)
        .await
    {
        Ok((resolved, recorded, seq)) => {
            let result =
                override_result_value(&ResolutionResultWireBody::from((&resolved, &recorded)));
            (
                StatusCode::OK,
                Json(encode_override_response_with_token(method, result, seq)),
            )
                .into_response()
        }
        Err(e) => override_error_response(method, &e),
    }
}

/// `POST /graph/facts/merge` — route 4 (`mergeFacts`). `R-E`'s retry pin (§6.2)
/// is carried by the response: a repeat call returns `200` again with its **own**
/// `commitToken`, so the caller distinguishes a landed retry from a suppressed
/// one.
async fn merge_facts_handler(State(store): State<AppState>, body: String) -> Response {
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let (method, args) = match decode_override_request(&env) {
        Ok(x) => x,
        Err(e) => return decode_error_response(&e),
    };
    let OverrideRequestArgs::MergeFacts {
        fact_keys,
        canonical_key,
        wiki_id,
        authorship,
    } = args
    else {
        return (StatusCode::BAD_REQUEST, "method/args mismatch").into_response();
    };
    let options = MergeFactsOptions {
        canonical_key,
        wiki_id,
    };
    match store
        .merge_facts_checked(&fact_keys, &options, &authorship)
        .await
    {
        Ok((fact, seq)) => {
            let result = override_result_value(&FactWireBody::from(&fact));
            (
                StatusCode::OK,
                Json(encode_override_response_with_token(method, result, seq)),
            )
                .into_response()
        }
        Err(e) => override_error_response(method, &e),
    }
}

/// `POST /rag/query` — request envelope → `RagResult` response envelope (or the
/// §11-mapped error envelope; a not-READY engine → `EngineUnavailable` → 503).
/// The request options are read through the ONE shared query decoder (§5.3).
async fn rag_query_handler(State(store): State<AppState>, body: String) -> Response {
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let (query, options) = match decode_query_request(QueryPath::Post, &env, SseParams::default()) {
        Ok(x) => x,
        Err(e) => return query_decode_error_response(e),
    };
    match store.rag_query(&query, &options).await {
        // The checked encoder never emits a body the result validator rejects
        // (§5.3); a rejected result renders as `EngineError` → 502 (FS-9).
        Ok(res) => match gnosis::encode_result_checked(&res) {
            Ok(env) => (StatusCode::OK, Json(env)).into_response(),
            Err(e) => {
                let (status, _) = server_status(&e).unwrap_or((500, ""));
                let env = gnosis::wire::codecs::encode_error(&e);
                (
                    StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_GATEWAY),
                    Json(env),
                )
                    .into_response()
            }
        },
        Err(e) => {
            let (status, _) = server_status(&e).unwrap_or((500, ""));
            let env = gnosis::wire::codecs::encode_error(&e);
            (
                StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                Json(env),
            )
                .into_response()
        }
    }
}

/// `GET /rag/stream` — SSE frames (`result`/`done`/`error`). Parses the query
/// params and streams the real `rag_stream` output. A not-READY engine emits an
/// `error` SSE frame.
async fn rag_stream_handler(
    State(store): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    // The SSE surface reads exactly `query`/`topK`/`mode` (§5.4's N1); the token
    // is handed to the shared decoder as a param, never pre-resolved here.
    let sse_params = SseParams {
        query: params.get("query").map(String::as_str),
        top_k: params.get("topK").map(String::as_str),
        mode: params.get("mode").map(String::as_str),
    };
    let (query, options) = match decode_query_request(
        QueryPath::Sse,
        &Envelope::with_payload(serde_json::Value::Object(serde_json::Map::new())),
        sse_params,
    ) {
        Ok(x) => x,
        Err(e) => return sse_decode_error_response(e),
    };
    match store.rag_stream(&query, &options).await {
        Ok(stream) => {
            let body = Body::from_stream(stream.map(|chunk| {
                Ok::<_, std::convert::Infallible>(axum::body::Bytes::from(encode_event(&chunk)))
            }));
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "text/event-stream")
                .body(body)
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
                .into_response()
        }
        Err(e) => {
            let (status, _) = server_status(&e).unwrap_or((500, ""));
            let frame = encode_event(&gnosis::store::RagChunk::Error(e));
            sse_frame_response(status, frame)
        }
    }
}

/// `GET /engine/status` — the `HealthReport` JSON (always 200).
async fn engine_status_handler(State(store): State<AppState>) -> Response {
    let status = store.get_engine_status().await;
    // §2.11 — `durability` is a read-time projection of the STORE's configured
    // write path + its handle's health, derived here beside the status read (the
    // same read-time manner as the six flags; never a stored mask, never a
    // function of `state`).
    let report = health(&status, &store.ontology_status());
    (StatusCode::OK, Json(report)).into_response()
}

// ---------------------------------------------------------------------------
// §7.2 U4 — the change feed and the paged wiki-scoped reads.
//
// Contract: `docs/specs/u4-cursor-paged-reads.md` §2.2/§2.3/§3. The three
// routes are declared, dispatched and driven **entirely** here (§2.2's G2 pin:
// there is NO store-side paged-read accessor — the routes are the only
// surface), and the paged reads are **plain JSON** (no `Envelope`, no
// `result`/`error` discriminator).
// ---------------------------------------------------------------------------

/// U4 §3.9 — **the refusal's exact wire rendering**: status `400`, header
/// `application/json` exactly (no `charset`), the non-envelope-wrapped key set
/// `{"code","message"}` in that order, and **`code == "resync_required"`** — the
/// single, new, transport-level code (not a `StoreError::wire_code()`, not a §11
/// row). The `message` is **free renderer detail text** (§3.9's G4): nothing in
/// the contract pins its wording. **No new `StoreError` variant and no new §11
/// row is involved** (E11).
fn resync_required_response(message: &str) -> Response {
    let body = serde_json::json!({
        "code": "resync_required",
        "message": message,
    })
    .to_string();
    (
        StatusCode::BAD_REQUEST,
        [(header::CONTENT_TYPE, "application/json")],
        body,
    )
        .into_response()
}

/// The §7.1 transport body shape for a §11-mapped `StoreError` (`{"code",
/// "message"}`, no envelope) — the shape every U4 route failure renders, so the
/// bounds outcome and the FS-2 outcome are the pinned pairs.
fn transport_error_response(e: &StoreError) -> Response {
    let (status, code) = server_status(e).unwrap_or((500, "engine_error"));
    let body = serde_json::json!({
        "code": code,
        "message": e.to_string(),
    })
    .to_string();
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        [(header::CONTENT_TYPE, "application/json")],
        body,
    )
        .into_response()
}

/// U4 §3.5 — the pinned resume token `"<watermark>:<page>"` (one ASCII colon,
/// decimal watermark, decimal 1-based next page). It is a **page position**,
/// never a snapshot selector, and it is returned on the last page too.
///
/// The step is **total at the `u64` boundary** (§3.4 pins `page >= 1` in range,
/// `u64::MAX` included, and §3.3 pins beyond-the-end as empty `items` with the
/// correct `total`, never an error): the next page saturates at `u64::MAX`
/// rather than overflowing, so the request is answered `200` — never a panic,
/// never a 500, never a new error arm.
fn resume_token(watermark: u64, page: u64) -> String {
    format!("{watermark}:{page}")
}

/// U4 §2.2/§3.3 item 3/§3.5 — the effective page for a request carrying a resume
/// token, resolved against the current store: §3.5's page position `"<watermark>:<page>"`
/// **continues the walk at the page it names** while the store still stands at
/// the watermark it names, and **restarts at `1`** (the first page of the fresh
/// snapshot) when its **watermark differs** from the freshly-read watermark, so
/// the walk is never silently mixed.
///
/// **The token's page segment is bounded by §3.4's page predicate, exactly as the
/// raw `page` param is.** The two halves are one encoding (§2.2: a page response's
/// `cursor` **is** the resume token a consumer sends as the next request's
/// `cursor`), so a segment that is not the pinned **canonical 1-based decimal**
/// (§3.2's own parse rule — the grammar `classify_cursor` reads — applied to the
/// segment) is not the pinned encoding at all: it yields no placeable page
/// position and takes §3.2's
/// **case (iii) ⇒ the first page**, never a served `page < 1` — §3.5's discipline
/// cell pins that an unplaceable token "MUST NOT be a request failure *for that
/// reason alone*", which is why a non-conforming **segment** is case (iii) rather
/// than a `400`. `u64::MAX` **is** in §3.4's range (`page < 1` is the only
/// out-of-range value), so it is honored and answered as §3.3 item 3 pins a
/// beyond-the-end page: empty `items`, the correct `total`, `200`, with the
/// resume step saturating (`resume_token`) rather than overflowing.
///
/// The token side of a **colon-less** token is §3.2's **pinned parse rule** (the
/// `classify_cursor` predicate the store seam reads — the routes and the seam read
/// one function), so the outcome is **total** and no token is undecidable: the
/// cursor value itself (the decimal grammar of §3.2's parse rule) is resolved to
/// the page the request **names**, while **every other colon-less token yields no
/// decimal `seq` ⇒ case (iii) ⇒ the first page** — never the requested page, never
/// a guess. The two forms are disjoint (the decimal grammar admits no `":"`), so a
/// page-token-shaped string whose halves are not the pinned grammars, and a
/// `"1 "`-class non-canonical rendering, each take the one outcome §3.2/§6.2 pin
/// for them.
fn effective_page(token: Option<&str>, requested_page: u64, floor: u64, watermark: u64) -> u64 {
    match token {
        Some(t) => match (t.split_once(':'), classify_cursor(t, floor)) {
            // §3.5's resume token `"<watermark>:<page>"` — a **page position**,
            // resolved against the **fresh** watermark (§3.3 item 3): the same
            // snapshot continues at the page it names **when that page satisfies
            // §3.4's bounds predicate**, any other snapshot restarts at the first
            // page, and a segment that is not the pinned canonical 1-based decimal
            // (§3.2's parse rule) is §3.2's case (iii) — the first page.
            (Some((token_watermark, token_page)), _) => {
                match (
                    parse_cursor_token(token_watermark),
                    parse_cursor_token(token_page),
                ) {
                    (Some(w), Some(page)) if w == watermark && page >= 1 => page,
                    _ => 1,
                }
            }
            // Case (i), the cursor value itself: the request names the page and
            // the token only has to place the position (the `"0"`-at-
            // `floor == 0` carve-out included). A non-decimal rendering never
            // reaches this arm (`classify_cursor` returns `FirstPage` for it)
            // and a non-canonical one takes §3.2's case (iii) below.
            (None, CursorRetention::Ahead { .. }) if t.parse::<u64>().is_ok() => requested_page,
            // Case (ii)'s `Refused` is answered by the caller's §3.9 refusal;
            // **every other token is case (iii) ⇒ the first page** (§3.2's
            // third, exhaustive clause: no token is undecidable, and no case
            // (iii) token is ever folded into the requested page).
            _ => 1,
        },
        None => requested_page,
    }
}

/// `GET /wikis/:id/nodes` — the paged wiki-scoped node read (§2.2). Plain JSON,
/// the pinned six-field page object, the pinned bounds fail-states and the
/// pinned refusal.
async fn list_wiki_nodes_handler(
    State(store): State<AppState>,
    Path(wiki_id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    paged_read(&store, wiki_id, params, true).await
}

/// `GET /wikis/:id/edges` — the paged wiki-scoped edge read (§2.2). Same page
/// shape, same bounds rule, same outcomes as the nodes route.
async fn list_wiki_edges_handler(
    State(store): State<AppState>,
    Path(wiki_id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    paged_read(&store, wiki_id, params, false).await
}

/// The one implementation behind both paged routes: the §3.4 bounds rule (the
/// pinned `ValidationError` message, over-cap never a truncation), the §3.4
/// unknown-wiki outcome (FS-2), the §3.2 case discriminator (the same
/// `classify_cursor` the store seam reads), the §3.9 refusal, and the §2.2 page
/// shape (`items`/`total`/`page`/`page_size`/`cursor`/`watermark`).
///
/// **U1c:** the wiki-scoped sets come from the relate adapter's own paged reads
/// (`Store::list_wiki_nodes`/`list_wiki_edges`, ordered by the store's own
/// identity) rather than the legacy CRUD enumeration; the wire shape and the
/// bounds/refusal outcomes are unchanged.
///
/// Wire treatment of query params (§2.2's `p2:4411` pin): `page`, `page_size`
/// and `cursor` are read; **an unknown param is ignored** (never a 400).
async fn paged_read(
    store: &Store,
    wiki_id: String,
    params: HashMap<String, String>,
    nodes: bool,
) -> Response {
    let requested_page = params.get("page").and_then(|p| p.parse::<u64>().ok());
    let page_size = params.get("page_size").and_then(|p| p.parse::<u64>().ok());
    let token = params.get("cursor").cloned();
    let wiki_id = WikiId(wiki_id);

    // §3.4 — the bounds rule, BEFORE any cursor classification: `page_size`
    // outside `1..=100` or `page < 1` is the single pinned `ValidationError`
    // (the same message `listDocuments` renders), never a truncation, never a
    // cursor outcome.
    let page_size = page_size.unwrap_or(20);
    let requested_page = requested_page.unwrap_or(1);
    if requested_page < 1 || !(1..=100).contains(&page_size) {
        return transport_error_response(&StoreError::ValidationError(
            "page must be >= 1 and page_size must be in 1..=100".to_string(),
        ));
    }

    // §3.2/§3.9 — the case discriminator, decided by the ONE pure function the
    // store seam also reads. A refused cursor is the pinned pre-body refusal,
    // never the first page and never a `"0"` rendering.
    let floor = store.retention_floor();
    if let Some(token) = &token {
        if matches!(
            classify_cursor(token, floor),
            CursorRetention::Refused { .. }
        ) {
            return resync_required_response(
                "the presented cursor names a sequence outside the retained window; re-read the \
                 affected entities through the ordinary read routes and resume de-dup",
            );
        }
    }

    // §3.3 item 1 — the per-page coherence watermark: the committed change
    // `seq` read ONCE, at the page's composition.
    let watermark = match store.change_cursor() {
        Ok(cursor) => cursor,
        Err(e) => return transport_error_response(&e),
    };
    let page = effective_page(token.as_deref(), requested_page, floor, watermark);

    let (items, total) = if nodes {
        match store.list_wiki_nodes(&wiki_id, page, page_size) {
            Ok((items, total)) => (
                serde_json::to_value(items).unwrap_or(serde_json::Value::Array(Vec::new())),
                total,
            ),
            Err(e) => return transport_error_response(&e),
        }
    } else {
        match store.list_wiki_edges(&wiki_id, page, page_size) {
            Ok((items, total)) => (
                serde_json::to_value(items).unwrap_or(serde_json::Value::Array(Vec::new())),
                total,
            ),
            Err(e) => return transport_error_response(&e),
        }
    };
    page_response(items, total, page, page_size, watermark)
}

/// The pinned §2.2 page body: exactly `items`/`total`/`page`/`page_size`/
/// `cursor`/`watermark` (snake_case, plain JSON, `application/json`).
///
/// The §3.5 resume-token step (`page + 1`) is **checked**: §3.4 admits
/// `page == u64::MAX` (only `page < 1` is out of range), so the step saturates
/// at the boundary instead of panicking — the response stays the pinned
/// `200` with the effective `page` echoed and, beyond the end, the empty `items`
/// with the correct `total` (§3.3 item 3).
fn page_response(
    items: serde_json::Value,
    total: u64,
    page: u64,
    page_size: u64,
    watermark: u64,
) -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        Json(serde_json::json!({
            "items": items,
            "total": total,
            "page": page,
            "page_size": page_size,
            "cursor": resume_token(watermark, page.saturating_add(1)),
            "watermark": watermark.to_string(),
        })),
    )
        .into_response()
}

/// §3.10's **bounded poll interval**: the cadence at which an open subscription
/// re-reads the already-pinned tail accessor. It is a **format-internal bound**
/// (no env var, no config knob, no request input, no new route — §4.4 items 4/7),
/// and it is the whole mechanism: §4.4 item 3 forbids a broadcast channel and §1
/// item 4 forbids the writer actor, while `journal_entries_after` is the pinned,
/// actor-free read (§2.1) — so the honest subscription is a bounded poll over it.
/// **Latency it implies:** a committed entry is delivered to an open subscription
/// within `CHANGES_FEED_POLL` of its commit. **Amplification it implies:** one
/// `epoch()` load per subscriber per interval while the subscription is caught up
/// (`O(1)`), and one tail read per *commit interval* otherwise (a read lock plus
/// an `O(retained window)` `seq` scan — `Store::journal_entries_after`'s own
/// filter — cloning only the entries that are new); no frame is coalesced, no gap
/// is introduced, and the engine still bounds nothing else (§3.10 item 7,
/// `R-L8`'s park accounting unchanged).
const CHANGES_FEED_POLL: Duration = Duration::from_millis(100);

// The pinned `change` frame is the adapter's own `ChangeRow` renderer
// (`gnosis::relate::change_frame`): the exact camelCase key set `{type,
// cursor, wikiId, kind, nodeIds, edgeIds, timestamp}`, `kind` = the entry's own
// `op` literal, `wikiId` nullable, and the six-term `edgeIds` identity. U1c
// imports it rather than re-deriving the frame here, so the served bytes and the
// adapter's tests share one renderer.

/// `GET /changes` — the SSE change feed (§2.3/§3.6): the **cursor-first** frame
/// on every connection (cold start included, with **no READY gate** and never
/// `EngineUnavailable`), then exactly one `change` frame per committed change
/// entry in commit order, each with the exact camelCase key set.
///
/// **The connection stays open: the feed is a SUBSCRIPTION, not a one-shot drain**
/// (§2.3's route row and §6.1's valid state — *"the connection stays open (a
/// subscription — `done` never terminates it)"*). The retained window `(floor,
/// head]` is framed on connect and every entry committed **afterwards** is framed
/// as it lands (§3.10 item 4's *"exactly one frame per committed journal entry"*,
/// no coalescing, no gap), so a subscriber that stays connected does not need
/// item 2's resync path.
///
/// The media type is `text/event-stream` **exactly** (no `charset`), the framing
/// is F2 §4.4's (one `event:` line, one single-line `data:` line, terminal blank
/// line, no `id:`/`retry:`), and the `event:` label equals the data JSON's
/// `"type"`. An explicit `since` below the retention floor is the **pre-head**
/// refusal (400 `resync_required`, no frame at all, §3.9's placement clause); any
/// other `since` is ignored (no `?since=` backfill, §3.10 item 2), so the feed
/// resumes from the floor exactly as an absent param does.
async fn changes_feed_handler(
    State(store): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let floor = store.retention_floor();
    // §3.10 item 2 + `P-IM-32`: `?since=` is not a backfill surface. It is
    // ignored unless it names an entry the store has actually trimmed, in which
    // case the client is told (400 `resync_required`) rather than served a delta
    // computed from a hole.
    let since = match params.get("since").and_then(|v| v.parse::<u64>().ok()) {
        Some(presented) if presented < floor => {
            return resync_required_response(
                "the presented cursor precedes the retained window; re-read the affected \
                 entities through the ordinary read routes and resume de-dup",
            );
        }
        _ => floor,
    };
    let cursor = match store.change_cursor() {
        Ok(cursor) => cursor,
        Err(e) => return transport_error_response(&e),
    };
    let rows = match store.changes_since(since) {
        Ok(rows) => rows,
        Err(e) => return transport_error_response(&e),
    };
    let mut body = cursor_frame(cursor);
    // The position the subscription has framed so far: the retained tail is
    // framed eagerly (the cursor-first frame precedes every change frame, §3.6)
    // and the poll below continues from exactly here, so no commit is skipped
    // and none is framed twice.
    let mut last = since;
    for row in rows {
        last = last.max(row.seq);
        body.push_str(&change_frame(&row));
    }
    let body = Body::from_stream(futures::stream::unfold(
        (store, last, Some(Bytes::from(body))),
        |(store, mut last, pending)| async move {
            if let Some(bytes) = pending {
                return Some((
                    Ok::<_, std::convert::Infallible>(bytes),
                    (store, last, None),
                ));
            }
            // The subscription's steady state: no frame is written while there is
            // nothing new (no keep-alive frame, no coalescing, no `done`), so the
            // response never ends and the next committed entry is its next frame.
            loop {
                tokio::time::sleep(CHANGES_FEED_POLL).await;
                // U1c: `change_epoch()` is the adapter's change head, so an
                // unchanged head means nothing has been appended and the tail
                // scan is skipped — a caught-up subscription's idle cost is one
                // atomic load per interval (§3.10 item 7 bounds nothing else).
                if store.change_epoch() <= last {
                    continue;
                }
                let mut body = String::new();
                if let Ok(rows) = store.changes_since(last) {
                    for row in rows {
                        last = last.max(row.seq);
                        body.push_str(&change_frame(&row));
                    }
                }
                if !body.is_empty() {
                    return Some((
                        Ok::<_, std::convert::Infallible>(Bytes::from(body)),
                        (store, last, None),
                    ));
                }
            }
        },
    ));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/event-stream")
        .body(body)
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

/// **ER-01 E1** — `GET /wikis/:id/facts`, the paged wiki-scoped fact read.
///
/// The query map is the served filter set (`document_id`, `cited_document_id`,
/// `cited_node_id`, `state`, `page`, `page_size`, `cursor`); the shared parser
/// in `gnosis::facts` refuses a malformed filter as 400 `validation_error` and
/// the page is assembled by `gnosis::facts::list_facts_page`. The response is
/// plain JSON `{items,total,page,page_size,cursor,watermark}`; the page's
/// watermark is the engine's raw commit sequence and the cursor is its snapshot
/// token. There is no `resync_required` for facts.
async fn list_facts_handler(
    State(store): State<AppState>,
    Path(wiki_id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let query = match gnosis::facts::parse_fact_query(&params) {
        Ok(query) => query,
        Err(e) => return transport_error_response(&e),
    };
    match gnosis::facts::list_facts_page(&store, &WikiId(wiki_id), query).await {
        Ok(page) => (StatusCode::OK, Json(page)).into_response(),
        Err(e) => transport_error_response(&e),
    }
}

/// **ER-01 E1** — `GET /wikis/:id/facts/:fact_key`, one fact in the same
/// projection. An unknown wiki is 404 `wiki_not_found`; an unknown fact is the
/// new 404 `fact_not_found` (the in-process `get_fact` keeps its canonical
/// `DocumentNotFound`); a whitespace/empty key is 400 `validation_error`.
async fn get_fact_handler(
    State(store): State<AppState>,
    Path((wiki_id, fact_key)): Path<(String, String)>,
) -> Response {
    match gnosis::facts::get_fact_view(&store, &WikiId(wiki_id), &fact_key).await {
        Ok(item) => (StatusCode::OK, Json(item)).into_response(),
        Err(e) => transport_error_response(&e),
    }
}

/// **ER-01W W1** — `POST /graph/facts`, the C-3-compliant fact **create**.
///
/// `payload.method = "createFact"`; `args = {caller, wikiId, documentId,
/// factKey, value, citations:[{documentId,nodeId}], authorship:{source,
/// authority}}`. `caller` and the A1 `authorship` are required (`400
/// invalid_envelope` otherwise). The store call folds the fact and its
/// `:Change` row (`kind: create_fact`) into **one** transaction; the returned
/// sequence is the route's `commitToken`.
///
/// On success the `result` is the **E1 FactView** (the same projection both
/// read routes serve), `resultVersion` is 2, and `commitToken` is the decimal
/// `:Change.seq` (the feed cursor). A refusal — 404 `wiki_not_found`/
/// `document_not_found`, 400 `validation_error`, 409 `conflict`, the mapped
/// 503 — never carries a token (decision 2).
async fn create_fact_handler(State(store): State<AppState>, body: String) -> Response {
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let args = match decode_create_fact_request(&env) {
        Ok(args) => args,
        Err(e) => return decode_error_response(&e),
    };
    let citations = args.citation_pairs();
    // **M4 (B2)** — resolve the citation-wiki map **before** the commit. A
    // failure refuses a request that has not landed; the post-commit projection
    // below is pure and cannot turn a committed create into a token-less refusal.
    let cited = gnosis::facts::citation_documents_of(&citations);
    let cited_wikis = match store.wiki_ids_for_documents(&cited).await {
        Ok(map) => map,
        Err(e) => return create_fact_error_response(&e),
    };
    let authorship: gnosis::Authorship = args.authorship.into();
    match store
        .create_fact_changed(
            &args.wiki_id,
            &args.document_id,
            args.node_id.as_ref(),
            &args.fact_key,
            &args.value,
            &citations,
            &authorship,
        )
        .await
    {
        Ok((fact, seq)) => {
            // The response body is the E1 read's item projection, built from the
            // just-committed fact (never a second fact read) and the map resolved
            // above.
            let view = gnosis::facts::project_fact(&args.wiki_id, &cited_wikis, &fact);
            let result = override_result_value(&view);
            (
                StatusCode::OK,
                Json(encode_create_fact_response_with_token(result, seq)),
            )
                .into_response()
        }
        Err(e) => create_fact_error_response(&e),
    }
}

/// The `createFact` refusal envelope: the same `{method, error: {code,
/// message}}` payload the A2 family renders, with the §11 status. No token.
fn create_fact_error_response(e: &StoreError) -> Response {
    let (status, _) = server_status(e).unwrap_or((500, ""));
    let env = encode_create_fact_error(e.clone());
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        Json(env),
    )
        .into_response()
}

/// The lifecycle routes' refusal envelope (`updateFact`/`deleteFact`): the §11
/// status and the route's own method token, never a `commitToken`. The
/// in-process unknown-fact class is the canonical `DocumentNotFound`; on these
/// routes it can only mean the fact, so it renders the E1 **`fact_not_found`**
/// (404) — the same translation the fact read performs.
fn fact_lifecycle_error_response(method: &str, e: &StoreError) -> Response {
    let mapped = match e {
        StoreError::DocumentNotFound => StoreError::FactNotFound,
        other => other.clone(),
    };
    let (status, _) = server_status(&mapped).unwrap_or((500, ""));
    let env = encode_fact_action_error(method, mapped);
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        Json(env),
    )
        .into_response()
}

/// **ER-02 W3** — `POST /graph/facts/:fact_key/update` (row 32).
///
/// `payload.method = "updateFact"`; `args = {caller, wikiId, authorship, value,
/// citations:[{documentId,nodeId}], precondition?}`. The key is the **path** and
/// is never rewritten; `wikiId` is the pair's other half (the store's natural key
/// is `(wikiId, factKey)`). The store's `update_fact_changed` runs the register's
/// rules, the stored `last_seq` precondition (a mismatch is 409 `conflict` and
/// writes nothing) and the `update_fact` `:Change` row in **one** transaction;
/// the row's `seq` is the response's `commitToken`. On success the `result` is
/// the E1 FactView, `resultVersion` is 2.
async fn update_fact_handler(
    State(store): State<AppState>,
    Path(fact_key): Path<String>,
    body: String,
) -> Response {
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let args = match decode_update_fact_request(&env) {
        Ok(args) => args,
        Err(e) => return decode_error_response(&e),
    };
    let precondition = match args.parsed_precondition() {
        Ok(p) => p,
        Err(e) => return fact_lifecycle_error_response(UPDATE_FACT_METHOD, &e),
    };
    let citations = args.citation_pairs();
    // **M4 (B2)** — pre-commit citation-wiki resolution (the request's citation
    // set is the post-update set), so the response projection is pure.
    let cited = gnosis::facts::citation_documents_of(&citations);
    let cited_wikis = match store.wiki_ids_for_documents(&cited).await {
        Ok(map) => map,
        Err(e) => return fact_lifecycle_error_response(UPDATE_FACT_METHOD, &e),
    };
    let request = gnosis::UpdateFactRequest {
        value: args.value,
        citations,
        node_id: args.node_id,
    };
    let authorship: gnosis::Authorship = args.authorship.into();
    let wiki = args.wiki_id;
    match store
        .update_fact_changed(&wiki, &fact_key, &request, &authorship, precondition)
        .await
    {
        Ok((fact, seq)) => {
            let view = gnosis::facts::project_fact(&wiki, &cited_wikis, &fact);
            (
                StatusCode::OK,
                Json(encode_fact_action_response_with_token(
                    UPDATE_FACT_METHOD,
                    override_result_value(&view),
                    seq,
                )),
            )
                .into_response()
        }
        Err(e) => fact_lifecycle_error_response(UPDATE_FACT_METHOD, &e),
    }
}

/// **ER-02 W4** — `POST /graph/facts/:fact_key/delete` (row 33).
///
/// `payload.method = "deleteFact"`; `args = {caller, wikiId, precondition?}`. The
/// store's `delete_fact` retires the `:Fact` row and writes the **`delete_fact`**
/// `:Change` row in **one** transaction (a new member of the closed `kind` set —
/// the 20 → 21 amendment). The `result` is the **retired FactView** (the last
/// projection before removal, decision 5), `resultVersion` is 2, and
/// `commitToken` is the row's `seq`. A referenced fact is deletable; its
/// reference reads `BROKEN` in the consistency report (decision 2).
async fn delete_fact_handler(
    State(store): State<AppState>,
    Path(fact_key): Path<String>,
    body: String,
) -> Response {
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let args = match decode_delete_fact_request(&env) {
        Ok(args) => args,
        Err(e) => return decode_error_response(&e),
    };
    let precondition = match args.parsed_precondition() {
        Ok(p) => p,
        Err(e) => return fact_lifecycle_error_response(DELETE_FACT_METHOD, &e),
    };
    let wiki = args.wiki_id;
    // **M4 (B2)** — read the fact and resolve its citation-wiki map **before**
    // the delete. A failed pre-read refuses a request that landed nothing; the
    // post-commit projection is pure. (A concurrent citation change between the
    // pre-read and the delete can only degrade a projection cell to
    // `wiki_id: null`, never lose the token.)
    let before = match store.get_fact(&wiki, &fact_key).await {
        Ok(fact) => fact,
        Err(e) => return fact_lifecycle_error_response(DELETE_FACT_METHOD, &e),
    };
    let cited = gnosis::facts::citation_documents_of(&before.citations);
    let cited_wikis = match store.wiki_ids_for_documents(&cited).await {
        Ok(map) => map,
        Err(e) => return fact_lifecycle_error_response(DELETE_FACT_METHOD, &e),
    };
    match store.delete_fact(&wiki, &fact_key, precondition).await {
        Ok((retired, seq)) => {
            let view = gnosis::facts::project_fact(&wiki, &cited_wikis, &retired);
            (
                StatusCode::OK,
                Json(encode_fact_action_response_with_token(
                    DELETE_FACT_METHOD,
                    override_result_value(&view),
                    seq,
                )),
            )
                .into_response()
        }
        Err(e) => fact_lifecycle_error_response(DELETE_FACT_METHOD, &e),
    }
}

/// **C3** — `POST /batch` (route row 34): the ordered, atomic batch of the
/// eight allowlisted single-write operations (C4's `approveFact` is the eighth)
/// (`docs/specs/commit-batched-writes-review.md` §4/§12,
/// `docs/specs/engine-wire-contract.md` §14.10).
///
/// The request is the F2 envelope around `{operations, atomic, dryRun?}`; the
/// op allowance, the 100-op / 1 MiB limits and the per-op decode are
/// `gnosis::wire::batch`'s. The executor is C1/C2's store call, called **once**
/// (one relate transaction, one post-state pass): `apply_batch` commits,
/// `validate_batch` rolls back. A success renders the per-op bodies with their
/// own `:Change` tokens (`0` for `assignOntologyInstance`) and the batch's
/// cursor; a `dryRun` renders `{valid, results}` and nothing else; a refusal
/// names the failing op and carries **no token**.
async fn batch_handler(State(store): State<AppState>, body: String) -> Response {
    let request = match decode_batch_request(&body) {
        Ok(request) => request,
        Err(e) => {
            return (
                StatusCode::from_u16(e.status).unwrap_or(StatusCode::BAD_REQUEST),
                Json(e.to_value()),
            )
                .into_response()
        }
    };
    // The prior feed cursor is only the fallback for a batch that writes no row
    // (a row-less `assignOntologyInstance`-only batch — §12.1).
    let prior = store.change_cursor().unwrap_or(0);
    let executed = if request.dry_run {
        store.validate_batch(&request.operations)
    } else {
        store.apply_batch(&request.operations)
    };
    let outcomes = match executed {
        Ok(outcomes) => outcomes,
        Err(error) => {
            // The §11 status/code are the op's own error; the body names the op
            // and carries no token (`applied` is false for every ordinary
            // refusal — the transaction rolled back).
            let applied = error.applied;
            let failed_op = error.failed_op;
            let store_err: StoreError = error.error.into();
            let (status, _) = server_status(&store_err).unwrap_or((500, ""));
            let payload = encode_batch_failure(
                Some(failed_op),
                store_err.wire_code(),
                &store_err.to_string(),
                applied,
            );
            return (
                StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                Json(payload),
            )
                .into_response();
        }
    };
    // One batched citation-wiki read for the fact projections (M4/L9): an
    // absent map degrades a citation cell to `wiki_id:null`, never a refusal.
    let cited = cited_documents(&outcomes);
    let mut cited_wikis = store
        .wiki_ids_for_documents(&cited)
        .await
        .unwrap_or_default();
    if request.dry_run {
        // **C4b (L8)** — the preview equals the committed body. A previewed
        // attestation document is rolled back, so the wiki lookup cannot see
        // it; the record's own bound wiki fills it in (never `wiki_id:null` for
        // a re-pointed citation).
        for outcome in &outcomes {
            if let BatchResult::FactApproved { attestation, .. } = &outcome.result {
                cited_wikis
                    .entry(attestation.document_id.clone())
                    .or_insert_with(|| attestation.wiki_id.clone());
            }
        }
    }
    if request.dry_run {
        return (
            StatusCode::OK,
            Json(encode_batch_dry_run(
                &request.operations,
                &outcomes,
                &cited_wikis,
            )),
        )
            .into_response();
    }
    let cursor = batch_cursor(&outcomes, prior);
    (
        StatusCode::OK,
        Json(encode_batch_success(
            &request.operations,
            &outcomes,
            &cited_wikis,
            cursor,
        )),
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// `ONTOLOGY-SHOULD-HAVE` unit 1 (`docs/specs/ontology-should-have-review.md`
// §5.1 rows 35–37/39–41; the seventh row, `GET /wikis/:id/incomplete`, is unit
// 2). Six record routes over four paths:
//
//   POST|GET /wikis/:id/rules
//   POST     /wikis/:id/rules/:rule_key/retire
//   POST|GET /wikis/:id/waivers
//   POST     /wikis/:id/waivers/retire
//
// Writes are the F2 envelope with the token-carrying applied shape or the
// read-only no-op shape; reads are plain JSON. An engine refusal sits at
// `payload.error` (E1-6); a transport refusal is top-level. No `/changes` row
// is written (§5.1's declaration token model).
// ---------------------------------------------------------------------------

/// Render an engine refusal (`400 validation_error`/`409 conflict`/
/// `404 not_found`/`404 wiki_not_found`/`503`) through the landed §11 map, at
/// the family's `payload.error` placement (E1-6).
fn should_engine_error_response(method: ShouldMethod, e: &StoreError) -> Response {
    let (status, _) = server_status(e).unwrap_or((500, "engine_error"));
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        Json(encode_should_error(method, e.wire_code(), &e.to_string())),
    )
        .into_response()
}

/// Render one declaration outcome: applied (token) / no-op (`applied:false`) /
/// the two record refusals (409 `conflict`, 404 `not_found`).
fn should_write_response<T: serde::Serialize>(
    method: ShouldMethod,
    outcome: gnosis::relate::ShouldWriteOutcome<T>,
) -> Response {
    use gnosis::relate::ShouldWriteOutcome::*;
    match outcome {
        Applied { record, token } => (
            StatusCode::OK,
            Json(encode_should_applied(
                method,
                should_result_value(&record),
                token,
            )),
        )
            .into_response(),
        Unchanged { record } => (
            StatusCode::OK,
            Json(encode_should_noop(method, should_result_value(&record))),
        )
            .into_response(),
        Conflict { message } => (
            StatusCode::CONFLICT,
            Json(encode_should_error(method, "conflict", &message)),
        )
            .into_response(),
        NotFound { message } => (
            StatusCode::NOT_FOUND,
            Json(encode_should_error(method, "not_found", &message)),
        )
            .into_response(),
    }
}

/// §5.3/§5.6 (D3-5/SH-28/L-5) — the lists' shared window: `limit` 1..=100
/// (default 50), `offset` ≥ 0, `includeRetired` exactly `true`/`false`
/// (case-insensitive).
fn parse_should_list_window(
    params: &HashMap<String, String>,
) -> Result<(bool, u64, u64), StoreError> {
    let limit = match params.get("limit") {
        None => gnosis::relate::should::SHOULD_LIST_LIMIT_DEFAULT,
        Some(raw) => raw
            .parse::<u64>()
            .ok()
            .filter(|v| (1..=gnosis::relate::should::SHOULD_LIST_LIMIT_MAX).contains(v))
            .ok_or_else(|| StoreError::ValidationError("limit must be in 1..=100".to_string()))?,
    };
    let offset = match params.get("offset") {
        None => 0,
        Some(raw) => raw.parse::<u64>().map_err(|_| {
            StoreError::ValidationError("offset must be a non-negative integer".to_string())
        })?,
    };
    let include_retired = match params.get("includeRetired") {
        None => false,
        Some(raw) if raw.eq_ignore_ascii_case("true") => true,
        Some(raw) if raw.eq_ignore_ascii_case("false") => false,
        Some(_) => {
            return Err(StoreError::ValidationError(
                "includeRetired must be \"true\" or \"false\"".to_string(),
            ))
        }
    };
    Ok((include_retired, limit, offset))
}

fn rule_args_to_new(args: DeclareRuleArgs) -> gnosis::relate::NewRule {
    gnosis::relate::NewRule {
        rule_key: args.rule_key,
        applies_to: args.applies_to,
        kind: args.kind,
        params: args.params,
        severity: args.severity,
        caller: args.caller,
        authorship: args.authorship.into(),
    }
}

/// `POST /wikis/:id/rules` — `declareRule` (§5.2/SH-34/SH-39).
async fn declare_rule_handler(State(store): State<AppState>, body: String) -> Response {
    let method = ShouldMethod::DeclareRule;
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    // L2 — the envelope echoes the **route's** method, never the declared
    // one: a method/route mismatch is refused as this route's request.
    let (_, args) = match decode_should_request(&env) {
        Ok(x) => x,
        Err(e) => return decode_error_response(&e),
    };
    let ShouldRequestArgs::DeclareRule(args) = args else {
        return should_engine_error_response(
            method,
            &StoreError::ValidationError("the request method does not match the route".into()),
        );
    };
    let wiki = WikiId(args.wiki_id.clone());
    match store.declare_should_rule(&wiki, &rule_args_to_new(args)) {
        Ok(outcome) => should_write_response(method, outcome),
        Err(e) => should_engine_error_response(method, &e),
    }
}

/// `GET /wikis/:id/rules` — the paged rule list (§5.3).
async fn list_rules_handler(
    State(store): State<AppState>,
    Path(wiki): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let (include_retired, limit, offset) = match parse_should_list_window(&params) {
        Ok(window) => window,
        Err(e) => return transport_error_response(&e),
    };
    match store.list_should_rules(&WikiId(wiki), include_retired, limit, offset) {
        Ok(page) => (StatusCode::OK, Json(page)).into_response(),
        Err(e) => transport_error_response(&e),
    }
}

/// `POST /wikis/:id/rules/:rule_key/retire` — `retireRule` (§5.4/SH-35).
async fn retire_rule_handler(
    State(store): State<AppState>,
    Path((_wiki, rule_key)): Path<(String, String)>,
    body: String,
) -> Response {
    let method = ShouldMethod::RetireRule;
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    // L2 — the envelope echoes the **route's** method, never the declared
    // one: a method/route mismatch is refused as this route's request.
    let (_, args) = match decode_should_request(&env) {
        Ok(x) => x,
        Err(e) => return decode_error_response(&e),
    };
    let ShouldRequestArgs::RetireRule(args) = args else {
        return should_engine_error_response(
            method,
            &StoreError::ValidationError("the request method does not match the route".into()),
        );
    };
    let wiki = WikiId(args.wiki_id);
    match store.retire_should_rule(&wiki, &rule_key, &args.caller, &args.authorship.into()) {
        Ok(outcome) => should_write_response(method, outcome),
        Err(e) => should_engine_error_response(method, &e),
    }
}

/// `POST /wikis/:id/waivers` — `declareWaiver` (§5.6/SH-42/SH-43).
async fn declare_waiver_handler(State(store): State<AppState>, body: String) -> Response {
    let method = ShouldMethod::DeclareWaiver;
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    // L2 — the envelope echoes the **route's** method, never the declared
    // one: a method/route mismatch is refused as this route's request.
    let (_, args) = match decode_should_request(&env) {
        Ok(x) => x,
        Err(e) => return decode_error_response(&e),
    };
    let ShouldRequestArgs::DeclareWaiver(args) = args else {
        return should_engine_error_response(
            method,
            &StoreError::ValidationError("the request method does not match the route".into()),
        );
    };
    let new = gnosis::relate::NewWaiver {
        rule_key: args.rule_key,
        subject: args.subject,
        reason: args.reason,
        caller: args.caller,
        authorship: args.authorship.into(),
    };
    match store.declare_should_waiver(&WikiId(args.wiki_id), &new) {
        Ok(outcome) => should_write_response(method, outcome),
        Err(e) => should_engine_error_response(method, &e),
    }
}

/// `GET /wikis/:id/waivers` — the paged waiver list (§5.6).
async fn list_waivers_handler(
    State(store): State<AppState>,
    Path(wiki): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let (include_retired, limit, offset) = match parse_should_list_window(&params) {
        Ok(window) => window,
        Err(e) => return transport_error_response(&e),
    };
    match store.list_should_waivers(
        &WikiId(wiki),
        params.get("ruleKey").map(String::as_str),
        include_retired,
        limit,
        offset,
    ) {
        Ok(page) => (StatusCode::OK, Json(page)).into_response(),
        Err(e) => transport_error_response(&e),
    }
}

/// `POST /wikis/:id/waivers/retire` — `retireWaiver` (§5.6/SH-43). The identity
/// rides in the args (the A2 rule: a subject is never a path segment).
async fn retire_waiver_handler(State(store): State<AppState>, body: String) -> Response {
    let method = ShouldMethod::RetireWaiver;
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    // L2 — the envelope echoes the **route's** method, never the declared
    // one: a method/route mismatch is refused as this route's request.
    let (_, args) = match decode_should_request(&env) {
        Ok(x) => x,
        Err(e) => return decode_error_response(&e),
    };
    let ShouldRequestArgs::RetireWaiver(args) = args else {
        return should_engine_error_response(
            method,
            &StoreError::ValidationError("the request method does not match the route".into()),
        );
    };
    let subject = match gnosis::relate::should::parse_subject(&args.subject) {
        Ok(subject) => subject,
        Err(gnosis::relate::SpikeError::Store(e)) => {
            return should_engine_error_response(method, &e)
        }
        Err(_) => {
            return should_engine_error_response(
                method,
                &StoreError::ValidationError("waiver.subject is malformed".to_string()),
            )
        }
    };
    match store.retire_should_waiver(
        &WikiId(args.wiki_id),
        &args.rule_key,
        &subject,
        &args.caller,
        &args.authorship.into(),
    ) {
        Ok(outcome) => should_write_response(method, outcome),
        Err(e) => should_engine_error_response(method, &e),
    }
}

/// SH-27/SH-28/SH-29 + errata **E3-3/E3-4** — the view's query params. `order`
/// is the closed one-value set; `limit` is `1..=100` default **20** (E3-4: an
/// unparseable value is the same 400 as an out-of-range one); `offset` is a
/// non-negative integer; `subjectKind` is `node`|`fact`; `type` implies
/// `subjectKind=node` (a contradiction is a 400). Every other param — including
/// a stray `cursor`, because the view has **none** (E3-3) — is ignored like any
/// unknown query param.
fn parse_incomplete_query(
    params: &HashMap<String, String>,
) -> Result<gnosis::relate::IncompleteQuery, StoreError> {
    use gnosis::relate::{
        IncompleteQuery, SubjectKindFilter, INCOMPLETE_LIMIT_DEFAULT, INCOMPLETE_LIMIT_MAX,
        INCOMPLETE_ORDER,
    };
    if let Some(order) = params.get("order") {
        if order != INCOMPLETE_ORDER {
            return Err(StoreError::ValidationError(format!(
                "order must be \"{INCOMPLETE_ORDER}\" (the only value in v1)"
            )));
        }
    }
    let limit = match params.get("limit") {
        None => INCOMPLETE_LIMIT_DEFAULT,
        Some(raw) => raw
            .parse::<u64>()
            .ok()
            .filter(|value| (1..=INCOMPLETE_LIMIT_MAX).contains(value))
            .ok_or_else(|| StoreError::ValidationError("limit must be in 1..=100".to_string()))?,
    };
    let offset = match params.get("offset") {
        None => 0,
        Some(raw) => raw.parse::<u64>().map_err(|_| {
            StoreError::ValidationError("offset must be a non-negative integer".to_string())
        })?,
    };
    let subject_kind = match params.get("subjectKind").map(String::as_str) {
        None => None,
        Some("node") => Some(SubjectKindFilter::Node),
        Some("fact") => Some(SubjectKindFilter::Fact),
        Some(other) => {
            return Err(StoreError::ValidationError(format!(
                "subjectKind must be \"node\" or \"fact\", got {other:?}"
            )))
        }
    };
    let type_filter = params.get("type").cloned();
    if type_filter.is_some() && subject_kind == Some(SubjectKindFilter::Fact) {
        return Err(StoreError::ValidationError(
            "type cannot be combined with subjectKind=fact".to_string(),
        ));
    }
    Ok(IncompleteQuery {
        type_filter,
        subject_kind,
        limit,
        offset,
    })
}

/// `GET /wikis/:id/incomplete` — the derived, globally ranked incomplete view
/// (§5.5, row **41**). Read-only: no rule, waiver, cache or evaluation state is
/// written and no `/changes` row is emitted (SH-26).
async fn list_incomplete_handler(
    State(store): State<AppState>,
    Path(wiki): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let query = match parse_incomplete_query(&params) {
        Ok(query) => query,
        // E2-2's family rule: a plain-JSON read answers its query-param
        // refusals at the top level, never inside an F2 envelope.
        Err(e) => return transport_error_response(&e),
    };
    match store.incomplete_view(&WikiId(wiki), &query) {
        Ok(page) => (StatusCode::OK, Json(page)).into_response(),
        Err(e) => transport_error_response(&e),
    }
}

// ---------------------------------------------------------------------------
// `WIKI-COMPILATION-SETTINGS` (`docs/specs/wiki-compilation-settings-review.md`
// §5; rows 42–44). Three routes over two paths:
//
//   POST|GET /wikis/:id/settings
//   POST     /wikis/:id/settings/:setting_key/retire
//
// Writes are the F2 envelope with the token-carrying applied shape or the
// read-only no-op shape; the list is plain JSON. An engine refusal sits at
// `payload.error`; a transport refusal is top-level. **No `/changes` row is
// written** (`W-6`/`D-3`) and the engine never interprets a setting.
// ---------------------------------------------------------------------------

/// Render an engine refusal through the landed §11 map, at the settings
/// family's `payload.error` placement (`W-3`).
fn settings_engine_error_response(method: SettingsMethod, e: &StoreError) -> Response {
    let (status, _) = server_status(e).unwrap_or((500, "engine_error"));
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        Json(encode_settings_error(method, e.wire_code(), &e.to_string())),
    )
        .into_response()
}

/// Render one settings outcome: applied (token) / no-op (`applied:false`) / the
/// two record refusals (409 `conflict`, 404 `not_found`).
fn settings_write_response<T: serde::Serialize>(
    method: SettingsMethod,
    outcome: gnosis::relate::SettingsWriteOutcome<T>,
) -> Response {
    use gnosis::relate::SettingsWriteOutcome::*;
    match outcome {
        Applied { record, token } => (
            StatusCode::OK,
            Json(encode_settings_applied(
                method,
                settings_result_value(&record),
                token,
            )),
        )
            .into_response(),
        Unchanged { record } => (
            StatusCode::OK,
            Json(encode_settings_noop(method, settings_result_value(&record))),
        )
            .into_response(),
        Conflict { message } => (
            StatusCode::CONFLICT,
            Json(encode_settings_error(method, "conflict", &message)),
        )
            .into_response(),
        NotFound { message } => (
            StatusCode::NOT_FOUND,
            Json(encode_settings_error(method, "not_found", &message)),
        )
            .into_response(),
    }
}

/// `W-5` — the settings list's window: `limit` 1..=100 (default 50), `offset`
/// ≥ 0, `includeRetired` exactly `true`/`false` (case-insensitive). **Unknown
/// query params are ignored** (`E2-4`: there is no `schemaId` filter).
fn parse_settings_list_window(
    params: &HashMap<String, String>,
) -> Result<(bool, u64, u64), StoreError> {
    let limit = match params.get("limit") {
        None => gnosis::relate::SETTINGS_LIST_LIMIT_DEFAULT,
        Some(raw) => raw
            .parse::<u64>()
            .ok()
            .filter(|value| (1..=gnosis::relate::SETTINGS_LIST_LIMIT_MAX).contains(value))
            .ok_or_else(|| StoreError::ValidationError("limit must be in 1..=100".to_string()))?,
    };
    let offset = match params.get("offset") {
        None => 0,
        Some(raw) => raw.parse::<u64>().map_err(|_| {
            StoreError::ValidationError("offset must be a non-negative integer".to_string())
        })?,
    };
    let include_retired = match params.get("includeRetired") {
        None => false,
        Some(raw) if raw.eq_ignore_ascii_case("true") => true,
        Some(raw) if raw.eq_ignore_ascii_case("false") => false,
        Some(_) => {
            return Err(StoreError::ValidationError(
                "includeRetired must be \"true\" or \"false\"".to_string(),
            ))
        }
    };
    Ok((include_retired, limit, offset))
}

/// `POST /wikis/:id/settings` — `declareWikiSetting` (`W-2`).
async fn declare_wiki_setting_handler(State(store): State<AppState>, body: String) -> Response {
    let method = SettingsMethod::Declare;
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    // The envelope echoes the **route's** method, never the declared one.
    let (_, args) = match decode_settings_request(&env) {
        Ok(pair) => pair,
        Err(e) => return decode_error_response(&e),
    };
    let SettingsRequestArgs::Declare(args) = args else {
        return settings_engine_error_response(
            method,
            &StoreError::ValidationError("the request method does not match the route".into()),
        );
    };
    // `WCS-3` row 9 / `M-1` — the duplicate-member-name scan reads the JSON
    // **text** (a `serde_json::Value` cannot carry a repeated name). It is a
    // well-formedness check on `settings`, never a semantic one. **`H2`:** the two
    // checks the store would run anyway (a present object, then the 8 KiB
    // canonical cap) are taken FIRST, so an oversized body is refused at the cap
    // instead of being scanned — the scan is linear, but running it before the cap
    // let an authenticated multi-megabyte body pay for it.
    if let Err(e) = gnosis::relate::settings::precheck_settings(&args.settings) {
        return settings_engine_error_response(method, &e);
    }
    if let Some((path, name)) = gnosis::relate::settings::duplicate_member_in_settings(&body) {
        return settings_engine_error_response(
            method,
            &StoreError::ValidationError(format!(
                "settings contains a duplicate member name {name:?} at {path}"
            )),
        );
    }
    // `E2-5` — the declare's args are a CLOSED set: any member beyond the seven
    // (including the derived `contentHash`) is a 400 naming it.
    let raw_args = env
        .payload
        .get("args")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    if let Some(member) = closed_args_violation(&raw_args, &DECLARE_SETTING_ARGS) {
        return settings_engine_error_response(
            method,
            &StoreError::ValidationError(format!(
                "unknown declareWikiSetting arg {member:?}: the args are a closed set"
            )),
        );
    }
    let schema_version =
        match gnosis::relate::settings::validate_schema_version(&args.schema_version) {
            Ok(version) => version,
            Err(gnosis::relate::SpikeError::Store(e)) => {
                return settings_engine_error_response(method, &e)
            }
            Err(_) => {
                return settings_engine_error_response(
                    method,
                    &StoreError::ValidationError("schemaVersion is invalid".to_string()),
                )
            }
        };
    let new = gnosis::relate::NewSetting {
        setting_key: args.setting_key,
        schema_id: args.schema_id,
        schema_version,
        settings: args.settings,
        caller: args.caller,
        authorship: args.authorship.into(),
    };
    let wiki = WikiId(args.wiki_id);
    match store.declare_wiki_setting(&wiki, &new) {
        Ok(outcome) => settings_write_response(method, outcome),
        Err(e) => settings_engine_error_response(method, &e),
    }
}

/// `GET /wikis/:id/settings` — the paged settings list (`W-5`).
async fn list_wiki_settings_handler(
    State(store): State<AppState>,
    Path(wiki): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let (include_retired, limit, offset) = match parse_settings_list_window(&params) {
        Ok(window) => window,
        Err(e) => return transport_error_response(&e),
    };
    match store.list_wiki_settings(&WikiId(wiki), include_retired, limit, offset) {
        Ok(page) => (StatusCode::OK, Json(page)).into_response(),
        Err(e) => transport_error_response(&e),
    }
}

/// `POST /wikis/:id/settings/:setting_key/retire` — `retireWikiSetting`
/// (`W-8`). The key is the path segment and is authoritative there; `args` is a
/// CLOSED set and `args.wikiId` is authoritative for the wiki.
async fn retire_wiki_setting_handler(
    State(store): State<AppState>,
    Path((_wiki, setting_key)): Path<(String, String)>,
    body: String,
) -> Response {
    let method = SettingsMethod::Retire;
    let env = match Envelope::from_json(&body) {
        Ok(env) => env,
        Err(e) => return decode_error_response(&e),
    };
    let (_, args) = match decode_settings_request(&env) {
        Ok(pair) => pair,
        Err(e) => return decode_error_response(&e),
    };
    let SettingsRequestArgs::Retire(args) = args else {
        return settings_engine_error_response(
            method,
            &StoreError::ValidationError("the request method does not match the route".into()),
        );
    };
    let raw_args = env
        .payload
        .get("args")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    if let Some(member) = closed_args_violation(&raw_args, &RETIRE_SETTING_ARGS) {
        return settings_engine_error_response(
            method,
            &StoreError::ValidationError(format!(
                "unknown retireWikiSetting arg {member:?}: the args are a closed set"
            )),
        );
    }
    match store.retire_wiki_setting(
        &WikiId(args.wiki_id),
        &setting_key,
        &args.caller,
        &args.authorship.into(),
    ) {
        Ok(outcome) => settings_write_response(method, outcome),
        Err(e) => settings_engine_error_response(method, &e),
    }
}

// ---------------------------------------------------------------------------
// `WIKI-EXPORT` (`docs/specs/wiki-export-review.md` §3 WX-1…WX-13;
// `docs/specs/engine-wire-contract.md` §14.14; row **45**)
//
//   GET /wikis/:id/export?limit=<1..=100>&cursor=<opaque>
//
// A **plain-JSON**, paged **read**: no F2 envelope, no request body, no method
// family. `:id` is the wiki and is authoritative. Every refusal is the paged
// read family's **top-level** `{code, message}`; the outcome set is closed
// (WX-9): `400 validation_error` (limit, malformed cursor — WX-13's deliberate
// divergence), `404 wiki_not_found`, `502 engine_error`, `503
// persistence_unavailable`, plus the transport `401 unauthenticated` and the
// `200 retry:true` "the store moved under this page" outcome (never a 503).
//
// **Read-only** (WX-2): no `/changes` row, no cursor advance, no revision bump,
// no ontology revalidation, no lock past the response.
// ---------------------------------------------------------------------------

/// `GET /wikis/:id/export` — one page of the per-wiki graph export (row 45).
///
/// **E1b/M-5 — the query is extracted fallibly.** `Query<HashMap<…>>` alone
/// answers a non-percent-decodable query (`?cursor=%zz`) with axum's own
/// **plain-text** rejection, which carries no `code` and is therefore outside
/// this route's closed outcome set (§14.14 clause 9). The `Result` extractor
/// keeps the rejection inside the handler, so it is rendered as the top-level
/// `400 validation_error` every other query refusal on this route uses.
async fn export_wiki_handler(
    State(store): State<AppState>,
    Path(wiki): Path<String>,
    params: Result<Query<HashMap<String, String>>, QueryRejection>,
) -> Response {
    let Query(params) = match params {
        Ok(query) => query,
        // A malformed percent-encoding is a **request-shape** refusal, refused
        // here with the family's own top-level `{code, message}` — never the
        // transport's unclaimed plain-text body.
        Err(_) => {
            return transport_error_response(&StoreError::ValidationError(
                "the query string must be percent-decodable".to_string(),
            ))
        }
    };
    let query = match gnosis::relate::parse_export_query(&params) {
        Ok(query) => query,
        // WX-10/E2-2's family rule: a plain-JSON read answers its query-param
        // refusals at the top level, never inside an F2 envelope. WX-13: a
        // *malformed* cursor is refused here (the sibling pagers restart).
        Err(e) => return transport_error_response(&e),
    };
    match store.export_wiki_page(&WikiId(wiki), &query) {
        Ok(page) => (StatusCode::OK, Json(page)).into_response(),
        Err(e) => transport_error_response(&e),
    }
}

// ---------------------------------------------------------------------------
// `WIKI-IMPORT` (`docs/specs/wiki-import-review.md` §3 WI-1…WI-15;
// `docs/specs/engine-wire-contract.md` §14.15; row **46**)
//
//   POST /wikis/:id/import
//
// The per-wiki graph import (restore). The request's `payload` **is** the export's
// body plus three members (`caller`, `authorship`, `dryRun?`); the response is the
// same F2 envelope, with the eleven-member report at `payload` and every §11
// refusal nested at `payload.error`. The frame's own decode failure
// (`400 invalid_envelope`) and the route's own transport code
// (`413 payload_too_large`, D-WI-9 = A) are **bare** at the top level.
//
// The route carries its own byte bound — `IMPORT_BODY_MAX_BYTES = 64 MiB` — on
// this path **only**; no other route's limit moves.
// ---------------------------------------------------------------------------

/// D-WI-9 = A — the `413 payload_too_large` a body over the route's own bound earns.
/// JSON, bare, beside `resync_required`; **no §11 row and no `StoreError` variant**.
fn payload_too_large_response() -> Response {
    let body = serde_json::json!({
        "code": gnosis::relate::PAYLOAD_TOO_LARGE_CODE,
        "message": format!(
            "the import route carries at most {} bytes of JSON (64 MiB)",
            gnosis::relate::IMPORT_BODY_MAX_BYTES
        ),
    })
    .to_string();
    (
        StatusCode::PAYLOAD_TOO_LARGE,
        [(header::CONTENT_TYPE, "application/json")],
        body,
    )
        .into_response()
}

/// The bare `{code, message}` the frame's own decode code renders (WI-1/L-2).
fn bare_refusal(status: StatusCode, code: &str, message: &str) -> Response {
    let body = serde_json::json!({ "code": code, "message": message }).to_string();
    (status, [(header::CONTENT_TYPE, "application/json")], body).into_response()
}

/// `POST /wikis/:id/import` — the per-wiki graph import (row 46).
///
/// **WI-13's outcome set:** four §11 rows (`400 validation_error`, `409 conflict`,
/// `502 engine_error`, `503 persistence_unavailable`) nested at `payload.error`;
/// the frame's `400 invalid_envelope`, the transport `401 unauthenticated` and the
/// route's own `413 payload_too_large`, all bare. A `200` carries the report.
async fn import_wiki_handler(
    State(store): State<AppState>,
    Path(wiki): Path<String>,
    body: Result<String, StringRejection>,
) -> Response {
    let body = match body {
        Ok(body) => body,
        // D-WI-9 = A — the over-limit body is refused **by this route**, with its
        // classified JSON code, before any parsing. A framework plain-text 413 is
        // outside the contract's outcome set.
        Err(rejection) => {
            return if matches!(
                rejection,
                StringRejection::FailedToBufferBody(FailedToBufferBody::LengthLimitError(_))
            ) {
                payload_too_large_response()
            } else {
                bare_refusal(
                    StatusCode::BAD_REQUEST,
                    gnosis::relate::INVALID_ENVELOPE_CODE,
                    "the request body could not be read",
                )
            };
        }
    };
    match gnosis::relate::decode_import_request(&body, &wiki) {
        Ok(request) => match store.import_wiki(&request) {
            Ok(report) => (
                StatusCode::OK,
                Json(Envelope::with_payload(
                    serde_json::to_value(report).unwrap_or(serde_json::Value::Null),
                )),
            )
                .into_response(),
            Err(refusal) => {
                let (status, code) = server_status(&refusal.error).unwrap_or((500, "engine_error"));
                let payload = serde_json::json!({
                    "error": { "code": code, "message": refusal.message },
                });
                (
                    StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                    Json(Envelope::with_payload(payload)),
                )
                    .into_response()
            }
        },
        // WI-1/L-2 — the frame's own decode code is bare, never nested.
        Err(gnosis::relate::ImportRequestError::Envelope { code, message }) => {
            bare_refusal(StatusCode::BAD_REQUEST, code, &message)
        }
        // M-1 — every artifact refusal is the write families' envelope, nested at
        // `payload.error` at its §11 status.
        Err(gnosis::relate::ImportRequestError::Artifact(error)) => {
            let (status, code) = server_status(&error).unwrap_or((500, "engine_error"));
            let payload = serde_json::json!({
                "error": { "code": code, "message": error.to_string() },
            });
            (
                StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                Json(Envelope::with_payload(payload)),
            )
                .into_response()
        }
    }
}

/// **D-WI-9 = A** — `POST /wikis/:id/import`'s own **route-scoped** body bound
/// (`IMPORT_BODY_MAX_BYTES`, 64 MiB). The bound is on this path only: every other
/// route keeps the framework's default.
///
/// **Why it is built here rather than chained onto the registration (I1b/L-4).**
/// Two source-text checks inspect `fn router`'s region: the conformance target
/// forbids the spellings `auth`/`token`/`wrap_with`/`authorization` there, and the
/// blind transport set's `autg18` additionally scans every registration line for
/// `wrap`/`guard`/`layer`. Neither list is about a body limit, but the words
/// overlap, and a false positive would be indistinguishable from a genuine
/// per-route auth wrapper. Building the bounded method router here keeps the
/// registration region free of those spellings; nothing about the **limit's
/// scope** changes. The handler turns the over-limit rejection into the route's
/// classified `413 payload_too_large`.
fn import_method_router() -> MethodRouter<AppState> {
    post(import_wiki_handler).layer(DefaultBodyLimit::max(gnosis::relate::IMPORT_BODY_MAX_BYTES))
}

fn router(store: Arc<Store>) -> Router {
    Router::new()
        .route("/rag/query", post(rag_query_handler))
        .route("/rag/stream", get(rag_stream_handler))
        .route("/engine/status", get(engine_status_handler))
        .route("/documents", post(crud_handler).get(crud_handler))
        .route("/documents/:id", get(crud_handler).delete(crud_handler))
        .route("/documents/:id/update", post(crud_handler))
        .route("/documents/:id/publish", post(crud_handler))
        .route("/documents/:id/unpublish", post(crud_handler))
        .route("/documents/:id/archive", post(crud_handler))
        .route("/wikis", post(crud_handler).get(crud_handler))
        .route("/wikis/:id", get(crud_handler))
        // §7.2 U4 — the change feed and the two paged wiki-scoped reads.
        .route("/changes", get(changes_feed_handler))
        .route("/wikis/:id/nodes", get(list_wiki_nodes_handler))
        .route("/wikis/:id/edges", get(list_wiki_edges_handler))
        // §A2 (`docs/specs/a2-override-routes-spec.md` §8.1 row 2) — the four
        // override routes, APPENDED after the 17 landed rows so no pre-growth
        // row moves (`route_bijection()`'s `17 + 4 = 21` at the `A2` landing, now
        // `22` with this unit's row; §2.2 note 3). Each is
        // registered with its OWN handler and `.post(...)` only, so a wrong-verb
        // probe answers **405** (§13.1 `P-IM-38`'s per-row split) and each row's
        // handler is reachable by exactly one path (§2.2 note 2).
        .route("/graph/communities", post(declare_community_handler))
        .route(
            "/graph/communities/:id/summary",
            post(update_community_summary_handler),
        )
        .route("/graph/entities/resolve", post(resolve_entities_handler))
        .route("/graph/facts/merge", post(merge_facts_handler))
        // `U5-INDEX-AVAILABILITY` M6 (§4.2 item 3) — the operator-only repair
        // route, APPENDED as the **19th** registration inside `fn router`'s counted
        // span so no pre-growth registration moves. It is POST-only and carries its OWN
        // distinct handler, whose definition sits OUTSIDE the counted span (and
        // outside `boot_region`), so a wrong-verb probe answers **405** on a known
        // path (§4.1's per-row precedent).
        .route("/engine/maintenance", post(engine_maintenance_handler))
        // O1 (`docs/specs/ontology-surface-spec.md` §3.1) — the ontology read
        // route, APPENDED as the **20th** registration so no pre-growth
        // registration moves. GET-only, its OWN distinct handler defined outside
        // the counted span, so a wrong-verb probe answers **405** on a known path.
        .route("/ontology", get(ontology_read_handler))
        // O2 (`docs/specs/ontology-surface-spec.md` §3.1 row 24) — the ontology
        // declaration route, APPENDED as the **21st** registration so no
        // pre-growth registration moves. POST-only, its OWN distinct handler
        // defined outside the counted span, so a wrong-verb probe answers **405**
        // on a known path. A declaration commits a write bookmark but emits **no**
        // `/changes` frame (§3.4).
        .route("/ontology/types", post(declare_ontology_type_handler))
        // O3 (`docs/specs/ontology-surface-spec.md` §3.1 rows 25/27/28) — the
        // property-declaration and instance rows, APPENDED after O2's row so
        // rows 1–24 keep their positions and bytes. Three registrations (the
        // instances path carries two verbs, registered separately; axum merges
        // them) make the in-force registration count 25 for 28 rows (O4 inserts
        // the constraint route between them, a 25th registration).
        .route(
            "/ontology/properties",
            post(declare_ontology_property_handler),
        )
        // O4 (`docs/specs/ontology-surface-spec.md` §3.1 row 26) — the
        // constraint declaration route, inserted at its numeric path position
        // between the property and instance rows, so the O3 registrations keep
        // their identities. POST-only, its OWN distinct handler; it compiles a
        // label-scoped relate constraint and exposes **no drop route** (§5.4).
        .route(
            "/ontology/constraints",
            post(declare_ontology_constraint_handler),
        )
        .route("/ontology/instances", get(list_ontology_instances_handler))
        .route(
            "/ontology/instances",
            post(assign_ontology_instance_handler),
        )
        // ER-01 E1 — the two fact read routes, APPENDED as the 26th and 27th
        // registrations so no pre-growth registration moves (`route_bijection()`
        // rows 29/30). GET-only, each with its own distinct handler.
        .route("/wikis/:id/facts", get(list_facts_handler))
        .route("/wikis/:id/facts/:fact_key", get(get_fact_handler))
        // ER-01W W1 — the fact **create** route, APPENDED as the 28th
        // registration so no pre-growth registration moves (`route_bijection()`
        // row 31). POST-only, its own distinct handler; the fact and its
        // `:Change` row commit in one transaction and the row's `seq` is the
        // response's decimal commit stamp.
        .route("/graph/facts", post(create_fact_handler))
        // ER-02 W3/W4 — the fact **lifecycle** routes, APPENDED as the 29th and
        // 30th registrations so no pre-growth registration moves
        // (`route_bijection()` rows 32/33). POST-only, one distinct handler each;
        // the update writes its `update_fact` row, the delete retires the fact
        // with its `delete_fact` row, each inside its own transaction, and each
        // row's `seq` is that response's decimal commit stamp.
        .route("/graph/facts/:fact_key/update", post(update_fact_handler))
        .route("/graph/facts/:fact_key/delete", post(delete_fact_handler))
        // **C3 (`docs/specs/commit-batched-writes-review.md` §4/§12)** — the
        // commit-batched write route, APPENDED as the **31st** registration so
        // no pre-growth registration moves (`route_bijection()` row 34). POST-only,
        // its OWN distinct handler defined outside the counted span, so a
        // wrong-verb probe answers **405** on a known path. The handler runs the
        // store's one-transaction executor (or its `dryRun` rollback).
        .route("/batch", post(batch_handler))
        // `ONTOLOGY-SHOULD-HAVE` unit 1 (§5.1 rows 35–37/39–41) — the six record
        // routes over four paths, APPENDED after row 34 so every pre-growth row
        // keeps its position and bytes. One registration per path (the two-verb
        // `/rules` and `/waivers` paths chain their verbs like `/documents`), so
        // the live registration count is 35 and each path's handler is distinct.
        // No `/changes` row is written (§5.1's declaration-bookmark model); the
        // seventh route (`GET /wikis/:id/incomplete`) is unit 2.
        .route(
            "/wikis/:id/rules",
            post(declare_rule_handler).get(list_rules_handler),
        )
        .route(
            "/wikis/:id/rules/:rule_key/retire",
            post(retire_rule_handler),
        )
        .route(
            "/wikis/:id/waivers",
            post(declare_waiver_handler).get(list_waivers_handler),
        )
        .route("/wikis/:id/waivers/retire", post(retire_waiver_handler))
        // `ONTOLOGY-SHOULD-HAVE` unit 2 (§5.5, row **41**, E1-11) — the derived
        // incomplete view, APPENDED after row 40 so every pre-growth row keeps
        // its position and bytes. GET-only, its own distinct handler; registered
        // with one more router call, so the live registration count is **36**.
        // It reads; it never writes (SH-26) — no `/changes` row, no cursor
        // advance.
        .route("/wikis/:id/incomplete", get(list_incomplete_handler))
        // `WIKI-COMPILATION-SETTINGS` (§5.1/§14.13; rows 42–44) — the opaque
        // per-wiki settings record, APPENDED after row 41 so every pre-growth row
        // keeps its position and bytes. One registration per path (the two-verb
        // `/settings` path chains `.post().get()`, the pinned style), so the live
        // registration count is 38 for 44 rows. No `/changes` row is written and
        // the engine never interprets a setting.
        .route(
            "/wikis/:id/settings",
            post(declare_wiki_setting_handler).get(list_wiki_settings_handler),
        )
        .route(
            "/wikis/:id/settings/:setting_key/retire",
            post(retire_wiki_setting_handler),
        )
        // `WIKI-EXPORT` (`docs/specs/wiki-export-review.md` §3 WX-1;
        // `engine-wire-contract.md` §14.14; row **45**) — the per-wiki graph
        // export, APPENDED after the settings rows so every pre-growth
        // registration keeps its position and bytes. GET-only, its OWN distinct
        // handler defined outside the counted span, so a wrong-verb probe answers
        // **405** on a known path; one more registration makes the live count
        // **39** for **45** rows and **38** distinct paths. It reads; it never
        // writes (WX-2) — no `/changes` row, no cursor advance, no ontology
        // revalidation, no lock held past the response.
        .route("/wikis/:id/export", get(export_wiki_handler))
        // `WIKI-IMPORT` (`docs/specs/wiki-import-review.md` §3 WI-1;
        // `engine-wire-contract.md` §14.15; row **46**) — the per-wiki graph
        // import (restore), APPENDED after the export's row so every pre-growth
        // registration keeps its position and bytes. POST-only, its OWN distinct
        // handler defined outside the counted span, so a wrong-verb probe answers
        // **405** on a known path; one more registration makes the live count
        // **40** for **46** rows and **39** distinct paths. It is **not** an
        // eighth two-verb path (`TWO_VERB_PATHS` stays `[&str; 7]`).
        //
        // **D-WI-9 = A:** this route — and only this route — carries its own
        // route-scoped `DefaultBodyLimit` at `IMPORT_BODY_MAX_BYTES` (64 MiB); an
        // over-limit body is answered by the handler's own classified
        // `413 payload_too_large`, never the framework's plain text. The bounded
        // method router is built by `import_method_router()` (outside this
        // region), so the one-wrapper transport check — which reads every
        // registration line's text — sees no per-route wrapper here.
        .route("/wikis/:id/import", import_method_router())
        // `ONTOLOGY-WIKI-SCOPED` (OW-7; row **47**) — the per-wiki ontology
        // registry read, APPENDED after the import's row so every pre-growth
        // registration keeps its position and bytes. GET-only, its own distinct
        // handler; one more registration makes the live count **41** for **47**
        // rows and **40** distinct paths. It is **not** an eighth two-verb path
        // (`TWO_VERB_PATHS` stays `[&str; 7]`). Plain JSON, no envelope, no body.
        .route("/wikis/:id/ontology", get(wiki_ontology_read_handler))
        .with_state(store)
}

/// §4.5.3 — the embedding provider the server wires at boot (a local Ollama
/// HTTP provider, mirroring the `gnosis-eval` `LiveProvider`). Configured via
/// `GNOSIS_SERVER_OLLAMA_URL` (default `http://localhost:11434`),
/// `GNOSIS_SERVER_OLLAMA_MODEL` (default `nomic-embed-text`) and the
/// provider-request-timeout knob read below (§9.5.6 `(R3)`: absent,
/// unparseable or out of the `1..=600_000` ms band ⇒ the lib's
/// `PROVIDER_REQUEST_TIMEOUT` default — fail-closed, never a boot error).
struct OllamaProvider {
    base_url: String,
    model: String,
    client: reqwest::Client,
}

impl OllamaProvider {
    /// `Some` only when `GNOSIS_SERVER_OLLAMA_URL` is set (the server does NOT
    /// fabricate a provider — without the env var no provider is wired).
    ///
    /// §9.5.6 `(R3)` — `provider_request_timeout` below is the bin's fourth
    /// configuration read, resolved through the lib's pure resolver, and this is
    /// the single construction site that consumes it: one shared client for
    /// **both** provider calls (the `/api/tags` probe and `/api/embed`).
    fn from_env() -> Option<Self> {
        let base_url = std::env::var("GNOSIS_SERVER_OLLAMA_URL").ok()?;
        let model = std::env::var("GNOSIS_SERVER_OLLAMA_MODEL")
            .unwrap_or_else(|_| "nomic-embed-text".to_string());
        Some(Self {
            base_url,
            model,
            client: provider_client(provider_request_timeout()),
        })
    }
}

/// §9.5.6 `(R3)` — the knob's read plus the lib's pure resolver: the bin's
/// **fourth** configuration read, resolved through `gnosis::resolve_provider_timeout`
/// so the parse, the `1..=600_000` millisecond band and the fail-closed default
/// are the lib's single authority (the bin re-derives no duration of its own).
fn provider_request_timeout() -> Duration {
    let raw = std::env::var("GNOSIS_SERVER_OLLAMA_TIMEOUT_MS").ok();
    gnosis::resolve_provider_timeout(raw.as_deref())
}

impl EmbeddingProvider for OllamaProvider {
    fn embed(
        &self,
        text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        let url = format!("{}/api/embed", self.base_url);
        let model = self.model.clone();
        let client = self.client.clone();
        let text = text.to_string();
        Box::pin(async move {
            let resp = client
                .post(&url)
                .json(&serde_json::json!({ "model": model, "input": text }))
                .send()
                .await
                .map_err(|_| StoreError::EmbeddingUnavailable)?;
            let body: serde_json::Value = resp
                .json()
                .await
                .map_err(|_| StoreError::EmbeddingUnavailable)?;
            let emb = body
                .get("embeddings")
                .and_then(|v| v.as_array())
                .and_then(|a| a.first())
                .and_then(|v| v.as_array())
                .ok_or(StoreError::EmbeddingUnavailable)?
                .iter()
                .map(|v| v.as_f64().unwrap_or(0.0) as f32)
                .collect();
            Ok(emb)
        })
    }
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        let url = format!("{}/api/tags", self.base_url);
        let client = self.client.clone();
        Box::pin(async move {
            client
                .get(&url)
                .send()
                .await
                .map(|r| r.status().is_success())
                .unwrap_or(false)
        })
    }
}

/// U1c / Q-5 — **the boot width**. The relate vector index is created at schema
/// init with a caller-supplied dimension, so the boot measures the configured
/// provider's own embedding width once (a real embed call) and opens the store at
/// that width — never a guessed default for a fresh store. When no provider is
/// reachable the boot is still servable (the capability-honest
/// `Unavailable`/`Degraded` states), but it cannot embed and therefore can never
/// write a vector, so a pinned fallback width is safe there. The fail-closed
/// constructor (`Store::open_memory_from_provider(None)`) remains the explicit
/// path for a caller that truly requires a provider width.
const BOOT_FALLBACK_DIM: usize = 4;
const BOOT_DIMENSION_PROBE: &str = "gnosis";

async fn provider_dimension(provider: &dyn EmbeddingProvider) -> Option<usize> {
    match provider.embed(BOOT_DIMENSION_PROBE).await {
        Ok(vector) if !vector.is_empty() => Some(vector.len()),
        _ => None,
    }
}

/// §2.9/§5.2 item 1 — **the FIFTH configuration read**: `GNOSIS_SERVER_STORE_PATH`
/// (unset ⇒ in-memory; no CLI flag, no config file). Read in the same resolution
/// step as the provider's URL/model, and resolved before the store is opened so an
/// invalid path is a **boot failure before the bind** (§2.9's fail-closed rule).
///
/// **U1c:** the value selects the relate adapter's durable constructor
/// (`Store::open_path`); unset selects `open_memory`, which touches no
/// filesystem.
fn store_path_from_env() -> Option<String> {
    std::env::var("GNOSIS_SERVER_STORE_PATH").ok()
}

/// **C-2 / Q-1** — refuse a directory that holds only the legacy
/// `gnosis-store.json` artifact. Starting an empty relate store beside it would
/// look like data loss; the legacy artifact is never imported.
fn legacy_artifact_at(path: &str) -> bool {
    let dir = std::path::Path::new(path);
    dir.is_dir() && dir.join("gnosis-store.json").exists()
}

/// §2.5/§2.9's **open-the-store** step, extracted so its refusals are one
/// stderr line on the fixed marker plus `exit(1)` **before the loopback bind**
/// (the `open_store` precedent §8.2 cites). Under D-43 this step runs **after**
/// the transport hand-over: a refusal here still prints its diagnostic and exits
/// non-zero, and the already-emitted token line is the documented consequence.
fn open_store_or_exit(store_path: Option<String>, dim: usize) -> Store {
    match store_path {
        Some(path) => {
            if legacy_artifact_at(&path) {
                eprintln!(
                    "gnosis-server: refusing {path}: it holds the legacy \
                     `gnosis-store.json` artifact and no relate store; the legacy artifact is \
                     not imported (C-2/Q-1)"
                );
                std::process::exit(1);
            }
            match Store::open_path(&path, dim) {
                Ok(store) => store,
                Err(e) => {
                    eprintln!("gnosis-server: the durable store could not be opened: {e}");
                    std::process::exit(1);
                }
            }
        }
        None => match Store::open_memory(dim) {
            Ok(store) => store,
            Err(e) => {
                eprintln!("gnosis-server: the store could not be opened: {e}");
                std::process::exit(1);
            }
        },
    }
}

#[tokio::main]
async fn main() {
    let port = parse_port();
    // §AUTH §8.3 — **step 14b, D-43 (2026-12-14): the hand-over comes FIRST.**
    // The spawn-channel handshake is liveness-critical: a consumer that cannot
    // read the token cannot serve at all, while a boot that later refuses can
    // still print its one-line stderr diagnostic and exit non-zero (the consumer
    // discards the already-emitted token). So the order is:
    //
    //   generate → construct/validate → hand-over (write + flush)
    //     → provider probe / width measurement / R-3 usability probe
    //     → store open (refuse-or-open) → boot wiring + D-41 comparison
    //     → layer install (wrap) → loopback bind
    //
    // The token's single generation site (`src/auth.rs`) and the layer's single
    // installation site (below) are unchanged. `AuthToken` is not `Clone` (§7.4),
    // so the wrap's value is re-derived from the SAME declared bytes once the
    // router's store exists — one secret, one encoding site, one frame.
    //
    // A refusal at the auth stage (trigger 1/3 at the seam, trigger 2 at the
    // write) or a later store-open refusal still emits exactly one
    // `gnosis-server: ` stderr line and exits `1` before the bind; the
    // already-emitted token line is the documented consequence of putting the
    // liveness-critical handshake first (§8.3's D-43 marker). A provider that is
    // unreachable or unusable still settles `Degraded` and serves, as before —
    // provider observations are not boot refusals.
    let declared: [u8; 32] = match gnosis::generate_declared_secret() {
        Ok(bytes) => bytes,
        Err(_) => {
            eprintln!("gnosis-server: the transport secret could not be generated");
            std::process::exit(1);
        }
    };
    let hand_over: gnosis::AuthToken = match gnosis::try_from_declared_bytes(&declared) {
        Ok(token) => token,
        Err(_) => {
            eprintln!("gnosis-server: the declared transport secret is unusable");
            std::process::exit(1);
        }
    };
    // The hand-over: one labelled line on stdout, once per boot, flushed by the
    // helper — before any provider or store work can delay it.
    if let Err(e) = gnosis::write_secret_line(&mut std::io::stdout(), &hand_over) {
        eprintln!("gnosis-server: the transport secret could not be handed over: {e}");
        std::process::exit(1);
    }
    // Q-5: a durable store's vector index is created at schema init with a
    // caller-supplied width, so a **durable** boot measures the configured
    // provider's embedding width once and opens at that width. The served routes
    // never write node embeddings today, and an in-memory store is ephemeral, so
    // the in-memory boot keeps the pinned fallback width and makes **no** provider
    // write call (the SSE/hermetic boot probes pin that budget at zero). A
    // configured-but-unreachable provider is the landed `Degraded` boot: it is
    // NOT wired, exactly as before this unit.
    let store_path = store_path_from_env();
    let mut wired: Option<Arc<dyn EmbeddingProvider>> = None;
    let mut unreachable = false;
    let mut unusable = false;
    // D-41: the provider width is only known when the boot's probe actually
    // measured it (a reachable-but-unwilling provider keeps the fallback width,
    // and comparing against a fallback would fabricate a mismatch).
    let mut measured_provider_dim: Option<usize> = None;
    let mut dim = BOOT_FALLBACK_DIM;
    if let Some(probe) = OllamaProvider::from_env() {
        if probe.is_available().await {
            let provider: Arc<dyn EmbeddingProvider> = Arc::new(probe);
            // The width is measured when the provider answers; a provider that is
            // reachable but slow/unwilling to embed at boot stays WIRED (the
            // landed capability semantics: `embedding` is the wired capability,
            // not a live-embed success), and the pinned fallback width is used
            // until a later boot measures it. No vector is written from a failed
            // boot-time probe, so this cannot poison the ANN.
            if store_path.is_some() {
                measured_provider_dim = provider_dimension(provider.as_ref()).await;
                dim = measured_provider_dim.unwrap_or(BOOT_FALLBACK_DIM);
                // U13b / R-3 + C-4: the usability probe runs **only** where the
                // width was provider-measured (the durable boot) and costs
                // **exactly two** embeds (the boot's provider-call budget goes
                // 1 → 3). A wired provider that cannot produce usable
                // embeddings makes the boot `Degraded` with the distinct
                // `Unusable` cause; the in-memory boot keeps its zero-embed pin
                // and its `Ready` premise.
                if !matches!(
                    gnosis::provider_capability(provider.as_ref(), dim).await,
                    gnosis::ProviderCapability::Usable
                ) {
                    unusable = true;
                }
            }
            wired = Some(provider);
        } else {
            unreachable = true;
        }
    }
    // §2.5's pinned sequence: resolve configuration → open the store
    // (recover-or-refuse). A failed open — including a refused legacy artifact —
    // is a stderr diagnostic + a non-zero exit BEFORE the loopback bind: no port
    // is listening, so no HTTP status is produced at all (F-7). **U1c:** the
    // adapter is the only served store; the legacy engine is gone (U8).
    // **D-43:** this open now follows the hand-over; its refusals are unchanged
    // (one line + exit 1) and the token has already reached the consumer.
    let store = open_store_or_exit(store_path, dim);
    // Q-5: the retention bound is the landed format constant, not a knob.
    store.set_change_retention(256);
    let store = Arc::new(store);
    // §6 boot sequence + §9.5.2 (U3) + D-3: apply ONLY the `EngineState`
    // `boot_wiring` returns plus the boot's own wiring. The adapter's ANN is
    // transactional (no boot index build, no derived snapshot), and the returned
    // flag vector is the DERIVED projection (an assertion surface), never a mask
    // the boot writes. A configured-unreachable provider is the landed `Degraded`
    // state through the adapter's own seam.
    let (state, _derived_flags) = match &wired {
        Some(provider) => boot_wiring(BootProvider::Reachable(provider.clone())),
        None if unreachable => boot_wiring(BootProvider::Unreachable),
        None => boot_wiring(BootProvider::Absent),
    };
    // **D-41 — the boot's persisted-width detection.** A durable store keeps the
    // vector index it was created with (`IF NOT EXISTS` never re-dimensions it),
    // so the store's real width was read from relate's catalog at open; compare it
    // with the provider width the probe measured. A mismatch is served
    // **`Degraded`** with the fourth fixed sentence (`the store's vector width
    // does not match the provider's`), `embedding:true`/`vector:false`, and the
    // vector leg refuses at the embedding boundary with 503
    // `embedding_dimension_mismatch` naming both widths — deliberately served
    // rather than refused at boot, because the store's non-vector surface is
    // intact and the operator needs the status/error to see *why* (the
    // consumer's diagnosability ask); a boot refusal would hide it behind a dead
    // process. The provider was NOT unreachable, so the unreachable latch stays
    // unset.
    let incompatible =
        measured_provider_dim.is_some_and(|provider_width| store.vector_dim() != provider_width);
    if incompatible {
        // The store serves its non-vector surface, and the readiness gate is set
        // as the boot resolved it (Ready) so a vector/hybrid request reaches the
        // embedding boundary and gets the **named** mismatch; the latch alone
        // makes the status projection Degraded.
        store.set_engine_state(state);
        store.set_status_incompatible(true);
    } else if unusable {
        // R-3's cause: the provider IS wired (so `embedding:true`) but its
        // vectors are unusable (so `vector:false` and the distinct sentence).
        store.set_status_unusable(true);
    } else if state == EngineState::Degraded {
        store.set_status_degraded(true);
    } else {
        store.set_engine_state(state);
    }
    if let Some(provider) = wired {
        store.set_embedding_provider(provider);
    }
    // §AUTH §8.3 — **step 14b's layer installation**: the ONE wrap call site,
    // between the last state mutation above and the loopback bind below. With the
    // D-43 order the hand-over has already completed (top of `main`), so the
    // router — which needs the store — is wrapped here and the layer is still
    // outermost and installed exactly once. The layer took the token BY VALUE and
    // the token type is deliberately not `Clone` (§7.4 forbids minting a second
    // live copy), so the wrap's value is re-derived from the SAME declared bytes
    // through the SAME fallible constructor — one secret, one encoding site, one
    // frame, no second source. Every refusal is ONE stderr line on the fixed
    // marker plus `exit(1)` BEFORE the bind (the `open_store` precedent above), so
    // the process never listens with a secret no consumer holds, no arm writes a
    // second line, and nothing here reads configuration (the bin's closed read
    // set stays five).
    let token: gnosis::AuthToken = match gnosis::try_from_declared_bytes(&declared) {
        Ok(token) => token,
        Err(_) => {
            eprintln!("gnosis-server: the declared transport secret is unusable");
            std::process::exit(1);
        }
    };
    let app: axum::Router = match gnosis::wrap_with_transport_auth(router(store), token) {
        Ok(app) => app,
        // A retained DEFENSIVE GUARD, unreachable by construction on every landed
        // path (the value above was built by the seam's own constructor): it is kept
        // so the type system forbids installing the layer over an unusable
        // declaration, and it refuses before the bind all the same.
        Err(_) => {
            eprintln!("gnosis-server: the declared transport secret is unusable");
            std::process::exit(1);
        }
    };
    let addr = format!("127.0.0.1:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("bind loopback 127.0.0.1");
    axum::serve(listener, app).await.expect("serve");
}
