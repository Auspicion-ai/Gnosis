//! **BLIND GREENS** for **`SSE-RESPONSE-SURFACE`** — the `/rag/stream` SSE
//! media-type drift closure's two spawned-bin cells.
//!
//! Contract: **`docs/specs/sse-response-surface.md`** §7.1 (the two cells' home —
//! the recommended name is taken), §7.4 (the assertion semantics each cell must
//! carry), §4.1/§4.2/§4.3/§4.4 (the behaviour, the fail states and the
//! constructible equalities), §4.5/§4.6 (the `Transport` pointer and the pattern
//! choice), §7.5 (the copied instruments' homes).
//!
//! **Two functions, one target, two spawns:**
//!
//! 1. `sseg01_stub_provider_200_carries_the_pinned_media_type_and_frames` — the
//!    `200` observation on a **hermetic STUB-PROVIDER spawn**, driving **both**
//!    probes the spec pins on ONE spawn: **S-1** (`?query=hello&mode=flat`) and
//!    **S-2** (`?query=hello&mode=vector`), where the stub's embed leg is delayed
//!    past the boot's bound so the `Err` is framed inside the open `200`.
//! 2. `sseg02_provider_free_pre_stream_carries_the_pinned_media_type` — the
//!    pre-stream `StoreError` observation on a **PROVIDER-FREE spawn**, driving
//!    **four request shapes** — `?query=hello` (503), bare `/rag/stream` (400),
//!    `?query=hello&topK=0` (400) and `?query=hello&mode=bogus` (400 — `F-4m`, the
//!    mode-400 renderer's own wire cell, a **preserved-GREEN** guard) — plus the
//!    **two negative controls** (`/changes` with the token and no query; a
//!    token-less `/rag/stream`) and the pointer witness's source-text half.
//!
//! # Why this is a NEW target and not a battery row
//!
//! `autg26` asserts the live battery carries **SEVEN** rows and `a2g23` asserts the
//! main table's starts are exactly `R-L5`…`R-L10` **and** `total == 7`; a new live
//! row would redden both (§1.2 row 3, §7.1). The `503` cell the unit owns is
//! re-derived in place in `tests/blind_auth_transport_greens.rs`'s `autg34`
//! (§6.3 R-1/R-1a/R-2), not duplicated here.
//!
//! # Copied instruments (§7.1/§7.5 — each `tests/*.rs` file is its own crate)
//!
//! This target carries its own private copies of the **single-value header reader**
//! (one entry per header LINE, so a duplicate `content-type` is observable), the
//! **chunked de-framer**, the **comment stripper**, the **hermetic Ollama stub**
//! (with its `embed_calls()` counter) and the **spawn helper**. The originals in
//! `tests/props_auth.rs`, `tests/blind_auth_transport_greens.rs` and
//! `tests/blind_u6_vector_index_freshness_greens.rs` are untouched. The
//! **tokenizer** the source-text cell reads is the NEW target-local helper the spec
//! requires (§7.5's last row) — the stripper is explicitly not a lexer.
//!
//! # The two instrument traps (§7.2) — both avoided
//!
//! No `.len()`-shaped count of `route_bijection()`/`ENGINE_ENDPOINTS` (neither
//! class name occurs in this file), and no new configuration read in the bin. This
//! target's own environment use is **nil**: the copied spawn helper spawns the child
//! with an explicit environment (`Command::env_remove` for the provider vars, the U6
//! knob and the store path, then `extra` applied) and takes the child's stderr as
//! **`Stdio::null()`** — it writes **no stderr temp file**, so this target carries no
//! `std::env::` call at all. (The landed helper's `std::env::temp_dir()` use is not
//! copied; had it been, it too would be covered by no sweep, because no sweep in the
//! tree walks `tests/` for environment reads.)
//!
//! # Each cell reports its WHOLE red set
//!
//! Both cells collect their counterexamples (bounded at 5) instead of panicking on
//! the first failing term, so ONE run names every failing term AND demonstrates
//! that the later cells still run — which is what makes the preserved-GREEN cells
//! (`F-4m`, both negative controls, the pointer witness) observable at red stage
//! rather than merely claimed.
//!
//! # RED stage (this run) — the measured reading
//!
//! Cell 1 is RED on the media-type terms only (the success arm carries **no**
//! `content-type` at all today; the statuses and frame sequences hold). Cell 2 is
//! RED on the three counted `C-2` states (`text/plain; charset=utf-8`), while its
//! `F-4m` cell, both negative controls and the pointer witness are **GREEN today**
//! — `F-4m`'s header is set at `src/bin/gnosis_server.rs:128`.

use std::io::{BufRead, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use gnosis::store::{
    QueryMode, RagChunk, RagResult, RagTrace, Source, StoreError, TraceDescriptor,
};
use gnosis::wire::sse::encode_event;

/// The live bin (`CARGO_BIN_EXE_gnosis-server`).
const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");

/// The hand-over frame's fixed prefix (§AUTH §3.3).
const AUTH_FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// The pin this unit closes.
const PINNED_MEDIA_TYPE: &str = "text/event-stream";

/// The literal as a TOKEN is read (quotes included).
const PINNED_LITERAL_TOKEN: &str = "\"text/event-stream\"";

/// §4.4 term 2's PRINTED S-1 frame 1 — the exact string the pinned
/// `GET /rag/stream?query=hello&mode=flat` probe produces on the hermetic empty
/// store (§4.4 term 2's term table: `query` echoed, empty store, `engine` the
/// literal, `top_k` 10, `mode` Flat, `source` Local, `blocked_by` **present and
/// `null`**, keys in declaration order).
const S1_RESULT_FRAME: &str = "event: result\ndata: {\"type\":\"result\",\"result\":{\"query\":\"hello\",\"results\":[],\"engine\":\"gnosis\",\"citations\":[],\"trace\":{\"Flat\":{\"mode\":\"Flat\",\"engine\":\"gnosis\",\"top_k\":10,\"source\":\"Local\"}},\"blocked_by\":null}}\n\n";

/// Frame 2 of both probes.
const DONE_FRAME: &str = "event: done\ndata: {\"type\":\"done\"}\n\n";

/// §4.1's closed three-label family.
const FRAME_LABELS: [&str; 3] = ["result", "done", "error"];

/// The provider knob the S-2 probe needs: the embed leg must be delayed past it.
const EMBED_BOUND_MS: &str = "150";

/// The stub's `/api/embed` delay — well past `EMBED_BOUND_MS`.
const EMBED_DELAY_MS: u64 = 600;

/// The driver's socket read timeout: the `200` frame stream's steady state writes
/// no further frame, so the driver stops at its own timeout (§7.4's harness note),
/// sized well above `EMBED_BOUND_MS`.
const READ_TIMEOUT_MS: u64 = 800;

// ===========================================================================
// §7.5's copied source-text instrument: the comment stripper, plus the NEW
// target-local tokenizer (§7.5's last row)
// ===========================================================================

fn repo_path(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)
}

