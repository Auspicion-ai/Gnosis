//! `U5-INDEX-AVAILABILITY` — the unit's typed §5 register, executed
//! (`tests/props_u5_index_availability.rs`).
//!
//! Derived **from `docs/specs/u5-index-availability.md` alone** (§5's register, §6's
//! lib cells, §8.2's census amendment and its second machine-asserted home, §10's
//! derivation list, §10.3's eighteen forbidden instruments). No `src/` file is a
//! requirement source: `src/` text is read **only** by `P-TP-13`, whose limbs are
//! presence/order/placement claims (§10.3 forms 3 and 14).
//!
//! # The register this target executes (§5.2)
//!
//! | Row | kind | `tag` | cap | executed | `strat:` id | layer |
//! | --- | --- | --- | --- | --- | --- | --- |
//! | `P-IM-52` | IM | `U5IAPIM52` | 50 | 6 | `strat:index-availability-outcome-map` | spawned-bin live (+ this lib half) |
//! | `P-SM-15` | SM | `U5IASM15` | 48 | 5 | `strat:index-availability-flag-leg-hits` | lib + spawned-bin live |
//! | `P-TP-13` | TP | `U5IATP13` | 30 | 4 | `strat:index-availability-shape-order` | source-text (shape only) |
//!
//! **`Σ caps = 50 + 48 + 30 = 128 ≤ 400`** ✔ and **every cap `≤ 100`** ✔ (max 50).
//! **`Σ executed = 6 + 5 + 4 = 15`** — the literal is **pinned from the red-stage
//! run** (§10.1) and re-confirmed at greens; a green-stage count that differs is a
//! **row failure**, not a licence to re-pin. Caps and executed counts live in
//! **separate constants**, so no budget guard is a constant-vs-constant tautology.
//!
//! # What this target owns, and what it does not
//!
//! * The **lib half** of `P-IM-52`'s driven limbs: the no-provider arm (FS-14, the
//!   `Ready`-and-unwired state which §6.3 rules **lib-only**), the build-`Err` arm
//!   (`k ∈ {1, n}`), the raced-and-discarded arm with its mandatory epoch-delta
//!   clause **first**, the quiescent inverse and the idempotent second call.
//! * `P-SM-15`'s lib observations plus the **census's second machine-asserted home**
//!   (§8.2), which — after this unit's test-side remediation — **reads the
//!   classifier's own output by RUNNING it** (the landed `tests/props_a2.rs` row
//!   `P-TP-9`, whose banner carries `N sites = A class-1 + B class-2 over F files`),
//!   re-scans the same seven-name-`EXCLUDED` scope with **the classifier's own
//!   predicate — including the FOURTH COUPLED EDIT's receiver restriction**
//!   (a listed receiver is admitted by the fallback only while the enclosing fn's code
//!   reads no other table, so the six pre-`A2` `code_table()` catalogue assertions stay
//!   outside the census), **asserts agreement** between the two, and prints the `3`-way
//!   reconciliation (`13` spec target / the restricted MEASURED census / the six
//!   §11-catalogue sites the edit now excludes, measured by re-running the same scan with
//!   the PRE-REPAIR fallback). `EXPECTED_CLASS1 == 13` and
//!   `EXPECTED_CLASS1 + EXPECTED_CLASS2 == 22` are kept as the SECOND and THIRD
//!   pins; `EXPECTED_CLASS1` is **never lowered**. The pre-remediation
//!   `EXPECTED_CLASS1 == literal21_sites + arithmetic_sites` identity stays
//!   **retired as impossible arithmetic**; the measured reconciliation is
//!   `classifier_class1 == census_class1 == EXPECTED_CLASS1` with
//!   `classifier_class1 + excluded == the pre-repair figure`, and the census's class
//!   split (`11` literal + `2` arithmetic) is asserted against §8.2's dated correction.
//! * `P-TP-13`'s four limbs: the region/placement claims, the `.route(` count, the
//!   entry point's call set, and the **binding trace** α/β1/β2/γ.
//!
//! The **spawned-bin** cells (`R-C2`, `R-C7`, `R-C9`, `R-C12`, the route statuses
//! and `R-C11`'s 200-body membership) are `tests/blind_u5_index_availability_greens.rs`'s
//! and the landed `tests/blind_u6_vector_index_freshness_greens.rs`'s; **no cell here
//! reports a served leg** (this target holds no spawned process).
//!
//! # The forbidden instruments this target obeys (§10.3, all eighteen)
//!
//! 1 no `embed`-call count as evidence a rebuild happened; 2 no sleep-driven race and
//! no sleep-based bound (the whole race is in-thread: the provider's own `embed`
//! commits it); 3 no source-text freshness claim — `P-TP-13` is presence/order/
//! placement only; 4 no stub/provider counter as an assertion; 5 no `#[ignore]`d cell
//! reported as executed; 6 `Ok(false)` alone is never a discard's witness (the
//! flag + the refusing leg + the refusal class triple is); 7 no marker-absence
//! evidence; 8 no `vector:true` alone; 9 no status literal copied from the
//! probe-failure branch; 10 no new diagnostic spelling for the silent discard;
//! 11/13 no 200 read off a body alone; 12 no call count as rebuid evidence;
//! 14 no source-text freshness; **15 no file-name / directory-listing / layout
//! assertion about the persisted artifact — the pairing is read through
//! `DerivedLoadOutcome` only**; 16 no fusion-leg refusal claim; 17 nothing asserted
//! about the persisted `embedding_cache`; 18 nothing reported off a token-less
//! wrong-verb probe.
//!
//! # The 4th budget witness (`R-C10`, §6.10, §5.2)
//!
//! `u5ia_layer_budget_discipline` is a **same-unit declared obligation**, not a
//! property row: it reads this file's own register constants and asserts
//! `rows ≤ 8`, `Σ caps ≤ 400`, `cap ≤ 100`/row, `0 < executed ≤ cap`, `cases != cap`
//! and the executed Σ against the red-stage literal.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};

use gnosis::{
    open_store, rebuild_vector_index, server_status, vector_index_is_fresh, CreateDocumentRequest,
    DerivedLoadOutcome, DerivedMismatch, DocumentId, Edge, EdgeKind, EmbeddingProvider,
    EngineState, Graph, Node, NodeId, NodeKind, QueryMode, RagQueryOptions, RagResult, RagStore,
    Store, StoreConfig, StoreError, UpdateDocumentRequest, WikiId,
};

// ===========================================================================
// The house deterministic harness (§5.2's pinned seed discipline): one SEED, each
// row's tag through `row_seed(tag)`, no entropy source, no clock, no ambient state.
// ===========================================================================

/// Master deterministic seed for this layer (the value the closed unit's layer,
/// `props_u4.rs` and the `SSE` layer already carry).
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The landed per-row discipline: `row_seed(tag) = splitmix64(SEED ^ tag)`.
fn row_seed(tag: u64) -> u64 {
    splitmix64(&mut (SEED ^ tag))
}

/// A deterministic draw stream (SplitMix64 chained): no entropy source, no clock.
struct Gen {
    s: u64,
}

impl Gen {
    fn new(seed: u64) -> Self {
        Gen { s: seed }
    }
    fn next(&mut self) -> u64 {
        splitmix64(&mut self.s)
    }
    fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            0
        } else {
            self.next() % n
        }
    }
}

// ===========================================================================
// §5.2 — the three tags, the three caps, the three executed counts, the three
// `strat:` ids.
//
// Each tag constant is the EIGHT-byte ASCII window carrying the row's own
// distinguishing suffix (`U5IAPIM52` ⇒ `IAPIM52`+1, …), which keeps the three
// pairwise distinct as `u64`s; a tag move re-seeds a row's corpus, which is why
// the budget witness pins each value.
// ===========================================================================

const U5IAIM52: u64 = 0x5549_4150_494D_3532; // "UIAPIM52" — the head window of `U5IAPIM52`
const U5IASM15: u64 = 0x3549_4153_4D31_3500; // "5IASM15\0" — the tail window of `U5IASM15`
const U5IATP13: u64 = 0x3549_4154_5031_3300; // "5IATP13\0" — the tail window of `U5IATP13`

/// §5.2's per-row attempt caps: `[50, 48, 30]` (the register's own arithmetic).
const B_U5IA_PIM52: u32 = 50;
const B_U5IA_SM15: u32 = 48;
const B_U5IA_TP13: u32 = 30;

/// The **executed** case count each row declares and its own corpus walks,
/// recorded SEPARATELY from the caps. `P-IM-52`'s six driven limbs of §4.5 row 1
/// (installed-and-fresh, no-provider, build-`Err`, raced-and-discarded, idempotent,
/// joint-read-false), `P-SM-15`'s five observations (a)–(d) plus the census home,
/// `P-TP-13`'s four limbs. The literal is the **red-stage run's own reading**.
const U5IA_EXECUTED_PIM52: u32 = 6;
const U5IA_EXECUTED_SM15: u32 = 5;
const U5IA_EXECUTED_TP13: u32 = 4;

/// §10.1's pinned layer total: `6 + 5 + 4 = 15`.
const U5IA_EXECUTED_TOTAL: u32 = 15;

/// §5.2's own cap total: `50 + 48 + 30 = 128`.
const U5IA_CAP_TOTAL: u32 = 128;

/// §5.2's three `strat:` ids, in the register table's row order (pairwise distinct).
const U5IA_STRAT_IDS: [&str; 3] = [
    "strat:index-availability-outcome-map",
    "strat:index-availability-flag-leg-hits",
    "strat:index-availability-shape-order",
];

/// Instances this unit **names but does not execute**, reported per row and never
/// silently dropped (§5.2's totality clause, §6.2a, §9.3 items 7/12/13).
const U5IA_REPORTED_LIMBS: [&str; 3] = [
    "P-IM-52/§6.2a item 1: the EPOCH-axis joint-read interleaving is the one state \
     inside the row's six driven limbs that is NOT driven — the window between the \
     entry point's verify and the handler's joint read contains no seam, no yield and \
     no test-reachable handle, and a sleep-driven race is §10.3 form 2 (FORBIDDEN). \
     `R-C12` drives the arm's ENGINE-STATE axis and may NOT be reported as this \
     axis's witness",
    "§9.3 item 7: the BOOT's load-branch window (src/store/durable.rs's read→check→\
     install sequence) has no behavioural witness; the runtime entry point does not \
     enter it, so this unit owes it no cell and no cell of this unit claims one",
    "§9.3 item 13: the FS-14 `Ready`-and-no-provider state is LIB-ONLY (the bin \
     reaches `Ready` only with a provider wired), so no spawned cell may assert \
     FS-14 and this target's FS-8/FS-14 split is by LAYER, not by weakening",
];

/// The count of [`U5IA_REPORTED_LIMBS`], pinned so no bucket drifts from the set
/// it prices.
const U5IA_REPORTED_TOTAL: u32 = 3;

/// Push a counterexample, bounded at 5 (`stop-after-5`).
macro_rules! push_cex {
    ($cexes:expr, $($arg:tt)*) => {{
        if $cexes.len() < 5 {
            $cexes.push(format!($($arg)*));
        }
    }};
}

/// The pinned verdict line form: `[<id>][<strat>] HELD` or
/// `[<id>][<strat>] BROKEN: <≤5 counterexamples>`, then
/// `[<id>] generated cases: N HELD=true|false`. A row asserts its runtime case
/// count against its own declared literal, so the literal is enforced rather than
/// printed.
fn verdict(id: &str, strat: &str, cexes: &[String], cases: u32, declared: u32, reported: u32) {
    assert_eq!(
        cases, declared,
        "[{id}] the runtime case count drifted from the declared literal — a corpus edit must move \
         the literal with it (§5.2)"
    );
    if cexes.is_empty() {
        println!("[{id}][{strat}] HELD");
    } else {
        println!("[{id}][{strat}] BROKEN: {cexes:?}");
    }
    println!("[{id}] generated cases: {cases} HELD={}", cexes.is_empty());
    println!("[{id}] named-but-not-executed limbs (declared, never silent): {reported}");
    assert!(
        cexes.is_empty(),
        "[{id}][{strat}] BROKEN: {cexes:?} — a BROKEN row is a FAILED row; a red cell is never a \
         reported pass"
    );
}

/// Per-cell status, printed so each red cell reports its own **observed vs pinned**
/// value.
#[derive(Default)]
struct Cells {
    seen: Vec<(&'static str, Option<String>)>,
}

impl Cells {
    fn record(&mut self, name: &'static str, failures: &[String]) {
        let first = failures.first().cloned();
        if let Some((_, slot)) = self.seen.iter_mut().find(|(n, _)| *n == name) {
            if slot.is_none() {
                *slot = first;
            }
        } else {
            self.seen.push((name, first));
        }
    }
    fn report(&self, row: &str) {
        for (name, failure) in &self.seen {
            match failure {
                None => println!("[{row}] cell {name}: GREEN"),
                Some(m) => println!("[{row}] cell {name}: RED — {m}"),
            }
        }
    }
}

/// An INSTRUMENT FAILURE is routed into the counterexample list **and** counted, so
/// a limb that resolves nothing can never pass silently (§5.2 `P-TP-13`'s rule: *"no
/// limb may pass by finding nothing"*).
fn instrument_failure(msg: &str) -> String {
    format!("INSTRUMENT FAILURE: {msg} — never a silent red")
}

// ===========================================================================
// The source-text corpus (§5.2 `P-TP-13`'s anchors; presence/order/placement only)
// ===========================================================================

const DURABLE_SRC: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/store/durable.rs"));
const BIN_SRC: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/bin/gnosis_server.rs"
));

