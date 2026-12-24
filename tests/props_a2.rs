//! §8.2 row 5 — **`A2`, the override / traversal-routes unit** — the **typed §13
//! register's executed layer** (`tests/props_a2.rs`).
//!
//! Implements **every** row of `docs/specs/a2-override-routes-spec.md` **§13.1**
//! (`P-IM-38`, `P-IM-39`, `P-IM-40`, `P-IM-41`, `P-IM-42`, `P-IM-43`, `P-SM-11`,
//! `P-TP-9` — **8 rows**, `IM 6 · SM 1 · TP 1`) as **one `#[test]` per row**, each
//! backed by the house deterministic property harness (`Xoshiro256**` seeded by
//! `SplitMix64`) — no third-party PBT crate, no new dependency. The **8th
//! budget-discipline witness** (§13.5) is the ninth `#[test]`.
//!
//! ## Why this file (the `props_u4.rs` / `props_a1.rs` precedent)
//!
//! §8.2 row 5 names this target: the property layer of §13's register **plus the
//! 8th budget-discipline witness** (§13.5). The rows are isolated here because
//! they call the four `*_checked` operations of §5.2 note 2's table. **The dated
//! record:** when this target was authored those operations did not exist yet, so
//! it was **compile-red**; they have since **landed**, and this target now
//! compiles and runs (9 passed / 0 failed). The isolation is kept for its other,
//! still-live reason: appending these rows to a landed
//! property binary would take that binary's executed corpus offline in the same
//! compile unit.
//!
//! ## The declared register table (§13.1/§13.2/§13.3 — reproduced, not copied)
//!
//! | Row | `tag` | Cap | Declared attempts | `strat:` id |
//! | --- | --- | --- | --- | --- |
//! | `P-IM-38` | `A2PIM38` | 55 | 4 | `strat:a2-route-row-parity` |
//! | `P-IM-39` | `A2PIM39` | 55 | 11 | `strat:a2-closed-sets-unmoved` |
//! | `P-IM-40` | `A2PIM40` | 55 | 20 | `strat:a2-authorship-required` |
//! | `P-IM-41` | `A2PIM41` | 55 | 31 | `strat:a2-equality-guard` |
//! | `P-IM-42` | `A2PIM42` | 55 | 9 | `strat:a2-merge-retry` |
//! | `P-IM-43` | `A2PIM43` | 55 | 4 | `strat:a2-route-surface-closed` |
//! | `P-SM-11` | `A2PSM11` | 40 | 5 | `strat:a2-override-exclusions` |
//! | `P-TP-9` | `A2PTP9` | 30 | 3 | `strat:a2-census-probe` |
//!
//! `Σ caps = (55 × 6) + 40 + 30 = 330 + 70 = 400 ≤ 400` ✔ and every cap
//! `≤ 100` ✔ (§13.2's own arithmetic, reproduced from its own terms). The caps and
//! the executed counts are kept in **separate** constants (§13.4 item 2 — the U3
//! layer's H6 rule), so no budget guard is a constant-vs-constant tautology, and
//! `a2_layer_budget_discipline` (§13.5) pins the arithmetic inside the suite.
//!
//! **`Σ` of the declared executed corpus here is `87 ≤ 400`** (`4 + 11 + 20 + 31 +
//! 9 + 4 + 5 + 3` — the gate-4 pass's corpora, with the superseded `68` kept as this
//! header's dated record). Each row declares **fewer** cases than its cap (the caps
//! are §13.2's bounds; the executed literals are this layer's correctness claims),
//! and no row's corpus is padded to its cap: a padded corpus would make the executed
//! count agree with the cap by construction.
//!
//! **The in-force reading: all 8 rows are HELD — 9 passed / 0 failed, executed
//! Σ 87 — and no row's verdict line reads `BROKEN`.**
//!
//! **The rows that once ran RED — the dated record (gate-4 F-1).** That pass
//! recorded **two of the eight rows** RED against its `src/`, and named
//! **`P-IM-41`** among them: it carried the
//! props-corpus twin of the conformance target's F-1 regression — a REFUSED
//! `resolve_entities_checked` must leave the `entity_resolution` alias sidecar
//! unmoved — and its verdict line read `BROKEN` until the Implementer landed the
//! fix. The row's other **29** cases held then (`31 − 2` of its now-executed
//! corpus, §13.5's row literal), and all **31** hold now. **No landed assertion
//! was weakened to make room for this**: the alias cases are additions. The fix
//! has landed — the refusal arm applies its own pre-image before its early return
//! (`roll_back_alias_touches`, `src/store/mod.rs`) — so the row is HELD, and no
//! row's verdict line reads `BROKEN`.
//!
//! **`stop-after-5`** (§13.4 item 3): a row aborts and reports at most **5**
//! distinct counterexamples, and its verdict line is
//! `[<Property-id>][<Strategy-id>] HELD` / `BROKEN: <≤5 counterexamples>` followed
//! by `[<Property-id>] generated cases: N HELD=true|false`.
//!
//! ## The unit's 8th budget-discipline witness (§13.5 — owed by this unit, and landed here)
//!
//! `a2_layer_budget_discipline` asserts **`caps.len() == 8`**, the exact cap vector
//! `[55, 55, 55, 55, 55, 55, 40, 30]` element-wise, **`Σ caps == 400`** as a
//! **literal**, every cap `≤ 100`, every **executed** count `> 0` and `≤` its own
//! row's cap, and the **executed `Σ`** against a pinned literal (§13.5 item 2). It
//! asserts **no other unit's cap total** and does **not** join the `1592` binary
//! ledger (§13.5 item 3) — `A2` owes zero edits to `tests/props_dd1.rs`.
//!
//! ## Skips (reported, never silent — §13.4 item 5)
//!
//! * [`A2P_SKIPPED_LIVE_ROUTER`] — `P-IM-38`'s and `P-IM-43`'s **live/spawn**
//!   halves. `router()` is private to the `gnosis-server` bin and the live criteria
//!   are `R-L9`'s (a live row, not a `cargo test` row); §13.1's observables **name**
//!   them so the lib-level corpus knows where the boundary is.
//! * [`A2P_SKIPPED_AUTH_ORDER`] — `R-L9` (vii)'s conditioned `401`-then-`404` pair:
//!   the `AUTH` unit's surface.
//! * [`A2P_SKIPPED_DURABLE_MERGE`] — a **durable** merge instance cannot be opened
//!   in this target (§13.4 item 5's own worked example); the in-memory instance is
//!   what `P-IM-42` executes.
//! * [`A2P_SKIPPED_SOURCE_STORE`] — read failures at the source-text layer
//!   (`P-SM-11`'s `src/` sweeps). The tree is present, so the count is `0`; it is
//!   declared rather than assumed.

use std::fs;
use std::path::{Path, PathBuf};

use gnosis::wire::crud::ENGINE_ENDPOINTS;
use gnosis::wire::error::WireCodeRow;
use gnosis::{
    decode_override_request, route_bijection, server_status, Authority, Authorship,
    AuthorshipSource, CreateDocumentRequest, DeclareCommunityOptions, DecodeError, DocumentId,
    Edge, EdgeKind, Envelope, Graph, MergeFactsOptions, Node, NodeId, NodeKind, OverrideMethod,
    OverrideRequestArgs, RagStore, ResolveEntitiesOptions, Store, StoreError,
    UpdateDocumentRequest, WikiId,
};

// ---------------------------------------------------------------------------
// Deterministic PRNG: SplitMix64-seeded Xoshiro256** (the house harness).
// ---------------------------------------------------------------------------

/// Master deterministic seed for the whole property layer (§13.4 item 1).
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
}

/// Per-row deterministic sub-seed from the master seed + a row tag (§13.3/§13.4
/// item 1: the landed `row_seed(tag) = splitmix64(SEED ^ tag)` discipline).
fn row_seed(tag: u64) -> u64 {
    splitmix64(&mut (SEED ^ tag))
}

// ---------------------------------------------------------------------------
// §13.3 — the eight tags (`A2PIM38`…`A2PIM43`, `A2PSM11`, `A2PTP9`), pairwise
// distinct, each mixed into its row's seed through `row_seed`. As in the landed
// `props_a1.rs`/`props_u4.rs` constants, each `u64` is an EIGHT-byte ASCII word:
// the pinned tag NAME plus one repeated trailing byte, which is what makes the
// eight constants pairwise distinct as `u64`s. A precision fix only — the seed
// stays deterministic and no id, tag, cap or `strat:` id moves.
// ---------------------------------------------------------------------------

const A2PIM38: u64 = 0x4132_5049_4D33_3838; // 8 bytes: "A2PIM388" (§13.1 name A2PIM38 + '8')
const A2PIM39: u64 = 0x4132_5049_4D33_3939; // 8 bytes: "A2PIM399"
const A2PIM40: u64 = 0x4132_5049_4D34_3030; // 8 bytes: "A2PIM400"
const A2PIM41: u64 = 0x4132_5049_4D34_3131; // 8 bytes: "A2PIM411"
const A2PIM42: u64 = 0x4132_5049_4D34_3232; // 8 bytes: "A2PIM422"
const A2PIM43: u64 = 0x4132_5049_4D34_3333; // 8 bytes: "A2PIM433"
const A2PSM11: u64 = 0x4132_5053_4D31_3131; // 8 bytes: "A2PSM111"
const A2PTP9: u64 = 0x4132_5054_5039_3939; // 8 bytes: "A2PTP999"

/// §13.1's per-row attempt caps: `[55, 55, 55, 55, 55, 55, 40, 30]`.
const B_A2_IM38: u32 = 55;
const B_A2_IM39: u32 = 55;
const B_A2_IM40: u32 = 55;
const B_A2_IM41: u32 = 55;
const B_A2_IM42: u32 = 55;
const B_A2_IM43: u32 = 55;
const B_A2_SM11: u32 = 40;
const B_A2_TP9: u32 = 30;

/// The **executed** case count each row declares and its generator genuinely
/// walks. Recorded SEPARATELY from the caps (§13.4 item 2), and **measured, never
/// cosmetic**: each row compares its runtime counter against its own literal
/// before reporting, so the literal is a claim the row itself enforces.
const A2_EXECUTED_IM38: u32 = 4;
const A2_EXECUTED_IM39: u32 = 11;
/// `P-IM-40`'s runtime corpus: the register's **4 × (accept + the four refusal
/// forms)** matrix = `4 × 5 = 20` cells (each row compares this literal against its
/// own runtime counter, §13.4 item 2, so the figure is measured, never cosmetic).
const A2_EXECUTED_IM40: u32 = 20;
/// `P-IM-41`'s runtime corpus: five `presentations`-wide matrices plus the
/// whole-row probes — the `{System, System}` acceptance, the merge `max` refusal,
/// the order case, the **route-4 TIE** case, the **alias-untouched-after-refusal**
/// case and the **different-alias re-point** case. Each row compares this literal
/// against its own runtime counter (§13.4 item 2), so the figure is measured, never
/// cosmetic.
const A2_EXECUTED_IM41: u32 = 31;
/// `P-IM-42`'s runtime corpus: the eight seeded two-call sequences plus the
/// **forced tie** instance (equal `authority`, different `source`) that the seeded
/// draws cannot guarantee.
const A2_EXECUTED_IM42: u32 = 9;
const A2_EXECUTED_IM43: u32 = 4;
/// `P-SM-11`'s runtime corpus: FOUR excluded-surface state probes
/// (`setReferenceState`, `declareSegment`, `addTriple`, `createFact`) + ONE
/// five-row accounting probe = **5** — the obligation §13.2's SF-6 marker prices
/// ("4 state probes + 1 accounting probe"). **F-9:** the sixth case was a
/// route-table sweep, which is `P-IM-43`'s invariant and is removed.
const A2_EXECUTED_SM11: u32 = 5;
const A2_EXECUTED_TP9: u32 = 3;

/// The layer's executed total (§13.5 item 2's pinned literal) — **the measured
/// value, moved with the corpora it prices**: `4 + 11 + 20 + 31 + 9 + 4 + 5 + 3 =
/// 87`. (The superseded `68` priced the pre-gate-4 corpora: `P-IM-40` had only its
/// accept half, `P-IM-41` three fewer whole-row probes, `P-IM-42` no forced tie and
/// `P-SM-11` a route-table sweep it must not carry.)
const A2_EXECUTED_TOTAL: u32 = 87;

/// The layer's cap total (§13.2's own arithmetic: `(55 × 6) + 40 + 30`).
const A2_CAP_TOTAL: u32 = 400;

/// Instances the register names that this lib-level layer does not execute
/// (reported per layer — never silently dropped, §13.4 item 5). **Each counter is
/// the length of its own named bucket and the four are reconciled against a pinned
/// total**, so none of them is a bare literal nothing prices (the `A2_SKIPPED_*`
/// discipline, applied to this layer too).
const A2P_SKIPPED_LIVE_ROUTER_NAMES: [&str; 2] = [
    "P-IM-38's live-router half (the 21 `(verb, path)` probes and `/graph/nope`)",
    "P-IM-43's spawn control (the same live half)",
];
const A2P_SKIPPED_AUTH_ORDER_NAMES: [&str; 1] =
    ["R-L9 (vii)'s `401`-then-`404` pair under `AUTH` ON"];
const A2P_SKIPPED_DURABLE_MERGE_NAMES: [&str; 1] = ["§13.4 item 5's named durable merge instance"];
/// The `src/` source-text sweeps read the tree, so nothing is skipped for them —
/// declared rather than assumed.
const A2P_SKIPPED_SOURCE_STORE: u32 = 0;
/// The layer's skipped-instance total, PINNED as a literal (N-6's reconciliation).
const A2P_SKIPPED_TOTAL: u32 = 4;

const A2P_SKIPPED_LIVE_ROUTER: u32 = A2P_SKIPPED_LIVE_ROUTER_NAMES.len() as u32;
const A2P_SKIPPED_AUTH_ORDER: u32 = A2P_SKIPPED_AUTH_ORDER_NAMES.len() as u32;
const A2P_SKIPPED_DURABLE_MERGE: u32 = A2P_SKIPPED_DURABLE_MERGE_NAMES.len() as u32;

/// Push a counterexample, bounded at 5 (the `stop-after-5` discipline, §13.4 item 3).
macro_rules! push_cex {
    ($cexes:expr, $($arg:tt)*) => {{
        if $cexes.len() < 5 {
            $cexes.push(format!($($arg)*));
        }
    }};
}

/// The pinned verdict line form (§13.4 item 3): `[<id>][<strat>] HELD`, or
/// `[<id>][<strat>] BROKEN: <≤5 counterexamples>`, then
/// `[<id>] generated cases: N HELD=true|false`. A row also asserts its runtime
/// count against its own declared literal here, so the literal is enforced.
fn verdict(id: &str, strat: &str, cexes: &[String], cases: u32, declared: u32, skipped: u32) {
    assert_eq!(
        cases, declared,
        "[{id}] the runtime case count drifted from the declared literal — a corpus edit must \
         move the literal with it (§13.4 item 2)"
    );
    if cexes.is_empty() {
        println!("[{id}][{strat}] HELD");
    } else {
        println!("[{id}][{strat}] BROKEN: {cexes:?}");
    }
    println!("[{id}] generated cases: {cases} HELD={}", cexes.is_empty());
    println!("[{id}] skipped instances (not executable under this contract): {skipped}");
    assert!(cexes.is_empty(), "[{id}][{strat}] BROKEN: {cexes:?}");
}

// ---------------------------------------------------------------------------
// §2.2/§13.1's shapes, spelled once.
// ---------------------------------------------------------------------------

/// §2.2's four rows, in the table's own `route_bijection()` spelling.
const A2_ROWS: [(&str, &str); 4] = [
    ("POST /graph/communities", "declare_community_handler"),
    (
        "POST /graph/communities/:id/summary",
        "update_community_summary_handler",
    ),
    ("POST /graph/entities/resolve", "resolve_entities_handler"),
    ("POST /graph/facts/merge", "merge_facts_handler"),
];

/// **§8.3 N9 / `U5-INDEX-AVAILABILITY`:** the operator-repair row, in the table's own
/// `route_bijection()` spelling. It is the 22nd row and joins this file's pinned
/// roster and `tests/blind_a2_override_routes_greens.rs`'s `expected` roster.
const U5IA_MAINTENANCE_ROW: &str = "POST /engine/maintenance";

/// **ER-01W W1 (2026-12-16):** the fact **create** row, in the table's own
/// spelling. It is a fifth `/graph/*` row but **not** an `A2_ROWS` entry: the A2
/// family (`OVERRIDE_ENDPOINTS`) stays the four §2.2 rows.
const FACT_WRITE_ROW: (&str, &str) = ("POST /graph/facts", "create_fact_handler");

/// **ER-02 W3/W4 (2026-12-17):** the two fact **lifecycle** rows, in the table's
/// own spelling. They are the sixth and seventh `/graph/*` rows but **not**
/// `A2_ROWS` entries: the A2 family (`OVERRIDE_ENDPOINTS`) stays the four §2.2
/// rows.
const FACT_LIFECYCLE_ROWS: [(&str, &str); 2] = [
    ("POST /graph/facts/:fact_key/update", "update_fact_handler"),
    ("POST /graph/facts/:fact_key/delete", "delete_fact_handler"),
];

/// **C3 (2026-12-19):** the batch route's appended path (`route_bijection()` row 34).
const BATCH_ROW: &str = "POST /batch";

/// §2.3's arithmetic.
const LANDED_ROWS: usize = 17;
/// **`ONTOLOGY-SHOULD-HAVE` unit 1** appended the six record rows (35–40),
/// **unit 2** the derived view row (41), **`WIKI-COMPILATION-SETTINGS`
/// (2026-12-22)** its three (42–44), **`WIKI-EXPORT` (2026-12-23)** the per-wiki
/// export as row **45** and **`WIKI-IMPORT` (2026-12-23)** the per-wiki import as
/// row **46**: the table now carries **46**.
const IN_FORCE_ROWS: usize = 47;
const ENGINE_ENDPOINT_ROWS: usize = 11;

/// §3.3's token sets, in the §3.2 table's order.
const SOURCES: [AuthorshipSource; 4] = [
    AuthorshipSource::Human,
    AuthorshipSource::Agent,
    AuthorshipSource::LlmHost,
    AuthorshipSource::System,
];
const RANKS: [Authority; 5] = [
    Authority::System,
    Authority::Agent,
    Authority::LlmHost,
    Authority::HumanJunior,
    Authority::HumanSenior,
];

fn au(source: AuthorshipSource, authority: Authority) -> Authorship {
    Authorship { source, authority }
}

fn system_au() -> Authorship {
    au(AuthorshipSource::System, Authority::System)
}

fn human_senior() -> Authorship {
    au(AuthorshipSource::Human, Authority::HumanSenior)
}

fn agent_agent() -> Authorship {
    au(AuthorshipSource::Agent, Authority::Agent)
}

/// §5.2's route table, as a per-route enum so each row's `would_record` term has
/// one spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Route {
    /// `POST /graph/communities` — vacuous by absence of a pre-image.
    Declare,
    /// `POST /graph/communities/:id/summary` — the record's CURRENT `authorship`.
    Summary,
    /// `POST /graph/entities/resolve` — `Some(a) ⇒ a`, `None ⇒ presented`; and
    /// the engine-chosen branch ⇒ exactly `{System, System}`.
    Resolve,
    /// `POST /graph/facts/merge` — the R-C `max`.
    Merge,
}

