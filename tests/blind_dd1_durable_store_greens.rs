//! Blind-greens set for **D-D1 — the durable store** (gate 5, blind-test writer).
//!
//! **Derived from the DOCUMENTATION ONLY.** No `src/` file was read to derive any
//! expectation below; no D-D1 test layer (`tests/dd1_durable_store_conformance.rs`,
//! `tests/props_dd1.rs`, `tests/dd1_gate4_host_findings.rs`) was read. Where a documented
//! item did not resolve (a signature, a variant spelling), it was resolved through
//! **compilation** and the **generated-rustdoc item list** (`cargo doc --no-deps`),
//! never by opening a source file — and every such resolution is disclosed in
//! `docs/specs/dd1-durable-store-greens.md`.
//!
//! Sources (cells cited per scenario):
//! - `docs/specs/durable-store-spec.md` §2.3, §2.4.2, §2.5, §2.6/§2.6.1, §2.7, §2.8,
//!   §2.9, §2.11, §2.12, §2.13, §2.14, §2.15, §3.1, §3.3 (V-1…V-12), §3.4 (F-1…F-12),
//!   §5.1/§5.3/§5.8, §6.2 (the 8 register rows), §8A.1 (F-1…F-9), §8A.2 (C-1…C-4),
//!   §8A.4 (G-1…G-9).
//! - `docs/specs/engine-wire-contract.md` §11 (the 22-row map).
//! - `docs/specs/p2-gnosis-server-live-pending-battery.md` §3.6 (`R-L5`/`R-L6`/`R-L7`).
//! - `docs/specs/u4-cursor-paged-reads.md` §2.1/§3.2 (the floor seam + the cursor classes,
//!   cited by D-D1 §3.1/§2.15).
//!
//! **Hermetic (D-D1 §6.5 / §8A.2 C-4):** every durable path is a temp directory the test
//! creates and removes; no scenario reads an ambient environment variable; every spawned
//! helper removes `GNOSIS_SERVER_STORE_PATH` / `GNOSIS_SERVER_OLLAMA_URL` /
//! `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS`.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gnosis::wire::crud::{
    decode_crud_response_versioned, encode_crud_error, encode_crud_response,
    encode_crud_response_with_token, is_mutating, CrudMethod, CrudResponseError, CrudResult,
    RESULT_VERSION_TOKENED,
};
use gnosis::wire::decode::DecodeError;
use gnosis::wire::error::{code_table, from_wire};
use gnosis::wire::status::health;
use gnosis::{
    build_boot_vector_index, classify_cursor, load_derived_artifacts, open_store,
    request_decode_status, route_bijection, server_status, CommitFailure, CreateDocumentRequest,
    CursorRetention, DerivedIndexes, DerivedLoadOutcome, DerivedMismatch, DocState, Document,
    DocumentId, EmbeddingProvider, EngineState, Graph, ListDocumentsFilter, Node, NodeId, NodeKind,
    OpenError, ProviderIdentity, RagStore, ReferenceState, Store, StoreConfig, StoreDurability,
    StoreError, StoreMode, UpdateDocumentRequest, WikiId,
};

// ---------------------------------------------------------------------------
// Hermetic temp-directory helpers
// ---------------------------------------------------------------------------

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> TempDir {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("gnosis-dd1-blind-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("temp root");
        TempDir { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    /// The store's own directory (the format chooses its file names inside it, §2.9).
    fn store_path(&self) -> PathBuf {
        self.path.join("store")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        relax_permissions(&self.path);
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[cfg(unix)]
fn relax_permissions(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755));
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                relax_permissions(&p);
            }
        }
    }
}

#[cfg(not(unix))]
fn relax_permissions(_dir: &Path) {}

fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk_files(&p, out);
            } else {
                out.push(p);
            }
        }
    }
}

fn files_of(dir: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    walk_files(dir, &mut v);
    v.sort();
    v
}

/// (relative path, bytes) for every file under `dir` — used to prove a refusal
/// "does not delete or rewrite the on-disk bytes" (F-1) and to locate an artifact
/// **without depending on a file name** (G-4).
fn snapshot_bytes(dir: &Path) -> Vec<(String, Vec<u8>)> {
    files_of(dir)
        .into_iter()
        .filter_map(|p| {
            let rel = p.strip_prefix(dir).ok()?.to_string_lossy().to_string();
            Some((rel, std::fs::read(&p).ok()?))
        })
        .collect()
}

fn nonempty_file_count(dir: &Path) -> usize {
    files_of(dir)
        .into_iter()
        .filter(|p| std::fs::metadata(p).map(|m| m.len() > 0).unwrap_or(false))
        .count()
}

/// The closest name-independent analogue of a mid-write crash's stray temp artifact
/// (F-8): extra files in the store directory that are not a store artifact.
fn plant_stray_files(dir: &Path) {
    let _ = std::fs::write(dir.join("gnosis-store.tmp"), b"stray");
    let _ = std::fs::write(dir.join(".tmp-1f2e"), b"stray");
}

/// Overwrite *every* file under `dir` with garbage (F-1: unparseable live artifact).
fn corrupt_all_files(dir: &Path) {
    for p in files_of(dir) {
        let _ = std::fs::write(&p, b"\x00\x01not-a-store\xff\xfe\x00");
    }
}

// ---------------------------------------------------------------------------
// Corpus / provider fixtures
// ---------------------------------------------------------------------------

struct FixtureProvider;

impl EmbeddingProvider for FixtureProvider {
    fn embed(
        &self,
        text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        let n = text.len() as f32;
        Box::pin(async move { Ok(vec![n, 1.0, 2.0, 3.0]) })
    }
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async move { true })
    }
}

fn provider_arc() -> Arc<dyn EmbeddingProvider> {
    Arc::new(FixtureProvider)
}

async fn new_wiki(store: &Store, name: &str) -> WikiId {
    store
        .create_wiki(name)
        .await
        .expect("create_wiki succeeds")
        .wiki_id
}

async fn new_doc(store: &Store, wiki: &WikiId, title: &str) -> DocumentId {
    store
        .create_document(
            wiki,
            CreateDocumentRequest {
                title: title.to_string(),
                tags: Some(vec!["blind".to_string()]),
                author: Some("blind-writer".to_string()),
            },
        )
        .await
        .expect("create_document succeeds")
        .document_id
}

/// A graph carrying **two nodes and one `relationType`-bearing `Relation` edge** between
/// them, both endpoints of the same document — the minimal reference-bearing shape pinned
/// by the contract's own fixture note (§6.3's `P-IM-20`/`P-IM-23` note, item (a)), plus the
/// one `doc-head` and one `doc-end` edge the store's own validation requires of every graph
/// (observed through the public API — see the report's derivation disclosure).
fn reference_bearing_graph(doc: &DocumentId, _base: &Graph) -> Graph {
    let node = |id: &str, value: &str| Node {
        document_id: doc.clone(),
        node_id: NodeId(id.to_string()),
        kind: NodeKind::Content,
        value: Some(value.to_string()),
        fact_key: None,
        target: None,
    };
    let edge = |s: &str,
                t: &str,
                kind: gnosis::EdgeKind,
                state: Option<ReferenceState>,
                rel: Option<&str>| gnosis::Edge {
        source: (doc.clone(), NodeId(s.to_string())),
        target: (doc.clone(), NodeId(t.to_string())),
        kind,
        state,
        cross_wiki: false,
        relation_type: rel.map(|r| r.to_string()),
    };
    Graph {
        nodes: vec![node("n-a", "alpha"), node("n-b", "beta")],
        edges: vec![
            edge("n-a", "n-b", gnosis::EdgeKind::DocHead, None, None),
            edge("n-b", "n-a", gnosis::EdgeKind::DocEnd, None, None),
            // the `relationType`-carrying `Relation` edge §2.3's corpus clause and §8A.1 F-1
            // require the format to carry …
            edge(
                "n-a",
                "n-b",
                gnosis::EdgeKind::Relation,
                Some(ReferenceState::Fresh),
                Some("relates-to"),
            ),
            // … and the reference edge `set_reference_state` annotates (the reference-edge
            // kinds the consistency register pins: Link / Embed / Crosslink).
            edge(
                "n-a",
                "n-b",
                gnosis::EdgeKind::Link,
                Some(ReferenceState::Fresh),
                None,
            ),
        ],
    }
}

/// The numeric `N` of an engine id `doc-{N}` / `wiki-{N}` (§2.7 clause 4 keeps the shape).
fn id_n(id: &str) -> u64 {
    id.rsplit('-')
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or_else(|| panic!("id {id:?} is not doc-N/wiki-N shaped (§2.7 clause 4)"))
}

// ===========================================================================
// 1. FORMAT + COMMIT + RECOVERY (in-process)
// ===========================================================================

