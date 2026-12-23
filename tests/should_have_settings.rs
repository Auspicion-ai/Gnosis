//! `WIKI-COMPILATION-SETTINGS` — **the opaque per-wiki compilation-settings
//! record** (the record family; no evaluation, no compile).
//!
//! Authority: `docs/specs/wiki-compilation-settings-review.md` **revision 2.1**,
//! **as amended by errata E2** (the five ambiguity rulings: E2-1 `schemaId` is
//! ownership / `schemaVersion`+`settings` are content; E2-2 an absent
//! `schemaVersion` is a bare `invalid_envelope`; E2-3 within-key order is
//! live-first then newest-first; E2-4 unknown query params are ignored; E2-5 the
//! declare's `args` are closed) — 33 clauses: `R-1`…`R-6` refusal, `WCS-1`…`WCS-9`
//! record, `W-1`…`W-8` wire, `INV-1`…`INV-10`, read with the five **ruled**
//! decisions `D-1`…`D-5`
//! (§10.2: `schemaId` = `^[a-z][a-z0-9._-]{0,63}$` — dots legal, **slash
//! refused**; canonical `settings` ≤ **8192 bytes** / **16 live keys per wiki** /
//! `schemaVersion ∈ [1, 2^31−1]`; **no `/changes` row**; **atomic replace**
//! (D-4 **C**); **no `schemaId` sharing**, now read as E2-1 splits it). Harness
//! idiom (spawn / hand-over / HTTP helpers, the feed reader, the canonicaliser
//! arithmetic) is the `tests/batched_writes.rs` / `tests/should_have_rules.rs`
//! idiom; **every assertion below is derived from the settings spec alone.**
//!
//! ## Scope of this file (the clauses of record)
//!
//! The three routes over two paths (`W-1`): the declare (`W-2`), the list
//! (`W-5`), the retire (`W-8`); the record and its identity (`WCS-1`), its
//! grammars (`WCS-2`), the **nine closed structural checks** (`WCS-3`), the
//! **exhaustive non-checks** (`WCS-4`), the lifecycle and the edit path
//! (`WCS-5`), the caps (`WCS-6`), the opacity guarantee (`WCS-7`), the audit
//! fields (`WCS-8`) and the canonical serialisation + hash preimage (`WCS-9`,
//! with its two **golden vectors**); the wire's refusal placement (`W-3`), its
//! lifecycle shapes (`W-4`), the feed boundary (`W-6`), the v1 absences (`W-7`)
//! and the invariants `INV-1`…`INV-10`.
//!
//! **No cell here compiles, renders or evaluates anything** — `R-1`/`R-5`
//! refuse that surface in terms, and the absence is asserted (a compile route
//! does not exist; a settings write emits no compiled artifact). The clauses
//! that carry **no cell** because they are documentary — `R-2` (the FR refusal),
//! `R-3` (the consumer's compile duty), `R-4` (the §14.12 appendix) and the
//! seven process steps `P1`…`P7` — are named in the unit report's coverage map,
//! not silently dropped.
//!
//! ## Readings this file pins
//!
//! 1. **The refusal's placement (`W-3`).** An **engine** refusal on the two
//!    write routes is `payload.error = {code, message}` inside the F2 envelope
//!    and carries **no** root `code`; a **transport** refusal (malformed
//!    JSON/envelope, the two schema/id codes, an unknown method) and every
//!    refusal on the plain-JSON **list read** is the top-level `{code, message}`
//!    with **no** envelope. Every refusal cell states its placement through
//!    `assert_engine_refusal` / `assert_transport_refusal`; no helper searches
//!    all placements, so a refusal that moved goes red.
//! 2. **`schemaId` is ownership, `schemaVersion`/`settings` are content (errata
//!    E2-1).** The edit path is `D-4(C)` — atomic replace: a declare over a
//!    **live** key with the **same** `schemaId` and changed content is a `200`
//!    replace carrying **one** token (the tombstone and the new live row in one
//!    transaction, `INV-10`), so what HTTP can observe immediately after is
//!    **exactly one live row, the new one**. A **different** `schemaId` under a
//!    live key is **ownership** and therefore a `409 conflict` with the holder
//!    unmoved (transfer = retire + declare). The two sibling cells
//!    `wcs5_d5_a_schema_id_collision_is_409_and_the_holder_is_unmoved` and
//!    `wcs5_d5_the_same_schema_id_with_a_new_version_is_a_replace` pin the pair.
//! 3. **Within a key the order is live-first (errata E2-3, as amended
//!    2026-12-23).** `settingKey` ascending across keys; **within one key: the
//!    live row first, then the retired rows newest-first by `createdAt`, then
//!    `retiredAt`, then `contentHash`.** The third term is the **content hash**,
//!    not "row identity" — a row's identity is a function of `createdAt`, so it
//!    would be degenerate on exactly the tie it exists to break — and it is a
//!    **total-order guarantee, not an exercised branch**: the clock is nanosecond
//!    resolution, so two rows of one key never share a `createdAt`, and no cell
//!    fakes one. (`w5_5_…` asserts the live row is `items[0]` for its key, and
//!    that the tombstones descend strictly by `createdAt`.)
//! 4. **`W-7`'s "no `schemaId` filter" (errata E2-4).** `?schemaId=` is not a
//!    second query surface: an unknown query parameter is **ignored**, so the
//!    list answers `200` with the **unfiltered** page.
//! 5. **An absent `schemaVersion` is a transport refusal (errata E2-2).**
//!    Absent ⇒ the bare top-level `400 invalid_envelope`; present but not an
//!    integer in `[1, 2^31−1]` ⇒ the engine's `400 validation_error` at
//!    `payload.error` naming the field. The two cells assert their own
//!    placements.
//! 6. **The declare's `args` are a closed set too (errata E2-5).** Any member
//!    beyond the seven is `400 validation_error` naming it — `contentHash`
//!    included (`WCS-8`: derived, never authored).
//! 7. **Message wording is unpinned** (`M-6`: no consumer may parse a
//!    `message`), but `WCS-3` requires each field refusal to **name the field**
//!    and row 9 to name the duplicated member's path. The cells assert the
//!    *named token* (case/`_`-insensitive), never a full sentence — and the
//!    **cap** messages, which the spec quotes verbatim, are asserted as the
//!    quoted substring.

use std::io::BufRead;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

// ===========================================================================
// The transport harness (the `tests/batched_writes.rs` idiom)
// ===========================================================================

/// The compiled server binary (Cargo sets this once the `[[bin]]` exists).
const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");

/// §AUTH §7.3 — the hand-over frame's fixed prefix.
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// Reserve a free loopback port, then release it so the server can bind it.
fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

/// Read the child's frame-matching stdout line (the spawn-channel token).
/// `None` means the child closed stdout before framing it — the bind-failure
/// shape (see [`spawn_server`]), which is retried rather than panicked.
fn read_hand_over_line(child: &mut Child) -> Option<String> {
    let stdout = child.stdout.take()?;
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => return None,
            Ok(_) => {}
        }
        if let Some(token) = line.strip_prefix(FRAME_PREFIX) {
            return Some(token.trim_end_matches('\n').to_string());
        }
    }
}

/// Kill the server child on drop (no zombie, no leftover process).
struct ServerGuard(Child);
impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Spawn the real server on a free port and wait for the exempt status route.
///
/// **`free_port` reserves then releases** (bind-then-close), so a concurrent
/// test process can win the port between the release and the child's bind. The
/// child's hand-over line is the readiness signal **for the bind** (§AUTH §7.3
/// emits it after a successful bind), so a child that exits before framing it is
/// retried on a fresh port instead of failing the run (this is the
/// `SHOULD-P5`-fixed idiom).
async fn spawn_server() -> (ServerGuard, String, reqwest::Client) {
    for _attempt in 0..5 {
        let port = free_port();
        #[allow(clippy::zombie_processes)]
        let mut child = Command::new(SERVER_BIN)
            .arg("--port")
            .arg(port.to_string())
            // Hermeticity: a machine with the durable knob set would otherwise
            // write the test's reads into a real path.
            .env_remove("GNOSIS_SERVER_STORE_PATH")
            .stdout(Stdio::piped())
            .spawn()
            .expect("spawn gnosis-server");
        let Some(token) = read_hand_over_line(&mut child) else {
            // The bind lost the race: reap the dead child and take a new port.
            let _ = child.wait();
            continue;
        };
        let base = format!("http://127.0.0.1:{port}");
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::AUTHORIZATION,
            reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
                .expect("the frame's token is a valid header value"),
        );
        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .expect("build the transport client");
        for _ in 0..100 {
            if let Ok(resp) = client
                .get(format!("{base}/engine/status"))
                .timeout(Duration::from_millis(200))
                .send()
                .await
            {
                if resp.status().is_success() {
                    return (ServerGuard(child), base, client);
                }
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("gnosis-server did not become ready on {base}");
    }
    panic!("gnosis-server could not bind any of the five reserved loopback ports");
}

/// A mutating route's F2 envelope (§5.1: writes are the envelope with
/// `resultVersion: 2` and a present decimal `commitToken` on success).
fn envelope(method: &str, args: Value) -> Value {
    json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"method": method, "args": args},
    })
}

fn authorship() -> Value {
    json!({"source": "Human", "authority": "HumanSenior"})
}

/// `WCS-8`: the engine **records** authorship, never arbitrates it (there is no
/// declaration rank here at all). A deliberately low-vocabulary value proves the
/// record echoes what was presented.
fn low_authorship() -> Value {
    json!({"source": "System", "authority": "System"})
}

/// The response body, parsed when it is JSON. A non-JSON body (the 404 an
/// unrouted path answers during the red stage) is surfaced as a string so the
/// status assertion's message shows what came back.
fn parsed_body(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.to_string()))
}

async fn post_json(client: &reqwest::Client, base: &str, path: &str, body: &Value) -> (u16, Value) {
    let resp = client
        .post(format!("{base}{path}"))
        .json(body)
        .send()
        .await
        .unwrap_or_else(|e| panic!("POST {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    (status, parsed_body(&text))
}

/// A raw-body POST (the malformed-JSON and duplicate-member-name cells: a
/// `serde_json::Value` cannot carry a repeated member name, so those requests
/// are authored as text).
async fn post_raw(client: &reqwest::Client, base: &str, path: &str, body: &str) -> (u16, Value) {
    let resp = client
        .post(format!("{base}{path}"))
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body.to_string())
        .send()
        .await
        .unwrap_or_else(|e| panic!("POST {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    (status, parsed_body(&text))
}

async fn get_json(client: &reqwest::Client, base: &str, path: &str) -> (u16, Value) {
    let resp = client
        .get(format!("{base}{path}"))
        .send()
        .await
        .unwrap_or_else(|e| panic!("GET {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    (status, parsed_body(&text))
}

/// A GET that keeps the **raw text** (the canonical-form and read-stability
/// cells assert over bytes, not over a re-parsed value).
async fn get_raw(client: &reqwest::Client, base: &str, path: &str) -> (u16, String) {
    let resp = client
        .get(format!("{base}{path}"))
        .send()
        .await
        .unwrap_or_else(|e| panic!("GET {path}: {e}"));
    let status = resp.status().as_u16();
    (status, resp.text().await.expect("the response body"))
}

/// Where a refusal's `{code,message}` sits on this surface — the placement is
/// part of the contract (`W-3`), so it is part of every assertion.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Placement {
    /// An **engine** refusal on the two envelope (write) routes:
    /// `payload.error = {code, message}` inside the F2 envelope, and **no** root
    /// `code`.
    Engine,
    /// A **transport** refusal (malformed JSON/envelope, unknown method, the two
    /// schema/id codes) and every refusal on the plain-JSON **list** route: the
    /// top-level `{code, message}`, and **no** `payload.error`.
    Transport,
}

impl Placement {
    fn code(self, body: &Value) -> Option<&str> {
        match self {
            Self::Engine => body.pointer("/payload/error/code").and_then(Value::as_str),
            Self::Transport => body.get("code").and_then(Value::as_str),
        }
    }

    fn message(self, body: &Value) -> &str {
        match self {
            Self::Engine => body
                .pointer("/payload/error/message")
                .and_then(Value::as_str)
                .unwrap_or(""),
            Self::Transport => body.get("message").and_then(Value::as_str).unwrap_or(""),
        }
    }

    /// `W-3` — the **other** placements must be absent. This is what stops a cell
    /// from passing because the code was found somewhere (anywhere) on the body.
    fn assert_exclusive(self, body: &Value, cell: &str) {
        match self {
            Self::Engine => {
                assert_eq!(
                    keys(&body["payload"]["error"]),
                    vec!["code".to_string(), "message".to_string()],
                    "{cell}: W-3 — an engine refusal is `payload.error = {{code, message}}` ({body})"
                );
                assert!(
                    body.get("code").is_none(),
                    "{cell}: W-3 — an engine refusal carries no root `code` ({body})"
                );
                assert!(
                    body.get("error").is_none(),
                    "{cell}: W-3 — the batch's root `error` is not this family's placement ({body})"
                );
            }
            Self::Transport => {
                assert_eq!(
                    keys(body),
                    vec!["code".to_string(), "message".to_string()],
                    "{cell}: W-3/L-1 — a transport or list-read refusal is the top-level \
                     {{code, message}} and nothing else ({body})"
                );
                assert!(
                    body.pointer("/payload/error").is_none(),
                    "{cell}: W-3 — a transport refusal has no `payload.error` ({body})"
                );
                assert!(
                    body.get("error").is_none(),
                    "{cell}: W-3 — the batch's root `error` is not this family's placement ({body})"
                );
            }
        }
    }
}

/// Assert an **engine** refusal: the status, the code at `payload.error`, and
/// that no other placement carries one (`W-3`).
fn assert_engine_refusal(
    status: u16,
    body: &Value,
    expected_status: u16,
    expected_code: &str,
    cell: &str,
) {
    assert_refusal_at(
        status,
        body,
        expected_status,
        expected_code,
        cell,
        Placement::Engine,
    );
}

/// Assert a **transport** (or list-read) refusal: the status, the code at the
/// top level, and that no `payload.error` is present (`W-3`, `L-1`).
fn assert_transport_refusal(
    status: u16,
    body: &Value,
    expected_status: u16,
    expected_code: &str,
    cell: &str,
) {
    assert_refusal_at(
        status,
        body,
        expected_status,
        expected_code,
        cell,
        Placement::Transport,
    );
}

fn assert_refusal_at(
    status: u16,
    body: &Value,
    expected_status: u16,
    expected_code: &str,
    cell: &str,
    placement: Placement,
) {
    assert_eq!(
        status, expected_status,
        "{cell}: expected {expected_status} {expected_code}, got {status} {body}"
    );
    assert_eq!(
        placement.code(body),
        Some(expected_code),
        "{cell}: the refusal must carry the canonical code at its family's placement ({body})"
    );
    placement.assert_exclusive(body, cell);
}

/// The message of an **engine** refusal (`payload.error.message`).
fn engine_message(body: &Value) -> &str {
    Placement::Engine.message(body)
}

/// The message of a **transport**/list refusal (`message`).
fn transport_message(body: &Value) -> &str {
    Placement::Transport.message(body)
}

/// `W-3`/`WCS-3`: a refusal writes nothing and returns no commit token.
fn assert_no_token(body: &Value, cell: &str) {
    assert!(
        body.pointer("/payload/commitToken").is_none() && body.get("commitToken").is_none(),
        "{cell}: a refusal returns no commit token ({body})"
    );
}

/// The sorted object keys, for the exact field-set cells (`WCS-1`: no field is
/// omitted; `null` is present-and-null where the record says "none").
fn keys(value: &Value) -> Vec<String> {
    let mut keys: Vec<String> = value
        .as_object()
        .unwrap_or_else(|| panic!("expected an object, got {value}"))
        .keys()
        .cloned()
        .collect();
    keys.sort();
    keys
}

/// `WCS-1`/§4.1 — assert the exact view field set and the audit shapes: the
/// eleven fields of the `WikiSetting` view (`wikiId`, `settingKey`, `schemaId`,
/// `schemaVersion`, `settings`, `authorship`, `caller`, `createdAt`,
/// `retiredAt`, `retiredBy`, `contentHash`) and nothing else.
fn assert_setting_view_shape(view: &Value, cell: &str) {
    let mut expected: Vec<String> = vec![
        "wikiId",
        "settingKey",
        "schemaId",
        "schemaVersion",
        "settings",
        "authorship",
        "caller",
        "createdAt",
        "retiredAt",
        "retiredBy",
        "contentHash",
    ]
    .into_iter()
    .map(str::to_string)
    .collect();
    expected.sort();
    assert_eq!(
        keys(view),
        expected,
        "{cell}: WCS-1/§4.1 the exact view field set"
    );
    assert_iso8601_utc(&view["createdAt"], &format!("{cell}: createdAt"));
    assert!(
        view["contentHash"]
            .as_str()
            .map(|h| h.len() == 16
                && h.chars()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_uppercase()))
            .unwrap_or(false),
        "{cell}: WCS-9 — contentHash is 16 lower-case hex digits ({view})"
    );
}

/// `WCS-8` — a non-empty ISO-8601 UTC shape (`…Z`).
fn assert_iso8601_utc(value: &Value, context: &str) {
    let text = value
        .as_str()
        .unwrap_or_else(|| panic!("{context}: expected a timestamp string, got {value}"));
    assert!(
        text.len() >= 20 && text.ends_with('Z') && text.contains('T'),
        "{context}: the ISO-8601 UTC shape, got {text:?}"
    );
}

/// The message text with case, `_` and `-` removed, so `settingKey`,
/// `setting_key` and `SETTINGKEY` all count as "naming the field".
fn normalise(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// `WCS-3` rows 1–6, 9: the refusal **names the field** it refused (the wording
/// itself is unpinned, `M-6` — only the named token is asserted).
fn assert_names_field(message: &str, field: &str, cell: &str) {
    let text = normalise(message);
    assert!(
        text.contains(&normalise(field)),
        "{cell}: the refusal must name `{field}` (message: {message:?})"
    );
}

/// Assert the message contains a **verbatim** quoted fragment (the two cap
/// messages, which the spec pins as text).
fn assert_message_contains(message: &str, fragment: &str, cell: &str) {
    assert!(
        normalise(message).contains(&normalise(fragment)),
        "{cell}: the pinned message fragment {fragment:?} is missing (message: {message:?})"
    );
}

// ===========================================================================
// WCS-9 — the canonical serialisation, the hash preimage and the golden vector
//
// A **test-local** implementation of the pinned canonical form, so the file can
// (a) reproduce the spec's two golden hashes independently, (b) measure the
// canonical byte length the cap is defined on, and (c) compare the engine's
// `contentHash` against a value derived from the served bytes rather than
// trusting a literal alone. `P5` says a consumer implements exactly this.
// ===========================================================================

/// `WCS-9` item 2 — the canonical UTF-8 bytes of a JSON value: object members
/// sorted by byte order, no insignificant whitespace, `serde_json` string
/// escaping (no solidus escape, no `\u` for non-ASCII), numbers by kind.
fn canonical_bytes(value: &Value) -> Vec<u8> {
    let mut out = String::new();
    write_canonical(value, &mut out);
    out.into_bytes()
}

fn write_canonical(value: &Value, out: &mut String) {
    match value {
        Value::Object(map) => {
            let mut names: Vec<&String> = map.keys().collect();
            // `&str` ordering is UTF-8 byte order — the same sort WCS-9 pins.
            names.sort();
            out.push('{');
            for (index, name) in names.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(name).expect("a JSON member name"));
                out.push(':');
                write_canonical(&map[*name], out);
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_canonical(item, out);
            }
            out.push(']');
        }
        scalar => out.push_str(&serde_json::to_string(scalar).expect("a JSON scalar")),
    }
}

/// `WCS-9` item 3 — FNV-1a, 64-bit (offset basis `0xcbf29ce484222325`, prime
/// `0x00000100000001b3`), rendered as 16 lower-case hex digits.
fn fnv1a64_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// `WCS-9` item 3 — `contentHash = fnv1a(schemaId ‖ 0x1e ‖ decimal(version) ‖
/// 0x1e ‖ canonical(settings))`.
fn content_hash(schema_id: &str, schema_version: u64, settings: &Value) -> String {
    let mut preimage = Vec::new();
    preimage.extend_from_slice(schema_id.as_bytes());
    preimage.push(0x1e);
    preimage.extend_from_slice(schema_version.to_string().as_bytes());
    preimage.push(0x1e);
    preimage.extend_from_slice(&canonical_bytes(settings));
    fnv1a64_hex(&preimage)
}

/// The golden vector's authored object (unsorted, exactly as §4 WCS-9 item 4
/// authors it).
fn golden_settings() -> Value {
    json!({
        "template": "# {{title}}",
        "path": "a/b",
        "heading_start": 2,
        "ratio": 0.5,
        "sigil": "🚀",
    })
}

/// The golden vector's canonical form, byte-exactly (§4 WCS-9 item 4).
const GOLDEN_CANONICAL: &str =
    "{\"heading_start\":2,\"path\":\"a/b\",\"ratio\":0.5,\"sigil\":\"🚀\",\"template\":\"# {{title}}\"}";

const GOLDEN_SCHEMA_ID: &str = "emerald-code-graph";
const GOLDEN_SCHEMA_VERSION: u64 = 1;
const GOLDEN_HASH: &str = "b0fcf23a292b85d9";
const GOLDEN_EMPTY_HASH: &str = "d4fd71564a2ea637";

/// `WCS-9` item 4 — the two pinned hashes reproduce from the pinned preimages.
/// A pure unit cell (no server): if this is red, the **test's** canonicaliser is
/// wrong and every canonical-form assertion below would be a false signal.
#[test]
fn wcs9_the_pinned_golden_vectors_reproduce_local_implementation() {
    let canonical = canonical_bytes(&golden_settings());
    assert_eq!(
        String::from_utf8(canonical.clone()).expect("canonical form is UTF-8"),
        GOLDEN_CANONICAL,
        "WCS-9: the golden vector's canonical text"
    );
    assert_eq!(
        canonical.len(),
        84,
        "WCS-9: the golden object canonicalises to 84 bytes"
    );
    assert_eq!(
        canonical_bytes(&json!({})),
        b"{}".to_vec(),
        "WCS-9: `{{}}` is 2 bytes"
    );
    assert_eq!(
        content_hash(GOLDEN_SCHEMA_ID, GOLDEN_SCHEMA_VERSION, &golden_settings()),
        GOLDEN_HASH,
        "WCS-9: the pinned golden contentHash"
    );
    assert_eq!(
        content_hash(GOLDEN_SCHEMA_ID, GOLDEN_SCHEMA_VERSION, &json!({})),
        GOLDEN_EMPTY_HASH,
        "WCS-9: the pinned degenerate (empty-object) contentHash"
    );
}

/// An object whose **canonical** serialisation is exactly `bytes` long (the cap
/// is measured on the canonical form, so the fixture is built on it).
fn settings_with_canonical_len(bytes: usize) -> Value {
    let value = json!({ "pad": "a".repeat(bytes.saturating_sub(10)) });
    let measured = canonical_bytes(&value).len();
    assert_eq!(
        measured, bytes,
        "the fixture must measure exactly {bytes} canonical bytes, got {measured}"
    );
    value
}

// ---------------------------------------------------------------------------
// Domain fixtures over the wire
// ---------------------------------------------------------------------------

async fn create_wiki(client: &reqwest::Client, base: &str, name: &str) -> String {
    let body = envelope("createWiki", json!({"caller": "user:alice", "name": name}));
    let (status, response) = post_json(client, base, "/wikis", &body).await;
    assert_eq!(status, 200, "createWiki: {response}");
    response
        .pointer("/payload/result/wiki_id")
        .and_then(Value::as_str)
        .expect("the wiki id")
        .to_string()
}

async fn create_document(client: &reqwest::Client, base: &str, wiki: &str) -> String {
    let body = envelope(
        "createDocument",
        json!({
            "caller": "user:alice",
            "wikiId": wiki,
            "body": {"title": "home", "tags": null, "author": null},
        }),
    );
    let (status, response) = post_json(client, base, "/documents", &body).await;
    assert_eq!(status, 200, "createDocument: {response}");
    response
        .pointer("/payload/result/document_id")
        .and_then(Value::as_str)
        .expect("the document id")
        .to_string()
}

/// R-3's warning in action: the document read is a **GET carrying the
/// `getDocument` envelope** (the id lives in the F2 body, not the path).
async fn document_view(client: &reqwest::Client, base: &str, doc: &str) -> Value {
    let body = envelope("getDocument", json!({"documentId": doc}));
    let resp = client
        .get(format!("{base}/documents/{doc}"))
        .json(&body)
        .send()
        .await
        .expect("GET /documents/:id");
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    let response = parsed_body(&text);
    assert_eq!(status, 200, "GET /documents/{doc}: {response}");
    response
        .pointer("/payload/result")
        .cloned()
        .unwrap_or_else(|| panic!("GET /documents/{doc}: the Document body ({response})"))
}

/// The `:N` graph over the wire (the snake_case keys the landed adapter reads).
fn wire_graph(doc: &str, names: &[&str]) -> Value {
    let nodes: Vec<Value> = names
        .iter()
        .map(|name| {
            json!({
                "document_id": doc,
                "node_id": name,
                "kind": "Content",
                "value": format!("content of {name}"),
                "fact_key": null,
                "target": null,
            })
        })
        .collect();
    json!({
        "nodes": nodes,
        "edges": [
            {
                "source": [doc, "ROOT"], "target": [doc, names[0]],
                "kind": "DocHead", "state": null, "cross_wiki": false,
                "relation_type": null
            },
            {
                "source": [doc, names[0]], "target": [doc, "END"],
                "kind": "DocEnd", "state": null, "cross_wiki": false,
                "relation_type": null
            },
        ],
    })
}

async fn set_graph(
    client: &reqwest::Client,
    base: &str,
    doc: &str,
    names: &[&str],
    base_revision: u64,
) -> (u16, Value) {
    let body = envelope(
        "updateDocument",
        json!({
            "caller": "user:alice",
            "documentId": doc,
            "body": {
                "base_revision": base_revision,
                "graph": wire_graph(doc, names),
                "title": null,
                "tags": null,
            },
        }),
    );
    post_json(client, base, &format!("/documents/{doc}/update"), &body).await
}

/// `GET /wikis/:id/incomplete` — the `should`-have view (its `watermark` is
/// `INV-4`'s second observable).
async fn incomplete_view(client: &reqwest::Client, base: &str, wiki: &str) -> Value {
    let path = format!("/wikis/{wiki}/incomplete");
    let (status, view) = get_json(client, base, &path).await;
    assert_eq!(status, 200, "{path}: {view}");
    view
}

// ---------------------------------------------------------------------------
// The three routes' record calls (`W-1`)
// ---------------------------------------------------------------------------

/// The default consumer schema for a cell that does not vary it (the golden
/// vector's pair).
const DEFAULT_SCHEMA_ID: &str = GOLDEN_SCHEMA_ID;
const DEFAULT_SCHEMA_VERSION: u64 = GOLDEN_SCHEMA_VERSION;

/// `W-2` — the declare's `args` (`payload.args`), exactly the seven members.
fn setting_args(
    wiki: &str,
    key: &str,
    schema_id: &str,
    schema_version: Value,
    settings: Value,
) -> Value {
    json!({
        "caller": "user:alice",
        "wikiId": wiki,
        "settingKey": key,
        "schemaId": schema_id,
        "schemaVersion": schema_version,
        "settings": settings,
        "authorship": authorship(),
    })
}

/// `POST /wikis/:path_wiki/settings` with `declareWikiSetting`.
async fn declare_raw(
    client: &reqwest::Client,
    base: &str,
    path_wiki: &str,
    args: Value,
) -> (u16, Value) {
    post_json(
        client,
        base,
        &format!("/wikis/{path_wiki}/settings"),
        &envelope("declareWikiSetting", args),
    )
    .await
}

/// A plain declare under the default schema pair.
async fn declare(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    key: &str,
    settings: Value,
) -> (u16, Value) {
    declare_raw(
        client,
        base,
        wiki,
        setting_args(
            wiki,
            key,
            DEFAULT_SCHEMA_ID,
            json!(DEFAULT_SCHEMA_VERSION),
            settings,
        ),
    )
    .await
}

/// A declare that must apply (`200`, token, `resultVersion: 2`); returns the body.
async fn declare_ok(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    key: &str,
    settings: Value,
    cell: &str,
) -> Value {
    let (status, body) = declare(client, base, wiki, key, settings).await;
    assert_eq!(status, 200, "{cell}: the declare applies ({body})");
    assert_eq!(
        body.pointer("/payload/resultVersion"),
        Some(&json!(2)),
        "{cell}: an applied declare is the F2 envelope with resultVersion 2 ({body})"
    );
    commit_token(&body, cell);
    body
}

/// `GET /wikis/:id/settings{?query}` — plain JSON, no body.
async fn list_settings(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    query: &str,
) -> (u16, Value) {
    let suffix = if query.is_empty() {
        String::new()
    } else {
        format!("?{query}")
    };
    get_json(client, base, &format!("/wikis/{wiki}/settings{suffix}")).await
}

async fn list_ok(client: &reqwest::Client, base: &str, wiki: &str, query: &str) -> Value {
    let (status, page) = list_settings(client, base, wiki, query).await;
    assert_eq!(status, 200, "GET /wikis/{wiki}/settings?{query}: {page}");
    page
}

/// `POST /wikis/:path_wiki/settings/:key/retire` with `retireWikiSetting`.
async fn retire_raw(
    client: &reqwest::Client,
    base: &str,
    path_wiki: &str,
    key: &str,
    args: Value,
) -> (u16, Value) {
    post_json(
        client,
        base,
        &format!("/wikis/{path_wiki}/settings/{key}/retire"),
        &envelope("retireWikiSetting", args),
    )
    .await
}

/// The retire's closed `args` (`W-8`): `caller`, `wikiId`, `authorship` — the key
/// is the path segment and nothing else.
async fn retire(client: &reqwest::Client, base: &str, wiki: &str, key: &str) -> (u16, Value) {
    retire_raw(
        client,
        base,
        wiki,
        key,
        json!({"caller": "user:alice", "wikiId": wiki, "authorship": authorship()}),
    )
    .await
}

/// A write's view (`payload.result`).
fn result_of(body: &Value, cell: &str) -> Value {
    body.pointer("/payload/result")
        .cloned()
        .unwrap_or_else(|| panic!("{cell}: the applied envelope carries `payload.result` ({body})"))
}

/// The token from an applied write (§5.1: a present decimal `commitToken`).
fn commit_token(body: &Value, cell: &str) -> String {
    let token = body
        .pointer("/payload/commitToken")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("{cell}: an applied write carries a commitToken ({body})"));
    assert!(
        !token.is_empty() && token.chars().all(|c| c.is_ascii_digit()),
        "{cell}: the token is a decimal string, got {token:?}"
    );
    token.to_string()
}

/// `W-4`/§14.11 clause 5's no-op shape: `applied:false`, no `resultVersion`, no
/// `commitToken`, and the **same** view.
fn assert_applied_false(body: &Value, cell: &str) {
    assert_eq!(
        body.pointer("/payload/applied"),
        Some(&Value::Bool(false)),
        "{cell}: the no-op branch carries applied:false ({body})"
    );
    assert!(
        body.pointer("/payload/resultVersion").is_none(),
        "{cell}: a no-op carries no resultVersion ({body})"
    );
    assert!(
        body.pointer("/payload/commitToken").is_none(),
        "{cell}: a no-op carries no commitToken ({body})"
    );
}

/// The list's `settings` array (`W-5`).
fn setting_rows(page: &Value) -> Vec<Value> {
    page.get("settings")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("W-5: the list carries a `settings` array ({page})"))
        .clone()
}

