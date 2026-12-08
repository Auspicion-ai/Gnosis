//! BLIND-GREENS SET (gate 5) for **D-D2** — the retention trim and the numeric bound
//! (`docs/specs/durable-store-spec.md` §2.15.A, closing §8A.4's gap `G-2`).
//!
//! **Derivation rule (the blind rule):** every expectation below is derived from the
//! DOCUMENTATION ALONE — `docs/specs/durable-store-spec.md` (§2.15 clauses 1/1a/2/3/4,
//! §2.15.A A.1–A.6, §3.1–§3.4, §5.1 item 17, §5.4.A, §6.2/§6.3, §8A.2, §8A.4 `G-2`),
//! `docs/specs/p2-gnosis-server-live-pending-battery.md` §3.6, and the landed `*-greens.md`
//! set. **No `src/` file was read to produce this file**, and D-D2's own test layers
//! (`tests/dd2_retention_trim_conformance.rs`, `tests/props_dd1.rs`) were NOT read: this is
//! not a self-verification of them. The two test-only seam *spellings* are the
//! Implementer's by §3's naming discipline; they were resolved by **compilation** and by
//! the **generated-rustdoc item list** (never by opening a source file), and the semantics
//! asserted here are the contract's cells A.3's O-8/O-9/O-10 pin.
//!
//! **Hermeticity (§6.5 / §8A.2 C-4):** every durable path is a temp directory, every store
//! is built from an explicit `StoreConfig`, and the file is identical with and without
//! `GNOSIS_SERVER_STORE_PATH` / `GNOSIS_SERVER_OLLAMA_URL` / `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS`
//! set (the one scenario that touches the environment restores it and asserts the trim is
//! NOT driven by it — A.1 pin 6).
//!
//! Scenario ids map 1:1 to `docs/specs/dd2-retention-trim-greens.md`'s table.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use gnosis::store::durable::{open_store, StoreConfig, StoreDurability};
use gnosis::store::{
    classify_cursor, CursorRetention, EmbeddingProvider, LegacyStore, RagStore, StoreError,
};

/// A hermetic in-test embedding provider (§6.5's *"the identity is a test-supplied input"*
/// rule; no ambient provider is contacted). It exists only so §6.3's shape (b) derived half
/// has a persisted artifact to load.
struct StubProvider;

impl EmbeddingProvider for StubProvider {
    fn embed(
        &self,
        text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        let vector = vec![text.len() as f32, 1.0, 0.5, 0.25];
        Box::pin(async move { Ok(vector) })
    }

    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

/// §2.15.A A.1 pins 1/2 — the bound's value, printed here only as that constant's **default
/// instance** (A.2 (b): a seam-supplied store asserts against `TRIM_MAX`, the bound in
/// force, never against this literal). The constant itself is format-internal and is
/// deliberately NOT reachable from a test (A.1 pin 6: `pub(crate)` in the landed module),
/// which is itself part of the closed-set claim.
const DEFAULT_BOUND: u64 = 256;

/// A small seam-supplied bound so the bound boundary is reachable in a handful of commits
/// (A.3's O-8: *"lets a test set a non-default bound value so the trim's boundary is
/// exercised in a handful of commits instead of 257"*).
const SMALL_BOUND: u64 = 3;

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        static N: AtomicU64 = AtomicU64::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let path =
            std::env::temp_dir().join(format!("gnosis-dd2-blind-{}-{tag}-{n}", std::process::id()));
        std::fs::create_dir_all(&path).expect("temp dir is creatable");
        TempDir { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // A scenario may have made the directory read-only (§6.4 item 8's ratified route).
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.path, std::fs::Permissions::from_mode(0o755));
        }
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// §2.5 — `open` is the ONLY durable constructor and restores internally.
fn open(path: &Path) -> LegacyStore {
    open_store(&StoreConfig::durable(path)).expect("a fresh temp path opens as a store")
}

/// A.3's O-8 — the test-only per-store bound supplier. It supplies a *number*; the
/// production trim still applies it on the commit path (never the seam itself).
fn with_bound(store: &LegacyStore, bound: u64) {
    let effective = store.trim_bound_advance(bound);
    assert_eq!(
        effective, bound,
        "O-8: the seam returns the EFFECTIVE bound it supplied (A.3's O-8)"
    );
}

/// A.3's O-10 — arm the one-shot trim-write failure injection.
fn arm_trim_write_failure(store: &LegacyStore) {
    store.trim_write_fail_advance();
}

async fn wiki(store: &LegacyStore, name: &str) {
    store
        .create_wiki(name)
        .await
        .expect("a durable commit under a writable temp dir succeeds");
}

/// I3 — the retained window is exactly `(floor, head]`, contiguous from `floor + 1` to
/// `head` (`journal_entries_after(0)` reads the retained in-memory journal).
fn retained_seqs(store: &LegacyStore) -> Vec<u64> {
    store
        .journal_entries_after(0)
        .into_iter()
        .map(|e| e.seq)
        .collect()
}

fn assert_window_is_contiguous(store: &LegacyStore, cell: &str) {
    let floor = store.retention_floor();
    let head = store.epoch();
    let seqs = retained_seqs(store);
    let expected: Vec<u64> = ((floor + 1)..=head).collect();
    assert_eq!(
        seqs, expected,
        "{cell}: I3 — the retained window is exactly (floor, head] and contiguous \
         (a gap is F-5's class, `floor` is not); floor={floor} head={head}"
    );
}

fn assert_identities(store: &LegacyStore, cell: &str) {
    let floor = store.retention_floor();
    let head = store.epoch();
    let len = store.journal_len();
    assert_eq!(
        len,
        head - floor,
        "{cell}: I2 — journal_len() == head − floor, in all three cases \
         (fresh, untrimmed, trimmed; §2.15 clause 1a pin 2)"
    );
    assert_eq!(
        store.committed_seq(),
        head,
        "{cell}: the token's source is the head (clause 1a pin 5 / V-10)"
    );
    assert_window_is_contiguous(store, cell);
}

fn is_refused(store: &LegacyStore, token: &str) -> bool {
    matches!(
        store.cursor_retention(token),
        CursorRetention::Refused { .. }
    )
}

// ---------------------------------------------------------------------------
// 1. the bound, the trim's head, and the invariants
// ---------------------------------------------------------------------------