fn read_rel(rel: &str) -> String {
    let p = repo_path(rel);
    std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("the witness's subject is readable at {}: {e}", p.display()))
}

/// Rust source with line and block comments removed (the house instrument). The
/// disclosed spelling hazard stands: it deletes a `//` or `/* */` run anywhere, and
/// the inverse reading is safe (it can only remove text), so a literal it deletes
/// was inside a comment in every case this cell relies on.
fn strip_comments(src: &str) -> String {
    let b = src.as_bytes();
    let mut kept: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'/' && i + 1 < b.len() && b[i + 1] == b'/' {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if b[i] == b'/' && i + 1 < b.len() && b[i + 1] == b'*' {
            i += 2;
            while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(b.len());
        } else {
            kept.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&kept).to_string()
}

/// The byte index just past the string literal opening at `i`, escapes handled.
fn skip_string(src: &str, i: usize) -> usize {
    let b = src.as_bytes();
    let mut j = i + 1;
    while j < b.len() {
        if b[j] == b'\\' {
            j += 2;
            continue;
        }
        if b[j] == b'"' {
            return j + 1;
        }
        j += 1;
    }
    b.len()
}

/// The index of the `}` closing the `{` at `open`, string literals skipped (so a
/// `"{}"`-carrying message cannot unbalance the match), or `None`.
fn brace_close(src: &str, open: usize) -> Option<usize> {
    let b = src.as_bytes();
    let mut depth = 0i32;
    let mut i = open;
    while i < b.len() {
        match b[i] {
            b'"' => i = skip_string(src, i),
            b'{' => {
                depth += 1;
                i += 1;
            }
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    None
}

/// §4.5 item 4's **arm-scoped** region reader. For the pointer's witness the arm is
/// **BRACE-LESS** (`QueryDecodeError::Transport(e) => decode_error_response(&e)` at
/// `src/bin/gnosis_server.rs:121`), so a literal brace-match run from the arm would
/// swallow the sibling `Validation` arm's literal at `:128` — the exclusion the same
/// clause states. **The region for a brace-less arm is THE ARM'S OWN EXPRESSION
/// TEXT**: from the arm's `=>` up to (and excluding) the `,` that ends it inside its
/// `match`. A braced arm keeps the brace-matched-body spelling; the two spellings
/// are one rule ("the arm's own text only").
fn arm_region(region: &str, head: &str) -> String {
    let Some(at) = region.find(head) else {
        return String::new();
    };
    let Some(arrow) = region[at..].find("=>").map(|i| i + at + 2) else {
        return String::new();
    };
    let rest = region[arrow..].trim_start();
    if rest.starts_with('{') {
        let open = region.len() - rest.len();
        let Some(close) = brace_close(region, open) else {
            return String::new();
        };
        return region[open..=close].to_string();
    }
    // Brace-less: up to the `,` that ends the arm inside its `match`.
    let b = region.as_bytes();
    let mut depth = 0i32;
    let mut i = arrow;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i = skip_string(region, i);
                continue;
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 => break,
            _ => {}
        }
        i += 1;
    }
    region[arrow..i].trim().to_string()
}

/// The item region's text: from a head that names the item through its
/// brace-matched body (the anchor step of §5.1 limb 2 item 2, applied here to the
/// sibling function that OWNS the `Transport` arm).
fn item_region(src: &str, head: &str) -> String {
    let Some(at) = src.find(head) else {
        return String::new();
    };
    let Some(open) = src[at..].find('{').map(|i| i + at) else {
        return String::new();
    };
    let Some(close) = brace_close(src, open) else {
        return String::new();
    };
    src[at..=close].to_string()
}

/// §4.5 item 4 (a) / §7.4's last row: the pointer witness's **positive form** — the
/// shared JSON renderer's call is present in the arm's own region. **ONE reader for
/// the live probe and for the fixture controls below**, so the counter-controls
/// exercise the very term the live cell asserts: an assertion about a local
/// constant's own text would be true under every implementation, which is the defect
/// this reader closes.
const POINTER_RENDERER_CALL: &str = "decode_error_response(&e)";

fn pointer_positive_form(region: &str) -> bool {
    region.contains(POINTER_RENDERER_CALL)
}

/// Run a fixture through **the same reader the live pointer witness uses** —
/// `strip_comments` → `item_region` (the owning fn's item) → `arm_region` (the
/// `Transport(e)` arm's own text) — so a fixture's grading cannot differ from the
/// live check's.
fn pointer_fixture_region(src: &str) -> String {
    let stripped = strip_comments(src);
    arm_region(
        &item_region(&stripped, "fn sse_decode_error_response("),
        "QueryDecodeError::Transport(e) =>",
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Str(String),
    Ident(String),
    Punct(char),
    HeaderCall,
}

/// §7.5's LAST row — the NEW target-local tokenizer. A string literal is ONE token
/// (quotes and contents, raw and escaped forms handled) and `.header(` is ONE
/// indexable token, because the witness's terms are token terms and the stripper is
/// explicitly NOT a lexer.
fn tokenize(src: &str) -> Vec<Tok> {
    let b = src.as_bytes();
    let mut raw: Vec<Tok> = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i] as char;
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '"' {
            let end = skip_string(src, i);
            raw.push(Tok::Str(src[i..end].to_string()));
            i = end;
            continue;
        }
        if c == 'r' && (i == 0 || !is_ident_byte(b[i - 1])) {
            let mut j = i + 1;
            let mut hashes = 0usize;
            while b.get(j) == Some(&b'#') {
                hashes += 1;
                j += 1;
            }
            if b.get(j) == Some(&b'"') {
                let close = format!("\"{}", "#".repeat(hashes));
                let at = src[j + 1..]
                    .find(&close)
                    .map(|k| j + 1 + k + close.len())
                    .unwrap_or(b.len());
                raw.push(Tok::Str(src[i..at].to_string()));
                i = at;
                continue;
            }
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < b.len() && is_ident_byte(b[i]) {
                i += 1;
            }
            raw.push(Tok::Ident(src[start..i].to_string()));
            continue;
        }
        raw.push(Tok::Punct(c));
        i += 1;
    }
    let mut merged: Vec<Tok> = Vec::with_capacity(raw.len());
    for t in raw {
        if t == Tok::Punct('(')
            && merged.len() >= 2
            && merged[merged.len() - 1] == Tok::Ident("header".to_string())
            && merged[merged.len() - 2] == Tok::Punct('.')
        {
            merged.pop();
            merged.pop();
            merged.push(Tok::HeaderCall);
        } else {
            merged.push(t);
        }
    }
    merged
}

