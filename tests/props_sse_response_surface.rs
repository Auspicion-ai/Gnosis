//! **`SSE-RESPONSE-SURFACE`** — the `/rag/stream` SSE media-type drift closure —
//! the **typed §5.x register's executed layer** (`tests/props_sse_response_surface.rs`).
//!
//! Contract: **`docs/specs/sse-response-surface.md`** — every state, fail-state,
//! frame byte, probe shape and instrument below is derived from that file ALONE
//! (§14 is the derivation list written for the TestWriter, §5 the register, §7 the
//! red-set shape and the copied instruments' homes, §4 the clause-level behaviour,
//! §8 the bin source-text witnesses).
//!
//! Implements **every** row of §5.1 — `P-IM-49`, `P-SM-13`, `P-TP-11` — as one
//! `#[test]` per row, plus the unit's **4th budget-discipline witness**
//! (§5.4 item 6). No third-party PBT crate, no new dependency. **This target carries
//! exactly the FOUR test fns §7.3/§13 declare** (3 row fns + the budget fn): the
//! budget witness's *scope note* (§5.4 item 6's ledger clause — this unit's `47` does
//! not join the five-unit `1592` binary ledger) is **folded into that fn and printed**
//! there, so the target carries no fifth fn and **no constant-vs-constant comparison
//! reads as a guard** (§5.4 item 2).
//!
//! # The declared register table (§5.1 reproduced, not copied)
//!
//! | Row | kind | `tag` | Cap | Executed | `strat:` id |
//! | --- | --- | --- | --- | --- | --- |
//! | `P-IM-49` | IM | `SSEPIM49` | 15 | 8 | `strat:sse-success-media-type` |
//! | `P-SM-13` | SM | `SSEPSM13` | 20 | 9 | `strat:sse-pre-stream-error-media-type` |
//! | `P-TP-11` | TP | `SSEPTP11` | 12 | 5 | `strat:sse-response-construction-witness` |
//!
//! **`Σ caps = 15 + 20 + 12 = 47 ≤ 400`** ✔, **every cap `≤ 100`** ✔ (max 15),
//! **kind tally `IM × 1 · SM × 1 · TP × 1 = 3` rows ≤ 8** ✔ — §5.2's own
//! arithmetic, reproduced from §5.1's own terms. **`Σ executed = 8 + 9 + 5 = 22`**
//! (the corpus shape §5.4 item 8 fixes: `P-IM-49` 8, `P-SM-13` 9, `P-TP-11` 5),
//! and every term `≤` its own cap ✔. **The executed Σ's literal is the RED run's
//! own reading (§5.4 item 7), written as a constant at red time and re-confirmed
//! at greens — a greens-stage reading that differs from it is a row failure, not a
//! licence to re-pin.**
//!
//! The caps and the executed counts live in **separate** constants (§5.4 item 2,
//! the H6 rule), so **no budget guard is a constant-vs-constant tautology**: each
//! row compares its own **runtime** counter against its declared literal in
//! `verdict` before reporting, which is what makes the literal a claim the row
//! itself enforces.
//!
//! # The `tag` and `strat:` id rule (§5.3)
//!
//! The three `tag`s are pairwise distinct, each mixed into its row's seed through
//! `row_seed(tag) = splitmix64(SEED ^ tag)`, and the three `strat:` ids are
//! pairwise distinct with **no cell beginning with its own `strat:` id**.
//!
//! # The two instrument traps (§7.2) — both avoided, deliberately
//!
//! 1. **No count-site.** This target adds **no** `.len()`-shaped count of
//!    `route_bijection()` or `ENGINE_ENDPOINTS`. The sweep in `tests/props_a2.rs`
//!    classifies such a site by its receiver, the class names in its enclosing fn
//!    or the count expression's own shape; the only `.len()` sites here are
//!    `caps`/`executed` **vector** lengths with non-route literals. Neither class
//!    name appears anywhere in this file.
//! 2. **No new configuration read in the bin.** The two arms and the helper read
//!    nothing from the environment (`std::env::var(` stays `4` over the bin). This
//!    **target's own** environment use is **nil**: the copied spawn helper spawns the
//!    child with an **explicit** environment (`Command::env_remove` for the provider
//!    vars, the U6 knob and the store path, then `extra` applied) and takes the
//!    child's stderr as **`Stdio::null()`** — it writes **no stderr temp file**, so
//!    this target carries no `std::env::` call at all. (The landed helper's
//!    `std::env::temp_dir()` use is **not** copied; had it been, it too would be
//!    covered by no sweep, because no sweep in the tree walks `tests/` for
//!    environment reads — §7.2 trap 2's scope note.)
//!
//! # The copied instruments (§7.5 — each copy owned by the target that needs it)
//!
//! Each `tests/*.rs` file is its own crate, so nothing is importable across
//! targets. This target carries its own private copies of: the **single-value
//! header reader** (`header_count`, the `props_auth.rs:551-556` semantics — one
//! entry per header LINE, so a duplicate/extra `content-type` is observable), the
//! **chunked de-framer** (`dechunk`, the `blind_auth_transport_greens.rs:2108-2138`
//! shape, tolerant of a truncated final chunk and the identity on a
//! length-delimited body), the **comment stripper** (`strip_comments`, `:113-134`),
//! the **hermetic Ollama stub** (`Stub`, `blind_u6_vector_index_freshness_greens.rs:610-657`,
//! with its `embed_calls()` counter) and the **spawn helper** (`Spawned::start`,
//! `:487-533`). The originals are untouched. The **tokenizer** the limb-2
//! predicate reads (§7.5's last row) is a NEW target-local helper with no landed
//! counterpart: a string literal is ONE token and `.header(` is ONE indexable
//! token, because §5.1 limb 2 item 3's predicate is a TOKEN rule and §7.5's
//! stripper is explicitly NOT a lexer.
//!
//! # RED stage (this run) — the measured reading
//!
//! The spec's fix is not landed: `rag_stream_handler`'s success arm is a bare
//! `(StatusCode::OK, body)` and its pre-stream `StoreError` arm returns a `String`
//! (⇒ `text/plain; charset=utf-8`). The measured red set is reported with this
//! file; the cells that are GREEN today are named in each row's own comments
//! (`F-4m`'s header at `src/bin/gnosis_server.rs:128`, `P-TP-11` limb 2's
//! `Validation` site and its limb 3). **No cell here is a placeholder**: every row
//! runs its whole corpus, and each row collects its counterexamples (bounded at 5)
//! instead of panicking on the first, so ONE run reports the whole set.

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

/// The hand-over frame's fixed prefix (§AUTH §3.3; the copied spawn helper reads
/// it before the port answers, so every probe carries the boot's token).
const AUTH_FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// The pin this whole unit closes (`p2:1463-1468`, `engine-wire-contract.md:399-403`,
/// `p2:4519`) — **exactly that media type, with no `charset` parameter**.
const PINNED_MEDIA_TYPE: &str = "text/event-stream";

/// The literal as a TOKEN is read (quotes included) — §5.1 limb 2 item 3's
/// membership rule is a token rule, so the tokenizer and the predicate agree on
/// one spelling.
const PINNED_LITERAL_TOKEN: &str = "\"text/event-stream\"";

/// §4.4 term 2's PRINTED S-1 frame 1 — the exact string the pinned
/// `GET /rag/stream?query=hello&mode=flat` probe produces on the hermetic empty
/// store (the payload §4.4 term 2 prints: `blocked_by` **present and `null`**,
/// keys in declaration order, `QueryMode` PascalCase).
const S1_RESULT_FRAME: &str = "event: result\ndata: {\"type\":\"result\",\"result\":{\"query\":\"hello\",\"results\":[],\"engine\":\"gnosis\",\"citations\":[],\"trace\":{\"Flat\":{\"mode\":\"Flat\",\"engine\":\"gnosis\",\"top_k\":10,\"source\":\"Local\"}},\"blocked_by\":null}}\n\n";

/// Frame 2 of both S-1 and S-2 (`src/wire/sse.rs:40-44` + `src/wire/codecs.rs:51`).
const DONE_FRAME: &str = "event: done\ndata: {\"type\":\"done\"}\n\n";

/// §4.1's closed three-label family.
const FRAME_LABELS: [&str; 3] = ["result", "done", "error"];

/// The provider knob the S-2 probe needs (`GNOSIS_SERVER_OLLAMA_TIMEOUT_MS`): the
/// embed leg must be delayed past this bound so its `Err` is framed inside the
/// open `200` (§4.1's S-2 row).
const EMBED_BOUND_MS: &str = "150";

/// The stub's `/api/embed` delay — well past `EMBED_BOUND_MS` (§7.1 cell 1).
const EMBED_DELAY_MS: u64 = 600;

/// The driver's socket read timeout: the `200` frame stream's steady state writes
/// no further frame, so the driver stops reading at its own timeout (§7.4's
/// harness note). Sized well above `EMBED_BOUND_MS` so the S-2 reading is never
/// cut short by the driver rather than by the bound under test.
const READ_TIMEOUT_MS: u64 = 800;

// ===========================================================================
// §5.4 items 1–3 — the deterministic pinned-seed layer
// ===========================================================================

/// Master deterministic seed for this layer (§5.4 item 1) — the value `p2`'s U6
/// layer and `props_u4.rs` already carry.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// SplitMix64 (also the Xoshiro seed generator).
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// §5.4 item 1 — the landed `row_seed(tag) = splitmix64(SEED ^ tag)` discipline.
/// No entropy source, no clock, no `rand::random`, no ambient state: the corpus is
/// reproducible from the spec alone.
fn row_seed(tag: u64) -> u64 {
    splitmix64(&mut (SEED ^ tag))
}

/// Xoshiro256** — deterministic, dependency-free (the house harness).
struct Rng {
    s: [u64; 4],
}

impl Rng {
    fn seeded(seed: u64) -> Self {
        let mut sm = seed;
        Rng {
            s: [
                splitmix64(&mut sm),
                splitmix64(&mut sm),
                splitmix64(&mut sm),
                splitmix64(&mut sm),
            ],
        }
    }

    fn rotl(x: u64, k: u32) -> u64 {
        x.rotate_left(k)
    }

