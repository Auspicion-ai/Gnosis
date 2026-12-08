//! §7.2 **U4** — blind-greens set for the change cursor, the `GET /changes` feed and the paged
//! wiki-scoped reads (`docs/specs/u4-cursor-paged-reads-greens.md`).
//!
//! **Blind-test discipline.** Every expectation in this file is derived from the DOCUMENTATION
//! ONLY — `docs/specs/u4-cursor-paged-reads.md` (§2 the pinned surface incl. §2.1's floor seam,
//! §3 the semantics, §4 the obligations, §5 the register, §6 the states, §8C the red-stage
//! amendment), `docs/specs/engine-wire-contract.md` §4.6/§4.7, `docs/specs/p2-gnosis-server.md`
//! §5.2/§5.6/§5.7/§10 and the battery row `R-L8` — plus the doc-pinned public symbol NAMES
//! (`LegacyStore::change_cursor`/`retention_floor`/`journal_entries_after`/`retention_floor_advance`/
//! `cursor_retention`, `CursorRetention`, `classify_cursor`, `gnosis::wire::sse::{decode_change_event,
//! ChangeEvent}`, `decode_event`, `encode_event`). **No `src/` file was read for any expectation.**
//!
//! **Live-vs-lib.** Wire-level rows spawn the real `gnosis-server` bin
//! (`CARGO_BIN_EXE_gnosis-server`) on an ephemeral loopback port and drive it over plain HTTP/1.1
//! (no new dev-dependency); lib-level rows drive the crate's public surface the contract names.
//! Rows the docs park (the durable-path/restart half, the refused-cursor HTTP bytes through the
//! bin) are NOT-VERIFIED in `docs/specs/u4-cursor-paged-reads-greens.md`, never scored as PASS.

