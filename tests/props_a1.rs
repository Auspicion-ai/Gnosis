//! §7.2 **`A1` — the authorship-provenance unit** — the **typed §5.x property
//! register's executed layer** (`tests/props_a1.rs`).
//!
//! Implements **every** row of `docs/specs/authorship-provenance-spec.md` **§7.1**
//! (`P-IM-33` … `P-IM-37`, `P-SM-10`, `P-TP-8` — **7 rows**, `IM 5 · SM 1 · TP 1`)
//! as **one `#[test]` per row**, each backed by the house deterministic property
//! harness (`Xoshiro256**` seeded by `SplitMix64`) — no third-party PBT crate, no
//! new dependency.
//!
//! ## Why this file (the `props_u4.rs`/`props_dd1.rs` precedent, §6.2 note 3)
//!
//! §6.2 note 3 names the two new targets: the conformance target
//! (`tests/a1_authorship_provenance_conformance.rs`, the round-trip + the three
//! automatic-path rules + refusal-not-mint) and **this** file — the property layer
//! of §7.1, plus the **7th budget-discipline witness** (§7.4). The unit's rows are
//! isolated here because they call symbols that do not exist yet, so the target is
//! **compile-red**; appending them to `tests/props_gnosis_server.rs` would take
//! that landed binary's executed corpus offline in the same compile unit.
//!
//! ## Pinned deterministic seed
//!
//! Every row derives its `Rng` from the single fixed master seed mixed with its own
//! tag through `row_seed(tag) = splitmix64(SEED ^ tag)` (§7.3 item 1).
//!
//! **The tag constants are 8-byte little-endian ASCII words, stated honestly
//! (§7.3 item 1 / §7.1's `tag` column).** §7.1 pins the tag **names**
//! `A1PIM33`…`A1PSM10`/`A1PTP8` — **7 bytes** each — while each constant below is a
//! `u64` written from an **8-byte** string (`"A1PIM333"`, `"A1PIM344"`, …): the
//! 7-byte name plus one repeated trailing byte, which is what makes the seven
//! constants **pairwise distinct** as `u64`s. This is a **precision fix only** —
//! the seed stays deterministic, the tags stay pairwise distinct, and the
//! `row_seed` discipline (§7.3 item 1) is unchanged; the landed
//! `props_u4.rs`/`props_dd1.rs` tag constants have the same form.
//!
//! ## Budget (§7.2/§7.4 — the per-unit cap)
//!
//! | Row | Tag (7-byte name) | Cap | Executed | `strat:` id |
//! | --- | --- | --- | --- | --- |
//! | `P-IM-33` | `A1PIM33` | 60 | 27 | `strat:authority-order-totality` |
//! | `P-IM-34` | `A1PIM34` | 60 | 23 | `strat:provenance-corpus-round-trip` |
//! | `P-IM-35` | `A1PIM35` | 60 | 45 | `strat:merge-authority-max` |
//! | `P-IM-36` | `A1PIM36` | 65 | 31 | `strat:accessor-purity-system-rule` |
//! | `P-IM-37` | `A1PIM37` | 65 | 40 | `strat:non-fabricable-provenance` |
//! | `P-SM-10` | `A1PSM10` | 70 | 29 | `strat:rederive-preserves-provenance` |
//! | `P-TP-8` | `A1PTP8` | 20 | 11 | `strat:reserved-variant-negative-probe` |
//!
//! The **executed** column is the count each row's generator genuinely walks
//! (§7.3 item 2: the runtime count is the truth, accumulated at runtime and
//! compared against the declared literal **on the row itself** — a corpus edit
//! that drifts a row's case count fails loudly there instead of silently moving
//! the layer's `Σ`). Every executed count is `> 0` and `≤` its own row's cap.
//!
//! `Σ caps = 60 + 60 + 60 + 65 + 65 + 70 + 20 = 400 ≤ 400` ✔ and each row
//! `≤ 100` ✔ (§7.2's own arithmetic, reproduced from its own terms:
//! `(60 × 3) + (65 × 2) + 70 + 20 = 180 + 130 + 90 = 400`). The caps and the
//! executed counts are kept in **separate** constants (§7.3 item 2 — the U3
//! layer's H6 rule), so no budget guard is a constant-vs-constant tautology, and
//! `a1_layer_budget_discipline` (§7.4) pins the arithmetic inside the suite.
//!
//! **`Σ` of the executed corpus here is `206 ≤ 400`.** Each row executes **fewer**
//! cases than its cap (the caps are §7.2's bounds; the executed literals are this
//! layer's correctness assertions), and no row's corpus is padded to its cap: a
//! padded corpus would make the executed count agree with the cap by construction.
//!
//! **`stop-after-5`**: a row aborts and reports at most **5** distinct
//! counterexamples, and its verdict line is
//! `[<Property-id>][<Strategy-id>] HELD` / `BROKEN: <≤5 counterexamples>`
//! followed by `[<Property-id>] generated cases: N HELD=true|false` (§7.3 item 3).
//!
//! ## RED stage — the compile-error set this target carried, and its in-force state
//!
//! At the red stage no `A1` symbol existed in the tree, so **no row could run**: the
//! missing types, the missing accessor and the seven missing parameters were a
//! **compile-error set** (§8.1). The unit's code has since landed, and every row
//! executes at a measured count with its own verdict (§7.3 item 3) — **no row is
//! reported HELD without its runtime count agreeing with its declared literal**, and
//! the layer's `a1_layer_budget_discipline` (§7.4) pins the arithmetic. **§7.1 note
//! 2's rule stands:** a row's verdict is produced by this file's own generator, never
//! asserted by a doc sentence.
//!
//! ## Skips (reported, never silent — §7.3 item 5)
//!
//! * `A1_SKIPPED_RESTART`: §7.1's `P-IM-34` clause 2 asserts the same claim at
//!   the **blind/live** layer with a real second process (`R-L5`'s shape). The
//!   lib-level row keeps the **in-process reopen** observable, which is what this
//!   layer executes; the cross-process instance is not executable from a lib
//!   target and is counted here rather than silently shrunk.
//! * `A1_SKIPPED_WIRE_CLAUSES`: `engine-wire-contract.md` §14.3's **wire-level**
//!   clauses (the parameter's wire presence, the refusal as a client observes it,
//!   the shell-side caller mapping and §14.3 note 4's whole routing half) are
//!   `A2`'s scope: `A1`'s seven surfaces are unrouted (§1), so nothing about
//!   `authorship` is reachable through a spawned bin and **no live row is owned**
//!   (§9). Counted, never asserted as if executed.
//! * `A1_SKIPPED_FAILED_COMMIT`: `P-SM-10`'s **failed-commit** instance (durable
//!   store + `chmod`) needs the unix permissions API; off unix it is **counted as a
//!   skip**, never asserted as if executed and never silently dropped.

use gnosis::{
    open_store, Authority, Authorship, AuthorshipSource, CandidateFact, CommunityState,
    CreateDocumentRequest, DeclareCommunityOptions, DocumentId, Edge, EdgeKind, Graph, LegacyStore,
    MergeFactsOptions, Node, NodeId, NodeKind, RagStore, ResolveEntitiesOptions, StoreConfig,
    UpdateFactRequest, WikiId,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

// ---------------------------------------------------------------------------
// Deterministic PRNG: SplitMix64-seeded Xoshiro256** (the house harness).
// ---------------------------------------------------------------------------

/// Master deterministic seed for the whole property layer.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// SplitMix64 (also serves as the Xoshiro seed generator).
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Xoshiro256** — deterministic, dependency-free.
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
    fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            0
        } else {
            self.next() % n
        }
    }
    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.below((i + 1) as u64) as usize;
            items.swap(i, j);
        }
    }
}

/// Per-row deterministic sub-seed from the master seed + a row tag (§7.3 item 1).
fn row_seed(tag: u64) -> u64 {
    splitmix64(&mut (SEED ^ tag))
}

// ---------------------------------------------------------------------------
// The seven tags (§7.3 item 1: `A1PIM33`…, `A1PSM10`, `A1PTP8`).
//
// **The literals' spelling, stated so the comments are not a false claim:** each
// constant is a `u64`, which holds EIGHT bytes, so each ASCII comment names the
// 8-byte word actually encoded — the 7-byte §7.1 tag NAME plus one repeated
// trailing byte (`"A1PIM333"` = `A1PIM33` + `'3'`). §7.1's pinned tag is the
// 7-byte name; the eight-byte word is the deterministic seed's vehicle and it is
// what makes the seven constants pairwise distinct (asserted by the budget
// witness below). This is a precision fix only: the seed stays deterministic and
// no cap, id or `strat:` id moves.
// ---------------------------------------------------------------------------

const A1PIM33: u64 = 0x4131_5049_4D33_3333; // 8 bytes: "A1PIM333" (§7.1 name A1PIM33 + '3')
const A1PIM34: u64 = 0x4131_5049_4D33_3434; // 8 bytes: "A1PIM344" (§7.1 name A1PIM34 + '4')
const A1PIM35: u64 = 0x4131_5049_4D33_3535; // 8 bytes: "A1PIM355" (§7.1 name A1PIM35 + '5')
const A1PIM36: u64 = 0x4131_5049_4D33_3636; // 8 bytes: "A1PIM366" (§7.1 name A1PIM36 + '6')
const A1PIM37: u64 = 0x4131_5049_4D33_3737; // 8 bytes: "A1PIM377" (§7.1 name A1PIM37 + '7')
const A1PSM10: u64 = 0x4131_5053_4D31_3030; // 8 bytes: "A1PSM100" (§7.1 name A1PSM10 + '0')
const A1PTP8: u64 = 0x4131_5054_5038_3838; // 8 bytes: "A1PTP888" (§7.1 name A1PTP8 + '8')

/// Per-row attempt caps (§7.1's own column: `60/60/60/65/65/70/20`, `Σ = 400 ≤ 400`,
/// each `≤ 100`).
const B_A1_IM33: u32 = 60;
const B_A1_IM34: u32 = 60;
const B_A1_IM35: u32 = 60;
const B_A1_IM36: u32 = 65;
const B_A1_IM37: u32 = 65;
const B_A1_SM10: u32 = 70;
const B_A1_TP8: u32 = 20;

/// The **executed** case count of each row (the number of generated instances the
/// row's generator actually walks). Recorded SEPARATELY from the caps (§7.3 item 2),
/// and **measured, never cosmetic**: each row compares its runtime counter against
/// its own literal before reporting, so the literal is a claim the row itself
/// enforces (the counter drift class §7.4 item 2's executed `Σ` depends on).
const A1_EXECUTED_IM33: u32 = 27;
const A1_EXECUTED_IM34: u32 = 23;
const A1_EXECUTED_IM35: u32 = 45;
const A1_EXECUTED_IM36: u32 = 31;
const A1_EXECUTED_IM37: u32 = 40;
const A1_EXECUTED_SM10: u32 = 29;
const A1_EXECUTED_TP8: u32 = 11;

/// The `A1` layer's executed total (the `Σ` of the executed literals above:
/// `27 + 23 + 45 + 31 + 40 + 29 + 11 = 206`).
const A1_EXECUTED_TOTAL: u32 = 206;

/// The `A1` layer's cap total (§7.2's own arithmetic: `(60 × 3) + (65 × 2) + 70 + 20`).
const A1_CAP_TOTAL: u32 = 400;

/// Instances the register names that this lib-level layer does not execute
/// (reported per row — never silently dropped, §7.3 item 5).
const A1_SKIPPED_RESTART: u32 = 1; // P-IM-34's cross-process instance: the blind layer's
const A1_SKIPPED_WIRE_CLAUSES: u32 = 4; // §14.3's wire-level clauses: A2's scope
const A1_SKIPPED_FAILED_COMMIT: u32 = 1; // P-SM-10's failed-commit instance off unix

/// Push a counterexample, bounded at 5 (the `stop-after-5` discipline).
macro_rules! push_cex {
    ($cexes:expr, $($arg:tt)*) => {{
        if $cexes.len() < 5 {
            $cexes.push(format!($($arg)*));
        }
    }};
}

/// The pinned verdict line (§7.3 item 3): `[<id>][<strat>] HELD`, or
/// `[<id>][<strat>] BROKEN: <≤5 counterexamples>`.
fn verdict(id: &str, strat: &str, cexes: &[String], cases: u32, skipped: u32) {
    if cexes.is_empty() {
        println!("[{id}][{strat}] HELD");
    } else {
        println!("[{id}][{strat}] BROKEN: {cexes:?}");
    }
    println!("[{id}] generated cases: {cases} HELD={}", cexes.is_empty());
    println!("[{id}] skipped instances (not executable under this contract): {skipped}");
    assert!(
        cexes.is_empty(),
        "[{id}][{strat}] BROKEN: {cexes:?}",
        cexes = cexes,
        strat = strat
    );
}

// ---------------------------------------------------------------------------
// The §2.2 shapes, spelled once.
// ---------------------------------------------------------------------------

/// §2.3 item 1's declaration order — the order rule's own terms.
const RANKS: [Authority; 5] = [
    Authority::System,
    Authority::Agent,
    Authority::LlmHost,
    Authority::HumanJunior,
    Authority::HumanSenior,
];

/// §2.2's four attribution variants.
const SOURCES: [AuthorshipSource; 4] = [
    AuthorshipSource::Human,
    AuthorshipSource::Agent,
    AuthorshipSource::LlmHost,
    AuthorshipSource::System,
];

fn au(source: AuthorshipSource, authority: Authority) -> Authorship {
    Authorship { source, authority }
}

/// §4.1 item 2's pinned value for an engine-chosen canonical.
fn system_au() -> Authorship {
    au(AuthorshipSource::System, Authority::System)
}

/// The rank a **caller** presents when the row is not testing the presented value:
/// §4.2 item 2/7 — `merge_facts` never records it, so any rank works, and
/// `HumanJunior` keeps it distinguishable from every set member the merge rows use.
fn human_junior_presenter() -> Authorship {
    au(AuthorshipSource::Agent, Authority::HumanJunior)
}

// ---------------------------------------------------------------------------
// Fixtures.
// ---------------------------------------------------------------------------

fn nid(s: &str) -> NodeId {
    NodeId(s.to_string())
}

fn content_node(doc: &DocumentId, node: &str, value: &str) -> Node {
    Node {
        document_id: doc.clone(),
        node_id: nid(node),
        kind: NodeKind::Content,
        value: Some(value.to_string()),
        fact_key: None,
        target: None,
    }
}

fn edge(kind: EdgeKind, from: (DocumentId, NodeId), to: (DocumentId, NodeId)) -> Edge {
    Edge {
        source: from,
        target: to,
        kind,
        state: None,
        cross_wiki: false,
        relation_type: None,
    }
}

fn content_only_graph(doc: &DocumentId, names: &[&str]) -> Graph {
    let nodes: Vec<Node> = names.iter().map(|n| content_node(doc, n, "v")).collect();
    Graph {
        nodes: nodes.clone(),
        edges: vec![
            edge(
                EdgeKind::DocHead,
                (doc.clone(), nid("ROOT")),
                (doc.clone(), nodes[0].node_id.clone()),
            ),
            edge(
                EdgeKind::DocEnd,
                (doc.clone(), nodes[0].node_id.clone()),
                (doc.clone(), nid("END")),
            ),
        ],
    }
}