fn is_ident_byte(b: u8) -> bool {
    (b as char).is_ascii_alphanumeric() || b == b'_'
}

fn literal_token_count(toks: &[Tok]) -> usize {
    let literal = Tok::Str(PINNED_LITERAL_TOKEN.to_string());
    toks.iter().filter(|t| **t == literal).count()
}

// ===========================================================================
// Live instruments (§7.5's copies)
// ===========================================================================

fn free_port() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind an ephemeral loopback port");
    l.local_addr().expect("local addr").port()
}

static AUTH_TOKENS: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());

fn register_token(base: &str, token: &str) {
    AUTH_TOKENS
        .lock()
        .expect("the token registry is not poisoned")
        .push((base.to_string(), token.to_string()));
}

fn token_for(base: &str) -> String {
    AUTH_TOKENS
        .lock()
        .expect("the token registry is not poisoned")
        .iter()
        .rev()
        .find(|(b, _)| b.as_str() == base)
        .map(|(_, t)| t.clone())
        .unwrap_or_else(|| panic!("no hand-over line was read for {base}"))
}

/// The hand-over line is written BEFORE the bind, so reading it first and polling
/// the exempt status route second is race-free.
fn read_hand_over_line(child: &mut Child) -> String {
    let stdout = child
        .stdout
        .take()
        .expect("the child's stdout must be PIPED, not inherited or nulled");
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    loop {
        line.clear();
        let read = reader
            .read_line(&mut line)
            .expect("read the child's stdout");
        assert_ne!(
            read, 0,
            "the child closed stdout before writing its hand-over line"
        );
        if let Some(token) = line.strip_prefix(AUTH_FRAME_PREFIX) {
            return token.trim_end_matches('\n').to_string();
        }
    }
}

/// The spawn helper: the built bin on an ephemeral loopback port with an
/// **explicit** environment — the provider vars, the knob and the store path
/// removed first (hermetic), then `extra` applied — plus the hand-over token read
/// from the child's stdout. **One helper, two spawns**: the provider-free form is
/// this same helper driven with NO `extra`.
struct Spawned {
    child: Child,
    base: String,
}

impl Spawned {
    async fn start(extra: &[(&str, &str)]) -> Self {
        let port = free_port();
        let mut cmd = Command::new(SERVER_BIN);
        cmd.arg("--port")
            .arg(port.to_string())
            .env_remove("GNOSIS_SERVER_OLLAMA_URL")
            .env_remove("GNOSIS_SERVER_OLLAMA_MODEL")
            .env_remove("GNOSIS_SERVER_OLLAMA_TIMEOUT_MS")
            .env_remove("GNOSIS_SERVER_STORE_PATH")
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        for (k, v) in extra {
            cmd.env(k, v);
        }
        #[allow(clippy::zombie_processes)]
        let mut child = cmd.spawn().expect("spawn gnosis-server");
        let base = format!("http://127.0.0.1:{port}");
        let token = read_hand_over_line(&mut child);
        register_token(&base, &token);
        let spawned = Self { child, base };
        for _ in 0..200 {
            if let Ok(r) = try_request(port, "GET", "/engine/status", &[], None) {
                if r.status == 200 {
                    return spawned;
                }
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("gnosis-server never became ready on 127.0.0.1:{port}");
    }

    fn port(&self) -> u16 {
        self.base
            .rsplit(':')
            .next()
            .and_then(|p| p.parse().ok())
            .expect("the spawn's base URL carries its port")
    }

    fn get(&self, path: &str) -> Resp {
        let auth = (
            "Authorization".to_string(),
            format!("Bearer {}", token_for(&self.base)),
        );
        req(self.port(), "GET", path, std::slice::from_ref(&auth))
    }

    /// With NO `Authorization` header — the token-less negative control.
    fn get_token_less(&self, path: &str) -> Resp {
        req(self.port(), "GET", path, &[])
    }
}

impl Drop for Spawned {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The hermetic Ollama-compatible loopback stub with configurable delays and an
/// embed-call counter. The counter increments inside the stub's own thread for
/// every `/api/embed` hit, which is what makes the S-1 probe's **absolute** `== 0`
/// reading meaningful rather than a delta over an unknown baseline.
struct Stub {
    port: u16,
    stop: Arc<AtomicBool>,
    embed_calls: Arc<AtomicUsize>,
}

impl Stub {
    fn start(tags_delay: Duration, embed_delay: Duration) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("stub bind");
        let port = listener.local_addr().expect("stub addr").port();
        listener.set_nonblocking(true).expect("nonblocking");
        let stop = Arc::new(AtomicBool::new(false));
        let embed_calls = Arc::new(AtomicUsize::new(0));
        let stop_t = Arc::clone(&stop);
        let calls_t = Arc::clone(&embed_calls);
        std::thread::spawn(move || {
            while !stop_t.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let calls = Arc::clone(&calls_t);
                        std::thread::spawn(move || {
                            let _ = serve_stub(stream, tags_delay, embed_delay, calls);
                        });
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            port,
            stop,
            embed_calls,
        }
    }

    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn embed_calls(&self) -> usize {
        self.embed_calls.load(Ordering::SeqCst)
    }
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
    }
}

fn serve_stub(
    mut stream: TcpStream,
    tags_delay: Duration,
    embed_delay: Duration,
    embed_calls: Arc<AtomicUsize>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            return Ok(());
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
    }
    let head_end = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|p| p + 4)
        .unwrap_or(buf.len());
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let path = head
        .lines()
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .unwrap_or("/")
        .to_string();
    let body = if path.contains("/api/tags") {
        std::thread::sleep(tags_delay);
        r#"{"models":[{"name":"stub:latest","model":"stub:latest"}]}"#.to_string()
    } else if path.contains("/api/embed") {
        embed_calls.fetch_add(1, Ordering::SeqCst);
        // U13b / C-6 — a **text-derived 4-coordinate** vector, never a constant.
        // The in-memory boot opens at `BOOT_FALLBACK_DIM = 4`, so this stub is a
        // width-correct, discriminating provider; the WIRED-BUT-UNUSABLE class
        // R-3 refuses is no longer the premise of any SSE cell. The cell's own
        // assertions (media type, frames, the absolute zero-embed counter) are
        // unchanged because the capability probe runs only on the durable boot.
        let content_length = head
            .lines()
            .find_map(|l| {
                let lower = l.to_ascii_lowercase();
                lower
                    .strip_prefix("content-length:")
                    .and_then(|n| n.trim().parse::<usize>().ok())
            })
            .unwrap_or(0);
        let mut req_body = buf[head_end..].to_vec();
        while req_body.len() < content_length {
            let n = stream.read(&mut chunk)?;
            if n == 0 {
                break;
            }
            req_body.extend_from_slice(&chunk[..n]);
        }
        let text = serde_json::from_slice::<serde_json::Value>(&req_body)
            .ok()
            .and_then(|v| v.get("input").and_then(|i| i.as_str()).map(str::to_string))
            .unwrap_or_default();
        std::thread::sleep(embed_delay);
        let axis = text.bytes().fold(0usize, |a, b| a.wrapping_add(b as usize)) % 4;
        let mut v = [0.0f64; 4];
        v[axis] = 1.0;
        format!(
            r#"{{"embedding":[{},{},{},{}],"embeddings":[[{},{},{},{}]]}}"#,
            v[0], v[1], v[2], v[3], v[0], v[1], v[2], v[3]
        )
    } else {
        "{}".to_string()
    };
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    stream.write_all(resp.as_bytes())?;
    stream.flush()
}

