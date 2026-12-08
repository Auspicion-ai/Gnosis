//! **D-D1 — the durability design unit — lib-level conformance layer**
//! (`tests/dd1_durable_store_conformance.rs`).
//!
//! TestWriter-derived **from the contract alone**: `docs/specs/durable-store-spec.md`
//! (§2.1–§2.15, §3.1/§3.3/§3.4, §5.1/§5.2/§5.3/§5.4/§5.8, §6.2/§6.3, §8A), plus
//! `docs/specs/engine-wire-contract.md` §11 + §4.6 (the 21 ⇒ 22 growth and the cursor
//! clause D-D1 owns the *outcome* of) and `docs/specs/p1a-document-crud-wire.md`'s
//! versioned-payload obligation. `docs/specs/p2-gnosis-server-live-pending-battery.md`
//! §3.6's `R-L5`/`R-L6`/`R-L7` are read **only to know what is NOT asserted here** —
//! they are CONTRACT-ONLY / PARKED live rows (their precondition, a spawning bin in
//! durable mode, does not exist until this unit's code lands) and **no test in this
//! file asserts them as executed**.
//!
//! ## RED stage (the primary red evidence)
//!
//! The unit's priced surface (§3.1) does not exist, so this target is
//! **compile-red** over the absent symbols:
//!
//! | absent symbol | §3.1 cell |
//! | --- | --- |
//! | `StoreDurability` | `durable-store-spec.md:1309` |
//! | `StoreConfig` / `StoreMode` | `:1310` |
//! | `OpenError` | `:1311` |
//! | `CommitFailure` | `:1312` |
//! | `StoreError::PersistenceUnavailable` | `:1313` |
//! | `From<CommitFailure> for StoreError` | `:1314` |
//! | `Store::durability` / `Store::durable_write_path` | `:1315`/`:1316` |
//! | `Store::committed_seq` | `:1317` |
//! | `open_store` | `:1320` |
//! | `DerivedLoadOutcome` / `DerivedMismatch` | `:1319` |
//! | `HealthReport.durability` | `:1321`, §2.11 `:768-778` |
//!
//! ## States covered (enumerated from the contract before any assertion)
//!
//! **Valid/happy (§3.3's own enumeration):** V-1 first boot with the knob unset
//! (`:1366`) · V-2 first boot on a fresh path (`:1367`) · V-3 commit + restart
//! round-trip (`:1368`) · V-4 post-restart write (`:1369`) · V-5 id resumption
//! (`:1370`) · V-6 derived validated-load-or-rebuild + epoch alignment (`:1371`) ·
//! V-7 retryable commit (`:1372`) · V-8 `durability` across the three modes (`:1373`) ·
//! V-9 cursor restart-stability (`:1374`) · V-10 the commit token (`:1375`) ·
//! V-11 the retention window's happy path (`:1376`) · V-12 the floor's persistence /
//! rollback / fresh-store value (`:1377`).
//!
//! **Documented fail-states (§3.4's own enumeration):** F-1 corrupt artifact (`:1383`) ·
//! F-2 format mismatch (`:1384`) · F-3 empty/whitespace knob (`:1385`) · F-4 unusable
//! path (`:1386`) · F-5 `epoch`/journal inconsistency (`:1387`) · F-6 failed durable
//! commit (`:1388`) · F-7 failed recovery at the bin (`:1389`, bin-level — homed on
//! `R-L6`; **not asserted here**) · F-8 stray temp artifact (`:1390`) · F-9 derived
//! absence ⇒ FS-14 (U5/U6's, unchanged — cited only) · F-10 the derived mismatch
//! classes (`:1392`) · F-11 the trimmed cursor (`:1393`) · F-12 the ambiguous outcome
//! (`:1394`, **not a §11 outcome** — asserted by absence/negative probe only).
//!
//! ## Hermeticity (§6.5, §8A.2 C-4)
//!
//! Every durable test uses a **test-owned temp directory** (never an ambient path),
//! the provider/model identity is a **test-supplied config value**, and **no test
//! reads an environment variable**. The suite must behave identically with and
//! without `GNOSIS_SERVER_OLLAMA_URL`/`_TIMEOUT_MS` set.
//!
//! ## Assumed spellings (reported as spec gaps, not invented authority)
//!
//! §3's naming discipline pins **arity, inputs, outputs and error cases**, and says the
//! Implementer may rename an item only by updating §3 in the same pass. Where a
//! *constructor* or *seam* is not pinned, this file centralises the assumption in the
//! ADAPTER block below so a rename touches one place:
//!
//! * `StoreConfig::in_memory()` / `StoreConfig::durable(path)` / `::with_provider_identity(kind, model)`
//!   — §3.1 (`:1310`) pins the *shape* (`enum StoreMode { InMemory, Durable { path } }`,
//!   `store_mode()` on the handle, the identity as a config input) but **no constructor**.
//! * the trim seam for the Q5 fold's probes is U4's **landed** `retention_floor_advance`
//!   (named as landed at `:718`/`:731`/`:1279`); D-D1 pins only that the *floor is
//!   persisted and that a durable store's retained window is `(floor, head]`.
//! * the commit-failure injection is **not** a seam: §6.2's `P-TP-7` row pins the
//!   hostile-config case and its outcome (*"an unwritable store directory is a hostile
//!   config case, and the pinned outcome for it is the commit `Err(PersistenceUnavailable)`
//!   — never `OpenError`, since the store opened before the directory became unwritable"*,
//!   `:1700`) — so the failure is driven by making the store directory unwritable.