    fn next(&mut self) -> u64 {
        let result = Self::rotl(self.s[1].wrapping_mul(5), 7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[1] ^= t;
        self.s[2] = Self::rotl(self.s[2], 16);
        result
    }
}

// ---------------------------------------------------------------------------
// §5.3 — the three tags, pairwise distinct, each an EIGHT-byte ASCII word of its
// tag name (the landed `props_a1.rs`/`props_a2.rs`/`props_auth.rs` convention).
// ---------------------------------------------------------------------------

const SSEPIM49: u64 = 0x5353_4550_494D_3439; // "SSEPIM49"
const SSEPSM13: u64 = 0x5353_4550_534D_3133; // "SSEPSM13"
const SSEPTP11: u64 = 0x5353_4550_5450_3131; // "SSEPTP11"

// ---------------------------------------------------------------------------
// §5.1's per-row caps (LITERAL constants) and §5.4 item 2's SEPARATE executed
// counters. The executed literals are this RED run's own readings (§5.4 item 7),
// measured against the corpus shape §5.4 item 8 fixes.
// ---------------------------------------------------------------------------

const B_SSE_IM49: u32 = 15;
const B_SSE_SM13: u32 = 20;
const B_SSE_TP11: u32 = 12;

const SSE_EXECUTED_IM49: u32 = 8;
const SSE_EXECUTED_SM13: u32 = 9;
const SSE_EXECUTED_TP11: u32 = 5;

/// §5.2's own arithmetic: `15 + 20 + 12 = 47`.
const SSE_CAP_TOTAL: u32 = 47;

/// §5.4 item 7's pinned executed Σ literal — the red run's reading,
/// `8 + 9 + 5 = 22`, against §5.4 item 8's pinned corpus shape.
const SSE_EXECUTED_TOTAL: u32 = 22;

/// §5.3's three `strat:` ids, in the register table's row order, pairwise
/// distinct, each in its own column cell (no cell BEGINS with its own id).
const SSE_STRAT_IDS: [&str; 3] = [
    "strat:sse-success-media-type",
    "strat:sse-pre-stream-error-media-type",
    "strat:sse-response-construction-witness",
];

/// §5.4 item 5 — skips are reported, never silent. This layer's live halves are
/// its own (§5.4 item 8): the register rows' spawned-bin cells run **here**, so the
/// only instances named as non-executable are the ones the contract itself places
/// elsewhere.
const SSEP_SKIPPED_NAMES: [&str; 2] = [
    "the gate-5 blind set's two spawned-bin cells (a separate target and gate; §7.3 prices them outside this layer)",
    "the live battery's `R-Ln` rows (§1.2 row 3 forbids a new live battery row; `autg26`/`a2g23` machine-assert the EIGHT)",
];

fn ssep_skipped_counter() -> u32 {
    SSEP_SKIPPED_NAMES.len() as u32
}

/// §5.4 item 3 — `stop-after-5`: a row aborts and reports at most 5 distinct
/// counterexamples.
macro_rules! push_cex {
    ($cexes:expr, $($arg:tt)*) => {{
        if $cexes.len() < 5 {
            $cexes.push(format!($($arg)*));
        }
    }};
}

/// §5.4 item 3's pinned verdict line form: `[<id>][<strat>] HELD`, or
/// `[<id>][<strat>] BROKEN: <≤5 counterexamples>`, followed by
/// `[<id>] generated cases: N HELD=true|false`. A row also asserts its **runtime**
/// case count against its own declared literal, so the literal is enforced rather
/// than cosmetic.
fn verdict(id: &str, strat: &str, cexes: &[String], cases: u32, declared: u32, skipped: u32) {
    assert_eq!(
        cases, declared,
        "[{id}] the runtime case count drifted from the declared literal — a corpus edit must move the literal with it (§5.4 items 2/4)"
    );
    // §5.4 item 3's verdict form — printed BEFORE the assert, so the red set's
    // evidence is readable in the test output even when the row is BROKEN.
    if cexes.is_empty() {
        println!("[{id}][{strat}] HELD");
    } else {
        println!("[{id}][{strat}] BROKEN: {cexes:?}");
    }
    println!("[{id}] generated cases: {cases} HELD={}", cexes.is_empty());
    println!("[{id}] skipped instances (not executable under this contract): {skipped}");
    assert!(cexes.is_empty(), "[{id}][{strat}] BROKEN: {cexes:?}");
}

// ===========================================================================
// §7.5's copied source-text instruments
// ===========================================================================

/// The manifest-relative path reader (`read_rel` of the house sweeps): the target
/// reads the tree at run time, because the bin's source text is the witness's
/// subject.
fn repo_path(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)
}

fn read_rel(rel: &str) -> String {
    let p = repo_path(rel);
    std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("the witness's subject is readable at {}: {e}", p.display()))
}

/// Rust source with line and block comments removed (the house instrument,
/// `tests/blind_auth_transport_greens.rs:113-134`). Disclosed spelling hazard
/// (§7.5): it deletes a `//` or `/* */` run **anywhere**; the inverse reading is
/// safe (it can only REMOVE text, so a literal it deletes was inside a comment in
/// every case these limbs rely on), so the counter-implementation
/// "comment-only literal" is still excluded by the **positive** form. A row must
/// not be read as if this stripper were a Rust lexer.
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

/// The byte index just past the string literal that opens at `i` (a byte index
/// holding a double quote), handling escapes.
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

/// The index of the `}` that closes the `{` at `open`, or `None`.
///
/// **String literals are skipped**: a `"{}"`-carrying message inside the region
/// must not unbalance the match. The landed `props_auth`/`props_u6` brace walkers
/// tolerate this because their subjects carry no brace inside a string; this
/// witness's subjects DO (`format!`/`write!` arms), so the literal skip is the
/// difference that makes the region correct rather than merely plausible.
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

/// §5.1 limb 2 item 2 **step 1** — the fn item's own text: from a head that names
/// the item (`fn router(`, `fn sse_decode_error_response(`, …) through its
/// brace-matched body. The region is re-located by THIS anchor whenever line
/// numbers drift; the printed `file:line` ranges are convenience only.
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

/// §5.1 limb 2 item 2 **step 2** — the match arm's own text inside the fn item
/// text. **The two arm shapes are ONE rule ("the arm's own text only"):** a
/// **BRACED** arm (all three `encode_event` sites today) runs from its pattern head
/// to its brace-matched body; a **BRACE-LESS** arm — the
/// `QueryDecodeError::Transport(e) => decode_error_response(&e)` pointer witness,
/// whose region §4.5 item 4 pins as **the arm's own expression text** — runs from
/// its `=>` up to (and excluding) the delimiter that ends it inside its `match`.
/// A literal brace-match run from the brace-less arm would swallow the sibling
/// `Validation` arm's literal, which is exactly the exclusion that clause states.
/// An arm that is not found yields the empty string, and the limb's own check then
/// reports the site as RED rather than passing vacuously.
///
/// **The caller passes the ANCHOR of §5.1 limb 2 item 1's anchor column.** A site's
/// arm head may occur more than once inside its fn item: at `rag_stream_handler` the
/// bare head `Err(e) =>` also occurs INSIDE site 2's body (the decode's early
/// return), so a first-match reader resolves site 3 to the nested expression and the
/// row's RED would be an INSTRUMENT ARTEFACT rather than a finding. This reader
/// therefore implements item 2's rule verbatim — **it takes the LAST (= outermost)
/// matching arm head in the item** — and an arm that resolves to no expression is
/// reported as a failure by the caller's own checks, never silently.
/// §5.1 limb 2 item 2's **arm SHAPE**, as a value rather than as a re-derived guess:
/// `arm_region_shaped` decides the shape from the ARM'S OWN TEXT (`rest.starts_with('{')`,
/// the item-2 rule) and RETURNS it with the region, so every downstream reader of `E`
/// is told the shape instead of inferring it from a bare `{` search.
///
/// The distinction is load-bearing: a **BRACE-LESS** arm's expression text is `E`
/// itself, even when that expression embeds a closure block — the lawful
/// `(StatusCode::OK, [(header::CONTENT_TYPE, "text/event-stream")], Body::from_stream(stream.map(|chunk| { … }))).into_response()`
/// spelling carries a `{` that is **not** the arm's body. A reader keyed on
/// `region.contains('{')` would take `block_of`'s first `{` (the closure's) and return
/// the CLOSURE's tail (`Ok::<_, Infallible>(Bytes::from(encode_event(&chunk)))`) as
/// `E`, reddening limb 2 on a correct implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArmShape {
    /// The arm's head through its brace-matched body; `E` is the block's tail
    /// expression.
    Braced,
    /// The arm's own expression text (from its `=>` to the `,` ending it in its
    /// `match`); `E` **is** that text.
    Braceless,
}

/// The same reader as [`arm_region`], returning the region's SHAPE beside its text.
/// A miss (no head, no `=>`, unterminated body) yields the empty region with
/// `ArmShape::Braceless`; every caller already reports an empty region as its own
/// row failure, so the shape accompanying it is never graded.
fn arm_region_shaped(item: &str, arm_head: &str) -> (String, ArmShape) {
    let Some(at) = item.rfind(arm_head) else {
        return (String::new(), ArmShape::Braceless);
    };
    let Some(arrow) = item[at..].find("=>").map(|i| i + at + 2) else {
        return (String::new(), ArmShape::Braceless);
    };
    let rest = item[arrow..].trim_start();
    if !rest.starts_with('{') {
        // Brace-less: up to the `,` that ends the arm inside its `match`.
        let b = item.as_bytes();
        let mut depth = 0i32;
        let mut i = arrow;
        while i < b.len() {
            match b[i] {
                b'"' => {
                    i = skip_string(item, i);
                    continue;
                }
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                b',' if depth == 0 => break,
                _ => {}
            }
            i += 1;
        }
        return (item[arrow..i].trim().to_string(), ArmShape::Braceless);
    }
    let open = item.len() - rest.len();
    let Some(close) = brace_close(item, open) else {
        return (String::new(), ArmShape::Braceless);
    };
    (item[at..=close].to_string(), ArmShape::Braced)
}

/// §5.1 limb 2 item 2 step 2's region text alone (see [`arm_region_shaped`] for the
/// shape the caller needs when it is about to read `E`).
fn arm_region(item: &str, arm_head: &str) -> String {
    arm_region_shaped(item, arm_head).0
}

/// §5.1 limb 2 item 2's shape test as a standalone reader, for callers that hold a
/// region as a STRING (the hand-written fixtures). It applies **the same test
/// `arm_region` applies** — the text following the arm's `=>` (or the region's own
/// opening token, for a bare block) **starting with `{`** — and never a bare
/// `contains('{')`. A region with no `=>` at all is an expression text ⇒ `Braceless`;
/// a region whose first `=>` is followed by anything but `{` (e.g. a brace-less arm
/// whose expression opens a `match` or calls a method taking a closure) is likewise
/// `Braceless`, which is exactly the shape `arm_region` returns for those spellings.
fn arm_shape_of(region: &str) -> ArmShape {
    let t = region.trim_start();
    if t.starts_with('{') {
        return ArmShape::Braced;
    }
    match t.find("=>") {
        Some(arrow) if t[arrow + 2..].trim_start().starts_with('{') => ArmShape::Braced,
        _ => ArmShape::Braceless,
    }
}

/// The text of the OUTERMOST `{ … }` group in `region` — the arm's body block.
fn block_of(region: &str) -> String {
    let Some(open) = region.find('{') else {
        return String::new();
    };
    let Some(close) = brace_close(region, open) else {
        return String::new();
    };
    region[open + 1..close].to_string()
}