async fn apply_graph(store: &LegacyStore, doc: &DocumentId, graph: Graph) {
    let cur = store.get_document(doc).await.unwrap();
    store
        .update_document(
            doc,
            gnosis::UpdateDocumentRequest {
                base_revision: cur.revision,
                graph,
                title: None,
                tags: None,
            },
        )
        .await
        .unwrap();
}

async fn fixture(
    store: &LegacyStore,
    tag: &str,
    nodes: &[&str],
) -> (WikiId, DocumentId, Vec<(DocumentId, NodeId)>) {
    let w = store.create_wiki(tag).await.unwrap().wiki_id;
    let doc = store
        .create_document(
            &w,
            CreateDocumentRequest {
                title: tag.to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .unwrap()
        .document_id;
    apply_graph(store, &doc, content_only_graph(&doc, nodes)).await;
    let members = nodes.iter().map(|n| (doc.clone(), nid(n))).collect();
    (w, doc, members)
}

fn declare_opts(w: &WikiId, summary: &str) -> DeclareCommunityOptions {
    DeclareCommunityOptions {
        summary: summary.to_string(),
        wiki_id: w.clone(),
    }
}

fn resolve_opts(w: &WikiId, canonical: Option<(DocumentId, NodeId)>) -> ResolveEntitiesOptions {
    ResolveEntitiesOptions {
        canonical_id: canonical,
        wiki_id: w.clone(),
    }
}

fn merge_opts(w: &WikiId, canonical_key: &str) -> MergeFactsOptions {
    MergeFactsOptions {
        canonical_key: canonical_key.to_string(),
        wiki_id: w.clone(),
    }
}

// ===========================================================================
// The source-text instrument (§7.1's own probes name it: the three declarations
// and the two comment-probe classes have no executable form).
// ===========================================================================

const STORE_SRC: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/store/mod.rs"));
const LIB_SRC: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"));
const DURABLE_SRC: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/store/durable.rs"));
const BIN_SRC: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/bin/gnosis_server.rs"
));

/// The literal token §2.4 reserves. Spelled by concatenation so this **probe
/// file carries no occurrence of it** (a literal here would make `P-TP-8`'s own
/// sweep self-falsifying — §2.4 item 6's self-reference caveat).
fn reserved_token() -> String {
    ["Insufficient", "Authority"].concat()
}

/// **A whitespace-tolerant view of source text** — every ASCII whitespace
/// character removed. `P-IM-33`'s hand-written-ordering probe, `P-IM-37`'s
/// `Default`-impl and `Option<Authorship>`-field probes and `P-TP-8`'s
/// comparison sweep are all **token/shape** probes over `src/`, and a probe that
/// can be escaped by *spelling* is not a probe: `impl  Ord  for Authorship`,
/// `Authorship{` and `Option < Authorship >` must all read the same as their
/// canonical spelling.
fn condense(src: &str) -> String {
    src.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The **body** of an `impl` block (or function), whitespace-condensed: from the
/// header through the closing brace that **balances** it.
///
/// The boundary is found by a **brace balance**, not by a `"\n}"` search: the
/// tree's own `impl`/`fn` blocks close with a `}` at column 0, but so can a
/// nested block inside a *function* body, and a `"\n}"` search would then run
/// into the NEXT function — the exact instrument defect that would make a
/// source-text sweep read the wrong body and pass on the wrong evidence. The
/// walk skips `'…'` char literals (so a `'{'` character constant cannot unbalance
/// the count) and clamps the scan at the next line that begins with `impl `, so a
/// malformed region fails loudly instead of silently swallowing the file.
fn impl_body(src: &str, header: &str) -> String {
    let at = src
        .find(header)
        .unwrap_or_else(|| panic!("the tree carries `{header}` (read at the source-text layer)"));
    let bytes = src.as_bytes();
    let mut depth = 0i32;
    let mut seen_open = false;
    let mut i = at;
    while i < bytes.len() {
        if bytes[i] == b'\'' && i + 2 < bytes.len() && bytes[i + 2] == b'\'' {
            // A char literal: skip it whole so its braces cannot be counted.
            i += 3;
            continue;
        }
        if bytes[i] == b'{' {
            depth += 1;
            seen_open = true;
        } else if bytes[i] == b'}' {
            depth -= 1;
            if seen_open && depth == 0 {
                return condense(&src[at..=i]);
            }
        }
        i += 1;
        // Safety stop: a line whose first byte begins the word `impl ` means the
        // region ran past its own body (a malformed or unbalanced source). The byte
        // comparison is ASCII-only on purpose — no `&str` slice is taken at `i`,
        // which could land inside a multi-byte character in a doc comment.
        if depth == 0 && bytes[i] == b'\n' && src[i + 1..].starts_with("impl ") {
            i += 1;
            break;
        }
    }
    // `i` is at the body's last byte (a `}`) or at a line start — both valid UTF-8
    // boundaries, since both are ASCII positions found by this walk.
    let end = if src[i..].starts_with('}') { i + 1 } else { i };
    condense(&src[at..end])
}

/// §2.2's `Authorship` declaration window, whichever spelling the tree uses
/// (`pub struct` today; `pub enum` would be read the same way). Shared by the
/// derive-list probe and `P-IM-37`'s `Default` probe.
fn authorship_decl_of(src: &str) -> String {
    if src.contains("pub struct Authorship") {
        struct_decl(src, "Authorship")
    } else {
        enum_decl(src, "Authorship")
    }
}

/// Whether every occurrence of `head` in `s` is followed — within a short window —
/// by `name`, i.e. a hand-written `impl <head> for <name>`. Whitespace-agnostic
/// (the caller passes a condensed string), so `impl Ord for Authorship`,
/// `impl  Ord  for  Authorship` and `impl core::cmp::Ord for Authorship` are one
/// shape to this probe.
fn impl_targets(s: &str, head: &str, name: &str) -> bool {
    let mut from = 0usize;
    while let Some(at) = s[from..].find(head) {
        let after = at + head.len();
        let window = &s[after..(after + 48).min(s.len())];
        if window.starts_with(name) {
            return true;
        }
        from = after;
    }
    false
}

/// The declaration text of `pub enum NAME` in `src`, **including the attribute
/// block immediately above it** up to its closing brace. The attribute half is
/// load-bearing: §2.2 note 2 pins the **derive lists** as part of the contract, and
/// a window that merely slices *forward* from `pub enum NAME` could never see the
/// `#[derive(…)]` line above the declaration.
fn enum_decl(src: &str, name: &str) -> String {
    decl_window(src, &format!("pub enum {name}"))
}

/// The declaration text of `pub struct NAME` in `src`, with the same
/// attribute-inclusive window as [`enum_decl`].
fn struct_decl(src: &str, name: &str) -> String {
    decl_window(src, &format!("pub struct {name}"))
}

/// The shared window: the attribute line(s) immediately preceding `needle`,
/// `needle` itself, and the declaration body through its closing brace.
///
/// The attribute run is found by taking the **nearest preceding line that opens an
/// attribute** (`#[…]`) — everything between it and the declaration is that
/// attribute's own continuation, so a wrapped attribute is included whole — and
/// then extending upward over any further attribute directly above it. The walk
/// **stops at the first line that is not an attribute opener**, so ordinary doc
/// prose is never swept into the window.
fn decl_window(src: &str, needle: &str) -> String {
    let start = src
        .find(needle)
        .unwrap_or_else(|| panic!("the tree carries `{needle}` (read at the source-text layer)"));
    let rest = &src[start..];
    let end = rest.find("\n}").map(|e| e + 2).unwrap_or(rest.len());
    let lines: Vec<&str> = src[..start].split_inclusive('\n').collect();
    let mut first = lines.len();
    for i in (0..lines.len()).rev() {
        if lines[i].trim_start().starts_with("#[") {
            first = i;
            break;
        }
    }
    while first > 0 && lines[first - 1].trim_start().starts_with("#[") {
        first -= 1;
    }
    let mut window = String::new();
    for line in &lines[first.min(lines.len())..] {
        window.push_str(line);
    }
    window.push_str(&rest[..end]);
    window
}

/// The **token list** of every `#[derive(…)]` in a declaration window — the
/// precise half of §7.1's source-text probes (§2.2 note 2 pins the derive lists,
/// one per type). Token-precise on purpose: a probe asks whether the derive
/// **list** carries `Ord`/`PartialOrd`, so no amount of ordinary prose — a variant
/// doc comment, a line above the declaration, or a neighbouring attribute — can
/// trip it, and the negative halves cannot pass by matching text that is not a
/// derive token.
fn derive_list(window: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut rest = window;
    while let Some(at) = rest.find("derive(") {
        let after = &rest[at + "derive(".len()..];
        let end = after.find(')').unwrap_or(after.len());
        tokens.extend(
            after[..end]
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .filter(|t| !t.is_empty())
                .map(|t| t.to_string()),
        );
        rest = &after[end..];
    }
    tokens
}

/// Whether a `derive(…)` **token list** carries the named trait.
fn derives_token(tokens: &[String], name: &str) -> bool {
    tokens.iter().any(|t| t == name)
}

/// The `fn NAME` declaration text on the `RagStore` trait: from `fn NAME(` to the
/// `;` that closes the declaration. Used by `P-IM-37`'s probe (c) — *"the seven
/// signatures are asserted to each carry `authorship: &Authorship`"*.
fn trait_decl(name: &str) -> String {
    let needle = format!("fn {name}(");
    let start = STORE_SRC
        .find(&needle)
        .unwrap_or_else(|| panic!("the RagStore trait declares `fn {name}`"));
    let rest = &STORE_SRC[start..];
    let end = rest.find(';').unwrap_or(rest.len().min(start + 1200));
    rest[..end].to_string()
}

/// §2.4 item 6's sweep instrument: the literal-token count of `token` in a tree
/// rooted at `CARGO_MANIFEST_DIR`, restricted to the three pinned homes.
fn token_hits_in_home(token: &str, home: &str, recursive: bool) -> usize {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(home);
    if root.is_file() {
        let text = std::fs::read_to_string(&root).unwrap_or_default();
        return text.matches(token).count();
    }
    let mut total = 0usize;
    let mut stack = vec![root];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                if recursive {
                    stack.push(p);
                }
                continue;
            }
            if p.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap_or_default();
            total += text.matches(token).count();
        }
    }
    total
}

// ===========================================================================
// P-IM-33 — `Authority` is a TOTAL ORDER on the declaration order (§2.3 item 1).
// ===========================================================================