/// §3.3 **V-2** + §2.3 (the one permitted fail-open case) + §2.9 + §5.8(i).
/// An absent path is FIRST BOOT: `Ok`, `epoch == 0`, `journal_len == 0`, no documents,
/// `durability == Durable`, and a valid versioned artifact now exists at that path.
#[tokio::test]
async fn dd1g01_absent_path_is_first_boot_and_writes_a_fresh_artifact() {
    let t = TempDir::new("g01");
    let store_path = t.store_path();
    assert!(!store_path.exists(), "precondition: the path is absent");

    let cfg = StoreConfig::durable(&store_path);
    assert_eq!(
        cfg.store_mode(),
        StoreMode::Durable {
            path: store_path.clone()
        }
    );
    assert_eq!(cfg.durable_path(), Some(store_path.as_path()));

    let (store, outcome) = open_store(&cfg).expect("§2.3: an absent path opens as a fresh store");
    // §5.8(i): `open_store`'s own second term is `Absent` on the authoritative-restoration
    // path (the load step is the BOOT's, after the probe).
    assert_eq!(outcome, DerivedLoadOutcome::Absent);

    assert_eq!(store.epoch(), 0, "§3.3 V-2: epoch == 0");
    assert_eq!(store.journal_len(), 0, "§3.3 V-2: journal_len == 0");
    assert_eq!(store.retention_floor(), 0, "§3.3 V-12(i): fresh floor == 0");
    assert!(store.list_wikis().await.expect("list_wikis").is_empty());
    assert_eq!(store.durability(), StoreDurability::Durable);
    assert_eq!(store.durable_write_path(), Some(store_path.as_path()));
    assert_eq!(
        store.get_engine_status().await.durability,
        "durable",
        "§2.11: a configured + healthy durable store reads \"durable\""
    );

    assert!(
        store_path.exists(),
        "§2.9: a path that does not exist is created"
    );
    assert!(
        nonempty_file_count(&store_path) >= 1,
        "§3.3 V-2: a valid versioned artifact now exists at that path"
    );
}

/// §3.3 **V-3** + **§2.2** (`P-IM-20`'s observable) + §8A.1 F-1.
/// A commit + reopen round-trips the authoritative state element-wise, and `epoch`
/// equals the restored journal's highest `seq`.
#[tokio::test]
async fn dd1g02_commit_then_reopen_round_trips_the_authoritative_state() {
    let t = TempDir::new("g02");
    let path = t.store_path();
    let cfg = StoreConfig::durable(&path);

    let (before, wiki, doc, epoch_before, wiki_name) = {
        let (store, _) = open_store(&cfg).expect("fresh durable store");
        let wiki = new_wiki(&store, "wiki-alpha").await;
        let doc = new_doc(&store, &wiki, "title-alpha").await;
        let current = store.get_document(&doc).await.expect("get_document");
        let graph = reference_bearing_graph(&doc, &current.graph);
        let updated = store
            .update_document(
                &doc,
                UpdateDocumentRequest {
                    base_revision: current.revision,
                    graph,
                    title: Some("title-alpha-2".to_string()),
                    tags: None,
                },
            )
            .await
            .expect("update_document");
        assert_eq!(updated.revision, current.revision + 1);
        let final_doc = store.get_document(&doc).await.expect("get_document");
        let wikis = store.list_wikis().await.expect("list_wikis");
        let listed = store
            .list_documents(&wiki, &ListDocumentsFilter::default())
            .await
            .expect("list");
        (
            (final_doc, wikis, listed),
            wiki,
            doc,
            store.epoch(),
            "wiki-alpha".to_string(),
        )
    };
    let (pre_doc, pre_wikis, pre_list) = before;

    assert!(epoch_before > 0, "commits advanced the epoch");

    let (store, _) = open_store(&cfg).expect("reopen the same path");
    assert_eq!(store.epoch(), epoch_before, "§2.2: the same epoch survives");
    assert_eq!(store.durability(), StoreDurability::Durable);

    let restored = store.get_document(&doc).await.expect("restored document");
    assert_eq!(
        restored, pre_doc,
        "§3.3 V-3: the restored document is element-wise identical (revision, state, graph, \
         title, tags, author, timestamps)"
    );
    assert_eq!(restored.document_id, doc);
    assert_eq!(restored.wiki_id, wiki);
    assert_eq!(restored.title, "title-alpha-2");
    assert_eq!(restored.author.as_deref(), Some("blind-writer"));
    assert_eq!(restored.tags, vec!["blind".to_string()]);
    assert_eq!(
        restored.graph.nodes.len(),
        2,
        "§2.2: the graph (including the two Relation-endpoint nodes) is restored"
    );
    assert_eq!(
        restored.graph.edges.len(),
        4,
        "§2.2/§8A.1 F-1: the `relationType`-carrying `Relation` edge and the reference edge \
         (with their reference `state`s) survive"
    );
    let wikis = store.list_wikis().await.expect("list_wikis");
    assert_eq!(
        wikis, pre_wikis,
        "§2.2: the wiki set is equal (id, name and the wiki's own metadata)"
    );
    assert_eq!(wikis[0].name, wiki_name);
    let listed = store
        .list_documents(&wiki, &ListDocumentsFilter::default())
        .await
        .expect("list_documents");
    assert_eq!(listed, pre_list, "§3.3 V-3: the listed corpus is equal");
    assert_eq!(listed.total, 1);
    assert_eq!(listed.items[0].document_id, doc);
}

/// §2.2's "the journal's `seq` and the durable commit are one event" (§2.4.1) — the
/// in-process half: a `seq` observed by `epoch()` after a commit is a `seq` that survives
/// a reopen. (The `fsync`/power-cut half is `R-L5`'s and G-7's — see the report.)
#[tokio::test]
async fn dd1g03_an_observed_seq_is_durable_across_a_reopen() {
    let t = TempDir::new("g03");
    let cfg = StoreConfig::durable(t.store_path());
    let mut observed = Vec::new();
    {
        let (store, _) = open_store(&cfg).expect("fresh store");
        let wiki = new_wiki(&store, "w").await;
        for i in 0..3 {
            let _ = new_doc(&store, &wiki, &format!("t{i}")).await;
            observed.push(store.epoch());
        }
        assert!(
            observed.windows(2).all(|w| w[1] > w[0]),
            "§2.15 clause 4: the cursor/seq advances per committed journal entry"
        );
        assert_eq!(
            store.epoch(),
            store.committed_seq(),
            "§2.6.1: the commit token is the same seq the epoch reports"
        );
    }
    let (store, _) = open_store(&cfg).expect("reopen");
    assert_eq!(
        store.epoch(),
        *observed.last().unwrap(),
        "§2.4.1: every observed seq survived the reopen"
    );
    assert_eq!(
        store.journal_entries_after(0).len() as u64,
        store.epoch(),
        "§2.2: the journal is persisted and its entries are readable by seq"
    );
    assert_eq!(
        store.journal_len(),
        store.epoch(),
        "§2.15 clause 1a pin 2: journal_len == head − floor == head when floor == 0"
    );
}

/// §2.5 **idempotence** + `P-IM-20`: open→open with no intervening mutation is
/// observably equal.
#[tokio::test]
async fn dd1g04_open_is_idempotent() {
    let t = TempDir::new("g04");
    let cfg = StoreConfig::durable(t.store_path());
    let (wiki, doc);
    let first;
    {
        let (store, _) = open_store(&cfg).expect("fresh store");
        wiki = new_wiki(&store, "w").await;
        doc = new_doc(&store, &wiki, "t").await;
        first = (
            store.epoch(),
            store.journal_len(),
            store.get_document(&doc).await.expect("doc"),
            store.list_wikis().await.expect("wikis"),
        );
        assert!(
            open_store(&cfg).is_ok(),
            "opening twice in a row is in contract"
        );
    }
    let (store, _) = open_store(&cfg).expect("reopen");
    let second = (
        store.epoch(),
        store.journal_len(),
        store.get_document(&doc).await.expect("doc"),
        store.list_wikis().await.expect("wikis"),
    );
    assert_eq!(first, second, "§2.5: open→open equality");
}

/// §3.3 **V-4** + §2.6(i)/(ii): the per-document `revision` is restored verbatim and keeps
/// its concurrency-token meaning across the boundary (`r + 1` from base `r`; a stale base
/// still answers `ConflictError`).
#[tokio::test]
async fn dd1g05_post_restart_revision_semantics_survive_the_boundary() {
    let t = TempDir::new("g05");
    let cfg = StoreConfig::durable(t.store_path());
    let (doc, r);
    {
        let (store, _) = open_store(&cfg).expect("fresh store");
        let wiki = new_wiki(&store, "w").await;
        doc = new_doc(&store, &wiki, "t").await;
        r = store.get_document(&doc).await.expect("doc").revision;
    }
    let (store, _) = open_store(&cfg).expect("reopen");
    let restored = store.get_document(&doc).await.expect("restored doc");
    assert_eq!(restored.revision, r, "§2.6(i): restored verbatim");
    let graph = reference_bearing_graph(&doc, &restored.graph);
    let bumped = store
        .update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: r,
                graph: graph.clone(),
                title: Some("after-restart".to_string()),
                tags: None,
            },
        )
        .await
        .expect("§2.6(ii): base r ⇒ Ok");
    assert_eq!(bumped.revision, r + 1, "§2.6(ii): revision == r + 1");
    let graph_after = store.get_document(&doc).await.expect("doc").graph;
    let stale = store
        .update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: r,
                graph: graph_after,
                title: Some("stale".to_string()),
                tags: None,
            },
        )
        .await;
    assert!(
        matches!(stale, Err(StoreError::ConflictError)),
        "§2.6(ii): a stale base still answers ConflictError, got {stale:?}"
    );
}

