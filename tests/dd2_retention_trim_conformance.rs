//! **D-D2 — the retention trim and the numeric bound — lib-level conformance
//! layer** (`tests/dd2_retention_trim_conformance.rs`).
//!
//! TestWriter-derived **from the contract alone**: `docs/specs/durable-store-spec.md`
//! **§2.15.A** (A.1 the bound · A.2 the trim · A.3 the observables O-1…O-10 · A.4 the
//! obligation set · A.5 the residuals · A.6 the negative half), **§5.4.A** (the
//! same-unit set), **§5.1 item 17**, **§2.15 clauses 1/1a/2/3/4**, **§2.4.1/§2.4.2**,
//! **§2.5**, **§3.1/§3.2/§3.4**, **§6.2/§6.3/§6.4/§6.6**, **§8A.1 F-5**, **§8A.4 `G-2`**,
//! plus `docs/specs/p2-gnosis-server-live-pending-battery.md`'s **`R-L7`**.
//! **No `src/` was read to derive any assertion in this file.**
//!
//! ## RED stage (the primary red evidence)
//!
//! The durable trim and the two test-only seams do not exist, so this target is
//! **compile-red** over the absent symbols (see the ADAPTER block below, which
//! centralises every unpinned spelling). The compile-red symbols are:
//! `LegacyStore::trim_bound_advance`-class (O-8) · `LegacyStore::trim_write_fail_advance`-class
//! (O-10) · the *behaviour* under test (the commit-path trim itself, which has no
//! symbol of its own — it is asserted through `retention_floor()`/`journal_len()`
//! and the cursor reads).
//!
//! ## States covered (enumerated from the contract before any assertion)
//!
//! **The bound (A.1/O-8).** §2.15.A A.1 pins: 1 the name/shape
//! (`DURABLE_JOURNAL_RETENTION_MAX_ENTRIES: u64`, a format-internal constant) ·
//! 2 the value `256` · 3 the semantics (`journal_len() == min(head, 256)` after a
//! trim) · 4 **a maximum, never a target** · 5 the justification · 6 **the closed
//! read set stays FIVE**.
//!
//! **The trim (A.2, I1–I6, O-1/O-2/O-5/O-6/O-7).** States: fresh store (floor `0`,
//! nothing trimmed) · under-bound commit (no trim: the **no-op** case) · the commit
//! landing **exactly at** the bound · the commit crossing it by **exactly 1** · a
//! window already over-bound (the clamp case) · the floor persisted and restored
//! across a restart · the recovery-time filter (`seq > floor`, floor re-derived as
//! `max(restored_floor, head − TRIM_MAX)`) · the rewind that re-presents served
//! `seq` values (REPEAT, never a gap).
//!
//! **The cursor consequences (§2.15 clause 3).** States: a cursor **strictly
//! inside** the window (answered) · a cursor **AT** a positive floor (refused) ·
//! a cursor **below** a positive floor (refused) · the `"0"`-when-`floor == 0`
//! carve-out (answered) · a post-rewind repeat (a repeat, not a gap).
//!
//! **The failed-trim instance (A.2 clause 4A, O-10).** States: the injected
//! one-shot trim failure after a **successful** commit write (the mutation is
//! LANDED, the floor does not move, `durability` reads `"disabled"`) · the retry
//! with no second arming (the arm was consumed once) · the **real** trim failure
//! (same one rule) · the **commit's own** write failing (the other side of the
//! split: `Err(PersistenceUnavailable)`, nothing moved).
//!
//! ## Fail-states covered (§3.4 / §2.15.A)
//!
//! **F-6** (the commit's **own** durable write fails ⇒ `Err(PersistenceUnavailable)`,
//! nothing moved, `durability == "disabled"`, the retry succeeds and is not
//! `ConflictError`) — **and its scope pin: a failed TRIM is NOT an instance of it**
//! (§3.4's round-1/round-2 markers, `:1471`) · **F-11** (a trimmed cursor is refused,
//! never rendered `"0"`) · **F-5**'s class (a gap in the retained window is
//! corruption, never a pass) is asserted **by absence**, and a **new §11 row /
//! `StoreError` variant / wire code for the trim** is asserted **not** to exist
//! (`from_wire("resync_required", _) == None`).
//!
//! ## NOT asserted here (the reach limits, disclosed)
//!
//! `R-L7` is a **live** row: its criteria are the booted bin's behaviour (a
//! restart with the cursor frame, `> 256` mutations **through the CRUD routes**)
//! and its layer is gate 6's — **no test in this file asserts a live criterion**
//! (§2.15.A A.4 item 1's un-park is the supervisor's landing, and A.5 residual 1
//! keeps the `fsync`/power-cut half on `R-L5`). `G-4` stands: **no test here reads
//! a file's name, bytes or mtime**. The trim's wall-clock cost is not a claim of
//! any pin (A.5 residual 3(ii)), and A.5 residual 3(iv) keeps a non-default bound
//! **off** every live surface.
//!
//! ## Hermeticity (§6.5)
//!
//! Every durable test uses a **test-owned temp directory**; no test sets or reads
//! an environment variable; the in-memory case is asserted too. The suite behaves
//! identically with and without
//! `GNOSIS_SERVER_OLLAMA_URL`/`_TIMEOUT_MS`/`GNOSIS_SERVER_STORE_PATH`.
use gnosis::error::{code_table, from_wire};
use gnosis::status::health;
use gnosis::{
    classify_cursor, open_store, server_status, CreateDocumentRequest, CursorRetention, DocumentId,
    Graph, LegacyStore, ListDocumentsFilter, RagStore, StoreConfig, StoreDurability, StoreError,
    UpdateDocumentRequest, WikiId,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

// ===========================================================================
// ADAPTER — the ONE place the contract's unpinned spellings live.
//
// §2.15.A A.2's "when it runs" bullet and A.3's O-10 note pin the two test-only
// seams' **classes, shapes and semantics** but explicitly decline to pin their
// **spelling** ("the spelling is the Implementer's by §3's naming discipline").
// §2.15.A A.1 pin 1 pins the format constant's **name and shape** but not its
// **module path**. Every such assumption is centralised in these two adapters so
// that a rename touches one place — and each is reported as a spec gap.
// ===========================================================================

/// **O-8** (`§2.15.A` A.3's `trim_bound_advance`-class row): the test-only bound
/// supplier. **Shape pinned, spelling the Implementer's** — *"`#[doc(hidden)] pub
/// fn`, always compiled, returns the effective bound, no production caller, no env
/// var, no route, no query param, no `StoreError`/§11 code, no bin read form"*, and
/// **per-store**: *"the seam sets the value for THAT STORE ONLY; the format constant
/// stays the default for every store the seam was not called on."*
fn arm_bound(store: &LegacyStore, bound: u64) -> u64 {
    store.trim_bound_advance(bound)
}

/// **O-10** (`§2.15.A` A.3's `trim_write_fail_advance`-class row): the one-shot
/// trim-write failure supplier. **Shape pinned, spelling the Implementer's.** It
/// *"arms an injection that fails exactly the NEXT trim's checkpoint-write attempt,
/// and it is consumed by that attempt"*; arming it twice is idempotent (it *"re-arms
/// the same pending injection and arms no second failure"*).
fn arm_trim_write_failure(store: &LegacyStore) {
    store.trim_write_fail_advance()
}

/// **A.1 pin 1/2** — the bound in force for a store **whose O-8 seam was not
/// called**: the format constant `DURABLE_JOURNAL_RETENTION_MAX_ENTRIES` = `256`.
///
/// A.2 (b)/A.4 item 6's note: *"the `256` printed in this subsection, in §6.3 and
/// in `journal_len() <= 256` is that term's DEFAULT instance, never a second
/// constant"*, and A.1 pin 1 marks the constant's **spelling and module path** as
/// the Implementer's — so the value is restated here as the default instance's
/// literal (`§3's naming discipline` licenses a spelling, never a second value).
const TRIM_MAX_DEFAULT: u64 = 256;

// ===========================================================================
// Temp-directory discipline (§6.5): a test-owned root, removed on drop.
// ===========================================================================

struct TempRoot {
    root: PathBuf,
}

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

impl TempRoot {
    fn new(tag: &str) -> TempRoot {
        let n = TEMP_SEQ.fetch_add(1, Ordering::SeqCst);
        let root =
            std::env::temp_dir().join(format!("gnosis-dd2-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::create_dir_all(&root);
        TempRoot { root }
    }

    /// The absent store path (first boot).
    fn store_path(&self) -> PathBuf {
        self.root.join("store")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        // Restore write permission first: the F-6-class cases chmod the store
        // directory read-only to fail the commit's own durable write.
        let _ = std::fs::set_permissions(
            self.root.join("store"),
            std::fs::Permissions::from_mode(0o755),
        );
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[cfg(unix)]
fn set_dir_writable(path: &Path, writable: bool) {
    let mode = if writable { 0o755 } else { 0o555 };
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .expect("chmod the store directory");
}

/// **GATE-4 H5 (test-side half) — the F-6-class route's own precondition, probed
/// rather than assumed.** `chmod 0o555` is a **no-op for a privileged (root)
/// process**: the mode bits are not enforced, the store directory stays writable
/// and the commit's own durable write therefore **succeeds**, so the forced-failure
/// class is **unreachable** — not falsified. Arming the route and asserting the
/// injection actually armed is the pinned form (an unarmed route reported as a
/// counterexample would be a false red for a class its preconditions cannot
/// establish).
///
/// Returns `true` when an unwritable store directory was really established: the
/// mode was changed **and** a write into that directory was refused. The probe file
/// is removed before returning, so the store directory's listing is left as the
/// format wrote it.
#[cfg(unix)]
fn arm_unwritable_dir(path: &Path) -> bool {
    set_dir_writable(path, false);
    let probe = path.join("gnosis-write-route-probe");
    let refused = std::fs::File::create(&probe).is_err();
    let _ = std::fs::remove_file(&probe);
    refused
}

// ===========================================================================
// The seeded corpus helpers (the `dd1_durable_store_conformance.rs` form).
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

/// Open a fresh durable store and seed one wiki + one document (a handful of
/// commits, far below the bound — §5.4.A item 1's no-edit statement for the
/// landed D-D1 tests rests on exactly this: the production trim cannot fire
/// below `256` retained entries).
async fn open_and_seed(path: &Path) -> (LegacyStore, WikiId, DocumentId) {
    let store = open_store(&cfg_durable(path)).expect("a fresh durable path opens Ok");
    let wiki = store
        .create_wiki("dd2-wiki")
        .await
        .expect("create_wiki")
        .wiki_id;
    let doc = store
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: "dd2-doc".to_string(),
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
async fn bump(store: &LegacyStore, doc: &DocumentId, base: u64) -> Result<(), StoreError> {
    store
        .update_document(
            doc,
            UpdateDocumentRequest {
                base_revision: base,
                graph: valid_graph(doc),
                title: Some(format!("dd2-{base}")),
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
            "§2.15 clause 1a/I4: this generator uses one-entry-per-commit mutations"
        );
        guard += 1;
        assert!(guard < 1000, "the driver made no progress");
    }
}

/// **O-1's precondition** (§2.15.A A.3): *"a single successful commit runs with
/// `epoch() > 256` before the commit"* — driven through the **ordinary mutating
/// API**, on an **untouched** store (`TRIM_MAX` = the format constant).
async fn over_bound_store(tag: &str) -> (TempRoot, LegacyStore, DocumentId, PathBuf) {
    let tmp = TempRoot::new(tag);
    let path = tmp.store_path();
    let (store, _, doc) = open_and_seed(&path).await;
    drive_to_epoch(&store, &doc, TRIM_MAX_DEFAULT).await;
    assert_eq!(store.retention_floor(), 0, "nothing has been trimmed yet");
    (tmp, store, doc, path)
}

// ===========================================================================
// AREA 1 — THE BOUND (§2.15.A A.1 pins 1/2/4/6; O-8)
// ===========================================================================

/// **`dd2_o1_default_bound_is_a_maximum_and_the_trim_lands_on_the_just_published_head`**
/// — A.1 pins 2/**4**, O-1, O-2, I1–I6 (`§2.15.A` A.3's O-1/O-2 rows).
///
/// The discriminating observable for A.2's **placement** clause (MUST-FIX 1 (a)):
/// the trim's `head` is the **just-published** head, *"NOT a pre-commit `epoch()`
/// read"*. A trim computed from the pre-commit head would leave
/// `retention_floor() == head − 256 − 1`; the contract's `max(0, head − 256)` with
/// `head` = the post-commit epoch can only be reached by a trim that runs **after
/// the head's publication and while the journal guard is held**.
///
/// **Assert-red half:** the whole trim.
#[tokio::test]
async fn dd2_o1_default_bound_is_a_maximum_and_the_trim_lands_on_the_just_published_head() {
    let (_tmp, store, doc, _path) = over_bound_store("o1").await;

    let head_before = store.epoch();
    let journal_before = store.journal_len();
    assert_eq!(head_before, TRIM_MAX_DEFAULT);
    assert_eq!(journal_before, TRIM_MAX_DEFAULT);

    let r = rev(&store, &doc).await;
    bump(&store, &doc, r)
        .await
        .expect("the crossing commit lands");
    let token = store.committed_seq();

    // A.2 (a): the trim took the JUST-PUBLISHED head.
    let head = store.epoch();
    assert_eq!(head, head_before + 1, "I4: one entry appended");
    assert_eq!(
        token, head,
        "§2.6.1/§2.13: the commit token is always epoch() after the commit"
    );
    let floor = store.retention_floor();
    assert!(
        floor >= head.saturating_sub(TRIM_MAX_DEFAULT),
        "I1: after a trim, floor >= max(0, head − TRIM_MAX) — head {head}, floor {floor}"
    );
    // **GATE-4 H2 (over-strength floor cluster) — this was `assert_eq!(floor,
    // head − TRIM_MAX)`.** A.1 pin 4 pins the bound as a **ceiling on what MAY be
    // retained, not a floor on what MUST be discarded**, and pin 3's own marker
    // states the in-force form exactly: *"`retention_floor() >= max(0, head −
    // 256)` … never the bare equality on a multi-commit or clamped read"* (the
    // clamp case — a deeper trim, a checkpoint boundary below `head`, a
    // recovery-time re-derivation — makes the floor **strictly greater** and is
    // licensed). The **placement discrimination survives**: a trim that read the
    // **pre-commit** head would leave `floor == head − 1 − TRIM_MAX`, which still
    // fails this `>=`.
    assert!(
        floor >= head.saturating_sub(TRIM_MAX_DEFAULT),
        "O-1's single-commit instance on a seam-untouched store: the trim's head is the \
         JUST-PUBLISHED head — floor {floor} must be >= max(0, head − TRIM_MAX) = {} \
         (a pre-commit read would give {})",
        head.saturating_sub(TRIM_MAX_DEFAULT),
        head - TRIM_MAX_DEFAULT - 1
    );
    assert!(
        journal_before > TRIM_MAX_DEFAULT - 1,
        "the precondition: the pre-commit window was already at the bound"
    );
    // I2/I5 — `<=`, never `==`: the bound is a MAXIMUM, never a target (A.1 pin 4).
    assert_eq!(
        store.journal_len(),
        head - floor,
        "I2: journal_len() == head − floor after every trim"
    );
    assert!(
        store.journal_len() <= TRIM_MAX_DEFAULT,
        "I5: journal_len() <= TRIM_MAX after a successful over-bound commit (the trim's own \
         outcome — never `== TRIM_MAX`)"
    );
    assert_eq!(store.epoch(), head, "I4: a trim never moves the head");

    // I3 — the retained window is exactly `(floor, head]`, contiguous from
    // `floor + 1` to `head` (a gap is F-5's class, never this clause's).
    let retained = store.journal_entries_after(floor);
    assert_eq!(
        retained.iter().map(|e| e.seq).collect::<Vec<_>>(),
        ((floor + 1)..=head).collect::<Vec<_>>(),
        "I3: the retained window is contiguous (floor, head]"
    );
    // A.2's "what it may discard": the trim NEVER discards the newest committed
    // entry (`target <= head`, so `head` is always retained) and never discards an
    // entry above the target.
    assert_eq!(
        retained.last().map(|e| e.seq),
        Some(head),
        "A.2: the newest committed entry (seq == head) is never discarded by a trim"
    );
    assert!(
        retained.iter().all(|e| e.seq > floor),
        "A.2: a trim discards ONLY entries with `seq <= target`"
    );
    // A.1 pin 4: the bound is a **maximum, never a target** — the assertion the
    // contract licenses is `<= TRIM_MAX` (above); the assertion it FORBIDS is any
    // demand that the window be exactly `TRIM_MAX` wide. No equality on the window
    // appears anywhere in this file: a store retaining FEWER entries than the bound
    // (a deeper trim, a checkpoint boundary below `head`) stays conformant.

    // O-3, at the store's OWN production floor.
    assert!(
        matches!(
            store.cursor_retention(&floor.to_string()),
            CursorRetention::Refused { .. }
        ),
        "O-3: a cursor AT a positive floor is REFUSED (cursor <= floor)"
    );
    assert!(
        matches!(
            store.cursor_retention(&(floor.saturating_sub(1)).to_string()),
            CursorRetention::Refused { .. }
        ),
        "O-3: a cursor BELOW the floor is REFUSED"
    );
    assert!(
        matches!(
            store.cursor_retention(&head.to_string()),
            CursorRetention::Ahead { .. }
        ),
        "§2.15 clause 3: a cursor strictly inside (floor, head] is ANSWERED"
    );
}

/// **`dd2_o2_window_shrinkage_formula_and_the_bound_is_not_a_target`** — O-2
/// (`§2.15.A` A.3), A.1 pin 4, A.2 (iv).
///
/// O-2's pinned fall, re-derived at the **same instant**:
/// `j + min(head − j, TRIM_MAX) − min(head, TRIM_MAX)` with `j` = the entries that
/// commit appended. This test drives it on a **small, seam-supplied** bound (O-8's
/// whole purpose: *"so the trim's boundary is exercised in a handful of commits
/// instead of 257"*), so the fall is measured rather than inferred — and every
/// assertion is against the **bound in force** (`TRIM_MAX`), never the literal
/// `256` (A.4 item 6's REMAND ROUND 3 NOTE 7).
///
/// **Assert-red half:** the whole trim + O-8.
#[tokio::test]
async fn dd2_o2_window_shrinkage_formula_and_the_bound_is_not_a_target() {
    const B: u64 = 3;
    let tmp = TempRoot::new("o2");
    let path = tmp.store_path();
    let (store, _, doc) = open_and_seed(&path).await;
    assert_eq!(
        arm_bound(&store, B),
        B,
        "O-8 returns the effective bound; it supplies a NUMBER (it is never the trim itself)"
    );

    drive_to_epoch(&store, &doc, B).await;
    let len_at_bound = store.journal_len();
    assert_eq!(
        len_at_bound, B,
        "the window lands EXACTLY at the bound ⇒ no trim (A.2 (iv): a trim whose target is \
         not greater than the current floor is a NO-OP)"
    );
    assert_eq!(
        store.retention_floor(),
        0,
        "landing exactly at the bound trims nothing"
    );

    // The commit that crosses the bound by exactly 1.
    let head_before = store.epoch();
    let len_before = store.journal_len();
    let r = rev(&store, &doc).await;
    bump(&store, &doc, r)
        .await
        .expect("the crossing commit lands");
    let head = store.epoch();
    let j = head - head_before;
    let expected_floor = head - B;
    // **GATE-4 H2 (over-strength floor cluster) — this was `assert_eq!`.** The
    // target's **equality** is the **unclamped** instance's (A.4 item 6's REMAND
    // ROUND 3 NOTE 7); the in-force form of the floor assertion itself is `>=`
    // (A.1 pin 3's marker: *"never the bare equality on a multi-commit or clamped
    // read"*), so a conforming store whose floor is **already deeper** (pin 4's
    // clamp case) passes. The sibling **O-2 window/fall equalities below stay
    // exact**: NOTE 7 scopes them to this unclamped, successful-trim instance.
    let floor_now = store.retention_floor();
    assert!(
        floor_now >= expected_floor,
        "the target is derived from the bound in force and the just-published head alone \
         (floor {floor_now} >= head − B {expected_floor}; a deeper, pin-4-conforming floor \
         passes, an untrimmed or pre-commit-head one does not)"
    );
    assert_eq!(store.journal_len(), head - store.retention_floor(), "I2");
    assert!(
        store.journal_len() <= B,
        "I5 scoped to the bound in force ({B}), never the literal 256 — <=, never =="
    );

    // O-2's pinned fall: `j + min(head − j, B) − min(head, B)`.
    //
    // The expected POST-TRIM window is re-derived from A.1 pin 3's own formula
    // (`journal_len() == min(head, TRIM_MAX)` when the trim's target is unclamped)
    // and never from the engine: `min(head, B)` is a function of the bound in force
    // and the just-published head alone (A.2's target bullet).
    let expected_after = std::cmp::min(head, B);
    let expected_fall = j + std::cmp::min(head - j, B) - std::cmp::min(head, B);
    assert_eq!(
        head - store.retention_floor(),
        expected_after,
        "O-2: the post-trim length is exactly min(head, TRIM_MAX)"
    );
    // The fall's LEFT-hand side is the PRE-TRIM length MINUS the post-trim one, and
    // O-2's own note pins what the pre-trim length is: *"the pre-trim length already
    // includes that commit's own `j` appended entries"* — so it is `len_before + j`
    // (the length read before the commit, plus the entries this commit appended),
    // which is exactly the first two terms of the pinned formula. `len_before` alone
    // is the pre-COMMIT length and is one `j` short of the instant the formula is
    // measured at (both sides are measured at the SAME instant: the commit's append
    // is in the window before the trim removes anything).
    assert_eq!(
        len_before + j - store.journal_len(),
        expected_fall,
        "O-2: the fall is exactly `j + min(head − j, TRIM_MAX) − min(head, TRIM_MAX)` \
         (both sides measured at the same instant; the pre-trim length includes this \
         commit's own `j` appended entries)"
    );

    // I6 — the floor never decreases, across further commits.
    let floor_before = store.retention_floor();
    for _ in 0..2 {
        let r = rev(&store, &doc).await;
        bump(&store, &doc, r).await.expect("commit");
        assert!(
            store.retention_floor() >= floor_before,
            "I6: retention_floor() never decreases"
        );
    }
}

/// **`dd2_o8_seam_is_per_store_and_leaves_the_format_default_alone`** — O-8's scope
/// pin (`§2.15.A` A.3, SHOULD-FIX 6): *"two durable stores open in one process, the
/// seam called on one of them, then `epoch() > 256` committed through BOTH ⇒ the
/// seam-called store trims at its supplied value and the other at `256`"*.
///
/// The discriminating assertion is the **untouched** store's `journal_len()`: a
/// seam written as a process-global/static — or one that mutated the format
/// constant — would trim B too, so `journal_len()` there could not exceed `256` and
/// its floor could not be `0`.
///
/// **Assert-red half:** O-8's per-store scope.
#[tokio::test]
async fn dd2_o8_seam_is_per_store_and_leaves_the_format_default_alone() {
    const B: u64 = 3;
    let tmp_a = TempRoot::new("o8a");
    let tmp_b = TempRoot::new("o8b");
    let (a_store, _, a_doc) = open_and_seed(&tmp_a.store_path()).await;
    let (b_store, _, b_doc) = open_and_seed(&tmp_b.store_path()).await;

    assert_eq!(arm_bound(&a_store, B), B, "O-8 supplies A's bound only");

    drive_to_epoch(&a_store, &a_doc, B + 2).await;
    let a_floor = a_store.retention_floor();
    assert!(
        a_floor > 0,
        "the seam-called store trims at its supplied value"
    );
    assert!(
        a_store.journal_len() <= B,
        "A's window is capped at the bound A's seam supplied ({B})"
    );
    assert_eq!(a_store.journal_len(), a_store.epoch() - a_floor, "I2 on A");

    drive_to_epoch(&b_store, &b_doc, B + 2).await;
    assert_eq!(
        b_store.retention_floor(),
        0,
        "the format constant stays the default for a store the seam was NOT called on"
    );
    assert!(
        b_store.journal_len() > B,
        "B must NOT be trimmed at A's supplied value — the seam is a per-store field, never a \
         process-global, never a static, never the constant itself"
    );
    assert_eq!(
        b_store.journal_len(),
        b_store.epoch(),
        "B is far below 256 retained entries ⇒ nothing has been trimmed, and A.1 pin 2's 256 is \
         not mutated by any test"
    );
}

/// **`dd2_o8_seam_is_one_shot_and_inert_on_an_in_memory_store`** — O-10's one-shot
/// shape (`§2.15.A` A.3) and its in-memory inertness.
///
/// *"arming it twice without an intervening commit is idempotent: the second call
/// re-arms the same pending injection and arms no second failure"* — so exactly ONE
/// of two consecutive commits loses its trim, and the other's production trim runs.
/// On an in-memory store the seam is inert: *"there is no trim to fail; `durability`
/// stays `"in-memory"` and nothing observable moves."*
///
/// **Assert-red half:** the one-shot semantics + the in-memory inertness.
#[tokio::test]
async fn dd2_o8_seam_is_one_shot_and_inert_on_an_in_memory_store() {
    const B: u64 = 2;
    let tmp = TempRoot::new("o8shot");
    let path = tmp.store_path();
    let (store, _, doc) = open_and_seed(&path).await;
    arm_bound(&store, B);
    drive_to_epoch(&store, &doc, B + 1).await;
    let floor_before = store.retention_floor();
    let head_before = store.epoch();

    // Arm twice with no intervening commit: idempotent (ONE pending injection).
    arm_trim_write_failure(&store);
    arm_trim_write_failure(&store);

    let r = rev(&store, &doc).await;
    bump(&store, &doc, r)
        .await
        .expect("the commit itself SUCCEEDS");
    assert_eq!(
        store.retention_floor(),
        floor_before,
        "the injected trim failure leaves the floor UNMOVED (it is not a second failure)"
    );

    // The NEXT commit is not armed any more: its own production trim advances the
    // floor — i.e. the two armings armed exactly one failure.
    let r = rev(&store, &doc).await;
    bump(&store, &doc, r).await.expect("the next commit lands");
    assert!(
        store.retention_floor() > floor_before,
        "arming twice without an intervening commit must arm exactly ONE failure — the next \
         commit's own production trim runs and advances the floor ({} -> {})",
        floor_before,
        store.retention_floor()
    );
    assert_eq!(
        store.journal_len(),
        store.epoch() - store.retention_floor(),
        "I2 after the retry's own trim"
    );
    assert!(head_before < store.epoch(), "the two commits landed");

    // In-memory inertness.
    let mem = LegacyStore::new();
    arm_trim_write_failure(&mem);
    let w = mem
        .create_wiki("dd2-mem")
        .await
        .expect("create_wiki")
        .wiki_id;
    assert_eq!(
        mem.durability(),
        StoreDurability::InMemory,
        "O-10: on an in-memory store the seam is inert — durability stays \"in-memory\""
    );
    assert_eq!(mem.retention_floor(), 0);
    assert_eq!(
        health(&mem.get_engine_status().await).durability,
        "in-memory",
        "§2.11: the read-time projection is unchanged on an in-memory store"
    );
    assert!(
        !w.0.is_empty(),
        "the in-memory store keeps serving (nothing observable moves)"
    );
}

/// **`dd2_a1_pin6_the_closed_read_set_stays_five`** — A.1 pin 6 (`§2.15.A`): *"the
/// bin's configuration-read set is UNCHANGED by this unit: it remains exactly FIVE
/// forms … The bound adds NO sixth read and NO new env var."*
///
/// The witness is the **source-text** class the repo already uses for this exact
/// claim (`tests/props_gnosis_server.rs`'s `RT(1)` witness over
/// `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/gnosis_server.rs"))`),
/// asserted here as an **exact count**: one `std::env::args()` read (the `--port`
/// parse), four `std::env::var(…)` sites, and each of the five pinned literals
/// exactly once.
///
/// **Assert-red half:** an env-supplied bound would add a sixth read and a new
/// literal (the refused alternative of A.1 pin 6).
#[test]
fn dd2_a1_pin6_the_closed_read_set_stays_five() {
    const BIN_SRC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/bin/gnosis_server.rs"
    ));
    const FIVE: [&str; 5] = [
        "GNOSIS_SERVER_OLLAMA_URL",
        "GNOSIS_SERVER_OLLAMA_MODEL",
        "GNOSIS_SERVER_OLLAMA_TIMEOUT_MS",
        "GNOSIS_SERVER_STORE_PATH",
        "GNOSIS_SERVER_RETENTION_MAX_ENTRIES", // the REFUSED sixth form, asserted ABSENT
    ];

    assert_eq!(
        BIN_SRC.matches("std::env::args()").count(),
        1,
        "A.1 pin 6: the closed set's `--port` read stays exactly one site"
    );
    assert_eq!(
        BIN_SRC.matches("std::env::var(").count(),
        4,
        "A.1 pin 6: the closed set stays FIVE forms — `--port` + exactly four env reads; a sixth \
         `std::env::var(…)` site is a witness failure"
    );
    for name in &FIVE[..4] {
        let literal = format!("\"{name}\"");
        assert_eq!(
            BIN_SRC.matches(&literal).count(),
            1,
            "A.1 pin 6: the read literal {literal} must occur exactly once"
        );
    }
    for refused in [
        "GNOSIS_SERVER_RETENTION_MAX_ENTRIES",
        "GNOSIS_SERVER_RETENTION_BOUND",
        "GNOSIS_SERVER_JOURNAL_MAX",
    ] {
        assert!(
            !BIN_SRC.contains(refused),
            "A.1 pin 6: an env-supplied bound is the REFUSED alternative — {refused} must not \
             appear anywhere in the bin (`GNOSIS-SERVER-TIMEOUT-KNOB`'s `exactly five` clause is \
             untouched by this unit)"
        );
    }

    // A.6's negative half, on the lib surface: the trim adds no route, no §11 row
    // and no wire code — the refused cursor reuses U4's landed transport code, and
    // the trim's failure reuses §2.14's outcome (`503 persistence_unavailable`).
    assert!(
        from_wire("resync_required", Some("trimmed cursor")).is_none(),
        "§5.4.A item 2: the refused cursor is NOT a `StoreError` and NOT a §11 row"
    );
    assert!(
        !code_table().iter().any(|r| r.code == "resync_required"),
        "§5.4.A item 2 / A.4 item 3: the §11 map does not grow for the trim"
    );
    assert_eq!(
        server_status(&StoreError::PersistenceUnavailable),
        Some((503, "persistence_unavailable")),
        "§5.4.A item 2: a trim's failure reuses §2.14's dedicated outcome"
    );
}

// ===========================================================================
// AREA 2 — THE TRIM: placement, invariants, recovery, the no-op, the no-loss rule
// ===========================================================================

/// **`dd2_o5_floor_persists_and_the_recovery_filter_refills_the_window`** — O-5,
/// I2/I5/I6, and §2.15 clause 1a pin 2's **in-force recovery-time filter** (MUST-FIX
/// 5): *"`open` filters the restored journal to `seq > floor` and the floor is
/// re-derived as `max(restored_floor, head.saturating_sub(256))`, so I2 and I5 hold
/// after ANY rewind."*
///
/// **Assert-red half:** the persisted floor + the filter.
#[tokio::test]
async fn dd2_o5_floor_persists_and_the_recovery_filter_refills_the_window() {
    const B: u64 = 3;
    let tmp = TempRoot::new("o5");
    let path = tmp.store_path();
    let (store, _, doc) = open_and_seed(&path).await;
    arm_bound(&store, B);

    drive_to_epoch(&store, &doc, B + 1).await;
    let floor = store.retention_floor();
    let head = store.epoch();
    assert!(
        floor > 0,
        "the precondition: at least one observed NON-NO-OP trim wrote the floor"
    );

    // O-5: `open` the SAME path — the floor is RESTORED, not recomputed to 0 or 1
    // and not re-derived from the retained journal's length.
    let reopened = open_store(&cfg_durable(&path)).expect("reopen is Ok");
    assert_eq!(
        reopened.retention_floor(),
        floor,
        "O-5: the persisted floor survives the restart (the non-rewinding instance's exact \
         equality; `>=` is the general form)"
    );
    assert!(
        reopened.retention_floor() >= floor,
        "I6 / §2.15 clause 1a pin 3: a raise is conformant at `open`, a LOWERING is forbidden"
    );
    assert_eq!(
        reopened.epoch(),
        head,
        "§2.15 clause 1a: `open` does not move the head"
    );
    assert_eq!(
        reopened.journal_len(),
        reopened.epoch() - reopened.retention_floor(),
        "I2 after the restart — the filter guarantees it"
    );
    assert!(
        reopened.journal_len() <= B,
        "I5 scoped to the bound in force after a re-open"
    );
    assert!(
        matches!(
            reopened.cursor_retention(&floor.to_string()),
            CursorRetention::Refused { .. }
        ),
        "O-3/O-5: the trimmed cursor's refusal survives the re-open"
    );
    assert_eq!(
        reopened
            .journal_entries_after(reopened.retention_floor())
            .iter()
            .map(|e| e.seq)
            .collect::<Vec<_>>(),
        ((reopened.retention_floor() + 1)..=reopened.epoch()).collect::<Vec<_>>(),
        "I3: the restored window is contiguous from floor + 1 to head (a gap is F-5's class)"
    );

    // No-loss (A.4 item 6(b) / P-IM-20's no-op clause): the trim costs cursor
    // resolution, never authoritative state.
    let doc_before = store.get_document(&doc).await.expect("doc");
    let doc_after = reopened.get_document(&doc).await.expect("doc");
    assert_eq!(
        doc_before, doc_after,
        "A.2's 'what it may discard': a trim NEVER loses authoritative state — the restored \
         document is element-wise identical"
    );
    assert_eq!(
        store
            .list_documents(&doc_before.wiki_id, &page_filter())
            .await
            .expect("list")
            .items
            .len(),
        reopened
            .list_documents(&doc_before.wiki_id, &page_filter())
            .await
            .expect("list")
            .items
            .len(),
        "the wiki's document set is unchanged by the trim"
    );
}

/// **`dd2_recover_never_trims_and_a_rewind_never_lowers_the_floor`** — O-6, I6,
/// §2.15 clause 1a pin 3, A.2's *"(ii) … never on a boot (`open` = recover, never
/// compact — §2.5)"*, and A.4 item 6(c).
///
/// O-6's driving mechanism is pinned as **the `retention_floor_advance`-CLASS
/// CONTROL — a floor set STRICTLY AHEAD of the reopened artifact's journal**
/// (`retention_floor_advance(f)` with `f > head`, clamped to the head), followed by
/// a re-open of the same path.
///
/// **Assert-red half:** the rewind-never-lowers rule + `open`'s no-compaction rule.
#[tokio::test]
async fn dd2_recover_never_trims_and_a_rewind_never_lowers_the_floor() {
    let tmp = TempRoot::new("o6");
    let path = tmp.store_path();
    let (store, _, doc) = open_and_seed(&path).await;
    drive_to_epoch(&store, &doc, 3).await;
    let head = store.epoch();

    // O-6's driver: a seam-advanced floor STRICTLY AHEAD of the artifact's journal.
    let effective = store.retention_floor_advance(head + 100);
    assert_eq!(
        effective, head,
        "O-9's clamp: the effective floor is clamped to the head (target <= head, so the head is \
         never trimmed away)"
    );
    let floor_before = store.retention_floor();

    // A boot never compacts: a second open of the SAME path sees the same window.
    let reopened = open_store(&cfg_durable(&path)).expect("reopen is Ok");
    assert!(
        reopened.retention_floor() >= floor_before,
        "O-6/I6: a rewinding recovery raises or holds the floor, never lowers it ({} -> {})",
        floor_before,
        reopened.retention_floor()
    );
    assert_eq!(
        reopened.epoch(),
        head,
        "A.2 (ii): `open` = recover, never compact — the head is not moved"
    );
    assert_eq!(
        reopened.journal_len(),
        reopened.epoch() - reopened.retention_floor(),
        "I2 holds after ANY rewind (the recovery-time filter's whole purpose)"
    );
    assert!(
        reopened
            .journal_entries_after(reopened.retention_floor())
            .iter()
            .map(|e| e.seq)
            .collect::<Vec<_>>()
            == ((reopened.retention_floor() + 1)..=reopened.epoch()).collect::<Vec<_>>(),
        "I3: the retained entries stay contiguous — a gap is F-5's class, never a pass"
    );
    // The re-presented `seq` values are a REPEAT, never a gap (§2.15 clause 4).
    assert!(
        reopened.committed_seq() >= store.committed_seq(),
        "§2.15 clause 4: a repeated `seq` is a REPEAT — the consumer's rule is '>= ⇒ resync', \
         never '== +1 exactly'"
    );
}

/// **`dd2_o7_the_trim_is_a_no_op_under_the_bound_and_moves_no_counter`** — O-7
/// (`§2.15.A` A.3), A.2 (iv), I1–I6, I4's *"the next commit advances it by exactly
/// the number of entries that commit appended"*.
///
/// O-7's second half is **disclosed as non-independent** by the contract (NOTE 10):
/// *"`no write` and `the observables did not move` are the same assertion"*, and
/// **no test may assert a file's absence, mtime or byte count** (G-4). So the
/// assertion is exactly the observables.
///
/// **The loop's budget is the no-op assertion's PRECONDITION** (A.2 (iv) fires only
/// while the trim's target is *not greater than the current floor*, i.e. while the
/// window is at or below the bound). The budget is therefore `B − journal_len()` at
/// the arming point, which keeps every asserted-on commit's window **at or below**
/// the bound (its pre-commit window strictly under it) and lands the last head
/// **exactly on** it — the one at-the-bound state whose trim is
/// still a no-op (the same instance the O-2 test pins at `len_at_bound == B`). The
/// **crossing** commit is a *separate* observable: `dd2_o1_…`/`dd2_o2_…` drive it and
/// **require** the trim to fire there (A.1 pin 3, I1/I5) — the same commit must not
/// be asserted both ways.
///
/// **Assert-red half:** the no-op branch (a trim that fires under the bound would
/// move the floor and the window).
#[tokio::test]
async fn dd2_o7_the_trim_is_a_no_op_under_the_bound_and_moves_no_counter() {
    const B: u64 = 8;
    let tmp = TempRoot::new("o7");
    let path = tmp.store_path();
    let (store, _, doc) = open_and_seed(&path).await;
    arm_bound(&store, B);

    // The seed leaves `journal_len()` retained entries (two one-entry commits) with
    // `floor == 0`, so the budget below is the number of one-entry commits that still
    // fit UNDER the bound.
    let len_at_arm = store.journal_len();
    let floor_at_arm = store.retention_floor();
    assert!(
        len_at_arm < B,
        "the arming point must be UNDER the bound for this shape: {len_at_arm} vs {B}"
    );

    for _ in 0..(B - len_at_arm) {
        let floor_before = store.retention_floor();
        let len_before = store.journal_len();
        let epoch_before = store.epoch();
        assert!(
            len_before < B,
            "every asserted-on iteration's PRE-commit window is strictly under the bound: \
             {len_before} vs {B}"
        );
        let r = rev(&store, &doc).await;
        bump(&store, &doc, r)
            .await
            .expect("an under-bound commit lands");
        assert_eq!(
            store.retention_floor(),
            floor_before,
            "A.2 (iv): a trim whose target is not greater than the current floor is a NO-OP that \
             writes nothing — the floor does not move"
        );
        assert_eq!(
            store.journal_len(),
            len_before + 1,
            "I2: the window grows by one entry"
        );
        assert_eq!(store.epoch(), epoch_before + 1, "I4");
    }

    // The budget landed the window EXACTLY on the bound (still a no-op: the target
    // `max(0, head − B) == 0` is not greater than the floor), and the NEXT commit is
    // the crossing one where the trim fires. Asserting the contrast here is what makes
    // the no-op rule discriminating rather than vacuous: it pins that the loop really
    // did reach the boundary.
    assert_eq!(
        store.journal_len(),
        B,
        "the loop's last commit lands the window EXACTLY at the bound (head − floor == B)"
    );
    assert_eq!(
        store.retention_floor(),
        floor_at_arm,
        "the at-the-bound commit is still a no-op trim"
    );
    let r = rev(&store, &doc).await;
    bump(&store, &doc, r)
        .await
        .expect("the crossing commit lands");
    assert!(
        store.retention_floor() > floor_at_arm,
        "the crossing commit's trim DOES fire (A.2 (iv)'s no-op holds only while the target is \
         not greater than the current floor) — the crossed-bound instance is O-1's/O-2's"
    );
    assert_eq!(
        store.journal_len(),
        B,
        "the post-trim window is `head − floor == min(head, TRIM_MAX) == B`"
    );
}

/// **`dd2_trim_runs_only_on_the_commit_path`** — A.2 (ii): *"a trim NEVER runs on a
/// read path (no status read, no cursor read, no `GET /changes`), never on a boot
/// (`open` = recover, never compact), and never on a failed commit"*; A.2 (i):
/// *"no background task, no timer, no thread, and NO WRITER-ACTOR"* (so **no**
/// observable move may appear between two reads).
///
/// **Assert-red half:** reads trimming (a trim on a read path would move the floor
/// under a `get_engine_status()`/`get_document`/cursor read).
#[tokio::test]
async fn dd2_trim_runs_only_on_the_commit_path() {
    let tmp = TempRoot::new("readpath");
    let path = tmp.store_path();
    let (store, _, doc) = open_and_seed(&path).await;
    drive_to_epoch(&store, &doc, TRIM_MAX_DEFAULT + 8).await;

    let floor = store.retention_floor();
    let len = store.journal_len();
    let epoch = store.epoch();
    let seq = store.committed_seq();
    assert!(floor > 0, "the precondition: at least one trim has run");

    // No read path may move anything — not the status read, not a document read,
    // not a cursor read, and no timer may fire between them.
    let _ = store.get_engine_status().await;
    let _ = store.get_document(&doc).await.expect("read");
    let _ = store.cursor_retention(&floor.to_string());
    let _ = store.change_cursor();
    let _ = store.journal_entries_after(floor);
    std::thread::sleep(std::time::Duration::from_millis(25));

    assert_eq!(store.retention_floor(), floor, "no read path trims");
    assert_eq!(store.journal_len(), len, "no read path trims");
    assert_eq!(store.epoch(), epoch, "no read path moves the head");
    assert_eq!(store.committed_seq(), seq, "no read path moves the cursor");

    // A committed mutation DOES move the window — the trim is commit-path behaviour.
    let r = rev(&store, &doc).await;
    bump(&store, &doc, r).await.expect("commit");
    assert!(
        store.epoch() > epoch,
        "the commit path is where the head (and the trim) live"
    );
}

// ===========================================================================
// AREA 3 — THE CURSOR CONSEQUENCES (§2.15 clause 3, F-11, O-3/O-4)
// ===========================================================================

/// **`dd2_cursor_consequences_at_a_production_floor`** — O-3, O-4, F-11, §2.15
/// clause 3's boundary (`cursor <= floor` with the `"0"`-when-`floor == 0`
/// carve-out), §5.4.A item 2 (the refusal is **transport-level**: *"not a
/// `StoreError`, not a §11 row, `from_wire("resync_required", _) == None`"*).
///
/// The floor here advanced through the **production** trim (the commit path), not
/// only through the test-only seam — the real-window instance `P-SM-9/b` owes.
///
/// **Assert-red half:** the refusal at a production floor.
#[tokio::test]
async fn dd2_cursor_consequences_at_a_production_floor() {
    let (_tmp, store, doc, path) = over_bound_store("cursor").await;
    let head_before = store.epoch();
    let r = rev(&store, &doc).await;
    bump(&store, &doc, r)
        .await
        .expect("the crossing commit lands");
    let floor = store.retention_floor();
    let head = store.epoch();
    assert!(floor > 0, "the production trim advanced the floor off 0");
    assert!(head > head_before);

    // Both boundary shapes: AT the floor and BELOW it.
    assert!(
        matches!(
            store.cursor_retention(&floor.to_string()),
            CursorRetention::Refused { .. }
        ),
        "§2.15 clause 3: `cursor == floor` (floor > 0) ⇒ REFUSED — a cursor AT the floor names a \
         `seq` the store has DISCARDED"
    );
    assert!(
        matches!(
            store.cursor_retention(&floor.saturating_sub(1).to_string()),
            CursorRetention::Refused { .. }
        ),
        "§2.15 clause 3: `cursor == floor − 1` ⇒ REFUSED"
    );
    assert_eq!(
        store.cursor_retention(&floor.to_string()),
        classify_cursor(&floor.to_string(), store.retention_floor()),
        "the in-store read is exactly the pinned discriminator on the store's own floor"
    );
    // Strictly inside the window: answered.
    assert!(
        matches!(
            store.cursor_retention(&(floor + 1).to_string()),
            CursorRetention::Ahead { .. }
        ),
        "a cursor strictly inside `(floor, head]` is ANSWERED"
    );
    // Never rendered "0" as a stand-in for "caught up": the refused cursor stays
    // refused while the fresh-store cursor is a DIFFERENT classification.
    assert_ne!(
        store.cursor_retention(&floor.to_string()),
        store.cursor_retention("0"),
        "a trimmed cursor must never be rendered as \"0\" (which would silently mean 'you are \
         fully caught up')"
    );

    // A restart-stable floor keeps refusing, and the carve-out is gone once the
    // store is trimmed.
    let reopened = open_store(&cfg_durable(&path)).expect("reopen is Ok");
    assert_eq!(reopened.retention_floor(), floor);
    assert!(
        matches!(
            reopened.cursor_retention(&floor.to_string()),
            CursorRetention::Refused { .. }
        ),
        "O-5/O-3: the refusal is restart-stable"
    );

    // The carve-out: ON a never-trimmed store the same token is ANSWERED.
    let tmp_fresh = TempRoot::new("carveout");
    let (fresh, _, _) = open_and_seed(&tmp_fresh.store_path()).await;
    assert_eq!(fresh.retention_floor(), 0);
    assert!(
        matches!(fresh.cursor_retention("0"), CursorRetention::Ahead { .. }),
        "O-4: \"0\" when floor == 0 is ANSWERED (never Refused) — the single carve-out"
    );
    assert!(
        matches!(classify_cursor("0", 0), CursorRetention::Ahead { .. }),
        "O-4's pure-function instance"
    );
    // The uninterpretable/foreign class is NOT this refusal (engine-wire-contract
    // §4.6 case (iii): tolerated but defined ⇒ the first page).
    for foreign in ["", "abc", "1e3"] {
        assert!(
            matches!(classify_cursor(foreign, floor), CursorRetention::FirstPage),
            "{foreign:?} is the tolerated-but-defined class (first page), never this refusal"
        );
    }
}

// ===========================================================================
// AREA 4 — THE FAILED-TRIM INSTANCE (A.2 clause 4A, O-10) and F-6's scope
// ===========================================================================

/// **`dd2_o10_failed_trim_reports_the_commit_as_landed`** — A.2 clause 4A's class
/// split, made reachable in-process by A.3's **O-10** seam.
///
/// The whole in-force assertion set: **(1)** the mutating call returns **`Ok`** with
/// its ordinary terms (the per-document `revision` **and** the commit token), never
/// `Err(PersistenceUnavailable)`/`ConflictError`, never a rollback; **(2)** the token
/// **`== epoch()`**; **(3)** `retention_floor()` **UNMOVED**, `journal_len() ==
/// epoch() − floor` still holding, and the window legitimately **OVER the bound** —
/// **no `journal_len() <= TRIM_MAX` assertion on this instance**; **(4)** `durability`
/// reads **`"disabled"`** (clause 4A (a) — the one-shot injection takes the landed
/// failure arm's own health write); **(5)** the **RETRY with no second arming** is
/// `Ok` with a **strictly greater** token and its own production trim **advances the
/// floor**, proving the arm was consumed exactly once.
///
/// **The `TRIM_MAX` here is the BOUND IN FORCE**, supplied through A.3's **O-8** so
/// the crossing is reachable in a handful of commits — never mixed with the default
/// `256` (A.2 (b): *"a witness driving the bound boundary through A.3's O-8 must
/// derive its expected target from the bound **that store's O-8 supplied**, and a
/// witness on a seam-untouched store derives `max(0, head − 256)` from `epoch()`
/// alone; **neither may mix the two**"*). O-10's own precondition is the semantic
/// one — *"a commit's window crosses the bound …, so the trim's target is strictly
/// above the floor ⇒ a non-NO-OP trim"* — satisfied here by crossing the seam-supplied
/// bound; the `256` in O-10's cell is *"that term's DEFAULT instance"* (A.2 (b)), the
/// instance the seam-untouched O-1/O-5/F-6 tests in this file drive.
#[tokio::test]
async fn dd2_o10_failed_trim_reports_the_commit_as_landed() {
    // A.3's O-10 pins "a commit's window **crosses the bound** …, so the trim's target
    // `max(0, head − TRIM_MAX)` is strictly above the floor ⇒ a **non-NO-OP** trim";
    // the bound in force here is the seam-supplied one (A.2 (b)'s `TRIM_MAX`).
    const B: u64 = 4;
    let tmp = TempRoot::new("o10");
    let path = tmp.store_path();
    let (store, _, doc) = open_and_seed(&path).await;
    arm_bound(&store, B);
    drive_to_epoch(&store, &doc, B).await;

    let floor_before = store.retention_floor();
    let epoch_before = store.epoch();
    let len_before = store.journal_len();
    let rev_before = rev(&store, &doc).await;
    assert_eq!(floor_before, 0, "the pre-trim floor");

    arm_trim_write_failure(&store);

    // (1) the commit's own write SUCCEEDS: the mutation is LANDED.
    let outcome = store
        .update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: rev_before,
                graph: valid_graph(&doc),
                title: Some("o10-landed".to_string()),
                tags: None,
            },
        )
        .await;
    let landed = match outcome {
        Ok(d) => d,
        Err(e) => panic!(
            "A.2 clause 4A (b): a failed TRIM after a SUCCESSFUL durable write reports the commit \
             as LANDED — never Err (got {e:?}; `Err(PersistenceUnavailable)` here would be the \
             wrong side of the split, and a rollback would leave NotFound over a change the \
             artifact already holds)"
        ),
    };
    assert_eq!(
        landed.revision,
        rev_before + 1,
        "the mutation's ordinary result terms: the per-document revision"
    );

    // (2) the token equals epoch() at the read point.
    let token = store.committed_seq();
    assert_eq!(
        token,
        store.epoch(),
        "the append landed and the trim moved the head nowhere"
    );

    // (3) the floor is UNMOVED; the window is legitimately OVER the bound here.
    assert_eq!(
        store.retention_floor(),
        floor_before,
        "the injected trim failure leaves `retention_floor()` UNMOVED"
    );
    assert_eq!(
        store.journal_len(),
        store.epoch() - store.retention_floor(),
        "I2 still holds"
    );
    assert_eq!(
        store.epoch(),
        epoch_before + 1,
        "the commit's own append landed (the head advanced by exactly one)"
    );
    assert!(
        store.journal_len() > B,
        "the window is legitimately OVER the bound ({B}) on this instance — **no witness asserts \
         `journal_len() <= TRIM_MAX` here** (that half is scoped to trims that RAN)"
    );
    assert_eq!(
        len_before + 1,
        store.journal_len(),
        "O-10 (3): journal_len() exceeds the pre-commit length by EXACTLY the entries that commit \
         appended (this test's mutation appends one — the driver asserts the one-entry step) and \
         no entry was discarded: the window is the PRE-TRIM one in every term"
    );

    // (4) the durability cell: clause 4A (a) — "disabled", never "durable".
    assert_eq!(
        health(&store.get_engine_status().await).durability,
        "disabled",
        "A.2 clause 4A (a): the one-shot injection IS a genuine write failure — it takes the \
         landed failure arm's own health write, so the store reads \"disabled\""
    );

    // (5) the RETRY with NO second arming: Ok, a strictly greater token, the floor
    // advances (the arm was consumed exactly once).
    let r = rev(&store, &doc).await;
    bump(&store, &doc, r)
        .await
        .expect("A.2 clause 4A (b): the retry succeeds (the commit is an ordinary success)");
    let token_after = store.committed_seq();
    assert!(
        token_after > token,
        "the retry's token is strictly greater ({token} -> {token_after})"
    );
    assert!(
        store.retention_floor() > floor_before,
        "the retry's OWN production trim runs and advances the floor — the injection was consumed \
         exactly once by the attempt it failed"
    );
    assert!(
        store.journal_len() <= store.epoch().min(B),
        "I5 is back in force once a trim has RUN again"
    );
    assert_eq!(
        health(&store.get_engine_status().await).durability,
        "durable",
        "A.2 clause 4A (e): the next successful commit's own write repairs the cell to \"durable\""
    );
}

/// **`dd2_f6_scope_the_commit_s_own_write_fails_and_the_trim_is_not_this_class`** —
/// §3.4's **F-6** with its scope pin (`:1471`): *"THIS FAIL-STATE'S SCOPE IS THE
/// COMMIT'S OWN DURABLE WRITE, and a failed trim is NOT an instance of it"*; A.2
/// clause 3 (*"a failed commit must not advance the floor"*); A.4 item 6's negative
/// shape (`Err(PersistenceUnavailable)` with `retention_floor()`, `journal_len()`
/// and `epoch()` all unchanged).
///
/// The failure is driven the way §6.4 item 8's gap-4 ratification names it for
/// **this** class (an unwritable store directory), which is deliberately the
/// **other** side of clause 4A's split.
///
/// **GATE-4 H5 (test-side half) — the route's own root caveat, disclosed.** The
/// `chmod 0o555` route is a **no-op for a privileged (root) process**, so on such a
/// host the class is unreachable; the test therefore **probes the route** and
/// reports a **SKIP with its reason** (printing the measured state) instead of
/// panicking on a commit that legitimately succeeded. No assertion's polarity
/// moves: where the route arms, every clause below is asserted as before.
///
/// **Assert-red half:** the trim must not run on a failed commit — and the
/// `Err(PersistenceUnavailable)` path must keep its 503/`"disabled"` terms.
#[cfg(unix)]
#[tokio::test]
async fn dd2_f6_scope_the_commit_s_own_write_fails_and_the_trim_is_not_this_class() {
    let tmp = TempRoot::new("f6");
    let path = tmp.store_path();
    let (store, _, doc) = open_and_seed(&path).await;
    drive_to_epoch(&store, &doc, TRIM_MAX_DEFAULT + 2).await;

    let epoch_before = store.epoch();
    let len_before = store.journal_len();
    let floor_before = store.retention_floor();
    let rev_before = rev(&store, &doc).await;
    assert!(floor_before > 0, "the precondition: a trim has already run");

    // **GATE-4 H5 (test-side half):** assert the route's own precondition — an
    // unwritable store directory — actually armed, instead of assuming the mode
    // change took effect (a privileged uid ignores it, and this class is then
    // unreachable rather than falsified).
    let armed = arm_unwritable_dir(&path);
    let failed = bump(&store, &doc, rev_before).await;
    set_dir_writable(&path, true);
    if !armed {
        println!(
            "[dd2_f6_scope_the_commit_s_own_write_fails_and_the_trim_is_not_this_class] \
             SKIPPED (precondition not established): the `chmod 0o555` F-6 route does not \
             take effect for this process (a privileged/root uid ignores the mode bit), so \
             the commit's own durable write cannot be failed and the class this test asserts \
             is unreachable — reported as a SKIP WITH ITS REASON, never as a counterexample. \
             Measured state: epoch {} floor {} journal_len {}.",
            store.epoch(),
            store.retention_floor(),
            store.journal_len()
        );
        return;
    }

    match failed {
        Err(StoreError::PersistenceUnavailable) => {}
        other => panic!(
            "F-6: a failed durable WRITE is the dedicated §11 outcome ({other:?}); this is the \
             commit's own write class, NOT the failed-trim class"
        ),
    }
    assert_eq!(
        store.epoch(),
        epoch_before,
        "A.2 clause 3: a failed commit writes no journal entry, so it cannot trigger a trim and \
         must not advance the floor"
    );
    assert_eq!(store.journal_len(), len_before, "nothing moved");
    assert_eq!(
        store.retention_floor(),
        floor_before,
        "§2.4.2's absolute rule: a failed commit changes nothing observable — the floor is a \
         high-water mark that moves only as a consequence of a SUCCESSFUL durable write"
    );
    assert_eq!(
        health(&store.get_engine_status().await).durability,
        "disabled",
        "F-6: `durability` reads \"disabled\" for its own class too"
    );
    let e = StoreError::PersistenceUnavailable;
    assert_eq!(server_status(&e), Some((503, "persistence_unavailable")));
    assert_eq!(e.wire_code(), "persistence_unavailable");

    // V-7: the retry at the same base_revision succeeds and is NOT ConflictError;
    // its own trim then applies the bound.
    match bump(&store, &doc, rev_before).await {
        Ok(()) => {}
        Err(StoreError::ConflictError) => {
            panic!("V-7: the retry must not answer ConflictError (nothing committed)")
        }
        Err(e) => panic!("V-7: the retry must succeed: {e:?}"),
    }
    assert!(
        store.epoch() > epoch_before && store.committed_seq() == store.epoch(),
        "the retried commit landed and exposes its token"
    );
    assert_eq!(
        store.journal_len(),
        store.epoch() - store.retention_floor(),
        "I2 after the retried commit (whose own trim applied the bound again)"
    );
    assert!(
        store.journal_len() <= TRIM_MAX_DEFAULT,
        "I5: once a trim has RUN again the window is inside the bound"
    );
}

/// **`dd2_the_trim_runs_at_most_once_per_commit`** — A.2 (iii): *"at most ONE trim
/// per commit and at most ONE checkpoint write per trim"*; and A.2 (iv)'s
/// self-limiting rule: *"once the floor is at `max(0, head − TRIM_MAX)`, the next
/// commit raises `head` by its appended count, so a trim recurs only when the
/// window again exceeds the bound."*
///
/// On a small seam-supplied bound the recidivism is measurable exactly: after each
/// commit the floor advances by **at most the entries that commit appended** —
/// `floor_after − floor_before <= j` — a `for` loop inside the commit that trimmed
/// once per iteration would drive the floor arbitrarily deep and redden that
/// assertion directly.
///
/// **GATE-4 H2 marker (this test's own over-strength floor assertion).** The
/// pre-H2 spelling also demanded `floor <= head − B` (*"a deeper trim in the same
/// commit would be unbounded work"*). That reading is **superseded**: A.1 pin 4
/// makes the bound a **ceiling on what MAY be retained, not a floor on what MUST be
/// discarded** (so a deeper, conforming floor must pass) and pin 3's marker states
/// the in-force form as `>=`. The at-most-once-per-commit discrimination is the
/// unmoved `floor_after − floor_before <= j` assertion below, not the discarded
/// upper side.
///
/// **Assert-red half:** an unbounded / repeated trim under one commit.
#[tokio::test]
async fn dd2_the_trim_runs_at_most_once_per_commit() {
    const B: u64 = 2;
    let tmp = TempRoot::new("once");
    let path = tmp.store_path();
    let (store, _, doc) = open_and_seed(&path).await;
    arm_bound(&store, B);

    drive_to_epoch(&store, &doc, B + 1).await;
    for _ in 0..6 {
        let floor_before = store.retention_floor();
        let head_before = store.epoch();
        let r = rev(&store, &doc).await;
        bump(&store, &doc, r).await.expect("commit");
        let head = store.epoch();
        let j = head - head_before;
        // **GATE-4 H2 (over-strength floor cluster) — this was `<= head − B`.**
        // The **superseded polarity** demanded that the trim never go deeper than
        // its own target, which A.1 pin 4 does not license: the bound is a
        // **maximum, never a target**, and pin 3's marker states the in-force form
        // as `retention_floor() >= max(0, head − TRIM_MAX)` — *"never the bare
        // equality on a multi-commit or clamped read"* — so a conforming **deeper**
        // floor (the clamp case) must pass here. The **at-most-one-trim-per-commit**
        // discrimination this test exists for is carried by the **landed**
        // assertions below, which are unmoved: `floor_after − floor_before <= j`
        // (a `for`-loop trim reddens it directly) and `journal_len() <= B + j`
        // (I5's own bound for the commit's `j` appended entries).
        //
        // Dated record: the pre-H2 spelling asserted
        // `store.retention_floor() <= head.saturating_sub(B)`.
        assert!(
            store.retention_floor() >= head.saturating_sub(B),
            "A.1 pin 3's in-force floor form: floor {} >= max(0, head − B) {} (a deeper, \
             pin-4-conforming trim passes; an untrimmed window does not)",
            store.retention_floor(),
            head.saturating_sub(B)
        );
        assert!(store.retention_floor() >= floor_before, "I6");
        assert!(
            store.retention_floor() - floor_before <= j,
            "at most ONE trim per commit: the floor can advance by at most the entries that \
             commit appended ({j})"
        );
        assert_eq!(store.journal_len(), head - store.retention_floor(), "I2");
        assert!(
            store.journal_len() <= B + j,
            "I5 (the window can exceed the bound by j at most)"
        );
    }
    // A trim never advances the head: only the commit does (I4).
    assert_eq!(
        store.epoch(),
        store.committed_seq(),
        "the token is always epoch()"
    );
}