// ---------------------------------------------------------------------------
// The raw HTTP driver. TWO properties the terms rely on: (i) ONE entry per header
// LINE (so a duplicate `content-type` is observable and counted); (ii) de-chunking
// BEFORE the frames are read.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Resp {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Resp {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// The single-value reader: a case-insensitive COUNT of one header name, one
    /// entry per header LINE. A reader that collapsed duplicates into a map would
    /// fail the `exactly once` term silently and is a wrong instrument.
    fn header_count(&self, name: &str) -> usize {
        self.headers
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case(name))
            .count()
    }

    fn body_string(&self) -> String {
        String::from_utf8_lossy(&self.body).to_string()
    }

    fn content_type(&self) -> Option<String> {
        self.header("content-type").map(str::to_string)
    }
}

/// HTTP/1.1 chunked de-framing, tolerant of a truncated final chunk and the
/// identity on a length-delimited body (the copied instrument). The identity branch
/// is taken ONLY when the first size line is not a hex chunk size — i.e. when the
/// bytes were never chunked; an OPEN stream's final chunk is truncated (its
/// terminator never arrives), and returning the raw input there would hand the
/// caller chunk framing and tear the last frame.
fn dechunk(bytes: &[u8]) -> Vec<u8> {
    let mut rest = bytes;
    let mut out: Vec<u8> = Vec::new();
    loop {
        let Some(eol) = rest.windows(2).position(|w| w == b"\r\n") else {
            return if out.is_empty() { bytes.to_vec() } else { out };
        };
        let Ok(size) = usize::from_str_radix(String::from_utf8_lossy(&rest[..eol]).trim(), 16)
        else {
            return if out.is_empty() { bytes.to_vec() } else { out };
        };
        if size == 0 {
            break;
        }
        let start = eol + 2;
        if start >= rest.len() {
            break;
        }
        let end = (start + size).min(rest.len());
        out.extend_from_slice(&rest[start..end]);
        if end < start + size {
            break;
        }
        rest = &rest[end..];
        if rest.starts_with(b"\r\n") {
            rest = &rest[2..];
        }
    }
    out
}

fn try_request(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(String, String)],
    body: Option<&[u8]>,
) -> std::io::Result<Resp> {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(20))?;
    stream.set_write_timeout(Some(Duration::from_secs(20)))?;
    stream.set_read_timeout(Some(Duration::from_millis(READ_TIMEOUT_MS)))?;
    let mut req =
        format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n");
    for (k, v) in headers {
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    if let Some(b) = body {
        req.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            b.len()
        ));
    }
    req.push_str("\r\n");
    stream.write_all(req.as_bytes())?;
    if let Some(b) = body {
        stream.write_all(b)?;
    }
    stream.flush()?;

    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 8192];
    let head_end = loop {
        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break p + 4;
        }
        match stream.read(&mut chunk) {
            Ok(0) => break buf.len(),
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() > (1 << 20) {
                    break buf.len();
                }
            }
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                break buf.len()
            }
            Err(e) => return Err(e),
        }
    };
    if head_end == 0 || !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        return Ok(Resp {
            status: 0,
            headers: Vec::new(),
            body: Vec::new(),
        });
    }
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect();
    let content_length = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.parse::<usize>().ok());
    let chunked = headers
        .iter()
        .any(|(k, v)| k.eq_ignore_ascii_case("transfer-encoding") && v.contains("chunked"));

    let mut rest: Vec<u8> = buf[head_end..].to_vec();
    if let Some(len) = content_length {
        while rest.len() < len {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => rest.extend_from_slice(&chunk[..n]),
                Err(_) => break,
            }
        }
        rest.truncate(len);
    } else if chunked {
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => rest.extend_from_slice(&chunk[..n]),
                Err(_) => break,
            }
        }
        rest = dechunk(&rest);
    } else {
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => rest.extend_from_slice(&chunk[..n]),
                Err(_) => break,
            }
        }
    }
    Ok(Resp {
        status,
        headers,
        body: rest,
    })
}