/// Split a block's text into its top-level statements (delimited by `;` at depth
/// 0), string literals skipped.
fn statements(block: &str) -> Vec<String> {
    let b = block.as_bytes();
    let mut out: Vec<String> = Vec::new();
    let mut start = 0usize;
    let mut depth = 0i32;
    let mut i = 0usize;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i = skip_string(block, i);
                continue;
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b';' if depth == 0 => {
                out.push(block[start..i].to_string());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push(block[start..].to_string());
    out
}

/// Whether a statement text is an ITEM or a binding rather than a tail
/// expression (a tail expression cannot begin with any of these keywords).
fn is_tail_candidate(stmt: &str) -> bool {
    let t = stmt.trim().trim_end_matches(';').trim();
    if t.is_empty() {
        return false;
    }
    let keywords = [
        "let", "use", "fn", "struct", "enum", "impl", "trait", "mod", "const", "static",
    ];
    for k in keywords {
        if t == k {
            return false;
        }
        if t.strip_prefix(k)
            .and_then(|rest| rest.chars().next())
            .is_some_and(char::is_whitespace)
        {
            return false;
        }
    }
    true
}

/// §5.1 limb 2 item 3 — **`E`, the arm's response-producing expression: the TAIL
/// EXPRESSION of the region.** `.into_response()` is a disambiguator among
/// candidate expressions WHEN PRESENT, never a requirement: where exactly one
/// candidate is a response producer, it decides nothing. This reader takes the
/// block's last statement that is not an item or a binding, which is exactly the
/// tail expression for a single-expression body and the response producer for a
/// body that binds then returns.
fn tail_expression(region: &str) -> String {
    let block = block_of(region);
    statements(&block)
        .into_iter()
        .rev()
        .find(|s| is_tail_candidate(s))
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// §7.5's LAST row — the NEW target-local TOKENIZER the limb-2 predicate reads.
// No landed counterpart exists to copy: a string literal is ONE token (quotes and
// contents, raw `r"…"`/`r#"…"#` forms and escapes handled as one unit) and
// `.header(` is ONE indexable token, because §5.1 limb 2 item 3's predicate is a
// TOKEN rule and §7.5's stripper is explicitly NOT a lexer. A naive byte search,
// and a comparison of INDICES between loose occurrences, are both WRONG
// INSTRUMENTS.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    /// A string literal (or raw string), with its delimiters — the unit the
    /// literal-binding half compares.
    Str(String),
    /// An identifier.
    Ident(String),
    /// One punctuation character.
    Punct(char),
    /// The merged three-token spelling `.header(` — §7.5 requires it to be ONE
    /// indexable token.
    HeaderCall,
}

/// Tokenize comment-stripped Rust source text (see the section note).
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
        // A raw string: `r"…"` / `r#"…"#` / `r##"…"##` (also the `br"…"` prefix of a
        // byte-string, whose `r` is preceded by an identifier character).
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
    // The merge: a dot, the ident `header`, then `(` becomes ONE `HeaderCall` token.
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

// **NOTE (2026-09-27): a generic `matching_token(toks, open, opener, closer)` reader
// used to sit here and was REMOVED.** Its two callers read a merged `.header(` token's
// argument list as if the call's `(` were a SEPARATE token at `head + 1`; the merge
// absorbs the `(` INTO the `HeaderCall` token, so that call returned `None` in every
// case, `last_content_type_header` never found a heading call, and spellings (i) and
// (ii) collapsed into the tuple scan alone — which accepts a literal sitting in an
// earlier, OVERWRITTEN `.header(` call, the very spelling §5.1 limb 2 item 3 says
// FAILS. `header_args_close` below reads the merged token's own argument span instead.

/// §5.1 limb 2 item 3's **heading-construction half** over a token span.
///
/// Both spellings are ONE rule:
/// * **(i) the builder spelling:** the literal is an argument inside the argument
///   list of a `.header(…)` call that HEADS the expression — and "heads" is the
///   call whose `CONTENT_TYPE` slot DETERMINES the response head, i.e. the **LAST**
///   such call in the chain (axum keeps the last write for a repeated field), so
///   the half does **not** hold when the literal sits in an earlier, overwritten
///   call;
/// * **(ii) the tuple spelling:** the literal sits in a `CONTENT_TYPE` slot of the
///   expression's heading construction, with **no** `.header(` token anywhere.
///
/// Membership decides the half, not token order: a literal parked elsewhere is not
/// in the span the caller passes (the caller passes `E`, the tail expression), and
/// the withdrawn index comparators are not implemented here.
fn heading_binds_literal(toks: &[Tok]) -> bool {
    let literal = Tok::Str(PINNED_LITERAL_TOKEN.to_string());
    let literal_at: Vec<usize> = (0..toks.len()).filter(|i| toks[*i] == literal).collect();
    if literal_at.is_empty() {
        return false;
    }
    // (i) is AUTHORITATIVE WHENEVER the expression's head is set by a `.header(` call:
    // the `.header(` token is ONE MERGED token that already carries its own `(`, so the
    // argument-list span is read by `header_args_close` — a `matching_token(…, head + 1,
    // Punct('('), …)` reader looks for a `(` the merge has consumed, always fails, and
    // would leave this half to the tuple spelling below (which cannot tell a `.header(`
    // argument from a tuple slot and therefore ACCEPTS an earlier, overwritten call —
    // exactly what §5.1 limb 2 item 3's last-write definition forbids).
    if let Some(head) = last_content_type_header(toks) {
        let Some(close) = header_args_close(toks, head) else {
            return false;
        };
        return literal_at.iter().any(|i| *i > head && *i < close);
    }
    // (ii) the tuple spelling — only reachable when NO `.header(` call sets the head.
    for i in 0..toks.len() {
        if toks[i] != Tok::Ident("CONTENT_TYPE".to_string()) {
            continue;
        }
        let mut j = i + 1;
        let mut depth = 0i32;
        while j < toks.len() {
            match &toks[j] {
                Tok::Punct('(') | Tok::Punct('[') | Tok::Punct('{') => depth += 1,
                Tok::Punct(')') | Tok::Punct(']') | Tok::Punct('}') => depth -= 1,
                Tok::Punct(',') if depth == 0 => break,
                _ => {}
            }
            j += 1;
        }
        if j + 1 < toks.len() && toks[j + 1] == literal {
            return true;
        }
    }
    false
}

/// The token index that CLOSES the argument list of the merged `.header(` token at
/// `head` — the merge absorbs the call's own `(`, so depth opens at 1 on that token and
/// the span is read from `head + 1` to the `)` that returns the depth to zero (nested
/// `(…)`/`[…]`/`{…}` inside the arguments are counted).
fn header_args_close(toks: &[Tok], head: usize) -> Option<usize> {
    if toks.get(head) != Some(&Tok::HeaderCall) {
        return None;
    }
    let mut depth = 1i32;
    let mut i = head + 1;
    while i < toks.len() {
        match toks[i] {
            Tok::Punct('(') | Tok::Punct('[') | Tok::Punct('{') => depth += 1,
            Tok::Punct(')') | Tok::Punct(']') | Tok::Punct('}') => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// The index of the last `.header(` token whose first argument is a
/// `CONTENT_TYPE` slot — the call that HEADS the expression's response
/// (§5.1 limb 2 item 3's "last write" definition). A `.header(` token whose argument
/// list is unterminated is not a heading call and is skipped, so the reader can never
/// invent a head from a malformed chain.
fn last_content_type_header(toks: &[Tok]) -> Option<usize> {
    let mut found: Option<usize> = None;
    for i in 0..toks.len() {
        if toks[i] != Tok::HeaderCall {
            continue;
        }
        let Some(close) = header_args_close(toks, i) else {
            continue;
        };
        let first_arg_has_content_type = toks[i + 1..close]
            .iter()
            .take_while(|t| **t != Tok::Punct(','))
            .any(|t| *t == Tok::Ident("CONTENT_TYPE".to_string()));
        if first_arg_has_content_type {
            found = Some(i);
        }
    }
    found
}

/// The `sse_`-prefixed frame-renderer name invoked in the token span, if any —
/// §5.1 limb 2 item 3's helper-binding half, matched as the token `sse_<ident>(`.
fn sse_helper_call(toks: &[Tok]) -> Option<String> {
    for i in 0..toks.len() {
        if let Tok::Ident(name) = &toks[i] {
            if name.starts_with("sse_") && toks.get(i + 1) == Some(&Tok::Punct('(')) {
                return Some(name.clone());
            }
        }
    }
    None
}

/// §5.1 limb 2 item 3, the whole predicate at one expression: does this expression
/// bind the literal, **or** invoke an `sse_`-prefixed renderer defined in this same
/// bin whose OWN tail expression binds it by that same rule?
///
/// Recursion is capped and terminating: each `sse_<ident>` name is resolved **at
/// most once** through the visited set, so a self-call or a mutual recursion
/// terminates, and a cycle that never reaches a literal-binding tail expression
/// FAILS. A helper whose region parks the literal in a helper-local binding, or
/// whose tail expression is unheadered, therefore satisfies nothing.
fn expression_binds(bin: &str, expr: &str, visited: &mut Vec<String>) -> bool {
    let toks = tokenize(expr);
    if heading_binds_literal(&toks) {
        return true;
    }
    let Some(name) = sse_helper_call(&toks) else {
        return false;
    };
    if visited.contains(&name) {
        return false;
    }
    visited.push(name.clone());
    let helper = item_region(bin, &format!("fn {name}("));
    if helper.is_empty() {
        // A name-prefix alone satisfies nothing: the helper must be DEFINED in this
        // bin and its own tail expression must bind the literal.
        return false;
    }
    let helper_tail = tail_expression(&helper);
    expression_binds(bin, &helper_tail, visited)
}

/// §5.1 limb 2 item 3's **`E` at a site, in one reader** so the row's `C-9` failure
/// check and its predicate can never disagree about what `E` is: for a BRACED arm
/// **`E` is the block's `tail_expression`**, and for a BRACE-LESS arm **`E` is the
/// arm's OWN expression text** (the two shapes are ONE rule; `arm_region_shaped`'s
/// brace-less form is exactly that text — the head is excluded and there is no block
/// to take a tail from, so a brace-less arm is graded, never resolved-and-mis-graded).
///
/// **The shape is a PARAMETER, never re-derived from a `{` search here:** the live
/// path passes the `ArmShape` `arm_region_shaped` returned with the region, so a
/// brace-less arm whose expression embeds a closure block (which carries a `{` that is
/// not the arm's body — the lawful pinned spelling of the `Ok(stream)` arm) is graded
/// on its own expression text. Re-deriving the shape from `region.contains('{')` is
/// the defect this parameter closes: it read the CLOSURE's tail as `E`.
fn site_expression_shaped(region: &str, shape: ArmShape) -> String {
    match shape {
        ArmShape::Braced => tail_expression(region),
        ArmShape::Braceless => region.trim().to_string(),
    }
}

/// `E` for a region the caller holds as a STRING only (the hand-written fixtures),
/// keyed on [`arm_shape_of`] — the same shape test `arm_region` applies.
fn site_expression(region: &str) -> String {
    site_expression_shaped(region, arm_shape_of(region))
}

/// The site-level form of the limb-2 predicate for a region whose shape the caller
/// knows (`arm_region_shaped`): `E` read by [`site_expression_shaped`].
fn region_binds_shaped(bin: &str, region: &str, shape: ArmShape) -> bool {
    expression_binds(bin, &site_expression_shaped(region, shape), &mut Vec::new())
}

/// The site-level form of the limb-2 predicate for a region held as a string
/// (fixtures): `E` read by [`site_expression`], whose shape test mirrors `arm_region`'s.
fn region_binds(bin: &str, region: &str) -> bool {
    expression_binds(bin, &site_expression(region), &mut Vec::new())
}

/// Whether a token stream contains a `header(` CALL (limb 3's "not a stamp"
/// check; matched on the merged `.header(` token or the bare `header(` spelling,
/// never on a substring of a longer identifier).
fn has_header_call(toks: &[Tok]) -> bool {
    if toks.contains(&Tok::HeaderCall) {
        return true;
    }
    (0..toks.len()).any(|i| {
        toks[i] == Tok::Ident("header".to_string()) && toks.get(i + 1) == Some(&Tok::Punct('('))
    })
}

fn literal_token_count(toks: &[Tok]) -> usize {
    let literal = Tok::Str(PINNED_LITERAL_TOKEN.to_string());
    toks.iter().filter(|t| **t == literal).count()
}

/// §4.10 / `C-10`'s test-assertable negative, read at the **TOKEN** level: the
/// panic-path and fallible-call spellings the clause forbids in the handler's item
/// region.
///
/// It is read over [`tokenize`], never as a raw substring search over the
/// comment-stripped text: `strip_comments` is explicitly **not** a lexer (§7.5's first
/// row), so a `?`, `panic!`, `.unwrap()` or `.expect(` sitting inside a **string
/// literal** in the handler region survives the stripper, and a byte search would RED
/// a correct implementation for a message that merely mentions one. A string literal
/// is ONE token here, so its contents can neither trip nor satisfy the negative.
///
/// **The force is kept:** a real `?` in code is `Tok::Punct('?')`; a real `panic!`/
/// `unreachable!`/`todo!`/`unimplemented!` is that identifier followed by `!`; a real
/// `unwrap`/`unwrap_unchecked`/`expect` call is that identifier followed by `(`.
/// Identifier matching is whole-token, so `unwrap_or`/`unwrap_or_else` (one
/// identifier) are **not** offences while `unwrap(`/`expect(` are. The spellings
/// reported are the needle names the clause used, so the counterexample text is
/// unmoved.
fn c10_offenses(toks: &[Tok]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if toks.contains(&Tok::Punct('?')) {
        out.push("?".to_string());
    }
    for (i, t) in toks.iter().enumerate() {
        let Tok::Ident(name) = t else { continue };
        let next = toks.get(i + 1);
        let is_macro = next == Some(&Tok::Punct('!'));
        let is_call = next == Some(&Tok::Punct('('));
        let offence = match name.as_str() {
            "panic" | "unreachable" | "todo" | "unimplemented" => is_macro,
            "unwrap" | "unwrap_unchecked" | "expect" => is_call,
            _ => false,
        };
        if offence {
            out.push(if is_macro {
                format!("{name}!")
            } else {
                format!("{name}(")
            });
        }
    }
    out
}

// ===========================================================================
// §7.5's copied live instruments
// ===========================================================================

fn free_port() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind an ephemeral loopback port");
    l.local_addr().expect("local addr").port()
}

/// The token registry: one entry per spawn base URL, so two spawns in one binary
/// keep two distinct secrets.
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

/// §3.3's pinned read order: the hand-over line is written BEFORE the bind, so
/// reading it first and polling the exempt status route second is race-free.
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

/// §7.5's spawn helper: spawn the built bin on an ephemeral loopback port with an
/// **explicit** environment — the provider vars, the U6 knob and the D-D1 store
/// path removed first (hermetic), then `extra` applied — and read the boot's
/// hand-over token from the child's stdout. **One helper, two spawns**: the
/// provider-free second spawn is this same helper driven with NO `extra`.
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
        // Readiness: the exempt `/engine/status` route needs no token.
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

    /// `GET <path>` WITH the boot's hand-over token (every probe of this layer
    /// carries it; a token-less probe answers `401` and reaches no handler).
    fn get(&self, path: &str) -> Resp {
        let auth = (
            "Authorization".to_string(),
            format!("Bearer {}", token_for(&self.base)),
        );
        req(self.port(), "GET", path, std::slice::from_ref(&auth))
    }

    /// `GET <path>` with NO `Authorization` header — the token-less negative
    /// control.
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

/// A minimal Ollama-compatible loopback stub with configurable `tags_delay` /
/// `embed_delay` and an embed-call counter (§7.5's copied U6 instrument). The
/// counter is incremented inside the stub's own thread for every `/api/embed` hit,
/// which is what makes the S-1 probe's **absolute** `== 0` reading meaningful
/// rather than a delta over an unknown baseline.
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
// The raw HTTP driver. TWO properties the terms rely on (§7.5's last row):
// (i) ONE entry per header LINE, so a duplicate/extra `content-type` is
// observable and counted; (ii) de-chunking BEFORE the frames are read.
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

    /// §7.5's single-value header reader, the `props_auth.rs:551-556` semantics: a
    /// case-insensitive COUNT of one header name over the parsed head, one entry per
    /// header LINE — so a duplicate pair, a re-ordered pair and a trailer are all
    /// counted as separate entries. **A reader that collapsed duplicates into a map
    /// would fail the `exactly once` term silently and is a wrong instrument.**
    fn header_count(&self, name: &str) -> usize {
        self.headers
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case(name))
            .count()
    }

    fn body_string(&self) -> String {
        String::from_utf8_lossy(&self.body).to_string()
    }

    /// The exact-media-type reading: the head's single `content-type` value, **read
    /// from the response HEAD**, never inferred from the body.
    fn content_type(&self) -> Option<String> {
        self.header("content-type").map(str::to_string)
    }
}

/// HTTP/1.1 `Transfer-Encoding: chunked` de-framing, tolerant of a truncated final
/// chunk and the **identity** on a length-delimited body (§7.5's copied `dechunk`,
/// `tests/blind_auth_transport_greens.rs:2108-2138`).
///
/// The identity branch is taken **only** when the FIRST size line is not a hex
/// chunk size — i.e. when the bytes were never chunked at all. A body whose final
/// chunk is truncated (the stream is still open: its terminator never arrives while
/// the response lives) contributes the bytes that did arrive; returning the raw
/// input there would hand the caller chunk framing and tear the last frame.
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
    // Phase 1 — the head.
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

    // Phase 2 — the body. A length-delimited response is read to its exact declared
    // length; a chunked one is read to EOF or the socket timeout and THEN de-framed
    // (a `200` SSE stream's steady state writes no further frame and closes nothing,
    // so a reader that stopped at the last COMPLETE chunk would return a torn body —
    // the terminator chunk never arrives while the response is open, and the copied
    // `dechunk` tolerates that truncated final chunk).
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
// §4.4 term 2's constructible equalities — the `encode_event` outputs the cells
// compare against, computed from the spec's own pinned variants.
// ===========================================================================

/// The `StoreError` each probe's own pre-stream arm produces (§4.4 term 2's
/// per-probe pin; the `mode` token's constructor message is `resolve_query_mode`'s,
/// pinned in §4.4 term 2's `F-4m` bullet).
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

/// The `RagResult` §4.4 term 2 PRINTS for the S-1 probe — assembled term by term
/// from the spec's own table (`query` echoed; the empty store's lexical leg ranks
/// nothing; `engine` the literal; `top_k` `10` because no `topK` param is carried;
/// `mode` Flat; `source` Local; `blocked_by` present-and-`null`).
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

/// The frames a de-framed `200` body carries: the `event:` label of each frame, in
/// order, plus each frame's whole text. A body whose frames do not de-frame cleanly
/// yields whatever frames are readable (never a panic) — the row's own sequence
/// equality is what reports the failure. The loop is bounded by the body's own
/// length, so a malformed frame terminates rather than spinning.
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

/// A dedicated current-thread runtime for the spawns; retained as the copied spawn
/// helper's own entry point even where `#[tokio::test]` already supplies one.
#[allow(dead_code)]
fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the test-owned runtime builds")
        .block_on(fut)
}

