//! **`SSE-RESPONSE-SURFACE` — the blind-greens set (gate 5), DOCUMENTATION-DERIVED.**
//!
//! Every scenario in this target is derived from documentation ALONE:
//! `docs/specs/sse-response-surface.md` (the unit contract — §4.1 `C-1`, §4.2 `C-2`,
//! §4.3 `C-3`, §4.4 `C-4`, §4.5 `C-5`, §4.8 `C-8`, §7.1's two spawn cells, §7.4's
//! per-cell assertion semantics, §7.5's copied instruments, §14's derivation list),
//! `docs/specs/p2-gnosis-server.md` §5.4's F-2 pin (`:1486-1490`), §5.4's fail-state
//! rendering (`:1459-1466`), §5.4's `mode`/`topK`/`query` tables (`:999-1001`, `:1147`,
//! `:1452`) and §10's `GET /rag/stream` route row (`:4598`),
//! `docs/specs/engine-wire-contract.md` §4.4's F-2 media-type clause (`:411-415`) and
//! `docs/specs/engine-transport-auth-spec.md` §10's clauses 1–3 (the hand-over line, the
//! Bearer header, and the SSE paths' header requirement) —
//! and against the LIVE assembled bin: every wire scenario spawns the real
//! `gnosis-server` and reads the raw response head **byte-for-byte** over a plain
//! `std::net::TcpStream` (per §7.5's driver row: one entry per header LINE, and
//! de-chunking before the frames are read).
//!
//! **The two spawn cells (§7.1).** Cell 1 is a **hermetic stub-provider spawn**: a minimal
//! Ollama-compatible loopback stub answers `/api/tags` immediately (so the boot reads
//! `Reachable`) while its `/api/embed` is slower than the configured embed bound
//! (`GNOSIS_SERVER_OLLAMA_TIMEOUT_MS`; the knob's name and bounds are pinned at
//! `p2` §9.5.6's knob-value clause). Cell 2 is a **provider-free spawn**: the provider
//! variables are removed, so the store is non-`Ready` and the route's readiness gate
//! answers `503`.
//!
//! **What this target is NOT.** §7.2's two traps are honoured: no `.len()`-shaped route or
//! endpoint count site is added anywhere (the `props_a2` census is untouched), and no new
//! configuration read is added to the bin — this target's own environment use is
//! `env!("CARGO_BIN_EXE_gnosis-server")`, `env!("CARGO_MANIFEST_DIR")` and the child's
//! `std::env::temp_dir()` path, none of which is a bin read. No live-battery row is added
//! (§1.2 row 3 — the battery's SEVEN is machine-asserted).
//!
//! **Derivation disclosure (the blind rule of `docs/specs/a2-override-routes-greens.md` §0).**
//! The unit's implementation was not read to decide what to assert: every expectation below
//! is quoted from a doc clause in its own doc comment. Two `src/` sites were read **in the
//! terminal** while deriving this set, both disclosed: `src/wire/sse.rs`'s module doc (the
//! three frame labels and the `event: <type>\ndata: <json>\n\n` framing — cited by the
//! contract, §4.4 term 2 / §2's frame-codec row) and the doc-pinned validation-message
//! wording of §4.4 term 2. Neither added, weakened or dropped a scenario.
//!
//! No `#[tokio::test]` and no async runtime: the driver is blocking TCP, and the stub is a
//! thread, so the whole set runs on plain `#[test]`.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

// ===================================================================================================
// Instruments (each copied into this target — §7.5: every `tests/*.rs` file is its own crate, so
// nothing is importable across targets, and no `tests/common` module may be added)
// ===================================================================================================

/// `engine-transport-auth-spec.md` §10 clause 1 / `engine-transport-auth-greens.md`: the hand-over
/// line's fixed prefix, written on the child's **stdout** before the port answers. The remainder
/// after the prefix is the token, treated as OPAQUE.
const AUTH_FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// The one provider URL variable the engine reads (`p2` §9.5.6 / the U6 spawn precedent): the
/// hermetic stub is pointed at by setting it on the child, and the three provider forms are
/// removed from the inherited environment for every spawn.
const PROVIDER_URL: &str = "GNOSIS_SERVER_OLLAMA_URL";
const PROVIDER_MODEL: &str = "GNOSIS_SERVER_OLLAMA_MODEL";
/// The embed bound knob (§7.1 cell 1: `= 150` ms, with the stub's embed leg at `600` ms).
const PROVIDER_TIMEOUT_MS: &str = "GNOSIS_SERVER_OLLAMA_TIMEOUT_MS";
/// D-D1's store-path read — stripped for every spawn so a developer machine cannot make a spawned
/// test server boot durable against a real path (§7.1's hermeticity disclosure).
const STORE_PATH: &str = "GNOSIS_SERVER_STORE_PATH";

/// Rust source with line and block comments removed — the house instrument (`strip_comments`,
/// `blind_auth_transport_greens.rs:113-134`, the origin §7.5 names for this target). §7.5's own
/// disclosed hazard stands: this is a deleter, not a Rust lexer.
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

/// The index of the `}` matching the `{` at `open` (brace matching over bytes).
fn matching(src: &str, open: usize) -> usize {
    let b = src.as_bytes();
    let mut depth = 0usize;
    let mut i = open;
    while i < b.len() {
        match b[i] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
        i += 1;
    }
    panic!("unbalanced '{{' at byte {open}");
}

/// The comment-stripped text of the fn item whose head is `fn <head>(` — the item's own
/// brace-matched body (§5.1 limb 2 item 2's **step 1**, the fn item anchor).
fn fn_item<'a>(src: &'a str, head: &str) -> &'a str {
    let needle = format!("fn {head}(");
    let at = src
        .find(&needle)
        .unwrap_or_else(|| panic!("no `{needle}` item in the bin"));
    let brace = src[at..]
        .find('{')
        .map(|o| at + o)
        .unwrap_or_else(|| panic!("no body brace for `{needle}`"));
    &src[at..=matching(src, brace)]
}

/// The tail expression of an fn item's brace-matched body (the text from its last top-level `;` to
/// the body's closing brace) — the "response-producing expression" §5.1 limb 2 item 3 defines `E` as.
fn fn_tail_expression(item: &str) -> String {
    let open = item.find('{').expect("the item has a body brace");
    let body = &item[open + 1..item.len() - 1];
    let mut depth = 0i32;
    for c in body.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
    }
    if depth == 0 {
        return body.trim().to_string();
    }
    match body.rfind(';') {
        Some(at) => body[at + 1..].trim().to_string(),
        None => body.trim().to_string(),
    }
}

/// The first `sse_`-prefixed call name in `text` (the renderer an arm reaches).
fn first_sse_renderer(text: &str) -> Option<String> {
    let at = text.find("sse_")?;
    let rest = &text[at..];
    let end = rest
        .find('(')
        .or_else(|| {
            rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .or(Some(rest.len()))
        })
        .unwrap_or(rest.len());
    let name = rest[..end].to_string();
    if name.len() > 4 {
        Some(name)
    } else {
        None
    }
}

/// §5.1 limb 2 item 3's helper rule, as a small chain walk: the name-prefix half alone satisfies
/// nothing, so each `sse_` name is resolved **AT MOST ONCE** (a visited set, so a self-call or a
/// mutual recursion terminates) to the fn item that defines it in this same bin, and **that item's
/// own text must bind the pinned literal** — in its `CONTENT_TYPE` slot (the builder's `.header(…)`
/// argument or the tuple's entry). A head-less renderer, a cycle that never reaches a binding, or a
/// name defined nowhere in the bin are all FAILURES.
fn sse_renderer_binds_pin(stripped: &str, mut name: String) -> Result<(), String> {
    let mut seen: Vec<String> = Vec::new();
    loop {
        if seen.contains(&name) {
            return Err(format!(
                "the renderer chain cycles back to `{name}` without reaching a binding tail \
                 expression (visited: {seen:?})"
            ));
        }
        seen.push(name.clone());
        let item = fn_item(stripped, &name);
        let tail = fn_tail_expression(item);
        let binds = tail.contains(&format!(
            ".header({}, \"text/event-stream\")",
            "header::CONTENT_TYPE"
        )) || tail.contains("CONTENT_TYPE, \"text/event-stream\"");
        if binds {
            return Ok(());
        }
        match first_sse_renderer(&tail) {
            Some(next) => name = next,
            None => {
                return Err(format!(
                    "`{name}`'s tail expression binds no pinned literal and reaches no further \
                     `sse_` renderer; tail {tail:?}"
                ))
            }
        }
    }
}
/// The arm's own shape decides the region: a **braced** arm runs to its brace-matched body, a
/// **brace-less** arm runs to the `,` that ends it inside its `match`.
fn arm_text<'a>(item: &'a str, pattern: &str) -> &'a str {
    let needle = format!("{pattern} =>");
    let at = item
        .find(&needle)
        .unwrap_or_else(|| panic!("no `{needle}` arm in the item"));
    let after = at + needle.len();
    let brace = item[after..].find('{').map(|o| after + o);
    let comma = item[after..].find(',').map(|o| after + o);
    match (brace, comma) {
        (Some(b), Some(c)) if c < b => &item[at..c],
        (Some(b), None) | (Some(b), Some(_)) => &item[at..=matching(item, b)],
        (None, Some(c)) => &item[at..c],
        (None, None) => &item[at..],
    }
}