fn req(port: u16, method: &str, path: &str, headers: &[(String, String)]) -> Resp {
    try_request(port, method, path, headers, None)
        .unwrap_or_else(|e| panic!("{method} {path} on 127.0.0.1:{port} failed: {e}"))
}

// ===========================================================================
// §4.4 term 2's constructible equalities
// ===========================================================================

/// The `StoreError` each pre-stream probe produces (§4.4 term 2's per-probe pin;
/// the `mode` token's constructor message is `resolve_query_mode`'s, pinned in
/// §4.4 term 2's `F-4m` bullet).
fn probe_store_error(probe: &str) -> StoreError {
    match probe {
        "?query=hello" => StoreError::EngineUnavailable,
        "" => StoreError::ValidationError("query must be non-empty".into()),
        "?query=hello&topK=0" => StoreError::ValidationError("topK must be in 1..=50".into()),
        "?query=hello&mode=bogus" => StoreError::ValidationError(
            "mode must be flat, graph, vector, or hybrid (got \"bogus\")".into(),
        ),
        other => panic!("no pinned StoreError for the probe `{other}`"),
    }
}

/// §4.4 term 2's PRINTED S-1 payload, assembled term by term.
fn s1_printed_result() -> RagResult {
    RagResult {
        query: "hello".to_string(),
        results: Vec::new(),
        engine: "gnosis".to_string(),
        citations: Vec::new(),
        trace: RagTrace::Flat(TraceDescriptor {
            mode: QueryMode::Flat,
            engine: "gnosis".to_string(),
            top_k: 10,
            source: Source::Local,
        }),
        blocked_by: None,
    }
}

/// The frames a de-framed body carries: each `event:` label plus each frame's whole
/// text, in order.
fn frames(body: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = body;
    while !rest.is_empty() {
        let Some(at) = rest.find("event: ") else {
            break;
        };
        rest = &rest[at..];
        let end = rest.find("\n\n").map(|e| e + 2).unwrap_or(rest.len());
        let frame = rest[..end].to_string();
        let label = frame
            .strip_prefix("event: ")
            .and_then(|l| l.split('\n').next())
            .unwrap_or("")
            .to_string();
        out.push((label, frame));
        rest = &rest[end..];
    }
    out
}

/// The `code` term of a frame's `data:` JSON.
fn frame_code(frame: &str) -> Option<String> {
    frame
        .split("data: ")
        .nth(1)
        .and_then(|d| serde_json::from_str::<serde_json::Value>(d.trim()).ok())
        .and_then(|v| v["code"].as_str().map(str::to_string))
}

/// The `stop-after-5` discipline, in this target's own form: a counterexample is
/// recorded rather than thrown, so a cell reports **every** failing term at once.
/// The spec's red-set report needs the whole set, and a `panic!` on the first term
/// would hide the cells that are already GREEN.
macro_rules! push_cex {
    ($cexes:expr, $($arg:tt)*) => {
        if $cexes.len() < 5 {
            $cexes.push(format!($($arg)*));
        }
    };
}

// ===========================================================================
// The cells' two checking helpers
// ===========================================================================

/// Every failing term of the `C-1` observation (both probes): status `200`, the
/// head's `content-type` **exactly once** and **equal** to the pinned value, the
/// frame sequence `[result, done]` (S-1) / `[error, done]` (S-2), each label from
/// the closed family, each frame's bytes equal to §4.4 term 2's `encode_event`
/// output, and both bodies non-empty.
fn c1_failures(s1: &Resp, s2: &Resp) -> Vec<String> {
    let mut c: Vec<String> = Vec::new();
    let s1_body = s1.body_string();
    let s2_body = s2.body_string();

    for (state, r, body, want_labels) in [
        ("S-1", s1, &s1_body, vec!["result", "done"]),
        ("S-2", s2, &s2_body, vec!["error", "done"]),
    ] {
        if r.status != 200 {
            push_cex!(
                c,
                "§4.1 ({state}): status must be 200 (S-2's `Err` is framed INSIDE the open 200, never the pre-stream arm); observed {} (content-type {:?}, body {body:?})",
                r.status,
                r.content_type()
            );
        }
        if r.header_count("content-type") != 1 {
            push_cex!(
                c,
                "§4.1 term 2 ({state}): the head must carry EXACTLY ONE `content-type` field (a duplicate pair FAILS); observed {} (head {:?})",
                r.header_count("content-type"),
                r.headers
            );
        }
        if r.content_type().as_deref() != Some(PINNED_MEDIA_TYPE) {
            push_cex!(
                c,
                "§4.1 term 2 ({state}): `content-type` must EQUAL `{PINNED_MEDIA_TYPE}` exactly — no `charset`, no `contains`; observed {:?} (head {:?})",
                r.content_type(),
                r.headers
            );
        }
        let fr = frames(body);
        let labels: Vec<&str> = fr.iter().map(|(l, _)| l.as_str()).collect();
        if labels != want_labels {
            push_cex!(
                c,
                "§4.1 term 3 ({state}): the de-chunked body must de-frame as EXACTLY {want_labels:?} (an arm that sets the header but drops or reorders a frame FAILS); observed {labels:?} (body {body:?})"
            );
        }
        for (label, _) in &fr {
            if !FRAME_LABELS.contains(&label.as_str()) {
                push_cex!(
                    c,
                    "§4.1 term 3 ({state}): every `event:` label must be drawn from the closed three-label family {FRAME_LABELS:?}; observed `{label}`"
                );
            }
        }
        if body.is_empty() {
            push_cex!(
                c,
                "§4.1 term 3 ({state}): the de-chunked body must be NON-EMPTY"
            );
        }
    }

    // §4.4 term 2's content equalities, per state.
    let want_s1 = encode_event(&RagChunk::Result(s1_printed_result()));
    if want_s1 != S1_RESULT_FRAME {
        push_cex!(
            c,
            "§4.4 term 2: `encode_event`'s S-1 payload must be the frame string PRINTED in the contract (a serde key-order or spelling move fails on a printed LITERAL); observed {want_s1:?}"
        );
    }
    let s1_frames = frames(&s1_body);
    match s1_frames.first() {
        Some((_, f)) if *f == want_s1 => {}
        other => push_cex!(
            c,
            "§4.4 term 2 (S-1): frame 1 must EQUAL `encode_event(&RagChunk::Result(<the PRINTED payload>))`; observed {other:?}"
        ),
    }
    match s1_frames.get(1) {
        Some((_, f)) if *f == DONE_FRAME => {}
        other => push_cex!(
            c,
            "§4.1 term 3 (S-1): frame 2 must be the `done` frame; observed {other:?}"
        ),
    }

    let want_s2 = encode_event(&RagChunk::Error(StoreError::EmbeddingUnavailable));
    let s2_frames = frames(&s2_body);
    match s2_frames.first() {
        Some((_, f)) if *f == want_s2 => {}
        other => push_cex!(
            c,
            "§4.4 term 2 (S-2): frame 1 must EQUAL `encode_event(&RagChunk::Error(StoreError::EmbeddingUnavailable))`; observed {other:?}"
        ),
    }
    if let Some((_, f)) = s2_frames.first() {
        if frame_code(f).as_deref() != Some("embedding_unavailable") {
            push_cex!(
                c,
                "§4.1 S-2's row: the `error` frame's `code` must be `embedding_unavailable`; observed {:?}",
                frame_code(f)
            );
        }
    }
    match s2_frames.get(1) {
        Some((_, f)) if *f == DONE_FRAME => {}
        other => push_cex!(
            c,
            "§4.1 term 3 (S-2): frame 2 must be the `done` frame; observed {other:?}"
        ),
    }
    c
}