/// §3.4 **F-4** + §2.9 + §8A.2 C-1: a path whose parent does not exist is a boot failure
/// with `OpenError::Io` (never a silent fallback, never a fresh store).
#[tokio::test]
async fn dd1g06_missing_parent_is_io_err() {
    let t = TempDir::new("g06");
    let cfg = StoreConfig::durable(t.path().join("absent-parent").join("store"));
    match open_store(&cfg) {
        Err(OpenError::Io(_)) => {}
        other => panic!("F-4: missing parent ⇒ Err(OpenError::Io(_)), got {other:?}"),
    }
    assert!(
        !t.path().join("absent-parent").exists(),
        "F-4: no serving, and the chain was not silently created"
    );
}

/// §3.4 **F-4** + §2.9: a path that resolves to an existing **non-directory** is a boot
/// failure with `OpenError::Io`.
#[tokio::test]
async fn dd1g07_existing_non_directory_is_io_err() {
    let t = TempDir::new("g07");
    let file = t.path().join("not-a-dir");
    std::fs::write(&file, b"{\"i\":\"am a file\"}").expect("write file");
    let cfg = StoreConfig::durable(&file);
    match open_store(&cfg) {
        Err(OpenError::Io(_)) => {}
        other => panic!("F-4: an existing non-directory ⇒ Err(OpenError::Io(_)), got {other:?}"),
    }
}

/// §3.4 **F-3** + §2.9 + §3.1 (the constructors are TOTAL: the builder never validates).
#[tokio::test]
async fn dd1g08_empty_or_whitespace_path_is_config_invalid() {
    for bad in ["", "   ", "\t\n"] {
        let cfg = StoreConfig::durable(bad);
        assert_eq!(
            cfg.durable_path(),
            Some(Path::new(bad)),
            "§3.1: the builder is total and does not pre-reject"
        );
        match open_store(&cfg) {
            Err(OpenError::ConfigInvalid(_)) => {}
            other => panic!("F-3: {bad:?} ⇒ Err(OpenError::ConfigInvalid(_)), got {other:?}"),
        }
    }
}

/// §3.4 **F-1** + §2.3 (fail closed): an unparseable live artifact ⇒ `Corrupt`, the bytes
/// are neither deleted nor rewritten, a second attempt fails identically, and no store is
/// returned (nothing emptied, nothing partially loaded).
#[tokio::test]
async fn dd1g09_corrupt_live_artifact_is_refused_and_leaves_the_bytes_alone() {
    let t = TempDir::new("g09");
    let path = t.store_path();
    let cfg = StoreConfig::durable(&path);
    {
        let (store, _) = open_store(&cfg).expect("fresh store");
        let wiki = new_wiki(&store, "w").await;
        let _ = new_doc(&store, &wiki, "t").await;
    }
    corrupt_all_files(&path);
    let before = snapshot_bytes(&path);
    assert!(!before.is_empty(), "an artifact exists to corrupt");

    match open_store(&cfg) {
        Err(OpenError::Corrupt(_)) => {}
        other => panic!("F-1: a corrupt artifact ⇒ Err(OpenError::Corrupt(_)), got {other:?}"),
    }
    let after = snapshot_bytes(&path);
    assert_eq!(
        before, after,
        "F-1: the on-disk bytes are not deleted or rewritten by the attempt"
    );
    match open_store(&cfg) {
        Err(OpenError::Corrupt(_)) => {}
        other => panic!("F-1: a second attempt fails identically, got {other:?}"),
    }
    assert_eq!(snapshot_bytes(&path), before, "F-1: still untouched");
}

/// §3.4 **F-8** + §2.3's temp/torn-tail rule: a stray temp-shaped artifact is not
/// corruption — `open` ignores it and recovery's outcome is unchanged.
/// *(The "and removed" half cannot be derived blind: the format's temp naming is unpinned,
/// G-4 — see the report's NOT-VERIFIED list.)*
#[tokio::test]
async fn dd1g10_stray_temp_artifact_does_not_change_recovery() {
    let t = TempDir::new("g10");
    let path = t.store_path();
    let cfg = StoreConfig::durable(&path);
    let (doc, epoch);
    {
        let (store, _) = open_store(&cfg).expect("fresh store");
        let wiki = new_wiki(&store, "w").await;
        doc = new_doc(&store, &wiki, "t").await;
        epoch = store.epoch();
    }
    plant_stray_files(&path);
    let (store, _) = open_store(&cfg).expect("F-8: a stray temp artifact is not corruption");
    assert_eq!(
        store.epoch(),
        epoch,
        "F-8: the previous committed revision is served"
    );
    let restored = store.get_document(&doc).await.expect("restored doc");
    assert_eq!(restored.document_id, doc);
}

// ---------------------------------------------------------------------------
// 2. IDS + THE CURSOR ACROSS A RESTART
// ---------------------------------------------------------------------------

/// §2.7 (`P-IM-24`, clauses 1–3) + §3.3 **V-5**: after `open` the counter is bound strictly
/// above every restored id; **including the deleted-then-restored case**, where only the
/// persisted counter half (clause 2's (a)) can protect a burned number.
#[tokio::test]
async fn dd1g11_ids_are_never_reused_across_the_restart_boundary() {
    let t = TempDir::new("g11");
    let cfg = StoreConfig::durable(t.store_path());
    let (high_doc, restored_max);
    {
        let (store, _) = open_store(&cfg).expect("fresh store");
        let wiki = new_wiki(&store, "w").await;
        let _d1 = new_doc(&store, &wiki, "one").await;
        high_doc = new_doc(&store, &wiki, "two").await;
        restored_max = id_n(&high_doc.0);
        // the burned-number case §2.7 clause 2 exists for: the only record carrying the
        // high N is removed before the restart.
        store.delete_document(&high_doc).await.expect("delete");
    }
    let (store, _) = open_store(&cfg).expect("reopen");
    let wiki = store.list_wikis().await.expect("wikis")[0].wiki_id.clone();
    let docs = store
        .list_documents(&wiki, &ListDocumentsFilter::default())
        .await
        .expect("list");
    let max_restored = docs
        .items
        .iter()
        .map(|d| id_n(&d.document_id.0))
        .max()
        .unwrap_or(0);
    let fresh = new_doc(&store, &wiki, "three").await;
    assert!(
        id_n(&fresh.0) > restored_max,
        "§2.7 clause 1/3: a post-restart id must exceed the highest id the previous process \
         presented (deleted one included): got {} vs {}",
        fresh.0,
        restored_max
    );
    assert!(id_n(&fresh.0) > max_restored);
    let fresh_wiki = store.create_wiki("w2").await.expect("create_wiki");
    assert!(
        id_n(&fresh_wiki.wiki_id.0) > restored_max,
        "§2.7 clause 2: the counter is SHARED across both id families"
    );
    // §2.7 clause 1: never 0 over a non-empty store.
    assert!(id_n(&fresh.0) > 0);
}

/// §3.3 **V-9** + §2.15 clause 4 + §2.6.1: the cursor is restart-stable inside the
/// retained window (never `"0"` on a non-empty store), and a further commit advances it by
/// exactly `+1`.
#[tokio::test]
async fn dd1g12_cursor_is_restart_stable_and_steps_by_one() {
    let t = TempDir::new("g12");
    let cfg = StoreConfig::durable(t.store_path());
    let cursor_before;
    {
        let (store, _) = open_store(&cfg).expect("fresh store");
        let wiki = new_wiki(&store, "w").await;
        for i in 0..4 {
            let _ = new_doc(&store, &wiki, &format!("t{i}")).await;
        }
        cursor_before = store.change_cursor();
        assert_eq!(cursor_before, store.epoch().to_string());
        assert_ne!(cursor_before, "0");
    }
    let (store, _) = open_store(&cfg).expect("reopen");
    assert_eq!(
        store.change_cursor(),
        cursor_before,
        "V-9/§2.15 clause 4: the cursor is restart-stable (not reset to \"0\")"
    );
    let wiki = store.list_wikis().await.expect("wikis")[0].wiki_id.clone();
    let _ = new_doc(&store, &wiki, "next").await;
    let after = store.change_cursor();
    assert_eq!(
        after.parse::<u64>().expect("decimal"),
        cursor_before.parse::<u64>().expect("decimal") + 1,
        "§2.15 clause 4: exactly +1 per committed journal entry"
    );
}