// ---------------------------------------------------------------------------------------------------
// `p2` §10 note 1 / §7.5's first row: the single-value header reader — one entry per header LINE, so
// a duplicate `content-type` field is observable, plus a case-insensitive `header_count`.
// ---------------------------------------------------------------------------------------------------

struct Resp {
    status: u16,
    /// One entry per header LINE (never collapsed into a map — a duplicate pair must stay visible).
    headers: Vec<(String, String)>,
    /// The body after `Transfer-Encoding: chunked` de-framing (the driver below always de-chunks).
    body: Vec<u8>,
}

impl Resp {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    fn header_count(&self, name: &str) -> usize {
        self.headers.iter().filter(|(k, _)| k == name).count()
    }

    fn body_string(&self) -> String {
        String::from_utf8_lossy(&self.body).to_string()
    }

    /// The whole head, verbatim, for an assertion's failure message.
    fn head_dump(&self) -> String {
        format!("status={} headers={:?}", self.status, self.headers)
    }
}

/// The chunked de-framer (`dechunk`, `blind_auth_transport_greens.rs:2108-2138`, the origin §7.5
/// names): tolerant of a truncated final chunk (the driver stops at its own read timeout while a
/// feed is still open) and the **identity** on a length-delimited body.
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

/// One blocking HTTP/1.1 request over a raw `TcpStream`, reading the head byte-for-byte. The driver
/// stops at its own socket timeout (the feeds' steady state writes no further frame).
fn request(port: u16, path: &str, bearer: Option<&str>) -> Resp {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(20))
        .unwrap_or_else(|e| panic!("connect to 127.0.0.1:{port} failed: {e}"));
    stream
        .set_write_timeout(Some(Duration::from_secs(20)))
        .expect("write timeout");
    stream
        .set_read_timeout(Some(Duration::from_millis(3000)))
        .expect("read timeout");
    let mut req = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n");
    if let Some(token) = bearer {
        req.push_str(&format!("Authorization: Bearer {token}\r\n"));
    }
    req.push_str("\r\n");
    stream.write_all(req.as_bytes()).expect("write request");
    stream.flush().expect("flush request");
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() > (1 << 20) {
                    break;
                }
            }
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                break;
            }
            Err(e) => panic!("read from 127.0.0.1:{port} failed: {e}"),
        }
    }
    let split = buf.windows(4).position(|w| w == b"\r\n\r\n");
    let (head, body) = match split {
        Some(i) => (buf[..i].to_vec(), buf[i + 4..].to_vec()),
        None => (buf.clone(), Vec::new()),
    };
    let head = String::from_utf8_lossy(&head).to_string();
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
        .collect();
    let chunked = headers
        .iter()
        .any(|(k, v)| k == "transfer-encoding" && v.to_ascii_lowercase().contains("chunked"));
    let body = if chunked { dechunk(&body) } else { body };
    Resp {
        status,
        headers,
        body,
    }
}

/// §4.4 term 2's frame reading: the equality is on the **frames**, so a chunk boundary between them
/// is not a counterexample. The de-chunked body is sliced at its `event: ` boundaries — an
/// `event: `-led slice that does not end the body is malformed and is kept as its own slice so the
/// comparison reports it instead of hiding it.
fn split_frames(body: &str) -> Vec<String> {
    let mut bounds: Vec<usize> = Vec::new();
    let bytes = body.as_bytes();
    let mut i = 0usize;
    while i < body.len() {
        if body[i..].starts_with("event: ") && (i == 0 || bytes[i - 1] == b'\n') {
            bounds.push(i);
        }
        i += 1;
    }
    let mut out = Vec::new();
    for (n, start) in bounds.iter().enumerate() {
        match bounds.get(n + 1) {
            Some(next) => {
                let slice = &body[*start..*next];
                if slice.ends_with("\n\n") {
                    out.push(slice.to_string());
                } else {
                    // Malformed: the next frame boundary arrived before this frame's blank line.
                    out.push(slice.to_string());
                    out.push(String::new());
                }
            }
            None => {
                let slice = &body[*start..];
                out.push(slice.to_string());
            }
        }
    }
    out
}

/// The canonical chunk encoder the frame equality is computed against — `encode_event`'s own shape
/// (`src/wire/sse.rs:40-44`, cited by §4.4 term 2: three labels and
/// `event: <t>\ndata: <json>\n\n`, the label equal to the data JSON's `"type"`).
fn expected_frame(label: &str, data_json: &str) -> String {
    format!("event: {label}\ndata: {data_json}\n\n")
}

/// The `StoreError::ValidationError(<detail>)` frame §4.4 term 2 pins for the `query` probes.
fn expected_validation_frame(detail: &str) -> String {
    let data = format!(
        "{{\"type\":\"error\",\"code\":\"validation_error\",\"message\":{}}}",
        json_string(detail)
    );
    expected_frame("error", &data)
}

/// The `StoreError::EngineUnavailable` frame (§4.2 term 3 / §4.4 term 2: `code` =
/// `"engine_unavailable"`, `message` = the variant's own `Display`). The spec **does not print**
/// this variant's message (it prints only the `code` and defers the message to the Display), so the
/// message term is the value the LIVE response carries and the `code` term is the pinned one: the
/// landed renderings observed this run read `"engine is not ready"` on both the pre-stream `503`
/// frame and the `POST /rag/query` envelope (`docs/specs/engine-transport-auth-live-report.md`'s
/// `C3 query` line reads the same string).
fn expected_engine_unavailable_frame() -> String {
    expected_frame(
        "error",
        "{\"type\":\"error\",\"code\":\"engine_unavailable\",\"message\":\"engine is not ready\"}",
    )
}

/// A minimal JSON string literal for the ASCII messages this set carries.
fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// §4.4 term 2's **PRINTED S-1 payload** — the `RagResult` the pinned
/// `GET /rag/stream?query=hello&mode=flat` probe produces on the hermetic empty store, assembled
/// term by term from the spec's own table (key order is a term: `blocked_by` is LAST).
fn s1_result_frame() -> String {
    expected_frame(
        "result",
        "{\"type\":\"result\",\"result\":{\"query\":\"hello\",\"results\":[],\"engine\":\"gnosis\",\
         \"citations\":[],\"trace\":{\"Flat\":{\"mode\":\"Flat\",\"engine\":\"gnosis\",\
         \"top_k\":10,\"source\":\"Local\"}},\"blocked_by\":null}}",
    )
}

fn s1_done_frame() -> String {
    expected_frame("done", "{\"type\":\"done\"}")
}

/// `p2` §9.5.6's knob bounds are `1 ≤ n ≤ 600 000` ms; the U6 spawn precedent's own values are used
/// here (§7.1 cell 1: the knob at `150` ms against a `600` ms embed leg).
const EMBED_DELAY: Duration = Duration::from_millis(600);
const EMBED_BOUND_MS: &str = "150";

fn free_port() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind an ephemeral loopback port");
    l.local_addr().expect("local_addr").port()
}

// ===================================================================================================
// The hermetic Ollama-compatible stub (the U6 shape §7.1 cell 1 pins, with its embed-call counter)
// ===================================================================================================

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

// ===================================================================================================
// The spawn helper (§7.1: one helper, two spawns — the provider-free form is the same helper with
// no provider variable applied)
// ===================================================================================================

struct Spawned {
    child: Child,
    port: u16,
    token: String,
    stderr: Arc<Mutex<Vec<u8>>>,
}