/// The rows of one key (a live row plus, with `includeRetired`, its tombstones).
fn rows_for_key(page: &Value, key: &str) -> Vec<Value> {
    setting_rows(page)
        .into_iter()
        .filter(|row| row["settingKey"] == json!(key))
        .collect()
}

/// The tombstones in the page (`retiredAt` present and non-null).
fn retired_rows(page: &Value) -> Vec<Value> {
    setting_rows(page)
        .into_iter()
        .filter(|row| row["retiredAt"].as_str().is_some())
        .collect()
}

/// The live rows in the page (`retiredAt` present and `null`, `WCS-1`).
fn live_rows(page: &Value) -> Vec<Value> {
    setting_rows(page)
        .into_iter()
        .filter(|row| row.get("retiredAt") == Some(&Value::Null))
        .collect()
}

// `M-6` — **no consumer may parse a `message`**. There is deliberately no
// helper here that recovers the stored `schemaId` from a refusal: the way to
// find the holder is the list read (used verbatim in the D-5 cell).
// ---------------------------------------------------------------------------
// The `/changes` feed (`W-6`)
// ---------------------------------------------------------------------------

/// The closed `/changes` `kind` set (`W-6`: 21 stays 21).
fn closed_change_kinds() -> Vec<&'static str> {
    vec![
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
        "delete_fact",
    ]
}

/// One read of `GET /changes`: the cursor frame's cursor and every `change`
/// frame's `kind`. The feed is a **subscription that never ends**, so the read
/// is bounded on the frame stream itself: the retained tail is framed eagerly on
/// connect, so the read stops as soon as the bytes end on a frame boundary.
struct FeedRead {
    cursor: String,
    kinds: Vec<String>,
}

async fn read_change_feed(client: &reqwest::Client, base: &str) -> FeedRead {
    use futures::StreamExt;
    let response = client
        .get(format!("{base}/changes"))
        .send()
        .await
        .expect("GET /changes");
    assert_eq!(response.status().as_u16(), 200, "the feed is admitted");
    let mut stream = response.bytes_stream();
    let mut body = String::new();
    while !body.ends_with("\n\n") {
        let chunk = tokio::time::timeout(Duration::from_secs(10), stream.next())
            .await
            .expect("the feed frames its retained tail within the deadline")
            .expect("the feed yields a chunk")
            .expect("the chunk is bytes");
        body.push_str(&String::from_utf8_lossy(&chunk));
    }
    drop(stream);

    let mut cursor = String::new();
    let mut kinds = Vec::new();
    for frame in body.split("\n\n").filter(|frame| !frame.trim().is_empty()) {
        let data = frame
            .lines()
            .find_map(|line| line.strip_prefix("data: "))
            .unwrap_or_else(|| panic!("every frame carries a data line, got {frame:?}"));
        let value: Value =
            serde_json::from_str(data).unwrap_or_else(|e| panic!("frame JSON {data:?}: {e}"));
        match value["type"].as_str() {
            Some("cursor") => {
                cursor = value["cursor"]
                    .as_str()
                    .expect("the cursor frame carries a cursor")
                    .to_string();
            }
            Some("change") => kinds.push(
                value["kind"]
                    .as_str()
                    .expect("a change frame carries its kind")
                    .to_string(),
            ),
            other => panic!("unexpected frame type {other:?}"),
        }
    }
    assert!(
        !cursor.is_empty(),
        "§3.6: the cursor frame precedes every change frame"
    );
    FeedRead { cursor, kinds }
}

// ===========================================================================
// R-1 / R-5 / R-6 — the refusal, and the boundary of the refusal
// ===========================================================================

/// **R-1 — THE REFUSAL.** The engine does not compile a stored document graph to
/// text: there is no compile route, no render route, no preview route, and no
/// compile **method** on the family's own write route (a well-formed envelope
/// naming one is the closed `422 unknown_method`).
#[tokio::test]
async fn r1_the_engine_has_no_compile_route_or_method() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "R-1 Wiki").await;
    let cell = "r1_the_engine_has_no_compile_route_or_method";

    for path in [
        "compile",
        "render",
        "preview",
        "settings/compile",
        "compile/settings",
    ] {
        let (status, body) = post_json(
            &client,
            &base,
            &format!("/wikis/{wiki}/{path}"),
            &envelope(
                "compileWiki",
                json!({"caller": "user:alice", "wikiId": wiki}),
            ),
        )
        .await;
        assert_eq!(
            status, 404,
            "R-1: no compile/render/preview route exists (`{path}`): {body}"
        );
    }

    // The refusal is not routed around: the settings write route knows exactly
    // one method, so a compile method there is the closed 422.
    let (status, body) = post_json(
        &client,
        &base,
        &format!("/wikis/{wiki}/settings"),
        &envelope(
            "compileWikiSetting",
            json!({"caller": "user:alice", "wikiId": wiki}),
        ),
    )
    .await;
    assert_transport_refusal(status, &body, 422, "unknown_method", cell);
}

/// **R-5 — the record is not a partial compiler.** A declare whose `settings`
/// *looks* like a compile request (a template, a `compile: true` switch, an
/// output path) returns the record and **no** compiled artifact: the view's
/// field set is the record's eleven fields, and the list serves the same bytes
/// back — there is no `text`/`output`/`bytes` field anywhere on the family.
#[tokio::test]
async fn r5_the_record_is_not_a_compile_surface() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "R-5 Wiki").await;
    let cell = "r5_the_record_is_not_a_compile_surface";
    let settings = json!({
        "template": "# {{title}}\n{{body}}",
        "compile": true,
        "outputPath": "out/book.md",
    });

    let body = declare_ok(
        &client,
        &base,
        &wiki,
        "compile-request",
        settings.clone(),
        cell,
    )
    .await;
    let view = result_of(&body, cell);
    assert_setting_view_shape(&view, cell);
    for forbidden in ["text", "output", "bytes", "compiled", "rendered"] {
        assert!(
            view.get(forbidden).is_none(),
            "R-5: the record carries no compiled artifact field `{forbidden}` ({view})"
        );
    }

    let page = list_ok(&client, &base, &wiki, "").await;
    let rows = rows_for_key(&page, "compile-request");
    assert_eq!(
        rows.len(),
        1,
        "R-5: the record is readable, nothing was compiled"
    );
    assert_eq!(
        rows[0]["settings"], settings,
        "R-5: the policy is echoed as data, never acted on"
    );
}

/// **R-6 — the boundary of the refusal.** The refusal refuses nothing else: the
/// structural reads (`getDocument`, the `should`-have view) keep answering after
/// a settings declare, and a consumer may store any policy it likes in the
/// record.
#[tokio::test]
async fn r6_the_structural_reads_are_untouched_by_the_record() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "R-6 Wiki").await;
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["n1"], 0).await;
    assert_eq!(status, 200, "R-6: the graph write: {body}");
    let cell = "r6_the_structural_reads_are_untouched_by_the_record";

    declare_ok(&client, &base, &wiki, "any-policy", json!({"n": 1}), cell).await;

    let view = document_view(&client, &base, &doc).await;
    assert_eq!(
        view["revision"],
        json!(1),
        "R-6: the document read still answers"
    );
    let incomplete = incomplete_view(&client, &base, &wiki).await;
    assert!(
        incomplete.get("watermark").is_some(),
        "R-6: the should-have view still answers ({incomplete})"
    );
}

// ===========================================================================
// WCS-1 — the record and its identity
// ===========================================================================

/// **WCS-1/WCS-2/WCS-7/WCS-8 — the record round-trip.** Declare → the view's
/// exact field set → the list serves the **same** view; `wikiId`/`settingKey`/
/// `schemaId`/`schemaVersion` and the opaque `settings` come back value-faithful;
/// authorship and `caller` are recorded; `createdAt` is an ISO-8601 UTC instant,
/// `retiredAt`/`retiredBy` are **present-and-null** before retirement, and
/// `contentHash` is derived (16 lower-case hex).
#[tokio::test]
async fn wcs1_the_record_round_trips_with_the_exact_field_set() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Round Trip Wiki").await;
    let cell = "wcs1_the_record_round_trips_with_the_exact_field_set";
    let settings = json!({"fences": {"style": "backtick", "length": 3}, "headings": "numbers"});

    let mut args = setting_args(
        &wiki,
        "compile-policy",
        "ai.emerald.codegraph",
        json!(3),
        settings.clone(),
    );
    args["caller"] = json!("caller-of-record");
    args["authorship"] = low_authorship();
    let (status, body) = declare_raw(&client, &base, &wiki, args).await;
    assert_eq!(status, 200, "{cell}: {body}");
    let view = result_of(&body, cell);

    assert_setting_view_shape(&view, cell);
    assert_eq!(view["wikiId"], json!(wiki), "WCS-1: the owning wiki");
    assert_eq!(view["settingKey"], json!("compile-policy"));
    assert_eq!(view["schemaId"], json!("ai.emerald.codegraph"));
    assert_eq!(view["schemaVersion"], json!(3));
    assert_eq!(
        view["settings"], settings,
        "WCS-7: value-faithful, no pruning"
    );
    assert_eq!(
        view["authorship"],
        low_authorship(),
        "WCS-8: the engine records the presented authorship verbatim"
    );
    assert_eq!(
        keys(&view["authorship"]),
        vec!["authority".to_string(), "source".to_string()],
        "WCS-8: `authorship` is the A1 `{{source, authority}}` record"
    );
    assert_eq!(
        view["caller"],
        json!("caller-of-record"),
        "WCS-8: `caller` is recorded (a presence check, never arbitrated)"
    );
    assert_eq!(
        view["retiredAt"],
        Value::Null,
        "WCS-1: `retiredAt` is present-and-null before retirement"
    );
    assert_eq!(
        view["retiredBy"],
        Value::Null,
        "WCS-1: `retiredBy` is present-and-null before retirement"
    );
    assert_eq!(
        view["contentHash"],
        json!(content_hash("ai.emerald.codegraph", 3, &settings)),
        "WCS-9: `contentHash` is derived over (schemaId, schemaVersion, settings)"
    );

    // The list is the read (`W-7`: no by-key GET): it serves the same view.
    let page = list_ok(&client, &base, &wiki, "").await;
    let rows = rows_for_key(&page, "compile-policy");
    assert_eq!(rows.len(), 1, "WCS-1: one live row for the identity");
    assert_eq!(
        rows[0], view,
        "WCS-7 item 3: a read of one unchanged row is the view the write returned"
    );
}

/// **WCS-1 — at most one live row per identity.** A replace over a live key
/// leaves exactly one **live** row (the new one) and one tombstone; the
/// `includeRetired=false` page therefore still serves one row for the key.
#[tokio::test]
async fn wcs1_at_most_one_live_row_per_identity() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Identity Wiki").await;
    let cell = "wcs1_at_most_one_live_row_per_identity";

    declare_ok(&client, &base, &wiki, "one-row", json!({"v": 1}), cell).await;
    declare_ok(&client, &base, &wiki, "one-row", json!({"v": 2}), cell).await;

    let live_page = list_ok(&client, &base, &wiki, "").await;
    assert_eq!(
        rows_for_key(&live_page, "one-row").len(),
        1,
        "WCS-1: at most one live row per (wikiId, settingKey) ({live_page})"
    );
    let all_page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        rows_for_key(&all_page, "one-row").len(),
        2,
        "WCS-5: the replace left the tombstone readable ({all_page})"
    );
    assert_eq!(
        live_rows(&all_page).len(),
        1,
        "WCS-1: exactly one live row after the replace ({all_page})"
    );
    assert_eq!(
        all_page.pointer("/integrity/duplicateKeys"),
        Some(&json!(0)),
        "W-5: a conforming history is not a duplicate ({all_page})"
    );
}

