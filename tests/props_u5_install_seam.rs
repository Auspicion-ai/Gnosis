//! `U5-INSTALL-SEAM-EPOCH` — the unit's typed §5 register, executed
//! (`tests/props_u5_install_seam.rs`).
//!
//! Derived **from `docs/specs/u5-install-seam-epoch.md` alone** (§3's Lane A cell
//! set, §4's Lane B cell set, §5's register, §6's forbidden forms). No `src/` file
//! is read as a requirement source: the seam's text is read **only** by `P-TP-12`,
//! whose limbs are presence/order claims (§5.1 limb rule, §6 form 3).
//!
//! # The register this target executes (§5.1, §5.2)
//!
//! | Row | kind | `tag` | Cap | Executed | `strat:` id | Layer |
//! | --- | --- | --- | --- | --- | --- | --- |
//! | `P-IM-50` | IM | `U5ISEPIM50` | 48 | 19 | `strat:install-seam-rebuild-epoch` | lib |
//! | `P-IM-51` | IM | `U5ISEPIM51` | 36 | 4 | `strat:install-seam-discard-consequences` | lib + spawned |
//! | `P-SM-14` | SM | `U5ISESM14` | 30 | 4 | `strat:install-seam-state-consistency` | lib |
//! | `P-TP-12` | TP | `U5ISETP12` | 18 | 4 | `strat:install-seam-enforcement-shape` | source-text |
//!
//! **`Σ caps = 48 + 36 + 30 + 18 = 132 ≤ 400`** ✔ and **every cap `≤ 100`** ✔
//! (max **48**). **`Σ executed = 19 + 4 + 4 + 4 = 31`** — the literal is
//! **pinned from the red-stage run** (§5.4 item 7) and re-confirmed at greens.
//! Caps and executed counts live in **separate constants** (§5.4 item 2), so no
//! budget guard is a constant-vs-constant tautology.
//!
//! # The rows, in the register's own terms (§5.1)
//!
//! * **`P-IM-50`** — *"on the rebuild branch, no index-bearing snapshot is
//!   COMPOSED or INSTALLED with an epoch other than the epoch of the corpus it was
//!   derived from — and a discard installs NOTHING, leaving the store's snapshot
//!   untouched."* ∀ of the four states **R-1** (mid-build write, §3.1 = cell
//!   `A-1`), **R-2** (mid-build node-delete, §3.2 = `A-2`), **R-3** (quiescent, §3.3
//!   = `A-3`), **R-4** (fail-on-*k*-th atomicity, §3.4 = `A-4`), each with its own
//!   stated first limb: the **epoch-delta clause binds R-1 and R-2 ONLY** (a
//!   committed, `Ok`-shaped mutation with `store.epoch()` moved past the captured
//!   value — a **non-vacuity precondition**, never evidence that a derived epoch was
//!   bound, §3.7); **R-3's first limb is the INVERSE delta** (`store.epoch()`
//!   UNCHANGED across the call — the cell that catches an over-eager *always
//!   discard*); **R-4 asserts NO delta and requires NO committed mutation** — its
//!   first limbs are `Arc::ptr_eq` identity plus an unmoved store epoch, and a cell
//!   that mutated in R-4 would break its own atomicity reading (§3.7's dated
//!   correction of the pre-revision `P-IM-50` spelling).
//! * **`P-IM-51`** — the fourth `Ok(None)` cause is the whole consequence chain:
//!   limb **(a)** = **all three** of *flag false* + *the refusing leg* +
//!   *the refusal class* `(503, "vector_index_unavailable")`, never `Ok(None)` alone
//!   (§2.3 causes 1 vs 4 are indistinguishable at the return type; §6 form 6);
//!   limb **(b)** = on a temp durable dir a discard ⇒ `persist_boot_derived_cache()`
//!   writes nothing and the next `open_store` reports **`Rebuilt { M-4 }`** — a
//!   **lost** persist, never a false *validated* artifact (§3.5, cell `A-5`);
//!   limb **(c)** = **live**, executed by the spawned-bin cells `B-1`…`B-4` in
//!   `tests/blind_u6_vector_index_freshness_greens.rs` — reported here, never
//!   silently dropped (§5.4 item 5). The pre-revision load-branch limb is
//!   **STRUCK** and is a **non-executed argument** (§3.6 item 1): it is not
//!   asserted here and no cell may assert it.
//! * **`P-SM-14`** — no index-bearing snapshot with a foreign epoch is ever
//!   observable, the snapshot's identity/state is what a discard **preserves**, and
//!   the flag/leg/status projection stays element-wise consistent with it. Four
//!   observations (S-1 index-free discard, S-2 the install positive control, S-3 the
//!   **blessed** preserved-prior-index discard, S-4 the four-consultation-site
//!   projection sweep). The `EmbeddingCache::load_entries` limb is a **NON-EXECUTED
//!   ARGUMENT**, demoted by round-3 critique 2 / RCA-12 (§2.2(iv) limb 2): no cell
//!   asserts it, because the cache is a private field whose whole-contents reader is
//!   `pub(crate)`. The *state* instrument is the public predicate
//!   `vector_index_is_fresh` plus the flag/leg reads — **never** an
//!   `epoch_at_install()` accessor, which does not exist and is not added.
//! * **`P-TP-12`** — the enforcement site's **argument shape**, four limbs, over
//!   **comment-stripped** `src/store/durable.rs`, **regions located by SYMBOL
//!   ANCHOR** (`fn compose_boot_indexes(`, `enum ValidatedCache`, `fn
//!   load_validated_cache(`, `fn install_validated_cache(`, the `built.as_ref()`
//!   anchor), **never by a printed line number**. A limb that resolves to an empty
//!   region is a **reported instrument failure**, never a silent red. It proves
//!   **shape**, proves **no behaviour**, and may **never** be read as a freshness
//!   claim (§6 form 3).
//!
//! # The forbidden forms this target obeys (§6)
//!
//! 1. no `embed` call count as evidence that a rebuild happened; 2. no sleep-driven
//!    race and no sleep-based bound (the whole race is **in-thread**: the provider's
//!    own `embed` commits it, §3.6's fixture disclosure); 3. source text only in
//!    `P-TP-12`, and only for presence/order; 4. no stub/provider counter as an
//!    assertion (the providers here carry counters only as *fixture plumbing*, never
//!    as an expected value); 5. `e05`'s `#[ignore]` is removed by this unit (Lane B);
//!    6. `Ok(None)` alone is never the discard's witness (the three-term chain is);
//!    7. marker absence is paired with a positive hits assertion (Lane B); 8.
//!    `vector:true` alone is never asserted (hits are); 9. no status literal copied
//!    from `wire_conformance.rs:1177` or `e04` (Lane B); 10. no new diagnostic
//!    spelling for the discard — it is **silent**, and no cell asserts a `stderr`
//!    byte for it.
//!
//! # Today-status (§10 item 1, §11)
//!
//! **`A-1`, `A-2` and `A-5` are RED before the fix**; **`A-3` and `A-4` are GREEN
//! today and after a correct fix**. A red `A-3` at the red stage means the capture
//! fired on a static-epoch store (never a fourth defect); a red `A-4` means a
//! partial publish. `A-5` is RED on its clause 4 (the pre-fix seam installs, so the
//! persist step writes and the next open reads `Loaded`) — **a red `A-5` does NOT
//! mean "something was persisted under a moved epoch"; it means the discard did not
//! happen.**
//!
//! # The Lane A fixture preconditions (§3's preamble — pinned, not conventional)
//!
//! Every store a `mode=vector` probe touches is `Store::new()` +
//! `set_engine_state(EngineState::Ready)` + `set_embedding_provider(…)`. **Without
//! them** `A-1` clause 4's class is **FS-8** (`503 engine_unavailable`) and `A-3`
//! clause 5's hits clause is unreachable — so the two preconditions are what make
//! those clauses single-valued. **`A-3`'s store provider is BENIGN and
//! non-committing** (§3's preamble, round-3 critique 4): a mutating store provider
//! would make the query's own embedding commit a mutation and false-red clause 3's
//! *"epoch UNCHANGED"* reading. On every cell the epoch pair is read **across the
//! seam call** (before it and as it returns), **never** after the query — the query
//! is an observation, not part of the epoch measurement.
//!
//! # Reporting (§5.4)
//!
//! One `#[test]` per row, each printing the pinned verdict form
//! `[<id>][<strat>] HELD` / `BROKEN: <≤5 counterexamples>` followed by
//! `[<id>] generated cases: N HELD=true|false` (`stop-after-5`), plus a per-cell
//! status line so each red cell is reported with its **observed vs pinned** value.
//! One case = one generated instance; a sweep is ONE case with sub-checks inside it
//! (`P-SM-14`'s S-4 and `P-TP-12`'s limbs follow this convention).

use std::collections::HashMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};

use gnosis::{
    compose_boot_indexes, load_derived_artifacts, open_store, server_status, vector_index_is_fresh,
    CreateDocumentRequest, DerivedIndexes, DerivedLoadOutcome, DerivedMismatch, DocumentId, Edge,
    EdgeKind, EmbeddingProvider, EngineState, FieldType, FirstPassOptions, Graph, Node, NodeId,
    NodeKind, QueryMode, RagQueryOptions, RagResult, RagResultItem, RagStore, Store, StoreConfig,
    StoreError, UpdateDocumentRequest, VectorIndex, WikiId,
};

// ===========================================================================
// The house deterministic harness (§5.4 item 1): one pinned SEED, each row's tag
// through `row_seed(tag)`, no entropy source, no clock, no ambient state.
// ===========================================================================

/// Master deterministic seed for this layer (§5.4 item 1 — the value `p2`'s U6
/// layer, `props_u4.rs` and the `SSE` layer already carry).
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The landed per-row discipline (§5.3): `row_seed(tag) = splitmix64(SEED ^ tag)`.
fn row_seed(tag: u64) -> u64 {
    splitmix64(&mut (SEED ^ tag))
}

/// A deterministic draw stream (SplitMix64 chained). **No** entropy source, **no**
/// clock, **no** `rand::random` — the corpus is reproducible from this file alone
/// (§5.4 item 1).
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
// §5.3 — the four tags, the caps, the executed counts, the `strat:` ids.
//
// The four tag NAMES (`U5ISEPIM50`, `U5ISEPIM51`, `U5ISESM14`, `U5ISETP12`) are
// nine/ten-byte words sharing the five-byte `U5ISE` prefix, so the house
// "truncate to eight bytes" spelling would collide (`U5ISEPIM` twice). Each
// constant below is therefore the EIGHT-byte ASCII window that carries the row's
// own distinguishing suffix — the tag name's LAST eight bytes — which is what
// keeps the four constants pairwise distinct as `u64`s (§5.3). A tag move would
// re-seed a row's corpus, which is why the budget witness pins each value.
// ===========================================================================

const U5ISEIM50: u64 = 0x4953_4550_494D_3530; // "ISEPIM50" — the tail of `U5ISEPIM50`
const U5ISEIM51: u64 = 0x4953_4550_494D_3531; // "ISEPIM51" — the tail of `U5ISEPIM51`
const U5ISESM14: u64 = 0x3549_5345_534D_3134; // "5ISESM14" — the tail of `U5ISESM14`
const U5ISETP12: u64 = 0x3549_5345_5450_3132; // "5ISETP12" — the tail of `U5ISETP12`

/// §5.1's per-row attempt caps: `[48, 36, 30, 18]` (§5.2's own arithmetic).
const B_U5ISE_PIM50: u32 = 48;
const B_U5ISE_PIM51: u32 = 36;
const B_U5ISE_SM14: u32 = 30;
const B_U5ISE_TP12: u32 = 18;

/// The **executed** case count each row declares and its corpus genuinely walks,
/// recorded SEPARATELY from the caps (§5.4 item 2). The literal is the
/// **red-stage run's own reading** (§5.4 item 7): `P-IM-50`'s four states
/// (`4 + 3 + 4 + 8`), `P-IM-51`'s `(a)` + `(b)`, `P-SM-14`'s four observations,
/// `P-TP-12`'s four limbs. A green-stage count that differs is a **row failure**,
/// not a licence to re-pin.
const U5ISE_EXECUTED_PIM50: u32 = 19;
const U5ISE_EXECUTED_PIM51: u32 = 4;
const U5ISE_EXECUTED_SM14: u32 = 4;
const U5ISE_EXECUTED_TP12: u32 = 4;

/// §5.4 item 7's pinned layer total: `19 + 4 + 4 + 4 = 31`.
const U5ISE_EXECUTED_TOTAL: u32 = 31;

/// §5.2's own cap total: `48 + 36 + 30 + 18 = 132`.
const U5ISE_CAP_TOTAL: u32 = 132;

/// §5.1's four `strat:` ids, in the register table's row order (pairwise distinct).
const U5ISE_STRAT_IDS: [&str; 4] = [
    "strat:install-seam-rebuild-epoch",
    "strat:install-seam-discard-consequences",
    "strat:install-seam-state-consistency",
    "strat:install-seam-enforcement-shape",
];

/// Instances this layer **names but does not execute**, reported per row and never
/// silently dropped (§5.4 item 5). Each entry states WHY it is not an assertion:
/// these are the two **non-executed arguments** (§3.6 item 1, §2.2(iv) limb 2) plus
/// the live limb's own home.
const U5ISE_REPORTED_LIMBS: [&str; 3] = [
    "P-IM-51 (c): executed by the spawned-bin cells B-1…B-4 in \
     tests/blind_u6_vector_index_freshness_greens.rs (reported here, counted there)",
    "P-SM-14: the EmbeddingCache::load_entries limb is a NON-EXECUTED ARGUMENT \
     (round-3 critique 2 / RCA-12) — no cell may assert it",
    "P-IM-51: the pre-revision load-branch limb is STRUCK (§3.6 item 1) — the \
     raced load branch has no behavioural witness and no cell asserts one",
];

/// The count of [`U5ISE_REPORTED_LIMBS`], pinned so no bucket drifts from the set
/// it prices.
const U5ISE_REPORTED_TOTAL: u32 = 3;

