//! **D-D2 — GATE-4 (adversarial) HOST-FINDING REGRESSIONS** — the src-side fixes
//! the gate's findings require, each test written *from the finding's own
//! observable* and against the contract clause it violates.
//!
//! Contract: `docs/specs/durable-store-spec.md` (§2.15 **clause 1a pins 2/3**,
//! **§2.15.A** A.2's *"when it runs"*/(iv)/clause 4A, A.3's **O-9**/**O-10**, the
//! I1–I6 invariant set). The gate report is
//! `archive/reviews/2026-09-22-dd2-adversarial-gate-report.md`.
//!
//! This file is the **Implementer's** regression file (the TestWriter's red set is
//! `tests/dd2_retention_trim_conformance.rs` + `tests/props_dd1.rs`, which this pass
//! does not edit). One entry per fixed finding:
//!
//! | finding | severity | regression here |
//! | --- | --- | --- |
//! | **H1** — the trim's `target == current` no-op branch left the journal desynchronized with the floor | MEDIUM | `gate4_h1_*` (two, both behavioural, **green pre-fix too** — the finding's scenario is measured **unreachable**; see the test's own reachability argument) |
//! | H4 — the trim's `gather_snapshot` arm cleared the health cell on mere contention | LOW | `gate4_h4_*` (b is behavioural; a is a **source-text** witness — see below) |
//!
//! **H4 (a) is deliberately a source-text witness, and this is its reach limit.**
//! The arm it fixes is *the snapshot could not be gathered*: on the trim's path
//! that arm is reached when `gather_shards`' `try_read` finds an **unrelated**
//! shard held by another writer (`LegacyStore.shards` is module-private, so no black-box
//! test can hold that guard) or when a corpus sidecar's read lock is **poisoned** —
//! and poisoning one of those locks mid-commit cannot be scoped to the trim's
//! gather from outside the crate (the same locks are read by the commit path that
//! follows). The repo's own precedent for a claim of this exact kind is the
//! source-text witness class (`tests/props_gnosis_server.rs`'s `RT(1)`), so the
//! witness asserts the **failure arm** rather than simulating the failure: the
//! health cell may be cleared only by the **checkpoint-write** class.
//!
//! **H3 is disposed by disclosure, not by code** (Implementer's report: persisting
//! the per-store bound would move the frozen artifact shape, and the seam that
//! supplies it has **0 production callers**), and **H5's src-side half is
//! reported** (a `chmod 0o555` route is a no-op as root: a src-side guard would
//! change pinned semantics, and only a test-side guard may skip). Neither finding
//! has a regression here.
//!
//! ## Hermeticity (§6.5, §8A.2 C-4)
//!
//! Every durable test uses a test-owned temp directory and the format's own
//! default bound; **no test reads an environment variable**, so this file behaves
//! identically with and without
//! `GNOSIS_SERVER_OLLAMA_URL`/`GNOSIS_SERVER_OLLAMA_TIMEOUT_MS`/`GNOSIS_SERVER_STORE_PATH`.