/// **WCS-1 — no global registry, no cross-wiki record.** A wiki that holds no
/// record has **no** setting: its page is empty with zero counts, and a key
/// declared in another wiki is not visible here (the second wiki is a *different*
/// identity space, `INV-5`).
#[tokio::test]
async fn wcs1_a_wiki_with_no_record_has_no_setting() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let holder = create_wiki(&client, &base, "Holder Wiki").await;
    let empty = create_wiki(&client, &base, "Empty Wiki").await;
    let cell = "wcs1_a_wiki_with_no_record_has_no_setting";

    declare_ok(&client, &base, &holder, "target", json!({"x": 1}), cell).await;

    let page = list_ok(&client, &base, &empty, "").await;
    assert_eq!(
        setting_rows(&page).len(),
        0,
        "WCS-1: an empty wiki lists zero settings ({page})"
    );
    assert_eq!(
        page["counts"],
        json!({"live": 0, "retired": 0, "cap": 16, "total": 0}),
        "W-5/WCS-6: the empty page's counts and the pinned cap ({page})"
    );
    assert_eq!(
        page.pointer("/integrity/duplicateKeys"),
        Some(&json!(0)),
        "W-5: integrity is present on an empty wiki ({page})"
    );
}

// ===========================================================================
// WCS-2 — the grammars (the legal forms)
// ===========================================================================

/// **WCS-2 — the grammars accept exactly their legal forms** (`D-1`/`D-2`): a
/// dotted reverse-domain `schemaId` is legal, the **slash is not** (refused in
/// the `WCS-3` cell), a 64-byte `settingKey` and a 64-byte `schemaId` are legal,
/// hyphen/underscore are legal in a key, and `schemaVersion` spans
/// `1..=2^31−1`.
#[tokio::test]
async fn wcs2_the_grammars_accept_their_legal_forms() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Grammar Wiki").await;
    let cell = "wcs2_the_grammars_accept_their_legal_forms";

    let long_key = "k".to_string() + &"a".repeat(63);
    assert_eq!(long_key.len(), 64, "the fixture is a 64-byte key");
    let long_schema = "s".to_string() + &"b".repeat(63);
    assert_eq!(long_schema.len(), 64, "the fixture is a 64-byte schemaId");

    let cases: Vec<(&str, &str, Value)> = vec![
        ("dotted-schema", "ai.emerald.codegraph", json!(1)),
        ("hyphen_and_underscore-2", "emerald-code.graph_v2", json!(1)),
        (&long_key, DEFAULT_SCHEMA_ID, json!(1)),
        ("long-schema-id", &long_schema, json!(1)),
        (
            "version-ceiling",
            DEFAULT_SCHEMA_ID,
            json!(2_147_483_647u64),
        ),
    ];

    for (key, schema_id, version) in cases {
        let (status, body) = declare_raw(
            &client,
            &base,
            &wiki,
            setting_args(&wiki, key, schema_id, version.clone(), json!({})),
        )
        .await;
        assert_eq!(
            status, 200,
            "WCS-2/D-1: `settingKey` {key:?} + `schemaId` {schema_id:?} + version {version} \
             is a legal triple: {body}"
        );
        let view = result_of(&body, cell);
        assert_eq!(view["settingKey"], json!(key));
        assert_eq!(view["schemaId"], json!(schema_id));
        assert_eq!(view["schemaVersion"], version);
    }
}

// ===========================================================================
// WCS-3 — what the engine validates (nine closed checks)
// ===========================================================================

/// **WCS-3 row 1 — the `settingKey` grammar** (`^[a-z][a-z0-9_-]{0,63}$`,
/// byte-identical to §14.11's `ruleKey`): upper-case, a digit first, a 65-byte
/// key, an empty key, a **dot** (a dotted namespace is not a key — it belongs in
/// `schemaId`), a space and a non-ASCII key are each `400 validation_error`
/// naming the field, and nothing is written.
#[tokio::test]
async fn wcs3_1_the_setting_key_grammar_is_closed() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Key Grammar Wiki").await;
    let cell = "wcs3_1_the_setting_key_grammar_is_closed";

    let too_long = "k".repeat(65);
    let refusals = [
        "Target".to_string(),
        "1target".to_string(),
        too_long,
        String::new(),
        "emerald.compile.target".to_string(),
        "bad key".to_string(),
        "ünïkey".to_string(),
    ];
    for key in refusals {
        let (status, body) = declare_raw(
            &client,
            &base,
            &wiki,
            setting_args(&wiki, &key, DEFAULT_SCHEMA_ID, json!(1), json!({})),
        )
        .await;
        assert_engine_refusal(status, &body, 400, "validation_error", cell);
        assert_names_field(engine_message(&body), "settingKey", cell);
        assert_no_token(&body, cell);
    }

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(0),
        "WCS-3: a refused declare writes nothing ({page})"
    );
}

/// **WCS-3 row 2 — the `schemaId` grammar** (`^[a-z][a-z0-9._-]{0,63}$`):
/// `emerald-code-graph/1` (the **slash** — the version is decomposed into
/// `schemaVersion`), `Emerald`, a 65-byte id, an empty id, a space and a
/// leading hyphen are each `400 validation_error` naming the field.
#[tokio::test]
async fn wcs3_2_the_schema_id_grammar_refuses_the_slash() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Schema Grammar Wiki").await;
    let cell = "wcs3_2_the_schema_id_grammar_refuses_the_slash";

    let refusals = [
        "emerald-code-graph/1".to_string(),
        "Emerald".to_string(),
        "s".to_string() + &"b".repeat(64),
        String::new(),
        "has space".to_string(),
        "-leading".to_string(),
    ];
    for schema_id in refusals {
        let (status, body) = declare_raw(
            &client,
            &base,
            &wiki,
            setting_args(&wiki, "a-key", &schema_id, json!(1), json!({})),
        )
        .await;
        assert_engine_refusal(status, &body, 400, "validation_error", cell);
        assert_names_field(engine_message(&body), "schemaId", cell);
        assert_no_token(&body, cell);
    }

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(0),
        "no write on refusal ({page})"
    );
}

/// **WCS-3 row 3 (as ruled by errata E2-2) — a `schemaVersion` that is present
/// but not an integer in `[1, 2^31−1]` is an ENGINE refusal**: `0`, a negative, a
/// float, a string and `2^31` are each `400 validation_error` **at
/// `payload.error`** naming the field (the transport has a well-formed envelope;
/// the record's own check refuses).
#[tokio::test]
async fn wcs3_3_a_present_out_of_range_schema_version_is_an_engine_refusal() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Version Wiki").await;
    let cell = "wcs3_3_a_present_out_of_range_schema_version_is_an_engine_refusal";

    for version in [
        json!(0),
        json!(-1),
        json!(1.5),
        json!("1"),
        json!(2_147_483_648u64),
    ] {
        let (status, body) = declare_raw(
            &client,
            &base,
            &wiki,
            setting_args(
                &wiki,
                "a-key",
                DEFAULT_SCHEMA_ID,
                version.clone(),
                json!({}),
            ),
        )
        .await;
        assert_engine_refusal(status, &body, 400, "validation_error", cell);
        assert_names_field(engine_message(&body), "schemaVersion", cell);
        assert_no_token(&body, cell);
    }

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(0),
        "no write on refusal ({page})"
    );
}

/// **WCS-3 row 3 / E2-2 — an ABSENT `schemaVersion` is a TRANSPORT refusal**:
/// the envelope decode cannot build the args, so the body is the **bare
/// top-level `400 invalid_envelope`** (`decode_error_response`), with no
/// envelope, and nothing is written (no default is substituted).
#[tokio::test]
async fn wcs3_3_an_absent_schema_version_is_a_bare_invalid_envelope() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Absent Version Wiki").await;
    let cell = "wcs3_3_an_absent_schema_version_is_a_bare_invalid_envelope";

    let mut args = setting_args(&wiki, "a-key", DEFAULT_SCHEMA_ID, json!(1), json!({}));
    args.as_object_mut()
        .expect("the args object")
        .remove("schemaVersion");
    let (status, body) = declare_raw(&client, &base, &wiki, args).await;
    assert_transport_refusal(status, &body, 400, "invalid_envelope", cell);

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(0),
        "E2-2: an absent `schemaVersion` is never defaulted and writes nothing ({page})"
    );
}

/// **WCS-3 row 4 — `settings` is present and is a JSON object.** An array, a
/// string, a number, a boolean, `null` and an **absent** member are each
/// `400 validation_error`; `settings` is **never defaulted to `{}`** (the read
/// back proves nothing was written), while an **authored** `{}` is a legal
/// object and is stored as `{}`.
#[tokio::test]
async fn wcs3_4_settings_must_be_a_present_json_object() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Settings Shape Wiki").await;
    let cell = "wcs3_4_settings_must_be_a_present_json_object";

    for settings in [json!([]), json!("x"), json!(7), json!(true), Value::Null] {
        let (status, body) = declare(&client, &base, &wiki, "shape", settings.clone()).await;
        assert_engine_refusal(status, &body, 400, "validation_error", cell);
        assert_names_field(engine_message(&body), "settings", cell);
        assert_no_token(&body, cell);
    }

    let mut args = setting_args(&wiki, "shape", DEFAULT_SCHEMA_ID, json!(1), json!({}));
    args.as_object_mut()
        .expect("the args object")
        .remove("settings");
    let (status, body) = declare_raw(&client, &base, &wiki, args).await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);
    assert_names_field(engine_message(&body), "settings", cell);

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(0),
        "WCS-3 row 4: a refused declare never substitutes `{{}}` and writes nothing ({page})"
    );

    // The authored empty object is legal, and it is served as the empty object.
    declare_ok(&client, &base, &wiki, "shape", json!({}), cell).await;
    let page = list_ok(&client, &base, &wiki, "").await;
    assert_eq!(
        rows_for_key(&page, "shape")[0]["settings"],
        json!({}),
        "WCS-3 row 4 / INV-6: an authored `{{}}` is stored as `{{}}`"
    );
}

/// **WCS-3 row 5 / `WCS-6` / `D-2` — the byte cap is measured on the canonical
/// form**: exactly **8192** canonical bytes is accepted; **8193** is
/// `400 validation_error` whose message names the measured size **and** the cap;
/// the refusal writes nothing.
#[tokio::test]
async fn wcs3_5_the_byte_cap_is_8192_canonical_bytes() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Byte Cap Wiki").await;
    let cell = "wcs3_5_the_byte_cap_is_8192_canonical_bytes";

    let at_cap = settings_with_canonical_len(8192);
    declare_ok(&client, &base, &wiki, "at-the-cap", at_cap.clone(), cell).await;
    let page = list_ok(&client, &base, &wiki, "").await;
    assert_eq!(
        rows_for_key(&page, "at-the-cap")[0]["settings"],
        at_cap,
        "WCS-3 row 5: exactly 8192 canonical bytes is accepted and stored whole"
    );

    let over_cap = settings_with_canonical_len(8193);
    let (status, body) = declare(&client, &base, &wiki, "over-the-cap", over_cap).await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);
    let message = engine_message(&body);
    assert_message_contains(message, "8192", cell);
    assert_message_contains(message, "8193", cell);

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(1),
        "WCS-3 row 5: the over-cap declare wrote nothing ({page})"
    );
}

/// **WCS-3 row 6 / `WCS-6` — the 16-live cap, per wiki**: 16 live settings are
/// accepted; the 17th is `400 validation_error` with the **pinned** message
/// naming the cap and the wiki's active count.
#[tokio::test]
async fn wcs3_6_the_seventeenth_live_setting_is_refused() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Live Cap Wiki").await;
    let cell = "wcs3_6_the_seventeenth_live_setting_is_refused";

    for index in 0..16 {
        let key = format!("cap-setting-{index:02}");
        declare_ok(&client, &base, &wiki, &key, json!({"i": index}), cell).await;
    }
    let page = list_ok(&client, &base, &wiki, "").await;
    assert_eq!(
        page["counts"]["live"],
        json!(16),
        "WCS-6: 16 live rows ({page})"
    );
    assert_eq!(
        page["counts"]["cap"],
        json!(16),
        "WCS-6: the pinned cap ({page})"
    );

    let (status, body) = declare(&client, &base, &wiki, "cap-setting-16", json!({"i": 16})).await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);
    let message = engine_message(&body);
    assert_message_contains(message, "a wiki may hold at most 16 live settings", cell);
    assert_message_contains(message, "has 16", cell);
    assert_message_contains(message, "retire one before declaring another", cell);

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(16),
        "WCS-3 row 6: the 17th declare wrote nothing ({page})"
    );
}

/// **WCS-3 row 7 / `W-2` / `L-1` — a missing `authorship` or `caller` is a
/// *transport* refusal**: `400 invalid_envelope`, and the body is the **bare
/// top-level `{code, message}`** (`decode_error_response`), with **no envelope**
/// — the transport refuses before a payload exists.
#[tokio::test]
async fn wcs3_7_a_missing_envelope_member_is_a_bare_invalid_envelope() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Envelope Wiki").await;
    let cell = "wcs3_7_a_missing_envelope_member_is_a_bare_invalid_envelope";

    // (a) no `authorship`.
    let mut args = setting_args(
        &wiki,
        "no-authorship",
        DEFAULT_SCHEMA_ID,
        json!(1),
        json!({}),
    );
    args.as_object_mut()
        .expect("the args object")
        .remove("authorship");
    let (status, body) = declare_raw(&client, &base, &wiki, args).await;
    assert_transport_refusal(status, &body, 400, "invalid_envelope", cell);

    // (b) no `caller`.
    let mut args = setting_args(&wiki, "no-caller", DEFAULT_SCHEMA_ID, json!(1), json!({}));
    args.as_object_mut()
        .expect("the args object")
        .remove("caller");
    let (status, body) = declare_raw(&client, &base, &wiki, args).await;
    assert_transport_refusal(status, &body, 400, "invalid_envelope", cell);

    // (c) `authorship` present but malformed (a string, not `{source, authority}`).
    let mut args = setting_args(
        &wiki,
        "bad-authorship",
        DEFAULT_SCHEMA_ID,
        json!(1),
        json!({}),
    );
    args["authorship"] = json!("Human/HumanSenior");
    let (status, body) = declare_raw(&client, &base, &wiki, args).await;
    assert_transport_refusal(status, &body, 400, "invalid_envelope", cell);

    // The same rule on the retire route (`W-8`: authorship is required).
    let (status, body) = retire_raw(
        &client,
        &base,
        &wiki,
        "absent",
        json!({"caller": "user:alice", "wikiId": wiki}),
    )
    .await;
    assert_transport_refusal(status, &body, 400, "invalid_envelope", cell);
}

/// **WCS-3 row 8 — an unknown wiki is `404 wiki_not_found`** on all three routes,
/// at each route's own placement (the two writes are engine refusals inside the
/// envelope; the list read is the top-level body).
#[tokio::test]
async fn wcs3_8_an_unknown_wiki_is_404_on_every_route() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let cell = "wcs3_8_an_unknown_wiki_is_404_on_every_route";
    let ghost = "wiki-that-does-not-exist";

    let (status, body) = declare_raw(
        &client,
        &base,
        ghost,
        setting_args(ghost, "a-key", DEFAULT_SCHEMA_ID, json!(1), json!({})),
    )
    .await;
    assert_engine_refusal(status, &body, 404, "wiki_not_found", cell);

    let (status, body) = list_settings(&client, &base, ghost, "").await;
    assert_transport_refusal(status, &body, 404, "wiki_not_found", cell);

    let (status, body) = retire_raw(
        &client,
        &base,
        ghost,
        "a-key",
        json!({"caller": "user:alice", "wikiId": ghost, "authorship": authorship()}),
    )
    .await;
    assert_engine_refusal(status, &body, 404, "wiki_not_found", cell);
}

/// **WCS-3 row 9 / `M-1` — a duplicate member name is `400 validation_error`.**
/// A JSON parse silently keeps the last value, so without this check the record
/// *would* prune and `WCS-7`'s "never prunes" would be false. The refusal names
/// the duplicated member (and, nested, the containing path); the de-duplicated
/// object is accepted and the refused bodies wrote nothing.
#[tokio::test]
async fn wcs3_9_a_duplicate_member_name_is_refused() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Duplicate Member Wiki").await;
    let cell = "wcs3_9_a_duplicate_member_name_is_refused";

    // (a) the top level of `settings`: `{"a":1,"a":2}`.
    let body = format!(
        r#"{{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{{"method":"declareWikiSetting","args":{{"caller":"user:alice","wikiId":"{wiki}","settingKey":"dup-top","schemaId":"{DEFAULT_SCHEMA_ID}","schemaVersion":1,"settings":{{"a":1,"a":2}},"authorship":{{"source":"Human","authority":"HumanSenior"}}}}}}}}"#
    );
    let (status, response) =
        post_raw(&client, &base, &format!("/wikis/{wiki}/settings"), &body).await;
    assert_engine_refusal(status, &response, 400, "validation_error", cell);
    assert_names_field(engine_message(&response), "a", cell);

    // (b) nested: `{"outer_marker":{"a":1,"a":2}}` — the message names the path.
    let body = format!(
        r#"{{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{{"method":"declareWikiSetting","args":{{"caller":"user:alice","wikiId":"{wiki}","settingKey":"dup-nested","schemaId":"{DEFAULT_SCHEMA_ID}","schemaVersion":1,"settings":{{"outer_marker":{{"a":1,"a":2}}}},"authorship":{{"source":"Human","authority":"HumanSenior"}}}}}}}}"#
    );
    let (status, response) =
        post_raw(&client, &base, &format!("/wikis/{wiki}/settings"), &body).await;
    assert_engine_refusal(status, &response, 400, "validation_error", cell);
    assert_names_field(engine_message(&response), "outer_marker", cell);

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(0),
        "WCS-3 row 9: both duplicate declares wrote nothing ({page})"
    );

    // (c) the same object with the duplicate removed is accepted and served
    // whole — the refusal is about the *text*, not about the member name.
    let body = format!(
        r#"{{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{{"method":"declareWikiSetting","args":{{"caller":"user:alice","wikiId":"{wiki}","settingKey":"dup-nested","schemaId":"{DEFAULT_SCHEMA_ID}","schemaVersion":1,"settings":{{"outer_marker":{{"a":1}}}},"authorship":{{"source":"Human","authority":"HumanSenior"}}}}}}}}"#
    );
    let (status, response) =
        post_raw(&client, &base, &format!("/wikis/{wiki}/settings"), &body).await;
    assert_eq!(
        status, 200,
        "WCS-3 row 9: the unambiguous object declares: {response}"
    );
    let page = list_ok(&client, &base, &wiki, "").await;
    assert_eq!(
        rows_for_key(&page, "dup-nested")[0]["settings"],
        json!({"outer_marker": {"a": 1}}),
        "WCS-7: the accepted object is served with the member intact"
    );
}

/// **WCS-3 row 9 / `M-1` — the scan compares member names in their DECODED
/// form, so an escaped spelling of a repeated name is still a duplicate.** This
/// is the `\u0061` hazard: a raw-bytes comparison sees `a` and `\u0061` as two
/// different names, `serde_json` resolves both to `a` (last value wins), and the
/// caller's `1` would be **silently dropped** — the exact pruning this row
/// exists to prevent. The refusal names `a`, and the read back proves nothing
/// was written.
#[tokio::test]
async fn wcs3_9_an_escaped_duplicate_member_name_is_refused() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Escaped Duplicate Wiki").await;
    let cell = "wcs3_9_an_escaped_duplicate_member_name_is_refused";

    // `{"a":1,"\u0061":2}` — one name spelled two ways. The parse resolves both
    // to `a`, so a scan over RAW bytes would arm nothing and store `{"a":2}`.
    let body = format!(
        r#"{{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{{"method":"declareWikiSetting","args":{{"caller":"user:alice","wikiId":"{wiki}","settingKey":"escaped-dup","schemaId":"{DEFAULT_SCHEMA_ID}","schemaVersion":1,"settings":{{"a":1,"\u0061":2}},"authorship":{{"source":"Human","authority":"HumanSenior"}}}}}}}}"#
    );
    let (status, response) =
        post_raw(&client, &base, &format!("/wikis/{wiki}/settings"), &body).await;
    assert_engine_refusal(status, &response, 400, "validation_error", cell);
    assert_names_field(engine_message(&response), "a", cell);
    assert_no_token(&response, cell);

    // ...and it names the DECODED name, not the escape it was spelled with.
    assert!(
        engine_message(&response).contains("\"a\""),
        "{cell}: WCS-3 row 9 — the refusal names the resolved member `\"a\"`, never the escape \
         (message: {:?})",
        engine_message(&response)
    );

    // Read back: nothing was written and nothing was pruned into place.
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(0),
        "WCS-3 row 9: the refused escaped duplicate wrote nothing ({page})"
    );
    assert!(
        rows_for_key(&page, "escaped-dup").is_empty(),
        "WCS-3 row 9: the key has no row, so no `{{\"a\":2}}` was stored ({page})"
    );

    // The same content, authored unambiguously, is accepted and served whole —
    // proving the refusal was about the ambiguity and not about the member name.
    let (status, applied) = declare(&client, &base, &wiki, "escaped-dup", json!({"a": 2})).await;
    assert_eq!(
        status, 200,
        "{cell}: the unambiguous object declares ({applied})"
    );
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        rows_for_key(&page, "escaped-dup")[0]["settings"],
        json!({"a": 2}),
        "WCS-7: exactly the caller's one member is served ({page})"
    );
    assert_eq!(
        page["counts"]["total"],
        json!(1),
        "WCS-3 row 9: the escape attempt left no residue ({page})"
    );

    // (b) a SURROGATE PAIR resolves to one character, so `"\ud83d\ude80"` and a
    // raw `🚀` are the same member name. This is the branch the four-hex-digit
    // decoder exists for: a decoder that stopped at the high surrogate would see
    // two different names and let the parse prune one of them.
    let body = format!(
        r#"{{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{{"method":"declareWikiSetting","args":{{"caller":"user:alice","wikiId":"{wiki}","settingKey":"surrogate-dup","schemaId":"{DEFAULT_SCHEMA_ID}","schemaVersion":1,"settings":{{"\ud83d\ude80":1,"🚀":2}},"authorship":{{"source":"Human","authority":"HumanSenior"}}}}}}}}"#
    );
    let (status, response) =
        post_raw(&client, &base, &format!("/wikis/{wiki}/settings"), &body).await;
    assert_engine_refusal(status, &response, 400, "validation_error", cell);
    assert!(
        engine_message(&response).contains("🚀"),
        "{cell}: the refusal names the RESOLVED character, not either spelling \
         (message: {:?})",
        engine_message(&response)
    );
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert!(
        rows_for_key(&page, "surrogate-dup").is_empty(),
        "WCS-3 row 9: the surrogate-pair duplicate wrote nothing ({page})"
    );
}

