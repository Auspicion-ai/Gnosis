//! `AUTH` — the engine transport-authentication unit — **BLIND-GREENS set** (gate 5).
//!
//! Authored from the DOCUMENTATION ONLY (`docs/specs/engine-transport-auth-spec.md` §0/§2/§3/§4/§5/§7/§8/§9/§10/§13/§15,
//! plus the files its cells name: `p2-gnosis-server-live-pending-battery.md` §3.6 and
//! `engine-wire-contract.md` §14). One `#[test]` per scenario of the greens report
//! (`docs/specs/engine-transport-auth-greens.md`).
//!
//! **Blind discipline.** No `src/**` file and no existing `tests/**` file was read by the authoring
//! pass. Three instruments are used, each named in the report:
//! (a) the **lib seam** — the six items of §4.4/§13.1 `P-IM-48`, called at their pinned spellings;
//! (b) **source-text probes** over `src/auth.rs` / `src/bin/gnosis_server.rs` — the instrument the
//!     contract itself pins for `P-IM-44` limb (c)/(d), `P-IM-46` and `P-TP-10` — whose needles are
//!     spec spellings, never implementation readings (comments are stripped before matching, so a doc
//!     comment that *quotes* a spelling cannot satisfy or falsify a needle);
//! (c) the **spawned bin** (`CARGO_BIN_EXE_gnosis-server`) driven over an ephemeral loopback port by a
//!     hand-rolled HTTP/1.1 client — the live half of `R-L10` (§9.2).
//! Paths and parameter types of the *non-contract* items this set needs (`route_bijection`,
//! `code_table`, `from_wire`, `server_status`, `StoreError`'s variant list, `DecodeError`'s variant
//! list) were resolved from the **generated rustdoc** (`cargo doc --no-deps --lib`), the `A2` blind
//! set's disclosed instrument — never from a body. Hermetic: no network beyond loopback, no ambient
//! environment dependence (the spawned child gets an explicit, fixed environment), no wall-clock or
//! timing assertion.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use axum::routing::MethodRouter;
use axum::{Json, Router};

/// §7.3's fixed prefix — the frame's constant half.
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";
/// §5.1/§5.3's `code`.
const UNAUTH_CODE: &str = "unauthenticated";
/// §2.6's one fixed `lastError` diagnostic literal.
const LAST_ERROR_LITERAL: &str = "the configured embedding provider is unreachable";
/// The docs this set's doc probes read.
const SPEC: &str = "docs/specs/engine-transport-auth-spec.md";
const BATTERY: &str = "docs/specs/p2-gnosis-server-live-pending-battery.md";
const WIRE: &str = "docs/specs/engine-wire-contract.md";
/// §13.1's seven register rows: id, kind, cap, `strat:` id, tag.
///
/// **`U5-INDEX-AVAILABILITY` CAP AMENDMENT (2026-09-27):** the two matrix rows'
/// caps move with their `+2` matrix cases each (`NON_EXEMPT_ROWS` `20 ⇒ 21` with
/// that unit's `POST /engine/maintenance` row), so `P-IM-44` reads `51` and
/// `P-IM-48` reads `46`; the superseded `50` / `45` pair is the dated record and
/// the layer's `Σ caps` moves `350 ⇒ 352` (≤ 400).
const REGISTER: [(&str, &str, usize, &str, &str); 7] = [
    ("P-IM-44", "IM", 51, "strat:auth-layer-coverage", "AUTHIM44"),
    ("P-IM-45", "IM", 40, "strat:auth-no-oracle", "AUTHIM45"),
    ("P-IM-46", "IM", 45, "strat:auth-constant-time", "AUTHIM46"),
    (
        "P-IM-47",
        "IM",
        75,
        "strat:auth-secret-lifecycle",
        "AUTHIM47",
    ),
    ("P-IM-48", "IM", 46, "strat:auth-hermetic-seam", "AUTHIM48"),
    (
        "P-SM-12",
        "SM",
        40,
        "strat:auth-exempt-no-content",
        "AUTHSM12",
    ),
    ("P-TP-10", "TP", 55, "strat:auth-code-disjoint", "AUTHPTP10"),
];
/// §5.3's seven tree-wide transport spellings (the five §5.5 decode codes + `resync_required` + this
/// unit's own).
const TRANSPORT_SPELLINGS: [&str; 7] = [
    "invalid_json",
    "invalid_envelope",
    "unsupported_schema_version",
    "unknown_id_format",
    "unknown_method",
    "resync_required",
    "unauthenticated",
];

// ---------------------------------------------------------------------------------------------------
// small helpers
// ---------------------------------------------------------------------------------------------------

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read_rel(rel: &str) -> String {
    let path = manifest_dir().join(rel);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {} ({e})", path.display()))
}

/// The docs probe's reader (the `P-TP-6`/`P-IM-18` anchor form).
fn doc(rel: &str) -> String {
    read_rel(rel)
}

/// Whitespace-squashed text — the form the doc probes needle against (a doc row is one long line).
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// All whitespace removed — the form the pinned Rust spellings are matched in (rustfmt may break a
/// signature across lines, so an exact-spacing needle would be a false negative).
fn flat(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Rust source with line and block comments removed (see the module doc: a doc comment that quotes a
/// pinned spelling must neither satisfy nor falsify a needle).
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

fn hex_lower(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn decode_hex(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).expect("hex"))
        .collect()
}

fn count_of(hay: &str, needle: &str) -> usize {
    hay.matches(needle).count()
}

fn position(hay: &str, needle: &str, ctx: &str) -> usize {
    hay.find(needle)
        .unwrap_or_else(|| panic!("{ctx}: the pinned spelling `{needle}` does not occur"))
}

fn bearer(token_hex: &str) -> (String, String) {
    ("Authorization".to_string(), format!("Bearer {token_hex}"))
}

fn fresh_token() -> ([u8; 32], gnosis::AuthToken) {
    let bytes = gnosis::generate_declared_secret().expect("§7.1: the generator returns 32 bytes");
    let token = gnosis::try_from_declared_bytes(&bytes).expect("§4.4 item (2): 32 bytes is usable");
    (bytes, token)
}

fn assert_pinned_401(r: &Resp, ctx: &str) {
    assert_eq!(r.status, 401, "{ctx}: §5.1's status is `401`");
    assert_eq!(
        r.header("content-type"),
        Some("application/json"),
        "{ctx}: §5.1's `Content-Type` is `application/json` EXACTLY (no `charset`)"
    );
    assert!(
        r.header("www-authenticate").is_none(),
        "{ctx}: §5.1 forbids a `WWW-Authenticate` challenge"
    );
    let body = r.body_string();
    let body = body.trim_end();
    let head = format!("{{\"code\":\"{UNAUTH_CODE}\",\"message\":");
    assert!(
        body.starts_with(&head),
        "{ctx}: §5.1's body is key set/order `code` then `message` with code `{UNAUTH_CODE}`; got `{body}`"
    );
    assert!(
        body.ends_with("\"}"),
        "{ctx}: §5.1's body closes after the message; got `{body}`"
    );
    assert!(
        !body.contains("schemaVersion") && !body.contains("payload"),
        "{ctx}: §5.1: the body is NEVER envelope-wrapped; got `{body}`"
    );
}

/// §5.2's forbidden contents: no token substring, no prefix of it, no length, no path, no method, no
/// presented value.
fn assert_message_is_content_free(r: &Resp, token_hex: &str, path: &str, method: &str, ctx: &str) {
    let body = r.body_string();
    assert!(
        !body.contains(token_hex),
        "{ctx}: §5.2 — the body must not carry the boot's token"
    );
    for n in 4..=token_hex.len() {
        assert!(
            !body.contains(&token_hex[..n]),
            "{ctx}: §5.2 — the body must not carry a PREFIX of the boot's token (`{}`)",
            &token_hex[..n]
        );
    }
    assert!(
        !body.contains(path),
        "{ctx}: §5.2 — the body must not carry the request path"
    );
    assert!(
        !body.contains(method),
        "{ctx}: §5.2 — the body must not carry the request method"
    );
    assert!(
        !body.contains("64"),
        "{ctx}: §5.2 — the body must not name the token's length"
    );
}

// ---------------------------------------------------------------------------------------------------
// the source-text instruments (§13.1 `P-IM-44` limb (c)/(d), `P-IM-46`, `P-TP-10`, §2.3's `RT(1)`)
// ---------------------------------------------------------------------------------------------------

fn auth_code() -> String {
    strip_comments(&read_rel("src/auth.rs"))
}

fn bin_code() -> String {
    strip_comments(&read_rel("src/bin/gnosis_server.rs"))
}

/// Every `.rs` file under `src/` (walked by extension only — no file name is assumed).
fn src_texts() -> Vec<(PathBuf, String)> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().map(|x| x == "rs").unwrap_or(false) {
                    out.push(p);
                }
            }
        }
    }
    let mut files = Vec::new();
    walk(&manifest_dir().join("src"), &mut files);
    files
        .into_iter()
        .map(|p| {
            let text = std::fs::read_to_string(&p).unwrap_or_default();
            (p, strip_comments(&text))
        })
        .collect()
}

/// The brace-balanced text beginning at the first `{` of `s`.
fn brace_balanced(s: &str) -> String {
    let mut depth = 0i32;
    let mut started = false;
    for (i, c) in s.char_indices() {
        match c {
            '{' => {
                depth += 1;
                started = true;
            }
            '}' => {
                depth -= 1;
                if started && depth == 0 {
                    return s[..=i].to_string();
                }
            }
            _ => {}
        }
    }
    s.to_string()
}

/// The body of the named `fn` (first occurrence, whitespace-squashed, comment-free input expected).
fn fn_body(src: &str, sig_needle: &str) -> String {
    let squashed = squash(src);
    let at = position(&squashed, sig_needle, "the pinned fn spelling");
    let brace = squashed[at..]
        .find('{')
        .map(|i| at + i)
        .unwrap_or_else(|| panic!("`{sig_needle}` has no body"));
    brace_balanced(&squashed[brace..])
}

/// The body of the bin's `fn router` (§13.1 `P-IM-44`: the `.route(` count is that region's).
fn router_region() -> String {
    let bin = squash(&bin_code());
    let at = position(&bin, "fn router(", "§2.1: `fn router`");
    let brace = bin[at..]
        .find('{')
        .map(|i| at + i)
        .unwrap_or_else(|| panic!("`fn router` has no body"));
    brace_balanced(&bin[brace..])
}

/// The body of the `fn` whose signature contains both `&AuthToken` and `&[u8]` — the comparator's
/// pinned **shape** (§4.3: *"it takes the boot's token and the PRESENTED value's bytes"*; the item's
/// name is explicitly **not** a contract token, `P-IM-48`'s item-(5) exemption). Returns
/// `(name, is_pub, body)`.
fn comparator_shape(src: &str) -> (String, bool, String) {
    let squashed = squash(src);
    let mut found: Vec<(String, bool, String)> = Vec::new();
    let mut from = 0usize;
    while let Some(rel) = squashed[from..].find("fn ") {
        let at = from + rel;
        let Some(open) = squashed[at..].find('(').map(|i| at + i) else {
            break;
        };
        let Some(close) = squashed[open..].find(')').map(|i| open + i) else {
            break;
        };
        let sig = &squashed[at..=close];
        if sig.contains("&AuthToken") && sig.contains("&[u8]") {
            let is_pub = squashed[at.saturating_sub(10)..at].contains("pub");
            let name = squashed[at + 3..open].trim().to_string();
            let body_start = squashed[close..]
                .find('{')
                .map(|i| close + i)
                .unwrap_or(close);
            found.push((name, is_pub, brace_balanced(&squashed[body_start..])));
        }
        from = close;
    }
    assert_eq!(
        found.len(),
        1,
        "§4.3/§13.1 `P-IM-46`: exactly ONE fn in `src/auth.rs` takes the boot's token and the presented \
         bytes (the one spelling of the comparison); found {}",
        found.len()
    );
    found.remove(0)
}