// ===========================================================================
// `P-IM-49` — §5.1's success-path row (IM, cap 15)
// ===========================================================================

/// `P-IM-49` — the `/rag/stream` SUCCESS path answers `200` with
/// `Content-Type: text/event-stream` **exactly once** (no `charset`, no second
/// value) and the pinned frame SEQUENCE, unchanged in bytes; ∀ of the states
/// **S-1 and S-2** (§4.1), each probed on ONE hermetic stub-provider spawn whose
/// embed leg is delayed past the configured bound.
///
/// **RED today**: the success arm is a bare `(StatusCode::OK, body)`, so the head
/// carries **no** `content-type` at all. The statuses and the frame sequences hold
/// today; only the media-type terms are red.
///
/// **The `200` status term is carried by EACH probed state's own case** (case 2 for
/// S-1, case 3 for S-2 — §5.1 note 3: *"S-1 …, whose case carries the `200` status
/// term; S-2 …, same"*; §5.1 `P-IM-49`'s invariant opens *"status `200`"*; §14 item 1
/// prints it per probe). Without it a `201` answering with the pinned head and the
/// pinned `[result, done]`/`[error, done]` frames would pass every other term of this
/// row. Eight cases, unmoved (§5.4 item 8).
#[tokio::test]
async fn p_im_49_success_path_carries_the_pinned_media_type_and_frames() {
    let id = "P-IM-49";
    let strat = SSE_STRAT_IDS[0];
    let mut rng = Rng::seeded(row_seed(SSEPIM49));
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;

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

    // ---- case 1: the hermetic stub-provider spawn (§5.1 note 3's first term) ----
    cases += 1;
    let ready = req(live.port(), "GET", "/engine/status", &[]);
    let ready_json: serde_json::Value = serde_json::from_str(&ready.body_string())
        .unwrap_or_else(|e| panic!("the spawn's status must be JSON: {e}"));
    if ready_json["state"] != "Ready" {
        push_cex!(
            cexes,
            "§4.1 S-1's entry condition: the stub spawn must read Ready (a stub answering /api/tags is Reachable); observed {ready_json}"
        );
    }

    // ---- case 2: S-1 — `?query=hello&mode=flat` ----
    cases += 1;
    // §7.4's absolute no-embed control is read on the S-1 probe's OWN window: the
    // baseline is recorded IMMEDIATELY BEFORE the probe and the reading taken
    // IMMEDIATELY AFTER it returns, before S-2 (which is REQUIRED to make an embed
    // call) is driven.
    let baseline = stub.embed_calls();
    let s1 = live.get("/rag/stream?query=hello&mode=flat");
    let s1_after = stub.embed_calls();
    let s1_body = s1.body_string();
    // The `200` STATUS term belongs to THIS case (§5.1 note 3: each probed state's
    // case "carries the `200` status term"; §5.1 `P-IM-49`'s invariant opens "status
    // `200`"; §14 item 1 restates it per probe). Without it a `201` answering with
    // the pinned head and the pinned `[result, done]` frames would pass every other
    // term of this row.
    if s1.status != 200 {
        push_cex!(
            cexes,
            "§5.1 note 3 / §4.1 S-1 (`GET /rag/stream?query=hello&mode=flat`): the success path's status must be `200` — the row's invariant opens \"status `200`\", so a non-`200` answer with the pinned head and frames is a counterexample of `P-IM-49`; observed {} (head {:?}, body {s1_body:?})",
            s1.status,
            s1.headers
        );
    }

    // ---- case 3: S-2 — `?query=hello&mode=vector` on the SAME spawn ----
    cases += 1;
    let s2 = live.get("/rag/stream?query=hello&mode=vector");
    let s2_after = stub.embed_calls();
    let s2_body = s2.body_string();
    // The same `200` status term, carried by THIS case (§5.1 note 3: "S-2
    // `?query=hello&mode=vector`, same").
    if s2.status != 200 {
        push_cex!(
            cexes,
            "§5.1 note 3 / §4.1 S-2 (`GET /rag/stream?query=hello&mode=vector`): the success path's status must be `200` (the `Err` is framed INSIDE the open `200`, never as a second status); observed {} (head {:?}, body {s2_body:?})",
            s2.status,
            s2.headers
        );
    }

    // ---- case 4: the exact-media-type term (sub-checks: no `charset`, single value) ----
    cases += 1;
    let _rng_media = rng.next();
    for (state, r) in [("S-1", &s1), ("S-2", &s2)] {
        let count = r.header_count("content-type");
        if count != 1 {
            push_cex!(
                cexes,
                "§4.1 term 2 ({state}): the head must carry EXACTLY ONE `content-type` field; observed {count} (head {:?})",
                r.headers
            );
        }
        match r.content_type().as_deref() {
            Some(v) if v == PINNED_MEDIA_TYPE => {}
            other => push_cex!(
                cexes,
                "§4.1 term 2 ({state}): `content-type` must EQUAL `{PINNED_MEDIA_TYPE}` exactly (no `charset`); observed {other:?} (head {:?})",
                r.headers
            ),
        }
    }

    // ---- case 5: the frame-SEQUENCE term (order, count and both labels, per state) ----
    cases += 1;
    let s1_frames = frames(&s1_body);
    let s2_frames = frames(&s2_body);
    for (state, got, want, raw) in [
        ("S-1", &s1_frames, vec!["result", "done"], &s1_body),
        ("S-2", &s2_frames, vec!["error", "done"], &s2_body),
    ] {
        let labels: Vec<&str> = got.iter().map(|(l, _)| l.as_str()).collect();
        if labels != want {
            push_cex!(
                cexes,
                "§4.1 term 3 ({state}): the de-chunked body must de-frame as EXACTLY {want:?}; observed {labels:?} (body {raw:?})"
            );
        }
        for (label, _) in got {
            if !FRAME_LABELS.contains(&label.as_str()) {
                push_cex!(
                    cexes,
                    "§4.1 term 3 ({state}): every `event:` label must be drawn from the closed three-label family {FRAME_LABELS:?}; observed {label:?}"
                );
            }
        }
    }
    if s1_body.is_empty() || s2_body.is_empty() {
        push_cex!(
            cexes,
            "§4.1 term 3: the de-chunked body must be NON-EMPTY on both probes"
        );
    }

    // ---- case 6: the frame-CONTENT equality (§4.4 term 2, per state) ----
    cases += 1;
    let want_s1_frame1 = encode_event(&RagChunk::Result(s1_printed_result()));
    // The spec PRINTS frame 1's exact string, so the codec's output is checked
    // against the printed string as well as against the wire (a serde key-order or
    // spelling move fails on a printed LITERAL, not on agreement with itself).
    if want_s1_frame1 != S1_RESULT_FRAME {
        push_cex!(
            cexes,
            "§4.4 term 2: `encode_event`'s S-1 payload must be the PRINTED frame string; observed {want_s1_frame1:?}"
        );
    }
    match s1_frames.first() {
        Some((_, f)) if *f == want_s1_frame1 => {}
        other => push_cex!(
            cexes,
            "§4.4 term 2 (S-1): frame 1 must EQUAL `encode_event(&RagChunk::Result(<the PRINTED payload>))`; observed {other:?}"
        ),
    }
    let want_s2_frame1 = encode_event(&RagChunk::Error(StoreError::EmbeddingUnavailable));
    match s2_frames.first() {
        Some((_, f)) if *f == want_s2_frame1 => {}
        other => push_cex!(
            cexes,
            "§4.4 term 2 (S-2): frame 1 must EQUAL `encode_event(&RagChunk::Error(StoreError::EmbeddingUnavailable))` (its `code` is `embedding_unavailable`); observed {other:?}"
        ),
    }
    if let Some((_, f)) = s2_frames.first() {
        let code = f
            .split("data: ")
            .nth(1)
            .and_then(|d| serde_json::from_str::<serde_json::Value>(d.trim()).ok())
            .and_then(|v| v["code"].as_str().map(str::to_string));
        if code.as_deref() != Some("embedding_unavailable") {
            push_cex!(
                cexes,
                "§4.1 S-2's row: the `error` frame's `code` must be `embedding_unavailable`; observed {code:?}"
            );
        }
    }

    // ---- case 7: the terminal-`done` term ----
    cases += 1;
    for (state, got) in [("S-1", &s1_frames), ("S-2", &s2_frames)] {
        match got.last() {
            Some((_, f)) if *f == DONE_FRAME => {}
            other => push_cex!(
                cexes,
                "§4.1 term 3 ({state}): the LAST frame must be the `done` frame; observed {other:?}"
            ),
        }
    }

    // ---- case 8: the no-embed-call term — an ABSOLUTE on the S-1 probe's window ----
    cases += 1;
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

    verdict(
        id,
        strat,
        &cexes,
        cases,
        SSE_EXECUTED_IM49,
        ssep_skipped_counter(),
    );
}