/// g01 — §2.15.A A.1 pins 2/3/4 · A.2's placement clause (a) · A.2's invariants I1–I5 ·
/// A.3's O-1. The default instance, driven by the ordinary mutating API: **no seam**.
///
/// The two observations that pin the placement: at `epoch() == 256` the window equals the
/// bound and **nothing is trimmed** (`floor == 0`); the commit that crosses the bound
/// publishes its head FIRST, so the floor becomes `max(0, 257 − 256) == 1` — a trim computed
/// from a **pre-commit** `epoch()` read would leave `floor == 0` and `journal_len() == 257`.
#[tokio::test]
async fn g01_default_bound_is_a_ceiling_and_the_trim_uses_the_just_published_head() {
    let dir = TempDir::new("g01");
    let store = open(dir.path());

    assert_eq!(
        store.retention_floor(),
        0,
        "V-12(i): a fresh store's floor is 0"
    );
    assert_eq!(
        store.epoch(),
        0,
        "V-2: a fresh store has no committed entry"
    );
    assert_eq!(store.durability(), StoreDurability::Durable);

    for i in 0..DEFAULT_BOUND {
        wiki(&store, &format!("w{i}")).await;
    }
    // §6.3 shape (a): "one that lands EXACTLY AT the bound (no trim)".
    assert_eq!(store.epoch(), DEFAULT_BOUND);
    assert_eq!(
        store.retention_floor(),
        0,
        "at the bound no trim runs: the window (floor, head] == 256 is not OVER it \
         (A.2 (iii): the trim runs when the window exceeds the bound)"
    );
    assert_eq!(store.journal_len(), DEFAULT_BOUND);

    // (a) the crossed bound — by exactly one.
    wiki(&store, "crossing").await;
    let head = store.epoch();
    assert_eq!(
        head,
        DEFAULT_BOUND + 1,
        "I4: the head advances by what was appended"
    );
    assert_eq!(
        store.retention_floor(),
        DEFAULT_BOUND + 1 - DEFAULT_BOUND,
        "O-1/A.2 (a): the trim's head is the JUST-PUBLISHED head — a pre-commit head read \
         would leave the floor at 0 and journal_len() at 257"
    );
    assert!(
        store.retention_floor() >= head.saturating_sub(DEFAULT_BOUND),
        "I1: retention_floor() >= max(0, head − 256) after the trim ran"
    );
    assert!(
        store.journal_len() <= DEFAULT_BOUND,
        "I5: journal_len() <= 256 after a successful over-bound commit — `<=`, never `==` \
         (A.1 pin 4: the bound is a maximum, not a target)"
    );
    assert_eq!(
        store.journal_len(),
        DEFAULT_BOUND,
        "the single-commit instance of I1"
    );
    assert_identities(&store, "g01");
    // §2.15 clause 1a pin 2's warning: the bare epoch() == journal_len() identity is the
    // NO-TRIM instance; on a trimmed store epoch() > journal_len() is correct.
    assert!(
        store.epoch() > store.journal_len() && store.retention_floor() > 0,
        "the trimmed store is the case §5.1 item 16's negative probe names"
    );

    // a second over-bound commit keeps the window capped, and the floor only rises (I6).
    let floor_before = store.retention_floor();
    wiki(&store, "second").await;
    assert!(
        store.retention_floor() >= floor_before,
        "I6: the floor never decreases across further commits"
    );
    assert!(
        store.journal_len() <= DEFAULT_BOUND,
        "I5 holds after every over-bound commit"
    );
    assert_identities(&store, "g01+2");
}

/// g02 — A.1 pin 3's clamp/instance markers · A.1 pin 4 (*a maximum, never a target*) ·
/// A.2's target formula · A.2 (iv) · A.3's O-7 (second half) and O-9.
///
/// A floor **already strictly above** `max(0, head − TRIM_MAX)` is conformant (a deeper trim
/// is permitted), and the next commit's trim is then a **no-op**: its target is not greater
/// than the current floor, so the floor and the journal do not move.
#[tokio::test]
async fn g02_a_deeper_floor_is_conformant_and_the_next_trim_is_a_no_op() {
    let dir = TempDir::new("g02");
    let store = open(dir.path());
    with_bound(&store, SMALL_BOUND);

    for i in 0..=SMALL_BOUND {
        wiki(&store, &format!("w{i}")).await;
    }
    assert_eq!(store.epoch(), SMALL_BOUND + 1);
    assert_eq!(
        store.retention_floor(),
        1,
        "the trim's target: max(0, head − TRIM_MAX)"
    );
    assert_eq!(store.journal_len(), SMALL_BOUND);

    // deeper than the bound's own term — O-9's floor seam, clamped to the head.
    let raised = store.retention_floor_advance(SMALL_BOUND);
    assert_eq!(
        raised, SMALL_BOUND,
        "O-9: the effective floor is returned, clamped to head"
    );
    assert_eq!(store.retention_floor(), SMALL_BOUND);
    assert_eq!(
        store.journal_len(),
        store.epoch() - store.retention_floor(),
        "a deeper floor still satisfies I2 (A.1 pin 4 permits it)"
    );
    assert!(
        store.retention_floor() >= store.epoch().saturating_sub(SMALL_BOUND),
        "I1's in-force polarity is `>=`: equality is CONFORMANT, a deeper trim is TOO"
    );

    // the next commit's target (head+1 − TRIM_MAX) is not greater than the current floor.
    let floor_before = store.retention_floor();
    let len_before = store.journal_len();
    wiki(&store, "after-deeper").await;
    assert_eq!(
        store.retention_floor(),
        floor_before,
        "A.2 (iv)/O-7: a trim whose target is not greater than the current floor is a NO-OP"
    );
    assert_eq!(store.journal_len(), len_before + 1);
    assert_identities(&store, "g02");
}

/// g03 — A.2 (iii)/(iv) *bounded work* + O-7's first half · §6.3 shape (a)'s under-bound
/// instance. An under-bound commit moves neither the floor nor the journal.
#[tokio::test]
async fn g03_an_under_bound_commit_runs_no_trim_and_moves_nothing() {
    let dir = TempDir::new("g03");
    let store = open(dir.path());
    with_bound(&store, SMALL_BOUND);

    wiki(&store, "w0").await;
    let floor = store.retention_floor();
    let len = store.journal_len();
    assert_eq!(
        floor, 0,
        "V-11: with everything inside the window the floor is 0"
    );
    assert_eq!(len, 1);

    wiki(&store, "w1").await;
    assert_eq!(
        store.retention_floor(),
        floor,
        "O-7: the observables did not move"
    );
    assert_eq!(store.journal_len(), len + 1);
    assert!(
        store.journal_len() <= SMALL_BOUND,
        "the window is at or below the bound in force, so the trim is a no-op"
    );
    assert_identities(&store, "g03");
}