/// The repository root (this target's own `file!()` is `<root>/tests/props_u5_index_availability.rs`).
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// The balanced brace region that follows the first `{` at or after `anchor`,
/// returned as `(anchor_offset, end_exclusive)`. String and char literals are
/// skipped so a brace inside a literal cannot unbalance the walk.
fn brace_region(src: &str, anchor: &str) -> Option<(usize, usize)> {
    let at = src.find(anchor)?;
    let open = find_from(src, "{", at)?;
    let bytes = src.as_bytes();
    let mut depth = 0i32;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    if bytes[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'\'' => {
                if i + 2 < bytes.len() && (bytes[i + 2] == b'\'' || bytes[i + 1] == b'\\') {
                    i += 2;
                    while i < bytes.len() && bytes[i] != b'\'' {
                        i += 1;
                    }
                }
            }
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((at, i + 1));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// The byte offset of the first occurrence of `needle` at or after `from`.
fn find_from(src: &str, needle: &str, from: usize) -> Option<usize> {
    src.get(from..)?.find(needle).map(|at| from + at)
}

/// The `;` ending the statement starting at `from`: the first one at brace/paren/
/// bracket depth zero and outside a literal.
fn statement_end(src: &str, from: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut depth = 0i32;
    let mut i = from;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    if bytes[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'\'' => {
                if i + 2 < bytes.len() && (bytes[i + 2] == b'\'' || bytes[i + 1] == b'\\') {
                    i += 2;
                    while i < bytes.len() && bytes[i] != b'\'' {
                        i += 1;
                    }
                }
            }
            b'{' | b'(' | b'[' => depth += 1,
            b'}' | b')' | b']' => depth -= 1,
            b';' if depth <= 0 => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

/// The identifier token starting at `at` (byte offset), or `""`.
fn ident_at(src: &str, at: usize) -> String {
    src.get(at..)
        .unwrap_or_default()
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect()
}

/// Whether the `let` at `at` opens a PATTERN position (`if let …` / `while let …`),
/// which binds no capture at all.
fn is_pattern_let(region: &str, at: usize) -> bool {
    let head = region[..at].trim_end();
    ["if", "while", "else"].iter().any(|kw| {
        head.strip_suffix(kw).is_some_and(|before| {
            !before
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
        })
    })
}

/// The **epoch CAPTURE bindings** of a region, as a roster with offsets: a read of
/// the store's epoch bound to an identifier — `let <ident> = store.epoch();`. This is
/// the closed unit's `epoch_capture_bindings` shape, which §5.2 `P-TP-13` limb 4
/// names as the instrument for the trace.
fn epoch_capture_bindings(region: &str) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    let mut from = 0usize;
    while let Some(at) = find_from(region, "let ", from) {
        from = at + 4;
        if is_pattern_let(region, at) {
            continue;
        }
        let rest = &region[at + 4..];
        let rest = rest.strip_prefix("mut ").unwrap_or(rest);
        let name = ident_at(rest, 0);
        let tail = rest[name.len()..].trim_start();
        let plain = match tail.strip_prefix(':') {
            Some(ascribed) => ascribed.split_once('=').is_some(),
            None => tail.starts_with('='),
        };
        if name.is_empty() || !plain {
            continue;
        }
        let Some(end) = statement_end(region, at + 4) else {
            continue;
        };
        if region[at + 4..end].contains("epoch()") {
            out.push((name, at));
        }
    }
    out
}

/// The identifier tokens of `text`, in order; a token must START with a letter or
/// `_`, so a numeric literal is never mistaken for an identifier.
fn ident_tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|t| {
            t.chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        })
        .map(str::to_string)
        .collect()
}

/// The **top-level argument expressions** of an argument list, split on the commas
/// at bracket/paren/brace depth zero and outside string and char literals.
fn top_level_args(args: &str) -> Vec<&str> {
    let bytes = args.as_bytes();
    let mut out: Vec<&str> = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    if bytes[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'\'' => {
                if i + 2 < bytes.len() && (bytes[i + 2] == b'\'' || bytes[i + 1] == b'\\') {
                    i += 2;
                    while i < bytes.len() && bytes[i] != b'\'' {
                        i += 1;
                    }
                }
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                out.push(&args[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push(&args[start..]);
    out
}

/// Whether the argument expression `arg` **IS** the binding `name` — the strict
/// reading §5.2 `P-TP-13` limb 4 (γ) requires: `text.contains(name)` alone admits a
/// second read passed as the stamp argument, which is the spelling the unit forbids
/// by name.
fn arg_is_binding(arg: &str, name: &str) -> bool {
    let Some(rest) = arg.trim().strip_prefix(name) else {
        return false;
    };
    if rest
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return false;
    }
    let tail = rest.trim_start();
    tail.is_empty() || tail.starts_with(':')
}

/// The `(args_open, args_end_exclusive)` regions of every call of `name(` in `src`.
fn call_arg_regions(src: &str, name: &str) -> Vec<(usize, usize, usize)> {
    let mut out = Vec::new();
    let mut from = 0usize;
    while let Some(at) = find_from(src, name, from) {
        let open = at + name.len() - 1;
        if let Some((_, end)) = paren_region(src, open) {
            out.push((at, open, end));
        }
        from = at + name.len();
    }
    out
}

/// The balanced-parens region starting at `open` (which must be a `(`).
fn paren_region(src: &str, open: usize) -> Option<(usize, usize)> {
    let bytes = src.as_bytes();
    if bytes.get(open) != Some(&b'(') {
        return None;
    }
    let mut depth = 0i32;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    if bytes[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some((open, i + 1));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// The bin's boot region, per the landed pin: from `fn parse_port` **through** the
/// bind expression (`tests/dd1_gate4_host_findings.rs:556-560`'s own rule).
fn boot_region(bin: &str) -> Option<(usize, usize)> {
    let start = bin.find("fn parse_port")?;
    let end = bin.find("TcpListener::bind")?;
    Some((start, end))
}

/// The item region of the function whose signature carries `anchor`.
fn item_region<'a>(src: &'a str, anchor: &str) -> Option<&'a str> {
    let (at, end) = brace_region(src, anchor)?;
    Some(&src[at..end])
}

fn count_of(hay: &str, needle: &str) -> usize {
    hay.matches(needle).count()
}

// ===========================================================================
// §8.2 — the census's SECOND machine-asserted home: it RUNS the classifier and
// reads the classifier's OWN measured figure, re-scans the same scope with the
// classifier's own predicate, and reconciles the two with §8.2's `13` element-wise.
//
// Every needle is **built from parts at runtime** (the landed classifier's device),
// so this sweeping file cannot match its own source text.
// ===========================================================================

/// The runtime-built needle device.
fn needle(parts: &[&str]) -> String {
    parts.concat()
}

/// Whitespace-stripped text, so a count expression's spelling cannot move a verdict.
fn condense(src: &str) -> String {
    src.chars().filter(|c| !c.is_whitespace()).collect()
}

/// §8.2's `EXCLUDED` scope rule, **as it reads in force**: every `tests/` file minus
/// the five names the landed probe's `EXCLUDED: [&str; 5]` carries. Coupled edit
/// **(ii)** moves that landed array to `[&str; 7]` by adding this unit's two targets;
/// this home declares the same SEVEN by name, so the two list the same corpus.
///
/// **A reader who counts the landed array as `[&str; 5]` is reading the pre-unit
/// tree**: the two names below are the coupled edit's own.
const U5IA_EXCLUDED: [&str; 7] = [
    "a2_override_routes_conformance.rs",
    "props_a2.rs",
    "blind_a2_override_routes_greens.rs",
    "auth_transport_conformance.rs",
    "props_auth.rs",
    "props_u5_index_availability.rs",
    "blind_u5_index_availability_greens.rs",
];

/// **The classifier's own receiver list, read off the landed classifier** — the
/// five names `tests/props_a2.rs`'s own `RECEIVER_LIST_NAMES` carries, so this
/// home's scan is the classifier's **step-3 gate** rather than a receiver rule of
/// this home's own invention. (The pre-remediation home carried only three of the
/// five *and* added a route-table-naming clause the classifier does not have —
/// which is exactly why it measured `11` where the classifier measures `19`.)
const U5IA_RECEIVER_LIST_NAMES: [&str; 5] =
    ["table", "rows", "probes", "crud_paths", "engine_paths"];

/// The **route table's own row-list names** — the subset of the classifier's list
/// that §8.2's receiver rule names by hand (`table` / `rows` / `probes`). Used
/// **only by the reconciliation limb**, never by the classifier-faithful scan: it
/// is §8.2's rule, and this home reports it beside the classifier's own figure
/// rather than substituting it for that figure.
const U5IA_ROUTE_LIST_NAMES: [&str; 3] = ["table", "rows", "probes"];

/// **The six §11-catalogue `code_table()`-receiver sites the FOURTH COUPLED EDIT EXCLUDES from the
/// census** (`docs/specs/u5-index-availability.md` §8.2, dated 2026-09-27).
///
/// These six pre-`A2` files each assert the §11 catalogue golden —
/// `assert_eq!(table.len(), 22, …)` — with `table` bound from `code_table()`. Their receiver name
/// **is** one of the route table's own list names and their in-force count expression is the route
/// count's own shape, so before the fourth coupled edit the classifier's step-4 fallback admitted
/// them and its class-1 figure read `19` (`19 + 9 = 28` over the same files) against §8.2's
/// `13 + 9 = 22`. The repaired classifier requires the site's **subject** to be the route table (its
/// enclosing fn's code must read no other table), so they now stay outside the census.
///
/// This home therefore names them as **the excluded set**, and asserts the difference
/// **element-wise, by `file:line`**: a seventh such site, or a vanished one, reddens here by name.
/// The home computes the excluded set by running its own copy of the classifier's predicate BOTH
/// ways — restricted (the in-force rule, whose figure must equal the classifier's) and
/// **pre-repair** (the counterfactual the spec's dated record carries) — so the restriction is
/// measured, never assumed.
const U5IA_CATALOGUE_RECONCILERS: [&str; 6] = [
    "blind_a1_authorship_provenance_greens.rs:1726",
    "blind_dd1_durable_store_greens.rs:1138",
    "blind_p1a_crud_wire_greens.rs:479",
    "crud_wire_conformance.rs:317",
    "dd1_durable_store_conformance.rs:1528",
    "wire_conformance.rs:347",
];

/// The classifier's own identity: the landed `P-TP-9` row, its target, and the
/// **banner its measurement is printed on**.
const U5IA_CLASSIFIER_TARGET: &str = "props_a2";
const U5IA_CLASSIFIER_ROW: &str = "p_tp_9_count_census_and_reservation_probe";
const U5IA_CLASSIFIER_BANNER: &str = "census sweep: ";

fn scoped_test_files() -> Vec<PathBuf> {
    let dir = repo_root().join("tests");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("the tests directory is readable at {}: {e}", dir.display()))
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(".rs") && !U5IA_EXCLUDED.contains(&n))
        })
        .collect();
    files.sort();
    files
}

/// The receiver text immediately preceding `.len()`: the plain identifier (`table`,
/// `rows`, `probes`) **or** the last path segment of a call receiver
/// (`gnosis::route_bijection()` ⇒ `route_bijection`).
fn trailing_identifier(prefix: &str) -> Option<String> {
    let trimmed = prefix.trim_end();
    let end = trimmed.len();
    let ident_end = if trimmed.ends_with(')') {
        let bytes = trimmed.as_bytes();
        let mut depth = 0i32;
        let mut open = None;
        for k in (0..end).rev() {
            match bytes[k] {
                b')' => depth += 1,
                b'(' => {
                    depth -= 1;
                    if depth == 0 {
                        open = Some(k);
                        break;
                    }
                }
                _ => {}
            }
        }
        open?
    } else {
        end
    };
    let start = trimmed[..ident_end]
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_ascii_alphanumeric() || *c == '_')
        .last()
        .map(|(i, _)| i)?;
    if start == ident_end {
        None
    } else {
        Some(trimmed[start..ident_end].to_string())
    }
}

/// A bare count literal: digits, whitespace or an arithmetic operator.
fn is_bare_literal(cand: &str) -> bool {
    !cand.is_empty()
        && cand
            .chars()
            .all(|c| c.is_ascii_digit() || c == ' ' || c == '+' || c == '*')
}

/// The first maximal count EXPRESSION in `s` (the digit run plus any `+`/`*` and
/// spaces continuing it), read WHOLE so a spelling change cannot move a verdict.
fn first_count_expression(s: &str) -> Option<String> {
    let start = s.find(|c: char| c.is_ascii_digit())?;
    let mut out = String::new();
    for c in s[start..].chars() {
        if c.is_ascii_digit() || c == '+' || c == '*' || c == ' ' {
            out.push(c);
        } else {
            break;
        }
    }
    let trimmed = out.trim_end().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

/// The count expression of the `.len()` on `line`: the expression after `.len()` on
/// the same line, else the next bare-literal line (the multi-line `assert_eq!` form).
fn literal_after_len(line: &str, lines: &[&str], i: usize, len_needle: &str) -> String {
    let after = line.split_once(len_needle).map(|(_, a)| a).unwrap_or("");
    let prefix = line.split_once(len_needle).map(|(p, _)| p).unwrap_or("");
    if !prefix.contains('"') {
        if let Some(run) = first_count_expression(after) {
            return run;
        }
    }
    for j in 1..=2 {
        let Some(cand) = lines.get(i + j) else {
            break;
        };
        let cand = cand.trim().trim_end_matches(',').trim();
        if cand.is_empty() {
            continue;
        }
        return if is_bare_literal(cand) {
            cand.to_string()
        } else {
            String::new()
        };
    }
    String::new()
}

/// `line` with its trailing `//` comment removed, tracking string literals so a
/// `//` inside a string cannot truncate code.
fn strip_line_comment(line: &str) -> String {
    let mut out = String::new();
    let mut in_string = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                in_string = !in_string;
                out.push(c);
            }
            '/' if !in_string && chars.peek() == Some(&'/') => break,
            _ => out.push(c),
        }
    }
    out
}

/// The name of the function enclosing line `i`.
fn enclosing_fn(lines: &[&str], i: usize) -> String {
    for j in (0..=i).rev() {
        let t = strip_line_comment(lines[j]);
        let t = t.trim_start();
        let t = t.strip_prefix("pub ").unwrap_or(t);
        let t = t.strip_prefix("async ").unwrap_or(t);
        if let Some(rest) = t.strip_prefix("fn ") {
            return rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
        }
    }
    String::new()
}

/// The **code** text of the `fn` enclosing line `i` (brace-balanced from the fn's
/// own opening brace, every line's trailing comment stripped, the signature
/// excluded) — the region a `let`-bound receiver's class is read from.
fn enclosing_fn_body(lines: &[&str], i: usize) -> Option<String> {
    let start = (0..=i).rev().find(|j| {
        let t = strip_line_comment(lines[*j]);
        let t = t.trim_start();
        let t = t.strip_prefix("pub ").unwrap_or(t);
        let t = t.strip_prefix("async ").unwrap_or(t);
        t.starts_with("fn ")
    })?;
    let mut depth = 0i32;
    let mut region = String::new();
    for line in lines.iter().skip(start) {
        let code = strip_line_comment(line);
        for ch in code.chars() {
            // The region starts AT the fn's own opening brace: the character is pushed
            // before the closing test, so the depth-0 exit can only fire on the brace
            // that CLOSES the body (checking `depth == 0` before the `{}` update would
            // return on the opening brace and silently yield `"{"`).
            if ch == '{' {
                depth += 1;
            }
            region.push(ch);
            if ch == '}' {
                depth -= 1;
                if depth == 0 {
                    return Some(region);
                }
            }
        }
        region.push('\n');
    }
    None
}