// ===========================================================================
// `P-SM-13` — §5.1's pre-stream `StoreError` row (SM, cap 20)
// ===========================================================================

/// §4.5 item 4 (a) / §7.4's last row: the pointer witness's **positive form** — the
/// shared JSON renderer's call is present in the arm's own region. **ONE reader for
/// the live probe and for the fixture controls below**, so the counter-controls
/// exercise the very term the live cell asserts (an assertion about a local
/// constant's own text would be true under every implementation and is the defect
/// this reader closes).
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

/// `P-SM-13` — the pre-stream `StoreError` arm renders the pinned `error` frame
/// under its §11-mapped status AND the same media type, and the route's OTHER media
/// types are unmoved. ∀ of the reachable states F-1/F-2/F-3 (§4.2, each with its
/// pinned request shape) on ONE provider-free spawn, plus the sibling renderer's own
/// wire cell `F-4m`, plus the two negative controls and the `Transport` pointer's
/// source-text witness.
///
/// **RED today** on F-1/F-2/F-3 (the arm returns a `String` ⇒
/// `text/plain; charset=utf-8`). **`F-4m` is GREEN today and after a correct fix** —
/// a PRESERVED-GREEN regression guard: its header is set at
/// `src/bin/gnosis_server.rs:128` and it reddens only under a head-losing
/// extraction. The two negative controls and the pointer witness are GREEN today
/// and after.
#[tokio::test]
async fn p_sm_13_pre_stream_error_carries_the_pinned_media_type() {
    let id = "P-SM-13";
    let strat = SSE_STRAT_IDS[1];
    let mut rng = Rng::seeded(row_seed(SSEPSM13));
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;

    // ---- case 1: the provider-free spawn (§5.1 note 3's first term) ----
    cases += 1;
    let live = Spawned::start(&[]).await;
    let ready = req(live.port(), "GET", "/engine/status", &[]);
    let ready_json: serde_json::Value = serde_json::from_str(&ready.body_string())
        .unwrap_or_else(|e| panic!("the spawn's status must be JSON: {e}"));
    if ready_json["state"] == "Ready" {
        push_cex!(
            cexes,
            "§7.1 cell 2: the spawn must be PROVIDER-FREE (three provider vars removed ⇒ the boot is not Ready); observed state {}",
            ready_json["state"]
        );
    }

    // ---- cases 2–4: the three reachable C-2 states, each with its pinned shape ----
    let counted: [(&str, u16, &str, &str); 3] = [
        ("?query=hello", 503, "engine_unavailable", "F-1"),
        ("", 400, "validation_error", "F-2"),
        ("?query=hello&topK=0", 400, "validation_error", "F-3"),
    ];
    let mut counted_readings: Vec<(&str, Resp, String)> = Vec::new();
    for (probe, want_status, want_code, state) in counted {
        cases += 1;
        let path = format!("/rag/stream{probe}");
        let r = live.get(&path);
        let body = r.body_string();
        if r.status != want_status {
            push_cex!(
                cexes,
                "§4.2 {state} (`{path}`): status must be {want_status}; observed {} (content-type {:?}, body {body:?})",
                r.status,
                r.content_type()
            );
        }
        let count = r.header_count("content-type");
        if count != 1 {
            push_cex!(
                cexes,
                "§4.2 term 2 ({state}): the head must carry EXACTLY ONE `content-type` field; observed {count} (head {:?})",
                r.headers
            );
        }
        match r.content_type().as_deref() {
            Some(v) if v == PINNED_MEDIA_TYPE => {}
            other => push_cex!(
                cexes,
                "§4.2 term 2 ({state} `{path}`): `content-type` must EQUAL `{PINNED_MEDIA_TYPE}` exactly; observed {other:?}"
            ),
        }
        let fr = frames(&body);
        match fr.first() {
            Some((label, _)) if label == "error" => {}
            other => push_cex!(
                cexes,
                "§4.2 term 3 ({state} `{path}`): the body is exactly ONE `error` frame; observed {other:?} (body {body:?})"
            ),
        }
        let code = fr.first().and_then(|(_, f)| {
            f.split("data: ")
                .nth(1)
                .and_then(|d| serde_json::from_str::<serde_json::Value>(d.trim()).ok())
                .and_then(|v| v["code"].as_str().map(str::to_string))
        });
        match code {
            Some(c) if c == want_code => {}
            other => push_cex!(
                cexes,
                "§4.2 term 3 ({state} `{path}`): the frame's `code` must be `{want_code}`; observed {other:?} (body {body:?})"
            ),
        }
        counted_readings.push((state, r, path));
    }
    let _rng_sm = rng.next();

    // ---- case 5: `F-4m`, the mode-400 renderer's own wire cell (GREEN today) ----
    cases += 1;
    let f4m_path = "/rag/stream?query=hello&mode=bogus";
    let f4m = live.get(f4m_path);
    let f4m_body = f4m.body_string();
    if f4m.status != 400 {
        push_cex!(
            cexes,
            "§4.2 F-4m (`{f4m_path}`): status must be 400 (the decode's outer gate rejects the `mode` token; NOT 503 and not 200); observed {} (body {f4m_body:?})",
            f4m.status
        );
    }
    if f4m.header_count("content-type") != 1 {
        push_cex!(
            cexes,
            "§4.2 F-4m: the head must carry EXACTLY ONE `content-type` field; observed {} (head {:?})",
            f4m.header_count("content-type"),
            f4m.headers
        );
    }
    if f4m.content_type().as_deref() != Some(PINNED_MEDIA_TYPE) {
        push_cex!(
            cexes,
            "§4.2 F-4m: `content-type` must EQUAL `{PINNED_MEDIA_TYPE}` exactly (the ONLY wire witness that the `Validation` arm's head survives the extraction); observed {:?}",
            f4m.content_type()
        );
    }
    let f4m_frames = frames(&f4m_body);
    if f4m_frames.len() != 1 || f4m_frames[0].0 != "error" {
        push_cex!(
            cexes,
            "§4.2 F-4m: the body is exactly ONE `error` frame (the pre-stream renderer's response is a single frame, not a stream); observed {:?} (body {f4m_body:?})",
            f4m_frames.iter().map(|(l, _)| l).collect::<Vec<_>>()
        );
    }

    // ---- case 6: the frame-BYTES constructible equality (§4.4 term 2) ----
    cases += 1;
    for (state, r, path) in &counted_readings {
        let probe = path.trim_start_matches("/rag/stream");
        let want = encode_event(&RagChunk::Error(probe_store_error(probe)));
        let got = r.body_string();
        if got != want {
            push_cex!(
                cexes,
                "§4.2 term 3 / §4.4 term 2 ({state} `{path}`): the body must EQUAL `encode_event(&RagChunk::Error(<that probe's own StoreError>))`; observed {got:?}, want {want:?}"
            );
        }
    }
    let want_f4m = encode_event(&RagChunk::Error(probe_store_error(
        "?query=hello&mode=bogus",
    )));
    if f4m_body != want_f4m {
        push_cex!(
            cexes,
            "§4.4 term 2's F-4m bullet: the body must EQUAL `encode_event(&RagChunk::Error(<that probe's ValidationError>))`; observed {f4m_body:?}, want {want_f4m:?}"
        );
    }

    // ---- case 7: the `/changes` negative control (its request shape is PINNED) ----
    cases += 1;
    let changes = live.get("/changes");
    let changes_body = changes.body_string();
    if changes.status != 200 {
        push_cex!(
            cexes,
            "§7.4's `/changes` control: `GET /changes` with the token and NO query string must answer 200; observed {} (body {changes_body:?})",
            changes.status
        );
    }
    if changes.header_count("content-type") != 1
        || changes.content_type().as_deref() != Some(PINNED_MEDIA_TYPE)
    {
        push_cex!(
            cexes,
            "§7.4's `/changes` control: `content-type` must EQUAL `{PINNED_MEDIA_TYPE}` exactly once; observed {:?} (count {}, head {:?})",
            changes.content_type(),
            changes.header_count("content-type"),
            changes.headers
        );
    }
    if !changes_body.starts_with("event: cursor\ndata: ") {
        push_cex!(
            cexes,
            "§7.4's `/changes` control: the body's FIRST frame must be the cursor frame, so the probe cannot be read as satisfied on the pre-head refusal arm; observed {changes_body:?}"
        );
    }

    // ---- case 8: the token-less `401` negative control (exact-value, NEW here) ----
    cases += 1;
    let unauth = live.get_token_less("/rag/stream");
    let unauth_body = unauth.body_string();
    if unauth.status != 401 {
        push_cex!(
            cexes,
            "§4.3 row 4: a token-less `/rag/stream` must answer 401; observed {} (body {unauth_body:?})",
            unauth.status
        );
    }
    if unauth.header_count("content-type") != 1
        || unauth.content_type().as_deref() != Some("application/json")
    {
        push_cex!(
            cexes,
            "§4.3 row 4 / §7.4: the 401's `content-type` must EQUAL `application/json` exactly ONCE (the first exact-header assertion of that value); observed {:?} (count {}, head {:?})",
            unauth.content_type(),
            unauth.header_count("content-type"),
            unauth.headers
        );
    }
    if unauth_body.contains("data:") {
        push_cex!(
            cexes,
            "§4.3 row 4: the 401 carries NO frame (no `data:` in the body); observed {unauth_body:?}"
        );
    }

    // ---- case 9: the `Transport` pointer's source-text witness ----
    cases += 1;
    let bin = strip_comments(&read_rel("src/bin/gnosis_server.rs"));
    let transport_region = arm_region(
        &item_region(&bin, "fn sse_decode_error_response("),
        "QueryDecodeError::Transport(e) =>",
    );
    if transport_region.is_empty() {
        push_cex!(
            cexes,
            "§4.5 item 4: the `Transport(e)` arm's own text must be locatable (for this BRACE-LESS arm the region is the arm's OWN EXPRESSION TEXT, up to the `,` that ends it in its `match`)"
        );
    }
    // (a) POSITIVE — the arm's body IS the shared JSON renderer's call, read by the
    //     ONE positive-form helper the fixture controls below are graded by too.
    if !pointer_positive_form(&transport_region) {
        push_cex!(
            cexes,
            "§4.5 item 4 (a): the `Transport(e)` arm's own text must contain the call `decode_error_response(&e)` (the absence half alone would pass a `Transport` arm rewritten to return its own tuple); observed region {transport_region:?}"
        );
    }
    // (b) the same region carries NO SSE literal (and the sibling `Validation`
    //     arm's literal at `:128` is NOT in the region — the brace-less spelling).
    if transport_region.contains("text/event-stream") {
        push_cex!(
            cexes,
            "§4.5 item 4 (b): the `Transport(e)` arm's own text must carry no SSE media-type spelling at all (the unframeable branch stays `application/json` by two live clauses); observed region {transport_region:?}"
        );
    }
    // (c) COUNTER-CONTROLS — a comment-only literal, and an own-tuple rewrite, must
    //     FAIL the positive form **when run through the same reader the live check
    //     uses** (`pointer_fixture_region`: `strip_comments` → `item_region` →
    //     `arm_region`) and be graded by the same `pointer_positive_form` term. The
    //     fixture pair is a POSITIVE CONTROL plus the negative, so the negative's
    //     reading is not vacuous: the reader demonstrably reports the call when the
    //     arm really carries it.
    const COMMENT_ONLY_BODY: &str =
        "QueryDecodeError::Transport(e) => { // text/event-stream\n decode_error_response(&e) }";
    let comment_only = strip_comments(COMMENT_ONLY_BODY);
    if literal_token_count(&tokenize(&comment_only)) != 0
        || !comment_only.contains(POINTER_RENDERER_CALL)
    {
        push_cex!(
            cexes,
            "§4.5 item 4 (c): an arm whose only literal is inside a COMMENT must be excluded by the stripper; observed {comment_only:?}"
        );
    }
    // POSITIVE CONTROL — a `Transport` arm whose body IS the shared renderer's call.
    const POINTER_FIXTURE_BIN: &str = "fn sse_decode_error_response(e: QueryDecodeError) -> Response {\n    match e {\n        QueryDecodeError::Transport(e) => decode_error_response(&e),\n        QueryDecodeError::Validation(e) => (StatusCode::BAD_REQUEST, frame).into_response(),\n    }\n}";
    let pointer_fixture = pointer_fixture_region(POINTER_FIXTURE_BIN);
    if pointer_fixture.is_empty() || !pointer_positive_form(&pointer_fixture) {
        push_cex!(
            cexes,
            "§4.5 item 4 (c) POSITIVE CONTROL: a `Transport` arm whose body IS `decode_error_response(&e)` must HOLD the positive form through the SAME reader the live check uses (`strip_comments` + `item_region` + `arm_region`) — without this reading the negative fixture below could pass vacuously; observed region {pointer_fixture:?}"
        );
    }
    // THE COUNTER-CONTROL of §4.5 item 4 / §7.4's last row: the arm rewritten to
    // return its OWN `(status, [(CONTENT_TYPE, "text/event-stream")], body)` without
    // the shared renderer's call. It carries the literal (checked at the TOKEN level
    // on the RESOLVED region, inside the reader's own path) and MUST fail the
    // positive form.
    const OWN_TUPLE_FIXTURE_BIN: &str = "fn sse_decode_error_response(e: QueryDecodeError) -> Response {\n    match e {\n        QueryDecodeError::Transport(e) => (StatusCode::OK, [(header::CONTENT_TYPE, \"text/event-stream\")], String::new()).into_response(),\n        QueryDecodeError::Validation(e) => (StatusCode::BAD_REQUEST, frame).into_response(),\n    }\n}";
    let own_tuple_fixture = pointer_fixture_region(OWN_TUPLE_FIXTURE_BIN);
    if own_tuple_fixture.is_empty()
        || literal_token_count(&tokenize(&own_tuple_fixture)) != 1
        || pointer_positive_form(&own_tuple_fixture)
    {
        push_cex!(
            cexes,
            "§4.5 item 4 (c): the own-tuple counter-control carries the literal yet never calls the shared renderer, so it MUST FAIL the positive form when run through the SAME reader (it also must resolve, and its literal must be readable at the TOKEN level); observed region {own_tuple_fixture:?}"
        );
    }

    verdict(
        id,
        strat,
        &cexes,
        cases,
        SSE_EXECUTED_SM13,
        ssep_skipped_counter(),
    );
}