/// **WCS-3 row 9 / `M-1` — an ESCAPED spelling of the `settings` member still
/// arms the scan.** The scan only looks for duplicates inside a `settings`
/// object, so a raw-bytes gate sees `\u0073ettings` as a different name, never
/// arms, and accepts **every** duplicate under it. The gate therefore compares
/// the decoded member name too — and the duplicate inside is refused.
#[tokio::test]
async fn wcs3_9_an_escaped_settings_key_still_arms_the_scan() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Escaped Settings Key Wiki").await;
    let cell = "wcs3_9_an_escaped_settings_key_still_arms_the_scan";

    // The `args` member is spelled `\u0073ettings`; serde resolves it to
    // `settings`, so the request is well-formed and its duplicate must be caught.
    let body = format!(
        r#"{{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{{"method":"declareWikiSetting","args":{{"caller":"user:alice","wikiId":"{wiki}","settingKey":"escaped-key","schemaId":"{DEFAULT_SCHEMA_ID}","schemaVersion":1,"\u0073ettings":{{"a":1,"a":2}},"authorship":{{"source":"Human","authority":"HumanSenior"}}}}}}}}"#
    );
    let (status, response) =
        post_raw(&client, &base, &format!("/wikis/{wiki}/settings"), &body).await;
    assert_engine_refusal(status, &response, 400, "validation_error", cell);
    assert_names_field(engine_message(&response), "a", cell);
    assert_no_token(&response, cell);

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(0),
        "WCS-3 row 9: the escaped-`settings` duplicate wrote nothing ({page})"
    );

    // The same envelope with the member spelled plainly is refused identically —
    // the two spellings are one request as far as the engine is concerned.
    let body = format!(
        r#"{{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{{"method":"declareWikiSetting","args":{{"caller":"user:alice","wikiId":"{wiki}","settingKey":"escaped-key","schemaId":"{DEFAULT_SCHEMA_ID}","schemaVersion":1,"settings":{{"a":1,"a":2}},"authorship":{{"source":"Human","authority":"HumanSenior"}}}}}}}}"#
    );
    let (status, response) =
        post_raw(&client, &base, &format!("/wikis/{wiki}/settings"), &body).await;
    assert_engine_refusal(status, &response, 400, "validation_error", cell);
    assert_names_field(engine_message(&response), "a", cell);
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(0),
        "WCS-3 row 9: neither spelling wrote anything ({page})"
    );
}

/// **WCS-3 row 9 — "any level" includes a duplicate inside an ARRAY ELEMENT's
/// object.** `settings` is an object, but a member's value may be an array of
/// objects, and a repeated name there prunes exactly as it would at the top.
#[tokio::test]
async fn wcs3_9_a_duplicate_inside_an_array_element_is_refused() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Array Duplicate Wiki").await;
    let cell = "wcs3_9_a_duplicate_inside_an_array_element_is_refused";

    // `{"items":[{"a":1},{"a":2,"a":3}]}` — the second element repeats `a`.
    let body = format!(
        r#"{{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{{"method":"declareWikiSetting","args":{{"caller":"user:alice","wikiId":"{wiki}","settingKey":"array-dup","schemaId":"{DEFAULT_SCHEMA_ID}","schemaVersion":1,"settings":{{"items":[{{"a":1}},{{"a":2,"a":3}}]}},"authorship":{{"source":"Human","authority":"HumanSenior"}}}}}}}}"#
    );
    let (status, response) =
        post_raw(&client, &base, &format!("/wikis/{wiki}/settings"), &body).await;
    assert_engine_refusal(status, &response, 400, "validation_error", cell);
    assert_names_field(engine_message(&response), "a", cell);
    assert_no_token(&response, cell);

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(0),
        "WCS-3 row 9: the array-element duplicate wrote nothing ({page})"
    );

    // The array without the repeat is accepted and served element-by-element.
    let settings = json!({"items": [{"a": 1}, {"a": 2}, {"b": 3}]});
    declare_ok(&client, &base, &wiki, "array-dup", settings.clone(), cell).await;
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        rows_for_key(&page, "array-dup")[0]["settings"],
        settings,
        "WCS-7: every array element is served intact ({page})"
    );
}

/// **WCS-3 row 9 is about ONE object's repeated name, never about two objects
/// that happen to carry the same member.** `{"left":{"a":1},"right":{"a":2}}` is
/// the legal case — the same name in two different objects is ordinary JSON, and
/// refusing it would be the engine reading a meaning into the payload (`WCS-4`).
#[tokio::test]
async fn wcs3_9_two_sibling_objects_may_each_hold_the_same_member() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Sibling Members Wiki").await;
    let cell = "wcs3_9_two_sibling_objects_may_each_hold_the_same_member";

    // Authored as TEXT, so the two `a` members are provably distinct objects.
    let body = format!(
        r#"{{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{{"method":"declareWikiSetting","args":{{"caller":"user:alice","wikiId":"{wiki}","settingKey":"siblings","schemaId":"{DEFAULT_SCHEMA_ID}","schemaVersion":1,"settings":{{"left":{{"a":1}},"right":{{"a":2}}}},"authorship":{{"source":"Human","authority":"HumanSenior"}}}}}}}}"#
    );
    let (status, response) =
        post_raw(&client, &base, &format!("/wikis/{wiki}/settings"), &body).await;
    assert_eq!(
        status, 200,
        "{cell}: two sibling objects sharing a member name are legal ({response})"
    );
    assert_eq!(
        response.pointer("/payload/resultVersion"),
        Some(&json!(2)),
        "{cell}: the declare applies ({response})"
    );

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        rows_for_key(&page, "siblings")[0]["settings"],
        json!({"left": {"a": 1}, "right": {"a": 2}}),
        "WCS-3 row 9: neither object's `a` was pruned ({page})"
    );
}

// ===========================================================================
// WCS-4 — what the engine does not validate (exhaustive)
// ===========================================================================

/// **WCS-4 items 1–2 — no key inside `settings` is validated, required,
/// forbidden, typed or ordered.** An object with nested objects and arrays, a
/// non-BMP string, an RTL string, an escaped quote, an unknown-by-anyone key, a
/// `null`, a boolean and a mixed array is stored and returned **untouched** —
/// every key, every nesting level, every element.
#[tokio::test]
async fn wcs4_an_arbitrary_settings_object_is_stored_untouched() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Opacity Wiki").await;
    let cell = "wcs4_an_arbitrary_settings_object_is_stored_untouched";

    let settings = json!({
        "nobody_knows_this_key": {"deep": {"deeper": [1, "two", null, false, {"x": 1.5}]}},
        "sigil": "🚀",
        "rtl": "مرحبا بالعالم",
        "quote": "he said \"hi\"",
        "empty_array": [],
        "empty_object": {},
        "negative": -42,
        "zero": 0,
        "big": 9_007_199_254_740_991u64,
    });

    declare_ok(&client, &base, &wiki, "opaque", settings.clone(), cell).await;
    let page = list_ok(&client, &base, &wiki, "").await;
    let served = rows_for_key(&page, "opaque")[0]["settings"].clone();
    assert_eq!(
        served, settings,
        "WCS-4 item 1 / WCS-7: every key, level and element is preserved"
    );
    assert!(
        served["negative"].as_i64() == Some(-42),
        "WCS-7 item 1: no numeric coercion ({served})"
    );
}

/// **WCS-4 item 5 / `INV-6` — no defaults, ever.** A settings object with one
/// authored key is served with **exactly** that key (the engine adds no key, no
/// `{}` substitute and no synthesised value), and a wiki that holds no record for
/// a key has **no** setting for it.
#[tokio::test]
async fn wcs4_the_engine_supplies_no_default_for_an_absent_key() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "No Default Wiki").await;
    let cell = "wcs4_the_engine_supplies_no_default_for_an_absent_key";

    declare_ok(&client, &base, &wiki, "only-one-key", json!({"a": 1}), cell).await;
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    let served = rows_for_key(&page, "only-one-key")[0]["settings"].clone();
    assert_eq!(
        keys(&served),
        vec!["a".to_string()],
        "INV-6: the engine supplies no default for an absent key ({served})"
    );
    assert_eq!(
        served,
        json!({"a": 1}),
        "INV-6: no synthesised member ({served})"
    );

    // A key with no record has no setting: nothing is served for it, on any read.
    assert!(
        rows_for_key(&page, "never-declared").is_empty(),
        "WCS-1/INV-6: an absent record is an absent setting ({page})"
    );
    let empty = create_wiki(&client, &base, "Never Declared Wiki").await;
    let page = list_ok(&client, &base, &empty, "").await;
    assert_eq!(
        setting_rows(&page).len(),
        0,
        "WCS-4: an empty wiki lists zero settings ({page})"
    );
}

// ===========================================================================
// WCS-5 — the lifecycle and the edit path (D-4 C, the waiver branch)
// ===========================================================================

/// **WCS-5 — declaring is idempotent by content for a live row.** The same
/// `(wikiId, settingKey)` + the same `contentHash` ⇒ `200 applied:false`, **no
/// token**, the **same** view (no new `createdAt`, no new hash) and no second
/// row.
#[tokio::test]
async fn wcs5_an_identical_live_redeclare_is_applied_false() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Idempotence Wiki").await;
    let cell = "wcs5_an_identical_live_redeclare_is_applied_false";

    let body = declare_ok(&client, &base, &wiki, "same-content", json!({"a": 1}), cell).await;
    let first = result_of(&body, cell);

    let (status, noop) = declare(&client, &base, &wiki, "same-content", json!({"a": 1})).await;
    assert_eq!(status, 200, "{cell}: the no-op is a 200: {noop}");
    assert_applied_false(&noop, cell);
    assert_eq!(
        result_of(&noop, cell),
        first,
        "WCS-5: the no-op returns the same view — no new createdAt, no new hash"
    );

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(1),
        "WCS-5: a no-op writes no row ({page})"
    );
    assert_eq!(page["counts"]["retired"], json!(0), "no tombstone ({page})");
}

/// **WCS-5 / `W-4` / `D-4(C)` — changed content under a live key is an ATOMIC
/// REPLACE.** One request, `200`, **one** token, the new view; the wiki ends with
/// exactly one live row (the new content) and one new tombstone carrying the old
/// content and its hash; history grows by one.
#[tokio::test]
async fn wcs5_changed_content_under_a_live_key_is_an_atomic_replace() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Replace Wiki").await;
    let cell = "wcs5_changed_content_under_a_live_key_is_an_atomic_replace";

    let first = declare_ok(&client, &base, &wiki, "edited", json!({"v": 1}), cell).await;
    let first_view = result_of(&first, cell);

    let second = declare_ok(&client, &base, &wiki, "edited", json!({"v": 2}), cell).await;
    let second_view = result_of(&second, cell);
    assert_eq!(
        second_view["settings"],
        json!({"v": 2}),
        "D-4(C): the new live content"
    );
    assert_ne!(
        second_view["contentHash"], first_view["contentHash"],
        "§4.7: a changed value is a new hash"
    );

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["live"],
        json!(1),
        "INV-10: exactly one live row ({page})"
    );
    assert_eq!(
        page["counts"]["retired"],
        json!(1),
        "D-4(C): one new tombstone ({page})"
    );
    assert_eq!(
        page["counts"]["total"],
        json!(2),
        "history grows by one ({page})"
    );
    let rows = rows_for_key(&page, "edited");
    let tombstones = retired_rows(&page);
    assert_eq!(tombstones.len(), 1, "the tombstone survives ({rows:?})");
    assert_eq!(
        tombstones[0]["createdAt"], first_view["createdAt"],
        "D-4(C)/INV-8: the replacement is a NEW row — the old one keeps its createdAt"
    );
    assert_eq!(
        tombstones[0]["settings"],
        json!({"v": 1}),
        "INV-8: the tombstone carries the old content unchanged"
    );
    assert_eq!(
        tombstones[0]["contentHash"], first_view["contentHash"],
        "INV-8: the tombstone keeps the old hash"
    );
    assert_eq!(
        live_rows(&page)[0]["settings"],
        json!({"v": 2}),
        "INV-10: the only live row is the replacement"
    );
}

/// **WCS-5 / §4.7 — a re-declare that changes *only* `schemaVersion` is an edit
/// too** (a bump is a replace, never a silent change of what a live row means):
/// the new live row carries the new version, the tombstone keeps version 1, and
/// the two hashes differ.
#[tokio::test]
async fn wcs5_a_version_bump_alone_is_an_edit_with_history() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Version Bump Wiki").await;
    let cell = "wcs5_a_version_bump_alone_is_an_edit_with_history";
    let settings = json!({"v": "same"});

    let first = declare_ok(&client, &base, &wiki, "bumped", settings.clone(), cell).await;
    let first_hash = result_of(&first, cell)["contentHash"].clone();

    let (status, second) = declare_raw(
        &client,
        &base,
        &wiki,
        setting_args(
            &wiki,
            "bumped",
            DEFAULT_SCHEMA_ID,
            json!(2),
            settings.clone(),
        ),
    )
    .await;
    assert_eq!(
        status, 200,
        "{cell}: the bump is a committed edit: {second}"
    );
    commit_token(&second, cell);
    let view = result_of(&second, cell);
    assert_eq!(
        view["schemaVersion"],
        json!(2),
        "the live row carries the new version"
    );
    assert_ne!(
        view["contentHash"], first_hash,
        "§4.7: the hash covers `schemaVersion` — a bump is a new hash"
    );

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(page["counts"]["live"], json!(1));
    assert_eq!(page["counts"]["retired"], json!(1));
    assert_eq!(
        retired_rows(&page)[0]["schemaVersion"],
        json!(1),
        "INV-8: the tombstone keeps the version it was declared under"
    );
}

/// **WCS-5 / `D-5` as ruled by errata E2-1 — `schemaId` is OWNERSHIP, not
/// content: a different `schemaId` under a live key is `409 conflict`.**
///
/// The holder is **unmoved**: no token, no write, one live row still under the
/// first `schemaId`, no tombstone added. Ownership transfer is **retire +
/// declare**, never a declare. The refusal's `message` is never parsed (`M-6`):
/// the holder is found by **reading the list** and inspecting `schemaId`.
#[tokio::test]
async fn wcs5_d5_a_schema_id_collision_is_409_and_the_holder_is_unmoved() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Collision Wiki").await;
    let cell = "wcs5_d5_a_schema_id_collision_is_409_and_the_holder_is_unmoved";

    let first = result_of(
        &declare_ok(
            &client,
            &base,
            &wiki,
            "target",
            json!({"whose": "first"}),
            cell,
        )
        .await,
        cell,
    );

    let (status, body) = declare_raw(
        &client,
        &base,
        &wiki,
        setting_args(
            &wiki,
            "target",
            "other.consumer.schema",
            json!(1),
            json!({"whose": "second"}),
        ),
    )
    .await;
    // E2-1: exactly the 409 branch — a different `schemaId` is an ownership
    // collision, never a replace.
    assert_engine_refusal(status, &body, 409, "conflict", cell);
    assert_no_token(&body, cell);

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["live"],
        json!(1),
        "E2-1: one live holder ({page})"
    );
    assert_eq!(
        page["counts"]["retired"],
        json!(0),
        "E2-1: a refused collision adds no tombstone ({page})"
    );
    let holder = live_rows(&page);
    assert_eq!(holder.len(), 1, "E2-1: exactly one live row ({page})");
    assert_eq!(
        holder[0]["schemaId"],
        json!(DEFAULT_SCHEMA_ID),
        "E2-1: the first holder is unmoved ({page})"
    );
    assert_eq!(
        holder[0]["settings"],
        json!({"whose": "first"}),
        "E2-1: the content is unmoved too ({page})"
    );
    assert_eq!(
        holder[0]["contentHash"], first["contentHash"],
        "E2-1: the holder's hash is unmoved ({page})"
    );

    // Ownership transfer is retire + declare (P6), and the retired row records
    // who held it.
    let (status, body) = retire(&client, &base, &wiki, "target").await;
    assert_eq!(status, 200, "{cell}: the transfer's first step: {body}");
    let (status, body) = declare_raw(
        &client,
        &base,
        &wiki,
        setting_args(
            &wiki,
            "target",
            "other.consumer.schema",
            json!(1),
            json!({"whose": "second"}),
        ),
    )
    .await;
    assert_eq!(
        status, 200,
        "{cell}: the transfer's second step applies: {body}"
    );
    commit_token(&body, cell);
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        live_rows(&page)[0]["schemaId"],
        json!("other.consumer.schema"),
        "P6: after retire + declare the key has its new holder ({page})"
    );
    assert_eq!(
        retired_rows(&page)[0]["schemaId"],
        DEFAULT_SCHEMA_ID,
        "P6: the tombstone records who held the key before ({page})"
    );
}

/// **WCS-5 / E2-1's sibling branch — `schemaVersion` (and `settings`) are
/// CONTENT, not ownership: the same `schemaId` with a new version is a `200`
/// atomic replace.** The cell pair (`…is_409…` / `…is_a_replace`) is what
/// distinguishes the two branches — ownership refuses, content replaces.
#[tokio::test]
async fn wcs5_d5_the_same_schema_id_with_a_new_version_is_a_replace() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Same Owner Bump Wiki").await;
    let cell = "wcs5_d5_the_same_schema_id_with_a_new_version_is_a_replace";

    declare_ok(&client, &base, &wiki, "owned", json!({"v": "same"}), cell).await;

    let (status, body) = declare_raw(
        &client,
        &base,
        &wiki,
        setting_args(
            &wiki,
            "owned",
            DEFAULT_SCHEMA_ID,
            json!(2),
            json!({"v": "same"}),
        ),
    )
    .await;
    assert_eq!(
        status, 200,
        "E2-1: the same `schemaId` with a new version is the replace branch: {body}"
    );
    commit_token(&body, cell);
    assert_eq!(
        result_of(&body, cell)["schemaVersion"],
        json!(2),
        "E2-1: the new live row carries the bumped version ({body})"
    );

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"],
        json!({"live": 1, "retired": 1, "cap": 16, "total": 2}),
        "E2-1/INV-10: one live row plus one tombstone ({page})"
    );
    assert_eq!(
        retired_rows(&page)[0]["schemaId"],
        json!(DEFAULT_SCHEMA_ID),
        "the tombstone keeps the owner (the version is what moved) ({page})"
    );
    assert_eq!(
        retired_rows(&page)[0]["schemaVersion"],
        json!(1),
        "the tombstone keeps the version it was declared under ({page})"
    );
}

/// **WCS-5 — retire is a tombstone**: it keeps `createdAt`/`authorship`, adds
/// `retiredAt`/`retiredBy`, never deletes, and **retiring twice is
/// `applied:false`** (with the tombstone unmoved and no second row).
#[tokio::test]
async fn wcs5_retire_is_a_tombstone_and_retire_twice_is_applied_false() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Retire Wiki").await;
    let cell = "wcs5_retire_is_a_tombstone_and_retire_twice_is_applied_false";

    let declared = result_of(
        &declare_ok(&client, &base, &wiki, "retired-key", json!({"a": 1}), cell).await,
        cell,
    );

    let (status, first) = retire(&client, &base, &wiki, "retired-key").await;
    assert_eq!(status, 200, "{cell}: {first}");
    commit_token(&first, cell);
    let retired = result_of(&first, cell);
    assert_setting_view_shape(&retired, cell);
    assert_iso8601_utc(&retired["retiredAt"], &format!("{cell}: retiredAt"));
    for kept in [
        "createdAt",
        "authorship",
        "caller",
        "settingKey",
        "settings",
        "contentHash",
    ] {
        assert_eq!(
            retired[kept], declared[kept],
            "WCS-5: the tombstone keeps `{kept}`"
        );
    }
    assert_eq!(
        retired["retiredBy"],
        authorship(),
        "WCS-8: `retiredBy` is the retire's presented authorship"
    );

    let (status, second) = retire_raw(
        &client,
        &base,
        &wiki,
        "retired-key",
        json!({"caller": "someone-else", "wikiId": wiki, "authorship": low_authorship()}),
    )
    .await;
    assert_eq!(
        status, 200,
        "WCS-5: retiring twice is a 200 no-op: {second}"
    );
    assert_applied_false(&second, cell);
    assert_eq!(
        result_of(&second, cell)["retiredAt"],
        retired["retiredAt"],
        "WCS-5: no un-retire, no update — the tombstone is unmoved"
    );
    // A no-op retire overwrites NOTHING: the `caller` a consumer reads back is
    // still the DECLARING caller (not the one the second request presented), and
    // `retiredBy` is still the authorship of the retire that actually landed.
    assert_eq!(
        result_of(&second, cell)["caller"],
        declared["caller"],
        "WCS-5/WCS-8: a no-op retire does not rewrite the record's `caller`"
    );
    assert_eq!(
        result_of(&second, cell)["caller"],
        json!("user:alice"),
        "WCS-5: the tombstone's `caller` is the declaring caller, never `someone-else`"
    );
    assert_eq!(
        result_of(&second, cell)["retiredBy"],
        retired["retiredBy"],
        "WCS-8: a no-op retire does not rewrite `retiredBy`"
    );
    assert_eq!(
        result_of(&second, cell)["retiredBy"],
        authorship(),
        "WCS-8: `retiredBy` stays the retire that landed, not the no-op's presentation"
    );
    // ...and the list read agrees with the no-op's echoed view.
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["settings"][0]["caller"],
        json!("user:alice"),
        "WCS-5: the stored tombstone still names the declaring caller ({page})"
    );
    assert_eq!(
        page["settings"][0]["retiredBy"],
        authorship(),
        "WCS-8: the stored tombstone still names the retire that landed ({page})"
    );
    assert_eq!(
        page["counts"]["total"],
        json!(1),
        "WCS-5: no second row ({page})"
    );
    assert_eq!(
        page["counts"]["live"],
        json!(0),
        "the key is retired ({page})"
    );
}