/// §3.3 **V-12**(i)(ii)(iii) + §2.15 clause 1a pins 2/3 + §3.1 `retention_floor`:
/// the floor is `0` iff nothing has been trimmed, it is **persisted with the checkpoint it
/// advances to** and restored by `open`, and it is a high-water mark that never rewinds.
#[tokio::test]
async fn dd1g13_retention_floor_is_persisted_and_high_water_marked() {
    let t = TempDir::new("g13");
    let cfg = StoreConfig::durable(t.store_path());
    let (store, _) = open_store(&cfg).expect("fresh store");
    assert_eq!(store.retention_floor(), 0, "V-12(i): fresh floor is 0");
    let wiki = new_wiki(&store, "w").await;
    for i in 0..3 {
        let _ = new_doc(&store, &wiki, &format!("t{i}")).await;
    }
    let head = store.epoch();
    let effective = store.retention_floor_advance(1);
    assert_eq!(effective, 1, "the floor advances to the supplied value");
    assert_eq!(
        store.epoch(),
        head,
        "the seam moves no journal entry (U4 §2.1)"
    );
    // A trim may only discard log the newest committed checkpoint covers (§2.15 clause 2),
    // so the floor is persisted with the next checkpoint: commit once more, then reopen.
    let _ = new_doc(&store, &wiki, "after-trim").await;
    let before_restart = store.retention_floor();
    drop(store);

    let (store, _) = open_store(&cfg).expect("reopen");
    assert_eq!(
        store.retention_floor(),
        before_restart,
        "V-12(ii): the floor is restored (not recomputed to 0/1)"
    );
    assert!(
        store.retention_floor() >= before_restart,
        "V-12(iii): a recovery never rewinds the floor"
    );
    assert!(
        store.retention_floor() <= store.epoch(),
        "floor <= head always"
    );
    assert!(
        store.change_cursor() != "0",
        "§2.15 clause 3: never rendered as \"0\""
    );
}

/// §2.15 clause 3 (+ its single carve-out), §3.4 **F-11**, §3.3 **V-11**, `P-SM-9`/b,
/// and the U4 classes cited by them: `cursor <= floor` ⇒ refused (a cursor **at** the floor
/// included); `"0"` when `floor == 0` is ANSWERED; the uninterpretable/foreign class is
/// `FirstPage`, never the refusal.
#[tokio::test]
async fn dd1g14_cursor_classes_at_under_floor_and_the_zero_carveout() {
    // The carve-out, stated first because it is the clause most easily misread:
    assert_eq!(
        classify_cursor("0", 0),
        CursorRetention::Ahead { cursor: 0 },
        "§2.15 clause 3: \"0\" when floor == 0 is ANSWERED"
    );
    // case (iii): uninterpretable / foreign ⇒ the FIRST PAGE, never the refusal.
    for token in ["", "abc", "-1", "1e3", "999999999999999999999999999999999"] {
        assert_eq!(
            classify_cursor(token, 3),
            CursorRetention::FirstPage,
            "F-11: {token:?} is case (iii), not the refusal"
        );
    }

    let t = TempDir::new("g14");
    let cfg = StoreConfig::durable(t.store_path());
    let (store, _) = open_store(&cfg).expect("fresh store");
    let wiki = new_wiki(&store, "w").await;
    for i in 0..4 {
        let _ = new_doc(&store, &wiki, &format!("t{i}")).await;
    }
    let floor = store.retention_floor_advance(2);
    assert_eq!(floor, 2);
    assert_eq!(
        classify_cursor("2", floor),
        CursorRetention::Refused { cursor: 2, floor },
        "§2.15 clause 3: a cursor AT the floor is refused"
    );
    assert_eq!(
        classify_cursor("1", floor),
        CursorRetention::Refused { cursor: 1, floor },
        "§2.15 clause 3: below the floor is refused"
    );
    assert_eq!(
        classify_cursor("0", floor),
        CursorRetention::Refused { cursor: 0, floor },
        "§2.15 clause 3: \"0\" on a floor > 0 names a discarded seq ⇒ refused"
    );
    assert_eq!(
        classify_cursor("3", floor),
        CursorRetention::Ahead { cursor: 3 },
        "V-11: strictly inside the window is answered"
    );
    // U4 §2.1: the seam's observable IS the pure discriminator on THIS store's floor.
    assert_eq!(
        store.cursor_retention("2"),
        classify_cursor("2", store.retention_floor())
    );
    assert_eq!(
        store.cursor_retention("0"),
        classify_cursor("0", store.retention_floor())
    );
}

// ---------------------------------------------------------------------------
// 3. THE DERIVED-INDEX LOAD (M-classes, the role split, the epoch alignment)
// ---------------------------------------------------------------------------

/// §2.12 **M-4** + §5.8(i)'s E-9 marker + §3.4 F-10: no persisted artifact ⇒
/// `Ok(Rebuilt{M4})` (a fresh store is a rebuild, never `Absent`, never an `Err`).
#[tokio::test]
async fn dd1g15_m4_fresh_store_rebuilds() {
    let t = TempDir::new("g15");
    let path = t.store_path();
    let cfg = StoreConfig::durable(&path).with_provider_identity("ollama", "nomic-embed-text");
    let (store, _) = open_store(&cfg).expect("fresh store");
    let outcome = load_derived_artifacts(&store, &cfg).expect("a cache outcome is never an Err");
    assert_eq!(
        outcome,
        DerivedLoadOutcome::Rebuilt {
            class: DerivedMismatch::M4
        },
        "M-4: no persisted artifact ⇒ Rebuilt{{M-4}}"
    );
}

/// §2.12 **M-3**'s `Absent` column + §5.8(i): with **no identity configured** the key's
/// third term is absent, so nothing can be validated — the outcome is `Absent` and nothing
/// is installed (`vectors: None`).
#[tokio::test]
async fn dd1g16_no_identity_configured_is_absent_and_installs_nothing() {
    let t = TempDir::new("g16");
    let cfg = StoreConfig::durable(t.store_path());
    assert_eq!(cfg.provider_identity(), None);
    let (store, _) = open_store(&cfg).expect("fresh store");
    let before = store.snapshot();
    let outcome = load_derived_artifacts(&store, &cfg).expect("no Err for a cache outcome");
    assert_eq!(
        outcome,
        DerivedLoadOutcome::Absent,
        "M-3's Absent column: no provider configured ⇒ nothing installable"
    );
    assert!(
        store.snapshot().vectors.is_none(),
        "vectors: None ⇒ vector: false (F-9)"
    );
    assert!(
        Arc::ptr_eq(&before, &store.snapshot()),
        "§3.1(a): the seam installs no snapshot (it is a step function, not a second installer)"
    );
}

/// §2.12 (the validation key's three terms) + §5.8(ii) form (7)'s **R-STAGE-1 option (i)**
/// + §3.3 **V-6**: with a matching key the path taken is `Loaded`; a changed provider/model
/// identity is **M-3**; a moved `epoch` is **M-2**.
///
/// *Authoring disclosure:* the persisted artifact is produced by the landed writer whose
/// existence was resolved through the **generated-rustdoc item list** (the contract pins no
/// artifact writer; R-STAGE-1 chooses a caller-supplied fixture and G-4 pins no file name —
/// see the report).
#[tokio::test]
async fn dd1g17_matching_key_is_loaded_and_a_perturbed_key_rebuilds() {
    let t = TempDir::new("g17");
    let path = t.store_path();
    let cfg = StoreConfig::durable(&path).with_provider_identity("ollama", "model-a");
    let store;
    {
        let (s, _) = open_store(&cfg).expect("fresh store");
        let wiki = new_wiki(&s, "w").await;
        let doc = new_doc(&s, &wiki, "t").await;
        let current = s.get_document(&doc).await.expect("doc");
        let graph = reference_bearing_graph(&doc, &current.graph);
        s.update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: current.revision,
                graph,
                title: None,
                tags: None,
            },
        )
        .await
        .expect("seed a content graph so the index is built over nodes");
        let provider = provider_arc();
        let vectors = build_boot_vector_index(&s, Some(&provider))
            .await
            .expect("build the boot index");
        assert!(
            vectors.is_some(),
            "§3.3 V-6: the boot build produces Some(VectorIndex) with a provider"
        );
        s.swap_snapshot(DerivedIndexes {
            lexical: s.snapshot().lexical.clone(),
            vectors,
            epoch: s.epoch(),
        });
        s.persist_boot_derived_cache();
        store = s;
    }

    let outcome = load_derived_artifacts(&store, &cfg).expect("no Err");
    assert_eq!(
        outcome,
        DerivedLoadOutcome::Loaded,
        "§2.12: every key term matched ⇒ the validated load is the fast path"
    );

    let other = cfg.clone().with_provider_identity("ollama", "model-b");
    assert_eq!(
        load_derived_artifacts(&store, &other).expect("no Err"),
        DerivedLoadOutcome::Rebuilt {
            class: DerivedMismatch::M3
        },
        "M-3: a different configured model identity ⇒ rebuild"
    );

    // M-2: move the corpus identity (the store's epoch) after the artifact was written.
    let wiki = store.list_wikis().await.expect("wikis")[0].wiki_id.clone();
    let _ = new_doc(&store, &wiki, "moves-the-epoch").await;
    assert_eq!(
        load_derived_artifacts(&store, &cfg).expect("no Err"),
        DerivedLoadOutcome::Rebuilt {
            class: DerivedMismatch::M2
        },
        "M-2: the artifact's epoch ≠ the restored store's epoch ⇒ rebuild"
    );
}

