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
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use futures::StreamExt;

use gnosis::store::{parse_cursor_token, CursorRetention, Store};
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
use gnosis::wire::graph::{
    decode_override_request, encode_override_error, encode_override_response_with_token,
    override_result_value, CommunityWireBody, FactWireBody, OverrideMethod, OverrideRequestArgs,
    ResolutionResultWireBody,
};
use gnosis::wire::sse::encode_event;
use gnosis::wire::status::health;
use gnosis::{
    boot_wiring, classify_cursor, compose_boot_indexes, decode_query_request, provider_client,
    request_decode_status, server_status, BootProvider, DeclareCommunityOptions, DerivedIndexes,
    Document, Edge, EmbeddingProvider, EngineState, JournalEntry, MergeFactsOptions, Node,
    QueryDecodeError, QueryPath, RagStore, ResolveEntitiesOptions, SseParams, StoreError, WikiId,
};

type AppState = Arc<Store>;

/// `U5-INDEX-AVAILABILITY` M5 (§4.5) — **the operator-only repair route**:
/// `POST /engine/maintenance`, its own handler, no body, no path/query parameter.
///
/// The handler is a thin wire shell over `gnosis::rebuild_vector_index`: it calls
/// the entry point and then renders **existing** statuses only (§4.5's table):
///
/// * **row 1 (200 `index_rebuilt`)** — `Ok(true)` **and** §4.6's joint read holds
///   at the handler's own read (the flag, the freshness predicate and the served
///   leg). `index_rebuilt` is a MESSAGE-LEVEL token in the body, never a §11 wire
///   code and never a `StoreError` rendering (the `resync_required` precedent);
/// * **row 1b (503)** — `Ok(true)` while the joint read does **not** hold: the
///   epoch axis (the store moved between the entry point's verify and this read)
///   or the engine-state axis (the index is fresh and the flag reads `true`, while
///   the served leg refuses because the engine is not `Ready`);
/// * **row 2 (503)** — `Ok(false)`: nothing was installed (no provider, or
///   raced-and-discarded);
/// * **row 3 (503 `embedding_unavailable`)** — the build's own `Err`.
///
/// **The handler discriminates by NEITHER axis nor cause:** every refusal renders
/// `transport_error_response(&e)` — the shared `{"code","message"}` body — so the
/// `code` is `server_status(&e)`'s own for the leg that refused and **never a
/// literal**. Reading store state and the store's epoch is not configuration: the
/// bin's closed FIVE-read set is untouched, and the discard stays silent (no
/// diagnostic line, no new spelling — §1.2 item 10).
async fn engine_maintenance_handler(State(store): State<AppState>) -> Response {
    match gnosis::rebuild_vector_index(&store).await {
        // Rows 1/1b — an `Ok(true)` is NOT the licence for a 200: §4.6's joint read
        // is evaluated here, after the entry point returned, and a read that does
        // not hold takes the refusal path.
        Ok(true) => {
            let status = store.get_engine_status().await;
            let fresh = gnosis::vector_index_is_fresh(&store.snapshot(), store.epoch());
            if !status.subsystems.vector || !fresh || status.state != EngineState::Ready {
                // The readiness term is the served leg's own first refusal (the
                // pre-READY gate precedes the freshness leg), and the freshness term
                // is the explicit leg's own `VectorIndexUnavailable`. The code
                // follows the leg that refused in each case — and it is
                // `server_status`'s, never a literal.
                let refusal = if status.state != EngineState::Ready {
                    StoreError::EngineUnavailable
                } else {
                    StoreError::VectorIndexUnavailable
                };
                return transport_error_response(&refusal);
            }
            let body = serde_json::json!({
                "code": "index_rebuilt",
                "message": "the derived vector index was re-derived, verified and installed",
            })
            .to_string();
            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "application/json")],
                body,
            )
                .into_response()
        }
        // Row 2 — nothing was installed (no wired provider, or raced-and-discarded).
        // The honest refusal is the freshness leg's own: on a `Ready` store it is
        // FS-14's `VectorIndexUnavailable`, and on a non-`Ready` store the pre-READY
        // gate fires first, so it is FS-8's `EngineUnavailable`.
        Ok(false) => {
            let refusal = if store.get_engine_status().await.state == EngineState::Ready {
                StoreError::VectorIndexUnavailable
            } else {
                StoreError::EngineUnavailable
            };
            transport_error_response(&refusal)
        }
        // Row 3 — the build's own `Err`, rendered through the shared map.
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
        (CreateDocument, CrudRequestArgs::CreateDocument { wiki_id, body, .. }) => store
            .create_document(&wiki_id, body)
            .await
            .map(CrudResult::Document),
        (GetDocument, CrudRequestArgs::GetDocument { document_id }) => store
            .get_document(&document_id)
            .await
            .map(CrudResult::Document),
        (
            UpdateDocument,
            CrudRequestArgs::UpdateDocument {
                document_id, body, ..
            },
        ) => store
            .update_document(&document_id, body)
            .await
            .map(CrudResult::Document),
        (DeleteDocument, CrudRequestArgs::DeleteDocument { document_id, .. }) => store
            .delete_document(&document_id)
            .await
            .map(|_| CrudResult::DeleteDocument),
        (PublishDocument, CrudRequestArgs::PublishDocument { document_id, .. }) => store
            .publish_document(&document_id)
            .await
            .map(CrudResult::Document),
        (UnpublishDocument, CrudRequestArgs::UnpublishDocument { document_id, .. }) => store
            .unpublish_document(&document_id)
            .await
            .map(CrudResult::Document),
        (ArchiveDocument, CrudRequestArgs::ArchiveDocument { document_id, .. }) => store
            .archive_document(&document_id)
            .await
            .map(CrudResult::Document),
        (ListDocuments, CrudRequestArgs::ListDocuments { wiki_id, body }) => store
            .list_documents(&wiki_id, &body)
            .await
            .map(CrudResult::DocumentList),
        (CreateWiki, CrudRequestArgs::CreateWiki { name, .. }) => {
            store.create_wiki(&name).await.map(CrudResult::Wiki)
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
    let report = health(&status);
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

/// U4 §2.2 — the wiki's documents, in the store's own enumeration order (the
/// deterministic, insertion-stable order §3.3 item 5 requires for a quiescent
/// store). Read through the landed CRUD read surface (`listDocuments` at the
/// 100-row cap + `getDocument`), so **no** new store method is added (G2).
async fn wiki_documents(store: &Store, wiki_id: &WikiId) -> Result<Vec<Document>, StoreError> {
    let mut documents = Vec::new();
    let mut page = 1u64;
    loop {
        let listing = store
            .list_documents(
                wiki_id,
                &gnosis::ListDocumentsFilter {
                    state: None,
                    tag: None,
                    page: Some(page),
                    page_size: Some(100),
                },
            )
            .await?;
        for summary in &listing.items {
            documents.push(store.get_document(&summary.document_id).await?);
        }
        if page * listing.page_size >= listing.total {
            return Ok(documents);
        }
        page += 1;
    }
}

/// U4 §2.2 — the wiki-scoped **node** set of the page's snapshot, in the store's
/// own enumeration order.
async fn wiki_nodes(store: &Store, wiki_id: &WikiId) -> Result<Vec<Node>, StoreError> {
    let mut nodes = Vec::new();
    for document in wiki_documents(store, wiki_id).await? {
        nodes.extend(document.graph.nodes);
    }
    Ok(nodes)
}

/// U4 §2.2 — the wiki-scoped **edge** set of the page's snapshot (an edge is
/// wiki-scoped through its source document's wiki), in the store's own
/// enumeration order.
async fn wiki_edges(store: &Store, wiki_id: &WikiId) -> Result<Vec<Edge>, StoreError> {
    let mut edges = Vec::new();
    for document in wiki_documents(store, wiki_id).await? {
        edges.extend(document.graph.edges);
    }
    Ok(edges)
}

/// The page's slice of a wiki-scoped set: `total` is the count **of the same
/// snapshot** the page was composed over, and a page index beyond the end
/// returns empty `items` with the correct `total` (never an error — §3.3).
fn page_slice<T: Clone>(all: &[T], page: u64, page_size: u64) -> (Vec<T>, u64) {
    let total = all.len() as u64;
    let start = (page.saturating_sub(1)).saturating_mul(page_size) as usize;
    if start >= all.len() {
        return (Vec::new(), total);
    }
    let end = (start + page_size as usize).min(all.len());
    (all[start..end].to_vec(), total)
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

    // §3.3 item 1 — the per-page coherence watermark: the committed journal
    // `seq` read ONCE, at the page's composition.
    let watermark = store.epoch();
    let page = effective_page(token.as_deref(), requested_page, floor, watermark);

    let (items, total) = if nodes {
        match wiki_nodes(store, &wiki_id).await {
            Ok(all) => {
                let (slice, total) = page_slice(&all, page, page_size);
                (
                    serde_json::to_value(slice).unwrap_or(serde_json::Value::Array(Vec::new())),
                    total,
                )
            }
            Err(e) => return transport_error_response(&e),
        }
    } else {
        match wiki_edges(store, &wiki_id).await {
            Ok(all) => {
                let (slice, total) = page_slice(&all, page, page_size);
                (
                    serde_json::to_value(slice).unwrap_or(serde_json::Value::Array(Vec::new())),
                    total,
                )
            }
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

/// The pinned `change` frame for one committed journal entry (§3.6/§3.7): the
/// exact camelCase key set `{type, cursor, wikiId, kind, nodeIds, edgeIds,
/// timestamp}`, `kind` = the entry's own `op` literal, `wikiId` nullable, and the
/// six-term `edgeIds` identity.
fn change_frame(entry: &JournalEntry) -> String {
    let frame = serde_json::json!({
        "type": "change",
        "cursor": entry.seq.to_string(),
        "wikiId": entry.wiki_id.as_ref().map(|w| w.0.clone()),
        "kind": entry.op,
        "nodeIds": entry.node_ids.iter().map(|n| n.0.clone()).collect::<Vec<_>>(),
        "edgeIds": entry.edge_ids.iter().map(|e| e.encode()).collect::<Vec<_>>(),
        "timestamp": entry.timestamp,
    });
    format!(
        "event: change\ndata: {}\n\n",
        serde_json::to_string(&frame).unwrap_or_default()
    )
}

/// `GET /changes` — the SSE change feed (§2.3/§3.6): the **cursor-first** frame
/// on every connection (cold start included, with **no READY gate** and never
/// `EngineUnavailable`), then exactly one `change` frame per committed journal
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
/// `"type"`. A presented cursor `<= floor` is the **pre-head** refusal: no frame
/// is written at all (§3.9's placement clause).
async fn changes_feed_handler(State(store): State<AppState>) -> Response {
    // §2.1's negative rule: this route reads **no** floor and calls neither seam
    // item — the seam exists for in-process tests and for nothing else. The
    // pre-head refusal's in-process witness is `Store::cursor_retention`; the
    // feed has no request-side cursor today (§9 item 4), so no presented cursor
    // exists for the bin's floor-0 store to refuse (`"0"` is the ANSWERED
    // carve-out there, §3.2).
    let cursor = store.change_cursor();
    // The retained window's lower boundary, read to enumerate the tail exactly as
    // §2.1 pins it (`journal_entries_after(floor)` ⇒ one frame per committed
    // entry **within the window**). This reads the floor; it sets nothing, and it
    // calls neither seam item (§2.1's negative rule).
    let floor = store.retention_floor();
    let mut body = format!(
        "event: cursor\ndata: {{\"type\":\"cursor\",\"cursor\":{}}}\n\n",
        serde_json::Value::String(cursor)
    );
    // The position the subscription has framed so far: the tail is framed eagerly
    // (the cursor-first frame precedes every change frame, §3.6) and the poll
    // below continues from exactly here, so no commit is skipped and none is
    // framed twice.
    let mut last = floor;
    for entry in store.journal_entries_after(floor) {
        last = last.max(entry.seq);
        body.push_str(&change_frame(&entry));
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
                // §1 item 4's blessed accessor read: `epoch()` is the committed
                // `seq` counter, so an unchanged epoch means nothing has been
                // appended and the tail scan is skipped — a caught-up
                // subscription's idle cost is one atomic load per interval
                // (§3.10 item 7 bounds nothing else). The epoch may lead the
                // journal by the append's own critical section, which is why the
                // scan below is what advances `last`: an entry is framed exactly
                // once, never guessed from the counter.
                if store.epoch() <= last {
                    continue;
                }
                let mut body = String::new();
                for entry in store.journal_entries_after(last) {
                    last = last.max(entry.seq);
                    body.push_str(&change_frame(&entry));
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
    /// §2.12's identity clause (a)'s vehicle clause — the configured provider
    /// **kind**: the same resolved pair reaches the provider constructor and
    /// `StoreConfig`, so the validation key's third term is an input rather than a
    /// probe outcome.
    fn kind(&self) -> &'static str {
        "ollama"
    }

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

/// §2.9/§5.2 item 1 — **the FIFTH configuration read**: `GNOSIS_SERVER_STORE_PATH`
/// (unset ⇒ in-memory, byte-identical to before this unit; no CLI flag, no config
/// file). Read in the same resolution step as the provider's URL/model, so an
/// invalid value is a **boot failure before the bind** (§2.9's fail-closed rule).
fn store_config(identity: Option<(&str, &str)>) -> gnosis::StoreConfig {
    let value = std::env::var("GNOSIS_SERVER_STORE_PATH").ok();
    let cfg = match value {
        None => gnosis::StoreConfig::in_memory(),
        Some(path) => gnosis::StoreConfig::durable(path),
    };
    match identity {
        Some((kind, model)) => cfg.with_provider_identity(kind, model),
        None => cfg,
    }
}

#[tokio::main]
async fn main() {
    let port = parse_port();
    // §2.5's pinned sequence: resolve configuration → `open_store` (recover-or-
    // refuse + construct from the recovered state + restore). A failed open is a
    // stderr diagnostic + a non-zero exit BEFORE the loopback bind: no port is
    // listening, so no HTTP status is produced at all (F-7).
    let probe_provider = OllamaProvider::from_env();
    let identity = probe_provider.as_ref().map(|p| (p.kind(), p.model.clone()));
    let config = store_config(identity.as_ref().map(|(k, m)| (*k, m.as_str())));
    let (store, _load_outcome) = match gnosis::open_store(&config) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("gnosis-server: the durable store could not be opened: {e}");
            std::process::exit(1);
        }
    };
    let store = Arc::new(store);
    // §6 boot sequence + §9.5.2 (U3) + §9.5.5 (U5): probe the provider, build the
    // `BootProvider`, then apply ONLY the `EngineState` `boot_wiring` returns,
    // plus the boot's own wiring — the snapshot swap and, only in the
    // `Reachable` case, `set_embedding_provider`. The returned flag vector is
    // the DERIVED projection (an assertion surface), so it is NOT applied: the
    // boot writes **no** flag mask, and `GET /engine/status` derives the honest
    // vector from what was actually wired (no fabricated READY, and no
    // `embedding:true` when no provider is wired).
    let boot_snapshot = DerivedIndexes::default();
    let (provider, wired): (BootProvider, Option<Arc<dyn EmbeddingProvider>>) = match probe_provider
    {
        None => (BootProvider::Absent, None),
        Some(probe) => {
            if probe.is_available().await {
                let provider: Arc<dyn EmbeddingProvider> = Arc::new(probe);
                (BootProvider::Reachable(provider.clone()), Some(provider))
            } else {
                (BootProvider::Unreachable, None)
            }
        }
    };
    // §9.5.5 (U5) — the boot index build, now the **fallback** of the §2.12
    // load-or-rebuild step below. Built for a `Reachable` provider only (an
    // `Absent`/`Unreachable` boot passes no provider, so **no** `embed` call is
    // attempted and the index-free snapshot is kept unchanged), over the whole
    // store's corpus, and composed into the snapshot from the returned
    // `Option<VectorIndex>` alone — the rest of the boot snapshot is untouched:
    //   * `Ok(Some(vi))` ⇒ an index-bearing snapshot (an empty index included);
    //   * `Ok(None)`     ⇒ `vectors: None` (no provider: nothing to build);
    //   * `Err(_)`       ⇒ the failed build's `Err` is discarded with the whole
    //     local index; `built.ok().flatten()` leaves `vectors: None`.
    // The provider was probed successfully, so it IS wired even on the failure
    // branch — the one behavioural difference from the `Unreachable` branch.
    //
    // §D-D1 §2.5/§2.12 — **the load-or-rebuild step**, in its pinned place: AFTER
    // the provider probe (the probe decides M-3's rebuild-vs-nothing column and
    // whether a rebuild can run at all) and BEFORE the composition and the ONE
    // install site below.
    //
    // * `load_derived_artifacts` is the §3.1 lib-visible load seam: it runs
    //   §2.12's validate-and-load step, **installs nothing** (`swap_snapshot` is
    //   the boot's single site, below) and reports which path ran
    //   (`Loaded` / `Rebuilt{class}` / `Absent`).
    // * `compose_boot_indexes` performs the pinned step itself — a full key match
    //   installs the validated cache and returns its vectors with **no**
    //   `build_boot_vector_index(` call at all; any mismatch **rebuilds**, the
    //   fallback. The composed `vectors` term below is bound from THIS call, never
    //   from a bare build call.
    // * `Err(_)` ⇒ a `Reachable` provider whose *rebuild* failed: the failed
    //   build's `Err` is discarded with the whole local index, exactly as before.
    let load_outcome = gnosis::load_derived_artifacts(&store, &config);
    let built = compose_boot_indexes(&store, wired.as_ref()).await;
    let build_ok = built.is_ok();
    // §9.5.6 surface #4 (`P-IM-19`) — on a build `Err` the boot writes **one**
    // operator-read stderr line, BEFORE the composition that consumes `built` (so
    // the reason is visible even when the composition and the wiring below it are
    // unchanged), and changes nothing else: no state, no flag, no `last_error`,
    // no wire code. The bin's own `eprintln!` stderr precedent — no logging crate.
    if let Err(err) = &built {
        eprintln!("gnosis-server: boot vector-index build failed: {err}");
    }
    // **GATE-4 RE-CHECK FIX PASS (H-6)** — the load step's own report, **wired**
    // (it was read and discarded: `let _ = &load_outcome;`). §2.12 pins the
    // mismatch classes' observation as a **stderr diagnostic naming the class**
    // (M-1/M-2/M-3/M-5/M-6 always; M-4 only where the artifact was expected, i.e.
    // on a store that has already committed — a fresh store's absence is normal,
    // §2.12's M-4 row). The report term itself stays unwired: it is never a wire
    // value and never a stored flag (§5.8(i)(c)).
    if let Ok(gnosis::DerivedLoadOutcome::Rebuilt { class }) = &load_outcome {
        if !(*class == gnosis::DerivedMismatch::M4 && store.epoch() == 0) {
            eprintln!("gnosis-server: derived cache mismatch ({class:?}), rebuilding the index");
        }
    }
    // §9.5.6 rule 2 (`P-IM-18`) — the composed snapshot's epoch is the STORE's
    // epoch: the build reads the store and writes nothing to it, so that epoch is
    // the same before and after it and the boot's own index is genuinely FRESH
    // (without the term a boot index would read stale-by-construction on any
    // store whose epoch is non-zero). Both branches compose with it.
    let snapshot = DerivedIndexes {
        vectors: built.ok().flatten(),
        epoch: store.epoch(),
        ..boot_snapshot
    };
    // A failed `Reachable` build degrades through the EXISTING
    // `boot_wiring(BootProvider::Unreachable, &snapshot)`-shaped derived pair —
    // no new branch, no new state — while the `Reachable` branch keeps `Ready`.
    // The returned flag vector is discarded (the store derives its own at read
    // time), so the failure branch writes **no** mask either.
    let (state, _derived_flags) = match provider {
        BootProvider::Reachable(reachable) if build_ok => {
            boot_wiring(BootProvider::Reachable(reachable), &snapshot)
        }
        BootProvider::Reachable(_) => boot_wiring(BootProvider::Unreachable, &snapshot),
        BootProvider::Absent => boot_wiring(BootProvider::Absent, &snapshot),
        BootProvider::Unreachable => boot_wiring(BootProvider::Unreachable, &snapshot),
    };
    store.swap_snapshot(snapshot);
    // §D-D1 §2.12 (gate-4 finding 3) — **the production writer of the persisted
    // derived cache.** The §2.8/§2.12 fold is not satisfied by a test-only seam:
    // the boot persists the index it just composed/installed under the store's own
    // `epoch` (the validation key's corpus term) so the NEXT boot can take the
    // validated `Loaded` path instead of re-embedding the corpus. Best-effort by
    // §2.12's M-5 role split (a cache-write failure costs a rebuild, never the
    // boot); no identity configured (`Absent`) or nothing built ⇒ nothing written
    // (an empty cache would be a false "validated" claim).
    store.persist_boot_derived_cache();
    if let Some(provider) = wired {
        store.set_embedding_provider(provider);
    }
    store.set_engine_state(state);
    // §AUTH §8.3 — **step 14b**: the transport-authentication hand-over and the
    // layer's ONE installation site, between the last state mutation above and the
    // loopback bind below. The five moves are ordered so that no secret byte can
    // reach stdout on a boot that then refuses: generate → validate → wrap →
    // hand-over → bind. Every refusal is ONE stderr line on the fixed marker plus
    // `exit(1)` BEFORE the bind (the `open_store` precedent above), so the process
    // never listens with a secret no consumer holds, no arm writes a second line,
    // and nothing here reads configuration (the bin's closed read set stays five).
    let declared: [u8; 32] = match gnosis::generate_declared_secret() {
        Ok(bytes) => bytes,
        Err(_) => {
            eprintln!("gnosis-server: the transport secret could not be generated");
            std::process::exit(1);
        }
    };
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
        // declaration, and it refuses before the write and the bind all the same.
        Err(_) => {
            eprintln!("gnosis-server: the declared transport secret is unusable");
            std::process::exit(1);
        }
    };
    // The hand-over lands AFTER the wrap succeeded, and still BEFORE the bind: the
    // frame is one labelled line on stdout, once per boot, flushed by the helper.
    // The layer took the token BY VALUE and the token type is deliberately not
    // `Clone` (§7.4 forbids minting a second live copy), so the frame's value is
    // re-derived from the SAME declared bytes through the SAME fallible
    // constructor — one secret, one encoding site, one frame, no second source.
    let hand_over: gnosis::AuthToken = match gnosis::try_from_declared_bytes(&declared) {
        Ok(token) => token,
        Err(_) => {
            eprintln!("gnosis-server: the declared transport secret is unusable");
            std::process::exit(1);
        }
    };
    if let Err(e) = gnosis::write_secret_line(&mut std::io::stdout(), &hand_over) {
        eprintln!("gnosis-server: the transport secret could not be handed over: {e}");
        std::process::exit(1);
    }
    let addr = format!("127.0.0.1:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("bind loopback 127.0.0.1");
    axum::serve(listener, app).await.expect("serve");
}