/// Every failing term of ONE pre-stream shape: status, the head's `content-type`
/// **exactly once** and **equal** to the pinned value, exactly one `error` frame,
/// that frame's `code`, and the §4.4 term 2 constructible equality.
fn c2_shape_failures(
    probe: &str,
    state: &str,
    want_status: u16,
    want_code: &str,
    r: &Resp,
) -> Vec<String> {
    let mut c: Vec<String> = Vec::new();
    let body = r.body_string();
    if r.status != want_status {
        push_cex!(
            c,
            "§4.2/§4.3 ({state} `/rag/stream{probe}`): status must be {want_status}; observed {} (content-type {:?}, body {body:?})",
            r.status,
            r.content_type()
        );
    }
    if r.header_count("content-type") != 1 {
        push_cex!(
            c,
            "§4.2 term 2 ({state}): exactly ONE `content-type` field; observed {} (head {:?})",
            r.header_count("content-type"),
            r.headers
        );
    }
    if r.content_type().as_deref() != Some(PINNED_MEDIA_TYPE) {
        push_cex!(
            c,
            "§4.2 term 2 ({state} `/rag/stream{probe}`): `content-type` must EQUAL `{PINNED_MEDIA_TYPE}` exactly — no `charset`; observed {:?}",
            r.content_type()
        );
    }
    let fr = frames(&body);
    let labels: Vec<&str> = fr.iter().map(|(l, _)| l.as_str()).collect();
    if labels != vec!["error"] {
        push_cex!(
            c,
            "§4.2 term 3 / §4.2 F-4m ({state}): the body is exactly ONE `error` frame (the pre-stream renderer's response is a single frame, not a stream, and the body closes after it); observed {labels:?} (body {body:?})"
        );
    }
    if let Some((_, f)) = fr.first() {
        if frame_code(f).as_deref() != Some(want_code) {
            push_cex!(
                c,
                "§4.2 term 3 ({state}): the frame's `code` must be `{want_code}`; observed {:?}",
                frame_code(f)
            );
        }
    }
    let want = encode_event(&RagChunk::Error(probe_store_error(probe)));
    if body != want {
        push_cex!(
            c,
            "§4.2 term 3 / §4.4 term 2 ({state}): the body must EQUAL `encode_event(&RagChunk::Error(<that probe's own StoreError>))`; observed {body:?}, want {want:?}"
        );
    }
    c
}