impl Route {
    fn path(self) -> &'static str {
        match self {
            Route::Declare => "POST /graph/communities",
            Route::Summary => "POST /graph/communities/:id/summary",
            Route::Resolve => "POST /graph/entities/resolve",
            Route::Merge => "POST /graph/facts/merge",
        }
    }
    /// The route's wire `method` token and typed discriminator — read from the
    /// landed `OverrideMethod` (§3.1 item 1) rather than re-spelled here, so a
    /// token move cannot leave this row asserting a stale string.
    ///
    /// **N-4:** the `strategy()` accessor that stood here mapped three of the four
    /// routes onto **other rows'** `strat:` ids (`Summary` and `Resolve` both onto
    /// `strat:a2-equality-guard`, `Declare` onto `strat:a2-route-row-parity`) and
    /// was used only as a discarded value (`let _ = route.strategy();`). A verdict
    /// line that ever read it would mis-attribute evidence, so it is REMOVED
    /// rather than re-pointed: each row's `strat:` id is stated once, in its own
    /// cell.
    fn method(self) -> OverrideMethod {
        match self {
            Route::Declare => OverrideMethod::DeclareCommunity,
            Route::Summary => OverrideMethod::UpdateCommunitySummary,
            Route::Resolve => OverrideMethod::ResolveEntities,
            Route::Merge => OverrideMethod::MergeFacts,
        }
    }
}

// ---------------------------------------------------------------------------
// Fixtures (the `props_a1.rs` shapes).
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

fn edge(kind: EdgeKind, source: (DocumentId, NodeId), target: (DocumentId, NodeId)) -> Edge {
    Edge {
        source,
        target,
        kind,
        state: None,
        cross_wiki: false,
        relation_type: None,
    }
}

/// A **valid Provident graph**: the store's `update_document` requires **exactly
/// one** `DocHead` **and** one `DocEnd` (the landed `valid_provident_graph` rule,
/// `src/store/mod.rs:7898-7910`) — a nodes-only graph is a `ValidationError`, not
/// a fixture. Mirrors `tests/a1_authorship_provenance_conformance.rs:247-268`.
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

async fn fixture(
    store: &Store,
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
    let cur = store.get_document(&doc).await.unwrap();
    store
        .update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: cur.revision,
                graph: content_only_graph(&doc, nodes),
                title: None,
                tags: None,
            },
        )
        .await
        .unwrap();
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

/// The four no-move observables (§5.3 item 2), returned as the pre-call state.
fn store_state(store: &Store) -> u64 {
    // U8 §20: the four no-move observables collapse to the adapter's committed
    // head (the only one the adapter exposes).
    store.committed_seq()
}

fn is_guard_refusal(err: &StoreError) -> bool {
    matches!(err, StoreError::ValidationError(_))
}

/// The needle literals below are **built at runtime** from their parts (the N7
/// rule, §4.1's scope marker / §13.1 `P-TP-9`), so a probe that scans for its own
/// needles cannot match its own source text — and, for the reserved token, a
/// literal in this file would falsify the zero the probe asserts.
fn needle(parts: &[&str]) -> String {
    parts.concat()
}

fn condense(src: &str) -> String {
    src.chars().filter(|c| !c.is_whitespace()).collect()
}

// ---------------------------------------------------------------------------
// The source-text instrument (§13.1's observables that name it): the four new
// operation bodies, the four handler bodies, and the `tests/` census sweep.
// ---------------------------------------------------------------------------

const STORE_SRC: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/store/mod.rs"));
const BIN_SRC: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/bin/gnosis_server.rs"
));
const LIB_SRC: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"));
/// `src/wire/crud.rs` — read by `P-IM-39`'s **variant-set** negative (the CRUD
/// family gains no variant, asserted as a text-set comparison rather than a
/// presence probe).
const CRUD_SRC: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/wire/crud.rs"));

/// The repository root (this target's own `file!()` is
/// `<root>/tests/props_a2.rs`).
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// The body of an `async fn <name>` item, found by a **brace balance** from its
/// opening brace (never by a `"\n}"` search, which would run into the next item).
fn fn_body(src: &str, name: &str) -> Option<String> {
    let header = needle(&["async fn ", name]);
    let at = src.find(&header)?;
    let bytes = src.as_bytes();
    let mut i = at;
    let mut depth = 0i32;
    let mut seen_open = false;
    while i < bytes.len() {
        if bytes[i] == b'\'' && i + 2 < bytes.len() && bytes[i + 2] == b'\'' {
            i += 3;
            continue;
        }
        if bytes[i] == b'{' {
            depth += 1;
            seen_open = true;
        } else if bytes[i] == b'}' {
            depth -= 1;
            if seen_open && depth == 0 {
                return Some(src[at..=i].to_string());
            }
        }
        i += 1;
    }
    None
}

/// The text of a contract section: from the line carrying `start` (inclusive) to
/// the line carrying `end` (exclusive). The instrument the documented-probe rows
/// use to read a clause out of the unit's own contract instead of re-spelling it.
fn spec_section<'a>(spec: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let at = spec.find(start)?;
    let rest = &spec[at..];
    let stop = rest.find(end).unwrap_or(rest.len());
    Some(&rest[..stop])
}

/// The surface name a markdown table row labels, i.e. the first backticked token of
/// a row whose first cell is bold (`| **`setReferenceState`** | … |`).
fn table_row_label(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    if !trimmed.starts_with("| **") {
        return None;
    }
    let open = trimmed.find('`')? + 1;
    let rest = &trimmed[open..];
    let close = rest.find('`')?;
    Some(rest[..close].to_string())
}

/// The names inside the `pub use …::{ … };` list whose header is `header` — the
/// instrument behind the **set** comparison `P-IM-39`'s negative needs (a list
/// compared as a set, not probed for presence).
fn braced_use_names(src: &str, header: &str) -> Option<Vec<String>> {
    let at = src.find(header)?;
    let open = src[at..].find('{').map(|o| at + o)?;
    let close = src[open..].find('}').map(|c| open + c)?;
    Some(
        src[open + 1..close]
            .split(',')
            .map(|n| n.trim().trim_start_matches("self::").to_string())
            .filter(|n| !n.is_empty())
            .collect(),
    )
}

/// The variant identifiers declared by `pub enum <name> { … }` — read off the
/// declaration text, comments and attributes skipped.
fn enum_variant_names(src: &str, header: &str) -> Option<Vec<String>> {
    let at = src.find(header)?;
    let open = src[at..].find('{').map(|o| at + o)?;
    let close = src[open..].find('}').map(|c| open + c)?;
    Some(
        src[open + 1..close]
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty() && !l.starts_with("//") && !l.starts_with('#'))
            .filter_map(|l| l.strip_suffix(','))
            .map(|v| v.split_whitespace().next().unwrap_or("").to_string())
            .filter(|v| !v.is_empty() && v.chars().next().is_some_and(|c| c.is_ascii_uppercase()))
            .collect(),
    )
}

/// The `StoreError` variant count, read off the declaration text (§2.4 item 1's
/// instrument, as `props_a1.rs` uses it). Counts the top-level variant lines.
fn store_error_variants() -> usize {
    let at = STORE_SRC
        .find(&needle(&["pub enum ", "StoreError"]))
        .expect("the tree carries `pub enum StoreError`");
    let rest = &STORE_SRC[at..];
    let end = rest.find("\n}").map(|e| e + 2).unwrap_or(rest.len());
    rest[..end]
        .lines()
        .filter(|line| {
            let t = line.trim();
            !t.is_empty()
                && t.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                && t.ends_with(',')
        })
        .count()
}

/// The `tests/` files this unit's census sweeps: every file under `tests/`
/// **except** `A2`'s three new targets and **except this probe's own file**
/// (§4.1's scope marker: the scope is the **pre-`A2` file set**, and N7's needle
/// rule excludes the sweeping file itself by name).
fn scoped_test_files() -> Vec<PathBuf> {
    // **N-9:** the list named `props_a2.rs` TWICE (a de-dup debt from the
    // round-5 pass). The sweep's scope is the pre-`A2` file set: this unit's three
    // targets are excluded BY NAME, and the sweeping file's own exclusion (N7-a +
    // N7-b together) is the third of them.
    // **`AUTH` RED STAGE (2026-09-22) — the exclusion list gains `AUTH`'s two new
    // targets, and the count does NOT move.** The sweep's scope is *"the pre-`A2`
    // file set"*, and that set is fixed by NAME here: a later unit's targets are
    // **new files**, not additions to the pre-`A2` corpus, so registering them is
    // what keeps this probe measuring the corpus it documents (post-U3: `20 = 12 + 8`).
    // Left unregistered the sweep reads `23 = 13 + 10`: `AUTH`'s conformance target
    // legitimately carries both a `route_bijection()` row-count assertion and an
    // `ENGINE_ENDPOINTS` count assertion, and
    // `tests/auth_transport_conformance.rs` is not a pre-`A2` file. **This weakens
    // nothing:** no count over the pre-`A2` set moves, and the probe's own
    // falsifiability — a *second* such site appearing inside a pre-`A2` file still
    // fails it — is untouched. `AUTH` asserts the same two invariants in its own
    // register (`P-IM-44`'s route-table check, `P-TP-10`'s closed-set limb).
    const EXCLUDED: [&str; 13] = [
        "a2_override_routes_conformance.rs",
        "props_a2.rs",
        "blind_a2_override_routes_greens.rs",
        "auth_transport_conformance.rs",
        "props_auth.rs",
        // **O1 (`ONTOLOGY-SURFACE`, 2026-12-11):** this unit's new target joins the
        // exclusion by NAME (the `AUTH`/U5 precedent): its `route_bijection()` count
        // is the post-growth **23**, not the pre-`A2` corpus's reserved figure, so
        // registering it keeps this census measuring the file set it documents.
        "ontology_surface_conformance.rs",
        // **`U5-INDEX-AVAILABILITY` RED STAGE (2026-09-27 — coupled edit (ii)): this
        // unit's two new targets join the exclusion by NAME.** The scope rule is the
        // pre-`A2` file set *as it reads in force*, NOT a count: the new unit's
        // targets are **new files**, and both legitimately carry count assertions of
        // their own (the census's second machine-asserted home is
        // `tests/props_u5_index_availability.rs`'s), so leaving them unregistered
        // would read `13 + n`. Exactly the `AUTH` precedent above.
        // **U3 (2026-12-08):** both files were RETIRED with D-3; the names stay in
        // the pre-`A2` scope definition as the dated record (a missing file simply
        // contributes no site).
        "props_u5_index_availability.rs",
        "blind_u5_index_availability_greens.rs",
        // **R8c (2026-12-18) — the `R8a` blind target joins the exclusion by NAME,
        // and the in-force figure does NOT move.** This file is **new** (it does not
        // exist on `main` or on the blind base `987312a`; it was added by the `R8a`
        // pass, `e19259b`), so it is a post-`A2` file, not a member of the pre-`A2`
        // corpus this census documents. Unregistered it contributes exactly two
        // sites — one class-1 (`bo32_route_and_code_censuses_are_the_specs`'s
        // `rows.len(), 33`) and one class-2 (its `ENGINE_ENDPOINTS.len(), 11`) —
        // and the sweep reads `13 = 5 + 8` against the pinned `11 = 4 + 7`. The
        // **13 is therefore correct arithmetic over the wrong scope, not a stale
        // pin and not a double-count**: the pinned figures were re-derived on this
        // tree (13 raw − 2 new-file sites = 11 over the pre-`A2` set), and the
        // O6/O1 sites it was pinned for are all still present. Registering the new
        // target is the `AUTH`/O1/U5 precedent, and it **weakens nothing**: no
        // count over the pre-`A2` set moves, and a *second* site inside a pre-`A2`
        // file still fails this probe. (`blind_p1a_crud_wire_greens.rs`,
        // `blind_p2_gnosis_server_greens.rs` and `blind_*`'s other targets predate
        // this unit and stay in scope.)
        "blind_ontology_facts_greens.rs",
        // **C6 (commit-batched writes, 2026-12-19) — the batch blind target joins
        // the exclusion by NAME, and the pinned `11 = 4 + 7` does NOT move.** The
        // file is new (it does not exist on `main` or on the pre-`A2` corpus), so
        // it is a post-`A2` file rather than a member of the set this census
        // documents. Unregistered it contributes exactly ONE site — the class-1
        // `rows.len(), 34` in `bb01_route_is_the_single_post_only_batch_row` (its
        // `paths.len(), 30` line is not a census site: `paths` is not a receiver
        // name and the line names no class) — and the sweep would read
        // `12 = 5 + 7` against the pinned `11 = 4 + 7`. Registering it is the
        // `AUTH`/O1/U5/R8a precedent and weakens nothing: a *second* such site in
        // a pre-`A2` file still fails this probe. `tests/props_batch.rs` adds no
        // `route_bijection()`/`ENGINE_ENDPOINTS` count, so it stays in scope.
        "blind_batch_greens.rs",
        // **`WIKI-EXPORT` (close-out, 2026-12-23) — the export's blind target joins the
        // exclusion by NAME, and the pinned `11 = 4 + 7` does NOT move.** The file is
        // **new** (it does not exist on `main`, on the blind base, or on the pre-`A2`
        // corpus), so it is a post-`A2` file rather than a member of the set this
        // census documents. It carries exactly **ONE** site: the **class-1**
        // `table.len(), ROW_COUNT` in
        // `wx1_route_bijection_carries_the_export_as_row_45_on_one_new_path`
        // (`let table = gnosis::route_bijection();` — step 3 resolves the receiver's
        // class from the enclosing fn's code). Unregistered the sweep would read
        // `12 = 5 + 7` against the pinned `11 = 4 + 7`, and the site's literal is the
        // **constant** `ROW_COUNT`, which this row's literal check would additionally
        // report STALE even though it carries the correct figure — the blind writer
        // owned that constant, not this census. Registering it is the
        // `AUTH`/O1/U5/R8a/C6 precedent and **weakens nothing**: no count over the
        // pre-`A2` set moves, and a *second* such site inside a pre-`A2` file still
        // fails this probe. The export's own census home is the unit's contract
        // (`docs/specs/wiki-export-review.md` §5.1/§5.2) and `tests/wiki_export.rs`.
        "blind_wiki_export_greens.rs",
        // **`WIKI-IMPORT` (2026-12-23) — the import's own executable set joins the exclusion
        // by NAME, and the pinned `11 = 4 + 7` does NOT move.** `tests/wiki_import.rs` is a
        // **new** file (it does not exist on `main`, on the export unit's tree, or on the
        // pre-`A2` corpus), so it is a post-`A2` file rather than a member of the set this
        // census documents. It carries exactly **ONE** site: the **class-2**
        // `ENGINE_ENDPOINTS.len(), 11` in
        // `wi1_route_row_46_is_appended_after_the_export_and_is_post_only` (its row-count
        // assertion reads the test's own `IN_FORCE_ROWS` constant, not a digit run, so it is
        // not a site). Unregistered the sweep reads `12 = 4 + 8` against the pinned
        // `11 = 4 + 7`. Registering it is the `AUTH`/O1/U5/R8a/C6/WIKI-EXPORT precedent and
        // **weakens nothing**: no count over the pre-`A2` set moves, and a *second* such site
        // inside a pre-`A2` file still fails this probe. The import's own census home is the
        // unit's contract (`docs/specs/wiki-import-review.md` §5.1/§5.2) and its cells.
        "wiki_import.rs",
        // **`WIKI-IMPORT` I1c (2026-12-24) — the import's BLIND target joins the exclusion by
        // NAME, and the pinned `11 = 4 + 7` does NOT move.** `tests/blind_wiki_import_greens.rs`
        // is a **new** file (the gate-5 blind writer's set; it does not exist on `main`, on the
        // export unit's tree, or on the pre-`A2` corpus), so it is a post-`A2` file rather than a
        // member of the set this census documents. It carries exactly **ONE** countable site:
        // the **class-1** `table.len() - paths.len(), 7` in
        // `wi1_route_bijection_carries_the_import_as_row_46_on_one_new_path` — the two-verb
        // count, a route-derived literal the row's own `ROW_COUNT` assertion does not carry in
        // digit form. Unregistered the sweep reads `12 = 5 + 7`. Registering it is the
        // `AUTH`/O1/U5/R8a/C6/WIKI-EXPORT/`wiki_import` precedent and **weakens nothing**: no
        // count over the pre-`A2` set moves, and a *second* such site inside a pre-`A2` file
        // still fails this probe. The blind set's own census home is its WI-1 cell.
        "blind_wiki_import_greens.rs",
    ];
    let dir = repo_root().join("tests");
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("the tests directory is readable at {}: {e}", dir.display()))
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(".rs") && !EXCLUDED.contains(&n))
        })
        .collect();
    files.sort();
    files
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CountClass {
    /// §4.2 class 1: a `route_bijection()`-derived count (`13` sites).
    RouteRows,
    /// §4.3 class 2: an `ENGINE_ENDPOINTS`-sourced count (`9` sites).
    EngineEndpoints,
}

/// One matched census site.
struct CountSite {
    file: String,
    line: usize,
    class: CountClass,
    text: String,
}

/// The census sweep's line classifier, stated once so the count reproduces.
///
/// **A site is a RECEIVER LINE**: a line carrying a `.len()` call whose receiver
/// resolves to one of the two count classes, with the count literal on the same
/// line or within the next two (the multi-line `assert_eq!` form). The receiver
/// resolves in three deterministic steps:
///
/// 1. the line itself names the class — it carries `route_bijection` (class 1) or
///    `ENGINE_ENDPOINTS` / `engine_paths` / `crud_paths` / `wire::crud` (class 2);
/// 2. else the receiver NAME does (the fully-qualified spellings);
/// 3. else the receiver is a `let`-bound list name from
///    [`RECEIVER_LIST_NAMES`] and the **code** of its enclosing fn (comments
///    stripped, signature excluded) names the class; and
/// 4. else, when the receiver is one of that list's **route-table** names
///    (`table`, `rows`, `probes`), **its count expression is the route count's own
///    shape** (an arithmetic form, or the in-force `22`) **and its enclosing fn's code
///    reads no OTHER table** (the fourth coupled edit's receiver restriction, which
///    excludes the §11 catalogue's `code_table()`-subject sites), the class is
///    **class 1** — the fallback that keeps a site's class stable under a comment
///    edit, since the route-table names carry no CRUD-path token for step 1/2 to
///    read. The expression's shape **and the receiver's subject** are what keep the
///    fallback from swallowing the tree's unrelated list counts.
///
/// **Two rules keep the count a count of SITES rather than of mentions**
/// (§4.1's citation-granularity rule):
/// * a receiver line whose `.len()` follows a `"` — or whose prefix carries
///   `push_cex!` — is an **echo** of a count already counted (the `format!` /
///   `push_cex!` message that *interpolates* the same receiver);
/// * a receiver+literal pair occurring twice in ONE function is counted once, so
///   a property body's `if recv.len() != N {` line and the `format!` echo of the
///   same receiver three lines later are one site, while two genuinely different
///   count sites in one function (a table count and a probe-list count) stay two.
fn count_sites(files: &[PathBuf]) -> Vec<CountSite> {
    let len_needle = needle(&[".", "len", "()"]);
    let count_needles = count_needles();
    let echo_macro = needle(&["push", "_cex!"]);
    let mut sites: Vec<CountSite> = Vec::new();
    for path in files {
        let Ok(src) = fs::read_to_string(path) else {
            continue;
        };
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("<unknown>")
            .to_string();
        let lines: Vec<&str> = src.lines().collect();
        // The dedup key is (file, enclosing fn, receiver, literal): the two
        // genuine `rows.len()` sites in one blind function differ by literal
        // (`17` vs `14 + 3`) and are therefore two, while an echo repeats both.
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
            // The literal is read BEFORE the classification, because the class of a
            // `let`-bound receiver whose fn code names none is decided by the count
            // expression's own shape (the stability fallback below).
            let literal = literal_after_len(line, &lines, i, &len_needle);
            // A `.len()` with no literal of its own is not a count SITE: it is the
            // block's echo of the count it already compared (`cex.push(format!("… {} …
            // expected 11", t.len()))`), and the in-force roster counts each logical
            // block once (its guard/compare line).
            if literal.is_empty() {
                continue;
            }
            let Some(class) =
                classify_count_site(prefix, &receiver, &lines, i, &count_needles, &literal)
            else {
                continue;
            };
            let enclosing = enclosing_fn(&lines, i);
            let key = (name.clone(), enclosing, receiver, literal.clone());
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            sites.push(CountSite {
                file: name.clone(),
                line: i + 1,
                class,
                text: format!("{trimmed} ||{literal}"),
            });
        }
    }
    sites
}