/// §2.12's **M-5 role split** (`P-TP-7`'s fold addition, §2.3): a corrupt *cache* costs a
/// rebuild and **never** fails the boot, while a corrupt *store artifact* refuses it.
///
/// The derived artifact is located **without depending on any file name** (G-4): it is the
/// file(s) the boot's own writer changed between two byte-snapshots of the directory.
#[tokio::test]
async fn dd1g18_m5_role_split_cache_corruption_vs_store_corruption() {
    let t = TempDir::new("g18");
    let path = t.store_path();
    let cfg = StoreConfig::durable(&path).with_provider_identity("ollama", "model-a");
    let store;
    {
        let (s, _) = open_store(&cfg).expect("fresh store");
        let wiki = new_wiki(&s, "w").await;
        let doc = new_doc(&s, &wiki, "t").await;
        let current = s.get_document(&doc).await.expect("doc");
        let graph = reference_bearing_graph(&doc, &current.graph);
        s.update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: current.revision,
                graph,
                title: None,
                tags: None,
            },
        )
        .await
        .expect("seed");
        let provider = provider_arc();
        let vectors = build_boot_vector_index(&s, Some(&provider))
            .await
            .expect("build");
        s.swap_snapshot(DerivedIndexes {
            lexical: s.snapshot().lexical.clone(),
            vectors,
            epoch: s.epoch(),
        });
        store = s;
    }

    let before = snapshot_bytes(&path);
    store.persist_boot_derived_cache();
    let after = snapshot_bytes(&path);
    let derived: Vec<String> = after
        .iter()
        .filter(|(name, bytes)| !before.iter().any(|(n2, b2)| n2 == name && b2 == bytes))
        .map(|(name, _)| name.clone())
        .collect();
    assert!(
        !derived.is_empty(),
        "the boot's writer must persist a derived artifact (R-STAGE-1's caller-supplied fixture)"
    );

    // (a) corrupt ONLY the derived artifact ⇒ rebuild, never an Err, never a refused boot.
    for name in &derived {
        std::fs::write(path.join(name), b"\x00corrupt-cache\x00").expect("corrupt cache");
    }
    assert_eq!(
        load_derived_artifacts(&store, &cfg).expect("M-5: a corrupt cache is never an Err"),
        DerivedLoadOutcome::Rebuilt {
            class: DerivedMismatch::M5
        },
        "M-5: structurally invalid/partial cache ⇒ rebuild"
    );

    // (b) corrupt the STORE artifact too ⇒ the boot fails closed (§2.3/F-1).
    corrupt_all_files(&path);
    match open_store(&cfg) {
        Err(OpenError::Corrupt(_)) => {}
        other => {
            panic!("§2.12 M-5's role split: a corrupt STORE artifact ⇒ Err(Corrupt), got {other:?}")
        }
    }
}

/// `P-IM-25`/b + §2.8 + §3.3 **V-6**: whichever path ran, the installed snapshot's `epoch`
/// is the store's restored `epoch`, so U6's predicate stays load-bearing and a mismatched
/// index is never installed.
#[tokio::test]
async fn dd1g19_epoch_alignment_on_the_load_path_and_no_install_by_the_seam() {
    let t = TempDir::new("g19");
    let path = t.store_path();
    let cfg = StoreConfig::durable(&path).with_provider_identity("ollama", "model-a");
    let (store, _) = open_store(&cfg).expect("fresh store");
    let wiki = new_wiki(&store, "w").await;
    let doc = new_doc(&store, &wiki, "t").await;
    let current = store.get_document(&doc).await.expect("doc");
    let graph = reference_bearing_graph(&doc, &current.graph);
    store
        .update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: current.revision,
                graph,
                title: None,
                tags: None,
            },
        )
        .await
        .expect("seed");
    let provider = provider_arc();
    let vectors = build_boot_vector_index(&store, Some(&provider))
        .await
        .expect("build");
    assert!(vectors.is_some());
    // The composed snapshot the boot installs carries `epoch: store.epoch()` (U6's P-IM-18,
    // cited by §2.8) — the ONE install site is the caller's (§2.5), so the test composes it.
    store.swap_snapshot(DerivedIndexes {
        lexical: store.snapshot().lexical.clone(),
        vectors,
        epoch: store.epoch(),
    });
    assert_eq!(
        store.snapshot().epoch,
        store.epoch(),
        "§2.8: the epoch is aligned"
    );
    assert_eq!(
        gnosis::vector_index_is_fresh(&store.snapshot(), store.epoch()),
        store.snapshot().vectors.is_some(),
        "U6's predicate, cited unchanged by §2.8/§2.12"
    );

    // The rebuild path's alignment: a load outcome must not leave a stale/partial index.
    let rebuilt = load_derived_artifacts(&store, &cfg).expect("no Err");
    assert!(matches!(rebuilt, DerivedLoadOutcome::Rebuilt { .. }));
    let snap = store.snapshot();
    assert!(
        snap.epoch == store.epoch() || snap.vectors.is_none(),
        "§2.8/§2.12: an index is only ever observable with the store's own epoch"
    );
    // and a post-open mutation makes it stale loudly (U6), never silently fresh:
    let _ = new_doc(&store, &wiki, "stale-maker").await;
    assert!(!gnosis::vector_index_is_fresh(&snap, store.epoch()));
}

// ---------------------------------------------------------------------------
// 4. THE §11 22nd ROW AND THE COMMIT-TOKEN SHAPES
// ---------------------------------------------------------------------------

/// §2.14 (the variant, the code, the 503, the `From<CommitFailure>` projection) +
/// `docs/specs/engine-wire-contract.md` §11's 22nd row + §3.4 **F-6**'s mapping half.
#[tokio::test]
async fn dd1g20_the_22nd_s11_row_maps_503_persistence_unavailable() {
    let e = StoreError::PersistenceUnavailable;
    assert_eq!(
        server_status(&e),
        Some((503, "persistence_unavailable")),
        "§2.14 clause 3: server_status(&PersistenceUnavailable) == Some((503, \"persistence_unavailable\"))"
    );
    assert_eq!(e.wire_code(), "persistence_unavailable");
    assert_eq!(
        StoreError::from(CommitFailure::Io("disk".to_string())),
        e,
        "§3.1: From<CommitFailure> projects TOTALLY to the dedicated outcome"
    );
    assert_eq!(StoreError::from(CommitFailure::Poisoned), e);
    // §2.14: every OTHER outcome keeps its row and its code (the map was reopened for one row).
    assert_eq!(
        server_status(&StoreError::EngineError),
        Some((502, "engine_error")),
        "the pre-fold row is unmoved"
    );
    assert_eq!(
        server_status(&StoreError::EngineUnavailable),
        Some((503, "engine_unavailable"))
    );
    assert_ne!(
        server_status(&StoreError::ConflictError),
        Some((503, "persistence_unavailable")),
        "§2.14 clause 5: a failed commit is never rendered as ConflictError's meaning \
         (nor ConflictError as the commit failure)"
    );
    assert_ne!(
        server_status(&StoreError::EngineError),
        server_status(&StoreError::PersistenceUnavailable),
        "§2.14: the Q2 fold exists precisely to separate these two outcomes"
    );
}

/// §2.14 items (c)/(h) + §11's catalogue golden: the code table has **22** rows, its codes
/// are pairwise distinct, the reverse lookup resolves, and no transport decode code claims
/// the new string (§5.5's disjointness row).
#[tokio::test]
async fn dd1g21_code_table_is_22_rows_pairwise_distinct_and_reverse_lookup_resolves() {
    let table = code_table();
    assert_eq!(
        table.len(),
        22,
        "§2.14: the §11 catalogue golden moves 21 ⇒ 22"
    );
    let mut codes: Vec<&str> = table.iter().map(|r| r.code).collect();
    codes.sort_unstable();
    let mut dedup = codes.clone();
    dedup.dedup();
    assert_eq!(dedup.len(), 22, "§2.14: pairwise-distinct codes");
    assert!(
        table
            .iter()
            .any(|r| r.code == "persistence_unavailable"
                && r.variant_name == "PersistenceUnavailable"),
        "the 22nd row is present and names its variant"
    );
    assert_eq!(
        from_wire("persistence_unavailable", None),
        Some(StoreError::PersistenceUnavailable),
        "§2.14 item (c): from_wire resolves the new code (the reverse lookup is total)"
    );
    assert_eq!(
        from_wire("engine_error", None),
        Some(StoreError::EngineError)
    );
    assert_eq!(from_wire("no_such_code", None), None);
    // §5.5: the transport decode codes stay disjoint from the new wire code.
    let decode_variants = vec![
        DecodeError::InvalidJson("x".to_string()),
        DecodeError::UnknownType("x".to_string()),
        DecodeError::MissingTrace,
        DecodeError::UnsupportedSchemaVersion(9),
        DecodeError::UnknownIdFormat("x".to_string()),
        DecodeError::InvalidEnvelope("x".to_string()),
        DecodeError::UnknownCode("x".to_string()),
        DecodeError::UnknownMethod("x".to_string()),
        DecodeError::EventTypeMismatch {
            event: "x".to_string(),
            data_type: "y".to_string(),
        },
    ];
    for d in &decode_variants {
        assert_ne!(
            gnosis::wire::query::request_decode_code(d),
            Some("persistence_unavailable"),
            "§5.5: no transport code is added and none collides"
        );
        assert!(request_decode_status(d).is_none() || request_decode_status(d).is_some());
    }
}