/// g04 — A.3's O-8 **scope** pin: the seam sets the value for THAT STORE ONLY; the format
/// constant stays the default for every store the seam was not called on (A.1 pin 2/6).
/// The doc's own test: two durable stores in one process, the seam called on one.
#[tokio::test]
async fn g04_the_bound_seam_is_per_store_and_the_constant_stays_the_default_for_the_other() {
    let dir_seam = TempDir::new("g04-seam");
    let dir_plain = TempDir::new("g04-plain");
    let seamed = open(dir_seam.path());
    let plain = open(dir_plain.path());
    with_bound(&seamed, SMALL_BOUND);

    for i in 0..=SMALL_BOUND {
        let name = format!("w{i}");
        wiki(&seamed, &name).await;
        wiki(&plain, &name).await;
    }

    assert_eq!(
        seamed.epoch(),
        plain.epoch(),
        "both stores committed the same count"
    );
    assert_eq!(
        seamed.retention_floor(),
        1,
        "the seam-called store trims at its SUPPLIED bound"
    );
    assert_eq!(seamed.journal_len(), SMALL_BOUND);
    assert_eq!(
        plain.retention_floor(),
        0,
        "the seam-untouched store still uses the format constant — the seam is per-store, \
         never a process-global, never a static, never the constant itself (A.3's O-8)"
    );
    assert_eq!(
        plain.journal_len(),
        SMALL_BOUND + 1,
        "4 retained entries is nowhere near the default 256 bound, so no trim runs"
    );
    assert_identities(&plain, "g04-plain");
    assert_identities(&seamed, "g04-seamed");
}

// ---------------------------------------------------------------------------
// 2. the cursor consequences
// ---------------------------------------------------------------------------

/// g05 — §2.15 clause 3's governing predicate (`cursor <= floor` ⇒ REFUSED, with exactly
/// one carve-out) · §3.4 F-11 · §3.3 V-11 · A.3's O-3/O-4 · `P-SM-9/b`.
///
/// The refusal is a transport-level outcome: the classification is the pinned one and the
/// same discriminator is reachable as a pure function (`classify_cursor`).
#[tokio::test]
async fn g05_cursor_at_or_under_a_positive_floor_is_refused_and_zero_on_a_zero_floor_is_answered() {
    let dir = TempDir::new("g05");
    let store = open(dir.path());
    with_bound(&store, SMALL_BOUND);

    // O-4: the carve-out. `"0"` on a store whose floor is 0 is ANSWERED, never refused.
    assert_eq!(store.retention_floor(), 0);
    assert!(
        !is_refused(&store, "0"),
        "O-4/V-11: `\"0\"` when floor == 0 is ANSWERED (clause 3's single exclusion)"
    );
    assert_eq!(
        classify_cursor("0", 0),
        store.cursor_retention("0"),
        "A.3's O-3: the case observable is exactly classify_cursor(token, self.retention_floor())"
    );

    for i in 0..=SMALL_BOUND {
        wiki(&store, &format!("w{i}")).await;
    }
    let floor = store.retention_floor();
    assert!(
        floor > 0,
        "the production trim advanced a REAL floor (no seam drove the floor)"
    );

    assert!(
        is_refused(&store, &floor.to_string()),
        "O-3: a cursor AT the floor is REFUSED (the floor is the highest DISCARDED seq)"
    );
    assert!(
        is_refused(&store, &floor.saturating_sub(1).to_string()),
        "O-3: a cursor BELOW the floor is REFUSED"
    );
    assert!(
        matches!(
            classify_cursor(&floor.to_string(), floor),
            CursorRetention::Refused { .. }
        ),
        "the pure discriminator agrees at the boundary (both spellings are ONE predicate)"
    );
    assert!(
        is_refused(&store, "0"),
        "O-4: the SAME token on a trimmed store is REFUSED — it names a discarded seq"
    );
    assert!(
        !is_refused(&store, &(floor + 1).to_string()),
        "V-11: a cursor strictly inside the window (floor, head] is answered, not refused"
    );
    assert!(
        !is_refused(&store, &store.epoch().to_string()),
        "the head itself is inside the retained window"
    );
}

// ---------------------------------------------------------------------------
// 3. recovery: the filter, the high-water mark, the rewind
// ---------------------------------------------------------------------------

/// g06 — A.3's O-5 · §2.15 clause 1a pin 2's recovery-time filter marker (in force) ·
/// §3.3 V-12(ii) · I2/I6. `open` keeps only `seq > floor`, the floor is **restored from the
/// artifact** (not recomputed from the retained journal's length), and the refusal survives.
#[tokio::test]
async fn g06_recovery_keeps_only_seq_above_the_floor_and_restores_the_floor() {
    let dir = TempDir::new("g06");
    let floor_before;
    let head_before;
    {
        let store = open(dir.path());
        with_bound(&store, SMALL_BOUND);
        for i in 0..=SMALL_BOUND {
            wiki(&store, &format!("w{i}")).await;
        }
        assert!(
            store.retention_floor() > 0,
            "a non-no-op trim was observed (O-5's precondition)"
        );
        floor_before = store.retention_floor();
        head_before = store.epoch();
        assert_identities(&store, "g06-before");
    }

    let reopened = open(dir.path());
    assert!(
        reopened.retention_floor() >= floor_before,
        "O-5/I6: the floor is restored and never lowered — a raise at `open` is conformant"
    );
    assert_eq!(
        reopened.epoch(),
        head_before,
        "the filter and the re-derivation move no head (the artifact's persisted head)"
    );
    assert_eq!(
        reopened.journal_len(),
        reopened.epoch() - reopened.retention_floor(),
        "I2 across the restart — which is what the recovery-time filter + re-derivation keep true"
    );
    assert_window_is_contiguous(&reopened, "g06-after");
    assert!(
        is_refused(&reopened, &floor_before.to_string()),
        "O-5: the refusal of O-3 still classifies as Refused after the restart"
    );
    assert!(
        is_refused(&reopened, &reopened.retention_floor().to_string()),
        "the restored floor's own boundary value stays refused"
    );
}