/// **WCS-5 — a retired key is re-declarable (the waiver branch)**: a declare when
/// only retired rows exist creates a **new live row**, the tombstones stay
/// readable, the counts say 1 live / 1 retired / 2 total, and the history is
/// conforming (`integrity.duplicateKeys` stays 0).
#[tokio::test]
async fn wcs5_a_retired_key_is_re_declarable() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Waiver Branch Wiki").await;
    let cell = "wcs5_a_retired_key_is_re_declarable";

    declare_ok(&client, &base, &wiki, "re-born", json!({"gen": 1}), cell).await;
    let (status, first) = retire(&client, &base, &wiki, "re-born").await;
    assert_eq!(status, 200, "{cell}: {first}");
    let tombstone = result_of(&first, cell);

    let applied = declare_ok(&client, &base, &wiki, "re-born", json!({"gen": 2}), cell).await;
    assert_eq!(
        result_of(&applied, cell)["settings"],
        json!({"gen": 2}),
        "WCS-5: the re-declare creates a NEW live row"
    );

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"],
        json!({"live": 1, "retired": 1, "cap": 16, "total": 2}),
        "WCS-5: one live row plus the tombstone ({page})"
    );
    assert_eq!(
        page.pointer("/integrity/duplicateKeys"),
        Some(&json!(0)),
        "W-5: a retire→re-declare history is conforming ({page})"
    );
    let tombstones = retired_rows(&page);
    assert_eq!(tombstones.len(), 1, "the tombstone stays readable ({page})");
    assert_eq!(
        tombstones[0]["createdAt"], tombstone["createdAt"],
        "INV-8: the retired row is never mutated or revived"
    );
    assert_eq!(tombstones[0]["settings"], json!({"gen": 1}));
}

// ===========================================================================
// WCS-6 — the caps
// ===========================================================================

/// **WCS-6 — the caps are the pinned numbers**: `counts.cap` is **16**, the
/// canonical byte cap is **8192** (its boundary is `WCS-3` row 5's cell), and a
/// **retire frees a live slot** — the cap counts live rows, not rows.
#[tokio::test]
async fn wcs6_retirement_frees_a_live_slot() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Caps Wiki").await;
    let cell = "wcs6_retirement_frees_a_live_slot";

    let page = list_ok(&client, &base, &wiki, "").await;
    assert_eq!(
        page["counts"]["cap"],
        json!(16),
        "WCS-6/D-2: 16 live keys ({page})"
    );

    for index in 0..16 {
        let key = format!("slot-{index:02}");
        declare_ok(&client, &base, &wiki, &key, json!({"i": index}), cell).await;
    }
    let (status, body) = declare(&client, &base, &wiki, "slot-x", json!({"i": "x"})).await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);

    // Retiring one frees the slot: the same declare now applies.
    let (status, body) = retire(&client, &base, &wiki, "slot-00").await;
    assert_eq!(status, 200, "{cell}: {body}");
    let after = declare_ok(&client, &base, &wiki, "slot-x", json!({"i": "x"}), cell).await;
    commit_token(&after, cell);

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"],
        json!({"live": 16, "retired": 1, "cap": 16, "total": 17}),
        "WCS-6: the cap counts LIVE rows — a tombstone is not a slot ({page})"
    );
}

// ===========================================================================
// WCS-7 — the opacity guarantee (the round trip)
// ===========================================================================

/// **WCS-7 items 1–2 — value-faithful, key order aside.** Every string byte
/// survives (a non-BMP character, RTL text, an escaped quote, a solidus), an
/// integer stays integral and a fractional number stays fractional, and the
/// engine returns neither `\uXXXX` escapes for non-ASCII nor a `\/` solidus —
/// the served bytes are the canonical form of the value.
#[tokio::test]
async fn wcs7_the_served_bytes_are_the_canonical_form_value_faithful() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Fidelity Wiki").await;
    let cell = "wcs7_the_served_bytes_are_the_canonical_form_value_faithful";

    let settings = json!({
        "sigil": "🚀",
        "rtl": "שלום",
        "quote": "a \"b\" c",
        "path": "docs/a/b.md",
        "integer": 1,
        "fraction": 1.0,
        "nested": [{"k": "v"}, [1, 2, 3]],
    });
    declare_ok(&client, &base, &wiki, "fidelity", settings.clone(), cell).await;

    let (status, text) = get_raw(&client, &base, &format!("/wikis/{wiki}/settings")).await;
    assert_eq!(status, 200, "{cell}: {text}");

    // The value is equal, including the number KINDS.
    let page = parsed_body(&text);
    let served = rows_for_key(&page, "fidelity")[0]["settings"].clone();
    assert_eq!(
        served, settings,
        "WCS-7 item 1: value-faithful (1 vs 1.0 included)"
    );
    assert!(
        served["fraction"].is_f64(),
        "WCS-7 item 1: a fractional number stays fractional ({served})"
    );
    assert!(
        served["integer"].is_u64() || served["integer"].is_i64(),
        "WCS-7 item 1: an integer stays integral ({served})"
    );

    // ...and the BYTES are the canonical form: sorted members, no whitespace, no
    // solidus escape, no `\u` escaping of non-ASCII.
    let canonical = String::from_utf8(canonical_bytes(&served)).expect("UTF-8");
    assert!(
        text.contains(&canonical),
        "WCS-9: the body serves the canonical serialisation of `settings` \
         (want `{canonical}` inside `{text}`)"
    );
    assert!(
        !text.contains("\\/"),
        "WCS-9 item 2: the solidus is NOT escaped ({text})"
    );
    assert!(
        !text.to_ascii_lowercase().contains("\\ud83d"),
        "WCS-9 item 2: a non-BMP character is raw UTF-8, never a surrogate pair ({text})"
    );
    assert!(
        text.contains("docs/a/b.md"),
        "WCS-9: the solidus appears unescaped and unmangled ({text})"
    );
}

/// **WCS-7 item 2 — the order of the authored members is not preserved and must
/// not be depended on**: two objects that differ only in member order are the
/// same content (the hash is the same), so the second declare is `applied:false`
/// and the stored row is the first.
#[tokio::test]
async fn wcs7_a_member_order_only_redeclare_is_applied_false() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Key Order Wiki").await;
    let cell = "wcs7_a_member_order_only_redeclare_is_applied_false";

    let first = declare_ok(
        &client,
        &base,
        &wiki,
        "ordered",
        json!({"alpha": 1, "beta": 2, "gamma": 3}),
        cell,
    )
    .await;
    let first_view = result_of(&first, cell);

    // A raw body with the members in REVERSE order and insignificant whitespace.
    let body = r#"{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":"declareWikiSetting","args":{"caller":"user:alice","wikiId":"__WIKI__","settingKey":"ordered","schemaId":"emerald-code-graph","schemaVersion":1,"settings":{ "gamma" : 3 , "beta" : 2 , "alpha" : 1 },"authorship":{"source":"Human","authority":"HumanSenior"}}}}"#
        .replace("__WIKI__", &wiki);
    let (status, response) =
        post_raw(&client, &base, &format!("/wikis/{wiki}/settings"), &body).await;
    assert_eq!(status, 200, "{cell}: {response}");
    assert_applied_false(&response, cell);
    assert_eq!(
        result_of(&response, cell),
        first_view,
        "WCS-7 item 2 / WCS-9: the canonical form is what is hashed and served"
    );
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(page["counts"]["total"], json!(1), "no second row ({page})");
}

/// **WCS-7 item 3 — read-stable**: any two reads of one unchanged row return
/// **byte-identical** bodies (a consumer may hash what it read and compare it
/// with a later read; that is its change-detection mechanism, `P7`).
#[tokio::test]
async fn wcs7_two_reads_of_one_row_are_byte_identical() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Read Stable Wiki").await;
    let cell = "wcs7_two_reads_of_one_row_are_byte_identical";

    declare_ok(
        &client,
        &base,
        &wiki,
        "stable",
        json!({"z": 1, "a": {"nested": ["x"]}}),
        cell,
    )
    .await;
    let path = format!("/wikis/{wiki}/settings");
    let (first_status, first) = get_raw(&client, &base, &path).await;
    let (second_status, second) = get_raw(&client, &base, &path).await;
    assert_eq!(first_status, 200, "{cell}: {first}");
    assert_eq!(second_status, 200, "{cell}: {second}");
    assert_eq!(
        first, second,
        "WCS-7 item 3: two reads of one unchanged row are byte-identical"
    );
}

// ===========================================================================
// WCS-8 — the audit fields
// ===========================================================================

/// **WCS-8 — the audit fields are recorded, never arbitrated, and never
/// authored.** `authorship` and `caller` are stored verbatim (no rank is
/// consulted); `createdAt` is never rewritten (retire keeps it); `retiredBy` is
/// the retire's authorship; `contentHash` is **derived** — two keys with equal
/// content under one schema carry the **same** hash, which no caller could have
/// authored.
#[tokio::test]
async fn wcs8_the_audit_fields_are_recorded_and_the_hash_is_derived() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Audit Wiki").await;
    let cell = "wcs8_the_audit_fields_are_recorded_and_the_hash_is_derived";

    let mut args = setting_args(
        &wiki,
        "audited-a",
        DEFAULT_SCHEMA_ID,
        json!(1),
        json!({"same": "content"}),
    );
    args["caller"] = json!("bob-the-low-rank");
    args["authorship"] = low_authorship();
    let (status, body) = declare_raw(&client, &base, &wiki, args).await;
    assert_eq!(status, 200, "{cell}: no rank is consulted: {body}");
    let view = result_of(&body, cell);
    assert_eq!(
        view["caller"],
        json!("bob-the-low-rank"),
        "WCS-8: `caller` recorded"
    );
    assert_eq!(
        view["authorship"],
        low_authorship(),
        "WCS-8: the engine records, it never arbitrates"
    );

    // The same content under a DIFFERENT key: the hash is content-only (§4.7).
    let sibling = result_of(
        &declare_ok(
            &client,
            &base,
            &wiki,
            "audited-b",
            json!({"same": "content"}),
            cell,
        )
        .await,
        cell,
    );
    assert_eq!(
        sibling["contentHash"], view["contentHash"],
        "WCS-9/§4.7: the hash is over (schemaId, schemaVersion, settings) — not the key"
    );
    assert_ne!(
        sibling["createdAt"],
        Value::Null,
        "WCS-8: `createdAt` is on the row"
    );

    // Retiring keeps `createdAt` and records `retiredBy` from the retire's own
    // authorship (a second rank — the engine still arbitrates nothing).
    let (status, retired) = retire_raw(
        &client,
        &base,
        &wiki,
        "audited-a",
        json!({"caller": "someone-else", "wikiId": wiki, "authorship": authorship()}),
    )
    .await;
    assert_eq!(status, 200, "{cell}: {retired}");
    let tombstone = result_of(&retired, cell);
    assert_eq!(
        tombstone["createdAt"], view["createdAt"],
        "WCS-8: `createdAt` is never rewritten"
    );
    assert_eq!(
        tombstone["authorship"], view["authorship"],
        "WCS-5: the tombstone keeps the declaring authorship"
    );
    assert_eq!(
        tombstone["retiredBy"],
        authorship(),
        "WCS-8: `retiredBy` is the retire's presented authorship"
    );
}

// ===========================================================================
// WCS-9 — the canonical serialisation and the hash
// ===========================================================================

/// **WCS-9 item 4 — the golden vector.** The authored object's canonical form is
/// the pinned 84-byte text, the pinned `schemaId`/`schemaVersion` produce the
/// pinned `contentHash`, the served value is value-faithful, and a re-read is the
/// same hash (canonicalisation is a fixed point).
#[tokio::test]
async fn wcs9_the_golden_vector_hashes_to_the_pinned_value() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Golden Vector Wiki").await;
    let cell = "wcs9_the_golden_vector_hashes_to_the_pinned_value";

    let body = declare_ok(&client, &base, &wiki, "golden", golden_settings(), cell).await;
    let view = result_of(&body, cell);
    assert_eq!(
        view["contentHash"],
        json!(GOLDEN_HASH),
        "WCS-9: the pinned golden contentHash (b0fcf23a292b85d9) ({view})"
    );
    assert_eq!(
        view["settings"],
        golden_settings(),
        "WCS-7: the golden object is served value-faithfully"
    );
    assert_eq!(
        canonical_bytes(&view["settings"]).len(),
        84,
        "WCS-9: the golden object's canonical form is 84 UTF-8 bytes"
    );
    assert_eq!(
        String::from_utf8(canonical_bytes(&view["settings"])).expect("UTF-8"),
        GOLDEN_CANONICAL,
        "WCS-9: the canonical text, keys sorted, `a/b` unslashed, the emoji raw"
    );

    let page = list_ok(&client, &base, &wiki, "").await;
    assert_eq!(
        rows_for_key(&page, "golden")[0]["contentHash"],
        json!(GOLDEN_HASH),
        "WCS-9: the hash is read-stable"
    );
}

/// **WCS-9 item 4 — the degenerate vector**: the **empty object** canonicalises
/// to the 2-byte `{}` and hashes to the pinned `d4fd71564a2ea637` under the same
/// schema pair.
#[tokio::test]
async fn wcs9_the_empty_object_vector_hashes_to_the_pinned_value() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Empty Vector Wiki").await;
    let cell = "wcs9_the_empty_object_vector_hashes_to_the_pinned_value";

    let body = declare_ok(&client, &base, &wiki, "empty", json!({}), cell).await;
    let view = result_of(&body, cell);
    assert_eq!(
        view["contentHash"],
        json!(GOLDEN_EMPTY_HASH),
        "WCS-9: the pinned empty-object contentHash (d4fd71564a2ea637) ({view})"
    );
    assert_eq!(
        canonical_bytes(&view["settings"]),
        b"{}".to_vec(),
        "WCS-9: the empty object's canonical form is 2 bytes"
    );
}

/// **WCS-9 item 4 — declaring the served value again is `applied:false`**: the
/// canonical form is a **fixed point**, so the hash a consumer computes from
/// what it read is the hash the engine stored.
#[tokio::test]
async fn wcs9_declaring_the_served_value_again_is_applied_false() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Fixed Point Wiki").await;
    let cell = "wcs9_declaring_the_served_value_again_is_applied_false";

    let body = declare_ok(&client, &base, &wiki, "fixed", golden_settings(), cell).await;
    let served = result_of(&body, cell)["settings"].clone();
    assert_eq!(
        content_hash(DEFAULT_SCHEMA_ID, DEFAULT_SCHEMA_VERSION, &served),
        GOLDEN_HASH,
        "WCS-9: what a consumer computes from the SERVED value is the pinned hash"
    );

    let (status, noop) = declare(&client, &base, &wiki, "fixed", served).await;
    assert_eq!(status, 200, "{cell}: {noop}");
    assert_applied_false(&noop, cell);
}

// ===========================================================================
// W-1 — the routes and the paging idiom
// ===========================================================================

/// **W-1 — three routes over two paths**, following §14.11's record family:
/// `POST`+`GET` on `/wikis/:id/settings` (the pinned two-verb path) and one
/// `POST` on `/wikis/:id/settings/:setting_key/retire`. All three are
/// **non-exempt**: without the boot's Bearer token each answers `401`.
#[tokio::test]
async fn w1_the_three_routes_are_registered_and_require_the_token() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Routes Wiki").await;
    let cell = "w1_the_three_routes_are_registered_and_require_the_token";

    // The same path carries both verbs.
    declare_ok(&client, &base, &wiki, "route", json!({"a": 1}), cell).await;
    let (status, page) = list_settings(&client, &base, &wiki, "").await;
    assert_eq!(status, 200, "W-1: GET on the same path ({page})");
    let (status, body) = retire(&client, &base, &wiki, "route").await;
    assert_eq!(status, 200, "W-1: the retire path ({body})");

    // No token ⇒ 401 on all three (only `GET /engine/status` is exempt).
    let bare = reqwest::Client::new();
    let declare_body = envelope(
        "declareWikiSetting",
        setting_args(&wiki, "no-token", DEFAULT_SCHEMA_ID, json!(1), json!({})),
    );
    let retire_body = envelope(
        "retireWikiSetting",
        json!({"caller": "user:alice", "wikiId": wiki, "authorship": authorship()}),
    );
    let probes = [
        ("GET", format!("{base}/wikis/{wiki}/settings"), None),
        (
            "POST",
            format!("{base}/wikis/{wiki}/settings"),
            Some(declare_body),
        ),
        (
            "POST",
            format!("{base}/wikis/{wiki}/settings/no-token/retire"),
            Some(retire_body),
        ),
    ];
    for (method, url, body) in probes {
        let request = if method == "GET" {
            bare.get(&url)
        } else {
            bare.post(&url).json(&body.expect("a write body"))
        };
        let response = request.send().await.expect("the unauthenticated probe");
        assert_eq!(
            response.status().as_u16(),
            401,
            "W-3: `{method} {url}` is non-exempt — no Bearer token is 401"
        );
    }
}

// ===========================================================================
// W-2 — the declare
// ===========================================================================

/// **W-2 — the declare's F2 envelope.** `payload.method = "declareWikiSetting"`,
/// a present decimal `commitToken`, `resultVersion: 2`, and `result` = the
/// `WikiSetting` view.
#[tokio::test]
async fn w2_the_declare_answers_the_f2_envelope() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Declare Wiki").await;
    let cell = "w2_the_declare_answers_the_f2_envelope";

    let (status, body) = declare(&client, &base, &wiki, "envelope", json!({"a": 1})).await;
    assert_eq!(status, 200, "{cell}: {body}");
    assert_eq!(
        body.pointer("/payload/method"),
        Some(&json!("declareWikiSetting")),
        "W-2: the method is echoed in the envelope ({body})"
    );
    assert_eq!(
        body.pointer("/payload/resultVersion"),
        Some(&json!(2)),
        "W-2: `resultVersion: 2` ({body})"
    );
    commit_token(&body, cell);
    let view = result_of(&body, cell);
    assert_setting_view_shape(&view, cell);
    assert_eq!(view["settingKey"], json!("envelope"));
    assert_eq!(
        body.get("schemaVersion"),
        Some(&json!(1)),
        "the envelope's own `schemaVersion` is 1 ({body})"
    );
}

/// **W-2 — `args.wikiId` is authoritative and the path `:id` is decorative**: a
/// path/args mismatch is **not** a refusal, and the record goes to the wiki the
/// args name.
#[tokio::test]
async fn w2_a_path_args_wiki_mismatch_is_not_a_refusal() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let path_wiki = create_wiki(&client, &base, "Path Wiki").await;
    let args_wiki = create_wiki(&client, &base, "Args Wiki").await;
    let cell = "w2_a_path_args_wiki_mismatch_is_not_a_refusal";

    let (status, body) = declare_raw(
        &client,
        &base,
        &path_wiki,
        setting_args(
            &args_wiki,
            "mismatched",
            DEFAULT_SCHEMA_ID,
            json!(1),
            json!({"a": 1}),
        ),
    )
    .await;
    assert_eq!(
        status, 200,
        "W-2: a path/args mismatch is not a refusal ({body})"
    );
    commit_token(&body, cell);
    assert_eq!(
        result_of(&body, cell)["wikiId"],
        json!(args_wiki),
        "W-2: the record carries the ARGS wiki ({body})"
    );

    let args_page = list_ok(&client, &base, &args_wiki, "").await;
    assert_eq!(
        rows_for_key(&args_page, "mismatched").len(),
        1,
        "W-2: the row landed in the wiki the args name ({args_page})"
    );
    let path_page = list_ok(&client, &base, &path_wiki, "").await;
    assert!(
        rows_for_key(&path_page, "mismatched").is_empty(),
        "W-2: the path `:id` is decorative ({path_page})"
    );
}