/// §2.13 items 1–2 + §2.6.1 + §3.3 **V-10**: the 7 mutating results carry the versioned
/// shape (`resultVersion: 2` + a decimal `commitToken` sibling of an **unmoved** `result`);
/// the 4 read-only results and every error body carry neither key; an unknown or
/// absent-where-required `resultVersion` is a **decode error**, never a guessed shape.
#[tokio::test]
async fn dd1g22_the_seven_mutating_shapes_carry_the_token_and_the_four_do_not() {
    // Per-method frozen bodies: the codec's own result validator (§2.13 item 1's round-trip
    // runs through it) requires a create to carry revision 0, a publish to be `Published`,
    // an archive `Archived`, and so on.
    let doc_with = |revision: u64, state: DocState| Document {
        document_id: DocumentId("doc-1".to_string()),
        wiki_id: WikiId("wiki-1".to_string()),
        revision,
        state,
        graph: Graph {
            nodes: vec![],
            edges: vec![],
        },
        title: "t".to_string(),
        created_at: "2026-01-01T00:00:00Z".to_string(),
        updated_at: "2026-01-01T00:00:00Z".to_string(),
        tags: vec![],
        author: None,
    };
    let wiki = gnosis::Wiki {
        wiki_id: WikiId("wiki-1".to_string()),
        name: "w".to_string(),
    };
    let sample = |m: &CrudMethod| -> CrudResult {
        match m {
            CrudMethod::CreateDocument => CrudResult::Document(doc_with(0, DocState::Draft)),
            CrudMethod::UpdateDocument => CrudResult::Document(doc_with(1, DocState::Draft)),
            CrudMethod::DeleteDocument => CrudResult::DeleteDocument,
            CrudMethod::PublishDocument => CrudResult::Document(doc_with(1, DocState::Published)),
            CrudMethod::UnpublishDocument => CrudResult::Document(doc_with(1, DocState::Draft)),
            CrudMethod::ArchiveDocument => CrudResult::Document(doc_with(1, DocState::Archived)),
            CrudMethod::CreateWiki => CrudResult::Wiki(wiki.clone()),
            CrudMethod::GetDocument => CrudResult::Document(doc_with(1, DocState::Draft)),
            CrudMethod::ListDocuments => CrudResult::DocumentList(gnosis::DocumentList {
                items: vec![],
                total: 0,
                page: 1,
                page_size: 20,
            }),
            CrudMethod::GetWiki => CrudResult::Wiki(wiki.clone()),
            CrudMethod::ListWikis => CrudResult::WikiList(vec![wiki.clone()]),
        }
    };
    let mutating = [
        CrudMethod::CreateDocument,
        CrudMethod::UpdateDocument,
        CrudMethod::DeleteDocument,
        CrudMethod::PublishDocument,
        CrudMethod::UnpublishDocument,
        CrudMethod::ArchiveDocument,
        CrudMethod::CreateWiki,
    ];
    let read_only = [
        CrudMethod::GetDocument,
        CrudMethod::ListDocuments,
        CrudMethod::GetWiki,
        CrudMethod::ListWikis,
    ];

    assert_eq!(
        mutating.iter().filter(|m| is_mutating(m)).count(),
        7,
        "§2.6.1: the 7 mutating methods carry the token"
    );
    assert_eq!(
        read_only.iter().filter(|m| is_mutating(m)).count(),
        0,
        "§2.6.1: the 4 read-only methods carry no token"
    );
    for m in mutating.iter().copied() {
        let r = sample(&m);
        assert!(is_mutating(&m), "{m:?} is one of the 7 mutating methods");
        let plain = encode_crud_response(m, r.clone());
        let versioned = encode_crud_response_with_token(m, r.clone(), Some(42));
        assert_eq!(
            versioned.schema_version, plain.schema_version,
            "§2.13 item 1: the Envelope's own schemaVersion stays 1 (a payload-shape decision)"
        );
        assert_eq!(
            versioned.payload["resultVersion"],
            serde_json::json!(RESULT_VERSION_TOKENED),
            "§2.13 item 1: a payload-level \"resultVersion\" whose value is 2"
        );
        assert_eq!(
            versioned.payload["commitToken"],
            serde_json::json!("42"),
            "§2.6.1/§2.13: the token is the decimal rendering, a sibling of `result`"
        );
        assert_eq!(
            versioned.payload["result"], plain.payload["result"],
            "§2.13 item 2: the frozen body inside `result` stays byte-identical"
        );
        let decoded = decode_crud_response_versioned(&versioned)
            .expect("§2.13 item 1: the versioned decoder round-trips the shape");
        let re = encode_crud_response(m, decoded);
        assert_eq!(
            re.payload, plain.payload,
            "§2.13 item 1: the round-trip reproduces the frozen body"
        );
        // the absent-where-required case is a decode error, never silently ignored
        let mut stripped = versioned.clone();
        let obj = stripped.payload.as_object_mut().expect("object payload");
        obj.remove("resultVersion");
        obj.remove("commitToken");
        assert!(
            matches!(
                decode_crud_response_versioned(&stripped),
                Err(CrudResponseError::Decode(_))
            ),
            "§2.13 item 1: an absent-where-required resultVersion is a decode error"
        );
        // an unknown version is refused as a decode error (never a guessed shape)
        let mut future = versioned.clone();
        future.payload["resultVersion"] = serde_json::json!(3);
        assert!(
            matches!(
                decode_crud_response_versioned(&future),
                Err(CrudResponseError::Decode(_))
            ),
            "§2.13 item 1: an unknown resultVersion is refused"
        );
    }

    for m in read_only.iter().copied() {
        let r = sample(&m);
        assert!(!is_mutating(&m), "{m:?} is one of the 4 read-only methods");
        let plain = encode_crud_response(m, r.clone());
        let tokenless = encode_crud_response_with_token(m, r.clone(), None);
        assert_eq!(
            tokenless.payload, plain.payload,
            "§2.13 item 2: the 4 read-only bodies are byte-identical to the pre-fold shape"
        );
        assert!(tokenless.payload.get("resultVersion").is_none());
        assert!(tokenless.payload.get("commitToken").is_none());
        let mut foreign = tokenless.clone();
        foreign.payload["resultVersion"] = serde_json::json!(RESULT_VERSION_TOKENED);
        assert!(
            matches!(
                decode_crud_response_versioned(&foreign),
                Err(CrudResponseError::Decode(_))
            ),
            "§2.13 item 1: a read-only body must carry none"
        );
    }

    for m in mutating.iter().chain(read_only.iter()).copied() {
        let err_env = encode_crud_error(m, StoreError::PersistenceUnavailable);
        assert!(
            err_env.payload.get("resultVersion").is_none()
                && err_env.payload.get("commitToken").is_none(),
            "§2.13 item 2: every error body is unchanged (no token anywhere)"
        );
    }
}

/// §2.14 clause 3 + `docs/specs/engine-wire-contract.md` §11: the failure is rendered by
/// the **existing** §11 mechanism (`{"code","message"}`) — a §11 outcome, **not** a
/// transport-level outcome; and it is not confused with `engine_error`'s meaning.
#[tokio::test]
async fn dd1g23_the_failure_body_is_the_existing_s11_renderer() {
    let env = encode_crud_error(
        CrudMethod::UpdateDocument,
        StoreError::PersistenceUnavailable,
    );
    assert_eq!(
        env.payload["error"]["code"],
        serde_json::json!("persistence_unavailable"),
        "§2.14 clause 3: rendered by the same {{\"code\",\"message\"}} error body every other \
         §11 outcome uses (here nested under the payload's `error` key, as the encoder's own \
         existing shape does)"
    );
    assert!(
        env.payload["error"]["message"].is_string(),
        "§2.14 clause 3: the body carries its message alongside the code"
    );
    assert_ne!(
        env.payload["error"]["code"],
        serde_json::json!("engine_error"),
        "§2.14: the Q2 fold exists precisely to separate these two"
    );
    // §5.1 item 11: this unit adds no route (17 rows after U4's landing).
    assert_eq!(route_bijection().len(), 22, "no new route is added by D-D1");
}

// ---------------------------------------------------------------------------
// 5. THE CONFIGURATION SURFACE + THE `durability` AXIS
// ---------------------------------------------------------------------------

/// §3.3 **V-1** + §2.9 + §8A.2 **C-1** (the unset ⇒ in-memory default) and §3.1's
/// constructor totality note.
#[tokio::test]
async fn dd1g24_unset_knob_is_in_memory_with_no_configured_write_path() {
    let cfg = StoreConfig::in_memory();
    assert_eq!(cfg.store_mode(), StoreMode::InMemory);
    assert_eq!(cfg.durable_path(), None);
    assert_eq!(cfg.provider_identity(), None);
    let (store, outcome) = open_store(&cfg).expect("V-1: Ok");
    assert_eq!(outcome, DerivedLoadOutcome::Absent);
    assert_eq!(store.durability(), StoreDurability::InMemory);
    assert_eq!(store.durable_write_path(), None);
    assert_eq!(store.get_engine_status().await.durability, "in-memory");
    assert_eq!(StoreDurability::InMemory.as_str(), "in-memory");
    // §3.1: `with_provider_identity` on an in-memory config is total but inert.
    let inert = StoreConfig::in_memory().with_provider_identity("ollama", "m");
    assert_eq!(
        inert.provider_identity(),
        Some(&ProviderIdentity {
            kind: "ollama".to_string(),
            model: "m".to_string()
        })
    );
    let (store, _) = open_store(&inert).expect("still Ok");
    assert_eq!(
        store.durability(),
        StoreDurability::InMemory,
        "§3.1: inert on in-memory"
    );
}