/// g07 — A.3's O-6 · §2.15 clause 1a pin 3 (the floor is a persisted HIGH-WATER MARK) · I6.
///
/// Driver, pinned by O-6: the floor control set **strictly ahead**, followed by a re-open of
/// the same path ⇒ `floor(after) >= floor(before)` and the re-presented entries stay
/// contiguous. Per O-6 the `journal_len() == head − floor` assertion is NOT made from a
/// seam-only advance (the seam is not the trim).
#[tokio::test]
async fn g07_a_rewind_never_lowers_the_floor_and_the_window_stays_contiguous() {
    let dir = TempDir::new("g07");
    let floor_before;
    {
        let store = open(dir.path());
        wiki(&store, "w0").await;
        wiki(&store, "w1").await;
        let head = store.epoch();
        // the arg is clamped to the head, so the effective floor is the head itself.
        let effective = store.retention_floor_advance(head + 10);
        assert_eq!(
            effective, head,
            "O-9: the seam clamps to the head — the head is never trimmed"
        );
        floor_before = store.retention_floor();
        assert_eq!(floor_before, head);
    }

    let reopened = open(dir.path());
    assert!(
        reopened.retention_floor() >= floor_before,
        "O-6: floor(after) >= floor(before) — a rewinding recovery RAISES or HOLDS, never lowers"
    );
    assert!(
        reopened.retention_floor() >= reopened.epoch().saturating_sub(DEFAULT_BOUND),
        "the recovered floor still satisfies I1's `>=` against the bound in force"
    );
    assert!(
        reopened.journal_len() <= DEFAULT_BOUND,
        "I5 after the recovery filter (the re-derivation's bound term is the bound in force)"
    );
    assert_window_is_contiguous(&reopened, "g07");
    assert_eq!(
        reopened.change_cursor(),
        reopened.epoch().to_string(),
        "the wire cursor is the committed seq's decimal rendering — a rewind re-presents seq \
         values, it does not renumber them"
    );
    assert!(
        reopened.retention_floor() <= reopened.epoch(),
        "the floor is clamped to the head: the head is never trimmed away"
    );

    // The second, non-empty instance of the same rule: a rewind that leaves a retained
    // range above the floor. The re-presented `seq` values stay a REPEAT, never a gap:
    // the retained window is still contiguous and the cursor at the head is still answered.
    let dir2 = TempDir::new("g07-window");
    let floor_before2;
    let head2;
    {
        let store = open(dir2.path());
        with_bound(&store, SMALL_BOUND);
        wiki(&store, "w0").await;
        wiki(&store, "w1").await;
        head2 = store.epoch();
        let effective = store.retention_floor_advance(head2 - 1);
        assert_eq!(
            effective,
            head2 - 1,
            "O-9: the effective floor is exactly max(floor, min(f, head))"
        );
        floor_before2 = store.retention_floor();
    }
    let reopened2 = open(dir2.path());
    assert!(
        reopened2.retention_floor() >= floor_before2,
        "clause 1a pin 3: the floor of the reopened store is >= the floor of the process that \
         closed it — a recovery never rewinds the FLOOR"
    );
    assert_eq!(reopened2.epoch(), head2, "the rewind moves no head");
    assert_window_is_contiguous(&reopened2, "g07-window");
    let floor2 = reopened2.retention_floor();
    if reopened2.epoch() > floor2 {
        assert!(
            !is_refused(&reopened2, &reopened2.epoch().to_string()),
            "a re-presented seq above the floor is inside the window and is answered"
        );
        assert!(
            is_refused(&reopened2, &floor2.to_string()),
            "and the floor's own boundary value stays refused (the window is (floor, head])"
        );
    }
}

// ---------------------------------------------------------------------------
// 3b. no read path and no boot runs a trim
// ---------------------------------------------------------------------------

/// g15 — §2.15.A A.2 (ii) (*"a trim NEVER runs on a read path … never on a boot (`open` =
/// recover, never compact)"*) · §6.2 `P-SM-9/a`'s read purity (*"the status read appends no
/// journal entry and moves no counter … a read never changes the durability value"*).
///
/// (a) the boot half: a store whose window is inside the bound reopens with its floor, head
/// and retained length unchanged — `open` recovers, it does not compact. (b) the read half,
/// driven on the one instance where the window is legitimately OVER the bound (the failed
/// trim of clause 4A): a burst of reads moves no floor, no length, no counter, no snapshot
/// and no durability value — a trim that ran on a read path would advance the floor here.
#[tokio::test]
async fn g15_no_read_path_and_no_boot_trims_and_reads_move_nothing() {
    let boot_dir = TempDir::new("g15-boot");
    let (floor_before, head_before, len_before) = {
        let store = open(boot_dir.path());
        with_bound(&store, SMALL_BOUND);
        wiki(&store, "a").await;
        wiki(&store, "b").await;
        (store.retention_floor(), store.epoch(), store.journal_len())
    };
    let reopened = open(boot_dir.path());
    assert_eq!(
        reopened.retention_floor(),
        floor_before,
        "A.2 (ii): `open` = recover, never compact — the floor of an in-bound store is unmoved"
    );
    assert_eq!(reopened.epoch(), head_before);
    assert_eq!(
        reopened.journal_len(),
        len_before,
        "the boot did not shorten the retained journal (no trim on the boot path)"
    );

    let read_dir = TempDir::new("g15-read");
    let store = open(read_dir.path());
    with_bound(&store, SMALL_BOUND);
    for i in 0..SMALL_BOUND {
        wiki(&store, &format!("w{i}")).await;
    }
    arm_trim_write_failure(&store);
    store
        .create_wiki("crossing")
        .await
        .expect("clause 4A: the commit lands and its trim fails");
    let floor = store.retention_floor();
    let len = store.journal_len();
    let head = store.epoch();
    assert!(
        len > SMALL_BOUND,
        "the window is legitimately over the bound here (the failed trim)"
    );
    for _ in 0..8 {
        let status = store.get_engine_status().await;
        let _ = gnosis::wire::status::health(&status);
        let _ = store.cursor_retention(&floor.to_string());
        let _ = classify_cursor("1", floor);
        let _ = store.journal_entries_after(0);
        let _ = store.change_cursor();
        let before = store.vector_index();
        assert!(
            before.is_none() && store.vector_index().is_none(),
            "P-SM-9/a: a read does not install a vector index (there is no derived snapshot)"
        );
    }
    assert_eq!(
        store.retention_floor(),
        floor,
        "A.2 (ii): a trim NEVER runs on a read path (no status read, no cursor read)"
    );
    assert_eq!(
        store.journal_len(),
        len,
        "no read path discards or appends a journal entry"
    );
    assert_eq!(store.epoch(), head, "no read path moves the counter");
    assert_eq!(
        store.durability(),
        StoreDurability::Disabled,
        "P-SM-9/a: a read never CHANGES the durability value (it is the failed trim's \"disabled\")"
    );
}

// ---------------------------------------------------------------------------
// 4. the failed-trim instance (clause 4A) and the failed-commit instance
// ---------------------------------------------------------------------------

/// g08 — A.3's O-10 · §2.15.A's clause 4A (the authority for the failed-TRIM instance) ·
/// §3.4 F-6's round-2 marker · §5.4.A item 1.
///
/// The commit's own durable write SUCCEEDS and the trim's write then fails: the mutation is
/// **landed** (`Ok`), nothing is rolled back, the floor is UNMOVED, `journal_len()` still
/// equals `epoch() − floor` and may legitimately exceed the bound — **no `<= 256`
/// assertion belongs here** — and `durability` reads `"disabled"` (the trim's failure arm is
/// the commit's own arm).
#[tokio::test]
async fn g08_a_failed_trim_reports_the_commit_landed_with_the_floor_unmoved() {
    let dir = TempDir::new("g08");
    let store = open(dir.path());
    with_bound(&store, SMALL_BOUND);
    wiki(&store, "w0").await;
    wiki(&store, "w1").await;
    wiki(&store, "w2").await;
    assert_eq!(store.epoch(), SMALL_BOUND);
    assert_eq!(
        store.retention_floor(),
        0,
        "at the bound nothing has been trimmed yet"
    );
    assert_eq!(store.durability(), StoreDurability::Durable);

    arm_trim_write_failure(&store);
    let landed = store.create_wiki("crossing").await;

    let committed = landed.expect(
        "clause 4A: the commit's OWN durable write succeeded, so the mutation is LANDED \
         (`Ok`) — never Err(PersistenceUnavailable), never ConflictError, never a rollback",
    );
    assert_eq!(committed.name, "crossing");
    assert_eq!(
        store.epoch(),
        SMALL_BOUND + 1,
        "the entry was installed: the head advanced"
    );
    assert_eq!(
        store.committed_seq(),
        store.epoch(),
        "O-10(2): the token == epoch() at the read point — the trim moved the head nowhere"
    );
    assert_eq!(
        store.retention_floor(),
        0,
        "O-10(3): the floor is UNMOVED (the trim's write failed before any artifact write)"
    );
    assert_eq!(
        store.journal_len(),
        store.epoch() - store.retention_floor(),
        "O-10(3): journal_len() == epoch() − retention_floor() still holds"
    );
    assert!(
        store.journal_len() > SMALL_BOUND,
        "the window is legitimately OVER the bound here — a witness must NOT assert \
         journal_len() <= bound on a trim that did not run (O-2's scope, clause 4A)"
    );
    assert_eq!(
        store.durability(),
        StoreDurability::Disabled,
        "clause 4A(a): the trim's failure arm marks the handle unhealthy ⇒ \"disabled\""
    );
    assert_window_is_contiguous(&store, "g08");
}