/// **W-2 / errata E2-5 — the declare's `args` are a CLOSED set.** Any member
/// beyond `caller`, `wikiId`, `settingKey`, `schemaId`, `schemaVersion`,
/// `settings` and `authorship` is `400 validation_error` **naming the offending
/// member**: `contentHash` (derived, never authored — `WCS-8`) and an arbitrary
/// unknown member both prove the boundary has an edge, mirroring the retire
/// route's closed args (`W-8`/`N-4`).
#[tokio::test]
async fn w2_the_declare_args_are_a_closed_set() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Closed Declare Args Wiki").await;
    let cell = "w2_the_declare_args_are_a_closed_set";

    // (a) `contentHash` is derived (`WCS-8`), never authored.
    let mut with_hash = setting_args(
        &wiki,
        "closed",
        DEFAULT_SCHEMA_ID,
        json!(1),
        json!({"a": 1}),
    );
    with_hash["contentHash"] = json!("b0fcf23a292b85d9");
    let (status, body) = declare_raw(&client, &base, &wiki, with_hash).await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);
    assert_names_field(engine_message(&body), "contentHash", cell);

    // (b) an arbitrary member no clause gives a meaning to.
    let mut with_unknown = setting_args(
        &wiki,
        "closed",
        DEFAULT_SCHEMA_ID,
        json!(1),
        json!({"a": 1}),
    );
    with_unknown["compiledText"] = json!("# heading");
    let (status, body) = declare_raw(&client, &base, &wiki, with_unknown).await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);
    assert_names_field(engine_message(&body), "compiledText", cell);

    // Both refusals left the store untouched.
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(0),
        "no write landed ({page})"
    );
}

// ===========================================================================
// W-3 — the refusals and their placement
// ===========================================================================

/// **W-3 — an engine refusal on a write route is `payload.error`; a list-read
/// refusal is top-level.** The two placements are asserted exclusively (no
/// helper scans all three), so a refusal that moved goes red.
#[tokio::test]
async fn w3_both_refusal_placements_are_exactly_as_pinned() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Placement Wiki").await;
    let cell = "w3_both_refusal_placements_are_exactly_as_pinned";

    // An engine refusal on the write route: `payload.error`.
    let (status, body) = declare_raw(
        &client,
        &base,
        &wiki,
        setting_args(&wiki, "Bad", DEFAULT_SCHEMA_ID, json!(1), json!({})),
    )
    .await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);

    // The same class of refusal on the plain-JSON list read: top level.
    let (status, body) = list_settings(&client, &base, &wiki, "includeRetired=maybe").await;
    assert_transport_refusal(status, &body, 400, "validation_error", cell);
    assert_names_field(transport_message(&body), "includeRetired", cell);
}

/// **W-3 — an unknown method is the closed `422 unknown_method`**, on both write
/// routes, as a **bare** top-level body.
#[tokio::test]
async fn w3_an_unknown_method_is_the_closed_422() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Unknown Method Wiki").await;
    let cell = "w3_an_unknown_method_is_the_closed_422";

    let (status, body) = post_json(
        &client,
        &base,
        &format!("/wikis/{wiki}/settings"),
        &envelope(
            "declareSettings",
            setting_args(&wiki, "a-key", DEFAULT_SCHEMA_ID, json!(1), json!({})),
        ),
    )
    .await;
    assert_transport_refusal(status, &body, 422, "unknown_method", cell);

    let (status, body) = post_json(
        &client,
        &base,
        &format!("/wikis/{wiki}/settings/a-key/retire"),
        &envelope(
            "deleteWikiSetting",
            json!({"caller": "user:alice", "wikiId": wiki, "authorship": authorship()}),
        ),
    )
    .await;
    assert_transport_refusal(status, &body, 422, "unknown_method", cell);
}

/// **W-3 / `L-1` / `L-3` — the transport codes are bare top-level bodies**:
/// `invalid_json` (a body that does not parse), `unsupported_schema_version` (an
/// envelope schemaVersion the transport does not know) and `unknown_id_format`
/// (an idFormat it does not know).
#[tokio::test]
async fn w3_the_transport_codes_are_bare_top_level() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Transport Wiki").await;
    let cell = "w3_the_transport_codes_are_bare_top_level";
    let path = format!("/wikis/{wiki}/settings");

    // (a) `invalid_json`.
    let (status, body) = post_raw(&client, &base, &path, "{\"schemaVersion\":1,").await;
    assert_transport_refusal(status, &body, 400, "invalid_json", cell);

    // (b) `unsupported_schema_version`.
    let mut supported = envelope(
        "declareWikiSetting",
        setting_args(&wiki, "a-key", DEFAULT_SCHEMA_ID, json!(1), json!({})),
    );
    supported["schemaVersion"] = json!(2);
    let (status, body) = post_json(&client, &base, &path, &supported).await;
    assert_transport_refusal(status, &body, 400, "unsupported_schema_version", cell);

    // (c) `unknown_id_format`.
    let mut unknown_id = envelope(
        "declareWikiSetting",
        setting_args(&wiki, "a-key", DEFAULT_SCHEMA_ID, json!(1), json!({})),
    );
    unknown_id["idFormat"] = json!("uuid-v9");
    let (status, body) = post_json(&client, &base, &path, &unknown_id).await;
    assert_transport_refusal(status, &body, 400, "unknown_id_format", cell);

    // None of the three wrote anything.
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(0),
        "no write landed ({page})"
    );
}

// ===========================================================================
// W-4 — the lifecycle on the wire
// ===========================================================================

/// **W-4 — every edit adds exactly one tombstone**, so `counts.retired` grows
/// per edit: declare (0 retired) → replace (1) → retire (2) → re-declare (2, and
/// one live row again).
#[tokio::test]
async fn w4_every_edit_adds_exactly_one_tombstone() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Edit Count Wiki").await;
    let cell = "w4_every_edit_adds_exactly_one_tombstone";

    declare_ok(&client, &base, &wiki, "edited", json!({"gen": 1}), cell).await;
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["retired"],
        json!(0),
        "the declare adds no tombstone"
    );

    declare_ok(&client, &base, &wiki, "edited", json!({"gen": 2}), cell).await;
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["retired"],
        json!(1),
        "the replace adds one ({page})"
    );

    let (status, body) = retire(&client, &base, &wiki, "edited").await;
    assert_eq!(status, 200, "{cell}: {body}");
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["retired"],
        json!(2),
        "the retire adds one ({page})"
    );

    declare_ok(&client, &base, &wiki, "edited", json!({"gen": 3}), cell).await;
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"],
        json!({"live": 1, "retired": 2, "cap": 16, "total": 3}),
        "W-4: the re-declare adds no tombstone ({page})"
    );
}

/// **W-4 — a retire of a key with no row at all is `404 not_found`** (not a
/// silent no-op, not a 200): the request named nothing that exists.
#[tokio::test]
async fn w4_a_retire_of_a_key_with_no_row_is_404_not_found() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "No Such Key Wiki").await;
    let cell = "w4_a_retire_of_a_key_with_no_row_is_404_not_found";

    let (status, body) = retire(&client, &base, &wiki, "never-declared").await;
    assert_engine_refusal(status, &body, 404, "not_found", cell);
    assert_no_token(&body, cell);

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["total"],
        json!(0),
        "nothing was written ({page})"
    );
}

// ===========================================================================
// W-5 — the list, the counts and integrity
// ===========================================================================

/// **W-5 — the list is `settingKey` ascending across keys**, with
/// `counts {live, retired, cap, total}` and `integrity.duplicateKeys`. The
/// view's field set is the record's on the list route too.
#[tokio::test]
async fn w5_the_list_is_setting_key_ascending_with_counts_and_integrity() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Ordering Wiki").await;
    let cell = "w5_the_list_is_setting_key_ascending_with_counts_and_integrity";

    for key in ["charlie-settings", "alpha-settings", "bravo-settings"] {
        declare_ok(&client, &base, &wiki, key, json!({"k": key}), cell).await;
    }
    let page = list_ok(&client, &base, &wiki, "").await;
    let observed: Vec<String> = setting_rows(&page)
        .iter()
        .filter_map(|row| row["settingKey"].as_str().map(str::to_string))
        .collect();
    assert_eq!(
        observed,
        vec![
            "alpha-settings".to_string(),
            "bravo-settings".to_string(),
            "charlie-settings".to_string()
        ],
        "W-5: `settings` is ordered settingKey ascending ({page})"
    );
    assert_eq!(
        page["counts"],
        json!({"live": 3, "retired": 0, "cap": 16, "total": 3}),
        "W-5: the counts ({page})"
    );
    assert_eq!(
        page.pointer("/integrity/duplicateKeys"),
        Some(&json!(0)),
        "W-5: a conforming wiki is 0 ({page})"
    );
    assert_setting_view_shape(&setting_rows(&page)[0], cell);
}

/// **W-5 — `limit`/`offset` window the array and the page echoes both**; an
/// `offset` past the end is a **200 with an empty array** and both the `counts`
/// and `integrity` objects present — never 404/416/400.
#[tokio::test]
async fn w5_paging_windows_and_a_past_the_end_page_is_empty_with_counts() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Paging Wiki").await;
    let cell = "w5_paging_windows_and_a_past_the_end_page_is_empty_with_counts";

    for key in ["page-a", "page-b", "page-c"] {
        declare_ok(&client, &base, &wiki, key, json!({}), cell).await;
    }

    let page = list_ok(&client, &base, &wiki, "limit=2").await;
    assert_eq!(
        page["limit"],
        json!(2),
        "W-5/W-1: the page echoes `limit` ({page})"
    );
    assert_eq!(setting_rows(&page).len(), 2, "W-5: the window is two rows");

    let page = list_ok(&client, &base, &wiki, "limit=2&offset=1").await;
    let keys_in_window: Vec<String> = setting_rows(&page)
        .iter()
        .filter_map(|row| row["settingKey"].as_str().map(str::to_string))
        .collect();
    assert_eq!(
        keys_in_window,
        vec!["page-b".to_string(), "page-c".to_string()],
        "W-5: `offset` skips within the ordered array ({page})"
    );

    let page = list_ok(&client, &base, &wiki, "offset=9999").await;
    assert_eq!(
        setting_rows(&page).len(),
        0,
        "W-5: a past-the-end page is an empty 200 array ({page})"
    );
    assert_eq!(
        page["offset"],
        json!(9999),
        "the page echoes `offset` ({page})"
    );
    assert_eq!(
        page["counts"],
        json!({"live": 3, "retired": 0, "cap": 16, "total": 3}),
        "W-5: the counts describe the wiki, not the page ({page})"
    );
    assert!(
        page.pointer("/integrity/duplicateKeys").is_some(),
        "W-5: `integrity` is present on an empty page ({page})"
    );
}

/// **W-5 / E1-4 — `includeRetired` filters the ARRAY only**; `counts` describe the
/// wiki, so the same wiki read both ways serves identical counts.
#[tokio::test]
async fn w5_include_retired_filters_the_array_not_the_counts() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Filter Wiki").await;
    let cell = "w5_include_retired_filters_the_array_not_the_counts";

    declare_ok(&client, &base, &wiki, "kept-live", json!({"a": 1}), cell).await;
    declare_ok(&client, &base, &wiki, "made-retired", json!({"a": 2}), cell).await;
    let (status, body) = retire(&client, &base, &wiki, "made-retired").await;
    assert_eq!(status, 200, "{cell}: {body}");

    let live_page = list_ok(&client, &base, &wiki, "").await;
    let all_page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        live_page["counts"], all_page["counts"],
        "E1-4: `counts` is the wiki's, unmoved by `includeRetired` \
         ({live_page} / {all_page})"
    );
    assert_eq!(
        live_page["counts"],
        json!({"live": 1, "retired": 1, "cap": 16, "total": 2}),
        "W-5: the counts ({live_page})"
    );
    assert_eq!(
        setting_rows(&live_page).len(),
        1,
        "W-5: `includeRetired` defaults to false ({live_page})"
    );
    assert_eq!(
        setting_rows(&all_page).len(),
        2,
        "W-5: `includeRetired=true` serves the tombstones ({all_page})"
    );
    // The parameter is exactly true/false, case-insensitive.
    let upper = list_ok(&client, &base, &wiki, "includeRetired=TRUE").await;
    assert_eq!(
        setting_rows(&upper).len(),
        2,
        "W-5: `includeRetired` is case-insensitive ({upper})"
    );
}

/// **W-5 — a bad list parameter is `400 validation_error` naming the
/// parameter**: `limit` outside `1..=100`, an unparseable `limit`/`offset`, a
/// negative `offset`, and an `includeRetired` that is not `true`/`false`.
#[tokio::test]
async fn w5_a_bad_list_parameter_is_400_naming_it() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Bad Parameter Wiki").await;
    let cell = "w5_a_bad_list_parameter_is_400_naming_it";

    let cases = [
        ("limit=0", "limit"),
        ("limit=101", "limit"),
        ("limit=many", "limit"),
        ("offset=-1", "offset"),
        ("offset=one", "offset"),
        ("includeRetired=perhaps", "includeRetired"),
    ];
    for (query, parameter) in cases {
        let (status, body) = list_settings(&client, &base, &wiki, query).await;
        assert_transport_refusal(status, &body, 400, "validation_error", cell);
        assert_names_field(transport_message(&body), parameter, cell);
    }
}

/// **W-5 / `L-5`, as ruled by errata E2-3 (ordering clause amended 2026-12-23) —
/// within one `settingKey`: the LIVE row first, then the retired rows
/// newest-first by `createdAt` (then `retiredAt`, then `contentHash`; the third
/// term is a total-order guarantee, and a `createdAt` tie is unreachable at
/// nanosecond resolution, so it is never exercised — this cell fakes no tie).**
/// Three replacements give three tombstones; the cell asserts the live row is
/// `items[0]` for that key, that the retired subsequence is strictly descending,
/// and that the three timestamps are **distinct** (the clock is allowed to
/// breathe between the writes), so a `createdAt DESC` clause cannot pass by
/// insertion order alone.
#[tokio::test]
async fn w5_5_within_a_key_the_live_row_is_first_then_newest_first() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "History Order Wiki").await;
    let cell = "w5_5_within_a_key_the_live_row_is_first_then_newest_first";

    declare_ok(&client, &base, &wiki, "history", json!({"gen": 0}), cell).await;
    for generation in 1..=3 {
        // The lifecycle's timestamps must be distinguishable; the wall clock is
        // the only order source the wire exposes.
        tokio::time::sleep(Duration::from_millis(1_100)).await;
        declare_ok(
            &client,
            &base,
            &wiki,
            "history",
            json!({"gen": generation}),
            cell,
        )
        .await;
    }

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    let rows = rows_for_key(&page, "history");
    assert_eq!(
        rows.len(),
        4,
        "W-4: three edits, three tombstones plus the live row ({page})"
    );
    // E2-3: the live row leads its own key's group.
    assert_eq!(
        rows[0]["retiredAt"],
        Value::Null,
        "E2-3: within a key the LIVE row is items[0] ({rows:?})"
    );
    assert_eq!(
        rows[0]["settings"],
        json!({"gen": 3}),
        "E2-3: the leading row is the current content ({rows:?})"
    );

    let tombstones: Vec<Value> = rows[1..].to_vec();
    assert_eq!(
        tombstones.len(),
        3,
        "the three tombstones follow it ({rows:?})"
    );
    assert!(
        tombstones
            .iter()
            .all(|row| row["retiredAt"].as_str().is_some()),
        "E2-3: every row after the live one is retired ({rows:?})"
    );
    let created: Vec<String> = tombstones
        .iter()
        .map(|row| {
            row["createdAt"]
                .as_str()
                .expect("a tombstone carries its createdAt")
                .to_string()
        })
        .collect();
    let mut distinct = created.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(
        distinct.len(),
        3,
        "the fixture's three timestamps must be distinct for the order to mean \
         anything: {created:?}"
    );
    let mut descending = created.clone();
    descending.sort_by(|a, b| b.cmp(a));
    assert_eq!(
        created, descending,
        "E2-3: after the live row, the retired rows are newest-first by createdAt ({created:?})"
    );
}

// ===========================================================================
// W-6 — no `/changes` row, and the token caveat
// ===========================================================================

/// **W-6 / `D-3` — a settings write emits NO `/changes` row and advances no
/// cursor**, and the closed `kind` set stays **21**. The setup's own writes are
/// framed first, so the assertion is not vacuous.
#[tokio::test]
async fn w6_a_settings_write_emits_no_frame_and_advances_no_cursor() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Feed Wiki").await;
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["n1"], 0).await;
    assert_eq!(status, 200, "{body}");
    let cell = "w6_a_settings_write_emits_no_frame_and_advances_no_cursor";

    let before = read_change_feed(&client, &base).await;
    assert!(
        !before.kinds.is_empty(),
        "W-6: the setup's writes are framed, so the assertion below is not vacuous"
    );

    // A declare, a replace and a retire — three applied writes on the record.
    declare_ok(&client, &base, &wiki, "feed", json!({"gen": 1}), cell).await;
    declare_ok(&client, &base, &wiki, "feed", json!({"gen": 2}), cell).await;
    let (status, body) = retire(&client, &base, &wiki, "feed").await;
    assert_eq!(status, 200, "{cell}: {body}");

    let after = read_change_feed(&client, &base).await;
    assert_eq!(
        after.cursor, before.cursor,
        "W-6/D-3: the three record writes append NO journal row — the cursor is unmoved"
    );
    assert_eq!(
        after.kinds, before.kinds,
        "W-6: the framed tail is unchanged, so no settings write was framed"
    );
    assert_eq!(
        closed_change_kinds().len(),
        21,
        "W-6/D-3: the closed `/changes` kind set stays 21 (no new kind)"
    );
    for kind in &after.kinds {
        assert!(
            closed_change_kinds().contains(&kind.as_str()),
            "W-6: `{kind}` is outside the closed 21-token set"
        );
        assert!(
            !kind.to_ascii_lowercase().contains("setting"),
            "W-6: no frame names a settings write, got `{kind}`"
        );
    }
}

/// **W-6 / `SHOULD-P1` — the write's token is the record bookmark, not the feed
/// cursor.** The falsifiable content: the token advances on every applied record
/// write while the feed cursor does not move at all, and the token is not the
/// feed's cursor value — a consumer must never treat it as a change-feed cursor
/// (nor compare it with a document token).
#[tokio::test]
async fn w6_the_settings_token_is_not_the_feed_cursor() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Token Wiki").await;
    let cell = "w6_the_settings_token_is_not_the_feed_cursor";

    let before = read_change_feed(&client, &base).await;

    let first = declare_ok(&client, &base, &wiki, "token", json!({"gen": 1}), cell).await;
    let t1 = commit_token(&first, cell);
    let second = declare_ok(&client, &base, &wiki, "token", json!({"gen": 2}), cell).await;
    let t2 = commit_token(&second, cell);
    let (status, retired) = retire(&client, &base, &wiki, "token").await;
    assert_eq!(status, 200, "{cell}: {retired}");
    let t3 = commit_token(&retired, cell);

    let after = read_change_feed(&client, &base).await;
    assert_eq!(
        after.cursor, before.cursor,
        "W-6: the record writes advance no change cursor"
    );
    assert_ne!(t1, t2, "the record bookmark advances per applied write");
    assert_ne!(t2, t3, "the record bookmark advances per applied write");
    assert_ne!(
        t3, after.cursor,
        "W-6/SHOULD-P1: the settings token is NOT the feed cursor (two value spaces)"
    );
    assert_ne!(
        t3, before.cursor,
        "W-6/SHOULD-P1: the settings token was never a change-feed position"
    );
}

// ===========================================================================
// W-7 — what the shell must not expect (v1)
// ===========================================================================

/// **W-7 — no by-key `GET` in v1** (the list is the read) and **no `schemaId`
/// filter** (a wiki holds ≤ 16 keys, so one request is the whole page; a filter
/// would be a second query surface for no gain).
#[tokio::test]
async fn w7_there_is_no_by_key_read_and_no_schema_id_filter() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "No By-Key Wiki").await;
    let cell = "w7_there_is_no_by_key_read_and_no_schema_id_filter";

    declare_ok(&client, &base, &wiki, "one-key", json!({"a": 1}), cell).await;

    let (status, body) = get_json(&client, &base, &format!("/wikis/{wiki}/settings/one-key")).await;
    assert_eq!(
        status, 404,
        "W-7: there is no by-key GET in v1 — the path is unrouted ({body})"
    );
    let (status, body) = get_json(
        &client,
        &base,
        &format!("/wikis/{wiki}/settings/one-key/retire"),
    )
    .await;
    assert!(
        status == 404 || status == 405,
        "W-7: the retire path is not a read surface — a GET is 404 (unrouted) or 405 \
         (POST-only), never a 200 ({status} {body})"
    );

    // `?schemaId=` is not a second query surface: the page is unfiltered.
    let unfiltered = list_ok(&client, &base, &wiki, "").await;
    let filtered = list_ok(&client, &base, &wiki, "schemaId=other.schema").await;
    assert_eq!(
        filtered["settings"], unfiltered["settings"],
        "W-7: the list has no `schemaId` filter — the same rows come back \
         ({filtered} / {unfiltered})"
    );
}

/// **W-7 / `INV-4` — no setting read on any document route**: a document body
/// never carries a setting, before or after one is declared.
#[tokio::test]
async fn w7_a_document_body_never_carries_a_setting() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Document Body Wiki").await;
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["n1"], 0).await;
    assert_eq!(status, 200, "{body}");
    let cell = "w7_a_document_body_never_carries_a_setting";

    declare_ok(
        &client,
        &base,
        &wiki,
        "policy",
        json!({"fences": "backtick"}),
        cell,
    )
    .await;

    let view = document_view(&client, &base, &doc).await;
    let leaked: Vec<String> = keys(&view)
        .into_iter()
        .filter(|key| key.to_ascii_lowercase().contains("setting"))
        .collect();
    assert!(
        leaked.is_empty(),
        "W-7: a document body carries no setting ({leaked:?} in {view})"
    );
}

// ===========================================================================
// W-8 — the retire route (H-2)
// ===========================================================================