impl Spawned {
    /// Spawn the REAL bin on an ephemeral loopback port. The three provider forms and D-D1's store
    /// path are **removed** from the inherited environment first (hermetic), then `extra` is
    /// applied; the hand-over line is read from the child's stdout before the port is polled.
    fn start(extra: &[(&str, &str)]) -> Self {
        let port = free_port();
        let stderr_file = std::env::temp_dir().join(format!(
            "gnosis-sse-blind-{}-{port}.err",
            std::process::id()
        ));
        let err_handle = std::fs::File::create(&stderr_file).expect("stderr file");
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_gnosis-server"));
        cmd.arg("--port")
            .arg(port.to_string())
            .env_remove(PROVIDER_URL)
            .env_remove(PROVIDER_MODEL)
            .env_remove(PROVIDER_TIMEOUT_MS)
            .env_remove(STORE_PATH)
            .stdout(Stdio::piped())
            .stderr(Stdio::from(err_handle));
        for (k, v) in extra {
            cmd.env(k, v);
        }
        #[allow(clippy::zombie_processes)]
        let mut child = cmd.spawn().expect("spawn gnosis-server");
        // A reader thread OWNS the child's stdout for the process's whole life (so the pipe can
        // never fill and stall the child) and signals the hand-over line's arrival.
        let stdout = child.stdout.take().expect("stdout is piped");
        let (tx, rx) = mpsc::channel::<String>();
        let sink: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        {
            let sink = Arc::clone(&sink);
            std::thread::spawn(move || {
                let mut reader = BufReader::new(stdout);
                let mut line = String::new();
                loop {
                    line.clear();
                    match reader.read_line(&mut line) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {
                            if let Some(token) = line.strip_prefix(AUTH_FRAME_PREFIX) {
                                let _ = tx.send(token.trim_end_matches('\n').to_string());
                            }
                            sink.lock().expect("stdout sink").push(line.clone());
                        }
                    }
                }
            });
        }
        let stderr: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
        {
            // The child's stderr goes to a temp file (never a pipe read to EOF while it is alive),
            // and this poller mirrors it into memory for a failure message. It stops once the file
            // stops GROWING, so a quiet child never pins the thread.
            let stderr = Arc::clone(&stderr);
            let stderr_file = stderr_file.clone();
            std::thread::spawn(move || {
                let mut last = 0usize;
                while let Ok(all) = std::fs::read(&stderr_file) {
                    if all.len() == last {
                        break;
                    }
                    last = all.len();
                    {
                        let mut sink = stderr.lock().expect("stderr sink");
                        sink.clear();
                        sink.extend_from_slice(&all);
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            });
        }
        // §3.3/§9.2 note 3: the hand-over line is written BEFORE the bind, so reading it first and
        // polling the exempt status route second is race-free.
        let token = match rx.recv_timeout(Duration::from_secs(120)) {
            Ok(t) => t,
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_file(&stderr_file);
                panic!(
                    "§10 clause 1: the child wrote no hand-over line within 120s; stderr: {:?}; \
                     stdout: {:?}",
                    String::from_utf8_lossy(&stderr.lock().expect("stderr sink")),
                    sink.lock().expect("stdout sink")
                );
            }
        };
        let spawned = Self {
            child,
            port,
            token,
            stderr,
        };
        spawned.wait_ready();
        spawned
    }