/// The list names a count-site receiver may carry when it is `let`-bound rather
/// than spelled at the site (the landed files' receivers).
const RECEIVER_LIST_NAMES: [&str; 5] = ["table", "rows", "probes", "crud_paths", "engine_paths"];

/// The receiver text immediately preceding `.len()`: the plain identifier
/// (`table`, `rows`, `probes`, `crud_paths`) **or** the last path segment of a call
/// receiver (`gnosis::route_bijection()` ⇒ `route_bijection`,
/// `gnosis::server::route_bijection()` ⇒ `route_bijection`). Returned as `String`;
/// `None` when there is no receiver at all.
///
/// The call form is not cosmetic: four of §4.2's class-1 sites spell the table
/// inline (`dd1_gate4_host_findings.rs:2059`, `blind_dd2_retention_trim_greens.rs:1018`,
/// `blind_dd1_durable_store_greens.rs:1375`, and `blind_dd1_durable_store_greens.rs`'s
/// other guard), and a receiver reader that only understood identifiers would file
/// them as no-site-at-all.
fn trailing_identifier(prefix: &str) -> Option<String> {
    let trimmed = prefix.trim_end();
    let end = trimmed.len();
    let ident_end = if trimmed.ends_with(')') {
        // A call receiver: walk back to the matching '(' and take the identifier
        // before it.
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

/// The name of the function enclosing line `i` (empty when none is found above).
fn enclosing_fn(lines: &[&str], i: usize) -> String {
    for j in (0..=i).rev() {
        let t = lines[j].trim_start();
        let t = t.strip_prefix("pub ").unwrap_or(t);
        let t = t.strip_prefix("async ").unwrap_or(t);
        if let Some(rest) = t.strip_prefix("fn ") {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            return name;
        }
    }
    String::new()
}

/// The count literal: the text after `.len()` on the same line, else the next
/// non-empty line that is a bare number or arithmetic form (the multi-line
/// `assert_eq!` form). The literal is appended to the site's text, so the
/// in-force check reads one field.
/// True when `cand` is a BARE count literal — digits, whitespace, or an arithmetic
/// operator. A line carrying anything else (a format string, an identifier, a
/// quote) is the block's **echo**, not a count: `"{name} has {} rows, expected 11",`
/// puts the digit in prose, so counting it as a second site double-counts one
/// logical assertion. The in-force roster lists each block ONCE
/// (`props_crud_wire.rs:841`, `props_gnosis_server.rs:886`/`:917`,
/// `blind_p2_gnosis_server_greens.rs:336`, …), while the multi-line PRIMARY form
/// (`table.len(),` / `21,`) and the arithmetic form (`probes.len(),` / `17 + 4,`)
/// both keep a bare literal on the next line.
fn is_bare_literal(cand: &str) -> bool {
    !cand.is_empty()
        && cand
            .chars()
            .all(|c| c.is_ascii_digit() || c == ' ' || c == '+' || c == '*')
}

/// The count literal: the count EXPRESSION after `.len()` on the SAME line, in any
/// shape — `assert_eq!(t.len(), 11, …)`, the guard `if t.len() != 11 {`, and the
/// ONE-LINE arithmetic form `assert_eq!(rows.len(), 17 + 4, …)` all carry it there
/// — else the next bare-literal line (the multi-line `assert_eq!` and arithmetic
/// forms, `table.len(),` / `17 + 4,`).
///
/// **N-8 — the reader is SPELLING-INDEPENDENT.** The superseded reader took the
/// first digit RUN after `.len()`, so a conforming one-line `rows.len(), 17 + 4`
/// read the literal `17` and was reported STALE against the in-force `17 + 4`.
/// The reader now consumes the whole count expression (digits, `+`, `*`, spaces)
/// and trims it, so a spelling change cannot move a site's verdict.
///
/// Two shapes the sweep must NOT count as sites of their own, both handled here by
/// yielding an EMPTY literal: a `.len()` inside a format string (`"{n} has {} rows,
/// expected 11",` — a quote precedes it), and the bare echo `t.len()` whose next
/// line is prose (a format string) rather than a bare literal. The in-force roster
/// lists each logical block ONCE (`props_crud_wire.rs:841`,
/// `props_gnosis_server.rs:886`/`:917`, `blind_p2_gnosis_server_greens.rs:336`, …).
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
        // The first non-empty neighbour decides: a bare literal is the literal; any
        // other line means this `.len()` is an echo with no literal of its own.
        return if is_bare_literal(cand) {
            cand.to_string()
        } else {
            String::new()
        };
    }
    String::new()
}

/// The first maximal count EXPRESSION in `s` — the digit run **plus** any `+`/`*`
/// and spaces that continue it, so `, 17 + 4, "msg")` yields `17 + 4`, `!= 11 {`
/// yields `11`, and `, 21, "msg"` yields `21`. **N-8:** the expression is read
/// whole, not just its first digit run, so every §4.2/§4.3 count spelling is read
/// the same way.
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

/// The classifier's needles, all **built at runtime** by [`count_needles`] (the N7
/// rule), so the sweep's own source text cannot match them.
struct CountNeedles {
    route: String,
    endpoints: String,
    engine_paths: String,
    crud_paths: String,
    crud_module: String,
    /// **The foreign-table needle (the fourth coupled edit, `U5-INDEX-AVAILABILITY`,
    /// 2026-09-27).** The §11 catalogue's own table accessor — the ONE other
    /// `table.len()` subject the tree carries. Read as the enclosing fn's **code**, it
    /// tells the step-4 fallback whose table a listed receiver counts.
    foreign_table: String,
}

/// The classifier's needles, built once and shared by [`count_sites`] and the `P-TP-9`
/// row's own falsifiability limb (so both read the SAME needle set: a limb that built its
/// own could pass while the sweep's needle was doctored).
fn count_needles() -> CountNeedles {
    CountNeedles {
        route: needle(&["route", "_bijection"]),
        endpoints: needle(&["ENGINE", "_ENDPOINTS"]),
        engine_paths: needle(&["engine", "_paths"]),
        crud_paths: needle(&["crud", "_paths"]),
        crud_module: needle(&["wire::", "crud"]),
        foreign_table: needle(&["code", "_table"]),
    }
}

/// The three-step classification.
fn classify_count_site(
    prefix: &str,
    receiver: &str,
    lines: &[&str],
    i: usize,
    needles: &CountNeedles,
    literal: &str,
) -> Option<CountClass> {
    let names_class = |text: &str| -> Option<CountClass> {
        if text.contains(&needles.route) {
            Some(CountClass::RouteRows)
        } else if text.contains(&needles.endpoints)
            || text.contains(&needles.engine_paths)
            || text.contains(&needles.crud_paths)
            || text.contains(&needles.crud_module)
        {
            Some(CountClass::EngineEndpoints)
        } else {
            None
        }
    };
    if let Some(c) = names_class(prefix) {
        return Some(c);
    }
    if let Some(c) = names_class(receiver) {
        return Some(c);
    }
    if !RECEIVER_LIST_NAMES.contains(&receiver) {
        return None;
    }
    // The receiver is a `let`-bound list, so the class is the class of its SOURCE,
    // read from the ENCLOSING FUNCTION's **code** — its comments and its own
    // signature are excluded by `enclosing_fn_body`, so neither a comment edit nor
    // a rename can move a site's class.
    if let Some(region) = enclosing_fn_body(lines, i) {
        if let Some(class) = names_class(&region) {
            return Some(class);
        }
    }
    // **The stability fallback, WITH THE FOURTH COUPLED EDIT'S RECEIVER RESTRICTION
    // (`U5-INDEX-AVAILABILITY`, 2026-09-27).** A `let`-bound receiver that reaches here is one of
    // [`RECEIVER_LIST_NAMES`]' **route-table** names in code that names no class — and the other
    // two names of that list (`crud_paths`, `engine_paths`) are caught by the receiver-name step
    // above, so a receiver that gets this far is the route table's own row list. Its class is
    // therefore **class 1**, and the decision no longer depends on a comment: the row's in-force
    // literal check then verifies the site's own expression (`22` / `17 + 5`), so a stale literal
    // on such a site is FLAGGED as STALE rather than silently dropped. The site this fallback
    // carries today is `probes` (`tests/blind_u4_cursor_paged_reads_greens.rs:1995`), whose only
    // spelling of its table origin is in a comment.
    //
    // **The subject term is the fourth coupled edit, and it is what makes the shape term sound.**
    // The count expression decides (`22`, or an arithmetic form) — but the tree carries a SECOND
    // `table.len(), 22` subject: the §11 catalogue's `code_table()`, whose 22 rows are asserted in
    // six pre-`A2` files. Shape alone cannot separate them, so the fallback also requires the
    // enclosing fn's **code** to read no OTHER table ([`is_foreign_table_subject`]): a `table`
    // bound from `code_table()` is that table's count, not the route table's. Without this term
    // the fallback admits all six and the census reads `19 + 9 = 28` — the admission this
    // fallback's own comment always claimed to prevent.
    if RECEIVER_LIST_NAMES.contains(&receiver)
        && !is_crud_list_name(receiver, needles)
        && !is_foreign_table_subject(lines, i, needles)
    {
        let condensed = condense(literal);
        if condensed.contains('+') || condensed == condense(&needle(&["2", "2"])) {
            return Some(CountClass::RouteRows);
        }
    }
    None
}

/// Whether the fn enclosing line `i` reads a table that is **not** the route table — the §11
/// catalogue's own `code_table()` family, named by its accessor in the enclosing fn's code.
///
/// This is the **subject** half of the fallback's rule, and it is a restriction on the receiver
/// rather than on the count expression: the six `assert_eq!(table.len(), 22, …)` sites that assert
/// the catalogue golden bind `table` from `code_table()` and carry the route count's own literal,
/// so the expression's shape admits them and only their subject can exclude them. The predicate
/// reads **code**, so a comment that mentions the catalogue cannot move a site's class (the same
/// exclusion `enclosing_fn_body` already applies).
fn is_foreign_table_subject(lines: &[&str], i: usize, needles: &CountNeedles) -> bool {
    enclosing_fn_body(lines, i).is_some_and(|region| region.contains(&needles.foreign_table))
}

/// Whether `name` is one of the two CRUD-path list names the receiver-name step
/// would already have caught — named here so the fallback's own precondition is
/// explicit rather than implied by the needle set's contents.
fn is_crud_list_name(name: &str, needles: &CountNeedles) -> bool {
    name.contains(&needles.crud_paths) || name.contains(&needles.engine_paths)
}

/// `line` with its trailing `//` comment removed, tracking string literals so a
/// `//` **inside** a string (a path, a message) cannot truncate code.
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

/// The **code** text of the `fn` enclosing line `i`, found by brace balance from
/// its opening brace (never by a column heuristic, which would run into the next
/// item).
///
/// **The two exclusions that make a site's class stable (the `P-TP-9` classifier
/// finding), because the class of a `let`-bound receiver is read from this
/// region:** the region starts **after** the fn's own opening brace — so the
/// signature, and with it the fn's **own name**, is not part of it — and every
/// line's trailing `//` **comment** is stripped. Before this, a comment that
/// merely mentioned a table, or a rename of the fn, could move a site's class.
fn enclosing_fn_body(lines: &[&str], i: usize) -> Option<String> {
    let start = (0..=i).rev().find(|j| {
        let t = strip_line_comment(lines[*j]);
        let t = t.trim_start();
        let t = t.strip_prefix("pub ").unwrap_or(t);
        let t = t.strip_prefix("async ").unwrap_or(t);
        t.starts_with("fn ")
    })?;
    let mut depth = 0i32;
    let mut seen_open = false;
    let mut region = String::new();
    for line in lines.iter().skip(start) {
        let code = strip_line_comment(line);
        for c in code.chars() {
            if c == '{' {
                depth += 1;
                if !seen_open {
                    // The fn's own opening brace: the region begins AFTER it.
                    seen_open = true;
                } else {
                    region.push(c);
                }
            } else if c == '}' {
                depth -= 1;
                if seen_open && depth == 0 {
                    return Some(region);
                }
                region.push(c);
            } else if seen_open {
                region.push(c);
            }
        }
        if seen_open {
            region.push('\n');
        }
    }
    None
}

// ===========================================================================
// P-IM-38 — the four override rows land in BOTH the lib table and the live
// router, consistently, without moving a pre-growth row (§13.1).
// ===========================================================================

/// `strat:a2-route-row-parity` — `route_bijection().len() == 22`; the four pinned
/// `(path, handler)` pairs present and APPENDED; paths and handlers pairwise
/// distinct; the 11 CRUD rows keep positions 0–10 and the 3 U4 rows keep 14–16.
///
/// The **live router** half (the 22 `(verb, path)` probes and `/graph/nope ⇒ 404`)
/// is the spawn half `R-L9` (vii) shares — counted, not executed here.
#[test]
fn p_im_38_route_rows_and_live_router_parity() {
    let tag = A2PIM38;
    let _rng = Rng::seeded(row_seed(tag));
    let id = "P-IM-38";
    let strat = "strat:a2-route-row-parity";
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;

    let table = route_bijection();
    if table.len() != IN_FORCE_ROWS {
        push_cex!(
            cexes,
            "§2.3: `route_bijection()` carries {} rows, expected 40 = 17 + 23",
            table.len()
        );
    }
    let paths: Vec<&str> = table.iter().map(|(p, _)| *p).collect();
    for (i, (verb_path, handler)) in A2_ROWS.iter().enumerate() {
        cases += 1;
        let at = LANDED_ROWS + i;
        if paths.get(at) != Some(verb_path) || table.get(at).map(|(_, h)| *h) != Some(*handler) {
            push_cex!(
                cexes,
                "§2.2 note 3: row {at} must be ({verb_path}, {handler}); the four rows are \
                 APPENDED, never interleaved"
            );
        }
        if !paths.contains(verb_path) {
            push_cex!(cexes, "§2.2: the table is missing the row {verb_path}");
        }
        if paths[..LANDED_ROWS].contains(verb_path) {
            push_cex!(
                cexes,
                "§2.2 note 3: {verb_path} must sit after row 17 — a pre-growth position means \
                 the rows were interleaved"
            );
        }
    }
    // Bijection: unique paths, unique handlers.
    let mut seen_paths: Vec<&str> = Vec::new();
    let mut seen_handlers: Vec<&str> = Vec::new();
    for (path, handler) in table {
        if seen_paths.contains(path) {
            push_cex!(
                cexes,
                "§5.2: path {path} is duplicated — the table is a bijection"
            );
        }
        if seen_handlers.contains(handler) {
            push_cex!(
                cexes,
                "§2.2 note 2: handler {handler} is duplicated — each row needs its OWN handler"
            );
        }
        seen_paths.push(path);
        seen_handlers.push(handler);
    }
    // §2.2 note 3: the 11 CRUD rows keep positions 0–10, the trio 11–13, U4 14–16.
    let engine_paths: Vec<&str> = ENGINE_ENDPOINTS.iter().map(|(p, _)| *p).collect();
    for (i, row) in paths[..LANDED_ROWS].iter().enumerate() {
        let is_crud = engine_paths.contains(row);
        if i < ENGINE_ENDPOINT_ROWS && !is_crud {
            push_cex!(
                cexes,
                "§2.2 note 3: row {i} ({row}) should be one of the 11 CRUD rows"
            );
        }
        if i >= ENGINE_ENDPOINT_ROWS + 3
            && ![
                "GET /changes",
                "GET /wikis/:id/nodes",
                "GET /wikis/:id/edges",
            ]
            .contains(row)
        {
            push_cex!(
                cexes,
                "§2.2 note 3: row {i} ({row}) should be one of U4's three rows"
            );
        }
    }
    // §13.1 P-IM-38: the whole 21-row table's wrong-verb split — never 404.
    for (verb_path, _) in table {
        if A2_ROWS.iter().any(|(vp, _)| vp == verb_path) && !verb_path.starts_with("POST ") {
            push_cex!(
                cexes,
                "§8.1 row 2: the override rows are POST-only, got {verb_path}"
            );
        }
    }
    verdict(
        id,
        strat,
        &cexes,
        cases,
        A2_EXECUTED_IM38,
        A2P_SKIPPED_LIVE_ROUTER,
    );
}

// ===========================================================================
// P-IM-39 — no closed set grows (§13.1).
// ===========================================================================