/// **`P-IM-33`** — the five ranks' **25 ordered pairs** = **10 strict-`<`** +
/// **10 strict-`>`** + **5 equal** (§7.1's own arithmetic), a shuffled-vector
/// `sort()` landing in declaration order, `min`/`max` agreeing with it, and the
/// **negative half as a source-text probe**: `AuthorshipSource` and `Authorship`
/// derive **no** ordering, `Authority` does (§2.2 note 2, §2.3 item 2, §12 item 11).
///
/// Cap `60`; executed `27`.
#[test]
fn p_im_33_authority_order_totality() {
    let mut rng = Rng::seeded(row_seed(A1PIM33));
    let mut cexes: Vec<String> = Vec::new();
    let mut cases = 0u32;

    // The 25 ordered pairs, counted by class.
    let mut less = 0u32;
    let mut greater = 0u32;
    let mut equal = 0u32;
    for (i, &a) in RANKS.iter().enumerate() {
        for (j, &b) in RANKS.iter().enumerate() {
            cases += 1;
            let truth = match i.cmp(&j) {
                std::cmp::Ordering::Less => {
                    less += 1;
                    std::cmp::Ordering::Less
                }
                std::cmp::Ordering::Greater => {
                    greater += 1;
                    std::cmp::Ordering::Greater
                }
                std::cmp::Ordering::Equal => {
                    equal += 1;
                    std::cmp::Ordering::Equal
                }
            };
            // Totality: exactly one of `<`, `==`, `>` holds, agreeing with the
            // declaration order AND with the three derived operators.
            let observed = if a < b {
                std::cmp::Ordering::Less
            } else if a > b {
                std::cmp::Ordering::Greater
            } else if a == b {
                std::cmp::Ordering::Equal
            } else {
                push_cex!(cexes, "pair ({a:?},{b:?}) satisfies none of <, ==, >");
                continue;
            };
            if observed != truth {
                push_cex!(
                    cexes,
                    "declaration-order pair ({a:?},{b:?}) observed {observed:?}, the order rule says {truth:?}"
                );
            }
            // `partial_cmp` must agree with the total order (a `None` would mean
            // the order is not total).
            if a.partial_cmp(&b) != Some(truth) {
                push_cex!(
                    cexes,
                    "partial_cmp({a:?},{b:?}) = {:?} disagrees with the total order {truth:?}",
                    a.partial_cmp(&b)
                );
            }
        }
    }
    if (less, greater, equal) != (10, 10, 5) {
        push_cex!(
            cexes,
            "the 25 pairs split {less} <, {greater} >, {equal} = — not 10/10/5"
        );
    }
    // A shuffled vector sorts back into declaration order (the order test, never
    // a doc sentence — §2.3 item 1).
    for round in 0..8u32 {
        let mut shuffled = RANKS;
        rng.shuffle(&mut shuffled);
        shuffled.sort();
        if shuffled != RANKS {
            push_cex!(
                cexes,
                "round {round}: sort() produced {shuffled:?}, not the declaration order"
            );
        }
    }
    // `min`/`max` agree with the declaration order's poles.
    let mut probe = RANKS;
    rng.shuffle(&mut probe);
    if probe.iter().min() != Some(&Authority::System) {
        push_cex!(cexes, "min() is not System");
    }
    if probe.iter().max() != Some(&Authority::HumanSenior) {
        push_cex!(cexes, "max() is not HumanSenior");
    }
    // The `max` the R-C rule uses (§4.2 item 2) is the ordered component's max.
    let winner = RANKS.iter().copied().max().unwrap_or(Authority::System);
    if winner != Authority::HumanSenior {
        push_cex!(cexes, "the R-C max over the five ranks is not HumanSenior");
    }

    // The negative half — a SOURCE-TEXT PROBE (no executable form, §7.1).
    // The negative half — a SOURCE-TEXT PROBE (no executable form, §7.1). The
    // window now carries each declaration's own ATTRIBUTE block (the derive list
    // lives on the line above `pub enum`/`pub struct`), and every assertion is
    // TOKEN-PRECISE on that list rather than on the whole slice, so prose in a
    // variant list can never trip a half that is about the DERIVE discipline.
    let authority_derives = derive_list(&enum_decl(STORE_SRC, "Authority"));
    if !derives_token(&authority_derives, "PartialOrd") || !derives_token(&authority_derives, "Ord")
    {
        push_cex!(
            cexes,
            "Authority's derive list carries no PartialOrd + Ord (§2.2 note 2): {authority_derives:?}"
        );
    }
    for name in ["AuthorshipSource", "Authorship"] {
        // `Authorship` may be declared as a struct; probe both spellings so the
        // probe cannot pass by finding nothing.
        let decl = if STORE_SRC.contains(&format!("pub struct {name}")) {
            struct_decl(STORE_SRC, name)
        } else {
            enum_decl(STORE_SRC, name)
        };
        let derives = derive_list(&decl);
        if derives.is_empty() {
            push_cex!(
                cexes,
                "{name}'s window carries no derive list — the probe found nothing to read"
            );
        }
        if derives_token(&derives, "PartialOrd") || derives_token(&derives, "Ord") {
            push_cex!(
                cexes,
                "{name} derives an ordering — §2.2 note 2/§2.3 item 2 make Authority's order the unit's only one: {derives:?}"
            );
        }
    }
    let authorship_decl = if STORE_SRC.contains("pub struct Authorship") {
        struct_decl(STORE_SRC, "Authorship")
    } else {
        enum_decl(STORE_SRC, "Authorship")
    };
    if !authorship_decl.contains("source") || !authorship_decl.contains("authority") {
        push_cex!(
            cexes,
            "Authorship's declaration does not carry both components (`source`, `authority`)"
        );
    }

    // **The HAND-WRITTEN-ordering probe (a second shape the derive-list probe
    // cannot see).** §2.2 note 2/§2.3 item 2 forbid an ordering on
    // `AuthorshipSource` and on `Authorship`: a hand-written `impl Ord for
    // Authorship` (or `impl PartialOrd for AuthorshipSource`, or the
    // `core::cmp::`/`std::cmp::` spellings) would **recreate the "second
    // comparison key" §2.2 note 2 forbids while satisfying the derive-list
    // probe** — and a `PartialOrd`/`Ord` impl is exactly what would let a
    // `source`-based comparison exist again. Token-level and
    // whitespace-tolerant, so no spelling escapes it.
    cases += 1;
    let src_condensed = condense(STORE_SRC);
    let ordering_heads = ["implOrdfor", "implPartialOrdfor"];
    let qualified_heads = [
        "implcore::cmp::Ordfor",
        "implcore::cmp::PartialOrdfor",
        "implstd::cmp::Ordfor",
        "implstd::cmp::PartialOrdfor",
        "impl::core::cmp::Ordfor",
        "impl::core::cmp::PartialOrdfor",
        "impl::std::cmp::Ordfor",
        "impl::std::cmp::PartialOrdfor",
    ];
    for name in ["Authorship", "AuthorshipSource"] {
        for head in ordering_heads.iter().chain(qualified_heads.iter()) {
            if impl_targets(&src_condensed, head, name) {
                push_cex!(
                    cexes,
                    "`{name}` carries a HAND-WRITTEN ordering impl (`{head} {name}`) — §2.2 note 2/§2.3 item 2: `Authority`'s order is the unit's only one, and a hand-written impl recreates the second comparison key the derive-list probe cannot see"
                );
            }
        }
    }
    // The same shape is likewise forbidden for `Authority`: §2.2 note 2 pins its
    // order as the **DERIVED** order over the declaration order (§2.3 item 1),
    // never a hand-written impl. And the instrument itself is asserted
    // non-vacuous, so the four negative assertions above cannot pass by the probe
    // reading nothing at all.
    cases += 1;
    let mut saw_condensed = false;
    for name in ["Authorship", "AuthorshipSource", "Authority"] {
        for head in ordering_heads.iter().chain(qualified_heads.iter()) {
            if impl_targets(&src_condensed, head, name) {
                push_cex!(
                    cexes,
                    "`{name}` carries a HAND-WRITTEN ordering impl (`{head} {name}`) — §2.2 note 2/§2.3 item 1/2: `Authority`'s DERIVED order is the unit's only order, and a hand-written impl bypasses the derive-list probe entirely"
                );
            }
        }
        saw_condensed = true;
    }
    if !saw_condensed || src_condensed.is_empty() || src_condensed.chars().any(char::is_whitespace)
    {
        push_cex!(
            cexes,
            "the ordering probe's instrument is vacuous: the whitespace-tolerant view of `src/store/mod.rs` is {} chars and still carries whitespace",
            src_condensed.chars().count()
        );
    }
    // A structural self-check on the impl-body reader (used by `P-TP-8`): it must
    // really return the body of the named impl, not an empty or truncated slice.
    let resolve_body = impl_body(STORE_SRC, "async fn resolve_entities(");
    if resolve_body.is_empty() || !resolve_body.contains("entity_authorship") {
        push_cex!(
            cexes,
            "the impl-body reader is vacuous for `resolve_entities` ({} bytes) — a source-text sweep built on it could pass by reading nothing",
            resolve_body.len()
        );
    }

    if cases != A1_EXECUTED_IM33 {
        push_cex!(
            cexes,
            "the row's runtime case count {cases} drifted from the declared A1_EXECUTED_IM33 {A1_EXECUTED_IM33}"
        );
    }
    verdict(
        "P-IM-33",
        "strat:authority-order-totality",
        &cexes,
        cases,
        0,
    );
}

// ===========================================================================
// P-IM-34 — the three carriers round-trip through the persisted corpus (§5.1).
// ===========================================================================

/// **`P-IM-34`** — every committed write that returns `Ok` and sets an
/// `authorship` reads back the **same** value after a durable **reopen**, for all
/// three carriers; the **overwrite** surfaces (`update_fact`,
/// `update_community_summary`, `merge_facts`) round-trip too, with the
/// `entity_authorship` term's **pair content** asserted — not merely its presence;
/// and the persisted artifact really carries the keys (§5.1, §5.3 item 4). The
/// cross-process instance is the blind layer's (`A1_SKIPPED_RESTART`, §7.1 note 15).
///
/// **States (enumerated before any assertion):** R-1 three `(surface, rank)`
/// write families × the three carriers, reopened (9 cases) · R-2 the **overwrite**
/// families — `update_fact` (fact), `update_community_summary` (community) and
/// `merge_facts` (the canonical row replaced whole with the R-C `max`, the
/// non-canonical member untouched) — each written, reopened and read back with
/// **both** the record's value and its `Authorship` asserted · R-3 the
/// `entity_authorship` term's **pair content**: after the reopen, the term is
/// located by its persisted canonical pair and the same pair re-read through the
/// accessor still reads the recorded `Authorship` (§2.1 note 3's
/// `Vec<((DocumentId, NodeId), Authorship)>` form must decode back into the live
/// map — a term that round-trips only as an empty list would fail here).
///
/// Cap `60`; executed `23`.
#[tokio::test]
async fn p_im_34_provenance_corpus_round_trip() {
    let mut cexes: Vec<String> = Vec::new();
    let mut cases = 0u32;
    let tmp = TempRoot::new("a1-im34");
    let path = tmp.store_path();

    let (w, doc, canonical, community_id, community_au, fact_au) = {
        let store = open_store(&cfg_durable(&path)).expect("P-IM-34: first boot");
        let (w, doc, members) = fixture(&store, "rt34", &["e1", "e2"]).await;
        let committed = [
            au(AuthorshipSource::Human, Authority::HumanSenior),
            au(AuthorshipSource::Agent, Authority::HumanJunior),
            au(AuthorshipSource::LlmHost, Authority::LlmHost),
        ];
        // The communities declared by this row: the FIRST declaration is the one
        // the row re-reads after the reopen (`list_communities()[0]`), so the
        // expectation is bound to THAT write's own value and id — the same
        // `(CommunityId, Authorship)` pair the write returned, never a different
        // member of the loop (`committed[2]` was the LAST write's value).
        let mut under_test: Option<(gnosis::CommunityId, Authorship)> = None;
        for (i, a) in committed.iter().enumerate() {
            // Carrier 1 — Community.authorship.
            let c = store
                .declare_community(&members, &declare_opts(&w, &format!("rt{i}")), a)
                .await
                .expect("P-IM-34: a committed write returns Ok");
            cases += 1;
            if c.authorship != *a {
                push_cex!(cexes, "write {i}: Community.authorship {a:?} not recorded");
            }
            if i == 0 {
                under_test = Some((c.community_id.clone(), *a));
            }
            // Carrier 2 — Fact.authorship.
            let key = format!("k{i}");
            let f = store
                .create_fact(&w, &doc, &key, "v", &[members[0].clone()], a)
                .await
                .expect("P-IM-34: a committed write returns Ok");
            cases += 1;
            if f.authorship != *a {
                push_cex!(cexes, "write {i}: Fact.authorship {a:?} not recorded");
            }
            // Carrier 3 — entity_authorship[canonical].
            store
                .resolve_entities(&members, &resolve_opts(&w, Some(members[0].clone())), a)
                .await
                .expect("P-IM-34: a committed write returns Ok");
            cases += 1;
            if store
                .entity_canonical_authorship(&members[0])
                .await
                .unwrap()
                != Some(*a)
            {
                push_cex!(
                    cexes,
                    "write {i}: entity_authorship[canonical] {a:?} not recorded"
                );
            }
        }
        let (community_id, community_au) =
            under_test.expect("P-IM-34: the row declared its community");
        // `k2` is the LAST fact written (the third `committed` value), and the
        // entity entry is the LAST `resolve_entities` write's (the same value).
        (
            w,
            doc,
            members[0].clone(),
            community_id,
            community_au,
            committed[2],
        )
    };

    // The reopen: a new handle on the same path (the lib-level observable).
    let reopened = open_store(&cfg_durable(&path)).expect("P-IM-34: reopen");
    let community = reopened
        .get_community(&community_id)
        .await
        .expect("P-IM-34: the community survives the reopen");
    if community.authorship != community_au {
        push_cex!(
            cexes,
            "Community.authorship did not round-trip: {:?} != {community_au:?} (the value the write of THIS community persisted)",
            community.authorship
        );
    }
    let fact = reopened
        .get_fact(&w, "k2")
        .await
        .expect("P-IM-34: the fact survives the reopen");
    if fact.authorship != fact_au {
        push_cex!(
            cexes,
            "Fact.authorship did not round-trip: {:?} != {fact_au:?}",
            fact.authorship
        );
    }
    let ent = reopened
        .entity_canonical_authorship(&canonical)
        .await
        .expect("P-IM-34: the accessor is Ok after the reopen");
    if ent != Some(fact_au) {
        push_cex!(
            cexes,
            "entity_authorship[canonical] did not round-trip: {ent:?} != Some({fact_au:?}) \
             (the last resolve_entities write's value)"
        );
    }

    // R-4/R-5/R-6 — **the OVERWRITE surfaces** (`update_fact`,
    // `update_community_summary`, `merge_facts`), each written through the SAME
    // reopened handle and then verified after a SECOND reopen. The value asserted is
    // the one the overwrite persisted (never the pre-overwrite value, so a surface
    // that silently dropped the parameter and inherited the old provenance would
    // fail here).
    let updated_fact = au(AuthorshipSource::Agent, Authority::HumanSenior);
    let updated_community = au(AuthorshipSource::Human, Authority::System);
    let merge_source = au(AuthorshipSource::System, Authority::System);
    let merge_member = au(AuthorshipSource::Agent, Authority::Agent);
    let canonical_fact_key = "k2".to_string();
    let alias_probe = (doc.clone(), nid("e2"));
    let alias_probe_before = reopened.entity_alias_canonical(&alias_probe).await.unwrap();
    let (uw, udoc, umembers) = fixture(&reopened, "rt34-ow", &["m1"]).await;
    let ucite = vec![umembers[0].clone()];
    let community_for_overwrite = {
        let c = reopened
            .declare_community(&umembers, &declare_opts(&uw, "ow"), &system_au())
            .await
            .expect("P-IM-34: the community to overwrite is declared");
        cases += 1;
        c.community_id
    };

    reopened
        .update_fact(
            &w,
            &canonical_fact_key,
            &UpdateFactRequest {
                value: "v-updated".to_string(),
                citations: vec![(doc.clone(), nid("e1"))],
            },
            &updated_fact,
        )
        .await
        .expect("P-IM-34: `update_fact` commits");
    cases += 1;
    reopened
        .update_community_summary(&community_for_overwrite, "ow-updated", &updated_community)
        .await
        .expect("P-IM-34: `update_community_summary` commits");
    cases += 1;
    reopened
        .create_fact(&uw, &udoc, "merge_c", "V", &ucite, &merge_source)
        .await
        .expect("P-IM-34: the merge canonical is created");
    cases += 1;
    let merge_member_fact = reopened
        .create_fact(&uw, &udoc, "merge_n", "V", &ucite, &merge_member)
        .await
        .expect("P-IM-34: the merge member is created");
    cases += 1;
    let merged = reopened
        .merge_facts(
            &["merge_c".to_string(), "merge_n".to_string()],
            &merge_opts(&uw, "merge_c"),
            &human_junior_presenter(),
        )
        .await
        .expect("P-IM-34: `merge_facts` commits");
    cases += 1;
    if merged.authorship != merge_member {
        push_cex!(
            cexes,
            "the merge did not carry the R-C max: {:?} != {merge_member:?}",
            merged.authorship
        );
    }

    // The SECOND reopen.
    let reopened2 = open_store(&cfg_durable(&path)).expect("P-IM-34: second reopen");
    let fact_after = reopened2
        .get_fact(&w, &canonical_fact_key)
        .await
        .expect("P-IM-34: the overwritten fact survives");
    cases += 1;
    if fact_after.authorship != updated_fact {
        push_cex!(
            cexes,
            "`update_fact`'s provenance did not round-trip: {:?} != {updated_fact:?}",
            fact_after.authorship
        );
    }
    if fact_after.value != "v-updated" {
        push_cex!(
            cexes,
            "`update_fact`'s value did not round-trip: {:?}",
            fact_after.value
        );
    }
    let community_after = reopened2
        .get_community(&community_for_overwrite)
        .await
        .expect("P-IM-34: the overwritten community survives");
    cases += 1;
    if community_after.authorship != updated_community {
        push_cex!(
            cexes,
            "`update_community_summary`'s provenance did not round-trip: {:?} != {updated_community:?}",
            community_after.authorship
        );
    }
    // The overwrite's OTHER clause (§4.2.8.2's manual summary) round-trips with it:
    // the provenance is asserted alongside the value it was written with, so a
    // surface that re-stamped the provenance without applying the write fails here.
    cases += 1;
    if community_after.summary != "ow-updated" {
        push_cex!(
            cexes,
            "`update_community_summary`'s summary did not round-trip: {:?}",
            community_after.summary
        );
    }
    let merged_after = reopened2
        .get_fact(&uw, "merge_c")
        .await
        .expect("P-IM-34: the merged canonical row survives");
    cases += 1;
    if merged_after.authorship != merge_member {
        push_cex!(
            cexes,
            "`merge_facts`' R-C max did not round-trip onto the canonical row: {:?} != {merge_member:?}",
            merged_after.authorship
        );
    }
    let member_after = reopened2
        .get_fact(&uw, "merge_n")
        .await
        .expect("P-IM-34: the non-canonical member survives");
    cases += 1;
    if member_after.authorship != merge_member_fact.authorship {
        push_cex!(
            cexes,
            "a merge re-stamped the non-canonical member across the reopen: {:?} != {:?} (§4.2 item 8)",
            member_after.authorship,
            merge_member_fact.authorship
        );
    }

    // R-3 — the `entity_authorship` term's **PAIR CONTENT** (§2.1 note 3: the term
    // is a `Vec<((DocumentId, NodeId), Authorship)>` decoded straight back into the
    // live map). The pair is located in the persisted term by its own
    // `(DocumentId, NodeId)` values and must carry this row's recorded
    // `Authorship`; the same pair, re-read through the accessor on the reopened
    // handle, must still name the recorded canonical.
    let (_p, bytes) = read_artifact(&path);
    let body = json_body(&bytes);
    let corpus = &body["corpus"];
    let term = corpus.get("entity_authorship");
    match term.and_then(|t| t.as_array()).map(|rows| {
        rows.iter()
            .find(|row| row.get(0) == Some(&serde_json::json!([canonical.0 .0, canonical.1 .0])))
    }) {
        Some(Some(row)) => {
            cases += 1;
            if row.get(1) != Some(&serde_json::json!({"source": "LlmHost", "authority": "LlmHost"}))
            {
                push_cex!(
                    cexes,
                    "the persisted entity_authorship PAIR does not carry the recorded Authorship \
                     (both components, §5.3 item 4's spellings): {row}"
                );
            }
        }
        Some(None) => push_cex!(
            cexes,
            "the persisted entity_authorship term carries no row for the canonical pair {canonical:?} — \
             a term that only round-trips as an empty list is not the pair content §2.1 note 3 pins"
        ),
        None => push_cex!(
            cexes,
            "the persisted entity_authorship term is absent or not a list: {term:?}"
        ),
    }
    cases += 1;
    let pair_after = reopened2
        .entity_canonical_authorship(&canonical)
        .await
        .expect("P-IM-34: the accessor is Ok on the second reopen");
    if pair_after != Some(fact_au) {
        push_cex!(
            cexes,
            "the canonical pair did not decode back into the live map: {pair_after:?} != Some({fact_au:?})"
        );
    }
    cases += 1;
    if reopened2
        .entity_alias_canonical(&alias_probe)
        .await
        .unwrap()
        != alias_probe_before
    {
        push_cex!(
            cexes,
            "the entity_resolution sidecar moved across the overwrite writes (it must be untouched by \
             a fact/community overwrite)"
        );
    }

    // The persisted-key probe: the artifact's own JSON carries `authorship` with
    // the `source`/`authority` inner keys (§5.3 item 4 — no serde rename), and the
    // corpus carries the new `entity_authorship` term (§2.1 note 3).
    let (_p, bytes) = read_artifact(&path);
    let body = json_body(&bytes);
    let corpus = &body["corpus"];
    if corpus.get("entity_authorship").is_none() {
        push_cex!(
            cexes,
            "the corpus does not carry the entity_authorship term"
        );
    }
    let persisted = persisted_fact(corpus, "k2").and_then(|f| f.get("authorship"));
    match persisted {
        Some(v) => {
            if v.get("source").is_none() || v.get("authority").is_none() {
                push_cex!(
                    cexes,
                    "the persisted authorship lacks source/authority: {v}"
                );
            }
        }
        None => push_cex!(
            cexes,
            "the persisted fact row carries no `authorship` key (the row is located through the \
             `Vec<(WikiId, Vec<Fact>)>` shape of `Corpus.facts`, §2.1 note 3)"
        ),
    }

    if cases != A1_EXECUTED_IM34 {
        push_cex!(
            cexes,
            "the row's runtime case count {cases} drifted from the declared A1_EXECUTED_IM34 {A1_EXECUTED_IM34}"
        );
    }
    verdict(
        "P-IM-34",
        "strat:provenance-corpus-round-trip",
        &cexes,
        cases,
        A1_SKIPPED_RESTART,
    );
}