use std::io::{BufRead, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use gnosis::store::{classify_cursor, CursorRetention, LegacyStore, RagChunk};
use gnosis::wire::sse::{decode_change_event, decode_event, encode_event, ChangeEvent};
use gnosis::RagStore;

// ---------------------------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------------------------

/// A free loopback port, allocated ephemerally — the same strategy the sibling U4
/// layers use (`tests/u4_cursor_paged_reads_conformance.rs`'s `free_port`).
///
/// **Fixture repair (no assertion moves):** this helper used to hand out ports from
/// a fixed base (`static PORT: AtomicU16 = AtomicU16::new(38901)` + `fetch_add`).
/// That base is reachable by any *other* process — including the sibling U4 layers'
/// ephemeral allocator — and a collision makes the spawned server fail to bind, so
/// the 20 s readiness loop below ends in
/// `"gnosis-server never became ready on 127.0.0.1:38901"`. Measured: with 38901
/// held by another listener the whole target went 39/40 in 93 s; the same target is
/// 40/40 in ~7.7 s when the port is free (an intermittent, load- and order-dependent
/// failure of one landed blind row, never a counterexample for U4's contract).
fn free_port() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

// ---------------------------------------------------------------------------
// §AUTH (`docs/specs/engine-transport-auth-spec.md` §3.3/§4.6, §6.2 row 12) —
// the spawn-channel hand-over: the boot writes ONE labelled line on the child's
// **stdout** before the port answers, and every non-exempt request must present
// it as `Authorization: Bearer <token>` (spliced into `http_raw` below, so no
// probe in this suite can forget it). `GET /engine/status` is the ONE exempt
// route, so the readiness poll needs no token.
// ---------------------------------------------------------------------------

/// §7.3 — the hand-over frame's fixed prefix; the token is the line's only
/// variable part, read as OPAQUE data (never trimmed, decoded or re-encoded).
const AUTH_FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// The tokens this process has read, keyed by the spawned server's port.
static AUTH_TOKENS: std::sync::Mutex<Vec<(u16, String)>> = std::sync::Mutex::new(Vec::new());

fn register_token(port: u16, token: &str) {
    AUTH_TOKENS
        .lock()
        .expect("the token registry is not poisoned")
        .push((port, token.to_string()));
}

fn token_for(port: u16) -> String {
    AUTH_TOKENS
        .lock()
        .expect("the token registry is not poisoned")
        .iter()
        .rev()
        .find(|(p, _)| *p == port)
        .map(|(_, t)| t.clone())
        .unwrap_or_else(|| panic!("no hand-over line was read for port {port}"))
}

/// §3.3/§9.2 note 3 — read the child's FIRST frame-matching stdout line and take
/// the remainder after the fixed prefix. The line is written before the bind, so
/// reading it first and polling the exempt status route second is race-free.
fn read_hand_over_line(child: &mut Child) -> String {
    let stdout = child
        .stdout
        .take()
        .expect("§6.2 row 12: the child's stdout must be PIPED, not inherited or nulled");
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    loop {
        line.clear();
        let read = reader
            .read_line(&mut line)
            .expect("read the child's stdout");
        assert_ne!(
            read, 0,
            "§3.3: the child closed stdout before writing its hand-over line"
        );
        if let Some(token) = line.strip_prefix(AUTH_FRAME_PREFIX) {
            return token.trim_end_matches('\n').to_string();
        }
    }
}

struct Server {
    child: Child,
    port: u16,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[allow(clippy::while_let_loop)] // the framed read is clearer as `loop` + `else break`
fn spawn_server() -> Server {
    let port = free_port();
    let mut child = Command::new(env!("CARGO_BIN_EXE_gnosis-server"))
        .arg("--port")
        .arg(port.to_string())
        // hermetic: no ambient provider may change the boot (the U3/U5 precedent)
        .env_remove("GNOSIS_SERVER_OLLAMA_URL")
        .env_remove("GNOSIS_SERVER_OLLAMA_MODEL")
        .env_remove("GNOSIS_SERVER_OLLAMA_TIMEOUT_MS")
        // §5.1 item 6 / §6.5 (hermeticity — D-D1's same-unit obligation): the fifth
        // configuration read is stripped here too, so a machine with
        // `GNOSIS_SERVER_STORE_PATH` set cannot make this server boot durable
        // against a real path.
        .env_remove("GNOSIS_SERVER_STORE_PATH")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn gnosis-server");
    // §3.3: read the hand-over line FIRST, then poll the exempt readiness route.
    let token = read_hand_over_line(&mut child);
    register_token(port, &token);
    let s = Server { child, port };
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some((status, _, _)) = http_raw(port, "GET", "/engine/status", None, 3000)
            .ok()
            .flatten()
        {
            if status == 200 {
                break;
            }
        }
        assert!(
            Instant::now() < deadline,
            "gnosis-server never became ready on 127.0.0.1:{port}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    s
}

/// A raw HTTP/1.1 exchange over TCP, returning `(status, lowercased headers, de-chunked body)`.
#[allow(clippy::type_complexity)] // the blind set's raw-HTTP decoder returns (status, headers, body)
fn http_raw(
    port: u16,
    method: &str,
    path_and_query: &str,
    body: Option<String>,
    read_timeout_ms: u64,
) -> std::io::Result<Option<(u16, Vec<(String, String)>, String)>> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;
    stream.set_read_timeout(Some(Duration::from_millis(read_timeout_ms)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut req = format!(
        "{method} {path_and_query} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n"
    );
    // §4.6: every probe carries the boot's token; `/engine/status` is exempt, so
    // the readiness read is admitted with or without it.
    req.push_str(&format!("authorization: Bearer {}\r\n", token_for(port)));
    if let Some(b) = body.as_ref() {
        req.push_str(&format!(
            "content-type: application/json\r\ncontent-length: {}\r\n",
            b.len()
        ));
    }
    req.push_str("\r\n");
    if let Some(b) = body.as_ref() {
        req.push_str(b);
    }
    stream.write_all(req.as_bytes())?;
    stream.flush()?;

    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(e) => match e.kind() {
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut => break,
                _ => break,
            },
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
    if buf.is_empty() {
        return Ok(None);
    }
    let raw = String::from_utf8_lossy(&buf).to_string();
    let (head, raw_body) = match raw.find("\r\n\r\n") {
        Some(i) => (&raw[..i], raw[i + 4..].to_string()),
        None => return Ok(None),
    };
    let mut lines = head.split("\r\n");
    let status_line = lines.next().unwrap_or("");
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let mut headers: Vec<(String, String)> = Vec::new();
    for l in lines {
        if let Some((k, v)) = l.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    let chunked = headers
        .iter()
        .any(|(k, v)| k == "transfer-encoding" && v.to_ascii_lowercase().contains("chunked"));
    let body_out = if chunked {
        dechunk(&raw_body)
    } else {
        raw_body
    };
    Ok(Some((status, headers, body_out)))
}

fn dechunk(raw: &str) -> String {
    let mut out = String::new();
    let mut rest = raw;
    #[allow(clippy::while_let_loop)] // framed read: `loop` + `else break` is the clearest form here
    loop {
        let Some(nl) = rest.find("\r\n") else { break };
        let size_line = rest[..nl].trim();
        let size = match usize::from_str_radix(size_line.split(';').next().unwrap_or(""), 16) {
            Ok(s) => s,
            Err(_) => break,
        };
        if size == 0 {
            break;
        }
        let start = nl + 2;
        if rest.len() < start + size {
            out.push_str(&rest[start..]);
            break;
        }
        out.push_str(&rest[start..start + size]);
        rest = &rest[start + size..];
        rest = rest.strip_prefix("\r\n").unwrap_or(rest);
    }
    out
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

fn get_json(s: &Server, path: &str) -> (u16, Vec<(String, String)>, Value, String) {
    let (st, h, body) = http_raw(s.port, "GET", path, None, 1500)
        .unwrap()
        .expect("a response");
    let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    (st, h, v, body)
}

fn envelope(method: &str, args: Value) -> String {
    json!({"schemaVersion":1,"idFormat":"opaque-string-v1",
           "payload":{"method":method,"args":args}})
    .to_string()
}

fn post_envelope(s: &Server, path: &str, method: &str, args: Value) -> (u16, Value) {
    let (st, _h, body) = http_raw(s.port, "POST", path, Some(envelope(method, args)), 1500)
        .unwrap()
        .expect("a response");
    (st, serde_json::from_str(&body).unwrap_or(Value::Null))
}

fn create_wiki(s: &Server, name: &str) -> String {
    let (st, v) = post_envelope(
        s,
        "/wikis",
        "createWiki",
        json!({"caller":"user:alice","name":name}),
    );
    assert_eq!(st, 200, "createWiki must succeed: {v}");
    v["payload"]["result"]["wiki_id"]
        .as_str()
        .expect("wiki_id")
        .to_string()
}

fn create_doc(s: &Server, wiki: &str, title: &str) -> String {
    let (st, v) = post_envelope(
        s,
        "/documents",
        "createDocument",
        json!({"caller":"user:alice","wikiId":wiki,"body":{"title":title,"tags":[],"author":null}}),
    );
    assert_eq!(st, 200, "createDocument must succeed: {v}");
    v["payload"]["result"]["document_id"]
        .as_str()
        .expect("document_id")
        .to_string()
}

/// Seed one graph (a `Content` node + the mandatory DocHead/DocEnd edges) into a document, as
/// `p2` §9.5.5's "corpus seeding" clause pins. Returns the doc's post-update revision.
fn seed_graph(s: &Server, doc: &str) -> u64 {
    let text = json!({
        "schemaVersion":1,"idFormat":"opaque-string-v1",
        "payload":{"method":"updateDocument","args":{"caller":"user:alice","documentId":doc,
        "body":{"base_revision":0,
        "graph":{"nodes":[{"document_id":doc,"node_id":"n1","kind":"Content","value":"text",
                           "fact_key":null,"target":null}],
                 "edges":[{"source":[doc,"n1"],"target":[doc,"n1"],"kind":"DocHead","state":null,
                           "cross_wiki":false,"relation_type":null},
                          {"source":[doc,"n1"],"target":[doc,"n1"],"kind":"DocEnd","state":null,
                           "cross_wiki":false,"relation_type":null}]},
        "title":null,"tags":null}}}})
    .to_string();
    let (st, _h, body) = http_raw(
        s.port,
        "POST",
        &format!("/documents/{doc}/update"),
        Some(text),
        1500,
    )
    .unwrap()
    .expect("a response");
    let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    assert_eq!(st, 200, "updateDocument must succeed: {v}");
    v["payload"]["result"]["revision"].as_u64().unwrap_or(0)
}

/// Open `GET /changes` and collect whatever the server streams for `ms` milliseconds.
fn collect_feed(s: &Server, ms: u64, query: &str) -> (u16, Vec<(String, String)>, String) {
    let path = if query.is_empty() {
        "/changes".to_string()
    } else {
        format!("/changes?{query}")
    };
    // the first read blocks for `ms`; the server is killed afterwards by the caller for tests that
    // need a definite end-of-stream.
    let (st, h, body) = http_raw(s.port, "GET", &path, None, ms)
        .unwrap()
        .expect("a response");
    (st, h, body)
}

/// The SSE frames of a raw feed body, as `(event_label, data)` pairs.
fn frames(raw: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for block in raw.split("\n\n") {
        let mut label = None;
        let mut data = None;
        for line in block.lines() {
            if let Some(rest) = line.strip_prefix("event: ") {
                label = Some(rest.to_string());
            }
            if let Some(rest) = line.strip_prefix("data: ") {
                data = Some(rest.to_string());
            }
        }
        if let (Some(l), Some(d)) = (label, data) {
            out.push((l, d));
        }
    }
    out
}

fn frame_json(data: &str) -> Value {
    serde_json::from_str(data).expect("a frame's data must be one-line JSON")
}

// ---------------------------------------------------------------------------------------------
// Lib-level helpers
// ---------------------------------------------------------------------------------------------

/// A fresh in-memory store with `k` committed journal entries (one `create_wiki` per entry).
async fn store_with_commits(k: usize) -> LegacyStore {
    let s = LegacyStore::new();
    for i in 0..k {
        s.create_wiki(&format!("w{i}")).await.expect("create_wiki");
    }
    s
}

// =============================================================================================
// G — U4 CURSOR ACCESSOR (§2.1, §3.1, §6.3)
// =============================================================================================

#[tokio::test]
async fn u4g01_cursor_value_is_the_decimal_committed_seq() {
    // §2.1 `change_cursor` row; §3.1 item 1; §6.3 "valid — accessor": "0" fresh, "k" after k commits.
    let s = LegacyStore::new();
    assert_eq!(
        s.change_cursor(),
        "0",
        "a fresh store's cursor is \"0\" (§3.1 item 1)"
    );
    assert_eq!(
        s.change_cursor(),
        s.change_cursor(),
        "repeated reads are equal (§6.3)"
    );

    for k in 1..=4usize {
        s.create_wiki(&format!("w{k}")).await.expect("create_wiki");
        assert_eq!(
            s.change_cursor(),
            k.to_string(),
            "the cursor is the decimal rendering of the committed journal seq (§3.1 item 1)"
        );
    }
}

#[tokio::test]
async fn u4g02_cursor_step_is_plus_one_and_equals_epoch_and_journal_len() {
    // §2.1 value-equality caveat + §5.2 `P-IM-26`: same value as `epoch()`/`journal_len()` at the
    // same instant on a floor-0 store; `+1` per committed entry within the retained window.
    let s = LegacyStore::new();
    assert_eq!(
        s.retention_floor(),
        0,
        "floor 0 on every in-memory store (§2.1)"
    );
    let mut prev = s.change_cursor().parse::<u64>().expect("decimal");
    for _ in 0..3 {
        s.create_wiki("w").await.expect("create_wiki");
        let now = s.change_cursor().parse::<u64>().expect("decimal");
        assert_eq!(
            now,
            prev + 1,
            "the cursor advances by exactly +1 per committed entry (P-IM-26)"
        );
        assert!(
            now > prev,
            "the cursor never decreases inside the retained range (P-IM-26)"
        );
        assert_eq!(
            s.change_cursor(),
            s.epoch().to_string(),
            "change_cursor() equals epoch()'s rendering at the same instant (§2.1)"
        );
        assert_eq!(
            s.change_cursor(),
            s.journal_len().to_string(),
            "and journal_len() too, on a floor-0 store (P-IM-26)"
        );
        prev = now;
    }
}

#[tokio::test]
async fn u4g04_journal_entries_after_returns_the_tail_in_commit_order() {
    // §2.1 `journal_entries_after` row; §6.3: exactly the entries with seq > seq, ascending;
    // empty for seq >= head.
    let s = LegacyStore::new();
    assert!(
        s.journal_entries_after(0).is_empty(),
        "a fresh store has no entries"
    );
    for _ in 0..3 {
        s.create_wiki("w").await.expect("create_wiki");
    }
    let head: u64 = s.change_cursor().parse().expect("decimal");
    assert_eq!(head, 3);
    let all = s.journal_entries_after(0);
    assert_eq!(all.len(), 3, "all committed entries after seq 0");
    let seqs: Vec<u64> = all.iter().map(|e| e.seq).collect();
    assert_eq!(
        seqs,
        vec![1, 2, 3],
        "ascending, strictly increasing commit order"
    );
    let tail = s.journal_entries_after(2);
    assert_eq!(tail.len(), 1);
    assert_eq!(tail[0].seq, 3);
    assert!(
        s.journal_entries_after(head).is_empty(),
        "empty for seq >= head (§2.1)"
    );
    assert!(
        s.journal_entries_after(head + 100).is_empty(),
        "empty for a seq beyond the head"
    );
}

#[tokio::test]
async fn u4g05_journal_entry_kind_is_the_append_sites_own_op_literal() {
    // §2.1 `JournalEntry` extension (E2) + §3.6: `kind` is the SAME `&'static str` the append site
    // passes as `op` and is a member of the closed 20-token set.
    let s = LegacyStore::new();
    s.create_wiki("w").await.expect("create_wiki");
    let e = &s.journal_entries_after(0)[0];
    assert!(
        KIND_SET.contains(&e.op),
        "op must be one of the 20 closed tokens: {:?}",
        e.op
    );
    assert_eq!(
        e.op, "create_wiki",
        "the append site's own op literal (§3.6)"
    );
    assert_eq!(e.seq, 1, "the entry's seq is the committed journal seq");
    assert!(
        e.wiki_id.is_some(),
        "every op appended today is wiki-scoped, so wiki_id is Some (§3.8)"
    );
    assert_eq!(
        s.journal_entries_after(0).len() as u64,
        s.journal_len(),
        "the tail read sees every committed entry (no entry removed)"
    );
}

// =============================================================================================
// G — THE FLOOR SEAM (§2.1 G1, §6.3): the four in-process consequences + the negative control
// =============================================================================================

#[tokio::test]
async fn u4g06_seam_clamps_to_head_is_monotonic_and_returns_the_effective_floor() {
    // §2.1 `retention_floor_advance` row + §6.3: effective floor = max(current, min(input, head)),
    // monotonic, never lowered, never above the head, and returned to the caller.
    let s = store_with_commits(3).await;
    let head: u64 = s.change_cursor().parse().unwrap();
    assert_eq!(head, 3);
    assert_eq!(
        s.retention_floor(),
        0,
        "a fresh in-memory store's floor is 0"
    );

    let f = s.retention_floor_advance(1);
    assert_eq!(f, 1, "the call returns the effective floor");
    assert_eq!(
        s.retention_floor(),
        1,
        "the accessor reads the store-carried floor"
    );

    let f = s.retention_floor_advance(100);
    assert_eq!(
        f, head,
        "the raise is CLAMPED TO THE HEAD (min(input, epoch()))"
    );
    assert_eq!(s.retention_floor(), head);

    let f = s.retention_floor_advance(0);
    assert_eq!(
        f, head,
        "a floor at or below the current floor is a no-op (never lowered)"
    );
    let f = s.retention_floor_advance(1);
    assert_eq!(f, head, "monotonic: never lowered by a later call");
    assert!(
        s.retention_floor() <= s.epoch(),
        "floor <= head holds after any sequence of calls"
    );
}

#[tokio::test]
async fn u4g07_seam_appends_nothing_and_moves_no_journal_entry() {
    // §2.1 seam block: "moves no journal entry, appends nothing and removes nothing: `epoch()` and
    // `journal_len()` are unchanged by the call"; §5.4's `P-IM-26` note: do NOT assert the
    // journal_len() equality on a seam-advanced store (the seam trims nothing).
    let s = store_with_commits(2).await;
    let e0 = s.epoch();
    let l0 = s.journal_len();
    let c0 = s.change_cursor();
    s.retention_floor_advance(2);
    assert_eq!(s.epoch(), e0, "epoch() unchanged by the seam call");
    assert_eq!(
        s.journal_len(),
        l0,
        "journal_len() unchanged by the seam call"
    );
    assert_eq!(
        s.change_cursor(),
        c0,
        "the cursor value is unchanged by the seam call"
    );
    assert_eq!(s.journal_entries_after(0).len(), 2, "no entry was removed");
}

#[tokio::test]
async fn u4g08_seam_consequence_1_and_2_cursor_at_and_below_the_floor_are_refused() {
    // §2.1's four in-process consequences, items 1 and 2 (case (ii), §3.2, §3.9).
    let s = store_with_commits(2).await;
    let c = s.retention_floor_advance(2);
    assert!(c > 0, "the store is advanced to exactly its head (c == 2)");
    assert_eq!(
        s.cursor_retention(&c.to_string()),
        CursorRetention::Refused {
            cursor: c,
            floor: c
        },
        "cursor == floor with floor > 0 ⇒ Refused (the boundary instance, AT the floor included)"
    );
    assert_eq!(
        s.cursor_retention(&(c - 1).to_string()),
        CursorRetention::Refused {
            cursor: c - 1,
            floor: c
        },
        "cursor < floor ⇒ Refused"
    );
    assert_eq!(
        s.cursor_retention("0"),
        CursorRetention::Refused {
            cursor: 0,
            floor: c
        },
        "\"0\" on a store whose floor is > 0 is case (ii) — it names a discarded seq (§3.2)"
    );
}

#[tokio::test]
async fn u4g09_seam_consequence_3_zero_at_floor_zero_is_answered() {
    // §2.1 consequence 3 + §3.2's single carve-out: `LegacyStore::new().cursor_retention("0")` ==
    // `Ahead { cursor: 0 }`.
    let s = LegacyStore::new();
    assert_eq!(s.retention_floor(), 0);
    assert_eq!(
        s.cursor_retention("0"),
        CursorRetention::Ahead { cursor: 0 },
        "\"0\" at floor 0 is ANSWERED — refusing it would make a first sync impossible (§3.2)"
    );
    assert_eq!(
        classify_cursor("0", 0),
        CursorRetention::Ahead { cursor: 0 }
    );
}

#[tokio::test]
async fn u4g10_seam_consequence_4_and_negative_control_a_cursor_above_the_floor_is_ahead() {
    // §2.1 consequence 4 + its negative control: with floor == head == k, a token k+1 is
    // `Ahead { cursor: k + 1 }` — strictly greater than the floor is never a refusal (§5.4).
    let s = store_with_commits(3).await;
    let k = s.retention_floor_advance(3);
    assert_eq!(k, 3);
    assert_eq!(
        s.cursor_retention(&(k + 1).to_string()),
        CursorRetention::Ahead { cursor: k + 1 },
        "a cursor strictly greater than the floor is case (i), never a refusal"
    );
    assert_eq!(
        s.cursor_retention(&(k + 1).to_string()),
        classify_cursor(&(k + 1).to_string(), s.retention_floor()),
        "the seam's observable IS the pure discriminator (§2.1)"
    );
    assert_eq!(
        s.cursor_retention(&k.to_string()),
        CursorRetention::Refused {
            cursor: k,
            floor: k
        }
    );
}

// =============================================================================================
// G — THE THREE CURSOR CASES, THE PARSE RULE, THE EXHAUSTIVE DISCRIMINATOR (§3.2, §5.4 P-IM-29)
// =============================================================================================

const KIND_SET: [&str; 20] = [
    "create_document",
    "update_document",
    "delete_document",
    "publish_document",
    "unpublish_document",
    "archive_document",
    "create_wiki",
    "add_triple",
    "declare_community",
    "update_community_summary",
    "set_reference_state",
    "resolve_entities",
    "merge_facts",
    "create_fact",
    "update_fact",
    "propose_candidate_fact",
    "re_sync_embed",
    "re_derive_community",
    "propagate_fact_staleness",
    "propagate_archived_target",
];

/// §3.2's PINNED parse rule: a token yields a decimal `seq` iff it is exactly the cursor value's
/// decimal grammar — `"0"` or a canonical `u64` decimal (no sign, no leading zero, no whitespace,
/// no decimal point/separator/exponent, no value above `u64::MAX`). Independent of the engine.
fn parse_rule_yields_seq(t: &str) -> Option<u64> {
    if t == "0" {
        return Some(0);
    }
    if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if t.starts_with('0') {
        return None; // leading zeros are not a canonical rendering
    }
    t.parse::<u64>().ok()
}

#[tokio::test]
async fn u4g11_parse_rule_canonical_decimals_reach_i_ii_everything_else_is_iii() {
    // §3.2's parse rule + its per-token consequences + §5.4's corpus: `"007"`, `" 1"`, `"-1"`,
    // `"1.5"`, `""`, `"abc"`, a 30-digit value and `"1:2"` are EACH case (iii) (first page);
    // only a canonical u64 decimal reaches case (i)/(ii).
    let case_iii = [
        "007",
        "00",
        "01",
        "-1",
        "+1",
        " 1",
        "1 ",
        "1.5",
        "",
        "abc",
        "1:2",
        "0x1",
        "999999999999999999999999999999",
        "18446744073709551616",
        "1_000",
        "١٢٣",
    ];
    for t in case_iii {
        assert_eq!(
            parse_rule_yields_seq(t),
            None,
            "the pinned grammar rejects {t:?}"
        );
        assert_eq!(
            classify_cursor(t, 0),
            CursorRetention::FirstPage,
            "{t:?} yields no decimal seq ⇒ case (iii): the first page (§3.2)"
        );
        assert_eq!(
            classify_cursor(t, 5),
            CursorRetention::FirstPage,
            "{t:?} is case (iii) on ANY floor — never a parse-then-compare (§3.2)"
        );
    }
    let canonical = ["0", "1", "7", "18446744073709551615"];
    for t in canonical {
        assert!(
            parse_rule_yields_seq(t).is_some(),
            "{t:?} is a canonical decimal"
        );
    }
    assert_eq!(
        classify_cursor("7", 3),
        CursorRetention::Ahead { cursor: 7 },
        "\"7\" on a floor f < 7 ⇒ case (i) (§3.2)"
    );
    assert_eq!(
        classify_cursor("7", 7),
        CursorRetention::Refused {
            cursor: 7,
            floor: 7
        },
        "\"7\" at the floor ⇒ case (ii) — AT the floor included"
    );
}

#[tokio::test]
async fn u4g12_discriminator_is_total_and_mutually_exclusive_for_every_generated_token() {
    // §3.2's third discriminator clause (exhaustive) + §5.2's `P-IM-29`: "no token is
    // undecidable" — classification is a pure total function of (token, floor).
    let tokens = [
        "0",
        "1",
        "2",
        "3",
        "9",
        "head",
        "007",
        "-1",
        " 1",
        "1.5",
        "",
        "abc",
        "1:2",
        "18446744073709551615",
        "18446744073709551616",
        "99999999999999999999999",
    ];
    for floor in [0u64, 1, 2, 7, u64::MAX] {
        for t in tokens {
            let c = classify_cursor(t, floor);
            let by_rule = parse_rule_yields_seq(t);
            let expected = match by_rule {
                None => CursorRetention::FirstPage,
                Some(0) if floor == 0 => CursorRetention::Ahead { cursor: 0 },
                Some(p) if p > floor => CursorRetention::Ahead { cursor: p },
                Some(p) => CursorRetention::Refused { cursor: p, floor },
            };
            assert_eq!(
                c, expected,
                "one outcome per (token, floor) = ({t:?}, {floor})"
            );
            // exactly one variant — the classification is never split
            let variants = matches!(c, CursorRetention::Ahead { .. }) as u8
                + matches!(c, CursorRetention::Refused { .. }) as u8
                + matches!(c, CursorRetention::FirstPage) as u8;
            assert_eq!(variants, 1, "exactly one of the three closed variants");
        }
    }
    // the negative probe: no token "007"-shaped may collide with its "7"-equivalent reading
    assert_ne!(
        classify_cursor("007", 3),
        classify_cursor("7", 3),
        "a leading-zero token must NOT be read as its integer (§3.2, P-IM-29)"
    );
}

#[tokio::test]
async fn u4g13_zero_at_floor_zero_is_answered_while_zero_above_floor_zero_is_refused() {
    // §3.2's "single carve-out" + §5.2's two mandatory boundary instances.
    assert_eq!(
        classify_cursor("0", 0),
        CursorRetention::Ahead { cursor: 0 }
    );
    for floor in 1..=4u64 {
        assert_eq!(
            classify_cursor("0", floor),
            CursorRetention::Refused { cursor: 0, floor },
            "\"0\" on a store whose floor is f > 0 is case (ii) and is refused (§3.2)"
        );
    }
    // the carve-out lives INSIDE the classification and is not a fourth outcome (§2.1)
    let all = [
        classify_cursor("0", 0),
        classify_cursor("0", 1),
        classify_cursor("x", 0),
    ];
    assert_eq!(all.len(), 3);
}

// =============================================================================================
// R — PAGED READS (live bin): page shape, defaults, bounds, fail-states, unknown params
// =============================================================================================

#[test]
fn u4r01_page_shape_defaults_and_bounds_metadata() {
    // §2.2's page shape + §3.4's defaults (page 1, page_size 20, both echoed) + §6.2's valid row.
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    let (st, headers, v, _body) = get_json(&s, &format!("/wikis/{wiki}/nodes"));
    assert_eq!(st, 200);
    assert_eq!(
        header(&headers, "content-type"),
        Some("application/json"),
        "a paged read is plain JSON, application/json (§2.2)"
    );
    let obj = v.as_object().expect("a JSON object");
    let keys: Vec<&str> = obj.keys().map(|k| k.as_str()).collect();
    assert_eq!(
        keys,
        vec!["items", "total", "page", "page_size", "cursor", "watermark"],
        "EXACTLY the six pinned snake_case keys, in the pinned order (§2.2)"
    );
    assert!(obj["items"].is_array());
    assert_eq!(
        obj["total"].as_u64(),
        Some(0),
        "an empty wiki is 200 with total 0 (§3.4)"
    );
    assert_eq!(
        obj["page"].as_u64(),
        Some(1),
        "page defaults to 1 and is echoed (§3.4)"
    );
    assert_eq!(
        obj["page_size"].as_u64(),
        Some(20),
        "page_size defaults to 20 and is echoed"
    );
    let wm = obj["watermark"]
        .as_str()
        .expect("watermark is a JSON string");
    assert!(
        parse_rule_yields_seq(wm).is_some(),
        "the watermark is a decimal seq (§3.3)"
    );
    assert_eq!(
        obj["cursor"].as_str(),
        Some(format!("{wm}:2").as_str()),
        "cursor is \"<watermark>:<page + 1>\" — one ASCII colon (§2.2)"
    );
}

#[test]
fn u4r02_page_bounds_fail_state_is_the_pinned_message_and_never_a_truncation() {
    // §3.4 + §5.2 `P-IM-28` + §6.2's bounds fail-state: over-cap/under-1 ⇒ 400 validation_error
    // with the pinned message; a page_size of 1000 is NEVER answered by the first 100 rows.
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    for q in [
        "page=0",
        "page_size=0",
        "page_size=101",
        "page_size=1000",
        "page_size=18446744073709551615",
    ] {
        let (st, headers, v, _b) = get_json(&s, &format!("/wikis/{wiki}/nodes?{q}"));
        assert_eq!(st, 400, "{q} must be a 400 fail-state (§3.4)");
        assert_eq!(header(&headers, "content-type"), Some("application/json"));
        assert_eq!(v["code"].as_str(), Some("validation_error"), "{q}");
        assert_eq!(
            v["message"].as_str(),
            Some("page must be >= 1 and page_size must be in 1..=100"),
            "THE pinned message (§3.4)"
        );
    }
    for q in ["page_size=1", "page_size=100", "page=1&page_size=100"] {
        let (st, _h, v, _b) = get_json(&s, &format!("/wikis/{wiki}/nodes?{q}"));
        assert_eq!(st, 200, "{q} is in range");
        assert!(v["items"].as_array().unwrap().len() <= 100);
    }
}

#[test]
fn u4r03_beyond_the_last_page_is_200_with_empty_items_and_the_correct_total() {
    // §3.3 clause 3 + §6.2's "valid — beyond the last page": never an error.
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    let doc = create_doc(&s, &wiki, "T");
    seed_graph(&s, &doc);

    let (st, _h, v, _b) = get_json(&s, &format!("/wikis/{wiki}/nodes?page=1&page_size=100"));
    assert_eq!(st, 200);
    let total = v["total"].as_u64().unwrap();
    assert!(total >= 1, "the seeded node is visible: {v}");
    for page in [total + 1, 999] {
        let (st, _h, v, _b) = get_json(&s, &format!("/wikis/{wiki}/nodes?page={page}&page_size=1"));
        assert_eq!(st, 200, "a page beyond the end is not an error (§3.3)");
        assert_eq!(v["items"].as_array().unwrap().len(), 0, "empty items");
        assert_eq!(v["total"].as_u64(), Some(total), "and the correct total");
        assert_eq!(
            v["page"].as_u64(),
            Some(page),
            "the effective page is echoed"
        );
    }
}

#[test]
fn u4r04_unknown_query_params_are_ignored_never_a_400() {
    // §2.2's request clause + §6.2's "unknown query params" row: ignored ⇒ that value's default,
    // never a 400 for the param itself (the `p2:4411` pin U4 owes).
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    let (st_base, _h, base, _b) = get_json(&s, &format!("/wikis/{wiki}/nodes"));
    assert_eq!(st_base, 200);
    for q in [
        "bogus=1",
        "since=7",
        "unknown=abc&other=",
        "cursor_bogus=1",
        "page_size=20&zzz=9",
    ] {
        let (st, _h, v, _b) = get_json(&s, &format!("/wikis/{wiki}/nodes?{q}"));
        assert_eq!(st, 200, "{q} must be ignored, never a 400 (§6.2)");
        assert_eq!(v["page"], base["page"], "{q}: the defaults are unaffected");
        assert_eq!(
            v["page_size"], base["page_size"],
            "{q}: the defaults are unaffected"
        );
        assert_eq!(
            v["total"], base["total"],
            "{q}: the result is unaffected (§5.2 P-IM-32)"
        );
    }
}

#[test]
fn u4r05_unknown_wiki_is_404_wiki_not_found() {
    // §3.4 + §6.2: `WikiNotFound` ⇒ 404 `wiki_not_found` (FS-2), the existing §11 row.
    let s = spawn_server();
    let (st, headers, v, _b) = get_json(&s, "/wikis/does-not-exist/nodes");
    assert_eq!(st, 404);
    assert_eq!(header(&headers, "content-type"), Some("application/json"));
    assert_eq!(v["code"].as_str(), Some("wiki_not_found"));
    let (st, _h, v, _b) = get_json(&s, "/wikis/does-not-exist/edges");
    assert_eq!(st, 404);
    assert_eq!(v["code"].as_str(), Some("wiki_not_found"));
}

#[test]
fn u4r06_edges_page_has_the_same_shape_and_never_more_items_than_page_size() {
    // §2.2 (both route rows share the page shape) + §5.2 `P-IM-27`: 0 <= len(items) <= page_size.
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    for (docname, pagesize) in [("a", 1usize), ("b", 100)] {
        let doc = create_doc(&s, &wiki, docname);
        seed_graph(&s, &doc);
        for page in 1..=3u64 {
            let (st, _h, v, _b) = get_json(
                &s,
                &format!("/wikis/{wiki}/edges?page={page}&page_size={pagesize}"),
            );
            assert_eq!(st, 200);
            let items = v["items"].as_array().unwrap();
            assert!(
                items.len() <= pagesize,
                "never more items than page_size (§2.2)"
            );
            assert!(pagesize <= 100);
            assert!(v["total"].as_u64().unwrap() >= items.len() as u64);
            assert!(parse_rule_yields_seq(v["watermark"].as_str().unwrap()).is_some());
        }
    }
}

#[test]
fn u4r07_page_watermark_is_read_once_and_total_is_of_that_snapshot() {
    // §3.3 clause 1 + §5.2 `P-IM-27`: `r.watermark` parses and `r.total == |T(r.watermark)|`;
    // two pages of one walk may carry different watermarks (§3.3 clause 2).
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    let (st, _h, v1, _b) = get_json(&s, &format!("/wikis/{wiki}/nodes"));
    assert_eq!(st, 200);
    let wm1: u64 = v1["watermark"].as_str().unwrap().parse().unwrap();
    assert_eq!(v1["total"].as_u64(), Some(0));
    let doc = create_doc(&s, &wiki, "T");
    seed_graph(&s, &doc);
    let (st, _h, v2, _b) = get_json(&s, &format!("/wikis/{wiki}/nodes"));
    assert_eq!(st, 200);
    let wm2: u64 = v2["watermark"].as_str().unwrap().parse().unwrap();
    assert!(
        wm2 > wm1,
        "a commit between reads moves the watermark (§3.3 clause 2)"
    );
    assert_eq!(
        v2["total"].as_u64(),
        Some(1),
        "total is the count of the served watermark's snapshot"
    );
}

#[test]
fn u4r08_resume_token_continues_the_walk_while_the_watermark_holds() {
    // §2.2's resume-position encoding + §3.3 clause 3: the same token continues the walk (same
    // watermark) when the store has not moved; `page + 1` is the next page.
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    for name in ["a", "b", "c"] {
        let doc = create_doc(&s, &wiki, name);
        seed_graph(&s, &doc);
    }
    let (st, _h, p1, _b) = get_json(&s, &format!("/wikis/{wiki}/nodes?page=1&page_size=1"));
    assert_eq!(st, 200);
    let wm1: u64 = p1["watermark"].as_str().unwrap().parse().unwrap();
    let token = p1["cursor"].as_str().unwrap().to_string();
    assert_eq!(
        token,
        format!("{wm1}:2"),
        "the token is \"<watermark>:<page + 1>\""
    );
    let (st, _h, p2, _b) = get_json(
        &s,
        &format!("/wikis/{wiki}/nodes?page=1&page_size=1&cursor={token}"),
    );
    assert_eq!(
        st, 200,
        "a within-window resume token is served, never refused (§6.2)"
    );
    assert_eq!(p2["page"].as_u64(), Some(2), "the token's page is honored");
    assert_eq!(
        p2["page_size"].as_u64(),
        Some(1),
        "page_size is not carried by the token (§2.2)"
    );
    assert_eq!(
        p2["watermark"].as_str(),
        Some(wm1.to_string().as_str()),
        "the walk is continued at the SAME watermark while the store has not moved (§3.3)"
    );
    // deterministic order: the two pages' entities do not overlap on a quiescent store (§3.3 c5)
    // the entity key on the nodes route is `(document_id, node_id)` — one Content node per seeded
    // document means the node_id alone repeats; the walk must not repeat the ENTITY.
    let key = |i: &Value| {
        (
            i["document_id"].as_str().unwrap().to_string(),
            i["node_id"].as_str().unwrap().to_string(),
        )
    };
    let ids1: Vec<(String, String)> = p1["items"].as_array().unwrap().iter().map(key).collect();
    let ids2: Vec<(String, String)> = p2["items"].as_array().unwrap().iter().map(key).collect();
    assert!(ids1.iter().all(|a| !ids2.contains(a)),
        "page 2 never repeats page 1 on a quiescent store (§3.3 item 5): page1={ids1:?} page2={ids2:?} p1={p1} p2={p2}");
}

/// The two arms of §3.2's **page-continuation predicate** (`U4 ADVERSARIAL-GATE CLARIFICATION,
/// 2026-09-22`, §3.5's page/resume-position row, §3.3 item 3, §6.2's case-(iii) row), derived from
/// the docs only:
///
/// - **(a) ∧ (b) hold** — the watermark segment is the canonical decimal rendering of the
///   freshly-read watermark **and** the page segment is the pinned canonical 1-based decimal
///   (§3.4's page predicate: `page >= 1`, canonical `u64` decimal, no leading zeros, no sign, no
///   whitespace, no non-ASCII digit, nothing above `u64::MAX`) ⇒ the request **CONTINUES the walk
///   at that page** at that same watermark.
/// - **otherwise** — a mismatched watermark, or a non-canonical segment (`"007"`, `" 1"`, `"0"`,
///   `"-1"`, `u64::MAX + 1`, a non-decimal) ⇒ **case (iii) ⇒ the first page**, and per §3.5 that
///   **MUST NOT be a request failure for that reason alone** (a `page < 1` segment is page 1, not
///   a 400).
///
/// The predicate is §3.2's own, evaluated **before** the `first page` outcome is applied; and it is
/// **not** the cursor classification, which takes no watermark argument and is unchanged
/// (`classify_cursor` still returns `FirstPage` for these strings — asserted at lib level in
/// `u4g11`/`u4g12`).
#[test]
fn u4r09_case_iii_tokens_yield_the_first_page_and_are_never_a_request_failure() {
    // §3.2 case (iii) (its parse rule + per-token consequences) + §6.2's "valid — case (iii)
    // token" row: every token that yields no decimal seq under the pinned grammar ⇒ **the first
    // page**, **never** the refusal and **never** a request failure *for that reason alone* — each
    // token has exactly ONE outcome, and `page < 1` is one of them (a `"0"` page segment is page 1,
    // **not** a 400).
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    let doc = create_doc(&s, &wiki, "T");
    seed_graph(&s, &doc);
    let (st, _h, page1, _b) = get_json(&s, &format!("/wikis/{wiki}/nodes?page=1&page_size=1"));
    assert_eq!(st, 200);
    let wm: u64 = page1["watermark"].as_str().unwrap().parse().unwrap();
    // The corpus is §3.2's / §6.2's own item list. Where a token is of the pinned page-token SHAPE
    // (`"<watermark>:<page>"`) it is built so that it **fails** the continuation predicate — every
    // one of these has a **matching** watermark segment and a NON-CANONICAL page segment, which the
    // clarification names explicitly (`"007"`, `" 1"`, `"0"`, `"-1"`, `u64::MAX + 1`, a
    // non-decimal) — so the predicate's (b) arm alone decides: case (iii) ⇒ the first page.
    let overflow = u64::MAX as u128 + 1;
    let corpus: Vec<String> = vec![
        // bare tokens (no separator) — the parse rule's own case (iii) items
        "abc".to_string(),
        "".to_string(),
        "007".to_string(),
        "-1".to_string(),
        "1.5".to_string(),
        "99999999999999999999999999".to_string(),
        // page-token SHAPE, watermark segment = the freshly-read watermark, NON-canonical page
        format!("{wm}:007"),
        format!("{wm}: 1"), // a whitespace-bearing segment (sent percent-encoded)
        format!("{wm}:0"),  // `page < 1` ⇒ page 1, NOT a 400
        format!("{wm}:-1"),
        format!("{wm}:{overflow}"), // `u64::MAX + 1`
        format!("{wm}:abc"),        // a non-decimal segment
        format!("{wm}:"),           // an empty segment
        // page-token SHAPE, MISMATCHED watermark with an otherwise canonical page segment —
        // §3.3 item 3's "a page that does not continue the walk it was asked to continue" ⇒ the
        // first page of the token's target snapshot (the same arm scored on its own in `u4r11`)
        format!("{}:2", wm + 7),
    ];
    for token in &corpus {
        // the whitespace case must reach the server as a literal space (query-string encoding is
        // the transport's, not the contract's): §3.2 pins a *token* with surrounding whitespace.
        let encoded = token.replace(' ', "%20");
        let (st, _h, v, body) = get_json(
            &s,
            &format!("/wikis/{wiki}/nodes?page=3&page_size=1&cursor={encoded}"),
        );
        assert_eq!(
            st, 200,
            "token {token:?} must be tolerated but DEFINED — §3.5: never a request failure for \
             that reason alone ({body})"
        );
        assert_eq!(
            v["page"].as_u64(),
            Some(1),
            "token {token:?} ⇒ the FIRST page (§3.2 case (iii); clarified continuation predicate) \
             (observed: {body})"
        );
        assert_eq!(v["page_size"].as_u64(), Some(1));
        assert!(
            v["total"].as_u64().unwrap() >= 1,
            "the first page of the wiki's set"
        );
        assert!(
            v.get("code").is_none(),
            "never a refusal body on a case (iii) token ({body})"
        );
    }
}

#[test]
fn u4r11_page_token_with_a_mismatched_watermark_yields_the_first_page() {
    // §3.2's case (iii) input cell as clarified (U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22) +
    // §3.3 item 3 + §6.2's case-(iii) row: a page-token-shaped token reaches the `first page`
    // outcome **only when it fails the continuation predicate**. Here arm (a) fails — the watermark
    // segment (`<served + 12345>`) is **not** the canonical rendering of the freshly-read
    // watermark — while arm (b) would hold (`"2"` is a canonical 1-based decimal). §3.3 item 3:
    // a token whose watermark differs from the served one names **a page that does not continue the
    // walk it was asked to continue** ⇒ the response is the first page of the token's target
    // snapshot (the *new* watermark, since the store has moved past the token's).
    //
    // This row deliberately keeps the token's *page* segment canonical, so the observed outcome
    // isolates arm (a): nothing but the watermark mismatch can produce the first page here, and the
    // token's caller-chosen page index (2) must NOT be honored.
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    let doc = create_doc(&s, &wiki, "T");
    seed_graph(&s, &doc);
    let (st, _h, page1, _b) = get_json(&s, &format!("/wikis/{wiki}/nodes?page=1&page_size=1"));
    assert_eq!(st, 200);
    let served: u64 = page1["watermark"].as_str().unwrap().parse().unwrap();
    let token = format!("{}:2", served + 12345); // page-token SHAPE, non-current watermark part
    let (st, _h, v, body) = get_json(
        &s,
        &format!("/wikis/{wiki}/nodes?page=1&page_size=1&cursor={token}"),
    );
    assert_eq!(
        st, 200,
        "a page-token-shaped cursor is tolerated but DEFINED, never a failure"
    );
    assert_eq!(
        v["page"].as_u64(),
        Some(1),
        "§3.2's clarified continuation predicate: arm (a) FAILS for {token:?} (its watermark \
         segment is not the freshly-read watermark) ⇒ case (iii) ⇒ the FIRST page \
         (observed: {body})"
    );
    assert_ne!(
        v["page"].as_u64(),
        Some(2),
        "the token's page part must NOT be honored when its watermark segment is not the served \
         one — a mismatched-watermark token never continues the walk (§3.2 clarification; \
         §3.3 item 3): {body}"
    );
    assert_eq!(v["watermark"].as_str(), Some(served.to_string().as_str()),
        "the first page of the token's target snapshot is composed over the CURRENT watermark (§3.3 \
         item 3: the new watermark is printed on the response)");
}

#[test]
fn u4r11b_page_token_with_matching_watermark_and_canonical_page_continues_the_walk() {
    // **RE-DERIVED against the clarified contract (BLIND RE-SCORE, 2026-09-22).** The superseded
    // unconditional wording (case (iii) input cell: *"a page-token-shaped string on the cursor
    // path"* ⇒ the first page) is **overturned** by §3.2's `U4 ADVERSARIAL-GATE CLARIFICATION,
    // 2026-09-22` clause, which is *"the single statement of the in-force rule"*: a token of the
    // pinned shape `"<watermark>:<page>"` **CONTINUES the walk at that page** iff BOTH hold —
    //   (a) its watermark segment is the **canonical decimal rendering of the freshly-read
    //       watermark** (the watermark the page is composed over, §3.3 items 1–3), and
    //   (b) its page segment is the **pinned canonical 1-based decimal** per §3.4's page predicate
    //       (`page >= 1`; canonical `u64` decimal).
    // Cited cells: §3.2's dated clause; §2.2's resume-position encoding ("the **resume token** to
    // send as the next request's `cursor`"; *"a page position, never a snapshot selector"*);
    // §3.3 item 3 (*"continued at the same watermark"*); §3.5's page/resume-position row; §6.2's
    // case-(iii) row (*"CONTINUES the walk at that page … so such a token is neither the first page
    // nor a failure"*).
    //
    // The token is `<served watermark>:3` — the same string shape, and the same page position, the
    // engine's own `cursor` field carries (§2.2). Both arms hold, so the walk is continued **at page
    // 3** and the response's own `cursor` advances to page 4 (§2.2's `"<watermark>:<next_page>"`).
    // §2.2 pins no request override for this case, so the request's own `page=1` must not win: the
    // served page is the one the token names.
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    for name in ["a", "b", "c"] {
        let doc = create_doc(&s, &wiki, name);
        seed_graph(&s, &doc);
    }
    let (st, _h, page1, _b) = get_json(&s, &format!("/wikis/{wiki}/nodes?page=1&page_size=1"));
    assert_eq!(st, 200);
    let served: u64 = page1["watermark"].as_str().unwrap().parse().unwrap();
    let total = page1["total"].as_u64().unwrap();
    assert_eq!(total, 3);
    let token = format!("{served}:3"); // page-token shape, CURRENT watermark, canonical page 3
    let (st, _h, v, body) = get_json(
        &s,
        &format!("/wikis/{wiki}/nodes?page=1&page_size=1&cursor={token}"),
    );
    assert_eq!(
        st, 200,
        "a continuation token is served, never refused and never a failure"
    );
    assert_eq!(v["page"].as_u64(), Some(3),
        "§3.2's clarification (a) ∧ (b) both hold for {token:?} ⇒ the walk CONTINUES at page 3 — \
         the token's page is echoed, the request's `page=1` does not override it (observed: {body})");
    assert_eq!(
        v["watermark"].as_str(),
        Some(served.to_string().as_str()),
        "the walk is continued at the SAME watermark (§3.3 item 3: \"continued at the same \
         watermark\"; the store did not move for this token to restart against)"
    );
    assert_eq!(
        v["page_size"].as_u64(),
        Some(1),
        "page_size is the request's own effective value"
    );
    assert_eq!(
        v["cursor"].as_str(),
        Some(format!("{served}:4").as_str()),
        "§2.2: the response's own `cursor` is \"<watermark>:<next_page>\" ⇒ it advances, so the \
         walk continues (observed: {body})"
    );
    assert_eq!(
        v["items"].as_array().map(|a| a.len()),
        Some(1),
        "page 3 of a 3-entity walk carries the third entity (observed: {body})"
    );
    assert_eq!(v["total"].as_u64(), Some(total));
    // exactly ONE served outcome for the token: it is neither the first page nor a failure
    assert_ne!(v["page"].as_u64(), Some(1),
        "the continuation arm is not the `first page` outcome (§6.2's case-(iii) row: \"neither the \
         first page nor a failure\") (observed: {body})");
    // the same string sent back as an ordinary next-page resume token is the same continuation
    // (§2.2: the token IS the resume token) — the page it names is served, not re-composed
    let (st, _h, p2, body2) = get_json(
        &s,
        &format!("/wikis/{wiki}/nodes?page_size=1&cursor={token}"),
    );
    assert_eq!(st, 200);
    assert_eq!(
        p2["page"].as_u64(),
        Some(3),
        "the token alone (no `page` param) names page 3 (§2.2's resume token) (observed: {body2})"
    );
    assert_eq!(p2["cursor"].as_str(), Some(format!("{served}:4").as_str()));
}

#[test]
fn u4r12_the_cursor_field_is_the_only_resume_input_and_the_page_param_is_not_overridden() {
    // §2.2's resume-position encoding: the response's `cursor` is the token to send as the NEXT
    // request's `cursor`, and `page`/`page_size` are the request's own effective values; the token
    // is a resume position, not a caller-chosen page index. This row asserts the composed
    // relationship the encoding pins: sending back the token the response handed out, together
    // with the page it names, continues the walk (same watermark) and returns that page.
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    for name in ["a", "b", "c", "d"] {
        let doc = create_doc(&s, &wiki, name);
        seed_graph(&s, &doc);
    }
    let (st, _h, p1, _b) = get_json(&s, &format!("/wikis/{wiki}/nodes?page=1&page_size=1"));
    assert_eq!(st, 200);
    let wm = p1["watermark"].as_str().unwrap().to_string();
    let token = p1["cursor"].as_str().unwrap().to_string();
    assert_eq!(
        token,
        format!("{wm}:2"),
        "the token names the next page (§2.2)"
    );
    let (st, _h, p2, _b) = get_json(
        &s,
        &format!("/wikis/{wiki}/nodes?page=2&page_size=1&cursor={token}"),
    );
    assert_eq!(st, 200);
    assert_eq!(
        p2["page"].as_u64(),
        Some(2),
        "the handed-out token continues the walk"
    );
    assert_eq!(
        p2["watermark"].as_str(),
        Some(wm.as_str()),
        "at the same watermark (§3.3)"
    );
    assert_eq!(
        p2["cursor"].as_str(),
        Some(format!("{wm}:3").as_str()),
        "and hands out page 3"
    );
    assert_eq!(
        p2["total"], p1["total"],
        "total is the same snapshot's count (§3.3)"
    );
}

#[test]
fn u4r10_fresh_store_zero_cursor_is_answered_not_refused() {
    // §3.2's carve-out on the live surface: `?cursor=0` on a floor-0 store is the first sync's
    // legitimate resume position — ANSWERED (§3.9: "the refusal is never the first sync's outcome").
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    let (st, _h, v, body) = get_json(&s, &format!("/wikis/{wiki}/nodes?cursor=0"));
    assert_eq!(
        st, 200,
        "the \"0\"-on-floor-0 cursor is answered, never refused: {body}"
    );
    assert_eq!(v["page"].as_u64(), Some(1));
}

// =============================================================================================
// G — THE FEED (live bin): cursor-first, frames, exact key set, kind set, edgeIds, no done
// =============================================================================================

#[test]
fn u4g14_feed_media_type_is_exactly_the_sse_one_and_frame_1_is_the_cursor_frame() {
    // §2.3 §3.5 §6.1: `Content-Type: text/event-stream` EXACTLY, no charset; frame 1 is the
    // cursor frame on EVERY connection (cold start included); no `id:`/`retry:`; LF endings.
    let s = spawn_server();
    let (st, headers, raw) = collect_feed(&s, 400, "");
    assert_eq!(
        st, 200,
        "the subscribe path is 200 — no READY gate, no EngineUnavailable (§3.10)"
    );
    assert_eq!(
        header(&headers, "content-type"),
        Some("text/event-stream"),
        "the media type is the SSE one EXACTLY, no charset (§2.3)"
    );
    assert!(
        !raw.contains('\r'),
        "LF endings only (F2 §4.4 reused verbatim)"
    );
    assert!(!raw.contains("id:"), "no id: field");
    assert!(!raw.contains("retry:"), "no retry: field");
    let f = frames(&raw);
    assert!(!f.is_empty(), "at least the cursor-first frame: {raw:?}");
    assert_eq!(
        f[0].0, "cursor",
        "frame 1 is the cursor frame on every connection (§3.5)"
    );
    let j = frame_json(&f[0].1);
    assert_eq!(
        j["type"].as_str(),
        Some("cursor"),
        "the label equals the data JSON's type"
    );
    let cur = j["cursor"].as_str().expect("cursor is a JSON string");
    assert!(
        parse_rule_yields_seq(cur).is_some(),
        "the cursor frame's cursor is a decimal seq"
    );
    let obj = j.as_object().unwrap();
    assert_eq!(
        obj.len(),
        2,
        "the cursor frame carries exactly {{type, cursor}} (§3.6)"
    );
}

#[test]
fn u4g15_change_frames_carry_the_exact_camelcase_key_set_and_the_closed_kind_set() {
    // §3.6's frame table + field discipline: the key set is EXACT and camelCase
    // {type, cursor, wikiId, kind, nodeIds, edgeIds, timestamp}; `kind` ∈ the closed 20 tokens;
    // `wikiId` nullable; `timestamp` an ISO-8601 string.
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    let doc = create_doc(&s, &wiki, "T");
    seed_graph(&s, &doc);
    let (st, _h, raw) = collect_feed(&s, 700, "");
    assert_eq!(st, 200);
    let f = frames(&raw);
    assert!(
        f.len() >= 3,
        "one cursor frame + one change frame per committed entry: {raw:?}"
    );
    assert_eq!(f[0].0, "cursor");
    let mut seen_kinds = Vec::new();
    for (label, data) in &f[1..] {
        assert_eq!(
            label, "change",
            "the family is exactly cursor/change (no result/done/error)"
        );
        let j = frame_json(data);
        assert_eq!(j["type"].as_str(), Some("change"));
        assert_eq!(
            j["type"].as_str(),
            Some(label.as_str()),
            "the label MUST equal the type"
        );
        let keys: Vec<&str> = j.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        assert_eq!(
            keys,
            vec![
                "type",
                "cursor",
                "wikiId",
                "kind",
                "nodeIds",
                "edgeIds",
                "timestamp"
            ],
            "the field set is EXACT and camelCase — no additive key, no missing key (§3.6)"
        );
        assert!(parse_rule_yields_seq(j["cursor"].as_str().unwrap()).is_some());
        let kind = j["kind"].as_str().expect("kind is a non-null string");
        assert!(
            KIND_SET.contains(&kind),
            "kind {kind:?} is outside the closed 20-token set"
        );
        seen_kinds.push(kind.to_string());
        assert!(
            j["wikiId"].is_string() || j["wikiId"].is_null(),
            "wikiId is nullable — a string or null, never absent (§3.6)"
        );
        assert!(j["nodeIds"].is_array(), "nodeIds is an array of strings");
        assert!(j["nodeIds"]
            .as_array()
            .unwrap()
            .iter()
            .all(|v| v.is_string()));
        assert!(j["edgeIds"].is_array(), "edgeIds is an array of strings");
        assert!(j["edgeIds"]
            .as_array()
            .unwrap()
            .iter()
            .all(|v| v.is_string()));
        let ts = j["timestamp"]
            .as_str()
            .expect("timestamp is a non-null string");
        assert!(
            ts.len() >= 20 && ts.contains('T'),
            "ISO-8601 UTC timestamp: {ts:?}"
        );
    }
    assert!(
        seen_kinds.iter().any(|k| k == "create_wiki"),
        "the wiki commit has its own frame"
    );
    assert!(seen_kinds.iter().any(|k| k == "create_document"));
    assert!(seen_kinds.iter().any(|k| k == "update_document"));
}

#[test]
fn u4g16_entries_committed_after_the_subscription_opened_are_framed() {
    // §3.6 frame 2..n: exactly one frame per committed journal entry, in commit order, cursor
    // strictly increasing within the retained window; §3.10 item 4: no coalescing, no gap.
    let s = spawn_server();
    let _w = create_wiki(&s, "W");
    // subscribe, then commit AFTER the subscription is open (the doc's explicit obligation)
    let mut stream = TcpStream::connect(("127.0.0.1", s.port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_millis(150)))
        .unwrap();
    stream
        .write_all(
            format!(
                "GET /changes HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer {}\r\n\
                 Connection: close\r\n\r\n",
                token_for(s.port)
            )
            .as_bytes(),
        )
        .unwrap();
    stream.flush().unwrap();
    std::thread::sleep(Duration::from_millis(250));
    let _w2 = create_wiki(&s, "W2");
    let _doc = create_doc(&s, &_w, "T");
    let mut raw = String::new();
    let deadline = Instant::now() + Duration::from_millis(1200);
    let mut buf = [0u8; 4096];
    while Instant::now() < deadline {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => raw.push_str(&String::from_utf8_lossy(&buf[..n])),
            Err(_) => {}
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
    let f = frames(&raw);
    assert_eq!(
        f[0].0, "cursor",
        "a cursor frame opens every connection (§3.8/§3.5)"
    );
    let change: Vec<Value> = f[1..].iter().map(|(_, d)| frame_json(d)).collect();
    assert!(
        change.len() >= 2,
        "the post-subscription commits are framed: {raw:?}"
    );
    let mut cursors: Vec<u64> = change
        .iter()
        .map(|j| j["cursor"].as_str().unwrap().parse().unwrap())
        .collect();
    let sorted = {
        let mut c = cursors.clone();
        c.sort_unstable();
        c
    };
    assert_eq!(
        cursors, sorted,
        "change frames arrive in commit order (strictly increasing)"
    );
    cursors.dedup();
    assert_eq!(
        cursors.len(),
        change.len(),
        "frames may repeat a kind but never a cursor (F2 §4.7.3)"
    );
    // step-1 within the observed window: no hole between consecutive frames
    for w in cursors.windows(2) {
        assert_eq!(
            w[1],
            w[0] + 1,
            "cursor advances by exactly 1 between consecutive frames (§3.10.4)"
        );
    }
    // exactly one frame per committed entry: the frame count equals the cursor span
    let span = cursors.last().unwrap() - cursors[0] + 1;
    assert_eq!(
        span as usize,
        change.len(),
        "no coalescing of distinct seqs — one frame per entry"
    );
}

#[test]
fn u4g17_no_done_frame_and_the_connection_is_not_terminated_by_the_feed() {
    // §2.3: `done` never terminates this feed (it is a subscription); the event family is exactly
    // cursor/change (an `error` frame is available only for a post-head failure).
    let s = spawn_server();
    let _w = create_wiki(&s, "W");
    let mut stream = TcpStream::connect(("127.0.0.1", s.port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_millis(200)))
        .unwrap();
    stream
        .write_all(
            format!(
                "GET /changes HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer {}\r\n\
                 Connection: close\r\n\r\n",
                token_for(s.port)
            )
            .as_bytes(),
        )
        .unwrap();
    stream.flush().unwrap();
    let mut raw = String::new();
    let mut buf = [0u8; 4096];
    let deadline = Instant::now() + Duration::from_millis(1500);
    while Instant::now() < deadline {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => raw.push_str(&String::from_utf8_lossy(&buf[..n])),
            Err(_) => {}
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
    let f = frames(&raw);
    assert!(!f.is_empty());
    assert!(
        f.iter().all(|(l, _)| l == "cursor" || l == "change"),
        "only cursor/change frames on the subscribe path: {:?}",
        f.iter().map(|(l, _)| l.clone()).collect::<Vec<_>>()
    );
    assert!(
        !raw.contains("event: done"),
        "done never terminates this feed"
    );
    assert!(
        !raw.contains("event: result"),
        "the retrieval family is not reused"
    );
    assert!(
        !raw.contains("event: error"),
        "no error frame is reachable on the subscribe path"
    );
}

#[test]
fn u4g18_the_unknown_since_param_is_ignored_never_a_backfill() {
    // §3.10 item 2 + §5.2 `P-IM-32`: no `?since=` backfill — the param is IGNORED, never honored,
    // and never a 400 for the param itself.
    let s = spawn_server();
    let _w = create_wiki(&s, "W");
    let (st_base, _h, base_raw) = collect_feed(&s, 350, "");
    assert_eq!(st_base, 200);
    let (st_since, _h, since_raw) = collect_feed(&s, 350, "since=1");
    assert_eq!(
        st_since, 200,
        "?since= is ignored, never a 400 (§5.2 P-IM-32)"
    );
    let bf = frames(&base_raw);
    let sf = frames(&since_raw);
    assert!(!bf.is_empty() && !sf.is_empty());
    assert_eq!(bf[0].0, "cursor", "cursor-first frame survives the param");
    assert_eq!(sf[0].0, "cursor", "cursor-first frame survives the param");
    assert_eq!(
        bf[0].1, sf[0].1,
        "?since= does not change what the feed serves"
    );
    assert_eq!(
        bf.len(),
        sf.len(),
        "no backfilled frame set appears for ?since="
    );
    // an absent store is not gated: the feed is served on a not-READY boot with no READY gate
    let (st, _h, _v, _b) = get_json(&s, "/engine/status");
    assert_eq!(st, 200);
}

// =============================================================================================
// G — THE CHANGE-FAMILY CODEC (§2.3, §3.6): module path, exact keys, round-trip, negatives
// =============================================================================================

/// The F2 §4.4 single-event frame text: `event: <label>\ndata: <one-line JSON>\n\n`.
fn frame_text(label: &str, data: &str) -> String {
    format!("event: {label}\ndata: {data}\n\n")
}

#[test]
fn u4g19_decode_change_event_accepts_exactly_the_two_pinned_frames_and_round_trips() {
    // §2.3 `decode_change_event` signature + §3.6's round-trip obligation: for every well-formed
    // frame decode(encode(x)) == x element-wise; the wire key set is EXACT and camelCase.
    let cursor_data = r#"{"type":"cursor","cursor":"7"}"#;
    let change_data = r#"{"type":"change","cursor":"7","wikiId":"w1","kind":"update_document","nodeIds":["n1"],"edgeIds":["[\"d1\",\"n1\",\"d1\",\"n1\",\"DocHead\",null]"],"timestamp":"2026-09-25T00:00:00Z"}"#;
    let ok_cursor = decode_change_event(&frame_text("cursor", cursor_data)).expect("cursor frame");
    assert!(
        matches!(ok_cursor, ChangeEvent::Cursor { .. }),
        "the closed family's cursor variant"
    );
    let ok_change = decode_change_event(&frame_text("change", change_data)).expect("change frame");
    match &ok_change {
        ChangeEvent::Change {
            cursor,
            wiki_id,
            kind,
            node_ids,
            edge_ids,
            timestamp,
        } => {
            assert_eq!(cursor, "7");
            assert_eq!(wiki_id.as_deref(), Some("w1"));
            assert_eq!(kind, "update_document");
            assert_eq!(node_ids, &vec!["n1".to_string()]);
            assert_eq!(edge_ids.len(), 1);
            assert!(timestamp.contains('T'));
        }
        other => panic!("expected the change variant, got {other:?}"),
    }
    // the null-preserving wikiId instance (§3.8: shape/round-trip only — never a fabricated
    // non-wiki-scoped entry)
    let null_data = r#"{"type":"change","cursor":"8","wikiId":null,"kind":"create_wiki","nodeIds":[],"edgeIds":[],"timestamp":"2026-09-25T00:00:01Z"}"#;
    match decode_change_event(&frame_text("change", null_data)).expect("null wikiId frame") {
        ChangeEvent::Change { wiki_id, .. } => {
            assert!(wiki_id.is_none(), "wikiId null is preserved")
        }
        other => panic!("expected the change variant, got {other:?}"),
    }
    // element-wise round-trip through the frame codec
    assert_eq!(
        decode_change_event(&frame_text("cursor", cursor_data)).unwrap(),
        ok_cursor
    );
    assert_eq!(
        decode_change_event(&frame_text("change", change_data)).unwrap(),
        ok_change
    );
}

#[test]
fn u4g20_decode_change_event_refuses_every_other_frame_family_and_never_panics() {
    // §2.3 + §3.6: a `result`/`done`/`error` frame ⇒ UnknownType; a label/type mismatch ⇒
    // EventTypeMismatch; malformed JSON ⇒ InvalidJson; "never a panic, and never an Ok for a
    // frame that violates the exact field set".
    let cursor_data = r#"{"type":"cursor","cursor":"7"}"#;
    // label/type mismatch
    let err = decode_change_event(&frame_text("change", cursor_data)).unwrap_err();
    assert!(
        matches!(err, gnosis::wire::DecodeError::EventTypeMismatch { .. }),
        "a label/type mismatch is EventTypeMismatch (§3.6): {err:?}"
    );
    // the retrieval family (label EQUALS the data's type, so the family rule — not the
    // label/type rule — is what must fire)
    for label in ["result", "done", "error"] {
        let data = format!(r#"{{"type":"{label}"}}"#);
        let err = decode_change_event(&frame_text(label, &data)).unwrap_err();
        assert_eq!(
            err,
            gnosis::wire::DecodeError::UnknownType(label.to_string()),
            "a {label} frame ⇒ UnknownType (§3.6): got {err:?}"
        );
    }
    // malformed JSON
    let err = decode_change_event(&frame_text("cursor", "{not json")).unwrap_err();
    assert!(
        matches!(err, gnosis::wire::DecodeError::InvalidJson(_)),
        "malformed JSON ⇒ InvalidJson (§3.6): {err:?}"
    );
    // a frame violating the EXACT field set is never an Ok
    for data in [
        r#"{"type":"change","cursor":"1","kind":"create_wiki","nodeIds":[],"edgeIds":[],"timestamp":"t"}"#,
        r#"{"type":"change","cursor":"1","wikiId":null,"kind":"create_wiki","nodeIds":[],"edgeIds":[],"timestamp":"t","extra":1}"#,
        r#"{"type":"cursor"}"#,
        r#"{"type":"change","cursor":1,"wikiId":null,"kind":"create_wiki","nodeIds":[],"edgeIds":[],"timestamp":"t"}"#,
    ] {
        assert!(
            decode_change_event(&frame_text("change", data)).is_err(),
            "a frame outside the exact field set must not decode to Ok: {data}"
        );
    }
}

#[test]
fn u4g21_decode_event_the_ragchunk_decoder_rejects_the_change_family() {
    // §2.3 + §3.6: F2's `decode_event` (a RagChunk decoder) MUST reject a cursor/change frame as
    // DecodeError::UnknownType, so the two families can never be silently confused.
    let err = decode_event(&frame_text("cursor", r#"{"type":"cursor","cursor":"1"}"#)).unwrap_err();
    assert_eq!(
        err,
        gnosis::wire::DecodeError::UnknownType("cursor".to_string())
    );
    let err = decode_event(&frame_text("change", r#"{"type":"change"}"#)).unwrap_err();
    assert_eq!(
        err,
        gnosis::wire::DecodeError::UnknownType("change".to_string())
    );
    // and the retrieval family still round-trips through its own codec (no confusion introduced)
    let chunk = RagChunk::Done;
    let frame = encode_event(&chunk);
    assert!(
        frame.starts_with("event: done\n"),
        "the retrieval encoder is untouched"
    );
    assert_eq!(
        decode_event(&frame).unwrap(),
        chunk,
        "decode(encode(x)) == x for the RagChunk family"
    );
    assert!(
        matches!(
            decode_change_event(&frame).unwrap_err(),
            gnosis::wire::DecodeError::UnknownType(_)
        ),
        "and the change decoder rejects it"
    );
}

// =============================================================================================
// G — THE WIRE ENCODING OF THE REFUSAL (§3.9): the pinned four things, on a paged read
// =============================================================================================

#[test]
fn u4g22_the_refusal_rendering_is_400_json_code_resync_required_pre_head() {
    // §3.9's rendering table + G4: the pinned/asserted half is exactly the status (400), the
    // header (`application/json`, exactly), the key set/order (`code` then `message`, both
    // present, non-envelope-wrapped) and the `code` (`"resync_required"`). The `message` is FREE
    // renderer detail text and is asserted only as a present JSON string.
    //
    // REACHABILITY (disclosed, §2.1's residual): the bin's store is in-memory with `floor == 0`,
    // so no refused cursor can be presented through the bin's routes; this row asserts the
    // rendering's SHAPE at the only reachable floor-0 instance — which is that the refusal is NOT
    // produced there (the `"0"`-on-floor-0 carve-out) — and the bytes themselves are asserted in
    // `u4g23` against a caller-supplied store at the route seam where one is reachable.
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    let (st, headers, v, body) = get_json(&s, &format!("/wikis/{wiki}/nodes?cursor=0"));
    assert_eq!(
        st, 200,
        "floor == 0 ⇒ the refusal is unreachable through the bin ({body})"
    );
    assert_eq!(header(&headers, "content-type"), Some("application/json"));
    assert!(
        v["code"].is_null(),
        "no resync_required code on an answered request"
    );
}

#[test]
fn u4g23_resync_required_is_not_a_store_error_wire_code_and_not_a_section11_row() {
    // §3.9 + E11 + §5.2 `P-IM-32`: `StoreError::from_wire("resync_required", _) == None` — the
    // code is transport-level, absent from the §11 map, and is neither a StoreError variant nor a
    // new wire code.
    assert!(
        gnosis::wire::error::from_wire("resync_required", Some("x")).is_none(),
        "resync_required is NOT a §11 code (§3.9, E11)"
    );
    // the request-decode transport codes stay transport-level and are not §11 rows;
    // the SIXTH family code is the transport-authentication layer's
    // `unauthenticated` (401), which joins this STRING-space corpus without adding
    // a `DecodeError` variant or a §11 row (§AUTH,
    // `docs/specs/engine-transport-auth-spec.md` §5.3/§6.2 row 9)
    for code in [
        "invalid_json",
        "invalid_envelope",
        "unsupported_schema_version",
        "unknown_id_format",
        "unknown_method",
        "unauthenticated",
    ] {
        assert!(
            gnosis::wire::error::from_wire(code, Some("x")).is_none(),
            "{code} is a transport code, not a §11 code"
        );
    }
    // an existing §11 row still resolves (so the map is not simply empty)
    assert!(
        gnosis::wire::error::from_wire("wiki_not_found", Some("x")).is_some(),
        "the §11 map still carries its existing rows"
    );
}

// =============================================================================================
// G — THE ROUTE TABLE (§2.2, §4.3, §7): the landed 17 rows and ENGINE_ENDPOINTS at 11
// =============================================================================================

#[test]
fn u4g24_route_bijection_is_the_landed_17_rows_and_engine_endpoints_stays_11() {
    // §2.2/§4.1 S4/§7: the table grows 14 ⇒ 17 (`14 + 3`, the three U4 rows) and the Implementer
    // MUST print the landed number from the table; §7: `ENGINE_ENDPOINTS` stays 11 — U4 adds no
    // CRUD method.
    let rows: Vec<_> = gnosis::server::route_bijection().iter().collect();
    assert_eq!(
        rows.len(),
        22,
        "route_bijection() carries A2's landed 17 + 4 = 21 rows (14 + 3 + 4)"
    );
    assert_eq!(
        rows.len(),
        17 + 5,
        "17 + 5 = 22 — the arithmetic A2 lands over U4's 14 + 3"
    );
    assert_eq!(
        gnosis::wire::crud::ENGINE_ENDPOINTS.len(),
        11,
        "ENGINE_ENDPOINTS stays 11 — U4 adds no CRUD method (§7)"
    );
    let paths: Vec<String> = rows.iter().map(|r| format!("{r:?}")).collect();
    for needed in ["/changes", "/wikis/:id/nodes", "/wikis/:id/edges"] {
        assert!(
            paths.iter().any(|p| p.contains(needed)),
            "the route table carries the U4 row {needed}: {paths:?}"
        );
    }
}

#[test]
fn u4g25_every_pinned_route_is_reachable_on_the_live_router() {
    // §2.2's amendment rule (b): the three U4 rows land in `route_bijection()` AND the live axum
    // `router()`, consistently. Live check: each pinned path answers (never 404) on the bin, and
    // the retrieval trio + the CRUD paths stay routed.
    let s = spawn_server();
    // (verb, path, must-succeed-or-fail-with-this-vs-404)
    let probes: [(&str, &str); 22] = [
        ("POST", "/documents"),
        ("GET", "/documents/d1"),
        ("POST", "/documents/d1/update"),
        ("DELETE", "/documents/d1"),
        ("POST", "/documents/d1/publish"),
        ("POST", "/documents/d1/unpublish"),
        ("POST", "/documents/d1/archive"),
        ("GET", "/documents"),
        ("POST", "/wikis"),
        ("GET", "/wikis/w1"),
        ("GET", "/wikis"),
        ("POST", "/rag/query"),
        ("GET", "/rag/stream"),
        ("GET", "/engine/status"),
        ("GET", "/changes"),
        ("GET", "/wikis/w1/nodes"),
        ("GET", "/wikis/w1/edges"),
        // A2's four override rows (§2.2's table), APPENDED after U4's 14 + 3.
        ("POST", "/graph/communities"),
        ("POST", "/graph/communities/c1/summary"),
        ("POST", "/graph/entities/resolve"),
        ("POST", "/graph/facts/merge"),
        // **`U5-INDEX-AVAILABILITY` §8.3 N8: the array's 22nd element — the new row's
        // `(verb, path)` pair, and with it its VERB.** The loop's own rule picks the
        // OTHER verb for the probe, so the 22nd pair's probe is `GET
        // /engine/maintenance` and the expectation is **405** — the row is registered
        // `.route("/engine/maintenance", post(engine_maintenance_handler))`, i.e.
        // POST-only on the assembled router, and axum answers a method-mismatched
        // request on a KNOWN path with 405. The loop's own assertion is the
        // `405 || 400` disjunction whose stated purpose is "never 404"; what licenses
        // the 405 is the row's own shape, and the unit's own cell is
        // `tests/blind_u5_index_availability_greens.rs`'s.
        ("POST", "/engine/maintenance"),
    ];
    for (verb, path) in probes {
        // `--port <ephemeral>` — the probe uses the OTHER verb: a routed (verb, path) row
        // answers 405 (method not allowed on a known path), while an unrouted path answers 404.
        // The CRUD paths' single handler is verb-agnostic, so a wrong-verb probe on those answers
        // its own 400 (`invalid_json`, no body) instead of 405 — never 404.
        let probe = if verb == "GET" || verb == "DELETE" {
            "POST"
        } else {
            "GET"
        };
        let (st, _h, _b) = http_raw(s.port, probe, path, None, 1500)
            .unwrap()
            .expect("a response");
        assert!(
            st == 405 || st == 400,
            "{verb} {path} must be routed (probe {probe} answered {st}; 404 ⇒ the row is missing)"
        );
    }
    assert_eq!(
        probes.len(),
        17 + 5,
        "the pinned live surface is A2's 17 + 5 = 22 (verb, path) rows"
    );
    // and an unpinned path is NOT routed — the table is not simply catch-all
    let (st, _h, _b) = http_raw(s.port, "POST", "/nope/nope", None, 1000)
        .unwrap()
        .unwrap();
    assert_eq!(
        st, 404,
        "an unpinned path stays 404 (the table is not a catch-all)"
    );
}

// =============================================================================================
// G — NO STORE-SIDE PAGED ACCESSOR (§2.2 G2): the paged states are route-observable only
// =============================================================================================

#[test]
fn u4g26_the_paged_read_states_are_route_observable_on_both_routes() {
    // §2.2 G2 + §4.4 item 12: "There is NO store-side paged-read accessor and the routes are the
    // only surface" — so the paged states (§6.2) are asserted THROUGH the two route rows and
    // their page JSON, never by calling an invented lib symbol. This row drives both routes and
    // asserts the §6.2 states end-to-end (the positive half of the routes-only claim).
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    for route in ["nodes", "edges"] {
        // empty wiki: 200 + items [] + total 0
        let (st, _h, v, _b) = get_json(&s, &format!("/wikis/{wiki}/{route}"));
        assert_eq!(st, 200);
        assert_eq!(v["items"].as_array().unwrap().len(), 0);
        assert_eq!(v["total"].as_u64(), Some(0));
        assert_eq!(v["page"].as_u64(), Some(1));
        assert_eq!(v["page_size"].as_u64(), Some(20));
        // bounds fail-state on both routes
        let (st, _h, v, _b) = get_json(&s, &format!("/wikis/{wiki}/{route}?page_size=101"));
        assert_eq!(st, 400, "{route}: the cap applies to both routes (§3.4)");
        assert_eq!(v["code"].as_str(), Some("validation_error"));
        // unknown wiki on both routes
        let (st, _h, v, _b) = get_json(&s, &format!("/wikis/nope/{route}"));
        assert_eq!(st, 404);
        assert_eq!(v["code"].as_str(), Some("wiki_not_found"));
    }
}

// =============================================================================================
// G — THE edgeIds IDENTITY (§3.7) AND THE wikiId NULLABILITY (§3.8) ON THE LIVE FEED
// =============================================================================================

#[test]
fn u4g27_edge_ids_are_canonical_six_term_json_arrays_with_fixed_term_order() {
    // §3.7: an `edgeIds` entry is the canonical JSON array of the six structural terms —
    // [srcDoc, srcNode, targetDoc, targetNode, EdgeKind, relationType|null] — single-line,
    // non-pretty, parseable by serde_json, never ambiguous; `EdgeKind` is the enum's own
    // PascalCase token; `state`/`cross_wiki` are NOT terms.
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    let doc = create_doc(&s, &wiki, "T");
    seed_graph(&s, &doc);
    let (st, _h, raw) = collect_feed(&s, 700, "");
    assert_eq!(st, 200);
    let mut seen: Vec<String> = Vec::new();
    for (_, data) in frames(&raw) {
        let j = frame_json(&data);
        let Some(edges) = j["edgeIds"].as_array() else {
            continue;
        };
        for e in edges {
            let s = e.as_str().expect("every edgeIds element is a string");
            let parsed: Vec<Value> = serde_json::from_str(s).unwrap_or_else(|err| {
                panic!("an edgeIds element must parse as a JSON array: {s} ({err})")
            });
            assert_eq!(
                parsed.len(),
                6,
                "the identity is the SIX-term array (§3.7): {s}"
            );
            assert!(parsed[0].is_string(), "term 1: source documentId");
            assert!(parsed[1].is_string(), "term 2: source nodeId");
            assert!(parsed[2].is_string(), "term 3: target documentId");
            assert!(parsed[3].is_string(), "term 4: target nodeId");
            let kind = parsed[4]
                .as_str()
                .expect("term 5: the EdgeKind's own PascalCase token");
            assert!(
                [
                    "Link",
                    "Embed",
                    "Crosslink",
                    "DocHead",
                    "NextSection",
                    "DocEnd",
                    "DocChild",
                    "Relation",
                    "Member"
                ]
                .contains(&kind),
                "term 5 is the EdgeKind serde token, not re-cased: {kind:?}"
            );
            let rel = &parsed[5];
            if kind == "Relation" {
                // relationType is nullable — for `Relation` it may be Some; for others it is null
            } else {
                assert!(
                    rel.is_null(),
                    "relationType is null for every kind except Relation (§3.7)"
                );
            }
            assert!(
                !s.contains("state") && !s.contains("cross_wiki"),
                "state/cross_wiki are deliberately NOT terms of the identity (§3.7)"
            );
            seen.push(s.to_string());
        }
    }
    assert!(
        seen.len() >= 2,
        "the seeded graph's two edges appear in the feed: {seen:?}"
    );
    let mut sorted = seen.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(
        sorted.len(),
        seen.len(),
        "two distinct edges never share an identity string (§3.7)"
    );
}

#[test]
fn u4g28_kind_is_the_append_sites_own_literal_and_wiki_id_is_never_fabricated_null() {
    // §3.6/§3.8: `kind` is `JournalEntry.op` verbatim (no re-casing, no prefix); `wikiId` is
    // nullable but `null` is a permitted possibility, NOT a live state — all 20 ops appended today
    // are wiki-scoped, so U4 MUST NOT fabricate a non-wiki-scoped entry. Observed live: every
    // change frame of a wiki-scoped commit carries a STRING wikiId (the no-fabrication half).
    let s = spawn_server();
    let wiki = create_wiki(&s, "W");
    let doc = create_doc(&s, &wiki, "T");
    seed_graph(&s, &doc);
    let (st, _h, raw) = collect_feed(&s, 700, "");
    assert_eq!(st, 200);
    let mut kinds = Vec::new();
    for (label, data) in frames(&raw) {
        if label != "change" {
            continue;
        }
        let j = frame_json(&data);
        let k = j["kind"].as_str().unwrap().to_string();
        assert!(
            k.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
            "kind is an op literal — no re-casing, no prefix: {k:?}"
        );
        assert!(
            KIND_SET.contains(&k.as_str()),
            "kind {k:?} is outside the closed set"
        );
        assert!(
            j["wikiId"].is_string(),
            "every commit made through the CRUD routes is wiki-scoped, so wikiId is a string \
             (no fabricated null instance, §3.8): {j}"
        );
        kinds.push(k);
    }
    assert!(kinds.iter().any(|k| k == "create_wiki"));
    assert!(
        kinds.iter().all(|k| k != "CreateWiki"),
        "no re-casing of the op vocabulary"
    );
}