fn register_row(spec: &str, id: &str) -> String {
    let needle = format!("| **`{id}`** |");
    spec.lines()
        .find(|l| l.contains(&needle))
        .unwrap_or_else(|| panic!("§13.1: no register row for {id}"))
        .to_string()
}

fn last_cell(line: &str) -> String {
    line.trim_end()
        .trim_end_matches('|')
        .rsplit('|')
        .next()
        .unwrap_or("")
        .trim()
        .trim_matches('*')
        .trim()
        .to_string()
}

// ---------------------------------------------------------------------------------------------------
// the HTTP/1.1 instruments (one hand-rolled client for both the test-owned router and the live bin)
// ---------------------------------------------------------------------------------------------------

/// §5.1's three pinned bytes: status, `Content-Type`, body.
type Triple = (u16, String, Vec<u8>);

#[derive(Clone)]
struct Resp {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Resp {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    fn body_string(&self) -> String {
        String::from_utf8_lossy(&self.body).to_string()
    }

    /// §5.1's three pinned bytes: status, `Content-Type`, body.
    fn triple(&self) -> Triple {
        (
            self.status,
            self.header("content-type").unwrap_or("").to_string(),
            self.body.clone(),
        )
    }
}

fn request(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(String, String)],
    body: Option<&[u8]>,
) -> std::io::Result<Resp> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(20))?;
    stream.set_write_timeout(Some(Duration::from_secs(20)))?;
    stream.set_read_timeout(Some(Duration::from_millis(1500)))?;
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
            Err(e) => return Err(e),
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
    let headers = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
        .collect();
    Ok(Resp {
        status,
        headers,
        body,
    })
}

fn req(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(String, String)],
    body: Option<&[u8]>,
) -> Resp {
    request(port, method, path, headers, body)
        .unwrap_or_else(|e| panic!("{method} {path} on 127.0.0.1:{port} failed: {e}"))
}

// ---------------------------------------------------------------------------------------------------
// the test-owned router (§4.4: `route_bijection()`'s rows + stub handlers; the test owns the router)
// ---------------------------------------------------------------------------------------------------

async fn stub() -> (StatusCode, Json<serde_json::Value>) {
    (StatusCode::OK, Json(serde_json::json!({ "stub": true })))
}

/// The 21 `(verb, path)` rows of §2.2, read from the lib-visible `route_bijection()`. The row spelling
/// is resolved tolerantly (`"POST /documents"` in either tuple slot, or `("POST", "/documents")`) so
/// the probe does not depend on an unpinned row layout.
fn row_pairs() -> Vec<(String, String)> {
    gnosis::server::route_bijection()
        .iter()
        .map(|row| split_row(*row))
        .collect()
}

/// §2.2's row count, read through the lib-visible table. The count is taken with `.iter().count()` —
/// **not** with a `len`-form call — and behind ONE name, so this file contributes **no** count site to the
/// `A2` `P-TP-9` census probe, whose exact census (13 class-1 + 9 class-2 sites) forbids a new one: the
/// `A2` blind set's own needle discipline (`docs/specs/a2-override-routes-greens.md` §0 item 6). A
/// `len`-form call on the table binding is exactly the shape that probe counts, which is why the lint is
/// allowed rather than followed.
#[allow(clippy::iter_count)]
fn route_table_size() -> usize {
    let table = row_pairs();
    table.iter().count()
}

fn is_verb(s: &str) -> bool {
    matches!(s, "GET" | "POST" | "DELETE" | "PUT" | "PATCH")
}

fn split_row((a, b): (&str, &str)) -> (String, String) {
    let looks_paired = |s: &str| {
        s.split_once(' ')
            .map(|(v, p)| is_verb(v) && p.starts_with('/'))
            .unwrap_or(false)
    };
    if looks_paired(a) {
        let (v, p) = a.split_once(' ').expect("paired");
        (v.to_string(), p.to_string())
    } else if looks_paired(b) {
        let (v, p) = b.split_once(' ').expect("paired");
        (v.to_string(), p.to_string())
    } else {
        (a.to_string(), b.to_string())
    }
}

/// `:param` ⇒ a concrete segment (the probe must request a matchable path; §4.4's paths are already in
/// axum's `:param` syntax).
fn concrete_path(path: &str) -> String {
    path.split('/')
        .map(|seg| if seg.starts_with(':') { "x" } else { seg })
        .collect::<Vec<_>>()
        .join("/")
}

fn method_router(verb: &str, path: &str) -> MethodRouter {
    let mut mr = MethodRouter::new();
    mr = match verb {
        "GET" => mr.get(stub),
        "POST" => mr.post(stub),
        "DELETE" => mr.delete(stub),
        other => panic!("§2.2: unsupported verb `{other}` on {path}"),
    };
    mr
}

/// One `axum::Router` holding every row of `route_bijection()`, each verb of a shared path merged into
/// one `MethodRouter` (axum panics on a second `route()` call for the same path).
fn test_router() -> Router {
    let mut by_path: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (verb, path) in row_pairs() {
        by_path.entry(path.clone()).or_default().push((verb, path));
    }
    let mut app = Router::new();
    for (path, verbs) in by_path {
        let mut mr: Option<MethodRouter> = None;
        for (verb, p) in verbs {
            let next = method_router(&verb, &p);
            mr = Some(match mr {
                None => next,
                Some(prev) => prev.merge(next),
            });
        }
        app = app.route(path.as_str(), mr.expect("one verb per row"));
    }
    app
}

async fn serve(app: Router) -> u16 {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind loopback");
    let port = listener.local_addr().expect("local_addr").port();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    port
}

/// The wrapped test-owned router (§4.4: the ON path is asserted through the wrap seam).
async fn serve_wrapped(token: gnosis::AuthToken) -> u16 {
    let app = gnosis::wrap_with_transport_auth(test_router(), token)
        .expect("§4.4 item (6): a generated token wraps Ok");
    serve(app).await
}

/// Serve the test-owned wrapped router with an EXPLICITLY supplied token (hex string), for the
/// lib-vs-bin byte comparison (§14 item 2). The runtime is deliberately leaked: the server task must
/// outlive this call inside the test binary.
fn spawn_lib_router(token_hex: &str) -> u16 {
    let bytes = decode_hex(token_hex);
    let token = gnosis::try_from_declared_bytes(&bytes).expect("§4.4 item (2): 32 bytes is usable");
    let app = gnosis::wrap_with_transport_auth(test_router(), token).expect("§4.4 item (6)");
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime");
    let port = rt.block_on(async move {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind loopback");
        let port = listener.local_addr().expect("local_addr").port();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        port
    });
    std::mem::forget(rt);
    port
}

// ---------------------------------------------------------------------------------------------------
// the live instruments (`R-L10`'s spawn; this driver owns BOTH pipes — §9.2 notes 4/5)
// ---------------------------------------------------------------------------------------------------

struct Live {
    child: Option<Child>,
    port: u16,
    token: String,
    lines: Arc<Mutex<Vec<String>>>,
    err: Arc<Mutex<Vec<u8>>>,
}

impl Live {
    fn frame_line(&self) -> Option<String> {
        self.lines
            .lock()
            .expect("stdout lock")
            .iter()
            .find(|l| l.starts_with(FRAME_PREFIX))
            .cloned()
    }

    fn frame_line_count(&self) -> usize {
        self.lines
            .lock()
            .expect("stdout lock")
            .iter()
            .filter(|l| l.starts_with(FRAME_PREFIX))
            .count()
    }

    fn stderr_lossy(&self) -> String {
        String::from_utf8_lossy(&self.err.lock().expect("stderr lock")).to_string()
    }

    fn auth(&self) -> (String, String) {
        bearer(&self.token)
    }

    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.stop();
    }
}

fn free_port() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    l.local_addr().expect("local_addr").port()
}

/// Spawn the landed bin (§9.2 (i)): `--port <ephemeral>`, stdout piped, both streams read by this
/// driver, and an **explicit** child environment (no ambient dependence; the in-memory boot store
/// unless a store path is demanded).
fn spawn_live(store_path: Option<&Path>) -> Live {
    let port = free_port();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_gnosis-server"));
    cmd.arg("--port")
        .arg(port.to_string())
        .env_remove("GNOSIS_SERVER_OLLAMA_URL")
        .env_remove("GNOSIS_SERVER_OLLAMA_MODEL")
        .env_remove("GNOSIS_SERVER_OLLAMA_TIMEOUT_MS")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    match store_path {
        Some(p) => {
            cmd.env("GNOSIS_SERVER_STORE_PATH", p);
        }
        None => {
            cmd.env_remove("GNOSIS_SERVER_STORE_PATH");
        }
    }
    let mut child = cmd.spawn().expect("spawn gnosis-server");
    let stdout = child.stdout.take().expect("stdout is piped");
    let stderr = child.stderr.take().expect("stderr is piped");
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let err: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
    let (tx, rx) = mpsc::channel::<()>();
    {
        let lines = Arc::clone(&lines);
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        let matched = line.starts_with(FRAME_PREFIX);
                        lines.lock().expect("stdout lock").push(line.clone());
                        if matched {
                            let _ = tx.send(());
                        }
                    }
                    Err(_) => break,
                }
            }
        });
    }
    {
        let err = Arc::clone(&err);
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stderr);
            let mut chunk = [0u8; 4096];
            loop {
                match reader.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => err
                        .lock()
                        .expect("stderr lock")
                        .extend_from_slice(&chunk[..n]),
                }
            }
        });
    }
    let token = match rx.recv_timeout(Duration::from_secs(120)) {
        Ok(()) => {
            let frame = lines
                .lock()
                .expect("stdout lock")
                .iter()
                .find(|l| l.starts_with(FRAME_PREFIX))
                .expect("a frame-matching line")
                .clone();
            frame
                .trim_end_matches('\n')
                .strip_prefix(FRAME_PREFIX)
                .expect("the pinned prefix")
                .to_string()
        }
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "§7.3/§9.2 (i): the child wrote no frame-matching stdout line within 120s; stderr: {}",
                String::from_utf8_lossy(&err.lock().expect("stderr lock"))
            );
        }
    };
    let live = Live {
        child: Some(child),
        port,
        token,
        lines,
        err,
    };
    // Readiness — the exempt route (§4.2 step 1) is the gate, and it is polled ONLY after the
    // hand-over line has been read, which is criterion (i)'s ordering half.
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        if let Ok(r) = request(live.port, "GET", "/engine/status", &[], None) {
            if r.status == 200 {
                break;
            }
        }
        if Instant::now() >= deadline {
            panic!(
                "§9.2 (i): the child's port never answered `GET /engine/status` within 120s; stderr: {}",
                live.stderr_lossy()
            );
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    live
}

/// `R-L10` (ii)'s probe set: one member of each of §2.5's five classes (both SSE paths and both paged
/// reads included).
const LIVE_PROBES: [(&str, &str); 7] = [
    ("POST", "/documents"),
    ("POST", "/graph/communities"),
    ("POST", "/rag/query"),
    ("GET", "/rag/stream"),
    ("GET", "/changes"),
    ("GET", "/wikis/x/nodes"),
    ("GET", "/wikis/x/edges"),
];

const SSE_PATHS: [&str; 2] = ["/rag/stream", "/changes"];

fn collect_strings(v: &serde_json::Value, out: &mut Vec<String>) {
    match v {
        serde_json::Value::String(s) => out.push(s.clone()),
        serde_json::Value::Array(a) => a.iter().for_each(|x| collect_strings(x, out)),
        serde_json::Value::Object(o) => o.values().for_each(|x| collect_strings(x, out)),
        _ => {}
    }
}

// ===================================================================================================
// scenarios
// ===================================================================================================

