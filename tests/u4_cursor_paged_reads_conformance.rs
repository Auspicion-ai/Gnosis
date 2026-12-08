//! §7.2 **U4 — the change cursor, the `GET /changes` feed and the paged
//! wiki-scoped reads** — integration / conformance layer
//! (`tests/u4_cursor_paged_reads_conformance.rs`).
//!
//! TestWriter-derived **from the contract alone**
//! (`docs/specs/u4-cursor-paged-reads.md` — §2 the pinned API surface, §3 the
//! semantics, §4 the same-unit obligations, §5 the typed register, §6 the
//! valid/happy + fail states). No `src/` implementation of this unit exists
//! (there is no cursor accessor, no `/changes` route, no paged read route), so
//! this suite is **RED by construction**: the lib-level tests are a
//! missing-symbol compile failure and the route-level tests fail against the
//! landed server (missing routes ⇒ 404).
//!
//! ## State machine (the coverage map — §6's tables)
//!
//! ### §6.3 the accessor + the journal extension (lib level)
//!
//! | # | state | test |
//! | --- | --- | --- |
//! | L1 | fresh store ⇒ `change_cursor() == "0"` | `u4_accessor_fresh_store_cursor_is_zero` |
//! | L2 | `k` commits ⇒ `"k"`, `+1` per entry, never decreasing | `u4_accessor_steps_by_exactly_one_per_commit` |
//! | L3 | repeated reads are equal (no clock / process identity) | `u4_accessor_repeated_reads_are_equal` |
//! | L4 | the value equals `epoch()`'s rendering at the same instant | `u4_accessor_equals_epoch_rendering_at_the_same_instant` |
//! | L5 | `retention_floor() == 0` on every in-memory store | `u4_accessor_retention_floor_is_zero_on_in_memory_store` |
//! | L6 | step-1 holds **inside** the retained window `(floor, head]` | `u4_accessor_step_one_holds_inside_the_retained_window` |
//! | L7 | `journal_entries_after(seq)` ⇒ entries with `seq > seq`, ascending | `u4_accessor_journal_entries_after_is_strictly_after_and_ascending` |
//! | L8 | empty for `seq >= head` | `u4_accessor_journal_entries_after_is_empty_at_or_past_head` |
//! | L9 | the accessor is TOTAL (an out-of-window cursor is not an accessor error) | `u4_accessor_is_total_even_past_the_head` |
//!
//! ### §6.3 / §2.1 the FLOOR SEAM (test-only, in-process — U4 RED-STAGE AMENDMENT, 2026-09-22, G1 LANDED)
//!
//! | # | state | test |
//! | --- | --- | --- |
//! | S1 | `retention_floor_advance(input)` ⇒ `max(current, min(input, epoch()))`, monotone, clamped to the head, returning the effective floor | `u4_floor_seam_advance_is_monotonic_and_clamped_to_the_head` |
//! | S2 | the seam moves **no** journal entry (`epoch()`/`journal_len()` unchanged) | `u4_floor_seam_advance_moves_no_journal_entry` |
//! | S3 | a raise at/below the current floor is a **no-op**; `LegacyStore::new()`/`LegacyStore::default()` start at floor `0` | `u4_floor_seam_default_and_no_op_raises` |
//! | S4 | the case observable: `cursor_retention(token) == classify_cursor(token, floor)` at every `(token, floor)` | `u4_cursor_retention_is_the_pure_discriminator_at_every_floor` |
//!
//! ### §3.2 the three cursor cases + the pinned parse rule (route + lib level)
//!
//! | # | state | test |
//! | --- | --- | --- |
//! | C0 | the token grammar: `"0"` or a canonical `u64` decimal reaches (i)/(ii); **every other token ⇒ (iii)** | `u4_token_grammar_is_total_in_its_own_corpus` |
//! | C1 | case (i) — a live resume token (`> floor`) is a valid resume position | `u4_case_i_live_resume_token_resumes_the_walk` |
//! | C2 | case (i) — a token **ahead** of head is comparable, never a refusal | `u4_case_i_ahead_of_head_token_is_never_refused` |
//! | C3 | case (iii) — non-decimal / unparseable tokens ⇒ the **first page**, never the refusal | `u4_case_iii_uninterpretable_tokens_yield_the_first_page` |
//! | C4 | case (iii) — a foreign/different-store token ⇒ the first page | `u4_case_iii_foreign_and_oversized_tokens_yield_the_first_page` |
//! | C5 | the carve-out — `"0"` at `floor == 0` is **ANSWERED** | `u4_carve_out_zero_on_a_fresh_store_is_answered` |
//! | C6 | case (ii) — `cursor <= floor` (`floor > 0`) ⇒ the pinned refusal (`cursor == floor` and `cursor < floor`) | `u4_case_ii_trimmed_cursor_is_refused_at_the_seam` |
//! | C7 | no case-(iii) token yields the refusal (exhaustive discriminator) | `u4_case_iii_never_yields_the_refusal` |
//! | C8 | the **pre-head feed refusal** is engine state — the refused token is never an ANSWERED class, so no `cursor` frame is written | `u4_pre_head_feed_refusal_is_engine_state` |
//! | C9 | the **negative control** — `cursor == floor + 1` (`floor > 0`) ⇒ `Ahead`, never refused | `u4_negative_control_cursor_at_floor_plus_one_is_ahead` |
//!
//! ### §6.2 the paged reads (route level, both routes)
//!
//! | # | state | test |
//! | --- | --- | --- |
//! | P1 | happy — the pinned page shape + bounds metadata | `u4_page_shape_is_the_pinned_six_field_object` |
//! | P2 | `page`/`page_size` are the **effective** values | `u4_page_echoes_the_effective_page_and_page_size` |
//! | P3 | `cursor` is the resume token `"<watermark>:<page + 1>"` | `u4_resume_token_is_watermark_colon_next_page` |
//! | P4 | deterministic order for a quiescent store (two reads agree) | `u4_quiescent_store_order_is_stable_across_two_reads` |
//! | P5 | empty wiki ⇒ 200, `items: []`, `total: 0` | `u4_empty_wiki_is_200_with_empty_items_and_zero_total` |
//! | P6 | beyond the last page ⇒ 200, `items: []`, correct `total` | `u4_beyond_the_last_page_is_empty_items_with_the_correct_total` |
//! | P7 | defaults `page = 1`, `page_size = 20` | `u4_defaults_are_page_1_and_page_size_20` |
//! | P8 | `page_size == 100` (the boundary) is allowed | `u4_boundary_page_size_100_is_allowed` |
//! | P9 | per-page coherence watermark on every page | `u4_every_page_carries_a_watermark_consistent_with_the_store` |
//!
//! ### §6.2 the fail states
//!
//! | # | fail-state | test |
//! | --- | --- | --- |
//! | F1 | `page_size` outside `1..=100` ⇒ 400 + the pinned message | `u4_over_cap_page_size_is_the_pinned_validation_error` |
//! | F2 | `page < 1` ⇒ 400 + the pinned message | `u4_page_below_one_is_the_pinned_validation_error` |
//! | F3 | both routes render the **same** bounds outcome | `u4_bounds_outcome_is_identical_on_both_routes` |
//! | F4 | unknown wiki ⇒ 404 `wiki_not_found` (FS-2) | `u4_unknown_wiki_is_404_wiki_not_found` |
//! | F5 | over-cap **truncation is forbidden** (the boundary is the error, never a 100-row page) | `u4_over_cap_never_truncates_to_the_cap` |
//! | F6 | an unknown query param is **ignored**, never a 400 | `u4_unknown_query_params_are_ignored` |
//!
//! ### §6.1 the `GET /changes` feed
//!
//! | # | state | test |
//! | --- | --- | --- |
//! | H1 | 200 + `text/event-stream` **exactly** (no `charset`) | `u4_changes_media_type_is_exactly_text_event_stream` |
//! | H2 | frame 1 is the `cursor` frame, before any `change` frame | `u4_changes_is_cursor_first_on_every_connection` |
//! | H3 | exactly one `change` frame per committed journal entry, in commit order | `u4_changes_emits_one_frame_per_committed_entry` |
//! | H4 | change frames carry the **exact** camelCase key set + a closed-set `kind` | `u4_change_frames_carry_the_exact_field_set` |
//! | H5 | `edgeIds` items are the six-term canonical JSON array (§3.7) | `u4_change_frames_edge_ids_are_the_six_term_json_array` |
//! | H6 | a cold start on a **not-READY** store still yields the `cursor` frame (no READY gate) | `u4_changes_has_no_ready_gate` |
//! | H7 | an unknown query param is ignored (no replay/backfill form appears) | `u4_changes_ignores_unknown_query_params` |
//!
//! ### §3.6 the change-frame codec (lib level)
//!
//! | # | state | test |
//! | --- | --- | --- |
//! | D1 | a `cursor` frame decodes to the `Cursor` variant | `u4_decode_change_event_cursor_frame_round_trips` |
//! | D2 | a `change` frame decodes/round-trips **element-wise** | `u4_decode_change_event_change_frame_round_trips` |
//! | D3 | a label/type mismatch ⇒ `EventTypeMismatch` | `u4_decode_change_event_event_type_mismatch` |
//! | D4 | malformed JSON ⇒ `InvalidJson` | `u4_decode_change_event_malformed_json` |
//! | D5 | a `result`/`done`/`error` frame is **never** `Ok` | `u4_decode_change_event_never_accepts_a_ragchunk_frame` |
//! | D6 | a violating field set is **never** `Ok` (no additive/missing key) | `u4_decode_change_event_rejects_an_inexact_field_set` |
//! | D7 | `wikiId` nullability is `Option`-shaped (null-preserving round-trip) | `u4_decode_change_event_null_wiki_id_is_preserved` |
//! | D8 | `decode_event` (the `RagChunk` decoder) rejects the change family | `u4_ragchunk_decoder_rejects_the_change_family` |
//!
//! ### §3.7 / §4 the identity + same-unit obligations
//!
//! | # | state | test |
//! | --- | --- | --- |
//! | I1 | an `edgeId` is the canonical six-term array (term order fixed, `relationType` the only nullable term) | `u4_change_frames_edge_ids_are_the_six_term_json_array` |
//! | I2 | the identity encoding is JSON, not a delimited flat string (a delimiter-bearing id cannot collide) | `u4_edge_identity_encoding_is_json_not_delimited` |
//! | I3 | the refusal's `resync_required` is **not** a §11 code (E11) | `u4_resync_required_is_not_a_section11_code` |
//! | I4 | the route table grew by exactly the three pinned rows | `u4_route_table_has_the_17_rows_pinned_by_the_contract` |
//! | I5 | no refused route/form appeared (`/snapshot`, `stale_revision`, …) | `u4_no_refused_route_or_form_appears` |
//!
//! ## Gaps (reported to the supervisor — each is a contract finding)
//!
//! **G1 — the store-side floor seam (RED-STAGE FINDING, now LANDED).** The RED
//! stage reported that §3.2/§6.2/**`P-IM-29`** require the case (ii) branch
//! (`cursor <= floor`, `floor > 0`) to be asserted "against a test-supplied floor
//! at the store seam (never an ambient env var)" (§9 item 5) and that §5.4's
//! `P-IM-26` corpus names "a **test-supplied** advance of the floor at the store
//! seam", while **no §2 signature pinned how a test supplies that floor** — so
//! case (ii), §3.9's pre-head feed refusal and `P-IM-26`'s floor dimension were
//! **not executable in-process**. **The contract was amended** (`U4 RED-STAGE
//! AMENDMENT, 2026-09-22`; §8C records the four gaps as **G1–G4**) and §2.1 now
//! pins the seam: `LegacyStore::retention_floor_advance`, `LegacyStore::cursor_retention`, the
//! closed `CursorRetention` enum and the pure `classify_cursor` — `#[doc(hidden)]
//! pub`, always compiled, **never** gated behind `u4-pending-impl`, re-exported at
//! the crate root. **The floor-dependent states are therefore authored as LIVE
//! assertions below** (S1–S4, C5–C9); no behaviour is invented.
//!
//! **The RESIDUAL of the seam, disclosed (§2.1's last bullet) and NOT skipped
//! silently.** The seam makes the **classification** in-process, so the case (ii)
//! outcome is asserted here through `cursor_retention`/`classify_cursor`. The
//! case (ii) **HTTP bytes** (`400`, `application/json` exactly, the key set
//! `code`/`message`, `code == "resync_required"`) — and the placement clause that
//! a refused connection emits **no `cursor` frame** — are asserted **wherever a
//! refused cursor can be presented to a route**, and through this bin they
//! **cannot** be: the bin's `router(store: Arc<LegacyStore>)` is `[[bin]]`-private
//! (`src/bin/gnosis_server.rs:291`) and `spawn_server()` boots a store that builds
//! its **own** `LegacyStore::new()`, whose floor is `0` and where **no refused token
//! exists** (`"0"` is ANSWERED there, §3.2's carve-out). §4.4 item 11 forbids the
//! seam from becoming a route surface and §2.1 pins no route-owned seam, so the
//! byte-level case (ii) instance is **out of scope here** and parked with `R-L8`
//! on **D-D1** (its park reason is narrowed to the live-bin/durable halves in
//! §3.6 of the battery, per §8C). **§3.9's free-detail `message` is never
//! asserted verbatim anywhere (G4).**
//!
//! **G2 — the store-side paged-read accessor (RED-STAGE FINDING, now LANDED).**
//! §2.2 pins the two route rows, the page JSON shape and the request params, and
//! §0.3's *"U4's new read routes + their store accessor"* clause left the
//! accessor's existence open. **The amendment's pinned answer: there is NO
//! store-side paged-read accessor** (§2.2's paragraph; §4.4 item 12) — the paged
//! reads are **route-only**. The paged states are therefore asserted through the
//! **pinned route rows**, never by calling an invented lib symbol (unchanged by
//! this pass; `P-IM-27`/`P-IM-28` stay route-observable).
//!
//! **G3 — `decode_change_event`'s module path (RED-STAGE FINDING, now LANDED).**
//! §2.3 now pins the path the RED stage already used: `gnosis::wire::sse`
//! (`src/wire/sse.rs`, beside `decode_event`). The import below is the pinned one;
//! **whether the crate root additionally re-exports the pair is deliberately NOT
//! asserted** (§2.3).
//!
//! **G4 — the refusal's `message` (RED-STAGE FINDING, now LANDED).** §3.9 now
//! classifies it explicitly: **free renderer detail text, NOT asserted verbatim**
//! — at most its presence and its being a JSON string. No test in this file
//! asserts its text, emptiness or length.
//!
//! **Remaining finding, reported (not a skip):** `P-IM-30`'s REPEAT instance (a
//! recovery re-presenting a served `seq`) and its *"advanced floor"* feed instance
//! stay non-executable in-process — the amendment pinned a **store** seam, not a
//! recovery seam, and no route accepts a caller-supplied `Arc<LegacyStore>` (§2.1's
//! residual). Both are counted in `tests/props_u4.rs`, never dropped silently.
//!
//! **Remaining finding, reported (a possible internal tension, NOT re-adjudicated
//! here).** §3.2's case (iii) input cell and §6.2's case-(iii) row list *"a
//! page-token-shaped string on the cursor path"* (`"1:2"`) as a token that yields
//! **no decimal `seq`** ⇒ the first page, while §2.2/§3.5 make a page response's
//! own `cursor` (`"<watermark>:<page>"`) **the** resume token a consumer sends as
//! the next request's `cursor`, and §3.3 item 3 pins a walk that is *"either
//! continued at the same watermark or restarted at a fresh one"*. The two readings
//! agree whenever the token's watermark differs from the freshly-read watermark
//! (the torn case ⇒ the first page — the instance every test below uses) and could
//! diverge only for a page token whose watermark **equals** the freshly-read
//! watermark. **No new assertion in this file decides that case**: the
//! classification half asserts the §2.1/§3.2 parse rule (a page token is
//! `FirstPage`), and the route instances are built so that both readings coincide.
//! This is reported to the supervisor rather than reconciled or invented — it is
//! **pre-existing contract text**, untouched by the RED-stage amendment, and it is
//! not on this pass's target scope (the floor seam).
//!
//! ## Hermeticity
//!
//! Every test spawns its own `gnosis-server` on an ephemeral loopback port with
//! the provider env forms **removed** (the U3/e2e `H4` discipline), so no test
//! depends on ambient state and none reaches the network beyond `127.0.0.1`.