/// g09 — A.3's O-10: the injection is **one-shot**, arming it twice is idempotent, and the
/// **retry** succeeds with a strictly greater token while its own production trim advances
/// the floor (clause 4A(b)/(e): the value is repaired to `"durable"` by the next successful
/// commit's own write).
#[tokio::test]
async fn g09_the_trim_failure_injection_is_one_shot_and_the_retry_advances_the_floor() {
    let dir = TempDir::new("g09");
    let store = open(dir.path());
    with_bound(&store, SMALL_BOUND);
    for i in 0..SMALL_BOUND {
        wiki(&store, &format!("w{i}")).await;
    }

    arm_trim_write_failure(&store);
    arm_trim_write_failure(&store); // idempotent: the second call arms no second failure
    let token_before;
    {
        let landed = store.create_wiki("crossing").await;
        landed.expect("clause 4A: the mutation is landed despite the failed trim");
        token_before = store.committed_seq();
        assert_eq!(
            store.retention_floor(),
            0,
            "the failed trim moved the floor nowhere"
        );
        assert_eq!(store.durability(), StoreDurability::Disabled);
    }

    // The retry — the same mutating call again, with NO second arming (O-10(5)).
    let retried = store
        .create_wiki("retry")
        .await
        .expect("O-10(5): the retry returns Ok — a retry that returned Err would be §2.14's case");
    assert_eq!(retried.name, "retry");
    assert!(
        store.committed_seq() > token_before,
        "O-10(5): the retry's token is STRICTLY GREATER than the failed trim's token"
    );
    assert!(
        store.retention_floor() > 0,
        "O-10(5): the retry's own PRODUCTION trim now runs and advances the floor — had the \
         injection still been armed, the floor would still be 0 (one-shot, consumed once)"
    );
    assert_eq!(
        store.retention_floor(),
        store.epoch().saturating_sub(SMALL_BOUND),
        "the retry's trim reached its full target in ONE commit (at most one trim per commit)"
    );
    assert_eq!(
        store.durability(),
        StoreDurability::Durable,
        "clause 4A(e): the next successful commit's own write repairs the value to \"durable\""
    );
    assert!(
        store.journal_len() <= SMALL_BOUND,
        "the bound is restored within the next commit"
    );
    assert_identities(&store, "g09");
}

/// g10 — §3.4 F-6 / §2.4.2 / §2.14 · §6.3's negative shape (c) · A.2 clause 4's own class.
///
/// An over-bound commit whose **own** durable write fails ⇒ `Err(PersistenceUnavailable)`
/// with `epoch()`, `journal_len()` and `retention_floor()` all UNCHANGED (the trim cannot be
/// reached, so it cannot move the floor), `durability` reading `"disabled"`, and a retry
/// that succeeds and is not `ConflictError` once the path is writable again.
/// The failure is driven at §6.4 item 8's ratified route (a read-only store directory).
#[cfg(unix)]
#[tokio::test]
async fn g10_a_failed_commit_write_is_the_persistence_unavailable_class() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDir::new("g10");
    let store = open(dir.path());
    with_bound(&store, SMALL_BOUND);
    for i in 0..SMALL_BOUND {
        wiki(&store, &format!("w{i}")).await;
    }
    let epoch_before = store.epoch();
    let len_before = store.journal_len();
    let floor_before = store.retention_floor();

    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o555))
        .expect("the temp store dir can be made read-only");
    // A read-only directory cannot stop a writer running as root; report rather than assert.
    let unwritable = std::fs::write(dir.path().join(".unwritable-probe"), b"x").is_err();
    if !unwritable {
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
        eprintln!("g10 SKIPPED: the test process can write into a 0o555 directory (root?)");
        return;
    }

    let failed = store.create_wiki("over-bound").await;
    assert!(
        matches!(failed, Err(StoreError::PersistenceUnavailable)),
        "F-6: the failed durable write surfaces as the dedicated §2.14 outcome"
    );
    let error = failed.unwrap_err();
    assert_eq!(error.wire_code(), "persistence_unavailable");
    assert_eq!(
        gnosis::server::server_status(&error),
        Some((503, "persistence_unavailable")),
        "§2.14/§11: the 22nd row is 503 \"persistence_unavailable\""
    );
    assert_eq!(
        store.epoch(),
        epoch_before,
        "§2.4.2: a failed commit moves NOTHING"
    );
    assert_eq!(store.journal_len(), len_before);
    assert_eq!(
        store.retention_floor(),
        floor_before,
        "A.2 clause 3: a failed commit cannot trigger a trim, so the floor cannot advance"
    );
    assert_eq!(store.durability(), StoreDurability::Disabled);
    assert_identities(&store, "g10");

    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o755))
        .expect("the temp store dir can be made writable again");
    let retried = store
        .create_wiki("retry")
        .await
        .expect("V-7/F-6: a retry once the path is writable again succeeds");
    assert_eq!(retried.name, "retry");
    assert!(
        store.epoch() > epoch_before,
        "the retry committed, and is not ConflictError (nothing had committed)"
    );
    assert_eq!(
        store.durability(),
        StoreDurability::Durable,
        "the successful write repairs the durability value"
    );
}

// ---------------------------------------------------------------------------
// 5. the negative half: closed configuration set, closed §11 map, no new route
// ---------------------------------------------------------------------------