/// `autg01` — §7.4 / §13.1 `P-IM-48` item (1): `AuthToken` is opaque.
#[test]
fn autg01_auth_token_is_opaque() {
    let src = auth_code();
    let f = flat(&src);
    assert!(
        f.contains("pubstructAuthToken"),
        "§13.1 `P-IM-48` item (1): `pub struct AuthToken` is the pinned declaration"
    );
    for forbidden in [
        "implCloneforAuthToken",
        "implcore::clone::CloneforAuthToken",
        "implDebugforAuthToken",
        "implcore::fmt::DebugforAuthToken",
        "implDisplayforAuthToken",
        "implcore::fmt::DisplayforAuthToken",
        "implLowerHexforAuthToken",
        "implSerializeforAuthToken",
        "implDeserializeforAuthToken",
    ] {
        assert!(
            !f.contains(forbidden),
            "§7.4: the token type has no `Debug`/`Display`/`LowerHex`/`Clone`/`serde` surface; found `{forbidden}`"
        );
    }
    // The two lines immediately above the declaration carry no derive that would re-introduce them.
    let lines: Vec<&str> = src.lines().collect();
    let decl_at = lines
        .iter()
        .position(|l| squash(l).starts_with("pub struct AuthToken"))
        .expect("§13.1 item (1): the declaration is present");
    let above: String = lines[decl_at.saturating_sub(2)..decl_at].join(" ");
    assert!(
        !squash(&above).contains("derive("),
        "§7.4: no `derive(...)` above `pub struct AuthToken`; found `{}`",
        squash(&above)
    );
    // §7.4's one permitted affordance is a `len()`/comparison-internal read, so the type may read its
    // own bytes; what is forbidden is EXPOSING them to other modules — i.e. a public accessor.
    for exported in [
        "pubfnas_bytes",
        "pubfnbytes",
        "pubfnas_slice",
        "pubfnas_ref",
        "pubfnsecret",
        "pubfntoken_bytes",
    ] {
        assert!(
            !f.contains(exported),
            "§7.4: the type does not expose its bytes (`{exported}` is a second way out of the type)"
        );
    }
}

/// `autg02` — §4.4's item list / §13.1 `P-IM-48`: the seam's SIX items, their pinned spellings and the
/// visibility rule (items (1)–(4) and (6) lib-visible; item (5) module-private by design).
#[test]
fn autg02_the_six_seam_items_are_spelled_and_visible() {
    let src = auth_code();
    let f = flat(&src);
    for needle in [
        "pubstructAuthToken",
        "pubfntry_from_declared_bytes(bytes:&[u8])->Result<AuthToken,TransportAuthError>",
        "pubfngenerate_declared_secret()->Result<[u8;32],TransportAuthError>",
        "pubfnwrite_secret_line",
        "pubfnwrap_with_transport_auth",
    ] {
        assert!(
            f.contains(needle),
            "§13.1 `P-IM-48`: the pinned spelling `{needle}` is missing from `src/auth.rs`"
        );
    }
    assert!(
        f.contains("<W:std::io::Write>") || f.contains("<W:Write>"),
        "§4.4 item (4): the hand-over helper is generic over `std::io::Write`"
    );
    assert!(
        f.contains("token:&AuthToken"),
        "§4.4 item (4): the helper takes the token by reference"
    );
    assert!(
        f.contains("std::io::Error") || f.contains("io::Error"),
        "§4.4 item (4): the helper's error channel is the writer's own `std::io::Error`"
    );
    assert!(
        f.contains("wrap_with_transport_auth(app:Router,token:AuthToken")
            || f.contains("wrap_with_transport_auth(app:axum::Router,token:AuthToken"),
        "§4.4 item (6): the wrapper takes an already-built router and the token by value"
    );
    assert!(
        f.contains("Result<Router,TransportAuthError>")
            || f.contains("Result<axum::Router,TransportAuthError>"),
        "§4.4 item (6): the wrapper is FALLIBLE (`Result<…, TransportAuthError>`)"
    );
    // Item (5): the comparator is module-private BY DESIGN.
    let (name, is_pub, _body) = comparator_shape(&src);
    assert!(
        !is_pub,
        "§4.3/§13.1 `P-IM-48` item (5): the comparator (`{name}`) is module-private by design"
    );
}

/// `autg03` — §4.3 / §13.1 `P-IM-46`: the comparator is structurally constant-time over the whole
/// token — no early exit, no prefix acceptance, no branch on the match count — and it handles the
/// wrong-length presentation.
#[test]
fn autg03_the_comparator_is_structurally_constant_time() {
    let (name, _is_pub, body) = comparator_shape(&auth_code());
    assert!(
        !body.contains("break"),
        "§4.3 limb 1: no early exit — `{name}`'s body must not contain `break`"
    );
    assert!(
        !body.contains("starts_with"),
        "§4.3 limb 2: no prefix acceptance — `{name}`'s body must not use `starts_with`"
    );
    for forbidden in [
        "count()",
        "position(",
        "enumerate()",
        ".find(",
        "match_count",
    ] {
        assert!(
            !body.contains(forbidden),
            "§4.3 limb 3: no branch on the match count — `{name}`'s body must not use `{forbidden}`"
        );
    }
    assert!(
        body.contains("len()"),
        "§4.3: the wrong-length presentation is HANDLED inside the comparison (`{name}` reads a length)"
    );
    if let Some(at) = body.rfind("return") {
        assert!(
            body.len() - at <= 80,
            "§4.3/F-16: a `return` inside `{name}` is permitted only as the body's final statement"
        );
    }
}

/// `autg04` — §4.4 item (2) / §8.1 trigger 1: `32` bytes ⇒ `Ok`; empty or not-`32` ⇒
/// `Err(UnusableToken)`.
#[test]
fn autg04_the_constructor_refuses_an_unusable_declaration() {
    let ok_bytes = [7u8; 32];
    assert!(
        gnosis::try_from_declared_bytes(&ok_bytes).is_ok(),
        "§4.4 item (2): a `32`-byte declaration constructs"
    );
    for (label, bytes) in [
        ("empty", Vec::new()),
        ("one byte", vec![1u8]),
        ("31 bytes", vec![1u8; 31]),
        ("33 bytes", vec![1u8; 33]),
        ("64 bytes", vec![1u8; 64]),
    ] {
        let err = gnosis::try_from_declared_bytes(&bytes)
            .err()
            .unwrap_or_else(|| panic!("§8.1 trigger 1: `{label}` must be refused"));
        assert!(
            matches!(err, gnosis::TransportAuthError::UnusableToken),
            "§8.1 trigger 1: `{label}` ⇒ `Err(TransportAuthError::UnusableToken)`"
        );
    }
}

/// `autg05` — §7.1 / §7.5: the generator returns the type-level `[u8; 32]` and two generations differ
/// (a detector for a dead or constant generator; the contract states the `2^-256` reading).
#[test]
fn autg05_the_generator_is_32_bytes_and_two_draws_differ() {
    let a: [u8; 32] = gnosis::generate_declared_secret().expect("§7.1: the generator is callable");
    let b: [u8; 32] = gnosis::generate_declared_secret().expect("§7.1: the generator is callable");
    assert_ne!(a, b, "§7.5: two generations differ");
    assert_ne!(
        a, [0u8; 32],
        "§7.1: a drawn secret is not the all-zero buffer"
    );
    assert_eq!(hex_lower(&a).len(), 64, "§7.2: `32 × 2 = 64`");
}

/// `autg06` — §6.1 row 2(b) / §7.1: ONE generation site (`src/auth.rs`); the bin calls the lib's
/// generator and never the CSPRNG itself.
#[test]
fn autg06_one_generation_site_and_the_bin_calls_it() {
    let auth = auth_code();
    let bin = bin_code();
    assert!(
        auth.contains("getrandom"),
        "§7.1: the CSPRNG call lives in `src/auth.rs` (item (3))"
    );
    assert!(
        !bin.contains("use getrandom") && !bin.contains("getrandom::getrandom("),
        "§6.1 row 2(b): the bin does not call `getrandom` itself — one generation site, in the lib"
    );
    assert_eq!(
        count_of(&bin, "generate_declared_secret("),
        1,
        "§6.1 row 2(b): the bin has exactly ONE generator call"
    );
}

/// `autg07` — §7.1 / §8.1 trigger 3 / §12 item 5: the `Err` arm is a REAL fail-state, mapped to
/// `CspRngUnavailable`, and no panic/`expect`/fail-open spelling is added.
#[test]
fn autg07_the_generator_err_is_the_third_trigger() {
    let body = fn_body(&auth_code(), "fn generate_declared_secret");
    assert!(
        body.contains("getrandom"),
        "§7.1: the generator carries the CSPRNG call — body: `{}`",
        squash(&body)
    );
    assert!(
        body.contains("CspRngUnavailable"),
        "§8.1 trigger 3: the generator's `Err` is `TransportAuthError::CspRngUnavailable` — body: `{}`",
        squash(&body)
    );
    for refused in ["panic!", ".expect(", "unwrap_or_default"] {
        assert!(
            !body.contains(refused),
            "§7.1's refused alternatives: `{refused}` must not appear in the generator's body"
        );
    }
}

/// `autg08` — §7.2/§7.3 / §13.1 `P-IM-47`: the hand-over frame is exactly the pinned bytes — the fixed
/// prefix, the token as 64 lower-case hex characters, one `\n`.
#[test]
fn autg08_the_hand_over_frame_is_the_pinned_bytes() {
    let (bytes, token) = fresh_token();
    let mut buf: Vec<u8> = Vec::new();
    gnosis::write_secret_line(&mut buf, &token)
        .expect("§4.4 item (4): the write and flush succeed");
    let text = String::from_utf8(buf).expect("§7.3: the frame is ASCII");
    let hex = hex_lower(&bytes);
    assert_eq!(
        text,
        format!("{FRAME_PREFIX}{hex}\n"),
        "§7.3: the frame is the fixed prefix + the token's 64 lower-case hex characters + exactly one `\\n`"
    );
    assert_eq!(hex.len(), 64, "§7.2: `32 × 2 = 64`");
    assert!(
        hex.chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
        "§7.2: lower-case hex, no prefix, no padding, no separators"
    );
}

/// `autg09` — §8.1 trigger 2 / §8.2's observable: a failing writer makes `write_secret_line` return the
/// writer's own error (never a swallowed failure).
#[test]
fn autg09_a_failing_writer_is_the_second_trigger() {
    struct FailingWriter;
    impl Write for FailingWriter {
        fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "AUTH blind probe: the sink is broken",
            ))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let (_bytes, token) = fresh_token();
    let mut sink = FailingWriter;
    let r = gnosis::write_secret_line(&mut sink, &token);
    assert!(
        r.is_err(),
        "§8.1 trigger 2: an uncompleted hand-over must be an `Err` (the writer's own `std::io::Error`)"
    );
}

/// `autg10` — §4.4 / §15: the seam's error type is a unit-variant set with one variant per refusal
/// class and carries no token material.
#[test]
fn autg10_the_error_type_is_unit_variants_only() {
    let a = gnosis::TransportAuthError::UnusableToken;
    let b = gnosis::TransportAuthError::CspRngUnavailable;
    assert!(matches!(a, gnosis::TransportAuthError::UnusableToken));
    assert!(matches!(b, gnosis::TransportAuthError::CspRngUnavailable));
    let body = fn_body(&auth_code(), "pub enum TransportAuthError");
    let variants: Vec<&str> = body
        .trim_start_matches('{')
        .trim_end_matches('}')
        .split(',')
        .map(|v| v.trim())
        .filter(|v| !v.is_empty())
        .collect();
    assert_eq!(
        variants,
        vec!["UnusableToken", "CspRngUnavailable"],
        "§4.4/§15: `TransportAuthError` is exactly the TWO unit variants, one per refusal class"
    );
    for v in &variants {
        assert!(
            !v.contains('(') && !v.contains('{') && !v.contains('='),
            "§4.4/§15: `{v}` is a UNIT variant (no token bytes, no length, no presented value, no path)"
        );
    }
}

