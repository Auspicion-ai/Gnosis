//! The live transport host over the adapter: a thin axum wrapper around the
//! wire dispatcher, so the HTTP surface is exercisable end to end.
//!
//! Scope note: this is the phase-1 host. It binds loopback, dispatches the 22
//! routes through `wire_handle_async` (the landed codecs do every encoding), and
//! serves `text/event-stream` bodies for the SSE routes. Transport auth (the
//! landed per-boot token) and a wired embedding provider are phase-3/2 items.

use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{header, HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use axum::Router;
use gnosis_relate::{wire_handle_async, RelateStore};

#[tokio::main]
async fn main() {
    let store = Arc::new(RelateStore::open_memory(4).expect("adapter open"));
    // §AUTH — the per-boot transport token: generate → validate → wrap →
    // hand-over → bind (the landed order). Every route except
    // `GET /engine/status` requires it; policy authorization stays shell-side.
    let secret = gnosis::generate_declared_secret().expect("OS CSPRNG");
    let token = gnosis::try_from_declared_bytes(&secret).expect("32-byte token");
    let app = Router::new().fallback(any(handler)).with_state(store);
    let app = gnosis::wrap_with_transport_auth(app, token).expect("wrap auth layer");
    let hand_over = gnosis::try_from_declared_bytes(&secret).expect("32-byte token");
    gnosis::write_secret_line(&mut std::io::stdout(), &hand_over).expect("write token line");
    let addr = std::env::var("GNOSIS_RELATE_BIND").unwrap_or_else(|_| "127.0.0.1:7391".into());
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("bind {addr}: {e}"));
    println!("gnosis-relate-server listening on http://{addr}");
    axum::serve(listener, app).await.expect("serve");
}

async fn handler(
    State(store): State<Arc<RelateStore>>,
    method: Method,
    uri: Uri,
    body: Bytes,
) -> Response {
    let path = uri
        .path_and_query()
        .map(|p| p.as_str().to_string())
        .unwrap_or_else(|| uri.path().to_string());
    let body = String::from_utf8_lossy(&body).to_string();
    let out = wire_handle_async(&store, method.as_str(), &path, &body, None).await;
    let status = StatusCode::from_u16(out.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    (
        status,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static(if out.content_type == "text/event-stream" {
                "text/event-stream"
            } else {
                "application/json"
            }),
        )],
        out.body,
    )
        .into_response()
}