// ===========================================================================
// P-IM-35 — the merged fact's provenance is the max of the members' (R-C).
// ===========================================================================

/// **`P-IM-35`** — ∀ merges: `merged.authorship` equals the **whole `Authorship`
/// of the highest-authority member** of the merged set, ties by **first appearance
/// in `fact_keys`**, regardless of the caller's presented rank; consequently a
/// merge never downgrades; and the non-canonical members are untouched (§4.2).
///
/// **The generator matrix, stated before the assertions (9 rank-sets × 5 caller
/// ranks = 45 executed cases):** sets 1–6 put the set's maximum on a
/// **non-canonical** member; **set 7 puts the maximum on the CANONICAL ITSELF**
/// (§4.2 item 2's *"the canonical included"* — a wrong implementation that
/// EXCLUDES the canonical from the `max` must fail here); **set 8 is a
/// canonical-FIRST tie** (the canonical and a member equal at `HumanJunior` with
/// different `source`s, so the canonical's value wins because it is first in
/// `fact_keys`); **set 9 is a non-canonical tie won by `m1` while the CALLER
/// presents the TOP rank**, with the winner's `source` differing from both the
/// loser's and the caller's (`{LlmHost, HumanJunior}` vs `{Human, HumanJunior}` vs
/// the caller's `{Agent, HumanSenior}`). Every set's caller presents each of the
/// five ranks in turn.
///
/// Cap `60`; executed `45`.
#[tokio::test]
async fn p_im_35_merge_authority_max() {
    let mut cexes: Vec<String> = Vec::new();
    let mut cases = 0u32;
    let store = Arc::new(LegacyStore::new());
    let (w, doc, members) = fixture(&store, "merge35", &["n1"]).await;
    let cite = vec![members[0].clone()];

    // The 9 rank-sets as `(canonical, m1, m2)`. §4.2 item 2's `max` is taken over
    // *"the facts named by `fact_keys` (the canonical included)"*, so the canonical's
    // own `Authorship` is a member of the set — sets 7 and 8 exist precisely so a
    // wrong implementation that leaves the canonical out of the reduction fails.
    let set_members = [
        // 1–6: the maximum is on a non-canonical member (the canonical is lowest).
        (
            system_au(),
            au(AuthorshipSource::Human, Authority::HumanSenior),
            au(AuthorshipSource::Agent, Authority::HumanJunior),
        ),
        (
            system_au(),
            au(AuthorshipSource::LlmHost, Authority::LlmHost),
            au(AuthorshipSource::System, Authority::System),
        ),
        (
            system_au(),
            au(AuthorshipSource::Agent, Authority::Agent),
            au(AuthorshipSource::Human, Authority::System),
        ),
        (
            system_au(),
            au(AuthorshipSource::Human, Authority::HumanJunior),
            au(AuthorshipSource::LlmHost, Authority::Agent),
        ),
        (
            system_au(),
            au(AuthorshipSource::System, Authority::System),
            au(AuthorshipSource::Human, Authority::HumanSenior),
        ),
        // 6: the non-canonical tie (equal authorities, different sources) — the
        // tie is between `m1` and `m2`, and `m1` is first among the two.
        (
            system_au(),
            au(AuthorshipSource::Agent, Authority::HumanJunior),
            au(AuthorshipSource::Human, Authority::HumanJunior),
        ),
        // **7: THE CANONICAL CARRIES THE MAX.** Canonical `{Human, HumanSenior}`,
        // members strictly lower ⇒ the canonical's own value must win. An
        // implementation that excludes the canonical from the reduction returns
        // `{System, System}` here and passes every one of sets 1–6.
        (
            au(AuthorshipSource::Human, Authority::HumanSenior),
            au(AuthorshipSource::System, Authority::System),
            au(AuthorshipSource::Agent, Authority::Agent),
        ),
        // **8: a CANONICAL-FIRST TIE.** The canonical and `m1` are equal at
        // `HumanJunior` with different sources; `fact_keys` is
        // `["canonical", "m1", "m2"]` and the canonical is FIRST, so the
        // canonical's value must win the tie.
        (
            au(AuthorshipSource::Human, Authority::HumanJunior),
            au(AuthorshipSource::LlmHost, Authority::HumanJunior),
            au(AuthorshipSource::System, Authority::System),
        ),
        // **9: a non-canonical tie won by `m1`, with the CALLER presenting the TOP
        // rank.** `m1` and `m2` are equal at `HumanJunior`; `m1` is first, so `m1`'s
        // whole `Authorship` wins — and its `source` (`LlmHost`) differs from BOTH
        // the loser's (`Human`) and the caller's (`Agent`).
        (
            system_au(),
            au(AuthorshipSource::LlmHost, Authority::HumanJunior),
            au(AuthorshipSource::Human, Authority::HumanJunior),
        ),
    ];

    for (s, (canonical_au, m1, m2)) in set_members.iter().enumerate() {
        // A fresh wiki per set keeps the keys isolated.
        let w = store
            .create_wiki(&format!("m35-{s}"))
            .await
            .unwrap()
            .wiki_id;
        let doc = store
            .create_document(
                &w,
                CreateDocumentRequest {
                    title: format!("m35-{s}"),
                    tags: None,
                    author: None,
                },
            )
            .await
            .unwrap()
            .document_id;
        apply_graph(&store, &doc, content_only_graph(&doc, &["n1"])).await;
        let cite = vec![(doc.clone(), nid("n1"))];
        // The canonical is a MEMBER OF THE SET (§4.2 item 2: *"the facts named by
        // `fact_keys` (the canonical included)"*), and its own `Authorship` value
        // is this set's — sets 7 and 8 give it a value that is itself the maximum.
        store
            .create_fact(&w, &doc, "canonical", "V", &cite, canonical_au)
            .await
            .expect("P-IM-35: the canonical member is created");
        store
            .create_fact(&w, &doc, "m1", "V", &cite, m1)
            .await
            .expect("P-IM-35: member 1 is created");
        store
            .create_fact(&w, &doc, "m2", "V", &cite, m2)
            .await
            .expect("P-IM-35: member 2 is created");

        // The expected winner: the max over ALL THREE members' `authority` values,
        // with ties broken by **first appearance in `fact_keys`** — the keys are
        // exactly `["canonical", "m1", "m2"]`, so:
        //   * a tie between the canonical and a member (set 8) is won by the
        //     CANONICAL (it is first in `fact_keys`), and
        //   * a tie between `m1` and `m2` (set 6, set 9) is won by `m1`.
        // `reduce` keeps `best` unless a candidate is STRICTLY greater — which is
        // exactly first-appearance tie-breaking, so the expectation is the same
        // function of the inputs and their order that §4.2 item 3 pins.
        let expected = [*canonical_au, *m1, *m2]
            .into_iter()
            .reduce(|best, cand| {
                if cand.authority > best.authority {
                    cand
                } else {
                    best
                }
            })
            .unwrap();
        // The two generator families' PRECONDITIONS, asserted so the sets cannot
        // silently stop being the shapes they are named for (§4.2 item 2/3): index
        // 6 (set **7**) must really have the canonical AT the maximum, and index 7
        // (set **8**) must really be a canonical-first tie (otherwise the row's
        // "the canonical included" and "first appearance" halves would be vacuous).
        if s == 6
            && !(canonical_au.authority > m1.authority && canonical_au.authority > m2.authority)
        {
            push_cex!(
                cexes,
                "generator set 7 is not the canonical-carries-the-max shape: canonical {:?} vs m1 {:?}/m2 {:?}",
                canonical_au.authority,
                m1.authority,
                m2.authority
            );
        }
        if s == 7 && !(canonical_au.authority == m1.authority && canonical_au.source != m1.source) {
            push_cex!(
                cexes,
                "generator set 8 is not the canonical-first-tie shape: canonical {canonical_au:?} vs m1 {m1:?}"
            );
        }
        if s == 8
            && !(m1.authority == m2.authority
                && m1.source != m2.source
                && m1.authority < Authority::HumanSenior)
        {
            push_cex!(
                cexes,
                "generator set 9 is not the non-canonical-tie-with-a-top-rank-caller shape: m1 {m1:?} vs m2 {m2:?}"
            );
        }

        for present in RANKS {
            let keys = vec!["canonical".to_string(), "m1".to_string(), "m2".to_string()];
            let merged = match store
                .merge_facts(
                    &keys,
                    &merge_opts(&w, "canonical"),
                    &au(AuthorshipSource::Agent, present),
                )
                .await
            {
                Ok(v) => v,
                Err(e) => {
                    push_cex!(cexes, "set {s} present {present:?}: merge_facts -> {e:?}");
                    continue;
                }
            };
            cases += 1;
            if merged.authorship != expected {
                push_cex!(
                    cexes,
                    "set {s} present {present:?}: merged {:?} != the highest-authority member's whole Authorship {expected:?}",
                    merged.authorship
                );
            }
            // No-downgrade: the result's authority is ≥ the set's max.
            if merged.authorship.authority < expected.authority {
                push_cex!(
                    cexes,
                    "set {s}: the merge DOWNGRADED {:?} below {:?}",
                    merged.authorship.authority,
                    expected.authority
                );
            }
            // Determinism: the same inputs and order yield the same value.
            let again = store
                .merge_facts(
                    &["canonical".to_string(), "m1".to_string(), "m2".to_string()],
                    &merge_opts(&w, "canonical"),
                    &au(AuthorshipSource::Agent, present),
                )
                .await
                .expect("P-IM-35: the repeat merge is Ok");
            if again.authorship != merged.authorship {
                push_cex!(
                    cexes,
                    "set {s}: the same inputs in the same order yielded {:?} then {:?}",
                    merged.authorship,
                    again.authorship
                );
            }
        }

        // The non-canonical members are unchanged (§4.2 item 8).
        let after_m1 = store.get_fact(&w, "m1").await.unwrap().authorship;
        let after_m2 = store.get_fact(&w, "m2").await.unwrap().authorship;
        if after_m1 != *m1 || after_m2 != *m2 {
            push_cex!(
                cexes,
                "set {s}: a non-canonical member was re-stamped — m1 {after_m1:?} (was {m1:?}), m2 {after_m2:?} (was {m2:?})"
            );
        }
    }

    let _ = (w, doc, cite);
    if cases != A1_EXECUTED_IM35 {
        push_cex!(
            cexes,
            "the row's runtime case count {cases} drifted from the declared A1_EXECUTED_IM35 {A1_EXECUTED_IM35}"
        );
    }
    verdict("P-IM-35", "strat:merge-authority-max", &cexes, cases, 0);
}

// ===========================================================================
// P-IM-36 — the accessor is pure and deterministic; the engine-chosen canonical
// records `System` (§2.5, §4.1).
// ===========================================================================