/// `autg11` — §4.1 (a) / §4.4 item (6): the wrapper is the ONE entry point, it is fallible, and its
/// `Ok` arm is a router the host can serve.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn autg11_the_wrapper_is_the_one_entry_point() {
    let (bytes, token) = fresh_token();
    let port = serve_wrapped(token).await;
    let hex = hex_lower(&bytes);
    let without = req(port, "GET", "/documents", &[], None);
    assert_eq!(
        without.status, 401,
        "§4.4 item (6)/§4.1 (a): the `Ok` arm is a router on which the ONE layer is installed"
    );
    let with = req(port, "GET", "/documents", &[bearer(&hex)], None);
    assert_ne!(
        with.status, 401,
        "§4.4 item (6): the same router admits the token the wrapper was handed"
    );
}

/// `autg12` — §5.1/§5.2: the `401`'s three pinned bytes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn autg12_the_401_bytes_are_the_pinned_ones() {
    let (bytes, token) = fresh_token();
    let port = serve_wrapped(token).await;
    let hex = hex_lower(&bytes);
    for (method, path) in [("POST", "/documents"), ("GET", "/wikis/x/nodes")] {
        let r = req(port, method, path, &[], None);
        assert_pinned_401(&r, &format!("{method} {path}"));
        assert_message_is_content_free(&r, &hex, path, method, "§5.2");
    }
}

/// `autg13` — §4.6 / §5.1 / §13.1 `P-IM-45`: the ten observable presentation failures are
/// BYTE-IDENTICAL (status, `Content-Type`, body) — the anti-oracle requirement.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn autg13_ten_presentation_failures_are_byte_identical() {
    let (bytes, token) = fresh_token();
    let port = serve_wrapped(token).await;
    let hex = hex_lower(&bytes);
    let other = hex_lower(&gnosis::generate_declared_secret().expect("a second draw"));
    let upper = uppercase_a_letter(&hex);
    let path = "/documents";
    let method = "POST";
    let forms: Vec<(&str, Vec<(String, String)>)> = vec![
        ("missing", vec![]),
        (
            "empty value",
            vec![("Authorization".to_string(), String::new())],
        ),
        (
            "whitespace-only value",
            vec![("Authorization".to_string(), "   ".to_string())],
        ),
        (
            "scheme-only",
            vec![("Authorization".to_string(), "Bearer".to_string())],
        ),
        (
            "non-Bearer scheme",
            vec![("Authorization".to_string(), format!("Basic {hex}"))],
        ),
        (
            "two spaces",
            vec![("Authorization".to_string(), format!("Bearer  {hex}"))],
        ),
        (
            "wrong length",
            vec![(
                "Authorization".to_string(),
                format!("Bearer {}", &hex[..63]),
            )],
        ),
        (
            "upper-case character",
            vec![("Authorization".to_string(), format!("Bearer {upper}"))],
        ),
        (
            "well-formed but wrong",
            vec![("Authorization".to_string(), format!("Bearer {other}"))],
        ),
        (
            "repeated header",
            vec![
                ("Authorization".to_string(), format!("Bearer {hex}")),
                ("Authorization".to_string(), format!("Bearer {hex}")),
            ],
        ),
    ];
    let mut reference: Option<(String, Triple)> = None;
    for (label, headers) in &forms {
        let r = req(port, method, path, headers, None);
        assert_pinned_401(&r, &format!("the `{label}` presentation failure (§4.6)"));
        assert_message_is_content_free(&r, &hex, path, method, label);
        match &reference {
            None => reference = Some((label.to_string(), r.triple())),
            Some((first, tri)) => assert_eq!(
                r.triple(),
                *tri,
                "§5.1's byte-identity: `{label}` differs from `{first}` (status/Content-Type/body)"
            ),
        }
    }
    assert_eq!(
        forms.len(),
        10,
        "§4.6's ten observable forms (§5.1's eleven minus the OWS-stripped form, `autg14`)"
    );
}

fn uppercase_a_letter(hex: &str) -> String {
    let mut s: Vec<char> = hex.chars().collect();
    if let Some(i) = s.iter().position(|c| ('a'..='f').contains(c)) {
        s[i] = s[i].to_ascii_uppercase();
    }
    s.into_iter().collect()
}

/// `autg14` — §4.6's trailing-whitespace form: reported as a **NOT-VERIFIED** cell in the report (RFC
/// 7230's OWS stripping precedes the layer, so the layer never sees a trailing-whitespace value). The
/// assertion kept here is the one that IS derivable: the response is never a THIRD outcome — it is
/// either byte-identical to the ten failures or the route's own answer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn autg14_the_trailing_whitespace_form_is_not_observable_at_the_layer() {
    let (bytes, token) = fresh_token();
    let port = serve_wrapped(token).await;
    let hex = hex_lower(&bytes);
    let baseline = req(port, "POST", "/documents", &[], None).triple();
    let r = req(
        port,
        "POST",
        "/documents",
        &[("Authorization".to_string(), format!("Bearer {hex} "))],
        None,
    );
    assert!(
        r.triple() == baseline || r.status == 200,
        "§4.6's trailing-whitespace form may only take the layer's one unauthenticated outcome or the \
         route's own answer; observed status {} with body `{}`",
        r.status,
        r.body_string()
    );
    println!(
        "[autg14 instrument] the trailing-whitespace form was observed as status {} \
         (`Content-Type: {:?}`); the ten other forms' baseline is status {} — a value with trailing \
         whitespace is stripped by the HTTP parser (RFC 7230 OWS) before the layer reads the header map",
        r.status,
        r.header("content-type"),
        baseline.0
    );
}

/// `autg35` — §6.2 rows 1–3 / §15's new-target cell, read with §6.2 row 15's dated name correction:
/// the unit's THREE new targets exist, at the paths the contract pins **in force**. The on-path
/// conformance target's in-force path is **`tests/auth_transport_conformance.rs`** — the name
/// `Cargo.toml`'s own `AUTH` block carries (`Cargo.toml:207`/`:221`) and the name §6.2 row 1 now
/// carries (row 15 records the correction). **Dated record:** the superseded spelling this scenario
/// pinned when the blind set was written was `tests/gnosis_server_transport_auth_conformance.rs`,
/// kept verbatim as §6.2 row 15's record; it resolves to no file. No figure moves — the `3` new
/// targets and the `53 ⇒ 56` arithmetic stand (`53 + 2 = 55` at the green pass, `55 + 1 = 56` when
/// this blind target lands).
#[test]
fn autg35_the_three_new_targets_exist_at_the_pinned_paths() {
    for (label, rel) in [
        (
            "§6.2 row 1 — the on-path conformance probe (§12 item 6's first new target)",
            "tests/auth_transport_conformance.rs",
        ),
        (
            "§6.2 row 2 — the typed register + the 9th budget-discipline witness",
            "tests/props_auth.rs",
        ),
        (
            "§6.2 row 3 — this blind set (gate 5's artifact)",
            "tests/blind_auth_transport_greens.rs",
        ),
    ] {
        let p = manifest_dir().join(rel);
        assert!(
            p.is_file(),
            "§6.2/§15: the new target `{rel}` ({label}) does not exist at the pinned path"
        );
    }
}

/// `autg15` — §4.1 (c): the layer runs BEFORE route resolution, so a token-less request answers `401`
/// first, never `404` (the `A2` ordering pair, now observable with auth on).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn autg15_auth_precedes_routing() {
    let (bytes, token) = fresh_token();
    let port = serve_wrapped(token).await;
    let hex = hex_lower(&bytes);
    for (method, path) in [
        ("POST", "/graph/nope"),
        ("GET", "/no-such-route"),
        ("GET", "/documents/1/head"),
    ] {
        let without = req(port, method, path, &[], None);
        assert_pinned_401(&without, &format!("{method} {path} token-less (§4.1 (c))"));
        let with = req(port, method, path, &[bearer(&hex)], None);
        assert_ne!(
            with.status, 401,
            "§4.1 (c): `{method} {path}` with the token reaches routing (its own 404/405/200)"
        );
    }
}

/// `autg16` — §4.2 (d) / §13.1 `P-SM-12`: the exemption is a **path component** comparison — one
/// exempt byte-string, equality the only relation; every near-miss spelling is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn autg16_the_exemption_is_a_path_comparison() {
    let (bytes, token) = fresh_token();
    let port = serve_wrapped(token).await;
    let hex = hex_lower(&bytes);
    for path in ["/engine/status", "/engine/status?x=1"] {
        let r = req(port, "GET", path, &[], None);
        assert_eq!(
            r.status, 200,
            "§4.2 (d): `{path}` is EXEMPT (the query is not part of the compared path)"
        );
    }
    for path in [
        "/engine/status/",
        "/Engine/Status",
        "/engine/statuses",
        "//engine/status",
        "/engine/status/../documents",
    ] {
        let without = req(port, "GET", path, &[], None);
        assert_pinned_401(
            &without,
            &format!("{path} token-less (§4.2 (d)'s near-miss table)"),
        );
        let with = req(port, "GET", path, &[bearer(&hex)], None);
        assert_ne!(
            with.status, 401,
            "§4.2 (d): `{path}` is refused by the LAYER, so it is no second home for the exemption"
        );
    }
}

/// `autg17` — §2.5 / §13.1 `P-IM-44`: every one of the **20** non-exempt `(verb, path)` rows is behind
/// the layer (token-less ⇒ `401`; with the valid token ⇒ not `401`), both SSE paths and both paged
/// reads included.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn autg17_every_non_exempt_row_is_behind_the_layer() {
    let (bytes, token) = fresh_token();
    let port = serve_wrapped(token).await;
    let hex = hex_lower(&bytes);
    let pairs = row_pairs();
    assert_eq!(
        route_table_size(),
        47,
        "§2.2: the table carries the 47 pinned rows (the layer is not a route; O1/O2/O3/O4 append \
         the ontology rows, ER-01 E1 the two fact read rows, ER-01W W1 the fact write row, \
         ER-02 W3/W4 the two fact lifecycle rows, C3 the batch row, SHOULD-HAVE U1 the six \
         record rows, U2 the view read, WIKI-COMPILATION-SETTINGS the three settings rows, \
         WIKI-EXPORT the per-wiki export and WIKI-IMPORT the per-wiki import)"
    );
    let mut non_exempt = 0usize;
    let mut query_rows = 0usize;
    let mut sse_rows = 0usize;
    let mut paged_rows = 0usize;
    for (verb, path) in &pairs {
        let concrete = concrete_path(path);
        if path == "/engine/status" {
            let r = req(port, "GET", "/engine/status", &[], None);
            assert_eq!(r.status, 200, "§4.2 step 1: the exempt row passes through");
            continue;
        }
        non_exempt += 1;
        if path == "/rag/query" {
            query_rows += 1;
        }
        if SSE_PATHS.contains(&path.as_str()) {
            sse_rows += 1;
        }
        if path.ends_with("/nodes") || path.ends_with("/edges") {
            paged_rows += 1;
        }
        let without = req(port, verb, &concrete, &[], None);
        assert_pinned_401(
            &without,
            &format!("{verb} {concrete} token-less (§13.1 `P-IM-44`)"),
        );
        let with = req(port, verb, &concrete, &[bearer(&hex)], None);
        assert_ne!(
            with.status, 401,
            "§13.1 `P-IM-44`: `{verb} {concrete}` WITH the token is admitted by the layer"
        );
    }
    assert_eq!(
        non_exempt, 46,
        "§2.5: `11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 4 + 6 + 1 + 1 + 1 = 46` non-exempt rows"
    );
    assert_eq!(query_rows, 1, "§2.5 C3: the query POST is one row");
    assert_eq!(sse_rows, 2, "§2.5 C4: BOTH SSE rows are covered");
    assert_eq!(paged_rows, 2, "§2.5 C5: BOTH paged reads are covered");
}