// ===========================================================================
// `P-TP-11` — §5.1's bin construction witness (TP, cap 12)
// ===========================================================================

/// `P-TP-11` — every SSE response-construction site in the bin carries the pinned
/// media type, and it is the route's OWN construction, never a post-hoc stamp.
/// **Invariant, NOT a count.** All limbs read **comment-stripped** bin text, so a
/// doc comment can neither satisfy nor falsify a limb.
///
/// * **limb 1** (minimum-one-in-handler): the item region of
///   `async fn rag_stream_handler(` contains at least one `"text/event-stream"`
///   literal — **RED pre-fix (the dated red-stage reading), GREEN on the landed
///   tree**; the cell asserts the invariant, so it is satisfied by the fix and
///   reddened by a handler whose own item region carries no literal at all (both
///   arms rendering through helpers);
/// * **limb 2** (no-unheadered-SSE-construction): for **every** `encode_event(`
///   call site in the bin — the three-row site set, each located by its SYMBOL
///   anchor and read as the arm's own text — the site's `E` (the arm's tail
///   expression) BINDS the literal or invokes an `sse_`-prefixed renderer whose OWN
///   tail expression binds it. **The limb is an INVARIANT over its three sites, so
///   this cell asserts GREEN at ALL THREE** — §5.1 limb 2 item 4's per-site table
///   prints the after-the-fix reading (**sites 2 and 3 GREEN after the fix**, site 1
///   — `sse_decode_error_response`'s `Validation(e)` arm — GREEN today), while
///   §14 item 5's *"RED today at exactly TWO of its three sites"* is the **dated
///   pre-fix** reading (the two `rag_stream_handler` arms) and is **not a term of
///   this cell** (see the dated-observation note at the site table below);
/// * **limb 3** (not a stamp): the `fn router(` item region contains no
///   `text/event-stream` literal and no `header(` call — **GREEN today and after
///   the fix**.
///
/// The sibling-literal counter-control is carried as the row's own negative fixture
/// and MUST fail the predicate: a literal parked in a sibling `let` statement that
/// heads nothing is not evidence, and a CONTAINS-over-the-region test would have
/// passed it — that is the defect this predicate closes.
#[test]
fn p_tp_11_every_construction_site_carries_the_pinned_media_type() {
    let id = "P-TP-11";
    let strat = SSE_STRAT_IDS[2];
    let _seed = row_seed(SSEPTP11);
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;

    let raw_bin = read_rel("src/bin/gnosis_server.rs");
    let bin = strip_comments(&raw_bin);

    // ---- case 1: limb 1 — minimum-one-in-handler ----
    cases += 1;
    let handler_case1 = item_region(&bin, "async fn rag_stream_handler(");
    if handler_case1.is_empty() {
        push_cex!(
            cexes,
            "§5.1 limb 1: the item region of `async fn rag_stream_handler(` must be locatable by its anchor (the region is re-located by text, never by the printed line number)"
        );
    }
    let handler_literals = literal_token_count(&tokenize(&handler_case1));
    if handler_literals < 1 {
        push_cex!(
            cexes,
            "§5.1 limb 1: the `rag_stream_handler` item region must contain AT LEAST ONE {PINNED_LITERAL_TOKEN} literal after comment stripping; observed {handler_literals}"
        );
    }
    // §4.10 / `C-10`'s test-assertable negative, a SUB-CHECK inside this limb's case
    // (not a case of its own): a response-arm edit may not introduce a new panic
    // path, and the handler's own signature is infallible `Response` (never
    // `Result`/`Option`, so no `?` either). It is read at the TOKEN level
    // (`c10_offenses`): a `?`/`panic!`/`unwrap`/`expect` inside a STRING literal is
    // ONE token and cannot trip it, while a real one in code still does.
    for offence in c10_offenses(&tokenize(&handler_case1)) {
        push_cex!(
            cexes,
            "§4.10 / C-10: the handler's item region must introduce no `{offence}` (no panic path, no `unwrap`/`expect` on request-derived data, and no `?` — the signature is infallible `Response`), read at the TOKEN level so a spelling inside a string literal cannot trip it"
        );
    }
    // The negative's own FORCE and its string-literal awareness, both machine-checked
    // so a later edit cannot quietly make it vacuous (a `contains`-over-text form
    // would pass the second fixture and, worse, RED a correct handler for a message
    // that merely mentions `panic!`):
    const C10_CODE_OFFENCES: &str = "fn h() -> Response { let m = \"{}\"; panic!(\"{}\", m); let v = q.unwrap(); let w = q.expect(\"y\"); let z = fallible()?; unreachable!(); todo!(); unimplemented!(); let _ = q.unwrap_unchecked(); }";
    let code_offences = c10_offenses(&tokenize(C10_CODE_OFFENCES));
    for want in [
        "?",
        "panic!",
        "unwrap(",
        "expect(",
        "unreachable!",
        "todo!",
        "unimplemented!",
        "unwrap_unchecked(",
    ] {
        if !code_offences.iter().any(|o| o == want) {
            push_cex!(
                cexes,
                "§4.10 / C-10: the token-level negative lost its FORCE — a real `{want}` in the handler's code must still be reported; observed offences {code_offences:?}"
            );
        }
    }
    const C10_STRING_ONLY: &str = "fn h() -> Response { let a = \"panic! .unwrap() .expect( and a ? too\"; let b = r#\"unreachable! todo! unimplemented!\"#; (StatusCode::OK, a, b).into_response() }";
    let string_offences = c10_offenses(&tokenize(C10_STRING_ONLY));
    if !string_offences.is_empty() {
        push_cex!(
            cexes,
            "§4.10 / C-10: a `?`/`panic!`/`unwrap`/`expect` spelling INSIDE a string literal must not trip the negative (the tokenizer makes a string ONE token, and `strip_comments` is not a lexer); observed offences {string_offences:?}"
        );
    }

    // ---- cases 2–4: limb 2 — one case per SYMBOL-ANCHORED site (§5.1 limb 2 items 1–4) ----
    //
    // **THE LIMB IS AN INVARIANT, AND THIS CELL ASSERTS IT — never the pre-fix
    // per-site reading.** §5.1 limb 2 item 4's per-site table is the AFTER-the-fix
    // table (**sites 2 and 3 GREEN after the fix**, site 1 GREEN today), and §14
    // item 5's *"limb 2 is RED today at exactly TWO of its three sites"* is the
    // dated pre-fix reading of the two `rag_stream_handler` arms. Asserting that
    // pre-fix reading here was un-GREEN-able by construction: at exactly the two
    // arms the fix turns GREEN the branches are exhaustive (`holds == false` fires
    // the `!holds` term; `holds == true` fires the disagreement term), so NO
    // implementation state could satisfy both — the cell failed *because* the fix
    // worked. The invariant term is `!holds` below, and it is the whole of the
    // cell's limb-2 verdict.
    //
    // DATED OBSERVATION (the pre-fix tree this red run read; kept for the record and
    // NOT asserted by any cell): site 1 — GREEN; site 2 — RED; site 3 — RED. After
    // the fix — all three GREEN.
    let renderer_item = item_region(&bin, "fn sse_decode_error_response(");
    let handler_item = item_region(&bin, "fn rag_stream_handler(");
    let sites: [(&str, &str, &str); 3] = [
        (
            "site 1 — `sse_decode_error_response`'s `Validation(e)` arm",
            &renderer_item,
            "QueryDecodeError::Validation(e) =>",
        ),
        (
            "site 2 — `rag_stream_handler`'s `Ok(stream)` arm",
            &handler_item,
            "Ok(stream) =>",
        ),
        (
            // The anchor is the arm's own head, and §5.1 limb 2 item 2's **OUTERMOST
            // resolution** rule is what disambiguates it: the bare head `Err(e) =>`
            // also occurs INSIDE site 2's body (`return
            // sse_decode_error_response(e)`), and `arm_region` takes the LAST (=
            // outermost) matching head, which is this site's real arm — whichever of
            // the two shapes (braced or brace-less) the implementation spells it in.
            "site 3 — `rag_stream_handler`'s `Err(e)` arm",
            &handler_item,
            "Err(e) =>",
        ),
    ];
    for (label, item, arm_head) in sites {
        cases += 1;
        // The SHAPE comes back with the region (item 2's own `rest.starts_with('{')`
        // test), so `E` is read by the same rule that located the arm — never by a
        // `{` search that a brace-less arm's embedded closure block would hijack.
        let (region, shape) = arm_region_shaped(item, arm_head);
        if region.is_empty() {
            push_cex!(
                cexes,
                "§5.1 limb 2 item 2 ({label}): the arm's anchored region must be locatable by its symbol anchor; a shifted line number must change no cell"
            );
            continue;
        }
        let e = site_expression_shaped(&region, shape);
        if e.trim().is_empty() {
            // §4.5's `C-9` clause names this failure explicitly: an arm region that
            // resolves to no response-producing expression is a FAILED ROW, not a
            // licence to re-derive the region. `E` is read by
            // `site_expression_shaped`, the same reader the predicate uses, so this
            // check can never disagree with `region_binds_shaped` about what the
            // site's `E` is.
            push_cex!(
                cexes,
                "§4.5 C-9 ({label}): the anchored arm region must have a response-producing expression `E`; the region resolved to no such expression (region {region:?}, shape {shape:?})"
            );
            continue;
        }
        let holds = region_binds_shaped(&raw_bin, &region, shape);
        if !holds {
            push_cex!(
                cexes,
                "§5.1 limb 2 ({label}): the site's `E` (the arm's tail expression) must BIND the {PINNED_LITERAL_TOKEN} literal, or invoke an `sse_`-prefixed renderer defined in this bin whose OWN tail expression binds it. Observed: E = {e:?}, which binds neither — the site is RED, and the limb is an invariant over ALL THREE sites (a pre-fix per-site reading is a dated observation, never a term of this cell)"
            );
        }
    }

    // The row's REQUIRED negative fixtures — each must FAIL the predicate.
    //
    // (1) the sibling-literal counter-control: a parked literal plus an unheadered
    //     `E`. A CONTAINS-over-the-region predicate would pass it.
    const SIBLING_FIXTURE: &str = "{\n    let _pin = \"text/event-stream\";\n    (StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR), frame).into_response()\n}";
    if region_binds(&raw_bin, SIBLING_FIXTURE) {
        push_cex!(
            cexes,
            "§5.1 limb 2 item 3's required counter-control: a literal parked in a sibling `let` statement that heads nothing MUST fail the predicate (membership decides the half, not token order)"
        );
    }
    // (2) a comment-only spelling is already excluded by the stripper (its
    //     direction argument), asserted so the exclusion is machine-checked.
    const COMMENT_FIXTURE: &str =
        "{\n    // \"text/event-stream\"\n    (status, frame).into_response()\n}";
    let comment_only = strip_comments(COMMENT_FIXTURE);
    if literal_token_count(&tokenize(&comment_only)) != 0 {
        push_cex!(
            cexes,
            "§5.1 limb 2 item 3's fixture (a): a literal inside a COMMENT must be deleted by the stripper and can neither satisfy nor falsify a limb"
        );
    }
    // (3) a head-less `sse_`-named helper satisfies nothing by construction: the
    //     name-prefix half alone is name-only.
    let name_only_bin = "fn sse_headless(a: u16, b: String) -> Response { (a, b).into_response() }";
    if expression_binds(
        name_only_bin,
        "sse_headless(status, frame)",
        &mut Vec::new(),
    ) {
        push_cex!(
            cexes,
            "§5.1 limb 2 item 3's helper-binding half: a helper whose OWN tail expression binds nothing satisfies no site — the `sse_` prefix alone gives a site nothing"
        );
    }
    // (4) a helper-local binding that heads nothing must fail (the literal has to
    //     sit in the helper's OWN tail expression).
    let helper_local_let_bin = "fn sse_headless(a: u16, b: String) -> Response { let head = \"text/event-stream\"; (a, b).into_response() }";
    if expression_binds(
        helper_local_let_bin,
        "sse_headless(status, frame)",
        &mut Vec::new(),
    ) {
        push_cex!(
            cexes,
            "§5.1 limb 2 item 3's helper-binding half: a helper-local binding of the literal that heads nothing MUST fail (the literal must sit in the helper's OWN tail expression)"
        );
    }
    // (5) the cycle cap: two mutually-recursive `sse_` helpers that never reach a
    //     binding tail expression terminate AND fail.
    let cycle_bin = "fn sse_a(x: u8) -> Response { sse_b(x).into_response() }\nfn sse_b(x: u8) -> Response { sse_a(x).into_response() }";
    if expression_binds(cycle_bin, "sse_a(1)", &mut Vec::new()) {
        push_cex!(
            cexes,
            "§5.1 limb 2 item 3's once-per-name cap: a mutual recursion that never reaches a literal-binding tail expression must terminate and FAIL"
        );
    }
    // (6) THE END-TO-END NEGATIVE, through this cell's OWN site path (`item_region` +
    //     `arm_region` + `region_binds`): a wrong implementation whose `Ok(stream)`
    //     arm's `E` leaves the head unheadered, with the `encode_event(` call parked in
    //     the closure that is not `E` — the pre-fix shape §5.1 limb 2 item 4 prints RED
    //     for site 2. It MUST fail, so the term that fires when the fix regresses is
    //     exercised here rather than only in the landed tree's `holds == true` reading.
    const UNHEADERED_ARM_BIN: &str = "fn rag_stream_handler() -> Response {\n    match store.rag_stream(&query, &options).await {\n        Ok(stream) => {\n            let body = Body::from_stream(stream.map(|chunk| {\n                Ok::<_, std::convert::Infallible>(axum::body::Bytes::from(encode_event(&chunk)))\n            }));\n            (StatusCode::OK, body).into_response()\n        }\n        Err(e) => {\n            (status, frame).into_response()\n        }\n    }\n}";
    let unheadered_item = item_region(UNHEADERED_ARM_BIN, "fn rag_stream_handler(");
    let (unheadered_arm, unheadered_shape) = arm_region_shaped(&unheadered_item, "Ok(stream) =>");
    if unheadered_arm.is_empty()
        || region_binds_shaped(UNHEADERED_ARM_BIN, &unheadered_arm, unheadered_shape)
    {
        push_cex!(
            cexes,
            "§5.1 limb 2 item 4's row-2 counter-control (the end-to-end negative): an `Ok(stream)` arm whose `E` is a bare `(StatusCode::OK, body).into_response()` while the `encode_event(` call sits in the closure that is NOT `E` must resolve by its anchor and FAIL the predicate"
        );
    }
    // (7) §5.1 limb 2 item 2's TWO SHAPES ARE ONE RULE — the BRACE-LESS arm must
    //     RESOLVE (by the LAST = outermost matching head) and be GRADED, never
    //     reported as an unlocatable arm: a valid spelling that reddened the row
    //     would be an instrument artefact rather than a finding. The positive control
    //     binds through the helper's own tail expression; the negative control beside
    //     it is the same shape left unheadered and MUST FAIL.
    const BRACELESS_BIN: &str = "fn sse_frame_response(status: u16, frame: String) -> Response {\n    (\n        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),\n        [(header::CONTENT_TYPE, \"text/event-stream\")],\n        frame,\n    )\n        .into_response()\n}\nfn rag_stream_handler() -> Response {\n    match store.rag_stream(&query, &options).await {\n        Ok(stream) => {\n            let (v, _) = match decode() {\n                Ok(v) => (v, 0),\n                Err(e) => return sse_decode_error_response(e),\n            };\n            (StatusCode::OK, Body::from_stream(stream), v).into_response()\n        }\n        Err(e) => sse_frame_response(status, frame),\n    }\n}";
    let braceless_item = item_region(BRACELESS_BIN, "fn rag_stream_handler(");
    let (braceless_arm, braceless_shape) = arm_region_shaped(&braceless_item, "Err(e) =>");
    if braceless_arm.is_empty()
        || !region_binds_shaped(BRACELESS_BIN, &braceless_arm, braceless_shape)
    {
        push_cex!(
            cexes,
            "§5.1 limb 2 item 2/3 (the brace-less shape): a BRACE-LESS arm must resolve through the LAST (outermost) matching head — never the `Err(e) => return …` early return nested in site 2's body — and be graded on its OWN expression text, which here binds the literal through the helper's tail expression; observed region {braceless_arm:?}, shape {braceless_shape:?}"
        );
    }
    const BRACELESS_UNHEADERED_BIN: &str = "fn rag_stream_handler() -> Response {\n    match store.rag_stream(&query, &options).await {\n        Ok(stream) => (StatusCode::OK, Body::from_stream(stream)).into_response(),\n        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, frame).into_response(),\n    }\n}";
    let braceless_bad_item = item_region(BRACELESS_UNHEADERED_BIN, "fn rag_stream_handler(");
    let (braceless_bad_arm, braceless_bad_shape) =
        arm_region_shaped(&braceless_bad_item, "Err(e) =>");
    if braceless_bad_arm.is_empty()
        || region_binds_shaped(
            BRACELESS_UNHEADERED_BIN,
            &braceless_bad_arm,
            braceless_bad_shape,
        )
    {
        push_cex!(
            cexes,
            "§5.1 limb 2 item 3: a BRACE-LESS arm whose own expression text is an unheadered `(status, frame).into_response()` must resolve and FAIL — the brace-less shape is graded, never excused"
        );
    }
    // (7b) THE BRACE-LESS-ARM-WITH-A-CLOSURE-BLOCK CONTROL (§5.1 limb 2 item 2's own
    //      shape test): a BRACE-LESS `Ok(stream)` arm whose expression embeds the
    //      `stream.map(|chunk| { … })` block. The `{` in that region is the
    //      CLOSURE's, not the arm's body, so a `region.contains('{')` discriminator
    //      reads the closure's tail (`Ok::<_, Infallible>(…)`) as `E` and REDS a
    //      correct implementation. Graded through the SAME reader path the live sites
    //      use (`item_region` + `arm_region_shaped` + `region_binds_shaped`), the
    //      arm's own expression text IS `E` and binds the literal in its
    //      `CONTENT_TYPE` slot: this control must HOLD; the unheadered spelling beside
    //      it must FAIL. Both are graded on the shape the anchor returned, never on a
    //      `{` search.
    const BRACELESS_CLOSURE_BIN: &str = "fn rag_stream_handler() -> Response {\n    match store.rag_stream(&query, &options).await {\n        Ok(stream) => (StatusCode::OK, [(header::CONTENT_TYPE, \"text/event-stream\")], Body::from_stream(stream.map(|chunk| {\n            Ok::<_, std::convert::Infallible>(axum::body::Bytes::from(encode_event(&chunk)))\n        }))).into_response(),\n        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, frame).into_response(),\n    }\n}";
    let closure_item = item_region(BRACELESS_CLOSURE_BIN, "fn rag_stream_handler(");
    let (closure_arm, closure_shape) = arm_region_shaped(&closure_item, "Ok(stream) =>");
    if closure_arm.is_empty()
        || closure_shape != ArmShape::Braceless
        || !closure_arm.contains('{')
        || !region_binds_shaped(BRACELESS_CLOSURE_BIN, &closure_arm, closure_shape)
    {
        push_cex!(
            cexes,
            "§5.1 limb 2 item 2 (the brace-less arm whose expression embeds a closure block): the region must resolve as BRACELESS (the `{{` it carries belongs to the closure, not to the arm's body) and be graded on its OWN expression text, which binds the literal in its `CONTENT_TYPE` slot — a `{{`-keyed discriminator would grade the closure's tail and RED a correct implementation; observed region {closure_arm:?}, shape {closure_shape:?}"
        );
    }
    const BRACELESS_CLOSURE_UNHEADERED_BIN: &str = "fn rag_stream_handler() -> Response {\n    match store.rag_stream(&query, &options).await {\n        Ok(stream) => (StatusCode::OK, Body::from_stream(stream.map(|chunk| {\n            Ok::<_, std::convert::Infallible>(axum::body::Bytes::from(encode_event(&chunk)))\n        }))).into_response(),\n        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, frame).into_response(),\n    }\n}";
    let closure_bad_item = item_region(BRACELESS_CLOSURE_UNHEADERED_BIN, "fn rag_stream_handler(");
    let (closure_bad_arm, closure_bad_shape) =
        arm_region_shaped(&closure_bad_item, "Ok(stream) =>");
    if closure_bad_arm.is_empty()
        || closure_bad_shape != ArmShape::Braceless
        || region_binds_shaped(
            BRACELESS_CLOSURE_UNHEADERED_BIN,
            &closure_bad_arm,
            closure_bad_shape,
        )
    {
        push_cex!(
            cexes,
            "§5.1 limb 2 item 3 (the same brace-less closure-embedding shape, left unheadered): the arm must still resolve as BRACELESS and FAIL — the shape control is not a licence for an unheadered `E`"
        );
    }

    // (8) §5.1 limb 2 item 3's LAST-WRITE definition: the `.header(` call that HEADS
    //     `E` is the LAST one that sets a `CONTENT_TYPE` slot, so a literal sitting in
    //     an EARLIER, overwritten call is NOT evidence and the site must FAIL.
    const OVERWRITTEN_HEADER_EXPR: &str = "Response::builder().header(header::CONTENT_TYPE, \"application/json\").header(header::CONTENT_TYPE, \"text/event-stream\").header(header::CONTENT_TYPE, \"application/json\").body(body).into_response()";
    if expression_binds(&raw_bin, OVERWRITTEN_HEADER_EXPR, &mut Vec::new()) {
        push_cex!(
            cexes,
            "§5.1 limb 2 item 3's last-write definition: a literal in an EARLIER, overwritten `.header(` call MUST fail — the call that heads `E` is the LAST CONTENT_TYPE-setting one"
        );
    }
    // (9) the same rule's POSITIVE control: the literal in the LAST such call holds.
    const LAST_HEADER_EXPR: &str = "Response::builder().header(header::CONTENT_TYPE, \"application/json\").header(header::CONTENT_TYPE, \"text/event-stream\").body(body).into_response()";
    if !expression_binds(&raw_bin, LAST_HEADER_EXPR, &mut Vec::new()) {
        push_cex!(
            cexes,
            "§5.1 limb 2 item 3's last-write definition: the literal in the LAST CONTENT_TYPE-setting `.header(` call — the call that heads `E` — must HOLD the half"
        );
    }

    // ---- case 5: limb 3 — not a stamp ----
    cases += 1;
    let router_region = item_region(&bin, "fn router(");
    if router_region.is_empty() {
        push_cex!(
            cexes,
            "§5.1 limb 3: the `fn router(` item region must be locatable by its anchor"
        );
    }
    if router_region.contains(PINNED_LITERAL_TOKEN) {
        push_cex!(
            cexes,
            "§5.1 limb 3 (not a stamp): the `fn router(` item region must contain NO {PINNED_LITERAL_TOKEN} literal — the media type is the route's OWN construction, never a post-hoc stamp on the router"
        );
    }
    if has_header_call(&tokenize(&router_region)) {
        push_cex!(
            cexes,
            "§5.1 limb 3: the `fn router(` item region must carry no `header(` call"
        );
    }

    verdict(
        id,
        strat,
        &cexes,
        cases,
        SSE_EXECUTED_TP11,
        ssep_skipped_counter(),
    );
}