// ---------------------------------------------------------------------------
// RED-STAGE GATE — REMOVED (U4 GREEN STAGE; `Cargo.toml`'s `u4-pending-impl`)
// ---------------------------------------------------------------------------
//
// U4's code has landed, so this target runs in the default `cargo test`. The
// dated record of the gate's attribute, kept verbatim (never deleted):
//
//     #![cfg(feature = "u4-pending-impl")]
//
// It kept `cargo clippy --all-targets` and `cargo build` honest while the unit
// was red, WITHOUT a `src/` stub (a stub would fake the very surface the red set
// falsifies). Run the (now default) set with:
//
//     cargo test --test u4_cursor_paged_reads_conformance -- --test-threads=1

use std::io::BufRead;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use gnosis::wire::crud::{
    decode_crud_response, encode_crud_request, CrudMethod, CrudRequestArgs, CrudResult,
};
use gnosis::wire::decode::DecodeError;
use gnosis::wire::envelope::Envelope;
// The change-family codec's home. §2.3 **pins** the module path (U4 RED-STAGE
// AMENDMENT, 2026-09-22 — G3 LANDED): the change family is the F2 §4.4/§4.7
// single-event SSE frame codec's **second family**, so it lives beside
// `encode_event`/`decode_event` in `wire::sse`. The crate-root re-export is the
// Implementer's choice and is **not** asserted (§2.3).
use gnosis::wire::sse::{decode_change_event, ChangeEvent};
// §2.1's floor seam (U4 RED-STAGE AMENDMENT, 2026-09-22 — G1 LANDED): the two
// seam items are `#[doc(hidden)] pub` on `LegacyStore` (always compiled, never
// feature-gated), and the closed `CursorRetention` enum + the pure
// `classify_cursor` are re-exported at the crate root (the `boot_wiring` F11
// lib-visible-seam precedent).
use gnosis::{
    classify_cursor, route_bijection, CreateDocumentRequest, CursorRetention, DocumentId, Edge,
    EdgeKind, Graph, LegacyStore, Node, NodeId, NodeKind, RagStore, UpdateDocumentRequest, WikiId,
};

// ---------------------------------------------------------------------------
// Server harness (the e2e spawner, provider-free and hermetic).
// ---------------------------------------------------------------------------

/// The compiled `gnosis-server` binary (Cargo sets this for integration tests).
const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");

/// Reserve a free loopback port, then release it so the server can bind it.
fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

// ---------------------------------------------------------------------------
// §AUTH (`docs/specs/engine-transport-auth-spec.md` §3.3/§4.6, §6.2 row 12) —
// the spawn-channel hand-over: the boot writes ONE labelled line on the child's
// **stdout** before the port answers, and every non-exempt request must present
// it as `Authorization: Bearer <token>`. `GET /engine/status` is the ONE exempt
// route, so the readiness poll below needs no token.
// ---------------------------------------------------------------------------

/// §7.3 — the hand-over frame's fixed prefix; the token is the line's only
/// variable part, read as OPAQUE data (never trimmed, decoded or re-encoded).
const AUTH_FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// The tokens this process has read, keyed by the spawn's base URL — so a test
/// that spawns two servers keeps two distinct secrets.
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

/// A client that presents the boot's token on EVERY request. A request-level
/// header still wins over this default, so a probe that must send none (or a
/// wrong one) uses a plain client instead.
#[allow(dead_code)]
fn authed_client(base: &str) -> reqwest::Client {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(&format!("Bearer {}", token_for(base)))
            .expect("the frame's token is a valid header value"),
    );
    reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .expect("build the transport client")
}