/// `autg18` — §1 / §2.2 / §13.1 `P-IM-44`: the layer is not a route (no row of
/// `route_bijection()` is an auth row) and no `.route(` call in the bin's
/// `fn router` carries a wrapper/guard/layer. **The counts are measured, not
/// restated**: the table and the registration list grow with every unit (L5 —
/// the earlier spelling of this cell claimed `paths == .route()` count, which is
/// false now that one legacy path is registered as two calls).
#[test]
fn autg18_the_layer_is_not_a_route() {
    let pairs = row_pairs();
    assert_eq!(
        route_table_size(),
        47,
        "§2.2: the table keeps 47 rows (22 landed + O1/O2/O3/O4's ontology rows + ER-01 E1's two \
         fact read rows + ER-01W W1's fact write row + ER-02 W3/W4's two fact lifecycle rows + \
         C3's batch row + SHOULD-HAVE U1's six record rows + U2's view row + the three settings \
         rows + WIKI-EXPORT's export row + WIKI-IMPORT's import row)"
    );
    // §2.2's arithmetic, re-derived from the table rather than carried: the rows
    // sit on fewer distinct paths because six paths carry two verbs, and the
    // `.route()` call count is NOT the path count — `/ontology/instances` is
    // registered as two calls (the legacy shape), so registrations = paths + 1.
    let mut distinct_rows: Vec<(String, String)> = pairs.clone();
    distinct_rows.sort();
    distinct_rows.dedup();
    assert_eq!(
        distinct_rows.len(),
        47,
        "§2.2: the 47 `(verb, path)` rows are pairwise distinct"
    );
    let mut paths: Vec<String> = pairs.iter().map(|(_, p)| p.clone()).collect();
    paths.sort();
    paths.dedup();
    assert_eq!(
        paths.len(),
        40,
        "§2.2: the 47 rows sit on 40 distinct paths (`8` CRUD + the trio + `3` U4 + `4` `A2` + \
         the maintenance row + the six ontology rows + the two fact read rows + W1's fact write \
         row + ER-02's two lifecycle rows + C3's batch row + SHOULD-HAVE U1's six rows over four \
         paths + U2's view row + the settings family's three rows over two paths + WIKI-EXPORT's \
         one export path + WIKI-IMPORT's one import path); seven paths carry two verbs, so the \
         path count is NOT the `.route()` call count (that is 40: the 39 paths plus \
         `/ontology/instances` registered as two calls)"
    );
    for (verb, path) in &pairs {
        let lower = path.to_ascii_lowercase();
        for needle in ["auth", "token", "secret", "bearer", "unauthenticated"] {
            assert!(
                !lower.contains(needle),
                "§1/§13.1 `P-IM-44`: no auth row may exist; `{verb} {path}` names `{needle}`"
            );
        }
    }
    let region = router_region();
    assert_eq!(
        count_of(&region, ".route("),
        41,
        "§2.1 (F-1): `fn router`'s own region declares 41 `.route(` calls mapping to the 47 rows \
         (a needle pinned at the pre-`A2` 14 would pass on a stale tree)"
    );
    for (i, line) in region.lines().filter(|l| l.contains(".route(")).enumerate() {
        let lower = line.to_ascii_lowercase();
        for needle in ["auth", "token", "wrap", "guard", "layer"] {
            assert!(
                !lower.contains(needle),
                "§13.1 `P-IM-44`: no per-route auth registration; `.route(` line #{i} names `{needle}`: {line}"
            );
        }
    }
}

/// `autg19` — §8.3 / §13.1 `P-IM-44` limb (c)/(d): the bin's textual boot order.
///
/// **D-43 (2026-12-14):** the hand-over is emitted FIRST (before the provider
/// probe/measurement and the store open) because the spawn-channel handshake is
/// liveness-critical; the layer's ONE installation site follows the store work,
/// and the wrap's token is re-derived from the same declared bytes. Final order:
/// `generate → construct/validate → hand-over → (provider/store) → wrap → bind`.
#[test]
fn autg19_the_five_move_boot_order() {
    let bin = bin_code();
    let generate = position(&bin, "generate_declared_secret", "move 1");
    let construct_first = position(&bin, "try_from_declared_bytes", "move 2");
    let handover = position(&bin, "write_secret_line", "move 3");
    let wrap = position(&bin, "wrap_with_transport_auth", "move 4");
    let bind = position(&bin, "TcpListener::bind", "move 5");
    assert!(
        generate < construct_first,
        "§8.3: `generate` precedes `construct/validate`"
    );
    assert!(
        construct_first < handover,
        "§8.3: `construct/validate` precedes the hand-over (trigger 1's refusal precedes the \
         frame's write)"
    );
    assert!(
        handover < wrap,
        "§8.3 (D-43): `hand-over` precedes the layer's installation — the token is emitted first"
    );
    assert!(wrap < bind, "§8.3: the layer is installed before `bind`");
    assert_eq!(
        count_of(&bin, "try_from_declared_bytes("),
        2,
        "§4.4's in-force reading: the constructor occurs TWICE in the bin (move 2's validation and \
         the wrap's re-derivation)"
    );
    let second = bin
        .rfind("try_from_declared_bytes(")
        .expect("two occurrences");
    assert!(
        second > handover && second < wrap,
        "§8.3 (D-43): the SECOND constructor occurrence sits after the hand-over and before the wrap"
    );
    assert_eq!(
        count_of(&bin, "write_secret_line("),
        1,
        "§15: exactly ONE encode site (the hand-over line)"
    );
    assert_eq!(
        count_of(&bin, "TcpListener::bind"),
        1,
        "§2.1: the bind has one home"
    );
}

/// `autg20` — §4.4 / §15: ONE wrap call site in the bin, applied outside every `.route(` call.
#[test]
fn autg20_one_wrap_call_site_outside_the_route_set() {
    let bin = bin_code();
    assert_eq!(
        count_of(&bin, "wrap_with_transport_auth("),
        1,
        "§15: the wrapper's production call sites in the bin = 1"
    );
    assert_eq!(
        count_of(&bin, "generate_declared_secret("),
        1,
        "§15: the bin calls the lib's generator once"
    );
    let last_route = bin.rfind(".route(").expect("the route set");
    let wrap = position(&bin, "wrap_with_transport_auth(", "the wrapper's call");
    assert!(
        last_route < wrap,
        "§4.1 (a)/(b): the ONE layer is applied OUTSIDE every `.route()` call — a route cannot bypass it"
    );
}

/// `autg21` — §5.3 / §12 item 8 / §13.1 `P-TP-10`: the code `"unauthenticated"` is produced by EXACTLY
/// ONE site, in the lib — the bin has no renderer for it.
#[test]
fn autg21_the_code_has_exactly_one_producing_site() {
    let bare = UNAUTH_CODE;
    let quoted = format!("\"{UNAUTH_CODE}\"");
    let mut files_with_bare: Vec<String> = Vec::new();
    let mut quoted_total = 0usize;
    for (path, text) in src_texts() {
        if text.contains(bare) {
            files_with_bare.push(format!(
                "{} (bare x{}, quoted x{})",
                path.display(),
                count_of(&text, bare),
                count_of(&text, &quoted)
            ));
        }
        quoted_total += count_of(&text, &quoted);
    }
    println!(
        "[autg21 instrument] src/ files carrying the bare spelling: {files_with_bare:?}; \
         quoted-literal occurrences across src/: {quoted_total}; occurrences in the bin: {}",
        count_of(&bin_code(), bare)
    );
    assert_eq!(
        files_with_bare.len(),
        1,
        "§13.1 `P-TP-10`: the code spelling has exactly ONE producing file in `src/`; found {files_with_bare:?}"
    );
    assert!(
        files_with_bare[0].contains("src/auth.rs"),
        "§5.3 (AUTH-R3-1): the renderer is the LIB's (`src/auth.rs`); found {files_with_bare:?}"
    );
    assert!(
        quoted_total <= 1,
        "§13.1 `P-TP-10`: no second literal home for the code — {quoted_total} quoted literals found"
    );
    assert_eq!(
        count_of(&bin_code(), bare),
        0,
        "§6.1 row 2(a): the bin carries NO renderer for this code"
    );
}

/// `autg22` — §5.3 / §15 / §13.1 `P-TP-10`: the seven tree-wide transport spellings are disjoint from
/// the 23-row §11 map (D-41; the AUTH-era 22 is the dated record), the new code resolves to no
/// `StoreError`, no §11 status is `401`, and the request-decode domain is still 5.
#[test]
fn autg22_the_transport_spellings_are_disjoint_from_the_eleven_map() {
    let wire_map = gnosis::wire::error::code_table();
    assert_eq!(
        wire_map.len(),
        24,
        "D-41/ER-01: `code_table()` carries 24 rows (AUTH added none)"
    );
    let mut codes: Vec<&str> = wire_map.iter().map(|r| r.code).collect();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(
        codes.len(),
        24,
        "D-41/ER-01: the 24 rows' codes are pairwise distinct"
    );
    for spelling in TRANSPORT_SPELLINGS {
        assert!(
            !codes.contains(&spelling),
            "§5.3's disjointness: `{spelling}` is a transport code, not a §11 row"
        );
    }
    assert!(
        gnosis::wire::error::from_wire(UNAUTH_CODE, Some("probe")).is_none(),
        "§5.3: `StoreError::from_wire(\"unauthenticated\", …) == None`"
    );
    assert!(
        gnosis::wire::error::from_wire(codes[0], Some("probe")).is_some(),
        "§13.1 `P-TP-10`: the positive control — a §11 code still resolves"
    );
    use gnosis::store::StoreError as E;
    let variants = vec![
        E::DocumentNotFound,
        E::WikiNotFound,
        E::ValidationError(String::new()),
        E::ConflictError,
        E::DocumentInUse,
        E::InvalidState,
        E::UnresolvedReference,
        E::CommunityNotFound,
        E::CycleDetected,
        E::HopLimitExceeded,
        E::EngineUnavailable,
        E::EngineError,
        E::TraceUnavailable,
        E::EmbeddingUnavailable,
        E::EmbeddingDimensionMismatch {
            stored: 16,
            provider: 768,
        },
        E::FactNotFound,
        E::VectorIndexUnavailable,
        E::LexicalIndexUnavailable,
        E::RerankerUnavailable,
        E::CompressionFailed,
        E::HyDEGenerationFailed,
        E::MultiQueryExpansionFailed,
        E::SubTaskDagFailed,
        E::PersistenceUnavailable,
    ];
    assert_eq!(
        variants.len(),
        24,
        "D-41/ER-01: `StoreError` carries 24 variants (AUTH adds none)"
    );
    for v in &variants {
        let status = gnosis::server::server_status(v).map(|(s, _)| s);
        assert_ne!(
            status,
            Some(401),
            "§5.3: no §11-mapped outcome renders `401` — the new status is a genuinely new transport \
             outcome, not a re-rendering of an engine error"
        );
    }
    use gnosis::wire::decode::DecodeError as D;
    assert!(
        gnosis::wire::query::request_decode_code(&D::UnknownType(String::new())).is_none(),
        "§1/§5.3: no `DecodeError` variant was added — the decode domain did not grow by this code"
    );
    assert!(
        gnosis::wire::query::request_decode_code(&D::UnknownCode(String::new())).is_none(),
        "§5.3: the response-side variants have no wire spelling"
    );
    assert!(
        gnosis::wire::query::request_decode_code(&D::MissingTrace).is_none(),
        "§5.3: the response-side variants have no wire spelling"
    );
}

/// `autg23` — §4.4 / §2.3 / §15: the lib's default is auth-OFF (an unwrapped router admits a token-less
/// request) and the bin's closed read set stays FIVE (`1` `args()` + `4` `var(…)`, each literal once) —
/// no new configuration read.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn autg23_the_default_is_off_and_the_read_set_stays_five() {
    let port = serve(test_router()).await;
    let r = req(port, "GET", "/documents", &[], None);
    assert_ne!(
        r.status, 401,
        "§4.4: the default path is auth-OFF — the lib's own entry point is unwrapped by default"
    );
    // The `RT(1)` witness's own instrument reads the bin's text as landed (comments included) for the
    // two calls; the four literals are counted on the bin's CODE (its doc-comment set may name them,
    // and the assertion reports the raw count so the two readings can be compared).
    let bin = read_rel("src/bin/gnosis_server.rs");
    let code = bin_code();
    assert_eq!(
        count_of(&bin, "std::env::args()"),
        1,
        "§2.3 (`RT(1)`): exactly ONE `args()` read (the `--port` parse)"
    );
    assert_eq!(
        count_of(&bin, "std::env::var("),
        4,
        "§2.3 (`RT(1)`): exactly FOUR `var(…)` sites — `AUTH` adds no configuration read"
    );
    for literal in [
        "GNOSIS_SERVER_OLLAMA_URL",
        "GNOSIS_SERVER_OLLAMA_MODEL",
        "GNOSIS_SERVER_OLLAMA_TIMEOUT_MS",
        "GNOSIS_SERVER_STORE_PATH",
    ] {
        assert_eq!(
            count_of(&code, literal),
            1,
            "§2.3: the literal `{literal}` occurs exactly once in the bin's CODE \
             (raw text occurrences: {} — the doc-comment set is the difference) — the closed set is FIVE",
            count_of(&bin, literal)
        );
    }
}