/// g11 — §2.15.A A.1 pin 6 (the closed read set stays FIVE; **no sixth read, no new env
/// var**) · §8A.2 C-1/C-3/C-4 · §6.5 · `P-IM-23` (*"`LegacyStore::new()` is always in-memory for
/// EVERY ambient configuration"*).
///
/// The bound is format-internal: an ambient variable of the shape a refused sixth read would
/// have does not resize the window, and an explicit durable store ignores the ambient store
/// knob entirely. **§2.15.A does NOT name the refused spelling** of the env-supplied bound
/// (the alternative is named, its spelling is not), so two plausible spellings are probed;
/// the assertion is on the *effect*, never on a spelling.
#[tokio::test]
async fn g11_the_bound_is_not_a_configuration_read_and_ambient_knobs_are_inert() {
    let ambient_dir = TempDir::new("g11-ambient");
    let probe_dir = TempDir::new("g11-probe");
    let keys = [
        "GNOSIS_SERVER_STORE_PATH",
        "GNOSIS_SERVER_OLLAMA_URL",
        "GNOSIS_SERVER_OLLAMA_MODEL",
        "GNOSIS_SERVER_OLLAMA_TIMEOUT_MS",
        "GNOSIS_JOURNAL_RETENTION_MAX_ENTRIES",
        "GNOSIS_DURABLE_JOURNAL_RETENTION_MAX_ENTRIES",
        "GNOSIS_JOURNAL_RETENTION_BOUND",
    ];
    let saved: Vec<(&str, Option<std::ffi::OsString>)> =
        keys.iter().map(|k| (*k, std::env::var_os(k))).collect();

    let result = async {
        std::env::set_var("GNOSIS_SERVER_STORE_PATH", ambient_dir.path());
        std::env::set_var("GNOSIS_SERVER_OLLAMA_URL", "http://127.0.0.1:1");
        std::env::set_var("GNOSIS_SERVER_OLLAMA_MODEL", "m");
        std::env::set_var("GNOSIS_SERVER_OLLAMA_TIMEOUT_MS", "1");
        std::env::set_var("GNOSIS_JOURNAL_RETENTION_MAX_ENTRIES", "1");
        std::env::set_var("GNOSIS_DURABLE_JOURNAL_RETENTION_MAX_ENTRIES", "1");
        std::env::set_var("GNOSIS_JOURNAL_RETENTION_BOUND", "1");

        // P-IM-23: the in-memory constructor never consults configuration.
        assert_eq!(
            LegacyStore::new().durability(),
            StoreDurability::InMemory,
            "P-IM-23: LegacyStore::new() ⇒ \"in-memory\" for EVERY ambient configuration"
        );
        assert!(LegacyStore::new().durable_write_path().is_none());

        // An explicitly configured durable store ignores the ambient store knob too.
        let store = open(probe_dir.path());
        assert_eq!(store.durable_write_path(), Some(probe_dir.path()));
        for i in 0..=SMALL_BOUND {
            wiki(&store, &format!("w{i}")).await;
        }
        assert_eq!(
            store.retention_floor(),
            0,
            "A.1 pin 6: a bound-shaped env var does NOT resize the window — the bound is the \
             format's own constant (and a seam-untouched store trims only past 256)"
        );
        assert_eq!(store.journal_len(), SMALL_BOUND + 1);
        assert!(
            !ambient_dir.path().join("").exists()
                || std::fs::read_dir(ambient_dir.path()).unwrap().count() == 0,
            "the ambient store-path knob wrote nothing: the path is an explicit config input"
        );

        // ...and the bound's own supplier is the per-store seam, not the environment.
        let seam_dir = TempDir::new("g11-seam");
        let seamed = open(seam_dir.path());
        with_bound(&seamed, SMALL_BOUND);
        for i in 0..=SMALL_BOUND {
            wiki(&seamed, &format!("w{i}")).await;
        }
        assert_eq!(
            seamed.retention_floor(),
            1,
            "the seam, not any ambient value, supplied this store's bound"
        );
    }
    .await;

    for (key, value) in saved {
        match value {
            Some(v) => std::env::set_var(key, v),
            None => std::env::remove_var(key),
        }
    }
    result
}

/// g12 — §2.15.A A.4 items 2/3/4 · A.6's negative half · §2.11 · §8A.4 `G-9`'s landed
/// marker. The trim adds **no** row, **no** wire code, **no** route, **no** variant: the
/// refused cursor is a transport-level outcome, and the one §11 row the durability unit owns
/// is the failed-commit one.
#[tokio::test]
async fn g12_the_negative_half_no_new_row_code_route_or_variant() {
    let dir = TempDir::new("g12");
    let store = open(dir.path());
    wiki(&store, "w0").await;

    let codes: Vec<&str> = gnosis::wire::error::code_table()
        .iter()
        .map(|r| r.code)
        .collect();
    assert_eq!(
        codes.len(),
        22,
        "A.4 item 3: the §11 map stays at 22 rows — a trim reports NO new outcome"
    );
    assert_eq!(
        codes
            .iter()
            .filter(|c| **c == "persistence_unavailable")
            .count(),
        1,
        "exactly one row carries the failed-commit code"
    );
    assert!(
        !codes.contains(&"resync_required"),
        "A.4 item 3: the refused cursor reuses U4's LANDED transport code — it is NOT a §11 row"
    );
    assert!(
        gnosis::wire::error::from_wire("resync_required", None).is_none(),
        "A.4 item 3: from_wire(\"resync_required\", _) == None (not a StoreError)"
    );
    assert_eq!(
        gnosis::server::route_bijection().len(),
        22,
        "A.4 item 3/A.6: route_bijection() carries A2's 17 + 4 = 21 rows plus \
         U5-INDEX-AVAILABILITY's operator-repair row — this unit adds none"
    );

    // the refusal is a transport-level rendering, so it cannot be a StoreError here.
    assert_eq!(
        StoreError::PersistenceUnavailable.wire_code(),
        "persistence_unavailable"
    );
    assert_eq!(
        gnosis::server::server_status(&StoreError::PersistenceUnavailable),
        Some((503, "persistence_unavailable"))
    );

    // §2.11: `durability` lands on HealthReport ONLY; the six-flag set does not move.
    let status = store.get_engine_status().await;
    let report = serde_json::to_value(gnosis::wire::status::health(&status)).expect("serializes");
    let object = report.as_object().expect("an object");
    let subsystems = report["subsystems"]
        .as_object()
        .expect("a subsystems object");
    assert_eq!(subsystems.len(), 6, "the six-flag key set does NOT move");
    assert!(
        subsystems.values().all(|v| v.is_boolean()),
        "EngineSubsystems stays six bools"
    );
    assert!(
        object.contains_key("durability"),
        "HealthReport gains exactly the additive `durability` key"
    );
    assert_eq!(report["durability"], serde_json::json!("durable"));
    assert_eq!(
        object.len(),
        7,
        "§2.11: the six pinned keys + `durability` (V-8's key-set instance)"
    );
}

// ---------------------------------------------------------------------------
// 6. the no-loss rule: what a trim may discard, and what it may not
// ---------------------------------------------------------------------------