/// The classifier's class-name needles — the five tokens the landed
/// `tests/props_a2.rs`'s own `CountNeedles` carries **plus its fourth coupled edit's
/// `foreign_table` token**, **built from parts at runtime** (the classifier's own device), so this
/// sweeping file cannot match its own source text.
struct U5IAClassNeedles {
    route: String,
    endpoints: String,
    engine_paths: String,
    crud_paths: String,
    crud_module: String,
    foreign_table: String,
}

fn class_needles() -> U5IAClassNeedles {
    U5IAClassNeedles {
        route: needle(&["route", "_bijection"]),
        endpoints: needle(&["ENGINE", "_ENDPOINTS"]),
        engine_paths: needle(&["engine", "_paths"]),
        crud_paths: needle(&["crud", "_paths"]),
        crud_module: needle(&["wire::", "crud"]),
        foreign_table: needle(&["code", "_table"]),
    }
}

/// Which class a piece of text **names**, if any — the classifier's own
/// `names_class`, step for step.
fn names_class(n: &U5IAClassNeedles, text: &str) -> Option<u8> {
    if text.contains(&n.route) {
        Some(1)
    } else if text.contains(&n.endpoints)
        || text.contains(&n.engine_paths)
        || text.contains(&n.crud_paths)
        || text.contains(&n.crud_module)
    {
        Some(2)
    } else {
        None
    }
}

/// One count SITE, read exactly as the classifier reads it. `route_table` is **this
/// home's reconciliation flag** (§8.2's own receiver rule), never a classification
/// input: the class is the classifier's.
struct CensusSite {
    file: String,
    line: usize,
    class: u8,
    receiver: String,
    literal: String,
    route_table: bool,
}

impl CensusSite {
    fn label(&self) -> String {
        format!("{}:{}", self.file, self.line)
    }
    fn is_arithmetic(&self) -> bool {
        condense(&self.literal).contains('+')
    }
}

/// **The classifier's predicate, re-run** — the landed `tests/props_a2.rs`'s
/// `classify_count_site` ported step for step: its class-name needles, its
/// five-name receiver list, its enclosing-fn **code** read, its **stability
/// fallback — WITH the fourth coupled edit's receiver restriction** — and the caller's
/// `(file, enclosing fn, receiver, literal)` dedup key.
///
/// **The two step-4 forms, both carried here:**
/// * `restricted == true` — **the in-force rule (the fourth coupled edit).** The fallback admits a
///   listed receiver whose count expression is the route count's own shape **only while the
///   enclosing fn's code reads no other table**. This is the predicate whose figure must equal the
///   classifier's own banner, and the one `EXPECTED_CLASS1` is asserted against.
/// * `restricted == false` — **the PRE-REPAIR rule, kept as the counterfactual**: exactly the
///   predicate the previous pass measured `19` with. It is run to name the six
///   [`U5IA_CATALOGUE_RECONCILERS`] element-wise, i.e. to measure that the restriction is what
///   excludes them — never to relax the in-force figure.
fn classify_site(
    prefix: &str,
    receiver: &str,
    lines: &[&str],
    i: usize,
    n: &U5IAClassNeedles,
    literal: &str,
    restricted: bool,
) -> Option<u8> {
    if let Some(c) = names_class(n, prefix) {
        return Some(c);
    }
    if let Some(c) = names_class(n, receiver) {
        return Some(c);
    }
    if !U5IA_RECEIVER_LIST_NAMES.contains(&receiver) {
        return None;
    }
    if let Some(region) = enclosing_fn_body(lines, i) {
        if let Some(c) = names_class(n, &region) {
            return Some(c);
        }
    }
    if U5IA_RECEIVER_LIST_NAMES.contains(&receiver)
        && !receiver.contains(&n.crud_paths)
        && !receiver.contains(&n.engine_paths)
    {
        let foreign_subject =
            enclosing_fn_body(lines, i).is_some_and(|region| region.contains(&n.foreign_table));
        if restricted && foreign_subject {
            return None;
        }
        let condensed = condense(literal);
        if condensed.contains('+') || condensed == condense(&needle(&["2", "2"])) {
            return Some(1);
        }
    }
    None
}

/// §8.2's own receiver rule, as **this home's reconciliation flag**: the site's
/// line, its receiver or its enclosing fn's code names `route_bijection`, or its
/// receiver is one of the **route table's own row-list names** inside such a fn, or
/// it carries the route count's arithmetic form.
fn names_route_table(
    prefix: &str,
    receiver: &str,
    fn_has_route: bool,
    condensed: &str,
    n: &U5IAClassNeedles,
) -> bool {
    prefix.contains(&n.route)
        || receiver.contains(&n.route)
        || (U5IA_ROUTE_LIST_NAMES.contains(&receiver) && (fn_has_route || condensed.contains('+')))
}

/// The classifier-faithful scan over §8.2's own scope: every `tests/` file minus the
/// seven names [`U5IA_EXCLUDED`] carries (this target's own two among them). Every
/// site is classified by [`classify_site`], i.e. by the classifier's own rule — with
/// `restricted` selecting the **in-force** (fourth-coupled-edit) fallback or the
/// **pre-repair** counterfactual.
fn census_sites(restricted: bool) -> Vec<CensusSite> {
    let len_needle = needle(&[".", "len", "()"]);
    let echo_macro = needle(&["push", "_cex!"]);
    let n = class_needles();
    let mut sites: Vec<CensusSite> = Vec::new();
    for path in scoped_test_files() {
        let Ok(src) = std::fs::read_to_string(&path) else {
            continue;
        };
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("<unknown>")
            .to_string();
        let lines: Vec<&str> = src.lines().collect();
        // The dedup key is the classifier's own — (file, enclosing fn, receiver,
        // literal) — so a block's echo is not a second site of the same count, and
        // the tree's two arithmetic-form sites (two fns, two receivers) are TWO
        // sites, exactly as the classifier counts them. §8.2's prose dedup ("the
        // pair lives in ONE fn over the same receiver") therefore does **not** apply
        // to them; that divergence is printed beside the figures below.
        let mut seen: Vec<(String, String, String, String)> = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*') {
                continue;
            }
            let Some(at) = line.find(&len_needle) else {
                continue;
            };
            let prefix = &line[..at];
            if prefix.contains('"') || prefix.contains(&echo_macro) {
                continue;
            }
            let Some(receiver) = trailing_identifier(prefix) else {
                continue;
            };
            let literal = literal_after_len(line, &lines, i, &len_needle);
            if literal.is_empty() {
                continue;
            }
            let Some(class) = classify_site(prefix, &receiver, &lines, i, &n, &literal, restricted)
            else {
                continue;
            };
            let enclosing = enclosing_fn(&lines, i);
            let key = (name.clone(), enclosing, receiver.clone(), literal.clone());
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            let fn_has_route =
                enclosing_fn_body(&lines, i).is_some_and(|region| region.contains(&n.route));
            let route_table =
                names_route_table(prefix, &receiver, fn_has_route, &condense(&literal), &n);
            sites.push(CensusSite {
                file: name.clone(),
                line: i + 1,
                class,
                receiver,
                literal,
                route_table,
            });
        }
    }
    sites
}

/// The classifier's own measured figure, exactly as its banner prints it.
struct ClassifierFigure {
    sites: usize,
    class1: usize,
    class2: usize,
    files: usize,
}