use gnosis::status::health;
use gnosis::{
    open_store, CreateDocumentRequest, DocumentId, Graph, LegacyStore, ListDocumentsFilter,
    RagStore, StoreConfig, UpdateDocumentRequest, WikiId,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

// ===========================================================================
// Temp-directory discipline (§6.5): a test-owned root, removed on drop.
// ===========================================================================

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempRoot(PathBuf);

impl TempRoot {
    fn new(tag: &str) -> TempRoot {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut root = std::env::temp_dir();
        root.push(format!("gnosis-dd2-g4-{tag}-{nanos}-{n}"));
        std::fs::create_dir_all(&root).expect("create the test-owned temp root");
        TempRoot(root)
    }

    fn store_path(&self) -> PathBuf {
        self.0.join("store")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// ===========================================================================
// The seeded corpus helpers (the landed `dd2_retention_trim_conformance.rs` form)
// ===========================================================================

fn cfg_durable(path: &Path) -> StoreConfig {
    StoreConfig::durable(path)
}

fn page_filter() -> ListDocumentsFilter {
    ListDocumentsFilter {
        page: Some(1),
        page_size: Some(10),
        state: None,
        tag: None,
    }
}

/// A minimal **valid** Provident graph (exactly one `DocHead` + one `DocEnd`).
fn valid_graph(doc: &DocumentId) -> Graph {
    use gnosis::{Edge, EdgeKind, NodeId};
    Graph {
        nodes: Vec::new(),
        edges: vec![
            Edge {
                source: (doc.clone(), NodeId("ROOT".into())),
                target: (doc.clone(), NodeId("END".into())),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (doc.clone(), NodeId("END".into())),
                target: (doc.clone(), NodeId("ROOT".into())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
        ],
    }
}

async fn open_and_seed(path: &Path) -> (LegacyStore, WikiId, DocumentId) {
    let store = open_store(&cfg_durable(path)).expect("a fresh durable path opens Ok");
    let wiki = store
        .create_wiki("dd2-g4-wiki")
        .await
        .expect("create_wiki")
        .wiki_id;
    let doc = store
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: "dd2-g4-doc".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("create_document")
        .document_id;
    (store, wiki, doc)
}

/// One committed mutation (a graph-carrying revision bump).
async fn bump(store: &LegacyStore, doc: &DocumentId, base: u64) -> Result<(), gnosis::StoreError> {
    store
        .update_document(
            doc,
            UpdateDocumentRequest {
                base_revision: base,
                graph: valid_graph(doc),
                title: Some(format!("dd2-g4-{base}")),
                tags: None,
            },
        )
        .await
        .map(|_| ())
}

async fn rev(store: &LegacyStore, doc: &DocumentId) -> u64 {
    store
        .get_document(doc)
        .await
        .expect("get_document")
        .revision
}

/// Drive `store` to `epoch() == target` with **one-entry-per-commit** mutations,
/// asserting the one-entry step as it goes (so a multi-append mutation can never
/// silently invalidate a derived `head`).
async fn drive_to_epoch(store: &LegacyStore, doc: &DocumentId, target: u64) {
    let mut guard = 0u32;
    while store.epoch() < target {
        let before = store.epoch();
        let r = rev(store, doc).await;
        bump(store, doc, r)
            .await
            .expect("the driving mutation commits");
        assert_eq!(
            store.epoch(),
            before + 1,
            "the driver appends exactly one entry per commit"
        );
        guard += 1;
        assert!(guard < 4096, "the driving loop is bounded");
    }
}

/// **O-8** — the test-only bound supplier (per-store, no production caller).
fn arm_bound(store: &LegacyStore, bound: u64) -> u64 {
    store.trim_bound_advance(bound)
}

/// **O-10** — the one-shot trim-checkpoint-write failure supplier.
fn arm_trim_write_failure(store: &LegacyStore) {
    store.trim_write_fail_advance();
}

// ===========================================================================
// H1 (MEDIUM) — the no-op branch is conditioned on the WINDOW
// ===========================================================================

/// **`gate4_h1_a_floor_advanced_past_the_next_target_still_repairs_the_window`** —
/// the gate's H1 regression, composed **exactly** as the finding names it: arm
/// **O-10** → an **over-bound** commit (whose trim fails, A.2 clause 4A's licensed
/// state) → an **O-9** floor advance → a further commit ⇒ `journal_len() ==
/// epoch() − floor`, with **no entry at `seq <= floor` retained**.
///
/// **Assert-red half — MEASURED, not assumed: this composition is GREEN on the
/// pre-fix code too.** The sequence below was run against the pre-fix `src/` (the
/// H1 edit reverted, nothing else changed) and it already repaired the window
/// there. The finding's causal step — *"the floor is then advanced past the next
/// commit's target … so **no trim runs**"* — does not hold: the advance that puts
/// the floor at or above the next commit's target is itself a floor **move**, and
/// every floor move in the landed tree runs the journal filter (the commit path's
/// `target > current_floor` arm, or the seam's `durable_floor_advance_no_lock`).
/// An advance taken while the floor is **already** at or above its target is an
/// `input <= current` no-op that moves the floor nowhere, so it cannot be the
/// advance that desynchronizes anything.
///
/// The reachability argument in full — this file's report to the supervisor, not a
/// weakening of any landed assertion:
///
/// 1. The floor moves in exactly two places — a successful trim through
///    `durable_floor_advance_no_lock`, and `open`'s recovery filter — and **both
///    discard every entry with `seq <= floor`**. The floor only increases
///    (clause 1a pin 3) and starts at `0`, so `len == epoch() − floor` is broken in
///    exactly one reachable state: **a failed trim**, which writes nothing and
///    leaves the floor put (this test's step (1) asserts that state).
/// 2. In that state the commit path's target is `max(F, head₂ − TRIM_MAX) >= F`, so
///    the only way **no** trim is taken is `head₂ − TRIM_MAX <= F`, i.e. the window
///    is already inside the bound and a trim would be a no-op anyway: the commit
///    appends `j` entries, `len` becomes `head₂ − F`, and the invariant is restored
///    **by the commit itself**.
/// 3. The seam can raise the floor past `head₂ − TRIM_MAX` only by an actual floor
///    **move**, and that move filters the journal — after it `len == epoch() − F2`,
///    i.e. clause 1a pin 2 holds and no entry at `seq <= F2` is retained.
///
/// **So the fix below (both the seam branch in `src/store/durable.rs` and the
/// commit branch in `src/store/mod.rs` conditioned on the window) is a defensible
/// hardening rather than a repair of a reachable defect: it makes the over-window
/// state self-repairing at every trim site instead of depending on whichever call
/// moves the floor to repair it.** Its two behavioural consequences are asserted
/// here and in `gate4_h1_b_…`: the composed sequence ends at `journal_len() ==
/// epoch() − floor` with a contiguous window (I2/I3), and a store whose window is
/// already valid still takes **no** trim (A.2 (iv)'s no-op).
#[tokio::test]
async fn gate4_h1_a_floor_advanced_past_the_next_target_still_repairs_the_window() {
    const B: u64 = 4;
    let tmp = TempRoot::new("h1");
    let path = tmp.store_path();
    let (store, _, doc) = open_and_seed(&path).await;
    arm_bound(&store, B);

    // Land the window EXACTLY on the bound: the failed trim below then leaves it
    // over the bound by exactly one entry (A.2 clause 4A).
    drive_to_epoch(&store, &doc, B).await;
    assert_eq!(
        store.journal_len(),
        B,
        "the pre-arming window is at the bound"
    );
    assert_eq!(store.retention_floor(), 0, "nothing has been trimmed yet");

    // (1) The over-bound commit whose TRIM fails: the mutation is LANDED and the
    // window is legitimately over the bound (clause 4A's licensed state). The trim
    // WAS attempted — `target = max(0, 5 − 4) == 1 > 0` — and the injected failure
    // consumed it, so the floor stays `0` and the window keeps the pre-trim length.
    arm_trim_write_failure(&store);
    let r = rev(&store, &doc).await;
    bump(&store, &doc, r)
        .await
        .expect("A.2 clause 4A: a failed trim after a successful write reports LANDED");
    assert_eq!(
        store.epoch(),
        B + 1,
        "the commit's own append landed (the head advanced by one)"
    );
    assert_eq!(
        store.retention_floor(),
        0,
        "the failed trim moved the floor nowhere (clause 4A)"
    );
    assert_eq!(
        store.journal_len(),
        store.epoch() - store.retention_floor(),
        "the failed-trim state: the journal holds the PRE-TRIM window (`head − floor`, \
         the floor having stayed put) — one entry more than the bound allows"
    );
    assert!(
        store.journal_len() > B,
        "the window is legitimately OVER the bound ({B}) here (clause 4A)"
    );
    let len_after_failed_trim = store.journal_len();

    // (2) The O-9 floor advance: its own target `max(0, min(f, head)) == f` is a
    // floor MOVE, so this call is the one that must repair the window — and it does
    // in both the pre-fix and the fixed tree (measured; see this test's doc). The
    // advance is what carries the floor to `f`, and `B >= j = 1` then makes the next
    // commit's target `max(f, head₂ − B) == f` — the composition the gate named.
    let f = 2;
    let effective = store.retention_floor_advance(f);
    assert_eq!(effective, f, "O-9: the effective floor is the argument");
    assert_eq!(store.retention_floor(), f, "the floor advanced");
    assert!(
        store.journal_len() <= len_after_failed_trim,
        "the advance discards the entries the new floor covers (never adds)"
    );
    assert_eq!(
        store.journal_len(),
        store.epoch() - store.retention_floor(),
        "§2.15 clause 1a pin 2 after the advance: the floor is the highest \
         DISCARDED `seq`, so no entry at `seq <= f` may be retained ({len_after_failed_trim} \
         entries before the advance, `epoch() − floor == {}` after it)",
        store.epoch() - f
    );

    // (3) A further commit whose target is NOT above the current floor: `B >= j`
    // makes `max(f, head₂ − B) == f`, so **only** the window condition can take the
    // trim body here. The window is already exactly `epoch() − floor` after (2), so
    // this commit's trim is the no-op A.2 (iv) requires — and the window stays the
    // window: the assertion is that the composed sequence ends consistent, which is
    // the property the gate's finding is about.
    let r = rev(&store, &doc).await;
    bump(&store, &doc, r)
        .await
        .expect("the further commit lands");
    let floor = store.retention_floor();
    assert_eq!(
        floor, f,
        "the trim's target is not above the floor, so the floor does not move — a \
         window repair is not a floor move (§2.15 clause 1a pin 3)"
    );
    assert_eq!(
        store.journal_len(),
        store.epoch() - floor,
        "H1's observable: `journal_len() == epoch() − floor` after the composed \
         O-10 → O-9 → commit sequence"
    );
    let retained: Vec<u64> = store
        .journal_entries_after(floor)
        .iter()
        .map(|e| e.seq)
        .collect();
    assert!(
        retained.iter().all(|seq| *seq > floor),
        "§2.15 clause 1a pin 3: the floor is the highest DISCARDED `seq` — no entry \
         at `seq <= floor` is retained (got {retained:?} at floor {floor})"
    );
    assert_eq!(
        retained,
        ((floor + 1)..=store.epoch()).collect::<Vec<_>>(),
        "I3: the retained window is contiguous from `floor + 1` to the head"
    );

    // The landed mutation's own no-loss term: the corpus is untouched by the trim.
    let wiki = store.get_document(&doc).await.expect("doc").wiki_id.clone();
    assert_eq!(
        store
            .list_documents(&wiki, &page_filter())
            .await
            .expect("list")
            .items
            .len(),
        1,
        "A.2's 'what it may discard': the trim costs cursor resolution, never state"
    );
}

/// **`gate4_h1_b_a_valid_window_is_still_a_no_op_trim`** — the other side of the
/// H1 fix, asserted so the window condition cannot be read as *"always trim"*: once
/// the window is exactly `epoch() − floor`, an at-or-below-floor **O-9** call moves
/// nothing at all, and a window at or under the bound is never trimmed early (A.2
/// (iv)'s no-op, A.3's O-9 no-op, I6).
///
/// **Assert-red half:** a trim taken without the window condition (it would move the
/// floor, the window or the head on an already-valid store), and an under-bound
/// commit that trims early (A.2 (iv)). Measured against the pre-fix code as well:
/// this test's assertions hold there too, so it is the **guard** that keeps the H1
/// fix from being read as *"always trim"*.
#[tokio::test]
async fn gate4_h1_b_a_valid_window_is_still_a_no_op_trim() {
    const B: u64 = 6;
    let tmp = TempRoot::new("h1-noop");
    let path = tmp.store_path();
    let (store, _, doc) = open_and_seed(&path).await;
    arm_bound(&store, B);

    // Every commit below keeps the window at or under the bound: `journal_len()`
    // reaches the bound on the last one, with the floor still at its arming value.
    let floor_at_arm = store.retention_floor();
    while store.journal_len() < B {
        let floor_before = store.retention_floor();
        let len_before = store.journal_len();
        assert!(len_before < B, "the pre-commit window is strictly under B");
        let r = rev(&store, &doc).await;
        bump(&store, &doc, r)
            .await
            .expect("an under-bound commit lands");
        assert_eq!(
            store.retention_floor(),
            floor_before,
            "A.2 (iv): an under-bound trim is a NO-OP — the floor does not move"
        );
        assert_eq!(
            store.journal_len(),
            len_before + 1,
            "I2: the window grows by one"
        );
    }
    assert_eq!(
        store.journal_len(),
        store.epoch() - store.retention_floor(),
        "the window is exactly the window at the bound (nothing stale is held)"
    );

    // The at-the-bound commit: `max(0, head − B)` is still not above the floor, and
    // the window is not over its own length ⇒ the trim stays a NO-OP.
    let floor_before = store.retention_floor();
    assert_eq!(
        floor_at_arm, floor_before,
        "no trim ran anywhere under the bound"
    );
    let r = rev(&store, &doc).await;
    bump(&store, &doc, r)
        .await
        .expect("the crossing commit lands");
    assert!(
        store.retention_floor() > floor_before,
        "the crossing commit's trim DOES fire (its target moved)"
    );
    assert_eq!(
        store.journal_len(),
        B,
        "the post-trim window is `epoch() − floor == min(head, B) == B`"
    );

    // The O-9 no-op on an already-valid window: an argument at or below the current
    // floor moves nothing at all (pre-fix and post-fix alike — this is the half the
    // H1 fix must NOT have changed).
    let floor_now = store.retention_floor();
    let len_now = store.journal_len();
    let epoch_now = store.epoch();
    assert_eq!(
        store.retention_floor_advance(floor_now),
        floor_now,
        "O-9 at the current floor is a no-op and returns the effective floor"
    );
    assert_eq!(
        store.retention_floor_advance(0),
        floor_now,
        "O-9 below the current floor is monotone (never lowered)"
    );
    assert_eq!(store.retention_floor(), floor_now, "the floor did not move");
    assert_eq!(store.journal_len(), len_now, "the window did not move");
    assert_eq!(store.epoch(), epoch_now, "the head did not move");
    assert_eq!(
        store.journal_len(),
        store.epoch() - floor_now,
        "I2 still holds (the no-op is a true no-op)"
    );
}

// ===========================================================================
// H4 (LOW) — only the checkpoint-write class clears the health cell
// ===========================================================================

/// **`gate4_h4_a_only_the_checkpoint_write_class_clears_the_health_cell`** — the
/// H4 fix, witnessed on the **failure arm** (the source-text class the repo already
/// uses where a condition cannot be forced from outside: `tests/props_gnosis_server.rs`'s
/// `RT(1)`; the reach limit is stated in this file's header).
///
/// The trim's target-application body has four health-cell **clears**: the
/// `durable_dir()` poison arm, the serialization arm, the injected one-shot (O-10)
/// and `write_atomic` — the last three being the **checkpoint-write** class — plus
/// one **set** on the success arm. The **`gather_snapshot`** arm — the one that
/// writes nothing at all — must contain **no** clear: its class is *the snapshot
/// could not be gathered* (an unrelated shard's `try_read` contention, or a
/// poisoned corpus-sidecar read), and marking the handle unavailable there would
/// render a **landed** mutation's `durability` as `"disabled"` for a cause an
/// operator cannot act on (A.2 clause 4A's authority is the **checkpoint write**).
/// After the fix the arm is the body's single `?` on the gather
/// (`self.gather_snapshot(locked, &retained)?`), which is also what `clippy
/// --all-targets` (0 warnings) requires of the pre-fix `match … Err(…) => return
/// Err(…)` shape.
///
/// **The witness's own scope, stated so it cannot be over-read:** it is a
/// **source-text** assertion over `src/store/durable.rs`; it proves the arm's shape
/// and nothing about runtime behaviour, and no witness in this repo asserts a
/// file's bytes as *behaviour* (G-4's weaker class). The behavioural half — that
/// the checkpoint-write class still reads `"disabled"` — is
/// `gate4_h4_b_…` below, so the two classes remain distinguishable in one file.
#[test]
fn gate4_h4_a_only_the_checkpoint_write_class_clears_the_health_cell() {
    const SRC: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/store/durable.rs"));
    /// The body begins at this signature (the trim's target-application body, the
    /// journal-HOLDING variant of A.2's *"when it runs"* bullet).
    const BODY_START: &str =
        "    pub(super) fn durable_floor_advance_no_lock(\n        &self,\n        journal: &mut Vec<JournalEntry>,";
    /// The `gather_snapshot` call's own spelling (unique in this file).
    const ARM_MARKER: &str = "self.gather_snapshot(locked, &retained)";
    const HEALTH_CLEAR: &str = "durable_healthy.store(false";

    let body_at = SRC
        .find(BODY_START)
        .expect("the trim's target-application body is present and is the journal-holding variant");
    let arm_at = SRC[body_at..]
        .find(ARM_MARKER)
        .map(|rel| body_at + rel)
        .expect("the body gathers under the trim's window");

    // The arms that DO clear the cell, each named by its own unique neighbour, so a
    // future edit cannot silently move a clear from one class to the other. Each
    // window ends **at** its anchor and starts 300 bytes earlier, so the three
    // windows are disjoint and the `gather_snapshot` arm can never satisfy them.
    let classes = [
        (
            "the serialization arm",
            "the store artifact does not serialize: {e}",
        ),
        (
            "the injected one-shot (O-10)",
            "the trim's checkpoint write failed",
        ),
        (
            "the `write_atomic` arm",
            "if let Err(e) = write_atomic(&store_file(&dir), &buf)",
        ),
    ];
    for (name, anchor) in classes {
        let at = SRC[arm_at..]
            .find(anchor)
            .map(|rel| arm_at + rel)
            .unwrap_or_else(|| panic!("{name}: its own anchor is present in the body"));
        let window = &SRC[at.saturating_sub(300)..at];
        assert!(
            window.contains(HEALTH_CLEAR),
            "A.2 clause 4A: {name} is the CHECKPOINT-WRITE class and keeps its health clear \
             (window: {window:?})"
        );
    }

    // The `gather_snapshot` arm itself: no health clear between the gather and the
    // first statement the body performs on the success path (the artifact's floor
    // stamp). The span therefore holds the arm's whole failure handling — the fixed
    // `?`, the pre-fix `Err(failure) => { … }` block, or any other shape — so the
    // witness fails on a clear and on an unrecognizable body alike.
    let after_gather = arm_at + ARM_MARKER.len();
    let arm_end = SRC[after_gather..]
        .find("snapshot.artifact.corpus.retention_floor = target;")
        .map(|rel| after_gather + rel)
        .expect("the body stamps the artifact's floor right after the gather");
    assert!(
        arm_end - after_gather < 512,
        "the gather's failure handling is the only content between the gather and the \
         floor stamp (found {} bytes)",
        arm_end - after_gather
    );
    let gather_arm = &SRC[after_gather..arm_end];
    assert!(
        !gather_arm.contains(HEALTH_CLEAR),
        "H4: the `gather_snapshot` arm writes NOTHING, so it must not clear the health \
         cell — a landed mutation's `durability` may not read \"disabled\" for a \
         contention cause. The arm reads: {gather_arm:?}"
    );

    // And the cell is still SET on success (the arm's complement), so the witness
    // cannot pass by the cell having been removed from the body entirely.
    assert!(
        SRC[body_at..].contains("durable_healthy.store(true, Ordering::Release);\n        Ok(())"),
        "the success arm still marks the handle healthy (§2.11's read-time projection)"
    );
}

/// **`gate4_h4_b_the_checkpoint_write_class_still_reports_disabled`** — A.3's O-10's
/// in-force value, re-asserted beside the H4 change so the two classes stay
/// distinguishable in one file: the injected one-shot fails the **checkpoint
/// write**, which is clause 4A's class, and the handle reads `"disabled"` until the
/// next successful commit repairs it (its own write sets the cell).
///
/// **Assert-red half:** O-10 (already landed in the conformance file — this is the
/// arm the H4 fix must not touch).
#[tokio::test]
async fn gate4_h4_b_the_checkpoint_write_class_still_reports_disabled() {
    const B: u64 = 4;
    let tmp = TempRoot::new("h4-b");
    let path = tmp.store_path();
    let (store, _, doc) = open_and_seed(&path).await;
    arm_bound(&store, B);
    drive_to_epoch(&store, &doc, B).await;

    let epoch_before = store.epoch();
    let floor_before = store.retention_floor();
    arm_trim_write_failure(&store);
    let r = rev(&store, &doc).await;
    bump(&store, &doc, r)
        .await
        .expect("the mutation is LANDED (clause 4A's class split)");
    assert_eq!(store.epoch(), epoch_before + 1, "the append landed");
    assert_eq!(
        store.retention_floor(),
        floor_before,
        "the floor did not move"
    );
    assert_eq!(
        health(&store.get_engine_status().await).durability,
        "disabled",
        "A.2 clause 4A (a): the checkpoint write's failure class reads \"disabled\""
    );

    // The retry's own production trim runs and repairs the cell.
    let r = rev(&store, &doc).await;
    bump(&store, &doc, r).await.expect("the retry lands");
    assert!(
        store.retention_floor() > floor_before,
        "the retry's own trim advances the floor (the injection was one-shot)"
    );
    assert_eq!(
        store.journal_len(),
        store.epoch() - store.retention_floor(),
        "I2 after the retry's trim"
    );
    assert_eq!(
        health(&store.get_engine_status().await).durability,
        "durable",
        "the next successful commit's own write repairs the cell"
    );
}