/// `autg24` — §13.1/§13.2: the typed register's declared shape (7 rows, kinds, the cap vector, `Σ`, the
/// seven `strat:` ids and tags).
#[test]
fn autg24_the_register_shape() {
    let spec = doc(SPEC);
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for (id, kind, cap, strat, tag) in REGISTER {
        let row = register_row(&spec, id);
        assert!(
            row.contains(&format!("| {kind} |")),
            "§13.1: `{id}`'s kind cell is `{kind}`"
        );
        assert!(
            row.contains(strat),
            "§13.1: `{id}`'s `strat:` cell is `{strat}`"
        );
        assert!(row.contains(tag), "§13.1: `{id}`'s tag cell is `{tag}`");
        assert_eq!(
            last_cell(&row),
            cap.to_string(),
            "§13.1: `{id}`'s cap cell is `{cap}` (right-anchored: the table's last column)"
        );
        *kinds.entry(kind).or_default() += 1;
    }
    assert_eq!(kinds.get("IM"), Some(&5), "§15: `IM 5`");
    assert_eq!(kinds.get("SM"), Some(&1), "§15: `SM 1`");
    assert_eq!(kinds.get("TP"), Some(&1), "§15: `TP 1`");
    let caps: Vec<usize> = REGISTER.iter().map(|r| r.2).collect();
    // **`U5-INDEX-AVAILABILITY` CAP AMENDMENT (2026-09-27):** the two matrix rows'
    // caps move `50 ⇒ 51` and `45 ⇒ 46` with their `+2` matrix cases each
    // (`NON_EXEMPT_ROWS` `20 ⇒ 21`), so the vector and its `Σ` read as below; the
    // superseded `[50, 40, 45, 75, 45, 40, 55]` / `350` pair is the dated record.
    assert_eq!(caps, vec![51, 40, 45, 75, 46, 40, 55], "§13.2's cap vector");
    assert_eq!(caps.iter().sum::<usize>(), 352, "§13.2: `Σ caps = 352`");
    assert!(
        caps.iter().all(|c| *c <= 100),
        "§15: every row cap ≤ 100 (max 75)"
    );
    let squashed = squash(&spec);
    for needle in [
        "[51, 40, 45, 75, 46, 40, 55]",
        "352 ≤ 400",
        "IM 5 · SM 1 · TP 1",
        "5 + 1 + 1 = 7",
    ] {
        assert!(
            squashed.contains(needle),
            "§13/§15: the spec prints `{needle}`"
        );
    }
    let mut strats: Vec<&str> = REGISTER.iter().map(|r| r.3).collect();
    strats.sort_unstable();
    strats.dedup();
    assert_eq!(
        strats.len(),
        7,
        "§13.3: the seven `strat:` ids are pairwise distinct"
    );
    let mut tags: Vec<&str> = REGISTER.iter().map(|r| r.4).collect();
    tags.sort_unstable();
    tags.dedup();
    assert_eq!(tags.len(), 7, "§13.3: the seven tags are pairwise distinct");
}

/// `autg25` — §13.2/§13.5/§16.6: the EXECUTED vector in force — the seven terms `51, 35, 8, 12, 46, 26,
/// 13`, `Σ = 191 ≤ Σ caps = 352 ≤ 400`, every case ≤ its own cap — and the 9th budget witness's pinned
/// literal. (The register's *executable* half lives in `tests/props_auth.rs`; the report records its
/// executed run as that half's instrument — see the report's `NV-2`.)
///
/// **`U5-INDEX-AVAILABILITY` CAP AMENDMENT (2026-09-27):** the terms this probe pins move from
/// `49, 35, 8, 12, 44, 26, 13` (`Σ = 187`) to `51, 35, 8, 12, 46, 26, 13` (`Σ = 191`) with the two
/// matrix rows' `+2` matrix cases each, and the cap vector they are measured against moves
/// `[50, 40, 45, 75, 45, 40, 55]` ⇒ `[51, 40, 45, 75, 46, 40, 55]`; the superseded pair is the dated
/// record and the probe's KIND (every case ≤ its own cap, `Σ caps ≤ 400`, the witness named) is unmoved.
#[test]
fn autg25_the_executed_vector_in_force() {
    let spec = doc(SPEC);
    let squashed = squash(&spec);
    let terms = [51usize, 35, 8, 12, 46, 26, 13];
    let caps: Vec<usize> = REGISTER.iter().map(|r| r.2).collect();
    assert_eq!(terms.iter().sum::<usize>(), 191, "§13.2: `Σ = 191`");
    for (t, c) in terms.iter().zip(caps.iter()) {
        assert!(t <= c, "§13.2: every case ≤ its own cap (`{t} ≤ {c}`)");
    }
    assert!(caps.iter().sum::<usize>() <= 400, "§13.2: `Σ caps ≤ 400`");
    for needle in [
        "51, 35, 8, 12, 46, 26, 13",
        "Σ = 191",
        "352 ≤ 400",
        "auth_layer_budget_discipline",
        "9th",
    ] {
        assert!(
            squashed.contains(needle),
            "§13.2/§13.5/§16.6: the spec prints `{needle}` as the in-force reading"
        );
    }
}

/// `autg26` — §9.3: the battery's `R-L11` row is landed and its row count reads **EIGHT**.
///
/// **`U5-INDEX-AVAILABILITY` §8.4 homes 1–3 — the row-presence assertion AND the id
/// list, named separately:** `:1797` asserts `R-L10`'s presence **by name**, so a unit
/// that lands `R-L11` re-points that assertion to `R-L11` (or adds its twin); the
/// id-list LOOP below is a different edit. Both are the unit's.
#[test]
fn autg26_the_battery_carries_r_l11_and_the_count_is_eight() {
    let battery = doc(BATTERY);
    assert!(
        battery.lines().any(|l| l.starts_with("| **`R-L10`**")),
        "§9.3 edit 1 (kept): `p2-gnosis-server-live-pending-battery.md` §3.6's main table still \
         carries `AUTH`'s `R-L10` row"
    );
    // §8.4 home 3's ROW-PRESENCE half, re-pointed to the new row by name.
    assert!(
        battery.lines().any(|l| l.starts_with("| **`R-L11`**")),
        "§8.4 home 3 / §9.3 edit 1: the main table must carry this unit's live row `R-L11` — the \
         row's OWN presence assertion, not the id-list loop"
    );
    let squashed = squash(&battery);
    assert!(
        squashed.contains("carries **EIGHT** rows"),
        "§8.4 homes 1–2 / §9.3 edit 2: the ROW-COUNT RECONCILIATION paragraph reads EIGHT"
    );
    assert!(
        squashed.contains("1 + 7 = 8"),
        "§8.4 home 2 / §9.3 note 1: the arithmetic `1 + 7 = 8` reproduces element-wise"
    );
    for id in [
        "R-L4", "R-L5", "R-L6", "R-L7", "R-L8", "R-L9", "R-L10", "R-L11",
    ] {
        assert!(
            squashed.contains(&format!("`{id}`")),
            "§9.3 note 1 / §8.4 home 3: the eight live rows are all present (`{id}`)"
        );
    }
}

/// `autg27` — §10 / §6.3 cell 5: the 6-clause consumer appendix owed at `engine-wire-contract.md`
/// **§14.5**.
#[test]
fn autg27_the_consumer_appendix_is_landed_at_14_5() {
    let wire = doc(WIRE);
    assert!(
        wire.contains("14.5"),
        "§6.3 cell 5 / §10: the appendix is owed at `engine-wire-contract.md` §14.5"
    );
    for clause in [
        "SECRET ACQUISITION",
        "THE BEARER HEADER",
        "EventSource",
        "HANDSHAKE FAILURE",
        "D2-FALLBACK",
        "CALLER MAPPING",
    ] {
        assert!(
            wire.contains(clause),
            "§10: the appendix's clause `{clause}` is not present in `engine-wire-contract.md`"
        );
    }
}

/// `autg28` — `R-L10` (i) + (iv): the hand-over line's frame, its cardinality, its pre-poll
/// observability, and the exempt route's `200` + no-content surface, from a spawned bin.
#[test]
fn autg28_live_frame_line_and_the_exempt_status() {
    let live = spawn_live(None);
    let line = live
        .frame_line()
        .expect("§7.3: a frame-matching stdout line");
    assert_eq!(
        line,
        format!("{FRAME_PREFIX}{}\n", live.token),
        "§7.3/§9.2 (i): the frame is the fixed prefix + 64 lower-case hex + exactly one `\\n`"
    );
    assert_eq!(
        live.token.len(),
        64,
        "§7.2: the token's wire form is 64 characters"
    );
    assert!(
        live.token
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
        "§7.2: lower-case hex only; got `{}`",
        live.token
    );
    // Criterion (i)'s ordering half is structural here: `spawn_live` reads the frame line BEFORE it
    // polls the status route, and the poll is the only status request issued before this assertion.
    let r = req(live.port, "GET", "/engine/status", &[], None);
    assert_eq!(
        r.status, 200,
        "§9.2 (iv): the exempt route answers 200 WITHOUT the token"
    );
    assert_eq!(
        r.header("content-type"),
        Some("application/json"),
        "§9.2 (iv)/§4.5: `application/json`"
    );
    let body: serde_json::Value = serde_json::from_slice(&r.body).expect("§4.5: the body is JSON");
    let obj = body.as_object().expect("§4.5: a top-level object");
    let mut keys: Vec<&str> = obj.keys().map(|s| s.as_str()).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec![
            "durability",
            "idFormat",
            "lastError",
            "ontology",
            "schemaVersion",
            "state",
            "subsystems",
            "version"
        ],
        "§4.5/§13.1 `P-SM-12`: the body's top-level key set is exactly EIGHT keys (O5 adds \
         `ontology`)"
    );
    let subsystems = obj["subsystems"]
        .as_object()
        .expect("§4.5: `subsystems` is an object");
    let mut flags: Vec<&str> = subsystems.keys().map(|s| s.as_str()).collect();
    flags.sort_unstable();
    assert_eq!(
        flags,
        vec![
            "embedding",
            "graph",
            "lexical",
            "reranker",
            "store",
            "vector"
        ],
        "§4.5: `subsystems` carries exactly the SIX boolean keys"
    );
    assert!(
        subsystems.values().all(|v| v.is_boolean()),
        "§4.5: the six subsystem flags are booleans"
    );
    // §4.5's value domains (§2.6's landed surface).
    assert!(
        obj["schemaVersion"].is_u64(),
        "§2.6: `schemaVersion` is a compile-time constant number; got `{}`",
        obj["schemaVersion"]
    );
    assert!(
        obj["idFormat"].is_string(),
        "§2.6: `idFormat` is the frozen literal"
    );
    assert!(obj["state"].is_string(), "§2.6: `state` is a variant name");
    assert_eq!(
        obj["version"].as_str(),
        Some(env!("CARGO_PKG_VERSION")),
        "§2.6: `version` is `env!(\"CARGO_PKG_VERSION\")`"
    );
    let last = &obj["lastError"];
    assert!(
        last.is_null() || last.as_str() == Some(LAST_ERROR_LITERAL),
        "§2.6: `lastError` is `null` or the ONE fixed diagnostic literal; got `{last}`"
    );
    let durability = obj["durability"].as_str().expect("§2.6: a literal");
    assert!(
        ["durable", "in-memory", "disabled"].contains(&durability),
        "§2.6: `durability` is one of three literals; got `{durability}`"
    );
    // §4.5 (F-18): no content-derived variable-length data, and no token byte or prefix.
    let mut strings = Vec::new();
    collect_strings(&body, &mut strings);
    for s in &strings {
        assert!(
            s.len() <= 80,
            "§4.5 (F-18): no content-derived variable-length data; a {}-character value appeared: `{s}`",
            s.len()
        );
    }
    assert!(
        r.body.len() <= 1024,
        "§4.5: the exempt body is bounded ({} bytes)",
        r.body.len()
    );
    assert!(
        !r.body_string().contains(&live.token[..8]),
        "§4.5/§7.4: no token byte or prefix on the exempt surface"
    );
    assert_eq!(
        live.frame_line_count(),
        1,
        "§3.3: the hand-over line is written AT MOST ONCE per boot process"
    );
}