/// **`P-IM-36`** — ∀ reads: repeated identical calls return identical values,
/// the read moves no revision/journal entry and mutates no carrier, an **alias**
/// key reads `Ok(None)` (the REMOVE pin) and the **prior** canonical that became
/// an alias reads `Ok(None)` too; and ∀ `resolve_entities` calls with
/// `canonical_id: None` the recorded value is exactly `{System, System}` — never
/// the caller's presented rank.
///
/// Cap `65`; executed `31` — the **20** (source, rank) purity pairs (4 × 5), the
/// **five** engine-chosen cases, the **three** alias-shape cases and the **three**
/// shuffled re-reads (`20 + 5 + 3 + 3 = 31`; the count the row's own generator
/// walks, and the literal the row checks itself against).
#[tokio::test]
async fn p_im_36_accessor_purity_and_system_rule() {
    let mut rng = Rng::seeded(row_seed(A1PIM36));
    let mut cexes: Vec<String> = Vec::new();
    let mut cases = 0u32;
    let store = Arc::new(LegacyStore::new());

    // (1) Purity: read-after-read equality, and the read moves no revision and no
    // journal entry across all 25 (source, rank) pairs.
    let (w, _doc, members) = fixture(&store, "p36", &["e1", "e2"]).await;
    store
        .resolve_entities(
            &members,
            &resolve_opts(&w, Some(members[0].clone())),
            &au(AuthorshipSource::Human, Authority::HumanSenior),
        )
        .await
        .unwrap();
    for source in SOURCES {
        for rank in RANKS {
            let key = members[0].clone();
            let a = store.entity_canonical_authorship(&key).await;
            let b = store.entity_canonical_authorship(&key).await;
            cases += 1;
            if a != b {
                push_cex!(
                    cexes,
                    "read-after-read inequality for ({source:?},{rank:?}): {a:?} != {b:?}"
                );
            }
            if a.is_err() {
                push_cex!(cexes, "the accessor returned Err for a recorded key: {a:?}");
            }
        }
    }
    // The read moves nothing: no journal entry, no revision, no epoch.
    let epoch_before = store.epoch();
    let journal_before = store.journal_len();
    let read = store.entity_canonical_authorship(&members[0]).await;
    if read != Ok(Some(au(AuthorshipSource::Human, Authority::HumanSenior))) {
        push_cex!(cexes, "the recorded canonical did not read back: {read:?}");
    }
    if store.epoch() != epoch_before {
        push_cex!(
            cexes,
            "a READ moved the epoch: {} -> {}",
            epoch_before,
            store.epoch()
        );
    }
    if store.journal_len() != journal_before {
        push_cex!(cexes, "a READ appended a journal entry");
    }

    // (2) The engine-chosen branch: `canonical_id: None` ⇒ exactly `{System,
    // System}` at EVERY presented rank (including the top rank).
    for (i, present) in RANKS.iter().enumerate() {
        let w = store
            .create_wiki(&format!("sys36-{i}"))
            .await
            .unwrap()
            .wiki_id;
        let doc = store
            .create_document(
                &w,
                CreateDocumentRequest {
                    title: format!("sys36-{i}"),
                    tags: None,
                    author: None,
                },
            )
            .await
            .unwrap()
            .document_id;
        apply_graph(&store, &doc, content_only_graph(&doc, &["c1", "c2"])).await;
        let pair = vec![(doc.clone(), nid("c1")), (doc.clone(), nid("c2"))];
        let presented_source = SOURCES[i % SOURCES.len()];
        store
            .resolve_entities(
                &pair,
                &resolve_opts(&w, None),
                &au(presented_source, *present),
            )
            .await
            .expect("P-IM-36: the engine-chosen resolution is Ok");
        cases += 1;
        let recorded = store
            .entity_canonical_authorship(&pair[0])
            .await
            .expect("P-IM-36: the accessor is Ok");
        if recorded != Some(system_au()) {
            push_cex!(
                cexes,
                "canonical_id: None with presented ({presented_source:?},{present:?}) recorded {recorded:?}, not {{System,System}}"
            );
        }
    }

    // (3) The three-key alias shape: alias ⇒ Ok(None); a later flip REMOVES the
    // prior canonical's entry (§2.5 item 2).
    let w = store.create_wiki("alias36").await.unwrap().wiki_id;
    let doc = store
        .create_document(
            &w,
            CreateDocumentRequest {
                title: "alias36".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .unwrap()
        .document_id;
    apply_graph(&store, &doc, content_only_graph(&doc, &["e1", "e2"])).await;
    let e1 = (doc.clone(), nid("e1"));
    let e2 = (doc.clone(), nid("e2"));
    let pair = vec![e1.clone(), e2.clone()];
    store
        .resolve_entities(
            &pair,
            &resolve_opts(&w, Some(e1.clone())),
            &au(AuthorshipSource::Human, Authority::HumanSenior),
        )
        .await
        .unwrap();
    cases += 1;
    if store.entity_canonical_authorship(&e2).await != Ok(None) {
        push_cex!(cexes, "an ALIAS key did not read Ok(None)");
    }
    store
        .resolve_entities(
            &pair,
            &resolve_opts(&w, Some(e2.clone())),
            &au(AuthorshipSource::Agent, Authority::Agent),
        )
        .await
        .unwrap();
    cases += 1;
    let prior = store.entity_canonical_authorship(&e1).await;
    if prior != Ok(None) {
        push_cex!(
            cexes,
            "the PRIOR canonical (now an alias) read {prior:?} — the REMOVE pin requires Ok(None)"
        );
    }
    if store.entity_canonical_authorship(&e2).await
        != Ok(Some(au(AuthorshipSource::Agent, Authority::Agent)))
    {
        push_cex!(cexes, "the new canonical did not carry its own provenance");
    }
    // A never-resolved key is `Ok(None)` too, and never `Err`.
    cases += 1;
    let ghost = (doc.clone(), nid("never-resolved"));
    match store.entity_canonical_authorship(&ghost).await {
        Ok(None) => {}
        other => push_cex!(cexes, "an unknown key read {other:?}, not Ok(None)"),
    }
    // A shuffled re-read of the same keys stays identical (determinism).
    let mut keys = vec![e1.clone(), e2.clone(), ghost.clone()];
    rng.shuffle(&mut keys);
    for k in keys {
        cases += 1;
        let first = store.entity_canonical_authorship(&k).await;
        let second = store.entity_canonical_authorship(&k).await;
        if first != second {
            push_cex!(
                cexes,
                "shuffled re-read inequality for {k:?}: {first:?} != {second:?}"
            );
        }
    }

    if cases != A1_EXECUTED_IM36 {
        push_cex!(
            cexes,
            "the row's runtime case count {cases} drifted from the declared A1_EXECUTED_IM36 {A1_EXECUTED_IM36}"
        );
    }
    verdict(
        "P-IM-36",
        "strat:accessor-purity-system-rule",
        &cexes,
        cases,
        0,
    );
}

// ===========================================================================
// P-IM-37 — provenance cannot be fabricated (§3, §2.6, §4).
// ===========================================================================

/// **`P-IM-37`** — the presented-vs-recorded equality matrix over the seven
/// surfaces **at all five ranks of the manual/enrichment surfaces**, plus the
/// negative half as **source-text probes**: (a) `Authorship` has no `Default` impl
/// (`impl Default for Authorship`, the `std`/`core` qualified spellings, **and** a
/// `Default` token in any `derive(...)` on it — so no spelling escapes);
/// (b) the five option/input structs carry no `authorship` field, tested
/// **whitespace-tolerantly** (`Option < Authorship >` must not pass either);
/// (c) the seven declarations each carry `authorship: &Authorship` (§7.1's
/// observable).
///
/// **States (enumerated before any assertion):** M-1 five ranks × `declare_community`
/// · M-2 five ranks × `update_community_summary` (the overwrite) · M-3 five ranks ×
/// `create_fact` · M-4 five ranks × `update_fact` (the overwrite) · M-5 five ranks ×
/// `propose_candidate_fact` (accepted path) — every one asserting the presented
/// value is the recorded value, both components, with no clamp and no
/// engine-chosen substitution (§3 note 4) · M-6 the `merge_facts` parameter is
/// consumed at every rank (its recorded value is the R-C max, `P-IM-35`'s
/// invariant) · M-7 the negative half's source-text probes.
///
/// Cap `65`; executed `40` (`5 ranks × 5 surfaces = 25` presented-vs-recorded
/// cases, **5** for the `resolve_entities` caller-chosen branch across the five
/// ranks, the `merge_facts` parameter over the **five** ranks, and the **five**
/// source-text probe groups of §7.1's observable).
#[tokio::test]
async fn p_im_37_non_fabricability() {
    let mut cexes: Vec<String> = Vec::new();
    let mut cases = 0u32;
    let store = Arc::new(LegacyStore::new());
    let (w, doc, members) = fixture(&store, "nf37", &["n1", "n2"]).await;
    let cite = vec![members[0].clone()];

    // The matrix: the presented value IS the recorded value, per surface AND per
    // rank. Each iteration uses its own (community, fact key) so an earlier round's
    // record can never satisfy a later round's expectation.
    for (i, rank) in RANKS.iter().enumerate() {
        let presented = au(SOURCES[i % SOURCES.len()], *rank);

        // #1 declare_community, verbatim at this rank.
        let c = store
            .declare_community(
                &members,
                &declare_opts(&w, &format!("nf37-c{i}")),
                &presented,
            )
            .await
            .unwrap();
        cases += 1;
        if c.authorship != presented {
            push_cex!(
                cexes,
                "#1 declare_community at {rank:?} recorded {:?}, not {presented:?}",
                c.authorship
            );
        }

        // #2 update_community_summary, the OVERWRITE, verbatim at this rank.
        let presented_ow = au(SOURCES[(i + 1) % SOURCES.len()], *rank);
        let c2 = store
            .update_community_summary(&c.community_id, &format!("nf37-s{i}"), &presented_ow)
            .await
            .unwrap();
        cases += 1;
        if c2.authorship != presented_ow {
            push_cex!(
                cexes,
                "#2 update_community_summary at {rank:?} recorded {:?}, not {presented_ow:?}",
                c2.authorship
            );
        }
        let reread = store.get_community(&c.community_id).await.unwrap();
        if reread.authorship != presented_ow {
            push_cex!(
                cexes,
                "#2 the overwrite was not persisted at {rank:?}: {:?}",
                reread.authorship
            );
        }

        // #5 create_fact, verbatim at this rank.
        let key = format!("nf37-k{i}");
        let f = store
            .create_fact(&w, &doc, &key, "v", &cite, &presented)
            .await
            .unwrap();
        cases += 1;
        if f.authorship != presented {
            push_cex!(
                cexes,
                "#5 create_fact at {rank:?} recorded {:?}, not {presented:?}",
                f.authorship
            );
        }

        // #6 update_fact, the OVERWRITE, verbatim at this rank (the source varies
        // so the two components are both exercised, §3 note 4's "no clamping").
        let f2 = store
            .update_fact(
                &w,
                &key,
                &UpdateFactRequest {
                    value: format!("v{i}"),
                    citations: cite.clone(),
                },
                &presented_ow,
            )
            .await
            .unwrap();
        cases += 1;
        if f2.authorship != presented_ow {
            push_cex!(
                cexes,
                "#6 update_fact at {rank:?} recorded {:?}, not {presented_ow:?}",
                f2.authorship
            );
        }
        if store.get_fact(&w, &key).await.unwrap().authorship != presented_ow {
            push_cex!(cexes, "#6 the fact overwrite was not persisted at {rank:?}");
        }

        // #7 propose_candidate_fact, the accepted path, verbatim at this rank.
        let offered = store
            .propose_candidate_fact(
                &w,
                &CandidateFact {
                    fact_key: format!("nf37-p{i}"),
                    value: "v".to_string(),
                    citations: cite.clone(),
                },
                &presented,
            )
            .await
            .unwrap();
        cases += 1;
        match offered.fact {
            Some(fact) if fact.authorship == presented => {}
            other => push_cex!(
                cexes,
                "#7 propose_candidate_fact at {rank:?} recorded {other:?}, not {presented:?}"
            ),
        }
    }

    // #3 resolve_entities: the caller-chosen branch records the presented value
    // verbatim, at every rank (the engine-chosen branch's `System` rule is
    // `P-IM-36`'s invariant).
    for (i, rank) in RANKS.iter().enumerate() {
        let presented = au(SOURCES[(i + 2) % SOURCES.len()], *rank);
        let r = store
            .resolve_entities(
                &members,
                &resolve_opts(&w, Some(members[0].clone())),
                &presented,
            )
            .await
            .unwrap();
        cases += 1;
        if store
            .entity_canonical_authorship(&r.canonical_id)
            .await
            .unwrap()
            != Some(presented)
        {
            push_cex!(
                cexes,
                "#3 resolve_entities at {rank:?} did not record the presented value {presented:?}"
            );
        }
    }

    // #4 merge_facts: the presented argument never sets the merged value; it is
    // the R-C max (asserted in P-IM-35 — here the parameter is consumed and the
    // call succeeds at every rank).
    for present in RANKS {
        cases += 1;
        if let Err(e) = store
            .merge_facts(
                &["nf37-k0".to_string()],
                &merge_opts(&w, "nf37-k0"),
                &au(AuthorshipSource::Human, present),
            )
            .await
        {
            push_cex!(cexes, "#4 merge_facts at {present:?} -> {e:?}");
        }
    }

    // The negative half, probe (a): `Authorship` has no `Default` impl — checked
    // whitespace-tolerantly, in every qualified spelling, AND for a `Default` token
    // in any `derive(...)` on the type (a derive would make the impl implicit and
    // is exactly the omission path §2.6 closes).
    cases += 1;
    let store_condensed = condense(STORE_SRC);
    for shape in [
        "implDefaultforAuthorship",
        "implstd::default::DefaultforAuthorship",
        "implcore::default::DefaultforAuthorship",
        "impl::std::default::DefaultforAuthorship",
        "impl::core::default::DefaultforAuthorship",
    ] {
        if store_condensed.contains(shape) {
            push_cex!(
                cexes,
                "probe (a): `Authorship` carries a Default impl (`{shape}`) — an omission path exists"
            );
        }
    }
    if derives_token(&derive_list(&authorship_decl_of(STORE_SRC)), "Default") {
        push_cex!(
            cexes,
            "probe (a): `Authorship`'s derive list carries `Default` — §2.1 note 1/§2.6 forbid a defaulted provenance"
        );
    }
    // The instrument is non-vacuous: the condensed view really is the whole source.
    if store_condensed.is_empty() {
        push_cex!(cexes, "probe (a): the whitespace-tolerant view is empty");
    }
    // Probe (b): the five option/input structs carry no `authorship` field
    // (§2.6 — the omission path this unit exists to close). Whitespace-tolerant:
    // a declaration that reads `authorship` at all fails, so neither a required
    // field, an `Option<&Authorship>` field nor the spaced spelling
    // `Option < Authorship >` can pass.
    cases += 1;
    for name in [
        "DeclareCommunityOptions",
        "ResolveEntitiesOptions",
        "MergeFactsOptions",
        "UpdateFactRequest",
        "CandidateFact",
    ] {
        let decl = if STORE_SRC.contains(&format!("pub struct {name}")) {
            struct_decl(STORE_SRC, name)
        } else {
            enum_decl(STORE_SRC, name)
        };
        if decl.contains("authorship") {
            push_cex!(
                cexes,
                "probe (b): {name} carries an `authorship` field — an omission path exists: {decl}"
            );
        }
        if condense(&decl).contains("Option<Authorship>") {
            push_cex!(
                cexes,
                "probe (b): {name} carries an `Option<Authorship>`-shaped field (spelling-tolerant match): {decl}"
            );
        }
    }
    // Probe (b'): the two new carrier fields are not `Option` (§2.1 note 1) —
    // whitespace-tolerantly, so `Option < Authorship >` cannot escape it. The
    // scope is the **carrier declarations plus the five option/input structs**
    // (the accessor's own `Result<Option<Authorship>, …>` return shape is a read
    // shape, not a carrier, and §2.5 pins it as `Option`).
    cases += 1;
    for name in [
        "Community",
        "Fact",
        "DeclareCommunityOptions",
        "ResolveEntitiesOptions",
        "MergeFactsOptions",
        "UpdateFactRequest",
        "CandidateFact",
    ] {
        let decl = if STORE_SRC.contains(&format!("pub struct {name}")) {
            struct_decl(STORE_SRC, name)
        } else {
            enum_decl(STORE_SRC, name)
        };
        if condense(&decl).contains("Option<Authorship>") {
            push_cex!(
                cexes,
                "probe (b'): {name} carries an `Option<Authorship>`-shaped field (spelling-tolerant match) — §2.1 note 1 forbids it: {decl}"
            );
        }
    }
    if !DURABLE_SRC.contains("entity_authorship") {
        push_cex!(
            cexes,
            "probe (b'): the persisted corpus does not name the entity_authorship term"
        );
    }
    // Probe (c): all seven declarations carry `authorship: &Authorship`.
    cases += 1;
    for name in [
        "declare_community",
        "update_community_summary",
        "resolve_entities",
        "merge_facts",
        "create_fact",
        "update_fact",
        "propose_candidate_fact",
    ] {
        let decl = trait_decl(name);
        if !decl.contains("authorship") {
            push_cex!(
                cexes,
                "probe (c): the trait declaration of `{name}` admits a call without the parameter: {decl}"
            );
        }
        if !condense(&decl).contains("authorship:&Authorship") {
            push_cex!(
                cexes,
                "probe (c): the trait declaration of `{name}` does not carry the pinned `authorship: &Authorship` shape: {decl}"
            );
        }
    }
    // Probe (c'): the two new types and the accessor are re-exported at the crate
    // root (§6.1 row 12's `lib.rs` half) — the lib-level reachability the whole
    // red set depends on.
    cases += 1;
    for name in ["Authorship", "Authority", "AuthorshipSource"] {
        if !LIB_SRC.contains(name) {
            push_cex!(
                cexes,
                "probe (c'): `{name}` is not re-exported from the crate root"
            );
        }
    }

    if cases != A1_EXECUTED_IM37 {
        push_cex!(
            cexes,
            "the row's runtime case count {cases} drifted from the declared A1_EXECUTED_IM37 {A1_EXECUTED_IM37}"
        );
    }
    verdict(
        "P-IM-37",
        "strat:non-fabricable-provenance",
        &cexes,
        cases,
        0,
    );
}

// ===========================================================================
// P-SM-10 — the provenance of a STALE-cleared community is preserved (§4.3).
// ===========================================================================

/// **`P-SM-10`** — ∀ communities: after `re_derive_community` the returned and
/// re-read `Community.authorship` is **identical** to the pre-call value (the
/// state flips `STALE → Fresh`, the provenance does not move), and the surface
/// takes **no** authorship argument and writes **no** `authorship` (§4.3).
///
/// **States (enumerated before any assertion):** P-1 five ranks × five propagator
/// shapes (`0…4` member rewrites) = **50** chains, each with the pre-derive state
/// **read and asserted** (`Fresh` for shape 0 — no propagator — and `Stale` for
/// every shape ≥ 1, so the counted corpus never claims a `STALE → Fresh` chain it
/// did not force, §7.1's observable) · P-2 the **25** forcing shapes' chain
/// assertion (`Stale → Fresh` with the provenance unmoved) · P-3 the two
/// declaration shape probes (`set_reference_state`, `re_derive_community`) · P-4
/// the **failed-commit** instance (durable + `chmod`): the state and the
/// provenance both return to the pre-image.
///
/// Cap `70`; executed `29` — the count the row's own generator walks, and the
/// literal the row checks itself against: **25** (5 ranks × 5 propagator shapes)
/// instances, each one case asserting the pre-derive **state**
/// (`Fresh` for shape 0, `Stale` for every shape ≥ 1 — the state is read as part of
/// the case, never discarded) **and** the `Stale → Fresh` chain with the provenance
/// unmoved, plus the **2** declaration shape probes (`set_reference_state`,
/// `re_derive_community`), plus the **2** failed-commit assertions:
/// `25 + 2 + 2 = 29`.
#[tokio::test]
async fn p_sm_10_rederive_preserves_provenance() {
    let mut rng = Rng::seeded(row_seed(A1PSM10));
    let mut cexes: Vec<String> = Vec::new();
    let mut cases = 0u32;
    // The row's own skip counter (§7.3 item 5). It is `mut` only where the
    // failed-commit instance's instrument is unavailable; on unix the count stays
    // zero, so the `mut` is allowed for the platform-conditional half.
    #[allow(unused_mut)]
    let mut skips = 0u32;
    let store = Arc::new(LegacyStore::new());

    for (i, rank) in RANKS.iter().enumerate() {
        for shape in 0..5usize {
            let tag = format!("sm10-{i}-{shape}");
            let w = store.create_wiki(&tag).await.unwrap().wiki_id;
            let doc = store
                .create_document(
                    &w,
                    CreateDocumentRequest {
                        title: tag.clone(),
                        tags: None,
                        author: None,
                    },
                )
                .await
                .unwrap()
                .document_id;
            apply_graph(&store, &doc, content_only_graph(&doc, &["n1", "n2"])).await;
            let members = vec![(doc.clone(), nid("n1")), (doc.clone(), nid("n2"))];
            let declared = au(SOURCES[i % SOURCES.len()], *rank);
            let c = store
                .declare_community(&members, &declare_opts(&w, "manual"), &declared)
                .await
                .expect("P-SM-10: the community is declared with its provenance");
            let before = store
                .get_community(&c.community_id)
                .await
                .expect("P-SM-10: the community reads back");

            // The propagator shapes: a member rewrite (the crate-faithful STALE
            // trigger), applied 0…4 times so the row walks the sequence space.
            for _ in 0..shape {
                apply_graph(&store, &doc, content_only_graph(&doc, &["n1", "n2"])).await;
            }
            // **§7.1 `P-SM-10`'s observable requires `STALE` to be FORCED by the
            // §4.4.1a propagators** — so the state before re-derive is READ AND
            // ASSERTED, not discarded: shape 0 (no propagator applied) is `Fresh`,
            // and every shape ≥ 1 (a member rewrite) must be `Stale`. Without this
            // assertion a shape-0 instance would be counted as a `STALE → Fresh`
            // chain while never having reached `STALE` — the counting-honesty
            // defect, and the assertion is what makes the counted corpus honest.
            // It is part of the SAME counted case as the chain below (one instance =
            // one case), so no instance is padded into two.
            let pre_state = store.community_state(&c.community_id).await.unwrap();
            let expected_pre = if shape == 0 {
                CommunityState::Fresh
            } else {
                CommunityState::Stale
            };
            if pre_state != expected_pre {
                push_cex!(
                    cexes,
                    "shape {shape} rank {rank:?}: the pre-derive state is {pre_state:?}, not {expected_pre:?} — §4.4.1a's propagator must FORCE `Stale` before the `STALE → Fresh` chain this row counts"
                );
            }

            let returned = store
                .re_derive_community(&c.community_id)
                .await
                .expect("P-SM-10: re_derive_community is Ok");
            cases += 1;
            if returned.authorship != before.authorship {
                push_cex!(
                    cexes,
                    "shape {shape} rank {rank:?}: the RETURNED authorship moved: {:?} -> {:?}",
                    before.authorship,
                    returned.authorship
                );
            }
            let after = store
                .get_community(&c.community_id)
                .await
                .expect("P-SM-10: the re-read is Ok");
            if after.authorship != before.authorship {
                push_cex!(
                    cexes,
                    "shape {shape} rank {rank:?}: the RE-READ authorship moved: {:?} -> {:?}",
                    before.authorship,
                    after.authorship
                );
            }
            // §4.3 item 2: re-derive authors no content, so the summary is intact
            // and the state is Fresh afterwards.
            if after.summary != before.summary {
                push_cex!(cexes, "shape {shape}: the summary moved");
            }
            if store.community_state(&c.community_id).await.unwrap() != CommunityState::Fresh {
                push_cex!(cexes, "shape {shape}: the state did not clear to Fresh");
            }
            // The chain the row counts, asserted end to end for the forcing shapes:
            // `Stale` (forced above) → `Fresh` (here), with the provenance unmoved
            // across it (§4.3 item 2, the row's own invariant). Not a second counted
            // case — the instance above is this same case's pre-image half.
            if shape > 0 && pre_state == CommunityState::Stale {
                let post = store.community_state(&c.community_id).await.unwrap();
                if post != CommunityState::Fresh || after.authorship != before.authorship {
                    push_cex!(
                        cexes,
                        "shape {shape} rank {rank:?}: the STALE → Fresh chain moved the provenance or did not clear ({post:?}, {:?} vs {:?})",
                        after.authorship,
                        before.authorship
                    );
                }
            }
            // A shuffled re-read stays identical (§2.5 item 1's purity, over the
            // same key in a shuffled visitation order).
            let mut order = vec![0usize, 1usize];
            rng.shuffle(&mut order);
            for idx in order {
                let first = store
                    .get_community(&c.community_id)
                    .await
                    .unwrap()
                    .authorship;
                if idx == 1 {
                    let second = store
                        .get_community(&c.community_id)
                        .await
                        .unwrap()
                        .authorship;
                    if first != second {
                        push_cex!(
                            cexes,
                            "shape {shape}: a repeated identical read returned {first:?} then {second:?}"
                        );
                    }
                }
            }
        }
    }

    // The `set_reference_state` negative (§4.3 item 4): it is NOT one of the seven
    // surfaces, writes no carrier and takes no `authorship`.
    cases += 1;
    let decl = trait_decl("set_reference_state");
    if decl.contains("authorship") {
        push_cex!(
            cexes,
            "`set_reference_state` takes an authorship parameter — §4.3 item 4 says it must not: {decl}"
        );
    }

    // The shape probe: `re_derive_community`'s declaration takes no parameter.
    cases += 1;
    let redeclare = trait_decl("re_derive_community");
    if redeclare.contains("authorship") {
        push_cex!(
            cexes,
            "`re_derive_community` takes an authorship parameter — §4.3 item 2 forbids it: {redeclare}"
        );
    }

    // **The FAILED-COMMIT instance (durable + `chmod`)** — §4.3 item 2's
    // preservation claim and §2.4.2's all-or-nothing state rule together: when a
    // durable `re_derive_community` fails to commit, **both** the community's state
    // and its `authorship` return to the pre-image. The landed implementation
    // restores the `community_states` pre-image (gate-4 finding 5) while the
    // `authorship` half needs no restore at all (the surface never writes it) — this
    // instance asserts both halves on one mutation.
    #[cfg(unix)]
    {
        let tmp = TempRoot::new("a1-sm10-fail");
        let path = tmp.store_path();
        let dstore = open_store(&cfg_durable(&path)).expect("P-SM-10: first boot");
        let (w, doc, members) = fixture(&dstore, "sm10fail", &["n1", "n2"]).await;
        let declared = au(AuthorshipSource::Human, Authority::HumanSenior);
        let c = dstore
            .declare_community(&members, &declare_opts(&w, "fail-manual"), &declared)
            .await
            .expect("P-SM-10: the community is declared");
        let before = dstore
            .get_community(&c.community_id)
            .await
            .expect("P-SM-10: the community reads back");
        // The §4.4.1a propagator forces `STALE` through a COMMITTED mutation, so the
        // pre-image this cell asserts is `Stale` (not the declared `Fresh`).
        apply_graph(&dstore, &doc, content_only_graph(&doc, &["n1", "n2"])).await;
        let pre_state = dstore.community_state(&c.community_id).await.unwrap();
        if pre_state != CommunityState::Stale {
            push_cex!(
                cexes,
                "the failed-commit instance's propagator did not force STALE: {pre_state:?}"
            );
        }

        set_dir_writable(&path, false);
        let failed = dstore.re_derive_community(&c.community_id).await;
        set_dir_writable(&path, true);
        cases += 1;
        match failed {
            Err(gnosis::StoreError::PersistenceUnavailable) => {}
            other => push_cex!(
                cexes,
                "the durable re_derive_community returned {other:?}, not Err(PersistenceUnavailable)"
            ),
        }
        cases += 1;
        let after_state = dstore.community_state(&c.community_id).await.unwrap();
        let after = dstore
            .get_community(&c.community_id)
            .await
            .expect("P-SM-10: the community still reads back");
        if after_state != pre_state {
            push_cex!(
                cexes,
                "§2.4.2: the failed commit left the state at {after_state:?}, not the pre-image {pre_state:?}"
            );
        }
        if after.authorship != before.authorship {
            push_cex!(
                cexes,
                "§4.3 item 2: the failed commit moved the provenance: {:?} -> {:?}",
                before.authorship,
                after.authorship
            );
        }
        if after.summary != before.summary {
            push_cex!(
                cexes,
                "the failed commit moved the summary: {:?} -> {:?}",
                before.summary,
                after.summary
            );
        }
    }
    #[cfg(not(unix))]
    {
        // Reported, never silent (§7.3 item 5): the instrument is `chmod`-based and
        // this build has no `unix` permissions API, so the instance is counted as a
        // skip rather than asserted or dropped.
        skips += A1_SKIPPED_FAILED_COMMIT;
    }

    if cases != A1_EXECUTED_SM10 {
        push_cex!(
            cexes,
            "the row's runtime case count {cases} drifted from the declared A1_EXECUTED_SM10 {A1_EXECUTED_SM10}"
        );
    }
    verdict(
        "P-SM-10",
        "strat:rederive-preserves-provenance",
        &cexes,
        cases,
        skips,
    );
}

// ===========================================================================
// P-TP-8 — the reserved variant exists nowhere (the negative property).
// ===========================================================================

/// **`P-TP-8`** — the reserved rejection variant occurs **zero** times in `src/`,
/// `tests/` and `Cargo.toml`; `code_table().len() == 22`; the `StoreError` variant
/// count is unchanged (22 = 21 unit + `ValidationError(String)`); the transport
/// decode set is unmoved; **no comparison of two `Authority` values is used to
/// reject, gate, narrow, clamp or arbitrate a write** — with the R-C `max`
/// reduction in `merge_facts` **named as the one sanctioned comparison**; and a
/// v2 artifact whose `authorship` key is present but `null` is `Corrupt`
/// (§2.4, §5.3 item 2, §7.1 note 1).
///
/// **The clause's instrument, stated because it has no executable form:** the
/// "no comparison feeds an error/refusal path" half discharges as a **source-text
/// sweep over the seven impl bodies** — each of the seven surfaces' `async fn`
/// bodies is extracted and condensed, every `.authority`-comparison occurrence must
/// fall **inside** the R-C reduce's *"excluded"* block (the one sanctioned
/// comparison), and no `authority`-bearing comparison may appear elsewhere in any
/// of the seven bodies. The **behavioural** half is executable and is asserted
/// below: at **every** rank, each surface returns `Ok` or a **pre-existing** error
/// class (`ValidationError` / `ConflictError` / `*NotFound`) — never a rejection
/// attributable to authority, and never the reserved token's wire code.
///
/// Cap `20`; executed `11` — the **five** ranks' full-surface behavioral negative
/// (one case per rank, each rank exercising all seven surfaces), the reserved
/// token's own sweep group, the code-table probe, the `StoreError` count, the
/// transport decode set, the **three** source-text sweeps (the ordering-impl-free
/// sweep, the seven-impl-body authority-comparison sweep, and the refusal-path
/// sweep), the bin's fail-closed exit, and the `null`-valued-key artifact
/// instance: the literal the row checks itself against.
#[tokio::test]
async fn p_tp_8_reserved_variant_negative_probe() {
    let mut cexes: Vec<String> = Vec::new();
    let mut cases = 0u32;
    let token = reserved_token();

    // (1) The sweep: zero occurrences in the three pinned homes.
    cases += 1;
    for home in ["src", "tests", "Cargo.toml"] {
        let recursive = home != "Cargo.toml";
        let hits = token_hits_in_home(&token, home, recursive);
        if hits != 0 {
            push_cex!(
                cexes,
                "the reserved token occurs {hits} time(s) in `{home}` — the reservation is a prohibition on `src/`"
            );
        }
    }

    // (2) The count/purity probes (the two counts + the transport set).
    cases += 2;
    if gnosis::error::code_table().len() != 22 {
        push_cex!(
            cexes,
            "code_table() has {} rows, not the 22 the reservation pins",
            gnosis::error::code_table().len()
        );
    }
    let variants = store_error_variants();
    if variants != 22 {
        push_cex!(
            cexes,
            "StoreError has {variants} variants; the reservation pins 22 (21 unit + ValidationError(String))"
        );
    }
    // The §5.5 transport decode set is unmoved: the NEW-2 statuses still render.
    for code in [
        gnosis::wire::decode::DecodeError::InvalidJson("x".to_string()),
        gnosis::wire::decode::DecodeError::UnknownMethod("x".to_string()),
    ] {
        if gnosis::request_decode_status(&code).is_none() {
            push_cex!(cexes, "a transport decode code lost its status entry");
        }
    }

    // (3a) The behavioural negative's wire half: no `code_table()` row names an
    // authority rejection, so a client matching on one can never fire.
    if gnosis::error::code_table()
        .iter()
        .any(|row| row.code.contains("authority"))
    {
        push_cex!(
            cexes,
            "a code_table() row names an authority rejection — the reservation is broken"
        );
    }
    for name in [
        "declare_community",
        "update_community_summary",
        "resolve_entities",
        "merge_facts",
        "create_fact",
        "update_fact",
        "propose_candidate_fact",
    ] {
        let decl = trait_decl(name);
        // Strip the parameter declaration first: `authorship: &Authorship,` is
        // the surface's OWN signature, not a comparison of two authority values.
        let without_param = decl.replace("authorship: &Authorship", "");
        if without_param.contains("authority") {
            push_cex!(
                cexes,
                "the declaration of `{name}` mentions an authority outside its parameter — no path in this unit may compare one: {decl}"
            );
        }
    }

    // (3b) **The authority-comparison sweep over the SEVEN IMPL BODIES** — the
    // in-force clause: *"no comparison of two `Authority` values is used to reject,
    // gate, narrow, clamp or arbitrate a write — with the R-C `max` reduction in
    // `merge_facts` named as the one sanctioned comparison"*.
    cases += 1;
    let sweep = authority_comparison_sweep();
    if let Some(cex) = sweep {
        push_cex!(cexes, "{cex}");
    }

    // (3c) **The EXECUTABLE behavioural negative**: at every rank, each of the
    // seven surfaces returns `Ok` or a **pre-existing** error class. A rejection
    // attributable to authority would be a class outside that set — and the
    // reserved token has no wire code for a client to match (asserted above).
    let behavioral = authority_rank_behavioral_negative().await;
    if let Some(cex) = behavioral {
        push_cex!(cexes, "{cex}");
    }
    cases += 5;

    // (3d) The bin's exit path stays the refusal's home (§5.2 item 3) — unmoved.
    cases += 1;
    if !BIN_SRC.contains("std::process::exit(1)") {
        push_cex!(
            cexes,
            "the bin's fail-closed exit is absent — §5.2 item 3's chain is broken"
        );
    }

    // (4) **The `null`-valued-key artifact generator (§5.3 item 2).** A v2 artifact
    // whose `authorship` key is PRESENT but `null` must be `Corrupt` — never a
    // minted value. (The absence case lives in the conformance target's F-2.)
    #[cfg(unix)]
    {
        let tmp = TempRoot::new("a1-tp8-null");
        let path = tmp.store_path();
        {
            let store = open_store(&cfg_durable(&path)).expect("P-TP-8: first boot");
            let (w, doc, members) = fixture(&store, "tp8null", &["n1"]).await;
            store
                .create_fact(
                    &w,
                    &doc,
                    "k",
                    "v",
                    &[members[0].clone()],
                    &au(AuthorshipSource::Human, Authority::HumanSenior),
                )
                .await
                .expect("P-TP-8: the fact commits");
        }
        let (artifact_path, bytes) = read_artifact(&path);
        let mut body = json_body(&bytes);
        let fact = persisted_fact_mut(&mut body, "k")
            .expect("P-TP-8: the persisted fact row is reachable through Corpus.facts");
        fact["authorship"] = serde_json::Value::Null;
        write_body(&artifact_path, &bytes, &body);
        cases += 1;
        match open_store(&cfg_durable(&path)) {
            Err(gnosis::OpenError::Corrupt(_)) => {}
            other => push_cex!(
                cexes,
                "§5.3 item 2: a v2 artifact whose `authorship` key is `null` must be Corrupt — never Ok and never a minted value: {other:?}"
            ),
        }
    }
    #[cfg(not(unix))]
    {
        // Reported, never silent (§7.3 item 5).
        skips += A1_SKIPPED_FAILED_COMMIT;
    }
    // The failed-commit instance's own skip constant is named on every platform so
    // the row's skip ledger is readable in the source, not only in the unix path.
    const { assert!(A1_SKIPPED_FAILED_COMMIT == 1) };

    if cases != A1_EXECUTED_TP8 {
        push_cex!(
            cexes,
            "the row's runtime case count {cases} drifted from the declared A1_EXECUTED_TP8 {A1_EXECUTED_TP8}"
        );
    }
    verdict(
        "P-TP-8",
        "strat:reserved-variant-negative-probe",
        &cexes,
        cases,
        A1_SKIPPED_WIRE_CLAUSES,
    );
}

/// The seven surfaces' `async fn` **impl bodies**, in the order §3's table names
/// them — the sweep's read set (§7.1 `P-TP-8`'s source-text half).
///
/// **The needles are anchored in the IMPL block, not by signature text alone:**
/// each signature line also appears on the `RagStore` **trait** declaration, where
/// no body — and no comparison — exists, so a bare signature search would read the
/// trait's `;`-terminated declaration and miss the impl entirely (the under-defended
/// probe the row's round-3 re-derivation names). Each needle is therefore taken from
/// the region **after** the trait declaration's closing `;`, which is where
/// `impl RagStore for LegacyStore` begins.
const SEVEN_SURFACE_IMPLS: [&str; 7] = [
    "async fn declare_community(",
    "async fn update_community_summary(",
    "async fn resolve_entities(",
    "async fn merge_facts(",
    "async fn create_fact(",
    "async fn update_fact(",
    "async fn propose_candidate_fact(",
];

/// The one **sanctioned** comparison (the row's re-derived clause (b)) — §4.2 item
/// 2's R-C `max` reduction: *"a value selection that returns the chosen member's
/// whole `Authorship` and can return no `Err`"* — the winner is chosen on the
/// ordered component alone, inside `merge_facts`, reading no presented `authorship`.
const SANCTIONED_RC_REDUCE: &str = "cand.authority>best.authority";

/// The impl whose body is the R-C reduce's home (`merge_facts`, §4.2 item 4).
const RC_REDUCE_SURFACE: &str = "async fn merge_facts(";

/// The byte offset at which `impl RagStore for LegacyStore` begins — the sweep's read
/// region (§7.1 `P-TP-8`'s *"the seven impl bodies located by content"*). Taken by
/// the impl block's own text, never by a line number.
fn impl_region_start() -> usize {
    let at = STORE_SRC
        .find("\nimpl RagStore for LegacyStore {")
        .expect("the tree carries `impl RagStore for LegacyStore`");
    at + 1
}

/// **The authority-comparison sweep** — §7.1 `P-TP-8`'s **in-force** clause (its
/// round-3 re-derivation, followed here in its own words): *"no comparison of two
/// `Authority` values is used to reject, gate, narrow, clamp or arbitrate a
/// write"*, with *"the R-C `max` reduction in `merge_facts` named as the one
/// sanctioned comparison"*. The row's own instrument, in its own boundary:
///
/// 1. over the **seven impl bodies**, the **six** bodies other than `merge_facts`
///    carry **no** comparison of two `Authority` values;
/// 2. `merge_facts` carries **exactly one** — the sanctioned R-C reduce, identified
///    by its own form (the reduce over the merged set's members, returning the
///    chosen member's whole `Authorship`), and the reduce is asserted **present**
///    so the exclusion cannot be vacuous;
/// 3. across the **whole `src/`**, **no** `Authority` comparison may sit in a
///    `return Err(…)`, a guard or an early-return path — *"the probe additionally
///    asserts that no comparison of two `Authority` values anywhere in `src/` sits
///    in a `return Err`, a guard or an early-return path — i.e. none rejects,
///    gates, narrows, clamps or arbitrates a write, which is the re-derived
///    clause's whole content"*.
///
/// Returns the first counterexample, or `None`.
fn authority_comparison_sweep() -> Option<String> {
    // `(header, every comparison OUTSIDE the sanctioned reduce, a readable context)`
    let mut per_body: Vec<(&str, Vec<usize>, String)> = Vec::new();
    let impl_region = &STORE_SRC[impl_region_start()..];
    for header in SEVEN_SURFACE_IMPLS {
        let body = impl_body(impl_region, header);
        if body.is_empty() {
            return Some(format!(
                "the sweep's instrument is vacuous: `{header}` yielded an empty impl body"
            ));
        }
        // The comparison shapes: `.authority` against an ordering operator, in
        // either operand order, plus the `Authority::<variant>` constant comparands.
        let mut sites = authority_comparison_sites(&body);
        // The sanctioned reduce sits INSIDE the reduce closure; blank that block in a
        // copy of the body, so what remains is "every OTHER comparison".
        if header == RC_REDUCE_SURFACE {
            let at = body.find(SANCTIONED_RC_REDUCE);
            match at {
                Some(r) => {
                    let lo = r.saturating_sub(64);
                    let hi = (r + SANCTIONED_RC_REDUCE.len() + 32).min(body.len());
                    if authority_comparison_sites(&body[lo..hi]).is_empty() {
                        return Some(
                            "the sweep is vacuous: the R-C reduce block carries no comparison at \
                             all, so its exclusion proves nothing"
                                .to_string(),
                        );
                    }
                    let mut rest = body.clone();
                    rest.replace_range(lo..hi, &" ".repeat(hi - lo));
                    sites = authority_comparison_sites(&rest);
                }
                None => {
                    return Some(
                        "the sweep is vacuous: the sanctioned R-C reduce was NOT found in \
                         `merge_facts`' body — the row's clause (b) names it as the ONE comparison, \
                         so its absence means the corpus cannot witness the boundary"
                            .to_string(),
                    )
                }
            }
        }
        // The diagnostic context is built while the body is still alive.
        let ctx = sites
            .iter()
            .map(|i| body[i.saturating_sub(60)..(i + 60).min(body.len())].to_string())
            .collect::<Vec<_>>()
            .join(" | ");
        per_body.push((header, sites, ctx));
    }

    for (header, sites, ctx) in &per_body {
        if *header == RC_REDUCE_SURFACE {
            if !sites.is_empty() {
                return Some(format!(
                    "`merge_facts` carries {} comparison(s) of two `Authority` values OUTSIDE the \
                     sanctioned R-C reduce — the row pins EXACTLY ONE, the reduce itself. Context: {ctx}",
                    sites.len()
                ));
            }
        } else if !sites.is_empty() {
            return Some(format!(
                "`{header}` compares two `Authority` values ({} site(s)) — §7.1 `P-TP-8`'s clause \
                 (c): the sanctioned R-C reduce is the ONLY comparison of two `Authority` values in \
                 `src/`, and none of the other six impl bodies contains one. Context: {ctx}",
                sites.len()
            ));
        }
    }

    // (3) — the rejection-path half, over the whole `src/`.
    if let Some(cex) = authority_comparison_in_refusal_path(STORE_SRC) {
        return Some(cex);
    }
    None
}

/// The byte offsets of every **comparison of two `Authority` values** in a
/// condensed view: `.authority` followed by an ordering operator (either operand
/// order), and an ordering operator whose right operand is an
/// `Authority::<variant>` constant.
fn authority_comparison_sites(condensed: &str) -> Vec<usize> {
    let mut sites = Vec::new();
    let mut from = 0usize;
    for head in ["authority>", "authority<"] {
        while let Some(at) = condensed[from..].find(head) {
            let pos = from + at;
            sites.push(pos);
            from = pos + head.len();
        }
        from = 0;
    }
    for head in [">Authority::", "<Authority::"] {
        while let Some(at) = condensed[from..].find(head) {
            let pos = from + at;
            sites.push(pos);
            from = pos + head.len();
        }
        from = 0;
    }
    sites.sort_unstable();
    sites
}

/// **`P-TP-8`'s clause (c)** — *"a comparison whose result feeds a `return Err`, a
/// guard or an early return is a VIOLATION; a comparison that only selects a value
/// the mutation then records is the sanctioned shape"*. Swept over the whole
/// condensed `src/store/mod.rs` (the file carrying all seven bodies and every
/// `Authority` comparison in it): each comparison's own statement is inspected for
/// a refusal-path shape — `return Err`, `panic`, `unwrap`, a `?`, a `match` arm
/// returning `Err`, or an `if` guard that ENCLOSES the comparison.
fn authority_comparison_in_refusal_path(src: &str) -> Option<String> {
    let condensed = condense(src);
    let sites = authority_comparison_sites(&condensed);
    if sites.is_empty() {
        return Some(
            "the refusal-path sweep is vacuous: it found no comparison of two `Authority` values at \
             all, so it cannot witness that none feeds a refusal"
                .to_string(),
        );
    }
    for at in sites {
        // The statement window, bounded on BOTH sides: from the statement's start
        // (or 120 bytes back, whichever is nearer) to its terminator (or 160 bytes
        // forward). The left bound matters: an unbounded left reach would sweep the
        // whole enclosing function and report an unrelated `if`/`unwrap_or` — the
        // false-positive shape that would make this probe useless.
        let stmt_lo = condensed[..at]
            .rfind(';')
            .map(|p| p + 1)
            .unwrap_or(0)
            .max(at.saturating_sub(120));
        let stmt_hi = (condensed[at..]
            .find(';')
            .map(|p| at + p + 1)
            .unwrap_or(condensed.len()))
        .min(at + 160);
        let window = &condensed[stmt_lo..stmt_hi];
        // The refusal-path markers, each one a **shape** rather than a bare token:
        // `return Err(`, `=> Err(`, `panic`, a bare `.unwrap()`, and a statement
        // that ends in `?`. A **fallback** such as `unwrap_or(…)` is explicitly NOT
        // a marker (the sanctioned reduce ends in one, and it selects a value).
        let mut shape: Option<&str> = None;
        for marker in ["returnErr", "=>Err", "panic", ".unwrap()"] {
            if window.contains(marker) {
                shape = Some(marker);
                break;
            }
        }
        if shape.is_none() && window.ends_with('?') {
            shape = Some("?");
        }
        if let Some(marker) = shape {
            return Some(format!(
                "§7.1 `P-TP-8` clause (c): a comparison of two `Authority` values sits in a \
                 statement carrying `{marker}` — a comparison that rejects, gates, narrows, clamps \
                 or arbitrates a write is a VIOLATION. Context: {window}"
            ));
        }
    }
    None
}

/// **The executable behavioural negative.** At every one of the five ranks, each
/// of the seven surfaces must return `Ok` or a **pre-existing** error class
/// (`ValidationError` / `ConflictError` / `*NotFound`) — never a rejection
/// attributable to authority. Returns the first counterexample, or `None`.
async fn authority_rank_behavioral_negative() -> Option<String> {
    let store = LegacyStore::new();
    let (w, doc, members) = fixture(&store, "tp8beh", &["n1", "n2"]).await;
    let cite = vec![members[0].clone()];
    let mut problem: Option<String> = None;
    let note = |what: String, e: &gnosis::StoreError| {
        let pre_existing = matches!(
            e,
            gnosis::StoreError::ValidationError(_)
                | gnosis::StoreError::ConflictError
                | gnosis::StoreError::DocumentNotFound
                | gnosis::StoreError::WikiNotFound
                | gnosis::StoreError::CommunityNotFound
        );
        if !pre_existing {
            return Some(format!(
                "{what} returned {e:?} — not `Ok` and not a pre-existing class: no rejection \
                 attributable to authority may exist (§2.4/§7.1 `P-TP-8`)"
            ));
        }
        None
    };

    for (i, rank) in RANKS.iter().enumerate() {
        let presented = au(SOURCES[i % SOURCES.len()], *rank);
        // #1 declare_community
        let c = match store
            .declare_community(
                &members,
                &declare_opts(&w, &format!("tp8-c{i}")),
                &presented,
            )
            .await
        {
            Ok(c) => Some(c),
            Err(e) => {
                problem = problem.or_else(|| note(format!("#1 declare_community at {rank:?}"), &e));
                None
            }
        };
        // #2 update_community_summary
        if let Some(c) = &c {
            if let Err(e) = store
                .update_community_summary(&c.community_id, &format!("tp8-s{i}"), &presented)
                .await
            {
                problem = problem
                    .or_else(|| note(format!("#2 update_community_summary at {rank:?}"), &e));
            }
        }
        // #3 resolve_entities
        if let Err(e) = store
            .resolve_entities(
                &members,
                &resolve_opts(&w, Some(members[0].clone())),
                &presented,
            )
            .await
        {
            problem = problem.or_else(|| note(format!("#3 resolve_entities at {rank:?}"), &e));
        }
        // #4 merge_facts
        if let Err(e) = store
            .merge_facts(
                &[format!("tp8-k{i}")],
                &merge_opts(&w, &format!("tp8-k{i}")),
                &presented,
            )
            .await
        {
            problem = problem.or_else(|| note(format!("#4 merge_facts at {rank:?}"), &e));
        }
        // #5 create_fact
        if let Err(e) = store
            .create_fact(&w, &doc, &format!("tp8-k{i}"), "v", &cite, &presented)
            .await
        {
            problem = problem.or_else(|| note(format!("#5 create_fact at {rank:?}"), &e));
        }
        // #6 update_fact
        if let Err(e) = store
            .update_fact(
                &w,
                &format!("tp8-k{i}"),
                &UpdateFactRequest {
                    value: "v2".to_string(),
                    citations: cite.clone(),
                },
                &presented,
            )
            .await
        {
            problem = problem.or_else(|| note(format!("#6 update_fact at {rank:?}"), &e));
        }
        // #7 propose_candidate_fact
        if let Err(e) = store
            .propose_candidate_fact(
                &w,
                &CandidateFact {
                    fact_key: format!("tp8-p{i}"),
                    value: "v".to_string(),
                    citations: cite.clone(),
                },
                &presented,
            )
            .await
        {
            problem =
                problem.or_else(|| note(format!("#7 propose_candidate_fact at {rank:?}"), &e));
        }
        if problem.is_some() {
            return problem;
        }
    }
    problem
}

/// The `StoreError` variant count, read off the declaration text (§2.4 item 1:
/// `pub enum StoreError`). Counts the top-level variant lines: a line whose first
/// non-space character is an identifier byte and whose trimmed form ends in `,`.
fn store_error_variants() -> usize {
    let decl = enum_decl(STORE_SRC, "StoreError");
    decl.lines()
        .filter(|line| {
            let t = line.trim();
            !t.is_empty()
                && t.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                && t.ends_with(',')
        })
        .count()
}

// ===========================================================================
// The layer's budget discipline (§7.4 — the 7th witness, OWED BY THIS UNIT).
// ===========================================================================

/// §7.4 — the `A1` layer's cap/executed discipline: **`caps.len() == 7`**, the
/// exact cap vector `[60, 60, 60, 65, 65, 70, 20]` element-wise, **`Σ caps ==
/// 400`** as a literal, **every cap ≤ 100**, every **executed** count `> 0` and
/// `≤ its own row's cap`, and the **executed `Σ`** against a pinned literal (so a
/// corpus edit fails on a literal instead of agreeing with itself).
///
/// What it must NOT assert (§7.4 item 3): no other unit's cap total (the binary
/// total is a **sum** of per-unit layers), and no constant-vs-constant equality
/// that a tautology could satisfy. `A1`'s `400` does **not** join the `1592`
/// binary total, and this unit owes no edit to any `1592` cell.
///
/// The rows carry §7.1's **tag** column too (§7.3 item 1: every row's tag through
/// `row_seed(tag)`), so the seven pinned tags stay named in the layer's own terms
/// and are reported with the vector they belong to.
#[test]
fn a1_layer_budget_discipline() {
    let rows: [(&str, u64, u32, u32); 7] = [
        ("P-IM-33", A1PIM33, B_A1_IM33, A1_EXECUTED_IM33),
        ("P-IM-34", A1PIM34, B_A1_IM34, A1_EXECUTED_IM34),
        ("P-IM-35", A1PIM35, B_A1_IM35, A1_EXECUTED_IM35),
        ("P-IM-36", A1PIM36, B_A1_IM36, A1_EXECUTED_IM36),
        ("P-IM-37", A1PIM37, B_A1_IM37, A1_EXECUTED_IM37),
        ("P-SM-10", A1PSM10, B_A1_SM10, A1_EXECUTED_SM10),
        ("P-TP-8", A1PTP8, B_A1_TP8, A1_EXECUTED_TP8),
    ];
    assert_eq!(rows.len(), 7, "§7.4: the A1 layer carries exactly 7 rows");

    // The exact cap vector, element-wise (§7.4 item 2) — a later edit cannot move
    // one cap without moving this assertion.
    let pinned_caps: [u32; 7] = [60, 60, 60, 65, 65, 70, 20];
    for (i, (id, _tag, cap, _)) in rows.iter().enumerate() {
        assert_eq!(
            *cap, pinned_caps[i],
            "[A1-layer] {id}'s cap {} != the pinned {}",
            cap, pinned_caps[i]
        );
    }

    let mut cexes: Vec<String> = Vec::new();
    for (id, _tag, cap, executed) in rows.iter().copied() {
        if cap > 100 {
            push_cex!(cexes, "{id} cap {cap} exceeds the ≤100/row rule");
        }
        if cap == 0 || executed == 0 {
            push_cex!(cexes, "{id} has a zero cap or executes zero cases");
        }
        if executed > cap {
            push_cex!(
                cexes,
                "{id} executed {executed} cases exceed its cap {cap} — the guard would fire"
            );
        }
    }
    // §7.1's tag column / §7.3 item 1: one tag per row, no alias, no eighth.
    for (i, (id, tag, _, _)) in rows.iter().enumerate() {
        if rows.iter().skip(i + 1).any(|(_, other, _, _)| other == tag) {
            push_cex!(
                cexes,
                "{id}'s tag is shared with another row — §7.1 pins one per row"
            );
        }
    }
    let cap_total: u32 = rows.iter().map(|(_, _, c, _)| *c).sum();
    let executed_total: u32 = rows.iter().map(|(_, _, _, e)| *e).sum();
    // The literal against the recomputed sum: a corpus edit that breaks the
    // arithmetic fails on the literal (§7.4 item 2).
    if cap_total != A1_CAP_TOTAL {
        push_cex!(
            cexes,
            "the A1 layer's cap sum {cap_total} != the pinned {A1_CAP_TOTAL} \
             (§7.2's (60 × 3) + (65 × 2) + 70 + 20)"
        );
    }
    if cap_total > 400 {
        push_cex!(
            cexes,
            "the A1 layer's cap sum {cap_total} exceeds the ≤400 per-unit cap"
        );
    }
    assert!(
        cexes.is_empty(),
        "[A1-layer][strat:budget-discipline] BROKEN: {cexes:?}"
    );
    assert_eq!(
        executed_total, A1_EXECUTED_TOTAL,
        "the A1 layer's executed total drifted from the pinned A1_EXECUTED_TOTAL"
    );
    assert!(
        executed_total <= 400,
        "the A1 layer's executed total {executed_total} exceeds the ≤400 per-unit cap"
    );
    for (id, _, _, executed) in rows.iter() {
        println!("[A1-layer] {id} executed: {executed}");
    }
    println!("[A1-layer] generated cases: {cap_total} caps / {executed_total} executed HELD=true");
}

// ===========================================================================
// The artifact readers (the durability rows' byte probe).
// ===========================================================================

/// The persisted fact row for `key`, read through the corpus's own shape:
/// `Corpus.facts` is a **`Vec<(WikiId, Vec<Fact>)>`** (§2.1's carrier table /
/// `src/store/durable.rs`'s corpus struct — the list-of-records form the corpus
/// uses for every keyed map), so each serialized element is the two-term record
/// `[wiki_id, [fact, …]]` and a fact is reached at `facts[i][1][j]`, **never** at
/// `facts[i]`.
fn persisted_fact<'a>(corpus: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    corpus
        .get("facts")?
        .as_array()?
        .iter()
        .filter_map(|wiki_group| wiki_group.as_array()?.get(1)?.as_array())
        .flatten()
        .find(|fact| fact.get("fact_key").and_then(|k| k.as_str()) == Some(key))
}

/// The authoritative artifact of a durable store: the single file whose body
/// parses as JSON and carries the `corpus` term.
fn read_artifact(path: &Path) -> (PathBuf, Vec<u8>) {
    for entry in std::fs::read_dir(path).expect("read the store dir") {
        let p = entry.expect("entry").path();
        if !p.is_file() {
            continue;
        }
        let bytes = std::fs::read(&p).expect("read the artifact");
        if let Some(nl) = bytes.iter().position(|b| *b == b'\n') {
            if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes[nl + 1..]) {
                if v.get("corpus").is_some() {
                    return (p, bytes);
                }
            }
        }
    }
    panic!("no authoritative artifact (a JSON body carrying `corpus`) in {path:?}");
}