/// Every failing term of the two negative controls plus the `Transport` pointer's
/// source-text witness (§7.4's last three rows).
fn c2_control_failures(live: &Spawned) -> Vec<String> {
    let mut c: Vec<String> = Vec::new();

    // `/changes` — the request shape is PINNED: the token and NO query string.
    let changes = live.get("/changes");
    let changes_body = changes.body_string();
    if changes.status != 200 {
        push_cex!(
            c,
            "§7.4's `/changes` control: `GET /changes` with the token and NO query string must answer 200; observed {} (body {changes_body:?})",
            changes.status
        );
    }
    if changes.header_count("content-type") != 1
        || changes.content_type().as_deref() != Some(PINNED_MEDIA_TYPE)
    {
        push_cex!(
            c,
            "§7.4's `/changes` control: UNMOVED — `content-type` must stay exactly `{PINNED_MEDIA_TYPE}`, exactly once; observed {:?} (count {}, head {:?})",
            changes.content_type(),
            changes.header_count("content-type"),
            changes.headers
        );
    }
    if !changes_body.starts_with("event: cursor\ndata: ") {
        push_cex!(
            c,
            "§7.4's `/changes` control: the body's FIRST frame must be the cursor frame, so the probe cannot be read as satisfied on the pre-head refusal arm; observed {changes_body:?}"
        );
    }

    // the token-less `401` — the first exact-header assertion of `application/json`.
    let unauth = live.get_token_less("/rag/stream");
    let unauth_body = unauth.body_string();
    if unauth.status != 401 {
        push_cex!(
            c,
            "§4.3 row 4: a token-less `/rag/stream` must answer 401 (it reaches no handler); observed {} (body {unauth_body:?})",
            unauth.status
        );
    }
    if unauth.header_count("content-type") != 1
        || unauth.content_type().as_deref() != Some("application/json")
    {
        push_cex!(
            c,
            "§4.3 row 4 / §7.4: the 401's `content-type` must EQUAL `application/json` exactly, exactly once; observed {:?} (count {}, head {:?})",
            unauth.content_type(),
            unauth.header_count("content-type"),
            unauth.headers
        );
    }
    if unauth_body.contains("data:") {
        push_cex!(
            c,
            "§4.3 row 4: the 401 carries NO frame (no `data:` in the body); observed {unauth_body:?}"
        );
    }

    // the pointer's source-text witness (§4.5 item 4, §7.4's last row).
    let bin = strip_comments(&read_rel("src/bin/gnosis_server.rs"));
    let renderer_item = item_region(&bin, "fn sse_decode_error_response(");
    if renderer_item.is_empty() {
        push_cex!(
            c,
            "§4.5 item 4: the owner function's item region must be locatable by its anchor"
        );
    }
    let transport_arm = arm_region(&renderer_item, "QueryDecodeError::Transport(e) =>");
    if transport_arm.is_empty() {
        push_cex!(
            c,
            "§4.5 item 4: the `Transport(e)` arm's own text must be locatable (for this BRACE-LESS arm the region is the arm's OWN EXPRESSION TEXT, up to the `,` that ends it in its `match`)"
        );
    }
    // (a) POSITIVE first — the absence half alone is non-vacuous only with it, and it
    // is read by the ONE positive-form helper the fixture controls below share.
    if !pointer_positive_form(&transport_arm) {
        push_cex!(
            c,
            "§4.5 item 4 (a): the `Transport(e)` arm's own text must contain the shared JSON renderer's call `decode_error_response(&e)` — a `Transport` arm rewritten to return its own tuple carries no literal it never calls and would pass an absence-only check; observed region {transport_arm:?}"
        );
    }
    // (b) the literal is ABSENT from that arm — and the sibling `Validation` arm's
    // literal is NOT in the region, which is what the brace-less spelling protects.
    if transport_arm.contains("text/event-stream") {
        push_cex!(
            c,
            "§4.5 item 4 (b): the `Transport(e)` arm's own text must carry no SSE media-type spelling at all (the unframeable branch stays `application/json` by two live clauses); observed region {transport_arm:?}"
        );
    }
    // (c) COUNTER-CONTROLS: a comment-only literal, and an own-tuple rewrite, must
    // FAIL the positive form — **run through the same reader the live check uses**
    // (`pointer_fixture_region`) and graded by the same `pointer_positive_form` term.
    // The pair is a POSITIVE CONTROL plus the negative, so the negative's reading is
    // not vacuous: the reader demonstrably reports the call when the arm carries it.
    const COMMENT_ONLY_BODY: &str =
        "QueryDecodeError::Transport(e) => { // text/event-stream\n decode_error_response(&e) }";
    let comment_only = strip_comments(COMMENT_ONLY_BODY);
    if literal_token_count(&tokenize(&comment_only)) != 0
        || !comment_only.contains(POINTER_RENDERER_CALL)
    {
        push_cex!(
            c,
            "§4.5 item 4 (c): a literal inside a COMMENT must be deleted by the stripper and can neither satisfy nor falsify this witness; observed {comment_only:?}"
        );
    }
    // POSITIVE CONTROL — a `Transport` arm whose body IS the shared renderer's call.
    const POINTER_FIXTURE_BIN: &str = "fn sse_decode_error_response(e: QueryDecodeError) -> Response {\n    match e {\n        QueryDecodeError::Transport(e) => decode_error_response(&e),\n        QueryDecodeError::Validation(e) => (StatusCode::BAD_REQUEST, frame).into_response(),\n    }\n}";
    let pointer_fixture = pointer_fixture_region(POINTER_FIXTURE_BIN);
    if pointer_fixture.is_empty() || !pointer_positive_form(&pointer_fixture) {
        push_cex!(
            c,
            "§4.5 item 4 (c) POSITIVE CONTROL: a `Transport` arm whose body IS `decode_error_response(&e)` must HOLD the positive form through the SAME reader the live check uses (`strip_comments` + `item_region` + `arm_region`) — without this reading the negative fixture below could pass vacuously; observed region {pointer_fixture:?}"
        );
    }
    // THE COUNTER-CONTROL of §4.5 item 4 / §7.4's last row: the arm rewritten to
    // return its OWN `(status, [(CONTENT_TYPE, "text/event-stream")], body)` without
    // the shared renderer's call. It carries the literal (checked at the TOKEN level
    // on the RESOLVED region) and MUST fail the positive form.
    const OWN_TUPLE_FIXTURE_BIN: &str = "fn sse_decode_error_response(e: QueryDecodeError) -> Response {\n    match e {\n        QueryDecodeError::Transport(e) => (StatusCode::OK, [(header::CONTENT_TYPE, \"text/event-stream\")], String::new()).into_response(),\n        QueryDecodeError::Validation(e) => (StatusCode::BAD_REQUEST, frame).into_response(),\n    }\n}";
    let own_tuple_fixture = pointer_fixture_region(OWN_TUPLE_FIXTURE_BIN);
    if own_tuple_fixture.is_empty()
        || literal_token_count(&tokenize(&own_tuple_fixture)) != 1
        || pointer_positive_form(&own_tuple_fixture)
    {
        push_cex!(
            c,
            "§4.5 item 4 (c): the own-tuple counter-control carries the literal yet never calls the shared renderer, so it MUST FAIL the positive form when run through the SAME reader (it also must resolve, and its literal must be readable at the TOKEN level); observed region {own_tuple_fixture:?}"
        );
    }
    c
}

// ===========================================================================
// Cell 1 — the `200` observation on ONE hermetic stub-provider spawn
// ===========================================================================