// ===========================================================================
// §5.4 item 6 — the unit's 4th budget-discipline witness (a FUNCTION, not a row)
// ===========================================================================

/// The **4th witness** (§5.4 item 6): the caps/terms discipline of this unit's
/// layer — **not** a register row and **not** a behavioural claim.
///
/// It asserts **`caps.len() == 3`**; the **exact cap vector `[15, 20, 12]`**
/// element-wise (so a later edit cannot move one cap without moving the
/// arithmetic); **`Σ caps == 47`** as a **literal**; **every cap `≤ 100`**; every
/// **executed** count `> 0` and `≤` its own row's cap; and the **executed Σ**
/// against a pinned literal (**`22`** — the red run's own reading, §5.4 item 7,
/// against §5.4 item 8's pinned corpus shape `8 / 9 / 5`).
///
/// The caps and the executed counts are kept in **separate** constants (§5.4
/// item 2), so no guard here is a constant-vs-constant tautology.
///
/// It asserts **no other unit's** cap total, and this unit's `47` **does not join
/// the `1592` binary ledger** (§5.4 item 6): that ledger is the five-unit binary
/// total computed and printed in `p2-gnosis-server.md:2818` and asserted at
/// `tests/props_dd1.rs:721-726`. **No sibling witness's `caps.len()` and no
/// sibling witness's cap-vector assertion moves, and this unit owes zero edits to
/// them** — every sibling discipline function reads its own constants.
#[test]
fn sse_layer_budget_discipline() {
    // (id, tag, cap, executed literal, strat: id)
    let rows: [(&str, u64, u32, u32, &str); 3] = [
        (
            "P-IM-49",
            SSEPIM49,
            B_SSE_IM49,
            SSE_EXECUTED_IM49,
            SSE_STRAT_IDS[0],
        ),
        (
            "P-SM-13",
            SSEPSM13,
            B_SSE_SM13,
            SSE_EXECUTED_SM13,
            SSE_STRAT_IDS[1],
        ),
        (
            "P-TP-11",
            SSEPTP11,
            B_SSE_TP11,
            SSE_EXECUTED_TP11,
            SSE_STRAT_IDS[2],
        ),
    ];
    let mut cexes: Vec<String> = Vec::new();

    // §5.4 item 6's first term: the cap VECTOR's length. A `caps`-named vector
    // length is neither a route nor an endpoint count site, so the `props_a2`
    // count-site census (§7.2 trap 1) reads none of this function's sites.
    let caps: [u32; 3] = [B_SSE_IM49, B_SSE_SM13, B_SSE_TP11];
    let cap_len = caps.len();
    if cap_len != 3 {
        push_cex!(
            cexes,
            "§5.4 item 6: `caps.len()` must be 3 (the register's three rows); observed {cap_len}"
        );
    }
    let executed: [u32; 3] = [SSE_EXECUTED_IM49, SSE_EXECUTED_SM13, SSE_EXECUTED_TP11];

    // The exact cap vector, element-wise.
    let pinned_caps: [u32; 3] = [15, 20, 12];
    for (i, (id, _tag, cap, _exec, _strat)) in rows.iter().enumerate() {
        if *cap != pinned_caps[i] {
            push_cex!(
                cexes,
                "§5.2: {id}'s cap {cap} != the pinned {}",
                pinned_caps[i]
            );
        }
    }

    // Every cap <= 100; every executed count > 0 and <= its own row's cap.
    for (i, (id, _tag, cap, exec, _strat)) in rows.iter().enumerate() {
        if *cap > 100 {
            push_cex!(
                cexes,
                "§5.2: {id} cap {cap} exceeds the per-row <= 100 rule"
            );
        }
        if *cap == 0 || *exec == 0 {
            push_cex!(
                cexes,
                "§5.4 item 6: {id} has a zero cap or executes zero cases"
            );
        }
        if *exec > *cap {
            push_cex!(
                cexes,
                "§5.4 item 6: {id} executed {exec} cases exceed its cap {cap} — the guard would fire"
            );
        }
        if executed[i] != *exec {
            push_cex!(
                cexes,
                "§5.4 item 6: {id}'s executed vector and its row literal disagree"
            );
        }
    }

    // The cap sum as a LITERAL; the per-unit cap is asserted here too.
    let cap_total: u32 = caps.iter().sum();
    if cap_total != 47 {
        push_cex!(
            cexes,
            "§5.2: the cap sum {cap_total} drifted from the pinned 47 (15 + 20 + 12)"
        );
    }
    if cap_total > 400 {
        push_cex!(
            cexes,
            "§5.2: the cap sum {cap_total} exceeds the <= 400 per-unit cap (3 rows)"
        );
    }
    if cap_total != SSE_CAP_TOTAL {
        push_cex!(
            cexes,
            "§5.2: the cap sum {cap_total} != the constant SSE_CAP_TOTAL {SSE_CAP_TOTAL}"
        );
    }

    // The executed sum against its pinned literal (§5.4 item 7).
    let executed_total: u32 = executed.iter().sum();
    if executed_total != SSE_EXECUTED_TOTAL {
        push_cex!(
            cexes,
            "§5.4 item 7: the executed sum {executed_total} != the pinned literal {SSE_EXECUTED_TOTAL} (the red run's own reading, re-confirmed at greens) — a corpus edit fails on a LITERAL instead of agreeing with itself"
        );
    }

    // §5.3 — the three tags are PINNED by value (a tag move would re-seed a row's
    // generated cases) and the three `strat:` ids are pairwise distinct.
    let pinned_tags: [(&str, u64, &str); 3] = [
        ("P-IM-49", 0x5353_4550_494D_3439, "SSEPIM49"),
        ("P-SM-13", 0x5353_4550_534D_3133, "SSEPSM13"),
        ("P-TP-11", 0x5353_4550_5450_3131, "SSEPTP11"),
    ];
    for (i, (id, tag, _cap, _exec, _strat)) in rows.iter().enumerate() {
        let (want_id, want_tag, want_name) = pinned_tags[i];
        if id != &want_id {
            push_cex!(cexes, "§5.3: row {i}'s id is `{id}`, not `{want_id}`");
        }
        if *tag != want_tag {
            push_cex!(
                cexes,
                "§5.3: {id}'s tag constant {tag:#x} != the pinned {want_tag:#x} (`{want_name}`) — a tag move would re-seed the row's corpus"
            );
        }
    }
    for (i, a) in SSE_STRAT_IDS.iter().enumerate() {
        for b in SSE_STRAT_IDS.iter().skip(i + 1) {
            if a == b {
                push_cex!(
                    cexes,
                    "§5.3: the `strat:` ids must be pairwise distinct; observed `{a}` twice"
                );
            }
        }
    }
    // No cell BEGINS with its own `strat:` id: each id names its own column, so the
    // register is not a per-row copy of one strategy string.
    for (id, strat) in ["P-IM-49", "P-SM-13", "P-TP-11"]
        .iter()
        .zip(SSE_STRAT_IDS.iter())
    {
        if id.starts_with(strat) {
            push_cex!(
                cexes,
                "§5.3: `{id}` must not begin with its own `strat:` id `{strat}`"
            );
        }
    }

    // ---- the SCOPE NOTE (§5.4 item 6's ledger clause), folded into THIS witness so
    // the target carries exactly the FOUR test fns §7.3/§13 declare (3 row fns + this
    // budget fn) — and printed, so the omission is auditable rather than silent.
    //
    // It is a NOTE and not a guard: the `1592` binary-ledger reconciliation is
    // explicitly NOT owed, because `47` is ONE unit's layer while the ledger is five
    // units' binary total (`400 + 400 + 127 + 355 + 310`, computed and printed at
    // `docs/specs/p2-gnosis-server.md:2818` and asserted at `tests/props_dd1.rs:721-726`).
    // **No constant-vs-constant comparison reads as a guard here** (§5.4 item 2): the
    // scope note states the omission and asserts nothing about it.
    println!(
        "[SSE-LAYER] scope note (§5.4 item 6): this witness asserts NO other unit's cap total — the unit's cap sum {SSE_CAP_TOTAL} (one unit's layer) does NOT join the `1592` five-unit binary ledger (400 + 400 + 127 + 355 + 310, `p2-gnosis-server.md:2818`, asserted at `tests/props_dd1.rs:721-726`); no reconciliation is owed and none is attempted. §5.4 item 5 also holds here: skips are REPORTED below, never silent."
    );
    // §5.4 item 5, as a runtime reading (never a constant-vs-constant comparison):
    // the skipped-instance set this layer names must be non-empty and is printed.
    let skipped = ssep_skipped_counter();
    if skipped < 1 {
        push_cex!(
            cexes,
            "§5.4 item 5: skips are reported, never silent — this layer names its non-executable instances, so the reported set must be non-empty; observed {skipped}"
        );
    }

    if cexes.is_empty() {
        println!(
            "[SSE-LAYER][budget-discipline] HELD — caps {caps:?} (sum {cap_total} <= 400), executed {executed:?} (sum {executed_total}), every cap <= 100, every executed <= its cap"
        );
    } else {
        println!("[SSE-LAYER][budget-discipline] BROKEN: {cexes:?}");
    }
    println!(
        "[SSE-LAYER] skipped instances (not executable under this contract): {skipped} {SSEP_SKIPPED_NAMES:?}"
    );
    assert!(
        cexes.is_empty(),
        "[SSE-LAYER][budget-discipline] BROKEN: {cexes:?}"
    );
}