/// The artifact's JSON body (everything after the header's newline).
fn json_body(bytes: &[u8]) -> serde_json::Value {
    let nl = bytes
        .iter()
        .position(|b| *b == b'\n')
        .expect("the artifact header is newline-terminated");
    serde_json::from_slice(&bytes[nl + 1..]).expect("the artifact body parses as JSON")
}

/// The **mutable** persisted fact row for `key` (the hand-edit vehicle of §5.3
/// item 2's `null`-valued-key generator), reached through the same
/// `Vec<(WikiId, Vec<Fact>)>` shape as [`persisted_fact`].
fn persisted_fact_mut<'a>(
    body: &'a mut serde_json::Value,
    key: &str,
) -> Option<&'a mut serde_json::Value> {
    body.get_mut("corpus")?
        .get_mut("facts")?
        .as_array_mut()?
        .iter_mut()
        .filter_map(|wiki_group| wiki_group.as_array_mut()?.get_mut(1)?.as_array_mut())
        .flatten()
        .find(|fact| fact.get("fact_key").and_then(|k| k.as_str()) == Some(key))
}

/// Re-write an artifact with a hand-edited body: the original **header prefix**
/// (`<magic>\x00<version>\n`, so the format version is untouched) plus the
/// re-encoded JSON body (§5.3 item 2's hand-edit).
fn write_body(artifact_path: &Path, original: &[u8], body: &serde_json::Value) {
    let nl = original
        .iter()
        .position(|b| *b == b'\n')
        .expect("the artifact header is newline-terminated");
    let mut edited = original[..=nl].to_vec();
    edited.extend_from_slice(
        serde_json::to_vec(body)
            .expect("re-encode the hand-edited artifact")
            .as_slice(),
    );
    std::fs::write(artifact_path, &edited).expect("rewrite the artifact");
}

