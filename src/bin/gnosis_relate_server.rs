//! The live transport host over the adapter: a thin axum wrapper around the
//! wire dispatcher, so the HTTP surface is exercisable end to end.
//!
//! Scope: it binds loopback, dispatches the 22 routes through
//! `wire_handle_async` (the landed codecs do every encoding), serves
//! `text/event-stream` bodies for the SSE routes, carries the landed per-boot
//! transport token, and wires an optional local embedding provider. Configuration
//! is env-only (no CLI flag, no config file):
//!
//! * `GNOSIS_RELATE_BIND` — the listen address (default `127.0.0.1:7391`)
//! * `GNOSIS_RELATE_STORE_PATH` — durable store path (unset ⇒ in-memory)
//! * `GNOSIS_RELATE_DIM` — embedding width (default 4)
//! * `GNOSIS_RELATE_CHANGE_RETENTION` — retained change rows (0/unset ⇒ unbounded)
//! * `GNOSIS_RELATE_OLLAMA_URL` / `_MODEL` / `_TIMEOUT_MS` — the optional provider

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::State;
use axum::http::{header, HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use axum::Router;
use gnosis::relate::{change_frame, cursor_frame, wire_handle_async, RelateStore};
use gnosis::{EmbeddingProvider, StoreError};

/// The local Ollama provider (the landed bin's shape): a probe on `/api/tags`
/// and one embed call on `/api/embed`, sharing the lib's bounded client.
struct OllamaProvider {
    base_url: String,
    model: String,
    client: reqwest::Client,
}

impl OllamaProvider {
    fn from_env() -> Option<Self> {
        let base_url = std::env::var("GNOSIS_RELATE_OLLAMA_URL").ok()?;
        let model = std::env::var("GNOSIS_RELATE_OLLAMA_MODEL")
            .unwrap_or_else(|_| "nomic-embed-text".to_string());
        let raw = std::env::var("GNOSIS_RELATE_OLLAMA_TIMEOUT_MS").ok();
        let timeout = gnosis::resolve_provider_timeout(raw.as_deref());
        Some(Self {
            base_url,
            model,
            client: gnosis::provider_client(timeout),
        })
    }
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

struct AppState {
    store: Arc<RelateStore>,
    provider: Option<Arc<dyn EmbeddingProvider>>,
}

#[tokio::main]
async fn main() {
    let dim = std::env::var("GNOSIS_RELATE_DIM")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4);
    // D-2's durability axis: a store path selects relate's durable format
    // (`durable`); unset stays byte-identical in-memory (`in-memory`).
    let store = match std::env::var("GNOSIS_RELATE_STORE_PATH").ok() {
        Some(path) => RelateStore::open_path(&path, dim).expect("adapter open (durable)"),
        None => RelateStore::open_memory(dim).expect("adapter open"),
    };
    // The retained change window (unbounded when unset); a cursor below the
    // floor is answered `resync_required`.
    if let Some(n) = std::env::var("GNOSIS_RELATE_CHANGE_RETENTION")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
    {
        store.set_change_retention(n);
    }
    let store = Arc::new(store);
    // Optional local provider (D2). A configured provider stays WIRED (the
    // landed capability semantics: `embedding` reports the wired capability, not
    // live reachability); an unreachable one flips the status to `Degraded` with
    // the landed `lastError`, and the vector leg stays unusable. No provider
    // configured is `Unavailable` (nothing to degrade).
    let provider: Option<Arc<dyn EmbeddingProvider>> = match OllamaProvider::from_env() {
        Some(p) => {
            let reachable = p.is_available().await;
            if !reachable {
                eprintln!(
                    "gnosis-relate-server: provider configured but unreachable; reporting Degraded"
                );
                store.set_status_degraded(true);
            }
            Some(Arc::new(p))
        }
        None => None,
    };
    // §AUTH — the per-boot transport token: generate → validate → wrap →
    // hand-over → bind (the landed order). Every route except
    // `GET /engine/status` requires it; policy authorization stays shell-side.
    let secret = gnosis::generate_declared_secret().expect("OS CSPRNG");
    let token = gnosis::try_from_declared_bytes(&secret).expect("32-byte token");
    let app = Router::new()
        .fallback(any(handler))
        .with_state(Arc::new(AppState { store, provider }));
    let app = gnosis::wrap_with_transport_auth(app, token).expect("wrap auth layer");
    let hand_over = gnosis::try_from_declared_bytes(&secret).expect("32-byte token");
    gnosis::write_secret_line(&mut std::io::stdout(), &hand_over).expect("write token line");
    let addr = std::env::var("GNOSIS_RELATE_BIND").unwrap_or_else(|_| "127.0.0.1:7391".into());
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("bind {addr}: {e}"));
    let bound = listener.local_addr().map(|a| a.to_string()).unwrap_or(addr);
    println!("gnosis-relate-server listening on http://{bound}");
    axum::serve(listener, app).await.expect("serve");
}