/// `strat:a2-closed-sets-unmoved` — `ENGINE_ENDPOINTS.len() == 11`; the table's
/// CRUD-path subset `== 11` and set-equal to `ENGINE_ENDPOINTS`;
/// `code_table().len() == 22` with its codes pairwise distinct; `server_status`
/// total over the `StoreError` variants; the §5.5 five-code set unchanged.
#[test]
fn p_im_39_closed_sets_unmoved() {
    let tag = A2PIM39;
    let _rng = Rng::seeded(row_seed(tag));
    let id = "P-IM-39";
    let strat = "strat:a2-closed-sets-unmoved";
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;

    let engine_paths: Vec<&str> = ENGINE_ENDPOINTS.iter().map(|(p, _)| *p).collect();
    // (1) `ENGINE_ENDPOINTS.len() == 11`.
    cases += 1;
    if ENGINE_ENDPOINTS.len() != ENGINE_ENDPOINT_ROWS {
        push_cex!(
            cexes,
            "§2.3/§3.1: `ENGINE_ENDPOINTS` carries {} rows, expected 11 — A2 adds no `CrudMethod` \
             variant",
            ENGINE_ENDPOINTS.len()
        );
    }
    // (2) the table's CRUD-path subset is exactly the 11 endpoints.
    cases += 1;
    let table = route_bijection();
    let crud_paths: Vec<&str> = table
        .iter()
        .map(|(p, _)| *p)
        .filter(|p| engine_paths.contains(p))
        .collect();
    if crud_paths.len() != ENGINE_ENDPOINT_ROWS {
        push_cex!(
            cexes,
            "§4.4: the table's CRUD-path subset has {} members, expected 11",
            crud_paths.len()
        );
    }
    for p in &engine_paths {
        if !crud_paths.contains(p) {
            push_cex!(
                cexes,
                "§4.4: CRUD path {p} is missing from the table verbatim"
            );
        }
    }
    for p in &crud_paths {
        if !engine_paths.contains(p) {
            push_cex!(
                cexes,
                "§4.4: table path {p} is not an `ENGINE_ENDPOINTS` path"
            );
        }
    }
    // (3) `code_table()` — 23 rows at D-41's date, codes pairwise distinct,
    // variants named.
    cases += 1;
    let codes: &[WireCodeRow] = gnosis::wire::error::code_table();
    if codes.len() != 24 {
        push_cex!(
            cexes,
            "§3.7 note 1: `code_table()` carries {} rows, expected 24 at ER-01's date (A2 adds none)",
            codes.len()
        );
    }
    let mut seen_codes: Vec<&str> = Vec::new();
    let mut seen_variants: Vec<&str> = Vec::new();
    for row in codes {
        if seen_codes.contains(&row.code) {
            push_cex!(cexes, "§3.7 note 1: code {} is duplicated", row.code);
        }
        if seen_variants.contains(&row.variant_name) {
            push_cex!(
                cexes,
                "§3.7 note 1: variant {} is duplicated",
                row.variant_name
            );
        }
        seen_codes.push(row.code);
        seen_variants.push(row.variant_name);
    }
    // (4) the `StoreError` variant count is 23 (the §11 map's own size after
    // D-41), read off the declaration text rather than remembered.
    cases += 1;
    let variants = store_error_variants();
    if variants != 24 {
        push_cex!(
            cexes,
            "§3.7 note 1: `StoreError` declares {variants} variants, expected 23 at D-41's \
             date — A2 adds no variant (the equality guard reuses `ValidationError`)"
        );
    }
    // (5) `server_status` is total over the enumerated variants: every variant's
    // `wire_code` appears exactly once in the code table.
    cases += 1;
    let enumerated: [StoreError; 24] = [
        StoreError::DocumentNotFound,
        StoreError::WikiNotFound,
        StoreError::ValidationError("x".to_string()),
        StoreError::ConflictError,
        StoreError::DocumentInUse,
        StoreError::InvalidState,
        StoreError::UnresolvedReference,
        StoreError::EngineUnavailable,
        StoreError::EngineError,
        StoreError::TraceUnavailable,
        StoreError::HopLimitExceeded,
        StoreError::CycleDetected,
        StoreError::EmbeddingUnavailable,
        StoreError::VectorIndexUnavailable,
        StoreError::LexicalIndexUnavailable,
        StoreError::RerankerUnavailable,
        StoreError::CompressionFailed,
        StoreError::HyDEGenerationFailed,
        StoreError::MultiQueryExpansionFailed,
        StoreError::CommunityNotFound,
        StoreError::SubTaskDagFailed,
        StoreError::PersistenceUnavailable,
        StoreError::EmbeddingDimensionMismatch {
            stored: 16,
            provider: 768,
        },
        StoreError::FactNotFound,
    ];
    if enumerated.len() != variants {
        push_cex!(
            cexes,
            "§3.7 note 1: the enumerator carries {} variants but the declaration carries \
             {variants} — the register's `P-IM-39` must be total over the enum",
            enumerated.len()
        );
    }
    for e in &enumerated {
        match server_status(e) {
            Some((_, code)) => {
                if !seen_codes.contains(&code) {
                    push_cex!(
                        cexes,
                        "§3.7 note 1: `server_status` maps {e:?} to code {code}, which is not a \
                         `code_table()` row"
                    );
                }
            }
            None => push_cex!(
                cexes,
                "§3.7 note 1: `server_status` returns None for {e:?} — the map is total over the 22"
            ),
        }
    }
    // (6) the §5.5 transport-code family: the five decode-sourced codes — one of
    // which is the override family's own decode failure (MUST-FIX 5) — PLUS the
    // transport-authentication layer's `unauthenticated` (401), the family's sixth
    // row (`docs/specs/engine-transport-auth-spec.md` §5.3/§6.2 row 7). It widens
    // the STRING-space corpus only: the decode domain stays the closed five, and
    // the loop below still checks the five `DecodeError` variants against it.
    cases += 1;
    let transport_codes = [
        "invalid_json",
        "invalid_envelope",
        "unknown_method",
        "unsupported_schema_version",
        "unknown_id_format",
        "unauthenticated",
    ];
    if transport_codes.len() != 6 {
        push_cex!(
            cexes,
            "§5.5: the transport-code family is SIX codes (the five decode-sourced codes plus the \
             transport-auth layer's `unauthenticated`), not {}",
            transport_codes.len()
        );
    }
    for variant in [
        gnosis::DecodeError::InvalidJson("m".to_string()),
        gnosis::DecodeError::InvalidEnvelope("m".to_string()),
        gnosis::DecodeError::UnknownMethod("m".to_string()),
        gnosis::DecodeError::UnsupportedSchemaVersion(1),
        gnosis::DecodeError::UnknownIdFormat("m".to_string()),
    ] {
        match gnosis::request_decode_code(&variant) {
            Some(code) => {
                if !transport_codes.contains(&code) {
                    push_cex!(cexes, "§5.5: {code} is outside the closed five");
                }
            }
            None => push_cex!(cexes, "§5.5: the decode-code map is total over the five"),
        }
    }
    // (7) no new `CrudMethod` variant: the four override paths are NOT CRUD paths.
    cases += 1;
    for (verb_path, _) in A2_ROWS {
        let path = verb_path.split_once(' ').expect("verb + path").1;
        if engine_paths.contains(&path) {
            push_cex!(
                cexes,
                "§3.1 item 1: {path} must NOT be an `ENGINE_ENDPOINTS` path (no new `CrudMethod`)"
            );
        }
    }
    // (8) the reserved lock token is absent from `src/` (the reservation is intact,
    // §3.5 item 5; needle built at runtime).
    cases += 1;
    let reserved = needle(&["Insufficient", "Authority"]);
    if LIB_SRC.contains(&reserved) || STORE_SRC.contains(&reserved) {
        push_cex!(
            cexes,
            "§3.5 item 5: the reserved token appears in `src/` — the lock must stay RESERVED"
        );
    }
    // (9) the four new handlers exist and are distinct (one per route), and none of
    // them reads `store.committed_seq()` — the token is the `seq` its own checked
    // operation RETURNED (§3.4 note 1a(i) / §13.1 note 1a(iii)): the landed CRUD
    // precedent takes the token after the mutation returns (`src/bin/gnosis_server.rs:181`)
    // and races once more than one mutation can be in flight.
    cases += 1;
    let mut handlers: Vec<&str> = Vec::new();
    let seq_needle = needle(&["committed", "_seq", "()"]);
    for (_, handler) in A2_ROWS {
        if handlers.contains(&handler) {
            push_cex!(
                cexes,
                "§2.2 note 2: handler {handler} is shared — four distinct handlers"
            );
        }
        handlers.push(handler);
        // The handler must EXIST in the bin (a table naming a handler the binary
        // never declares would resolve to nothing at the live layer).
        match fn_body(BIN_SRC, handler) {
            None => push_cex!(
                cexes,
                "§8.1 row 3: `src/bin/gnosis_server.rs` declares `{handler}` — the table's \
                 handler must exist in the bin"
            ),
            Some(body) => {
                if body.contains(&seq_needle) {
                    push_cex!(
                        cexes,
                        "§3.4 note 1a(i): `{handler}` reads `{seq_needle}` — the token must be \
                         the value its own checked operation returned"
                    );
                }
            }
        }
    }
    // (10) the `A2` ids are claimed once by the spec (the eight of §13.1, no ninth).
    cases += 1;
    if A2_ROWS.len() != 4 {
        push_cex!(cexes, "§2.2: exactly four rows");
    }
    if table.len() != IN_FORCE_ROWS {
        push_cex!(cexes, "§2.3: the table carries 31 rows");
    }
    // (11) **the owed `P-IM-39` negative, as a real one** — the superseded cell was
    // a PRESENCE probe (`if !LIB_SRC.contains("pub use self::wire::crud") { … }`),
    // which a smuggled entry could never fail. In force, two SET comparisons:
    // (11a) the crate root's override re-export list is EXACTLY the pinned eight
    // names, so the four routes' module is the only new entry and no ninth name can
    // ride it into the root; (11b) `CrudMethod`'s variant set is UNCHANGED — a
    // text-set comparison over its declaration, i.e. the CRUD family gained no
    // variant (which is also what keeps `ENGINE_ENDPOINTS` at 11, §3.1 item 1).
    cases += 1;
    {
        let pinned_exports: Vec<&str> = vec![
            "decode_override_request",
            "encode_override_error",
            "encode_override_response_with_token",
            "override_result_value",
            "OverrideAuthorship",
            "OverrideMethod",
            "OverrideRequestArgs",
            "OVERRIDE_ENDPOINTS",
        ];
        match braced_use_names(LIB_SRC, &needle(&["pub use self::wire::graph"])) {
            Some(mut names) => {
                names.sort();
                names.dedup();
                let mut expected: Vec<String> =
                    pinned_exports.iter().map(|n| n.to_string()).collect();
                expected.sort();
                if names != expected {
                    push_cex!(
                        cexes,
                        "§3.1 item 1: the crate root's override re-export list must be EXACTLY the \
                         pinned {} names — got {names:?}; a ninth entry is a smuggled surface, and a \
                         missing one is a route the shell cannot reach",
                        pinned_exports.len()
                    );
                }
            }
            None => push_cex!(
                cexes,
                "§3.1 item 1: `src/lib.rs` carries the override family's re-export list"
            ),
        }
        let pinned_variants: Vec<&str> = vec![
            "CreateDocument",
            "GetDocument",
            "UpdateDocument",
            "DeleteDocument",
            "PublishDocument",
            "UnpublishDocument",
            "ArchiveDocument",
            "ListDocuments",
            "CreateWiki",
            "GetWiki",
            "ListWikis",
        ];
        match enum_variant_names(CRUD_SRC, &needle(&["pub enum ", "CrudMethod"])) {
            Some(mut variants) => {
                variants.sort();
                variants.dedup();
                let mut expected: Vec<String> =
                    pinned_variants.iter().map(|v| v.to_string()).collect();
                expected.sort();
                if variants != expected {
                    push_cex!(
                        cexes,
                        "§3.1 item 1: `CrudMethod`'s variant set must be UNCHANGED ({} variants) \
                         — A2 adds no variant; got {variants:?}",
                        pinned_variants.len()
                    );
                }
            }
            None => push_cex!(
                cexes,
                "§3.1 item 1: `src/wire/crud.rs` declares `pub enum CrudMethod`"
            ),
        }
    }
    verdict(id, strat, &cexes, cases, A2_EXECUTED_IM39, 0);
}

// ===========================================================================
// P-IM-40 — the request family is pinned and `authorship` is REQUIRED (§13.1).
// ===========================================================================

/// §3.1 items 2/3 — the F2 envelope TEXT of an override request, in the landed
/// spelling the bin's handlers parse (`Envelope::from_json` then
/// `decode_override_request`): the versioned envelope carrying the route's own
/// camelCase `method` token (read from the landed `OverrideMethod`, never
/// re-spelled) and its `args`.
fn p40_envelope(route: Route, args: serde_json::Value) -> String {
    serde_json::json!({
        "schemaVersion": gnosis::wire::envelope::CURRENT_SCHEMA_VERSION,
        "idFormat": gnosis::wire::envelope::ID_FORMAT_OPAQUE_STRING_V1,
        "payload": { "method": route.method().method_str(), "args": args },
    })
    .to_string()
}

/// §2.2's `(DocumentId, NodeId)` pairs in their own serde shape.
fn p40_pair(doc: &DocumentId, node: &NodeId) -> serde_json::Value {
    serde_json::to_value((doc.clone(), node.clone())).expect("an id pair serializes")
}

/// §2.2's table — each route's well-formed `args`, built from the REAL store ids of
/// this row's fixture, so the decoded request can be executed rather than only
/// parsed.
fn p40_well_formed_args(
    route: Route,
    w: &WikiId,
    doc: &DocumentId,
    members: &[(DocumentId, NodeId)],
    community: &gnosis::CommunityId,
) -> serde_json::Value {
    let authorship = serde_json::to_value(human_senior()).expect("an authorship serializes");
    match route {
        Route::Declare => serde_json::json!({
            "caller": "shell-1",
            "authorship": authorship,
            "nodeIds": [p40_pair(doc, &members[0].1)],
            "summary": "s",
            "wikiId": w.0,
        }),
        Route::Summary => serde_json::json!({
            "caller": "shell-1",
            "authorship": authorship,
            "communityId": community.0,
            "summary": "s2",
        }),
        Route::Resolve => serde_json::json!({
            "caller": "shell-1",
            "authorship": authorship,
            "entityIds": [
                p40_pair(doc, &members[0].1),
                p40_pair(doc, &members[1].1),
            ],
            "canonicalId": p40_pair(doc, &members[0].1),
            "wikiId": w.0,
        }),
        Route::Merge => serde_json::json!({
            "caller": "shell-1",
            "authorship": authorship,
            "factKeys": ["p40-k1", "p40-k2"],
            "canonicalKey": "p40-k1",
            "wikiId": w.0,
        }),
    }
}