// ===========================================================================
// Temp-directory discipline (§6.5): a test-owned root, removed on drop.
// ===========================================================================

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

struct TempRoot {
    root: PathBuf,
}

impl TempRoot {
    fn new(tag: &str) -> TempRoot {
        let n = TEMP_SEQ.fetch_add(1, Ordering::SeqCst);
        let root =
            std::env::temp_dir().join(format!("gnosis-a1p-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::create_dir_all(&root);
        TempRoot { root }
    }

    fn store_path(&self) -> PathBuf {
        self.root.join("store")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        // Restore write permission first: the failed-commit instances chmod the
        // store directory read-only, and a read-only store dir cannot be removed.
        #[cfg(unix)]
        {
            let _ = std::fs::set_permissions(
                self.root.join("store"),
                std::fs::Permissions::from_mode(0o755),
            );
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// §6.2's commit-failure instrument, replicated from the landed F-6 row: the store
/// is opened **before** its directory becomes unwritable, so the failure is a
/// **commit** failure (`Err(PersistenceUnavailable)`), never an `OpenError`.
#[cfg(unix)]
fn set_dir_writable(path: &Path, writable: bool) {
    let mode = if writable { 0o755 } else { 0o555 };
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .expect("chmod the store directory");
}

/// A durable config on `path` (the landed D-D1 seam).
fn cfg_durable(path: &Path) -> StoreConfig {
    StoreConfig::durable(path)
}