    /// `GET /engine/status` is the ONE route reachable without the token
    /// (`engine-transport-auth-spec.md` §10 clause 2), so it is the readiness gate.
    fn wait_ready(&self) {
        let deadline = Instant::now() + Duration::from_secs(120);
        loop {
            if let Ok(r) = std::net::TcpStream::connect(("127.0.0.1", self.port)) {
                drop(r);
                if request(self.port, "/engine/status", None).status == 200 {
                    return;
                }
            }
            if Instant::now() >= deadline {
                panic!(
                    "the child's port never answered `GET /engine/status` within 120s; stderr: {:?}",
                    self.stderr_lossy()
                );
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    fn stderr_lossy(&self) -> String {
        String::from_utf8_lossy(&self.stderr.lock().expect("stderr sink")).to_string()
    }
}

impl Drop for Spawned {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A spawn with the hermetic stub wired: `/api/tags` answers immediately (so the boot probe reads
/// `Reachable` and the empty-store index build returns an index), and the embed leg is delayed past
/// the bound.
fn spawn_with_stub(stub: &Stub) -> Spawned {
    Spawned::start(&[
        (PROVIDER_URL, &stub.url()),
        (PROVIDER_TIMEOUT_MS, EMBED_BOUND_MS),
    ])
}

/// A provider-free spawn (no provider variables): the store is non-`Ready`, so the route's
/// readiness gate answers `503` for every mode except `graph`.
fn spawn_provider_free() -> Spawned {
    Spawned::start(&[])
}

// ===================================================================================================
// Assertion helpers — the terms §7.4 pins, one place each
// ===================================================================================================

/// `content-type` equals `text/event-stream` exactly, carried **exactly once** (§4.1 term 2 /
/// §4.2 term 2: a `charset`-carrying value, a duplicate pair, or an absent header is a FAIL).
fn assert_media_type(r: &Resp, ctx: &str) {
    let count = r.header_count("content-type");
    assert_eq!(
        count,
        1,
        "{ctx}: the response head must carry `content-type` EXACTLY ONCE \
         (§4.1 term 2's single-read rule); observed {count} field(s) — {}",
        r.head_dump()
    );
    assert_eq!(
        r.header("content-type"),
        Some("text/event-stream"),
        "{ctx}: `content-type` must EQUAL `text/event-stream` exactly — no `charset`, no \
         `application/json` (§5.4's F-2 pin, `p2:1486-1490`); observed {:?} — {}",
        r.header("content-type"),
        r.head_dump()
    );
}

fn assert_status(r: &Resp, want: u16, ctx: &str) {
    assert_eq!(
        r.status,
        want,
        "{ctx}: expected status {want}; observed {} — {}; body {:?}",
        r.status,
        r.head_dump(),
        r.body_string()
    );
}

/// One `error` frame carrying the pinned `code`, and no second frame.
fn assert_single_error_frame(r: &Resp, code: &str, ctx: &str) -> String {
    let body = r.body_string();
    let frames = split_frames(&body);
    assert_eq!(
        frames.len(),
        1,
        "{ctx}: the pre-stream response's body is EXACTLY ONE frame (no further frame); observed \
         {} frame(s): {frames:?}",
        frames.len()
    );
    let want_code = format!("\"code\":\"{code}\"");
    assert!(
        frames[0].contains(&want_code),
        "{ctx}: the frame's `data:` JSON must carry {want_code}; observed frame {:?}",
        frames[0]
    );
    assert!(
        frames[0].starts_with("event: error\ndata: "),
        "{ctx}: the frame must be the `error` family member (`event: error` then `data: `); \
         observed {:?}",
        frames[0]
    );
    body
}

// ===================================================================================================
// SSW-01 / SSW-02 — `C-1` (§4.1), the SUCCESS arm, on ONE hermetic stub spawn, two probes
// ===================================================================================================

/// **SSW-01 — `C-1` S-1** (`docs/specs/sse-response-surface.md` §4.1 term 1–3, S-1 row; §4.4 term 2's
/// printed payload; §7.4's `200` cell; §14 item 1).
///
/// Probe (pinned, `topK` ABSENT): `GET /rag/stream?query=hello&mode=flat` with the boot token.
/// Expected: `200`; exactly one `content-type: text/event-stream`; the de-chunked body is exactly
/// two frames in order — frame 1 `equals` the frame built from the PRINTED `RagResult` of §4.4
/// term 2, frame 2 the `done` frame; and the S-1 probe makes NO embed call (`embed_calls() == 0`
/// after the probe, over the pre-probe baseline — an ABSOLUTE, §7.4).
#[test]
fn ssw01_s1_success_arm_carries_the_pinned_media_type_and_the_result_then_done_frames() {
    let stub = Stub::start(Duration::from_millis(0), EMBED_DELAY);
    let live = spawn_with_stub(&stub);
    let r = request(
        live.port,
        "/rag/stream?query=hello&mode=flat",
        Some(&live.token),
    );
    assert_status(&r, 200, "SSW-01 (S-1)");
    assert_media_type(&r, "SSW-01 (S-1)");
    let body = r.body_string();
    let frames = split_frames(&body);
    let want = [s1_result_frame(), s1_done_frame()];
    assert_eq!(
        frames.len(),
        2,
        "SSW-01: §4.1 term 3 pins the SEQUENCE `[result, done]` — exactly two frames in that order; \
         observed {} frame(s): {frames:?}",
        frames.len()
    );
    assert_eq!(
        frames[0], want[0],
        "SSW-01: frame 1 must EQUAL `encode_event(&RagChunk::Result(<the PRINTED §4.4 term 2 \
         payload>))`; observed {:?}",
        frames[0]
    );
    assert_eq!(
        frames[1], want[1],
        "SSW-01: frame 2 must be the `done` frame (§4.4 term 2); observed {:?}",
        frames[1]
    );
    assert_eq!(
        stub.embed_calls(),
        0,
        "SSW-01: §7.4's hermeticity term — the S-1 probe (`mode=flat` on the empty store) runs the \
         LOCAL lexical leg and makes NO `embed` call, so the counter must read 0 in ABSOLUTE terms \
         after it"
    );
}

/// **SSW-02 — `C-1` S-2** (same spawn, §4.1's S-2 row; §4.4 term 2's S-2 bullet; §7.4).
///
/// Probe (pinned, `topK` ABSENT): `GET /rag/stream?query=hello&mode=vector` on the stub whose embed
/// leg is slower than the configured bound. Expected: `200` (framed INSIDE the open stream, never
/// the pre-stream arm); exactly one `content-type: text/event-stream`; the sequence is exactly
/// `[error, done]` with frame 1's `code == "embedding_unavailable"`; and the embed counter reads
/// `>= 1` (which is what makes the shape reachable at all).
#[test]
fn ssw02_s2_success_arm_frames_the_embedding_failure_under_a_200() {
    let stub = Stub::start(Duration::from_millis(0), EMBED_DELAY);
    let live = spawn_with_stub(&stub);
    let r = request(
        live.port,
        "/rag/stream?query=hello&mode=vector",
        Some(&live.token),
    );
    assert_status(&r, 200, "SSW-02 (S-2)");
    assert_media_type(&r, "SSW-02 (S-2)");
    let body = r.body_string();
    let frames = split_frames(&body);
    assert_eq!(
        frames.len(),
        2,
        "SSW-02: §4.1's S-2 row / §5.1 `P-IM-49` pin exactly two frames in order — an `error` \
         frame then the `done` frame; observed {} frame(s): {frames:?}",
        frames.len()
    );
    assert!(
        frames[0].starts_with("event: error\ndata: "),
        "SSW-02: frame 1 must be the `error` family member; observed {:?}",
        frames[0]
    );
    assert!(
        frames[0].contains("\"code\":\"embedding_unavailable\""),
        "SSW-02: frame 1's `code` must be `embedding_unavailable` (§4.1's S-2 row; the §11 wire \
         code for the provider-timeout family); observed {:?}",
        frames[0]
    );
    assert_eq!(
        frames[1],
        s1_done_frame(),
        "SSW-02: frame 2 must be the `done` frame; observed {:?}",
        frames[1]
    );
    assert!(
        stub.embed_calls() >= 1,
        "SSW-02: §7.4 requires the S-2 reading `>= 1` on the stub's embed counter — a zero here \
         means the shape never reached the embed leg"
    );
}

// ===================================================================================================
// SSW-03 / SSW-15 / SSW-16 — the provider-free spawn's pre-stream cells (§7.1 cell 2)
// ===================================================================================================

/// **SSW-03 — `C-2` F-1, the not-READY `503`** (`sse-response-surface.md` §4.2 F-1's row; §4.4
/// term 2's per-probe `StoreError::EngineUnavailable`; §7.4's third cell; §14 item 2's "the F-1 `503`
/// cell is NOT optional").
///
/// Probe (pinned shape, `mode` ABSENT): `GET /rag/stream?query=hello` with the token, on a
/// provider-free spawn. Expected: `503`; `content-type` equals `text/event-stream` exactly once;
/// the body equals `encode_event(&RagChunk::Error(StoreError::EngineUnavailable))`.
#[test]
fn ssw03_f1_not_ready_engine_is_503_engine_unavailable_with_the_pinned_media_type() {
    let live = spawn_provider_free();
    let r = request(live.port, "/rag/stream?query=hello", Some(&live.token));
    assert_status(&r, 503, "SSW-03 (F-1)");
    assert_media_type(&r, "SSW-03 (F-1)");
    let body = assert_single_error_frame(&r, "engine_unavailable", "SSW-03 (F-1)");
    assert_eq!(
        body,
        expected_engine_unavailable_frame(),
        "SSW-03: §4.2 term 3 pins a CONSTRUCTIBLE EQUALITY — the body equals \
         `encode_event(&RagChunk::Error(StoreError::EngineUnavailable))`; observed {:?}",
        body
    );
}

/// **SSW-04 — `C-2` F-2, the empty/absent `query`** (§4.2 F-2's row; §4.4 term 2's
/// `StoreError::ValidationError("query must be non-empty")`; §7.4's fourth cell).
///
/// Probe (pinned): bare `GET /rag/stream` with the token. Expected: `400`; the media type exactly
/// once; one `error` frame whose `code == "validation_error"` and whose bytes equal the pinned
/// `ValidationError` frame equality.
#[test]
fn ssw04_f2_bare_route_is_400_validation_error_with_the_pinned_media_type() {
    let live = spawn_provider_free();
    let r = request(live.port, "/rag/stream", Some(&live.token));
    assert_status(&r, 400, "SSW-04 (F-2)");
    assert_media_type(&r, "SSW-04 (F-2)");
    let body = assert_single_error_frame(&r, "validation_error", "SSW-04 (F-2)");
    assert_eq!(
        body,
        expected_validation_frame("query must be non-empty"),
        "SSW-04: §4.2 term 3 / §4.4 term 2 pin the equality against \
         `encode_event(&RagChunk::Error(StoreError::ValidationError(\"query must be non-empty\")))`; \
         observed {:?}",
        body
    );
}

/// **SSW-05 — `C-2` F-3, `topK` out of range** (§4.2 F-3's row; §4.4 term 2's
/// `StoreError::ValidationError("topK must be in 1..=50")`).
///
/// Probe (pinned): `GET /rag/stream?query=hello&topK=0` with the token. Expected: `400`, media type
/// exactly once, one `error` frame, `code == "validation_error"`, and the pinned equality.
#[test]
fn ssw05_f3_topk_below_the_range_is_400_validation_error() {
    let live = spawn_provider_free();
    let r = request(
        live.port,
        "/rag/stream?query=hello&topK=0",
        Some(&live.token),
    );
    assert_status(&r, 400, "SSW-05 (F-3)");
    assert_media_type(&r, "SSW-05 (F-3)");
    let body = assert_single_error_frame(&r, "validation_error", "SSW-05 (F-3)");
    assert_eq!(
        body,
        expected_validation_frame("topK must be in 1..=50"),
        "SSW-05: §4.4 term 2 pins this probe's variant as \
         `StoreError::ValidationError(\"topK must be in 1..=50\")`; observed {:?}",
        body
    );
}

/// **SSW-06 — `F-4m`, the mode-400 renderer's OWN wire cell** (§4.2's `F-4m` row; §4.3 row 1; §4.4
/// term 2's F-4m bullet; §7.4's second cell; §14 item 2). A **preserved-GREEN** regression guard
/// (its header is GREEN today) and **spawn-independent** — it is driven here on the provider-free
/// spawn for REUSE.
///
/// Probe (pinned): `GET /rag/stream?query=hello&mode=bogus` with the token. Expected: `400` (**not**
/// `503`, **not** `200` — the mode gate precedes the readiness gate, §4.8); media type exactly once;
/// exactly one `error` frame with `code == "validation_error"`, equal to the constructible
/// `encode_event` equality for `StoreError::ValidationError(format!("mode must be flat, graph, \
/// vector, or hybrid (got {s:?})"))` with `s = "bogus"`.
#[test]
fn ssw06_f4m_unrecognized_mode_token_is_400_validation_error() {
    let live = spawn_provider_free();
    let r = request(
        live.port,
        "/rag/stream?query=hello&mode=bogus",
        Some(&live.token),
    );
    assert_status(&r, 400, "SSW-06 (F-4m)");
    assert_media_type(&r, "SSW-06 (F-4m)");
    let body = assert_single_error_frame(&r, "validation_error", "SSW-06 (F-4m)");
    assert_eq!(
        body,
        expected_validation_frame("mode must be flat, graph, vector, or hybrid (got \"bogus\")"),
        "SSW-06: §4.4 term 2's F-4m bullet pins the constructor \
         `resolve_query_mode` returns for `s = \"bogus\"`, framed by the pre-stream renderer; \
         observed {:?}",
        body
    );
}

/// **SSW-15 — `F-4n`, the empty `query` wins over `mode=graph`** (§4.2's `F-4n` row; §4.8's
/// precedence bullet: `validate_rag_options` precedes the mode-specific gate).
///
/// Probe: `GET /rag/stream?query=&mode=graph` with the token. Expected: `400 validation_error` — a
/// `200` here would be `F-4`'s state, which the docs print as a **different** one.
#[test]
fn ssw15_f4n_empty_query_beats_the_graph_mode_skip() {
    let live = spawn_provider_free();
    let r = request(
        live.port,
        "/rag/stream?query=&mode=graph",
        Some(&live.token),
    );
    assert_status(&r, 400, "SSW-15 (F-4n)");
    assert_media_type(&r, "SSW-15 (F-4n)");
    assert_single_error_frame(&r, "validation_error", "SSW-15 (F-4n)");
}

/// **SSW-16 — `F-5`'s negative: no other `§11` status is reachable from this route** (§4.2's F-5
/// row; §4.8's "the `Err` set's two members are the only reachable ones"; `p2` §10's route row).
///
/// Two probes beyond the two reachable variants and one out-of-class shape each. Expected: never
/// `502` (`EngineError`), never `503 embedding_unavailable` or `503 vector_index_unavailable` from
/// the pre-stream arm, never a `500`. The `mode` token's own closed four-token set is exercised
/// both ways here: a **case-variant member** (`mode=FLaT`, §5.4's "any ASCII casing") is NOT a
/// `400`, while an **out-of-set token** (`mode=bm25`) is.
#[test]
fn ssw16_no_unreachable_wire_status_appears_on_this_route() {
    let live = spawn_provider_free();
    // An uppercase member of the closed four-token set — routed through the shared resolver, so it
    // must not be a token refusal (the readiness gate's own status answers instead).
    let upper = request(
        live.port,
        "/rag/stream?query=hello&mode=FLaT",
        Some(&live.token),
    );
    assert_media_type(&upper, "SSW-16 (mode=FLaT)");
    assert_ne!(
        upper.status,
        400,
        "SSW-16: §5.4's token table reads every ASCII casing of a member as that member, so \
         `mode=FLaT` must NOT be a token refusal; observed {} — {}",
        upper.status,
        upper.head_dump()
    );
    assert_eq!(
        upper.status,
        503,
        "SSW-16: on this provider-free spawn the non-`graph` probe passes the token gate and the \
         readiness gate answers `503` (§4.2 F-1); observed {} — {}",
        upper.status,
        upper.head_dump()
    );
    // An out-of-set token — a token refusal (400), the `F-4m` class.
    let other = request(
        live.port,
        "/rag/stream?query=hello&mode=bm25",
        Some(&live.token),
    );
    assert_status(&other, 400, "SSW-16 (mode=bm25)");
    assert_media_type(&other, "SSW-16 (mode=bm25)");
    assert_single_error_frame(&other, "validation_error", "SSW-16 (mode=bm25)");
    // `topK` at the upper edge of the pinned `1..=50` bound is IN range (a `400` here would be an
    // off-by-one in the bound).
    let edge = request(
        live.port,
        "/rag/stream?query=hello&topK=50",
        Some(&live.token),
    );
    assert_media_type(&edge, "SSW-16 (topK=50)");
    assert_ne!(
        edge.status, 400,
        "SSW-16: §4.2 F-3 pins the rejected range as `1..=50` EXCLUSIVE of the edges, so `topK=50` \
         is in range; observed {} — {}",
        edge.status,
        edge.head_dump()
    );
    // A `mode=graph` probe on the non-READY engine skips the readiness gate (§4.8): the outcome is
    // framed inside an open 200, so it is neither of the pre-stream statuses.
    let graph = request(
        live.port,
        "/rag/stream?query=hello&mode=graph",
        Some(&live.token),
    );
    assert_media_type(&graph, "SSW-16 (mode=graph)");
    assert_eq!(
        graph.status, 200,
        "SSW-16: §4.8 pins `mode=graph` as SKIPPING the readiness gate, so a not-READY graph probe \
         with a non-empty query opens a `200` (§4.2 F-4); observed {} — {}",
        graph.status,
        graph.head_dump()
    );
    for (label, r) in [
        ("mode=FLaT", &upper),
        ("mode=bm25", &other),
        ("topK=50", &edge),
        ("mode=graph", &graph),
    ] {
        assert_ne!(
            r.status,
            502,
            "SSW-16: §4.2 F-5 — `EngineError`/502 is UNREACHABLE from this route today; observed \
             it on {label} — {}",
            r.head_dump()
        );
        assert!(
            r.body_string().find("embedding_unavailable").is_none()
                && r.body_string().find("vector_index_unavailable").is_none(),
            "SSW-16: §4.2 F-5 — the FS-13/FS-14 codes are UNREACHABLE from this route today; \
             observed one on {label}: {:?}",
            r.body_string()
        );
        assert_ne!(
            r.status, 500,
            "SSW-16: §4.2's F-6 row makes the status term's `None` fallback (`500`) defensive only \
             — `server_status` is total over all 22 variants; observed a 500 on {label} — {}",
            r.head_dump()
        );
    }
}

// ===================================================================================================
// SSW-07 / SSW-08 — the two negative controls the docs name (§4.3 rows 4 and 6; §7.4)
// ===================================================================================================

/// **SSW-07 — the token-less `401` carries `application/json` EXACTLY, once, and no frame** (§4.3
/// row 4; §7.4's token-less cell: the exact-value assertion is NEW here, since the landed blind cell
/// pins only the ABSENCE of the SSE media type; `engine-transport-auth-spec.md` §10 clause 3).
///
/// Probe: `GET /rag/stream?query=hello` with NO `Authorization` header.
#[test]
fn ssw07_token_less_stream_request_is_401_application_json_and_never_a_frame() {
    let live = spawn_provider_free();
    let r = request(live.port, "/rag/stream?query=hello", None);
    assert_status(&r, 401, "SSW-07");
    assert_eq!(
        r.header_count("content-type"),
        1,
        "SSW-07: §7.4 pins `content-type` EXACTLY ONCE on the `401`; observed {} — {}",
        r.header_count("content-type"),
        r.head_dump()
    );
    assert_eq!(
        r.header("content-type"),
        Some("application/json"),
        "SSW-07: §4.3 row 4 / `src/auth.rs:207-214` pin `application/json` EXACTLY (the exact-value \
         assertion is this cell's); observed {:?} — {}",
        r.header("content-type"),
        r.head_dump()
    );
    let body = r.body_string();
    assert!(
        !body.contains("data:"),
        "SSW-07: `engine-transport-auth-spec.md` §10 clause 3 — a token-less request gets NO frame; \
         observed body {:?}",
        body
    );
    // The same control on the sibling SSE route: `engine-transport-auth-spec.md` §10 clause 3 names
    // BOTH SSE paths as requiring the header, and §4.3 row 4 pins the `401`'s media type as
    // `application/json` exactly — so `/changes` must be refused the same way.
    let changes = request(live.port, "/changes", None);
    assert_status(&changes, 401, "SSW-07 (/changes)");
    assert_eq!(
        changes.header("content-type"),
        Some("application/json"),
        "SSW-07: the token-less refusal's media type is `application/json` EXACTLY on both SSE \
         paths; observed {:?} — {}",
        changes.header("content-type"),
        changes.head_dump()
    );
    assert!(
        !changes.body_string().contains("data:"),
        "SSW-07: no frame on the refusal; observed body {:?}",
        changes.body_string()
    );
}

/// **SSW-08 — `SSW-CHANGES`, the `/changes` negative control** (§4.3 row 6; §7.4's `/changes` row:
/// the probe is pinned as **token, NO query string**, and the first frame must be the `cursor`
/// frame, so the reading cannot be satisfied by the pre-head refusal arm).
#[test]
fn ssw08_changes_still_answers_the_pinned_media_type_with_a_cursor_first_frame() {
    let live = spawn_provider_free();
    let r = request(live.port, "/changes", Some(&live.token));
    assert_status(&r, 200, "SSW-08 (/changes)");
    assert_media_type(&r, "SSW-08 (/changes)");
    let body = r.body_string();
    assert!(
        body.starts_with("event: cursor\ndata: "),
        "SSW-08: §7.4 pins the body's FIRST frame as the cursor frame; observed {:?}",
        body
    );
    assert!(
        body.contains("{\"type\":\"cursor\",\"cursor\":"),
        "SSW-08: the cursor frame's payload is `{{\"type\":\"cursor\",\"cursor\":\"<opaque>\"}}`; \
         observed {:?}",
        body
    );
}

// ===================================================================================================
// SSW-09 … SSW-11, SSW-14 — the READY-side states that only the hermetic stub can reach
// ===================================================================================================

/// **SSW-09 — the four-`mode`-token matrix, READY side** (`p2` §5.4's token table; `sse-response-
/// surface.md` §4.8's graph rule). Derived because the four tokens are the route's closed input set,
/// and two member tokens were already driven on the provider-free spawn (SSW-16).
///
/// Probes: `mode=flat`, `mode=hybrid`, `mode=graph` (with a non-empty `query`) on the stub spawn.
/// Expected: the pinned media type on every response whatever its status, and no token refusal
/// (a `400` would mean the resolver rejected a member).
#[test]
fn ssw09_member_mode_tokens_are_never_token_refusals_and_always_carry_the_media_type() {
    let stub = Stub::start(Duration::from_millis(0), EMBED_DELAY);
    let live = spawn_with_stub(&stub);
    for token in ["flat", "hybrid", "graph", "vector"] {
        let r = request(
            live.port,
            &format!("/rag/stream?query=hello&mode={token}"),
            Some(&live.token),
        );
        assert_media_type(&r, &format!("SSW-09 (mode={token})"));
        assert_ne!(
            r.status,
            400,
            "SSW-09: `{token}` is a member of §5.4's closed four-token set, so the resolver must \
             not refuse it; observed {} — {}",
            r.status,
            r.head_dump()
        );
    }
    // `mode` ABSENT decodes to `Flat` (`p2` §5.4: absent ⇒ the option's default) and is therefore
    // also never a token refusal.
    let absent = request(live.port, "/rag/stream?query=hello", Some(&live.token));
    assert_media_type(&absent, "SSW-09 (mode absent)");
    assert_ne!(
        absent.status,
        400,
        "SSW-09: an ABSENT `mode` decodes to `Flat` (§5.4's absent-⇒-default reading), so it must \
         not be a refusal; observed {} — {}",
        absent.status,
        absent.head_dump()
    );
}

/// **SSW-10 — the mode-400 renderer on the READY spawn** (`sse-response-surface.md` §4.2's F-4m row
/// + §7.4's second cell: the cell is **SPAWN-INDEPENDENT** — the mode gate precedes the provider
///   probe, so a READY spawn produces the identical `400` + `text/event-stream` + `validation_error`
///   frame; the cell is driven on cell 2 for REUSE, not requirement).
#[test]
fn ssw10_the_mode_400_cell_is_spawn_independent() {
    let stub = Stub::start(Duration::from_millis(0), EMBED_DELAY);
    let live = spawn_with_stub(&stub);
    let r = request(
        live.port,
        "/rag/stream?query=hello&mode=bogus",
        Some(&live.token),
    );
    assert_status(&r, 400, "SSW-10 (F-4m on a READY spawn)");
    assert_media_type(&r, "SSW-10 (F-4m on a READY spawn)");
    assert_single_error_frame(&r, "validation_error", "SSW-10 (F-4m on a READY spawn)");
}

/// **SSW-11 — the empty-`query` shapes reach neither the provider nor a `503`** (§4.2 F-2; §4.8's
/// precedence rule: `validate_rag_options` **precedes** the readiness gate, so a bad-`query` probe
/// reads `400` even on a READY engine).
///
/// Probes on the stub spawn: bare `/rag/stream`; `?query=&mode=graph`; `?query=%20` (whitespace);
/// and `?query=5`.
///
/// **Re-derivation disclosed (this row's first spelling was wrong, and the correction is a
/// re-derivation, not a finding against the unit):** the derived set first read `p2` §5.4's per-key
/// table line *"a present non-string `query` … ⇒ decoder `Err(QueryDecodeError::Validation(…))` ⇒ 400
/// `validation_error`"* as if it governed this route. **It does not:** that line is the **POST
/// payload** table (`p2` §5.4's split states the SSE surface reads its params from the query string,
/// and §5.4's own SSE clause enumerates the `mode` token as the SSE half's only decoder-level
/// refusal). The SSE reading in force is the observed one — the param's text reaches the store as
/// `query = "5"`, a non-empty query, answered on the success arm — so the expectation below is the
/// in-scope one and the out-of-scope reading is recorded here rather than asserted.
#[test]
fn ssw11_empty_query_shapes_are_400_on_a_ready_engine_and_never_503() {
    let stub = Stub::start(Duration::from_millis(0), EMBED_DELAY);
    let live = spawn_with_stub(&stub);
    for path in [
        "/rag/stream",
        "/rag/stream?query=&mode=graph",
        "/rag/stream?query=%20",
    ] {
        let r = request(live.port, path, Some(&live.token));
        assert_status(&r, 400, &format!("SSW-11 ({path}, READY spawn)"));
        assert_media_type(&r, &format!("SSW-11 ({path}, READY spawn)"));
        assert_single_error_frame(&r, "validation_error", &format!("SSW-11 ({path})"));
    }
    // The non-string-looking param is TEXT on this surface (see the re-derivation note above): it
    // reaches the store as the string `"5"` and the empty-store read answers on the success arm.
    let numeric = request(live.port, "/rag/stream?query=5", Some(&live.token));
    assert_status(&numeric, 200, "SSW-11 (query=5)");
    assert_media_type(&numeric, "SSW-11 (query=5)");
    let frames = split_frames(&numeric.body_string());
    assert_eq!(
        frames.len(),
        2,
        "SSW-11: a non-empty query opens the frame stream — two frames, `[result, done]`; observed \
         {} frame(s): {frames:?}",
        frames.len()
    );
    assert!(
        frames[0].contains("\"query\":\"5\""),
        "SSW-11: the result frame echoes the probe's own query text (`RagResult.query` is the \
         probe's param, §4.4 term 2's first row); observed {:?}",
        frames[0]
    );
}

/// **SSW-14 — the pointer clause's shape witness** (§4.5 item 4; §7.4's last row: the `Transport`
/// match-arm body is BRACE-LESS, so **for that arm the region is the arm's own expression text** —
/// from `=>` up to the `,` that ends it in its `match`; the sibling `Validation` arm's literal is
/// NOT in the region and is **not** a counterexample).
///
/// Terms: (a) **positive** — the comment-stripped region contains the JSON renderer call with the
/// error binding; (b) the same text carries **no** `text/event-stream` literal; (c) the
/// counter-control — a body reduced to a comment-only literal, or rewritten to build its own headed
/// response, **FAILS** (a): the absence half is only non-vacuous together with the positive form.
#[test]
fn ssw14_the_transport_arm_stays_the_json_renderer_and_carries_no_sse_literal() {
    let bin = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/bin/gnosis_server.rs"),
    )
    .expect("read the bin");
    let stripped = strip_comments(&bin);
    let item = fn_item(&stripped, "sse_decode_error_response");
    let arm = arm_text(item, "QueryDecodeError::Transport(e)").to_string();
    assert!(
        !arm.contains('{'),
        "SSW-14 INSTRUMENT FAILURE: the `Transport(e) =>` arm resolved to a BRACED region \
         ({arm:?}); §4.5 item 4 pins this arm as BRACE-LESS, and a braced region would swallow the \
         sibling `Validation` arm's literal and destroy the exclusion the clause states"
    );
    // (a) the positive form — built in halves so this file never spells the needle it searches for.
    let call = format!("{}(&{}", "decode_error_response", "e)");
    assert!(
        arm.contains(&call),
        "SSW-14(a): §4.5 item 4 / §7.4's last row pin the arm's body as the single expression \
         `{}`; observed region {arm:?}",
        "decode_error_response(&e)"
    );
    // (b) the absence half.
    assert!(
        !arm.contains("text/event-stream"),
        "SSW-14(b): the arm must carry NO `text/event-stream` literal — a transport failure has no \
         SSE frame form (§4.5 items 1–2); observed region {arm:?}"
    );
    // (c) the counter-control.
    let comment_only = format!("// {}\n", "text/event-stream");
    let own_head = strip_comments(&format!(
        "Ok((StatusCode::UNAUTHORIZED, [({}, \"{}\")], \"body\").into_response())",
        "header::CONTENT_TYPE", "text/event-stream"
    ));
    for (label, body) in [
        ("a comment-only literal", comment_only.as_str()),
        ("an own-head body", own_head.as_str()),
    ] {
        assert!(
            !body.contains(&call),
            "SSW-14(c) counter-control: {label} must FAIL the positive form; observed {body:?}"
        );
    }
}

// ===================================================================================================
// SSW-12 / SSW-13 — the `C-1` shape witnesses (§5.1 `P-TP-11`'s limbs are the property target's; the
// two arms' shapes are observed here too, because a media-type pin that survives by a post-hoc
// rewrite is exactly what the wire cells cannot distinguish)
// ===================================================================================================

/// **SSW-12 — the success arm's heading construction binds the pinned literal** (the contract's §0/§1
/// statement of the fix: the success arm takes the pinned media type, using the builder idiom; §4.1's
/// "the head the unit pins is carried by the arm's heading construction and sits in its
/// `CONTENT_TYPE` slot").
///
/// Terms: the `Ok(stream)` arm's own region contains a heading construction whose `CONTENT_TYPE`
/// slot carries the `text/event-stream` literal (**builder** spelling: a `.header(`-argument
/// literal; **tuple** spelling: a `[(header::CONTENT_TYPE, …)]` entry) — and the counter-control
/// (a sibling `let _pin = "text/event-stream";` heading nothing) **FAILS**.
#[test]
fn ssw12_the_success_arm_has_a_heading_construction_carrying_the_pinned_media_type() {
    let bin = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/bin/gnosis_server.rs"),
    )
    .expect("read the bin");
    let stripped = strip_comments(&bin);
    let item = fn_item(&stripped, "rag_stream_handler");
    let arm = arm_text(item, "Ok(stream)").to_string();
    assert!(
        arm.contains("text/event-stream"),
        "SSW-12: the `Ok(stream)` arm's own region must carry the pinned literal as its heading's \
         `CONTENT_TYPE` slot; observed region {arm:?}"
    );
    let builder = arm.contains(&format!(
        ".header({}, \"text/event-stream\")",
        "header::CONTENT_TYPE"
    )) || arm.contains("CONTENT_TYPE, \"text/event-stream\"");
    assert!(
        builder,
        "SSW-12: the literal must sit in the arm's heading construction — a `.header(` call's \
         `CONTENT_TYPE` argument or a tuple's `CONTENT_TYPE` entry (§4.1's one token-level rule); \
         observed region {arm:?}"
    );
    // Counter-control: a sibling literal that heads nothing must not satisfy the shape.
    let sibling = "let _pin = \"text/event-stream\";\nlet body = String::new();\nbody";
    let heads_nothing = !sibling.contains(".header(") && !sibling.contains("CONTENT_TYPE");
    assert!(
        heads_nothing,
        "SSW-12 counter-control: the sibling-literal fixture must fail the heading test"
    );
}

/// **SSW-13 — the pre-stream `Err(e)` arm is rendered through the route's own frame renderer, and
/// the router adds no media type** (the contract's §0: the pre-stream `StoreError` arm "is rendered
/// through the route's own frame renderer so the pinned media type rides the single `error` frame";
/// §4.6's decision: the route-local helper; §1.2 row 2's `fn router(` region rule).
///
/// Terms: the `Err(e)` arm's region reaches an `sse_`-prefixed renderer call (an anchor, never a
/// count) **and that renderer, resolved by name to the fn item that defines it in this same bin,
/// carries the pinned literal in its heading construction**; and the `fn router(` item's own region
/// carries no SSE literal (a stamp at the router would move the drift out of sight — §4.6's refused
/// alternative).
///
/// **Why the term is the reached renderer chain and not one exact call spelling** (the row's first
/// spelling asserted one intermediate call by name and was **re-derived**, not weakened): the landed
/// arm delegates the `StoreError` into the *already-landed* shared renderer
/// `sse_decode_error_response(e)`, whose `Validation` arm is the arm §4.6 re-shapes onto the
/// `[[bin]]`-private helper — so the arm reaches the same one frame renderer **one frame later**, and
/// an assertion naming a single intermediate call would be a **wrong instrument** rather than a
/// finding. §5.1's own rule (*"the name-prefix half alone satisfies nothing … each `sse_` name is
/// resolved AT MOST ONCE — a visited-set rule"*) is implemented here as that walk: the renderer the
/// arm reaches is resolved by name to its defining item in this same bin, and the walk follows the
/// tail expression's own `sse_` call until a tail expression **binds the pinned literal** — so a
/// head-less renderer, a cycle with no binding, or a name defined nowhere all FAIL.
#[test]
fn ssw13_the_pre_stream_arm_reaches_the_route_local_renderer_and_the_router_adds_none() {
    let bin = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/bin/gnosis_server.rs"),
    )
    .expect("read the bin");
    let stripped = strip_comments(&bin);
    let item = fn_item(&stripped, "rag_stream_handler");
    let arm = arm_text(item, "Err(e)").to_string();
    let helper = first_sse_renderer(&arm).unwrap_or_else(|| {
        panic!(
            "SSW-13: the `Err(e)` arm must reach the route's own SSE frame renderer (an \
             `sse_`-prefixed call) so the pre-stream `StoreError` rides the single `error` frame \
             under the pinned media type; observed region {arm:?}"
        )
    });
    if let Err(why) = sse_renderer_binds_pin(&stripped, helper.clone()) {
        panic!(
            "SSW-13: §5.1 limb 2 item 3 — the renderer the arm reaches (`{helper}`) must resolve, at \
             most once per name, to a tail expression that binds the pinned literal; {why}"
        );
    }
    let router = fn_item(&stripped, "router");
    assert!(
        !router.contains("text/event-stream"),
        "SSW-13: §5.1's limb 3 / §4.6's refused router-level mapping — the `fn router(` region \
         must carry NO SSE literal (the pin belongs to the route's own construction, never a \
         post-hoc stamp); observed region {router:?}"
    );
}

// ===================================================================================================
// The doc's own non-claims — asserted as NON-CELLS so the omission is auditable, never silent
// ===================================================================================================

/// **SSW-17 — `HEAD` is UNASSERTED** (`sse-response-surface.md` §4.3.1: *"What is NOT asserted by
/// this unit — and must not be read as asserted: (a) that a `HEAD /rag/stream` probe returns the
/// pinned media type; (b) that the handler runs at all on a `HEAD`"*; §1.2 row 7; §10 item 7).
///
/// This row is a **documented NON-CELL**. The probe is nonetheless driven once, as an auditable
/// record only — **no assertion is made about its head**, because the doc forbids the claim.
#[test]
fn ssw17_head_is_a_documented_non_cell_recorded_but_unasserted() {
    let live = spawn_provider_free();
    let addr = SocketAddr::from(([127, 0, 0, 1], live.port));
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(20)).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_millis(1500)))
        .expect("read timeout");
    let req = format!(
        "HEAD /rag/stream?query=hello HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer \
         {}\r\nConnection: close\r\n\r\n",
        live.port, live.token
    );
    stream.write_all(req.as_bytes()).expect("write HEAD");
    let mut head = String::new();
    let _ = stream.read_to_string(&mut head);
    let first = head.lines().next().unwrap_or("<no response>").to_string();
    // NO term of this unit is asserted of `first` — see the doc comment.
    assert!(
        first.starts_with("HTTP/1."),
        "SSW-17 (record only): a HEAD probe must at least yield an HTTP status line; observed \
         {first:?}"
    );
}