/// Push a counterexample, bounded at 5 (the `stop-after-5` discipline, §5.4 item 3).
macro_rules! push_cex {
    ($cexes:expr, $($arg:tt)*) => {{
        if $cexes.len() < 5 {
            $cexes.push(format!($($arg)*));
        }
    }};
}

/// The pinned verdict line form (§5.4 item 3): `[<id>][<strat>] HELD`, or
/// `[<id>][<strat>] BROKEN: <≤5 counterexamples>`, then
/// `[<id>] generated cases: N HELD=true|false`. A row asserts its runtime case
/// count against its own declared literal, so the literal is enforced rather than
/// printed (§5.4 item 2).
fn verdict(id: &str, strat: &str, cexes: &[String], cases: u32, declared: u32, reported: u32) {
    assert_eq!(
        cases, declared,
        "[{id}] the runtime case count drifted from the declared literal — a corpus edit must move \
         the literal with it (§5.4 item 2)"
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
/// value (the register's rows are one `#[test]` each; the cells are its states).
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

// ===========================================================================
// Lane A fixtures (§3's preamble, §3.1–§3.5)
// ===========================================================================

/// The provider-identity pair the Lane B spawn agrees on (§4.1 clause 5) — the
/// seeder's store and the re-armed config use one identity, as hygiene.
const MODEL: &str = "u5ise-model";

/// The fixture's constant provider vector (§3.3's parameter clause: a constant
/// `[1.0, 0.0, 0.0]`-shaped vector for corpus text and query text alike).
const FN_VECTOR: [f32; 3] = [1.0, 0.0, 0.0];

/// A deterministic `n`-dimensional constant vector whose leading terms are
/// `FN_VECTOR`'s (the corpus/query geometry of §3.3's parameter clause, at whatever
/// dimension the instance draws).
fn fixed_vector(dim: usize) -> Vec<f32> {
    let mut v = vec![0.0_f32; dim.max(1)];
    for (i, term) in FN_VECTOR.iter().enumerate().take(v.len()) {
        v[i] = *term;
    }
    v
}

/// The two `DocHead`/`DocEnd` sentinels of the landed fixture shape.
const ROOT: &str = "ROOT";
const END: &str = "END";

/// A graph carrying the given nodes and **exactly one** `DocHead` + **one** `DocEnd`
/// edge (§3.2's pinned shape: `valid_provident_graph` requires one of each).
fn doc_graph(doc: &DocumentId, nodes: &[Node]) -> Graph {
    let mut edges = Vec::new();
    if let (Some(first), Some(last)) = (nodes.first(), nodes.last()) {
        edges.push(Edge {
            source: (doc.clone(), NodeId(ROOT.to_string())),
            target: (doc.clone(), first.node_id.clone()),
            kind: EdgeKind::DocHead,
            state: None,
            cross_wiki: false,
            relation_type: None,
        });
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

/// The seeded corpus shape: one wiki, one document, and the document's
/// **embeddable** nodes (every seeded node carries `value: Some(_)`).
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

/// The §9.5.5-shaped seeding recipe through the **public** mutators only: wiki →
/// document → one `update_document` carrying the node corpus and one `DocHead` +
/// one `DocEnd` edge.
async fn seed_store(store: &Store, tag: &str, texts: &[String]) -> Seed {
    let wiki = store
        .create_wiki(&format!("u5ise-{tag}"))
        .await
        .expect("create_wiki")
        .wiki_id;
    let doc = store
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: format!("u5ise-{tag}"),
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

/// The deterministic corpus of one instance (no clock, no entropy).
fn gen_texts(seed: u64, count: usize, tag: &str) -> Vec<String> {
    let mut gen = Gen::new(seed);
    (0..count)
        .map(|i| format!("{tag}-node-{i}-{}", gen.below(1_000)))
        .collect()
}

/// The store-side provider of §3's preamble clause 2: a **benign, non-committing**
/// constant-vector provider (`A-3`'s provider is pinned to this shape; `A-1`/`A-2`
/// may share it, and here every cell does, so the query's own embedding can never
/// commit a mutation). Its call count is fixture plumbing only, **never** an
/// expected value (§6 forms 1 and 4).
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

/// §3.1/§3.2's admissible mutation vehicle: a **real public mutation call made
/// in-thread from `embed`** — `create_wiki` through `RagStore` (a corpus-unchanged
/// mutation still commits and still moves the epoch, §3.1 clause 1) — or §3.2's
/// pinned **node-removal** vehicle, `update_document`'s graph replacement omitting
/// the seeded node while keeping exactly one `DocHead` + one `DocEnd` edge.
#[derive(Debug, Clone)]
enum Plan {
    CreateWiki { name: String },
    DeleteNode { doc: DocumentId, deleted: NodeId },
}

#[derive(Default)]
struct RaceState {
    fired: bool,
    outcome: Option<Result<(), String>>,
}

/// The mutating provider: holds a `Weak<Store>` (the only way the mid-walk race is
/// constructible, §2.5 item 2) and commits its plan inside the **first** `embed` of
/// the build's embed loop — deterministic and in-thread, with no concurrency
/// primitive and no sleep (§3.6's fixture disclosure).
struct RaceProvider {
    store: Weak<Store>,
    vector: Vec<f32>,
    plan: Plan,
    state: Mutex<RaceState>,
}

impl RaceProvider {
    fn new(store: &Arc<Store>, plan: Plan, vector: &[f32]) -> Arc<Self> {
        Arc::new(RaceProvider {
            store: Arc::downgrade(store),
            vector: vector.to_vec(),
            plan,
            state: Mutex::new(RaceState::default()),
        })
    }

    /// The committed mutation's own result — the **`Ok`-shaped** half of the
    /// mandatory epoch-delta clause (§3.1 clause 1). It is not a counter.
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
            Plan::CreateWiki { name } => store
                .create_wiki(name)
                .await
                .map(|_| ())
                .map_err(|e| format!("{e:?}")),
            Plan::DeleteNode { doc, deleted } => {
                let current = store
                    .get_document(doc)
                    .await
                    .map_err(|e| format!("{e:?}"))?;
                // The replacement graph OMITS the seeded node and keeps exactly one
                // `DocHead` + one `DocEnd` edge (§3.2); the document SURVIVES, which
                // is what keeps the pinned wiki scope from dropping the phantom.
                let surviving: Vec<Node> = current
                    .graph
                    .nodes
                    .iter()
                    .filter(|n| n.node_id != *deleted)
                    .cloned()
                    .collect();
                store
                    .update_document(
                        doc,
                        UpdateDocumentRequest {
                            base_revision: current.revision,
                            graph: doc_graph(doc, &surviving),
                            title: None,
                            tags: None,
                        },
                    )
                    .await
                    .map(|_| ())
                    .map_err(|e| format!("{e:?}"))
            }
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

/// §3.4's fail-on-*k*-th-`embed` provider: `k = 1` and `k = n` (n = the instance's
/// embeddable-node count) are the two driven axes. The failure is the **existing**
/// `EmbeddingUnavailable` — the build's own atomicity contract is what makes the
/// cell's clause 2 readable.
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

/// A temp root for the durable cells (§3.5's `A-5`): created under the OS temp dir,
/// removed on drop. **No file layout is asserted anywhere** (G-4): the only
/// observable a cell reads is `open_store`'s `DerivedLoadOutcome`.
static TEMP_SEQ: AtomicUsize = AtomicUsize::new(0);

struct TempRoot {
    root: PathBuf,
}

impl TempRoot {
    fn new(tag: &str) -> Self {
        let n = TEMP_SEQ.fetch_add(1, Ordering::SeqCst);
        let root =
            std::env::temp_dir().join(format!("gnosis-u5ise-{tag}-{}-{n}", std::process::id()));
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

// ===========================================================================
// The store-side observables (§2.2(iv), §3's preamble)
// ===========================================================================

/// The public predicate — the **state** instrument (§5.1 `P-SM-14`): never an
/// `epoch_at_install()` accessor, which does not exist and is not added.
fn is_fresh(store: &Store) -> bool {
    vector_index_is_fresh(&store.snapshot(), store.epoch())
}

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

/// The **explicit** consultation sites (`rag_query` mode=vector and the
/// `vector_search` leg) — both refuse FS-14 on the shared predicate.
async fn explicit_leg(store: &Store, wiki: &WikiId) -> Result<RagResult, StoreError> {
    store
        .rag_query("alpha", &q_opts(wiki, QueryMode::Vector))
        .await
}

async fn vector_search_leg(
    store: &Store,
    wiki: &WikiId,
    provider: &dyn EmbeddingProvider,
) -> Result<Vec<RagResultItem>, StoreError> {
    store
        .vector_search(
            wiki,
            "alpha",
            10,
            provider,
            &FirstPassOptions {
                binary_first_pass: false,
                binary_candidate_pool: 100,
            },
        )
        .await
}

/// The **fusion** site (`rag_query` mode=hybrid): the SAME predicate with its
/// refuse **suppressed** — a stale index yields an empty leg and `Ok`.
async fn fusion_leg(store: &Store, wiki: &WikiId) -> Result<RagResult, StoreError> {
    store
        .rag_query("alpha", &q_opts(wiki, QueryMode::Hybrid))
        .await
}

fn hit_ids(result: &RagResult) -> Vec<(String, String)> {
    result
        .results
        .iter()
        .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
        .collect()
}

/// The seam's return **shape**, printed in every counterexample so a red cell reads
/// its own observed value (the pre-fix observable is `Ok(Some(index))`, never a
/// compile failure and never an `Err`: §3.1 clause 2's pin).
fn seam_shape(returned: &Result<Option<VectorIndex>, StoreError>) -> String {
    match returned {
        Ok(None) => "Ok(None)".to_string(),
        Ok(Some(index)) => format!("Ok(Some(index with {} entries))", index.entries.len()),
        Err(e) => format!("Err({e:?})"),
    }
}

/// The refusal class of an explicit-leg error — the third term of `P-IM-51`(a)
/// (§5.1), read through the public `server_status` map.
fn refusal_class(err: &StoreError) -> Option<(u16, &'static str)> {
    server_status(err)
}

// ===========================================================================
// The mid-build race fixture (shared by `A-1`, `A-2`, `A-5`, S-1 and S-3)
// ===========================================================================

/// Which §3.1/§3.2 shape the race takes.
#[derive(Clone, Copy, Debug)]
enum RaceShape {
    /// `A-1`/R-1 — the mid-build WRITE (`create_wiki`, corpus-unchanged).
    Write,
    /// `A-2`/R-2 — the mid-build NODE delete (`update_document` graph replacement).
    Delete,
}

struct RaceFixture {
    store: Arc<Store>,
    seed: Seed,
    benign: Arc<dyn EmbeddingProvider>,
    racer: Arc<RaceProvider>,
}

/// Build the §3-preamble fixture: `Store::new()` + `EngineState::Ready` + the benign
/// provider wired through the store's own seam, a seeded corpus (≥1 embeddable node
/// for R-1/R-3, ≥2 for R-2), and the mutating provider over a `Weak<Store>`.
async fn race_fixture(shape: RaceShape, tag: &str, count: usize, i: usize) -> RaceFixture {
    let store = Arc::new(Store::new());
    let vector = fixed_vector(2 + (i % 3));
    let benign = benign(&vector);
    store.set_embedding_provider(Arc::clone(&benign));
    store.set_engine_state(EngineState::Ready);
    let texts = gen_texts(row_seed(U5ISEIM50) ^ (i as u64), count, tag);
    let seed = seed_store(&store, tag, &texts).await;
    let plan = match shape {
        RaceShape::Write => Plan::CreateWiki {
            name: format!("u5ise-{tag}-race-{i}"),
        },
        RaceShape::Delete => Plan::DeleteNode {
            doc: seed.doc.clone(),
            deleted: seed
                .nodes
                .last()
                .cloned()
                .expect("the delete shape seeds at least two embeddable nodes"),
        },
    };
    let racer = RaceProvider::new(&store, plan, &vector);
    RaceFixture {
        store,
        seed,
        benign,
        racer,
    }
}

/// The three-term `(a)` chain of `P-IM-51` and clauses 3+4 of `A-1`: the flag, the
/// refusing leg and the refusal class — **all three**, never `Ok(None)` alone
/// (§2.3, §6 form 6).
async fn discard_chain(store: &Store, wiki: &WikiId, cell: &str) -> Vec<String> {
    let mut cexes = Vec::new();
    if vector_flag(store).await {
        push_cex!(
            cexes,
            "{cell} clause 3/`P-IM-51`(a): get_engine_status().subsystems.vector must be false \
             after a discard, observed true"
        );
    }
    match explicit_leg(store, wiki).await {
        Err(e @ StoreError::VectorIndexUnavailable) => {
            if refusal_class(&e) != Some((503, "vector_index_unavailable")) {
                push_cex!(
                    cexes,
                    "{cell} clause 4/`P-IM-51`(a): the refusal class must be \
                     (503, \"vector_index_unavailable\"), observed {:?}",
                    refusal_class(&e)
                );
            }
        }
        other => push_cex!(
            cexes,
            "{cell} clause 4/`P-IM-51`(a): the explicit vector leg must refuse \
             VectorIndexUnavailable, observed {:?}",
            other
                .err()
                .map(|e| format!("Err({e:?})"))
                .unwrap_or_else(|| "Ok(<hits>)".to_string())
        ),
    }
    cexes
}

// ===========================================================================
// §3.1 — `A-1` / R-1: the mid-build WRITE cell (RED today)
// ===========================================================================

/// `A-1`'s five clauses, in the spec's order: the **mandatory epoch-delta clause
/// first** (a non-vacuity precondition, never evidence that a derived epoch was
/// bound), then `Ok(None)`, then the flag, then the refusing leg + class, then the
/// **store-side rule** (§2.2(iv)) read as `Arc::ptr_eq` + the `vectors` term.
async fn cell_a1(i: usize) -> Vec<String> {
    let mut cexes = Vec::new();
    let fixture = race_fixture(RaceShape::Write, "a1", 1 + i, i).await;
    let store = &fixture.store;

    let epoch_before = store.epoch();
    let snapshot_before = store.snapshot();
    let racer: Arc<dyn EmbeddingProvider> =
        Arc::clone(&fixture.racer) as Arc<dyn EmbeddingProvider>;
    let returned = compose_boot_indexes(store, Some(&racer)).await;
    let epoch_after = store.epoch();
    let snapshot_after = store.snapshot();

    // Clause 1 — MANDATORY FIRST: the mutation committed, its own result is
    // `Ok`-shaped, and `store.epoch()` moved past the captured value.
    match fixture.racer.outcome() {
        Some(Ok(())) => {}
        other => push_cex!(
            cexes,
            "A-1 (R-1) clause 1: the provider's committed mutation must be Ok-shaped, observed \
             {other:?} — without it the cell would be satisfiable by not writing at all"
        ),
    }
    if epoch_after <= epoch_before {
        push_cex!(
            cexes,
            "A-1 (R-1) clause 1: store.epoch() must move past the captured value, observed \
             {epoch_before} → {epoch_after}"
        );
    }

    // Clause 2 — whose pre-fix observable is `Ok(Some(index))`.
    match &returned {
        Ok(None) => {}
        other => push_cex!(
            cexes,
            "A-1 (R-1) clause 2: the seam must return Ok(None) on a discard, observed {} (the \
             pre-fix observable is Ok(Some(index)) — the value Ok(None) is shared with the \
             no-provider cause, so clause 2 alone is no witness, §6 form 6)",
            seam_shape(other)
        ),
    }

    // Clause 3 — the flag and the predicate.
    if is_fresh(store) {
        push_cex!(
            cexes,
            "A-1 (R-1) clause 3: vector_index_is_fresh must be false after a discard, observed \
             true (snapshot.epoch = {}, vectors.is_some() = {}, store.epoch() = {})",
            snapshot_after.epoch,
            snapshot_after.vectors.is_some(),
            store.epoch()
        );
    }

    // Clause 4 — the refusing leg and its class (FS-14; FS-8 without §3's preamble).
    cexes.extend(discard_chain(store, &fixture.seed.wiki, "A-1 (R-1)").await);

    // Clause 5 — THE STORE-SIDE RULE (§2.2(iv)): nothing installed, so `swap_snapshot`
    // did not run and the snapshot's `Arc` identity is unchanged.
    if !Arc::ptr_eq(&snapshot_before, &snapshot_after) {
        push_cex!(
            cexes,
            "A-1 (R-1) clause 5: Arc::ptr_eq(snapshot_before, store.snapshot()) must be TRUE \
             across a discard, observed FALSE (an install ran)"
        );
    }
    if snapshot_after.vectors.is_some() {
        push_cex!(
            cexes,
            "A-1 (R-1) clause 5: the discarded index must leave vectors: None, observed Some(..) \
             with {} entries",
            snapshot_after
                .vectors
                .as_ref()
                .map(|v| v.entries.len())
                .unwrap_or(0)
        );
    }
    if store.epoch() != epoch_after {
        push_cex!(
            cexes,
            "A-1 (R-1) clause 5: the discard must move the epoch no further — the post-mutation \
             epoch {epoch_after} was read as the seam returned, observed {}",
            store.epoch()
        );
    }
    if !Arc::ptr_eq(&snapshot_before, &store.snapshot()) {
        push_cex!(
            cexes,
            "A-1 (R-1) clause 5: Arc::ptr_eq(snapshot_before, store.snapshot()) re-read after the \
             query must still be TRUE, observed FALSE"
        );
    }
    cexes
}

// ===========================================================================
// §3.2 — `A-2` / R-2: the mid-build NODE delete cell (RED today)
// ===========================================================================

/// `A-2`'s five clauses: the same epoch-delta first clause; `Ok(None)`; **the
/// "no result resolves to a missing snippet" form** (either the FS-14 refusal **or**
/// no hit carries the deleted `(documentId, nodeId)` **and** every hit's snippet is
/// non-empty); the ≥2-embeddable-node non-vacuity clause; and the store-side rule.
/// The query is the **pinned wiki scope** (the seeded document's own `WikiId`).
async fn cell_a2(i: usize) -> Vec<String> {
    let mut cexes = Vec::new();
    let fixture = race_fixture(RaceShape::Delete, "a2", 2 + i, i).await;
    let store = &fixture.store;
    let deleted = fixture
        .seed
        .nodes
        .last()
        .cloned()
        .expect("the delete shape seeds at least two embeddable nodes");
    let deleted_identity = (fixture.seed.doc.0.clone(), deleted.0.clone());
    let survivors: Vec<(String, String)> = fixture
        .seed
        .identities()
        .into_iter()
        .filter(|id| id != &deleted_identity)
        .collect();

    let epoch_before = store.epoch();
    let snapshot_before = store.snapshot();
    let racer: Arc<dyn EmbeddingProvider> =
        Arc::clone(&fixture.racer) as Arc<dyn EmbeddingProvider>;
    let returned = compose_boot_indexes(store, Some(&racer)).await;
    let epoch_after = store.epoch();
    let snapshot_after = store.snapshot();

    // Clause 1 — the epoch delta, first (a `ConflictError`-refused mutation would
    // leave the epoch unmoved and fail here).
    match fixture.racer.outcome() {
        Some(Ok(())) => {}
        other => push_cex!(
            cexes,
            "A-2 (R-2) clause 1: the pinned node-delete (update_document's graph replacement) must \
             commit Ok-shaped, observed {other:?} — a ConflictError would leave the corpus \
             unmutated and the cell vacuously green"
        ),
    }
    if epoch_after <= epoch_before {
        push_cex!(
            cexes,
            "A-2 (R-2) clause 1: store.epoch() must move past the captured value, observed \
             {epoch_before} → {epoch_after}"
        );
    }

    // Clause 2 — whose pre-fix observable is `Ok(Some(index))`.
    match &returned {
        Ok(None) => {}
        other => push_cex!(
            cexes,
            "A-2 (R-2) clause 2: the seam must return Ok(None) on a discard, observed {}",
            seam_shape(other)
        ),
    }

    // Clause 3 — the phantom-hit form.
    match explicit_leg(store, &fixture.seed.wiki).await {
        Err(e @ StoreError::VectorIndexUnavailable) => {
            if refusal_class(&e) != Some((503, "vector_index_unavailable")) {
                push_cex!(
                    cexes,
                    "A-2 (R-2) clause 3: the refusal class must be \
                     (503, \"vector_index_unavailable\"), observed {:?}",
                    refusal_class(&e)
                );
            }
        }
        Ok(result) => {
            let hits = hit_ids(&result);
            if result.results.is_empty() {
                push_cex!(
                    cexes,
                    "A-2 (R-2) clause 3: the hit set must be non-empty for the phantom claim to \
                     be falsifiable rather than a claim about an empty set"
                );
            }
            for item in &result.results {
                let identity = (item.document_id.0.clone(), item.node_id.0.clone());
                if identity == deleted_identity {
                    push_cex!(
                        cexes,
                        "A-2 (R-2) clause 3: PHANTOM HIT — a returned hit carries the deleted \
                         ({}, {}), observed snippet {:?}",
                        item.document_id.0,
                        item.node_id.0,
                        item.snippet
                    );
                }
                if item.snippet.is_empty() {
                    push_cex!(
                        cexes,
                        "A-2 (R-2) clause 3: every returned hit's snippet must be non-empty, \
                         observed an empty snippet for ({}, {})",
                        item.document_id.0,
                        item.node_id.0
                    );
                }
            }
            for survivor in &survivors {
                if !hits.contains(survivor) {
                    push_cex!(
                        cexes,
                        "A-2 (R-2) clause 4: the surviving neighbour ({}, {}) must be separable \
                         among the hits, observed hits {hits:?}",
                        survivor.0,
                        survivor.1
                    );
                }
            }
        }
        Err(other) => push_cex!(
            cexes,
            "A-2 (R-2) clause 3: expected the FS-14 refusal or a hit set, observed Err({other:?})"
        ),
    }

    // Clause 4 — the fixture's own non-vacuity: ≥2 embeddable nodes, and the pinned
    // node-removal actually happened (the document SURVIVES).
    if fixture.seed.embeddable_count() < 2 {
        push_cex!(
            cexes,
            "A-2 (R-2) clause 4: the seeded corpus must carry ≥ 2 embeddable nodes, observed {}",
            fixture.seed.embeddable_count()
        );
    }
    if deleted_identity == survivors[0] {
        push_cex!(
            cexes,
            "A-2 (R-2) clause 4: the deleted node's identity must be separable from a surviving \
             neighbour's, observed the same identity"
        );
    }
    match store.get_document(&fixture.seed.doc).await {
        Ok(doc) => {
            let still_there = doc.graph.nodes.iter().any(|n| n.node_id == deleted);
            if still_there {
                push_cex!(
                    cexes,
                    "A-2 (R-2) clause 4: the pinned node-removal must have committed, observed the \
                     deleted node still present in the document at revision {}",
                    doc.revision
                );
            }
            if doc.graph.nodes.is_empty() {
                push_cex!(
                    cexes,
                    "A-2 (R-2) clause 4: the document must SURVIVE the mutation (a document-level \
                     delete would make the wiki scope drop every candidate and prove nothing)"
                );
            }
        }
        Err(e) => push_cex!(
            cexes,
            "A-2 (R-2) clause 4: the document must survive the mutation, observed Err({e:?})"
        ),
    }

    // Clause 5 — the store-side rule (§2.2(iv)), exactly as `A-1` clause 5.
    if !Arc::ptr_eq(&snapshot_before, &snapshot_after) {
        push_cex!(
            cexes,
            "A-2 (R-2) clause 5: Arc::ptr_eq(snapshot_before, store.snapshot()) must be TRUE \
             across a discard, observed FALSE (a discarded build was installed over the snapshot)"
        );
    }
    if snapshot_after.vectors.is_some() {
        push_cex!(
            cexes,
            "A-2 (R-2) clause 5: the discarded build must leave vectors: None, observed Some(..)"
        );
    }
    if store.epoch() != epoch_after {
        push_cex!(
            cexes,
            "A-2 (R-2) clause 5: store.epoch() must be the post-mutation epoch {epoch_after}, \
             observed {}",
            store.epoch()
        );
    }
    cexes
}

// ===========================================================================
// §3.3 — `A-3` / R-3: the NO-RACE control (GREEN today)
// ===========================================================================

/// `A-3`'s five clauses, in the pinned order: `Ok(Some(_))` (the cell that catches an
/// over-eager *always discard*); the predicate true; **the INVERSE epoch delta**,
/// read across the seam call and **before** the query; the **positive control** for
/// the identity rule (`Arc::ptr_eq` FALSE — the install did happen); and the hits
/// clause, which runs **last**, with §3.3's five pinned parameters.
async fn cell_a3(i: usize) -> Vec<String> {
    let mut cexes = Vec::new();
    let store = Arc::new(Store::new());
    let vector = fixed_vector(2 + (i % 3));
    let provider = benign(&vector);
    store.set_embedding_provider(Arc::clone(&provider));
    store.set_engine_state(EngineState::Ready);
    let texts = gen_texts(row_seed(U5ISEIM50) ^ (100 + i as u64), 1 + i, "a3");
    let seed = seed_store(&store, "a3", &texts).await;

    let epoch_before = store.epoch();
    let snapshot_before = store.snapshot();
    let returned = compose_boot_indexes(&store, Some(&provider)).await;
    let epoch_after = store.epoch();
    let snapshot_after = store.snapshot();

    // Clause 1 — the capture did NOT fire spuriously.
    match &returned {
        Ok(Some(_)) => {}
        other => push_cex!(
            cexes,
            "A-3 (R-3) clause 1: on a quiescent store the seam must return Ok(Some(_)), observed \
             {} — this is the cell that catches an over-eager always-discard implementation",
            seam_shape(other)
        ),
    }

    // Clause 2 — index-bearing and fresh.
    if !is_fresh(&store) {
        push_cex!(
            cexes,
            "A-3 (R-3) clause 2: vector_index_is_fresh must be true, observed false \
             (snapshot.epoch = {}, vectors.is_some() = {}, store.epoch() = {})",
            snapshot_after.epoch,
            snapshot_after.vectors.is_some(),
            store.epoch()
        );
    }
    if !vector_flag(&store).await {
        push_cex!(
            cexes,
            "A-3 (R-3) clause 2: subsystems.vector must be true on a fresh index, observed false"
        );
    }

    // Clause 3 — THE INVERSE DELTA: the epoch is UNCHANGED across the seam call.
    if epoch_after != epoch_before {
        push_cex!(
            cexes,
            "A-3 (R-3) clause 3: store.epoch() must be UNCHANGED across the seam call, observed \
             {epoch_before} → {epoch_after} (an implementation that moves the epoch to satisfy the \
             invariant is caught here)"
        );
    }

    // Clause 4 — the positive control: the install DID happen, so the `Arc` differs.
    if Arc::ptr_eq(&snapshot_before, &snapshot_after) {
        push_cex!(
            cexes,
            "A-3 (R-3) clause 4: Arc::ptr_eq(snapshot_before, store.snapshot()) must be FALSE on \
             the install path, observed TRUE — a suite in which every seam call left the Arc \
             identical would assert an install that never happens"
        );
    }

    // Clause 5 — the hits clause, LAST (§3.3's order pin), with the pinned parameters.
    match explicit_leg(&store, &seed.wiki).await {
        Ok(result) => {
            let hits = hit_ids(&result);
            if result.results.is_empty() {
                push_cex!(
                    cexes,
                    "A-3 (R-3) clause 5: the hit set must be non-empty, so 'hits include the \
                     seeded node' is never satisfied by an empty leg"
                );
            }
            for identity in seed.identities() {
                if !hits.contains(&identity) {
                    push_cex!(
                        cexes,
                        "A-3 (R-3) clause 5: the seeded identity ({}, {}) must be among the hits, \
                         observed hits {hits:?}",
                        identity.0,
                        identity.1
                    );
                }
            }
        }
        Err(e) => push_cex!(
            cexes,
            "A-3 (R-3) clause 5: mode=vector must answer Ok on a fresh index, observed Err({e:?})"
        ),
    }
    cexes
}

// ===========================================================================
// §3.4 — `A-4` / R-4: the no-partial-publish / discard-atomicity cell (GREEN today)
// ===========================================================================

/// One fail-on-*k*-th instance: the build's own `Err` for both `k = 1` and `k = n`,
/// the `Arc`-identity of the previous snapshot, the build's own unmoved epoch (it
/// writes nothing), and the honestly `false` flag. **No mutation commits here** and
/// **no delta is asserted** — R-4's own limbs are the identity plus the unmoved
/// epoch, and mutating here would break the atomicity reading (§3.7).
async fn cell_a4_fail(k: usize, count: usize, i: usize) -> Vec<String> {
    let mut cexes = Vec::new();
    let store = Arc::new(Store::new());
    let vector = fixed_vector(3);
    let texts = gen_texts(row_seed(U5ISEIM50) ^ (200 + i as u64), count, "a4");
    let _seed = seed_store(&store, "a4", &texts).await;

    let epoch_before = store.epoch();
    let snapshot_before = store.snapshot();
    let provider = FailKProvider::new(k, &vector);
    let arc: Arc<dyn EmbeddingProvider> = Arc::clone(&provider) as Arc<dyn EmbeddingProvider>;
    let returned = compose_boot_indexes(&store, Some(&arc)).await;
    let snapshot_after = store.snapshot();

    // Clause 1 — the existing `EmbeddingUnavailable`, for both k values.
    match &returned {
        Err(StoreError::EmbeddingUnavailable) => {}
        other => push_cex!(
            cexes,
            "A-4 (R-4) clause 1 (k = {k} of {count}): the seam must return \
             Err(EmbeddingUnavailable), observed {}",
            seam_shape(other)
        ),
    }

    // Clause 2 — `swap_snapshot` never ran, and the build moved no epoch.
    if !Arc::ptr_eq(&snapshot_before, &snapshot_after) {
        push_cex!(
            cexes,
            "A-4 (R-4) clause 2 (k = {k} of {count}): the previous snapshot must be \
             Arc::ptr_eq-identical on the failure path, observed FALSE (a partial publish)"
        );
    }
    if store.epoch() != epoch_before {
        push_cex!(
            cexes,
            "A-4 (R-4) clause 2 (k = {k} of {count}): the build must move no epoch — expected \
             {epoch_before}, observed {}",
            store.epoch()
        );
    }

    // Clause 3 — the flag stays honestly false; never a partial `VectorIndex`.
    if vector_flag(&store).await {
        push_cex!(
            cexes,
            "A-4 (R-4) clause 3 (k = {k} of {count}): subsystems.vector must be false after a \
             failed build, observed true"
        );
    }
    if store.snapshot().vectors.is_some() {
        push_cex!(
            cexes,
            "A-4 (R-4) clause 3 (k = {k} of {count}): no partially populated VectorIndex may be \
             observable, observed vectors: Some(..)"
        );
    }
    cexes
}

/// `A-4` clause 4 — the **two no-fire boundaries**: `None` provider ⇒ `Ok(None)`;
/// an all-`Ok` provider ⇒ `Ok(Some(_))`.
async fn cell_a4_boundaries(i: usize) -> Vec<String> {
    let mut cexes = Vec::new();
    let texts = gen_texts(row_seed(U5ISEIM50) ^ (300 + i as u64), 2, "a4b");

    let store_none = Arc::new(Store::new());
    let _seed_none = seed_store(&store_none, "a4bn", &texts).await;
    let returned_none = compose_boot_indexes(&store_none, None).await;
    match &returned_none {
        Ok(None) => {}
        other => push_cex!(
            cexes,
            "A-4 (R-4) clause 4 boundary (None provider): expected Ok(None), observed {}",
            seam_shape(other)
        ),
    }

    let store_ok = Arc::new(Store::new());
    let _seed_ok = seed_store(&store_ok, "a4bo", &texts).await;
    let all_ok = benign(&fixed_vector(3));
    let returned_ok = compose_boot_indexes(&store_ok, Some(&all_ok)).await;
    match &returned_ok {
        Ok(Some(_)) => {}
        other => push_cex!(
            cexes,
            "A-4 (R-4) clause 4 boundary (all-Ok provider): expected Ok(Some(_)), observed {}",
            seam_shape(other)
        ),
    }
    cexes
}

// ===========================================================================
// §3.5 — `A-5` / `P-IM-51` (b): the persist-exclusion cell (RED today)
// ===========================================================================

/// `A-5`'s four clauses on a temp durable directory: the discard at the seam; the
/// store-side rule across it; `persist_boot_derived_cache()` writing **nothing**
/// (observable only through the next `open_store`'s outcome, never a file name or a
/// layout — G-4); and the next `open_store` reporting **`Rebuilt { M-4 }`** — a lost
/// persist, never a false *validated* artifact.
async fn cell_a5(i: usize) -> Vec<String> {
    let mut cexes = Vec::new();
    let temp = TempRoot::new("a5");
    let path = temp.store_path();
    let cfg = durable_cfg(&path);

    let (store, first_outcome) = match open_store(&cfg) {
        Ok(v) => v,
        Err(e) => {
            push_cex!(
                cexes,
                "A-5 fixture: the durable store must open, observed Err({e:?})"
            );
            return cexes;
        }
    };
    if first_outcome
        != (DerivedLoadOutcome::Rebuilt {
            class: DerivedMismatch::M4,
        })
    {
        push_cex!(
            cexes,
            "A-5 fixture (§3.5 clause 4): the fixture's FIRST open_store must report \
             Rebuilt {{ M-4 }}, observed {first_outcome:?}"
        );
    }

    let store = Arc::new(store);
    let vector = fixed_vector(3);
    let texts = gen_texts(row_seed(U5ISEIM51) ^ (i as u64), 2, "a5");
    let _seed = seed_store(&store, "a5", &texts).await;
    let racer = RaceProvider::new(
        &store,
        Plan::CreateWiki {
            name: format!("u5ise-a5-race-{i}"),
        },
        &vector,
    );
    let arc: Arc<dyn EmbeddingProvider> = Arc::clone(&racer) as Arc<dyn EmbeddingProvider>;

    // Clause 1 — drive a discard at the seam (`A-1`'s fixture).
    let epoch_before = store.epoch();
    let snapshot_before = store.snapshot();
    let returned = compose_boot_indexes(&store, Some(&arc)).await;
    match &returned {
        Ok(None) => {}
        other => push_cex!(
            cexes,
            "A-5 clause 1: the seam must discard (Ok(None)) on the raced fixture, observed {}",
            seam_shape(other)
        ),
    }
    if store.epoch() <= epoch_before {
        push_cex!(
            cexes,
            "A-5 clause 1: the injected mutation must have committed and moved the epoch, observed \
             {epoch_before} → {}",
            store.epoch()
        );
    }

    // Clause 2 — the store-side rule applies here too (§2.2(iv)).
    if !Arc::ptr_eq(&snapshot_before, &store.snapshot()) {
        push_cex!(
            cexes,
            "A-5 clause 2: the snapshot must be Arc::ptr_eq-identical across the discard, observed \
             FALSE"
        );
    }
    if store.snapshot().vectors.is_some() {
        push_cex!(
            cexes,
            "A-5 clause 2: the discard must leave vectors: None (the bin-shaped persist then reads \
             vectors.is_none()), observed Some(..)"
        );
    }

    // Clause 3 — the bin-shaped persist step, on the discarded state.
    store.persist_boot_derived_cache();

    // Clause 4 — the observable the public API gives: the next `open_store` reading.
    match open_store(&cfg) {
        Ok((_reopened, outcome)) => {
            if outcome
                != (DerivedLoadOutcome::Rebuilt {
                    class: DerivedMismatch::M4,
                })
            {
                push_cex!(
                    cexes,
                    "A-5 clause 4: the next open_store must report Rebuilt {{ M-4 }} (a LOST \
                     persist), observed {outcome:?} — a red A-5 does not mean 'something was \
                     persisted under a moved epoch'; it means the discard did not happen"
                );
            }
        }
        Err(e) => push_cex!(
            cexes,
            "A-5 clause 4: the next open_store must succeed, observed Err({e:?})"
        ),
    }
    cexes
}

// ===========================================================================
// §5.1 `P-IM-50` — the row
// ===========================================================================

/// **`P-IM-50`** — *"on the rebuild branch, no index-bearing snapshot is COMPOSED or
/// INSTALLED with an epoch other than the epoch of the corpus it was derived from —
/// and a discard installs NOTHING, leaving the store's snapshot untouched."*
#[tokio::test]
async fn p_im_50_no_index_bearing_snapshot_with_a_foreign_epoch() {
    let id = "P-IM-50";
    let strat = U5ISE_STRAT_IDS[0];
    let tag = U5ISEIM50;
    let _ = row_seed(tag); // the row's sub-seed discipline is exercised by the fixtures
    let mut cexes: Vec<String> = Vec::new();
    let mut cells = Cells::default();
    let mut cases: u32 = 0;

    // R-1 (A-1): four generated instances (1..=4 embeddable nodes, varying vector
    // dimension, a generated mutation name).
    for i in 0..4usize {
        let failures = cell_a1(i).await;
        cells.record("A-1 (R-1 mid-build write)", &failures);
        cexes.extend(failures);
        cases += 1;
    }
    // R-2 (A-2): three generated instances (2..=4 embeddable nodes, the last deleted).
    for i in 0..3usize {
        let failures = cell_a2(i).await;
        cells.record("A-2 (R-2 mid-build node-delete)", &failures);
        cexes.extend(failures);
        cases += 1;
    }
    // R-3 (A-3): four generated instances, the no-race control.
    for i in 0..4usize {
        let failures = cell_a3(i).await;
        cells.record("A-3 (R-3 quiescent)", &failures);
        cexes.extend(failures);
        cases += 1;
    }
    // R-4 (A-4): six fail-on-k instances (k = 1 and k = n for n in 2..=4) plus the two
    // no-fire boundaries.
    for (idx, count) in [2usize, 3, 4].into_iter().enumerate() {
        for k in [1usize, count] {
            let failures = cell_a4_fail(k, count, idx).await;
            cells.record("A-4 (R-4 fail-on-k atomicity)", &failures);
            cexes.extend(failures);
            cases += 1;
        }
    }
    let boundary_failures = cell_a4_boundaries(0).await;
    cells.record("A-4 (R-4 no-fire boundaries)", &boundary_failures);
    cexes.extend(boundary_failures);
    cases += 1;
    // The second boundary instance is the same sweep's other arm; it is counted as a
    // second case because the two arms drive different providers.
    let boundary_failures_2 = cell_a4_boundaries(1).await;
    cells.record(
        "A-4 (R-4 no-fire boundaries, 2nd instance)",
        &boundary_failures_2,
    );
    cexes.extend(boundary_failures_2);
    cases += 1;

    cells.report(id);
    verdict(
        id,
        strat,
        &cexes,
        cases,
        U5ISE_EXECUTED_PIM50,
        U5ISE_REPORTED_TOTAL,
    );
}

// ===========================================================================
// §5.1 `P-IM-51` — the row
// ===========================================================================

/// **`P-IM-51`** — the fourth `Ok(None)` cause is the whole consequence chain, and on
/// the racing path the store keeps what it had: limb **(a)** the three-term chain on
/// an `EngineState::Ready` store with the provider wired, for both race shapes
/// (§3.1/§3.2); limb **(b)** the temp-durable-dir discard (§3.5, cell `A-5`); limb
/// **(c)** the live spawned-bin cells, reported here and executed there.
#[tokio::test]
async fn p_im_51_the_fourth_ok_none_cause_consequence_chain() {
    let id = "P-IM-51";
    let strat = U5ISE_STRAT_IDS[1];
    let mut cexes: Vec<String> = Vec::new();
    let mut cells = Cells::default();
    let mut cases: u32 = 0;

    // (a) — the write-race shape and the delete-race shape, each asserting ALL THREE
    // terms (flag, refusing leg, refusal class) and the discard itself.
    for (i, shape) in [RaceShape::Write, RaceShape::Delete]
        .into_iter()
        .enumerate()
    {
        let fixture = race_fixture(shape, "im51", 2, i).await;
        let mut failures = Vec::new();
        let returned = compose_boot_indexes(
            &fixture.store,
            Some(&(Arc::clone(&fixture.racer) as Arc<dyn EmbeddingProvider>)),
        )
        .await;
        if !matches!(returned, Ok(None)) {
            push_cex!(
                failures,
                "`P-IM-51`(a) [{shape:?} shape]: the seam must return Ok(None), observed {}",
                seam_shape(&returned)
            );
        }
        failures.extend(discard_chain(&fixture.store, &fixture.seed.wiki, "`P-IM-51`(a)").await);
        cells.record(
            match shape {
                RaceShape::Write => "A-1 (discard chain, write race)",
                RaceShape::Delete => "A-2 (discard chain, delete race)",
            },
            &failures,
        );
        cexes.extend(failures);
        cases += 1;
    }

    // (b) — the temp-durable-dir cell (A-5) twice: the persist is a lost persist, and
    // the next open_store is the observable (never a file name or a layout).
    for i in 0..2usize {
        let failures = cell_a5(i).await;
        cells.record("A-5 (persist exclusion on a temp durable dir)", &failures);
        cexes.extend(failures);
        cases += 1;
    }

    // (c) — the LIVE limb: executed by the spawned-bin cells (`B-1`…`B-4`) of
    // `tests/blind_u6_vector_index_freshness_greens.rs`; reported, never silent.
    println!(
        "[{id}] limb (c): executed by the spawned-bin cells B-1…B-4 \
         (tests/blind_u6_vector_index_freshness_greens.rs)"
    );

    cells.report(id);
    verdict(
        id,
        strat,
        &cexes,
        cases,
        U5ISE_EXECUTED_PIM51,
        U5ISE_REPORTED_TOTAL,
    );
}

// ===========================================================================
// §5.1 `P-SM-14` — the row
// ===========================================================================

/// S-1 — the index-free discard: the snapshot is `Arc`-identical with `vectors:
/// None`, and the flag/leg/status projection agrees element-wise (the explicit
/// `vector_search` leg too, and the fusion site with its refuse suppressed), with
/// **no** epoch mask and **no** `last_error` written for a discard.
async fn sm_s1_index_free_discard(i: usize) -> Vec<String> {
    let mut cexes = Vec::new();
    let fixture = race_fixture(RaceShape::Write, "sm1", 2, i).await;
    let store = &fixture.store;
    let snapshot_before = store.snapshot();
    let state_before = store.get_engine_status().await;
    let returned = compose_boot_indexes(
        store,
        Some(&(Arc::clone(&fixture.racer) as Arc<dyn EmbeddingProvider>)),
    )
    .await;
    let snapshot_after = store.snapshot();
    let status = store.get_engine_status().await;

    if !matches!(returned, Ok(None)) {
        push_cex!(
            cexes,
            "P-SM-14 S-1: the discard must return Ok(None), observed {}",
            seam_shape(&returned)
        );
    }
    if !Arc::ptr_eq(&snapshot_before, &snapshot_after) {
        push_cex!(
            cexes,
            "P-SM-14 S-1: a discard leaves the snapshot Arc::ptr_eq-identical, observed FALSE"
        );
    }
    if snapshot_after.vectors.is_some() {
        push_cex!(
            cexes,
            "P-SM-14 S-1: a discard leaves the vectors term UNCHANGED (None where it was None), \
             observed Some(..)"
        );
    }
    if status.subsystems.vector {
        push_cex!(
            cexes,
            "P-SM-14 S-1: subsystems.vector must be false, observed true"
        );
    }
    if status.state != state_before.state {
        push_cex!(
            cexes,
            "P-SM-14 S-1: no path writes an epoch mask or a state for a discard — expected \
             {:?}, observed {:?}",
            state_before.state,
            status.state
        );
    }
    if status.last_error.is_some() {
        push_cex!(
            cexes,
            "P-SM-14 S-1: no path writes a last_error for a discard, observed {:?}",
            status.last_error
        );
    }
    match vector_search_leg(store, &fixture.seed.wiki, fixture.benign.as_ref()).await {
        Err(StoreError::VectorIndexUnavailable) => {}
        other => push_cex!(
            cexes,
            "P-SM-14 S-1: the vector_search site must refuse VectorIndexUnavailable, observed \
             {}",
            other
                .err()
                .map(|e| format!("Err({e:?})"))
                .unwrap_or_else(|| "Ok(<hits>)".to_string())
        ),
    }
    cexes.extend(discard_chain(store, &fixture.seed.wiki, "P-SM-14 S-1").await);
    match fusion_leg(store, &fixture.seed.wiki).await {
        Ok(result) => {
            if result.engine != "gnosis" {
                push_cex!(
                    cexes,
                    "P-SM-14 S-1: the fusion site must answer Ok, observed engine {:?}",
                    result.engine
                );
            }
        }
        Err(e) => push_cex!(
            cexes,
            "P-SM-14 S-1: the fusion site consults the SAME predicate with its refuse suppressed \
             and must answer Ok, observed Err({e:?})"
        ),
    }
    cexes
}

/// S-2 — the install **positive control**: on the same fixture shape with no race the
/// install happens, all four consultation sites agree with a `true` flag, and the
/// fixture's geometry does produce the seeded identities as hits (which is what makes
/// S-3's *no stale hit* claim non-vacuous).
async fn sm_s2_install_control(i: usize) -> Vec<String> {
    let mut cexes = Vec::new();
    let store = Arc::new(Store::new());
    let vector = fixed_vector(3);
    let provider = benign(&vector);
    store.set_embedding_provider(Arc::clone(&provider));
    store.set_engine_state(EngineState::Ready);
    let texts = gen_texts(row_seed(U5ISESM14) ^ (i as u64), 2, "sm2");
    let seed = seed_store(&store, "sm2", &texts).await;

    let snapshot_before = store.snapshot();
    let returned = compose_boot_indexes(&store, Some(&provider)).await;
    if !matches!(returned, Ok(Some(_))) {
        push_cex!(
            cexes,
            "P-SM-14 S-2: the install path must return Ok(Some(_)), observed {}",
            seam_shape(&returned)
        );
    }
    if Arc::ptr_eq(&snapshot_before, &store.snapshot()) {
        push_cex!(
            cexes,
            "P-SM-14 S-2: on the install path the snapshot identity must CHANGE, observed \
             Arc::ptr_eq TRUE"
        );
    }
    if !is_fresh(&store) || !vector_flag(&store).await {
        push_cex!(
            cexes,
            "P-SM-14 S-2: the flag and the predicate must agree at true on the install path, \
             observed predicate {} / flag {}",
            is_fresh(&store),
            vector_flag(&store).await
        );
    }
    match vector_search_leg(&store, &seed.wiki, provider.as_ref()).await {
        Ok(hits) => {
            let ids: Vec<(String, String)> = hits
                .iter()
                .map(|i| (i.document_id.0.clone(), i.node_id.0.clone()))
                .collect();
            for identity in seed.identities() {
                if !ids.contains(&identity) {
                    push_cex!(
                        cexes,
                        "P-SM-14 S-2: the seeded identity ({}, {}) must be among the \
                         vector_search hits, observed {ids:?}",
                        identity.0,
                        identity.1
                    );
                }
            }
        }
        Err(e) => push_cex!(
            cexes,
            "P-SM-14 S-2: the vector_search site must answer Ok on a fresh index, observed \
             Err({e:?})"
        ),
    }
    match explicit_leg(&store, &seed.wiki).await {
        Ok(_) => {}
        Err(e) => push_cex!(
            cexes,
            "P-SM-14 S-2: the explicit rag_query site must serve a fresh index, observed Err({e:?})"
        ),
    }
    match fusion_leg(&store, &seed.wiki).await {
        Ok(_) => {}
        Err(e) => push_cex!(
            cexes,
            "P-SM-14 S-2: the fusion site must serve a fresh index, observed Err({e:?})"
        ),
    }
    cexes
}

/// S-3 — the **blessed** preserved-prior-index discard (§2.2(iv) limb 3, §3.2 clause
/// 5's note): a store that ALREADY carried an index-bearing snapshot on an epoch older
/// than the current one keeps it **untouched** on a discard — `Arc::ptr_eq` TRUE,
/// `vectors: Some(..)`, and therefore **not fresh** (the predicate's second term is
/// false), so every refusal leg built on it refuses and the fusion site serves **no
/// stale hit**.
async fn sm_s3_stale_preserved_discard(i: usize) -> Vec<String> {
    let mut cexes = Vec::new();
    let fixture = race_fixture(RaceShape::Write, "sm3", 2, i).await;
    let store = &fixture.store;
    let older = store.epoch();

    // The fixture-authored, legitimately-stale index-bearing snapshot (this is the
    // blessed preserved state, NOT a substitute for `A-1` clause 5, which opens
    // index-free).
    let mut entries: HashMap<(DocumentId, NodeId, FieldType), Vec<f32>> = HashMap::new();
    for identity in fixture.seed.identities() {
        entries.insert(
            (DocumentId(identity.0), NodeId(identity.1), FieldType::Full),
            fixed_vector(3),
        );
    }
    store.swap_snapshot(DerivedIndexes {
        lexical: None,
        vectors: Some(VectorIndex { entries }),
        epoch: older,
    });
    let preserved = store.snapshot();
    if preserved.epoch != older {
        push_cex!(
            cexes,
            "P-SM-14 S-3 fixture: the preserved snapshot must sit on the older epoch {older}, \
             observed {}",
            preserved.epoch
        );
    }

    let returned = compose_boot_indexes(
        store,
        Some(&(Arc::clone(&fixture.racer) as Arc<dyn EmbeddingProvider>)),
    )
    .await;
    let after = store.snapshot();

    if !matches!(returned, Ok(None)) {
        push_cex!(
            cexes,
            "P-SM-14 S-3: the raced seam must discard, observed {}",
            seam_shape(&returned)
        );
    }
    if store.epoch() <= older {
        push_cex!(
            cexes,
            "P-SM-14 S-3: the mutation must move the store's epoch past the preserved index's \
             {older}, observed {}",
            store.epoch()
        );
    }
    if !Arc::ptr_eq(&preserved, &after) {
        push_cex!(
            cexes,
            "P-SM-14 S-3: a store that already carried an index-bearing snapshot keeps it \
             UNTOUCHED on a discard — Arc::ptr_eq must be TRUE, observed FALSE"
        );
    }
    if after.vectors.is_none() {
        push_cex!(
            cexes,
            "P-SM-14 S-3: the preserved index must still be carried (vectors: Some(..)), observed \
             None"
        );
    }
    if is_fresh(store) {
        push_cex!(
            cexes,
            "P-SM-14 S-3: the blessed preserved state NEVER reads fresh (the predicate's equality \
             term is false), observed fresh true"
        );
    }
    if vector_flag(store).await {
        push_cex!(
            cexes,
            "P-SM-14 S-3: subsystems.vector must be false on the preserved stale state, observed \
             true"
        );
    }
    cexes.extend(discard_chain(store, &fixture.seed.wiki, "P-SM-14 S-3").await);
    match fusion_leg(store, &fixture.seed.wiki).await {
        Ok(result) => {
            let hits = hit_ids(&result);
            for identity in fixture.seed.identities() {
                if hits.contains(&identity) {
                    push_cex!(
                        cexes,
                        "P-SM-14 S-3: the fusion site must serve NO stale hit — the preserved \
                         index's identity ({}, {}) was returned {hits:?}",
                        identity.0,
                        identity.1
                    );
                }
            }
        }
        Err(e) => push_cex!(
            cexes,
            "P-SM-14 S-3: the fusion site must answer Ok (refuse suppressed), observed Err({e:?})"
        ),
    }
    cexes
}

/// S-4 — the four-consultation-site projection sweep (§5.1's *"the status
/// projection's four sites agree element-wise"*): over the `DerivedIndexes` states
/// reachable through the public `swap_snapshot` and the two engine states, the flag
/// is the predicate, the explicit `rag_query` site refuses iff the predicate is false
/// (FS-8 before the freshness leg when the engine is not `Ready`), the
/// `vector_search` site refuses iff the predicate is false, and the fusion site
/// answers `Ok` whenever the readiness gate passes. **One case**, its per-state
/// comparisons as sub-checks (§5.4 item 4).
async fn sm_s4_projection_sweep() -> Vec<String> {
    let mut cexes = Vec::new();
    let store = Arc::new(Store::new());
    let vector = fixed_vector(3);
    let provider = benign(&vector);
    store.set_embedding_provider(Arc::clone(&provider));
    store.set_engine_state(EngineState::Ready);
    let texts = gen_texts(row_seed(U5ISESM14) ^ 9, 2, "sm4");
    let seed = seed_store(&store, "sm4", &texts).await;
    let now = store.epoch();

    let mut entries: HashMap<(DocumentId, NodeId, FieldType), Vec<f32>> = HashMap::new();
    for identity in seed.identities() {
        entries.insert(
            (DocumentId(identity.0), NodeId(identity.1), FieldType::Full),
            fixed_vector(3),
        );
    }
    let index = VectorIndex { entries };

    let states: [(Option<VectorIndex>, u64, &str); 4] = [
        (None, now, "index-free"),
        (
            Some(index.clone()),
            now,
            "index-bearing, epoch-aligned (fresh)",
        ),
        (
            Some(index.clone()),
            now.saturating_sub(1),
            "index-bearing, older epoch (stale)",
        ),
        (
            Some(index),
            now + 3,
            "index-bearing, ahead epoch (not equal)",
        ),
    ];
    for (vectors, epoch, label) in states {
        store.swap_snapshot(DerivedIndexes {
            lexical: None,
            vectors,
            epoch,
        });
        let fresh = is_fresh(&store);
        if vector_flag(&store).await != fresh {
            push_cex!(
                cexes,
                "P-SM-14 S-4 [{label}]: subsystems.vector must equal vector_index_is_fresh(..) \
                 — observed flag {} / predicate {fresh}",
                vector_flag(&store).await
            );
        }
        match explicit_leg(&store, &seed.wiki).await {
            Ok(_) if fresh => {}
            Err(StoreError::VectorIndexUnavailable) if !fresh => {}
            other => push_cex!(
                cexes,
                "P-SM-14 S-4 [{label}]: the explicit site must serve iff fresh — observed {} \
                 (predicate {fresh})",
                other
                    .err()
                    .map(|e| format!("Err({e:?})"))
                    .unwrap_or_else(|| "Ok(<hits>)".to_string())
            ),
        }
        match vector_search_leg(&store, &seed.wiki, provider.as_ref()).await {
            Ok(_) if fresh => {}
            Err(StoreError::VectorIndexUnavailable) if !fresh => {}
            other => push_cex!(
                cexes,
                "P-SM-14 S-4 [{label}]: the vector_search site must serve iff fresh — observed {}",
                other
                    .err()
                    .map(|e| format!("Err({e:?})"))
                    .unwrap_or_else(|| "Ok(<hits>)".to_string())
            ),
        }
        match fusion_leg(&store, &seed.wiki).await {
            Ok(_) => {}
            Err(e) => push_cex!(
                cexes,
                "P-SM-14 S-4 [{label}]: the fusion site must answer Ok (refuse suppressed), \
                 observed Err({e:?})"
            ),
        }
    }

    // The readiness gate precedes the freshness leg on the explicit site: FS-8, never
    // FS-14 (§3's preamble; `B-3` is the live form of the same order).
    store.set_engine_state(EngineState::Unavailable);
    match explicit_leg(&store, &seed.wiki).await {
        Err(StoreError::EngineUnavailable) => {}
        other => push_cex!(
            cexes,
            "P-SM-14 S-4 [not-Ready]: the pre-READY gate must answer FS-8 before the freshness \
             leg — observed {}",
            other
                .err()
                .map(|e| format!("Err({e:?})"))
                .unwrap_or_else(|| "Ok(<hits>)".to_string())
        ),
    }
    cexes
}

/// **`P-SM-14`** — no index-bearing snapshot with a foreign epoch is ever observable,
/// the store's snapshot identity/state is what a discard preserves, and the
/// flag/leg/status projection stays element-wise consistent with it.
#[tokio::test]
async fn p_sm_14_state_and_identity_consistency() {
    let id = "P-SM-14";
    let strat = U5ISE_STRAT_IDS[2];
    let mut cexes: Vec<String> = Vec::new();
    let mut cells = Cells::default();
    let mut cases: u32 = 0;

    let failures = sm_s1_index_free_discard(0).await;
    cells.record("S-1 index-free discard preserves identity/state", &failures);
    cexes.extend(failures);
    cases += 1;

    let failures = sm_s2_install_control(0).await;
    cells.record("S-2 install positive control", &failures);
    cexes.extend(failures);
    cases += 1;

    let failures = sm_s3_stale_preserved_discard(1).await;
    cells.record("S-3 blessed stale-preserved discard", &failures);
    cexes.extend(failures);
    cases += 1;

    let failures = sm_s4_projection_sweep().await;
    cells.record("S-4 four-site projection sweep", &failures);
    cexes.extend(failures);
    cases += 1;

    cells.report(id);
    verdict(
        id,
        strat,
        &cexes,
        cases,
        U5ISE_EXECUTED_SM14,
        U5ISE_REPORTED_TOTAL,
    );
}

// ===========================================================================
// §5.1 `P-TP-12` — the source-text shape row (four limbs, comment-stripped,
// symbol-anchored; presence/order ONLY — never a freshness claim)
// ===========================================================================

/// The enforcement site's own file, read as text (the house `include_str!` +
/// `CARGO_MANIFEST_DIR` anchor).
const DURABLE_SRC: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/store/durable.rs"));

/// Rust source with line and block comments removed — the house instrument
/// (`tests/blind_auth_transport_greens.rs:113`): a doc comment that quotes a pinned
/// spelling must neither satisfy nor falsify a limb.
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

/// The byte offset of the first occurrence of `needle` at or after `from`.
fn find_from(src: &str, needle: &str, from: usize) -> Option<usize> {
    src.get(from..)?.find(needle).map(|at| from + at)
}

/// The balanced region that follows the first `{` at or after `anchor`: returned as
/// `(anchor_offset, end_exclusive)`. String and char literals are skipped so a brace
/// inside a literal cannot unbalance the walk. Comments are already stripped.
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
                // A char literal or a lifetime: only skip when a closing quote follows
                // within two bytes (a lifetime like `'a` must not swallow the text).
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

/// Every call site of `name(` in the text: `(call_offset, args_open, args_end)`.
fn call_sites(src: &str, name: &str) -> Vec<(usize, usize, usize)> {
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

/// The balanced brace region starting at `open` (which must be a `{`): used for a
/// variant's or a construction's field list.
fn brace_region_at(src: &str, open: usize) -> Option<(usize, usize)> {
    let bytes = src.as_bytes();
    if bytes.get(open) != Some(&b'{') {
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
            b'{' => depth += 1,
            b'}' => {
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

/// The balanced parens region starting at `open` (which must be a `(`).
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

/// The identifier token starting at `at` (byte offset), or `""` when the text there
/// does not start with an identifier.
fn ident_at(src: &str, at: usize) -> String {
    src.get(at..)
        .unwrap_or_default()
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect()
}

/// Every identifier token of `text`, in order. A token must START with a letter or
/// `_`, so a numeric literal (`0`) is never mistaken for an identifier.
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

/// The **top-level argument expressions** of an argument list — the region between the
/// parentheses of a call, split on the commas that sit at bracket/paren/brace depth zero
/// and outside string and char literals. Nested commas (`vectors.clone()`,
/// `f(a, b)`, `E { a: 1, b: 2 }`) never split, and the commas INSIDE a nested call's own
/// parentheses belong to that call, not to this list.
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
                // Char literal or lifetime, on `brace_region`'s own rule: only skip when
                // a closing quote follows within two bytes, so `'a` cannot swallow text.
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

/// Whether the argument expression `arg` **IS** the binding `name` — the strict reading
/// of §5.1 `P-TP-12` limb 1's *"the load branch carries the derived epoch out of
/// `load_validated_cache` into the install call"* — rather than an expression that
/// merely mentions it.
///
/// `text.contains(name)` AND a bare identifier-token test are **both too weak** for this
/// claim, and the reason is the defect class the unit closes: `epoch` is a substring of
/// `store.epoch()` **and** a token of it once the tokenizer splits on `.` and `(` — so
/// both predicates admit a **second read** passed as the stamp argument, which §2.2(i)
/// declares *"a WRONG implementation … not tolerated"* (with the stamp taken from a fresh
/// read, a commit landing between the verify and the install leaves the installed
/// snapshot stamped with the *current* epoch while its vectors come from the pre-commit
/// corpus). §3.6 item 2 gives the load branch **no behavioural witness** of its ordering,
/// so such a spelling would be reddened by **no** cell — hence the shape witness of record
/// must be strict at this site.
///
/// `Some` here means **exactly one** top-level argument of the list matches, which is the
/// whole claim (a bare `epoch` and an ascribed `epoch: u64` are the same *expression* and
/// both spell *the binding itself* — the form the landed install uses is
/// `store.install_validated_cache(vectors.clone(), embedding_cache, epoch)`,
/// `src/store/durable.rs:1492`).
///
/// The spellings the contract **does** admit stay admitted, each named:
///  * the bare binding at its argument position — the landed form above;
///  * a lawful **re-spelling**: a differently-named binding of the *one* M-2 read
///    (`let carried = store.epoch();`), which limb 1 resolves through
///    [`epoch_capture_bindings`] — **nothing here pins the identifier's NAME**;
///  * an argument that is a **larger expression the binding itself opens**, e.g. the
///    shorthand field init `Ready { vectors, embedding_cache, epoch }` carried through a
///    *positional* call (`install_validated_cache(v.0, v.1, v.2)`, or
///    `install_validated_cache(v.vectors, v.cache, v.epoch)` — the field name is not a
///    second capture). The binding must still be its own argument expression — a
///    **nested** occurrence is not the argument;
///  * a value **passed as a parameter** by a caller that captured it (limb 3(a)'s
///    directly-called-helper allowance): the parameter is the identifier, and the caller's
///    argument to *that* helper is out of this limb's region.
///
/// Deliberately NOT admitted: the binding appearing only inside a callee's parentheses
/// (`install_validated_cache(…, store.epoch())`), a literal, and a second read under any
/// name other than the bound one.
fn arg_is_binding(arg: &str, name: &str) -> bool {
    let Some(rest) = arg.trim().strip_prefix(name) else {
        return false;
    };
    // `ident_at`-style boundary test: the token must END at `name`'s end, so
    // `epoch_len` and `store.epoch()` (the token there starts after `.`) are excluded.
    if rest
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return false;
    }
    // `epoch` (the binding) or `epoch: u64` (the same expression, ascribed) are the
    // binding itself; `epoch + 1`, `epoch.method()` are NOT.
    let tail = rest.trim_start();
    tail.is_empty() || tail.starts_with(':')
}

/// Whether the argument list `args` (the region between a call's parentheses) passes the
/// binding **as one of its top-level arguments** — see [`arg_is_binding`] for why the
/// strict form is required and which spellings stay admitted. The list's own parentheses
/// are stripped first, so a top-level argument here is exactly one argument expression of
/// the call.
///
/// A list that **also** carries a fresh `store.epoch()` read as one of its arguments is
/// **not** admitted: the install would then receive the second read (§2.2(i)), whatever
/// the binding is doing elsewhere in the same call. The check reads a top-level argument
/// whose expression *is* the read, so a nested occurrence inside a lawful callee
/// (`install_validated_cache(…, helper(epoch))`) is untouched — that is the limb 3(a)
/// allowance, not a second capture.
fn carries_binding_as_arg(args: &str, bound: &str) -> bool {
    let inner = args
        .strip_prefix('(')
        .unwrap_or(args)
        .strip_suffix(')')
        .unwrap_or(args);
    let top = top_level_args(inner);
    if top.iter().any(|arg| arg.trim() == "store.epoch()") {
        return false;
    }
    top.iter().any(|arg| arg_is_binding(arg, bound))
}

/// Whether the `let` at `at` opens a PATTERN position (`if let …` / `while let …` /
/// `else if let …`), which binds no capture at all: the naive `;`-scan reported the
/// pattern's leading ident (`Ok` in `if let Ok(ValidatedCache::Ready { … }) = …`) as a
/// capture binding.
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

/// The `;` that ends the statement starting at `from`: the first one at brace/paren/
/// bracket depth zero and outside a literal — so a `let x = match … { … };` binding is
/// read to its OWN end and never into the block that follows it.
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
                // A char literal or a lifetime: only skip when a closing quote follows
                // within two bytes (a lifetime like `'a` must not swallow the text).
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

/// Split a comma-separated field/parameter list on its DEPTH-ZERO commas (a generic
/// type's own commas are nested and must not split a field).
fn split_field_list(list: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    let mut prev = ' ';
    for (i, c) in list.char_indices() {
        match c {
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ')' | ']' | '}' => {
                if prev != '-' {
                    depth -= 1;
                }
            }
            ',' if depth == 0 => {
                out.push(&list[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        prev = c;
    }
    out.push(&list[start..]);
    out
}

/// The **epoch CAPTURE bindings** of a region, resolved by the contract's own rule
/// (§5.1 limb 2: the rebuild branch's install call *"passes a value read before
/// `build_boot_vector_index(` is called"*): a read of `store.epoch()` bound to an
/// identifier — `let derived_epoch = store.epoch();`.
///
/// Each exclusion is a false positive the naive `;`-scan produced, and each is named:
///  * a PATTERN position (`if let Ok(ValidatedCache::Ready { … }) = …` / `while let …`)
///    binds no capture, and its leading ident (`Ok`) is no capture name;
///  * a binding whose LHS is not a plain identifier (a tuple, struct or type-ascribed
///    PATTERN) binds no single value;
///  * a `;`-delimited span whose initializer does not read the epoch at all — a
///    non-capture match: the scan ran past a pattern into the next block.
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
        // A capture binds ONE value: `ident = …` or `ident: Type = …`, nothing else.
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
        // The LHS holds no call, so a read anywhere in the statement IS the initializer.
        if region[at + 4..end].contains("epoch()") {
            out.push((name, at));
        }
    }
    out
}

/// The identifiers admissible as **THE DERIVED EPOCH** at a comparison site (§5.1
/// limb 3: *"a re-read of `store.epoch()` compared against the derived epoch"*): every
/// epoch capture binding of the function text (limb 2's own rule), plus every
/// identifier bound by a `ValidatedCache::Ready { … }` pattern — the value limb 1 has
/// the load branch carry out of `load_validated_cache`.
fn derived_epoch_idents(func_region: &str) -> Vec<String> {
    let mut out: Vec<String> = epoch_capture_bindings(func_region)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    if let Some(ready_at) = func_region.find("ValidatedCache::Ready") {
        if let Some(open) = find_from(func_region, "{", ready_at) {
            if let Some((_, end)) = brace_region_at(func_region, open) {
                for field in split_field_list(&func_region[open + 1..end - 1]) {
                    let binder = field.split_once(':').map_or(field, |(_, b)| b).trim();
                    let name = ident_at(binder, 0);
                    if !name.is_empty() && name != "_" && !out.contains(&name) {
                        out.push(name);
                    }
                }
            }
        }
    }
    out
}

/// The parameter identifiers of the `fn …( … )` header the region opens with. A
/// directly-called predicate helper (§5.1 limb 3(a)) receives the derived epoch as an
/// ARGUMENT, so its own parameters are admissible at its comparison site.
fn helper_params(region: &str, anchor: &str) -> Vec<String> {
    let Some((open, end)) = paren_region(region, anchor.len() - 1) else {
        return Vec::new();
    };
    split_field_list(&region[open + 1..end - 1])
        .iter()
        .filter_map(|p| {
            let binder = p.trim().split_once(':').map_or(p.trim(), |(n, _)| n).trim();
            let name = ident_at(binder, 0);
            (!name.is_empty() && name != "self").then_some(name)
        })
        .collect()
}

/// §5.1 limb 3's shape, in the presence/order sense only. It requires, **in the
/// window that precedes the branch's own install call**:
///
/// 1. a **RE-READ of the store's epoch** (`epoch()`) on one side of a comparison;
/// 2. compared with `!=`/`==` against **the DERIVED epoch** on the other side — an
///    identifier admitted by `derived` (the function's capture bindings and its
///    `ValidatedCache::Ready { … }` fields, per limbs 2 and 1) **or** by the branch's
///    own install arguments (`install_args`: the value the branch installs is by
///    construction the derived one). A comparison against a **second re-read** is NOT
///    the derived epoch, and neither is a literal or an unrelated local;
/// 3. an **`Ok(None)` mismatch arm** at an offset AFTER that comparison. The window
///    ends at the branch's install call's `(`, so that arm precedes the install call.
///
/// Nothing here is a freshness claim (§6 form 3).
fn has_verify_before_install_shape(region: &str, derived: &[String], install_args: &str) -> bool {
    let admitted: Vec<String> = derived
        .iter()
        .cloned()
        .chain(ident_tokens(install_args))
        .collect();
    for op in ["!=", "=="] {
        let mut from = 0usize;
        while let Some(op_at) = find_from(region, op, from) {
            from = op_at + op.len();
            // The two sides of the comparison, cut at the enclosing `{`/`}`/`;` and at
            // the next `{`/`;`/`&&`/`||`.
            let lhs_start = region[..op_at].rfind(['{', '}', ';']).map_or(0, |i| i + 1);
            let lhs = &region[lhs_start..op_at];
            let rhs_end = ["{", ";", "&&", "||"]
                .iter()
                .filter_map(|d| find_from(region, d, op_at + op.len()))
                .min()
                .unwrap_or(region.len());
            let rhs = &region[op_at + op.len()..rhs_end];
            let other = match (lhs.contains("epoch()"), rhs.contains("epoch()")) {
                (true, false) => rhs,
                (false, true) => lhs,
                // Neither side reads the epoch, or both do (two re-reads compare
                // nothing derived — §5.1 limb 3's own term).
                _ => continue,
            };
            if !ident_tokens(other).iter().any(|t| admitted.contains(t)) {
                continue;
            }
            if find_from(region, "Ok(None)", op_at + op.len()).is_some() {
                return true;
            }
        }
    }
    false
}

/// The identifiers called as `ident(` inside a window (for limb 3's
/// directly-called-predicate-helper admission).
fn called_idents(window: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = window.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] != b'(' {
            continue;
        }
        let mut start = i;
        while start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_') {
            start -= 1;
        }
        if start == i {
            continue;
        }
        let name = String::from_utf8_lossy(&bytes[start..i]).to_string();
        if name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && !matches!(
                name.as_str(),
                "if" | "while" | "match" | "for" | "Some" | "Ok" | "Err" | "Vec"
            )
            && !out.contains(&name)
        {
            out.push(name);
        }
    }
    out
}

/// One limb's outcome: `(counterexamples, instrument_failures)`.
fn limb(id: &str, cexes: &mut Vec<String>, instrument: &mut Vec<String>, failure: Option<String>) {
    match failure {
        None => {}
        Some(message) => {
            if message.starts_with("INSTRUMENT FAILURE") {
                instrument.push(format!("[{id}] {message}"));
            }
            push_cex!(cexes, "[{id}] {message}");
        }
    }
}

/// Limb 1 — the load branch **carries the derived epoch out of `load_validated_cache`
/// into the install call**: the private `ValidatedCache::Ready` carries an epoch term;
/// the M-2 comparison binds against a value bound from the epoch read itself (**and to
/// no later read**); the construction carries that same bound value; and the caller's
/// load-arm install call receives it.
fn limb1(src: &str) -> Option<String> {
    let Some((_, enum_end)) = brace_region(src, "enum ValidatedCache") else {
        return Some(
            "INSTRUMENT FAILURE: the `enum ValidatedCache` region resolved empty".to_string(),
        );
    };
    let enum_region = &src[..enum_end];
    let Some(ready_at) = enum_region.rfind("Ready {") else {
        return Some(
            "INSTRUMENT FAILURE: `enum ValidatedCache` carries no `Ready {` variant".to_string(),
        );
    };
    let Some((_, ready_end)) = brace_region_at(src, ready_at + 6) else {
        return Some(
            "INSTRUMENT FAILURE: the `Ready` variant's field list is unbalanced".to_string(),
        );
    };
    let ready_fields = &src[ready_at..ready_end];
    if !ready_fields.contains("epoch") {
        return Some(format!(
            "limb 1: the private `ValidatedCache::Ready` must carry an epoch term, observed \
             fields {ready_fields:?}"
        ));
    }

    let Some((load_at, load_end)) = brace_region(src, "fn load_validated_cache(") else {
        return Some(
            "INSTRUMENT FAILURE: the `fn load_validated_cache(` region resolved empty".to_string(),
        );
    };
    let load_region = &src[load_at..load_end];
    let bindings = epoch_capture_bindings(load_region);
    let Some((bound, _)) = bindings.first() else {
        return Some(
            "limb 1: `load_validated_cache` must bind its epoch read (`let <name> = …epoch();`) so \
             the M-2 comparison and the `Ready` construction share one value — observed no such \
             binding"
                .to_string(),
        );
    };
    if !load_region.contains("corpus_epoch") || !load_region.contains(bound.as_str()) {
        return Some(format!(
            "limb 1: the M-2 comparison must bind against the carried value `{bound}` — observed \
             the term `corpus_epoch` or the binding missing from the region"
        ));
    }
    let Some(ready_construct_at) = load_region.find("Ready {") else {
        return Some("limb 1: `load_validated_cache` constructs no `Ready {`".to_string());
    };
    let Some((_, construct_end)) = brace_region_at(src, load_at + ready_construct_at + 6) else {
        return Some(
            "INSTRUMENT FAILURE: the `Ready` construction's field list is unbalanced".to_string(),
        );
    };
    let construct = &src[load_at + ready_construct_at..construct_end];
    if !construct.contains(bound.as_str()) {
        return Some(format!(
            "limb 1: the `Ready` construction must carry the bound value `{bound}` (a second \
             `store.epoch()` read is a WRONG implementation, §2.2(i)) — observed {construct:?}"
        ));
    }

    let Some((fn_at, fn_end)) = brace_region(src, "fn compose_boot_indexes(") else {
        return Some(
            "INSTRUMENT FAILURE: the `fn compose_boot_indexes(` region resolved empty".to_string(),
        );
    };
    let fn_region = &src[fn_at..fn_end];
    let Some(anchor_at) = fn_region.find("built.as_ref()") else {
        return Some("INSTRUMENT FAILURE: the `built.as_ref()` anchor is absent".to_string());
    };
    let load_installs: Vec<(usize, usize, usize)> =
        call_sites(fn_region, "install_validated_cache(")
            .into_iter()
            .filter(|(at, _, _)| *at < anchor_at)
            .collect();
    let Some((_, args_open, args_end)) = load_installs.first().copied() else {
        return Some(
            "limb 1: the load branch's `install_validated_cache(` call was not located before the \
             `built.as_ref()` anchor"
                .to_string(),
        );
    };
    let args = &fn_region[args_open..args_end];
    // §5.1 limb 1's argument rule, in its STRICT form (gate-4 host fix F2): the install
    // call must pass **the capture binding** `bound` — the identifier the M-2 read was
    // bound to in `load_validated_cache` and carried in `Ready` — **as one of its own
    // top-level arguments**. The superseded form read
    // `!args.contains(bound) && !args.contains("epoch")`, whose second disjunct is
    // satisfied by **any** argument list spelling the substring `epoch` — including a
    // second `store.epoch()` read passed as the stamp, which is exactly the WRONG
    // implementation §2.2(i) refuses (the installed snapshot would be stamped with the
    // *current* epoch while its vectors came from the pre-commit corpus). Because §3.6
    // item 2 gives the load branch no behavioural witness of its discard/ordering, that
    // disjunct left the defect class unwitnessed by every cell in the tree. The strict
    // predicate ([`carries_binding_as_arg`]) admits the landed
    // `(vectors.clone(), embedding_cache, epoch)` (`src/store/durable.rs:1492`), a lawful
    // re-spelling of the bound value, and a caller-captured parameter (limb 3(a)) — and
    // REJECTS `store.epoch()`.
    //
    // The other stages of limb 1 keep their own readings unchanged: this repair touches
    // the one site the finding names (the install call's argument list), so no other
    // cell — limb or row — is strengthened or weakened.
    if !carries_binding_as_arg(args, bound) {
        return Some(format!(
            "limb 1: the load branch's install call must carry the derived epoch `{bound}` out of \
             `load_validated_cache` as the capture binding itself, passed as an argument — a second \
             `store.epoch()` read is a WRONG implementation (§2.2(i)); observed arguments {args:?}"
        ));
    }
    None
}

/// Limb 2 — the rebuild branch's install call **passes a value read before
/// `build_boot_vector_index(` is called** (the capture read's offset precedes the
/// build-call's offset in the function text).
fn limb2(src: &str) -> Option<String> {
    let Some((fn_at, fn_end)) = brace_region(src, "fn compose_boot_indexes(") else {
        return Some(
            "INSTRUMENT FAILURE: the `fn compose_boot_indexes(` region resolved empty".to_string(),
        );
    };
    let fn_region = &src[fn_at..fn_end];
    let Some(build_at) = fn_region.find("build_boot_vector_index(") else {
        return Some(
            "INSTRUMENT FAILURE: the `build_boot_vector_index(` call was not located".to_string(),
        );
    };
    let before_build = &fn_region[..build_at];
    let bindings = epoch_capture_bindings(before_build);
    let Some((bound, _)) = bindings.first() else {
        return Some(format!(
            "limb 2: the rebuild branch must read `store.epoch()` into a local BEFORE \
             `build_boot_vector_index(` is called — looked for a capture binding of the form \
             `let <ident> = …epoch()…;` (an `if let`/`while let` pattern position and any binding \
             whose initializer does not read the epoch are NOT captures) in the function text \
             preceding the build call at offset {build_at} — observed no such capture read"
        ));
    };
    let Some(anchor_at) = fn_region.find("built.as_ref()") else {
        return Some("INSTRUMENT FAILURE: the `built.as_ref()` anchor is absent".to_string());
    };
    let rebuild_installs: Vec<(usize, usize, usize)> =
        call_sites(fn_region, "install_validated_cache(")
            .into_iter()
            .filter(|(at, _, _)| *at > anchor_at)
            .collect();
    let Some((_, args_open, args_end)) = rebuild_installs.first().copied() else {
        return Some(
            "limb 2: the rebuild branch's `install_validated_cache(` call was not located inside \
             the `built.as_ref()` arm"
                .to_string(),
        );
    };
    let args = &fn_region[args_open..args_end];
    if !args.contains(bound.as_str()) {
        return Some(format!(
            "limb 2: the rebuild branch's install call must pass the pre-walk capture `{bound}` — \
             observed arguments {args:?}"
        ));
    }
    None
}

/// Limb 3 — **verify BEFORE install** on **each** branch: a re-read of `store.epoch()`
/// compared against **the derived epoch** (`!=`/`==`) is followed by a mismatch arm
/// yielding an `Ok(None)` form, and that arm's offset PRECEDES the branch's own install
/// call's offset. A **directly-called predicate helper is admitted** (round-3 critique
/// 8(a)), and the per-branch pairing is resolved by the `built.as_ref()` anchor (8(b)).
/// The comparison is checked against the derived epoch itself (see
/// [`has_verify_before_install_shape`]) — never against a second re-read or a literal.
fn limb3(src: &str) -> Option<String> {
    let Some((fn_at, fn_end)) = brace_region(src, "fn compose_boot_indexes(") else {
        return Some(
            "INSTRUMENT FAILURE: the `fn compose_boot_indexes(` region resolved empty".to_string(),
        );
    };
    let fn_region = &src[fn_at..fn_end];
    let Some(anchor_at) = fn_region.find("built.as_ref()") else {
        return Some("INSTRUMENT FAILURE: the `built.as_ref()` anchor is absent".to_string());
    };
    let installs = call_sites(fn_region, "install_validated_cache(");
    if installs.len() < 2 {
        return Some(format!(
            "INSTRUMENT FAILURE: expected the two branch install calls, located {}",
            installs.len()
        ));
    }
    let load_install = installs
        .iter()
        .find(|(at, _, _)| *at < anchor_at)
        .map(|(_, o, e)| (*o, *e));
    let rebuild_install = installs
        .iter()
        .find(|(at, _, _)| *at > anchor_at)
        .map(|(_, o, e)| (*o, *e));

    // The load branch's window starts at ITS OWN arm (the `ValidatedCache::Ready`
    // pattern), and the rebuild branch's at the `built.as_ref()` anchor: the
    // per-branch pairing's resolution rule (§5.1 limb 3(b)), so an arm's window can
    // never borrow the other branch's shape.
    let load_arm = fn_region[..anchor_at].rfind("ValidatedCache::Ready");
    let branches = [
        ("load", load_arm, load_install),
        ("rebuild", Some(anchor_at), rebuild_install),
    ];
    // The derived-epoch identifiers this function may compare a re-read against:
    // limb 2's capture bindings plus limb 1's `ValidatedCache::Ready` fields.
    let derived = derived_epoch_idents(fn_region);

    for (branch, window_start, install) in branches {
        let (Some(window_start), Some((args_open, args_end))) = (window_start, install) else {
            return Some(format!(
                "INSTRUMENT FAILURE: the {branch} branch's window or install call was not located"
            ));
        };
        if args_open < window_start {
            return Some(format!(
                "INSTRUMENT FAILURE: the {branch} branch's install call precedes its own window"
            ));
        }
        let pre = &fn_region[window_start..args_open];
        let install_args = &fn_region[args_open..args_end];
        if has_verify_before_install_shape(pre, &derived, install_args) {
            continue;
        }
        // The directly-called-predicate-helper admission: a helper this window calls,
        // whose own body carries the comparison and the mismatch arm. A helper receives
        // the derived epoch as an ARGUMENT, so its own parameters are admissible there.
        let mut admitted = false;
        for name in called_idents(pre) {
            let anchor = format!("fn {name}(");
            if let Some((h_at, h_end)) = brace_region(src, &anchor) {
                let body = &src[h_at..h_end];
                if body.len() > anchor.len() + 2 {
                    let mut helper_admitted = derived_epoch_idents(body);
                    helper_admitted.extend(helper_params(body, &anchor));
                    if has_verify_before_install_shape(body, &helper_admitted, "") {
                        admitted = true;
                        break;
                    }
                }
            }
        }
        if !admitted {
            return Some(format!(
                "limb 3: the {branch} branch must re-read `store.epoch()`, compare it with \
                 `!=`/`==` against THE DERIVED EPOCH and yield an `Ok(None)` mismatch arm BEFORE \
                 its own `install_validated_cache(` call (the call's args open at offset \
                 {args_open} of the function text) — looked for a comparison whose non-epoch side \
                 names a derived epoch ({derived:?}, or an identifier this branch installs \
                 {install_args:?}), followed by `Ok(None)`; a comparison against a second \
                 `epoch()` re-read, a literal or an unrelated local is NOT this shape — observed \
                 neither the shape nor an admitted predicate helper"
            ));
        }
    }
    None
}

/// Limb 4 — the **negative control**: `install_validated_cache`'s text no longer
/// carries the `self.epoch()`-shaped stamp. Its evasion is disclosed (the public
/// `Store::epoch` can be re-spelled), so **no cell may read this limb as evidence of
/// any behaviour** (§5.1 limb 4).
fn limb4(src: &str) -> Option<String> {
    let Some((at, end)) = brace_region(src, "fn install_validated_cache(") else {
        return Some(
            "INSTRUMENT FAILURE: the `fn install_validated_cache(` region resolved empty"
                .to_string(),
        );
    };
    let region = &src[at..end];
    if region.contains("epoch()") {
        return Some(
            "limb 4 (negative control): `install_validated_cache` must no longer carry the \
             `self.epoch()`-shaped stamp — the stamp is the passed-in derived epoch"
                .to_string(),
        );
    }
    None
}

/// **`P-TP-12`** — the enforcement site's argument shape is present, in order: an
/// occurrence/order witness, **never** a freshness claim (§6 form 3). It proves
/// **shape**; it proves **no** behaviour, and it is the load branch's **only**
/// witness of its ordering (§3.6).
#[test]
fn p_tp_12_enforcement_site_argument_shape() {
    let id = "P-TP-12";
    let strat = U5ISE_STRAT_IDS[3];
    let src = strip_comments(DURABLE_SRC);
    let mut cexes: Vec<String> = Vec::new();
    let mut instrument: Vec<String> = Vec::new();
    let mut cells = Cells::default();
    let mut cases: u32 = 0;

    let mut run = |name: &'static str,
                   outcome: Option<String>,
                   cexes: &mut Vec<String>,
                   instrument: &mut Vec<String>,
                   cases: &mut u32| {
        let failures: Vec<String> = outcome.into_iter().collect();
        cells.record(name, &failures);
        limb(id, cexes, instrument, failures.first().cloned());
        *cases += 1;
    };

    // One case = one limb; the region resolution is the instrument self-test.
    run(
        "L1 the load branch carries the derived epoch into the install call",
        limb1(&src),
        &mut cexes,
        &mut instrument,
        &mut cases,
    );
    run(
        "L2 the rebuild capture read precedes the build call",
        limb2(&src),
        &mut cexes,
        &mut instrument,
        &mut cases,
    );
    run(
        "L3 verify-before-install on each branch",
        limb3(&src),
        &mut cexes,
        &mut instrument,
        &mut cases,
    );
    run(
        "L4 the negative control (no self.epoch() stamp)",
        limb4(&src),
        &mut cexes,
        &mut instrument,
        &mut cases,
    );

    if instrument.is_empty() {
        println!("[{id}] instrument self-test: every limb's region resolved by symbol anchor");
    } else {
        println!("[{id}] INSTRUMENT FAILURES (§5.1: never a silent red): {instrument:?}");
    }
    println!(
        "[{id}] limbs read COMMENT-STRIPPED text, regions located by SYMBOL ANCHOR \
         (fn compose_boot_indexes( / enum ValidatedCache / fn load_validated_cache( / \
         fn install_validated_cache( / built.as_ref()) — presence/order ONLY"
    );
    cells.report(id);
    verdict(
        id,
        strat,
        &cexes,
        cases,
        U5ISE_EXECUTED_TP12,
        U5ISE_REPORTED_TOTAL,
    );
}

// ===========================================================================
// §5.4 item 6 — the unit's fourth (budget-discipline) witness
// ===========================================================================

/// The **budget-discipline witness** of §5.4 item 6: **`caps.len() == 4`**, the exact
/// cap vector `[48, 36, 30, 18]` element-wise, **`Σ caps == 132`** as a literal, every
/// cap `≤ 100`, every **executed** count `> 0` and `≤` its own row's cap, and the
/// **executed `Σ`** against the literal pinned at the red stage (`31`). It also pins
/// the four tags **by value** (a tag move re-seeds a row's corpus) and the four
/// pairwise-distinct `strat:` ids, each the prefix of **exactly one** cell of its own
/// row in the contract's §5.1 register table.
///
/// It asserts **no other unit's** cap total and this unit's `132` **does NOT join the
/// `1592` binary ledger** (§5.4 item 6) — no `props_dd1.rs` ledger cell is touched.
#[test]
fn u5ise_layer_budget_discipline() {
    // (id, tag, cap, executed literal, strat: id)
    let reg_rows: [(&str, u64, u32, u32, &str); 4] = [
        (
            "P-IM-50",
            U5ISEIM50,
            B_U5ISE_PIM50,
            U5ISE_EXECUTED_PIM50,
            U5ISE_STRAT_IDS[0],
        ),
        (
            "P-IM-51",
            U5ISEIM51,
            B_U5ISE_PIM51,
            U5ISE_EXECUTED_PIM51,
            U5ISE_STRAT_IDS[1],
        ),
        (
            "P-SM-14",
            U5ISESM14,
            B_U5ISE_SM14,
            U5ISE_EXECUTED_SM14,
            U5ISE_STRAT_IDS[2],
        ),
        (
            "P-TP-12",
            U5ISETP12,
            B_U5ISE_TP12,
            U5ISE_EXECUTED_TP12,
            U5ISE_STRAT_IDS[3],
        ),
    ];
    let mut cexes: Vec<String> = Vec::new();

    // §5.4 item 6's pre-flight reconciliation: §5.1's table carries EXACTLY four data
    // rows, and the clauses that price the row set agree with the table.
    if reg_rows.len() != 4 {
        push_cex!(
            cexes,
            "§5.4 item 6: the layer must carry exactly 4 rows, observed {}",
            reg_rows.len()
        );
    }
    let reg_caps: [u32; 4] = [B_U5ISE_PIM50, B_U5ISE_PIM51, B_U5ISE_SM14, B_U5ISE_TP12];
    let pinned_caps: [u32; 4] = [48, 36, 30, 18];
    if reg_caps.len() != 4 {
        push_cex!(
            cexes,
            "§5.4 item 6: `caps.len() == 4`, observed {}",
            reg_caps.len()
        );
    }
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
                "{id} executed {executed} cases == its cap: §10 item 5 pins cases ≤ cap and NEVER \
                 cases == cap"
            );
        }
    }
    let cap_total: u32 = reg_rows.iter().map(|(_, _, c, _, _)| *c).sum();
    if cap_total != 132 {
        push_cex!(
            cexes,
            "§5.2: Σ caps {cap_total} drifted from the pinned 132 (48/36/30/18)"
        );
    }
    if cap_total > 400 {
        push_cex!(
            cexes,
            "§5.2: Σ caps {cap_total} exceeds the ≤ 400 per-unit cap"
        );
    }
    if cap_total != U5ISE_CAP_TOTAL {
        push_cex!(
            cexes,
            "§5.2: Σ caps {cap_total} != the constant U5ISE_CAP_TOTAL {U5ISE_CAP_TOTAL}"
        );
    }
    let executed_total: u32 = reg_rows.iter().map(|(_, _, _, e, _)| *e).sum();
    if executed_total != U5ISE_EXECUTED_TOTAL {
        push_cex!(
            cexes,
            "§5.4 item 7: the executed Σ {executed_total} != the red-stage literal \
             {U5ISE_EXECUTED_TOTAL} — a corpus edit fails on a LITERAL instead of agreeing with \
             itself"
        );
    }

    // §5.3 — the four tags PINNED by value: each is the eight-byte ASCII window that
    // carries the row's distinguishing suffix, and its `u64` seeds the row's corpus.
    let pinned_tags: [(&str, u64, &str); 4] = [
        ("P-IM-50", 0x4953_4550_494D_3530, "U5ISEPIM50"),
        ("P-IM-51", 0x4953_4550_494D_3531, "U5ISEPIM51"),
        ("P-SM-14", 0x3549_5345_534D_3134, "U5ISESM14"),
        ("P-TP-12", 0x3549_5345_5450_3132, "U5ISETP12"),
    ];
    for (i, (id, tag, _, _, _)) in reg_rows.iter().enumerate() {
        let (want_id, want_tag, want_name) = pinned_tags[i];
        if id != &want_id {
            push_cex!(cexes, "§5.3: row {i} must be {want_id}, observed {id}");
        }
        if *tag != want_tag {
            push_cex!(
                cexes,
                "§5.3: {id}'s tag must be the pinned {want_tag:#018x}, observed {tag:#018x} — a tag \
                 move re-seeds the row's corpus"
            );
        }
        let bytes = tag.to_be_bytes();
        if !bytes.iter().all(|b| b.is_ascii()) {
            push_cex!(
                cexes,
                "§5.3: {id}'s tag must be an ASCII word, observed {bytes:?}"
            );
        }
        let window = String::from_utf8_lossy(&bytes).to_string();
        if !want_name.contains(&window) {
            push_cex!(
                cexes,
                "§5.3: {id}'s tag bytes {window:?} must be an eight-byte window of the tag name \
                 {want_name:?} (the `U5ISE` prefix is shared, so the distinguishing suffix is what \
                 keeps the four constants pairwise distinct)"
            );
        }
    }
    for (i, (id, tag, _, _, _)) in reg_rows.iter().enumerate() {
        for (other_id, other_tag, _, _, _) in reg_rows.iter().skip(i + 1) {
            if tag == other_tag {
                push_cex!(
                    cexes,
                    "§5.3: {id} and {other_id} share the tag {tag:#018x} — the four tags must be \
                     pairwise distinct"
                );
            }
        }
    }

    // §5.3 — the four `strat:` ids: pairwise distinct and each the prefix of exactly
    // ONE cell of its own register row in the contract's §5.1 table.
    for (i, (id, _tag, _, _, strat)) in reg_rows.iter().enumerate() {
        if !strat.starts_with("strat:install-seam-") {
            push_cex!(
                cexes,
                "§5.3: {id}'s `strat:` id must begin with `strat:install-seam-`, observed {strat}"
            );
        }
        if reg_rows
            .iter()
            .skip(i + 1)
            .any(|(_, _, _, _, other)| other == strat)
        {
            push_cex!(
                cexes,
                "§5.3: {id}'s `strat:` id is shared with another row — the ids are pairwise distinct"
            );
        }
    }
    match std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/specs/u5-install-seam-epoch.md"),
    ) {
        Ok(spec) => {
            for (id, _tag, _, _, strat) in reg_rows.iter() {
                let needle = format!("| **`{id}`**");
                let Some(line) = spec.lines().find(|l| l.trim_start().starts_with(&needle)) else {
                    push_cex!(
                        cexes,
                        "§5.1/§5.3: the register table carries no row for `{id}` — the contract's \
                         table is the ONE home for the four `strat:` ids"
                    );
                    continue;
                };
                let begins = line.split('|').filter(|c| c.contains(strat)).count();
                if begins != 1 {
                    push_cex!(
                        cexes,
                        "§5.3: {id}'s `strat:` id `{strat}` must appear in EXACTLY ONE cell of its \
                         register row, observed {begins}"
                    );
                }
            }
        }
        Err(e) => push_cex!(
            cexes,
            "INSTRUMENT FAILURE: the unit's contract is unreadable ({e}) — the §5.1 register table \
             is the ids' one home"
        ),
    }

    // §5.4 item 5 — the named-but-not-executed limbs are declared and counted.
    if U5ISE_REPORTED_LIMBS.len() as u32 != U5ISE_REPORTED_TOTAL {
        push_cex!(
            cexes,
            "§5.4 item 5: the reported-limb buckets total {} != the pinned {U5ISE_REPORTED_TOTAL}",
            U5ISE_REPORTED_LIMBS.len()
        );
    }

    // §5.4 item 6 — no other unit's cap total, and this unit's 132 stays OUT of the
    // 1592 binary ledger (no `props_dd1.rs` cell moves).
    assert_eq!(
        U5ISE_CAP_TOTAL, 132,
        "§5.2: this unit's Σ caps is 132, kept OUT of the 1592 binary ledger"
    );
    assert_ne!(
        U5ISE_CAP_TOTAL, 1592,
        "§5.4 item 6: this unit's 132 must NOT join the 1592 binary ledger"
    );

    assert!(cexes.is_empty(), "[U5ISE-layer] BROKEN: {cexes:?}");
    println!("[U5ISE-layer] rows: 4/4 reported a verdict");
    println!("[U5ISE-layer] caps: {pinned_caps:?} Σ = {cap_total} ≤ 400, every cap ≤ 100");
    println!("[U5ISE-layer] executed: {executed_total} ≤ Σ caps {cap_total}");
    println!(
        "[U5ISE-layer] tag/strat pinning: 4 tags by value + 4 pairwise-distinct `strat:` ids, each \
         the prefix of exactly one register cell"
    );
    println!(
        "[U5ISE-layer] reported (not executed) limbs: {}",
        U5ISE_REPORTED_TOTAL
    );
}

// ===========================================================================
// Instrument self-tests: the load seam (`load_derived_artifacts`) is the pinned
// pure-report reader the Lane A durable cell leans on, and it must not install.
// ===========================================================================

/// The pure-report reading `A-5`'s clause 4 leans on: `load_derived_artifacts` reports
/// the class **and installs nothing** — asserted here so a Lane A cell's fixture
/// failure is distinguishable from an instrument failure.
#[tokio::test]
async fn u5ise_instrument_load_seam_reports_without_installing() {
    let temp = TempRoot::new("inst");
    let path = temp.store_path();
    let cfg = durable_cfg(&path);
    let (store, _) = open_store(&cfg).expect("a fresh durable store opens");
    let texts = gen_texts(row_seed(U5ISEIM50) ^ 7, 1, "inst");
    let _seed = seed_store(&store, "inst", &texts).await;
    let before = store.snapshot();
    match load_derived_artifacts(&store, &cfg) {
        Ok(DerivedLoadOutcome::Rebuilt {
            class: DerivedMismatch::M4,
        }) => {}
        other => panic!(
            "the cache-absent durable fixture must report Rebuilt {{ M-4 }} from the load seam, \
             observed {other:?}"
        ),
    }
    assert!(
        Arc::ptr_eq(&before, &store.snapshot()),
        "the load seam INSTALLS nothing (§3.1): the snapshot identity must be unchanged"
    );
    assert!(
        store.snapshot().vectors.is_none(),
        "the load seam installs nothing: vectors stays None"
    );
}