/// The pre-restart authoritative state of one store, element-wise (P-IM-20's own formula
/// compares `s2` against the *pre-drop* state, so the comparison is store-against-itself —
/// two independently committed stores legitimately differ in their commit timestamps).
/// (document id, revision, state, title, tags, author, created_at, updated_at)
type DocStateRecord = (
    String,
    u64,
    gnosis::store::DocState,
    String,
    Vec<String>,
    Option<String>,
    String,
    String,
);

struct StateSnapshot {
    live: Vec<DocStateRecord>,
    deleted: Vec<String>,
    doc_wiki: gnosis::store::WikiId,
    epoch: u64,
}

async fn build_state(store: &LegacyStore, bounded: bool) -> StateSnapshot {
    if bounded {
        with_bound(store, SMALL_BOUND);
    }
    for i in 0..=SMALL_BOUND + 1 {
        wiki(store, &format!("w{i}")).await;
    }
    let w = store
        .create_wiki("docs")
        .await
        .expect("a commit that also crosses the bound on the trimmed store");
    let mut created = Vec::new();
    for k in 0..2 {
        created.push(
            store
                .create_document(
                    &w.wiki_id,
                    gnosis::store::CreateDocumentRequest {
                        title: format!("t{k}"),
                        tags: Some(vec![format!("tag{k}")]),
                        author: Some("author".to_string()),
                    },
                )
                .await
                .expect("a durable document commit succeeds"),
        );
    }
    let published = store
        .publish_document(&created[0].document_id)
        .await
        .expect("the publish commits an authoritative state change");
    store
        .delete_document(&created[1].document_id)
        .await
        .expect("the delete commits");
    StateSnapshot {
        live: vec![(
            published.document_id.0.clone(),
            published.revision,
            published.state,
            published.title.clone(),
            published.tags.clone(),
            published.author.clone(),
            published.created_at.clone(),
            published.updated_at.clone(),
        )],
        deleted: vec![created[1].document_id.0.clone()],
        doc_wiki: w.wiki_id.clone(),
        epoch: store.epoch(),
    }
}

/// g13 — A.2's *"what it may discard"* bullet · I3 · `P-IM-20`'s retention-floor clause
/// (*"`open` on a store whose floor has advanced restores the SAME documents/`revision`s/
/// `epoch` as one whose floor is `0`"*) · §6.3's D-D2 shape (b), authoritative-state half.
///
/// A store trimmed past committed document/publish/delete changes restores EXACTLY the same
/// authoritative state as it held before the restart; the newest entry is never discarded;
/// nothing is lost but *"which committed entry carried this change"*.
#[tokio::test]
async fn g13_a_trim_discards_only_covered_log_and_no_authoritative_state() {
    let trimmed_dir = TempDir::new("g13-trimmed");
    let plain_dir = TempDir::new("g13-plain");

    let (snap_trimmed, snap_plain) = {
        let trimmed = open(trimmed_dir.path());
        let plain = open(plain_dir.path());
        let a = build_state(&trimmed, true).await;
        let b = build_state(&plain, false).await;
        assert!(
            trimmed.retention_floor() > 0,
            "the production trim ran on the bounded store while the state was being built"
        );
        assert_eq!(
            plain.retention_floor(),
            0,
            "the control store never trimmed"
        );
        assert!(
            trimmed.journal_len() <= SMALL_BOUND,
            "I5 at the moment the trim ran (the bound in force)"
        );
        assert_eq!(
            trimmed.epoch(),
            plain.epoch(),
            "both stores committed the same number of entries"
        );
        (a, b)
    };

    let restored_trimmed = open(trimmed_dir.path());
    assert!(
        restored_trimmed.retention_floor() > 0,
        "the trim survived the restart"
    );
    let restored_plain = open(plain_dir.path());
    assert_eq!(restored_plain.retention_floor(), 0);

    for (restored, snap, label) in [
        (&restored_trimmed, &snap_trimmed, "trimmed"),
        (&restored_plain, &snap_plain, "control"),
    ] {
        assert_eq!(
            restored.epoch(),
            snap.epoch,
            "P-IM-20 ({label}): epoch() equals the restored journal's highest seq"
        );
        for (i, (id, revision, state, title, tags, author, created, updated)) in
            snap.live.iter().enumerate()
        {
            let document_id = gnosis::store::DocumentId(id.clone());
            let doc = restored
                .get_document(&document_id)
                .await
                .expect("a document committed before the restart is still present");
            assert_eq!(
                &doc.revision, revision,
                "term {i}: revision is byte-identical"
            );
            assert_eq!(&doc.state, state, "term {i}: state is byte-identical");
            assert_eq!(&doc.title, title, "term {i}: title is byte-identical");
            assert_eq!(&doc.tags, tags, "term {i}: tags are byte-identical");
            assert_eq!(&doc.author, author, "term {i}: author is byte-identical");
            assert_eq!(
                &doc.created_at, created,
                "term {i}: created_at is byte-identical"
            );
            assert_eq!(
                &doc.updated_at, updated,
                "term {i}: updated_at is byte-identical"
            );
            assert_eq!(
                doc.state,
                gnosis::store::DocState::Published,
                "the publish that was committed before the trim is intact after it"
            );
        }
        for id in &snap.deleted {
            let document_id = gnosis::store::DocumentId(id.clone());
            assert!(
                restored.get_document(&document_id).await.is_err(),
                "a document deleted before the restart is still absent (absence restores as absence)"
            );
        }
        let list = restored
            .list_documents(
                &snap.doc_wiki,
                &gnosis::store::ListDocumentsFilter::default(),
            )
            .await
            .unwrap();
        assert_eq!(list.total, 1, "one live document, restored as one");
        assert!(
            restored.list_wikis().await.unwrap().len() as u64 == SMALL_BOUND + 3,
            "the wiki set is untouched by a trim"
        );
    }

    // the newest entry is never trimmed away, and the window is exactly (floor, head].
    let floor = restored_trimmed.retention_floor();
    let head = restored_trimmed.epoch();
    let seqs = retained_seqs(&restored_trimmed);
    assert!(
        seqs.contains(&head),
        "A.2: a trim NEVER discards the newest committed entry"
    );
    assert_eq!(
        seqs.first(),
        Some(&(floor + 1)),
        "the oldest retained entry is floor + 1"
    );
    assert!(
        seqs.iter().all(|s| *s > floor),
        "every retained entry has seq > floor; every discarded one had seq <= floor"
    );
    assert_identities(&restored_trimmed, "g13");
    assert!(
        restored_trimmed.journal_len() < restored_plain.journal_len(),
        "the trimmed store retains strictly fewer entries at the same head — what a trim \
         removes is exactly `which committed entry carried this change`"
    );
}