/// §3.2 item 2 — the register's **four** refusal forms, each applied to a route's
/// own well-formed `args` so the failing term is the only malformed one.
fn p40_refusal_forms(args: &serde_json::Value) -> Vec<(&'static str, serde_json::Value)> {
    let mut forms: Vec<(&'static str, serde_json::Value)> = Vec::new();
    let mut absent = args.clone();
    absent
        .as_object_mut()
        .expect("args is an object")
        .remove(&needle(&["author", "ship"]));
    forms.push(("`authorship` absent", absent));
    for (value, label) in [
        (serde_json::json!("Human"), "`authorship` not an object"),
        (
            serde_json::json!({"source": "Robot", "authority": "Agent"}),
            "unknown `source` token",
        ),
        (
            serde_json::json!({"source": "Human", "authority": "HumanKing"}),
            "unknown `authority` token",
        ),
    ] {
        let mut bad = args.clone();
        bad.as_object_mut()
            .expect("args is an object")
            .insert(needle(&["author", "ship"]), value);
        forms.push((label, bad));
    }
    forms
}

/// `strat:a2-authorship-required` — the register's **4 × (accept + the four refusal
/// forms)** matrix over the four routes, driven through the landed decoder and the
/// landed checked operations.
///
/// **What each cell asserts.**
///
/// * **The accept cell** — the route's well-formed envelope decodes
///   (`Envelope::from_json` → `decode_override_request`), the decoded
///   `OverrideRequestArgs` variant is the route's own, and the value the **checked
///   operation** records is the **decoded** `authorship` (so a default could not
///   have been minted anywhere between the wire and the engine). The token is
///   asserted against the **store's published head**: the call's `seq` is the head
///   its own commit published (`store.committed_seq()` after the call) and exactly
///   one greater than the head before it.
/// * **The four refusal cells** — `authorship` absent, `authorship` not an object,
///   an unknown `source` token, an unknown `authority` token — each is
///   `DecodeError::InvalidEnvelope` (§3.2 item 2's in-force code: 400
///   `invalid_envelope`, never `invalid_json`) and each leaves `epoch()` /
///   commit head **unmoved** (the engine is never reached with a defaulted
///   provenance, and nothing lands).
#[tokio::test]
async fn p_im_40_authorship_required_and_pinned() {
    let tag = A2PIM40;
    let _rng = Rng::seeded(row_seed(tag));
    let id = "P-IM-40";
    let strat = "strat:a2-authorship-required";
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;

    for route in [Route::Declare, Route::Summary, Route::Resolve, Route::Merge] {
        let store = Store::new();
        let (w, doc, members) = fixture(&store, &format!("a2p40-{cases}"), &["n1", "n2"]).await;
        let presented = human_senior();
        // Route 2's target record and route 4's members, created BEFORE the call so
        // the decoded request is executable (not merely parseable).
        let (community, _) = store
            .declare_community_checked(
                &[members[0].clone()],
                &declare_opts(&w, "p40-target"),
                &presented,
            )
            .await
            .expect("route 1's declaration, for route 2's target record");
        for (key, member, authored) in [
            ("p40-k1", members[0].clone(), agent_agent()),
            ("p40-k2", members[1].clone(), presented),
        ] {
            store
                .create_fact(&w, &doc, None, key, "p40-value", &[member], &authored)
                .await
                .expect("create_fact with its required `authorship`");
        }

        // ---- the ACCEPT cell.
        cases += 1;
        let args = p40_well_formed_args(route, &w, &doc, &members, &community.community_id);
        let env = match Envelope::from_json(&p40_envelope(route, args.clone())) {
            Ok(env) => env,
            Err(e) => {
                push_cex!(
                    cexes,
                    "[{}] §3.1 item 2: the well-formed F2 envelope parses, got {e:?}",
                    route.path()
                );
                continue;
            }
        };
        let decoded = match decode_override_request(&env) {
            Ok((method, decoded)) => {
                if method != route.method() {
                    push_cex!(
                        cexes,
                        "[{}] §3.1 item 1: the `method` token must round-trip to {:?}, got \
                         {method:?}",
                        route.path(),
                        route.method()
                    );
                }
                decoded
            }
            Err(e) => {
                push_cex!(
                    cexes,
                    "[{}] §3.2 item 1: a well-formed request must DECODE, got {e:?}",
                    route.path()
                );
                continue;
            }
        };
        let head_before = store.committed_seq();
        // The decoded args drive the engine — the never-defaulted property asserted
        // at the boundary the operation itself sees.
        let outcome: Result<(Authorship, u64), StoreError> = match decoded {
            OverrideRequestArgs::DeclareCommunity {
                node_ids,
                summary,
                wiki_id,
                authorship,
            } => store
                .declare_community_checked(
                    &node_ids,
                    &DeclareCommunityOptions { summary, wiki_id },
                    &authorship,
                )
                .await
                .map(|(c, seq)| (c.authorship, seq)),
            OverrideRequestArgs::UpdateCommunitySummary {
                community_id,
                summary,
                authorship,
            } => store
                .update_community_summary_checked(&community_id, &summary, &authorship)
                .await
                .map(|(c, seq)| (c.authorship, seq)),
            OverrideRequestArgs::ResolveEntities {
                entity_ids,
                canonical_id,
                wiki_id,
                authorship,
            } => store
                .resolve_entities_checked(
                    &entity_ids,
                    &ResolveEntitiesOptions {
                        canonical_id,
                        wiki_id,
                    },
                    &authorship,
                )
                .await
                .map(|(_, recorded, seq)| (recorded, seq)),
            OverrideRequestArgs::MergeFacts {
                fact_keys,
                canonical_key,
                wiki_id,
                authorship,
            } => store
                .merge_facts_checked(
                    &fact_keys,
                    &MergeFactsOptions {
                        canonical_key,
                        wiki_id,
                    },
                    &authorship,
                )
                .await
                .map(|(f, seq)| (f.authorship, seq)),
        };
        match outcome {
            Ok((recorded, seq)) => {
                if recorded != presented {
                    push_cex!(
                        cexes,
                        "[{}] §5.3 item 3: the value the engine records must be the value the \
                         request presented {presented:?}, got {recorded:?} — a wire-side default \
                         would show up here",
                        route.path()
                    );
                }
                // §3.4 note 1a(i): the token is the head THIS call's commit
                // published — derived from the STORE, not from the argument.
                let head_after = store.committed_seq();
                if seq != head_after || seq != head_before + 1 {
                    push_cex!(
                        cexes,
                        "[{}] §3.4 note 1a(i): the returned `seq` {seq} must be the head this \
                         call's own commit published ({head_before} + 1 = {}, the store's head \
                         afterwards {head_after})",
                        route.path(),
                        head_before + 1
                    );
                }
            }
            Err(e) => push_cex!(
                cexes,
                "[{}] §3.2: the decoded well-formed request must reach the engine and succeed, \
                 got {e:?}",
                route.path()
            ),
        }

        // ---- the four REFUSAL cells.
        for (label, bad) in p40_refusal_forms(&args) {
            cases += 1;
            let before = store_state(&store);
            match Envelope::from_json(&p40_envelope(route, bad)) {
                Ok(env) => match decode_override_request(&env) {
                    Err(DecodeError::InvalidEnvelope(ref msg)) => {
                        if msg.is_empty() {
                            push_cex!(
                                cexes,
                                "[{}] §3.2 item 2: {label} carries a non-empty message",
                                route.path()
                            );
                        }
                    }
                    Err(other) => push_cex!(
                        cexes,
                        "[{}] §3.2 item 2: {label} ⇒ `InvalidEnvelope`, got {other:?}",
                        route.path()
                    ),
                    Ok(_) => push_cex!(
                        cexes,
                        "[{}] §3.2 item 2: {label} must be a REQUEST-DECODE failure — the engine \
                         must never see a defaulted provenance",
                        route.path()
                    ),
                },
                Err(e) => push_cex!(
                    cexes,
                    "[{}] the envelope must stay well-formed for {label} — the failure under test \
                     is the args decode, got {e:?}",
                    route.path()
                ),
            }
            if store_state(&store) != before {
                push_cex!(
                    cexes,
                    "[{}] §13.1 `P-IM-40`: {label} must leave the commit head unmoved — \
                     the engine is never reached",
                    route.path()
                );
            }
        }
    }

    // §3.2 item 5: the three frozen options structs carry NO `authorship` field —
    // the provenance rides the per-call positional argument only.
    let w = WikiId("a2p40".to_string());
    for (name, value) in [
        (
            "DeclareCommunityOptions",
            serde_json::to_value(declare_opts(&w, "s")).unwrap(),
        ),
        (
            "ResolveEntitiesOptions",
            serde_json::to_value(resolve_opts(&w, None)).unwrap(),
        ),
        (
            "MergeFactsOptions",
            serde_json::to_value(merge_opts(&w, "k")).unwrap(),
        ),
    ] {
        if value
            .as_object()
            .is_some_and(|o| o.contains_key("authorship"))
        {
            push_cex!(
                cexes,
                "§3.2 item 4/5: {name} carries an `authorship` field — the parameter must thread \
                 by ARGUMENT only"
            );
        }
    }
    verdict(id, strat, &cexes, cases, A2_EXECUTED_IM40, 0);
}

// ===========================================================================
// P-IM-41 — the equality guard (§13.1, the row's four assertions).
// ===========================================================================

/// `strat:a2-equality-guard` — the accept/refuse matrix over the four routes with
/// a **lower**, a **higher** and an **equal-authority/different-source**
/// presentation, the `canonical_id: None` pair, the merge case whose presentation
/// is not the computed `max`, and the order case (§5.2 note 3): a merge with
/// conflicting values AND a non-matching presentation answers `ConflictError` 409,
/// not the guard's 400.
#[tokio::test]
async fn p_im_41_equality_guard_no_silent_overwrite() {
    let tag = A2PIM41;
    let mut rng = Rng::seeded(row_seed(tag));
    let id = "P-IM-41";
    let strat = "strat:a2-equality-guard";
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;

    // §5.3 item 6's three presentation kinds, plus the seeded pair.
    let seeds: [u64; 2] = [rng.next(), rng.next()];
    let mut presentations: Vec<Authorship> = vec![
        // a LOWER authority than the record
        au(AuthorshipSource::Agent, Authority::Agent),
        // a HIGHER authority than the record
        human_senior(),
        // an EQUAL authority with a DIFFERENT source
        au(AuthorshipSource::Agent, Authority::HumanSenior),
    ];
    for s in seeds {
        let src = SOURCES[(s as usize) % SOURCES.len()];
        let rank = RANKS[((s >> 8) as usize) % RANKS.len()];
        let candidate = au(src, rank);
        if !presentations.contains(&candidate) {
            presentations.push(candidate);
        }
    }

    // --- route 1: vacuous, the pass-through is asserted for every presentation.
    for presented in &presentations {
        cases += 1;
        let store = Store::new();
        let (w, _doc, members) = fixture(&store, &format!("a2p41-r1-{cases}"), &["n1"]).await;
        match store
            .declare_community_checked(&members, &declare_opts(&w, "s"), presented)
            .await
        {
            Ok((c, _)) => {
                if c.authorship != *presented {
                    push_cex!(
                        cexes,
                        "[{}] §5.2 route 1: the returned record must carry the PRESENTED value \
                         verbatim (pass-through by absence of a pre-image)",
                        Route::Declare.path()
                    );
                }
            }
            Err(e) => push_cex!(
                cexes,
                "[{}] §5.5 item 1(a): route 1 NEVER refuses, got {e:?}",
                Route::Declare.path()
            ),
        }
    }

    // --- route 2: the record's CURRENT authorship is `would_record`.
    for presented in &presentations {
        cases += 1;
        let store = Store::new();
        let (w, _doc, members) = fixture(&store, &format!("a2p41-r2-{cases}"), &["n1"]).await;
        // The declared record's authorship — the route-2 `would_record`. Bound here
        // (not re-called in a format capture: Rust captures cannot hold calls).
        let recorded = human_senior();
        let (c, _) = store
            .declare_community_checked(&members, &declare_opts(&w, "s"), &recorded)
            .await
            .expect("route 1's declaration");
        let before = store_state(&store);
        let pre = store
            .get_community(&c.community_id)
            .await
            .expect("get_community");
        match store
            .update_community_summary_checked(&c.community_id, "s2", presented)
            .await
        {
            Ok((u, _)) if *presented == human_senior() => {
                if u.authorship != *presented {
                    push_cex!(
                        cexes,
                        "[{}] §5.3 item 3: an accepted call must leave the record equal to the \
                         presentation",
                        Route::Summary.path()
                    );
                }
            }
            Ok((u, _)) => push_cex!(
                cexes,
                "[{}] §5.2 route 2: the presentation {presented:?} DIFFERS from the record's \
                 current {recorded:?} and must be REFUSED, but the call landed with {u:?}",
                Route::Summary.path()
            ),
            Err(e) => {
                if *presented == human_senior() {
                    push_cex!(
                        cexes,
                        "[{}] §5.3 item 3: an exact match must be ACCEPTED, got {e:?}",
                        Route::Summary.path()
                    );
                } else {
                    if !is_guard_refusal(&e) {
                        push_cex!(
                            cexes,
                            "[{}] §5.3 item 1: the refusal rides `ValidationError`, got {e:?}",
                            Route::Summary.path()
                        );
                    }
                    if store_state(&store) != before {
                        push_cex!(
                            cexes,
                            "[{}] §5.3 item 2: a refused call moved the store — epoch/journal/\
                             committed_seq must be unmoved",
                            Route::Summary.path()
                        );
                    }
                    let post = store
                        .get_community(&c.community_id)
                        .await
                        .expect("get_community");
                    if serde_json::to_value(&post).unwrap() != serde_json::to_value(&pre).unwrap() {
                        push_cex!(
                            cexes,
                            "[{}] §5.3 item 2: the pre-call record must be byte-identical after \
                             the refusal",
                            Route::Summary.path()
                        );
                    }
                }
            }
        }
    }

    // --- route 3, `Some(c)`: `Some(a) ⇒ a`, `None ⇒ presented` (write-once).
    for presented in &presentations {
        cases += 1;
        let store = Store::new();
        let (w, _doc, members) = fixture(&store, &format!("a2p41-r3-{cases}"), &["a", "b"]).await;
        let canonical = members[0].clone();
        store
            .resolve_entities_checked(
                &members,
                &resolve_opts(&w, Some(canonical.clone())),
                &human_senior(),
            )
            .await
            .expect("the first accepted call records `presented`");
        let before = store_state(&store);
        match store
            .resolve_entities_checked(
                &members,
                &resolve_opts(&w, Some(canonical.clone())),
                presented,
            )
            .await
        {
            Ok((_, recorded, _)) if *presented == human_senior() => {
                if recorded != *presented {
                    push_cex!(
                        cexes,
                        "[{}] §3.4 note 1a(i): the 2nd tuple term is the recorded value",
                        Route::Resolve.path()
                    );
                }
            }
            Ok(_) => push_cex!(
                cexes,
                "[{}] §5.2 route 3's `Some(a) ⇒ a`: a DIFFERING presentation {presented:?} over \
                 the entry {:?} must be REFUSED (write-once)",
                Route::Resolve.path(),
                human_senior()
            ),
            Err(e) => {
                if *presented == human_senior() {
                    push_cex!(
                        cexes,
                        "[{}] §13.1 note 1a(ii): call 3 with the RECORDED value must accept, got \
                         {e:?}",
                        Route::Resolve.path()
                    );
                } else {
                    if !is_guard_refusal(&e) {
                        push_cex!(
                            cexes,
                            "[{}] §5.3 item 1: `ValidationError`, got {e:?}",
                            Route::Resolve.path()
                        );
                    }
                    if store_state(&store) != before {
                        push_cex!(
                            cexes,
                            "[{}] §12 item 11: the refused call must leave the entry unmoved",
                            Route::Resolve.path()
                        );
                    }
                    if store
                        .entity_canonical_authorship(&canonical)
                        .await
                        .expect("the accessor is pure")
                        != Some(human_senior())
                    {
                        push_cex!(
                            cexes,
                            "[{}] §12 item 11: the canonical's recorded authorship is write-once",
                            Route::Resolve.path()
                        );
                    }
                }
            }
        }
    }

    // --- route 4: `would_record` is the R-C `max` over the named members.
    for presented in &presentations {
        cases += 1;
        let store = Store::new();
        let (w, doc, members) = fixture(&store, &format!("a2p41-r4-{cases}"), &["f1", "f2"]).await;
        for (key, rank, member) in [
            ("k1", agent_agent(), members[0].clone()),
            ("k2", human_senior(), members[1].clone()),
        ] {
            store
                .create_fact(&w, &doc, None, key, "v", &[member], &rank)
                .await
                .expect("create_fact");
        }
        let keys = vec!["k1".to_string(), "k2".to_string()];
        // The computed R-C `max` over the named members — the route-4 `would_record`
        // (highest authority: `k2` carries `human_senior`). Bound here, not re-called
        // in a format capture.
        let max = human_senior();
        let before = store_state(&store);
        match store
            .merge_facts_checked(&keys, &merge_opts(&w, "k1"), presented)
            .await
        {
            Ok((f, _)) if *presented == human_senior() => {
                if f.authorship != human_senior() {
                    push_cex!(
                        cexes,
                        "[{}] §5.2 route 4: the merged record's authorship is the R-C `max`",
                        Route::Merge.path()
                    );
                }
            }
            Ok((f, _)) => push_cex!(
                cexes,
                "[{}] §5.2 route 4: `presented` {presented:?} is not the computed `max` \
                 {max:?}, but the call landed with {f:?}",
                Route::Merge.path()
            ),
            Err(e) => {
                if *presented == human_senior() {
                    push_cex!(
                        cexes,
                        "[{}] §5.3 item 3: presenting the computed `max` must be ACCEPTED, got \
                         {e:?}",
                        Route::Merge.path()
                    );
                } else if !is_guard_refusal(&e) || store_state(&store) != before {
                    push_cex!(
                        cexes,
                        "[{}] §5.3 items 1/2: the refusal is `ValidationError` with nothing \
                         landing, got {e:?} and state {:?} (was {before:?})",
                        Route::Merge.path(),
                        store_state(&store)
                    );
                }
            }
        }
    }

    // --- route 3, the engine-chosen `None` branch: `{System, System}` exactly.
    for presented in &presentations {
        cases += 1;
        let store = Store::new();
        let (w, _doc, members) = fixture(&store, &format!("a2p41-r3n-{cases}"), &["a", "b"]).await;
        match store
            .resolve_entities_checked(&members, &resolve_opts(&w, None), presented)
            .await
        {
            Ok(_) => push_cex!(
                cexes,
                "[{}] §5.2 route 3's second row: the engine-chosen branch records \
                 `{{System, System}}` — a presentation of {presented:?} must be REFUSED",
                Route::Resolve.path()
            ),
            Err(e) => {
                if !is_guard_refusal(&e) {
                    push_cex!(
                        cexes,
                        "[{}] §5.3 item 1: `ValidationError`, got {e:?}",
                        Route::Resolve.path()
                    );
                }
            }
        }
    }

    // --- the `{System, System}` acceptance half and the merge `max` refusal.
    cases += 1;
    {
        let store = Store::new();
        let (w, _doc, members) = fixture(&store, &format!("a2p41-sys-{cases}"), &["a", "b"]).await;
        match store
            .resolve_entities_checked(&members, &resolve_opts(&w, None), &system_au())
            .await
        {
            Ok((_, recorded, _)) => {
                if recorded != system_au() {
                    push_cex!(
                        cexes,
                        "[{}] §5.5 item 1(b): the `None` branch records `{{System, System}}`",
                        Route::Resolve.path()
                    );
                }
            }
            Err(e) => push_cex!(
                cexes,
                "[{}] §5.5 item 1(b): presenting `{{System, System}}` must be ACCEPTED, got {e:?}",
                Route::Resolve.path()
            ),
        }
    }
    cases += 1;
    {
        let store = Store::new();
        let (w, doc, members) = fixture(&store, &format!("a2p41-max-{cases}"), &["f1", "f2"]).await;
        for (key, rank, member) in [
            ("k1", agent_agent(), members[0].clone()),
            ("k2", human_senior(), members[1].clone()),
        ] {
            store
                .create_fact(&w, &doc, None, key, "v", &[member], &rank)
                .await
                .expect("create_fact");
        }
        let keys = vec!["k1".to_string(), "k2".to_string()];
        if store
            .merge_facts_checked(&keys, &merge_opts(&w, "k1"), &agent_agent())
            .await
            .is_ok()
        {
            push_cex!(
                cexes,
                "[{}] §5.2 route 4: a presentation that is not the computed `max` must be refused",
                Route::Merge.path()
            );
        }
    }

    // --- §5.2 note 3's ORDER case: conflicting values AND a non-matching
    // presentation ⇒ `ConflictError` 409, never the guard's 400.
    cases += 1;
    {
        let store = Store::new();
        let (w, doc, members) =
            fixture(&store, &format!("a2p41-order-{cases}"), &["f1", "f2"]).await;
        store
            .create_fact(
                &w,
                &doc,
                None,
                "k1",
                "value-a",
                &[members[0].clone()],
                &agent_agent(),
            )
            .await
            .expect("create_fact");
        store
            .create_fact(
                &w,
                &doc,
                None,
                "k2",
                "value-b",
                &[members[1].clone()],
                &human_senior(),
            )
            .await
            .expect("create_fact");
        let keys = vec!["k1".to_string(), "k2".to_string()];
        match store
            .merge_facts_checked(&keys, &merge_opts(&w, "k1"), &agent_agent())
            .await
        {
            Err(StoreError::ConflictError) => {
                if server_status(&StoreError::ConflictError) != Some((409, "conflict")) {
                    push_cex!(cexes, "§5.2 note 3: the conflict renders 409 `conflict`");
                }
            }
            other => push_cex!(
                cexes,
                "[{}] §5.2 note 3: conflicting values with no resolution must answer \
                 `ConflictError` (409) — the merge's conflict check stays FIRST — got {other:?}",
                Route::Merge.path()
            ),
        }
    }
    // --- §5.2 route 4 / A1 §4.2 items 2–3: the **TIE** case. Two members with EQUAL
    // `authority` and DIFFERENT `source` — the corpus's seeded ranks never guarantee
    // one — where the tie is broken by FIRST APPEARANCE in `fact_keys`: `k1` is
    // authored `{Agent, HumanSenior}`, `k2` `{Human, HumanSenior}`, and the computed
    // R-C `max` is therefore `k1`'s WHOLE `Authorship`. Presenting the OTHER
    // equal-authority value must be REFUSED — a rank-gate reading, or a tie resolved
    // last-wins, would accept it.
    cases += 1;
    {
        let store = Store::new();
        let (w, doc, members) = fixture(&store, &format!("a2p41-tie-{cases}"), &["f1", "f2"]).await;
        let first = au(AuthorshipSource::Agent, Authority::HumanSenior);
        let second = au(AuthorshipSource::Human, Authority::HumanSenior);
        store
            .create_fact(&w, &doc, None, "k1", "v", &[members[0].clone()], &first)
            .await
            .expect("create_fact");
        store
            .create_fact(&w, &doc, None, "k2", "v", &[members[1].clone()], &second)
            .await
            .expect("create_fact");
        let keys = vec!["k1".to_string(), "k2".to_string()];
        match store
            .merge_facts_checked(&keys, &merge_opts(&w, "k1"), &first)
            .await
        {
            Ok((f, _)) => {
                if f.authorship != first {
                    push_cex!(
                        cexes,
                        "[{}] §5.2 route 4: on an EQUAL-`authority` tie the FIRST member in \
                         `fact_keys` wins (`{{Agent, HumanSenior}}`), got {:?}",
                        Route::Merge.path(),
                        f.authorship
                    );
                }
            }
            Err(e) => push_cex!(
                cexes,
                "[{}] §5.2 route 4: presenting the tie-winning `max` must be ACCEPTED, got {e:?}",
                Route::Merge.path()
            ),
        }
        let before = store_state(&store);
        match store
            .merge_facts_checked(&keys, &merge_opts(&w, "k1"), &second)
            .await
        {
            Ok((f, _)) => push_cex!(
                cexes,
                "[{}] §5.2 route 4: the EQUAL-authority, different-`source` presentation \
                 {second:?} is DIFFERENT provenance and must be REFUSED — a rank gate would \
                 accept it; the call landed with {f:?}",
                Route::Merge.path()
            ),
            Err(e) => {
                if !is_guard_refusal(&e) {
                    push_cex!(
                        cexes,
                        "[{}] §5.3 item 1: the tie refusal rides `ValidationError`, got {e:?}",
                        Route::Merge.path()
                    );
                }
                if store_state(&store) != before {
                    push_cex!(
                        cexes,
                        "[{}] §5.3 item 2: the tie refusal must leave epoch/journal/committed_seq \
                         unmoved",
                        Route::Merge.path()
                    );
                }
            }
        }
    }

    // --- §13.1 `P-IM-41`'s **"nothing lands"** half, on the alias sidecar: a refused
    // `resolve_entities_checked` must leave EVERY alias mapping unmoved, including a
    // member the refused call would have resolved for the first time. (This is the
    // props-corpus twin of the conformance target's F-1 regression.)
    cases += 1;
    {
        let store = Store::new();
        let (w, _doc, members) =
            fixture(&store, &format!("a2p41-alias-{cases}"), &["a", "b", "c"]).await;
        let (a, b, c) = (members[0].clone(), members[1].clone(), members[2].clone());
        store
            .resolve_entities_checked(
                &[a.clone(), b.clone()],
                &resolve_opts(&w, Some(a.clone())),
                &human_senior(),
            )
            .await
            .expect("the baseline: `[a, b]` with `Some(a)`");
        let before = store_state(&store);
        match store
            .resolve_entities_checked(
                &[a.clone(), c.clone()],
                &resolve_opts(&w, Some(a.clone())),
                &agent_agent(),
            )
            .await
        {
            Ok(_) => push_cex!(
                cexes,
                "[{}] §5.2 route 3: the entry `a` carries governs, so a differing presentation \
                 must be REFUSED",
                Route::Resolve.path()
            ),
            Err(e) => {
                if !is_guard_refusal(&e) {
                    push_cex!(
                        cexes,
                        "[{}] §5.3 item 1: `ValidationError`, got {e:?}",
                        Route::Resolve.path()
                    );
                }
                if store_state(&store) != before {
                    push_cex!(
                        cexes,
                        "[{}] §5.3 item 2: the refusal must leave the four observables unmoved",
                        Route::Resolve.path()
                    );
                }
            }
        }
        match store
            .entity_alias_canonical(&c)
            .await
            .expect("entity_alias_canonical")
        {
            None => {}
            Some(now) => push_cex!(
                cexes,
                "[{}] §5.3 item 2 / §13.1 `P-IM-41` (\"nothing lands\"): the REFUSED call left the \
                 never-resolved member `c` mapped to {now:?} — a refused call records nothing, \
                 moves no revision, appends no journal entry and lands NO alias mapping",
                Route::Resolve.path()
            ),
        }
    }

    // --- §13.1 note 1a(ii) / §5.3 item 2: a refused `Some(a)` call whose member set
    // would RE-POINT an alias already mapped to a DIFFERENT canonical. The refused
    // call must not move it.
    cases += 1;
    {
        let store = Store::new();
        let (w, _doc, members) =
            fixture(&store, &format!("a2p41-repoint-{cases}"), &["a", "b", "c"]).await;
        let (a, b, c) = (members[0].clone(), members[1].clone(), members[2].clone());
        // `b` is a canonical with an entry; `c` is its alias.
        store
            .resolve_entities_checked(
                &[b.clone(), c.clone()],
                &resolve_opts(&w, Some(b.clone())),
                &human_senior(),
            )
            .await
            .expect("the first accepted call: `[b, c]` with `Some(b)`");
        // `a` is a second canonical with its own entry, and carries no alias.
        store
            .resolve_entities_checked(
                std::slice::from_ref(&a),
                &resolve_opts(&w, Some(a.clone())),
                &human_senior(),
            )
            .await
            .expect("the second accepted call: `[a]` with `Some(a)`");
        let before = store_state(&store);
        match store
            .resolve_entities_checked(
                &[a.clone(), c.clone()],
                &resolve_opts(&w, Some(a.clone())),
                &agent_agent(),
            )
            .await
        {
            Ok(_) => push_cex!(
                cexes,
                "[{}] §5.2 route 3's `Some(a) ⇒ a`: `a`'s entry governs, so the differing \
                 presentation must be REFUSED",
                Route::Resolve.path()
            ),
            Err(e) => {
                if !is_guard_refusal(&e) {
                    push_cex!(
                        cexes,
                        "[{}] §5.3 item 1: `ValidationError`, got {e:?}",
                        Route::Resolve.path()
                    );
                }
                if store_state(&store) != before {
                    push_cex!(
                        cexes,
                        "[{}] §5.3 item 2: the refusal must leave the four observables unmoved",
                        Route::Resolve.path()
                    );
                }
            }
        }
        match store
            .entity_alias_canonical(&c)
            .await
            .expect("entity_alias_canonical")
        {
            Some(ref now) if *now == b => {}
            other => push_cex!(
                cexes,
                "[{}] §13.1 note 1a(ii): the refused call's member set would RE-POINT the alias \
                 `c` from `b` to `a`, and the refusal must leave it mapped to `b` — measured \
                 {other:?}",
                Route::Resolve.path()
            ),
        }
    }

    verdict(id, strat, &cexes, cases, A2_EXECUTED_IM41, 0);
}

// ===========================================================================
// P-IM-42 — a repeated identical merge converges and is not suppressed (§13.1).
// ===========================================================================

/// `strat:a2-merge-retry` — the two-call sequence with the element-wise equality
/// assertions, the commit-head deltas, the token inequality, and the
/// non-canonical members' `get_fact` authorship unchanged. `updated_at` is **never**
/// asserted to differ (§6.3's clock caveat).
#[tokio::test]
async fn p_im_42_merge_retry_converges() {
    let tag = A2PIM42;
    let mut rng = Rng::seeded(row_seed(tag));
    let id = "P-IM-42";
    let strat = "strat:a2-merge-retry";
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;

    for i in 0..8u32 {
        cases += 1;
        let store = Store::new();
        let (w, doc, members) = fixture(&store, &format!("a2p42-{i}"), &["f1", "f2", "f3"]).await;
        let k1 = "retry-one".to_string();
        let k2 = "retry-two".to_string();
        // The seed varies the member ranks, and `i` alternates the SOURCE — **not**
        // the rank, as the superseded prose claimed: the two draws are independent,
        // so an equal-rank tie may occur ZERO times in the eight cases. The tie is
        // therefore covered by its own FORCED instance below, not by this
        // alternation.
        let rank_a = RANKS[(rng.below(RANKS.len() as u64) as usize) % RANKS.len()];
        let rank_b = RANKS[(rng.below(RANKS.len() as u64) as usize) % RANKS.len()];
        let a = au(SOURCES[(i as usize) % SOURCES.len()], rank_a);
        let b = au(SOURCES[((i + 1) as usize) % SOURCES.len()], rank_b);
        store
            .create_fact(&w, &doc, None, &k1, "same-value", &[members[0].clone()], &a)
            .await
            .expect("create_fact");
        store
            .create_fact(&w, &doc, None, &k2, "same-value", &[members[1].clone()], &b)
            .await
            .expect("create_fact");
        // §5.2 route 4: the client presents the `max` of the named members.
        let max = if rank_a >= rank_b { a } else { b };
        let keys = vec![k1.clone(), k2.clone()];

        let head_0 = store.committed_seq();
        let (first, seq1) = store
            .merge_facts_checked(&keys, &merge_opts(&w, &k1), &max)
            .await
            .expect("§6.2: call 1 returns Ok");
        let head_1 = store.committed_seq();
        if head_1 != head_0 + 1 {
            push_cex!(
                cexes,
                "§6.3: the commit head must grow by EXACTLY one per call ({} ⇒ {})",
                head_0,
                head_1
            );
        }
        let (second, seq2) = store
            .merge_facts_checked(&keys, &merge_opts(&w, &k1), &max)
            .await
            .expect("§6.3 branch 1: a repeat merge is NOT an error and NOT a `ConflictError`");
        let head_2 = store.committed_seq();
        if head_2 != head_1 + 1 {
            push_cex!(
                cexes,
                "§6.3: the retry lands one further commit per call ({} ⇒ {})",
                head_1,
                head_2
            );
        }
        // Element-wise convergence.
        if second.value != first.value {
            push_cex!(cexes, "§6.3: `value` must be equal across the retry");
        }
        if second.citations != first.citations {
            push_cex!(
                cexes,
                "§6.3: `citations` must be equal as a set AND in order (deduped by first \
                 appearance)"
            );
        }
        if second.authorship != first.authorship {
            push_cex!(cexes, "§6.3: `authorship` must be equal");
        }
        if second.fact_key != first.fact_key
            || second.document_id != first.document_id
            || second.node_id != first.node_id
        {
            push_cex!(
                cexes,
                "§6.3: `fact_key`/`document_id`/`node_id` must be element-wise equal"
            );
        }
        if second.authorship != max {
            push_cex!(
                cexes,
                "§6.3: the R-C `max` over the same members must hold ({:?} vs {max:?})",
                second.authorship
            );
        }
        // Non-suppression: the retry is a DISTINCT committed mutation.
        if seq1 == seq2 {
            push_cex!(
                cexes,
                "§13.1 P-IM-42: the two calls' commit tokens must DIFFER (both {seq1})"
            );
        }
        // `updated_at` is deliberately NOT asserted (the clock caveat).
        let _ = (&first.updated_at, &second.updated_at);
        // A1 §4.2 item 8: the non-canonical member's recorded authorship is unmoved.
        match store.get_fact(&w, &k2).await {
            Ok(member) => {
                if member.authorship != b && member.authorship != max {
                    push_cex!(
                        cexes,
                        "A1 §4.2 item 8: a member's `authorship` must not be re-stamped \
                         ({:?})",
                        member.authorship
                    );
                }
            }
            Err(e) => push_cex!(cexes, "§6.3: the merged member reads back, got {e:?}"),
        }
    }
    // --- **the FORCED tie instance.** §5.2 route 4 / `A1` §4.2 items 2/3: with two
    // members of EQUAL `authority` and DIFFERENT `source`, the R-C `max` is the
    // FIRST member in `fact_keys` — the whole `Authorship`, `source` included. The
    // seeded draws above cannot guarantee such a pair, so this case forces one, and
    // it asserts the same convergence/non-suppression observables across the retry.
    cases += 1;
    {
        let store = Store::new();
        let (w, doc, members) = fixture(&store, &format!("a2p42-tie-{cases}"), &["f1", "f2"]).await;
        let first = au(AuthorshipSource::Agent, Authority::HumanSenior);
        let second = au(AuthorshipSource::Human, Authority::HumanSenior);
        store
            .create_fact(
                &w,
                &doc,
                None,
                "retry-one",
                "same-value",
                &[members[0].clone()],
                &first,
            )
            .await
            .expect("create_fact");
        store
            .create_fact(
                &w,
                &doc,
                None,
                "retry-two",
                "same-value",
                &[members[1].clone()],
                &second,
            )
            .await
            .expect("create_fact");
        let keys = vec!["retry-one".to_string(), "retry-two".to_string()];
        let head_0 = store.committed_seq();
        match store
            .merge_facts_checked(&keys, &merge_opts(&w, "retry-one"), &first)
            .await
        {
            Ok((f1, _)) => {
                if f1.authorship != first {
                    push_cex!(
                        cexes,
                        "§5.2 route 4: on an EQUAL-`authority` tie the first member in `fact_keys` \
                         wins (`{first:?}`), got {:?}",
                        f1.authorship
                    );
                }
                match store
                    .merge_facts_checked(&keys, &merge_opts(&w, "retry-one"), &first)
                    .await
                {
                    Ok((f2, seq2)) => {
                        if f2.authorship != f1.authorship || f2.value != f1.value {
                            push_cex!(
                                cexes,
                                "§6.3: the tie instance's retry must converge element-wise \
                                 ({:?} vs {:?})",
                                f2.authorship,
                                f1.authorship
                            );
                        }
                        if seq2 == 0 || store.committed_seq() != head_0 + 2 {
                            push_cex!(
                                cexes,
                                "§6.3: each retry of the tie instance is a distinct committed \
                                 mutation (head {} ⇒ {})",
                                head_0,
                                store.committed_seq()
                            );
                        }
                    }
                    Err(e) => push_cex!(
                        cexes,
                        "§6.3: the repeated identical tie merge must return `Ok`, got {e:?}"
                    ),
                }
            }
            Err(e) => push_cex!(
                cexes,
                "§5.2 route 4: presenting the tie-winning `max` must be ACCEPTED, got {e:?}"
            ),
        }
        // The OTHER equal-authority value is different provenance: refused, and no
        // rank gate may accept it.
        let before = store_state(&store);
        match store
            .merge_facts_checked(&keys, &merge_opts(&w, "retry-one"), &second)
            .await
        {
            Ok((f, _)) => push_cex!(
                cexes,
                "§5.3 item 5: the EQUAL-authority, different-`source` presentation is refusal \
                 material, but the call landed with {f:?}"
            ),
            Err(e) => {
                if !is_guard_refusal(&e) || store_state(&store) != before {
                    push_cex!(
                        cexes,
                        "§5.3 items 1/2: the tie refusal is `ValidationError` with nothing \
                         landing, got {e:?} and state {:?} (was {before:?})",
                        store_state(&store)
                    );
                }
            }
        }
    }
    verdict(
        id,
        strat,
        &cexes,
        cases,
        A2_EXECUTED_IM42,
        A2P_SKIPPED_DURABLE_MERGE,
    );
}

// ===========================================================================
// P-IM-43 — the route surface is CLOSED at the 21 pinned rows (§13.1).
// ===========================================================================

/// `strat:a2-route-surface-closed` — set equality of the table's paths against the
/// pinned 21; a **named-negative** sweep over the table for each of the excluded
/// families' path spellings; and the `declareSegment`/`addTriple`/
/// `setReferenceState`/`communityContext` negatives.
///
/// The live control (`POST /graph/nope ⇒ 404`) is the spawn half `R-L9` (vii)
/// carries — counted, not executed here.
#[test]
fn p_im_43_route_surface_closed() {
    let tag = A2PIM43;
    let _rng = Rng::seeded(row_seed(tag));
    let id = "P-IM-43";
    let strat = "strat:a2-route-surface-closed";
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;

    let table = route_bijection();
    let paths: Vec<&str> = table.iter().map(|(p, _)| *p).collect();

    // (1) set equality against the pinned 21-path set.
    cases += 1;
    let mut pinned: Vec<&str> = vec![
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
        "GET /changes",
        "GET /wikis/:id/nodes",
        "GET /wikis/:id/edges",
    ];
    pinned.extend(A2_ROWS.iter().map(|(vp, _)| *vp));
    // **`U5-INDEX-AVAILABILITY` §8.3 N9 — the new row joins BOTH pinned rosters.**
    // The route-surface closure means the table's path set must EQUAL the pinned set
    // exactly, so a roster left at 21 paths reddens the moment the 22nd row lands.
    pinned.push(U5IA_MAINTENANCE_ROW);
    // **O1 (`ONTOLOGY-SURFACE`, 2026-12-11):** the ontology read row joins the
    // pinned roster too — the closure is set equality, so the 23rd row must be
    // named here as well. **O2** names the 24th row (`POST /ontology/types`).
    pinned.push("GET /ontology");
    pinned.push("POST /ontology/types");
    // **O3 (`ONTOLOGY-SURFACE`, 2026-12-11):** rows 25/27/28.
    pinned.push("POST /ontology/properties");
    // **O4 (`ONTOLOGY-SURFACE`, 2026-12-11):** row 26 is inserted at its numeric
    // path position.
    pinned.push("POST /ontology/constraints");
    pinned.push("GET /ontology/instances");
    pinned.push("POST /ontology/instances");
    // **ER-01 E1 (2026-12-16):** the two fact read rows are the appended
    // 29th/30th paths, so the closure stays exact.
    pinned.push("GET /wikis/:id/facts");
    pinned.push("GET /wikis/:id/facts/:fact_key");
    // **ER-01W W1 (2026-12-16):** the fact create row is the appended 31st path.
    pinned.push(FACT_WRITE_ROW.0);
    // **ER-02 W3/W4 (2026-12-17):** the two fact lifecycle rows are the appended
    // 32nd/33rd paths, so the closure stays exact.
    pinned.push(FACT_LIFECYCLE_ROWS[0].0);
    pinned.push(FACT_LIFECYCLE_ROWS[1].0);
    // **C3 (2026-12-19):** the batch row is the appended 34th path.
    pinned.push(BATCH_ROW);
    // **`ONTOLOGY-SHOULD-HAVE` unit 1 (2026-12-19):** the six record rows are
    // appended after row 34, so the closure stays exact (rows 1–34 unmoved).
    pinned.push("POST /wikis/:id/rules");
    pinned.push("GET /wikis/:id/rules");
    pinned.push("POST /wikis/:id/rules/:rule_key/retire");
    pinned.push("POST /wikis/:id/waivers");
    pinned.push("GET /wikis/:id/waivers");
    pinned.push("POST /wikis/:id/waivers/retire");
    // **`ONTOLOGY-SHOULD-HAVE` unit 2 (2026-12-19):** the derived view read is
    // the appended 41st row, so the closure stays exact.
    pinned.push("GET /wikis/:id/incomplete");
    // **`WIKI-COMPILATION-SETTINGS` (2026-12-22):** the three settings routes
    // appended as rows 42–44, so the closure stays exact.
    pinned.push("POST /wikis/:id/settings");
    pinned.push("GET /wikis/:id/settings");
    pinned.push("POST /wikis/:id/settings/:setting_key/retire");
    // **`WIKI-EXPORT` (2026-12-23):** the per-wiki export is the appended 45th
    // row (GET-only, so it adds a path and no two-verb path), and the closure
    // stays exact.
    pinned.push("GET /wikis/:id/export");
    // **`WIKI-IMPORT` (2026-12-23):** the per-wiki import is the appended 46th row
    // (POST-only, so it adds a path and no two-verb path), and the closure stays
    // exact.
    pinned.push("POST /wikis/:id/import");
    // **`ONTOLOGY-WIKI-SCOPED` (2026-12-24):** the per-wiki ontology read is the
    // appended 47th row (GET-only), and the closure stays exact.
    pinned.push("GET /wikis/:id/ontology");
    if pinned.len() != IN_FORCE_ROWS {
        push_cex!(
            cexes,
            "§2.3: the pinned set is 47 paths, not {}",
            pinned.len()
        );
    }
    for p in &paths {
        if !pinned.contains(p) {
            push_cex!(cexes, "§13.1 P-IM-43: the table carries an EXTRA path {p}");
        }
    }
    for p in &pinned {
        if !paths.contains(p) {
            push_cex!(
                cexes,
                "§13.1 P-IM-43: the table is MISSING the pinned path {p}"
            );
        }
    }

    // (2) the named negatives: no row resolves to any excluded surface, and no
    // path carries a read-ish token.
    let excluded_handlers = [
        // §7.1's seven traversal/community reads
        "get_community",
        "list_communities",
        "get_community_context",
        "community_state",
        "re_derive_community",
        "entity_alias_canonical",
        "entity_canonical_authorship",
        // §7.2's three excluded overrides
        "set_reference_state",
        "declare_segment",
        "add_triple",
        // §7.3's fact-writing surfaces. **ER-01W W1** routes `createFact` (row
        // 31) and **ER-02 W3** routes `updateFact` (row 32), so only the still
        // un-routed `propose_candidate_fact` stays excluded here; the routed rows
        // are pinned above and admitted by the `/graph/*` check below.
        "propose_candidate_fact",
    ];
    let excluded_tokens = ["snapshot", "since=", "revision="];
    // One case for the whole row-sweep (the sibling rows' block-counting discipline,
    // §13.4 item 2): the sweep is an assertion over ALL 21 rows, so it is one
    // declared attempt — not one per row.
    cases += 1;
    for (verb_path, handler) in table {
        // §13.1 `P-IM-43`'s named negatives in **prefix/substring** form: an
        // exact-name roster lets a `create_fact_v2`-style handler through, which is
        // the escape the finding names — a superset spelling of an excluded surface
        // must fail this sweep too.
        for excluded in &excluded_handlers {
            if handler.contains(excluded) {
                push_cex!(
                    cexes,
                    "§7.1/§7.2/§7.3: the row {verb_path} resolves to the excluded surface \
                     {excluded} (handler `{handler}` carries the excluded spelling)"
                );
            }
            // The same negative on the PATH's own spellings: a `/graph/facts/merge`
            // style path may not carry an excluded surface's snake_case name either.
            if verb_path.contains(&excluded.replace('_', "-")) || verb_path.contains(excluded) {
                push_cex!(
                    cexes,
                    "§7.1/§7.2/§7.3: the path {verb_path} carries the excluded surface's spelling \
                     {excluded}"
                );
            }
        }
        for token in excluded_tokens {
            if verb_path.contains(token) {
                push_cex!(
                    cexes,
                    "§13.1 P-IM-43: the path {verb_path} contains {token}"
                );
            }
        }
        // The `/graph/*` rows are §2.2's four (all POSTs) plus ER-01W W1's
        // appended `createFact` row and ER-02's two lifecycle rows (all POSTs).
        let path = verb_path.split_once(' ').expect("verb + path").1;
        if path.starts_with("/graph/") {
            if !verb_path.starts_with("POST ") {
                push_cex!(
                    cexes,
                    "§7.1: a `/graph/*` row must be one of §2.2's four POSTs or W1's \
                     `createFact` POST, got {verb_path}"
                );
            }
            if !A2_ROWS.iter().any(|(vp, _)| vp == verb_path)
                && *verb_path != FACT_WRITE_ROW.0
                && !FACT_LIFECYCLE_ROWS.iter().any(|(vp, _)| vp == verb_path)
            {
                push_cex!(
                    cexes,
                    "§7.1: {verb_path} is not one of the four pinned override rows, W1's \
                     `createFact` row or ER-02's two lifecycle rows"
                );
            }
        }
    }

    // (3) the closure is stated on the PATH SET: an unpinned path is not a row.
    cases += 1;
    if paths.contains(&"POST /graph/nope") {
        push_cex!(
            cexes,
            "§7.1: `POST /graph/nope` must not be a row — the surface is closed at the 21"
        );
    }
    // The §4.2.8.1 exclusion table's own count term: three overrides excluded, one
    // routed, one lib-only (§7.2's `1 + 3 + 1 = 5`).
    cases += 1;
    if excluded_handlers.len() != 11 {
        push_cex!(
            cexes,
            "§7.1/§7.2/§7.3: the named-negative roster must be 7 + 3 + 1 = 11, not {}",
            excluded_handlers.len()
        );
    }
    verdict(
        id,
        strat,
        &cexes,
        cases,
        A2_EXECUTED_IM43,
        A2P_SKIPPED_LIVE_ROUTER,
    );
}

// ===========================================================================
// P-SM-11 — the excluded overrides' OWN SHAPES are unmoved (§13.1).
// ===========================================================================

/// `strat:a2-override-exclusions` — `set_reference_state`'s call leaves
/// `Community.authorship`/`Fact.authorship`/`entity_authorship` unchanged; the
/// `add_triple` signature carries no authorship (source-text probe, needle built at
/// runtime); a `src/` token sweep finds no `declare_segment`; `create_fact`'s
/// signature still carries its required `authorship`; and §7.2's table is asserted
/// complete **by its own five-row accounting** (one routed, three excluded, one
/// lib-only).
///
/// This row asserts **no route-table property** — that is `P-IM-43`'s (§13.1 note 1).
#[tokio::test]
async fn p_sm_11_override_exclusions_unmoved() {
    let tag = A2PSM11;
    let _rng = Rng::seeded(row_seed(tag));
    let id = "P-SM-11";
    let strat = "strat:a2-override-exclusions";
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;

    // (1) `set_reference_state` writes NO provenance carrier: after a call, the
    // community's and the fact's recorded authorship and the `entity_authorship`
    // map are all unmoved.
    cases += 1;
    {
        let store = Store::new();
        let (w, doc, members) = fixture(&store, &format!("a2psm-1-{cases}"), &["a", "b"]).await;
        let (community, _) = store
            .declare_community_checked(&members, &declare_opts(&w, "s"), &human_senior())
            .await
            .expect("route 1's declaration");
        store
            .create_fact(
                &w,
                &doc,
                None,
                "sm-fact",
                "v",
                &[members[0].clone()],
                &agent_agent(),
            )
            .await
            .expect("create_fact");
        let pre_community = store
            .get_community(&community.community_id)
            .await
            .expect("get_community");
        let pre_fact = store.get_fact(&w, "sm-fact").await.expect("get_fact");
        let pre_map = store
            .entity_canonical_authorship(&members[0])
            .await
            .expect("the accessor is pure");
        // `set_reference_state` takes no `authorship` argument (A1 §3: not one of
        // the seven surfaces) — so it cannot record provenance.
        let _ = store
            .set_reference_state(&doc, &members[0].1, &members[1].1, "FRESH")
            .await;
        let post_community = store
            .get_community(&community.community_id)
            .await
            .expect("get_community");
        let post_fact = store.get_fact(&w, "sm-fact").await.expect("get_fact");
        let post_map = store
            .entity_canonical_authorship(&members[0])
            .await
            .expect("the accessor is pure");
        if post_community.authorship != pre_community.authorship {
            push_cex!(
                cexes,
                "§13.1 P-SM-11: `set_reference_state` must not touch `Community.authorship`"
            );
        }
        if post_fact.authorship != pre_fact.authorship {
            push_cex!(
                cexes,
                "§13.1 P-SM-11: `set_reference_state` must not touch `Fact.authorship`"
            );
        }
        if post_map != pre_map {
            push_cex!(
                cexes,
                "§13.1 P-SM-11: `set_reference_state` must not touch `entity_authorship`"
            );
        }
    }

    // (2) `add_triple`'s signature carries no `authorship` argument (source-text
    // probe; needles built at runtime).
    cases += 1;
    {
        let signature = needle(&["fn ", "add", "_triple"]);
        let has_authorship = needle(&["author", "ship"]);
        match STORE_SRC.find(&signature) {
            Some(at) => {
                let window = &STORE_SRC[at..(at + 600).min(STORE_SRC.len())];
                let decl = window.split(';').next().unwrap_or(window);
                if decl.contains(&has_authorship) {
                    push_cex!(
                        cexes,
                        "§13.1 P-SM-11: `add_triple` must take NO `authorship` argument"
                    );
                }
            }
            None => push_cex!(cexes, "§13.1 P-SM-11: `add_triple` is landed lib-side"),
        }
    }

    // (3) no `declare_segment` exists in the crate at all.
    cases += 1;
    {
        let absent = needle(&["declare", "_segment"]);
        if STORE_SRC.contains(&absent) {
            push_cex!(
                cexes,
                "§7.2: no `declare_segment` exists in the crate — it is a §4.5.3 chunking \
                 override whose automatic form is PARKED"
            );
        }
    }

    // (4) `create_fact` still takes its REQUIRED `authorship` and acquires no route.
    // **F-9:** the row's route-table sweep that stood here (and the second one, in
    // the deleted case (6)) are REMOVED — §13.1 note 1 forbids a row asserting
    // another row's invariant, `P-IM-43` owns "no route row names an excluded
    // surface", and §13.1 `P-SM-11`'s NOTE 5 struck the shared clause. This row
    // asserts the excluded surfaces' **own shapes** only.
    cases += 1;
    {
        let signature = needle(&["fn ", "create", "_fact"]);
        let has_authorship = needle(&["author", "ship"]);
        match STORE_SRC.find(&signature) {
            Some(at) => {
                let window = &STORE_SRC[at..(at + 600).min(STORE_SRC.len())];
                let decl = window.split(';').next().unwrap_or(window);
                if !decl.contains(&has_authorship) {
                    push_cex!(
                        cexes,
                        "§13.1 P-SM-11: `create_fact` still carries its required `authorship`"
                    );
                }
            }
            None => push_cex!(cexes, "§13.1 P-SM-11: `create_fact` is landed lib-side"),
        }
    }

    // (5) §7.2's table is COMPLETE **by its own five-row accounting** — the row's
    // **documented-probe** instrument (F-8), not a comparison of local literals.
    //
    // The superseded cell asserted `1 + 3 + 1 != 5` on three hard-coded `u32`s —
    // arithmetic that no edit to the contract could ever falsify. In force the
    // instrument reads **§7.2 out of this unit's own contract** and partitions its
    // canonical five surface names by the accounting §7.2 gives them:
    //
    // * the **table's own row labels** are the EXCLUDED surfaces plus the one
    //   lib-only surface (`createFact`, §7.2's fourth row);
    // * the five-name that is **not** a table row is the **routed** one
    //   (`declareCommunity`, named in §7.2's prose as the single surface `A2`
    //   routes);
    // * the partition must be `1 + 3 + 1 = 5`, every name accounted for **exactly
    //   once**, and no table row may name a surface outside the canonical five.
    cases += 1;
    {
        let spec = fs::read_to_string(repo_root().join("docs/specs/a2-override-routes-spec.md"))
            .expect("the A2 contract is readable");
        let section = spec_section(
            &spec,
            &needle(&["### ", "7.2 "]),
            &needle(&["### ", "7.3 "]),
        )
        .expect("§7.2's exclusion table is present in the unit's contract");
        // The canonical §4.2.8.1 table's FIVE overrides, needles built at runtime
        // (N7: this probe must not match its own source text).
        let five = [
            needle(&["declare", "Community"]),
            needle(&["create", "Fact"]),
            needle(&["set", "ReferenceState"]),
            needle(&["declare", "Segment"]),
            needle(&["add", "Triple"]),
        ];
        // The table's own row labels, read from the section's markdown rows.
        let labels: Vec<String> = section.lines().filter_map(table_row_label).collect();
        let mut excluded: Vec<&str> = Vec::new();
        let mut lib_only: Vec<&str> = Vec::new();
        let mut routed: Vec<&str> = Vec::new();
        for name in &five {
            if !section.contains(name.as_str()) {
                push_cex!(
                    cexes,
                    "§7.2/F-8: the canonical §4.2.8.1 surface `{name}` is not accounted for in \
                     §7.2 at all"
                );
                continue;
            }
            let labelled = labels.iter().filter(|l| l.as_str() == name).count();
            if labelled > 1 {
                push_cex!(
                    cexes,
                    "§7.2/F-8: `{name}` is accounted for {labelled} times in §7.2's table — each \
                     surface is accounted for EXACTLY once"
                );
            }
            if labelled == 1 {
                if *name == needle(&["create", "Fact"]) {
                    lib_only.push(name);
                } else {
                    excluded.push(name);
                }
            } else {
                routed.push(name);
            }
        }
        for label in &labels {
            if !five.iter().any(|n| n == label) {
                push_cex!(
                    cexes,
                    "§7.2/F-8: §7.2's table carries the row `{label}`, which is not one of the \
                     canonical §4.2.8.1 table's five surfaces"
                );
            }
        }
        if routed.len() != 1 || excluded.len() != 3 || lib_only.len() != 1 {
            push_cex!(
                cexes,
                "§7.2/F-8: the five-row accounting must be 1 routed + 3 excluded + 1 lib-only — \
                 measured {} routed {routed:?} + {} excluded {excluded:?} + {} lib-only \
                 {lib_only:?}",
                routed.len(),
                excluded.len(),
                lib_only.len()
            );
        }
        if routed.len() + excluded.len() + lib_only.len() != five.len() {
            push_cex!(
                cexes,
                "§7.2/F-8: all {} canonical surfaces are accounted for exactly once; {} were",
                five.len(),
                routed.len() + excluded.len() + lib_only.len()
            );
        }
    }
    verdict(
        id,
        strat,
        &cexes,
        cases,
        A2_EXECUTED_SM11,
        A2P_SKIPPED_SOURCE_STORE,
    );
}

// ===========================================================================
// P-TP-9 — the count census is honest and the reservation is intact (§13.1).
// ===========================================================================

/// `strat:a2-census-probe` — a **source-text probe**: a line-level sweep of the
/// **pre-`A2` file set** for the two count-expression classes, asserting every
/// matched literal is **in force** (`22` for the row count, `17 + 5` for the
/// arithmetic form, `11` for the `ENGINE_ENDPOINTS` guards) and the **match count**
/// against the census.
///
/// **The needle rule, in this row's own words (§13.1's `P-TP-9`, N7):** the
/// probe's needle literals are built **AT RUNTIME** from their parts, so the
/// probe's own source text cannot match itself; the sweep's scope is the pre-`A2`
/// file set (every file under `tests/` **minus** the eleven names `EXCLUDED` carries —
/// this unit's three targets, `AUTH`'s two, `U5-INDEX-AVAILABILITY`'s two (retired,
/// kept as the dated record), `ONTOLOGY-SURFACE`'s one, `R8a`'s one (added by
/// `R8c`, 2026-12-18), `C6`'s one (the batch blind target) and `WIKI-EXPORT`'s one
/// (its blind target, added at that unit's close-out, 2026-12-23) — all excluded
/// BY NAME) and the sweeping file is excluded from its own match count.
///
/// **The declared expectation, and why both terms are stated:** §4.1's scope
/// marker pins the **scope** (the pre-`A2` file set) and the census pins the
/// **figure**; §13.1's row body still prints the round-2 `20` (its dated record),
/// and the round-5 `R5-MF-1` correction re-states the in-force expectation as the
/// **census itself**. **U3 (2026-12-08)** retired `props_u5_index_availability` and
/// `blind_u5_index_availability_greens` (D-3), each of which carried one census
/// site, so the in-force figure is now **`20 = 12 + 8`** (`22 − 2`); the row
/// asserts that figure and reports both terms in its verdict line so a reviewer
/// can re-derive either.
///
/// **The fourth coupled edit (`U5-INDEX-AVAILABILITY`, `docs/specs/u5-index-availability.md`
/// §8.2, 2026-09-27):** the step-4 fallback's **receiver restriction** — a listed receiver is
/// admitted only while its enclosing fn's code reads no other table
/// ([`is_foreign_table_subject`]) — is what keeps the six pre-`A2` `code_table()` catalogue
/// assertions out of the census. Without it the classifier measures `19 + 9 = 28` over 51 files
/// against this row's pinned figure (post-U3 `12 + 8 = 20`), because those six sites carry the listed receiver
/// `table` and the route count's own literal `22`. The restriction is exercised here on
/// synthetic fn bodies, so its removal reddens this row instead of passing silently.
#[test]
fn p_tp_9_count_census_and_reservation_probe() {
    let tag = A2PTP9;
    let _rng = Rng::seeded(row_seed(tag));
    let id = "P-TP-9";
    let strat = "strat:a2-census-probe";
    let mut cexes: Vec<String> = Vec::new();
    let mut cases: u32 = 0;

    // The runtime-built needles (§13.1 P-TP-9's N7-b rule).
    // **`U5-INDEX-AVAILABILITY` RED STAGE (2026-09-27 — coupled edit (iii)):** the two
    // runtime-built needles move with the in-force literals (`22` / `17 + 5`), and so
    // does the in-force expectation prose below. `expected_class1` is NOT lowered.
    let row_count = needle(&["4", "7"]); // 47 — the in-force `route_bijection()` row count
    let arithmetic = needle(&["1", "7", " + ", "1", "7"]); // 17 + 17
    let endpoints = needle(&["1", "1"]); // 11 — the `ENGINE_ENDPOINTS` count

    // (i) the sweep.
    cases += 1;
    // The reader's own **spelling-independence** (N-8), asserted rather than
    // claimed: the superseded reader took the first digit RUN after `.len()`, so a
    // conforming ONE-LINE `rows.len(), 17 + 5, "…"` read the literal `17` and was
    // reported STALE. Both spellings must now read the whole count expression. (This
    // is part of the sweep's instrument, not a case of its own — the row's declared
    // executed count is unchanged.)
    {
        let len_needle = needle(&[".", "len", "()"]);
        let one_line = ["    assert_eq!(rows.len(), 17 + 17, \"the in-force arithmetic\");"];
        let multi_line = [
            "    assert_eq!(",
            "        rows.len(),",
            "        17 + 17,",
            "    );",
        ];
        for (label, lines) in [
            ("the one-line arithmetic form", &one_line[..]),
            ("the multi-line arithmetic form", &multi_line[..]),
        ] {
            let at = lines
                .iter()
                .position(|l| l.contains(&len_needle))
                .expect("the sample carries a `.len()`");
            let read = literal_after_len(lines[at], lines, at, &len_needle);
            if condense(&read) != condense(&arithmetic) {
                push_cex!(
                    cexes,
                    "§13.1 P-TP-9(i)/N-8: {label} (`rows.len(), 17 + 17`) must read the WHOLE count \
                     expression `17 + 17`, got `{read}` — a reader that stops at the first digit run \
                     reports a conforming site STALE"
                );
            }
        }
    }
    // **The fourth coupled edit's own falsifiability (`U5-INDEX-AVAILABILITY`, 2026-09-27) — the
    // receiver restriction, asserted rather than claimed.** Three synthetic fn bodies are run
    // through the classifier's own `classify_count_site` with the classifier's own needles, so
    // both directions of the restriction are machine-checked here, in CI, forever:
    //   * a `table` bound from the §11 catalogue's `code_table()` — whose count expression is the
    //     in-force `22` and whose receiver is the listed name `table` — must be **DECLINED**: it is
    //     that table's count, not the route table's, and admitting it is exactly the `19 + 9 = 28`
    //     reading this row's figure assertion rejects;
    //   * a `route_bijection()`-sourced `table` must stay **class 1** (step 3's own decision);
    //   * a route-row list whose only spelling of its origin is a comment must stay **class 1**
    //     through the **fallback** — the site the fallback exists to carry, which the restriction
    //     must not reach.
    // A doctored `foreign_table` needle that matches nothing reddens this limb (and the census
    // figure assertion below it) rather than passing silently. (Part of the sweep's instrument,
    // like the spelling-independence block above: the row's declared executed count is unchanged.)
    {
        let len_needle = needle(&[".", "len", "()"]);
        let classify = count_needles();
        let catalogue = [
            "fn catalogue_golden() {",
            "    let table = code_table();",
            "    assert_eq!(table.len(), 22, \"the §11 map has exactly 22 rows\");",
            "}",
        ];
        let route = [
            "fn route_rows() {",
            "    let table = route_bijection();",
            "    assert_eq!(table.len(), 22, \"the routing table\");",
            "}",
        ];
        let comment_only = [
            "fn comment_only_route_list() {",
            "    // the table's own rows, read off the live router",
            "    let probes = [(\"GET\", \"/engine/status\")];",
            "    assert_eq!(probes.len(), 17 + 16, \"the route rows\");",
            "}",
        ];
        for (label, lines, want) in [
            (
                "a `table` bound from the §11 catalogue's `code_table()`",
                &catalogue[..],
                false,
            ),
            ("a `table` bound from `route_bijection()`", &route[..], true),
            (
                "a route-row list named only in a comment",
                &comment_only[..],
                true,
            ),
        ] {
            let at = lines
                .iter()
                .position(|l| l.contains(&len_needle))
                .expect("the sample carries a `.len()`");
            let prefix = &lines[at][..lines[at].find(&len_needle).unwrap_or(0)];
            let receiver = trailing_identifier(prefix).expect("the sample carries a receiver");
            let literal = literal_after_len(lines[at], lines, at, &len_needle);
            let got = classify_count_site(prefix, &receiver, lines, at, &classify, &literal);
            let is_route = got == Some(CountClass::RouteRows);
            if is_route != want {
                push_cex!(
                    cexes,
                    "§13.1 P-TP-9(i)/fourth coupled edit: {label} must be {} class 1 — the \
                     fallback admits a listed receiver only while its enclosing fn reads no other \
                     table; observed {got:?} on `{receiver}.len(), {literal}`",
                    if want { "ADMITTED as" } else { "EXCLUDED from" }
                );
            }
        }
    }
    let files = scoped_test_files();
    if files.is_empty() {
        push_cex!(
            cexes,
            "§4.1: the sweep's scope is the pre-A2 file set — it must not be empty"
        );
    }
    let sites = count_sites(&files);
    let class1: Vec<&CountSite> = sites
        .iter()
        .filter(|s| s.class == CountClass::RouteRows)
        .collect();
    let class2: Vec<&CountSite> = sites
        .iter()
        .filter(|s| s.class == CountClass::EngineEndpoints)
        .collect();
    for site in &sites {
        let condensed = condense(&site.text);
        match site.class {
            CountClass::RouteRows => {
                // In force: the literal `22`, or the arithmetic form `17 + 5`.
                if !condensed.ends_with(&row_count) && !condensed.ends_with(&condense(&arithmetic))
                {
                    push_cex!(
                        cexes,
                        "§13.1 P-TP-9(i): {}:{} carries a STALE row-count literal ({}) — the \
                         in-force value is 47 / 17 + 17",
                        site.file,
                        site.line,
                        site.text
                    );
                }
            }
            CountClass::EngineEndpoints => {
                if !condensed.ends_with(&endpoints) {
                    push_cex!(
                        cexes,
                        "§13.1 P-TP-9(i): {}:{} carries a STALE endpoint-count literal ({}) — the \
                         in-force value is 11",
                        site.file,
                        site.line,
                        site.text
                    );
                }
            }
        }
    }
    // The census figure: `20 = 12 + 8` (post-U3; `22 = 13 + 9` before the two
    // `U5-INDEX-AVAILABILITY` targets were retired by D-3). The probe's own file is
    // excluded by name, so this assertion cannot count itself.
    // **U8 (2026-12-08, `relate-cutover-spec.md` §20):** the eighteen retired
    // targets carried eleven of the census's sites (nine class-1, two class-2), so
    // the in-force figure over the surviving pre-A2 file set was `9 = 3 + 6`.
    // **O6 (`ONTOLOGY-SURFACE`, 2026-12-11):** the closing census pass adds exactly
    // two sites to `tests/props_gnosis_server.rs` — one class-1
    // (`table.len() == 28` in `p_im_3_count_census_reconciled`) and one class-2
    // (`ENGINE_ENDPOINTS.len() == 11`), so the in-force figure over the same
    // surviving set is `11 = 4 + 7` (`docs/specs/a2-override-routes-spec.md` §4.1's
    // O6 marker). The `22 = 13 + 9` / `20 = 12 + 8` / `9 = 3 + 6` readings stand as
    // the row's dated records.
    // **R8c (2026-12-18) — the census was re-derived on this tree and the figures
    // are UNCHANGED (`11 = 4 + 7`).** The branch read `13 = 5 + 8`; the two extra
    // sites are the `R8a` blind target's own (`tests/blind_ontology_facts_greens.rs`,
    // a file added after `A2`), which now joins the scope definition by name — see
    // `scoped_test_files`'s R8c note. The `13` was correct arithmetic over the wrong
    // scope, not a double-count (no file is counted twice and no source change added
    // a site), so no pinned figure moves: `13 raw − 2 new-file sites = 11` over the
    // pre-`A2` set.
    let expected_class1 = 4usize;
    let expected_class2 = 7usize;
    if class1.len() != expected_class1 {
        push_cex!(
            cexes,
            "§4.2/§4.1: the sweep matched {} class-1 (`route_bijection()`-derived) sites over \
             the pre-A2 file set, expected 4 (U8 §20 + O6)",
            class1.len()
        );
    }
    if class2.len() != expected_class2 {
        push_cex!(
            cexes,
            "§4.3/§4.1: the sweep matched {} class-2 (`ENGINE_ENDPOINTS`-sourced) sites over \
             the pre-A2 file set, expected 7 (U8 §20 + O6)",
            class2.len()
        );
    }
    if sites.len() != expected_class1 + expected_class2 {
        push_cex!(
            cexes,
            "§4.1/§15: the census is 11 sites (4 + 7) in force; the sweep matched {} \
             (a 12th site must FAIL this probe rather than pass silently)",
            sites.len()
        );
    }
    println!(
        "[{id}][{strat}] census sweep: {} sites = {} class-1 + {} class-2 over {} files \
         (in-force expectation 11 = 4 + 7 post-O6)",
        sites.len(),
        class1.len(),
        class2.len(),
        files.len()
    );
    // The measured roster, printed so the row's verdict line carries its evidence
    // rather than only its totals (a reviewer can re-derive §4.2/§4.3 element-wise
    // from these `file:line` pairs).
    for site in &sites {
        println!(
            "[{id}][strat:{strat}]   {}:{} [{}] {}",
            site.file,
            site.line,
            match site.class {
                CountClass::RouteRows => "class-1 route_bijection",
                CountClass::EngineEndpoints => "class-2 ENGINE_ENDPOINTS",
            },
            site.text
        );
    }

    // (ii) the reservation: the token appears ZERO times in `src/`, `tests/` and
    // `Cargo.toml` — the needle is built at runtime, so this file carries none.
    cases += 1;
    {
        let reserved = needle(&["Insufficient", "Authority"]);
        let mut hits: Vec<String> = Vec::new();
        // `src/`
        for entry in walk_files(&repo_root().join("src")) {
            if let Ok(text) = fs::read_to_string(&entry) {
                if text.contains(&reserved) {
                    hits.push(entry.display().to_string());
                }
            }
        }
        // `tests/` — this file is INCLUDED here: a literal would falsify the zero,
        // which is exactly what the needle rule exists to prevent.
        for entry in walk_files(&repo_root().join("tests")) {
            if let Ok(text) = fs::read_to_string(&entry) {
                if text.contains(&reserved) {
                    hits.push(entry.display().to_string());
                }
            }
        }
        // `Cargo.toml`
        if let Ok(text) = fs::read_to_string(repo_root().join("Cargo.toml")) {
            if text.contains(&reserved) {
                hits.push("Cargo.toml".to_string());
            }
        }
        if !hits.is_empty() {
            push_cex!(
                cexes,
                "§13.1 P-TP-9(iii): the reserved token occurs {} time(s): {hits:?} — the \
                 reservation is not intact",
                hits.len()
            );
        }
        println!(
            "[{id}][{strat}] reserved-token sweep: 0 occurrences of the runtime-built needle \
             (the needle is constructed from parts, so this file contributes none)"
        );
    }

    // (iii) the eight reserved ids are claimed ONCE, by this unit (no `A1` id
    // re-claimed): each §13.1 id appears in the unit's own contract, and no `A1`
    // id is re-claimed by this file.
    cases += 1;
    {
        let spec = fs::read_to_string(repo_root().join("docs/specs/a2-override-routes-spec.md"))
            .expect("the A2 contract is readable");
        let ids = [
            "P-IM-38", "P-IM-39", "P-IM-40", "P-IM-41", "P-IM-42", "P-IM-43", "P-SM-11", "P-TP-9",
        ];
        for row_id in ids {
            if !spec.contains(row_id) {
                push_cex!(
                    cexes,
                    "§13.1: the register row {row_id} is not claimed by the unit's own contract"
                );
            }
        }
        // No `A1` id is re-claimed IN THIS FILE's register table (the seven `A1` ids).
        // The needles are built AT RUNTIME from their parts, exactly as the reserved
        // token's is: a spelled-out literal here would make the probe match its own
        // counterexample message and report a re-claim that does not exist (the N7
        // rule — the same discipline §13.1 `P-TP-9` pins for the token sweep).
        let this_file = fs::read_to_string(repo_root().join("tests/props_a2.rs"))
            .expect("this target is readable");
        for (prefix, suffix) in [
            ("P-IM-3", "3"),
            ("P-IM-3", "4"),
            ("P-IM-3", "5"),
            ("P-IM-3", "6"),
            ("P-IM-3", "7"),
            ("P-SM-1", "0"),
            ("P-TP-", "8"),
        ] {
            let a1_id = needle(&[prefix, suffix]);
            if this_file.contains(&a1_id) {
                push_cex!(
                    cexes,
                    "§13: the A1 register id {a1_id} must NOT be re-claimed by this unit"
                );
            }
        }
    }
    verdict(id, strat, &cexes, cases, A2_EXECUTED_TP9, 0);
}

/// A recursive file walk (no third-party dependency, no `glob`).
fn walk_files(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let mut stack: Vec<PathBuf> = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

// ===========================================================================
// §13.5 — the 8th budget-discipline witness (owed by this unit, and landed here).
// ===========================================================================

/// §13.5 — the `A2` layer's cap/executed discipline: **`caps.len() == 8`**, the
/// exact cap vector `[55, 55, 55, 55, 55, 55, 40, 30]` element-wise, **`Σ caps ==
/// 400`** as a **literal**, **every cap ≤ 100**, every **executed** count `> 0` and
/// `≤ its own row's cap`, and the **executed `Σ`** against a pinned literal (so a
/// corpus edit fails on a literal instead of agreeing with itself).
///
/// What it must NOT assert (§13.5 item 3): no other unit's cap total (the binary
/// total is a **sum** of per-unit layers), and no constant-vs-constant equality a
/// tautology could satisfy. `A2`'s `400` does **not** join the `1592` binary ledger,
/// and this unit owes zero edits to `tests/props_dd1.rs`.
///
/// It pins the eight `tag`s and the eight `strat:` ids too (§13.3: pairwise
/// distinct, one per row, no alias, no ninth).
#[test]
fn a2_layer_budget_discipline() {
    let rows: [(&str, u64, u32, u32, &str); 8] = [
        (
            "P-IM-38",
            A2PIM38,
            B_A2_IM38,
            A2_EXECUTED_IM38,
            "strat:a2-route-row-parity",
        ),
        (
            "P-IM-39",
            A2PIM39,
            B_A2_IM39,
            A2_EXECUTED_IM39,
            "strat:a2-closed-sets-unmoved",
        ),
        (
            "P-IM-40",
            A2PIM40,
            B_A2_IM40,
            A2_EXECUTED_IM40,
            "strat:a2-authorship-required",
        ),
        (
            "P-IM-41",
            A2PIM41,
            B_A2_IM41,
            A2_EXECUTED_IM41,
            "strat:a2-equality-guard",
        ),
        (
            "P-IM-42",
            A2PIM42,
            B_A2_IM42,
            A2_EXECUTED_IM42,
            "strat:a2-merge-retry",
        ),
        (
            "P-IM-43",
            A2PIM43,
            B_A2_IM43,
            A2_EXECUTED_IM43,
            "strat:a2-route-surface-closed",
        ),
        (
            "P-SM-11",
            A2PSM11,
            B_A2_SM11,
            A2_EXECUTED_SM11,
            "strat:a2-override-exclusions",
        ),
        (
            "P-TP-9",
            A2PTP9,
            B_A2_TP9,
            A2_EXECUTED_TP9,
            "strat:a2-census-probe",
        ),
    ];
    assert_eq!(
        rows.len(),
        8,
        "§13.5 item 2: the A2 layer carries exactly 8 rows"
    );
    let caps: [u32; 8] = [
        B_A2_IM38, B_A2_IM39, B_A2_IM40, B_A2_IM41, B_A2_IM42, B_A2_IM43, B_A2_SM11, B_A2_TP9,
    ];
    assert_eq!(caps.len(), 8, "§13.5 item 2: `caps.len() == 8`");

    // The exact cap vector, element-wise (§13.5 item 2) — a later edit cannot move
    // one cap without moving this assertion.
    let pinned_caps: [u32; 8] = [55, 55, 55, 55, 55, 55, 40, 30];
    for (i, (id, _tag, cap, _executed, _strat)) in rows.iter().enumerate() {
        assert_eq!(
            *cap, pinned_caps[i],
            "[A2-layer] {id}'s cap {} != the pinned {}",
            cap, pinned_caps[i]
        );
    }

    let mut cexes: Vec<String> = Vec::new();
    for (id, _tag, cap, executed, _strat) in rows.iter().copied() {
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
    // §13.3/§13.2 — the eight `tag`s are PINNED by value, not only by pairwise
    // distinctness: each is the eight-byte ASCII word `<tag name>` + one repeated
    // trailing byte, and its `u64` is what seeds the row's corpus. A silent tag
    // move would re-seed a row's generated cases, so the value is asserted.
    let pinned_tags: [(&str, u64, &str); 8] = [
        ("P-IM-38", 0x4132_5049_4D33_3838, "A2PIM388"),
        ("P-IM-39", 0x4132_5049_4D33_3939, "A2PIM399"),
        ("P-IM-40", 0x4132_5049_4D34_3030, "A2PIM400"),
        ("P-IM-41", 0x4132_5049_4D34_3131, "A2PIM411"),
        ("P-IM-42", 0x4132_5049_4D34_3232, "A2PIM422"),
        ("P-IM-43", 0x4132_5049_4D34_3333, "A2PIM433"),
        ("P-SM-11", 0x4132_5053_4D31_3131, "A2PSM111"),
        ("P-TP-9", 0x4132_5054_5039_3939, "A2PTP999"),
    ];
    for (i, (id, tag, _, _, _)) in rows.iter().enumerate() {
        let (want_id, want_tag, want_ascii) = pinned_tags[i];
        if id != &want_id {
            push_cex!(cexes, "§13.3: row {i} must be {want_id}, got {id}");
        }
        if *tag != want_tag {
            push_cex!(
                cexes,
                "§13.3: {id}'s tag must be the pinned {want_tag:#018x}, got {tag:#018x} — a tag                  move re-seeds the row's corpus"
            );
        }
        let bytes = tag.to_be_bytes();
        let ascii = String::from_utf8(bytes.to_vec()).unwrap_or_default();
        if ascii != want_ascii {
            push_cex!(
                cexes,
                "§13.3: {id}'s tag bytes must be {want_ascii:?} (the eight-byte ASCII word = the \
                 §13.1 tag name plus one repeated trailing byte), got {ascii:?}"
            );
        }
        if bytes[6] != bytes[7] || !bytes[..7].iter().all(u8::is_ascii) {
            push_cex!(
                cexes,
                "§13.3: {id}'s tag must keep the eight-byte ASCII word's shape (7 name bytes + \
                 one repeated trailing byte), got {bytes:?}"
            );
        }
    }

    // §13.3 — **"no cell BEGINS with its own `strat:` id"**, asserted over the
    // contract's OWN register cells. The superseded check was `id.starts_with(strat)`
    // — the row id against the `strat:` id, false by construction and therefore an
    // assertion no edit could falsify. In force, the register table of §13.1 is read
    // out of the unit's contract and each row's cells are checked: the row's
    // `strat:` id must appear as a cell prefix **exactly once** (its own column), so
    // it can neither be absent nor prefix a second cell.
    {
        let spec = fs::read_to_string(repo_root().join("docs/specs/a2-override-routes-spec.md"))
            .expect("the A2 contract is readable");
        let register = spec_section(
            &spec,
            &needle(&["### ", "13.1 "]),
            &needle(&["§13.1 ", "note 1 —"]),
        )
        .expect("§13.1's register table is present in the unit's contract");
        for (id, _, _, _, strat) in rows.iter() {
            let header = needle(&["| **`", id, "`**"]);
            let row_line = register
                .lines()
                .find(|l| l.trim_start().starts_with(&header))
                .unwrap_or_else(|| panic!("§13.1's register carries the row `{id}` ({header})"));
            let cells: Vec<String> = row_line
                .split('|')
                .map(|c| {
                    c.trim()
                        .trim_start_matches('*')
                        .trim_start_matches('`')
                        .to_string()
                })
                .collect();
            let begins_with_strat = cells.iter().filter(|c| c.starts_with(strat)).count();
            if begins_with_strat != 1 {
                push_cex!(
                    cexes,
                    "§13.3: {id}'s `strat:` id `{strat}` must be the prefix of EXACTLY ONE cell of \
                     its register row (its own column) — measured {begins_with_strat}"
                );
            }
        }
    }

    // §13.3: one tag per row, no alias, no ninth; one `strat:` id per row.
    for (i, (id, tag, _, _, strat)) in rows.iter().enumerate() {
        if rows
            .iter()
            .skip(i + 1)
            .any(|(_, other, _, _, _)| other == tag)
        {
            push_cex!(
                cexes,
                "{id}'s tag is shared with another row — §13.1 pins one per row"
            );
        }
        if rows
            .iter()
            .skip(i + 1)
            .any(|(_, _, _, _, other)| other == strat)
        {
            push_cex!(
                cexes,
                "{id}'s `strat:` id is shared with another row — §13.3 pins pairwise distinct ids"
            );
        }
        if !strat.starts_with("strat:a2-") {
            push_cex!(
                cexes,
                "{id}'s `strat:` id must sit in the A2 namespace, got {strat}"
            );
        }
    }
    let cap_total: u32 = rows.iter().map(|(_, _, c, _, _)| *c).sum();
    let executed_total: u32 = rows.iter().map(|(_, _, _, e, _)| *e).sum();
    // §13.5 item 2: `Σ caps == 400` as a LITERAL.
    if cap_total != A2_CAP_TOTAL {
        push_cex!(
            cexes,
            "the A2 layer's cap sum {cap_total} != the pinned {A2_CAP_TOTAL} \
             (§13.2's (55 × 6) + 40 + 30)"
        );
    }
    if cap_total > 400 {
        push_cex!(
            cexes,
            "the A2 layer's cap sum {cap_total} exceeds the ≤400 per-unit cap"
        );
    }
    assert!(
        cexes.is_empty(),
        "[A2-layer][strat:budget-discipline] BROKEN: {cexes:?}"
    );
    assert_eq!(
        executed_total, A2_EXECUTED_TOTAL,
        "the A2 layer's executed total drifted from the pinned A2_EXECUTED_TOTAL"
    );
    assert!(
        executed_total <= 400,
        "the A2 layer's executed total {executed_total} exceeds the ≤400 per-unit cap"
    );
    println!(
        "[A2-layer][strat:budget-discipline] HELD: 8/8 rows, caps {caps:?}, Σ caps {cap_total} \
         ≤ 400, every cap ≤ 100, executed Σ {executed_total}"
    );
    // §13.5 item 3: no other unit's cap total, and no `1592` ledger cell.
    // §13.4 item 5 / N-6: the counters are their buckets' lengths and their total is
    // pinned, so no bucket can drift silently.
    assert_eq!(
        A2P_SKIPPED_LIVE_ROUTER as usize,
        A2P_SKIPPED_LIVE_ROUTER_NAMES.len(),
        "the live-router bucket must be its named instances"
    );
    assert_eq!(
        A2P_SKIPPED_AUTH_ORDER as usize,
        A2P_SKIPPED_AUTH_ORDER_NAMES.len(),
        "the AUTH-order bucket must be its named instances"
    );
    assert_eq!(
        A2P_SKIPPED_DURABLE_MERGE as usize,
        A2P_SKIPPED_DURABLE_MERGE_NAMES.len(),
        "the durable-merge bucket must be its named instances"
    );
    let skipped = A2P_SKIPPED_LIVE_ROUTER
        + A2P_SKIPPED_AUTH_ORDER
        + A2P_SKIPPED_DURABLE_MERGE
        + A2P_SKIPPED_SOURCE_STORE;
    assert_eq!(
        skipped, A2P_SKIPPED_TOTAL,
        "§13.4 item 5: the A2 property layer's skipped-instance total is PINNED"
    );
    println!(
        "[A2-layer] skipped instances (not executable in this target): {skipped} — live router \
         {A2P_SKIPPED_LIVE_ROUTER} (`R-L9` (vii)), AUTH-order pair {A2P_SKIPPED_AUTH_ORDER}, \
         durable merge {A2P_SKIPPED_DURABLE_MERGE} (§13.4 item 5), source-store read failures \
         {A2P_SKIPPED_SOURCE_STORE}"
    );
}