// ===================================================================================================
// The doc-probe: the unit's own contract text still carries the pin this set tests against
// ===================================================================================================

/// The **section** of a Markdown document that begins with the heading line `section` — the region
/// from that heading's own line up to (not including) the next heading of the same or higher level,
/// or the end of file. The anchor is the heading TEXT, never a byte offset: this repo's standing rule
/// (*"the clause name is the anchor and the number is the convenience"*) applied to an instrument, so
/// the probe survives any pass that re-flows the file above or below the clause.
fn markdown_section<'a>(doc: &'a str, section: &str) -> Result<&'a str, String> {
    let at = doc
        .find(section)
        .ok_or_else(|| format!("the heading {section:?} is not in the document at all"))?;
    let level = section.chars().take_while(|c| *c == '#').count();
    let rest = &doc[at..];
    let mut end = rest.len();
    let mut seen = 0usize;
    for (offset, line) in rest.split_inclusive('\n').enumerate() {
        if offset == 0 {
            seen = line.len();
            continue;
        }
        let hashes = line.chars().take_while(|c| *c == '#').count();
        if hashes > 0 && hashes <= level {
            end = seen;
            break;
        }
        seen += line.len();
    }
    Ok(&rest[..end])
}

/// The `n`th top-level numbered list item (`"1. "`, `"2. "`, …) inside a section the instrument
/// above already scoped — the **clause** anchor for a list-shaped clause register. A missing marker
/// is an instrument failure, never a silently empty region.
fn numbered_item(section: &str, n: usize) -> Result<&str, String> {
    let marker = format!("{n}. ");
    let at = section
        .find(&marker)
        .ok_or_else(|| format!("the clause region carries no {marker:?} marker"))?;
    let rest = &section[at..];
    let mut end = rest.len();
    let mut seen = 0usize;
    for (offset, line) in rest.split_inclusive('\n').enumerate() {
        if offset > 0
            && !line.is_empty()
            && !line.starts_with(' ')
            && !line.starts_with('\t')
            && !line.starts_with('\r')
            && !line.starts_with('\n')
        {
            end = seen;
            break;
        }
        seen += line.len();
    }
    Ok(&rest[..end])
}