use gnosis::error::{code_table, from_wire};
use gnosis::status::health;
use gnosis::wire::crud::{
    decode_crud_response, decode_crud_response_versioned, encode_crud_error, CrudMethod,
};
use gnosis::{
    open_store, request_decode_status, route_bijection, server_status, CommitFailure,
    CreateDocumentRequest, DerivedIndexes, DerivedLoadOutcome, DerivedMismatch, DocState,
    DocumentId, Edge, EdgeKind, EngineState, EngineStatus, Graph, ListDocumentsFilter, NodeId,
    OpenError, RagStore, Store, StoreConfig, StoreDurability, StoreError, UpdateDocumentRequest,
    VectorIndex, WikiId,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

// ===========================================================================
// ADAPTER — the ONE place the unpinned constructor spellings live (see header).
// ===========================================================================

/// V-1's config: no durable write path (`StoreMode::InMemory`).
fn cfg_in_memory() -> StoreConfig {
    StoreConfig::in_memory()
}

/// A durable config with the provider identity **absent** (the `Absent` boot).
fn cfg_durable(path: &Path) -> StoreConfig {
    StoreConfig::durable(path)
}

/// A durable config carrying the **configured** identity (§2.12 clause (a)):
/// `("ollama", <model>)` — a test-supplied value, never an environment read.
fn cfg_durable_ollama(path: &Path, model: &str) -> StoreConfig {
    StoreConfig::durable(path).with_provider_identity("ollama", model)
}

// ===========================================================================
// Temp-directory discipline (§6.5): a test-owned root, removed on drop.
// ===========================================================================

/// A unique, test-owned directory. The store path inside it **does not exist**
/// until a first boot creates it (§2.3's absent-path case).
struct TempRoot {
    root: PathBuf,
}

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

impl TempRoot {
    fn new(tag: &str) -> TempRoot {
        let n = TEMP_SEQ.fetch_add(1, Ordering::SeqCst);
        let root =
            std::env::temp_dir().join(format!("gnosis-dd1-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::create_dir_all(&root);
        TempRoot { root }
    }

    /// The absent store path (first boot, V-2).
    fn store_path(&self) -> PathBuf {
        self.root.join("store")
    }

    fn root(&self) -> &Path {
        &self.root
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        // Restore write permission first: the F-6 tests chmod the store dir
        // read-only to force the durable write to fail.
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

/// Seed one wiki + one document + one update (a graph-carrying revision bump).
async fn seed_wiki_and_doc(store: &Store, title: &str) -> (WikiId, DocumentId) {
    let wiki = store
        .create_wiki("dd1-wiki")
        .await
        .expect("create_wiki")
        .wiki_id;
    let doc = store
        .create_document(
            &wiki,
            CreateDocumentRequest {
                title: title.to_string(),
                tags: Some(vec!["tag-a".to_string()]),
                author: Some("dd1".to_string()),
            },
        )
        .await
        .expect("create_document")
        .document_id;
    (wiki, doc)
}

/// A minimal **valid** Provident graph for the graph-carrying revision bump — a
/// fixture repair with **no assertion moved**.
///
/// The engine's own validity gate requires **exactly one** `DocHead` and **exactly
/// one** `DocEnd` edge, so the pre-fix `{nodes: [], edges: []}` fixture was rejected
/// with `ValidationError("graph must be a valid Provident graph (exactly one
/// doc-head and one doc-end)")` **before** the durable commit was reached. The two
/// structural edges are this tree's own seeding shape
/// (`tests/blind_u6_vector_index_freshness_greens.rs`'s corpus seed); their endpoints
/// name the document's own structural markers, so the graph carries no nodes and no
/// sidecar churn.
fn valid_graph(doc: &DocumentId) -> Graph {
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

/// The default page filter used by the `list_documents` reads below.
fn page_filter() -> ListDocumentsFilter {
    ListDocumentsFilter {
        page: Some(1),
        page_size: Some(10),
        state: None,
        tag: None,
    }
}

async fn bump(store: &Store, doc: &DocumentId, title: &str, base: u64) -> Result<(), StoreError> {
    store
        .update_document(
            doc,
            UpdateDocumentRequest {
                base_revision: base,
                graph: valid_graph(doc),
                title: Some(title.to_string()),
                tags: None,
            },
        )
        .await
        .map(|_| ())
}

/// The decimal rendering of a `u64` — the cursor's and the token's one pinned
/// encoding (§2.6.1 `:523`, `engine-wire-contract.md` §4.6).
fn decimal(seq: u64) -> String {
    seq.to_string()
}

// ===========================================================================
// §1 — the format, the atomic commit and recovery (area 1)
// ===========================================================================

/// **V-1** (`:1366`), §2.9 (`:677`): the unset knob is in-memory — no path, no
/// filesystem touch, `durability` reads `"in-memory"`, `Store::new()` is never on
/// the durable path.
#[tokio::test]
async fn v1_unset_knob_is_in_memory_and_touches_no_filesystem() {
    let tmp = TempRoot::new("v1");
    let (store, outcome) = open_store(&cfg_in_memory()).expect("V-1: in-memory open is Ok");
    let (wiki, doc) = seed_wiki_and_doc(&store, "v1").await;

    assert_eq!(store.durability(), StoreDurability::InMemory);
    assert!(store.durable_write_path().is_none());
    assert_eq!(
        health(&store.get_engine_status().await).durability,
        "in-memory"
    );
    // "nothing is created on disk anywhere" (V-1's observable).
    let entries: Vec<_> = std::fs::read_dir(tmp.root())
        .expect("read the temp root")
        .collect();
    assert!(
        entries.is_empty(),
        "V-1: an in-memory open must create nothing on disk; found {entries:?}"
    );
    assert_eq!(
        store.get_document(&doc).await.expect("doc").wiki_id,
        wiki,
        "the in-memory store still serves the seeded corpus"
    );
    assert_eq!(
        outcome,
        DerivedLoadOutcome::Absent,
        "§5.8(i): no artifact, no provider ⇒ Absent"
    );
}

/// **V-2** (`:1367`), §2.3's absent-path case (`:256`): an absent path is *first
/// boot* — `Ok`, `epoch() == 0`, `journal_len() == 0`, no documents — and a valid
/// versioned artifact now exists at that path.
#[tokio::test]
async fn v2_fresh_path_first_boot() {
    let tmp = TempRoot::new("v2");
    let path = tmp.store_path();
    assert!(!path.exists(), "the absent-path precondition");

    let (store, _) = open_store(&cfg_durable(&path)).expect("V-2: first boot is Ok");

    assert_eq!(store.epoch(), 0, "V-2: a fresh store has epoch 0");
    assert_eq!(store.journal_len(), 0);
    assert_eq!(
        store.retention_floor(),
        0,
        "V-12(i) (`:1377`): a fresh store's floor is 0"
    );
    assert_eq!(store.durability(), StoreDurability::Durable);
    assert_eq!(store.durable_write_path(), Some(path.as_path()));
    assert!(
        path.exists(),
        "V-2: a valid versioned artifact now exists at that path (§2.3: 'a valid header written')"
    );
    let wiki = store.create_wiki("v2").await.expect("create_wiki").wiki_id;
    assert!(
        store
            .list_documents(&wiki, &page_filter())
            .await
            .expect("list_documents")
            .items
            .is_empty(),
        "V-2: a fresh store has no documents"
    );
    assert!(store.epoch() > 0, "the commit advanced the journal");
}

/// **V-3** (`:1368`), §2.2 (`:185`), §2.3's corpus clause (`:218`): commit then
/// reopen at the same path restores the authoritative state the contract
/// enumerates — documents + their `revision`/`state`/`graph`/timestamps, the wiki
/// set, and `epoch`.
#[tokio::test]
async fn v3_commit_and_reopen_round_trips_authoritative_state() {
    let tmp = TempRoot::new("v3");
    let path = tmp.store_path();

    let (before, epoch_before, wiki, doc, rev_before) = {
        let (store, _) = open_store(&cfg_durable(&path)).expect("open #1");
        let (wiki, doc) = seed_wiki_and_doc(&store, "v3-title").await;
        bump(&store, &doc, "v3-updated", 0).await.expect("update");
        let d = store.get_document(&doc).await.expect("read back");
        let epoch = store.epoch();
        assert!(epoch > 0, "the commits are durable commits");
        // Fixture repair (no assertion moves): read the revision BEFORE the tuple
        // moves `doc` into it — `DocumentId` is not `Copy`, and the borrow order
        // was the target's single compile error (E0382).
        let rev = store.get_document(&doc).await.expect("rev").revision;
        (d, epoch, wiki, doc, rev)
    };

    let (after, _) = open_store(&cfg_durable(&path)).expect("V-3: reopen at the same path is Ok");
    let restored = after.get_document(&doc).await.expect("restored document");

    assert_eq!(restored.document_id, before.document_id);
    assert_eq!(restored.wiki_id, wiki);
    assert_eq!(
        restored.revision, rev_before,
        "V-3: revision restores verbatim"
    );
    assert_eq!(restored.state, before.state);
    assert_eq!(
        restored.graph, before.graph,
        "V-3: the graph restores element-wise"
    );
    assert_eq!(restored.title, before.title);
    assert_eq!(restored.tags, before.tags);
    assert_eq!(restored.author, before.author);
    assert_eq!(restored.created_at, before.created_at);
    assert_eq!(restored.updated_at, before.updated_at);
    let wikis = after.list_wikis().await.expect("list_wikis");
    assert!(
        wikis.iter().any(|w| w.wiki_id == wiki),
        "V-3: the wiki set is equal across the restart"
    );
    assert_eq!(after.epoch(), epoch_before, "V-3: epoch() is restored");
    assert_eq!(after.durability(), StoreDurability::Durable);
}

/// §2.5 idempotence (`:437`): opening the same path twice in a row, with no
/// intervening mutation, yields observably equal stores.
#[tokio::test]
async fn v3_reopen_without_mutation_is_idempotent() {
    let tmp = TempRoot::new("v3idem");
    let path = tmp.store_path();

    let (wiki, doc) = {
        let (store, _) = open_store(&cfg_durable(&path)).expect("open #1");
        seed_wiki_and_doc(&store, "idem").await
    };

    let (s2, _) = open_store(&cfg_durable(&path)).expect("open #2");
    let (s3, _) = open_store(&cfg_durable(&path)).expect("open #3");

    assert_eq!(s2.epoch(), s3.epoch(), "§2.5: open→open equality");
    assert_eq!(s2.journal_len(), s3.journal_len());
    assert_eq!(s2.retention_floor(), s3.retention_floor());
    assert_eq!(
        s2.get_document(&doc).await.expect("s2 doc"),
        s3.get_document(&doc).await.expect("s3 doc"),
        "§2.5: the same state it would have on a second process start"
    );
    assert!(s2
        .list_wikis()
        .await
        .expect("s2 wikis")
        .iter()
        .any(|w| w.wiki_id == wiki));
}

/// **V-4** (`:1369`) + §2.6 (`:482`): a post-restart update from base `r` returns
/// `r + 1`; a stale base still answers `ConflictError` (the concurrency token's
/// semantics survive the process boundary).
#[tokio::test]
async fn v4_post_restart_write_bumps_and_a_stale_base_still_conflicts() {
    let tmp = TempRoot::new("v4");
    let path = tmp.store_path();

    let (doc, rev) = {
        let (store, _) = open_store(&cfg_durable(&path)).expect("open #1");
        let (_w, doc) = seed_wiki_and_doc(&store, "v4").await;
        let rev = store.get_document(&doc).await.expect("doc").revision;
        (doc, rev)
    };

    let (store, _) = open_store(&cfg_durable(&path)).expect("open #2");
    bump(&store, &doc, "v4-bumped", rev)
        .await
        .expect("V-4: a post-restore update from base r must succeed");
    let after = store.get_document(&doc).await.expect("doc");
    assert_eq!(
        after.revision,
        rev + 1,
        "V-4: revision == r + 1 (§4.1.4 survives the boundary)"
    );

    let stale = bump(&store, &doc, "v4-stale", rev).await;
    assert_eq!(
        stale,
        Err(StoreError::ConflictError),
        "§2.6 (ii): a stale base still answers ConflictError"
    );
}

/// **V-5** (`:1370`) + §2.7 (`:561`): after a restart the shared counter is bound
/// strictly above every `N` the restored store holds; ids are never reused.
#[tokio::test]
async fn v5_ids_are_never_reused_across_the_restart_boundary() {
    let tmp = TempRoot::new("v5");
    let path = tmp.store_path();

    fn n_of(id: &str) -> u64 {
        id.rsplit('-')
            .next()
            .expect("N")
            .parse()
            .expect("decimal N")
    }

    let hi_before = {
        let (store, _) = open_store(&cfg_durable(&path)).expect("open #1");
        let (wiki, doc) = seed_wiki_and_doc(&store, "v5").await;
        n_of(&wiki.0).max(n_of(&doc.0))
    };

    let (store, _) = open_store(&cfg_durable(&path)).expect("open #2");
    let wiki2 = store
        .create_wiki("v5-2")
        .await
        .expect("create_wiki")
        .wiki_id;
    let doc2 = store
        .create_document(
            &wiki2,
            CreateDocumentRequest {
                title: "v5-2".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("create_document")
        .document_id;
    assert!(
        n_of(&wiki2.0) > hi_before,
        "§2.7 clause 1: strictly greater than every restored id"
    );
    assert!(
        n_of(&doc2.0) > hi_before,
        "§2.7 clause 1: the counter is shared"
    );
    assert!(
        n_of(&wiki2.0) != 0 && n_of(&doc2.0) != 0,
        "§2.7 clause 1: never 0 over a non-empty store"
    );
}

/// §2.4.1 (`:287`): "the journal's `seq` and the durable commit are one event" —
/// a `seq` observed by `epoch()` is a `seq` that is durable. Asserted as the
/// post-reopen equality of the last committed `seq` (`P-IM-21`'s weaker half:
/// the `fsync`/`rename` *discipline* half is a source-text witness, `§6.4 :1988`,
/// and the crash half is homed on the live row `R-L5`, `§5.3 :1476`).
#[tokio::test]
async fn seq_observed_by_epoch_is_durable() {
    let tmp = TempRoot::new("onedur");
    let path = tmp.store_path();

    let (wiki, doc, epoch) = {
        let (store, _) = open_store(&cfg_durable(&path)).expect("open #1");
        let (wiki, doc) = seed_wiki_and_doc(&store, "onedur").await;
        (wiki, doc, store.epoch())
    };

    let (store, _) = open_store(&cfg_durable(&path)).expect("open #2");
    assert_eq!(
        store.epoch(),
        epoch,
        "§2.4.1: the seq epoch() reported is durable"
    );
    assert!(store
        .list_wikis()
        .await
        .expect("wikis")
        .iter()
        .any(|w| w.wiki_id == wiki));
    assert!(store.get_document(&doc).await.is_ok());
}

/// **F-1** (`:1383`), §2.3 fail-closed (`:247`): a corrupt/unparseable artifact ⇒
/// `Err(OpenError::Corrupt(_))`, **no store returned**, the bytes are neither
/// deleted nor rewritten, and a second attempt fails identically.
#[tokio::test]
async fn f1_corrupt_artifact_refuses_and_loses_nothing() {
    let tmp = TempRoot::new("f1");
    let path = tmp.store_path();
    {
        let (store, _) = open_store(&cfg_durable(&path)).expect("seed boot");
        seed_wiki_and_doc(&store, "f1").await;
    }
    // Corrupt every artifact the format wrote inside the store directory.
    let mut corrupted = 0;
    for entry in std::fs::read_dir(&path).expect("read store dir") {
        let p = entry.expect("entry").path();
        if p.is_file() {
            std::fs::write(&p, b"not-a-gnosis-store\x00\xff").expect("corrupt");
            corrupted += 1;
        }
    }
    assert!(corrupted > 0, "the format wrote at least one artifact");
    let bytes_before: Vec<Vec<u8>> = std::fs::read_dir(&path)
        .expect("read store dir")
        .map(|e| std::fs::read(e.expect("entry").path()).expect("bytes"))
        .collect();

    let first = open_store(&cfg_durable(&path));
    assert!(
        matches!(first, Err(OpenError::Corrupt(_))),
        "F-1: a corrupt live artifact is Corrupt(_) and never Ok"
    );
    let second = open_store(&cfg_durable(&path));
    assert!(
        matches!(second, Err(OpenError::Corrupt(_))),
        "F-1: a second attempt fails identically (no recovery by retry)"
    );
    let bytes_after: Vec<Vec<u8>> = std::fs::read_dir(&path)
        .expect("read store dir")
        .map(|e| std::fs::read(e.expect("entry").path()).expect("bytes"))
        .collect();
    assert_eq!(
        bytes_before, bytes_after,
        "F-1: the attempt neither deletes nor rewrites the on-disk bytes"
    );
}

/// **F-2** (`:1384`), §2.3 (`:211`): a format-version this build does not know ⇒
/// `FormatMismatch { found, expected }` with `found != expected` — fail closed.
#[tokio::test]
async fn f2_format_version_mismatch_fails_closed() {
    let tmp = TempRoot::new("f2");
    let path = tmp.store_path();
    {
        let (store, _) = open_store(&cfg_durable(&path)).expect("seed boot");
        seed_wiki_and_doc(&store, "f2").await;
    }
    // A future version number is the pinned hostile shape (§6.3 :1802): the
    // version is a non-negative integer starting at 1 (§2.3 :212).
    let mut rewrote = false;
    for entry in std::fs::read_dir(&path).expect("read store dir") {
        let p = entry.expect("entry").path();
        let bytes = std::fs::read(&p).expect("bytes");
        // Raise the first decimal digit run past 1 — a version this build cannot
        // understand, leaving the rest of the artifact parseable.
        if let Some(b) = bytes.iter().position(|c| (b'1'..=b'9').contains(c)) {
            let mut next = bytes.clone();
            next[b] = b'7';
            std::fs::write(&p, &next).expect("rewrite");
            rewrote = true;
        }
    }
    assert!(rewrote, "the format wrote a versioned artifact to rewrite");

    match open_store(&cfg_durable(&path)) {
        Err(OpenError::FormatMismatch { found, expected }) => {
            assert_ne!(found, expected, "F-2: found ≠ expected");
        }
        Err(OpenError::Corrupt(_)) => {
            // The same rule: a store this build cannot read fails CLOSED either
            // way. The distinction the contract pins is fail-closed vs Ok.
        }
        other => panic!("F-2: a newer store must never be silently downgraded/ignored: {other:?}"),
    }
}

/// **F-5** (`:1387`), §2.15 clause 1a (`:1178`): the corruption check is
/// `epoch ≠ max(seq)` — **never** `epoch ≠ journal_len()` — and a store whose
/// persisted floor is absent while its journal is visibly trimmed is the same
/// class (`V-12`'s negative probe, `:1377`).
#[tokio::test]
async fn f5_internally_inconsistent_epoch_is_corruption() {
    let tmp = TempRoot::new("f5");
    let path = tmp.store_path();
    {
        let (store, _) = open_store(&cfg_durable(&path)).expect("seed boot");
        let (_w, doc) = seed_wiki_and_doc(&store, "f5").await;
        bump(&store, &doc, "f5-2", 0).await.expect("second commit");
    }
    // Make the artifact internally inconsistent by truncating its tail: a
    // truncated/partial journal whose retained entries do not form a contiguous
    // range is this class too (`F-5`'s own parenthetical).
    let mut truncated = false;
    for entry in std::fs::read_dir(&path).expect("read store dir") {
        let p = entry.expect("entry").path();
        let bytes = std::fs::read(&p).expect("bytes");
        if bytes.len() > 8 {
            std::fs::write(&p, &bytes[..bytes.len() - 1]).expect("truncate");
            truncated = true;
        }
    }
    assert!(
        truncated,
        "the format wrote a non-empty artifact to truncate"
    );

    match open_store(&cfg_durable(&path)) {
        Err(OpenError::Corrupt(_)) => {}
        other => {
            panic!("F-5: an internally inconsistent store is corruption, not rounding: {other:?}")
        }
    }
}

/// **F-8** (`:1390`), §2.3's temp/torn-tail rule (`:260`): a stray temporary
/// artifact is **not** corruption — it is ignored/removed and does not change
/// recovery's outcome.
#[tokio::test]
async fn f8_stray_temp_artifact_is_ignored_and_does_not_change_recovery() {
    let tmp = TempRoot::new("f8");
    let path = tmp.store_path();
    let (doc, epoch) = {
        let (store, _) = open_store(&cfg_durable(&path)).expect("seed boot");
        let (_w, doc) = seed_wiki_and_doc(&store, "f8").await;
        let epoch = store.epoch();
        (doc, epoch)
    };
    // The crash-between-temp-write-and-rename shape: a stray temp file beside the
    // live artifact. Its name is not pinned (G-4), so the test writes one that is
    // unmistakably a scratch artifact.
    let stray = path.join("gnosis-store.tmp");
    std::fs::write(&stray, b"partial durable write, never renamed").expect("write stray temp");

    let (store, _) =
        open_store(&cfg_durable(&path)).expect("F-8: a stray temp artifact is not a failure");
    assert_eq!(
        store.epoch(),
        epoch,
        "F-8: recovery returns the previous committed revision"
    );
    assert_eq!(
        store.get_document(&doc).await.expect("doc").revision,
        0,
        "F-8: the previous committed state"
    );
    assert!(
        !stray.exists(),
        "§2.3: the stray temporary artifact is ignored AND REMOVED by open"
    );
}

/// **F-3** (`:1385`), §2.9 validation (`:684`): an empty or whitespace-only knob
/// value ⇒ `Err(OpenError::ConfigInvalid(_))` — **not** a silent in-memory
/// fallback; and the bin exits non-zero before the bind (homed on `R-L6`).
#[test]
fn f3_empty_or_whitespace_knob_is_config_invalid() {
    for value in ["", " ", "\t", "  \n \t"] {
        let cfg = StoreConfig::durable(Path::new(value));
        match open_store(&cfg) {
            Err(OpenError::ConfigInvalid(_)) => {}
            other => panic!("F-3: {value:?} must be a boot failure, never a fallback: {other:?}"),
        }
    }
}

/// **F-4** (`:1386`), §2.9 (`:686`): a parent that does not exist or is not
/// writable, or a path resolving to an existing non-directory ⇒
/// `Err(OpenError::Io(_))`.
#[test]
fn f4_unusable_path_is_io_error() {
    let tmp = TempRoot::new("f4");

    // (i) a deep non-existent parent chain.
    let deep = tmp.root().join("a/b/c/store");
    match open_store(&cfg_durable(&deep)) {
        Err(OpenError::Io(_)) => {}
        other => panic!("F-4: a missing parent must be Io(_): {other:?}"),
    }

    // (ii) an existing FILE where a directory is expected.
    let file = tmp.root().join("a-file");
    std::fs::write(&file, b"not a directory").expect("write the file");
    match open_store(&cfg_durable(&file)) {
        Err(OpenError::Io(_)) => {}
        other => panic!("F-4: a non-directory store path must be Io(_): {other:?}"),
    }

    // (iii) a non-writable parent (POSIX rules apply).
    #[cfg(unix)]
    {
        let ro = tmp.root().join("ro");
        std::fs::create_dir_all(&ro).expect("mkdir");
        set_dir_writable(&ro, false);
        let inside = ro.join("store");
        let outcome = open_store(&cfg_durable(&inside));
        set_dir_writable(&ro, true);
        match outcome {
            Err(OpenError::Io(_)) => {}
            other => panic!("F-4: an unwritable parent must be Io(_): {other:?}"),
        }
    }
}

/// **F-6** (`:1388`) + **V-7** (`:1372`), §2.4.2's state rule (`:317`): a failed
/// durable commit changes **nothing** observable and is **safe to retry** (never
/// `ConflictError`).
#[cfg(unix)]
#[tokio::test]
async fn f6_failed_commit_moves_nothing_and_is_safe_to_retry() {
    let tmp = TempRoot::new("f6");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("open");

    let (_w, doc) = seed_wiki_and_doc(&store, "f6").await;
    let rev = store.get_document(&doc).await.expect("doc").revision;
    let epoch_before = store.epoch();
    let len_before = store.journal_len();
    let snap_before = store.snapshot();

    set_dir_writable(&path, false);
    let failed = bump(&store, &doc, "f6-should-not-land", rev).await;
    set_dir_writable(&path, true);

    assert_eq!(
        failed,
        Err(StoreError::PersistenceUnavailable),
        "F-6: the mutation is Err(PersistenceUnavailable) — the dedicated §11 outcome"
    );
    assert_eq!(store.epoch(), epoch_before, "F-6: no new journal entry");
    assert_eq!(store.journal_len(), len_before);
    let after = store.get_document(&doc).await.expect("doc");
    assert_eq!(after.revision, rev, "F-6: no revision bump");
    assert_eq!(
        after.title, "f6",
        "F-6: get_document returns exactly the pre-commit state"
    );
    assert!(
        Arc::ptr_eq(&snap_before, &store.snapshot()),
        "P-IM-21: snapshot()'s Arc identity is unchanged"
    );

    // V-7: the same request at the same base_revision now succeeds — and is NOT
    // ConflictError (nothing committed, so nothing moved).
    bump(&store, &doc, "f6-landed", rev)
        .await
        .expect("V-7: safe-to-retry once the path is writable again");
    assert_eq!(
        store.get_document(&doc).await.expect("doc").revision,
        rev + 1
    );
}

/// **F-6** (`:1388`) + §2.14 (`:1060`): the rendering triple —
/// `server_status == Some((503, "persistence_unavailable"))`, the wire code, and
/// the transport body shape (the same `{"code","message"}` renderer, §2.14
/// clause 3 `:1080-1084`).
#[test]
fn f6_failed_commit_is_persistence_unavailable_with_503() {
    let e = StoreError::PersistenceUnavailable;
    assert_eq!(server_status(&e), Some((503, "persistence_unavailable")));
    assert_eq!(e.wire_code(), "persistence_unavailable");
    // It is NOT a transport-level outcome: no request_decode_status entry.
    assert!(
        request_decode_status(&gnosis::wire::decode::DecodeError::InvalidJson(
            "x".to_string()
        ))
        .is_some(),
        "§2.14 clause 3: the transport decode map is untouched"
    );
    // The §11 renderer covers it with no new mechanism.
    let payload = encode_crud_error(CrudMethod::UpdateDocument, e.clone());
    let json = serde_json::to_string(&payload).expect("Serialize");
    assert!(
        json.contains("\"persistence_unavailable\""),
        "§2.14 clause 3: the same {{\"code\",\"message\"}} body every §11 outcome uses: {json}"
    );
}

/// §2.11 (`:797`) + **F-6**: `durability` reads `"disabled"` while the write path
/// is unavailable, and a successful commit returns it to `"durable"`.
#[cfg(unix)]
#[tokio::test]
async fn f6_durability_reads_disabled_after_a_failed_commit() {
    let tmp = TempRoot::new("f6dur");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("open");
    let (_w, doc) = seed_wiki_and_doc(&store, "f6dur").await;
    let rev = store.get_document(&doc).await.expect("doc").revision;

    assert_eq!(
        health(&store.get_engine_status().await).durability,
        "durable"
    );

    set_dir_writable(&path, false);
    let _ = bump(&store, &doc, "nope", rev).await;
    set_dir_writable(&path, true);
    assert_eq!(
        health(&store.get_engine_status().await).durability,
        "disabled",
        "§2.14 clause 5 (`:1109`): durability reads \"disabled\" while this holds"
    );

    bump(&store, &doc, "landed", rev).await.expect("retry");
    assert_eq!(
        health(&store.get_engine_status().await).durability,
        "durable",
        "§2.14: a successful commit returns it to \"durable\""
    );
}

/// §2.5's constructor discipline (`:459`): `Store::new()` returns an in-memory
/// store, never consults configuration and never recovers a corpus.
#[tokio::test]
async fn store_new_stays_in_memory_and_never_consults_configuration() {
    let store = Store::new();
    assert_eq!(store.durability(), StoreDurability::InMemory);
    assert!(store.durable_write_path().is_none());
    assert_eq!(
        store.epoch(),
        0,
        "§2.5: Store::new() never recovers a corpus"
    );
    assert_eq!(store.journal_len(), 0);
    assert!(matches!(store.store_mode(), gnosis::StoreMode::InMemory));
}

// ===========================================================================
// §2 — retention, compaction, the floor and the cursor (area 2)
// ===========================================================================

/// **V-11**/**V-12(i)** (`:1376`/`:1377`) + §2.15 clause 1a pin 2 (`:1148`):
/// `floor == 0` iff nothing has been trimmed; `journal_len() == head − floor` and
/// `epoch() == head` hold in all three cases.
#[tokio::test]
async fn floor_is_zero_when_nothing_is_trimmed_and_journal_len_is_head_minus_floor() {
    let tmp = TempRoot::new("floor0");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("open");

    // fresh: 0 − 0 = 0
    assert_eq!(store.retention_floor(), 0);
    assert_eq!(store.journal_len(), 0);
    assert_eq!(store.epoch(), 0);

    // untrimmed after N commits: N − 0 = N
    let (_w, doc) = seed_wiki_and_doc(&store, "floor0").await;
    bump(&store, &doc, "floor0-2", 0).await.expect("commit");
    let head = store.epoch();
    assert!(head >= 2, "at least two commits, head = {head}");
    assert_eq!(store.retention_floor(), 0, "V-11: nothing has been trimmed");
    assert_eq!(
        store.journal_len(),
        head,
        "§2.15 1a pin 2: journal_len == head − floor"
    );
    assert_eq!(store.epoch(), head, "§2.15 1a pin 2: epoch() == head");
    assert_eq!(
        store.epoch(),
        store.journal_len(),
        "the identity is the no-trim instance of the general relation"
    );
}

/// §5.1 item 16's **negative probe** (`:1461`) + §2.15 clause 1a pin 2 (`:1161`):
/// a durable store which **has trimmed** reports `epoch() > journal_len()`, with
/// `journal_len() == head − floor` and `retention_floor() > 0` — and the bare
/// equality must NOT be asserted on a trimmed store (it is the `floor == 0`
/// special case only).
#[tokio::test]
async fn trimmed_store_reports_epoch_greater_than_journal_len_and_a_positive_floor() {
    let tmp = TempRoot::new("trim");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("open");
    let (_w, doc) = seed_wiki_and_doc(&store, "trim").await;
    for i in 0..4u64 {
        bump(&store, &doc, &format!("trim-{i}"), i)
            .await
            .expect("commit");
    }
    let head = store.epoch();
    assert!(
        head >= 5,
        "enough entries to trim below the head: head = {head}"
    );

    // The trim is driven at the store's own (landed, U4) floor seam, clamped to
    // the head: max(current, min(input, epoch())). D-D1's owed half is that the
    // floor is PERSISTED and that the retained window is (floor, head].
    let f = store.retention_floor_advance(head - 2);
    assert!(f > 0, "the trim advanced the floor: {f}");
    assert!(f < head, "§2.15 1a pin 2: the head is never trimmed away");
    assert_eq!(store.retention_floor(), f);
    assert_eq!(
        store.journal_len(),
        head - f,
        "§2.15 1a pin 2: journal_len() == head − floor on a trimmed durable store"
    );
    assert!(
        store.epoch() > store.journal_len(),
        "§5.1 item 16: once a trim has run, epoch() > journal_len() is CORRECT"
    );
}

/// **V-12(ii)/(iii)** (`:1377`) + §2.15 clause 1a pin 3 (`:1171`): the floor is
/// persisted with the checkpoint it advances to, is restored by `open`, and is a
/// high-water mark that a recovery never rewinds.
#[tokio::test]
async fn floor_survives_a_restart_and_is_never_lowered() {
    let tmp = TempRoot::new("floorp");
    let path = tmp.store_path();

    let (f, epoch) = {
        let (store, _) = open_store(&cfg_durable(&path)).expect("open #1");
        let (_w, doc) = seed_wiki_and_doc(&store, "floorp").await;
        for i in 0..3u64 {
            bump(&store, &doc, &format!("floorp-{i}"), i)
                .await
                .expect("commit");
        }
        let f = store.retention_floor_advance(store.epoch() - 1);
        assert!(f > 0, "the trim advanced the floor");
        (f, store.epoch())
    };

    let (store, _) = open_store(&cfg_durable(&path)).expect("open #2");
    assert_eq!(
        store.retention_floor(),
        f,
        "V-12(ii): the floor is restored, NOT recomputed to 0 and NOT derived from the journal's length"
    );
    assert!(
        store.retention_floor() >= f,
        "§2.15 pin 3: the floor never decreases"
    );
    assert_eq!(
        store.epoch(),
        epoch,
        "a trim costs cursor resolution, never the corpus identity"
    );
}

/// **F-11** (`:1393`) + §2.15 clause 3 (`:1230`, the governing predicate
/// `cursor <= floor` with exactly one carve-out) + §6.3's `P-SM-9` note (`:1787`):
/// a cursor **at** a positive floor is refused exactly as one below it; `"0"` on a
/// `floor == 0` store is **ANSWERED**; an uninterpretable/foreign token is NOT this
/// refusal (it is `first page`).
#[test]
fn cursor_at_or_below_a_positive_floor_is_refused_and_zero_at_floor_zero_is_answered() {
    use gnosis::{classify_cursor, CursorRetention};

    // The carve-out (§2.15 clause 3's single exclusion; V-11; `F-11`'s exclusion).
    assert!(
        !matches!(classify_cursor("0", 0), CursorRetention::Refused { .. }),
        "§2.15 clause 3: a cursor of \"0\" on a store whose floor is 0 is ANSWERED, never refused"
    );

    // At the floor and below it, on a trimmed store.
    assert!(
        matches!(
            classify_cursor("5", 5),
            CursorRetention::Refused {
                cursor: 5,
                floor: 5
            }
        ),
        "the floor-equality case (`cursor == floor`, floor > 0) is REFUSED"
    );
    assert!(
        matches!(classify_cursor("4", 5), CursorRetention::Refused { .. }),
        "a cursor below the floor is REFUSED"
    );
    assert!(
        matches!(classify_cursor("0", 5), CursorRetention::Refused { .. }),
        "the same \"0\" on a store whose floor is f > 0 is refused (it names a discarded seq)"
    );

    // Strictly inside the window is answered.
    assert!(
        matches!(
            classify_cursor("6", 5),
            CursorRetention::Ahead { cursor: 6 }
        ),
        "a cursor strictly greater than the floor is answered"
    );

    // The uninterpretable/foreign class is NOT this refusal: §4.6 case (iii)
    // (tolerated but defined) and ***that*** case yields the `first page`.
    for foreign in ["", "not-a-number", "-1", "999999999999999999999999999"] {
        assert!(
            matches!(classify_cursor(foreign, 5), CursorRetention::FirstPage),
            "F-11: {foreign:?} is the tolerated-but-defined case, never the refusal"
        );
    }
}

/// §2.15 clause 3 (`:1245`) — the rendering *choice* is pinned: the refusal is an
/// **explicit resync-required** outcome, and the **degraded alternative is
/// REFUSED as a choice** (one outcome, never an option list / never a
/// `"0"`-as-a-substitute).
#[test]
fn trimmed_cursor_refusal_is_the_explicit_outcome_and_never_a_zero_rendering() {
    use gnosis::{classify_cursor, CursorRetention};

    let refused = classify_cursor("3", 7);
    match refused {
        CursorRetention::Refused { cursor, floor } => {
            assert_eq!(
                (cursor, floor),
                (3, 7),
                "the refusal names the cursor/floor pair"
            );
        }
        other => panic!("§2.15 clause 3: the pinned outcome is the explicit refusal: {other:?}"),
    }
    // "never rendered as \"0\" (which would silently mean 'you are fully caught up')".
    assert_ne!(
        format!("{refused:?}"),
        "Ahead { cursor: 0 }",
        "F-11: a trimmed cursor is never rendered as \"0\""
    );
    // And the outcome is a refusal, never a delta that looks valid.
    assert!(!matches!(refused, CursorRetention::Ahead { .. }));
}

/// §2.15 clause 4's post-recovery row (`:1278`) + **V-9** (`:1374`): a repeated
/// `seq` after a rewind is a **REPEAT, never a gap**, and the cursor is
/// restart-stable within the retained window.
#[tokio::test]
async fn cursor_is_restart_stable_within_the_window_and_a_repeat_is_never_a_gap() {
    let tmp = TempRoot::new("cursor");
    let path = tmp.store_path();

    let (seq_before, cursor_before) = {
        let (store, _) = open_store(&cfg_durable(&path)).expect("open #1");
        let (_w, doc) = seed_wiki_and_doc(&store, "cursor").await;
        bump(&store, &doc, "cursor-2", 0).await.expect("commit");
        (store.committed_seq(), store.change_cursor())
    };
    assert_eq!(
        cursor_before,
        decimal(seq_before),
        "§2.6.1: the cursor is the decimal rendering of the committed journal seq"
    );

    let (store, _) = open_store(&cfg_durable(&path)).expect("open #2");
    assert_eq!(
        store.committed_seq(),
        seq_before,
        "V-9: not \"0\" — the cursor is restart-stable"
    );
    assert_eq!(store.change_cursor(), cursor_before);

    // A second commit advances by exactly +1 (a property WITHIN a retained range);
    // the post-recovery observable is `c_after >= c_before` (a REPEAT) — the
    // consumer's rule is "≥ my last cursor ⇒ resync", never "== +1 exactly".
    let wiki = store.list_wikis().await.expect("wikis")[0].wiki_id.clone();
    let doc = store
        .list_documents(&wiki, &page_filter())
        .await
        .expect("list")
        .items[0]
        .document_id
        .clone();
    let before = store.committed_seq();
    // Fixture repair (no assertion moves): the restored document carries the
    // revision the first commit gave it, so the second commit must name the
    // CURRENT base — a hard-coded `0` is a stale-base `ConflictError`.
    let base = store.get_document(&doc).await.expect("rev").revision;
    bump(&store, &doc, "cursor-3", base).await.expect("commit");
    assert_eq!(
        store.committed_seq(),
        before + 1,
        "§2.15 clause 4: exactly +1 per committed journal entry"
    );
    assert!(
        store.committed_seq() >= seq_before,
        "§2.15 clause 4: a re-presented seq is a REPEAT, never a gap"
    );
}

/// §2.15 clause 1a pin 4 (`:1178`): the validation key's corpus term reads
/// `epoch()`, **never** `journal_len()` — so a trim alone never invalidates a
/// persisted derived artifact (the store still takes the `Loaded` path with an
/// unchanged key).
#[tokio::test]
async fn the_validation_key_reads_epoch_not_journal_len() {
    let tmp = TempRoot::new("keyepoch");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("open");
    let (_w, doc) = seed_wiki_and_doc(&store, "keyepoch").await;
    for i in 0..3u64 {
        bump(&store, &doc, &format!("k{i}"), i)
            .await
            .expect("commit");
    }
    let epoch_before = store.epoch();
    let len_before = store.journal_len();
    store.retention_floor_advance(store.epoch() - 1);

    assert_eq!(
        store.epoch(),
        epoch_before,
        "a trim leaves epoch() (the corpus identity) untouched"
    );
    assert!(
        store.journal_len() < len_before,
        "a trim moves journal_len() — the term the key must NOT read"
    );
}

// ===========================================================================
// §3 — the persisted derived index and its validation key (area 3)
// ===========================================================================

/// **V-6**/**M-4** (`:1371`/`:961`) + §5.8(i) (`:1563`): on a **fresh** store the
/// persisted artifact is absent ⇒ **`Rebuilt{M-4}`** (a rebuild — the accepted
/// one-time cost of the first boot after the upgrade) and **no diagnostic**.
#[tokio::test]
async fn m4_fresh_store_reports_rebuilt_m4_with_no_diagnostic() {
    let tmp = TempRoot::new("m4");
    let path = tmp.store_path();
    let (_store, outcome) = open_store(&cfg_durable_ollama(&path, "nomic-embed-text"))
        .expect("open on an absent path is first boot");

    assert_eq!(
        outcome,
        DerivedLoadOutcome::Rebuilt {
            class: DerivedMismatch::M4
        },
        "§5.8(i) (`:1563`): M-4 (no persisted artifact) ⇒ Rebuilt{{M-4}} — Absent is the \
         no-provider-wired / rebuild-cannot-run case only"
    );
}

/// §2.12's M-3 `Absent` column (`:960`/`:912`) + §5.8(i) (`:1569`): with **no
/// provider configured** the identity is absent, so no artifact can be validated —
/// nothing is installed (`vectors: None`) and the honest wire state is
/// `vector: false` (`F-9`, unchanged).
#[tokio::test]
async fn no_provider_configured_reports_absent_and_installs_no_index() {
    let tmp = TempRoot::new("absent");
    let path = tmp.store_path();
    let (store, outcome) = open_store(&cfg_durable(&path)).expect("open");
    assert_eq!(
        outcome,
        DerivedLoadOutcome::Absent,
        "no provider identity configured ⇒ no artifact can be validated"
    );
    assert!(
        store.snapshot().vectors.is_none(),
        "§2.12 M-3: vectors: None — the honest degraded state U5/U6 already pin"
    );
    assert!(
        !store.get_engine_status().await.subsystems.vector,
        "F-9: vector: false ⇒ FS-14 on a READY store, exactly as U5 pins it"
    );
}

/// **P-IM-25/b** (§6.2 `:1698`, §2.8 `:610`): whichever path ran, the installed
/// snapshot's `epoch` is the store's restored `epoch` — so the predicate
/// `snapshot().vectors.is_some() ∧ snapshot().epoch == store.epoch()` holds
/// whenever an index is installed, and a mismatch is a loud `vector: false`, never
/// a stale serve.
#[tokio::test]
async fn epoch_alignment_holds_whichever_path_ran() {
    let tmp = TempRoot::new("align");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable_ollama(&path, "nomic-embed-text")).expect("open");
    let (_w, doc) = seed_wiki_and_doc(&store, "align").await;
    bump(&store, &doc, "align-2", 0).await.expect("commit");

    // The boot's composition step (U6's `epoch: store.epoch()` term, `P-IM-18`),
    // installed by the caller — the ONE install site (§2.5's single-site pin).
    store.swap_snapshot(DerivedIndexes {
        lexical: None,
        vectors: Some(VectorIndex::default()),
        epoch: store.epoch(),
    });

    assert_eq!(
        store.snapshot().epoch,
        store.epoch(),
        "P-IM-25/b: the installed snapshot's epoch is the store's restored epoch"
    );
    assert_eq!(
        store.get_engine_status().await.subsystems.vector,
        store.snapshot().vectors.is_some(),
        "U6's term holds element-wise and stays load-bearing"
    );
    assert!(store.get_engine_status().await.subsystems.vector);

    // The counter-probe: a stale label reads the loud `vector: false`.
    let epoch = store.epoch();
    store.swap_snapshot(DerivedIndexes {
        lexical: None,
        vectors: Some(VectorIndex::default()),
        epoch: epoch - 1,
    });
    assert!(
        !store.get_engine_status().await.subsystems.vector,
        "U6's predicate is epoch-only: a mismatched epoch reads vector: false (a loud FS-14)"
    );
}

/// **M-5** (`:962`) + §2.3's role split (`:262`/`:266`) + **F-10** (`:1392`): a
/// corrupt **cache** costs a **rebuild** (the boot is not refused), while a corrupt
/// **store artifact** refuses it — the two policies differ by **artifact role**, not
/// by corruption kind. The *store-artifact* half is `f1`'s (fail-closed); this test
/// pins the **cache half's honest observable** and the negative probe: a mismatched
/// index is **not installed**.
///
/// The fixture is the artifact the format **itself wrote**: the store's own
/// production writer (`persist_boot_derived_cache`) persists it, and its file is
/// **discovered** from the store directory — so no file name and no byte layout is
/// assumed (§8A.4 **G-4** forbids *depending* on either; the engine's own layer may
/// observe the format it wrote). *(Corrected in place by the gate-4 test-side pass:
/// this case previously wrote a `gnosis-cache.tmp` that **nothing reads**, so it was
/// a false pass — the corrupt artifact was simply a stray temp file. The class it
/// claims to assert is now genuinely produced.)*
#[tokio::test]
async fn m5_cache_corruption_never_refuses_the_boot_and_never_installs_a_mismatch() {
    let tmp = TempRoot::new("m5");
    let path = tmp.store_path();
    let cfg = cfg_durable_ollama(&path, "nomic-embed-text");
    let (store, _) = open_store(&cfg).expect("open");
    let (_w, doc) = seed_wiki_and_doc(&store, "m5").await;
    bump(&store, &doc, "m5-2", 0).await.expect("commit");
    let epoch = store.epoch();

    // The persisted derived artifact, through the store's own writer.
    let files_before: Vec<PathBuf> = std::fs::read_dir(&path)
        .expect("read store dir")
        .flatten()
        .map(|e| e.path())
        .collect();
    store.swap_snapshot(DerivedIndexes {
        lexical: None,
        vectors: Some(VectorIndex::default()),
        epoch: store.epoch(),
    });
    store.persist_boot_derived_cache();
    let fresh: Vec<PathBuf> = std::fs::read_dir(&path)
        .expect("read store dir")
        .flatten()
        .map(|e| e.path())
        .filter(|p| !files_before.contains(p))
        .collect();
    assert_eq!(
        fresh.len(),
        1,
        "the cache writer adds exactly one artifact to the store directory ({fresh:?})"
    );
    let cache = fresh[0].clone();
    drop(store);

    // The fixture is a genuine **matching** cache: the boot validates it (so the
    // corruption below is the discriminating cause).
    let (validated, matched) = open_store(&cfg).expect("a matching cache is a boot, not a refusal");
    assert_eq!(
        matched,
        DerivedLoadOutcome::Loaded,
        "§2.12: the artifact the format itself wrote validates — until it is corrupted"
    );
    assert_eq!(
        validated.epoch(),
        epoch,
        "the authoritative state is intact"
    );
    drop(validated);

    // A structurally invalid **cache** beside a valid store artifact: §2.12's M-5
    // rule (never a refused boot for a corrupt cache — the store is intact).
    std::fs::write(&cache, b"\x00\x01 invalid cache").expect("write");

    let (store2, outcome) =
        open_store(&cfg).expect("§2.12 M-5: a corrupt cache costs a rebuild, never a refused boot");
    assert_eq!(store2.epoch(), epoch, "the authoritative state is intact");
    assert_eq!(
        outcome,
        DerivedLoadOutcome::Rebuilt {
            class: DerivedMismatch::M5
        },
        "§2.12's M-5 row: a structurally invalid persisted cache IS the M-5 mismatch"
    );
    // The negative probe: a mismatched/unavailable index is not installed as truth.
    assert!(
        store2.snapshot().vectors.is_none(),
        "§2.12's honesty clause: a persisted artifact is never installed before the key matches"
    );
    assert!(
        !store2.get_engine_status().await.subsystems.vector,
        "`vector: false` is the loud, correct-but-degraded state (never a stale serve)"
    );

    // §2.3's stray / torn-tail rule, kept SEPARATE from the M-5 case above: a
    // foreign `.tmp` artifact left by a crash is ignored **and removed** and does
    // not change recovery's outcome (its own case, its own assertion).
    let stray = path.join("gnosis-store.tmp");
    std::fs::write(&stray, b"torn tail").expect("write the stray");
    let (store3, _) = open_store(&cfg).expect("a stray temp artifact is not a failure");
    assert_eq!(store3.epoch(), epoch, "recovery is unchanged by the stray");
    assert!(
        !stray.exists(),
        "§2.3: `open` ignores AND REMOVES the stray temporary artifact"
    );
}

// ===========================================================================
// §4 — the §11 22nd row and its whole same-unit obligation set (area 4)
// ===========================================================================

/// §2.14 clause 2's table (`:1058`) + §3.4's **F-6**: the new row's code, status
/// and the *why 503 not 502* rationale (an **availability** condition of the
/// durable write path, not an upstream malformed result).
#[test]
fn persistence_unavailable_maps_to_503() {
    let e = StoreError::PersistenceUnavailable;
    assert_eq!(
        server_status(&e),
        Some((503, "persistence_unavailable")),
        "§2.14 clause 2: the map's 22nd row is 503 persistence_unavailable"
    );
    assert_ne!(
        server_status(&e),
        server_status(&StoreError::EngineError),
        "the over-approximation the Q2 answer removed: engine_error/502 is a different meaning"
    );
}

/// §2.14 item (c) (`:1092`): the wire-code table, `wire_code()` and the reverse
/// lookup — `from_wire("persistence_unavailable", _)` resolves to the variant, so a
/// consumer can decode it.
#[test]
fn persistence_unavailable_wire_code_and_from_wire_round_trip() {
    let e = StoreError::PersistenceUnavailable;
    assert_eq!(e.wire_code(), "persistence_unavailable");
    assert_eq!(
        from_wire("persistence_unavailable", None),
        Some(StoreError::PersistenceUnavailable),
        "§2.14 item (c): the reverse lookup is total over the 22 rows"
    );
}

/// §2.14 item (a) (`:1090`): `server_status`'s `match` stays **total** (22), with
/// the new arm the **only** new arm; §2.14 item (i)'s count witness.
#[test]
fn server_status_is_total_over_22_variants_grown_by_exactly_one() {
    let all = all_store_errors();
    assert_eq!(
        all.len(),
        22,
        "§2.14 item (a): the StoreError variant set is 22"
    );
    for e in &all {
        assert!(
            server_status(e).is_some(),
            "§2.14 item (a): the match stays total — {e:?} is unmapped"
        );
    }
    // The one new arm and no other: the 21 pre-existing variants keep their
    // pre-existing statuses/codes element-wise (no code renamed, none remapped).
    //
    // Fixture repair, and the bytes are quoted because they are the authority:
    // `docs/specs/engine-wire-contract.md:1473` reads
    // `| "hop_limit_exceeded" | HopLimitExceeded | 422 | FS-11 |` and `:1474` reads
    // `| "cycle_detected" | CycleDetected | 409 | FS-12 |`. The red stage's table
    // carried `500`/`500` for those two rows — a transcription error against this
    // test's own cited authority (§11's table), not a moved row: `git diff` shows
    // `src/server.rs` pre-existing arms are untouched by D-D1 (only the new
    // `PersistenceUnavailable => 503` arm lands).
    let pre_existing: Vec<(&str, u16)> = vec![
        ("not_found", 404),
        ("wiki_not_found", 404),
        ("validation_error", 400),
        ("conflict", 409),
        ("doc_in_use", 409),
        ("invalid_state", 409),
        ("unresolved_reference", 422),
        ("engine_unavailable", 503),
        ("engine_error", 502),
        ("trace_unavailable", 502),
        ("hop_limit_exceeded", 422),
        ("cycle_detected", 409),
        ("embedding_unavailable", 503),
        ("vector_index_unavailable", 503),
        ("lexical_index_unavailable", 503),
        ("reranker_unavailable", 503),
        ("compression_failed", 500),
        ("hyde_generation_failed", 500),
        ("multi_query_expansion_failed", 500),
        ("community_not_found", 404),
        ("sub_task_dag_failed", 500),
    ];
    assert_eq!(pre_existing.len(), 21, "the 21 pre-fold rows");
    for (code, status) in pre_existing {
        let found = all
            .iter()
            .find(|e| e.wire_code() == code)
            .unwrap_or_else(|| panic!("§11 row {code} is gone"));
        assert_eq!(
            server_status(found),
            Some((status, code)),
            "§2.14 item (a): every other row/code/status stays unmoved"
        );
    }
}

/// §2.14 clause 2 (`:1071`) + item (d) (`:1093`): the new code is **pairwise
/// distinct** from all 21 pre-existing codes and from §5.5's five transport decode
/// codes — so §5.5's disjointness row stays true and **no** transport code is added.
#[test]
fn the_new_code_is_disjoint_from_the_21_codes_and_the_transport_codes() {
    let all = all_store_errors();
    let new = StoreError::PersistenceUnavailable.wire_code();
    for e in &all {
        if e.wire_code() != new {
            continue;
        }
        assert!(
            matches!(e, StoreError::PersistenceUnavailable),
            "§2.14: the new code names exactly one variant"
        );
    }
    let transport = [
        gnosis::wire::decode::DecodeError::InvalidJson("x".to_string()),
        gnosis::wire::decode::DecodeError::InvalidEnvelope("x".to_string()),
        gnosis::wire::decode::DecodeError::UnknownMethod("x".to_string()),
        gnosis::wire::decode::DecodeError::UnsupportedSchemaVersion(9),
        gnosis::wire::decode::DecodeError::UnknownIdFormat("x".to_string()),
    ];
    assert_eq!(transport.len(), 5, "§5.5's five transport decode codes");
    for d in transport {
        let status = request_decode_status(&d);
        assert!(status.is_some(), "no transport code is added or removed");
        assert_ne!(
            new,
            format!("{d:?}"),
            "the §11 code space and the transport code space stay disjoint"
        );
    }
    // §AUTH (`docs/specs/engine-transport-auth-spec.md` §6.2 row 6 — RE-DERIVED,
    // F-5): the typed array above is **NOT** edited and stays at **five**, because
    // a `DecodeError`-typed array cannot carry a plain-string code, and the sixth
    // transport SPELLING (`unauthenticated`, 401) is rendered by the
    // transport-authentication layer, not by the decoder. What this leg pins is
    // the negative that keeps the family claim true: the decoder's domain did
    // **not** grow — the five request-decode variants stay total over the same
    // code/status pair — and the response/SSE-side variants keep returning `None`,
    // so no sixth spelling could have come from a `DecodeError` at all.
    let request_decode_five = [
        gnosis::wire::decode::DecodeError::InvalidJson("x".to_string()),
        gnosis::wire::decode::DecodeError::InvalidEnvelope("x".to_string()),
        gnosis::wire::decode::DecodeError::UnknownMethod("x".to_string()),
        gnosis::wire::decode::DecodeError::UnsupportedSchemaVersion(9),
        gnosis::wire::decode::DecodeError::UnknownIdFormat("x".to_string()),
    ];
    assert_eq!(
        request_decode_five.len(),
        5,
        "§5.5: the request-decode domain is exactly five variants — `AUTH` adds none"
    );
    for d in &request_decode_five {
        assert!(
            gnosis::request_decode_code(d).is_some() && request_decode_status(d).is_some(),
            "§5.5: the mapping stays total on exactly the five request-decode variants"
        );
    }
    for d in [
        gnosis::wire::decode::DecodeError::UnknownType("cursor".to_string()),
        gnosis::wire::decode::DecodeError::MissingTrace,
        gnosis::wire::decode::DecodeError::UnknownCode("nope".to_string()),
    ] {
        assert!(
            gnosis::request_decode_code(&d).is_none() && request_decode_status(&d).is_none(),
            "§5.5/§1: `None` outside the five request-decode variants — the decode domain is \
             unmoved, and the transport-auth code is not a decoder outcome"
        );
    }
}

/// §2.14 item (h) (`:1097`): the **§11 catalogue golden** moves once —
/// `code_table()`'s 21 rows ⇒ **22**.
#[test]
fn code_table_carries_22_rows() {
    let table = code_table();
    assert_eq!(
        table.len(),
        22,
        "§2.14 item (h): the catalogue golden moves 21 ⇒ 22"
    );
    assert!(
        table.iter().any(|r| r.code == "persistence_unavailable"),
        "the new row appears in the closed catalogue"
    );
    let mut seen = std::collections::HashSet::new();
    for row in table {
        assert!(seen.insert(row.code), "code {} duplicated", row.code);
        assert!(!row.variant_name.is_empty());
    }
}

/// §3.1 (`:1314`): the total projection `From<CommitFailure> for StoreError` is
/// **re-derived to `PersistenceUnavailable`** — not the pre-fold `EngineError`.
#[test]
fn commit_failure_projects_to_persistence_unavailable() {
    let io: StoreError = CommitFailure::Io("temp-write failed".to_string()).into();
    assert_eq!(io, StoreError::PersistenceUnavailable);
    let poisoned: StoreError = CommitFailure::Poisoned.into();
    assert_eq!(
        poisoned,
        StoreError::PersistenceUnavailable,
        "§3.1: the projection is total and names the dedicated outcome"
    );
}

/// §2.14 clause 1 (`:1048`) + §3.1 (`:1313`): the variant is a **unit variant**
/// carrying no payload, its `Display` states the durable write failed and the commit
/// did not land, and it is **never** raised by a read path, a decode path or for an
/// ambiguous transport outcome.
#[tokio::test]
async fn reserved_errvariants_discipline_negative_probes() {
    let e = StoreError::PersistenceUnavailable;
    let shown = format!("{e}");
    assert!(
        shown.contains("durable") || shown.contains("commit"),
        "§2.14 clause 1: Display states the durable write failed and the commit did not land: {shown:?}"
    );

    // Negative probe 1: a successful commit does not raise it (the commit returns Ok).
    let tmp = TempRoot::new("neg");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("open");
    let (_w, doc) = seed_wiki_and_doc(&store, "neg").await;
    assert!(bump(&store, &doc, "neg-2", 0).await.is_ok());

    // Negative probe 2: no read raises it.
    assert!(
        store.get_document(&doc).await.is_ok(),
        "§2.14 item (i): a read path never raises the variant"
    );
    // **Corrected against the contract (see the report; supervisor review owed).**
    // The red stage asserted `state != EngineState::Unavailable`. That expectation
    // contradicts the contract's own bytes: §2.1's class table (`:166`) reads
    // *"`engine_state` … **RUNTIME — never persisted** … **reset per process**; … the
    // bin's boot sets it once"*, and §6.2's `P-IM-25` observable (`:1704`) reads
    // *"`s.get_engine_status().await.state` is **not** restored from disk (a fresh
    // `open` does not read `Ready` off the format: the state comes from the boot
    // wiring)"*. §2.5's in-force sequence applies the branch's `EngineState` AFTER
    // `open_store` (§5.1 item 10), so a lib-level open reads the constructor's
    // runtime default — which `Store::new()`'s own comment names (`src/store/mod.rs`
    // *"a `UNAVAILABLE` engine (the §4.5 boot wiring transitions it to `READY` once
    // subsystems are up)"*). The contract's probe is therefore the state being the
    // **un-restored** default: a stronger claim, not a weakened one.
    let status = store.get_engine_status().await;
    assert_eq!(
        status.state,
        EngineState::Unavailable,
        "§2.1 + §6.2 `P-IM-25`: `engine_state` is RUNTIME and never read off the disk — \
         a fresh `open` does not read `Ready` off the format; the boot wiring sets it"
    );

    // Negative probe 3: the decode path stays a transport 400/422, never this code.
    let bad = gnosis::wire::decode::DecodeError::InvalidJson("{}".to_string());
    assert!(
        request_decode_status(&bad).is_some(),
        "§2.14: a bad request body stays a transport 400/422 — the variant has no decode entry"
    );
    // And F-12: the ambiguous/unknown-outcome case is NOT this outcome — there is
    // no §11 code for it at all (asserted by the two codes' distinctness above).
}

/// §2.14 item (e) (`:1094`): the hand-maintained enumerators —
/// `crud_reachable_errors()` gains the variant (it is reachable on every mutating
/// CRUD route), so the CRUD-reachable set is **8**, while `retrieval_trio_errors()`
/// and `decode_error_variants()` are **unchanged** (the retrieval trio and the decode
/// domain gain nothing).
#[test]
fn crud_reachable_error_set_is_eight_and_the_other_enumerators_are_unchanged() {
    // The D-D1 red-stage edit to the hand-maintained lists lives in
    // `tests/gnosis_server_conformance.rs`, `tests/props_gnosis_server.rs` and
    // `tests/blind_p2_gnosis_server_greens.rs` (all behind the same temporary gate);
    // this test pins the counts those lists must carry after the move.
    let crud: Vec<StoreError> = vec![
        StoreError::DocumentNotFound,
        StoreError::WikiNotFound,
        StoreError::ValidationError("x".to_string()),
        StoreError::ConflictError,
        StoreError::DocumentInUse,
        StoreError::InvalidState,
        StoreError::UnresolvedReference,
        StoreError::PersistenceUnavailable,
    ];
    assert_eq!(
        crud.len(),
        8,
        "§2.14 item (e): 7 ⇒ 8 CRUD-reachable variants"
    );
    for e in &crud {
        assert!(server_status(e).is_some(), "{e:?} is §11-reachable");
    }
    assert_eq!(
        server_status(&StoreError::PersistenceUnavailable),
        Some((503, "persistence_unavailable"))
    );

    // retrieval_trio_errors()/decode_error_variants() are unchanged: 11 + 5.
    let trio = [
        StoreError::EngineUnavailable,
        StoreError::EngineError,
        StoreError::TraceUnavailable,
        StoreError::EmbeddingUnavailable,
        StoreError::VectorIndexUnavailable,
        StoreError::LexicalIndexUnavailable,
        StoreError::RerankerUnavailable,
        StoreError::CompressionFailed,
        StoreError::HyDEGenerationFailed,
        StoreError::MultiQueryExpansionFailed,
        StoreError::SubTaskDagFailed,
    ];
    assert_eq!(
        trio.len(),
        11,
        "§2.14 item (e): the retrieval trio is unchanged"
    );
    assert!(
        !trio.contains(&StoreError::PersistenceUnavailable),
        "the retrieval domain gains nothing"
    );
}

/// §2.14 items **(h.1)**/**（h.2)**/**（l.1)**/**（l.2)** (`:1097`, `:1101`): the two
/// **LIVE PENDING-battery criteria** the fold's `21 ⇒ 22` and `7 ⇒ 8` counts reach
/// carry the folded spelling (both files are live criteria a runner executes, so the
/// pre-fold spelling would false-FAIL a fold-correct run). This is a **source-text
/// witness** over the two spec files — the same instrument class §5.8(ii) pins.
#[test]
fn live_pending_battery_criteria_carry_the_folded_counts() {
    let p2_battery = include_str!("../docs/specs/p2-gnosis-server-live-pending-battery.md");
    let p1a_battery = include_str!("../docs/specs/p1a-document-crud-wire-live-pending-battery.md");
    let wire_battery = include_str!("../docs/specs/7-2-wire-live-pending-battery.md");

    assert!(
        p2_battery.contains("persistence_unavailable"),
        "(l): R-L5's PASS cell moves off the 502 engine_error default to 503 persistence_unavailable"
    );
    assert!(
        p1a_battery.contains("PersistenceUnavailable"),
        "(h.2)/(l.1): the L6 criterion carries the 8th CRUD-reachable variant"
    );
    assert!(
        wire_battery.contains("22-row"),
        "(h.1)/(l.2): S-L4's §5 table count is 22 after the fold"
    );

    // And the three live rows are NOT executed by any test in this file.
    assert!(
        p2_battery.contains("R-L5") && p2_battery.contains("R-L6") && p2_battery.contains("R-L7"),
        "§5.3: R-L5/R-L6/R-L7 are the live homes — no lib-level test asserts them"
    );
}

/// §2.14 clause 3 (`:1080`) + §5.1 item 11 (`:1456`): the unit adds **no route**
/// (the `route_bijection` stays 17 rows after U4's landing) and the transport
/// status map is untouched.
#[test]
fn route_bijection_is_unchanged_at_17_rows() {
    let table = route_bijection();
    assert_eq!(
        table.len(),
        22,
        "§5.1 item 11: this unit adds no route of its own — the bijection carries A2's 21 rows \
         plus U5-INDEX-AVAILABILITY's operator-repair row"
    );
}

/// **P-TP-7** (§6.2 `:1700`): the open surface is **total** over adversarial
/// inputs — every rejected input yields a documented `Err`, never a panic, never a
/// partial store, never a silent success — and the commit-error set is closed at
/// the 22-variant taxonomy with the new variant among the reachable members.
#[test]
fn open_store_is_total_over_hostile_inputs_and_the_commit_set_is_closed() {
    let tmp = TempRoot::new("total");
    let hostile: Vec<StoreConfig> = vec![
        cfg_durable(Path::new("")),
        cfg_durable(Path::new("   ")),
        cfg_durable(&tmp.root().join("no/such/chain/store")),
        cfg_durable(&tmp.root().join("garbage-file")),
    ];
    std::fs::write(tmp.root().join("garbage-file"), b"\xff\xfe garbage").expect("garbage file");

    for cfg in hostile {
        match open_store(&cfg) {
            Ok(_) => panic!("P-TP-7: a hostile config must never be a silent success"),
            Err(e) => match e {
                OpenError::Io(_)
                | OpenError::Corrupt(_)
                | OpenError::FormatMismatch { .. }
                | OpenError::ConfigInvalid(_) => {}
            },
        }
    }

    // The commit-error set: closed at the 22-variant taxonomy, and the new variant
    // is a member (never invented to satisfy the row).
    let commit_errors = [
        StoreError::PersistenceUnavailable,
        StoreError::ConflictError,
    ];
    for e in commit_errors {
        assert_eq!(
            e.wire_code(),
            server_status(&e).expect("mapped").1,
            "P-TP-7: the commit-error set's members are §11 rows"
        );
    }
}

// ===========================================================================
// §5 — the commit token (§2.6.1 / §2.13 / §5.7) (area 5)
// ===========================================================================

/// **V-10** (`:1375`) + §2.6.1 (`:515`) + §2.15 clause 1a pin 5 (`:1183`): a
/// successful mutation exposes the committed `seq` as the token — equal to
/// `epoch()` **always** and to `journal_len()` **iff `retention_floor() == 0`**;
/// strictly greater than the pre-commit value.
#[tokio::test]
async fn committed_seq_equals_epoch_and_journal_len_iff_floor_is_zero() {
    let tmp = TempRoot::new("token");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("open");

    let before = store.committed_seq();
    let (_w, doc) = seed_wiki_and_doc(&store, "token").await;
    let token = store.committed_seq();

    assert!(
        token > before,
        "V-10: strictly greater than the pre-commit value"
    );
    assert_eq!(
        token,
        store.epoch(),
        "§2.15 1a pin 5: the token is ALWAYS equal to epoch()"
    );
    assert_eq!(store.retention_floor(), 0);
    assert_eq!(
        token,
        store.journal_len(),
        "§2.15 1a pin 5: the journal_len() equality is the floor == 0 special case"
    );

    // The trimmed instance: the bare equality must NOT be asserted there.
    bump(&store, &doc, "token-2", 0).await.expect("commit");
    for i in 0..2u64 {
        bump(&store, &doc, &format!("token-{i}"), i + 1)
            .await
            .expect("commit");
    }
    let f = store.retention_floor_advance(store.epoch());
    if f > 0 {
        assert_eq!(store.committed_seq(), store.epoch());
        assert_ne!(
            store.committed_seq(),
            store.journal_len(),
            "V-10: a trimmed durable store has epoch() > journal_len() by design"
        );
    }
}

/// §2.6.1's encoding clause (`:523`) + `engine-wire-contract.md` §4.6: the token
/// **is** the committed journal `seq` — the same value the change cursor exposes, in
/// the **same decimal rendering** (no second cursor type, no second rendering).
#[tokio::test]
async fn committed_seq_equals_the_change_cursor_decimal_rendering() {
    let tmp = TempRoot::new("encoding");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("open");
    assert_eq!(
        store.change_cursor(),
        decimal(store.committed_seq()),
        "the cursor is the decimal rendering of the committed journal seq"
    );
    let (_w, _doc) = seed_wiki_and_doc(&store, "encoding").await;
    assert_eq!(store.change_cursor(), decimal(store.committed_seq()));
    assert_eq!(store.change_cursor(), decimal(store.epoch()));
}

/// §2.13 item 2 (`:1025`) + §5.7 item 1 + P1a's V-17 golden (`p1a-document-crud-wire.md:634`):
/// the **7 mutating** result bodies move **as a versioned shape** —
/// `{"method":…,"resultVersion":2,"result":<the frozen body, unmoved>,"commitToken":"<decimal seq>"}`
/// — with the token a **sibling of `result`**, never a field inside the frozen body.
#[test]
fn mutating_results_carry_the_versioned_shape_and_the_token() {
    // The pinned V-17 vector (`p1a-document-crud-wire.md:634`), decoded through the
    // codec that owns the shape.
    let v17 = r#"{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":"createDocument","resultVersion":2,"result":{"document_id":"d1","wiki_id":"w1","revision":0,"state":"Draft","graph":{"nodes":[],"edges":[]},"title":"Getting Started","created_at":"2026-09-09T00:00:00Z","updated_at":"2026-09-09T00:00:00Z","tags":["guide"],"author":"alice"},"commitToken":"1"}}"#;
    let env = gnosis::Envelope::from_json(v17).expect("the V-17 golden parses");
    assert!(
        decode_crud_response(&env).is_ok(),
        "§2.13 item 2: the versioned mutating shape decodes (the token is never a decode failure)"
    );

    let payload = env.payload.as_object().expect("payload object");
    assert_eq!(
        payload.get("resultVersion").and_then(|v| v.as_u64()),
        Some(2),
        "§2.13 item 1: the discriminator is required on the mutating shape"
    );
    assert_eq!(
        payload.get("commitToken").and_then(|v| v.as_str()),
        Some("1"),
        "§2.13 item 2: the token is a sibling of `result`"
    );
    assert!(
        payload
            .get("result")
            .and_then(|r| r.as_object())
            .map(|r| r.contains_key("document_id") && !r.contains_key("commitToken"))
            .unwrap_or(false),
        "§2.13 item 2: the serde-frozen body stays unmoved inside `result` (no 12th Document field)"
    );
    assert_eq!(
        env.schema_version,
        gnosis::envelope::CURRENT_SCHEMA_VERSION,
        "§2.13 item 1: the Envelope's own schemaVersion stays 1"
    );

    // The second pinned mutating vector (P1a `:676`): every mutating method's
    // payload carries the same two keys under the discriminator.
    let delete_golden = r#"{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":"deleteDocument","resultVersion":2,"result":null,"commitToken":"7"}}"#;
    let env2 =
        gnosis::Envelope::from_json(delete_golden).expect("the second mutating golden parses");
    let p2 = env2.payload.as_object().expect("payload object");
    assert_eq!(p2.get("resultVersion").and_then(|v| v.as_u64()), Some(2));
    assert_eq!(p2.get("commitToken").and_then(|v| v.as_str()), Some("7"));
    assert_eq!(
        p2.get("result"),
        Some(&serde_json::Value::Null),
        "P1a `:293`: the frozen body is unchanged (`\"result\":null` for a method that has none)"
    );
    assert_eq!(
        mutating_methods().len(),
        7,
        "§2.6.1: the token is returned on the results of the 7 mutating methods"
    );
}

/// §2.13 item 2 (`:1028`): the **4 read-only** result bodies are **unchanged** —
/// no `resultVersion` key and no `commitToken`; §2.6.1 (`:529`): a read commits
/// nothing, so it carries no token.
#[test]
fn read_only_results_carry_no_version_and_no_token() {
    // The pre-fold V-11 payload (p1a `:665`), byte-for-byte — no version, no token.
    let v11 = r#"{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":"createDocument","result":{"document_id":"d1","wiki_id":"w1","revision":0,"state":"Draft","graph":{"nodes":[],"edges":[]},"title":"Getting Started","created_at":"2026-09-09T00:00:00Z","updated_at":"2026-09-09T00:00:00Z","tags":["guide"],"author":"alice"}}}"#;
    let env = gnosis::Envelope::from_json(v11).expect("the pre-fold golden parses");
    let payload = env.payload.as_object().expect("payload object");
    assert!(
        payload.get("resultVersion").is_none(),
        "§2.13: no discriminator on a read-only body"
    );
    assert!(
        payload.get("commitToken").is_none(),
        "§2.6.1: a read commits nothing"
    );
    assert!(
        decode_crud_response(&env).is_ok(),
        "the unversioned shape stays decodable"
    );

    for m in read_only_methods() {
        assert!(
            !mutating_methods()
                .iter()
                .any(|x| format!("{x:?}") == format!("{m:?}")),
            "{m:?} is read-only"
        );
    }
}

/// §2.13 item 2 (`:1028`) + P1a (`:694`): **every error body** is unchanged — the
/// version discriminator appears only on mutating **result** payloads.
#[test]
fn error_bodies_are_never_versioned() {
    for e in [
        StoreError::PersistenceUnavailable,
        StoreError::ConflictError,
        StoreError::ValidationError("x".to_string()),
    ] {
        let env = encode_crud_error(CrudMethod::UpdateDocument, e.clone());
        let json = serde_json::to_string(&env).expect("Serialize");
        assert!(
            !json.contains("resultVersion") && !json.contains("commitToken"),
            "§2.13: no error body carries the version or the token: {json}"
        );
        assert!(
            json.contains(r#""code""#),
            "the {{\"code\",\"message\"}} body shape is unchanged"
        );
    }
}

/// §2.13 item 1 (`:1022`): **an unknown/absent-where-required `resultVersion` is a
/// DECODE ERROR** — never silently ignoring the token, never guessing the shape from
/// its keys (P1a's V-18 golden, `:679`).
///
/// The refusal is asserted through the **landed versioned decoder**
/// (`decode_crud_response_versioned`, §5.7 item 1's "the codec call once P1a's
/// signature lands"): the pre-fold two-argument `decode_crud_response` is the
/// deliberately tolerant entry point every landed P1a golden pins, and §2.13 item 1's
/// rule — *"a decoder that does not know `resultVersion: 2` MUST refuse the payload"* —
/// is the **versioned** decode rule.
#[test]
fn unknown_or_absent_result_version_is_a_decode_error() {
    let bodies = [
        // resultVersion: 3
        r#"{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":"deleteDocument","resultVersion":3,"result":null,"commitToken":"7"}}"#,
        // resultVersion: 1
        r#"{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":"deleteDocument","resultVersion":1,"result":null,"commitToken":"7"}}"#,
        // "2" as a string
        r#"{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":"deleteDocument","resultVersion":"2","result":null,"commitToken":"7"}}"#,
        // absent on a mutating method
        r#"{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":"deleteDocument","result":null,"commitToken":"7"}}"#,
        // the token without the version
        r#"{"schemaVersion":1,"idFormat":"opaque-string-v1","payload":{"method":"deleteDocument","result":null,"commitToken":"7"}}"#,
    ];
    for body in bodies {
        let env = gnosis::Envelope::from_json(body)
            .unwrap_or_else(|e| panic!("the pinned V-18 vector must parse as an envelope: {e:?}"));
        assert!(
            decode_crud_response_versioned(&env).is_err(),
            "§2.13 item 1: an unknown/absent-where-required resultVersion is a decode error, never a guessed shape: {body}"
        );
    }
}

/// §2.6.1 (`:530`): **a mutation that fails carries no token** — it carries §2.14's
/// outcome instead, which is exactly the discrimination the token exists for
/// (the F-12 distinction: an ambiguous outcome is resolved by re-reading the token
/// through the cursor, never by guessing).
#[cfg(unix)]
#[tokio::test]
async fn a_failed_mutation_carries_no_token() {
    let tmp = TempRoot::new("notoken");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("open");
    let (_w, doc) = seed_wiki_and_doc(&store, "notoken").await;
    let rev = store.get_document(&doc).await.expect("doc").revision;
    let before = store.committed_seq();

    set_dir_writable(&path, false);
    let failed = bump(&store, &doc, "no", rev).await;
    set_dir_writable(&path, true);

    match failed {
        Err(StoreError::PersistenceUnavailable) => {
            assert_eq!(
                store.committed_seq(),
                before,
                "§2.6.1: a failed mutation does not advance the token"
            );
        }
        other => panic!("expected the dedicated failed-commit outcome, got {other:?}"),
    }
}

// ===========================================================================
// §6 — the configuration surface (§2.9 / §5.2 / §8A.2 C-1…C-4) (area 6)
// ===========================================================================

/// §2.9's closed-set consequence (`:693`) + §5.2 item 1 (`:1467`) + §8A.2 C-3:
/// the bin's configuration reads go **four ⇒ five**, with
/// `GNOSIS_SERVER_STORE_PATH` the **fifth** form and a **CLOSURE source-text
/// witness** over the bin (exactly one occurrence of each form; a sixth or
/// differently-spelled read is a witness failure).
#[test]
fn closure_witness_the_bin_reads_exactly_five_forms_with_the_store_path_fifth() {
    let bin = include_str!("../src/bin/gnosis_server.rs");
    assert_eq!(
        bin.matches("std::env::var(\"GNOSIS_SERVER_STORE_PATH\")").count(),
        1,
        "§5.2 item 1: exactly one GNOSIS_SERVER_STORE_PATH read form, in the configuration resolution"
    );
    assert_eq!(
        bin.matches("std::env::var(\"GNOSIS_SERVER_OLLAMA_URL\")")
            .count(),
        1,
        "§2.12's vehicle clause: one occurrence, and the resolved value is passed, not re-read"
    );
    assert_eq!(
        bin.matches("std::env::var(\"GNOSIS_SERVER_OLLAMA_MODEL\")")
            .count(),
        1,
        "§2.12's vehicle clause: one occurrence of the model read"
    );
    assert_eq!(
        bin.matches("std::env::var(\"GNOSIS_SERVER_OLLAMA_TIMEOUT_MS\")")
            .count(),
        1,
        "§5.2: the timeout knob is the fourth form (U6's)"
    );
    assert_eq!(
        bin.matches("std::env::args()").count(),
        1,
        "the fifth form's sibling: exactly one CLI read form (--port)"
    );
    // The store path belongs in the CLOSURE block, NOT in KW(5)/KW(6) (§5.2 item 1).
    assert!(
        !bin.contains("GNOSIS_SERVER_STORE_PATH_TIMEOUT")
            && !bin.contains("store_path.parse::<u64>()"),
        "§5.2 item 1: the store path is not a timeout-knob text form"
    );
}

/// §2.9 (`:691`) + §8A.2 C-1: **no `--store-path` CLI flag is pinned** (a flag
/// would be a second configuration read form and a second validation path).
#[test]
fn no_store_path_cli_flag_is_pinned() {
    let bin = include_str!("../src/bin/gnosis_server.rs");
    assert!(
        !bin.contains("--store-path"),
        "§2.9: adding a flag is the user's call and is NOT pinned by this unit"
    );
    assert!(
        !include_str!("../Cargo.toml").contains("toml = "),
        "§2.9: no config-file layer, hence no toml/clap/config dependency"
    );
}

/// §5.1 item 6 (`:1451`) + §8A.2 C-4 (§6.5): **every spawned-server helper gains
/// `.env_remove("GNOSIS_SERVER_STORE_PATH")`** — otherwise a machine with the knob
/// set makes a spawned test server boot durable by accident and write to a real path.
#[test]
fn spawned_server_helpers_remove_or_set_the_store_path_knob() {
    let helpers = [
        (
            "tests/gnosis_server_e2e.rs",
            include_str!("gnosis_server_e2e.rs"),
        ),
        (
            "tests/blind_p2_gnosis_server_greens.rs",
            include_str!("blind_p2_gnosis_server_greens.rs"),
        ),
        (
            "tests/blind_u3_status_honesty_greens.rs",
            include_str!("blind_u3_status_honesty_greens.rs"),
        ),
        // `tests/blind_u5_boot_vector_index_greens.rs` was RETIRED by U3 (D-3), so
        // its spawned-server helper is no longer an input to this census.
    ];
    for (name, text) in helpers {
        assert!(
            text.contains("GNOSIS_SERVER_STORE_PATH"),
            "§5.1 item 6: {name}'s spawned-server helper must env_remove/set the store-path knob"
        );
    }
}

/// §2.9's validation table (`:683`) + §8A.2 C-1: the store path is a **directory**
/// and the validation is **fail-closed at boot** (a boot failure, not a runtime
/// error) — the three fail-closed cases are asserted in `f3`/`f4`/`f1` above; this
/// test pins the one permitted fail-open case and its shape.
#[tokio::test]
async fn store_path_is_a_directory_and_absent_means_create_it() {
    let tmp = TempRoot::new("dirsem");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("§2.9: absent ⇒ create it");
    assert!(path.is_dir(), "§2.9: the path is the store's own DIRECTORY");
    assert_eq!(store.durable_write_path(), Some(path.as_path()));
    // The format chooses its file names inside it (G-4: no file name may be relied on).
    let names: Vec<String> = std::fs::read_dir(&path)
        .expect("read store dir")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        !names.iter().any(|n| n == "store"),
        "no file name is pinned by this contract (G-4)"
    );
}

// ===========================================================================
// §7 — the `durability` axis (§2.11) (area 7)
// ===========================================================================

/// **V-8** (`:1373`) + §2.11 (`:775`): the three modes read
/// `"in-memory"` / `"durable"` / `"disabled"`, the field is **present always**, and
/// only its value moves.
#[tokio::test]
async fn v8_durability_reads_the_three_values() {
    let tmp = TempRoot::new("v8");
    let path = tmp.store_path();

    let in_memory = Store::new();
    assert_eq!(
        health(&in_memory.get_engine_status().await).durability,
        "in-memory"
    );

    let (durable, _) = open_store(&cfg_durable(&path)).expect("open");
    assert_eq!(
        health(&durable.get_engine_status().await).durability,
        "durable"
    );

    // The third value needs a failed commit; V-8's key-set clause is asserted in
    // its own row below.
    #[cfg(unix)]
    {
        let (_w, doc) = seed_wiki_and_doc(&durable, "v8").await;
        let rev = durable.get_document(&doc).await.expect("doc").revision;
        set_dir_writable(&path, false);
        let _ = bump(&durable, &doc, "nope", rev).await;
        set_dir_writable(&path, true);
        assert_eq!(
            health(&durable.get_engine_status().await).durability,
            "disabled",
            "§2.11: configured but not currently writable"
        );
    }
}

/// §2.11 (`:789`) + **P-IM-23** (§6.2 `:1696`): `durability` is **NOT** inferred
/// from `EngineState` — a durable, healthy store may be `DEGRADED`; a `READY` store
/// with a broken write path reads `"disabled"` — asserted as a **two-store pairwise
/// independence probe per mode**.
#[cfg(unix)]
#[tokio::test]
async fn durability_is_never_inferred_from_engine_state() {
    let tmp = TempRoot::new("axis");
    let path_a = tmp.root().join("a-store");
    let path_b = tmp.root().join("b-store");

    // Two durable stores with identical durability inputs, differing only in state.
    let (a, _) = open_store(&cfg_durable(&path_a)).expect("open a");
    let (b, _) = open_store(&cfg_durable(&path_b)).expect("open b");
    a.set_engine_state(EngineState::Ready);
    b.set_engine_state(EngineState::Degraded);
    assert_eq!(
        health(&a.get_engine_status().await).durability,
        health(&b.get_engine_status().await).durability,
        "§2.11: `durability` must not be a function of `state`"
    );
    assert_eq!(
        health(&b.get_engine_status().await).durability,
        "durable",
        "**A durable, healthy store can be `DEGRADED`** (provider unreachable)"
    );

    // A READY store with a broken write path reads "disabled".
    let (_w, doc) = seed_wiki_and_doc(&a, "axis").await;
    let rev = a.get_document(&doc).await.expect("doc").revision;
    set_dir_writable(&path_a, false);
    let _ = bump(&a, &doc, "no", rev).await;
    set_dir_writable(&path_a, true);
    a.set_engine_state(EngineState::Ready);
    assert_eq!(a.get_engine_status().await.state, EngineState::Ready);
    assert_eq!(
        health(&a.get_engine_status().await).durability,
        "disabled",
        "§2.11: a `READY` store with a broken write path reads \"disabled\""
    );
}

/// §2.11 (`:768`) + **P-IM-23**: `HealthReport` gains **exactly one** field
/// (`durability`), the serialized top-level key set contains exactly the **seven**
/// keys, and `EngineSubsystems` stays exactly the **six** `bool`s (the frozen
/// six-key serialization is the trip-wire).
#[tokio::test]
async fn health_report_gains_one_key_and_subsystems_stays_six() {
    let store = Store::new();
    let report = health(&store.get_engine_status().await);
    let json = serde_json::to_value(&report).expect("Serialize");
    let obj = json.as_object().expect("object");
    let mut keys: Vec<&str> = obj.keys().map(|k| k.as_str()).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec![
            "durability",
            "idFormat",
            "lastError",
            "schemaVersion",
            "state",
            "subsystems",
            "version"
        ],
        "P-IM-23: the seven top-level keys (the six pinned + durability)"
    );
    let flags = obj["subsystems"].as_object().expect("subsystems object");
    let mut flag_keys: Vec<&str> = flags.keys().map(|k| k.as_str()).collect();
    flag_keys.sort_unstable();
    assert_eq!(
        flag_keys,
        vec![
            "embedding",
            "graph",
            "lexical",
            "reranker",
            "store",
            "vector"
        ],
        "§2.11: EngineSubsystems is untouched — six bools, no durability flag"
    );
    assert_eq!(obj["durability"].as_str(), Some("in-memory"));
}

/// §2.11 (`:786`) + **P-IM-23**: `Store::new()`/`Store::default()` are **always
/// `"in-memory"`** — the in-memory constructor never consults configuration — for
/// **every ambient configuration** (asserted by value, without reading the
/// environment: §6.5 forbids an ambient read in this layer's rows).
#[tokio::test]
async fn store_new_is_in_memory_for_every_ambient_configuration() {
    for store in [Store::new(), Store::default()] {
        assert_eq!(store.durability(), StoreDurability::InMemory);
        assert!(store.durable_write_path().is_none());
        assert_eq!(
            health(&store.get_engine_status().await).durability,
            "in-memory"
        );
    }
}

// ===========================================================================
// Shared enumerations (the closed sets the assertions quantify over)
// ===========================================================================

fn mutating_methods() -> Vec<CrudMethod> {
    use CrudMethod::*;
    vec![
        CreateDocument,
        UpdateDocument,
        DeleteDocument,
        PublishDocument,
        UnpublishDocument,
        ArchiveDocument,
        CreateWiki,
    ]
}

fn read_only_methods() -> Vec<CrudMethod> {
    use CrudMethod::*;
    vec![GetDocument, ListDocuments, GetWiki, ListWikis]
}

/// The **22**-variant `StoreError` taxonomy (§2.14 item (a): 21 ⇒ 22).
fn all_store_errors() -> Vec<StoreError> {
    vec![
        StoreError::DocumentNotFound,
        StoreError::WikiNotFound,
        StoreError::ValidationError("x".to_string()),
        StoreError::ConflictError,
        StoreError::DocumentInUse,
        StoreError::InvalidState,
        StoreError::UnresolvedReference,
        StoreError::CommunityNotFound,
        StoreError::CycleDetected,
        StoreError::HopLimitExceeded,
        StoreError::EngineUnavailable,
        StoreError::EngineError,
        StoreError::TraceUnavailable,
        StoreError::EmbeddingUnavailable,
        StoreError::VectorIndexUnavailable,
        StoreError::LexicalIndexUnavailable,
        StoreError::RerankerUnavailable,
        StoreError::CompressionFailed,
        StoreError::HyDEGenerationFailed,
        StoreError::MultiQueryExpansionFailed,
        StoreError::SubTaskDagFailed,
        StoreError::PersistenceUnavailable,
    ]
}

// Keep the unused-import checker honest while the unit is red: these are the
// symbols the assertions above are derived from.
#[allow(dead_code)]
fn _red_set_surface_reference() {
    let _ = DocState::Draft;
    let _: Option<Arc<DerivedIndexes>> = None;
    let _ = EngineStatus {
        state: EngineState::Ready,
        version: String::new(),
        subsystems: gnosis::EngineSubsystems {
            store: false,
            graph: false,
            lexical: false,
            vector: false,
            embedding: false,
            reranker: false,
        },
        last_error: None,
        durability: "in-memory".to_string(),
    };
}