/// **W-8 — the key is the path segment and the path segment is authoritative**;
/// `payload.method = "retireWikiSetting"`, `args = {caller, wikiId, authorship}`,
/// and the response is the retired view with `resultVersion: 2` and one token.
#[tokio::test]
async fn w8_the_retire_takes_its_key_from_the_path() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Retire Path Wiki").await;
    let cell = "w8_the_retire_takes_its_key_from_the_path";

    declare_ok(
        &client,
        &base,
        &wiki,
        "from-the-path",
        json!({"a": 1}),
        cell,
    )
    .await;
    let (status, body) = retire(&client, &base, &wiki, "from-the-path").await;
    assert_eq!(status, 200, "{cell}: {body}");
    assert_eq!(
        body.pointer("/payload/method"),
        Some(&json!("retireWikiSetting")),
        "W-8: the method is echoed ({body})"
    );
    assert_eq!(
        body.pointer("/payload/resultVersion"),
        Some(&json!(2)),
        "W-8: `resultVersion: 2` on an applied retire ({body})"
    );
    commit_token(&body, cell);
    let view = result_of(&body, cell);
    assert_eq!(
        view["settingKey"],
        json!("from-the-path"),
        "W-8: the path segment is the key the tombstone carries ({view})"
    );
    assert_iso8601_utc(&view["retiredAt"], &format!("{cell}: retiredAt"));
}

/// **W-8 / `N-4` — the retire's `args` are a CLOSED set.** Any member beyond
/// `caller`/`wikiId`/`authorship` is `400 validation_error` **naming the
/// offending member** — `args.settingKey` (the redundant identity) and
/// `args.schemaVersion` (a non-identity member) prove the boundary has an edge.
#[tokio::test]
async fn w8_the_retire_args_are_a_closed_set() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Closed Args Wiki").await;
    let cell = "w8_the_retire_args_are_a_closed_set";

    declare_ok(&client, &base, &wiki, "closed", json!({"a": 1}), cell).await;

    let mut with_key = json!({"caller": "user:alice", "wikiId": wiki, "authorship": authorship()});
    with_key["settingKey"] = json!("closed");
    let (status, body) = retire_raw(&client, &base, &wiki, "closed", with_key).await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);
    assert_names_field(engine_message(&body), "settingKey", cell);

    let mut with_version =
        json!({"caller": "user:alice", "wikiId": wiki, "authorship": authorship()});
    with_version["schemaVersion"] = json!(1);
    let (status, body) = retire_raw(&client, &base, &wiki, "closed", with_version).await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);
    assert_names_field(engine_message(&body), "schemaVersion", cell);

    // Both were refused before any write: the row is still live.
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["live"],
        json!(1),
        "no tombstone landed ({page})"
    );
    assert_eq!(
        page["counts"]["retired"],
        json!(0),
        "no tombstone landed ({page})"
    );
}

/// **W-8 — `args.wikiId` is authoritative for the wiki** (the path `:id` is
/// decorative, §14.11 clause 7): a path/args mismatch is **not** a refusal, so
/// the tombstone lands in the **args** wiki and the path wiki's row stays live.
/// An unknown path key with a valid args wiki is `404 not_found` in the args wiki.
#[tokio::test]
async fn w8_a_path_args_wiki_mismatch_lands_in_the_args_wiki() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let path_wiki = create_wiki(&client, &base, "Retire Path Wiki").await;
    let args_wiki = create_wiki(&client, &base, "Retire Args Wiki").await;
    let cell = "w8_a_path_args_wiki_mismatch_lands_in_the_args_wiki";

    declare_ok(
        &client,
        &base,
        &path_wiki,
        "shared-key",
        json!({"w": "path"}),
        cell,
    )
    .await;
    declare_ok(
        &client,
        &base,
        &args_wiki,
        "shared-key",
        json!({"w": "args"}),
        cell,
    )
    .await;

    let (status, body) = retire_raw(
        &client,
        &base,
        &path_wiki,
        "shared-key",
        json!({"caller": "user:alice", "wikiId": args_wiki, "authorship": authorship()}),
    )
    .await;
    assert_eq!(
        status, 200,
        "W-8: a path/args wiki mismatch is not a refusal ({body})"
    );
    assert_eq!(
        result_of(&body, cell)["wikiId"],
        json!(args_wiki),
        "W-8: the tombstone carries the ARGS wiki ({body})"
    );

    let args_page = list_ok(&client, &base, &args_wiki, "includeRetired=true").await;
    assert_eq!(
        args_page["counts"]["retired"],
        json!(1),
        "W-8: the tombstone landed in the args wiki ({args_page})"
    );
    let path_page = list_ok(&client, &base, &path_wiki, "includeRetired=true").await;
    assert_eq!(
        path_page["counts"]["live"],
        json!(1),
        "W-8: the path wiki's row is untouched ({path_page})"
    );
    assert_eq!(
        path_page["counts"]["retired"],
        json!(0),
        "W-8: no tombstone in the path wiki ({path_page})"
    );

    // An unknown path key with a valid args wiki is `404 not_found` there.
    let (status, body) = retire_raw(
        &client,
        &base,
        &path_wiki,
        "never-declared",
        json!({"caller": "user:alice", "wikiId": args_wiki, "authorship": authorship()}),
    )
    .await;
    assert_engine_refusal(status, &body, 404, "not_found", cell);
}

// ===========================================================================
// INV-1 — the engine is schema-agnostic
// ===========================================================================

/// **INV-1 / `WCS-4` items 3–4 — the `(schemaId, schemaVersion)` pair is an
/// opaque tuple**: an unknown `schemaId` is accepted (there is no registry, no
/// enumeration, no allowlist), two versions of one `schemaId` coexist under
/// different keys with no ordering or "newer" inference, nothing is normalised,
/// and the pair is part of the declaration — identical settings under a different
/// pair hash differently.
#[tokio::test]
async fn inv1_the_schema_pair_is_an_opaque_tuple() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Schema Agnostic Wiki").await;
    let cell = "inv1_the_schema_pair_is_an_opaque_tuple";
    let settings = json!({"same": "bytes"});

    let unknown = declare_ok(
        &client,
        &base,
        &wiki,
        "unknown-schema",
        settings.clone(),
        cell,
    )
    .await;
    let unknown_view = result_of(&unknown, cell);
    assert_eq!(
        unknown_view["schemaId"],
        json!(DEFAULT_SCHEMA_ID),
        "INV-1: the engine does not need to know the schema to store the bytes"
    );

    // A genuinely unknown pair, under a different key: accepted, never refused.
    let (status, body) = declare_raw(
        &client,
        &base,
        &wiki,
        setting_args(
            &wiki,
            "truly-exotic",
            "totally.unknown.schema_v9",
            json!(42),
            json!({"v": "y"}),
        ),
    )
    .await;
    assert_eq!(
        status, 200,
        "INV-1/WCS-4 item 3: no allowlist, no registry — any grammar-legal id: {body}"
    );
    let v42 = result_of(&body, cell);
    assert_eq!(v42["schemaId"], json!("totally.unknown.schema_v9"));
    assert_eq!(
        v42["schemaVersion"],
        json!(42),
        "INV-1: no version is 'too new'"
    );

    // Two versions of one schemaId, different keys, both live, no ordering.
    for version in [1u64, 2] {
        let key = format!("versioned-v{version}");
        let (status, body) = declare_raw(
            &client,
            &base,
            &wiki,
            setting_args(
                &wiki,
                &key,
                "consumer.schema",
                json!(version),
                json!({"k": version}),
            ),
        )
        .await;
        assert_eq!(status, 200, "INV-1: version {version} coexists: {body}");
        assert_eq!(result_of(&body, cell)["schemaVersion"], json!(version));
    }

    // The pair is part of the declaration: the same settings hash differently
    // under a different schemaId (or version).
    assert_ne!(
        content_hash("consumer.schema", 1, &settings),
        content_hash("consumer.schema", 2, &settings),
        "§4.7: the hash covers `schemaVersion` too"
    );
    assert_ne!(
        content_hash("consumer.schema", 1, &settings),
        content_hash("consumer.schema-v2", 1, &settings),
        "§4.7: the hash covers `schemaId` too"
    );
}

// ===========================================================================
// INV-2 — settings are data, not code
// ===========================================================================

/// **INV-2 (with RV-2's residual) — the engine says nothing about a setting's
/// content**: a rule language, a template syntax, a SQL snippet and a shell
/// fragment are stored **literally** and returned **unchanged**. There is no
/// engine-side evaluator that could read one, and no document is affected.
#[tokio::test]
async fn inv2_a_program_shaped_setting_is_stored_literally() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Program Shaped Wiki").await;
    let doc = create_document(&client, &base, &wiki).await;
    let cell = "inv2_a_program_shaped_setting_is_stored_literally";

    let settings = json!({
        "template": "{{#each nodes}}{{this.value}}{{/each}}",
        "ruleLanguage": "if (x) { return 1; }",
        "sql": "DROP TABLE nodes;",
        "shell": "rm -rf /tmp/definitely-not-run",
        "predicate": {"$where": "function(){ return true; }"},
    });
    declare_ok(&client, &base, &wiki, "program", settings.clone(), cell).await;

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        rows_for_key(&page, "program")[0]["settings"],
        settings,
        "INV-2: every program-shaped member is stored literally and returned unchanged"
    );
    // Nothing was evaluated: the document is untouched (INV-4's behavioural half).
    let view = document_view(&client, &base, &doc).await;
    assert_eq!(
        view["revision"],
        json!(0),
        "INV-2/INV-4: a program-shaped setting executes nothing ({view})"
    );
}

// ===========================================================================
// INV-3 — no execution and no host-FS read
// ===========================================================================

/// **INV-3 — no execution and no host-filesystem read.** A setting naming an
/// absolute path, a `file:` URL, an `http:` URL, a command and an environment
/// variable name is accepted **literally**: the engine does not open the file,
/// resolve the path, fetch the URL, spawn a process or read the variable — the
/// value is not rewritten, and the engine keeps serving.
#[tokio::test]
async fn inv3_a_setting_naming_a_path_or_url_is_not_resolved() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "No Execution Wiki").await;
    let cell = "inv3_a_setting_naming_a_path_or_url_is_not_resolved";

    let settings = json!({
        "sourceFile": "/etc/passwd",
        "fileUrl": "file:///etc/hostname",
        "remote": "http://127.0.0.1:1/never-fetched",
        "exec": "/bin/sh -c 'echo nope'",
        "env": "$HOME",
        "relative": "../../escape",
    });
    declare_ok(&client, &base, &wiki, "io", settings.clone(), cell).await;

    let page = list_ok(&client, &base, &wiki, "").await;
    assert_eq!(
        rows_for_key(&page, "io")[0]["settings"],
        settings,
        "INV-3: no path is resolved, no URL fetched, no command run, no env var read"
    );
    // The engine is still healthy after a setting that names every hazard.
    let (status, health) = get_json(&client, &base, "/engine/status").await;
    assert_eq!(status, 200, "INV-3: the engine keeps serving ({health})");
}

// ===========================================================================
// INV-4 — a settings record never affects a document
// ===========================================================================

/// **INV-4 / T-13 — a settings write moves nothing.** A snapshot of the document
/// (`revision`, `state`, `updated_at`, the whole view), the `/changes` feed (the
/// cursor and the framed tail) and the `should`-have view's `watermark` is taken;
/// a declare, a replace and a retire leave every one of them unchanged, and the
/// feed yields no frame.
#[tokio::test]
async fn inv4_a_settings_write_moves_no_document_feed_or_watermark() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Invisible Record Wiki").await;
    let doc = create_document(&client, &base, &wiki).await;
    let (status, body) = set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200, "{body}");
    let cell = "inv4_a_settings_write_moves_no_document_feed_or_watermark";

    let document_before = document_view(&client, &base, &doc).await;
    let feed_before = read_change_feed(&client, &base).await;
    let watermark_before = incomplete_view(&client, &base, &wiki).await["watermark"].clone();
    assert_eq!(
        document_before["revision"],
        json!(1),
        "the setup moved the revision, so an unmoved reading is meaningful"
    );

    declare_ok(&client, &base, &wiki, "invisible", json!({"gen": 1}), cell).await;
    declare_ok(&client, &base, &wiki, "invisible", json!({"gen": 2}), cell).await;
    let (status, body) = retire(&client, &base, &wiki, "invisible").await;
    assert_eq!(status, 200, "{cell}: {body}");

    let document_after = document_view(&client, &base, &doc).await;
    let feed_after = read_change_feed(&client, &base).await;
    let watermark_after = incomplete_view(&client, &base, &wiki).await["watermark"].clone();

    assert_eq!(
        document_after, document_before,
        "INV-4: no document's revision/state/updatedAt moves (the whole view is identical)"
    );
    assert_eq!(
        feed_after.cursor, feed_before.cursor,
        "INV-4: no `/changes` row and no cursor move"
    );
    assert_eq!(
        feed_after.kinds, feed_before.kinds,
        "INV-4: the framed tail is unchanged"
    );
    assert_eq!(
        watermark_after, watermark_before,
        "INV-4: the should-have watermark does not move"
    );
}

// ===========================================================================
// INV-5 — per-wiki isolation; no global fallback
// ===========================================================================

/// **INV-5 — a wiki's settings are invisible to another wiki on every route.**
/// The same `settingKey` under two wikis with different content serves each
/// wiki's own row; no read on one wiki shows the other's; and the 16-live cap is
/// **per wiki** (a full wiki does not refuse another wiki's declare).
#[tokio::test]
async fn inv5_a_wikis_settings_are_invisible_to_another_wiki() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let alpha = create_wiki(&client, &base, "Alpha Wiki").await;
    let beta = create_wiki(&client, &base, "Beta Wiki").await;
    let cell = "inv5_a_wikis_settings_are_invisible_to_another_wiki";

    declare_ok(
        &client,
        &base,
        &alpha,
        "target",
        json!({"whose": "alpha"}),
        cell,
    )
    .await;
    declare_ok(
        &client,
        &base,
        &beta,
        "target",
        json!({"whose": "beta"}),
        cell,
    )
    .await;

    let alpha_page = list_ok(&client, &base, &alpha, "includeRetired=true").await;
    let beta_page = list_ok(&client, &base, &beta, "includeRetired=true").await;
    assert_eq!(
        rows_for_key(&alpha_page, "target")[0]["settings"],
        json!({"whose": "alpha"}),
        "INV-5: Alpha reads its own row ({alpha_page})"
    );
    assert_eq!(
        rows_for_key(&beta_page, "target")[0]["settings"],
        json!({"whose": "beta"}),
        "INV-5: Beta reads its own row ({beta_page})"
    );
    assert_eq!(
        rows_for_key(&alpha_page, "target")[0]["wikiId"],
        json!(alpha),
        "INV-5: no read serves another wiki's row"
    );
    assert_eq!(
        alpha_page["counts"]["total"],
        json!(1),
        "INV-5: the list is scoped to exactly one wiki ({alpha_page})"
    );

    // The cap is per wiki: Alpha full, Beta still declares. Alpha already holds
    // `target`, so fifteen slots fill it to sixteen.
    for index in 0..15 {
        let key = format!("alpha-slot-{index:02}");
        declare_ok(&client, &base, &alpha, &key, json!({"i": index}), cell).await;
    }
    let alpha_page = list_ok(&client, &base, &alpha, "").await;
    assert_eq!(
        alpha_page["counts"]["live"],
        json!(16),
        "the setup fills Alpha to the cap ({alpha_page})"
    );
    let (status, body) = declare(&client, &base, &alpha, "alpha-over", json!({})).await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);
    let (status, body) = declare(&client, &base, &beta, "beta-still-declares", json!({})).await;
    assert_eq!(
        status, 200,
        "INV-5/WCS-6: the 16-live cap is per wiki — Beta is unaffected: {body}"
    );
}

// ===========================================================================
// INV-6 — no defaults, ever
// ===========================================================================

/// **INV-6 — an absent record is an absent setting, and no read synthesises a
/// value.** An empty wiki's page is empty at **every** window and with both
/// `includeRetired` values; a declared object gains no default member; and no
/// route serves a fallback for a key that was never declared.
#[tokio::test]
async fn inv6_an_absent_record_is_an_absent_setting_on_every_read() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "No Synthesis Wiki").await;
    let cell = "inv6_an_absent_record_is_an_absent_setting_on_every_read";

    for query in [
        "",
        "limit=1",
        "offset=1",
        "includeRetired=true",
        "includeRetired=true&limit=1&offset=2",
    ] {
        let page = list_ok(&client, &base, &wiki, query).await;
        assert_eq!(
            setting_rows(&page).len(),
            0,
            "INV-6: no read synthesises a row (query `{query}`: {page})"
        );
        assert_eq!(
            page["counts"]["total"],
            json!(0),
            "INV-6: nothing to count (query `{query}`: {page})"
        );
    }

    declare_ok(
        &client,
        &base,
        &wiki,
        "authored",
        json!({"only": true}),
        cell,
    )
    .await;
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        setting_rows(&page).len(),
        1,
        "INV-6: exactly the declared row — no `{{}}` fallback row ({page})"
    );
    assert_eq!(
        keys(&rows_for_key(&page, "authored")[0]["settings"]),
        vec!["only".to_string()],
        "INV-6: the engine adds no default member"
    );
}

// ===========================================================================
// INV-7 — secrets must not be stored (stated, not mitigated)
// ===========================================================================

/// **INV-7 — the record is not a secret store, and the engine does not
/// redact.** A secret-shaped value is served **in full** to a caller holding the
/// boot token: redaction would require understanding the value (re-opening
/// `R-1`), so the obligation is the consumer's and it is **visible** rather than
/// latent. This cell pins the posture: no redaction, no `***`.
#[tokio::test]
async fn inv7_a_setting_is_served_in_full_and_never_redacted() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "No Redaction Wiki").await;
    let cell = "inv7_a_setting_is_served_in_full_and_never_redacted";

    let settings = json!({"apiKey": "sk-live-abc123", "password": "hunter2"});
    declare_ok(
        &client,
        &base,
        &wiki,
        "secret-shaped",
        settings.clone(),
        cell,
    )
    .await;
    let page = list_ok(&client, &base, &wiki, "").await;
    assert_eq!(
        rows_for_key(&page, "secret-shaped")[0]["settings"],
        settings,
        "INV-7: the engine does not redact (it would have to understand the value)"
    );
}

// ===========================================================================
// INV-8 — append-only history; no rewrite
// ===========================================================================

/// **INV-8 — a retired row is never mutated or revived** and a change never
/// rewrites an earlier row: after two replacements, the **first** tombstone still
/// carries its original content, hash and `createdAt`, and the live row is the
/// third generation.
#[tokio::test]
async fn inv8_history_is_append_only() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Append Only Wiki").await;
    let cell = "inv8_history_is_append_only";

    let first = result_of(
        &declare_ok(
            &client,
            &base,
            &wiki,
            "generations",
            json!({"gen": 1}),
            cell,
        )
        .await,
        cell,
    );
    let second = result_of(
        &declare_ok(
            &client,
            &base,
            &wiki,
            "generations",
            json!({"gen": 2}),
            cell,
        )
        .await,
        cell,
    );
    declare_ok(
        &client,
        &base,
        &wiki,
        "generations",
        json!({"gen": 3}),
        cell,
    )
    .await;

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["retired"],
        json!(2),
        "two edits, two tombstones ({page})"
    );
    let tombstones = retired_rows(&page);
    let first_row = tombstones
        .iter()
        .find(|row| row["contentHash"] == first["contentHash"])
        .unwrap_or_else(|| {
            panic!("INV-8: the first generation's row is retained unchanged ({page})")
        });
    assert_eq!(
        first_row["settings"],
        json!({"gen": 1}),
        "INV-8: the first tombstone's content is never rewritten"
    );
    assert_eq!(
        first_row["createdAt"], first["createdAt"],
        "INV-8: its createdAt is never rewritten"
    );
    let second_row = tombstones
        .iter()
        .find(|row| row["contentHash"] == second["contentHash"])
        .unwrap_or_else(|| panic!("INV-8: the second generation is a tombstone too ({page})"));
    assert_eq!(second_row["settings"], json!({"gen": 2}));
    assert_eq!(
        live_rows(&page)[0]["settings"],
        json!({"gen": 3}),
        "the only live row is the latest generation"
    );
}

// ===========================================================================
// INV-9 — no cross-record consistency
// ===========================================================================

/// **INV-9 — the engine never relates a settings row to a document, a fact, a
/// rule, an ontology declaration or another wiki's setting.** A setting that
/// *names* a document that does not exist is accepted (no resolvability check, no
/// "applies to these documents"), and deleting a document touches no setting.
#[tokio::test]
async fn inv9_no_cross_record_consistency() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Cross Record Wiki").await;
    let doc = create_document(&client, &base, &wiki).await;
    let cell = "inv9_no_cross_record_consistency";

    let settings = json!({
        "appliesTo": ["document-does-not-exist"],
        "factKey": "no.such.fact",
        "ruleKey": "no-such-rule",
        "otherWiki": "no-such-wiki",
    });
    declare_ok(
        &client,
        &base,
        &wiki,
        "names-records",
        settings.clone(),
        cell,
    )
    .await;

    // Deleting a document touches no setting (no cascade, no validation).
    let resp = client
        .delete(format!("{base}/documents/{doc}"))
        .json(&envelope(
            "deleteDocument",
            json!({"caller": "user:alice", "documentId": doc}),
        ))
        .send()
        .await
        .expect("DELETE /documents/:id");
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the delete body");
    let body = parsed_body(&text);
    assert_eq!(status, 200, "{cell}: the delete: {body}");

    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        rows_for_key(&page, "names-records")[0]["settings"],
        settings,
        "INV-9: no cross-record validation, no cascade ({page})"
    );
    assert_eq!(
        page["counts"],
        json!({"live": 1, "retired": 0, "cap": 16, "total": 1}),
        "INV-9: the delete touched no settings row ({page})"
    );
}