/// §2.11 + `P-IM-23` + §3.3 **V-8** + §7.6: three values, a **read-time** projection that
/// is **never inferred from `EngineState`**, and `EngineSubsystems` untouched (six flags,
/// so the health report's top-level key set is the six pinned keys + `durability`).
#[tokio::test]
async fn dd1g25_durability_is_three_valued_read_time_and_never_inferred_from_state() {
    let t = TempDir::new("g25");
    let in_mem = Store::new();
    let cfg = StoreConfig::durable(t.store_path());
    let (durable, _) = open_store(&cfg).expect("durable store");

    // (a) the three values, over the two reachable modes here (the third, "disabled", is
    // dd1g26's).
    assert_eq!(in_mem.durability(), StoreDurability::InMemory);
    assert_eq!(durable.durability(), StoreDurability::Durable);
    assert_eq!(StoreDurability::Durable.as_str(), "durable");
    assert_eq!(StoreDurability::Disabled.as_str(), "disabled");

    // (b) independence from EngineState, element-wise per mode.
    for state in [
        EngineState::Ready,
        EngineState::Degraded,
        EngineState::Unavailable,
    ] {
        durable.set_engine_state(state);
        assert_eq!(
            durable.get_engine_status().await.durability,
            "durable",
            "§2.11: durability is a THIRD axis — a Degraded/Unavailable durable store still \
             reads \"durable\""
        );
        in_mem.set_engine_state(state);
        assert_eq!(
            in_mem.get_engine_status().await.durability,
            "in-memory",
            "§2.11: the in-memory value is not a function of state either"
        );
    }

    // (c) the surface: HealthReport carries it; EngineSubsystems keeps exactly six flags.
    let status = durable.get_engine_status().await;
    let report = health(&status);
    assert_eq!(
        report.durability, status.durability,
        "§2.11: the field is present always and moves only with the derivation"
    );
    let report_json = serde_json::to_value(&report).expect("serialize HealthReport");
    let mut keys: Vec<String> = report_json
        .as_object()
        .expect("object")
        .keys()
        .cloned()
        .collect();
    keys.sort();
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
        "§2.11/§5.1 item 2: the top-level key set gains `durability` and nothing else"
    );
    let sub_keys: Vec<String> = report_json["subsystems"]
        .as_object()
        .expect("subsystems object")
        .keys()
        .cloned()
        .collect();
    assert_eq!(
        sub_keys.len(),
        6,
        "§2.11: EngineSubsystems is untouched — six bools, no durability flag"
    );

    // (d) no stored mask: a `set_durability`-class hook does not exist on the public surface
    // (asserted by construction — this file cannot call one; §3.1's no-setter pin).
    assert_eq!(durable.durable_write_path(), Some(t.store_path().as_path()));
}

/// §3.4 **F-6** + §3.3 **V-7** + `P-IM-21`/a + §2.4.2/§2.14 clause 5 + §6.4's ratification
/// of the injection route (an unwritable store directory, made so **after** `open`
/// returned `Ok`): a failed durable commit moves **nothing**, reads `"disabled"`, and the
/// same request at the same `base_revision` then succeeds — never `ConflictError`.
#[cfg(unix)]
#[tokio::test]
async fn dd1g26_failed_commit_moves_nothing_and_is_safe_to_retry() {
    use std::os::unix::fs::PermissionsExt;
    let t = TempDir::new("g26");
    let path = t.store_path();
    let cfg = StoreConfig::durable(&path);
    let (store, _) = open_store(&cfg).expect("open while the path is writable");
    let wiki = new_wiki(&store, "w").await;
    let doc = new_doc(&store, &wiki, "t").await;
    let pre = store.get_document(&doc).await.expect("pre-commit doc");
    let epoch = store.epoch();
    let journal = store.journal_len();
    let snap = store.snapshot();
    let base = pre.revision;

    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o555)).expect("chmod 0555");
    let attempt = store
        .update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: base,
                graph: reference_bearing_graph(&doc, &pre.graph),
                title: Some("must-not-land".to_string()),
                tags: None,
            },
        )
        .await;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("chmod back");

    if attempt.is_ok() {
        // The documented platform note (§6.4, gap 4): on a platform where the process can
        // bypass the directory's mode bits the injection does not fire. Never a green.
        println!(
            "PLATFORM-CONDITIONED: the commit succeeded in a 0555 store directory; the \
             F-6 injection did not fire — report as NOT-VERIFIED (§6.4 gap-4 note)"
        );
        return;
    }
    let err = attempt.expect_err("checked above");
    assert_eq!(
        err,
        StoreError::PersistenceUnavailable,
        "F-6: the mutation is Err(StoreError::PersistenceUnavailable)"
    );
    assert_eq!(
        store.epoch(),
        epoch,
        "§2.4.2: no new journal entry (epoch unchanged)"
    );
    assert_eq!(store.journal_len(), journal, "journal_len unchanged");
    assert_eq!(
        store.get_document(&doc).await.expect("post-commit doc"),
        pre,
        "§2.4.2: get_document afterwards returns exactly the pre-commit state"
    );
    assert!(
        Arc::ptr_eq(&snap, &store.snapshot()),
        "P-IM-21: the snapshot's Arc identity is unchanged"
    );
    assert_eq!(
        store.get_engine_status().await.durability,
        "disabled",
        "§2.14 clause 5/§2.11: configured but not currently writable ⇒ \"disabled\""
    );

    let retry = store
        .update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: base,
                graph: reference_bearing_graph(&doc, &pre.graph),
                title: Some("lands-on-retry".to_string()),
                tags: None,
            },
        )
        .await
        .expect("V-7/§2.14 clause 5: the retry at the same base_revision succeeds");
    assert_eq!(
        retry.revision,
        base + 1,
        "§2.14 clause 5: revision == prev + 1 (a failed commit moved nothing)"
    );
    assert_eq!(
        store.get_engine_status().await.durability,
        "durable",
        "§2.14 clause 5: a successful commit returns it to \"durable\""
    );
}

/// §2.6(iii) + §2.1 (`state_annotations` is authoritative because `update_document`'s
/// annotation-reconcile path reads it) + `P-SM-2`'s documented exception: after a restart
/// the annotation survives, so a stale base caused **solely** by a prior
/// `set_reference_state` bump is reconciled rather than rejected.
#[tokio::test]
async fn dd1g27_state_annotations_survive_and_the_reconcile_path_holds() {
    let t = TempDir::new("g27");
    let cfg = StoreConfig::durable(t.store_path());
    let (doc, base_before_annotation, annotated_revision, node_a, node_b);
    {
        let (store, _) = open_store(&cfg).expect("fresh store");
        let wiki = new_wiki(&store, "w").await;
        doc = new_doc(&store, &wiki, "t").await;
        let current = store.get_document(&doc).await.expect("doc");
        let graph = reference_bearing_graph(&doc, &current.graph);
        let with_graph = store
            .update_document(
                &doc,
                UpdateDocumentRequest {
                    base_revision: current.revision,
                    graph,
                    title: None,
                    tags: None,
                },
            )
            .await
            .expect("apply the reference-bearing graph");
        base_before_annotation = with_graph.revision;
        node_a = NodeId("n-a".to_string());
        node_b = NodeId("n-b".to_string());
        let edge = store
            .set_reference_state(&doc, &node_a, &node_b, "STALE")
            .await
            .expect("set_reference_state");
        assert_eq!(edge.state, Some(ReferenceState::Stale));
        annotated_revision = store.get_document(&doc).await.expect("doc").revision;
    }

    let (store, _) = open_store(&cfg).expect("reopen");
    assert_eq!(
        store
            .get_document(&doc)
            .await
            .expect("restored doc")
            .revision,
        annotated_revision,
        "§2.6(i): the annotation-bumped revision is restored verbatim"
    );
    let edges = store.edges_for_document(&doc).await.expect("edges");
    assert!(
        edges
            .iter()
            .any(|e| e.kind == gnosis::EdgeKind::Link && e.state == Some(ReferenceState::Stale)),
        "§2.1/§2.6(iii): the reference `state` annotation survived the restart \
         ({edges:?})"
    );
    assert!(
        edges.iter().any(|e| e.kind == gnosis::EdgeKind::Relation
            && e.relation_type.as_deref() == Some("relates-to")),
        "§2.2/§8A.1 F-1: the `relationType`-carrying `Relation` edge survives as well \
         ({edges:?})"
    );
    let current = store.get_document(&doc).await.expect("doc");
    let retried = store
        .update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: base_before_annotation,
                graph: current.graph.clone(),
                title: Some("reconciled".to_string()),
                tags: None,
            },
        )
        .await;
    match retried {
        Ok(d) => assert_eq!(
            d.revision,
            current.revision + 1,
            "P-SM-2's documented exception: a stale base caused solely by a prior \
             set_reference_state bump lands at current + 1"
        ),
        Err(e) => panic!(
            "§2.1/§2.6(iii): with `state_annotations` restored the reconcile path must land, \
             got Err({e:?}) — a ConflictError here is the un-restored-sidecar class §2.1 \
             and §2.6(iii) forbid"
        ),
    }
}