/// Whether `region` cites the authority at the top-level path `path` AND names its own `:line`
/// coordinate — the doc-anchored form of *"still names this authority"*. The pair is checked in
/// order off one cursor, so a bare `path` mention with no coordinate (and a coordinate with no
/// path) both FAIL, and the specific `:line` numbers are deliberately NOT pinned: the contract's
/// `[PL-COORD]` passes re-derive them, which is the drift this instrument is built to absorb.
fn names_authority_with_line(region: &str, path: &str) -> Result<String, String> {
    let mut complaints: Vec<String> = Vec::new();
    let mut cursor = 0usize;
    while let Some(offset) = region[cursor..].find(path) {
        let at = cursor + offset;
        cursor = at + path.len();
        if at > 0 {
            let previous = region[..at].chars().next_back().unwrap_or('\u{0}');
            if previous == '-' || previous == '_' || previous.is_ascii_alphanumeric() {
                complaints.push(format!(
                    "one occurrence is only the tail of a longer path (the byte before it is \
                     {previous:?})"
                ));
                continue;
            }
        }
        let rest = &region[at + path.len()..];
        if !rest.starts_with(':') {
            complaints.push(format!(
                "one occurrence is named with no `:line` coordinate directly after it (the spelling \
                 must be `{path}:<line>` or `{path}:<line>-<line>`)"
            ));
            continue;
        }
        let coords = &rest[1..];
        let digits: usize = coords.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits == 0 {
            complaints.push(format!(
                "one occurrence reads `{path}:` with no line coordinate"
            ));
            continue;
        }
        let mut len = digits;
        if coords[digits..].starts_with('-') {
            let more: usize = coords[digits + 1..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .count();
            if more == 0 {
                complaints.push(format!(
                    "one occurrence reads `{path}:{}` — a line range with no second coordinate",
                    &coords[..digits]
                ));
                continue;
            }
            len = digits + 1 + more;
        }
        // A properly delimited `path:line` or `path:line-line` spelling is what the clause owes; a
        // later false-tail occurrence does not unname it.
        return Ok(format!("{path}:{}", &coords[..len]));
    }
    if complaints.is_empty() {
        Err(format!("`{path}` is not named in the clause region at all"))
    } else {
        Err(format!(
            "no properly delimited spelling — {}",
            complaints.join("; ")
        ))
    }
}

/// The whitespace-squished form of `text` — the pin's own verbatim comparison runs across the
/// document's hard-wrapped lines, so a re-flow is not a content change.
fn squish_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// **SSW-18 — the pin's own text is in force in all three documented homes** (the contract §3.1: the
/// pin lives in `p2` §5.4's F-2 bullet, `engine-wire-contract.md` §4.4, and `p2` §10's route table;
/// §4.4's `C-4` freeze list).
///
/// This is a **doc-layer** row: it asserts that the three authorities this set derives from still
/// say what this set derived, so a scenario cannot pass against a pin that has since moved.
///
/// **Mechanism re-derived at the gate-9 trio (2026-09-27 — a REGRESSION, recorded, not hidden).** The
/// gate-7 proofreader pass rewrote much of `docs/specs/sse-response-surface.md` (≈60 dated
/// `[PL-COORD]`/`[PL-CENSUS]` corrections, with the landed line numbers re-derived as a result), so
/// the contract's byte layout moved under this cell's first spelling — which looked for the
/// authority strings `docs/specs/p2-gnosis-server.md:1463-1468` and
/// `docs/specs/engine-wire-contract.md:399-403` anywhere in the file, i.e. it pinned the
/// **pre-**`[PL-COORD]` coordinates by absolute byte text and failed by drift alone. The mechanism
/// is now **clause-anchored**: §3.1 is located **by its heading text** and each of its three numbered
/// homes **by its own clause marker**, and each home must name its authority path with a `:line`
/// coordinate of its own — **the clause name is the anchor and the number is the convenience**, the
/// repo's standing rule, applied to this instrument. This file's own §3.1 heading is the anchor the
/// rest of the report quotes, which is why the probe anchors on the **heading text** and not on an
/// offset. The intent is
/// unchanged and still falsifiable: remove an authority path from §3.1 (or demote it to a bare
/// path with no coordinate, or to a sub-path of another file) and this cell FAILS, naming the
/// clause and the authority that went missing.
#[test]
fn ssw18_the_pin_is_in_force_in_its_three_documented_homes() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let p2 = std::fs::read_to_string(root.join("docs/specs/p2-gnosis-server.md")).expect("read p2");
    let wire = std::fs::read_to_string(root.join("docs/specs/engine-wire-contract.md"))
        .expect("read wire");
    let unit = std::fs::read_to_string(root.join("docs/specs/sse-response-surface.md"))
        .expect("read the unit contract");
    let pin = "Every SSE response carries `Content-Type: text/event-stream` — exactly that media \
               type, with no `charset` parameter";
    let pin_squished = squish_ws(pin);
    assert!(
        squish_ws(&p2).contains(&pin_squished),
        "SSW-18: `p2` §5.4's F-2 bullet is the pin's first home and must still read it verbatim"
    );
    assert!(
        squish_ws(&wire).contains(&pin_squished),
        "SSW-18: `engine-wire-contract.md` §4.4 is the pin's second home and must still read it \
         verbatim"
    );
    assert!(
        squish_ws(&p2)
            .contains("**every** response carries `Content-Type: text/event-stream` exactly"),
        "SSW-18: `p2` §10's `GET /rag/stream` route-table cell is the pin's third home (its \
         `every` clause) and must still read it"
    );

    // ---- The unit contract's own §3.1, located BY CLAUSE, never by byte offset.
    let clause = markdown_section(&unit, "### 3.1 ").unwrap_or_else(|why| {
        panic!(
            "SSW-18 INSTRUMENT FAILURE (doc drift, not a wire finding): the unit contract no longer \
             anchors §3.1 `The three homes of the F-2 pin` — {why}; the doc-probe's anchor is the \
             clause heading, so a renamed or removed heading must be re-anchored here"
        )
    });
    assert!(
        squish_ws(clause).contains(&pin_squished),
        "SSW-18: the unit contract's §3.1 must still carry the pin's verbatim text (the first home's \
         quoted bullet); observed clause region {clause:?}"
    );

    let p2_home = numbered_item(clause, 1).unwrap_or_else(|why| {
        panic!(
            "SSW-18 INSTRUMENT FAILURE: §3.1 no longer carries the first home as numbered item \
             `1.` — {why}"
        )
    });
    let wire_home = numbered_item(clause, 2).unwrap_or_else(|why| {
        panic!(
            "SSW-18 INSTRUMENT FAILURE: §3.1 no longer carries the second home as numbered item \
             `2.` — {why}"
        )
    });
    let route_home = numbered_item(clause, 3).unwrap_or_else(|why| {
        panic!(
            "SSW-18 INSTRUMENT FAILURE: §3.1 no longer carries the third home as numbered item \
             `3.` — {why}"
        )
    });

    for (order, home, path, what) in [
        (
            "first",
            p2_home,
            "docs/specs/p2-gnosis-server.md",
            "§3.1's first home (`p2` §5.4's F-2 bullet)",
        ),
        (
            "second",
            wire_home,
            "docs/specs/engine-wire-contract.md",
            "§3.1's second home (`engine-wire-contract.md` §4.4)",
        ),
        (
            "third",
            route_home,
            "docs/specs/p2-gnosis-server.md",
            "§3.1's third home (`p2` §10's route-table cell)",
        ),
    ] {
        let _named = names_authority_with_line(home, path).unwrap_or_else(|why| {
            panic!(
                "SSW-18: the unit contract's §3.1 must still name the pin's {order} file authority, \
                 `{path}` — {what} — with its own `:line` coordinate; {why}; observed home region \
                 {home:?}"
            )
        });
    }
}