// ===========================================================================
// INV-10 — a replace is atomic, and no read sees the window
// ===========================================================================

/// **INV-10 / `D-4(C)` — the replace has no observable settingless window.** A
/// successful replace leaves **exactly one live row, the new one** (an immediate
/// list shows it), with the tombstone readable; and a **failed** replace (here:
/// the would-be replacement is over the byte cap) leaves the **old live row
/// exactly as it was and still live** — no tombstone added, no token, no counts
/// moved, so a consumer never falls back to its own default because an edit
/// half-landed.
#[tokio::test]
async fn inv10_a_replace_leaves_one_live_row_and_a_failed_replace_moves_nothing() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Atomic Wiki").await;
    let cell = "inv10_a_replace_leaves_one_live_row_and_a_failed_replace_moves_nothing";

    let original = result_of(
        &declare_ok(&client, &base, &wiki, "atomic", json!({"gen": 1}), cell).await,
        cell,
    );

    // A successful replace: the immediate read shows exactly one live row, the new
    // one (`INV-10`'s read-isolation consequence — HTTP's observable form).
    let current = result_of(
        &declare_ok(&client, &base, &wiki, "atomic", json!({"gen": 2}), cell).await,
        cell,
    );
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"]["live"],
        json!(1),
        "INV-10: never zero live rows ({page})"
    );
    assert_eq!(
        live_rows(&page).len(),
        1,
        "INV-10: exactly one live row ({page})"
    );
    assert_eq!(
        live_rows(&page)[0]["settings"],
        json!({"gen": 2}),
        "INV-10: the live row is the replacement ({page})"
    );

    // A failed replace: the old live row must be untouched (`WCS-5`/`INV-10`).
    let before = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    let live_before = live_rows(&before);
    assert_eq!(live_before.len(), 1, "the setup's live row ({before})");
    let over_cap = settings_with_canonical_len(8193);
    let (status, body) = declare(&client, &base, &wiki, "atomic", over_cap).await;
    assert_engine_refusal(status, &body, 400, "validation_error", cell);
    assert_no_token(&body, cell);

    let after = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        after["counts"], before["counts"],
        "INV-10: a failed replace adds no tombstone and moves no count \
         ({before} / {after})"
    );
    let live_after = live_rows(&after);
    assert_eq!(
        live_after.len(),
        1,
        "INV-10: the old row is still live ({after})"
    );
    assert_eq!(
        live_after[0]["contentHash"], current["contentHash"],
        "INV-10: the old live row is unchanged, not the half-landed replacement ({after})"
    );
    assert_ne!(
        live_after[0]["contentHash"], original["contentHash"],
        "the fixture distinguishes the two generations ({after})"
    );
    assert_eq!(
        live_after[0]["settings"],
        json!({"gen": 2}),
        "INV-10: the last good content is what a consumer reads ({after})"
    );
    assert_eq!(
        live_after[0]["createdAt"], live_before[0]["createdAt"],
        "INV-10: even the live row's createdAt is unmoved"
    );
}

/// **INV-10 / `D-4(C)` — a SECOND READER polling the list while a replace is in
/// flight never observes zero live rows for the key.** The in-process cell above
/// reads *after* the replace commits; this one holds a reader loop over HTTP
/// **while** the replaces land (the `batched_writes` `C5` idiom: a real spawned
/// `gnosis-server`, one pooled client, the requests genuinely overlapping), so
/// the atomic-replace claim is asserted against the only witness a consumer has —
/// a concurrent page of its own. If the tombstone and the new live row were two
/// commits, some page would show the settingless window, and this cell would see
/// `counts.live == 0` for the key.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn inv10_a_second_reader_never_observes_zero_live_rows() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = create_wiki(&client, &base, "Concurrent Reader Wiki").await;
    let cell = "inv10_a_second_reader_never_observes_zero_live_rows";
    let key = "hot";

    // ONE live row exists before the reader starts, so a page with zero live rows
    // can only come from a torn replace — never from the fixture.
    declare_ok(&client, &base, &wiki, key, json!({"gen": 0}), cell).await;

    // The reader's stop flag; `Ordering::Relaxed` is enough because the loop's
    // only requirement is eventual termination (the observations are checked by
    // their own content, not by a cross-thread publication).
    let stop = Arc::new(AtomicBool::new(false));
    let reader = {
        let stop = Arc::clone(&stop);
        let client = client.clone();
        let base = base.clone();
        let wiki = wiki.clone();
        tokio::spawn(async move {
            let mut pages: Vec<(u64, u64)> = Vec::new(); // (live, total) per page
            while !stop.load(Ordering::Relaxed) {
                let (status, page) = list_settings(&client, &base, &wiki, "").await;
                assert_eq!(status, 200, "the concurrent reader's page: {page}");
                pages.push((
                    page["counts"]["live"].as_u64().expect("counts.live"),
                    page["counts"]["total"].as_u64().expect("counts.total"),
                ));
                tokio::task::yield_now().await;
            }
            pages
        })
    };

    // REPLACES while the reader polls: each one is the same-schemaId atomic
    // replace (tombstone + new live row in ONE transaction).
    const REPLACES: u32 = 12;
    for generation in 1..=REPLACES {
        declare_ok(&client, &base, &wiki, key, json!({"gen": generation}), cell).await;
    }
    stop.store(true, Ordering::Relaxed);
    let pages = reader.await.expect("the reader task");

    assert!(
        !pages.is_empty(),
        "{cell}: the reader observed at least one page during the replace window, so the \
         assertion below is not vacuous"
    );
    let zero_live: Vec<(u64, u64)> = pages
        .iter()
        .copied()
        .filter(|(live, _)| *live == 0)
        .collect();
    assert!(
        zero_live.is_empty(),
        "{cell}: INV-10 — no page may show a settingless window, but {} of {} pages did \
         {zero_live:?}",
        zero_live.len(),
        pages.len()
    );
    let not_one: Vec<(u64, u64)> = pages
        .iter()
        .copied()
        .filter(|(live, _)| *live != 1)
        .collect();
    assert!(
        not_one.is_empty(),
        "{cell}: INV-10 — every observed page has EXACTLY one live row for the key (the wiki \
         holds no other setting), but {} of {} pages carried a different count {not_one:?}",
        not_one.len(),
        pages.len()
    );

    // The writer's own final read: one live row, the last generation, and the
    // twelve replaces' tombstones all readable beside it.
    let page = list_ok(&client, &base, &wiki, "includeRetired=true").await;
    assert_eq!(
        page["counts"],
        json!({"live": 1, "retired": REPLACES, "cap": 16, "total": REPLACES + 1}),
        "{cell}: one live row plus one tombstone per replace ({page})"
    );
    assert_eq!(
        live_rows(&page)[0]["settings"],
        json!({"gen": REPLACES}),
        "{cell}: the live row is the last replacement ({page})"
    );
    println!(
        "{cell}: {} concurrent pages observed across {REPLACES} atomic replaces",
        pages.len()
    );
}

// ===========================================================================
// R-5 / WCS-4 — the source census: no document or fact path names the record
//
// The settings record is a relate row beside documents and facts, not a field of
// either (`WCS-4` items 5–6, `INV-9`). The wire side could not prove a *negative*
// about the code, so this cell reads the source (the `props_a2` `P-TP-9`
// source-census idiom: `include_str!`, comment lines stripped, needles built at
// runtime) and asserts the settings accessors and types are named **only** by the
// surfaces that own them.
// ===========================================================================

/// Every source file, pinned **by name** so a new file cannot appear in the tree
/// without this census being extended deliberately.
const SRC_TREE: &[(&str, &str)] = &[
    ("src/auth.rs", include_str!("../src/auth.rs")),
    (
        "src/bin/gnosis_eval.rs",
        include_str!("../src/bin/gnosis_eval.rs"),
    ),
    (
        "src/bin/gnosis_relate_server.rs",
        include_str!("../src/bin/gnosis_relate_server.rs"),
    ),
    (
        "src/bin/gnosis_server.rs",
        include_str!("../src/bin/gnosis_server.rs"),
    ),
    (
        "src/consistency/mod.rs",
        include_str!("../src/consistency/mod.rs"),
    ),
    ("src/facts/mod.rs", include_str!("../src/facts/mod.rs")),
    ("src/graph/mod.rs", include_str!("../src/graph/mod.rs")),
    ("src/lib.rs", include_str!("../src/lib.rs")),
    ("src/main.rs", include_str!("../src/main.rs")),
    ("src/ontology.rs", include_str!("../src/ontology.rs")),
    ("src/provider.rs", include_str!("../src/provider.rs")),
    (
        "src/relate/incomplete.rs",
        include_str!("../src/relate/incomplete.rs"),
    ),
    (
        "src/relate/lexical.rs",
        include_str!("../src/relate/lexical.rs"),
    ),
    ("src/relate/mod.rs", include_str!("../src/relate/mod.rs")),
    ("src/relate/port.rs", include_str!("../src/relate/port.rs")),
    (
        "src/relate/settings.rs",
        include_str!("../src/relate/settings.rs"),
    ),
    (
        "src/relate/should.rs",
        include_str!("../src/relate/should.rs"),
    ),
    (
        "src/relate/store.rs",
        include_str!("../src/relate/store.rs"),
    ),
    ("src/relate/wire.rs", include_str!("../src/relate/wire.rs")),
    (
        "src/retrieval/eval.rs",
        include_str!("../src/retrieval/eval.rs"),
    ),
    (
        "src/retrieval/mod.rs",
        include_str!("../src/retrieval/mod.rs"),
    ),
    ("src/server.rs", include_str!("../src/server.rs")),
    ("src/store/mod.rs", include_str!("../src/store/mod.rs")),
    ("src/wire/batch.rs", include_str!("../src/wire/batch.rs")),
    ("src/wire/codecs.rs", include_str!("../src/wire/codecs.rs")),
    ("src/wire/crud.rs", include_str!("../src/wire/crud.rs")),
    ("src/wire/decode.rs", include_str!("../src/wire/decode.rs")),
    (
        "src/wire/envelope.rs",
        include_str!("../src/wire/envelope.rs"),
    ),
    ("src/wire/error.rs", include_str!("../src/wire/error.rs")),
    ("src/wire/graph.rs", include_str!("../src/wire/graph.rs")),
    ("src/wire/mod.rs", include_str!("../src/wire/mod.rs")),
    (
        "src/wire/ontology.rs",
        include_str!("../src/wire/ontology.rs"),
    ),
    ("src/wire/query.rs", include_str!("../src/wire/query.rs")),
    (
        "src/wire/settings.rs",
        include_str!("../src/wire/settings.rs"),
    ),
    ("src/wire/should.rs", include_str!("../src/wire/should.rs")),
    ("src/wire/sse.rs", include_str!("../src/wire/sse.rs")),
    ("src/wire/status.rs", include_str!("../src/wire/status.rs")),
];

/// The pinned source text of one file in [`SRC_TREE`].
fn src_of(path: &str, cell: &str) -> &'static str {
    SRC_TREE
        .iter()
        .find(|(name, _)| *name == path)
        .map(|(_, src)| *src)
        .unwrap_or_else(|| panic!("{cell}: the census pins `{path}`"))
}

/// `N7` — the needles are built **at runtime** from their parts, so this cell's
/// own source text can never satisfy a needle it plants.
fn settings_needle(parts: &[&str]) -> String {
    parts.concat()
}

/// The settings record's accessors and types — the names `WCS-4`/`INV-9` say no
/// document or fact path may know.
fn settings_names() -> Vec<String> {
    vec![
        settings_needle(&["Wiki", "Setting"]),
        settings_needle(&["New", "Setting"]),
        settings_needle(&["Settings", "Page"]),
        settings_needle(&["Settings", "Counts"]),
        settings_needle(&["Settings", "Integrity"]),
        settings_needle(&["Settings", "Write", "Outcome"]),
        settings_needle(&["Settings", "Method"]),
        settings_needle(&["Settings", "Request", "Args"]),
        settings_needle(&["declare", "_wiki", "_setting"]),
        settings_needle(&["retire", "_wiki", "_setting"]),
        settings_needle(&["list", "_wiki", "_settings"]),
        settings_needle(&["duplicate", "_member", "_in", "_settings"]),
        settings_needle(&["SETTINGS", "_MAX", "_LIVE"]),
        settings_needle(&["SETTINGS", "_MAX", "_CANONICAL", "_BYTES"]),
        settings_needle(&["settings", "_canonical"]),
        settings_needle(&["settings", "_content", "_hash"]),
    ]
}

/// Blank the characters of every **full-line comment**, keeping each line's byte
/// length and its newline, so a match offset is the same byte offset in the raw
/// text. (The `a2_override_routes` `P-TP-9` idiom: a doc comment naming a type is
/// prose *about* the record, not a site that reaches it.)
fn blank_comments(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = bytes.to_vec();
    let mut line_start = 0usize;
    let mut inside_use_item = false;
    while line_start <= bytes.len() {
        let line_end = bytes[line_start..]
            .iter()
            .position(|b| *b == b'\n')
            .map(|offset| line_start + offset)
            .unwrap_or(bytes.len());
        let line = &src[line_start..line_end];
        let trimmed = line.trim_start();
        // A `use` item is tracked so [`without_use_items`] can blank it; this
        // pass only ever blanks comments.
        if trimmed.starts_with("use ") || trimmed.starts_with("pub use ") {
            inside_use_item = !trimmed.ends_with(';');
        } else if inside_use_item && trimmed.ends_with(';') {
            inside_use_item = false;
        }
        if trimmed.starts_with("//") {
            for byte in &mut out[line_start..line_end] {
                *byte = b' ';
            }
        }
        if line_end == bytes.len() {
            break;
        }
        line_start = line_end + 1;
    }
    String::from_utf8(out).expect("blanking ASCII comments keeps the text UTF-8")
}

/// [`blank_comments`] and then blank the `use`/`pub use` items too: an import is
/// a name's *availability*, not a site that reaches the record.
fn without_use_items(src: &str) -> String {
    let masked = blank_comments(src);
    let bytes = masked.as_bytes();
    let mut out = bytes.to_vec();
    let mut line_start = 0usize;
    let mut inside_use_item = false;
    while line_start <= bytes.len() {
        let line_end = bytes[line_start..]
            .iter()
            .position(|b| *b == b'\n')
            .map(|offset| line_start + offset)
            .unwrap_or(bytes.len());
        let line = &masked[line_start..line_end];
        let trimmed = line.trim_start();
        let opens = trimmed.starts_with("use ") || trimmed.starts_with("pub use ");
        if opens {
            inside_use_item = !trimmed.ends_with(';');
        } else if inside_use_item && trimmed.ends_with(';') {
            inside_use_item = false;
        }
        if opens || inside_use_item {
            for byte in &mut out[line_start..line_end] {
                *byte = b' ';
            }
        }
        if line_end == bytes.len() {
            break;
        }
        line_start = line_end + 1;
    }
    String::from_utf8(out).expect("blanking ASCII `use` items keeps the text UTF-8")
}

/// The byte span of the brace-balanced item whose header is `header`, found from
/// the header itself so no line number is hard-coded.
fn item_span(src: &str, header: &str) -> (usize, usize) {
    let at = src
        .find(header)
        .unwrap_or_else(|| panic!("the source carries `{header}`"));
    let bytes = src.as_bytes();
    let mut depth = 0i32;
    let mut seen_open = false;
    let mut i = at;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            depth += 1;
            seen_open = true;
        } else if bytes[i] == b'}' {
            depth -= 1;
            if seen_open && depth == 0 {
                return (at, i);
            }
        }
        i += 1;
    }
    panic!("`{header}` has no balanced body");
}

/// **R-5 / `WCS-4` items 5–6 / `INV-9`, the T-12(ii) half — the source census.**
/// The settings accessors and types are named **only** by their own module, the
/// wire module, the two re-export modules, the port passthrough, the store block,
/// the three handlers and the registry rows. No document path (`src/wire/crud.rs`,
/// `src/store/mod.rs`), fact path (`src/facts/mod.rs`, `src/relate/wire.rs`) or
/// any other module names them: a setting is not a document field, not a fact
/// field and not a graph artifact.
#[test]
fn r5_the_settings_types_are_named_only_by_the_surfaces_that_own_them() {
    let cell = "r5_the_settings_types_are_named_only_by_the_surfaces_that_own_them";
    let needles = settings_names();

    // (1) The file-set census: exactly these eight files name the record, and the
    // thirty others name none of it. The expectation is an EQUALITY, so a new
    // naming site anywhere in `src/` fails here rather than passing unseen.
    let mut naming_files: Vec<&str> = Vec::new();
    for (path, src) in SRC_TREE {
        let code = blank_comments(src);
        if needles.iter().any(|needle| code.contains(needle.as_str())) {
            naming_files.push(path);
        }
    }
    naming_files.sort_unstable();
    let mut expected = vec![
        "src/bin/gnosis_server.rs", // the three handlers (+ their support region)
        "src/relate/mod.rs",        // the re-export
        "src/relate/port.rs",       // the port passthrough
        "src/relate/settings.rs",   // the record module itself
        "src/relate/store.rs",      // the store block
        "src/server.rs",            // the registry rows
        "src/wire/mod.rs",          // the re-export
        "src/wire/settings.rs",     // the wire codec
    ];
    expected.sort_unstable();
    assert_eq!(
        naming_files, expected,
        "{cell}: R-5/WCS-4 — a setting is named only by the surface that owns it. A file outside \
         this set naming a settings accessor or type is a document/fact/graph path reaching a \
         record the engine keeps opaque (INV-9)"
    );

    // (2) The document and fact paths, named explicitly, so a regression's failure
    // message reads as the rule it breaks.
    for path in [
        "src/wire/crud.rs",       // the document codec
        "src/wire/graph.rs",      // the document graph codec
        "src/store/mod.rs",       // the document store types
        "src/facts/mod.rs",       // the fact model
        "src/relate/wire.rs",     // the graph/fact wire types
        "src/ontology.rs",        // the ontology surface
        "src/consistency/mod.rs", // the consistency engine
    ] {
        let code = blank_comments(src_of(path, cell));
        for needle in &needles {
            assert!(
                !code.contains(needle.as_str()),
                "{cell}: WCS-4/INV-9 — `{path}` must not name `{needle}`: a setting is not a \
                 document field, a fact field or a graph artifact"
            );
        }
    }

    // (3) Within the two large files the SITES are bounded, not just the files.
    // `src/bin/gnosis_server.rs`: the settings support region (which contains the
    // three handlers) and the router's rows — nothing else. A settings accessor
    // read by a document, fact or ontology handler fails here.
    let bin = without_use_items(src_of("src/bin/gnosis_server.rs", cell));
    let region_start = bin
        .find("fn settings_engine_error_response(")
        .expect("the settings support region's first item");
    let region_end = bin.find("fn router(").expect("the live router");
    let (router_start, router_end) = item_span(&bin, "fn router(");
    assert!(
        region_start < region_end,
        "{cell}: the settings support region sits before the live router"
    );
    for needle in &needles {
        for (at, _) in bin.match_indices(needle.as_str()) {
            let in_region = at >= region_start && at < region_end;
            let in_router = at >= router_start && at <= router_end;
            assert!(
                in_region || in_router,
                "{cell}: WCS-4/INV-9 — `src/bin/gnosis_server.rs` names `{needle}` outside the \
                 settings region and the router rows (offset {at}): a document or fact handler is \
                 reaching the settings record"
            );
        }
    }

    // `src/relate/store.rs`: the settings store block only.
    let store = without_use_items(src_of("src/relate/store.rs", cell));
    let block_start = store
        .find("fn setting_rows_on(")
        .expect("the settings store block's first item");
    let block_end = store
        .find("enum ShouldRulePlan")
        .expect("the block's successor");
    assert!(
        block_start < block_end,
        "{cell}: the settings store block sits before the rule plans"
    );
    for needle in &needles {
        for (at, _) in store.match_indices(needle.as_str()) {
            assert!(
                at >= block_start && at < block_end,
                "{cell}: WCS-4/INV-9 — `src/relate/store.rs` names `{needle}` outside the settings \
                 store block (offset {at}): a document or fact path is reaching the record"
            );
        }
    }

    // `src/server.rs`: the registry rows only — `route_bijection()`'s three
    // handler names, which is what makes the routes enumerable.
    let registry = without_use_items(src_of("src/server.rs", cell));
    let (registry_start, registry_end) = item_span(&registry, "fn route_bijection(");
    for needle in &needles {
        for (at, _) in registry.match_indices(needle.as_str()) {
            assert!(
                at >= registry_start && at <= registry_end,
                "{cell}: WCS-4 — `src/server.rs` names `{needle}` outside `route_bijection()` \
                 (offset {at}): the settings record's only business there is its three registry \
                 rows"
            );
        }
    }

    // (4) The positive half, so the census cannot pass by the record being absent:
    // each owning surface names at least one of the needles, and the three
    // registry rows name their three handlers.
    for (path, parts) in [
        ("src/relate/settings.rs", &["Wiki", "Setting"][..]),
        ("src/wire/settings.rs", &["Settings", "Method"][..]),
        ("src/relate/port.rs", &["declare", "_wiki", "_setting"][..]),
        ("src/relate/store.rs", &["list", "_wiki", "_settings"][..]),
        (
            "src/server.rs",
            &["retire", "_wiki", "_setting", "_handler"][..],
        ),
    ] {
        let needle = settings_needle(parts);
        assert!(
            blank_comments(src_of(path, cell)).contains(needle.as_str()),
            "{cell}: the surface that owns the record names `{needle}`"
        );
    }
}