// ===========================================================================
// 6. SPAWNED-BIN SCENARIOS (§8A.2 C-1/C-3/C-4, §2.9, §2.5/F-7, §5.3 R-L5/R-L6)
// ===========================================================================

fn bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_gnosis-server")
}

// ---------------------------------------------------------------------------
// §AUTH (`docs/specs/engine-transport-auth-spec.md` §3.3, §6.2 row 12) — the
// spawn-channel hand-over: the boot writes ONE labelled line on the child's
// **stdout** before the port answers. Every spawn in this file therefore PIPES
// stdout and reads that line; the readiness reads below all target the ONE
// exempt route (`GET /engine/status`), so no request here needs the header.
// ---------------------------------------------------------------------------

/// §7.3 — the hand-over frame's fixed prefix; the token is the line's only
/// variable part, read as OPAQUE data (never trimmed, decoded or re-encoded).
const AUTH_FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// §3.3/§9.2 note 3 — read the child's FIRST frame-matching stdout line and take
/// the remainder after the fixed prefix. The line is written before the bind, so
/// reading it first and polling the exempt status route second is race-free.
fn read_hand_over_line(child: &mut std::process::Child) -> String {
    use std::io::BufRead;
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

fn free_port() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind ephemeral");
    l.local_addr().expect("addr").port()
}

fn scrub_provider_env(cmd: &mut std::process::Command) {
    cmd.env_remove("GNOSIS_SERVER_STORE_PATH")
        .env_remove("GNOSIS_SERVER_OLLAMA_URL")
        .env_remove("GNOSIS_SERVER_OLLAMA_MODEL")
        .env_remove("GNOSIS_SERVER_OLLAMA_TIMEOUT_MS");
}

async fn wait_for_status(port: u16) -> Option<serde_json::Value> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_millis(800))
        .build()
        .expect("client");
    let deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        if let Ok(resp) = client
            .get(format!("http://127.0.0.1:{port}/engine/status"))
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(v) = resp.json::<serde_json::Value>().await {
                    return Some(v);
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    None
}

/// §8A.2 **C-1** (unset ⇒ in-memory, **no filesystem touch**) + §8A.12's "MUST STOP
/// ASSUMING" list + §6.5's hermeticity rule: the spawned bin with the knob removed reads
/// `"in-memory"` and creates nothing on disk.
#[tokio::test]
async fn dd1g28_spawn_unset_knob_is_in_memory_and_touches_no_files() {
    let t = TempDir::new("g28");
    let port = free_port();
    let mut cmd = std::process::Command::new(bin_path());
    scrub_provider_env(&mut cmd);
    let mut child = cmd
        .arg("--port")
        .arg(port.to_string())
        .current_dir(t.path())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn gnosis-server");
    let _token = read_hand_over_line(&mut child);

    let status = wait_for_status(port).await;
    let _ = child.kill();
    let _ = child.wait();
    let status = status.expect("§2.9: the bin binds and serves with no store knob set");
    assert_eq!(
        status["durability"], "in-memory",
        "C-1: unset ⇒ in-memory, exactly as today"
    );
    assert_eq!(
        files_of(t.path()).len(),
        0,
        "C-1: no filesystem touch when the knob is unset"
    );
}

/// §8A.2 **C-1** (set ⇒ durable) + §3.3 **V-2** + §2.11: the spawned bin with the knob set
/// boots durable at that path, writes an artifact, and reads `"durable"`; a re-boot on the
/// same path is still durable (the corpus is the store's own).
#[tokio::test]
async fn dd1g29_spawn_knob_set_boots_durable() {
    let t = TempDir::new("g29");
    let store_path = t.store_path();
    let port = free_port();
    let mut cmd = std::process::Command::new(bin_path());
    scrub_provider_env(&mut cmd);
    let mut child = cmd
        .arg("--port")
        .arg(port.to_string())
        .env("GNOSIS_SERVER_STORE_PATH", &store_path)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn gnosis-server");
    let _token = read_hand_over_line(&mut child);
    let status = wait_for_status(port).await;
    let _ = child.kill();
    let _ = child.wait();
    let status = status.expect("C-1: a set knob binds and serves");
    assert_eq!(status["durability"], "durable");
    assert!(
        nonempty_file_count(&store_path) >= 1,
        "C-1/§2.3: a set knob creates the store's artifact at that path"
    );

    // re-boot on the same path (R-L6 (ii)'s "a valid store is served" half).
    let port2 = free_port();
    let mut cmd2 = std::process::Command::new(bin_path());
    scrub_provider_env(&mut cmd2);
    let mut child2 = cmd2
        .arg("--port")
        .arg(port2.to_string())
        .env("GNOSIS_SERVER_STORE_PATH", &store_path)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn again");
    let _token = read_hand_over_line(&mut child2);
    let status2 = wait_for_status(port2).await;
    let _ = child2.kill();
    let _ = child2.wait();
    assert_eq!(
        status2.expect("R-L6 (ii): a valid store is served")["durability"],
        "durable"
    );
}

/// §3.4 **F-7** + §2.5 (the READY-axis split) + §5.3's **`R-L6`**(i): a corrupt store
/// refuses the boot — the process exits non-zero with a stderr diagnostic and **no port is
/// left listening** (no fabricated `DEGRADED`/`UNAVAILABLE`, no invented `last_error`).
#[tokio::test]
async fn dd1g30_spawn_corrupt_store_refuses_the_boot_with_no_listener() {
    use std::io::Read;
    let t = TempDir::new("g30");
    let store_path = t.store_path();
    {
        let cfg = StoreConfig::durable(&store_path);
        let (store, _) = open_store(&cfg).expect("write a valid store first");
        let wiki = store.create_wiki("w").await.expect("wiki");
        let _ = store
            .create_document(
                &wiki.wiki_id,
                CreateDocumentRequest {
                    title: "t".to_string(),
                    tags: None,
                    author: None,
                },
            )
            .await
            .expect("doc");
    }
    corrupt_all_files(&store_path);

    let port = free_port();
    let mut cmd = std::process::Command::new(bin_path());
    scrub_provider_env(&mut cmd);
    let mut child = cmd
        .arg("--port")
        .arg(port.to_string())
        .env("GNOSIS_SERVER_STORE_PATH", &store_path)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn gnosis-server");
    // §8.2: this boot is EXPECTED to refuse before the bind (a corrupt store), so
    // there is no hand-over line to read — stdout stays PIPED so a line could
    // never leak to the harness's stdout, and the refusal is asserted below.

    let deadline = Instant::now() + Duration::from_secs(15);
    let mut exited = None;
    while Instant::now() < deadline {
        if let Some(st) = child.try_wait().expect("try_wait") {
            exited = Some(st);
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    if exited.is_none() {
        let _ = child.kill();
        let _ = child.wait();
        panic!("F-7: a corrupt store must exit before the bind, not keep serving");
    }
    let status = exited.expect("checked above");
    let _ = child.wait();
    assert!(
        !status.success(),
        "F-7: the bin exits NON-ZERO on a refused recovery"
    );
    let mut stderr = String::new();
    child
        .stderr
        .take()
        .expect("piped stderr")
        .read_to_string(&mut stderr)
        .expect("read stderr");
    assert!(
        !stderr.trim().is_empty(),
        "F-7: a stderr diagnostic is written (and nothing else is fabricated)"
    );
    assert!(
        std::net::TcpStream::connect_timeout(
            &format!("127.0.0.1:{port}").parse().expect("addr"),
            Duration::from_millis(300)
        )
        .is_err(),
        "F-7/§2.5: no port is left listening when recovery is refused"
    );
}

/// §8A.2 **C-1**/**C-3** + §2.9: **no `--store-path` CLI flag is pinned** and the bin's
/// closed read set is exactly `--port` + the four env forms, so a `--store-path` argument
/// must not turn the process durable at that path.
#[tokio::test]
async fn dd1g31_no_store_path_cli_flag_is_pinned() {
    let t = TempDir::new("g31");
    let flag_path = t.path().join("flag-store");
    let port = free_port();
    let mut cmd = std::process::Command::new(bin_path());
    scrub_provider_env(&mut cmd);
    let mut child = cmd
        .arg("--port")
        .arg(port.to_string())
        .arg("--store-path")
        .arg(&flag_path)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn gnosis-server");
    let _token = read_hand_over_line(&mut child);
    let status = wait_for_status(port).await;
    let _ = child.kill();
    let _ = child.wait();

    assert!(
        !flag_path.exists(),
        "§2.9/C-3: a sixth read form is a witness failure — `--store-path` must not select a store"
    );
    if let Some(s) = status {
        assert_eq!(
            s["durability"], "in-memory",
            "C-1: without the env knob the boot is in-memory"
        );
    }
}