/// **The stub-provider `200` cell** (§7.4's first row): status `200` **on both**
/// probes; the head's `content-type` **equals** `text/event-stream` **and appears
/// exactly once** (a duplicate pair FAILS, a `charset`-carrying value FAILS,
/// `contains` is **not** the assertion); the **de-chunked** body's frames are
/// **exactly `[result, done]` for S-1** (frame 1's payload equals the payload
/// PRINTED in §4.4 term 2) and **exactly `[error, done]` for S-2** (frame 1's
/// `code == "embedding_unavailable"`), each label from the closed three-label
/// family, each frame's bytes equal to the `encode_event` output of §4.4 term 2;
/// the body is non-empty. The media type is read from the response **head**, never
/// inferred from the body.
///
/// **The S-1 probe makes NO `embed` call — an ABSOLUTE on that probe's own
/// window**: the stub's counter is recorded as a baseline immediately before S-1 is
/// driven and asserted `== 0` after it (not a delta: the counter increments in the
/// stub's own thread for every `/api/embed` hit, so a boot-time or ordering-time
/// embed leaves a non-zero baseline a delta control would miss); **then** S-2 is
/// driven and its reading asserted `>= 1`, which is what makes the S-2 shape
/// reachable at all.
#[tokio::test]
async fn sseg01_stub_provider_200_carries_the_pinned_media_type_and_frames() {
    let stub = Stub::start(
        Duration::from_millis(0),
        Duration::from_millis(EMBED_DELAY_MS),
    );
    let live = Spawned::start(&[
        ("GNOSIS_SERVER_OLLAMA_URL", &stub.url()),
        ("GNOSIS_SERVER_OLLAMA_MODEL", "stub:latest"),
        ("GNOSIS_SERVER_OLLAMA_TIMEOUT_MS", EMBED_BOUND_MS),
    ])
    .await;

    // The spawn form: a stub answering `/api/tags` immediately reads `Ready` with
    // `vector:true`, which is the entry condition `C-1` names.
    let ready: serde_json::Value =
        serde_json::from_str(&req(live.port(), "GET", "/engine/status", &[]).body_string())
            .expect("the spawn's status is JSON");
    assert_eq!(
        ready["state"], "Ready",
        "§7.1 cell 1: the hermetic stub-provider spawn must read Ready; observed {ready}"
    );

    let baseline = stub.embed_calls();
    let s1 = live.get("/rag/stream?query=hello&mode=flat");
    let s1_after = stub.embed_calls();
    let s2 = live.get("/rag/stream?query=hello&mode=vector");
    let s2_after = stub.embed_calls();

    // Every failing term of both probes is collected before anything is asserted,
    // so ONE run reports the whole red set.
    let mut cexes = c1_failures(&s1, &s2);

    if s1_after != 0 {
        push_cex!(
            cexes,
            "§7.4's absolute no-embed control: the S-1 probe must make NO `embed` call (`embed_calls() == 0` read on the S-1 probe's OWN window, over its recorded baseline {baseline}); observed {s1_after}"
        );
    }
    if s2_after < 1 {
        push_cex!(
            cexes,
            "§7.4: the S-2 probe must make at least one `embed` call — that reading is what makes its shape reachable at all; observed {s2_after}"
        );
    }

    println!(
        "[SSE-RESPONSE-SURFACE][cell 1 — stub-provider 200] {} term(s) failed",
        cexes.len()
    );
    assert!(
        cexes.is_empty(),
        "cell 1 (the stub-provider `200`, S-1 + S-2 on ONE spawn) BROKEN: {cexes:#?}"
    );
}

// ===========================================================================
// Cell 2 — the pre-stream `StoreError` observation on ONE provider-free spawn
// ===========================================================================

/// **The provider-free pre-stream cell** (§7.4's third/fourth rows plus the
/// negative controls and the pointer's source-text half): the **four request
/// shapes** on ONE spawn — `?query=hello` ⇒ `503 engine_unavailable`, bare
/// `/rag/stream` ⇒ `400 validation_error`, `?query=hello&topK=0` ⇒ `400
/// validation_error`, and `?query=hello&mode=bogus` ⇒ `400 validation_error`
/// (**`F-4m`**, the mode-400 renderer's own wire cell, a **preserved-GREEN**
/// regression guard driven here for REUSE — the mode gate precedes the provider
/// probe, so the cell is spawn-independent).
///
/// Each shape's head must carry **exactly one** `content-type` whose value
/// **equals** `text/event-stream`, and each body must be **exactly one** `error`
/// frame equal to `encode_event(&RagChunk::Error(<that probe's own StoreError>))`
/// (§4.4 term 2's constructible equality — never a pre-fix comparison).
///
/// Plus: `/changes` still answers `200` + exactly one `text/event-stream` with its
/// **cursor-first** frame (its request shape pinned: the token and NO query string);
/// a **token-less** `/rag/stream` still answers `401` + exactly one
/// `application/json` with **no** `data:` (this cell is the first exact-header
/// assertion of that value); and the **`Transport` pointer's witness** — the
/// brace-less arm's own expression text **IS** the shared renderer's call and
/// carries no SSE literal, with the comment-only and own-tuple counter-controls.
#[tokio::test]
async fn sseg02_provider_free_pre_stream_carries_the_pinned_media_type() {
    let live = Spawned::start(&[]).await;

    // The spawn form: three provider vars removed ⇒ the boot is not Ready, which is
    // what makes F-1's 503 the reachable pre-stream outcome.
    let ready: serde_json::Value =
        serde_json::from_str(&req(live.port(), "GET", "/engine/status", &[]).body_string())
            .expect("the spawn's status is JSON");
    assert_ne!(
        ready["state"], "Ready",
        "§7.1 cell 2: the spawn must be PROVIDER-FREE (the three provider vars are removed, so the boot is not Ready); observed {ready}"
    );

    // The FOUR request shapes, each with its pinned status and wire code. `F-4m` is
    // the mode-400 renderer's OWN wire cell: status 400 — NOT 503 and not 200, since
    // the mode gate PRECEDES the readiness gate, which is why the cell is
    // spawn-independent and is driven here for REUSE.
    let shapes: [(&str, u16, &str, &str); 4] = [
        ("?query=hello", 503, "engine_unavailable", "F-1"),
        ("", 400, "validation_error", "F-2"),
        ("?query=hello&topK=0", 400, "validation_error", "F-3"),
        ("?query=hello&mode=bogus", 400, "validation_error", "F-4m"),
    ];
    let mut cexes: Vec<String> = Vec::new();
    for (probe, want_status, want_code, state) in shapes {
        let path = format!("/rag/stream{probe}");
        let r = live.get(&path);
        cexes.extend(c2_shape_failures(probe, state, want_status, want_code, &r));
    }

    // The two negative controls and the `Transport` pointer's source-text witness.
    cexes.extend(c2_control_failures(&live));

    println!(
        "[SSE-RESPONSE-SURFACE][cell 2 — provider-free pre-stream] {} term(s) failed (F-1/F-2/F-3 are the expected RED set; F-4m, the two controls and the pointer witness are the preserved-GREEN guards)",
        cexes.len()
    );
    assert!(
        cexes.is_empty(),
        "cell 2 (the provider-free pre-stream, FOUR shapes + both controls + the pointer witness) BROKEN: {cexes:#?}"
    );
}