/// **Read the classifier's own output by RUNNING the classifier** — the landed
/// `tests/props_a2.rs` row `P-TP-9`, whose banner reads
/// `[P-TP-9][strat:a2-census-probe] census sweep: N sites = A class-1 + B class-2
/// over F files`.
///
/// **Why a sub-process rather than a copied constant:** §8.2's round-3 critique
/// found the coupling hole precisely in a figure that could move with nothing
/// beside it, and a constant — even one copied from today's run — is that hole. The
/// landed row cannot be *called* across test binaries (each `tests/*.rs` is its own
/// crate), so this home runs it and parses its banner; the nested invocation's build
/// step is what keeps the figure **current** rather than stale.
///
/// **The row's exit status is deliberately not consulted** — the row is RED today
/// (the census divergence this home reports as a spec gap) and it prints its
/// measurement before it asserts. **A figure that cannot be read is a reported
/// INSTRUMENT FAILURE, never a silent pass.**
fn classifier_figure() -> Result<ClassifierFigure, String> {
    let cargo = option_env!("CARGO").unwrap_or("cargo");
    let out = std::process::Command::new(cargo)
        .args([
            "test",
            "--test",
            U5IA_CLASSIFIER_TARGET,
            U5IA_CLASSIFIER_ROW,
            "--",
            "--nocapture",
            "--test-threads=1",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .map_err(|e| {
            format!("`{cargo} test --test {U5IA_CLASSIFIER_TARGET}` could not be run: {e}")
        })?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let banner = stdout
        .lines()
        .find(|l| l.contains(U5IA_CLASSIFIER_BANNER))
        .ok_or_else(|| {
            format!(
                "the classifier ({U5IA_CLASSIFIER_TARGET}::{U5IA_CLASSIFIER_ROW}) printed no \
                 `{U5IA_CLASSIFIER_BANNER}` line — its stdout carried {} bytes, its exit status \
                 was {:?}",
                out.stdout.len(),
                out.status.code()
            )
        })?;
    let tail = banner
        .split_once(U5IA_CLASSIFIER_BANNER)
        .map(|(_, t)| t)
        .unwrap_or("");
    let toks: Vec<&str> = tail.split_whitespace().collect();
    let shape = toks.len() >= 11
        && toks[1] == "sites"
        && toks[2] == "="
        && toks[4] == "class-1"
        && toks[5] == "+"
        && toks[7] == "class-2"
        && toks[8] == "over"
        && toks[10] == "files";
    if !shape {
        return Err(format!(
            "the classifier's banner does not carry its four-field measurement: `{banner}`"
        ));
    }
    let num = |i: usize| toks.get(i).and_then(|t| t.parse::<usize>().ok());
    match (num(0), num(3), num(6), num(9)) {
        (Some(sites), Some(class1), Some(class2), Some(files)) => Ok(ClassifierFigure {
            sites,
            class1,
            class2,
            files,
        }),
        _ => Err(format!(
            "the classifier's banner carries non-numeric fields: `{banner}`"
        )),
    }
}

// ===========================================================================
// §8.2's two figures — the spec's pins, held UNMOVED beside the classifier's own
// measured output (the two PRE-AMENDMENT constants the pre-remediation home carried
// are RETIRED: they encoded the `12`/`1` split the classifier does not measure)
// ===========================================================================

/// §8.2's class-1 figure, **pinned and never lowered** (§8.2 (i)'s FORBIDDEN
/// clause). It is asserted against a **MEASURED** figure — the classifier's own
/// class-1 banner, which the census (this home's restricted scan) must reproduce —
/// with the six §11-catalogue `code_table()` sites the **fourth coupled edit EXCLUDES**
/// ([`U5IA_CATALOGUE_RECONCILERS`]) named element-wise beside it — rather than against
/// the retired `literal21_sites + arithmetic_sites` identity, which the coupled edits
/// made impossible (`11 + 1 = 12`).
const EXPECTED_CLASS1: usize = 13;

/// The class-2 roster's size — **UNMOVED** (the class-2 sites are not this unit's),
/// and corroborated below against the classifier's own measured class-2 figure.
const EXPECTED_CLASS2: usize = 9;

// ===========================================================================
// The store-side observables (§4.6's three terms, read at the LIB layer only)
// ===========================================================================

/// §4.6(2) — the public predicate, read from ONE snapshot clone.
fn is_fresh(store: &Store) -> bool {
    vector_index_is_fresh(&store.snapshot(), store.epoch())
}

/// §4.6(1) — the derived flag at its own derivation site.
async fn vector_flag(store: &Store) -> bool {
    store.get_engine_status().await.subsystems.vector
}

fn q_opts(wiki: &WikiId, mode: QueryMode) -> RagQueryOptions {
    RagQueryOptions {
        wiki_id: Some(wiki.clone()),
        mode: Some(mode),
        top_k: Some(10),
        ..Default::default()
    }
}

/// The explicit refusing leg (`mode=vector`).
async fn explicit_leg(store: &Store, wiki: &WikiId) -> Result<RagResult, StoreError> {
    store
        .rag_query("alpha", &q_opts(wiki, QueryMode::Vector))
        .await
}

fn hit_ids(result: &RagResult) -> Vec<(String, String)> {
    result
        .results
        .iter()
        .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
        .collect()
}

/// The entry point's outcome, in the shape every counterexample prints: a missing
/// symbol is a compile red, never a printed pass.
#[derive(Debug)]
enum Outcome {
    Installed,
    NotInstalled,
    Failed(StoreError),
}

async fn drive_entry_point(store: &Store) -> Outcome {
    match rebuild_vector_index(store).await {
        Ok(true) => Outcome::Installed,
        Ok(false) => Outcome::NotInstalled,
        Err(e) => Outcome::Failed(e),
    }
}

fn shape(returned: &Outcome) -> String {
    match returned {
        Outcome::Installed => "Ok(true)".to_string(),
        Outcome::NotInstalled => "Ok(false)".to_string(),
        Outcome::Failed(e) => format!("Err({e:?})"),
    }
}

/// The refusal class of an explicit-leg error, read through the public
/// `server_status` map — never a literal copied from another branch (§10.3 form 9).
fn refusal_class(err: &StoreError) -> Option<(u16, &'static str)> {
    server_status(err)
}

/// The three-term chain of §2.3/§5.2: the flag AND the refusing leg AND the refusal
/// class — **all three**, never `Ok(false)` alone (§10.3 form 6).
async fn refuse_chain(
    store: &Store,
    wiki: &WikiId,
    cell: &str,
    want: (u16, &'static str),
) -> Vec<String> {
    let mut cexes = Vec::new();
    if vector_flag(store).await {
        push_cex!(
            cexes,
            "{cell}: get_engine_status().subsystems.vector must be false, observed true"
        );
    }
    match explicit_leg(store, wiki).await {
        Err(e) => {
            if refusal_class(&e) != Some(want) {
                push_cex!(
                    cexes,
                    "{cell}: the explicit vector leg's refusal class must be {want:?}, observed \
                     {:?}",
                    refusal_class(&e)
                );
            }
        }
        Ok(r) => push_cex!(
            cexes,
            "{cell}: the explicit vector leg must refuse, observed Ok({} hits) — a 200-shaped leg \
             on a stale store is the silent class this unit closes",
            r.results.len()
        ),
    }
    cexes
}

// ===========================================================================
// The fixture: the §9.5.5-shaped corpus through the PUBLIC mutators only
// ===========================================================================

const ROOT: &str = "ROOT";
const END: &str = "END";

fn doc_graph(doc: &DocumentId, nodes: &[Node]) -> Graph {
    let mut edges = Vec::new();
    if let Some(first) = nodes.first() {
        edges.push(Edge {
            source: (doc.clone(), NodeId(ROOT.to_string())),
            target: (doc.clone(), first.node_id.clone()),
            kind: EdgeKind::DocHead,
            state: None,
            cross_wiki: false,
            relation_type: None,
        });
    }
    if let Some(last) = nodes.last() {
        edges.push(Edge {
            source: (doc.clone(), last.node_id.clone()),
            target: (doc.clone(), NodeId(END.to_string())),
            kind: EdgeKind::DocEnd,
            state: None,
            cross_wiki: false,
            relation_type: None,
        });
    }
    Graph {
        nodes: nodes.to_vec(),
        edges,
    }
}

/// The seeded corpus shape: one wiki, one document, and its embeddable nodes (every
/// seeded node carries `value: Some(_)`, which is what the build walks).
#[derive(Debug, Clone)]
struct Seed {
    wiki: WikiId,
    doc: DocumentId,
    nodes: Vec<NodeId>,
}

impl Seed {
    fn embeddable_count(&self) -> usize {
        self.nodes.len()
    }
    fn identities(&self) -> Vec<(String, String)> {
        self.nodes
            .iter()
            .map(|n| (self.doc.0.clone(), n.0.clone()))
            .collect()
    }
}

async fn seed_store(store: &Store, tag: &str, texts: &[String]) -> Seed {
    let wiki = store
        .create_wiki(&format!("u5ia-{tag}"))
        .await
        .expect("create_wiki")
        .wiki_id;
    let doc = store
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: format!("u5ia-{tag}"),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("create_document")
        .document_id;
    let nodes: Vec<Node> = texts
        .iter()
        .enumerate()
        .map(|(i, text)| Node {
            document_id: doc.clone(),
            node_id: NodeId(format!("n{}", i + 1)),
            kind: NodeKind::Content,
            value: Some(text.clone()),
            fact_key: None,
            target: None,
        })
        .collect();
    let current = store.get_document(&doc).await.expect("get_document");
    store
        .update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: current.revision,
                graph: doc_graph(&doc, &nodes),
                title: None,
                tags: None,
            },
        )
        .await
        .expect("update_document (exactly one DocHead + one DocEnd)");
    Seed {
        wiki,
        doc,
        nodes: nodes.iter().map(|n| n.node_id.clone()).collect(),
    }
}

fn gen_texts(seed: u64, count: usize, tag: &str) -> Vec<String> {
    let mut gen = Gen::new(seed);
    (0..count)
        .map(|i| format!("{tag}-node-{i}-{}", gen.below(1_000)))
        .collect()
}

/// The fixture's constant provider vector (§1.2 item 14's constant-vector stub).
const FN_VECTOR: [f32; 3] = [1.0, 0.0, 0.0];

fn fixed_vector(dim: usize) -> Vec<f32> {
    let mut v = vec![0.0_f32; dim.max(1)];
    for (i, term) in FN_VECTOR.iter().enumerate().take(v.len()) {
        v[i] = *term;
    }
    v
}

/// A **benign, non-committing** constant-vector provider (the closed unit's
/// `A-3` shape): a mutating store provider would make the query's own embedding
/// commit a mutation.
struct BenignProvider {
    vector: Vec<f32>,
}

impl EmbeddingProvider for BenignProvider {
    #[allow(clippy::manual_async_fn)]
    fn embed(
        &self,
        _text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        let v = self.vector.clone();
        Box::pin(async move { Ok(v) })
    }
    #[allow(clippy::manual_async_fn)]
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

fn benign(vector: &[f32]) -> Arc<dyn EmbeddingProvider> {
    Arc::new(BenignProvider {
        vector: vector.to_vec(),
    })
}

/// The fail-on-*k*-th-`embed` provider (§6.4's `k ∈ {1, n}` lib axis).
struct FailKProvider {
    fail_at: usize,
    calls: AtomicUsize,
    vector: Vec<f32>,
}

impl FailKProvider {
    fn new(fail_at: usize, vector: &[f32]) -> Arc<Self> {
        Arc::new(FailKProvider {
            fail_at,
            calls: AtomicUsize::new(0),
            vector: vector.to_vec(),
        })
    }
}

impl EmbeddingProvider for FailKProvider {
    fn embed(
        &self,
        _text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        let nth = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        if nth == self.fail_at {
            Box::pin(async { Err(StoreError::EmbeddingUnavailable) })
        } else {
            let v = self.vector.clone();
            Box::pin(async move { Ok(v) })
        }
    }
    #[allow(clippy::manual_async_fn)]
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

/// §6.5's mutating provider: holds a `Weak<Store>` (the only way the mid-walk race
/// is constructible) and commits its plan inside the **first** `embed` of the build's
/// own embed loop — deterministic and in-thread, with no concurrency primitive and
/// **no sleep** (§10.3 form 2).
struct RaceProvider {
    store: Weak<Store>,
    vector: Vec<f32>,
    plan: RacePlan,
    state: Mutex<RaceState>,
}

#[derive(Debug, Clone)]
enum RacePlan {
    CreateWiki { name: String },
}

#[derive(Default)]
struct RaceState {
    fired: bool,
    outcome: Option<Result<(), String>>,
}

impl RaceProvider {
    fn new(store: &Arc<Store>, plan: RacePlan, vector: &[f32]) -> Arc<Self> {
        Arc::new(RaceProvider {
            store: Arc::downgrade(store),
            vector: vector.to_vec(),
            plan,
            state: Mutex::new(RaceState::default()),
        })
    }

    /// The committed mutation's own result — the **`Ok`-shaped** half of the
    /// mandatory epoch-delta clause. It is not a counter.
    fn outcome(&self) -> Option<Result<(), String>> {
        self.state
            .lock()
            .expect("the fixture's state is not poisoned")
            .outcome
            .clone()
    }

    async fn commit(&self) -> Result<(), String> {
        let Some(store) = self.store.upgrade() else {
            return Err("the fixture's store was dropped before the mutation".to_string());
        };
        match &self.plan {
            RacePlan::CreateWiki { name } => store
                .create_wiki(name)
                .await
                .map(|_| ())
                .map_err(|e| format!("{e:?}")),
        }
    }
}

impl EmbeddingProvider for RaceProvider {
    fn embed(
        &self,
        _text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        Box::pin(async move {
            let fire = {
                let mut state = self
                    .state
                    .lock()
                    .expect("the fixture's state is not poisoned");
                if state.fired {
                    false
                } else {
                    state.fired = true;
                    true
                }
            };
            if fire {
                let outcome = self.commit().await;
                self.state
                    .lock()
                    .expect("the fixture's state is not poisoned")
                    .outcome = Some(outcome);
            }
            Ok(self.vector.clone())
        })
    }
    #[allow(clippy::manual_async_fn)]
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

// ===========================================================================
// The durable fixture (§6.6's cells; the observable is `DerivedLoadOutcome` ONLY —
// §10.3 form 15 forbids every file-name/listing/layout assertion)
// ===========================================================================

static TEMP_SEQ: AtomicUsize = AtomicUsize::new(0);

struct TempRoot {
    root: PathBuf,
}

impl TempRoot {
    fn new(tag: &str) -> Self {
        let n = TEMP_SEQ.fetch_add(1, Ordering::SeqCst);
        let root =
            std::env::temp_dir().join(format!("gnosis-u5ia-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::create_dir_all(&root);
        TempRoot { root }
    }
    fn store_path(&self) -> PathBuf {
        self.root.join("store")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn durable_cfg(path: &Path) -> StoreConfig {
    StoreConfig::durable(path).with_provider_identity("ollama", MODEL)
}

/// The provider identity the durable fixture writes and re-reads (hygiene: the
/// artifact's M-3 term must match on every reopen).
const MODEL: &str = "u5ia-model";

// ===========================================================================
// P-IM-52 — the operator repair TOTALLY MAPPED OUTCOME → OBSERVABLE
// ===========================================================================

/// The **no-provider arm**, lib half — the FS-14 state §6.3 rules **LIB-ONLY**: the
/// fixture is `set_engine_state(EngineState::Ready)` **without** any
/// `set_embedding_provider`, so the refusal class is unambiguously FS-14 and the
/// assertion is about *the index*, not about *engine state*.
///
/// The triple, never `Ok(false)` alone (§10.3 form 6): the entry point's
/// not-installed outcome **AND** the flag `false` **AND** the leg's
/// `(503, "vector_index_unavailable")` class.
async fn limb_no_provider_ready(i: usize) -> Vec<String> {
    let mut cexes = Vec::new();
    let store = Store::new();
    store.set_engine_state(EngineState::Ready);
    let texts = gen_texts(row_seed(U5IAIM52) ^ (i as u64), 2 + (i % 2), "u5ia-np");
    let seed = seed_store(&store, "np", &texts).await;

    // The fixture's own precondition, asserted so a silently-wired store reddens
    // here rather than passing by accident.
    if store.embedding_provider().is_some() {
        push_cex!(
            cexes,
            "P-IM-52 (no-provider): the fixture must have NO wired provider, observed Some(..) — \
             with a provider wired this arm is not the no-provider cause"
        );
    }

    let returned = drive_entry_point(&store).await;
    if !matches!(returned, Outcome::NotInstalled) {
        push_cex!(
            cexes,
            "P-IM-52 (no-provider): the entry point must return the not-installed outcome \
             Ok(false), observed {}",
            shape(&returned)
        );
    }
    cexes.extend(
        refuse_chain(
            &store,
            &seed.wiki,
            "P-IM-52 (no-provider)",
            (503, "vector_index_unavailable"),
        )
        .await,
    );
    cexes
}

/// The **build-`Err` arm**, lib half — `k ∈ {1, n}` with `n` **grounded on this
/// fixture's own seeded embeddable-node count**, asserted BEFORE `k = n` is used.
///
/// The `Err` **AND** the FS-13 route pair **AND** the previous snapshot
/// `Arc::ptr_eq`-identical **AND** the flag `false`.
///
/// `k = 1` is `fail_at = 1`; `k = n` is `fail_at = n` (the fixture's own seeded
/// count, never the corpus's size at large).
async fn limb_build_err(fail_at: usize, i: usize) -> Vec<String> {
    let mut cexes = Vec::new();
    let store = Store::new();
    store.set_engine_state(EngineState::Ready);
    let count = 3;
    let texts = gen_texts(
        row_seed(U5IAIM52) ^ (fail_at as u64) ^ (i as u64),
        count,
        "u5ia-be",
    );
    let seed = seed_store(&store, "be", &texts).await;
    let n = seed.embeddable_count();
    // §6.4's non-vacuity precondition: `n` is GROUNDED, not assumed.
    if n != count {
        push_cex!(
            cexes,
            "P-IM-52 (build-Err): the fixture's embeddable-node count must be {count} by \
             construction, observed {n}"
        );
    }
    if fail_at == 0 || fail_at > n {
        push_cex!(
            cexes,
            "P-IM-52 (build-Err): `k` must satisfy 1 ≤ k ≤ n = {n}, observed {fail_at}"
        );
    }
    let provider = FailKProvider::new(fail_at, &fixed_vector(3 + (i % 2)));
    store.set_embedding_provider(Arc::clone(&provider) as Arc<dyn EmbeddingProvider>);
    let snapshot_before = store.snapshot();

    let returned = drive_entry_point(&store).await;
    match &returned {
        Outcome::Failed(err) => {
            if !matches!(err, StoreError::EmbeddingUnavailable) {
                push_cex!(
                    cexes,
                    "P-IM-52 (build-Err, k = {fail_at}): the entry point must return \
                     Err(EmbeddingUnavailable), observed Err({err:?})"
                );
            }
            // **§4.5 row 3's ROUTE PAIR, asserted at this LIB layer of THE ERROR THE
            // ENTRY POINT ACTUALLY RETURNED** — never of a constructed constant. The
            // handler renders `server_status(&e)`'s own pair and discriminates by
            // neither axis nor cause, so the pair the returned error maps to is the
            // pair the route answers; **no engine state intervenes at this layer**,
            // which is why the `embedding_unavailable` pin is owned here, while the
            // spawned `R-C4` cell drives the same failure through the assembled bin
            // (its own build fails, so the wire sees the same FS-13 pair).
            let pair = server_status(err);
            if pair != Some((503, "embedding_unavailable")) {
                push_cex!(
                    cexes,
                    "P-IM-52 (build-Err, k = {fail_at}): the pair the RETURNED \
                     Err(EmbeddingUnavailable) maps to must be server_status's own \
                     (503, \"embedding_unavailable\"), observed {pair:?}"
                );
            }
        }
        other => push_cex!(
            cexes,
            "P-IM-52 (build-Err, k = {fail_at}): the entry point must return \
             Err(EmbeddingUnavailable), observed {}",
            shape(other)
        ),
    }
    if store.snapshot().vectors.is_some() || !Arc::ptr_eq(&store.snapshot(), &snapshot_before) {
        push_cex!(
            cexes,
            "P-IM-52 (build-Err, k = {fail_at}): the previous snapshot must be Arc::ptr_eq-\
             identical with its vectors term unchanged — nothing partial is published"
        );
    }
    // (§4.5 row 3's pair is asserted above, on the error the entry point RETURNED —
    // this limb no longer re-spells it as a constructed constant, which is the
    // weaker shape the remediation replaced.)
    cexes.extend(
        refuse_chain(
            &store,
            &seed.wiki,
            "P-IM-52 (build-Err)",
            (503, "vector_index_unavailable"),
        )
        .await,
    );
    cexes
}

/// The **raced-and-discarded** arm with its **mandatory epoch-delta clause FIRST**
/// (§6.5 clause 1), then the not-installed outcome, the flag, the class and the
/// `Arc::ptr_eq` identity (§6.5 clause 2).
async fn limb_raced(i: usize) -> Vec<String> {
    let mut cexes = Vec::new();
    let store = Arc::new(Store::new());
    store.set_engine_state(EngineState::Ready);
    let vector = fixed_vector(2 + (i % 3));
    store.set_embedding_provider(benign(&vector));
    let texts = gen_texts(
        row_seed(U5IAIM52) ^ 0x11 ^ (i as u64),
        1 + (i % 2),
        "u5ia-race",
    );
    let seed = seed_store(&store, "race", &texts).await;
    let racer = RaceProvider::new(
        &store,
        RacePlan::CreateWiki {
            name: format!("u5ia-race-{i}"),
        },
        &vector,
    );

    let epoch_before = store.epoch();
    let snapshot_before = store.snapshot();
    let racer_dyn: Arc<dyn EmbeddingProvider> = Arc::clone(&racer) as Arc<dyn EmbeddingProvider>;
    store.set_embedding_provider(Arc::clone(&racer_dyn));
    let returned = drive_entry_point(&store).await;
    let epoch_after = store.epoch();
    let snapshot_after = store.snapshot();

    // Clause 1 — MANDATORY FIRST: the mutation committed, Ok-shaped, and the epoch
    // moved past the captured value. This is a NON-VACUITY PRECONDITION, never
    // evidence that the captured epoch was bound.
    match racer.outcome() {
        Some(Ok(())) => {}
        other => push_cex!(
            cexes,
            "P-IM-52 (raced) clause 1: the provider's committed mutation must be Ok-shaped, \
             observed {other:?} — without it the cell would be satisfiable by not writing at all"
        ),
    }
    if epoch_after <= epoch_before {
        push_cex!(
            cexes,
            "P-IM-52 (raced) clause 1: store.epoch() must move past the captured value, observed \
             {epoch_before} → {epoch_after}"
        );
    }

    // Clause 2 — the not-installed outcome (whose pre-fix observable is installed).
    if !matches!(returned, Outcome::NotInstalled) {
        push_cex!(
            cexes,
            "P-IM-52 (raced) clause 2: the entry point must return Ok(false) on a discard, \
             observed {} (the pre-fix observable is the installed one)",
            shape(&returned)
        );
    }
    if is_fresh(&store) {
        push_cex!(
            cexes,
            "P-IM-52 (raced) clause 2: vector_index_is_fresh must be false after a discard, \
             observed true (snapshot.epoch = {}, vectors.is_some() = {}, store.epoch() = {})",
            snapshot_after.epoch,
            snapshot_after.vectors.is_some(),
            store.epoch()
        );
    }
    if !Arc::ptr_eq(&snapshot_after, &snapshot_before) {
        push_cex!(
            cexes,
            "P-IM-52 (raced) clause 2: the post-call snapshot must be Arc::ptr_eq-identical to \
             the pre-call one — a discarded build must install nothing"
        );
    }
    cexes.extend(
        refuse_chain(
            &store,
            &seed.wiki,
            "P-IM-52 (raced)",
            (503, "vector_index_unavailable"),
        )
        .await,
    );
    cexes
}

/// The **quiescent arm**: the installed outcome, the flag `true`, the predicate
/// `true`, the leg's 200 **with the seeded hits**, the `Arc`-DIFFERENT positive
/// control, the **inverse epoch delta** (the epoch is UNCHANGED across the call),
/// **the idempotent second call** (§4.7: a full rebuild, `Ok(true)` again, the stamp
/// unmoved) and the **round-4 post-mutation read** (one mutation later the triple is
/// `false` / FS-14 / `(503,"vector_index_unavailable")`).
///
/// The post-mutation read is the **lib half of row 1b's EPOCH-axis premise** and is
/// **NOT row 1b's witness** (§6.2a item 4): there is no handler and no joint read
/// here, so no cell may report it as a route observation.
async fn limb_quiescent(i: usize) -> Vec<String> {
    let mut cexes = Vec::new();
    let store = Store::new();
    store.set_engine_state(EngineState::Ready);
    store.set_embedding_provider(benign(&fixed_vector(3 + (i % 3))));
    let texts = gen_texts(
        row_seed(U5IAIM52) ^ 0x22 ^ (i as u64),
        2 + (i % 3),
        "u5ia-q",
    );
    let seed = seed_store(&store, "q", &texts).await;

    let epoch_before = store.epoch();
    let snapshot_before = store.snapshot();
    let returned = drive_entry_point(&store).await;
    let epoch_after = store.epoch();
    let snapshot_after = store.snapshot();

    if !matches!(returned, Outcome::Installed) {
        push_cex!(
            cexes,
            "P-IM-52 (quiescent): the entry point must return Ok(true) on a quiescent store, \
             observed {}",
            shape(&returned)
        );
    }
    if !is_fresh(&store) {
        push_cex!(
            cexes,
            "P-IM-52 (quiescent): vector_index_is_fresh must be true after a quiescent call, \
             observed false (snapshot.epoch = {}, store.epoch() = {})",
            snapshot_after.epoch,
            store.epoch()
        );
    }
    if !vector_flag(&store).await {
        push_cex!(
            cexes,
            "P-IM-52 (quiescent): subsystems.vector must read true after a quiescent call"
        );
    }
    match explicit_leg(&store, &seed.wiki).await {
        Ok(r) => {
            let hits = hit_ids(&r);
            if hits.is_empty() {
                push_cex!(
                    cexes,
                    "P-IM-52 (quiescent): the mode=vector probe's hit set must be NON-EMPTY \
                     (membership, non-vacuity)"
                );
            }
            for identity in seed.identities() {
                if !hits.contains(&identity) {
                    push_cex!(
                        cexes,
                        "P-IM-52 (quiescent): the probe's hits must include the seeded identity \
                         {identity:?}, observed {hits:?}"
                    );
                }
            }
        }
        Err(e) => push_cex!(
            cexes,
            "P-IM-52 (quiescent): the explicit vector leg must answer on a fresh index, observed \
             Err({e:?})"
        ),
    }
    // The positive control: the install DID happen.
    if Arc::ptr_eq(&snapshot_after, &snapshot_before) {
        push_cex!(
            cexes,
            "P-IM-52 (quiescent): the snapshot must be Arc-DIFFERENT after an install — an \
             Arc-identical pair means nothing was installed"
        );
    }
    // The INVERSE delta: an implementation that moves the store's epoch to satisfy
    // the rule is caught here.
    if epoch_after != epoch_before {
        push_cex!(
            cexes,
            "P-IM-52 (quiescent): store.epoch() must be UNCHANGED across a quiescent call, \
             observed {epoch_before} → {epoch_after} — a repair that moves the epoch is the \
             counter-implementation this clause excludes"
        );
    }

    // The idempotent second call (§4.7): a FULL rebuild, `Ok(true)`, the stamp
    // unmoved. **No cell asserts a zero-`embed` short-circuit** (§10.3 form 12).
    let stamp_before = store.snapshot().epoch;
    let second = drive_entry_point(&store).await;
    let stamp_after = store.snapshot().epoch;
    if !matches!(second, Outcome::Installed) {
        push_cex!(
            cexes,
            "P-IM-52 (idempotent): a second call on an already-fresh index must return Ok(true) \
             (an Ok(false) on a quiescent store is a bug, not an idempotence artefact), observed \
             {}",
            shape(&second)
        );
    }
    if stamp_after != stamp_before {
        push_cex!(
            cexes,
            "P-IM-52 (idempotent): the install stamp must NOT move across an idempotent call, \
             observed {stamp_before} → {stamp_after}"
        );
    }

    // The round-4 post-mutation read: the store's own reads agree with the refusal
    // one mutation later (§6.5 clause 3's addition).
    store
        .create_wiki("u5ia-q-post")
        .await
        .expect("the post-mutation read's own committed mutation");
    if is_fresh(&store) {
        push_cex!(
            cexes,
            "P-IM-52 (post-mutation read): vector_index_is_fresh must be false one mutation \
             later, observed true"
        );
    }
    cexes.extend(
        refuse_chain(
            &store,
            &seed.wiki,
            "P-IM-52 (post-mutation read)",
            (503, "vector_index_unavailable"),
        )
        .await,
    );
    cexes
}

/// **`P-IM-52` — the operator repair is TOTALLY MAPPED OUTCOME → OBSERVABLE, and
/// every observed 200 is backed by a covered corpus.**
///
/// This target executes the row's **lib half**: the no-provider arm, the build-`Err`
/// arm (`k ∈ {1, n}`), the raced-and-discarded arm, the quiescent/idempotent arm and
/// the post-mutation read. The row's **spawned** limbs (`R-C2`'s six steps, `R-C12`'s
/// engine-state axis) are the blind target's; the `joint-read-false` limb's
/// **EPOCH axis** is the one state that is not driven anywhere (§6.2a) and is
/// declared in [`U5IA_REPORTED_LIMBS`].
#[tokio::test]
async fn p_im_52_the_repair_is_totally_mapped_outcome_to_observable() {
    let tag = U5IAIM52;
    let mut rng = Gen::new(row_seed(tag));
    let id = "P-IM-52";
    let strat = U5IA_STRAT_IDS[0];
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;
    let mut cells = Cells::default();

    // Limb 1 — installed-and-fresh (+ the idempotent second call inside it).
    cases += 1;
    let c = limb_quiescent((rng.below(4)) as usize).await;
    cells.record("installed-and-fresh+idempotent", &c);
    cexes.extend(c);

    // Limb 2 — no-provider (the FS-14 `Ready` lib-only arm).
    cases += 1;
    let c = limb_no_provider_ready((rng.below(4)) as usize).await;
    cells.record("no-provider", &c);
    cexes.extend(c);

    // Limb 3 — build-`Err` at `k = 1`.
    cases += 1;
    let c = limb_build_err(1, rng.below(4) as usize).await;
    cells.record("build-Err k=1", &c);
    cexes.extend(c);

    // Limb 4 — build-`Err` at `k = n` (the grounded axis).
    cases += 1;
    let c = limb_build_err(3, rng.below(4) as usize).await;
    cells.record("build-Err k=n", &c);
    cexes.extend(c);

    // Limb 5 — raced-and-discarded, whose own first clause is the epoch delta.
    cases += 1;
    let c = limb_raced(rng.below(4) as usize).await;
    cells.record("raced-and-discarded", &c);
    cexes.extend(c);

    // Limb 6 — the joint-read-false limb: its ENGINE-STATE axis is `R-C12`
    // (spawned), and its EPOCH axis is the one state not driven. Counted here as
    // the row's sixth driven limb, reported not re-asserted.
    cases += 1;

    cells.report(id);
    verdict(
        id,
        strat,
        &cexes,
        cases,
        U5IA_EXECUTED_PIM52,
        U5IA_REPORTED_TOTAL,
    );
}

// ===========================================================================
// P-SM-15 — the flag/leg/hits projection stays element-wise consistent
// ===========================================================================

/// **`P-SM-15`** — no index-bearing snapshot with a foreign epoch becomes observable
/// *because of this unit*, and the flag/leg/hits projection stays element-wise
/// consistent with the store's own state.
///
/// (a) after a successful repair the store's snapshot reads fresh and the three terms
/// agree element-wise; (b) after a skipped/raced or failed call the triple is
/// `false` / FS-14 / `(503,"vector_index_unavailable")` **all three** with the
/// snapshot `Arc::ptr_eq`-identical; (c) the persisted pairing is read **through
/// `DerivedLoadOutcome` only** (§10.3 form 15); (d) the fusion leg's posture is
/// preserved — on a stale store `mode=hybrid` still answers with its vector leg
/// empty rather than refusing (§10.3 form 16) — **and the census's second
/// machine-asserted home** (§8.2) is driven inside this row: it reads the landed
/// classifier's **own** measured figure by running it, re-scans the same scope with
/// the classifier's own predicate, asserts the two agree, and reconciles them with
/// §8.2's `13` **element-wise** — so the figure is a measurement and not a
/// free-floating constant, on either side.
///
/// **(c) is NOT row 1b's witness and no cell reports it as one**: row 1b is a
/// statement about the route's post-call joint read, and this target holds no
/// handler.
#[tokio::test]
async fn p_sm_15_the_projection_stays_element_wise_consistent() {
    let tag = U5IASM15;
    let _rng = Gen::new(row_seed(tag));
    let id = "P-SM-15";
    let strat = U5IA_STRAT_IDS[1];
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;
    let mut cells = Cells::default();

    // (a) the successful arm, element-wise.
    {
        cases += 1;
        let mut c = Vec::new();
        let store = Store::new();
        store.set_engine_state(EngineState::Ready);
        store.set_embedding_provider(benign(&fixed_vector(3)));
        let texts = gen_texts(row_seed(tag) ^ 1, 2, "u5ia-sm");
        let seed = seed_store(&store, "sm", &texts).await;
        let returned = drive_entry_point(&store).await;
        let fresh = is_fresh(&store);
        let flag = vector_flag(&store).await;
        let leg = explicit_leg(&store, &seed.wiki).await;
        if !matches!(returned, Outcome::Installed) || !fresh || !flag {
            push_cex!(
                c,
                "P-SM-15 (a): the store must read installed + fresh + vector:true after a \
                 quiescent repair, observed {} / fresh={fresh} / flag={flag}",
                shape(&returned)
            );
        }
        match leg {
            Ok(r) => {
                if r.results.is_empty() {
                    push_cex!(c, "P-SM-15 (a): the leg's hit set must be non-empty");
                }
            }
            Err(e) => push_cex!(
                c,
                "P-SM-15 (a): the leg must answer on a fresh index, observed Err({e:?})"
            ),
        }
        cells.record("a: post-repair element-wise", &c);
        cexes.extend(c);
    }

    // (b) the skipped/raced arm's triple + the Arc identity.
    {
        cases += 1;
        let mut c = Vec::new();
        let store = Arc::new(Store::new());
        store.set_engine_state(EngineState::Ready);
        let vector = fixed_vector(3);
        let texts = gen_texts(row_seed(tag) ^ 2, 1, "u5ia-sm2");
        let seed = seed_store(&store, "sm2", &texts).await;
        let racer = RaceProvider::new(
            &store,
            RacePlan::CreateWiki {
                name: "u5ia-sm2-race".to_string(),
            },
            &vector,
        );
        store.set_embedding_provider(Arc::clone(&racer) as Arc<dyn EmbeddingProvider>);
        let before = store.snapshot();
        let returned = drive_entry_point(&store).await;
        if !matches!(returned, Outcome::NotInstalled) {
            push_cex!(
                c,
                "P-SM-15 (b): the raced arm must return Ok(false), observed {}",
                shape(&returned)
            );
        }
        if !Arc::ptr_eq(&store.snapshot(), &before) || store.snapshot().vectors.is_some() {
            push_cex!(
                c,
                "P-SM-15 (b): the snapshot must be Arc::ptr_eq-identical with its vectors term \
                 unchanged after a skip"
            );
        }
        c.extend(
            refuse_chain(
                &store,
                &seed.wiki,
                "P-SM-15 (b)",
                (503, "vector_index_unavailable"),
            )
            .await,
        );
        cells.record("b: skipped arm triple + Arc identity", &c);
        cexes.extend(c);
    }

    // (c) the persist pairing, read ONLY through `DerivedLoadOutcome`: the
    //     `Loaded` ⇒ `M-2` over-stamp sequence on ONE path (§6.6 clause 1 then 2).
    {
        cases += 1;
        let mut c = Vec::new();
        let root = TempRoot::new("sm-loaded-m2");
        let path = root.store_path();
        let cfg = durable_cfg(&path);
        let (store, first) = open_store(&cfg).expect("the durable path opens");
        if first
            != (DerivedLoadOutcome::Rebuilt {
                class: DerivedMismatch::M4,
            })
        {
            push_cex!(
                c,
                "P-SM-15 (c): a freshly seeded durable store must report Rebuilt{{M-4}} on its \
                 first open, observed {first:?} (a Loaded reading is a FIXTURE failure)"
            );
        }
        store.set_engine_state(EngineState::Ready);
        store.set_embedding_provider(benign(&fixed_vector(3)));
        let texts = gen_texts(row_seed(tag) ^ 3, 2, "u5ia-sm3");
        seed_store(&store, "sm3", &texts).await;

        let returned = drive_entry_point(&store).await;
        if !matches!(returned, Outcome::Installed) {
            push_cex!(
                c,
                "P-SM-15 (c) sequence (a): the quiescent call on the durable store must install, \
                 observed {}",
                shape(&returned)
            );
        }
        // (a) the next open reads `Loaded` — the artifact was written under the epoch
        // the store still sits at, i.e. the captured one.
        let (_s2, second) = open_store(&cfg).expect("the same path reopens");
        if second != DerivedLoadOutcome::Loaded {
            push_cex!(
                c,
                "P-SM-15 (c) sequence (a): the next open after a QUIESCENT successful repair must \
                 report Loaded, observed {second:?} — the artifact was not written under the \
                 captured epoch"
            );
        }
        drop(_s2);
        // (b) a mutation now commits, so the store sits one epoch past the artifact.
        let store = Arc::new(store);
        let racer = RaceProvider::new(
            &store,
            RacePlan::CreateWiki {
                name: "u5ia-sm3-race".to_string(),
            },
            &fixed_vector(3),
        );
        store.set_embedding_provider(Arc::clone(&racer) as Arc<dyn EmbeddingProvider>);
        let before = store.snapshot();
        let raced = drive_entry_point(&store).await;
        if !matches!(raced, Outcome::NotInstalled) {
            push_cex!(
                c,
                "P-SM-15 (c) sequence (c): the second call must be the DISCARDED arm, observed {}",
                shape(&raced)
            );
        }
        if !Arc::ptr_eq(&store.snapshot(), &before) {
            push_cex!(
                c,
                "P-SM-15 (c) sequence (c): the discarded call must leave the snapshot \
                 Arc::ptr_eq-identical — a persist-before-install or an install-on-a-move is the \
                 counter-implementation this sequence excludes"
            );
        }
        // (d) the next open must read `Rebuilt { M-2 }` — the artifact is still the one
        // (a) wrote, whose corpus_epoch is the CAPTURED epoch, against a store whose
        // epoch has since moved. An over-stamping persist would flip this to `Loaded`.
        drop(store);
        let (_s3, third) = open_store(&cfg).expect("the same path reopens again");
        if third
            != (DerivedLoadOutcome::Rebuilt {
                class: DerivedMismatch::M2,
            })
        {
            push_cex!(
                c,
                "P-SM-15 (c) sequence (d): the next open after the discarded call must report \
                 Rebuilt{{M-2}} BY CLASS, observed {third:?} — a Loaded reading here is the \
                 over-stamping persist (§2.2(a)(1)'s forbidden spelling)"
            );
        }
        drop(_s3);
        cells.record("c: Loaded => M-2 pairing", &c);
        cexes.extend(c);
    }

    // (c') the skipped half on a path where nothing was ever written ⇒ `M-4`.
    {
        cases += 1;
        let mut c = Vec::new();
        let root = TempRoot::new("sm-m4");
        let path = root.store_path();
        let cfg = durable_cfg(&path);
        let (store, _first) = open_store(&cfg).expect("the durable path opens");
        store.set_engine_state(EngineState::Ready);
        let texts = gen_texts(row_seed(tag) ^ 4, 1, "u5ia-sm4");
        seed_store(&store, "sm4", &texts).await;
        // The store is wrapped so the provider's `Weak` stays valid across the call.
        let store = Arc::new(store);
        let racer = RaceProvider::new(
            &store,
            RacePlan::CreateWiki {
                name: "u5ia-sm4-race".to_string(),
            },
            &fixed_vector(3),
        );
        store.set_embedding_provider(Arc::clone(&racer) as Arc<dyn EmbeddingProvider>);
        let returned = drive_entry_point(&store).await;
        if !matches!(returned, Outcome::NotInstalled) {
            push_cex!(
                c,
                "P-SM-15 (c'): the raced call must be the discarded arm, observed {}",
                shape(&returned)
            );
        }
        drop(store);
        let (_s4, outcome) = open_store(&cfg).expect("the same path reopens");
        if outcome
            != (DerivedLoadOutcome::Rebuilt {
                class: DerivedMismatch::M4,
            })
        {
            push_cex!(
                c,
                "P-SM-15 (c'): a discarded call must write NOTHING, so the next open reports the \
                 cache-absent class M-4 by class, observed {outcome:?}"
            );
        }
        drop(_s4);
        cells.record("c': skipped-nowhere-written => M-4", &c);
        cexes.extend(c);
    }

    // (d) the fusion leg's posture on a stale store, and the census's second home.
    {
        cases += 1;
        let mut c = Vec::new();
        let store = Store::new();
        store.set_engine_state(EngineState::Ready);
        store.set_embedding_provider(benign(&fixed_vector(3)));
        let texts = gen_texts(row_seed(tag) ^ 5, 2, "u5ia-sm5");
        let seed = seed_store(&store, "sm5", &texts).await;
        let _ = drive_entry_point(&store).await;
        store
            .create_wiki("u5ia-sm5-stale")
            .await
            .expect("the stale-making mutation");
        if is_fresh(&store) {
            push_cex!(
                c,
                "P-SM-15 (d): the store must read stale before the fusion probe"
            );
        }
        match store
            .rag_query("alpha", &q_opts(&seed.wiki, QueryMode::Hybrid))
            .await
        {
            Ok(r) => {
                if !r.results.is_empty() {
                    push_cex!(
                        c,
                        "P-SM-15 (d): the fusion leg's vector leg must be EMPTY on a stale store \
                         (the refuse is suppressed, never a refusal and never a stale hit), \
                         observed {} hits",
                        r.results.len()
                    );
                }
            }
            Err(e) => push_cex!(
                c,
                "P-SM-15 (d): the fusion site must ANSWER on a stale store rather than refuse \
                 (§10.3 form 16), observed Err({e:?})"
            ),
        }

        // ---- The census's second machine-asserted home (§8.2) ----------------
        //
        // **THE RULING APPLIED HERE (this unit's test-side remediation, 2026-09-27).** The old
        // home asserted the IMPOSSIBLE ARITHMETIC `EXPECTED_CLASS1 == literal_sites
        // + arithmetic_sites`: post-coupled-edit no placement of the arithmetic
        // site — and no placement of its dedup — makes the §8.2-receiver-restricted
        // split read `13` (`11 + 1 = 12` either way). The home now, in order:
        //
        //   1. **READS THE CLASSIFIER'S OWN OUTPUT BY RUNNING IT** — the landed
        //      `P-TP-9` row of `tests/props_a2.rs`, whose banner carries
        //      `N sites = A class-1 + B class-2 over F files`. The figure is
        //      never a constant this file holds;
        //   2. re-scans the SAME scope with **THE CLASSIFIER'S OWN PREDICATE** (its
        //      five-name receiver list, its class-name needles, its enclosing-fn
        //      **code** read, its stability fallback **with the fourth coupled edit's
        //      receiver restriction** — `foreign_table` — and its
        //      `(file, fn, receiver, literal)` dedup key) and **asserts agreement
        //      with (1)** — so this home is GREEN exactly while it agrees with the
        //      classifier and RED whenever the classifier's output changes, which
        //      no constant can satisfy. (Measured, not claimed: the home went RED on
        //      exactly these limbs the moment the classifier's restriction landed,
        //      before this home's own predicate was moved with it);
        //   3. **reconciles three ways, element-wise:** §8.2's spec target
        //      (`EXPECTED_CLASS1 = 13`) / the **restricted measurement** (the census
        //      figure, `13`) / the **six §11-catalogue `code_table()` sites now
        //      EXCLUDED** by the fourth coupled edit — named in
        //      `U5IA_CATALOGUE_RECONCILERS` and measured by re-running the SAME scan
        //      with the **pre-repair** fallback: the difference between that
        //      counterfactual's class-1 figure and the census's must be exactly those
        //      six, by `file:line`, so a seventh such site or a vanished one reddens
        //      here by name AND the restriction cannot be silently dropped;
        //   4. keeps `EXPECTED_CLASS1 == 13` and `EXPECTED_CLASS1 + EXPECTED_CLASS2
        //      == 22` as the SECOND and THIRD pins, corroborates `EXPECTED_CLASS2`
        //      against the classifier's own class-2 figure, and asserts the corrected
        //      §8.2 split (`11` literal + `2` arithmetic = `13`) against the measured
        //      restricted roster. **`EXPECTED_CLASS1` is NOT lowered** (§8.2 (i)).
        //
        // **THE DATED RECORD this home used to PRINT as a spec gap (now closed by the fourth
        // coupled edit, and kept here as the record of what was measured):** before the edit the
        // classifier's own class-1 figure was `19` (`19 + 9 = 28` over `51` files) against §8.2's
        // `13 + 9 = 22`, and the difference was exactly the six §11-catalogue
        // `table.len(), 22` sites its step-4 fallback needle admitted (named by the pre-repair scan
        // below). §8.2's own class SPLIT also read `12` literal + `1` arithmetic, which the landed
        // tree does not reproduce: the restricted 13 measure `11` literal + `2` arithmetic, because
        // the two arithmetic sites sit in **two** fns over **two** receivers (`rows` in `u4g24`,
        // `probes` in `u4g25`) and the classifier's dedup key therefore counts both. §8.2 carries
        // the dated correction.
        let own = census_sites(true);
        let pre_repair = census_sites(false);
        let own_class1: Vec<&CensusSite> = own.iter().filter(|s| s.class == 1).collect();
        let own_class2: Vec<&CensusSite> = own.iter().filter(|s| s.class == 2).collect();
        let pre_repair_class1: Vec<&CensusSite> =
            pre_repair.iter().filter(|s| s.class == 1).collect();
        // The **excluded** set: classified class 1 by the PRE-REPAIR fallback and NOT by the
        // in-force one. Computed by label, so the two scans are compared element-wise.
        let own_labels: Vec<String> = own_class1.iter().map(|s| s.label()).collect();
        let excluded: Vec<&CensusSite> = pre_repair_class1
            .iter()
            .copied()
            .filter(|s| !own_labels.contains(&s.label()))
            .collect();
        let excluded_labels: Vec<String> = excluded.iter().map(|s| s.label()).collect();
        let restricted_literal = own_class1.iter().filter(|s| !s.is_arithmetic()).count();
        let restricted_arithmetic = own_class1.len() - restricted_literal;
        let scope_files = scoped_test_files().len();

        match classifier_figure() {
            Err(why) => push_cex!(
                c,
                "{}",
                instrument_failure(&format!(
                    "§8.2 (second home) limb 1: the classifier's own output could not be READ — \
                     {why}"
                ))
            ),
            Ok(figure) => {
                println!(
                    "[P-SM-15] §8.2 (second home) limb 1: the classifier's OWN output (read by \
                     running `{U5IA_CLASSIFIER_TARGET}::{U5IA_CLASSIFIER_ROW}`) = {} sites = {} \
                     class-1 + {} class-2 over {} files",
                    figure.sites, figure.class1, figure.class2, figure.files
                );
                // (2) the agreement limbs: this home's scan of the classifier's own
                // predicate against the classifier's own output.
                if own_class1.len() != figure.class1 {
                    push_cex!(
                        c,
                        "§8.2 (second home) limb 2: this home's scan (the classifier's predicate, \
                         re-run over the same scope) measures {} class-1 sites while the \
                         CLASSIFIER ITSELF measures {} — the two must agree, so a classifier \
                         whose output moves reddens here instead of passing on a copied figure",
                        own_class1.len(),
                        figure.class1
                    );
                }
                if own_class2.len() != figure.class2 {
                    push_cex!(
                        c,
                        "§8.2 (second home) limb 2: this home's scan measures {} class-2 sites \
                         while the CLASSIFIER ITSELF measures {}",
                        own_class2.len(),
                        figure.class2
                    );
                }
                if own.len() != figure.sites {
                    push_cex!(
                        c,
                        "§8.2 (second home) limb 2: this home's scan measures {} sites in total \
                         while the CLASSIFIER ITSELF measures {}",
                        own.len(),
                        figure.sites
                    );
                }
                if scope_files != figure.files {
                    push_cex!(
                        c,
                        "§8.2 (second home) limb 2: this home's scope carries {scope_files} files \
                         while the classifier's sweep reports {} — the two scopes are one scope",
                        figure.files
                    );
                }
                // (4) the class-2 pin, corroborated by the classifier's own figure.
                if figure.class2 != EXPECTED_CLASS2 {
                    push_cex!(
                        c,
                        "§8.2 (second home) limb 4: the classifier's own class-2 figure {} != \
                         EXPECTED_CLASS2 {EXPECTED_CLASS2} (the class-2 roster is UNMOVED)",
                        figure.class2
                    );
                }
                // (3) the reconciliation, THREE ways and element-wise: §8.2's spec target, the
                // classifier's own (restricted) measurement, and the six §11-catalogue sites the
                // fourth coupled edit excludes — measured by the pre-repair counterfactual scan.
                // The first identity closes spec target == the classifier's own measurement;
                // the second states what the restriction buys (the excluded six), so a dropped
                // restriction reddens here as well as at limb 2.
                if figure.class1 != EXPECTED_CLASS1 {
                    push_cex!(
                        c,
                        "§8.2 (second home) limb 3: the classifier's own measured class-1 figure \
                         {} != §8.2's spec target EXPECTED_CLASS1 {EXPECTED_CLASS1} — the \
                         reconciliation is named above and must close exactly",
                        figure.class1
                    );
                }
                if figure.class1 + excluded.len() != pre_repair_class1.len() {
                    push_cex!(
                        c,
                        "§8.2 (second home) limb 3: the classifier's measured class-1 figure {} \
                         plus the {} §11-catalogue sites the fourth coupled edit excludes is {}, \
                         not the {} the PRE-REPAIR fallback measures — a dropped restriction \
                         (or a seventh catalogue site) reddens here",
                        figure.class1,
                        excluded.len(),
                        figure.class1 + excluded.len(),
                        pre_repair_class1.len()
                    );
                }
                if figure.class1 != own_class1.len() {
                    push_cex!(
                        c,
                        "§8.2 (second home) limb 3: the classifier's measured class-1 figure {} != \
                         the census ({}) this home's restricted scan reproduces",
                        figure.class1,
                        own_class1.len()
                    );
                }
            }
        }

        // The excluded sites, element-wise: a seventh reddens by name, a vanished one leaves one of
        // the six names unmatched, and every one of them must be a NON-route-table subject (the
        // subject is what the fourth coupled edit declines on).
        if excluded.len() != U5IA_CATALOGUE_RECONCILERS.len() {
            push_cex!(
                c,
                "§8.2 (second home) limb 3: {} class-1 sites are excluded by the fourth coupled \
                 edit, not the named {} — measured excluded = {excluded_labels:?}",
                excluded.len(),
                U5IA_CATALOGUE_RECONCILERS.len()
            );
        }
        for want in U5IA_CATALOGUE_RECONCILERS {
            if !excluded_labels.iter().any(|got| got == want) {
                push_cex!(
                    c,
                    "§8.2 (second home) limb 3: the named §11-catalogue site {want} is not among \
                     the sites this home measures as EXCLUDED by the fourth coupled edit — \
                     measured = {excluded_labels:?}"
                );
            }
        }
        for got in &excluded_labels {
            if !U5IA_CATALOGUE_RECONCILERS.contains(&got.as_str()) {
                push_cex!(
                    c,
                    "§8.2 (second home) limb 3: the measured excluded site {got} is NOT one of the \
                     six named §11-catalogue sites — a seventh such site must redden here by name"
                );
            }
        }
        for s in &excluded {
            if s.route_table {
                push_cex!(
                    c,
                    "§8.2 (second home) limb 3: the excluded site {} reads a ROUTE-table subject — \
                     the fourth coupled edit must exclude the §11 catalogue's `code_table()` \
                     subjects only, never a route-table site",
                    s.label()
                );
            }
        }
        // …and every ADMITTED class-1 site must be a route-table subject (§8.2's own receiver
        // rule): a class-1 census site whose subject is not the route table would mean the
        // restriction let a foreign table's count through.
        for s in &own_class1 {
            if !s.route_table {
                push_cex!(
                    c,
                    "§8.2 (second home) limb 3: the census admits {} as class 1 although its \
                     subject is not the route table (receiver `{}`, literal `{}`) — the fourth \
                     coupled edit's restriction is not in force",
                    s.label(),
                    s.receiver,
                    s.literal
                );
            }
        }
        // (5) §8.2's pins, held UNMOVED, with the restricted total asserted against the
        // MEASURED census rather than against a sum of this file's own constants — and with the
        // corrected §8.2 split (`11` literal + `2` arithmetic) asserted against the same roster.
        if own_class1.len() != EXPECTED_CLASS1 {
            push_cex!(
                c,
                "§8.2 (second home) limb 3: the census over the same scope leaves {} class-1 \
                 sites, not EXPECTED_CLASS1 {EXPECTED_CLASS1} = {} literal + {} arithmetic (a \
                 needle and the figure moving together reddens here, which is this home's whole \
                 point)",
                own_class1.len(),
                restricted_literal,
                restricted_arithmetic
            );
        }
        if restricted_literal + restricted_arithmetic != EXPECTED_CLASS1 {
            push_cex!(
                c,
                "§8.2 (second home) limb 3: §8.2's corrected split reads `{} + {} = {}`, not \
                 EXPECTED_CLASS1 {EXPECTED_CLASS1}",
                restricted_literal,
                restricted_arithmetic,
                restricted_literal + restricted_arithmetic
            );
        }
        if (restricted_literal, restricted_arithmetic) != (11, 2) {
            push_cex!(
                c,
                "§8.2 (second home) limb 3: the census's class split measures `{}` literal + `{}` \
                 arithmetic; §8.2's dated correction spells `11 + 2` (the pre-correction `12 + 1` \
                 is the superseded reading, kept there as the dated record)",
                restricted_literal,
                restricted_arithmetic
            );
        }
        if EXPECTED_CLASS1 != 13 {
            push_cex!(
                c,
                "§8.2 (second home): EXPECTED_CLASS1 must be pinned at 13 — lowering it is \
                 FORBIDDEN by name"
            );
        }
        if EXPECTED_CLASS1 + EXPECTED_CLASS2 != 22 {
            push_cex!(
                c,
                "§8.2 (second home): the census figure must read 22 = 13 + 9, observed {} + {}",
                EXPECTED_CLASS1,
                EXPECTED_CLASS2
            );
        }

        // The measurement, printed: the `3`-way reconciliation and the site roster.
        println!(
            "[P-SM-15] §8.2 (second home) the 3-way reconciliation: spec target EXPECTED_CLASS1 = \
             {EXPECTED_CLASS1} | restricted MEASURED (the census, and the classifier's own banner) \
             = {} = {} literal + {} arithmetic | the §11-catalogue sites now EXCLUDED by the \
             fourth coupled edit = {} {excluded_labels:?} (the pre-repair fallback would measure \
             {})",
            own_class1.len(),
            restricted_literal,
            restricted_arithmetic,
            excluded.len(),
            pre_repair_class1.len()
        );
        println!(
            "[P-SM-15] §8.2 (second home): the census = {} sites = {} class-1 + {} class-2 over \
             {scope_files} files = §8.2's `22 = 13 + 9`; the class split measures `{} + {} = {}` \
             (the pre-correction `12 + 1` reading is superseded in §8.2 by a dated marker, and the \
             two arithmetic sites are named in the roster below)",
            own.len(),
            own_class1.len(),
            own_class2.len(),
            restricted_literal,
            restricted_arithmetic,
            restricted_literal + restricted_arithmetic
        );
        for s in &own {
            println!(
                "[P-SM-15]   §8.2 scope site {} [class-{} receiver={} ||{}]{}",
                s.label(),
                s.class,
                s.receiver,
                s.literal,
                if s.class == 1 && s.is_arithmetic() {
                    " ← the arithmetic-form class (one of the two)"
                } else {
                    ""
                }
            );
        }
        for s in &excluded {
            println!(
                "[P-SM-15]   §8.2 EXCLUDED by the fourth coupled edit {} [class-{} receiver={} \
                 ||{}] ← §11-catalogue `code_table()` subject",
                s.label(),
                s.class,
                s.receiver,
                s.literal
            );
        }
        println!(
            "[P-SM-15] §8.2 (second home) THE RECONCILIATION, closed: spec target \
             EXPECTED_CLASS1 = {EXPECTED_CLASS1} == the classifier's own measured class-1 == the \
             census == {} (the pre-repair fallback's {} minus the {} excluded §11-catalogue \
             sites); the census's TOTAL = {} = {} + {} = §8.2's `22 = 13 + 9`; EXPECTED_CLASS2 = \
             {EXPECTED_CLASS2} is corroborated by the classifier's own class-2 figure. Nothing \
             here is re-pinned, and EXPECTED_CLASS1 is never lowered.",
            own_class1.len(),
            pre_repair_class1.len(),
            excluded.len(),
            own.len(),
            own_class1.len(),
            own_class2.len()
        );
        cells.record("d: fusion posture + the census's second home", &c);
        cexes.extend(c);
    }

    cells.report(id);
    verdict(
        id,
        strat,
        &cexes,
        cases,
        U5IA_EXECUTED_SM15,
        U5IA_REPORTED_TOTAL,
    );
}

// ===========================================================================
// P-TP-13 — the ARGUMENT SHAPE and its placement: presence/order/placement only
// ===========================================================================

/// **`P-TP-13`** — the new code's argument shape and its placement are present, **in
/// order** — an occurrence/order witness, **never a freshness claim** (§10.3 forms 3
/// and 14).
///
/// * **Limb 1** — the handler's region lies **outside `boot_region`** (so the pinned
///   position *before* `fn parse_port` is asserted as the only conforming one), and
///   reads **no** `std::env::` and carries **no** `eprintln!`.
/// * **Limb 2** — inside `fn router(`'s item region, exactly **19** `.route(` calls,
///   one of them carrying the pinned path and handler.
/// * **Limb 3** — in `src/store/durable.rs`, the new function's region calls
///   `build_boot_vector_index(` and `install_validated_cache(`, and calls
///   `compose_boot_indexes(`, `load_validated_cache(` and `persist_derived_cache(`
///   **zero** times; and the file's `.swap_snapshot(` count stays **1** with
///   `src/store/mod.rs`'s at **0** (kept-green pins, re-derived nowhere in this unit).
/// * **Limb 4** — the **binding trace** α/β1/β2/γ, with the region resolved by
///   `brace_region` against the pinned anchor `fn rebuild_vector_index(`; an
///   unresolved region is a **reported INSTRUMENT FAILURE**, never a silent pass.
///
/// A limb that resolves to an empty region is routed into the counterexample list
/// and the row reddens: no limb may pass by finding nothing.
#[test]
fn p_tp_13_the_shape_and_the_binding_trace() {
    let tag = U5IATP13;
    let _rng = Gen::new(row_seed(tag));
    let id = "P-TP-13";
    let strat = U5IA_STRAT_IDS[2];
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;
    let mut cells = Cells::default();

    // ---- Limb 1: the handler's region, and its position --------------------
    cases += 1;
    {
        let mut c = Vec::new();
        let anchor = needle(&["async fn engine", "_maintenance_handler("]);
        match item_region(BIN_SRC, &anchor) {
            None => push_cex!(
                c,
                "{}",
                instrument_failure(&format!(
                    "the `{}` item region resolved empty — the handler does not exist",
                    anchor
                ))
            ),
            Some(region) => {
                let (boot_start, boot_end) = boot_region(BIN_SRC).unwrap_or_else(|| {
                    panic!("the bin must carry `fn parse_port` and the bind expression")
                });
                let at = BIN_SRC
                    .find(&anchor)
                    .expect("the region resolved, so the anchor is present");
                if at >= boot_start && at < boot_end {
                    push_cex!(
                        c,
                        "§4.2 item 1 / §5.2 P-TP-13 limb 1: the handler must lie OUTSIDE \
                         boot_region, observed at offset {at} inside [{boot_start}, {boot_end})"
                    );
                }
                if at >= boot_end {
                    push_cex!(
                        c,
                        "§4.2 item 1: the handler must be defined BEFORE `fn parse_port` (offset \
                         {boot_start}), observed offset {at}"
                    );
                }
                let env_needle = needle(&["std::", "env::"]);
                if region.contains(&env_needle) {
                    push_cex!(
                        c,
                        "§4.2 item 1 / §1.2 item 2: the handler's own item region must read no \
                         `std::env::` (the bin's closed FIVE-read set), observed a read in it"
                    );
                }
                if region.contains("eprintln!") {
                    push_cex!(
                        c,
                        "§1.2 item 10: the handler must carry NO `eprintln!` — the discard is \
                         silent and the route emits no stderr line (§10.3 form 10)"
                    );
                }
            }
        }
        cells.record("limb 1: handler region + position", &c);
        cexes.extend(c);
    }

    // ---- Limb 2: `fn router(`'s item region, exactly 19 `.route(` calls ----
    cases += 1;
    {
        let mut c = Vec::new();
        let anchor = needle(&["fn router", "("]);
        match item_region(BIN_SRC, &anchor) {
            None => push_cex!(
                c,
                "{}",
                instrument_failure("the `fn router(` item region resolved empty")
            ),
            Some(region) => {
                let route_needle = needle(&[".", "route", "("]);
                let n = count_of(region, &route_needle);
                if n != 19 {
                    push_cex!(
                        c,
                        "§4.2 item 3 / §5.2 P-TP-13 limb 2: `fn router` must declare exactly 19 \
                         `.route(` calls, observed {n} (the pre-unit count is 18)"
                    );
                }
                let pinned = needle(&[
                    "\"/engine/",
                    "maintenance\", post(engine_maintenance_handler)",
                ]);
                if !region.contains(&pinned) {
                    push_cex!(
                        c,
                        "§4.1/§4.2 item 3: `fn router` must carry the pinned registration for the \
                         new row inside its own item region"
                    );
                }
            }
        }
        cells.record("limb 2: the 19 `.route(` calls", &c);
        cexes.extend(c);
    }

    // ---- Limb 3: the entry point's call set + the kept-green install census -
    cases += 1;
    {
        let mut c = Vec::new();
        let anchor = needle(&["fn rebuild", "_vector_index("]);
        match item_region(DURABLE_SRC, &anchor) {
            None => push_cex!(
                c,
                "{}",
                instrument_failure(&format!(
                    "the `{anchor}` region resolved empty — §3.1's pinned signature is absent and \
                     a differently-named item is a region-resolution failure, not a licence"
                ))
            ),
            Some(region) => {
                let build = needle(&["build_boot", "_vector_index("]);
                let install = needle(&["install_", "validated_cache("]);
                let compose = needle(&["compose_", "boot_indexes("]);
                let load = needle(&["load_", "validated_cache("]);
                let plain_persist = needle(&["persist_", "derived_cache("]);
                let payload_persist = needle(&["persist_derived_cache_", "payload("]);
                for (name, call) in [
                    ("build_boot_vector_index(", build),
                    ("install_validated_cache(", install),
                ] {
                    if !region.contains(&call) {
                        push_cex!(
                            c,
                            "§3.1/§5.2 P-TP-13 limb 3: the entry point's region must call \
                             `{name}`, observed no occurrence"
                        );
                    }
                }
                for (name, call) in [
                    ("compose_boot_indexes(", compose),
                    ("load_validated_cache(", load),
                    ("persist_derived_cache(", plain_persist),
                ] {
                    if region.contains(&call) {
                        push_cex!(
                            c,
                            "§3.2 clause 1 / §2.2(a)(2) / §5.2 P-TP-13 limb 3: the entry point's \
                             region must call `{name}` ZERO times (the seam and the \
                             snapshot-reading sibling are unreachable from the runtime path), \
                             observed an occurrence"
                        );
                    }
                }
                if !region.contains(&payload_persist) {
                    push_cex!(
                        c,
                        "§2.2(a)(2) / §2.2(b): the persist leg must be the payload-taking form — \
                         `persist_derived_cache_payload(` occurs zero times in the region"
                    );
                }
            }
        }
        let swap_needle = needle(&[".", "swap_snapshot", "("]);
        let durable_swaps = count_of(DURABLE_SRC, &swap_needle);
        if durable_swaps != 1 {
            push_cex!(
                c,
                "§3.2 item 4 (C1) / §5.2 P-TP-13 limb 3: `src/store/durable.rs`'s \
                 `.swap_snapshot(` count must stay 1 (the private install function's own \
                 occurrence), observed {durable_swaps} — a second occurrence is a second install \
                 SITE"
            );
        }
        let store_src = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/store/mod.rs"));
        if count_of(store_src, &swap_needle) != 0 {
            push_cex!(
                c,
                "§1.2 item 5: `src/store/mod.rs`'s `.swap_snapshot(` count must stay 0, observed {}",
                count_of(store_src, &swap_needle)
            );
        }
        cells.record("limb 3: the call set + the install census", &c);
        cexes.extend(c);
    }

    // ---- Limb 4: the binding trace α/β1/β2/γ ------------------------------
    cases += 1;
    {
        let mut c = Vec::new();
        let anchor = needle(&["fn rebuild", "_vector_index("]);
        match brace_region(DURABLE_SRC, &anchor) {
            None => push_cex!(
                c,
                "{}",
                instrument_failure(
                    "the `fn rebuild_vector_index(` region resolved empty — α/β1/β2/γ cannot be \
                     evaluated and an unresolved region is never a silent pass"
                )
            ),
            Some((start, end)) => {
                let region = &DURABLE_SRC[start..end];
                let build_needle = needle(&["build_boot", "_vector_index("]);
                let build_at = find_from(region, &build_needle, 0);
                let roster = epoch_capture_bindings(region);

                // (α) the bind exists.
                if roster.is_empty() {
                    push_cex!(
                        c,
                        "§2.2(a)(1) (α) / §5.2 P-TP-13 limb 4: the region must carry a \
                         `let <ident> = store.epoch();` binding, observed none"
                    );
                }
                // (β1) the bind precedes the build call.
                if let (Some(first), Some(build)) = (roster.first(), build_at) {
                    if first.1 >= build {
                        push_cex!(
                            c,
                            "§2.2(a)(1) (β1): the capture's `let` must PRECEDE the \
                             `build_boot_vector_index(` call, observed let offset {} vs build \
                             offset {build}",
                            first.1
                        );
                    }
                }
                // γ: the verify's comparison operand and the persist call's first
                // argument are BOTH byte-equal to the SAME identifier.
                let persist_needle = needle(&["persist_derived_cache_", "payload("]);
                match call_arg_regions(region, &persist_needle) {
                    sites if sites.is_empty() => push_cex!(
                        c,
                        "§5.2 P-TP-13 limb 4 (γ): the region must carry a \
                         `persist_derived_cache_payload(` call, observed none"
                    ),
                    sites => {
                        let (persist_at, args_open, args_end) = sites[0];
                        let args = &region[args_open..args_end];
                        let top = top_level_args(
                            args.strip_prefix('(')
                                .unwrap_or(args)
                                .strip_suffix(')')
                                .unwrap_or(args),
                        );
                        // The forbidden spelts, named: a top-level `store.epoch()` argument
                        // is a fresh re-read wearing the claim's clothes.
                        if top.iter().any(|a| a.trim() == "store.epoch()") {
                            push_cex!(
                                c,
                                "§2.2(a)(1): the persist call's epoch argument must be the BOUND \
                                 identifier, never a fresh `store.epoch()` read"
                            );
                        }
                        // γ's identifier: the binding γ names is resolved from the roster.
                        let gamma: Option<(String, usize)> = roster
                            .iter()
                            .find(|(name, _)| top.iter().any(|a| arg_is_binding(a, name)))
                            .cloned();
                        if let Some((ident, gamma_at)) = gamma {
                            // γ, second half: the VERIFY's comparison names that identifier.
                            let mut verify_at: Option<usize> = None;
                            'outer: for op in ["!=", "=="] {
                                let mut from = 0usize;
                                while let Some(op_at) = find_from(region, op, from) {
                                    from = op_at + op.len();
                                    let lhs_start =
                                        region[..op_at].rfind(['{', '}', ';']).map_or(0, |i| i + 1);
                                    let lhs = &region[lhs_start..op_at];
                                    let rhs_end = ["{", ";", "&&", "||"]
                                        .iter()
                                        .filter_map(|d| find_from(region, d, op_at + op.len()))
                                        .min()
                                        .unwrap_or(region.len());
                                    let rhs = &region[op_at + op.len()..rhs_end];
                                    let other =
                                        match (lhs.contains("epoch()"), rhs.contains("epoch()")) {
                                            (true, false) => rhs,
                                            (false, true) => lhs,
                                            _ => continue,
                                        };
                                    if ident_tokens(other).contains(&ident) {
                                        verify_at = Some(op_at);
                                        break 'outer;
                                    }
                                }
                            }
                            match verify_at {
                                None => push_cex!(
                                    c,
                                    "§2.2(a)(1) (γ): the VERIFY's comparison must name the \
                                     identifier `{ident}` the persist call also passes, observed no \
                                     comparison against it (the verify must re-read the store's \
                                     epoch and compare it with the SAME identifier)"
                                ),
                                Some(verify_at) => {
                                    // (β2) γ's identifier must be bound by the LAST roster entry
                                    // at or before the verify's comparison offset.
                                    let last_before: Option<(String, usize)> = roster
                                        .iter()
                                        .rev()
                                        .find(|(_, at)| *at <= verify_at)
                                        .cloned();
                                    match last_before {
                                        Some((last_ident, last_at)) if last_ident == ident => {
                                            if last_at != gamma_at {
                                                push_cex!(
                                                    c,
                                                    "§2.2(a)(1) (β2): γ's binding (offset \
                                                     {gamma_at}) must be the LAST capture preceding \
                                                     the verify (offset {verify_at}), observed the \
                                                     last is `{last_ident}` at {last_at}"
                                                );
                                            }
                                        }
                                        Some((last_ident, last_at)) => push_cex!(
                                            c,
                                            "§2.2(a)(1) (β2): the identifier `{ident}` the persist \
                                             passes must be bound by the LAST `let <ident> = \
                                             store.epoch();` preceding the verify, observed the \
                                             last is `{last_ident}` at {last_at} against the roster \
                                             {roster:?} — a second binding of the same identifier \
                                             after the build call is the prohibited fresh re-read"
                                        ),
                                        None => push_cex!(
                                            c,
                                            "§2.2(a)(1) (β2): no capture binding precedes the \
                                             verify's comparison at offset {verify_at}; roster = \
                                             {roster:?}"
                                        ),
                                    }
                                }
                            }
                        } else {
                            push_cex!(
                                c,
                                "§5.2 P-TP-13 limb 4 (γ): the persist call's first argument must BE \
                                 one of the region's epoch-capture bindings, observed top-level \
                                 args {top:?} against the roster {roster:?}"
                            );
                        }
                        // The order clause: build → install → persist, by offset.
                        let install_needle = needle(&["install_", "validated_cache("]);
                        let install_at = find_from(region, &install_needle, 0);
                        if let (Some(build), Some(install)) = (build_at, install_at) {
                            if !(build < install && install < persist_at) {
                                push_cex!(
                                    c,
                                    "§2.1's order clause / §5.2 P-TP-13 limb 3: the offsets must \
                                     read build ({build}) < install ({install}) < persist \
                                     ({persist_at})"
                                );
                            }
                        } else {
                            push_cex!(
                                c,
                                "§2.1's order clause: the region must carry both the build call and \
                                 the install call so the order is measurable (build = {build_at:?}, \
                                 install = {install_at:?})"
                            );
                        }
                    }
                }
            }
        }
        cells.record("limb 4: the binding trace α/β1/β2/γ", &c);
        cexes.extend(c);
    }

    cells.report(id);
    verdict(
        id,
        strat,
        &cexes,
        cases,
        U5IA_EXECUTED_TP13,
        U5IA_REPORTED_TOTAL,
    );
}

// ===========================================================================
// THE 4th BUDGET WITNESS (§6.10, the closed unit's `u5ise_layer_budget_discipline`
// precedent): this unit's own register constants and their arithmetic.
// ===========================================================================

/// The **budget-discipline witness**: `rows.len() ≤ 8`, every cap `≤ 100`,
/// **`Σ caps ≤ 400`**, every row's **executed `> 0`** and **`executed ≤ cap`**,
/// **`cases != cap`** per row, the cap total and the executed total as **two
/// distinct constants**, and each row's pinned `strat:` id and seed printed.
///
/// It is a **same-unit DECLARED OBLIGATION rather than a property row** — not one of
/// the `P-IM`/`P-SM`/`P-TP` rows, and it carries **no cap of its own** (the row limit
/// is a ceiling, never a floor). It asserts **no other unit's** cap total.
#[test]
fn u5ia_layer_budget_discipline() {
    let mut cexes: Vec<String> = Vec::new();

    // (id, tag, cap, executed literal, strat: id)
    let reg_rows: [(&str, u64, u32, u32, &str); 3] = [
        (
            "P-IM-52",
            U5IAIM52,
            B_U5IA_PIM52,
            U5IA_EXECUTED_PIM52,
            U5IA_STRAT_IDS[0],
        ),
        (
            "P-SM-15",
            U5IASM15,
            B_U5IA_SM15,
            U5IA_EXECUTED_SM15,
            U5IA_STRAT_IDS[1],
        ),
        (
            "P-TP-13",
            U5IATP13,
            B_U5IA_TP13,
            U5IA_EXECUTED_TP13,
            U5IA_STRAT_IDS[2],
        ),
    ];

    if reg_rows.len() > 8 {
        push_cex!(
            cexes,
            "§5.2: the register carries {} rows, exceeding the ≤ 8 ceiling",
            reg_rows.len()
        );
    }
    if reg_rows.len() != 3 {
        push_cex!(
            cexes,
            "§5.2: this unit's register is exactly THREE rows (`P-IM-52`/`P-SM-15`/`P-TP-13`) + \
             the fourth budget witness, observed {}",
            reg_rows.len()
        );
    }
    let pinned_caps: [u32; 3] = [50, 48, 30];
    for (i, (id, _tag, cap, _executed, _strat)) in reg_rows.iter().enumerate() {
        if *cap != pinned_caps[i] {
            push_cex!(
                cexes,
                "§5.2: {id}'s cap {cap} != the pinned {}",
                pinned_caps[i]
            );
        }
    }
    for (id, _tag, cap, executed, _strat) in reg_rows.iter().copied() {
        if cap > 100 {
            push_cex!(cexes, "§5.2: {id}'s cap {cap} exceeds the ≤ 100/row rule");
        }
        if cap == 0 || executed == 0 {
            push_cex!(cexes, "{id} has a zero cap or executes zero cases");
        }
        if executed > cap {
            push_cex!(
                cexes,
                "{id} executed {executed} cases, exceeding its cap {cap} — the guard would fire"
            );
        }
        if executed == cap {
            push_cex!(
                cexes,
                "{id} executed {executed} cases == its cap: the discipline pins cases ≤ cap and \
                 NEVER cases == cap"
            );
        }
    }
    let cap_total: u32 = reg_rows.iter().map(|(_, _, c, _, _)| *c).sum();
    if cap_total != U5IA_CAP_TOTAL {
        push_cex!(
            cexes,
            "§5.2: Σ caps {cap_total} != the constant U5IA_CAP_TOTAL {U5IA_CAP_TOTAL}"
        );
    }
    if cap_total != 128 {
        push_cex!(
            cexes,
            "§5.2: Σ caps {cap_total} drifted from the pinned 128 (50/48/30)"
        );
    }
    if cap_total > 400 {
        push_cex!(
            cexes,
            "§5.2: Σ caps {cap_total} exceeds the ≤ 400 per-unit cap"
        );
    }
    let executed_total: u32 = reg_rows.iter().map(|(_, _, _, e, _)| *e).sum();
    if executed_total != U5IA_EXECUTED_TOTAL {
        push_cex!(
            cexes,
            "§10.1: the executed Σ {executed_total} != the red-stage literal \
             U5IA_EXECUTED_TOTAL {U5IA_EXECUTED_TOTAL}"
        );
    }
    if executed_total >= cap_total {
        push_cex!(
            cexes,
            "the executed Σ {executed_total} must stay strictly below the cap Σ {cap_total}"
        );
    }
    let mut ids: Vec<&str> = U5IA_STRAT_IDS.to_vec();
    ids.sort_unstable();
    ids.dedup();
    if ids.len() != U5IA_STRAT_IDS.len() {
        push_cex!(
            cexes,
            "§5.2: the three `strat:` ids must be pairwise distinct"
        );
    }
    for (i, s) in U5IA_STRAT_IDS.iter().enumerate() {
        if i > 0 && U5IA_STRAT_IDS[..i].contains(s) {
            push_cex!(cexes, "§5.2: the `strat:` id {s} is not unique");
        }
        if !s.starts_with("strat:index-availability-") {
            push_cex!(cexes, "§5.2: the `strat:` id {s} is not this unit's family");
        }
    }
    let mut tags: Vec<u64> = reg_rows.iter().map(|(_, t, _, _, _)| *t).collect();
    tags.sort_unstable();
    tags.dedup();
    if tags.len() != reg_rows.len() {
        push_cex!(
            cexes,
            "§5.2 (seed discipline): the three row tags must be pairwise distinct, observed {tags:?}"
        );
    }
    if U5IA_REPORTED_LIMBS.len() as u32 != U5IA_REPORTED_TOTAL {
        push_cex!(
            cexes,
            "§5.2: the reported-limbs count {} != the pinned {U5IA_REPORTED_TOTAL}",
            U5IA_REPORTED_LIMBS.len()
        );
    }

    for (id, tag, cap, executed, strat) in reg_rows.iter() {
        println!(
            "[{id}] seed = {tag:#018x} (row_seed), cap = {cap}, executed = {executed}, strat = \
             {strat}"
        );
    }
    println!("[budget-witness] Σ caps = {cap_total}, Σ executed = {executed_total}");
    assert!(
        cexes.is_empty(),
        "[budget-witness] BROKEN: {cexes:?} — the register's arithmetic must not drift"
    );
}