/// Kill the server child on drop.
struct ServerGuard(Child);
impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Spawn a `gnosis-server` with **no** provider configured (hermetic: the two
/// provider env forms are removed, so a not-READY boot is deterministic) and
/// wait until `GET /engine/status` answers.
async fn spawn_server() -> (ServerGuard, String) {
    let port = free_port();
    #[allow(clippy::zombie_processes)]
    let mut child = Command::new(SERVER_BIN)
        .arg("--port")
        .arg(port.to_string())
        .env_remove("GNOSIS_SERVER_OLLAMA_URL")
        .env_remove("GNOSIS_SERVER_OLLAMA_MODEL")
        // §5.1 item 6 (hermeticity — D-D1's same-unit obligation): the fifth
        // configuration read is stripped in every spawned-server helper, so a
        // machine with `GNOSIS_SERVER_STORE_PATH` set cannot make this suite's
        // server boot durable against a real path.
        .env_remove("GNOSIS_SERVER_STORE_PATH")
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn gnosis-server");
    let token = read_hand_over_line(&mut child);
    let guard = ServerGuard(child);
    let base = format!("http://127.0.0.1:{port}");
    register_token(&base, &token);
    let client = authed_client(&base);
    for _ in 0..100 {
        if let Ok(resp) = client
            .get(format!("{base}/engine/status"))
            .timeout(Duration::from_millis(200))
            .send()
            .await
        {
            if resp.status().is_success() {
                return (guard, base);
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("gnosis-server did not become ready on {base}");
}

/// A seeded wiki (+ one document) on a live server.
struct Seeded {
    client: reqwest::Client,
    base: String,
    wiki_id: String,
    document_id: String,
}

fn wid(id: &str) -> WikiId {
    WikiId(id.to_string())
}

/// Create a wiki via `POST /wikis` and return its id.
async fn create_wiki(client: &reqwest::Client, base: &str) -> String {
    let env = encode_crud_request(
        CrudMethod::CreateWiki,
        CrudRequestArgs::CreateWiki {
            caller: "user:alice".to_string(),
            name: "U4 Wiki".to_string(),
        },
    );
    let resp = client
        .post(format!("{base}/wikis"))
        .json(&env)
        .send()
        .await
        .expect("POST /wikis");
    assert_eq!(resp.status().as_u16(), 200, "createWiki must be 200");
    let text = resp.text().await.expect("createWiki body");
    let resp_env = Envelope::from_json(&text).expect("createWiki envelope");
    match decode_crud_response(&resp_env).expect("createWiki decodes") {
        CrudResult::Wiki(w) => w.wiki_id.0,
        other => panic!("expected Wiki, got {other:?}"),
    }
}

/// Create a document in `wiki_id` and return its id.
async fn create_doc_in_wiki(client: &reqwest::Client, base: &str, wiki_id: &str) -> String {
    let env = encode_crud_request(
        CrudMethod::CreateDocument,
        CrudRequestArgs::CreateDocument {
            caller: "user:alice".to_string(),
            wiki_id: wid(wiki_id),
            body: CreateDocumentRequest {
                title: "U4 Doc".to_string(),
                tags: Some(vec!["u4".to_string()]),
                author: Some("alice".to_string()),
            },
        },
    );
    let resp = client
        .post(format!("{base}/documents"))
        .json(&env)
        .send()
        .await
        .expect("POST /documents");
    assert_eq!(resp.status().as_u16(), 200, "createDocument must be 200");
    let text = resp.text().await.expect("create body");
    let resp_env = Envelope::from_json(&text).expect("create envelope");
    match decode_crud_response(&resp_env).expect("create decodes") {
        CrudResult::Document(d) => d.document_id.0,
        other => panic!("expected Document, got {other:?}"),
    }
}

/// Give `document_id` a graph carrying **real** structural edges, through the
/// landed `updateDocument` route (`POST /documents/:id/update`) — the
/// **contract-legal** way to make an append site report `edgeIds` (see
/// `u4_change_frames_edge_ids_are_the_six_term_json_array`).
///
/// **Why this is needed, stated in terms (§2.2/§3.7/§3.8 — never a fabrication).**
/// `create_document` lands the frozen edge-free `Graph { nodes: [], edges: [] }`
/// (`src/store/mod.rs`'s `create_document`), so the seeded create path has **no**
/// edge to report and its `edgeIds` is **legitimately empty** — §2.2 says the
/// field is *"possibly empty"* and neither §3.6 nor §3.7 requires non-emptiness.
/// This helper does **not** invent an edge into a frozen shape and does **not**
/// mutate a frozen response: it drives the **already-landed** mutating route
/// (`update_document`, a pinned P1a endpoint, `ENGINE_ENDPOINTS` unchanged) with
/// a graph satisfying `valid_provident_graph`'s *"exactly one doc-head and one
/// doc-end"* rule, so that update's own `AppendScope::of_graph` journals **its**
/// edges and the feed's `edgeIds` carries them (`src/store/mod.rs`'s
/// `append_journal("update_document", …)`).
///
/// Four distinct edges, chosen so the identity's **nullable** term is exercised on
/// both sides: the two mandatory structural edges (`DocHead`, `DocEnd`), a
/// `DocChild`, and a `Relation` edge whose `relationType` is `Some(…)` — §3.7:
/// *"`relationType` is `null` for every kind except `Relation`"*.
async fn drive_document_edges(client: &reqwest::Client, base: &str, doc: &str, wiki_id: &str) {
    let doc_id = DocumentId(doc.to_string());
    let n1 = NodeId("n1".to_string());
    let n2 = NodeId("n2".to_string());
    let graph = Graph {
        nodes: vec![
            Node {
                document_id: doc_id.clone(),
                node_id: n1.clone(),
                kind: NodeKind::Content,
                value: Some("first".to_string()),
                fact_key: None,
                target: None,
            },
            Node {
                document_id: doc_id.clone(),
                node_id: n2.clone(),
                kind: NodeKind::Content,
                value: Some("second".to_string()),
                fact_key: None,
                target: None,
            },
        ],
        edges: vec![
            Edge {
                source: (doc_id.clone(), NodeId("ROOT".to_string())),
                target: (doc_id.clone(), n1.clone()),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (doc_id.clone(), n1.clone()),
                target: (doc_id.clone(), n2.clone()),
                kind: EdgeKind::DocChild,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (doc_id.clone(), n2.clone()),
                target: (doc_id.clone(), n1.clone()),
                kind: EdgeKind::Relation,
                state: None,
                cross_wiki: false,
                relation_type: Some("supports".to_string()),
            },
            Edge {
                source: (doc_id.clone(), n2.clone()),
                target: (doc_id.clone(), NodeId("END".to_string())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    };
    let env = encode_crud_request(
        CrudMethod::UpdateDocument,
        CrudRequestArgs::UpdateDocument {
            caller: "user:alice".to_string(),
            document_id: doc_id,
            body: UpdateDocumentRequest {
                // A freshly created document is at revision 0 (P1a §9).
                base_revision: 0,
                graph,
                title: Some("U4 Doc (with edges)".to_string()),
                tags: None,
            },
        },
    );
    let resp = client
        .post(format!("{base}/documents/{doc}/update"))
        .json(&env)
        .send()
        .await
        .expect("POST /documents/:id/update");
    assert_eq!(
        resp.status().as_u16(),
        200,
        "the landed updateDocument route must commit the graph (wiki {wiki_id})"
    );
}

/// Spawn a server, a wiki and one document in it.
async fn seeded_server() -> (ServerGuard, Seeded) {
    let (guard, base) = spawn_server().await;
    let client = authed_client(&base);
    let wiki_id = create_wiki(&client, &base).await;
    let document_id = create_doc_in_wiki(&client, &base, &wiki_id).await;
    (
        guard,
        Seeded {
            client,
            base,
            wiki_id,
            document_id,
        },
    )
}

/// Spawn a server and an **empty** wiki (no document).
async fn empty_wiki_server() -> (ServerGuard, Seeded) {
    let (guard, base) = spawn_server().await;
    let client = authed_client(&base);
    let wiki_id = create_wiki(&client, &base).await;
    (
        guard,
        Seeded {
            client,
            base,
            wiki_id,
            document_id: String::new(),
        },
    )
}

/// Fetch a paged read and return `(status, body JSON)`.
async fn read_page(s: &Seeded, kind: &str, wiki_id: &str, query: &str) -> (u16, serde_json::Value) {
    let url = if query.is_empty() {
        format!("{}/wikis/{}/{}", s.base, wiki_id, kind)
    } else {
        format!("{}/wikis/{}/{}?{}", s.base, wiki_id, kind, query)
    };
    let resp = s.client.get(url).send().await.expect("paged read");
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("paged read body");
    let json: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("paged read body must be JSON ({e}): {text}"));
    (status, json)
}

/// The two U4 paged routes' `kind` path segments.
const PAGE_KINDS: [&str; 2] = ["nodes", "edges"];

/// A page response's `watermark` as a `u64`.
fn paged_watermark(body: &serde_json::Value) -> u64 {
    body["watermark"]
        .as_str()
        .unwrap_or_else(|| panic!("watermark must be a JSON string: {body}"))
        .parse::<u64>()
        .unwrap_or_else(|e| panic!("watermark must be a decimal u64 string: {e}"))
}

/// A page response's `cursor` split into `(watermark, next_page)` under §3.5's
/// pinned `"<watermark>:<page>"` encoding.
fn resume_token(body: &serde_json::Value) -> (String, u64) {
    let token = body["cursor"]
        .as_str()
        .unwrap_or_else(|| panic!("cursor must be a JSON string: {body}"));
    let parts: Vec<&str> = token.split(':').collect();
    assert_eq!(
        parts.len(),
        2,
        "the resume token is '<watermark>:<page>' with exactly ONE colon: {token:?}"
    );
    assert!(
        !parts[0].is_empty() && !parts[1].is_empty(),
        "both resume-token segments are non-empty: {token:?}"
    );
    let page = parts[1]
        .parse::<u64>()
        .unwrap_or_else(|e| panic!("the page segment must be a decimal: {e}"));
    assert!(page >= 1, "the page segment is 1-based: {token:?}");
    (parts[0].to_string(), page)
}

/// Subscribe to `GET /changes` and return `(status, content-type, received
/// bytes)`. The connection is a subscription that never terminates, so the read
/// is bounded by a timeout and the bytes received so far are returned.
///
/// **Why the body is accumulated chunk-by-chunk (U4 subscription fix).** The feed
/// is a pinned **open subscription** (§6.1: *"the connection stays open (a
/// subscription — `done` never terminates it)"*), so `resp.text()` can never
/// return: it awaits the end of a body that has none, the client's whole-request
/// timeout (which covers the body) surfaces as `Err(Timeout)`, and
/// `unwrap_or_default()` then threw away every byte already received — the
/// frame/order assertions were reading `""` from a socket that had served the
/// frames. The read below is bounded by that same budget instead: each `chunk()`
/// is awaited under a deadline (a quiet period after the last byte, capped by the
/// 4000 ms budget) and the bytes received **so far** are returned. An open
/// connection is therefore never an error, and no frame assertion is weakened —
/// the observed bytes are the socket's own bytes, in order.
async fn subscribe_changes(s: &Seeded, query: &str) -> (u16, String, String) {
    let url = if query.is_empty() {
        format!("{}/changes", s.base)
    } else {
        format!("{}/changes?{}", s.base, query)
    };
    let mut resp = s
        .client
        .get(url)
        .timeout(Duration::from_millis(4000))
        .send()
        .await
        .expect("GET /changes");
    let status = resp.status().as_u16();
    let ctype = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let budget = tokio::time::Instant::now() + Duration::from_millis(4000);
    let mut text = String::new();
    loop {
        // The eager tail (the cursor-first frame plus one frame per retained
        // entry) is written as ONE body chunk on connect, so the quiet period
        // only has to outlast the feed's own 100 ms poll interval; the total
        // budget still bounds the whole read.
        let quiet = tokio::time::Instant::now() + Duration::from_millis(500);
        match tokio::time::timeout_at(quiet.min(budget), resp.chunk()).await {
            Ok(Ok(Some(bytes))) => text.push_str(&String::from_utf8_lossy(&bytes)),
            // EOF, a transport error, or the quiet/total bound: the bytes
            // received so far are the observable.
            _ => break,
        }
    }
    (status, ctype, text)
}

/// Parse a `text/event-stream` body into `(event_label, data_json)` frames.
fn parse_sse(body: &str) -> Vec<(String, serde_json::Value)> {
    let mut frames = Vec::new();
    for block in body.split("\n\n") {
        if block.trim().is_empty() {
            continue;
        }
        let mut label: Option<String> = None;
        let mut data: Option<String> = None;
        for line in block.split('\n') {
            if let Some(rest) = line.strip_prefix("event: ") {
                label = Some(rest.to_string());
            } else if let Some(rest) = line.strip_prefix("data: ") {
                data = Some(rest.to_string());
            }
        }
        if let (Some(label), Some(data)) = (label, data) {
            let json: serde_json::Value = serde_json::from_str(&data)
                .unwrap_or_else(|e| panic!("SSE data must be JSON ({e}): {data}"));
            frames.push((label, json));
        }
    }
    frames
}

/// The decimal grammar of a cursor value (§3.2's **pinned parse rule**): `"0"`
/// or a canonical `u64` decimal — no sign, no leading zeros, no surrounding
/// whitespace, no point/separator/exponent, no non-ASCII digit, nothing above
/// `u64::MAX`. Every other token yields **no decimal `seq`** ⇒ case (iii).
fn pinned_parse(token: &str) -> Option<u64> {
    if token != "0" && token.starts_with('0') {
        return None; // leading zeros are unparseable ("007", "00", "01")
    }
    if token.is_empty() || !token.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    token.parse::<u64>().ok()
}

/// `CursorRetention`'s **observable projection** under §2.1's pinned shape
/// (`Ahead { cursor }` | `Refused { cursor, floor }` | `FirstPage`): the variant's
/// tag plus its two `u64` cells. A projection (not an equality impl) so these
/// tests need no `PartialEq`/`Debug` derive on the enum — the **variant and field
/// names** are the pinned part (§2.1), and every comparison is between projections.
fn class_of(r: &CursorRetention) -> (&'static str, u64, u64) {
    match r {
        CursorRetention::Ahead { cursor } => ("ahead", *cursor, 0),
        CursorRetention::Refused { cursor, floor } => ("refused", *cursor, *floor),
        CursorRetention::FirstPage => ("first_page", 0, 0),
    }
}

/// §3.2's discriminator computed **independently from its own pinned text**: the
/// expected class of a `(token, floor)` pair, so a test asserts the engine's
/// classification against the contract's rule rather than against itself.
fn expected_class(token: &str, floor: u64) -> (&'static str, u64, u64) {
    match pinned_parse(token) {
        // Case (iii): no decimal `seq` ⇒ the token cannot be placed ⇒ first page.
        None => ("first_page", 0, 0),
        // Case (i), with the single carve-out: `parsed > floor`, or `"0"` at
        // `floor == 0` (a fresh, never-synced store's cursor — ANSWERED).
        Some(0) if floor == 0 => ("ahead", 0, 0),
        Some(v) if v > floor => ("ahead", v, 0),
        // Case (ii): `parsed <= floor`, AT the floor included ⇒ the pinned
        // resync-required refusal.
        Some(v) => ("refused", v, floor),
    }
}

// ===========================================================================
// §6.3 — the accessor + the journal extension (lib level).
// ===========================================================================

/// §6.3 (L1) — `change_cursor()` on a fresh store ⇒ `"0"`; `retention_floor()`
/// is `0` on every in-memory store; `journal_entries_after(0)` is empty.
#[tokio::test]
async fn u4_accessor_fresh_store_cursor_is_zero() {
    let store = LegacyStore::new();
    assert_eq!(
        store.change_cursor(),
        "0",
        "a fresh store's cursor is the decimal rendering of seq 0"
    );
    assert_eq!(
        store.retention_floor(),
        0,
        "nothing has been trimmed on an in-memory store"
    );
    assert_eq!(store.epoch(), 0, "a fresh store's epoch is 0");
    assert_eq!(store.journal_len(), 0, "a fresh store's journal is empty");
    assert!(
        store.journal_entries_after(0).is_empty(),
        "no committed entry is strictly after seq 0 on a fresh store"
    );
}

/// §6.3 (L2) — the cursor advances by exactly `+1` per committed journal entry
/// and never decreases, and its parse equals `epoch()`'s value at each step.
#[tokio::test]
async fn u4_accessor_steps_by_exactly_one_per_commit() {
    let store = LegacyStore::new();
    let wiki = store.create_wiki("U4").await.expect("create_wiki");
    let mut previous: u64 = store.change_cursor().parse().expect("decimal cursor");
    assert_eq!(previous, 1, "one commit ⇒ cursor 1");
    for i in 0..5u32 {
        store
            .create_document(
                &wiki.wiki_id,
                CreateDocumentRequest {
                    title: format!("doc {i}"),
                    tags: None,
                    author: None,
                },
            )
            .await
            .expect("create_document commits one journal entry");
        let now: u64 = store.change_cursor().parse().expect("decimal cursor");
        assert_eq!(now, previous + 1, "the cursor steps by exactly +1");
        assert_eq!(
            now,
            store.epoch(),
            "the cursor's value equals epoch() at the same instant"
        );
        assert!(
            now > previous,
            "the cursor never decreases within the retained window"
        );
        assert_eq!(
            store.journal_len(),
            now,
            "on a floor-0 store journal_len() renders the same value"
        );
        previous = now;
    }
    assert_eq!(
        store.journal_entries_after(0).len(),
        6,
        "one entry per committed mutation (1 wiki + 5 documents)"
    );
}

/// §3.1 item 3 / §6.3 (L3) — re-deriving the cursor from the same store state
/// yields the same value (no clock, no process identity, no hidden counter).
#[tokio::test]
async fn u4_accessor_repeated_reads_are_equal() {
    let store = LegacyStore::new();
    let wiki = store.create_wiki("U4").await.expect("create_wiki");
    store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: "d".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("create_document");
    let first = store.change_cursor();
    let second = store.change_cursor();
    let third = store.change_cursor();
    assert_eq!(first, second, "a re-read repeats exactly");
    assert_eq!(second, third, "a re-read repeats exactly");
}

/// §2.1 / `P-IM-26` — the accessor returns the **same value** `epoch()` reports
/// at the same instant: the distinction is naming/documentation/scope, **not** a
/// second counter.
#[tokio::test]
async fn u4_accessor_equals_epoch_rendering_at_the_same_instant() {
    let store = LegacyStore::new();
    store.create_wiki("U4").await.expect("create_wiki");
    assert_eq!(
        store.change_cursor(),
        store.epoch().to_string(),
        "the cursor is the decimal rendering of the committed journal seq"
    );
    assert_eq!(
        store.retention_floor(),
        0,
        "an in-memory store's floor is 0"
    );
}

/// §2.1 / §6.3 (L5) — `retention_floor()` is `0` on every in-memory store.
#[tokio::test]
async fn u4_accessor_retention_floor_is_zero_on_in_memory_store() {
    let store = LegacyStore::new();
    assert_eq!(store.retention_floor(), 0, "before any commit");
    store.create_wiki("U4").await.expect("create_wiki");
    assert_eq!(store.retention_floor(), 0, "after a commit");
}

/// §2.1 / §3.1 item 2 / `P-IM-26` — the `+1` step is a property **inside** the
/// retained window `(floor, head]`: while the pre-commit cursor's parse is **at or
/// inside** that window, the step is exactly `+1`.
///
/// **The boundary, and the clause that pins it.** §2.1's `retention_floor` row
/// pins the floor as *"`0` iff nothing has been trimmed (so `0` on **every**
/// in-memory store)"* and §2.1's `change_cursor` row pins `"0"` on a fresh store,
/// with the window written as `(floor, head]`. On a fresh in-memory store the
/// first iteration therefore has `before == 0 ∧ floor == 0` — the store's
/// **floor value itself**, i.e. *at* the window's lower boundary — and §2.1's
/// window notation `(floor, head]` **excludes** the floor from the interior. The
/// assertion is consequently the **at-or-inside** form the contract's own boundary
/// requires (`>=`), not the strict `>` the pre-fix test asserted: `0 > 0` is false
/// **by contract**, and the `+1` step it guards is asserted on the very next line
/// regardless, so the step claim is unchanged.
#[tokio::test]
async fn u4_accessor_step_one_holds_inside_the_retained_window() {
    let store = LegacyStore::new();
    for step in 0..4u32 {
        let before: u64 = store.change_cursor().parse().expect("decimal cursor");
        assert!(
            before >= store.retention_floor(),
            "the pre-commit cursor is at or inside the retained window boundary \
             (window `(floor, head]`; floor {})",
            store.retention_floor()
        );
        store
            .create_wiki(&format!("U4 {step}"))
            .await
            .expect("create_wiki commits one entry");
        let after: u64 = store.change_cursor().parse().expect("decimal cursor");
        assert_eq!(
            after,
            before + 1,
            "inside the retained window the cursor advances by exactly +1"
        );
    }
}

/// §2.1 / §6.3 (L7) — `journal_entries_after(seq)` returns exactly the entries
/// with `seq > seq`, in commit order (strictly increasing `seq`).
#[tokio::test]
async fn u4_accessor_journal_entries_after_is_strictly_after_and_ascending() {
    let store = LegacyStore::new();
    let wiki = store.create_wiki("U4").await.expect("create_wiki");
    for i in 0..3u32 {
        store
            .create_document(
                &wiki.wiki_id,
                CreateDocumentRequest {
                    title: format!("d{i}"),
                    tags: None,
                    author: None,
                },
            )
            .await
            .expect("create_document");
    }
    let all = store.journal_entries_after(0);
    assert_eq!(all.len(), 4, "every committed entry");
    let mut previous = 0u64;
    for (i, entry) in all.iter().enumerate() {
        assert_eq!(
            entry.seq,
            i as u64 + 1,
            "entries are returned in commit order with strictly increasing seq"
        );
        assert!(entry.seq > previous, "strictly increasing seq");
        previous = entry.seq;
    }
    let tail = store.journal_entries_after(2);
    assert_eq!(tail.len(), 2, "only entries with seq > 2");
    for entry in &tail {
        assert!(entry.seq > 2, "`after` is strict: {entry:?}");
    }
}

/// §2.1 / §6.3 (L8) — an empty vector for `seq >= head`.
#[tokio::test]
async fn u4_accessor_journal_entries_after_is_empty_at_or_past_head() {
    let store = LegacyStore::new();
    store.create_wiki("U4").await.expect("create_wiki");
    let head = store.epoch();
    assert!(
        store.journal_entries_after(head).is_empty(),
        "seq == head ⇒ empty (the window is (floor, head])"
    );
    assert!(
        store.journal_entries_after(head + 1).is_empty(),
        "seq > head ⇒ empty"
    );
    assert!(
        store.journal_entries_after(u64::MAX).is_empty(),
        "an absurdly large seq ⇒ empty, never a wrap or a panic"
    );
}

/// §6.3 — an out-of-window cursor is **not** an accessor error: the accessor is
/// total (the refusal belongs to the route surfaces, §3.9).
#[tokio::test]
async fn u4_accessor_is_total_even_past_the_head() {
    let store = LegacyStore::new();
    store.create_wiki("U4").await.expect("create_wiki");
    let cursor = store.change_cursor();
    assert_eq!(
        cursor,
        cursor.parse::<u64>().expect("decimal").to_string(),
        "the cursor renders canonically (no leading zeros, no sign)"
    );
    assert_eq!(
        store.change_cursor(),
        cursor,
        "the accessor is pure and total"
    );
    assert_eq!(store.retention_floor(), 0, "the accessor is total");
}

// ===========================================================================
// §2.1 / §6.3 — the FLOOR SEAM (test-only, in-process; G1 LANDED
// U4 RED-STAGE AMENDMENT, 2026-09-22).
//
// The seam is the ONLY way a test supplies a floor: `retention_floor_advance` is
// `#[doc(hidden)] pub`, always compiled and NOT feature-gated, it exists for the
// test's sake and is called by no route (§2.1's negative rule; §4.4 item 11).
// ===========================================================================

/// §2.1 / §6.3 (S1) — `retention_floor_advance(input)` raises the floor toward
/// `input`, **clamped to the head**: the effective floor is exactly
/// `max(current_floor, min(input, s.epoch()))`, it is **monotone** (never lowered,
/// so a raise at or below the current floor is a no-op) and the call **returns**
/// the effective floor.
#[tokio::test]
async fn u4_floor_seam_advance_is_monotonic_and_clamped_to_the_head() {
    let store = LegacyStore::new();
    assert_eq!(store.retention_floor(), 0, "a fresh store's floor is 0");
    // On a fresh store the head is 0, so ANY raise is clamped to the head.
    assert_eq!(
        store.retention_floor_advance(7),
        0,
        "min(input, epoch()) with epoch() == 0"
    );
    assert_eq!(store.retention_floor_advance(u64::MAX), 0);
    assert_eq!(
        store.retention_floor(),
        0,
        "the clamp held the floor at the head"
    );

    for i in 0..4u32 {
        store
            .create_wiki(&format!("w{i}"))
            .await
            .expect("create_wiki commits one entry");
    }
    let head = store.epoch();
    assert_eq!(head, 4, "four commits ⇒ head 4");

    // A raise strictly inside the window takes exactly its input value.
    assert_eq!(store.retention_floor_advance(2), 2);
    assert_eq!(store.retention_floor(), 2);
    // Monotone: a raise AT or BELOW the current floor is a no-op that returns the
    // current floor and never lowers it (D-D1 §2.15 clause 1a pin 3).
    assert_eq!(
        store.retention_floor_advance(0),
        2,
        "a raise at/below the current floor is a no-op"
    );
    assert_eq!(
        store.retention_floor_advance(2),
        2,
        "idempotent at the floor"
    );
    assert_eq!(store.retention_floor(), 2, "the floor was never lowered");
    // Clamped to the head: `min(input, epoch())`.
    assert_eq!(
        store.retention_floor_advance(u64::MAX),
        head,
        "the head is never trimmed away (`floor <= head` after any sequence)"
    );
    assert_eq!(store.retention_floor(), head);
    assert_eq!(
        store.retention_floor_advance(head + 1),
        head,
        "an above-head input clamps to the head"
    );
}

/// §2.1 / §6.3 (S2) — the seam **moves no journal entry**: it appends nothing and
/// removes nothing, so `epoch()` and `journal_len()` are unchanged by the call and
/// the journal's committed entries are untouched.
#[tokio::test]
async fn u4_floor_seam_advance_moves_no_journal_entry() {
    let store = LegacyStore::new();
    let mut first_wiki = None;
    for i in 0..3u32 {
        let wiki = store
            .create_wiki(&format!("w{i}"))
            .await
            .expect("create_wiki commits one entry");
        if first_wiki.is_none() {
            first_wiki = Some(wiki.wiki_id);
        }
    }
    store
        .create_document(
            &first_wiki.expect("a wiki was created"),
            CreateDocumentRequest {
                title: "d".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("create_document commits one entry");

    let epoch = store.epoch();
    let journal_len = store.journal_len();
    let entries_before = store.journal_entries_after(0).len();
    let cursor_before = store.change_cursor();
    assert_eq!(journal_len, epoch, "no trim has happened: len == head");

    let effective = store.retention_floor_advance(2);
    assert_eq!(effective, 2, "the call returns the effective floor");
    assert_eq!(store.epoch(), epoch, "the seam moved no journal entry");
    assert_eq!(store.journal_len(), journal_len, "nothing was trimmed away");
    assert_eq!(
        store.journal_entries_after(0).len(),
        entries_before,
        "the committed entries are untouched"
    );
    assert_eq!(
        store.change_cursor(),
        cursor_before,
        "the cursor is a rendering of the journal seq, which the seam did not move"
    );
    assert_eq!(
        store.journal_len(),
        store.epoch(),
        "the seam trims nothing, so `journal_len() == head` still holds"
    );
}

/// §2.1 / §6.3 (S3) — the seam is TOTAL: `LegacyStore::new()` and `LegacyStore::default()`
/// start at floor `0`, a raise below the current floor is a **no-op**, and **no
/// seam call yields an error type** (the seam adds no `StoreError` variant —
/// §4.4 item 2, E11).
#[tokio::test]
async fn u4_floor_seam_default_and_no_op_raises() {
    let fresh = LegacyStore::new();
    assert_eq!(
        fresh.retention_floor(),
        0,
        "LegacyStore::new() starts at floor 0"
    );
    let defaulted = LegacyStore::default();
    assert_eq!(
        defaulted.retention_floor(),
        0,
        "LegacyStore::default() starts at floor 0"
    );
    assert_eq!(
        defaulted.retention_floor_advance(0),
        0,
        "raise(0) at floor 0 is a no-op"
    );
    assert_eq!(defaulted.retention_floor(), 0);
    // The seam's return type is `u64` — there is no error arm to observe: a raise
    // below the floor is simply a no-op (the totality clause of §6.3).
    let no_op: u64 = defaulted.retention_floor_advance(0);
    assert_eq!(no_op, defaulted.retention_floor());
    assert!(
        defaulted.journal_entries_after(0).is_empty(),
        "the seam committed nothing on the default store"
    );
}

/// §2.1 / §6.3 (S4) — the **case observable**: `cursor_retention(token)` is
/// `classify_cursor(token, s.retention_floor())` at every token and floor, and the
/// pure discriminator is the **contract's** own rule (§3.2's pinned parse rule +
/// the single `"0"`-at-`floor == 0` carve-out + case (ii) at the floor included).
#[tokio::test]
async fn u4_cursor_retention_is_the_pure_discriminator_at_every_floor() {
    let store = LegacyStore::new();
    for i in 0..4u32 {
        store
            .create_wiki(&format!("w{i}"))
            .await
            .expect("create_wiki commits one entry");
    }
    let head = store.epoch();
    // §5.4's `floor ∈ {0, 1, mid, head}` dimension, supplied by the seam.
    let floors: [u64; 4] = [0, 1, head / 2, head];
    // §5.4's `P-IM-29` token corpus (canonical decimals, leading zeros, both
    // signs, a fraction, a page token, whitespace, empty, non-decimal, a 30-digit
    // value, `u64::MAX`/`u64::MAX + 1`, a foreign rendering).
    let tokens: [&str; 16] = [
        "0",
        "1",
        "18446744073709551615",
        "007",
        "00",
        "-1",
        "+1",
        "1.5",
        "1:2",
        " 1",
        "1 ",
        "",
        "abc",
        "123456789012345678901234567890",
        "18446744073709551616",
        "0x1f",
    ];
    for floor_input in floors {
        let floor = store.retention_floor_advance(floor_input);
        assert!(
            floor <= store.epoch(),
            "the seam never places the floor above the head"
        );
        assert_eq!(
            floor,
            store.retention_floor(),
            "the returned value IS the effective floor the accessor reads"
        );
        for token in tokens {
            let served = class_of(&store.cursor_retention(token));
            let pure = class_of(&classify_cursor(token, floor));
            assert_eq!(
                served, pure,
                "cursor_retention({token:?}) at floor {floor} must be \
                 classify_cursor({token:?}, {floor}) — one function, one classification"
            );
            assert_eq!(
                served,
                expected_class(token, floor),
                "§3.2's pinned rule decides {token:?} at floor {floor} exactly one way"
            );
            // Exactly one of the three closed variants holds (the classification
            // is total and the cases are mutually exclusive — `P-IM-29`).
            let classes = usize::from(matches!(served.0, "ahead"))
                + usize::from(matches!(served.0, "refused"))
                + usize::from(matches!(served.0, "first_page"));
            assert_eq!(classes, 1, "{token:?} at floor {floor}: {served:?}");
        }
    }
}

// ===========================================================================
// §3.2 — the token grammar (lib level, the pinned parse rule).
// ===========================================================================

/// §3.2's pinned parse rule, asserted as the **total** classification predicate:
/// `"0"` is parseable; `"1"`/`"7"`/`u64::MAX`-decimal are parseable; `"007"`,
/// `"00"`, `"01"`, `"-1"`, `"+1"`, `" 1"`, `"1 "`, `"1.5"`, `"1:2"`, `""`,
/// `"abc"`, a 30-digit value and a non-ASCII digit are each **unparseable** ⇒
/// case (iii), so no token has two outcomes.
#[tokio::test]
async fn u4_token_grammar_is_total_in_its_own_corpus() {
    // Corpus and the single expected outcome of §3.2/§5.4, stated per token.
    let parseable: [&str; 4] = ["0", "1", "7", "18446744073709551615"]; // u64::MAX
    let unparseable: [&str; 14] = [
        "007",                            // leading zeros
        "00",                             // leading zeros
        "01",                             // leading zeros
        "-1",                             // sign
        "+1",                             // sign
        " 1",                             // surrounding whitespace
        "1 ",                             // surrounding whitespace
        "1.5",                            // decimal point
        "1:2",                            // a page-token-shaped string on the cursor path
        "",                               // empty
        "abc",                            // non-decimal
        "123456789012345678901234567890", // 30 digits: > u64::MAX
        "18446744073709551616",           // u64::MAX + 1
        "١",                              // a non-ASCII digit
    ];
    for token in parseable {
        assert!(
            pinned_parse(token).is_some(),
            "{token:?} is the cursor value's decimal grammar (reaches case (i)/(ii))"
        );
    }
    for token in unparseable {
        assert!(
            pinned_parse(token).is_none(),
            "{token:?} yields no decimal seq ⇒ case (iii), never a parse-then-compare"
        );
    }
    // The carve-out and the boundary pair are decidable from the grammar alone:
    // `"0"` at floor 0 is ANSWERED; `"0"` at floor > 0 is case (ii).
    //
    // The predicate is evaluated against the token's **parsed** value and a
    // **distinct** floor value (not two literals), so the comparison genuinely
    // exercises §3.2's rule `parsed <= floor` and is not a tautology — nor does it
    // trip `clippy::absurd_extreme_comparisons`.
    let zero = pinned_parse("0").expect("parseable");
    assert!(zero == 0, "`\"0\"` parses to 0");
    let floor_zero_store: u64 = LegacyStore::new().retention_floor();
    assert!(
        zero == floor_zero_store,
        "at floor == 0 the predicate `parsed <= floor` holds, so the carve-out \
         (`\"0\"` when floor == 0 is ANSWERED, §3.2's single exclusion) — not the \
         predicate — is what answers it: zero = {zero}, floor = {floor_zero_store}"
    );
}

// ===========================================================================
// §3.2 / §6.2 — the three cursor cases (route level where the floor-0 route can
// present the token; the SEAM where case (ii) requires `floor > 0`).
//
// **Scope of the case-(ii) bytes (stated, so nothing is skipped silently).** The
// case-(ii) HTTP rendering (`400`, `application/json` exactly, the key set
// `code`/`message`, `code == "resync_required"`, pre-head) is pinned by §3.9 and
// asserted wherever a refused cursor can be **presented to a route**. Through this
// bin it cannot be: `router(store: Arc<LegacyStore>)` is `[[bin]]`-private
// (`src/bin/gnosis_server.rs:291`) and `spawn_server()` boots a store that builds
// its own `LegacyStore::new()`, whose floor is `0` — and on a floor-0 store **no refused
// token exists** (`"0"` is ANSWERED by §3.2's carve-out). §4.4 item 11 forbids the
// seam from becoming a route surface and §2.1 pins no route-owned seam, so the
// case-(ii) **bytes** are parked with `R-L8` on **D-D1**; the case-(ii)
// **engine state** is asserted in-process here. The `message` is never asserted
// verbatim (G4, §3.9).
// ===========================================================================

/// The store's current cursor, learned the pinned way: frame 1 of `GET /changes`
/// (§6.1 — the cursor-first frame is emitted on every connection, cold start
/// included, and carries the decimal rendering of the committed `seq`).
async fn current_cursor(s: &Seeded) -> u64 {
    let (status, ctype, body) = subscribe_changes(s, "").await;
    assert_eq!(status, 200, "the feed is servable cold");
    assert_eq!(ctype, "text/event-stream", "the feed's media type is exact");
    let frames = parse_sse(&body);
    let (label, data) = frames.first().expect("frame 1 is the cursor frame");
    assert_eq!(label, "cursor", "frame 1 is always the cursor frame");
    data["cursor"]
        .as_str()
        .expect("the cursor frame carries a string cursor")
        .parse::<u64>()
        .expect("the cursor is the decimal rendering of the committed seq")
}

/// §3.2 case (i) / §6.2 (C1) — a cursor **strictly greater than `floor`** is
/// **COMPARABLE and DEFINED**: a valid resume position, answered by the paged read
/// with the pinned page shape and **never** the refusal. (Equality ⇒ caught up;
/// `≥` ⇒ resync — the consumer-side rule, not a route failure.)
#[tokio::test]
async fn u4_case_i_live_resume_token_resumes_the_walk() {
    let (_guard, s) = seeded_server().await;
    let head = current_cursor(&s).await;
    assert!(head > 0, "the seeded server has committed entries");
    assert_eq!(
        class_of(&classify_cursor(&head.to_string(), 0)),
        ("ahead", head, 0),
        "a cursor > floor is case (i) on a floor-0 store"
    );
    for kind in PAGE_KINDS {
        let (status, body) = read_page(
            &s,
            kind,
            &s.wiki_id,
            &format!("page=2&page_size=2&cursor={head}"),
        )
        .await;
        assert_eq!(
            status, 200,
            "case (i) is a defined resume position, never the refusal ({kind}): {body}"
        );
        assert_ne!(
            body["code"], "resync_required",
            "case (i) is never refused ({kind})"
        );
        assert_eq!(
            body["page_size"], 2,
            "the effective bounds are echoed ({kind})"
        );
        assert!(
            body["watermark"].as_str().is_some(),
            "a resumed page still carries its coherence watermark ({kind}): {body}"
        );
    }
}

/// §3.2 case (i) / §5.4's adversarial corpus (C2) — a token **ahead of the head**
/// (the *"not yet"* value) belongs to case (i)'s comparable class: it is a
/// comparable, defined resume position and **never** a refusal.
#[tokio::test]
async fn u4_case_i_ahead_of_head_token_is_never_refused() {
    let (_guard, s) = seeded_server().await;
    let head = current_cursor(&s).await;
    let ahead = head + 1;
    assert_eq!(
        class_of(&classify_cursor(&ahead.to_string(), 0)),
        ("ahead", ahead, 0),
        "`head + 1` is strictly greater than the floor ⇒ case (i)"
    );
    for kind in PAGE_KINDS {
        let (status, body) = read_page(
            &s,
            kind,
            &s.wiki_id,
            &format!("page=1&page_size=2&cursor={ahead}"),
        )
        .await;
        assert_eq!(
            status, 200,
            "an ahead-of-head token is comparable ({kind}): {body}"
        );
        assert_ne!(
            body["code"], "resync_required",
            "a token ahead of head is never refused ({kind})"
        );
    }
}

/// §3.2 case (iii) / §6.2 (C3) — every token that yields **no decimal `seq`**
/// under §3.2's pinned parse rule yields the **first page** (`page == 1`), never
/// the refusal and never a request failure *for that reason alone*.
///
/// *Note on the `"1:2"` instance (the page-token-shaped token):* the seeded store's
/// watermark is greater than the token's (the token names watermark `1`, the store
/// has committed more), so this instance is the first page under §3.2's parse rule
/// **and** under §3.3 item 3's torn-walk rule — the two readings agree here. Where
/// they could diverge (a page token whose watermark **equals** the freshly-read
/// watermark: §3.3 item 3's *"continued at the same watermark"* branch vs §3.2's
/// *"a page-token-shaped string on the cursor path ⇒ case (iii)"*), this file
/// asserts **nothing new**: see the reported contract finding in the module's
/// **Gaps** note. No behaviour is invented either way.
#[tokio::test]
async fn u4_case_iii_uninterpretable_tokens_yield_the_first_page() {
    let (_guard, s) = seeded_server().await;
    let unparseable: [&str; 8] = [
        "007",                  // leading zeros (never a `"7"`-equivalent)
        "-1",                   // sign
        " 1",                   // surrounding whitespace
        "1.5",                  // decimal point
        "",                     // empty
        "abc",                  // non-decimal
        "1:2",                  // a page-token-shaped string on the cursor path
        "18446744073709551616", // u64::MAX + 1 (unparseable, not a saturation)
    ];
    for token in unparseable {
        assert!(
            pinned_parse(token).is_none(),
            "{token:?} must yield no decimal seq under §3.2's parse rule"
        );
        assert_eq!(
            class_of(&classify_cursor(token, 4)),
            ("first_page", 0, 0),
            "{token:?} is case (iii) at any floor"
        );
        for kind in PAGE_KINDS {
            let (status, body) = read_page(
                &s,
                kind,
                &s.wiki_id,
                &format!("page=3&page_size=2&cursor={token}"),
            )
            .await;
            assert_eq!(
                status, 200,
                "case (iii) is tolerated but DEFINED, never a failure for that reason \
                 ({kind}, {token:?}): {body}"
            );
            assert_eq!(
                body["page"], 1,
                "case (iii) yields the first page ({kind}, {token:?})"
            );
            assert_ne!(
                body["code"], "resync_required",
                "the refusal belongs to case (ii) only ({kind}, {token:?})"
            );
        }
    }
}

/// §3.2 case (iii) / §6.2 (C4) — a **foreign / different-store / absurdly large**
/// token is case (iii) too: an engine this token did not come from cannot place
/// it, so it yields the first page (never the refusal, never an undefined third
/// thing).
#[tokio::test]
async fn u4_case_iii_foreign_and_oversized_tokens_yield_the_first_page() {
    let (_guard, s) = seeded_server().await;
    let foreign: [&str; 4] = [
        // a 30-digit value: absurdly large in the grammar's sense (unparseable)
        "123456789012345678901234567890",
        // a value from a different store path (another process's cursor)
        "4294967295",
        // another engine version's opaque rendering
        "v2:0x9e3779b97f4a7c15",
        // a non-ASCII digit
        "١",
    ];
    for token in foreign {
        match class_of(&classify_cursor(token, 4)) {
            ("first_page", _, _) => {
                for kind in PAGE_KINDS {
                    let (status, body) = read_page(
                        &s,
                        kind,
                        &s.wiki_id,
                        &format!("page=2&page_size=2&cursor={token}"),
                    )
                    .await;
                    assert_eq!(status, 200, "case (iii) ⇒ 200 ({kind}, {token:?}): {body}");
                    assert_eq!(body["page"], 1, "case (iii) ⇒ the first page ({token:?})");
                    assert_ne!(body["code"], "resync_required", "{token:?}");
                }
            }
            // A *canonical* decimal that merely comes from another store is a
            // legal `seq` rendering: the engine can place it, so it is case (i)
            // (never the refusal at floor 0) — the pinned distinction §3.2 draws.
            (class, cursor, _) => {
                assert_eq!(
                    class, "ahead",
                    "{token:?}: {cursor} must be a defined resume"
                );
                for kind in PAGE_KINDS {
                    let (status, body) = read_page(
                        &s,
                        kind,
                        &s.wiki_id,
                        &format!("page=1&page_size=2&cursor={token}"),
                    )
                    .await;
                    assert_eq!(status, 200);
                    assert_ne!(body["code"], "resync_required", "{token:?} ({kind})");
                }
            }
        }
    }
}

/// §3.2's single carve-out / §6.2 (C5) — **`"0"` with `floor == 0` is ANSWERED**,
/// never refused: a fresh, never-synced store's cursor. Refusing it would make a
/// first sync impossible (D-D1 §2.15 clause 3's first bullet).
#[tokio::test]
async fn u4_carve_out_zero_on_a_fresh_store_is_answered() {
    let fresh = LegacyStore::new();
    assert_eq!(fresh.retention_floor(), 0, "nothing has been trimmed");
    assert!(
        matches!(
            fresh.cursor_retention("0"),
            CursorRetention::Ahead { cursor: 0 }
        ),
        "`\"0\"` at floor 0 ⇒ Ahead {{ cursor: 0 }} (the ANSWERED carve-out)"
    );
    assert_eq!(
        class_of(&classify_cursor("0", 0)),
        ("ahead", 0, 0),
        "the carve-out lives inside the pure discriminator"
    );
    // The route half: on the bin's own floor-0 store `"0"` is answered (200), not
    // the refusal — the first sync is always possible.
    for kind in PAGE_KINDS {
        let (_guard, s) = seeded_server().await;
        let (status, body) = read_page(&s, kind, &s.wiki_id, "page=1&page_size=2&cursor=0").await;
        assert_eq!(
            status, 200,
            "the carve-out must be ANSWERED ({kind}): {body}"
        );
        assert_ne!(
            body["code"], "resync_required",
            "\"0\" at floor 0 is never refused ({kind})"
        );
    }
}

/// §3.2 case (ii) / §6.2 / `P-IM-29` (C6) — a cursor **not greater than `floor`**
/// with `floor > 0` is the **pinned explicit resync-required refusal**: one
/// outcome, never an option list, never rendered `"0"`, never a valid-looking
/// delta, never the first page. Asserted in-process through §2.1's seam (the
/// classification IS the engine state §3.9 renders); the **bytes** are parked on
/// D-D1 — see the section note above.
#[tokio::test]
async fn u4_case_ii_trimmed_cursor_is_refused_at_the_seam() {
    // A store the test owns, advanced to EXACTLY its head: the `cursor == floor`
    // boundary instance (§2.1's consequence 1).
    let store = LegacyStore::new();
    store.create_wiki("w0").await.expect("create_wiki");
    store.create_wiki("w1").await.expect("create_wiki");
    let c = store.epoch();
    assert!(c > 0, "the case (ii) instances need a non-zero head");
    let floor = store.retention_floor_advance(c);
    assert_eq!(floor, c, "the seam clamps the raise to the head");

    // `cursor == floor` (> 0) ⇒ Refused.
    assert!(
        matches!(
            store.cursor_retention(&c.to_string()),
            CursorRetention::Refused { cursor, floor } if cursor == c && floor == c
        ),
        "cursor == floor == {c} must be Refused {{ cursor: {c}, floor: {c} }}"
    );
    assert_eq!(
        class_of(&classify_cursor(&c.to_string(), c)),
        ("refused", c, c),
        "the pure discriminator agrees at the boundary"
    );
    // `cursor < floor` ⇒ Refused, naming the discarded seq.
    let below = c - 1;
    assert!(
        matches!(
            store.cursor_retention(&below.to_string()),
            CursorRetention::Refused { cursor, floor } if cursor == below && floor == c
        ),
        "cursor {below} < floor {c} must be Refused {{ cursor: {below}, floor: {c} }}"
    );
    // `"0"` with `floor > 0` ⇒ case (ii) (it names a discarded `seq`), while the
    // same token at floor 0 is the carve-out (C5) — the single exclusion is not
    // folded into the refused set.
    assert!(
        matches!(
            store.cursor_retention("0"),
            CursorRetention::Refused { cursor: 0, floor } if floor == c
        ),
        "\"0\" at floor {c} must be case (ii)"
    );
    // The refused class is NEVER an answered class: not the first page, and not
    // the `Ahead` class the feed answers with a cursor-first frame.
    let refused = store.cursor_retention(&c.to_string());
    assert!(!matches!(refused, CursorRetention::FirstPage));
    assert!(!matches!(refused, CursorRetention::Ahead { .. }));
    assert!(matches!(refused, CursorRetention::Refused { .. }));
}

/// §3.2 / §6.2 (C7) — **no case-(iii) token yields the refusal** (the exhaustive
/// discriminator): every token that yields no decimal `seq` is `FirstPage` at
/// every floor, and a token that IS placeable is never answered with the first
/// page merely because it is stale.
#[tokio::test]
async fn u4_case_iii_never_yields_the_refusal() {
    let store = LegacyStore::new();
    for i in 0..4u32 {
        store
            .create_wiki(&format!("w{i}"))
            .await
            .expect("create_wiki");
    }
    let head = store.epoch();
    let floors: [u64; 4] = [0, 1, head / 2, head];
    let unparseable: [&str; 9] = [
        "007",
        "00",
        "-1",
        "+1",
        "1.5",
        "1:2",
        " 1",
        "",
        "18446744073709551616",
    ];
    for floor_input in floors {
        let floor = store.retention_floor_advance(floor_input);
        for token in unparseable {
            assert_eq!(
                class_of(&store.cursor_retention(token)),
                ("first_page", 0, 0),
                "{token:?} at floor {floor} must be case (iii), never the refusal"
            );
            assert!(
                !matches!(
                    store.cursor_retention(token),
                    CursorRetention::Refused { .. }
                ),
                "{token:?} at floor {floor} must never be refused"
            );
        }
        // The converse: a placeable token is never silently downgraded to the
        // first page — `first page` belongs to case (iii) ONLY.
        for token in ["0", "1", "2", "4"] {
            let parsed = pinned_parse(token).expect("canonical decimal");
            let class = class_of(&store.cursor_retention(token));
            if floor == 0 && parsed == 0 {
                assert_eq!(class, ("ahead", 0, 0), "the carve-out at floor 0");
            } else if parsed > floor {
                assert_eq!(class, ("ahead", parsed, 0), "{token:?} at floor {floor}");
            } else {
                assert_eq!(
                    class,
                    ("refused", parsed, floor),
                    "{token:?} at floor {floor}: a stale token is case (ii), not (iii)"
                );
            }
            assert_ne!(
                class.0, "first_page",
                "{token:?} is placeable, so it is never case (iii)"
            );
        }
    }
}

/// §3.9 / §6.1 / `P-IM-30` (C8) — the feed's refusal is **PRE-HEAD**: it happens
/// before any frame is written, so no SSE framing is involved at all and a refused
/// connection emits **no `cursor` frame** (the placement clause E6 asks for). Its
/// engine state is the `Refused` classification of §2.1's seam — asserted here —
/// and that class is mutually exclusive with the two ANSWERED classes (`Ahead` =
/// the cursor-first frame; `FirstPage` = the paged read's page 1). The refusal's
/// **bytes** through the bin are out of scope (parked on D-D1, see the section
/// note); its `message` is never asserted verbatim (§3.9's G4).
#[tokio::test]
async fn u4_pre_head_feed_refusal_is_engine_state() {
    let store = LegacyStore::new();
    store.create_wiki("w0").await.expect("create_wiki");
    let c = store.epoch();
    let floor = store.retention_floor_advance(c);
    assert_eq!(floor, c);

    let refused = store.cursor_retention(&c.to_string());
    assert!(
        matches!(refused, CursorRetention::Refused { cursor, floor } if cursor == c && floor == c),
        "a floor > 0 store's `cursor <= floor` token is the refusal's in-process witness"
    );
    // Pre-head: a refused connection cannot emit frame 1, because the frame-1
    // outcome is `Ahead` — and the classes are disjoint (one classification per
    // token, `P-IM-29`).
    assert!(
        !matches!(refused, CursorRetention::Ahead { .. }),
        "a refused token must not be classified as the cursor-first (`Ahead`) class"
    );
    assert!(
        !matches!(refused, CursorRetention::FirstPage),
        "a refused token must never be answered with the first page"
    );
    assert_ne!(
        class_of(&refused).0,
        class_of(&store.cursor_retention(&(c + 1).to_string())).0,
        "the negative control (`cursor == floor + 1`) is answerable, the refused cursor is not"
    );
    // The same store, on a NOT-trimmed token: the feed would open cursor-first —
    // i.e. the refusal is a property of the FLOOR, not of the feed.
    assert!(
        matches!(
            store.cursor_retention(&(c + 1).to_string()),
            CursorRetention::Ahead { cursor } if cursor == c + 1
        ),
        "`cursor == floor + 1` is case (i) on the same store"
    );
}

/// §3.2 case (i) / §2.1's negative control (C9) — a cursor **strictly greater**
/// than the floor is **never** refused: `cursor == floor + 1` is case (i), i.e.
/// the boundary instance's negative control, so case (ii) is not vacuous.
#[tokio::test]
async fn u4_negative_control_cursor_at_floor_plus_one_is_ahead() {
    let store = LegacyStore::new();
    for i in 0..3u32 {
        store
            .create_wiki(&format!("w{i}"))
            .await
            .expect("create_wiki");
    }
    let head = store.epoch();
    // Supply several floors, including the head itself, and assert the control at
    // each: the class depends on the `(token, floor)` pair only.
    for input in [1u64, head / 2, head, head + 7] {
        let floor = store.retention_floor_advance(input);
        let control = floor + 1;
        assert!(
            matches!(
                store.cursor_retention(&control.to_string()),
                CursorRetention::Ahead { cursor } if cursor == control
            ),
            "cursor {control} == floor {floor} + 1 must be Ahead {{ cursor: {control} }}"
        );
        assert_eq!(
            class_of(&classify_cursor(&control.to_string(), floor)),
            ("ahead", control, 0)
        );
        // And the floor itself is the refusal — the control's mirror image.
        assert_eq!(
            class_of(&store.cursor_retention(&floor.to_string())),
            ("refused", floor, floor),
            "the floor boundary at floor {floor} stays refused"
        );
    }
}

// ===========================================================================
// §6.1 — the `GET /changes` feed (route level).
// ===========================================================================

/// §2.3 / §6.1 (H1) — the feed's media type is the SSE one **exactly** (no
/// `charset`), and the connection stays open (a subscription).
#[tokio::test]
async fn u4_changes_media_type_is_exactly_text_event_stream() {
    let (_guard, s) = seeded_server().await;
    let (status, ctype, _body) = subscribe_changes(&s, "").await;
    assert_eq!(status, 200, "a subscription is 200");
    assert_eq!(
        ctype, "text/event-stream",
        "the media type is the SSE one, exactly, with no charset"
    );
}

/// §2.3 / §6.1 (H2) — frame 1 of **every** connection is the `cursor` frame,
/// before any `change` frame; a change frame never precedes it.
#[tokio::test]
async fn u4_changes_is_cursor_first_on_every_connection() {
    let (_guard, s) = seeded_server().await;
    let (status, _ctype, body) = subscribe_changes(&s, "").await;
    assert_eq!(status, 200);
    let frames = parse_sse(&body);
    assert!(
        !frames.is_empty(),
        "the feed emits its first frame on connect (got {body:?})"
    );
    let (label, data) = &frames[0];
    assert_eq!(label, "cursor", "frame 1 is the cursor-first frame");
    assert_eq!(
        data["type"], "cursor",
        "the event label equals the data JSON's `type`"
    );
    assert_eq!(
        data.as_object().map(|o| o.len()),
        Some(2),
        "the cursor frame is exactly {{\"type\",\"cursor\"}}: {data}"
    );
    let cursor = data["cursor"]
        .as_str()
        .expect("the cursor frame carries a string cursor");
    assert!(
        cursor.parse::<u64>().is_ok(),
        "the cursor is the decimal seq rendering: {cursor:?}"
    );
    // The seeded store committed a wiki + a document ⇒ the cursor is at least 2.
    assert!(
        cursor.parse::<u64>().expect("decimal") >= 2,
        "the cursor-first frame is authoritative for what this process is serving: {cursor:?}"
    );
}

/// §3.6 / §3.10 item 4 (H3) — **exactly one** `change` frame per committed
/// journal entry, in commit order, with `cursor` strictly increasing and
/// stepping by exactly `1` within the retained window (no coalescing, no gap).
#[tokio::test]
async fn u4_changes_emits_one_frame_per_committed_entry() {
    let (_guard, s) = seeded_server().await;
    let head: u64 = {
        let (status, _ctype, body) = subscribe_changes(&s, "").await;
        assert_eq!(status, 200);
        parse_sse(&body)[0].1["cursor"]
            .as_str()
            .expect("cursor")
            .parse()
            .expect("decimal cursor")
    };
    assert!(head >= 2, "the seed commits at least a wiki + a document");
    let (status, _ctype, body) = subscribe_changes(&s, "").await;
    assert_eq!(status, 200);
    let frames = parse_sse(&body);
    let changes: Vec<&serde_json::Value> = frames
        .iter()
        .filter(|(label, _)| label == "change")
        .map(|(_, data)| data)
        .collect();
    assert_eq!(
        changes.len() as u64,
        head,
        "one change frame per committed journal entry in the retained window (head {head})"
    );
    let mut previous: Option<u64> = None;
    for (i, frame) in changes.iter().enumerate() {
        let cursor: u64 = frame["cursor"]
            .as_str()
            .expect("every change frame carries a string cursor")
            .parse()
            .expect("decimal");
        assert_eq!(
            cursor,
            i as u64 + 1,
            "change-frame cursors are the committed seq set (bijective, no coalescing)"
        );
        if let Some(prev) = previous {
            assert_eq!(
                cursor,
                prev + 1,
                "consecutive change frames step by exactly 1 inside the retained window"
            );
        }
        previous = Some(cursor);
    }
}

/// §3.6 (H4) — the change frames carry the **exact** key set
/// `{type, cursor, wikiId, kind, nodeIds, edgeIds, timestamp}` (camelCase) with a
/// non-null `type`/`cursor`/`kind`/`timestamp`, an array-shaped `nodeIds`/
/// `edgeIds`, and a `kind` from the closed 20-token set.
#[tokio::test]
async fn u4_change_frames_carry_the_exact_field_set() {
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
    let (_guard, s) = seeded_server().await;
    let (status, _ctype, body) = subscribe_changes(&s, "").await;
    assert_eq!(status, 200);
    let frames = parse_sse(&body);
    let changes: Vec<&serde_json::Value> = frames
        .iter()
        .filter(|(label, _)| label == "change")
        .map(|(_, data)| data)
        .collect();
    assert!(
        !changes.is_empty(),
        "the seeded store committed entries, so change frames exist: {body:?}"
    );
    for frame in changes {
        let obj = frame.as_object().expect("a change frame is a JSON object");
        let mut keys: Vec<&str> = obj.keys().map(|k| k.as_str()).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            vec![
                "cursor",
                "edgeIds",
                "kind",
                "nodeIds",
                "timestamp",
                "type",
                "wikiId"
            ],
            "the field set is EXACT and camelCase: {frame}"
        );
        assert_eq!(obj["type"], "change");
        assert!(obj["cursor"].is_string(), "cursor is a string");
        assert!(obj["timestamp"].is_string(), "timestamp is a string");
        assert!(obj["wikiId"].is_string() || obj["wikiId"].is_null());
        let kind = obj["kind"].as_str().expect("kind is a string");
        assert!(
            KIND_SET.contains(&kind),
            "`kind` is the append site's own op literal from the closed 20-token set: {kind:?}"
        );
        assert!(obj["nodeIds"].is_array(), "nodeIds is an array");
        assert!(obj["edgeIds"].is_array(), "edgeIds is an array");
    }
}

/// §3.7's `EdgeKind` set, as the enum's own **PascalCase** serde rendering (the
/// nine variants of `src/store/mod.rs`'s `EdgeKind`; not re-cased, not a new
/// token set).
const EDGE_KINDS: [&str; 9] = [
    "Link",
    "Embed",
    "Crosslink",
    "DocHead",
    "NextSection",
    "DocEnd",
    "DocChild",
    "Relation",
    "Member",
];

/// §3.7 — assert every `edgeIds` element of one `change` frame is the canonical
/// **six-term** JSON array `[srcDoc, srcNode, targetDoc, targetNode, EdgeKind,
/// relationType|null]` with `relationType` the **only** nullable term, and return
/// the frame's identities (in frame order).
fn check_edge_identities(frame: &serde_json::Value, all_ids: &mut Vec<String>) -> Vec<String> {
    let mut frame_ids: Vec<String> = Vec::new();
    for item in frame["edgeIds"].as_array().expect("edgeIds is an array") {
        let text = item
            .as_str()
            .expect("an edgeIds element is the array-encoded string");
        let terms: Vec<serde_json::Value> = serde_json::from_str(text)
            .unwrap_or_else(|e| panic!("an edgeIds element must parse as JSON ({e}): {text}"));
        assert_eq!(
            terms.len(),
            6,
            "the identity is the six-term array (term order fixed): {text}"
        );
        for term in &terms[..4] {
            assert!(term.is_string(), "ids are opaque inner strings: {text}");
        }
        let kind = terms[4].as_str().expect("EdgeKind is the enum's token");
        assert!(
            EDGE_KINDS.contains(&kind),
            "EdgeKind is PascalCase, the enum's own rendering: {kind:?}"
        );
        if kind == "Relation" {
            assert!(
                terms[5].is_string() || terms[5].is_null(),
                "a Relation edge carries its relationType: {text}"
            );
        } else {
            assert!(
                terms[5].is_null(),
                "relationType is null for every kind except Relation: {text}"
            );
        }
        frame_ids.push(text.to_string());
        assert!(
            !all_ids.contains(&text.to_string()),
            "two distinct edges of one snapshot never share an identity: {text}"
        );
        all_ids.push(text.to_string());
    }
    let mut sorted = frame_ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(
        sorted.len(),
        frame_ids.len(),
        "one frame's edgeIds are pairwise distinct"
    );
    frame_ids
}

/// §3.7 (H5/I1) — every `edgeIds` element is the canonical **six-term** JSON array
/// `[srcDoc, srcNode, targetDoc, targetNode, EdgeKind, relationType|null]`, with
/// `relationType` the **only** nullable term — and the **empty-array case** is
/// asserted as itself.
///
/// **Which path this test takes, and why (stated as the task requires).** The old
/// `assert!(seen > 0, "a created document's structural edges produce edgeIds
/// entries")` was **unsatisfiable by contract**: `create_document` lands the
/// frozen edge-free `Graph { nodes: [], edges: [] }`, the store creates no
/// `DocHead`/`DocEnd`, and **no append site in the seeded create flow has an edge
/// to report** — so the only ways to satisfy it were to **fabricate** an edge in a
/// frozen response (§3.8's *"MUST NOT invent"* discipline; §4.4 item 6's negative
/// list) or to mutate a frozen shape. **§2.2 says `edgeIds` is *"possibly empty"*
/// and neither §3.6 nor §3.7 requires non-emptiness**, so the non-emptiness claim
/// is **dropped** and replaced by the two things the contract does pin. The
/// non-emptiness **coverage** is still obtained, but only through a
/// **contract-legal** path: the two halves below are
/// 1. the **seeded create flow** — `edgeIds` is present, an array, and (this
///    instance's pinned state) **empty**, which is asserted as the empty case, and
/// 2. the **landed `updateDocument` route** driven with a caller-supplied graph
///    (see `drive_document_edges`) — a real commit whose own `AppendScope` journals
///    four real structural edges, so the feed emits four genuine `edgeIds`
///    identities and the six-term encoding is exercised on a live edge instead of
///    on a fabricated one.
#[tokio::test]
async fn u4_change_frames_edge_ids_are_the_six_term_json_array() {
    let (_guard, s) = seeded_server().await;
    // --- 1. the seeded create flow: edgeIds is present and (pinned) EMPTY -----
    let (status, _ctype, body) = subscribe_changes(&s, "").await;
    assert_eq!(status, 200);
    let frames = parse_sse(&body);
    let change_frames: Vec<&serde_json::Value> = frames
        .iter()
        .filter(|(label, _)| label == "change")
        .map(|(_, data)| data)
        .collect();
    assert!(
        !change_frames.is_empty(),
        "the seeded store committed entries, so change frames exist: {body:?}"
    );
    let create_frames: Vec<&&serde_json::Value> = change_frames
        .iter()
        .filter(|f| f["kind"] == "create_wiki" || f["kind"] == "create_document")
        .collect();
    assert!(
        !create_frames.is_empty(),
        "the seeded flow committed create_wiki/create_document entries: {body:?}"
    );
    for frame in &create_frames {
        assert!(
            frame["edgeIds"].is_array(),
            "`edgeIds` is present on every change frame (§3.6's exact field set): {frame}"
        );
        assert_eq!(
            frame["edgeIds"].as_array().map(|a| a.len()),
            Some(0),
            "`create_document` lands the frozen edge-free Graph and creates no DocHead/DocEnd, \
             so §2.2's \"possibly empty\" case is the empty array: {frame}"
        );
    }
    // --- 2. a real edge, driven through the landed updateDocument route -------
    drive_document_edges(&s.client, &s.base, &s.document_id, &s.wiki_id).await;
    let (status, _ctype, body) = subscribe_changes(&s, "").await;
    assert_eq!(status, 200);
    let frames = parse_sse(&body);
    let mut all_ids: Vec<String> = Vec::new();
    let mut witnessed = 0usize;
    for (label, frame) in &frames {
        if label != "change" {
            continue;
        }
        let frame_ids = check_edge_identities(frame, &mut all_ids);
        if !frame_ids.is_empty() {
            witnessed += 1;
            // §3.7's term order, on a live edge: source document id, source node
            // id, target document id, target node id, EdgeKind, relationType.
            let terms: Vec<serde_json::Value> =
                serde_json::from_str(&frame_ids[0]).expect("the identity parses as JSON");
            assert_eq!(
                terms[0], s.document_id,
                "term 1 is the source document id (opaque inner string)"
            );
            assert_eq!(
                terms[2], s.document_id,
                "term 3 is the target document id (opaque inner string)"
            );
        }
    }
    assert_eq!(
        witnessed, 1,
        "exactly the updateDocument commit reports the four real edges; the create entries \
         report the empty array (§2.2's \"possibly empty\")"
    );
    assert_eq!(
        all_ids.len(),
        4,
        "the four distinct structural edges of the updated document: {all_ids:?}"
    );
    assert!(
        all_ids.iter().any(|t| t.contains("\"DocHead\"")),
        "the document's doc-head edge is reported: {all_ids:?}"
    );
    assert!(
        all_ids.iter().any(|t| t.contains("\"DocEnd\"")),
        "the document's doc-end edge is reported: {all_ids:?}"
    );
    assert!(
        all_ids
            .iter()
            .any(|t| t.contains("\"Relation\"") && t.contains("\"supports\"")),
        "a Relation edge carries its relationType as the sixth (nullable) term: {all_ids:?}"
    );
}

/// §2.3 / §3.10 item 1 (H6) — the feed has **no READY gate**: on a provider-absent
/// (not-READY) store the subscription still yields the `cursor` frame and is
/// **never** `503`/`engine_unavailable`.
#[tokio::test]
async fn u4_changes_has_no_ready_gate() {
    let (guard, base) = spawn_server().await;
    let client = authed_client(&base);
    // The provider-free boot is Unavailable/Degraded (never Ready).
    let status_body = client
        .get(format!("{base}/engine/status"))
        .send()
        .await
        .expect("GET /engine/status")
        .text()
        .await
        .expect("status body");
    let report: serde_json::Value =
        serde_json::from_str(&status_body).expect("status report is JSON");
    assert_ne!(
        report["state"], "ready",
        "the provider-free boot is not READY (the precondition of this test)"
    );
    let s = Seeded {
        client,
        base,
        wiki_id: String::new(),
        document_id: String::new(),
    };
    let (status, _ctype, body) = subscribe_changes(&s, "").await;
    assert_eq!(
        status, 200,
        "the feed is servable without a READY gate (MUST NOT return EngineUnavailable)"
    );
    let frames = parse_sse(&body);
    assert_eq!(
        frames.first().map(|(label, _)| label.as_str()),
        Some("cursor"),
        "a cold-start subscription on a not-READY store learns the cursor"
    );
    drop(guard);
}

/// §3.10 item 2 / `P-IM-32` (H7) — an unknown query param is **ignored**: there
/// is no `?since=` backfill and no replay log, so the frame set is identical with
/// and without the param, and the param itself is never a 400.
#[tokio::test]
async fn u4_changes_ignores_unknown_query_params() {
    let (_guard, s) = seeded_server().await;
    let (plain_status, _c1, plain) = subscribe_changes(&s, "").await;
    let (param_status, _c2, with_param) = subscribe_changes(&s, "since=1&unknown=2").await;
    assert_eq!(plain_status, 200);
    assert_eq!(
        param_status, 200,
        "an unknown param is ignored, never a 400 for the param itself"
    );
    assert_eq!(
        parse_sse(&plain).len(),
        parse_sse(&with_param).len(),
        "no frame is produced for a replayed/backfilled request"
    );
}

// ===========================================================================
// §3.6 — the change-frame codec (lib level).
// ===========================================================================

/// The canonical single-event frame text: `event: <t>\ndata: <json>\n\n`.
fn frame(label: &str, data: &serde_json::Value) -> String {
    format!("event: {label}\ndata: {data}\n\n")
}

/// A canonical `change` data body under §3.6's wire keys.
fn change_data(
    cursor: &str,
    wiki_id: serde_json::Value,
    kind: &str,
    node_ids: Vec<&str>,
    edge_ids: Vec<&str>,
) -> serde_json::Value {
    serde_json::json!({
        "type": "change",
        "cursor": cursor,
        "wikiId": wiki_id,
        "kind": kind,
        "nodeIds": node_ids,
        "edgeIds": edge_ids,
        "timestamp": "2026-09-22T00:00:00Z",
    })
}

/// §2.3 / §3.6 (D1) — a well-formed `cursor` frame decodes to the `Cursor`
/// variant and its cursor round-trips byte-for-byte.
#[test]
fn u4_decode_change_event_cursor_frame_round_trips() {
    let data = serde_json::json!({"type": "cursor", "cursor": "7"});
    match decode_change_event(&frame("cursor", &data)) {
        Ok(ChangeEvent::Cursor { cursor }) => assert_eq!(cursor, "7"),
        other => panic!("a cursor frame must decode to the Cursor variant: {other:?}"),
    }
    let zero = serde_json::json!({"type": "cursor", "cursor": "0"});
    match decode_change_event(&frame("cursor", &zero)) {
        Ok(ChangeEvent::Cursor { cursor }) => assert_eq!(cursor, "0"),
        other => panic!("a cold-start cursor frame decodes: {other:?}"),
    }
}

/// §2.3 / §3.6 (D2) — a well-formed `change` frame decodes and `decode(encode(x))
/// == x` **element-wise** over the wire key set (camelCase keys; the Rust field
/// names are the Implementer's, per §2.3's pin).
#[test]
fn u4_decode_change_event_change_frame_round_trips() {
    let data = change_data(
        "12",
        serde_json::json!("wiki-a"),
        "create_document",
        vec!["node-1", "node-2"],
        vec![],
    );
    let text = frame("change", &data);
    let decoded = decode_change_event(&text).expect("a well-formed change frame decodes");
    match decoded {
        ChangeEvent::Change {
            cursor,
            wiki_id,
            kind,
            node_ids,
            edge_ids,
            timestamp,
        } => {
            assert_eq!(cursor, "12");
            assert_eq!(wiki_id.as_deref(), Some("wiki-a"));
            assert_eq!(kind, "create_document");
            assert_eq!(node_ids, vec!["node-1".to_string(), "node-2".to_string()]);
            assert!(edge_ids.is_empty());
            assert_eq!(timestamp, "2026-09-22T00:00:00Z");
        }
        other => panic!("expected the Change variant, got {other:?}"),
    }
    // The same frame with the Relation-shaped edge identity term set.
    let identity = r#"["d1","n1","d2","n2","Relation","relates"]"#;
    let data = change_data(
        "13",
        serde_json::json!("wiki-a"),
        "add_triple",
        vec![],
        vec![identity],
    );
    match decode_change_event(&frame("change", &data)).expect("well-formed") {
        ChangeEvent::Change { edge_ids, .. } => assert_eq!(edge_ids, vec![identity.to_string()]),
        other => panic!("expected the Change variant, got {other:?}"),
    }
}

/// §3.6 (D7) — `wikiId` is nullable and `null`-preserving. This is a
/// **shape/round-trip** assertion only: §3.8 makes the `null` case
/// documented-but-unreachable (`null` must never be fabricated as a live state).
#[test]
fn u4_decode_change_event_null_wiki_id_is_preserved() {
    let data = change_data("3", serde_json::Value::Null, "create_wiki", vec![], vec![]);
    match decode_change_event(&frame("change", &data)).expect("a null-wikiId frame decodes") {
        ChangeEvent::Change { wiki_id, .. } => {
            assert_eq!(
                wiki_id, None,
                "`null` is preserved as `None`, not fabricated"
            );
        }
        other => panic!("expected the Change variant, got {other:?}"),
    }
}

/// §3.6 (D3) — a label/type mismatch ⇒ `EventTypeMismatch`.
#[test]
fn u4_decode_change_event_event_type_mismatch() {
    let data = serde_json::json!({"type": "cursor", "cursor": "1"});
    match decode_change_event(&frame("change", &data)) {
        Err(DecodeError::EventTypeMismatch { event, data_type }) => {
            assert_eq!(event, "change");
            assert_eq!(data_type, "cursor");
        }
        other => panic!("a label/type mismatch is EventTypeMismatch, got {other:?}"),
    }
}

/// §3.6 (D4) — a malformed JSON line ⇒ `InvalidJson`, never a panic.
#[test]
fn u4_decode_change_event_malformed_json() {
    let malformed = "event: change\ndata: {not json\n\n";
    match decode_change_event(malformed) {
        Err(DecodeError::InvalidJson(_)) => {}
        other => panic!("malformed JSON is InvalidJson, got {other:?}"),
    }
    // A frame whose data JSON carries no string `type` is malformed too.
    let no_type = "event: change\ndata: {\"cursor\":\"1\"}\n\n";
    assert!(
        matches!(
            decode_change_event(no_type),
            Err(DecodeError::InvalidJson(_))
        ),
        "a data body without a string type is not a well-formed frame"
    );
}

/// §2.3 / §3.6 (D5) — `decode_change_event` **never** accepts a
/// `result`/`done`/`error` frame (⇒ `UnknownType`/`EventTypeMismatch`, the F2 §8
/// family rules), and the decoder never panics.
#[test]
fn u4_decode_change_event_never_accepts_a_ragchunk_frame() {
    let done = serde_json::json!({"type": "done"});
    match decode_change_event(&frame("done", &done)) {
        Ok(other) => panic!("a done frame is never Ok: {other:?}"),
        Err(DecodeError::EventTypeMismatch { .. }) | Err(DecodeError::UnknownType(_)) => {}
        Err(other) => panic!("unexpected decode error for a done frame: {other:?}"),
    }
    let error = serde_json::json!({"type": "error", "code": "engine_error", "message": "m"});
    match decode_change_event(&frame("error", &error)) {
        Ok(other) => panic!("an error frame is never Ok: {other:?}"),
        Err(DecodeError::EventTypeMismatch { .. }) | Err(DecodeError::UnknownType(_)) => {}
        Err(other) => panic!("unexpected decode error for an error frame: {other:?}"),
    }
    let result = serde_json::json!({"type": "result", "result": {}});
    match decode_change_event(&frame("result", &result)) {
        Ok(other) => panic!("a result frame is never Ok: {other:?}"),
        Err(DecodeError::EventTypeMismatch { .. }) | Err(DecodeError::UnknownType(_)) => {}
        Err(other) => panic!("unexpected decode error for a result frame: {other:?}"),
    }
    // The refusal's transport code is not a §11 code, so an `error` carrying it
    // is not decodable as a change frame either (a negative probe of E11).
    let refusal = serde_json::json!({"type": "error", "code": "resync_required", "message": "m"});
    match decode_change_event(&frame("error", &refusal)) {
        Ok(other) => panic!("the transport refusal is never a change frame: {other:?}"),
        Err(DecodeError::EventTypeMismatch { .. }) | Err(DecodeError::UnknownType(_)) => {}
        Err(other) => panic!("unexpected decode error: {other:?}"),
    }
}

/// §3.6 (D6) — **never** an `Ok` for a frame that violates the exact field set: a
/// missing key and an additive key are both rejected.
#[test]
fn u4_decode_change_event_rejects_an_inexact_field_set() {
    // Missing `timestamp`.
    let missing = serde_json::json!({
        "type": "change",
        "cursor": "1",
        "wikiId": "w",
        "kind": "create_wiki",
        "nodeIds": [],
        "edgeIds": [],
    });
    assert!(
        !matches!(
            decode_change_event(&frame("change", &missing)),
            Ok(ChangeEvent::Change { .. })
        ),
        "a frame missing a pinned key must not decode to a Change"
    );
    // An additive key.
    let additive = serde_json::json!({
        "type": "change",
        "cursor": "1",
        "wikiId": "w",
        "kind": "create_wiki",
        "nodeIds": [],
        "edgeIds": [],
        "timestamp": "2026-09-22T00:00:00Z",
        "extra": "nope",
    });
    assert!(
        !matches!(
            decode_change_event(&frame("change", &additive)),
            Ok(ChangeEvent::Change { .. })
        ),
        "no additive key is admitted (the field set is EXACT)"
    );
    // A wrongly-typed key.
    let wrong_type = serde_json::json!({
        "type": "change",
        "cursor": 1,
        "wikiId": "w",
        "kind": "create_wiki",
        "nodeIds": [],
        "edgeIds": [],
        "timestamp": "2026-09-22T00:00:00Z",
    });
    assert!(
        !matches!(
            decode_change_event(&frame("change", &wrong_type)),
            Ok(ChangeEvent::Change { .. })
        ),
        "`cursor` is a string, non-null"
    );
}

/// §2.3 / `P-IM-31` (D8) — `decode_event` (the `RagChunk` decoder) **MUST**
/// reject every `cursor`/`change` frame as `UnknownType`: the change family is a
/// NEW family, separate from the `RagChunk` one.
#[test]
fn u4_ragchunk_decoder_rejects_the_change_family() {
    let cursor = serde_json::json!({"type": "cursor", "cursor": "1"});
    match gnosis::wire::sse::decode_event(&frame("cursor", &cursor)) {
        Err(DecodeError::UnknownType(t)) => assert_eq!(t, "cursor"),
        other => panic!("the RagChunk decoder rejects a cursor frame: {other:?}"),
    }
    let change = change_data("1", serde_json::json!("w"), "create_wiki", vec![], vec![]);
    match gnosis::wire::sse::decode_event(&frame("change", &change)) {
        Err(DecodeError::UnknownType(t)) => assert_eq!(t, "change"),
        other => panic!("the RagChunk decoder rejects a change frame: {other:?}"),
    }
}

// ===========================================================================
// §3.7 — the `edgeIds` identity encoding (wire-observable).
// ===========================================================================
//
// **Why this section is wire-observable only.** §3.7 pins the identity's
// ENCODING but names no encoder symbol: §2.1 pins three `LegacyStore::` items and
// `decode_change_event`, and nothing else on the identity path. So the identity
// is asserted over the frames the engine emits (`edgeIds`), never by calling an
// invented lib function (see G2 in the module head).

/// §3.7 — the delimiter-collision adversarial input survives the encoding: an
/// opaque id carrying `:`/`,`/`"`/`\` cannot make an identity ambiguous, because
/// the identity is a **JSON** array, not a delimited flat string.
#[test]
fn u4_edge_identity_encoding_is_json_not_delimited() {
    // The encoding's grammar, asserted exactly as §3.7 pins it: a single-line,
    // non-pretty canonical JSON array of the six structural terms.
    let identity = r#"["doc:a,b\"x\\","node:1","doc:b","node,2","Link",null]"#;
    let terms: Vec<serde_json::Value> = serde_json::from_str(identity)
        .unwrap_or_else(|e| panic!("an edgeId is always serde_json-parseable ({e}): {identity}"));
    assert_eq!(terms.len(), 6, "the six structural terms");
    assert_eq!(terms[0].as_str(), Some("doc:a,b\"x\\"));
    assert_eq!(terms[1].as_str(), Some("node:1"));
    assert_eq!(terms[5], serde_json::Value::Null);
    assert!(
        !identity.contains('\n'),
        "the rendering is single-line, never pretty-printed"
    );
    // The refused alternative: a colon/comma-delimited flat string is ambiguous
    // whenever an opaque id carries the delimiter — the class §3.7 rejects.
    let ambiguous = "doc:a:node:1:doc:b:node,2:Link";
    assert_ne!(
        ambiguous.split(':').count(),
        6,
        "a delimited flat string cannot carry a delimiter-bearing id (the refused class)"
    );
    let a = r#"["d:x","n","d2","n2","Link",null]"#;
    let b = r#"["d","x:n","d2","n2","Link",null]"#;
    let parse = |t: &str| -> Vec<serde_json::Value> { serde_json::from_str(t).expect("json") };
    assert_ne!(
        parse(a),
        parse(b),
        "two distinct edges differing only inside an id never collide under the JSON encoding"
    );
    let flat = |t: &str| t.trim_matches(|c| c == '[' || c == ']').replace('"', "");
    assert_ne!(
        flat(a),
        flat(b),
        "the JSON identity is injective over the two terms it must distinguish"
    );
}

// ===========================================================================
// §3.9 / §4 / §7 — same-unit obligations and the cross-cutting negatives.
// ===========================================================================

/// §3.9 / §6.4 / `P-IM-32` (I3, E11) — the refusal's code is a **transport-level**
/// code: `StoreError::from_wire("resync_required", _) == None`, it is absent from
/// the §11 code table, and no `StoreError` variant's `wire_code()` renders it.
#[test]
fn u4_resync_required_is_not_a_section11_code() {
    assert!(
        gnosis::error::from_wire("resync_required", Some("detail")).is_none(),
        "`resync_required` is not a §11 code"
    );
    for row in gnosis::error::code_table() {
        assert_ne!(
            row.code, "resync_required",
            "the refusal is not a §11 row (no new wire code, E11)"
        );
    }
    // Every §11 row's round trip still resolves (the map is unchanged by U4).
    for row in gnosis::error::code_table() {
        assert_eq!(
            row.code,
            row.code.to_lowercase(),
            "codes are stable literals"
        );
    }
}

/// §4.3 site 1 / §7 (I4) — the route table's three new rows are present and the
/// table has the landed **17** rows (`14 + 3`), with the 14 pre-growth rows
/// verbatim (no reordering) and the 11 CRUD paths untouched.
#[test]
fn u4_route_table_has_the_17_rows_pinned_by_the_contract() {
    let table = route_bijection();
    let paths: Vec<&str> = table.iter().map(|(p, _)| *p).collect();
    for pinned in [
        ("GET /changes", "changes_feed"),
        ("GET /wikis/:id/nodes", "list_wiki_nodes"),
        ("GET /wikis/:id/edges", "list_wiki_edges"),
    ] {
        assert!(
            table.contains(&pinned),
            "U4's route row {pinned:?} must be in route_bijection()"
        );
    }
    assert_eq!(
        table.len(),
        22,
        "the routing table grows 14 ⇒ 17 ⇒ 22 (14 pre-growth + U4's 3 + A2's 4)"
    );
    // No existing row moved: the pre-growth rows keep their order.
    let pre_growth = [
        "POST /documents",
        "GET /documents/:id",
        "POST /documents/:id/update",
        "DELETE /documents/:id",
        "POST /documents/:id/publish",
        "POST /documents/:id/unpublish",
        "POST /documents/:id/archive",
        "GET /documents",
        "POST /wikis",
        "GET /wikis/:id",
        "GET /wikis",
        "POST /rag/query",
        "GET /rag/stream",
        "GET /engine/status",
    ];
    for (i, path) in pre_growth.iter().enumerate() {
        assert_eq!(
            paths[i], *path,
            "row {i} must not be reordered (the verbatim-equality guard)"
        );
    }
    // The 11 CRUD paths equal the P1a ENGINE_ENDPOINTS paths verbatim, and U4
    // grows no CRUD method.
    let engine_paths: Vec<&str> = gnosis::wire::crud::ENGINE_ENDPOINTS
        .iter()
        .map(|(p, _)| *p)
        .collect();
    assert_eq!(engine_paths.len(), 11, "U4 adds no CRUD method");
    for p in &engine_paths {
        assert!(
            paths.contains(p),
            "CRUD path {p} stays in the routing table verbatim"
        );
    }
}

/// §3.10 item 8 / §6.4 (I5) — no refused route or form appears: no
/// `/snapshot?revision=`, no point-in-time read, no `?since=` backfill route, no
/// store-wide revision surface.
#[test]
fn u4_no_refused_route_or_form_appears() {
    let table = route_bijection();
    let paths: Vec<&str> = table.iter().map(|(p, _)| *p).collect();
    for refused in ["GET /snapshot", "POST /snapshot", "GET /changes/replay"] {
        assert!(
            !paths.contains(&refused),
            "the refused route {refused} must not exist"
        );
    }
    for (path, handler) in table {
        assert!(
            !path.contains("revision") && !path.contains("since"),
            "no point-in-time/as-of form on any route: {path}"
        );
        assert!(
            !handler.contains("stale_revision") && !handler.contains("snapshot"),
            "no refused handler surface: {handler}"
        );
    }
    let changes_handlers: Vec<&str> = table
        .iter()
        .filter(|(p, _)| *p == "GET /changes")
        .map(|(_, h)| *h)
        .collect();
    assert_eq!(
        changes_handlers,
        vec!["changes_feed"],
        "the feed has exactly one handler and no replay variant"
    );
}

// ===========================================================================
// §6.2 — the paged wiki-scoped reads (route level).
// ===========================================================================

/// §6.2 / §2.2 (P1) — the happy page shape: exactly the six pinned fields, with
/// the four `DocumentList` bounds fields plus `cursor`/`watermark`, plain JSON
/// (no `result`/`error` discriminator, no envelope).
#[tokio::test]
async fn u4_page_shape_is_the_pinned_six_field_object() {
    for kind in PAGE_KINDS {
        let (_guard, s) = seeded_server().await;
        let (status, body) = read_page(&s, kind, &s.wiki_id, "page=1&page_size=2").await;
        assert_eq!(status, 200, "the {kind} route is a plain JSON 200");
        let obj = body.as_object().expect("the page is a JSON object");
        let mut keys: Vec<&str> = obj.keys().map(|k| k.as_str()).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            vec!["cursor", "items", "page", "page_size", "total", "watermark"],
            "the page carries exactly the pinned fields ({kind}): {body}"
        );
        assert!(
            obj["items"].is_array(),
            "items is an array of Node/Edge bodies ({kind})"
        );
        assert!(obj["total"].is_u64(), "total is a u64 ({kind})");
        assert!(obj["page"].is_u64(), "page is a u64 ({kind})");
        assert!(obj["page_size"].is_u64(), "page_size is a u64 ({kind})");
        assert!(obj["cursor"].is_string(), "cursor is a string ({kind})");
        assert!(
            obj["watermark"].is_string(),
            "watermark is a string ({kind})"
        );
        assert!(
            !obj.contains_key("result") && !obj.contains_key("error"),
            "a paged read is plain JSON, not an envelope ({kind})"
        );
    }
}

/// §2.2 / §3.4 (P2) — `page`/`page_size` are echoed as the **effective** values,
/// and the item count never exceeds `page_size`.
#[tokio::test]
async fn u4_page_echoes_the_effective_page_and_page_size() {
    for kind in PAGE_KINDS {
        let (_guard, s) = seeded_server().await;
        let (status, body) = read_page(&s, kind, &s.wiki_id, "page=1&page_size=7").await;
        assert_eq!(status, 200);
        assert_eq!(body["page"], 1, "the effective page ({kind})");
        assert_eq!(body["page_size"], 7, "the effective page_size ({kind})");
        let items = body["items"].as_array().expect("items").len() as u64;
        assert!(
            items <= body["page_size"].as_u64().expect("page_size"),
            "0 ≤ len(items) ≤ page_size ({kind})"
        );
    }
}

/// §3.5 / §2.2 (P3) — the page response's `cursor` is the resume token
/// `"<watermark>:<page + 1>"`: a decimal watermark, one colon, a decimal 1-based
/// next page.
#[tokio::test]
async fn u4_resume_token_is_watermark_colon_next_page() {
    for kind in PAGE_KINDS {
        let (_guard, s) = seeded_server().await;
        let (status, body) = read_page(&s, kind, &s.wiki_id, "page=1&page_size=1").await;
        assert_eq!(status, 200);
        let (token_watermark, next_page) = resume_token(&body);
        assert_eq!(
            token_watermark,
            body["watermark"].as_str().expect("watermark"),
            "the resume token's watermark segment is the served watermark ({kind})"
        );
        assert_eq!(
            next_page,
            body["page"].as_u64().expect("page") + 1,
            "the token carries the 1-based page the consumer should request next ({kind})"
        );
        assert_eq!(
            paged_watermark(&body),
            token_watermark.parse::<u64>().expect("decimal watermark"),
            "the watermark is a decimal seq rendering ({kind})"
        );
    }
}

/// §3.3 item 5 (P4) — within the retained window's wiki-scoped set the page order
/// is deterministic and stable across two reads of an unchanged store.
#[tokio::test]
async fn u4_quiescent_store_order_is_stable_across_two_reads() {
    for kind in PAGE_KINDS {
        let (_guard, s) = seeded_server().await;
        let (s1, first) = read_page(&s, kind, &s.wiki_id, "page=1&page_size=100").await;
        let (s2, second) = read_page(&s, kind, &s.wiki_id, "page=1&page_size=100").await;
        assert_eq!(s1, 200);
        assert_eq!(s2, 200);
        assert_eq!(
            first["items"], second["items"],
            "a quiescent store's page order is stable ({kind})"
        );
        assert_eq!(first["total"], second["total"], "total is stable ({kind})");
        assert_eq!(
            first["watermark"], second["watermark"],
            "no commit intervened, so the watermark is unchanged ({kind})"
        );
    }
}

/// §3.4 / §6.2 (P5) — a valid wiki with no nodes/edges ⇒ **200** with `items: []`
/// and `total: 0` (not a fail-state).
#[tokio::test]
async fn u4_empty_wiki_is_200_with_empty_items_and_zero_total() {
    for kind in PAGE_KINDS {
        let (_guard, s) = empty_wiki_server().await;
        let (status, body) = read_page(&s, kind, &s.wiki_id, "").await;
        assert_eq!(status, 200, "an empty wiki is not a fail-state ({kind})");
        assert_eq!(
            body["items"],
            serde_json::json!([]),
            "items is empty ({kind})"
        );
        assert_eq!(body["total"], 0, "total is 0 ({kind})");
    }
}

/// §3.3 item 3 / §6.2 (P6) — a page index beyond the end returns an **empty
/// `items` with the correct `total`**, never an error, and `total` is unchanged
/// from page 1.
#[tokio::test]
async fn u4_beyond_the_last_page_is_empty_items_with_the_correct_total() {
    for kind in PAGE_KINDS {
        let (_guard, s) = seeded_server().await;
        let (first_status, first) = read_page(&s, kind, &s.wiki_id, "page=1&page_size=1").await;
        assert_eq!(first_status, 200);
        let (status, body) = read_page(&s, kind, &s.wiki_id, "page=9999&page_size=1").await;
        assert_eq!(status, 200, "beyond the end is never an error ({kind})");
        assert_eq!(
            body["items"],
            serde_json::json!([]),
            "items is empty beyond the last page ({kind})"
        );
        assert_eq!(
            body["total"], first["total"],
            "the correct total is still reported ({kind})"
        );
        assert_eq!(body["page"], 9999, "the effective page is echoed ({kind})");
    }
}

/// §3.4 / §2.2 (P7) — absent `page`/`page_size` resolve to the pinned defaults
/// `1`/`20`, and both are echoed.
#[tokio::test]
async fn u4_defaults_are_page_1_and_page_size_20() {
    for kind in PAGE_KINDS {
        let (_guard, s) = seeded_server().await;
        let (status, body) = read_page(&s, kind, &s.wiki_id, "").await;
        assert_eq!(status, 200);
        assert_eq!(body["page"], 1, "`page` absent ⇒ 1 ({kind})");
        assert_eq!(body["page_size"], 20, "`page_size` absent ⇒ 20 ({kind})");
    }
}

/// §3.4 (P8) — the boundary `page_size == 100` is allowed and echoed, and no
/// response ever carries more than 100 items.
#[tokio::test]
async fn u4_boundary_page_size_100_is_allowed() {
    for kind in PAGE_KINDS {
        let (_guard, s) = seeded_server().await;
        let (status, body) = read_page(&s, kind, &s.wiki_id, "page=1&page_size=100").await;
        assert_eq!(status, 200, "page_size == 100 is inside the cap ({kind})");
        assert_eq!(
            body["page_size"], 100,
            "the effective value is echoed ({kind})"
        );
        let items = body["items"].as_array().expect("items").len();
        assert!(
            items <= 100,
            "no response carries more than 100 items ({kind})"
        );
    }
}

/// §3.3 item 1 / `P-IM-27` (P9) — every page carries a per-page coherence
/// watermark that is the store's committed `seq` (`epoch()`), and `total` is the
/// count of that same snapshot: the watermark is consistent with the store's own
/// cursor-first frame.
#[tokio::test]
async fn u4_every_page_carries_a_watermark_consistent_with_the_store() {
    for kind in PAGE_KINDS {
        let (_guard, s) = seeded_server().await;
        let head: u64 = {
            let (status, _ctype, body) = subscribe_changes(&s, "").await;
            assert_eq!(status, 200);
            parse_sse(&body)[0].1["cursor"]
                .as_str()
                .expect("cursor")
                .parse()
                .expect("decimal")
        };
        let (status, body) = read_page(&s, kind, &s.wiki_id, "page=1&page_size=2").await;
        assert_eq!(status, 200);
        let watermark = paged_watermark(&body);
        assert!(
            watermark <= head,
            "the page's watermark is a committed seq, not ahead of the head ({kind}): {watermark} vs {head}"
        );
        assert!(
            body["total"].is_u64(),
            "total is the count of the same snapshot T(w) ({kind})"
        );
    }
}

// ===========================================================================
// §6.2 — the paged reads' fail states.
// ===========================================================================

/// §3.4 / §6.2 (F1) — `page_size` outside `1..=100` ⇒ **400** with the pinned
/// message `"page must be >= 1 and page_size must be in 1..=100"` (the same
/// outcome and message `listDocuments` renders).
#[tokio::test]
async fn u4_over_cap_page_size_is_the_pinned_validation_error() {
    for kind in PAGE_KINDS {
        for size in ["0", "101", "1000", "18446744073709551615"] {
            let (_guard, s) = seeded_server().await;
            let (status, body) =
                read_page(&s, kind, &s.wiki_id, &format!("page=1&page_size={size}")).await;
            assert_eq!(
                status, 400,
                "page_size {size} is outside 1..=100 ({kind}): {body}"
            );
            assert_eq!(body["code"], "validation_error", "the §11 code ({kind})");
            assert_eq!(
                body["message"], "page must be >= 1 and page_size must be in 1..=100",
                "the pinned message ({kind})"
            );
        }
    }
}

/// §3.4 / §6.2 (F2) — `page < 1` ⇒ **400** with the same pinned message.
#[tokio::test]
async fn u4_page_below_one_is_the_pinned_validation_error() {
    for kind in PAGE_KINDS {
        let (_guard, s) = seeded_server().await;
        let (status, body) = read_page(&s, kind, &s.wiki_id, "page=0&page_size=20").await;
        assert_eq!(status, 400, "page 0 is out of range ({kind})");
        assert_eq!(body["code"], "validation_error", "the §11 code ({kind})");
        assert_eq!(
            body["message"], "page must be >= 1 and page_size must be in 1..=100",
            "the same message as the over-cap case ({kind})"
        );
    }
}

/// §3.4 (F3) — the two routes render the **same** bounds outcome (one rule, two
/// paths).
#[tokio::test]
async fn u4_bounds_outcome_is_identical_on_both_routes() {
    let (_g1, s1) = seeded_server().await;
    let (nodes_status, nodes_body) =
        read_page(&s1, "nodes", &s1.wiki_id, "page=1&page_size=1000").await;
    let (edges_status, edges_body) =
        read_page(&s1, "edges", &s1.wiki_id, "page=1&page_size=1000").await;
    assert_eq!(nodes_status, edges_status, "the same status on both routes");
    assert_eq!(nodes_body["code"], edges_body["code"], "the same code");
    assert_eq!(
        nodes_body["message"], edges_body["message"],
        "the same pinned message"
    );
    assert_eq!(
        nodes_body.as_object().map(|o| o.keys().count()),
        Some(2),
        "the transport body is the non-envelope {{\"code\",\"message\"}} pair"
    );
}

/// §3.4 / §6.2 (F4) — an unknown wiki is not a new outcome: `WikiNotFound` ⇒
/// **404** `wiki_not_found` (FS-2, the existing §11 row).
#[tokio::test]
async fn u4_unknown_wiki_is_404_wiki_not_found() {
    for kind in PAGE_KINDS {
        let (_guard, s) = seeded_server().await;
        let (status, body) = read_page(&s, kind, "no-such-wiki", "page=1&page_size=20").await;
        assert_eq!(status, 404, "an unknown wiki is FS-2 ({kind})");
        assert_eq!(
            body["code"], "wiki_not_found",
            "the existing §11 row ({kind})"
        );
        assert!(
            body["message"].is_string(),
            "the transport body carries a detail message ({kind})"
        );
    }
}

/// §3.4 (F5) — **over-cap is a fail-state, never a silent truncation**: a
/// `page_size` of 1000 is answered by the pinned error, **never** by the first
/// 100 rows (the "defect, not a residual" class).
#[tokio::test]
async fn u4_over_cap_never_truncates_to_the_cap() {
    for kind in PAGE_KINDS {
        let (_guard, s) = seeded_server().await;
        let (status, body) = read_page(&s, kind, &s.wiki_id, "page=1&page_size=1000").await;
        assert_ne!(
            status, 200,
            "an over-cap page_size is never answered with a 200 ({kind})"
        );
        assert_eq!(status, 400, "the pinned bounds outcome ({kind})");
        assert!(
            body.get("items").is_none(),
            "no truncated item list is ever returned ({kind}): {body}"
        );
        assert_eq!(
            body["code"], "validation_error",
            "the truncation class is the pinned error ({kind})"
        );
    }
}

/// §3.4 / §6.2 / §3.10 item 7 (F6) — an unknown query param is **ignored** ⇒ that
/// value's default; it is never a 400 for the param itself.
#[tokio::test]
async fn u4_unknown_query_params_are_ignored() {
    for kind in PAGE_KINDS {
        let (_guard, s) = seeded_server().await;
        let (plain_status, plain) = read_page(&s, kind, &s.wiki_id, "").await;
        let (param_status, with_param) =
            read_page(&s, kind, &s.wiki_id, "bogus=1&since=9&page_sizee=3").await;
        assert_eq!(plain_status, 200);
        assert_eq!(
            param_status, 200,
            "an unknown param must not fail the request ({kind})"
        );
        assert_eq!(
            with_param["page"], plain["page"],
            "the ignored param leaves the resolved default in place ({kind})"
        );
        assert_eq!(
            with_param["page_size"], plain["page_size"],
            "the ignored param leaves the resolved default in place ({kind})"
        );
        assert_eq!(
            with_param["items"], plain["items"],
            "the response is unaffected by the unknown param ({kind})"
        );
    }
}