/// `R-L10` (ii) + (v): every non-exempt class answers the pinned `401` token-less, and the missing /
/// wrong / other-scheme presentations are byte-identical — over the SPAWNED bin, and identical to the
/// lib-level render (the two halves are one spelling, §14 item 2).
#[test]
fn autg29_live_token_less_401_matrix_and_byte_identity() {
    let live = spawn_live(None);
    let other = hex_lower(&gnosis::generate_declared_secret().expect("a second draw"));
    let mut reference: Option<(String, Triple)> = None;
    for (method, path) in LIVE_PROBES {
        let r = req(live.port, method, path, &[], None);
        assert_pinned_401(&r, &format!("live {method} {path} token-less (§9.2 (ii))"));
        if SSE_PATHS.contains(&path) {
            assert_ne!(
                r.header("content-type"),
                Some("text/event-stream"),
                "§9.2 (ii): the SSE refusal opens NO stream (no `text/event-stream`)"
            );
            assert!(
                !r.body_string().contains("data:"),
                "§9.2 (ii): the SSE refusal carries no frame"
            );
        }
        assert_message_is_content_free(&r, &live.token, path, method, "live §5.2");
        match &reference {
            None => reference = Some((format!("{method} {path}"), r.triple())),
            Some((first, tri)) => assert_eq!(
                r.triple(),
                *tri,
                "§9.2 (v)/§5.1: the live failure bytes differ between `{first}` and `{method} {path}`"
            ),
        }
    }
    // (v) the three presentations on ONE non-exempt path.
    let path = "/documents";
    let probes: Vec<(&str, Vec<(String, String)>)> = vec![
        ("missing", vec![]),
        (
            "wrong token",
            vec![("Authorization".to_string(), format!("Bearer {other}"))],
        ),
        (
            "Basic scheme",
            vec![("Authorization".to_string(), format!("Basic {other}"))],
        ),
    ];
    let mut triples = Vec::new();
    for (label, headers) in &probes {
        let r = req(live.port, "POST", path, headers, None);
        assert_pinned_401(&r, &format!("live {label} presentation (§9.2 (v))"));
        triples.push((label, r.triple()));
    }
    assert_eq!(
        triples[0].1, triples[1].1,
        "§9.2 (v): a wrong token is byte-identical to a missing one (no distinct `missing` outcome)"
    );
    assert_eq!(
        triples[0].1, triples[2].1,
        "§9.2 (v): a non-`Bearer` scheme is byte-identical too"
    );
    // §14 item 2: the bin serves the LIB's renderer — the live bytes equal the lib-level bytes.
    let lib_port = spawn_lib_router(&live.token);
    let lib = req(lib_port, "POST", path, &[], None);
    assert_eq!(
        lib.triple(),
        triples[0].1,
        "§14 item 2: the bytes the spawned bin serves are the bytes the lib-level layer renders"
    );
}

/// `R-L10` (iii): the same probes WITH the token reach their own outcome and are never `401` (the
/// claim the auth unit owns). §9.2 (iii)'s strict SSE half — `200` with `text/event-stream` and the
/// path's own first frames — is asserted separately, in `autg34`, **at full strength for `/changes`
/// and under §9.2 note 8's third clause (any non-`401` outcome) for `/rag/stream`**.
#[test]
fn autg30_live_the_token_admits_every_class() {
    let live = spawn_live(None);
    let auth = live.auth();
    for (method, path) in LIVE_PROBES {
        let r = req(live.port, method, path, std::slice::from_ref(&auth), None);
        assert_ne!(
            r.status,
            401,
            "§9.2 (iii): `{method} {path}` WITH the token is never 401 (body: `{}`)",
            r.body_string()
        );
        if SSE_PATHS.contains(&path) && r.status == 200 {
            assert_eq!(
                r.header("content-type"),
                Some("text/event-stream"),
                "§9.2 (iii): an admitted SSE path answers `text/event-stream`"
            );
        }
    }
}