/// g14 — §6.3's D-D2 shape (b), the **derived** half · §2.15 clause 1a pin 4 ·
/// A.2's derived-cache clause (c), **rewritten by U2a for D-3**: a trim moves
/// `journal_len()`/`retention_floor()` and **never `epoch()`**; the derived cache
/// is retired, so the retained claim is that a trim leaves the **authoritative**
/// artifact as the only persisted state and the next boot rebuilds the vector
/// index **in memory** (`vector_index()` is `None` until the boot's own build) —
/// i.e. no trim-derived term (floor or journal length) can ever force or forbid a
/// rebuild, because there is no cache and no validation key to invalidate.
///
/// **Why two stores:** the sharpest reachable form of "no trim term is a cache
/// key" is a PAIR at the same `epoch()` whose floors differ (the trim's own
/// terms), since the production trim can only run inside a commit — a trim and the
/// head's advance are one event, so a single store cannot present "same epoch,
/// different floor" across a boot. LegacyStore A trims (bound supplied through A.3's
/// O-8), store B does not. Both reopens hold exactly one artifact
/// (`gnosis-store.json`), no `gnosis-derived.json`, and no loaded index. The
/// foreign-artifact probe below keeps the assertion non-vacuous: a
/// `gnosis-derived.json` planted beside the store is **never** read or validated.
#[tokio::test]
async fn g14_a_trim_never_leaves_a_derived_cache_to_invalidate() {
    let trimmed_dir = TempDir::new("g14-trimmed");
    let plain_dir = TempDir::new("g14-plain");
    let trimmed_config =
        StoreConfig::durable(trimmed_dir.path()).with_provider_identity("ollama", "blind-model");
    let plain_config =
        StoreConfig::durable(plain_dir.path()).with_provider_identity("ollama", "blind-model");
    let provider: Arc<dyn EmbeddingProvider> = Arc::new(StubProvider);

    for (config, bounded) in [(&trimmed_config, true), (&plain_config, false)] {
        let store = open_store(config).expect("fresh durable store");
        if bounded {
            with_bound(&store, SMALL_BOUND);
        }
        for i in 0..=SMALL_BOUND {
            wiki(&store, &format!("w{i}")).await;
        }
        // The boot's in-memory build — installed, never persisted.
        store.set_embedding_provider(provider.clone());
        let index = gnosis::build_vector_index(&store, &provider)
            .await
            .expect("the boot's build succeeds for the stub provider");
        store.install_vector_index(index);
        assert!(
            !config
                .durable_path()
                .expect("durable")
                .join("gnosis-derived.json")
                .exists(),
            "D-3: the boot's index build writes no derived artifact"
        );
    }

    let trimmed = open_store(&trimmed_config).expect("the trimmed path reopens");
    let plain = open_store(&plain_config).expect("the control path reopens");
    assert_eq!(
        trimmed.epoch(),
        plain.epoch(),
        "the two stores are at the same head — only the trim's own terms differ"
    );
    assert!(
        trimmed.retention_floor() > 0 && trimmed.retention_floor() > plain.retention_floor(),
        "store A trimmed on the commit path; store B never reached the bound"
    );
    assert_ne!(trimmed.journal_len(), plain.journal_len());

    let artifact_names = |dir: &Path| -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .expect("the store directory is readable")
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    };

    for (store, dir, label) in [
        (&trimmed, trimmed_dir.path(), "trimmed"),
        (&plain, plain_dir.path(), "control"),
    ] {
        assert_eq!(
            artifact_names(dir),
            vec!["gnosis-store.json".to_string()],
            "clause 1a pin 4 ({label}): a trim leaves the authoritative artifact as the \
             directory's ONLY persisted state — no derived cache exists to invalidate"
        );
        assert!(
            store.vector_index().is_none(),
            "({label}) D-3: a reopened store loads no index — the boot builds it in memory"
        );
    }

    // the negative control: a foreign `gnosis-derived.json` is never read. The
    // reopen still succeeds at the same head and still loads no index, so there is
    // no load/validate/rebuild decision left for a trim term to influence.
    let head_before = trimmed.epoch();
    std::fs::write(
        trimmed_dir.path().join("gnosis-derived.json"),
        b"GNOSIS-DERIVED\x001\n{}",
    )
    .expect("plant a foreign artifact");
    let probe = open_store(&trimmed_config).expect("a foreign file never refuses a boot");
    assert_eq!(
        probe.epoch(),
        head_before,
        "a foreign file never disturbs the authoritative state"
    );
    assert!(
        probe.vector_index().is_none(),
        "a foreign `gnosis-derived.json` is never loaded (there is no load step)"
    );
}

// ---------------------------------------------------------------------------
// 7. the in-memory instances (clause 1a pin 1, O-9's in-memory half, O-10's inertness)
// ---------------------------------------------------------------------------

/// g16 — §2.15 clause 1a **pin 1** (*"trimming is a DURABLE-ONLY operation, and an in-memory
/// store is never trimmed … its `epoch() == journal_len()` ALWAYS"*) · A.3's O-9 (the floor
/// seam's in-memory instance: *"on an in-memory store it trims nothing"*) · A.3's O-10
/// (*"on an in-memory store it is inert"*).
#[tokio::test]
async fn g16_an_in_memory_store_is_never_trimmed_and_both_seams_are_inert() {
    let store = LegacyStore::new();
    assert_eq!(store.durability(), StoreDurability::InMemory);
    assert_eq!(store.retention_floor(), 0);
    assert!(store.durable_write_path().is_none());

    for i in 0..8 {
        wiki(&store, &format!("w{i}")).await;
    }
    assert_eq!(store.epoch(), 8);
    assert_eq!(
        store.journal_len(),
        store.epoch(),
        "pin 1: an in-memory journal keeps every entry it ever appended — epoch() == journal_len()"
    );

    // even a bound far below the window cannot trim an in-memory journal (pin 1).
    with_bound(&store, 2);
    assert!(
        store.retention_floor() == 0,
        "pin 1: `LegacyStore::new()` has no journal bound, no checkpoint and no floor"
    );
    wiki(&store, "after-the-bound").await;
    assert_eq!(store.epoch(), 9);
    assert_eq!(
        store.journal_len(),
        store.epoch(),
        "the trim NEVER runs on an in-memory store, at any bound"
    );

    // O-10's inertness: there is no trim to fail, so nothing observable moves.
    arm_trim_write_failure(&store);
    wiki(&store, "after-the-arming").await;
    assert_eq!(
        store.durability(),
        StoreDurability::InMemory,
        "O-10: on an in-memory store the injection is inert and durability stays \"in-memory\""
    );
    assert_eq!(store.epoch(), 10);
    assert_eq!(store.journal_len(), store.epoch());

    // O-9's in-memory instance: the floor seam raises the floor and removes no entry.
    let effective = store.retention_floor_advance(3);
    assert_eq!(effective, 3);
    assert_eq!(store.retention_floor(), 3);
    assert_eq!(
        store.journal_len(),
        store.epoch(),
        "O-9: on an in-memory store the seam appends nothing and removes nothing"
    );
    assert!(
        is_refused(&store, "3"),
        "the seam-raised floor is still the boundary a cursor must exceed (clause 3)"
    );
    assert!(!is_refused(&store, "9"));
}