async fn handler(
    State(state): State<Arc<AppState>>,
    method: Method,
    uri: Uri,
    body: Bytes,
) -> Response {
    let path = uri
        .path_and_query()
        .map(|p| p.as_str().to_string())
        .unwrap_or_else(|| uri.path().to_string());
    // `GET /changes` is a SUBSCRIPTION: the retained window is framed on
    // connect and the connection stays open, polling the adapter's tail. The
    // library's wire handler returns the retained window and closes (that is
    // what in-process tests consume); the transport owns the live loop.
    if method == Method::GET && uri.path() == "/changes" {
        return changes_feed(state.store.clone(), uri.query().unwrap_or(""));
    }
    let body = String::from_utf8_lossy(&body).to_string();
    let out = wire_handle_async(
        &state.store,
        method.as_str(),
        &path,
        &body,
        state.provider.as_deref(),
    )
    .await;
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

/// §3.10's bounded poll interval (the landed value): a committed change reaches
/// an open subscription within this bound. A caught-up subscription costs one
/// atomic load per interval; the tail scan runs only when the epoch moved.
const CHANGES_FEED_POLL: std::time::Duration = std::time::Duration::from_millis(100);

/// `GET /changes` as a subscription: cursor-first frame, then one `change` frame
/// per retained (and subsequently committed) entry, in commit order. An explicit
/// `since` below the retention floor is the pinned 400 `resync_required`; an
/// absent `since` resumes from the floor (the landed connect behaviour).
fn changes_feed(store: std::sync::Arc<RelateStore>, query: &str) -> Response {
    let floor = store.retention_floor();
    let presented = query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == "since").then(|| v.parse::<u64>().unwrap_or(0))
    });
    let start = match presented {
        Some(s) if s < floor => {
            return (
                StatusCode::BAD_REQUEST,
                [(header::CONTENT_TYPE, "application/json")],
                r#"{"code":"resync_required","message":"the cursor precedes the retained window"}"#,
            )
                .into_response();
        }
        Some(s) => s,
        None => floor,
    };
    let cursor = store.change_cursor().unwrap_or(0);
    let mut head = cursor_frame(cursor);
    let mut last = start;
    if let Ok(rows) = store.changes_since(start) {
        for row in rows {
            last = last.max(row.seq);
            head.push_str(&change_frame(&row));
        }
    }
    let stream = futures::stream::unfold(
        (store, last, Some(Bytes::from(head))),
        |(store, mut last, pending)| async move {
            if let Some(bytes) = pending {
                return Some((
                    Ok::<_, std::convert::Infallible>(bytes),
                    (store, last, None),
                ));
            }
            // No keep-alive, no coalescing, no `done`: idle writes nothing and
            // the next committed entry becomes the next frame.
            loop {
                tokio::time::sleep(CHANGES_FEED_POLL).await;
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
                    return Some((Ok(Bytes::from(body)), (store, last, None)));
                }
            }
        },
    );
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/event-stream")
        .body(Body::from_stream(stream))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}