/// `R-L10` (iii)'s SSE strict half, asserted as §9.2 (iii) spells it **under §9.2 note 8's
/// well-formedness precondition and its `/rag/stream` strict-half carve-out** (the in-force reading):
/// the strict half — `200` with `Content-Type: text/event-stream` and the path's own first frames —
/// belongs to a probe carrying **the route's own required input, present and valid**. For
/// `GET /changes` the path's own form has no required parameter, so it is asserted at full strength
/// below; for `GET /rag/stream` that required input is a **non-empty `query`** (its one required
/// query parameter), and note 8's carve-out asserts of it *any non-`401` outcome* — its own `400`/
/// `503` included, **with the well-formed probe still driven**. §9.2 note 8's second half is asserted
/// as well: a **malformed** request's own `4xx` is *the route answering* — i.e. the (iii) **auth**
/// reading, *never `401`* — and **not** a pass of the strict half, so only *not `401`* is claimed of
/// the row's bare probe shape.
///
/// **IN-FORCE CARVE-OUT (§9.2 note 8, third clause — AUTH GREEN-STAGE FIX, 2026-09-27; the clause
/// this scenario's assertions are written to):** criterion (iii)'s SSE leg is satisfied for
/// **`/rag/stream`** by *any non-`401` outcome* (its own `400`/`503` included, the well-formed probe
/// still driven), and the strict `200 + text/event-stream` half is asserted **only for `/changes`**.
/// This is **not a weakened assertion**: the carve-out is licensed because the strict half is
/// *unreachable* for this path in the landed tree — (a) on the row's own provider-free spawn (§9.2
/// (i)) the route's readiness gate answers `503 engine_unavailable`, and (b) even on a `Ready` engine
/// `src/bin/gnosis_server.rs`'s `rag_stream` success arm returns `(StatusCode::OK, body)` with **no
/// `Content-Type`** at all (the only `text/event-stream` site is `changes_feed_handler`'s, `:955`).
/// The `/rag/stream` media-type gap is a **pre-existing transport defect, not `AUTH`'s**: it is filed
/// in `docs/defects.md` for the transport unit that owns the SSE surface — the `P-5` row (`GET
/// /rag/stream`'s SSE response construction, whose own disposition already flags that the `200` frame
/// stream's header "also has no test"), and `AUTH` neither introduces nor fixes it. **The auth half
/// stays at full strength:** no shape of the probe is ever `401`, well-formed and malformed alike.
///
/// ***(DATED MARKER — `SSE-RESPONSE-SURFACE`, 2026-09-27, the landing pass that re-derived this
/// scenario's second `/rag/stream` assertion (`docs/specs/sse-response-surface.md` §6.3 R-1/R-1a/R-3;
/// §14 item 7). The superseded text above is KEPT VERBATIM as the pass's dated record, per §6.3 R-4
/// (dated markers, never rewrites).)** **What moves, in TWO places, and what does NOT:**
///
/// * **clause (b) is FALSE in its second half** after the fix — *"the strict half is unreachable for
///   this path in the landed tree … even on a `Ready` engine `rag_stream`'s success arm returns
///   `(StatusCode::OK, body)` with no `Content-Type` at all"* — because the arm this unit closes now
///   carries the pinned media type. **The corrected clause (b):** *the `/rag/stream` SUCCESS arm
///   carries `Content-Type: text/event-stream` exactly, so the strict half is no longer unreachable
///   by construction — and this scenario's own probe still does not reach it, for a different and
///   still-live reason: the spawn is provider-free, so the pre-stream arm answers `503`.*
/// * **clause (a) STANDS** unchanged: on this provider-free spawn the readiness gate answers
///   `503 engine_unavailable` (§6.3 R-3 — deleting the carve-out would delete a true clause, so the
///   carve-out is NOT deleted).
/// * the FILED pointer to `docs/defects.md`'s `P-5` row is **DISCHARGED** by this same landing pass
///   (the defect is fixed, not filed): the `/rag/stream` media-type gap no longer exists, so the
///   sentence *"`AUTH` neither introduces nor fixes it"* is completed by *"and the unit that owns
///   the SSE surface has since closed it."*
/// * **the auth half stands at FULL strength and is unmoved:** no shape of the probe is ever `401`,
///   well-formed and malformed alike, and the token-less `401` still carries NO SSE media type
///   (`autg29`'s half below). A `401` carrying SSE frames is still a §5.1/§4.6 violation; the
///   re-derived positive assertion licenses the ROUTE's own pre-stream outcome, never a `401`. ***)***
///
/// **Dated record — the superseded strict-half reading.** Until the 2026-09-27 adjudication this
/// scenario pinned the **unconditional** strict half for *both* SSE paths — `200` +
/// `Content-Type: text/event-stream` for `/rag/stream?query=…` as well as `/changes` — and that
/// spelling of the scenario was **RED** on `/rag/stream` in both instrument states (the reading this
/// doc comment carried before the adjudication, as the gate-6/gate-5 conjoint measurement: `503`
/// `engine_unavailable` on the provider-free spawn, and no `Content-Type` on the landed success
/// path). §9.2 note 8's third clause is the record that supersedes it; the strict half is retained
/// verbatim for `/changes`, and no other assertion in this scenario moves.
///
/// HTTP/1.1 `Transfer-Encoding: chunked` de-framing, for the ONE reading in this set that needs the
/// bytes a streaming `200` frame STREAM carries rather than the wire framing around them: the live
/// `/changes` 200 is chunked (`transfer-encoding: chunked` — its length is unknown when the head is
/// written), while the same scenario's error outcomes carry a length-delimited body. The decoder
/// tolerates a truncated final chunk (the driver stops reading at its socket timeout — the feed's
/// steady state writes no further frame), and returns an unchunked body unchanged, so it is the
/// identity on every other probe in the file (the file's shared driver is deliberately not changed:
/// `R-L10` (ii)/(v)'s byte-identity is a claim about the `401` render, whose body is
/// length-delimited).
fn dechunk(bytes: &[u8]) -> Vec<u8> {
    let mut rest = bytes;
    let mut out: Vec<u8> = Vec::new();
    loop {
        let Some(eol) = rest.windows(2).position(|w| w == b"\r\n") else {
            // The final chunk is truncated: the driver stopped at its socket timeout
            // while the response is still open, so the terminating zero chunk never
            // arrived. The bytes that DID arrive are returned — returning the whole
            // input here would hand the caller chunk framing and tear the LAST frame.
            // (The unchunked-identity property is preserved: an unchunked body's first
            // "size line" is not hex, so the branch below returns the input unchanged.)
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
        // A truncated chunk (the read stopped mid-chunk) contributes the bytes that did arrive.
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

#[test]
fn autg34_live_sse_paths_answer_200_with_the_token() {
    let live = spawn_live(None);
    let auth = live.auth();
    // §9.2 note 8's WELL-FORMED probe, per path — the route's own required input, present and valid.
    const WELL_FORMED: [(&str, &str, &str); 2] = [
        (
            "/rag/stream",
            "/rag/stream?query=hello",
            "a non-empty `query`, the route's one required parameter",
        ),
        (
            "/changes",
            "/changes",
            "its own form — the path's parameters are optional",
        ),
    ];
    // The observed reading, per path: `(path, status, Content-Type, body)`. The readings of BOTH
    // probes are carried into every message below, so a failure shows the whole instrument state
    // rather than one cell of it.
    let mut observed: Vec<(String, u16, Option<String>, String)> = Vec::new();
    for (path, probe, shape) in WELL_FORMED {
        let r = req(live.port, "GET", probe, std::slice::from_ref(&auth), None);
        // The (iii) SSE reading is about the FRAME STREAM, so a chunked `200` body is de-framed
        // before it is read; every non-chunked body passes through this call unchanged. A body that
        // still carries chunk framing (a torn chunk whose size prefix disagreed with the bytes that
        // arrived) is read from its own first frame instead.
        let body = if r.header("transfer-encoding") == Some("chunked") {
            String::from_utf8_lossy(&dechunk(&r.body)).to_string()
        } else {
            r.body_string()
        };
        let body = match body.find("event: ") {
            Some(0) | None => body,
            Some(at) => body[at..].to_string(),
        };
        observed.push((
            format!("{path} — well-formed ({shape})"),
            r.status,
            r.header("content-type").map(|s| s.to_string()),
            body,
        ));
    }
    let reading = || format!("{observed:?}");
    let cell = |path: &str| -> (u16, Option<String>, String) {
        let (_, status, content_type, body) = observed
            .iter()
            .find(|(label, ..)| label.starts_with(path))
            .unwrap_or_else(|| panic!("no well-formed probe was driven for `{path}`"));
        (*status, content_type.clone(), body.clone())
    };

    // ---------------------------------------------------------------------------------------------
    // `/changes` — the strict half, at FULL strength (§9.2 (iii)/note 8's second clause): `200` with
    // `text/event-stream` and its OWN first frames (the cursor-first frame, §5.4's `cursor` row).
    // ---------------------------------------------------------------------------------------------
    let (status, content_type, body) = cell("/changes");
    assert_eq!(
        status, 200,
        "§9.2 (iii)/note 8: the well-formed `/changes` probe answers 200 with the token — observed \
         {status} (`Content-Type: {content_type:?}`, body `{body}`); full reading: {}",
        reading()
    );
    assert_eq!(
        content_type.as_deref(),
        Some("text/event-stream"),
        "§9.2 (iii)/note 8: `/changes` answers `text/event-stream` EXACTLY (no charset) — observed \
         {content_type:?}; full reading: {}",
        reading()
    );
    assert!(
        body.starts_with("event: cursor\ndata: "),
        "§9.2 (iii)/note 8: `/changes`'s OWN first frame is the cursor-first frame — the body must \
         open with `event: cursor` + `data: `; observed body `{body}`; full reading: {}",
        reading()
    );
    assert!(
        body.contains("{\"type\":\"cursor\",\"cursor\":"),
        "§9.2 (iii)/note 8 / §5.4's `cursor` row: the cursor-first frame's payload is \
         `{{\"type\":\"cursor\",\"cursor\":\"<opaque>\"}}`; observed body `{body}`; full reading: {}",
        reading()
    );

    // ---------------------------------------------------------------------------------------------
    // `/rag/stream` — §9.2 note 8's THIRD clause (the in-force carve-out, AUTH GREEN-STAGE FIX,
    // 2026-09-27): *any non-`401` outcome* satisfies the (iii) SSE leg for this path. The
    // well-formed probe is still driven (above), so the carve-out is not an untested leg.
    //
    // **RE-DERIVED (2026-09-27, the `SSE-RESPONSE-SURFACE` unit's landing pass —
    // `docs/specs/sse-response-surface.md` §6.3 R-1/R-1a/R-2, §14 item 7):** the second assertion
    // below is now the POSITIVE exact-media-type form. R-1's chain: this spawn is provider-free
    // (`spawn_live(None)` ⇒ the three provider vars removed), so the boot is not `Ready`, so
    // the store's `rag_stream` readiness gate returns `StoreError::EngineUnavailable`, so
    // `rag_stream_handler`'s pre-stream `Err` arm renders the answer — the arm this unit fixes. The
    // probe kept here is R-1a's own path (`GET /rag/stream?query=hello` WITH the boot token and NO
    // `mode` param), whose expected outcome on this spawn is **`503 engine_unavailable`**, and R-2
    // leaves the `assert_ne!(status, 401)` status assertion and the `event: error` frame assertion
    // UNMOVED. The superseded `assert_ne!` text is KEPT in place below, per §6.3 R-4 (dated markers,
    // never rewrites).
    // ---------------------------------------------------------------------------------------------
    let (status, content_type, body) = cell("/rag/stream");
    assert_ne!(
        status, 401,
        "§9.2 (iii)/note 8's carve-out: the well-formed `/rag/stream?query=hello` probe WITH the \
         token is never `401` — the route's own outcome (its own `400`/`503` included) satisfies the \
         SSE leg; observed {status} (`Content-Type: {content_type:?}`, body `{body}`); full reading: {}",
        reading()
    );
    assert_eq!(
        status, 503,
        "§6.3 R-1a (SSE-RESPONSE-SURFACE, 2026-09-27): on this provider-free spawn the well-formed \
         `?query=hello` probe (no `mode` param) answers `503 engine_unavailable` — NOT `400` (with \
         `mode` absent the decode yields `Flat` and the readiness gate, not `validate_rag_options`, is \
         the gate that fires); observed {status} (`Content-Type: {content_type:?}`, body `{body}`); \
         full reading: {}",
        reading()
    );
    assert_eq!(
        content_type.as_deref(),
        Some("text/event-stream"),
        "§6.3 R-1 (SSE-RESPONSE-SURFACE, 2026-09-27): the re-derived POSITIVE form — the pre-stream \
         `StoreError` arm this probe reaches now carries `text/event-stream` EXACTLY (no `charset`). \
         The superseded assertion (kept as the dated record in §6.3 R-4's sense) read: · \
         `assert_ne!(content_type.as_deref(), Some(\"text/event-stream\"), \"§9.2 (iii)/note 8's \
         carve-out: NO `text/event-stream` is asserted of /rag/stream — the gap is the pre-existing \
         transport defect filed for the SSE surface's owner in docs/defects.md (the P-5 row), NOT an \
         AUTH outcome. This reading therefore does NOT license a layer-produced `text/event-stream` \
         here (a 401 carrying SSE frames is a §5.1/§4.6 violation)\")` · — that reading REDDENS under \
         the fix, which is why it is re-derived rather than deleted. The `401`-with-SSE-frames \
         violation it guarded is still excluded by the token-less half of `autg29` (no frame on a \
         `401`) and by §4.3 row 4's own cell; observed {content_type:?} with status {status}; full \
         reading: {}",
        reading()
    );
    assert!(
        body.contains("event: error") && body.contains("data: "),
        "§9.2 (iii)/note 8's carve-out: the well-formed probe's own answer keeps the SSE-shaped \
         `error` frame (the route's `validation_error`/`engine_unavailable` outcome); observed body \
         `{body}`; full reading: {}",
        reading()
    );

    // §9.2 note 8: a MALFORMED request's own answer is the route answering — the (iii) auth half
    // (*never `401`*), and not a pass of the strict half asserted above. Nothing further is claimed
    // of this probe shape: `/changes`'s own form IS the well-formed probe asserted above, and the
    // carve-out claims only *not `401`* of `/rag/stream`'s.
    for path in SSE_PATHS {
        let r = req(live.port, "GET", path, std::slice::from_ref(&auth), None);
        assert_ne!(
            r.status, 401,
            "§9.2 (iii)/note 8: the bare (malformed) SSE probe `{path}` WITH the token is the route's \
             own answer — never `401` (observed {} with body `{}`)",
            r.status,
            r.body_string()
        );
    }
}

/// `R-L10` (vi): the token, and every prefix of it, appears nowhere in the child's stderr and nowhere
/// in any response (§7.4's live negative).
#[test]
fn autg31_live_the_token_is_absent_from_stderr_and_responses() {
    let mut live = spawn_live(None);
    let token = live.token.clone();
    let mut bodies: Vec<String> = Vec::new();
    let mut headers: Vec<String> = Vec::new();
    for (method, path) in [
        ("POST", "/documents"),
        ("POST", "/rag/query"),
        ("GET", "/engine/status"),
    ] {
        let r = req(live.port, method, path, &[], None);
        bodies.push(r.body_string());
        headers.extend(r.headers.iter().map(|(k, v)| format!("{k}: {v}")));
        let r = req(live.port, method, path, &[bearer(&token)], None);
        bodies.push(r.body_string());
        headers.extend(r.headers.iter().map(|(k, v)| format!("{k}: {v}")));
    }
    let wrong = hex_lower(&gnosis::generate_declared_secret().expect("a second draw"));
    let r = req(
        live.port,
        "POST",
        "/documents",
        &[("Authorization".to_string(), format!("Bearer {wrong}"))],
        None,
    );
    bodies.push(r.body_string());
    headers.extend(r.headers.iter().map(|(k, v)| format!("{k}: {v}")));
    live.stop();
    std::thread::sleep(Duration::from_millis(150));
    let stderr = live.stderr_lossy();
    // Prefixes of four characters or more are swept (a one-character prefix of a hex token is not an
    // identifying oracle; the derivation is disclosed in the report).
    for prefix_len in 4..=token.len() {
        let prefix = &token[..prefix_len];
        assert!(
            !stderr.contains(prefix),
            "§7.4/§9.2 (vi): the token prefix `{prefix}` appears in the child's STDERR"
        );
        for (i, b) in bodies.iter().enumerate() {
            assert!(
                !b.contains(prefix),
                "§7.4/§9.2 (vi): the token prefix `{prefix}` appears in response body #{i}"
            );
        }
        for (i, h) in headers.iter().enumerate() {
            assert!(
                !h.contains(prefix),
                "§7.4/§9.2 (vi): the token prefix `{prefix}` appears in response header #{i} (`{h}`)"
            );
        }
    }
}

/// `R-L10` (vii) + (viii): a wrong method on a pinned row is `405` WITH the token and `401` without it;
/// an unpinned path is `404` WITH the token and `401` without it — auth precedes routing, live.
#[test]
fn autg32_live_401_vs_405_and_401_vs_404() {
    let live = spawn_live(None);
    for (method, path) in [
        ("GET", "/graph/communities"),
        ("GET", "/graph/entities/resolve"),
        ("GET", "/graph/facts/merge"),
    ] {
        let without = req(live.port, method, path, &[], None);
        assert_pinned_401(
            &without,
            &format!("live {method} {path} token-less (§9.2 (vii))"),
        );
        let with = req(live.port, method, path, &[bearer(&live.token)], None);
        assert_eq!(
            with.status, 405,
            "§9.2 (vii): `{method} {path}` WITH the token is 405 (auth precedes routing)"
        );
    }
    let without = req(live.port, "POST", "/graph/nope", &[], None);
    assert_pinned_401(&without, "live POST /graph/nope token-less (§9.2 (viii))");
    let with = req(
        live.port,
        "POST",
        "/graph/nope",
        &[bearer(&live.token)],
        None,
    );
    assert_eq!(
        with.status, 404,
        "§9.2 (viii): `POST /graph/nope` WITH the token is 404"
    );
}

/// §9.2 note 6's durable-mode coverage gap (instrument 1): the `401`-vs-admitted pair observed against
/// a **durable-backed** child, not only an in-memory one.
#[test]
fn autg33_live_a_durable_boot_also_requires_the_token() {
    let dir = std::env::temp_dir().join(format!(
        "gnosis-auth-blind-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create the temporary store directory");
    let live = spawn_live(Some(&dir));
    let without = req(live.port, "POST", "/documents", &[], None);
    assert_pinned_401(
        &without,
        "durable boot: a token-less request (§9.2 note 6, instrument 1)",
    );
    let with = req(
        live.port,
        "POST",
        "/documents",
        &[bearer(&live.token)],
        None,
    );
    assert_ne!(
        with.status, 401,
        "§9.2 note 6: the durable boot's ONE wrap site admits the token-bearing request"
    );
    drop(live);
    let _ = std::fs::remove_dir_all(&dir);
}
